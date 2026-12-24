//! The gate's nodes, and the calls of a script made on them: `rust/node/pins/PINS_SHAPE.md`.
//!
//! A node is an engine with its store in memory, or in one file for the cost. Every key is made from one byte, its
//! seed: test keys, which guard nothing and are on no node. Nothing signed here leaves the process.

use crate::cbor::{self, Cbor};
use ciris_keyring::MlDsa65SoftwareSigner;
use ciris_server::ciris_persist as persist;
use ciris_study::schema::Schema;
use ciris_study::store::Store;
use ciris_study_node::http::{self, Face};
use ciris_study_node::pass::{Door, Handed, Put};
use ciris_study_node::read::View;
use ciris_study_node::Module;
use ciris_verify_core::cde::Value;
use ed25519_dalek::SigningKey;
use http_body_util::BodyExt;
use persist::ask::audience::{may_receive, MayReceive};
use persist::ask::produce::BindingScope;
use persist::ask::rows::rows_by_signer;
use persist::federation::edition2::emit::{draft_row, key_record_draft, sorted_map, Draft};
use persist::federation::edition2::ingest::StatementOutcome;
use persist::federation::edition2::names::RowId;
use persist::federation::edition2::produce::{composite_public_key, signer_identity};
use persist::federation::edition2::second_signer_voice::VoiceOutcome;
use persist::federation::FederationDirectory;
use persist::signing::LocalSigner;
use persist::Engine;
use serde_json::Value as Json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use tower::ServiceExt;

/// The instant the scripts count from.
pub const T0: u64 = 1_790_000_000_000;
/// What the gate's clock gives a module that reads it a second time in one round.
const READ_AGAIN: u64 = 777;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect()
}

fn unhex32(text: &str) -> Option<[u8; 32]> {
    unhex(text)?.try_into().ok()
}

fn words(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// A key made from one byte, with an engine of its own to sign with.
pub struct Key {
    pub seed: u8,
    pub engine: Arc<Engine>,
    pub signer: Arc<LocalSigner>,
    /// The thumbprint and the identity reference. None where the key has no ML-DSA-65 half.
    pub pen: Option<([u8; 32], String)>,
}

impl Key {
    /// Both halves from 32 bytes each the seed, as the trial's `party` makes a key. `dsn` is where its engine keeps
    /// its store.
    pub async fn make(seed: u8, composite: bool, dsn: &str) -> Result<Key, String> {
        let pqc = match composite {
            true => Some(Arc::new(MlDsa65SoftwareSigner::from_seed_bytes(&[seed; 32], "study-gate").map_err(words)?)
                as Arc<dyn ciris_keyring::PqcSigner>),
            false => None,
        };
        let label = composite.then(|| "study-gate".to_owned());
        let signer = Arc::new(LocalSigner::from_parts(
            SigningKey::from_bytes(&[seed; 32]),
            format!("study-gate-{seed}"),
            pqc,
            label,
        ));
        let engine = Arc::new(Engine::with_signer_pre_genesis(signer.clone(), dsn).await.map_err(words)?);
        let pen = match composite {
            true => Some(signer_identity(&signer).await.map_err(words)?),
            false => None,
        };
        Ok(Key { seed, engine, signer, pen })
    }

    pub fn iss(&self) -> Option<&str> {
        self.pen.as_ref().map(|(_, iss)| iss.as_str())
    }

    /// The key's record, signed by the key. A node's has to end: it holds from a second before `at` for thirty days.
    /// A person's is from 0 and has no end.
    pub async fn record(&self, node: bool, at: u64) -> Result<Vec<u8>, String> {
        let key = composite_public_key(&self.signer).await.map_err(words)?;
        let draft = match node {
            true => key_record_draft(&key, &["node"], at - 1_000, Some(at + 30 * 86_400_000), None),
            false => key_record_draft(&key, &["user"], 0, None, None),
        };
        self.engine.sign_draft(&draft.map_err(|e| format!("{e:?}"))?).await.map_err(words)
    }

    /// A node as a script's first node is when the script begins, but at another instant: it holds its own record,
    /// its owner's, and its owner's word that the node is theirs.
    pub async fn owned(&self, owner: &Key, at: u64) -> Result<(), String> {
        for record in [self.record(true, at).await?, owner.record(false, at).await?] {
            self.engine.put_edition2_statement(&record, None).await.map_err(words)?;
        }
        bind(self, owner, at).await
    }
}

/// One row signed in a script: by the module in a round, or by hand.
#[derive(Clone)]
pub struct Row {
    pub id: RowId,
    pub payload: Vec<u8>,
    pub statement: Vec<u8>,
    /// False where a rule of the gate's door answered the put, so the node never held it.
    pub taken: bool,
    /// Whether the node's own door answered the put with this row.
    pub seated: bool,
}

/// How the gate's door answers the put of a named record.
#[derive(Clone)]
pub enum Rule {
    Error(String),
    Pending,
    Other,
    /// A row, with an id that is not the statement's.
    Row,
}

/// The gate's door: the node's own, but for the puts a script names, with a count that stops a round.
pub struct GateDoor<'a> {
    engine: &'a Engine,
    rules: Vec<(String, Rule)>,
    stop_after: Option<usize>,
    stop: &'a AtomicBool,
    made: AtomicUsize,
    log: Mutex<Vec<Row>>,
}

impl<'a> GateDoor<'a> {
    pub fn new(
        engine: &'a Engine,
        rules: Vec<(String, Rule)>,
        stop_after: Option<usize>,
        stop: &'a AtomicBool,
    ) -> Self {
        if stop_after == Some(0) {
            stop.store(true, Ordering::SeqCst);
        }
        GateDoor { engine, rules, stop_after, stop, made: AtomicUsize::new(0), log: Mutex::new(vec![]) }
    }

    /// Every row handed to the put, in order.
    pub fn handed(&self) -> Vec<Row> {
        self.log.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

#[async_trait::async_trait]
impl Door for GateDoor<'_> {
    async fn sign(&self, draft: &Draft) -> Result<Vec<u8>, String> {
        self.engine.sign_draft(draft).await.map_err(words)
    }

    async fn put(&self, statement: &[u8]) -> Result<Put, String> {
        let id = RowId::of_statement(statement).ok_or("the gate's door was handed no row statement")?;
        let payload = cbor::payload_of(statement).ok_or("the gate's door could not read the statement")?;
        let record = cbor::read(&payload).and_then(|p| p.get("record").and_then(Cbor::text).map(str::to_owned));
        let rule = self.rules.iter().find(|(named, _)| Some(named) == record.as_ref()).map(|(_, rule)| rule.clone());
        let mut row = Row { id, payload, statement: statement.to_vec(), taken: rule.is_none(), seated: false };
        let answer = match rule {
            Some(Rule::Error(text)) => Err(text),
            Some(Rule::Pending) => Ok(Put::Pending),
            Some(Rule::Other) => Ok(Put::Other),
            Some(Rule::Row) => Ok(Put::Row(RowId([0x07; 32]))),
            None => {
                let answer = match self.engine.put_edition2_statement(statement, None).await {
                    Ok(StatementOutcome::Row { row_id, .. }) => Ok(Put::Row(row_id)),
                    Ok(StatementOutcome::Pending { .. }) => Ok(Put::Pending),
                    Ok(_) => Ok(Put::Other),
                    Err(e) => Err(e.to_string()),
                };
                row.seated = answer == Ok(Put::Row(id));
                let made = self.made.fetch_add(1, Ordering::SeqCst) + 1;
                if self.stop_after.is_some_and(|n| made >= n) {
                    self.stop.store(true, Ordering::SeqCst);
                }
                answer
            }
        };
        self.log.lock().unwrap_or_else(PoisonError::into_inner).push(row);
        answer
    }
}

/// One node of a script.
pub struct Node {
    pub name: String,
    pub key: Arc<Key>,
    pub owner: Option<u8>,
    /// The node's home, with every link resolved.
    pub home: PathBuf,
    pub module: Option<Module>,
    pub face: Arc<Face>,
    /// Every key record put through its door, in order.
    pub key_records: Vec<Vec<u8>>,
    /// Every study row put through its door, in the order of its first put.
    pub study_rows: Vec<RowId>,
}

impl Node {
    pub fn engine(&self) -> &Engine {
        &self.key.engine
    }

    pub fn dir(&self) -> Arc<dyn FederationDirectory> {
        self.key.engine.federation_directory()
    }

    /// A key record put through the node's door.
    pub async fn learn(&mut self, record: &[u8]) -> Result<(), String> {
        self.key.engine.put_edition2_statement(record, None).await.map_err(words)?;
        if !self.key_records.iter().any(|held| held == record) {
            self.key_records.push(record.to_vec());
        }
        Ok(())
    }

    /// A study row's statement put through the node's door. An answer that is no error is enough: a row whose
    /// signer the node does not know is kept and waits.
    pub async fn take(&mut self, row: &Row) -> Result<StatementOutcome, String> {
        let answer = self.key.engine.put_edition2_statement(&row.statement, None).await.map_err(words)?;
        if !self.study_rows.contains(&row.id) {
            self.study_rows.push(row.id);
        }
        Ok(answer)
    }

    /// The files the module writes as they are now, in the order of `FILES`, with the home's path written back as
    /// `{home}`. None where a file is not there. The first three are brief 2's (its 4.9). The fourth is brief 3's
    /// (`design/briefs/WORDS.md`, 4.8), and only a script of its `spec` is held to it.
    pub fn files(&self) -> [Option<String>; 4] {
        let home = self.home.to_string_lossy().into_owned();
        FILES.map(|name| {
            std::fs::read(self.home.join("study").join(name))
                .ok()
                .map(|bytes| String::from_utf8_lossy(&bytes).replace(&home, "{home}"))
        })
    }
}

/// Whether a row signed by hand has an entry of `evidence_refs` given as `{"cbor": HEX}`.
fn has_cbor_entry(row: &Json) -> bool {
    row["evidence_refs"].as_array().is_some_and(|entries| entries.iter().any(|entry| entry.get("cbor").is_some()))
}

/// The files of a node's `study` folder that a pin holds: three for a script of brief 2, four for one of brief 3.
pub const FILES: [&str; 4] = ["records.jsonl", "report.json", "wanted.jsonl", "words.jsonl"];
/// The `spec` of a `scripts.json` whose pins hold the fourth file.
pub const WORDS_PINS: &str = "ciris/study-words-pins/0";

/// How many of `FILES` the pins of a `scripts.json` hold, by its `spec`.
pub fn files_held(spec: Option<&str>) -> usize {
    if spec == Some(WORDS_PINS) {
        4
    } else {
        3
    }
}

/// A folder copied, a link followed and never copied as a link.
pub fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(words)?;
    let mut entries: Vec<PathBuf> = std::fs::read_dir(from)
        .map_err(|e| format!("{}: {e}", from.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for entry in entries {
        let Some(name) = entry.file_name() else { continue };
        if std::fs::metadata(&entry).map_err(words)?.is_dir() {
            copy_folder(&entry, &to.join(name))?;
        } else {
            std::fs::copy(&entry, to.join(name)).map_err(|e| format!("{}: {e}", entry.display()))?;
        }
    }
    Ok(())
}

/// The owner's word that a node is theirs: drafted at the node, signed by the owner, and submitted at the node.
async fn bind(node: &Key, owner: &Key, at: u64) -> Result<(), String> {
    let (Some(node_iss), Some((owner_kid, owner_iss))) = (node.iss(), owner.pen.as_ref()) else {
        return Err("a binding needs a node and an owner that each have an identity".into());
    };
    let scopes = ["infra:serve".to_owned()];
    let draft = node
        .engine
        .owner_binding_draft(node_iss, &scopes, owner_iss, &hex(owner_kid), &BindingScope::Federation, None, at)
        .await
        .map_err(words)?;
    let statement = owner.engine.sign_draft(&draft).await.map_err(words)?;
    match node.engine.submit_owner_binding(&statement).await.map_err(words)? {
        VoiceOutcome::Seated { .. } => Ok(()),
        other => Err(format!("the owner binding is not seated: {other:?}")),
    }
}

/// A row reference, as `PINS_SHAPE.md` has a row signed by hand name a row: the gate's own, and not the module's.
fn row_ref(id: &RowId) -> Value {
    Value::Array(vec![Value::Uint(2), Value::Array(vec![Value::Nint(15), Value::Bytes(id.0.to_vec())])])
}

/// What one call of a script did, as the gate saw it.
#[derive(Default)]
pub struct Seen {
    /// The rows signed in the call, in order.
    pub signed: Vec<Row>,
    /// For a round: the node it was made on.
    pub round_on: Option<usize>,
    pub carried: Option<Vec<String>>,
    pub read: Option<String>,
    /// For a request: the status, the content type and the body, and the node it was made to.
    pub got: Option<(u16, Option<String>, Vec<u8>)>,
    pub got_on: Option<usize>,
    /// For a `sign` and a `put`: what each node's door answered, in the door's own words, for `--show`.
    pub door: Vec<String>,
}

/// The nodes of one script, and what was signed in it.
pub struct World {
    pub nodes: Vec<Node>,
    keys: BTreeMap<u8, Arc<Key>>,
    /// The key record of each loose key, made when first asked for.
    loose: BTreeMap<u8, Vec<u8>>,
    /// The rows signed in each call, by the call's place in the script.
    pub rows: Vec<Vec<Row>>,
    /// What each door answered in the call being made.
    answered: Vec<String>,
    schema: Schema,
}

impl World {
    /// The nodes of a script, as they are when it begins: each holds its own key record, its owner's, and its own
    /// owner binding, and the same of every other node of the script.
    pub async fn begin(script: &Json, stores: &Path, homes: &Path) -> Result<World, String> {
        World::build(script, stores, homes, "sqlite::memory:", None, true).await
    }

    /// The one node of the cost: made as `begin` makes a node, but with its store in one file and its home given.
    /// Where `first` is false the file is one an earlier process left, and it holds the records and the binding.
    pub async fn in_file(script: &Json, home: &Path, dsn: &str, first: bool) -> Result<World, String> {
        World::build(script, home, home, dsn, Some(home), first).await
    }

    async fn build(
        script: &Json,
        stores: &Path,
        homes: &Path,
        dsn: &str,
        given: Option<&Path>,
        setup: bool,
    ) -> Result<World, String> {
        let schema = Schema::format()?;
        let mut world = World {
            nodes: vec![],
            keys: BTreeMap::new(),
            loose: BTreeMap::new(),
            rows: vec![],
            answered: vec![],
            schema,
        };
        let seed_of = |v: &Json| v.as_u64().and_then(|n| u8::try_from(n).ok());
        for (n, node) in script["nodes"].as_array().ok_or("a script has no nodes")?.iter().enumerate() {
            let name = node["name"].as_str().ok_or("a node has no name")?.to_owned();
            let seed = seed_of(&node["key"]).ok_or("a node has no key")?;
            let composite = node.get("composite").and_then(Json::as_bool).unwrap_or(true);
            let key = Arc::new(Key::make(seed, composite, dsn).await?);
            let owner = seed_of(&node["owner"]);
            if let Some(owner) = owner {
                if let std::collections::btree_map::Entry::Vacant(none) = world.keys.entry(owner) {
                    none.insert(Arc::new(Key::make(owner, true, "sqlite::memory:").await?));
                }
            }
            let home = given.map_or(homes.join(format!("{n}-{name}")), Path::to_path_buf);
            std::fs::create_dir_all(&home).map_err(words)?;
            if let Some(from) = node["home"].as_str() {
                copy_folder(&stores.join(from), &home)?;
            }
            let home = std::fs::canonicalize(&home).map_err(words)?;
            let face = Arc::new(Face::default());
            world.nodes.push(Node {
                name,
                key,
                owner,
                home,
                module: None,
                face,
                key_records: vec![],
                study_rows: vec![],
            });
        }
        if !setup {
            return Ok(world);
        }
        // Each node alone: its own record, its owner's, and the binding.
        for i in 0..world.nodes.len() {
            if world.nodes[i].key.pen.is_some() {
                let record = world.nodes[i].key.record(true, T0).await?;
                world.nodes[i].learn(&record).await?;
            }
            if let Some(owner) = world.nodes[i].owner.and_then(|seed| world.keys.get(&seed).cloned()) {
                let record = owner.record(false, T0).await?;
                world.nodes[i].learn(&record).await?;
                bind(&world.nodes[i].key, &owner, T0 - 500).await?;
            }
        }
        // Then what each holds of itself, carried to every other.
        for from in 0..world.nodes.len() {
            let mut carried: Vec<Vec<u8>> = vec![];
            if let Some(owner) = world.nodes[from].owner.and_then(|seed| world.keys.get(&seed)) {
                let dir = world.nodes[from].dir();
                let mut ids = rows_by_signer(dir.as_ref(), owner.iss().unwrap_or_default()).await.map_err(words)?;
                ids.sort();
                for id in ids {
                    carried.extend(dir.edition2_voices(&id).await.map_err(words)?);
                }
            }
            let records = world.nodes[from].key_records.clone();
            for to in (0..world.nodes.len()).filter(|to| *to != from) {
                for record in &records {
                    world.nodes[to].learn(record).await?;
                }
                for statement in &carried {
                    world.nodes[to].key.engine.put_edition2_statement(statement, None).await.map_err(words)?;
                }
            }
        }
        Ok(world)
    }

    pub fn node(&self, name: &str) -> Result<usize, String> {
        self.nodes.iter().position(|n| n.name == name).ok_or(format!("no node {name}"))
    }

    /// Any key of the script: a node's, an owner's, or a loose one, which is made when first named.
    async fn key(&mut self, seed: u8) -> Result<Arc<Key>, String> {
        if let Some(node) = self.nodes.iter().find(|n| n.key.seed == seed) {
            return Ok(node.key.clone());
        }
        if let std::collections::btree_map::Entry::Vacant(none) = self.keys.entry(seed) {
            none.insert(Arc::new(Key::make(seed, true, "sqlite::memory:").await?));
        }
        Ok(self.keys[&seed].clone())
    }

    fn is_loose(&self, seed: u8) -> bool {
        !self.nodes.iter().any(|n| n.key.seed == seed || n.owner == Some(seed))
    }

    /// A row named in a script: `[C, I]`, or 64 hex digits given outright.
    pub fn row_id(&self, named: &Json) -> Result<RowId, String> {
        if let Some(text) = named.as_str() {
            return unhex32(text).map(RowId).ok_or(format!("no row id: {text}"));
        }
        Ok(self.row(named)?.id)
    }

    pub fn row(&self, named: &Json) -> Result<&Row, String> {
        let at = |i: usize| named.get(i).and_then(Json::as_u64).and_then(|n| usize::try_from(n).ok());
        let (Some(c), Some(i)) = (at(0), at(1)) else {
            return Err(format!("no row is named by {named}"));
        };
        self.rows.get(c).and_then(|rows| rows.get(i)).ok_or(format!("no row {i} was signed in call {c}"))
    }

    /// One call made, and what the gate saw of it.
    pub async fn call(&mut self, call: &Json) -> Result<Seen, String> {
        let mut seen = Seen::default();
        self.answered.clear();
        if let Some(name) = call["start"].as_str() {
            self.start(name, call["config_text"].as_str())?;
        } else if let Some(name) = call["round"].as_str() {
            let n = self.node(name)?;
            seen.signed = self.round(n, call).await?;
            seen.round_on = Some(n);
        } else if let Some(name) = call["edit"].as_str() {
            self.edit(name, call)?;
        } else if let Some(seed) = call["sign"].as_u64() {
            seen.signed = vec![self.sign(u8::try_from(seed).map_err(words)?, call).await?];
        } else if let Some(name) = call["put"].as_str() {
            let (n, row) = (self.node(name)?, self.row(&call["row"])?.clone());
            let answer = self.nodes[n].take(&row).await?;
            self.answered.push(format!("{name}: {answer:?}"));
        } else if let Some(name) = call["carry"].as_str() {
            let to = call["to"].as_str().ok_or("a carry names no second node")?;
            seen.carried = Some(self.carry(self.node(name)?, self.node(to)?).await?);
        } else if let Some(name) = call["refresh"].as_str() {
            let n = self.node(name)?;
            let node = &mut self.nodes[n];
            let module = node.module.as_mut().ok_or("the module was not started")?;
            module.refresh(&node.key.engine).await?;
        } else if let Some(name) = call["read"].as_str() {
            let view = match call["view"].as_str() {
                Some("node") => View::Node,
                Some("commons") => View::Commons,
                other => return Err(format!("no view {other:?}")),
            };
            let module = self.nodes[self.node(name)?].module.as_ref().ok_or("the module was not started")?;
            seen.read = Some(module.read_written(view));
        } else if let Some(name) = call["get"].as_str() {
            let mut path = String::new();
            for piece in call["path"].as_array().ok_or("a request has no path")? {
                match piece.as_str() {
                    Some(text) => path.push_str(text),
                    None => path.push_str(&hex(&self.row_id(&piece["row"])?.0)),
                }
            }
            let n = self.node(name)?;
            seen.got = Some(self.get(n, &path).await?);
            seen.got_on = Some(n);
        } else {
            return Err(format!("no such call: {call}"));
        }
        self.rows.push(seen.signed.clone());
        seen.door = std::mem::take(&mut self.answered);
        Ok(seen)
    }

    /// The module made anew on a node, with a configuration or with none.
    fn start(&mut self, name: &str, config_text: Option<&str>) -> Result<(), String> {
        let n = self.node(name)?;
        let node = &mut self.nodes[n];
        let file = node.home.join("study").join("stores.json");
        match config_text {
            Some(text) => {
                std::fs::create_dir_all(node.home.join("study")).map_err(words)?;
                std::fs::write(&file, text.replace("{home}", &node.home.to_string_lossy())).map_err(words)?;
            }
            None => {
                if file.exists() {
                    std::fs::remove_file(&file).map_err(words)?;
                }
            }
        }
        node.face = Arc::new(Face::default());
        node.module = Some(Module::start(&node.home, node.face.clone()));
        Ok(())
    }

    /// A round on a node whose clock gives T, with the gate's door.
    async fn round(&mut self, n: usize, call: &Json) -> Result<Vec<Row>, String> {
        let at = call["at"].as_u64().ok_or("a round has no instant")?;
        let mut rules = vec![];
        for rule in call.get("door").and_then(Json::as_array).map(Vec::as_slice).unwrap_or_default() {
            let record = rule["record"].as_str().ok_or("a rule names no record")?.to_owned();
            rules.push((
                record,
                match rule["answer"].as_str() {
                    Some("error") => Rule::Error(rule["text"].as_str().ok_or("an error has no text")?.to_owned()),
                    Some("pending") => Rule::Pending,
                    Some("other") => Rule::Other,
                    Some("row") => Rule::Row,
                    other => return Err(format!("no such answer: {other:?}")),
                },
            ));
        }
        let stop_after = call.get("stop_after").and_then(Json::as_u64).and_then(|n| usize::try_from(n).ok());
        let handed = match call.get("lines") {
            Some(lines) => Some(Handed {
                store: lines["store"].as_str().ok_or("lines name no store")?.to_owned(),
                text: lines["text"].as_str().ok_or("lines have no text")?.to_owned(),
            }),
            None => None,
        };
        let node = &mut self.nodes[n];
        let module = node.module.as_mut().ok_or("the module was not started")?;
        let stop = AtomicBool::new(false);
        let door = GateDoor::new(&node.key.engine, rules, stop_after, &stop);
        // The clock gives T to the first read, and another instant to a module that reads it again.
        let reads = AtomicUsize::new(0);
        let clock = move || at + READ_AGAIN * reads.fetch_add(1, Ordering::SeqCst) as u64;
        module.round(&node.key.engine, &door, &stop, &clock, handed.as_ref()).await;
        let handed = door.handed();
        for row in handed.iter().filter(|row| row.taken) {
            if !node.study_rows.contains(&row.id) {
                node.study_rows.push(row.id);
            }
        }
        Ok(handed)
    }

    /// Files of a folder changed, and a store's two row files made again where the call says so.
    fn edit(&mut self, name: &str, call: &Json) -> Result<(), String> {
        let home = self.nodes[self.node(name)?].home.clone();
        let folder = home.join(call["in"].as_str().ok_or("an edit names no folder")?);
        for put in call.get("put").and_then(Json::as_array).map(Vec::as_slice).unwrap_or_default() {
            let file = folder.join(put["path"].as_str().ok_or("a put names no path")?);
            let bytes = match (put["text"].as_str(), put["hex"].as_str()) {
                // `"home": true`: each `{home}` of the text is the node's home, as in a configuration
                // (`rust/node/pins-words/PINS_SHAPE.md`). For a `files.jsonl` that names a path from `/`.
                (Some(text), _) if put["home"].as_bool() == Some(true) => {
                    text.replace("{home}", &home.to_string_lossy()).into_bytes()
                }
                (Some(text), _) => text.as_bytes().to_vec(),
                (None, Some(text)) => unhex(text).ok_or("a put's hex is no hex")?,
                (None, None) => return Err("a put has no bytes".into()),
            };
            if let Some(above) = file.parent() {
                std::fs::create_dir_all(above).map_err(words)?;
            }
            std::fs::write(&file, bytes).map_err(|e| format!("{}: {e}", file.display()))?;
        }
        for path in call.get("remove").and_then(Json::as_array).map(Vec::as_slice).unwrap_or_default() {
            let file = folder.join(path.as_str().ok_or("a remove names no path")?);
            std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        }
        if call["rows"].as_bool() == Some(true) {
            let given = folder.to_string_lossy().into_owned();
            let mut store = Store::open(&given, &self.schema).map_err(words)?;
            store.make(&self.schema, None).map_err(words)?;
        }
        Ok(())
    }

    /// The payload of a row signed by hand: `author`, and one member for each the script gives.
    fn payload(&self, iss: &str, row: &Json) -> Result<Value, String> {
        let text = |s: &str| Value::Text(s.to_owned());
        let mut members = vec![(text("author"), text(iss))];
        let mut refs = vec![];
        for (name, given) in row.as_object().ok_or("a row signed by hand has no members")? {
            let value = match name.as_str() {
                "asserted_at" => Value::Uint(given.as_u64().ok_or("asserted_at is no instant")?),
                "cohort_scope" | "dimension" | "record" | "spec" => {
                    text(given.as_str().ok_or("a text member is no text")?)
                }
                "score" => Value::int(given.as_i64().ok_or("score is no integer")?),
                "evidence_refs" => {
                    let mut digests = vec![];
                    for digest in given.as_array().ok_or("evidence_refs is no list")? {
                        // `{"cbor": HEX}`: one CBOR item put in as it is, for an entry of another form
                        // (`rust/node/pins-words/PINS_SHAPE.md`).
                        if let Some(item) = digest.get("cbor") {
                            let bytes = item.as_str().and_then(unhex).ok_or("an entry's cbor is no hex")?;
                            let item = ciris_verify_core::cde::decode(&bytes).map_err(|e| {
                                format!("an entry's cbor is no item in the deterministic encoding: {e:?}")
                            })?;
                            digests.push(item);
                            continue;
                        }
                        let bytes = digest.as_str().and_then(unhex32).ok_or("a digest is not 64 hex digits")?;
                        digests.push(Value::Array(vec![Value::Nint(15), Value::Bytes(bytes.to_vec())]));
                    }
                    Value::Array(digests)
                }
                "cites" => {
                    let mut cited = vec![];
                    for named in given.as_array().ok_or("cites is no list")? {
                        cited.push(row_ref(&self.row_id(named)?));
                    }
                    cited.sort_by_key(ciris_verify_core::cde::encode);
                    refs.push((text("also"), sorted_map(vec![(text("cites"), Value::Array(cited))])));
                    continue;
                }
                "prev" | "target" => {
                    refs.push((text(name), row_ref(&self.row_id(given)?)));
                    continue;
                }
                other => return Err(format!("a row signed by hand has no member {other}")),
            };
            members.push((text(name), value));
        }
        if !refs.is_empty() {
            members.push((text("refs"), sorted_map(refs)));
        }
        Ok(sorted_map(members))
    }

    /// A statement signed by hand with a key, and put through the door of each node named.
    async fn sign(&mut self, seed: u8, call: &Json) -> Result<Row, String> {
        let key = self.key(seed).await?;
        let (kid, iss) = key.pen.clone().ok_or("a key that signs by hand has both halves")?;
        let payload = self.payload(&iss, &call["row"])?;
        let (kind, family) = (call["type"].as_str().ok_or("no type")?, call["family"].as_str().ok_or("no family")?);
        // The row's `sub`: the one the call gives, and otherwise the row's `record` (`PINS_SHAPE.md`).
        let sub = match call.get("sub") {
            Some(given) => given.as_str().ok_or("sub is no text")?,
            None => call["row"]["record"].as_str().ok_or("a row signed by hand has neither a sub nor a record")?,
        };
        let draft = match draft_row(&kid, &iss, sub, kind, family, &payload) {
            Ok(draft) => draft,
            // The store's drafting asks the door's own check of a payload before it signs. A row with an entry
            // given as CBOR is signed all the same, so that the door answers and not the drafting: its header is
            // the one of the same row without those entries, which names nothing of the payload but its times.
            Err(_) if has_cbor_entry(&call["row"]) => {
                let mut plain = call["row"].clone();
                if let Some(entries) = plain.get_mut("evidence_refs").and_then(Json::as_array_mut) {
                    entries.retain(|entry| entry.get("cbor").is_none());
                }
                let header = draft_row(&kid, &iss, sub, kind, family, &self.payload(&iss, &plain)?)
                    .map_err(|e| format!("the draft is refused: {e:?}"))?
                    .protected;
                let payload = ciris_verify_core::cde::encode(&payload);
                let sig_structure = ciris_verify_core::edition2::sig_structure(&header, &payload);
                Draft { protected: header, payload, sig_structure }
            }
            Err(e) => return Err(format!("the draft is refused: {e:?}")),
        };
        let statement = key.engine.sign_draft(&draft).await.map_err(words)?;
        let id = RowId::of_statement(&statement).ok_or("a statement signed by hand is no row's")?;
        let payload = cbor::payload_of(&statement).ok_or("a statement signed by hand could not be read")?;
        let row = Row { id, payload, statement, taken: true, seated: false };
        let known = call.get("known").and_then(Json::as_bool).unwrap_or(true);
        for name in call["to"].as_array().ok_or("a sign names no nodes")? {
            let n = self.node(name.as_str().ok_or("a node's name is no text")?)?;
            if known && self.is_loose(seed) {
                if let std::collections::btree_map::Entry::Vacant(none) = self.loose.entry(seed) {
                    none.insert(key.record(false, T0).await?);
                }
                let record = self.loose[&seed].clone();
                self.nodes[n].learn(&record).await?;
            }
            let answer =
                self.nodes[n].take(&row).await.map_err(|e| format!("the door of {name} refused the row: {e}"))?;
            self.answered.push(format!("{}: {answer:?}", self.nodes[n].name));
        }
        Ok(row)
    }

    /// What one node holds carried to another: its key records, and then every study row it says the other may
    /// receive, in the order they were put. The ids of those rows.
    async fn carry(&mut self, from: usize, to: usize) -> Result<Vec<String>, String> {
        for record in self.nodes[from].key_records.clone() {
            self.nodes[to].learn(&record).await?;
        }
        let peer = self.nodes[to].key.iss().ok_or("the second node has no identity")?.to_owned();
        let dir = self.nodes[from].dir();
        let mut carried = vec![];
        for id in self.nodes[from].study_rows.clone() {
            if !matches!(may_receive(dir.as_ref(), &id, &peer).await.map_err(words)?, MayReceive::Yes) {
                continue;
            }
            for statement in dir.edition2_voices(&id).await.map_err(words)? {
                self.nodes[to].key.engine.put_edition2_statement(&statement, None).await.map_err(words)?;
            }
            if !self.nodes[to].study_rows.contains(&id) {
                self.nodes[to].study_rows.push(id);
            }
            carried.push(hex(&id.0));
        }
        Ok(carried)
    }

    /// A request to a node's routes, through the router and with no socket.
    pub async fn get(&self, n: usize, path: &str) -> Result<(u16, Option<String>, Vec<u8>), String> {
        let node = &self.nodes[n];
        let request = axum::http::Request::builder().uri(path).body(axum::body::Body::empty()).map_err(words)?;
        let response = http::router(node.face.clone(), node.dir()).oneshot(request).await.map_err(words)?;
        let status = response.status().as_u16();
        let kind =
            response.headers().get(axum::http::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(str::to_owned);
        let body = response.into_body().collect().await.map_err(words)?.to_bytes().to_vec();
        Ok((status, kind, body))
    }
}
