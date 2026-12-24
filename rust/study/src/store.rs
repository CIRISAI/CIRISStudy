//! A store: records kept as files, with the CEG row each one will become written beside them, unsigned.
//!
//! `design/briefs/ROWS.md`, 4.8. A store is a folder:
//!
//! ```text
//! records/ID.json   one record each, byte for byte what its digest is of
//! files.jsonl       every file the records cite: its digest, and where its bytes are
//! also.json         optional: the other stores these records stand on, as paths from this one
//! rows.jsonl        one unsigned row for each record the checker can decide, after the rows it cites
//! waiting.jsonl     the records that get no row, and why
//! ```
//!
//! `rows.jsonl` and `waiting.jsonl` are made from the rest, so they can be thrown away and made again.

use crate::check::{check, sha256_hex, written, Folder, Record, Word};
use crate::json::{line, read, Out, Value};
use crate::schema::Schema;
use crate::Refusal;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// What a line of `rows.jsonl` says it is.
pub const SPEC: &str = "ciris/study-store/0";
/// A score of one, as CEG writes it: fixed6-score, CC 2.6.1.5.
pub const ONE: i64 = 1_000_000;
/// What a row still needs before it can be signed.
pub const LATER: [&str; 4] = ["author", "asserted_at", "cohort_scope", "signature"];

/// A digest as a row writes it.
pub fn digest(bytes: &[u8]) -> String {
    format!("sha-256:{}", sha256_hex(bytes))
}

/// One entry of `files.jsonl`: a file's digest and, where the store keeps its bytes, their path.
#[derive(Clone, Debug)]
pub struct Listed {
    pub digest: String,
    pub path: Option<String>,
    /// The whole value of the last line with this digest: where a file the store only names can be found is in it.
    /// `design/briefs/WORDS.md`, 4.3.
    pub value: Value,
}

/// One row, as far as checking it goes.
#[derive(Clone, Debug)]
pub struct Row {
    pub record: String,
    /// The digest of the record, and then of each file it cites.
    pub evidence: Vec<String>,
    pub cites: Vec<String>,
}

/// One record that gets no row, and why.
#[derive(Clone, Debug)]
pub struct Waiting {
    pub record: String,
    pub why: Vec<String>,
}

/// The rows and the waiting lines made from what a store holds, before anything is written.
struct Made {
    rows: Vec<Row>,
    waiting: Vec<Waiting>,
    rows_text: String,
    waiting_text: String,
}

#[derive(Debug)]
pub struct Store {
    /// The store's folder, as `pathlib` writes it.
    given: String,
    /// `files.jsonl`, by digest, in the order first seen.
    pub files: Vec<Listed>,
    /// `also.json`: the stores this one stands on.
    also: Vec<String>,
    /// The records those stores have a row for, and the files they list.
    rowed: HashSet<String>,
    listed: HashSet<String>,
    /// The ids of the records, in the order of their file names.
    ids: Vec<String>,
    bytes: HashMap<String, Vec<u8>>,
    /// The lines of `rows.jsonl` and `waiting.jsonl`, as they were found.
    rows_found: Vec<Value>,
    waiting_found: Vec<Value>,
    pub rows: Vec<Row>,
    pub waiting: Vec<Waiting>,
}

fn unreadable(name: &str) -> Refusal {
    Refusal(format!("unreadable: {name}"))
}

fn cannot_read(at: &Path, e: std::io::Error) -> Refusal {
    Refusal(format!("cannot_read: {}: {e}", at.display()))
}

/// Where Python's `str.splitlines` ends a line.
fn ends_a_line(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Whether the system says something is at a path. Where it will not say, nothing is, as for Python's
/// `Path.exists`: a store given as a file has no `files.jsonl`.
fn is_there(at: &Path) -> bool {
    std::fs::metadata(at).is_ok()
}

/// The lines of a `.jsonl` file, each one value. A file that is not there has none.
fn lines(at: &Path, name: &str) -> Result<Vec<Value>, Refusal> {
    if !is_there(at) {
        return Ok(Vec::new());
    }
    let bytes = std::fs::read(at).map_err(|e| cannot_read(at, e))?;
    let text = std::str::from_utf8(&bytes).map_err(|_| unreadable(name))?;
    text.split(ends_a_line)
        .filter(|piece| !piece.is_empty())
        .map(|piece| read(piece.as_bytes()).ok_or_else(|| unreadable(name)))
        .collect()
}

/// A store's `files.jsonl`: one entry a digest, in the order first seen. A later line with the same digest takes the
/// place of the earlier one's value and keeps its place. A file that is not there lists nothing. This is the one
/// reader of that file: `Store::open` uses it, and so do the program and the module of `design/briefs/WORDS.md`.
pub fn listed(folder: &Path) -> Result<Vec<Listed>, Refusal> {
    let mut files: Vec<Listed> = Vec::new();
    for v in lines(&folder.join("files.jsonl"), "files.jsonl")? {
        let digest = v.str_of("digest").ok_or_else(|| unreadable("files.jsonl"))?.to_string();
        let path = match v.get("path") {
            None => None,
            Some(p) => Some(p.as_str().ok_or_else(|| unreadable("files.jsonl"))?.to_string()),
        };
        match files.iter().position(|f| f.digest == digest) {
            Some(earlier) => {
                files[earlier].path = path;
                files[earlier].value = v;
            }
            None => files.push(Listed { digest, path, value: v }),
        }
    }
    Ok(files)
}

/// A list of strings, where the value is one.
fn strings(v: Option<&Value>) -> Option<Vec<String>> {
    v?.as_list()?.iter().map(|x| x.as_str().map(str::to_string)).collect()
}

impl Store {
    fn at(&self, more: &[&str]) -> PathBuf {
        more.iter().fold(PathBuf::from(&self.given), |p, x| p.join(x))
    }

    /// A store as its folder has it. A folder that is not there is a store with nothing in it.
    pub fn open(given: &str, schema: &Schema) -> Result<Store, Refusal> {
        let mut s = Store {
            given: written(given, &[]),
            files: Vec::new(),
            also: Vec::new(),
            rowed: HashSet::new(),
            listed: HashSet::new(),
            ids: Vec::new(),
            bytes: HashMap::new(),
            rows_found: Vec::new(),
            waiting_found: Vec::new(),
            rows: Vec::new(),
            waiting: Vec::new(),
        };
        s.files = listed(Path::new(&s.given))?;
        s.rows_found = lines(&s.at(&["rows.jsonl"]), "rows.jsonl")?;
        s.waiting_found = lines(&s.at(&["waiting.jsonl"]), "waiting.jsonl")?;
        let records = s.at(&["records"]);
        if records.is_dir() {
            for entry in std::fs::read_dir(&records).map_err(|e| cannot_read(&records, e))? {
                let entry = entry.map_err(|e| cannot_read(&records, e))?;
                let at = entry.path();
                let Ok(name) = entry.file_name().into_string() else {
                    return Err(Refusal(format!("name_not_utf8: {}", at.display())));
                };
                let id = name.strip_suffix(".json").filter(|id| schema.is_id(&Value::Str(id.to_string())));
                let Some(id) = id.filter(|_| at.is_file()) else {
                    return Err(Refusal(format!("not_a_record_file: records/{name}")));
                };
                let bytes = std::fs::read(&at).map_err(|e| cannot_read(&at, e))?;
                s.ids.push(id.to_string());
                s.bytes.insert(id.to_string(), bytes);
            }
        }
        s.sort_ids();
        let also = s.at(&["also.json"]);
        if is_there(&also) {
            let bytes = std::fs::read(&also).map_err(|e| cannot_read(&also, e))?;
            s.also = strings(read(&bytes).as_ref()).ok_or_else(|| unreadable("also.json"))?;
        }
        // what the stores this one stands on give it
        for entry in &s.also {
            let name = written(entry, &["rows.jsonl"]);
            for v in lines(&s.at(&[entry, "rows.jsonl"]), &name)? {
                let record = v.get("payload").and_then(|p| p.str_of("record"));
                s.rowed.insert(record.ok_or_else(|| unreadable(&name))?.to_string());
            }
            let name = written(entry, &["files.jsonl"]);
            for v in lines(&s.at(&[entry, "files.jsonl"]), &name)? {
                s.listed.insert(v.str_of("digest").ok_or_else(|| unreadable(&name))?.to_string());
            }
        }
        Ok(s)
    }

    /// The order of the record files' names, which is not always the order of their ids.
    fn sort_ids(&mut self) {
        self.ids.sort_by_cached_key(|id| format!("{id}.json"));
    }

    /// How many records the store holds.
    pub fn records(&self) -> usize {
        self.ids.len()
    }

    /// For `check`: the rows and the waiting lines are the ones the store's two files hold.
    pub fn take_rows_as_found(&mut self) -> Result<(), Refusal> {
        for v in &self.rows_found {
            let payload = v.get("payload");
            let record = payload.and_then(|p| p.str_of("record"));
            let evidence = strings(payload.and_then(|p| p.get("evidence_refs")));
            match (record, evidence, strings(v.get("cites"))) {
                // a row of a record held here names that record's digest first, so it names something
                (Some(record), Some(evidence), _) if evidence.is_empty() && self.bytes.contains_key(record) => {
                    return Err(unreadable("rows.jsonl"));
                }
                (Some(record), Some(evidence), Some(cites)) => {
                    self.rows.push(Row { record: record.to_string(), evidence, cites })
                }
                _ => return Err(unreadable("rows.jsonl")),
            }
        }
        for v in &self.waiting_found {
            match (v.str_of("record"), strings(v.get("why"))) {
                (Some(record), Some(why)) => self.waiting.push(Waiting { record: record.to_string(), why }),
                _ => return Err(unreadable("waiting.jsonl")),
            }
        }
        Ok(())
    }

    /// Copy records in from folders, then write the rows again. Every file is read, and the rows are
    /// made, before anything is written: a refusal leaves the store as it was.
    pub fn add<S: AsRef<str>>(&mut self, folders: &[S], schema: &Schema) -> Result<(), Refusal> {
        let mut incoming: Vec<(String, Vec<u8>)> = Vec::new();
        for folder in folders {
            let folder = Path::new(folder.as_ref());
            let mut names: Vec<String> = Vec::new();
            if let Ok(entries) = std::fs::read_dir(folder) {
                for entry in entries {
                    let entry = entry.map_err(|e| cannot_read(folder, e))?;
                    let Ok(name) = entry.file_name().into_string() else {
                        return Err(Refusal(format!("name_not_utf8: {}", entry.path().display())));
                    };
                    if name.ends_with(".json") {
                        names.push(name);
                    }
                }
            }
            names.sort();
            for name in names {
                let at = folder.join(&name);
                if !at.is_file() {
                    return Err(unreadable(&name));
                }
                let bytes = std::fs::read(&at).map_err(|e| cannot_read(&at, e))?;
                let value = read(&bytes).ok_or_else(|| unreadable(&name))?;
                let id = match value.get("id") {
                    Some(id) if schema.is_id(id) => id.as_str().unwrap_or_default().to_string(),
                    _ => return Err(Refusal(format!("{name} has no proper id"))),
                };
                if !schema.fits(&value) {
                    return Err(Refusal(format!("does_not_fit: {name}")));
                }
                // a record already here, or given earlier in this call, must have the same bytes
                match self.bytes.get(&id) {
                    Some(held) if *held != bytes => {
                        return Err(Refusal(format!(
                            "{id} is already here and says something else: take the old one back first"
                        )));
                    }
                    Some(_) => {}
                    None => {
                        self.ids.push(id.clone());
                        self.bytes.insert(id.clone(), bytes.clone());
                    }
                }
                incoming.push((id, bytes));
            }
        }
        self.sort_ids();
        let made = self.plan(schema)?;
        let records = self.at(&["records"]);
        std::fs::create_dir_all(&records).map_err(|e| cannot_read(&records, e))?;
        for (id, bytes) in incoming {
            let at = records.join(format!("{id}.json"));
            std::fs::write(&at, bytes).map_err(|e| cannot_read(&at, e))?;
        }
        self.write(made, None)
    }

    /// Write `rows.jsonl` and `waiting.jsonl` again from what is there: in the store, or in `to`.
    pub fn make(&mut self, schema: &Schema, to: Option<&str>) -> Result<(), Refusal> {
        let (rows, waiting) = self.made(schema)?;
        self.put(&rows, &waiting, to)
    }

    /// The text `make` writes to `rows.jsonl` and to `waiting.jsonl`, in that order, and nothing written. After it,
    /// `check` reads the rows made, as it does after `make`. `design/briefs/NODE.md`, 4.1.
    pub fn made(&mut self, schema: &Schema) -> Result<(String, String), Refusal> {
        if !Path::new(&self.given).is_dir() {
            return Err(Refusal(format!("not_a_store: {}", self.given)));
        }
        let Made { rows, waiting, rows_text, waiting_text } = self.plan(schema)?;
        self.rows = rows;
        self.waiting = waiting;
        Ok((rows_text, waiting_text))
    }

    fn write(&mut self, made: Made, to: Option<&str>) -> Result<(), Refusal> {
        self.put(&made.rows_text, &made.waiting_text, to)?;
        self.rows = made.rows;
        self.waiting = made.waiting;
        Ok(())
    }

    /// The two files, written in the store or in `to`.
    fn put(&self, rows: &str, waiting: &str, to: Option<&str>) -> Result<(), Refusal> {
        let dir = PathBuf::from(to.unwrap_or(&self.given));
        std::fs::create_dir_all(&dir).map_err(|e| cannot_read(&dir, e))?;
        for (name, text) in [("rows.jsonl", rows), ("waiting.jsonl", waiting)] {
            let at = dir.join(name);
            std::fs::write(&at, text).map_err(|e| cannot_read(&at, e))?;
        }
        Ok(())
    }

    /// The rows and the waiting lines, from the records held. Nothing is written.
    fn plan(&self, schema: &Schema) -> Result<Made, Refusal> {
        let mut records: Vec<Record> = Vec::with_capacity(self.ids.len());
        for id in &self.ids {
            let (name, bytes) = (format!("records/{id}.json"), &self.bytes[id]);
            let value = read(bytes).ok_or_else(|| unreadable(&name))?;
            if !schema.fits(&value) {
                return Err(Refusal(format!("does_not_fit: {name}")));
            }
            if value.str_of("id") != Some(id.as_str()) {
                return Err(Refusal(format!("not_a_record_file: {name}")));
            }
            records.push(Record::new(value, sha256_hex(bytes), schema));
        }
        let mine = Folder { held: records.iter().map(|r| r.digest.clone()).collect(), records, bad: Vec::new() };
        let mut others: Vec<Folder> = Vec::with_capacity(self.also.len());
        for entry in &self.also {
            others.push(Folder::load(&written(&self.given, &[entry, "records"]), schema)?);
        }
        // 1. the answers
        let answers = check(&mine, &others.iter().collect::<Vec<_>>());
        let here: HashSet<&str> = self.files.iter().map(|f| f.digest.as_str()).collect();
        let found = |d: &str| here.contains(d) || self.listed.contains(d);

        // 2. and 3. what each answer comes to once the files this store lists count as held, and what
        // each record cites
        struct Left<'a> {
            r: &'a Record,
            word: Word,
            why: Vec<&'static str>,
            cites: Vec<String>,
        }
        let mut left: Vec<Left> = Vec::with_capacity(mine.records.len());
        for r in &mine.records {
            let answer = &answers[&r.id];
            let mut why = answer.why.clone();
            if r.files().all(|hex| found(&format!("sha-256:{hex}"))) {
                why.retain(|w| *w != "file_not_held");
            }
            let word = if answer.word == Word::Pending && why.is_empty() { Word::Holds } else { answer.word };
            left.push(Left { r, word, why, cites: r.cites() });
        }
        left.sort_by(|a, b| a.r.id.cmp(&b.r.id));

        // 4. and 5. a row for each record that can have one, after the rows it cites
        let (mut rows, mut rows_text) = (Vec::new(), String::new());
        let mut done: HashSet<&str> = HashSet::new();
        loop {
            let has_row = |c: &String| done.contains(c.as_str()) || self.rowed.contains(c);
            let (ready, later): (Vec<Left>, Vec<Left>) =
                left.into_iter().partition(|x| x.word != Word::Pending && x.cites.iter().all(has_row));
            left = later;
            if ready.is_empty() {
                break;
            }
            for x in ready {
                let mut evidence = vec![format!("sha-256:{}", x.r.digest)];
                for hex in x.r.files() {
                    let d = format!("sha-256:{hex}");
                    if !evidence.contains(&d) {
                        evidence.push(d);
                    }
                }
                let payload = Out::Obj(vec![
                    ("type", Out::Str("scores".into())),
                    ("dimension", Out::Str(format!("study:{}:v1", x.r.kind.word()))),
                    ("spec", Out::Str(x.r.value.str_of("spec").unwrap_or_default().into())),
                    ("record", Out::Str(x.r.id.clone())),
                    ("score", Out::Int(if x.word == Word::Holds { ONE } else { -ONE })),
                    ("evidence_refs", Out::strs(&evidence)),
                ]);
                let mut row = vec![
                    ("spec", Out::Str(SPEC.into())),
                    ("payload", payload),
                    ("cites", Out::strs(&x.cites)),
                    ("needs", Out::strs(&LATER)),
                ];
                if !x.why.is_empty() {
                    row.push(("checks", Out::strs(&x.why)));
                }
                rows_text.push_str(&line(&Out::Obj(row)));
                rows.push(Row { record: x.r.id.clone(), evidence, cites: x.cites });
                done.insert(x.r.id.as_str());
            }
        }
        // 6. what is left waits
        let (mut waiting, mut waiting_text) = (Vec::new(), String::new());
        for x in left {
            let why: Vec<String> = if x.why.is_empty() {
                vec!["cites_a_record_with_no_row".to_string()]
            } else {
                x.why.iter().map(|w| w.to_string()).collect()
            };
            let cites: Vec<&String> =
                x.cites.iter().filter(|c| !done.contains(c.as_str()) && !self.rowed.contains(*c)).collect();
            let out = Out::Obj(vec![
                ("record", Out::Str(x.r.id.clone())),
                ("why", Out::strs(&why)),
                ("cites", Out::strs(&cites)),
            ]);
            waiting_text.push_str(&line(&out));
            waiting.push(Waiting { record: x.r.id.clone(), why });
        }
        Ok(Made { rows, waiting, rows_text, waiting_text })
    }

    /// Is every digest right, and does every row follow the rows it cites: one line for each thing wrong.
    pub fn check(&self) -> Vec<String> {
        let here: HashSet<&str> = self.files.iter().map(|f| f.digest.as_str()).collect();
        let mut bad = Vec::new();
        for entry in &self.also {
            if !self.at(&[entry, "records"]).is_dir() {
                bad.push(format!("{}: a store this one stands on isn't there", written(&self.given, &[entry])));
            }
        }
        let mut done: HashSet<&str> = HashSet::new();
        for row in &self.rows {
            let i = &row.record;
            if !self.bytes.get(i).is_some_and(|b| row.evidence.first() == Some(&digest(b))) {
                bad.push(format!("{i}: the record isn't the one its row names"));
            }
            for c in &row.cites {
                if !done.contains(c.as_str()) && !self.rowed.contains(c) {
                    bad.push(format!("{i}: cites {c}, which has no row before it"));
                }
            }
            for d in row.evidence.iter().skip(1) {
                if !here.contains(d.as_str()) && !self.listed.contains(d) {
                    bad.push(format!("{i}: nobody says where {d} is"));
                }
            }
            done.insert(i);
        }
        let waits: HashSet<&str> = self.waiting.iter().map(|w| w.record.as_str()).collect();
        for i in &self.ids {
            if !done.contains(i.as_str()) && !waits.contains(i.as_str()) {
                bad.push(format!("{i}: no row, and no reason"));
            }
        }
        for f in &self.files {
            if let Some(path) = &f.path {
                let at = self.at(&[path]);
                let same = at.is_file() && std::fs::read(&at).is_ok_and(|b| digest(&b) == f.digest);
                if !same {
                    bad.push(format!("{path}: not the file its digest names"));
                }
            }
        }
        bad
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_end_where_python_ends_them() {
        let cut = |t: &str| t.split(ends_a_line).filter(|p| !p.is_empty()).map(str::to_string).collect::<Vec<_>>();
        assert_eq!(cut("a\nb\r\nc\rd\n\n"), ["a", "b", "c", "d"]);
        assert_eq!(cut("a\u{2028}b\u{85}c\u{c}d"), ["a", "b", "c", "d"]);
        assert_eq!(cut("a\tb c"), ["a\tb c"]);
    }
}
