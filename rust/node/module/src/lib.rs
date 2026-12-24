//! Study as a module of CIRISServer.
//!
//! The brief this is built to is `design/briefs/NODE.md`, and each file names the part it follows:
//!
//! - this file: the configuration (4.3) and the adapter (4.1);
//! - [`json`]: the writer (4.1);
//! - [`row`]: a store's line to a payload (4.2), and a held row to its facts (4.6);
//! - [`bytes`]: the bytes a digest names (4.5);
//! - [`pass`]: a round and a pass (4.4), and the files written (4.9);
//! - [`read`]: what is held, the two views and the read (4.6, 4.7);
//! - [`http`]: the routes (4.8).
//!
//! A file in the node's home names stores and says where each is placed. For each store the crate of brief 1 makes
//! the rows, and for each row the node's own key signs one statement and the node's own door takes it. A row says
//! that its signer ran the checks on a record. It never says that the record is true.

pub mod bytes;
pub mod http;
pub mod json;
pub mod pass;
pub mod read;
pub mod row;
pub mod words;

pub use ciris_server::ciris_persist as persist;

use ciris_server::{Adapter, AdapterConfig, AdapterContext, AdapterStatus};
use ciris_study::json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The name of this module's configuration and of its files.
pub const SPEC: &str = "ciris/study-node/0";

/// Where a store is placed: the `cohort_scope` of every row signed from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// `self`: the signer, and the nodes of the signer's owner.
    Own,
    /// `federation`: the commons.
    Federation,
}

impl Place {
    pub fn word(self) -> &'static str {
        match self {
            Place::Own => "self",
            Place::Federation => "federation",
        }
    }
}

/// One store the configuration names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreConf {
    /// The path as the configuration writes it.
    pub written: String,
    /// The store's folder, with every link, `.` and `..` resolved: what the store is known by.
    pub folder: PathBuf,
    pub place: Place,
}

/// The configuration (4.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// The interval between rounds. 0 is none.
    pub every_seconds: u64,
    pub blobs: Vec<PathBuf>,
    pub stores: Vec<StoreConf>,
}

/// What reading `study/stores.json` gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Configured {
    /// The file is not there: the module signs nothing, writes nothing, and still answers the routes.
    NoFile,
    /// Refused, `study_config`, with this word.
    Refused(&'static str),
    Is(Config),
}

fn config_of(home: &Path, bytes: &[u8]) -> Result<Config, &'static str> {
    let Some(value) = ciris_study::json::read(bytes) else {
        return Err("unreadable");
    };
    let Value::Obj(members) = &value else {
        return Err("unreadable");
    };
    let named =
        |members: &[(String, Value)], names: &[&str]| members.iter().all(|(name, _)| names.contains(&name.as_str()));
    let stores_named =
        value.get("stores").and_then(Value::as_list).unwrap_or_default().iter().all(|store| match store {
            Value::Obj(members) => named(members, &["path", "place"]),
            _ => true,
        });
    if !named(members, &["spec", "every_seconds", "blobs", "stores"]) || !stores_named {
        return Err("member");
    }
    if value.str_of("spec") != Some(SPEC) {
        return Err("spec");
    }
    let every_seconds = match value.get("every_seconds") {
        None => 0,
        Some(every) => {
            every.as_int().and_then(|n| n.as_usize()).filter(|n| *n <= 86_400).ok_or("every_seconds")? as u64
        }
    };
    let blobs: Vec<String> = match value.get("blobs") {
        None => vec![],
        Some(blobs) => {
            let texts = blobs.as_list().and_then(|list| list.iter().map(|t| t.as_str().map(str::to_owned)).collect());
            texts.ok_or("blobs")?
        }
    };
    let mut stores: Vec<(&str, Place)> = vec![];
    for store in value.get("stores").and_then(Value::as_list).ok_or("stores")? {
        let path = store.str_of("path").filter(|_| store.is_obj()).ok_or("stores")?;
        let place = match store.get("place") {
            None => Place::Own,
            Some(place) => match place.as_str() {
                Some("self") => Place::Own,
                Some("federation") => Place::Federation,
                _ => return Err("stores"),
            },
        };
        stores.push((path, place));
    }
    // A path is taken as written where it is absolute, and from the node's home otherwise.
    let from_home = |path: &str| home.join(path);
    let mut known: Vec<StoreConf> = vec![];
    for (path, place) in &stores {
        let folder = std::fs::canonicalize(from_home(path)).ok().filter(|folder| folder.is_dir()).ok_or("folder")?;
        known.push(StoreConf { written: (*path).to_owned(), folder, place: *place });
    }
    let blobs: Vec<PathBuf> = blobs.iter().map(|path| from_home(path)).collect();
    if blobs.iter().any(|folder| !folder.is_dir()) {
        return Err("folder");
    }
    if known.iter().enumerate().any(|(i, store)| known[..i].iter().any(|other| other.folder == store.folder)) {
        return Err("twice");
    }
    Ok(Config { every_seconds, blobs, stores: known })
}

/// The configuration read (4.3): `study/stores.json` in the node's home.
pub fn configuration(home: &Path) -> Configured {
    match std::fs::read(home.join("study").join("stores.json")) {
        Ok(bytes) => match config_of(home, &bytes) {
            Ok(config) => Configured::Is(config),
            Err(word) => Configured::Refused(word),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Configured::NoFile,
        Err(_) => Configured::Refused("unreadable"),
    }
}

/// The module on one node: what it was started with, and what it holds in memory and nowhere else.
pub struct Module {
    /// The node's home.
    pub home: PathBuf,
    pub configured: Configured,
    pub held: read::Held,
    /// The node's `iss`, as it was when what is held was last brought up to date. None where it has no key.
    pub iss: Option<String>,
    /// What the last round gave.
    pub last: pass::Last,
    /// What the routes answer from.
    pub face: Arc<http::Face>,
}

impl Module {
    /// The module started on a node. The configuration is read once, here, and nothing is held from before.
    pub fn start(home: &Path, face: Arc<http::Face>) -> Module {
        Module {
            home: home.to_owned(),
            configured: configuration(home),
            held: read::Held::default(),
            iss: None,
            last: pass::Last::default(),
            face,
        }
    }

    /// The interval between rounds, or none.
    pub fn every(&self) -> Option<Duration> {
        match &self.configured {
            Configured::Is(config) if config.every_seconds > 0 => Some(Duration::from_secs(config.every_seconds)),
            _ => None,
        }
    }
}

/// The node's clock: milliseconds since 1970.
pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// How often what is held is brought up to date outside a round.
const HELD_EVERY: Duration = Duration::from_secs(60);

/// The adapter: Study as CIRISServer mounts it, beside the node's own routes and loops.
#[derive(Default)]
pub struct Study {
    face: Arc<http::Face>,
    module: tokio::sync::Mutex<Option<Module>>,
    running: AtomicBool,
}

impl Study {
    pub fn new() -> Study {
        Study::default()
    }
}

#[async_trait::async_trait]
impl Adapter for Study {
    fn adapter_config(&self) -> AdapterConfig {
        AdapterConfig { adapter_type: "study".to_owned(), enabled: true }
    }

    fn status(&self) -> AdapterStatus {
        AdapterStatus { adapter_id: "study".to_owned(), running: self.running.load(Ordering::SeqCst) }
    }

    fn routers(&self, ctx: &AdapterContext) -> Vec<axum::Router> {
        vec![http::router(Arc::clone(&self.face), ctx.engine.federation_directory())]
    }

    /// Reads the configuration, and always answers `Ok`: a refusal is written in the report and the log, and never
    /// stops the node.
    async fn start(&self, ctx: &AdapterContext) -> anyhow::Result<()> {
        let module = Module::start(&ctx.cfg.home, Arc::clone(&self.face));
        if let Configured::Refused(word) = &module.configured {
            tracing::warn!("study: the configuration is refused: study_config, {word}. No round signs anything");
        }
        *self.module.lock().await = Some(module);
        Ok(())
    }

    /// Brings what is held up to date, makes a round, and then brings what is held up to date every 60 seconds, and
    /// makes a round at each interval where one is given, until it is told to stop.
    async fn run_lifecycle(
        &self,
        ctx: &AdapterContext,
        mut shutdown: tokio::sync::watch::Receiver<bool>,
    ) -> anyhow::Result<()> {
        let mut guard = self.module.lock().await;
        let module = guard.get_or_insert_with(|| Module::start(&ctx.cfg.home, Arc::clone(&self.face)));
        let engine = ctx.engine.as_ref();
        let stop = Arc::new(AtomicBool::new(*shutdown.borrow()));
        let told = {
            let (stop, mut shutdown) = (Arc::clone(&stop), shutdown.clone());
            tokio::spawn(async move {
                while !*shutdown.borrow() {
                    if shutdown.changed().await.is_err() {
                        return;
                    }
                }
                stop.store(true, Ordering::SeqCst);
            })
        };
        self.running.store(true, Ordering::SeqCst);
        if let Err(words) = module.refresh(engine).await {
            tracing::warn!("study: what is held could not be read: {words}");
        }
        module.round(engine, engine, &stop, &now_ms, None).await;
        let every = module.every();
        let mut next_held = tokio::time::Instant::now() + HELD_EVERY;
        let mut next_round = every.map(|every| tokio::time::Instant::now() + every);
        while !*shutdown.borrow() {
            let wake = next_round.map_or(next_held, |at| at.min(next_held));
            tokio::select! {
                changed = shutdown.changed() => {
                    if changed.is_err() {
                        break;
                    }
                }
                () = tokio::time::sleep_until(wake) => {
                    let now = tokio::time::Instant::now();
                    match (every, next_round) {
                        // A round's first step brings what is held up to date.
                        (Some(every), Some(at)) if at <= now => {
                            module.round(engine, engine, &stop, &now_ms, None).await;
                            next_round = Some(tokio::time::Instant::now() + every);
                            next_held = tokio::time::Instant::now() + HELD_EVERY;
                        }
                        _ => {
                            if let Err(words) = module.refresh(engine).await {
                                tracing::warn!("study: what is held could not be read: {words}");
                            }
                            next_held = tokio::time::Instant::now() + HELD_EVERY;
                        }
                    }
                }
            }
        }
        told.abort();
        self.running.store(false, Ordering::SeqCst);
        Ok(())
    }
}
