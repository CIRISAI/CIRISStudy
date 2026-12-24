//! The node's own check of the records its head rows name, and `words.jsonl`.
//!
//! `design/briefs/WORDS.md`, 4.7 and 4.8. For each head row that says something, the module says which entries of its
//! `evidence_refs` the node holds, and where it holds the first, what the format's checker finds in those bytes.
//!
//! Four things are asked of `ciris-study` and are not read a second time here: a store's `files.jsonl`
//! (`store::listed`), whether a value fits the schema, the rules a record fails alone (`check::check`), and whether
//! a text is a name the format's id allows (`Schema::is_id`). 4.10 names the second and the third, and 4.7 the
//! first. So a pin of `words.jsonl` is no second reading of those. What is this crate's own: which rows have a line,
//! which files are asked for a digest and in what order, when a record is checked, and the four tokens.

use crate::config::{Config, Read};
use crate::hash::{hex, sha256, Hash};
use crate::held::{Held, Looked};
use crate::json::{line, Json};
use crate::kernel::{Act, Answer};
use crate::rows::{entries_of, Id};
use ciris_study::check::{check, sha256_hex, Folder, Record, Word};
use ciris_study::json::{read, Value};
use ciris_study::schema::Schema;
use ciris_study::store::{listed, Listed};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// The file's name, in the node's `study` folder.
pub const NAME: &str = "words.jsonl";

/// The `spec` a payload has where its record is checked.
pub const FORMAT: &str = "ciris/study/0";

/// The Kernel's four tokens, as CIRISKernel's `Finding::as_str` writes them. The test file holds these to that text.
pub const NOT_JSON: &str = "study_record_not_json";
pub const SCHEMA: &str = "study_record_schema";
pub const FAILS: &str = "study_record_fails";
pub const NOT_THE_ROWS: &str = "study_blob_not_the_rows";

/// What the check of a record's bytes gave: the tokens in bytewise order, and the names the record fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    pub findings: Vec<&'static str>,
    pub fails: Vec<String>,
}

/// The check of the bytes a row's first entry names (4.7), for a row with this `dimension` and this `record`.
pub fn checked(bytes: &[u8], dimension: &str, record: &str, schema: &Schema) -> Checked {
    let only = |token: &'static str| Checked { findings: vec![token], fails: Vec::new() };
    // 1. read as brief 1's 4.2 reads a file: no value, or a value that is no object, and nothing more is asked
    let Some(value) = read(bytes).filter(Value::is_obj) else {
        return only(NOT_JSON);
    };
    // 2. the schema, and nothing more is asked
    if !schema.fits(&value) {
        return only(SCHEMA);
    }
    let mut findings: BTreeSet<&'static str> = BTreeSet::new();
    // 4. the value's `type` is the one the row's `dimension` names, and its `id` is the row's `record`. Read before
    // the value is given away to step 3: both steps are asked, whatever the other gives.
    let named = value.str_of("type").map(|kind| format!("study:{kind}:v1"));
    if named.as_deref() != Some(dimension) || value.str_of("id") != Some(record) {
        findings.insert(NOT_THE_ROWS);
    }
    // 3. `check` of a folder that holds this one record, with no folder beside it. The folder holds the one file, so
    // the one digest. The answer is under the id the value gives, which need not be the row's `record`.
    let one = Record::new(value, sha256_hex(bytes), schema);
    let id = one.id.clone();
    let folder = Folder { held: std::iter::once(one.digest.clone()).collect(), records: vec![one], bad: Vec::new() };
    let mut fails: Vec<String> = Vec::new();
    if let Some(answer) = check(&folder, &[]).get(&id).filter(|answer| answer.word == Word::Fails) {
        findings.insert(FAILS);
        fails = answer.why.iter().map(|name| name.to_string()).collect();
        fails.sort_unstable();
    }
    // a `BTreeSet` of texts gives them in bytewise order
    Checked { findings: findings.into_iter().collect(), fails }
}

/// A file that was read: the SHA-256 of its bytes, and the bytes.
type Found = Rc<(Hash, Vec<u8>)>;

/// The files read in one writing: each is read and hashed once, however many rows name it, and nothing is kept for
/// the next writing (4.8).
struct Reading<'a> {
    /// None where the configuration was refused: no store and no blob folder is known, and nothing is held.
    config: Option<&'a Config>,
    /// A file's bytes and their SHA-256, or none where it cannot be read.
    files: HashMap<PathBuf, Option<Found>>,
    /// Each store's `files.jsonl`, read when it is first asked. One that cannot be read lists nothing.
    lists: Vec<Option<Vec<Listed>>>,
}

impl<'a> Reading<'a> {
    fn new(config: Option<&'a Config>) -> Reading<'a> {
        Reading { config, files: HashMap::new(), lists: vec![None; config.map_or(0, |c| c.stores.len())] }
    }

    /// The bytes of a file where their SHA-256 is the digest.
    fn with(&mut self, file: PathBuf, digest: &Hash) -> Option<Found> {
        let read = self
            .files
            .entry(file)
            .or_insert_with_key(|file| std::fs::read(file).ok().map(|bytes| Rc::new((sha256(&bytes), bytes))));
        read.as_ref().filter(|found| found.0 == *digest).cloned()
    }

    /// The `path` a store's `files` gives for a digest: a text, in the entry that has the digest as a store writes
    /// one, `sha-256:` and 64 hex.
    fn listed_path(&mut self, n: usize, folder: &Path, digest: &Hash) -> Option<String> {
        let list = self.lists[n].get_or_insert_with(|| listed(folder).unwrap_or_default());
        let written = format!("sha-256:{}", hex(digest));
        list.iter().find(|entry| entry.digest == written).and_then(|entry| entry.path.clone())
    }

    /// The bytes the node holds for one entry of a head row's `evidence_refs`, or none where it does not hold the
    /// entry. The three kinds of place are asked in 4.7's order, and the first file that has the digest gives them.
    fn held(&mut self, digest: &Hash, first: bool, record: &str, schema: &Schema) -> Option<Found> {
        let config = self.config?;
        // 1. the record's own file, in a store of the configuration: for the row's first entry alone, and only where
        // `record` is a name the format's id allows. A `record` such as `../../q/records/q.a` is no such name, and
        // no file is asked for it, though read as a path from a store's `records` it leads to one.
        if first && schema.is_id(&Value::Str(record.to_string())) {
            for store in &config.stores {
                let file = store.folder.join("records").join(format!("{record}.json"));
                if let Some(found) = self.with(file, digest) {
                    return Some(found);
                }
            }
        }
        // 2. the file at the `path` a store's `files` gives for the digest: from the store's folder, or as it is
        // where it starts with `/`. `Path::join` does both.
        for (n, store) in config.stores.iter().enumerate() {
            if let Some(path) = self.listed_path(n, &store.folder, digest) {
                if let Some(found) = self.with(store.folder.join(path), digest) {
                    return Some(found);
                }
            }
        }
        // 3. the file named by the digest's 64 hex digits in a blob folder
        let name = hex(digest);
        for folder in &config.blobs {
            if let Some(found) = self.with(folder.join(&name), digest) {
                return Some(found);
            }
        }
        None
    }
}

/// One line: a head that is a plain row or a `supersedes`, under the answer it is a head of.
fn line_of(
    reading: &mut Reading,
    held: &Held,
    key: &(String, String, String),
    id: &Id,
    schema: &Schema,
) -> Option<String> {
    let entry = held.entry(id)?;
    // a `recants` or a `withdraws` ends a record and has no score: it has no line (4.8)
    if !matches!(entry.facts.act, Some(Act::Plain | Act::Supersedes)) {
        return None;
    }
    let (signer, dimension, record) = key;
    let entries = entries_of(&entry.row.payload);
    // each entry by itself: one that is there twice is asked twice, and counted twice where it is held
    let mut first: Option<Found> = None;
    let mut count = 0usize;
    for (n, digest) in entries.iter().enumerate() {
        // an entry of another form is held by nothing
        let found = digest.as_ref().and_then(|digest| reading.held(digest, n == 0, record, schema));
        count += usize::from(found.is_some());
        if n == 0 {
            first = found;
        }
    }
    // the record is checked where the node holds the row's first entry and the payload's `spec` is the format's
    let said = entry.row.text_of("spec") == Some(FORMAT);
    let checked = first.as_ref().filter(|_| said).map(|found| checked(&found.1, dimension, record, schema));
    let (findings, fails) = match &checked {
        Some(c) => (Json::texts(&c.findings), Json::texts(&c.fails)),
        None => (Json::Null, Json::Null),
    };
    Some(line(&Json::obj([
        ("digests", Json::count(entries.len())),
        ("dimension", Json::text(dimension)),
        ("fails", fails),
        ("findings", findings),
        ("held", Json::count(count)),
        ("record", Json::text(record)),
        ("row", Json::text(&hex(id))),
        // a head the door let through that is no end has a score of 1 or of -1
        ("score", entry.facts.score.map_or(Json::Null, |score| Json::Int(i128::from(score)))),
        ("signer", Json::text(signer)),
        ("words", Json::Bool(first.is_some())),
    ])))
}

/// The text of `words.jsonl` for a read of the node's view: one line for each head that is a plain row or a
/// `supersedes`, of each answer `one` or `no_answer`, in the order of the lines of `records.jsonl`, and within a line
/// in the order of its `rows`.
pub fn written(config: &Read, held: &Held, node_view: &Looked, schema: &Schema) -> String {
    let config = match config {
        Read::Good(config) => Some(config),
        Read::NoFile | Read::Refused(_) => None,
    };
    let mut reading = Reading::new(config);
    let mut text = String::new();
    for (key, answer) in &node_view.answers {
        let heads: &[Id] = match answer {
            Answer::One(head) => std::slice::from_ref(head),
            Answer::NoAnswer(heads) => heads,
            // an ended record has one head, which is a `recants` or a `withdraws`
            Answer::Ended(_) => &[],
        };
        for head in heads {
            text.extend(line_of(&mut reading, held, key, head, schema));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIMENSION: &str = "study:statement:v1";

    fn schema() -> Schema {
        Schema::format().expect("the format's schema")
    }

    #[test]
    fn bytes_that_are_no_object_are_not_json() {
        let schema = schema();
        for bytes in [&b""[..], b"{", b"[]", b"5", b"null", b"\"a\"", b"\xff", b"{\"a\":1,\"a\":2}"] {
            let got = checked(bytes, DIMENSION, "a.b", &schema);
            assert_eq!((got.findings.as_slice(), got.fails.len()), (&[NOT_JSON][..], 0), "{bytes:?}");
        }
    }

    #[test]
    fn an_object_that_does_not_fit_is_asked_nothing_more() {
        let schema = schema();
        // an object that is no record: its `id` is not the row's and it has no `type`, and step 4 is not asked
        for bytes in [&b"{}"[..], b"{\"id\":\"other\",\"type\":\"link\"}"] {
            let got = checked(bytes, DIMENSION, "a.b", &schema);
            assert_eq!((got.findings.as_slice(), got.fails.len()), (&[SCHEMA][..], 0));
        }
    }

    #[test]
    fn the_tokens_come_in_bytewise_order() {
        let mut tokens = [NOT_JSON, SCHEMA, FAILS, NOT_THE_ROWS];
        tokens.sort_unstable();
        assert_eq!(tokens, [NOT_THE_ROWS, FAILS, NOT_JSON, SCHEMA]);
    }
}
