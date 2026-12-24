//! The node's own check of the words, and `words.jsonl`: `design/briefs/WORDS.md`, 4.7 and 4.8.
//!
//! A row names files by their digests, and the first is the record's own. For each head row of the node's view,
//! this says how many of those files the node holds, and what the format's checks find in the record where the
//! node holds it. A finding is the node's own report beside a row. It changes no answer and refuses no row, and it
//! never says that a record is true.

use crate::json::{self, Json};
use crate::persist::present::k5::study::{Act, Finding};
use crate::read::{self, Answers, Seen};
use crate::row::{digest_text, text_of, Entry};
use crate::Config;
use ciris_study::check::{check, FileIn, Folder, Word};
use ciris_study::json as files;
use ciris_study::schema::Schema;
use ciris_study::store::listed;
use ciris_verify_core::cde::Value;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The `spec` of a payload whose record is checked: the format's own.
const FORMAT: &str = "ciris/study/0";

/// The entries of a payload's `evidence_refs`, one by one and whatever their form: for each, its digest where the
/// entry is `[-16, 32 bytes]`, and none where it has any other form. A payload with no such list has no entry.
pub fn entries(payload: &Value) -> Vec<Option<[u8; 32]>> {
    let list = payload.get_text("evidence_refs").and_then(Value::as_array).unwrap_or_default();
    list.iter()
        .map(|entry| match entry.as_array()? {
            [Value::Nint(15), Value::Bytes(digest)] => <[u8; 32]>::try_from(digest.as_slice()).ok(),
            _ => None,
        })
        .collect()
}

/// What a record's bytes say before any row is asked: steps 1 to 3 of the check.
enum Record {
    /// The bytes give no value, or a value that is no object.
    NotJson,
    /// The value does not fit the schema.
    NoFit,
    /// The value's `type` and `id`, and the names the record fails where `check` answers `fails` for it alone.
    Fits { kind: String, id: String, fails: Option<Vec<&'static str>> },
}

fn record_of(bytes: &[u8], schema: &Schema) -> Record {
    let Some(value) = files::read(bytes).filter(files::Value::is_obj) else {
        return Record::NotJson;
    };
    if !schema.fits(&value) {
        return Record::NoFit;
    }
    let member = |name: &str| value.str_of(name).unwrap_or_default().to_owned();
    // A folder that holds this one record, with no other folder beside it.
    let alone = FileIn { path: "record.json".to_owned(), name: "record.json".to_owned(), bytes: bytes.to_vec() };
    let answers = check(&Folder::from_files([alone], schema), &[]);
    let fails = answers.into_values().find(|answer| answer.word == Word::Fails).map(|answer| answer.why);
    Record::Fits { kind: member("type"), id: member("id"), fails }
}

/// What one writing reads. Within it a file is read and hashed once, however many rows name it, and nothing
/// found is kept for the next writing.
struct Writing<'a> {
    /// The stores and the blob folders, or none where the configuration was refused: nothing is then held.
    config: Option<&'a Config>,
    /// The format's schema, or none where the crate cannot make it: no record is then checked.
    schema: Option<&'a Schema>,
    /// The SHA-256 of each file asked so far, or none where it cannot be read.
    hashed: HashMap<PathBuf, Option<[u8; 32]>>,
    /// For each store, once it is asked: the path its `files.jsonl` gives for a digest, by the digest's text.
    lists: Vec<Option<HashMap<String, String>>>,
    /// The digests of the records to be checked.
    to_check: HashSet<[u8; 32]>,
    /// What the bytes of each such record say, by digest.
    records: HashMap<[u8; 32], Record>,
}

impl Writing<'_> {
    /// Whether the file is there and its bytes hash to the digest. A file that cannot be read is not held.
    fn has(&mut self, file: PathBuf, d: &[u8; 32]) -> bool {
        if let Some(known) = self.hashed.get(&file) {
            return known.as_ref() == Some(d);
        }
        let hash = std::fs::read(&file).ok().map(|bytes| {
            let hash: [u8; 32] = Sha256::digest(&bytes).into();
            // The bytes are in hand once: a record that is to be checked is read from them now.
            if let (true, Some(schema)) = (self.to_check.contains(&hash), self.schema) {
                self.records.entry(hash).or_insert_with(|| record_of(&bytes, schema));
            }
            hash
        });
        self.hashed.insert(file, hash);
        hash.as_ref() == Some(d)
    }

    /// The file a store's `files.jsonl` gives for a digest, taken from the store's folder, or as it is where it
    /// starts with `/`. The list is read when it is first asked, as the crate of brief 1 reads it, and where it
    /// cannot be read it lists nothing.
    fn listed(&mut self, config: &Config, store: usize, d: &[u8; 32]) -> Option<PathBuf> {
        let folder = &config.stores[store].folder;
        let list = self.lists[store].get_or_insert_with(|| {
            let entries = listed(folder).unwrap_or_default();
            entries.into_iter().filter_map(|entry| Some((entry.digest, entry.path?))).collect()
        });
        list.get(&digest_text(d)).map(|path| folder.join(path))
    }

    /// Whether the node holds an entry with the digest `d` (4.7). `record` is the row's `record` where the entry is
    /// the row's first, and none for every other entry.
    fn holds(&mut self, d: &[u8; 32], record: Option<&str>) -> bool {
        let Some(config) = self.config else {
            return false;
        };
        // 1. The record's own file in a store, where the entry is the first and the id is a name the format allows.
        let allowed = |schema: &Schema, record: &str| schema.is_id(&files::Value::Str(record.to_owned()));
        if let Some(record) = record.filter(|record| self.schema.is_some_and(|schema| allowed(schema, record))) {
            let name = format!("{record}.json");
            if config.stores.iter().any(|store| self.has(store.folder.join("records").join(&name), d)) {
                return true;
            }
        }
        // 2. The file a store lists for the digest.
        for store in 0..config.stores.len() {
            if let Some(file) = self.listed(config, store, d) {
                if self.has(file, d) {
                    return true;
                }
            }
        }
        // 3. The file named by the digest in a blob folder.
        let name = json::hex(d);
        config.blobs.iter().any(|folder| self.has(folder.join(&name), d))
    }
}

/// A head that has a line: its answer's key, which is the signer, the dimension and the record, the row itself, and
/// the entries of its payload.
type Head<'a> = (&'a (String, String, String), &'a Entry, Vec<Option<[u8; 32]>>);

/// `words.jsonl` (4.8): one line for each head that is a plain row or a `supersedes`, of each answer `one` or
/// `no_answer` in a read, in the order of the read's lines and within a line in the order of its rows. `config` is
/// none where the configuration was refused.
pub fn written(config: Option<&Config>, seen: &Seen<'_>, answers: &Answers) -> String {
    // The heads that have a line, each with its answer's key and the entries of its payload.
    let mut heads: Vec<Head<'_>> = vec![];
    for (key, answer) in answers {
        for row in read::answer_of(answer).1 {
            // A row that is a `recants` or a `withdraws` ends a record and has no score: no line. The one row of an
            // answer `ended` is such a row, and so may a head of a `no_answer` be.
            let Some(entry) = seen.entries.get(&row).filter(|entry| matches!(entry.act, Act::Plain | Act::Supersedes))
            else {
                continue;
            };
            heads.push((key, entry, entry.payload.as_ref().map(entries).unwrap_or_default()));
        }
    }
    let schema = Schema::format().ok();
    let checked =
        |entry: &Entry| schema.is_some() && text_of(entry.payload.as_ref(), "spec").as_deref() == Some(FORMAT);
    let to_check: HashSet<[u8; 32]> =
        heads.iter().filter(|(_, entry, _)| checked(entry)).filter_map(|(_, _, digests)| *digests.first()?).collect();
    let stores = config.map_or(0, |config| config.stores.len());
    let mut writing = Writing {
        config,
        schema: schema.as_ref(),
        hashed: HashMap::new(),
        lists: (0..stores).map(|_| None).collect(),
        to_check,
        records: HashMap::new(),
    };
    let mut out = String::new();
    for ((signer, dimension, record), entry, digests) in &heads {
        let mut held = 0;
        let mut words = false;
        for (n, digest) in digests.iter().enumerate() {
            // An entry of any other form is held by nothing.
            let Some(d) = digest else { continue };
            if writing.holds(d, (n == 0).then_some(record.as_str())) {
                held += 1;
                words |= n == 0;
            }
        }
        // The record is checked where the node holds the row's first entry and the payload's `spec` is the format's.
        let read = digests.first().copied().flatten().filter(|_| words && checked(entry));
        let (findings, fails) = match read.and_then(|d| writing.records.get(&d)) {
            None => (Json::Null, Json::Null),
            Some(said) => {
                let (findings, fails) = findings_of(said, dimension, record);
                (Json::texts(&findings), Json::texts(&fails))
            }
        };
        out.push_str(&json::line(&Json::obj([
            ("digests", Json::count(digests.len())),
            ("dimension", Json::text(dimension.as_str())),
            ("fails", fails),
            ("findings", findings),
            ("held", Json::count(held)),
            ("record", Json::text(record.as_str())),
            ("row", Json::text(json::hex(&entry.id.0))),
            ("score", Json::Int(i128::from(entry.score.unwrap_or_default()))),
            ("signer", Json::text(signer.as_str())),
            ("words", Json::Bool(words)),
        ])));
    }
    out
}

/// The findings of one record for one row, as the Kernel's tokens in bytewise order, and the names it fails in
/// bytewise order. Steps 3 and 4 are both asked.
fn findings_of(said: &Record, dimension: &str, record: &str) -> (Vec<&'static str>, Vec<&'static str>) {
    let mut findings: Vec<Finding> = vec![];
    let mut names: Vec<&'static str> = vec![];
    match said {
        Record::NotJson => findings.push(Finding::RecordNotJson),
        Record::NoFit => findings.push(Finding::RecordSchema),
        Record::Fits { kind, id, fails } => {
            if let Some(fails) = fails {
                findings.push(Finding::RecordFails);
                names.extend(fails);
            }
            // The type the row's `dimension` names: `study:TYPE:v1`.
            let named = dimension.strip_prefix("study:").and_then(|rest| rest.strip_suffix(":v1"));
            if named != Some(kind.as_str()) || id != record {
                findings.push(Finding::BlobNotTheRows);
            }
        }
    }
    let mut tokens: Vec<&'static str> = findings.iter().map(Finding::as_str).collect();
    tokens.sort_unstable();
    names.sort_unstable();
    (tokens, names)
}
