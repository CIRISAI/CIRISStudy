//! A folder's records, the references inside them, the format's rules, and the answer for each record.
//!
//! `design/briefs/ROWS.md`, 4.4 to 4.7. This says what `format/study.py check` says: that a record is
//! well formed and its parts agree. It never says that a record is true.

use crate::json::{read, Value};
use crate::schema::Schema;
use crate::Refusal;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The SHA-256 of some bytes, in hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(64);
    for b in Sha256::digest(bytes) {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Which of the four records a file is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    Statement,
    Comparison,
    Link,
    Use,
}

impl Type {
    pub fn word(self) -> &'static str {
        match self {
            Type::Statement => "statement",
            Type::Comparison => "comparison",
            Type::Link => "link",
            Type::Use => "use",
        }
    }
}

/// A reference inside a record: what it names.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Ref {
    /// Another record, by id.
    Record(String),
    /// A signed row.
    Row,
    /// A file, by the hex of its SHA-256.
    File(String),
    /// A place in a repository, which pins nothing.
    Place,
}

/// One record that fits the format.
#[derive(Debug)]
pub struct Record {
    pub id: String,
    pub kind: Type,
    pub value: Value,
    /// The SHA-256 of the file's bytes, in hex.
    pub digest: String,
    /// Every reference inside it, in the order written.
    pub refs: Vec<Ref>,
    /// The ids its `rests_on` grounds name, in the order written.
    rests_on: Vec<String>,
}

impl Record {
    /// A record from a value that fits the schema.
    pub fn new(value: Value, digest: String, schema: &Schema) -> Record {
        let id = value.str_of("id").unwrap_or_default().to_string();
        let kind = match value.str_of("type") {
            Some("statement") => Type::Statement,
            Some("comparison") => Type::Comparison,
            Some("link") => Type::Link,
            _ => Type::Use,
        };
        let mut refs = Vec::new();
        references(&value, schema, &mut refs);
        let rests_on = grounds(&value)
            .iter()
            .filter(|g| g.str_of("role") == Some("rests_on"))
            .filter_map(|g| g.get("ref").and_then(|r| r.str_of("record")))
            .map(str::to_string)
            .collect();
        Record { id, kind, value, digest, refs, rests_on }
    }

    /// The ids its references name, each once, sorted.
    pub fn cites(&self) -> Vec<String> {
        let ids: BTreeSet<&str> = self
            .refs
            .iter()
            .filter_map(|r| match r {
                Ref::Record(id) => Some(id.as_str()),
                _ => None,
            })
            .collect();
        ids.into_iter().map(str::to_string).collect()
    }

    /// The files its references name, by hex digest, in the order written. One may come twice.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.refs.iter().filter_map(|r| match r {
            Ref::File(hex) => Some(hex.as_str()),
            _ => None,
        })
    }
}

fn grounds(v: &Value) -> &[Value] {
    v.get("grounds").and_then(Value::as_list).unwrap_or(&[])
}

/// Every reference inside a value, in the order written. An object that is a reference is given and not
/// entered.
fn references(x: &Value, schema: &Schema, out: &mut Vec<Ref>) {
    match x {
        Value::Obj(members) => {
            if schema.is_ref(x) {
                out.push(if let Some(id) = x.str_of("record") {
                    Ref::Record(id.to_string())
                } else if x.has("row") {
                    Ref::Row
                } else if let Some(file) = x.get("file") {
                    Ref::File(file.str_of("value").unwrap_or_default().to_string())
                } else {
                    Ref::Place
                });
            } else {
                for (_, v) in members {
                    references(v, schema, out);
                }
            }
        }
        Value::List(items) => {
            for v in items {
                references(v, schema, out);
            }
        }
        _ => {}
    }
}

/// One file of a folder: its path as it is written in an answer, its name, and its bytes.
pub struct FileIn {
    pub path: String,
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Whether a file of this name is read as a record: it ends in `.json` after at least one other character.
pub fn is_record_name(name: &str) -> bool {
    name.len() > ".json".len() && name.ends_with(".json")
}

/// What a folder holds.
#[derive(Debug, Default)]
pub struct Folder {
    /// The records, in the order read. No id comes twice.
    pub records: Vec<Record>,
    /// The record files that are no record: the path, and why.
    pub bad: Vec<(String, &'static str)>,
    /// The SHA-256, in hex, of every file, whatever its name.
    pub held: HashSet<String>,
}

impl Folder {
    /// A folder from its files, already in the order of their paths.
    pub fn from_files(files: impl IntoIterator<Item = FileIn>, schema: &Schema) -> Folder {
        let mut folder = Folder::default();
        let mut ids: HashSet<String> = HashSet::new();
        for f in files {
            let digest = sha256_hex(&f.bytes);
            folder.held.insert(digest.clone());
            if !is_record_name(&f.name) {
                continue;
            }
            let Some(value) = read(&f.bytes) else {
                folder.bad.push((f.path, "unreadable"));
                continue;
            };
            if !schema.fits(&value) {
                folder.bad.push((f.path, "shape"));
                continue;
            }
            let record = Record::new(value, digest, schema);
            if ids.insert(record.id.clone()) {
                folder.records.push(record);
            } else {
                folder.bad.push((f.path, "id_used_twice"));
            }
        }
        folder
    }

    /// Every file under a folder, at any depth. A link to a file is read as the file, and a link to a
    /// folder is not entered. A folder that is not there, or that is a file, holds nothing.
    pub fn load(given: &str, schema: &Schema) -> Result<Folder, Refusal> {
        let mut found: Vec<(Vec<String>, PathBuf)> = Vec::new();
        // an empty path is the folder the program runs in, as it is for pathlib
        walk(Path::new(&written(given, &[])), &mut Vec::new(), &mut found)?;
        found.sort_by(|a, b| a.0.cmp(&b.0));
        let mut files = Vec::with_capacity(found.len());
        for (parts, at) in found {
            let bytes = std::fs::read(&at).map_err(|e| Refusal(format!("cannot_read: {}: {e}", at.display())))?;
            let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
            files.push(FileIn { path: written(given, &parts), name: parts[parts.len() - 1].to_string(), bytes });
        }
        Ok(Folder::from_files(files, schema))
    }
}

fn walk(dir: &Path, parts: &mut Vec<String>, found: &mut Vec<(Vec<String>, PathBuf)>) -> Result<(), Refusal> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(()); // not there, or not a folder
    };
    for entry in entries {
        let entry = entry.map_err(|e| Refusal(format!("cannot_read: {}: {e}", dir.display())))?;
        let at = entry.path();
        let Ok(name) = entry.file_name().into_string() else {
            return Err(Refusal(format!("name_not_utf8: {}", at.display())));
        };
        let kind = entry.file_type().map_err(|e| Refusal(format!("cannot_read: {}: {e}", at.display())))?;
        parts.push(name);
        if kind.is_dir() {
            walk(&at, parts, found)?;
        } else if kind.is_file() || (kind.is_symlink() && at.is_file()) {
            found.push((parts.clone(), at));
        }
        parts.pop();
    }
    Ok(())
}

/// A path as Python's `pathlib` writes it: the parts of each piece, joined by `/`. A part is what lies
/// between two slashes. An empty part and a part `.` are dropped, and `..` is kept. One slash at the very
/// start is kept, exactly two are kept as two, and more are one. A later piece that starts with a slash
/// takes the place of everything before it.
pub fn written(first: &str, more: &[&str]) -> String {
    let mut root = "";
    let mut parts: Vec<&str> = Vec::new();
    for piece in std::iter::once(first).chain(more.iter().copied()) {
        if piece.starts_with('/') {
            root = if piece.starts_with("//") && !piece.starts_with("///") { "//" } else { "/" };
            parts.clear();
        }
        parts.extend(piece.split('/').filter(|p| !p.is_empty() && *p != "."));
    }
    if root.is_empty() && parts.is_empty() {
        ".".to_string()
    } else {
        format!("{root}{}", parts.join("/"))
    }
}

/// The answer for a record: the first of these that applies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Word {
    Fails,
    Pending,
    Holds,
}

impl Word {
    pub fn word(self) -> &'static str {
        match self {
            Word::Fails => "fails",
            Word::Pending => "pending",
            Word::Holds => "holds",
        }
    }
}

/// An answer, with the names of what it fails or waits on, sorted.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Answer {
    pub word: Word,
    pub why: Vec<&'static str>,
}

/// One answer for each bad file of the folder, under its path, and for each of its records, under its id.
///
/// A record held in a folder of `also` counts as held and gets no answer. A later folder's record
/// replaces an earlier one's of the same id, and the folder's own replaces both.
pub fn check(mine: &Folder, also: &[&Folder]) -> BTreeMap<String, Answer> {
    let mut recs: HashMap<&str, &Record> = HashMap::new();
    for folder in also.iter().copied().chain(std::iter::once(mine)) {
        for r in &folder.records {
            recs.insert(r.id.as_str(), r);
        }
    }
    let held = |hex: &str| mine.held.contains(hex) || also.iter().any(|f| f.held.contains(hex));

    // two rules read every record: what each comparison is scored under, and what each link tests
    let mut scored_under: HashMap<String, usize> = HashMap::new();
    let mut tested: HashSet<&str> = HashSet::new();
    for r in recs.values() {
        match r.kind {
            Type::Comparison => *scored_under.entry(rule_key(&r.value)).or_insert(0) += 1,
            Type::Link if r.value.str_of("relation") == Some("tests") => {
                if let Some(id) = r.value.get("from").and_then(|f| f.str_of("record")) {
                    tested.insert(id);
                }
            }
            _ => {}
        }
    }

    let mut out: BTreeMap<String, Answer> = BTreeMap::new();
    for (path, why) in &mine.bad {
        out.insert(path.clone(), Answer { word: Word::Fails, why: vec![why] });
    }
    for r in &mine.records {
        let mut fails: BTreeSet<&'static str> = match r.kind {
            Type::Statement => statement(r, &recs),
            Type::Comparison => comparison(r, &scored_under),
            Type::Link | Type::Use => BTreeSet::new(),
        };
        if matches!(r.kind, Type::Comparison | Type::Use) {
            let names = r.value.get("statement");
            let t = names.and_then(|s| s.str_of("record")).and_then(|id| recs.get(id));
            let other = t.is_some_and(|t| t.kind != Type::Statement);
            if other || !names.is_some_and(|s| s.has("record") || s.has("row")) {
                fails.insert("must_name_a_statement");
            }
        }
        let mut wait: BTreeSet<&'static str> = BTreeSet::new();
        for x in &r.refs {
            match x {
                Ref::Record(id) if !recs.contains_key(id.as_str()) => {
                    wait.insert("record_not_held");
                }
                Ref::File(hex) if !held(hex) => {
                    wait.insert("file_not_held");
                }
                Ref::Row => {
                    wait.insert("row_not_checked");
                }
                _ => {}
            }
        }
        if r.kind == Type::Use && r.value.get("method").is_some_and(|m| m.has("missing")) {
            wait.insert("no_method_yet");
        }
        if r.value.has("owed") && !tested.contains(r.id.as_str()) {
            wait.insert("tests_link_not_held"); // an owed test says what it decides through a link
        }
        let answer = if !fails.is_empty() {
            Answer { word: Word::Fails, why: fails.into_iter().collect() }
        } else if !wait.is_empty() {
            Answer { word: Word::Pending, why: wait.into_iter().collect() }
        } else {
            Answer { word: Word::Holds, why: Vec::new() }
        };
        out.insert(r.id.clone(), answer);
    }
    out
}

fn statement(r: &Record, recs: &HashMap<&str, &Record>) -> BTreeSet<&'static str> {
    let mut bad = BTreeSet::new();
    let v = &r.value;
    let grounds = grounds(v);
    let roles: HashSet<&str> = grounds.iter().filter_map(|g| g.str_of("role")).collect();
    let s = v.str_of("strength");
    let kind = v.str_of("kind").unwrap_or_default();
    let allowed: &[Option<&str>] = match kind {
        "proof" => &[Some("proved")],
        "fact" => &[Some("measured")],
        "question" => &[Some("open")],
        "conclusion" => &[Some("measured"), Some("open"), Some("wager")],
        _ => &[None], // a definition, a choice, a lesson
    };
    if !allowed.contains(&s) {
        bad.insert("strength_does_not_fit_kind");
    }
    if v.has("lesson") != (kind == "lesson") {
        bad.insert("lesson_parts");
    }
    if v.str_of("held") == Some("reported") && !roles.contains("source") {
        bad.insert("reported_without_source");
    }
    if v.str_of("held") == Some("asserted") {
        if kind != "definition" && !v.has("wrong_if") {
            bad.insert("nothing_could_prove_it_wrong");
        }
        let unpinned = |g: &Value| g.str_of("role") != Some("mentions") && g.get("ref").is_some_and(|x| x.has("place"));
        if grounds.iter().any(unpinned) {
            bad.insert("ground_not_pinned");
        }
        if s == Some("proved") && !roles.contains("proof") {
            bad.insert("proved_without_proof");
        }
        if s == Some("measured") && !["run", "replay", "rests_on"].iter().any(|role| roles.contains(role)) {
            bad.insert("measured_without_run");
        }
    }
    if v.has("decided_by") && !matches!(s, Some("open" | "wager")) {
        bad.insert("decided_by_on_something_settled");
    }
    if let Some(owed) = v.get("owed") {
        if kind != "question" {
            bad.insert("owed_not_on_a_question");
        }
        if !v.has("decided_by") {
            bad.insert("owed_without_decided_by");
        }
        let nothing_registered = owed.get("registered").is_some_and(|x| x.has("missing"));
        if (owed.str_of("state") == Some("open")) != nothing_registered {
            bad.insert("owed_state_does_not_fit");
        }
    }
    let mark = v.get("paper").and_then(|p| p.str_of("mark"));
    if mark == Some("proved") && !roles.contains("proof") || mark == Some("replayed") && !roles.contains("replay") {
        bad.insert("mark_without_its_ground");
    }
    for g in grounds {
        let role = g.str_of("role");
        let names = g.get("ref");
        if role == Some("replay") && !g.has("how") {
            bad.insert("replay_does_not_say_what_was_compared");
        }
        if matches!(role, Some("rests_on" | "case_of")) && !names.is_some_and(|x| x.has("record") || x.has("row")) {
            bad.insert("must_name_a_record");
        }
        let Some(t) = names.and_then(|x| x.str_of("record")).and_then(|id| recs.get(id)) else {
            continue;
        };
        if role == Some("rests_on") {
            let theirs = t.value.str_of("strength");
            if t.kind != Type::Statement {
                bad.insert("must_name_a_statement");
            } else if t.value.str_of("kind") == Some("lesson") && matches!(s, Some("proved" | "measured")) {
                bad.insert("lesson_is_not_evidence");
            } else if (s == Some("proved") && !matches!(theirs, Some("proved") | None))
                || (s == Some("measured") && matches!(theirs, Some("open" | "wager")))
            {
                bad.insert("rests_on_something_weaker");
            }
        }
        if role == Some("case_of") && t.value.str_of("kind") != Some("lesson") {
            bad.insert("case_of_names_no_lesson");
        }
    }
    for d in v.get("reads").and_then(Value::as_list).unwrap_or(&[]) {
        let readers = d.get("readers").and_then(Value::as_list).map_or(0, <[Value]>::len);
        if (d.str_of("joint") == Some("single")) != (readers == 1) {
            bad.insert("joint_does_not_fit_readers");
        }
    }
    if circular(r, recs) {
        bad.insert("rests_on_itself");
    }
    bad
}

/// Whether following `rests_on` grounds, from record to held record, comes back to where it began.
fn circular(r: &Record, recs: &HashMap<&str, &Record>) -> bool {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut todo: Vec<&str> = r.rests_on.iter().map(String::as_str).collect();
    while let Some(id) = todo.pop() {
        if id == r.id {
            return true;
        }
        if let Some(t) = recs.get(id) {
            if seen.insert(id) {
                todo.extend(t.rests_on.iter().map(String::as_str));
            }
        }
    }
    false
}

fn comparison(r: &Record, scored_under: &HashMap<String, usize>) -> BTreeSet<&'static str> {
    let mut bad = BTreeSet::new();
    let v = &r.value;
    let scored = v.str_of("state") == Some("scored");
    if !scored && (v.has("match") || v.has("effect")) {
        bad.insert("match_does_not_fit_state");
    }
    if scored && !v.has("match") && !(v.has("verdict") && v.has("why")) {
        bad.insert("match_does_not_fit_state"); // a rule that favoured no answer gives the one that came
    }
    if !scored && !v.has("why") {
        bad.insert("gap_without_reason");
    }
    if v.str_of("sealed") != Some("unknown") && !v.has("sealed_by") {
        bad.insert("sealed_without_evidence");
    }
    if v.get("sealed_by").is_some_and(Value::is_obj) && v.str_of("sealed") != Some("before") {
        bad.insert("freeze_not_sealed_before");
    }
    let finished = v.get("runs").and_then(|n| n.get("finished")).and_then(Value::as_int);
    let planned = v.get("runs").and_then(|n| n.get("planned")).and_then(Value::as_int);
    if let (true, Some(finished), Some(planned)) = (scored, finished, planned) {
        if finished < planned && !v.has("why") {
            bad.insert("runs_missing_without_reason");
        }
    }
    if scored && finished.is_some_and(|n| n.is_zero()) {
        bad.insert("scored_without_a_run");
    }
    // this record is one of the comparisons counted, so two means another has the same rule
    if scored_under.get(&rule_key(v)).is_some_and(|&n| n > 1) {
        bad.insert("scored_twice_under_one_rule");
    }
    bad
}

/// What a comparison is scored under: its statement, its stake and its clause, written so that two are
/// the same text exactly when they hold the same strings in the same members, in any order of members.
fn rule_key(v: &Value) -> String {
    let mut key = String::new();
    for name in ["statement", "stake", "clause"] {
        match v.get(name) {
            Some(x) => canon(x, &mut key),
            None => key.push('-'),
        }
    }
    key
}

fn canon(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push('n'),
        Value::Bool(b) => out.push(if *b { 't' } else { 'f' }),
        Value::Int(n) => {
            out.push('i');
            out.push_str(&n.text());
            out.push(';');
        }
        Value::Num => out.push('x'),
        Value::Str(s) => {
            out.push_str(&format!("s{}:", s.len()));
            out.push_str(s);
        }
        Value::List(items) => {
            out.push('[');
            for x in items {
                canon(x, out);
            }
            out.push(']');
        }
        Value::Obj(members) => {
            let mut sorted: Vec<&(String, Value)> = members.iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(&b.0));
            out.push('{');
            for (k, x) in sorted {
                out.push_str(&format!("s{}:", k.len()));
                out.push_str(k);
                canon(x, out);
            }
            out.push('}');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_as_pathlib_writes_them() {
        assert_eq!(written("t/names/", &["a.json"]), "t/names/a.json");
        assert_eq!(written("./t//names", &["a.json"]), "t/names/a.json");
        assert_eq!(written("t/names/../names", &["a.json"]), "t/names/../names/a.json");
        assert_eq!(written("//tmp/x", &["a.json"]), "//tmp/x/a.json");
        assert_eq!(written("///tmp/x", &["a.json"]), "/tmp/x/a.json");
        assert_eq!(written(".", &["a.json"]), "a.json");
        assert_eq!(written("/", &["a.json"]), "/a.json");
        assert_eq!(written("st", &["../b", "records"]), "st/../b/records");
        assert_eq!(written("st", &["/abs/b"]), "/abs/b");
        assert_eq!(written("", &[]), ".");
    }

    #[test]
    fn record_names() {
        assert!(is_record_name("a.json") && is_record_name("..json") && is_record_name(".hidden.json"));
        assert!(!is_record_name(".json") && !is_record_name("a.JSON") && !is_record_name("a.json."));
    }

    #[test]
    fn the_same_rule_in_any_order_of_members() {
        let a = read(br#"{"statement": {"file": {"alg": "sha-256", "value": "0"}, "at": "x"}, "stake": {"missing": "m"}, "clause": "c"}"#).unwrap();
        let b = read(br#"{"clause": "c", "stake": {"missing": "m"}, "statement": {"at": "x", "file": {"value": "0", "alg": "sha-256"}}}"#).unwrap();
        let c = read(br#"{"clause": "c", "stake": {"missing": "m"}, "statement": {"at": "y", "file": {"value": "0", "alg": "sha-256"}}}"#).unwrap();
        assert_eq!(rule_key(&a), rule_key(&b));
        assert_ne!(rule_key(&a), rule_key(&c));
    }
}
