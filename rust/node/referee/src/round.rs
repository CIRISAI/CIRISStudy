//! A round and a pass.
//!
//! `design/briefs/NODE.md`, 4.4: the seven steps of a round and the six of a pass over a store, with the door rules
//! and the stop flag that `rust/node/pins/PINS_SHAPE.md` gives a round, and the lines handed to one. The refusals
//! are those of 4.10 but `study_held`: the model's store lists every family.

use crate::bytes::{self, Asking, Listed};
use crate::cbor::Value;
use crate::config::{Config, Place, Read, StoreAt};
use crate::files;
use crate::hash::{hash_of, Hash};
use crate::held::{Entry, Held, Shelf, View};
use crate::json::read_lines;
use crate::kernel::{door, Act, Answer};
use crate::node::{Last, Node, Refused, Served, StoreReport};
use crate::rows::{digest_ref, facts_from, family_of, payload, sign, Id, Members, Role, Row};
use ciris_study::schema::Schema;
use ciris_study::store::Store;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

/// How the gate's door answers the put of a row instead of making it.
#[derive(Clone, Debug)]
pub enum Instead {
    /// An error, with its text.
    Error(String),
    Pending,
    Other,
    /// A row whose id is 32 bytes each 0x07, which is no statement's.
    Row,
}

/// A rule of a round's `door`: the put of a row whose payload's `record` is this one is not made.
#[derive(Clone, Debug)]
pub struct Rule {
    pub record: String,
    pub answer: Instead,
}

/// What a script gives a round beside its instant.
#[derive(Clone, Debug, Default)]
pub struct Options {
    pub door: Vec<Rule>,
    /// The flag says stop once this many puts have been made in the round, and with 0 from its start.
    pub stop_after: Option<u64>,
    /// A store's path as the configuration writes it, and the text of a `rows.jsonl` handed to the round for it.
    pub lines: Option<(String, String)>,
}

/// A row the module handed to the door's put, and whether the put was made.
#[derive(Clone, Debug)]
pub struct Signed {
    pub row: Rc<Row>,
    pub taken: bool,
}

/// One line of a store's rows, as far as a round reads it.
#[derive(Clone, Debug)]
pub struct Line {
    pub record: String,
    pub dimension: String,
    pub spec: String,
    pub score: i64,
    /// The digests of `payload.evidence_refs`, in the line's order.
    pub evidence: Vec<Hash>,
    /// The records the line cites, as the line lists them.
    pub cites: Vec<String>,
}

/// The lines of the text of a `rows.jsonl`, with the members a round reads (4.4): `cites`, a list of texts;
/// `payload`; and the payload's `dimension`, `record` and `spec`, each a text, its `score`, an integer of 64 bits,
/// and its `evidence_refs`, a list of texts that are each `sha-256:` and 64 hex. A line made by `ciris-study` has
/// them all. A text with a line that is no JSON object, or that lacks one of them or has it of another kind, is an
/// error. No other member of a line is looked at. The score is read as a signed integer, and the hex as a digest is
/// written (4.1): in lower case.
pub fn lines_of(text: &str) -> Result<Vec<Line>, String> {
    let values = read_lines(text).ok_or("a line of rows is not JSON")?;
    let mut lines = Vec::with_capacity(values.len());
    for v in &values {
        let payload = v.get("payload").ok_or("a line of rows has no payload")?;
        let text_of =
            |name: &str| payload.str_of(name).map(str::to_string).ok_or(format!("a line's payload has no text {name}"));
        let record = text_of("record")?;
        let texts = |v: Option<&ciris_study::json::Value>, name: &str| -> Result<Vec<String>, String> {
            let wrong = || format!("the line of {record:?} has no list of texts {name}");
            v.and_then(|v| v.as_list())
                .ok_or_else(wrong)?
                .iter()
                .map(|x| x.as_str().map(str::to_string).ok_or_else(wrong))
                .collect()
        };
        let score = payload.get("score").and_then(|s| s.as_int()).and_then(|n| n.text().parse::<i64>().ok());
        let evidence = texts(payload.get("evidence_refs"), "evidence_refs")?
            .iter()
            .map(|d| {
                d.strip_prefix("sha-256:")
                    .and_then(hash_of)
                    .ok_or(format!("the line of {record:?} has a digest that is not sha-256: and 64 hex"))
            })
            .collect::<Result<Vec<Hash>, String>>()?;
        lines.push(Line {
            dimension: text_of("dimension")?,
            spec: text_of("spec")?,
            score: score.ok_or(format!("the line of {record:?} has no whole score"))?,
            evidence,
            cites: texts(v.get("cites"), "cites")?,
            record,
        });
    }
    Ok(lines)
}

/// What step 4 of a pass decides for a line that can have a row.
enum Planned {
    /// The line gets no row in this pass.
    No,
    /// The one head says what the line says, and is the line's row.
    Unchanged,
    /// To be signed, following this row where there is one.
    Sign(Option<Id>),
}

/// A round as it goes: what the passes share.
struct Going<'a> {
    iss: &'a str,
    t: u64,
    config: &'a Config,
    options: &'a Options,
    schema: &'a Schema,
    shelf: &'a mut Shelf,
    held: &'a mut Held,
    served: &'a mut [Served],
    /// For each store, the configured stores it stands on.
    grounds: Vec<Vec<usize>>,
    /// The stores passed with no refusal and not stopped.
    passed: Vec<bool>,
    /// The stores whose pass reached step 4.
    planned: Vec<bool>,
    /// The `record` of every line of a store that reached step 3.
    records: HashSet<String>,
    /// The row of each line that has one, in the stores passed so far, by the line's `record`.
    rows_of: HashMap<String, Id>,
    /// The `dimension` and `record` of every line of a store that reached step 4.
    lines: HashSet<(String, String)>,
    /// Each digest a line `not_held` lacked: the first store in the configuration's order with such a line, and what
    /// the last line of its `files.jsonl` with the digest gives.
    wanted: BTreeMap<Hash, (usize, Listed)>,
    /// The puts made in the round.
    puts: u64,
    stopped: bool,
    signed: Vec<Signed>,
}

/// Step 4 of a round, for one store: the configured stores its `also.json` names, and whether the store is refused
/// `study_stands` with the word `also`.
fn standing(store: &StoreAt, config: &Config) -> (Vec<usize>, bool) {
    let bytes = match std::fs::read(store.folder.join("also.json")) {
        Ok(bytes) => bytes,
        // no file is no entry
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Vec::new(), false),
        Err(_) => return (Vec::new(), true),
    };
    let value = ciris_study::json::read(&bytes);
    let entries: Option<Vec<&str>> =
        value.as_ref().and_then(|v| v.as_list()).and_then(|items| items.iter().map(|x| x.as_str()).collect());
    let Some(entries) = entries else {
        return (Vec::new(), true);
    };
    let (mut grounds, mut refused) = (Vec::new(), false);
    for entry in entries {
        // an entry is a folder, taken from the store's folder and resolved as 4.3 resolves one
        let folder = std::fs::canonicalize(store.folder.join(entry)).ok();
        match folder.and_then(|folder| config.stores.iter().position(|s| s.folder == folder)) {
            Some(n) if !grounds.contains(&n) => grounds.push(n),
            Some(_) => {}
            None => refused = true,
        }
    }
    (grounds, refused)
}

/// Whether the one head says what a line says (4.4, step 4 of a pass, the fourth case): it is a plain row; its
/// payload's `score`, `spec` and `evidence_refs`, in order, are the line's; every row it cites has an entry signed by
/// the node's `iss`; and the `record`s of those entries, put in bytewise order, are the list of records the line
/// cites.
fn says(held: &Held, head: &Entry, line: &Line, iss: &str) -> bool {
    if head.facts.act != Some(Act::Plain) {
        return false;
    }
    let payload = &head.row.payload;
    let evidence: Vec<Value> = line.evidence.iter().map(digest_ref).collect();
    if payload.get("score").and_then(Value::as_int) != Some(i128::from(line.score))
        || head.row.text_of("spec") != Some(line.spec.as_str())
        || payload.get("evidence_refs").and_then(Value::as_array).unwrap_or_default() != evidence.as_slice()
    {
        return false;
    }
    let mut records: Vec<&str> = Vec::new();
    for cited in head.row.named(Role::Cites) {
        match held.entry(cited).filter(|e| e.row.signer == iss).and_then(|e| e.facts.record.as_deref()) {
            Some(record) => records.push(record),
            None => return false,
        }
    }
    // CHOICE: the records, put in order, are held to the line's `cites` as the line lists them. A store's line lists
    // them in order and once each. A handed line that lists them another way never says what its row says.
    records.sort_unstable();
    records.iter().copied().eq(line.cites.iter().map(String::as_str))
}

/// A line of a store, as far as asking for the bytes of its digests goes (4.5).
fn asking<'a>(
    store: &'a StoreAt,
    line: &'a Line,
    listed: &'a HashMap<String, Listed>,
    blobs: &'a [PathBuf],
) -> Asking<'a> {
    Asking { folder: &store.folder, record: &line.record, first: line.evidence.first(), listed, blobs }
}

impl Going<'_> {
    /// The members of the payload a line is signed with, without its `refs`.
    fn members(&self, line: &Line, place: Place) -> Members {
        Members {
            spec: Some(line.spec.clone()),
            score: Some(line.score),
            record: Some(line.record.clone()),
            dimension: Some(line.dimension.clone()),
            asserted_at: Some(self.t),
            cohort_scope: Some(place.word().to_string()),
            evidence_refs: Some(line.evidence.clone()),
            ..Members::default()
        }
    }

    /// A pass over the store `n` of the configuration.
    fn pass(&mut self, n: usize) -> Result<StoreReport, String> {
        let store = &self.config.stores[n];
        let place = store.place;
        let mut report = StoreReport::not_passed(&store.path, place);

        // 1. No store it stands on is at `self` while it is at `federation`. Then every store it stands on was
        // passed in this round with no refusal and was not stopped.
        if place == Place::Federation && self.grounds[n].iter().any(|g| self.config.stores[*g].place == Place::Own) {
            report.refuse_before_signing("study_stands", "wider");
            return Ok(report);
        }
        if !self.grounds[n].iter().all(|g| self.passed[*g]) {
            report.refuse_before_signing("study_stands", "refused");
            return Ok(report);
        }

        // 2. The crate opens the store, makes its two texts and checks it. Then the store's two files are the texts.
        let folder = store.folder.to_string_lossy().into_owned();
        let made = Store::open(&folder, self.schema)
            .and_then(|mut opened| opened.made(self.schema).map(|texts| (opened, texts)));
        let (opened, (rows_text, waiting_text)) = match made {
            Ok(made) => made,
            Err(refusal) => {
                // the refusal's text up to its first `:`
                report.refuse_before_signing("study_store", refusal.0.split(':').next().unwrap_or_default());
                return Ok(report);
            }
        };
        if !opened.check().is_empty() {
            report.refuse_before_signing("study_store", "check");
            return Ok(report);
        }
        // a file that is not there is read as empty
        let found = |name: &str| match std::fs::read(store.folder.join(name)) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Vec::new()),
            Err(_) => None,
        };
        if found("rows.jsonl").as_deref() != Some(rows_text.as_bytes())
            || found("waiting.jsonl").as_deref() != Some(waiting_text.as_bytes())
        {
            report.refuse_before_signing("study_store", "stale");
            return Ok(report);
        }

        // Lines handed to the round take the place of the lines made, from step 3 on. The counts stay those of the
        // lines made. Where a handed line is no JSON object, or lacks a member a round reads or has it of another
        // kind, the store is refused `study_store` with the word `check`, and no counts are given for it. No other
        // member of a line is looked at (4.4). No script hands a text that is refused so.
        let lines = match &self.options.lines {
            Some((path, text)) if *path == store.path => match lines_of(text) {
                Ok(lines) => lines,
                Err(_) => {
                    report.refuse_before_signing("study_store", "check");
                    return Ok(report);
                }
            },
            _ => lines_of(&rows_text)?,
        };
        report.counts = Some((opened.records(), opened.rows.len(), opened.waiting.len()));

        // 3. No line's record is the record of a line of a store that reached this step earlier in the round.
        let twice = lines.iter().find(|line| self.records.contains(&line.record)).map(|line| line.record.clone());
        self.records.extend(lines.iter().map(|line| line.record.clone()));
        if let Some(record) = twice {
            report.refuse_before_signing("study_twice", &record);
            return Ok(report);
        }

        // 4. The plan, made for every line before anything is signed.
        self.planned[n] = true;
        // 4.4: the handed lines are the store's lines for `gone` (4.9) too.
        self.lines.extend(lines.iter().map(|line| (line.dimension.clone(), line.record.clone())));
        let listed = bytes::listed(&store.folder);
        let blobs = self.config.blobs.as_slice();
        let mut plan: Vec<Planned> = Vec::with_capacity(lines.len());
        // the row of each line of this store that has one. None for a line that is to be signed and is not yet
        let mut rows_here: HashMap<&str, Option<Id>> = HashMap::new();
        let mut lacked: Vec<Hash> = Vec::new();
        {
            let looked = self.held.look(View::Node);
            // `mine`: the entries signed by the node's `iss`, by their `dimension` and `record` (4.6). A plain row
            // or a `supersedes` is there under its payload's `record`, whatever its `sub`: a row of the node's own
            // key for a line's record that was signed under another `sub` is not presented, and its line is
            // unsettled (4.14). A `recants` or a `withdraws` is there under its own `sub`.
            let mut mine: HashMap<(&str, &str), Vec<&Entry>> = HashMap::new();
            for entry in self.held.entries().filter(|e| e.row.signer == self.iss) {
                if let Some(record) = &entry.facts.record {
                    mine.entry((entry.facts.dimension.as_str(), record.as_str())).or_default().push(entry);
                }
            }
            for line in &lines {
                let own =
                    mine.get(&(line.dimension.as_str(), line.record.as_str())).map(Vec::as_slice).unwrap_or_default();
                // An entry of the node's own for this record has a scope that is not the store's placement. A row
                // signed elsewhere with the node's key can be at a third scope. The door takes none with no
                // `cohort_scope` (4.6), so every entry has one.
                if own.iter().any(|e| e.facts.scope.as_deref() != Some(place.word())) {
                    report.refuse_before_signing("study_placement", &line.record);
                    return Ok(report);
                }
                // one is not presented, or is not concluded in the node's view
                if own.iter().any(|e| !looked.settled(&e.row.id)) {
                    report.unsettled.push(line.record.clone());
                    plan.push(Planned::No);
                    continue;
                }
                let key = (self.iss.to_string(), line.dimension.clone(), line.record.clone());
                let head = match looked.answers.get(&key) {
                    Some(Answer::Ended(_)) => {
                        report.ended.push(line.record.clone());
                        plan.push(Planned::No);
                        continue;
                    }
                    Some(Answer::NoAnswer(_)) => {
                        report.split.push(line.record.clone());
                        plan.push(Planned::No);
                        continue;
                    }
                    Some(Answer::One(head)) => Some(*head),
                    None => None,
                };
                if let Some(entry) = head.and_then(|head| self.held.entry(&head)) {
                    if says(self.held, entry, line, self.iss) {
                        report.unchanged += 1;
                        rows_here.insert(&line.record, head);
                        plan.push(Planned::Unchanged);
                        continue;
                    }
                }
                // To be signed, following the head where there is one. First every digest of the line is held.
                let asked = asking(store, line, &listed, blobs);
                let lacks: Vec<Hash> = line.evidence.iter().filter(|d| asked.source(d).is_none()).copied().collect();
                if !lacks.is_empty() {
                    lacked.extend(lacks);
                    report.not_held.push(line.record.clone());
                    plan.push(Planned::No);
                    continue;
                }
                // Then every record it cites has a row in this round: the row of its line, which is above this one
                // or in a store passed earlier, where that line is unchanged or to be signed. A line that is ended,
                // split, unsettled, not held or cites a line with no row has none, whatever rows the node holds.
                // Neither, by 4.4, has a line of an earlier store that was to be signed and was not, nor any line of
                // a store that was refused before step 5, one its plan had found unchanged among them: such a store
                // reports no line (4.9). Only a handed line can cite one of those, since a store that stands on that
                // store is refused in step 1. The script "unchanged in a refused store" hands a line that cites one
                // its store's plan had found unchanged. No script hands a line that cites one that was to be signed
                // and was not.
                let has_row =
                    |cited: &String| rows_here.contains_key(cited.as_str()) || self.rows_of.contains_key(cited);
                if !line.cites.iter().all(has_row) {
                    report.cites_unsigned.push(line.record.clone());
                    plan.push(Planned::No);
                    continue;
                }
                // Then the Kernel's door, asked of the facts 4.6 would give the row, answers nothing. The row would
                // be signed under the line's `record` (4.2), which is its payload's `record` too.
                let would_be = payload(self.iss, &self.members(line, place));
                let facts = facts_from("scores", family_of(&line.dimension), &line.record, &would_be);
                if let Some(word) = door(&facts.for_door()) {
                    report.refuse_before_signing(word, &line.record);
                    return Ok(report);
                }
                rows_here.insert(&line.record, None);
                plan.push(Planned::Sign(head));
            }
        }
        // 4.9: `wanted.jsonl` lists what the lines reported `not_held` lacked. A store refused before step 5 reports
        // no line, and nothing of it is wanted: such a store never comes here.
        for digest in lacked {
            let last = listed.get(&bytes::written(&digest)).cloned().unwrap_or_default();
            match self.wanted.get(&digest) {
                Some((earlier, _)) if *earlier <= n => {}
                _ => {
                    self.wanted.insert(digest, (n, last));
                }
            }
        }

        // 5. Signing, for each line to be signed, in order.
        for (line, planned) in lines.iter().zip(&plan) {
            let Planned::Sign(prev) = planned else {
                continue;
            };
            // The flag is asked before each line to be signed and nowhere else, so a pass with nothing to sign is
            // never stopped (4.4). It says stop once `stop_after` puts have been made in the round, and with 0 from
            // its start. A put that a rule of `door` answers is not made, and is not counted.
            if self.options.stop_after.is_some_and(|n| self.puts >= n) {
                report.stopped_at = Some(line.record.clone());
                self.stopped = true;
                break;
            }
            let cited = |record: &String| {
                rows_here.get(record.as_str()).copied().flatten().or_else(|| self.rows_of.get(record).copied())
            };
            let cites: Option<Vec<Id>> = line.cites.iter().map(cited).collect();
            let cites = cites.ok_or(format!("the line of {:?} cites a line that has no row", line.record))?;
            let members =
                Members { cites: (!cites.is_empty()).then_some(cites), prev: *prev, ..self.members(line, place) };
            // 4.2: the row's `sub` is the line's `record`, the record's id as text.
            let row = Rc::new(sign("scores", family_of(&line.dimension), self.iss, &line.record, &members));
            if let Some(rule) = self.options.door.iter().find(|rule| rule.record == line.record) {
                // the put is not made: the door answers as the rule says, and the pass stops here. A `Row` with
                // another id than the statement's is among the other answers (4.4, step 5)
                let words = match &rule.answer {
                    Instead::Error(text) => text.as_str(),
                    Instead::Pending => "pending",
                    Instead::Other | Instead::Row => "other",
                };
                report.refused = Some(Refused::new("study_door", words));
                report.stopped_at = Some(line.record.clone());
                self.signed.push(Signed { row, taken: false });
                break;
            }
            self.shelf.put(&row);
            self.puts += 1;
            self.held.make_at_once(self.shelf, &row);
            rows_here.insert(&line.record, Some(row.id));
            match prev {
                Some(_) => report.followed.push(line.record.clone()),
                None => report.signed.push(line.record.clone()),
            }
            self.signed.push(Signed { row, taken: true });
        }

        // 6. Where the store is at `federation`, the bytes it serves are set: for each line that has a row, and
        // each digest of it that is held, the file of the first source that has it. A pass that was stopped or
        // refused in step 5 reached it. A line has a row where it is unchanged or was signed in this pass. Two lines
        // can hold one digest from two files, and the store then serves it from each, in the lines' order (4.5).
        if place == Place::Federation {
            let mut served = Served::new();
            for line in lines.iter().filter(|line| rows_here.get(line.record.as_str()).is_some_and(Option::is_some)) {
                for digest in &line.evidence {
                    if let Some(file) = asking(store, line, &listed, blobs).source(digest) {
                        let files = served.entry(*digest).or_default();
                        if !files.contains(&file) {
                            files.push(file);
                        }
                    }
                }
            }
            self.served[n] = served;
        }

        self.passed[n] = report.refused.is_none() && !self.stopped;
        for (record, row) in rows_here {
            if let Some(id) = row {
                self.rows_of.insert(record.to_string(), id);
            }
        }
        Ok(report)
    }
}

/// A round at the instant `t`, on a node whose module is started. It answers the rows the module handed to the
/// door's put, in order.
pub fn round(node: &mut Node, t: u64, options: &Options, schema: &Schema) -> Result<Vec<Signed>, String> {
    let Node { iss, home, shelf, module, .. } = node;
    let module = module.as_mut().ok_or("a round is asked of a node whose module is not started")?;

    // 1. What is held is brought up to date. The model's store lists every family, so no round is refused
    // `study_held`: no script reaches that refusal (4.10).
    module.held.bring_up_to_date(shelf);
    let config = match &module.config {
        // Where the file is not there, a round is its first step alone, and nothing is written.
        Read::NoFile => return Ok(Vec::new()),
        // Where the configuration is refused, a round is its first step and its last.
        Read::Refused(word) => {
            // 4.9: `gone` is null where the configuration was refused.
            let refused = Some(Refused::new("study_config", word));
            module.last = Some(Last { refused, stopped: false, stores: Vec::new(), gone: None, wanted: String::new() });
            files::write(home, iss.as_deref(), module, true, schema)?;
            return Ok(Vec::new());
        }
        Read::Good(config) => config.clone(),
    };
    let not_passed = || config.stores.iter().map(|s| StoreReport::not_passed(&s.path, s.place)).collect::<Vec<_>>();

    // 2. The node has a composite signer, and then an owner.
    let code = match iss.as_deref() {
        None => Some("study_key"),
        Some(iss) if shelf.owner_of(iss).is_none() => Some("study_no_owner"),
        Some(_) => None,
    };
    let (Some(iss), None) = (iss.as_deref(), code) else {
        let refused = Some(Refused::new(code.unwrap_or_default(), ""));
        module.last = Some(Last { refused, stopped: false, stores: not_passed(), gone: None, wanted: String::new() });
        files::write(home, iss.as_deref(), module, true, schema)?;
        return Ok(Vec::new());
    };

    // 3. T is the node's clock, which a script gives.
    module.at = Some(t);

    // 4. Standing.
    let stores = config.stores.len();
    let (mut grounds, mut also) = (Vec::with_capacity(stores), Vec::with_capacity(stores));
    for store in &config.stores {
        // A store refused here still stands on the configured stores its entries name, where the file is a list of
        // texts, and on none where it is not (4.4, step 4).
        let (stands_on, refused) = standing(store, &config);
        grounds.push(stands_on);
        also.push(refused);
    }

    // 5. The order: over and over, the first store in the configuration's order that is not yet in the order, and
    // stands on no configured store that is not yet in it, is put in it.
    let mut order: Vec<usize> = Vec::with_capacity(stores);
    while let Some(next) = (0..stores).find(|n| !order.contains(n) && grounds[*n].iter().all(|g| order.contains(g))) {
        order.push(next);
    }

    let mut reports = not_passed();
    for n in 0..stores {
        // Every store takes part in the order, one that step 4 refused too, and such a one keeps the word `also`
        // (4.4, step 5).
        if also[n] {
            reports[n].refuse_before_signing("study_stands", "also");
        } else if !order.contains(&n) {
            reports[n].refuse_before_signing("study_stands", "ring");
        }
    }

    // 6. A pass over each store in the order that step 4 did not refuse. Where a round is stopped, no later store
    // is passed.
    let mut going = Going {
        iss,
        t,
        config: &config,
        options,
        schema,
        shelf,
        held: &mut module.held,
        served: &mut module.served,
        grounds,
        passed: vec![false; stores],
        planned: vec![false; stores],
        records: HashSet::new(),
        rows_of: HashMap::new(),
        lines: HashSet::new(),
        wanted: BTreeMap::new(),
        puts: 0,
        stopped: false,
        signed: Vec::new(),
    };
    for n in order {
        if going.stopped {
            break;
        }
        if !also[n] {
            reports[n] = going.pass(n)?;
        }
    }
    let Going { planned, lines, wanted, stopped, signed, .. } = going;

    // What the report keeps of the round. `gone` is null where a store did not reach step 4 of its pass.
    let gone = planned.iter().all(|reached| *reached).then(|| {
        // an ending row always has a `record`, its `sub`, an empty one too (4.6): it is listed under it
        let own = module.held.entries().filter(|e| e.row.signer == iss);
        let keys: BTreeSet<(String, String)> =
            own.filter_map(|e| Some((e.facts.dimension.clone(), e.facts.record.clone()?))).collect();
        keys.into_iter().filter(|key| !lines.contains(key)).collect::<Vec<_>>()
    });
    let mut wanted_text = String::new();
    for (digest, (n, last)) in &wanted {
        wanted_text.push_str(&files::wanted_line(digest, &config.stores[*n].path, last));
    }
    module.last = Some(Last { refused: None, stopped, stores: reports, gone, wanted: wanted_text });

    // 7. The files are written.
    files::write(home, Some(iss), module, true, schema)?;
    Ok(signed)
}
