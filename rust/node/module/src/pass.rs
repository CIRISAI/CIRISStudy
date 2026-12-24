//! A round and a pass, and the files written: `design/briefs/NODE.md`, 4.4, 4.9 and 4.10.
//!
//! A round passes over each store the configuration names, in an order in which a store comes after the stores it
//! stands on. A pass plans every line before anything is signed, and then signs the lines that need a row, each
//! after the rows it cites. Nothing is signed before step 5 of a pass, and a refusal before it leaves the node as it
//! was.

use crate::bytes::{self, Listing};
use crate::json::{self, Json};
use crate::persist::ask::accord_root::owner_of;
use crate::persist::ask::seats::Reader;
use crate::persist::federation::edition2::emit::{draft_row, Draft};
use crate::persist::federation::edition2::ingest::StatementOutcome;
use crate::persist::federation::edition2::names::RowId;
use crate::persist::federation::edition2::produce::signer_identity;
use crate::persist::present::k5::study::{Act, Answer};
use crate::persist::Engine;
use crate::read::{self, Seen, View};
use crate::row::{self, Entry, Line};
use crate::words;
use crate::{Config, Configured, Module, Place, StoreConf, SPEC};
use ciris_study::schema::Schema;
use ciris_study::store::Store;
use ciris_verify_core::cde::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// What the door answers a put.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Put {
    /// A row, with its id.
    Row(RowId),
    Pending,
    Other,
}

/// What the module signs and puts through. An error is its own text.
#[async_trait::async_trait]
pub trait Door: Send + Sync {
    async fn sign(&self, draft: &Draft) -> Result<Vec<u8>, String>;
    async fn put(&self, statement: &[u8]) -> Result<Put, String>;
}

/// The node's own door: its engine signs with the node's key and puts through the statement door.
#[async_trait::async_trait]
impl Door for Engine {
    async fn sign(&self, draft: &Draft) -> Result<Vec<u8>, String> {
        self.sign_draft(draft).await.map_err(|e| e.to_string())
    }

    async fn put(&self, statement: &[u8]) -> Result<Put, String> {
        match self.put_edition2_statement(statement, None).await {
            Ok(StatementOutcome::Row { row_id, .. }) => Ok(Put::Row(row_id)),
            Ok(StatementOutcome::Pending { .. }) => Ok(Put::Pending),
            Ok(_) => Ok(Put::Other),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// The `kid` and `iss` the node signs with: what `signer_identity` gives for the engine's composite signer. None
/// where the node has no such key.
pub async fn identity(engine: &Engine) -> Option<([u8; 32], String)> {
    let signer = engine.composite_signer("ciris_study_node").ok()?;
    signer_identity(signer).await.ok()
}

/// A refusal: its code and its words (4.10). Words that are none are an empty text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: String,
    pub words: String,
}

impl Refused {
    pub fn new(code: &str, words: &str) -> Refused {
        Refused { code: code.to_owned(), words: words.to_owned() }
    }

    fn json(&self) -> Json {
        Json::obj([("code", Json::text(self.code.as_str())), ("words", Json::text(self.words.as_str()))])
    }
}

/// What a round did with one store: a member of the report's `stores` (4.9).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreReport {
    pub path: String,
    pub place: &'static str,
    /// The counts of record files, of lines made and of waiting lines made. None where the store did not pass step 2.
    pub counts: Option<[usize; 3]>,
    pub refused: Option<Refused>,
    pub stopped_at: Option<String>,
    pub signed: Vec<String>,
    pub followed: Vec<String>,
    pub unchanged: usize,
    pub ended: Vec<String>,
    pub split: Vec<String>,
    pub unsettled: Vec<String>,
    pub not_held: Vec<String>,
    pub cites_unsigned: Vec<String>,
}

impl StoreReport {
    /// A store that is not passed: no counts, no refusal, and every list empty.
    fn of(store: &StoreConf) -> StoreReport {
        StoreReport { path: store.written.clone(), place: store.place.word(), ..StoreReport::default() }
    }

    fn json(&self) -> Json {
        let count = |i: usize| self.counts.map_or(Json::Null, |c| Json::count(c[i]));
        Json::obj([
            ("cites_unsigned", Json::texts(&self.cites_unsigned)),
            ("ended", Json::texts(&self.ended)),
            ("followed", Json::texts(&self.followed)),
            ("lines", count(1)),
            ("not_held", Json::texts(&self.not_held)),
            ("path", Json::text(self.path.as_str())),
            ("place", Json::text(self.place)),
            ("records", count(0)),
            ("refused", self.refused.as_ref().map_or(Json::Null, Refused::json)),
            ("signed", Json::texts(&self.signed)),
            ("split", Json::texts(&self.split)),
            ("stopped_at", Json::text_or_null(self.stopped_at.as_deref())),
            ("unchanged", Json::count(self.unchanged)),
            ("unsettled", Json::texts(&self.unsettled)),
            ("waiting", count(2)),
        ])
    }
}

/// What the last round gave, kept for the report outside a round.
#[derive(Clone, Debug, Default)]
pub struct Last {
    /// Whether the module has made a round that wrote its files.
    pub made: bool,
    /// The T of the last round that reached step 3.
    pub at: Option<u64>,
    pub refused: Option<Refused>,
    pub stopped: bool,
    pub stores: Vec<StoreReport>,
    /// Each `dimension` and `record` the node's own key has an entry for and no line of a store has.
    pub gone: Option<Vec<(String, String)>>,
    /// The text of `wanted.jsonl`.
    pub wanted: String,
}

/// The text of a `rows.jsonl` that the gate hands a round, in place of the lines a named store makes (4.4).
#[derive(Clone, Debug)]
pub struct Handed {
    /// The store's path, as the configuration writes it.
    pub store: String,
    pub text: String,
}

/// What step 4 of a pass decides for one line.
enum Decided {
    Unsettled,
    Ended,
    Split,
    /// The head says what the line says, and is the line's row.
    Unchanged(RowId),
    /// The digests the line lacks.
    NotHeld(Vec<[u8; 32]>),
    CitesUnsigned,
    /// To be signed: the row it follows, and the row of each record it cites.
    Sign {
        prev: Option<RowId>,
        cites: Vec<Cite>,
    },
}

/// The row of a cited record: one held already, or the one a line above will be signed as.
enum Cite {
    Row(RowId),
    Line(usize),
}

/// How a store's pass ended, for the stores that stand on it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Passed {
    No,
    Yes { refused: bool, stopped: bool },
}

/// What a round keeps from pass to pass.
struct Round<'a> {
    config: &'a Config,
    kid: [u8; 32],
    iss: &'a str,
    at: u64,
    door: &'a dyn Door,
    stop: &'a AtomicBool,
    handed: Option<&'a Handed>,
    /// The format's own schema, or the words of the crate of brief 1 where it cannot make it.
    schema: &'a Result<Schema, String>,
    /// For each store, the configured stores it stands on.
    stands: Vec<Vec<usize>>,
    passed: Vec<Passed>,
    reports: Vec<StoreReport>,
    /// The records of the lines of every store that reached step 3.
    records: HashSet<String>,
    /// The row of each line that has one, by its record, in the stores passed so far.
    rows: HashMap<String, RowId>,
    /// The `dimension` and `record` of every line of a store that reached step 4.
    lines: BTreeSet<(String, String)>,
    reached_4: Vec<bool>,
    listings: Vec<Option<Listing>>,
    /// Each digest a line `not_held` lacked, with the first store in the configuration's order that has such a line.
    wanted: BTreeMap<[u8; 32], usize>,
    stopped: bool,
}

/// The configured stores a store stands on, by its `also.json`, and whether step 4 of a round refuses the store:
/// the file is unreadable, is no list of texts, or has an entry that names no configured store.
fn standing(config: &Config, i: usize) -> (Vec<usize>, bool) {
    let folder = &config.stores[i].folder;
    let bytes = match std::fs::read(folder.join("also.json")) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (vec![], false),
        Err(_) => return (vec![], true),
    };
    let value = ciris_study::json::read(&bytes);
    let Some(list) = value.as_ref().and_then(|v| v.as_list()) else {
        return (vec![], true);
    };
    if list.iter().any(|entry| entry.as_str().is_none()) {
        return (vec![], true);
    }
    let mut on: Vec<usize> = vec![];
    let mut refused = false;
    for entry in list.iter().filter_map(|entry| entry.as_str()) {
        let named = std::fs::canonicalize(folder.join(entry)).ok();
        match named.and_then(|named| config.stores.iter().position(|s| s.folder == named)) {
            Some(j) if !on.contains(&j) => on.push(j),
            Some(_) => {}
            None => refused = true,
        }
    }
    (on, refused)
}

/// Whether the head says what the line says (4.4, step 4.4): it is a plain row; its payload's `score`, `spec` and
/// `evidence_refs` are the line's; every row it cites has an entry signed by the node; and the records of those
/// entries, in bytewise order, are the list of records the line cites.
fn says(head: &Entry, line: &Line, seen: &Seen<'_>, iss: &str) -> bool {
    let payload = head.payload.as_ref();
    if head.act != Act::Plain {
        return false;
    }
    if payload.and_then(|p| p.get_text("score")).and_then(Value::as_i64) != Some(line.score) {
        return false;
    }
    if row::text_of(payload, "spec").as_deref() != Some(line.spec.as_str()) {
        return false;
    }
    if row::digests_of(payload).as_deref() != Some(line.evidence.as_slice()) {
        return false;
    }
    let mut records: Vec<String> = vec![];
    for cited in head.cites() {
        match seen.entries.get(cited) {
            Some(entry) if entry.signer == iss => match &entry.record {
                Some(record) => records.push(record.clone()),
                None => return false,
            },
            _ => return false,
        }
    }
    records.sort();
    records == line.cites
}

/// A store refused: its report as it stands, with the refusal.
fn refuse(round: &mut Round<'_>, i: usize, mut report: StoreReport, code: &str, words: &str) {
    report.refused = Some(Refused::new(code, words));
    round.passed[i] = Passed::Yes { refused: true, stopped: false };
    round.reports[i] = report;
}

fn count_lines(text: &str) -> usize {
    text.split('\n').filter(|l| !l.is_empty()).count()
}

/// A file written under another name in its folder and then moved into place. Where `only_if_differs`, it is left
/// alone when its bytes are already these.
fn write_file(folder: &Path, name: &str, text: &str, only_if_differs: bool) {
    let file = folder.join(name);
    if only_if_differs && std::fs::read(&file).ok().as_deref() == Some(text.as_bytes()) {
        return;
    }
    let other = folder.join(format!("{name}.new"));
    if let Err(e) = std::fs::write(&other, text).and_then(|()| std::fs::rename(&other, &file)) {
        tracing::warn!(file = %file.display(), "study: a file could not be written: {e}");
    }
}

impl Module {
    /// What is held brought up to date (4.6), with the node's `iss` and what the routes answer from.
    async fn bring_up_to_date(&mut self, engine: &Engine) -> Result<(), String> {
        let dir = engine.federation_directory();
        self.held.bring_up_to_date(dir.as_ref()).await?;
        self.iss = identity(engine).await.map(|(_, iss)| iss);
        self.face.show(crate::http::Snapshot::of(&self.held, self.iss.clone()));
        Ok(())
    }

    /// What is held brought up to date outside a round. Once the module has made a round, the report and the read
    /// are written again where their bytes would differ.
    pub async fn refresh(&mut self, engine: &Engine) -> Result<(), String> {
        self.bring_up_to_date(engine).await?;
        if self.last.made {
            self.write_files(true);
        }
        Ok(())
    }

    /// The read of a view, written (4.7).
    pub fn read_written(&self, view: View) -> String {
        read::written(&read::read(&read::see(&self.held, view)))
    }

    /// `report.json` (4.9), as one value.
    pub fn report(&self) -> Json {
        let seen = read::see(&self.held, View::Node);
        let mut signers: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for entry in self.held.entries.values() {
            let counts = signers.entry(entry.signer.as_str()).or_default();
            counts.0 += 1;
            if seen.concluded.contains(&entry.id) {
                counts.1 += 1;
            }
        }
        let signers = signers.into_iter().map(|(iss, (rows, concluded))| {
            Json::obj([("concluded", Json::count(concluded)), ("iss", Json::text(iss)), ("rows", Json::count(rows))])
        });
        let gone = self.last.gone.as_ref().map_or(Json::Null, |gone| {
            let pair = |(dimension, record): &(String, String)| {
                Json::obj([("dimension", Json::text(dimension.as_str())), ("record", Json::text(record.as_str()))])
            };
            Json::List(gone.iter().map(pair).collect())
        });
        Json::obj([
            ("at", self.last.at.map_or(Json::Null, |at| Json::Int(i128::from(at)))),
            ("gone", gone),
            ("iss", Json::text_or_null(self.iss.as_deref())),
            ("names_no_entry", Json::count(self.held.names_no_entry())),
            ("refused", self.last.refused.as_ref().map_or(Json::Null, Refused::json)),
            ("signers", Json::List(signers.collect())),
            ("spec", Json::text(SPEC)),
            ("stopped", Json::Bool(self.last.stopped)),
            ("stores", Json::List(self.last.stores.iter().map(StoreReport::json).collect())),
            ("unread", Json::count(self.held.unread)),
        ])
    }

    /// The files of 4.9, and `words.jsonl` (`design/briefs/WORDS.md`, 4.8), written in the node's `study` folder. At
    /// the end of a round all four are written. Outside a round the report, the read and the words are written
    /// where their bytes differ, and `wanted.jsonl` stays.
    fn write_files(&self, outside_a_round: bool) {
        let config = match &self.configured {
            Configured::NoFile => return,
            Configured::Refused(_) => None,
            Configured::Is(config) => Some(config),
        };
        let folder = self.home.join("study");
        let seen = read::see(&self.held, View::Node);
        let answers = read::read(&seen);
        write_file(&folder, "report.json", &json::line(&self.report()), outside_a_round);
        write_file(&folder, "records.jsonl", &read::written(&answers), outside_a_round);
        write_file(&folder, "words.jsonl", &words::written(config, &seen, &answers), outside_a_round);
        if !outside_a_round {
            write_file(&folder, "wanted.jsonl", &self.last.wanted, false);
        }
    }

    /// The last step of a round: what it gave is kept, and the files are written.
    fn end(
        &mut self,
        refused: Option<Refused>,
        stopped: bool,
        stores: Vec<StoreReport>,
        gone: Option<Vec<(String, String)>>,
        wanted: String,
    ) {
        self.last = Last { made: true, at: self.last.at, refused, stopped, stores, gone, wanted };
        self.face.show(crate::http::Snapshot::of(&self.held, self.iss.clone()));
        self.write_files(false);
    }

    /// One round (4.4). `clock` is read once, at step 3, for T. `stop` is asked before each row is signed. `handed`
    /// is from the gate alone.
    pub async fn round(
        &mut self,
        engine: &Engine,
        door: &dyn Door,
        stop: &AtomicBool,
        clock: &(dyn Fn() -> u64 + Send + Sync),
        handed: Option<&Handed>,
    ) {
        // Step 1.
        let listed = self.bring_up_to_date(engine).await;
        let config = match self.configured.clone() {
            Configured::NoFile => return,
            Configured::Refused(word) => {
                self.end(Some(Refused::new("study_config", word)), false, vec![], None, String::new());
                return;
            }
            Configured::Is(config) => config,
        };
        let not_passed: Vec<StoreReport> = config.stores.iter().map(StoreReport::of).collect();
        if let Err(words) = listed {
            tracing::warn!("study: what is held could not be read: {words}");
            self.end(Some(Refused::new("study_held", "")), false, not_passed, None, String::new());
            return;
        }
        // Step 2.
        let Some((kid, iss)) = identity(engine).await else {
            self.end(Some(Refused::new("study_key", "")), false, not_passed, None, String::new());
            return;
        };
        let dir = engine.federation_directory();
        let owned =
            matches!(owner_of(dir.as_ref(), &iss, Reader::Everyone).await, Ok(reading) if reading.owner.is_some());
        if !owned {
            self.end(Some(Refused::new("study_no_owner", "")), false, not_passed, None, String::new());
            return;
        }
        // Step 3.
        let at = clock();
        self.last.at = Some(at);
        // Step 4.
        let schema = Schema::format();
        let n = config.stores.len();
        let mut round = Round {
            config: &config,
            kid,
            iss: &iss,
            at,
            door,
            stop,
            handed,
            schema: &schema,
            stands: vec![vec![]; n],
            passed: vec![Passed::No; n],
            reports: not_passed,
            records: HashSet::new(),
            rows: HashMap::new(),
            lines: BTreeSet::new(),
            reached_4: vec![false; n],
            listings: (0..n).map(|_| None).collect(),
            wanted: BTreeMap::new(),
            stopped: false,
        };
        for i in 0..n {
            let (on, refused) = standing(&config, i);
            round.stands[i] = on;
            if refused {
                round.reports[i].refused = Some(Refused::new("study_stands", "also"));
            }
        }
        // Step 5.
        let mut order: Vec<usize> = vec![];
        while let Some(next) =
            (0..n).find(|i| !order.contains(i) && round.stands[*i].iter().all(|on| order.contains(on)))
        {
            order.push(next);
        }
        for i in (0..n).filter(|i| !order.contains(i)) {
            if round.reports[i].refused.is_none() {
                round.reports[i].refused = Some(Refused::new("study_stands", "ring"));
            }
        }
        // Step 6.
        for i in order {
            if round.reports[i].refused.is_none() && !round.stopped {
                self.pass(engine, &mut round, i).await;
            }
        }
        // Step 7.
        let gone = round.reached_4.iter().all(|reached| *reached).then(|| {
            let mut gone: BTreeSet<(String, String)> = BTreeSet::new();
            for entry in self.held.entries.values().filter(|e| e.signer == iss) {
                if let Some(record) = &entry.record {
                    let pair = (entry.dimension.clone(), record.clone());
                    if !round.lines.contains(&pair) {
                        gone.insert(pair);
                    }
                }
            }
            gone.into_iter().collect()
        });
        let mut wanted = String::new();
        for (digest, store) in &round.wanted {
            let listed = round.listings[*store].as_ref().and_then(|listing| listing.of(digest));
            let member = |text: Option<&String>| Json::text_or_null(text.map(String::as_str));
            wanted.push_str(&json::line(&Json::obj([
                ("at", member(listed.and_then(|l| l.at.as_ref()))),
                ("commit", member(listed.and_then(|l| l.commit.as_ref()))),
                ("digest", Json::text(row::digest_text(digest))),
                ("repo", member(listed.and_then(|l| l.repo.as_ref()))),
                ("store", Json::text(config.stores[*store].written.as_str())),
            ])));
        }
        let (stopped, reports) = (round.stopped, round.reports);
        self.end(None, stopped, reports, gone, wanted);
    }

    /// A pass over the store `i` (4.4).
    async fn pass(&mut self, engine: &Engine, round: &mut Round<'_>, i: usize) {
        let (config, iss, at) = (round.config, round.iss, round.at);
        let store = &config.stores[i];
        let place = store.place;
        let mut report = StoreReport::of(store);
        // Step 1.
        let on = round.stands[i].clone();
        if place == Place::Federation && on.iter().any(|j| config.stores[*j].place == Place::Own) {
            return refuse(round, i, report, "study_stands", "wider");
        }
        if on.iter().any(|j| round.passed[*j] != Passed::Yes { refused: false, stopped: false }) {
            return refuse(round, i, report, "study_stands", "refused");
        }
        // Step 2. A refusal of the crate's is given by its text up to its first `:`, and its whole words are logged.
        let given = store.folder.to_string_lossy().into_owned();
        let crate_refuses = |words: &str| {
            tracing::warn!(store = %given, "study: the store is refused: {words}");
            words.split(':').next().unwrap_or_default().to_owned()
        };
        let schema = match round.schema {
            Ok(schema) => schema,
            Err(words) => return refuse(round, i, report, "study_store", &crate_refuses(words)),
        };
        let mut opened = match Store::open(&given, schema) {
            Ok(opened) => opened,
            Err(refusal) => return refuse(round, i, report, "study_store", &crate_refuses(&refusal.0)),
        };
        let (rows_text, waiting_text) = match opened.made(schema) {
            Ok(texts) => texts,
            Err(refusal) => return refuse(round, i, report, "study_store", &crate_refuses(&refusal.0)),
        };
        let faults = opened.check();
        if !faults.is_empty() {
            tracing::warn!(store = %given, "study: the store's check finds: {}", faults.join("; "));
            return refuse(round, i, report, "study_store", "check");
        }
        let on_disk = |name: &str| std::fs::read(store.folder.join(name)).unwrap_or_default();
        if on_disk("rows.jsonl") != rows_text.as_bytes() || on_disk("waiting.jsonl") != waiting_text.as_bytes() {
            return refuse(round, i, report, "study_store", "stale");
        }
        // Step 3. A text the gate hands takes the place of the lines made from here on, and the counts stay.
        let handed = round.handed.filter(|handed| handed.store == store.written);
        let Some(lines) = row::lines(handed.map_or(rows_text.as_str(), |handed| handed.text.as_str())) else {
            // The crate of brief 1 writes every line made, and a handed line has every member a store's line has.
            return refuse(round, i, report, "study_store", "check");
        };
        report.counts = Some([opened.records(), count_lines(&rows_text), count_lines(&waiting_text)]);
        let twice = lines.iter().find(|line| round.records.contains(&line.record)).map(|line| line.record.clone());
        round.records.extend(lines.iter().map(|line| line.record.clone()));
        if let Some(record) = twice {
            return refuse(round, i, report, "study_twice", &record);
        }
        // Step 4. The plan, made for every line before anything is signed.
        round.reached_4[i] = true;
        round.lines.extend(lines.iter().map(|line| (line.dimension.clone(), line.record.clone())));
        let listing = Listing::from_entries(&opened.files);
        let held_file = |line: &Line, d: &[u8; 32]| bytes::source(&store.folder, &listing, &config.blobs, line, d);
        let mut decided: Vec<Decided> = Vec::with_capacity(lines.len());
        let mut refusal: Option<Refused> = None;
        {
            let seen = read::see(&self.held, View::Node);
            let answers = read::read(&seen);
            let mut mine: HashMap<(&str, &str), Vec<&Entry>> = HashMap::new();
            for entry in seen.entries.values().filter(|e| e.signer == iss) {
                if let Some(record) = &entry.record {
                    mine.entry((entry.dimension.as_str(), record.as_str())).or_default().push(entry.as_ref());
                }
            }
            let mut above: HashMap<&str, usize> = HashMap::new();
            for (n, line) in lines.iter().enumerate() {
                let own =
                    mine.get(&(line.dimension.as_str(), line.record.as_str())).map(Vec::as_slice).unwrap_or_default();
                let answer = answers.get(&(iss.to_owned(), line.dimension.clone(), line.record.clone()));
                let one = if own.iter().any(|entry| entry.scope.as_deref() != Some(place.word())) {
                    refusal = Some(Refused::new("study_placement", &line.record));
                    break;
                } else if own
                    .iter()
                    .any(|entry| !seen.presented.contains(&entry.id) || !seen.concluded.contains(&entry.id))
                {
                    Decided::Unsettled
                } else if let Some(Answer::Ended(_)) = answer {
                    Decided::Ended
                } else if let Some(Answer::NoAnswer(_)) = answer {
                    Decided::Split
                } else {
                    let head = match answer {
                        Some(Answer::One(head)) => Some(*head),
                        _ => None,
                    };
                    let unchanged =
                        head.filter(|head| seen.entries.get(head).is_some_and(|entry| says(entry, line, &seen, iss)));
                    if let Some(head) = unchanged {
                        Decided::Unchanged(head)
                    } else {
                        let lacks: Vec<[u8; 32]> =
                            line.evidence.iter().filter(|d| held_file(line, d).is_none()).copied().collect();
                        let mut cites: Vec<Cite> = Vec::with_capacity(line.cites.len());
                        for cited in &line.cites {
                            match above.get(cited.as_str()) {
                                Some(k) => match &decided[*k] {
                                    Decided::Unchanged(row) => cites.push(Cite::Row(*row)),
                                    Decided::Sign { .. } => cites.push(Cite::Line(*k)),
                                    _ => {}
                                },
                                None => {
                                    if let Some(row) = round.rows.get(cited) {
                                        cites.push(Cite::Row(*row));
                                    }
                                }
                            }
                        }
                        if !lacks.is_empty() {
                            Decided::NotHeld(lacks)
                        } else if cites.len() != line.cites.len() {
                            Decided::CitesUnsigned
                        } else if let Some(word) = row::door_of_line(line, iss, at, place.word()) {
                            refusal = Some(Refused::new(word, &line.record));
                            break;
                        } else {
                            Decided::Sign { prev: head, cites }
                        }
                    }
                };
                above.insert(line.record.as_str(), n);
                decided.push(one);
            }
        }
        if let Some(refusal) = refusal {
            return refuse(round, i, report, &refusal.code, &refusal.words);
        }
        let mut rows: Vec<Option<RowId>> = vec![None; lines.len()];
        let mut lacking: Vec<[u8; 32]> = vec![];
        for (n, (line, one)) in lines.iter().zip(&decided).enumerate() {
            match one {
                Decided::Unsettled => report.unsettled.push(line.record.clone()),
                Decided::Ended => report.ended.push(line.record.clone()),
                Decided::Split => report.split.push(line.record.clone()),
                Decided::Unchanged(row) => {
                    report.unchanged += 1;
                    rows[n] = Some(*row);
                }
                Decided::NotHeld(lacks) => {
                    report.not_held.push(line.record.clone());
                    lacking.extend(lacks);
                }
                Decided::CitesUnsigned => report.cites_unsigned.push(line.record.clone()),
                Decided::Sign { .. } => {}
            }
        }
        // Step 5. Signing, for each line to be signed, in order.
        let dir = engine.federation_directory();
        let mut stopped = false;
        for (n, (line, one)) in lines.iter().zip(&decided).enumerate() {
            let Decided::Sign { prev, cites } = one else {
                continue;
            };
            if round.stop.load(Ordering::SeqCst) {
                report.stopped_at = Some(line.record.clone());
                stopped = true;
                break;
            }
            let cited: Option<Vec<RowId>> = cites
                .iter()
                .map(|cite| match cite {
                    Cite::Row(row) => Some(*row),
                    Cite::Line(k) => rows[*k],
                })
                .collect();
            let signed = match cited {
                Some(cited) => {
                    let payload = row::payload(line, iss, at, place.word(), &cited, prev.as_ref());
                    sign(round, line, &payload).await
                }
                // A line above that was to be signed has no row: no round reaches this, since a pass stops at the
                // first row it cannot sign.
                None => Err("other".to_owned()),
            };
            match signed {
                Ok(row) => {
                    rows[n] = Some(row);
                    self.held.make_now(dir.as_ref(), &row).await;
                    if prev.is_some() {
                        report.followed.push(line.record.clone());
                    } else {
                        report.signed.push(line.record.clone());
                    }
                }
                Err(words) => {
                    report.refused = Some(Refused::new("study_door", &words));
                    report.stopped_at = Some(line.record.clone());
                    break;
                }
            }
        }
        // Step 6. The bytes the store serves.
        if place == Place::Federation {
            let mut serves = crate::http::Serves::new();
            for (line, row) in lines.iter().zip(&rows) {
                if row.is_none() {
                    continue;
                }
                for d in &line.evidence {
                    if let Some(file) = held_file(line, d) {
                        let files = serves.entry(*d).or_default();
                        if !files.contains(&file) {
                            files.push(file);
                        }
                    }
                }
            }
            self.face.serve(i, serves);
        }
        for d in lacking {
            let first = round.wanted.entry(d).or_insert(i);
            *first = (*first).min(i);
        }
        for (line, row) in lines.iter().zip(&rows) {
            if let Some(row) = row {
                round.rows.insert(line.record.clone(), *row);
            }
        }
        round.listings[i] = Some(listing);
        round.passed[i] = Passed::Yes { refused: report.refused.is_some(), stopped };
        round.stopped |= stopped;
        round.reports[i] = report;
    }
}

/// One row signed and put: `draft_row`, the door's sign, the door's put. The row's `sub` is the line's record, as
/// CC 2.6.1.4 gives a study row's. The put answers `Row` with the id of the statement signed, or the words of
/// `study_door` are given: the error's own text, `pending`, or `other`.
async fn sign(round: &Round<'_>, line: &Line, payload: &Value) -> Result<RowId, String> {
    let draft =
        draft_row(&round.kid, round.iss, &line.record, "scores", line.family(), payload).map_err(|e| e.to_string())?;
    let statement = round.door.sign(&draft).await?;
    let signed = RowId::of_statement(&statement);
    match round.door.put(&statement).await? {
        Put::Row(row) if Some(row) == signed => Ok(row),
        Put::Pending => Err("pending".to_owned()),
        _ => Err("other".to_owned()),
    }
}
