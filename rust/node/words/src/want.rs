//! What the stores want, and where each is named: `design/briefs/WORDS.md`, 4.3.
//!
//! A store is read by the crate of brief 1, which refuses what it refuses. What is used after that is the store's
//! `files`, as that crate's one reader gives them, and its records, read again here for the files they reference.

use crate::blobs;
use crate::git::Git;
use ciris_study::check::{sha256_hex, written, Record};
use ciris_study::json::{read, Value};
use ciris_study::schema::Schema;
use ciris_study::store::{Listed, Store as Crate};
use ciris_study::Refusal;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Where the caller said a repository is: the text of a `--source`, cut at its first `=`.
pub struct Source {
    /// A store's `repo` text, exactly.
    pub name: String,
    /// Whatever git takes as a repository.
    pub at: String,
}

/// A place a store names for a file: a repository text, a commit and a path, each as the store has it.
#[derive(Clone, PartialEq, Eq)]
pub struct Place {
    pub repo: String,
    pub commit: String,
    pub at: String,
}

/// One store given, read.
pub struct Store {
    /// The store's folder, as the crate writes it.
    given: String,
    /// `files.jsonl`, by digest, in the order first seen.
    pub files: Vec<Listed>,
    /// Where each digest is in `files`, by its text.
    listed: HashMap<String, usize>,
    /// For `gather`: the files each record references, by hex digest, in the order written. The records are in the
    /// order of their ids by code point.
    references: Vec<Vec<String>>,
    /// For `pack`: the names of the record files, in the order of the names by code point.
    pub record_names: Vec<String>,
    /// Whether the store holds a digest, kept so that a file is read once however many records reference it.
    held: RefCell<HashMap<String, bool>>,
}

fn cannot_read(at: &Path, e: std::io::Error) -> Refusal {
    Refusal(format!("cannot_read: {}: {e}", at.display()))
}

impl Store {
    /// The store read as the crate reads one, by `then`, and its record files listed. A store whose path is no folder
    /// is refused before anything of it is read.
    fn open(
        given: &str,
        schema: &Schema,
        then: impl FnOnce(&mut Crate, &Schema) -> Result<(), Refusal>,
    ) -> Result<Store, Refusal> {
        let folder = written(given, &[]);
        if !Path::new(&folder).is_dir() {
            return Err(Refusal(format!("not_a_store: {folder}")));
        }
        let mut opened = Crate::open(given, schema)?;
        then(&mut opened, schema)?;
        let mut record_names: Vec<String> = vec![];
        let records = Path::new(&folder).join("records");
        if records.is_dir() {
            for entry in std::fs::read_dir(&records).map_err(|e| cannot_read(&records, e))? {
                let entry = entry.map_err(|e| cannot_read(&records, e))?;
                // The crate has read every name, so each is UTF-8 and is an id and `.json`.
                match entry.file_name().into_string() {
                    Ok(name) => record_names.push(name),
                    Err(_) => return Err(Refusal(format!("name_not_utf8: {}", entry.path().display()))),
                }
            }
        }
        record_names.sort();
        let listed = opened.files.iter().enumerate().map(|(i, f)| (f.digest.clone(), i)).collect();
        Ok(Store {
            given: folder,
            files: opened.files,
            listed,
            references: vec![],
            record_names,
            held: RefCell::new(HashMap::new()),
        })
    }

    /// For `gather`: as the crate opens a store for `rows`. Every part is read, each record must fit the schema and
    /// give its name's id, and whatever makes `rows` refuse a store is refused here. Nothing is written.
    pub fn for_gather(given: &str, schema: &Schema) -> Result<Store, Refusal> {
        let mut store = Store::open(given, schema, |opened, schema| opened.made(schema).map(|_| ()))?;
        // The records' ids, by code point: the order of the ids is not always the order of the files' names.
        let mut ids: Vec<&str> = store.record_names.iter().filter_map(|name| name.strip_suffix(".json")).collect();
        ids.sort_unstable();
        let mut references = Vec::with_capacity(ids.len());
        for id in ids {
            let name = format!("{id}.json");
            let bytes = store.record_file(&name)?;
            let value = read(&bytes).ok_or_else(|| Refusal(format!("unreadable: records/{name}")))?;
            let record = Record::new(value, sha256_hex(&bytes), schema);
            references.push(record.files().map(str::to_owned).collect());
        }
        store.references = references;
        Ok(store)
    }

    /// For `pack`: as the crate opens a store for `check`. Names and bytes only.
    pub fn for_pack(given: &str, schema: &Schema) -> Result<Store, Refusal> {
        Store::open(given, schema, |opened, _| opened.take_rows_as_found())
    }

    /// A path of the store: from its folder, or as it is where it starts with `/`.
    pub fn at(&self, path: &str) -> PathBuf {
        Path::new(&self.given).join(path)
    }

    /// The bytes of a record file.
    pub fn record_file(&self, name: &str) -> Result<Vec<u8>, Refusal> {
        let at = Path::new(&self.given).join("records").join(name);
        std::fs::read(&at).map_err(|e| cannot_read(&at, e))
    }

    /// The entry of `files` for a digest, given by its 64 hex digits.
    fn entry(&self, hex: &str) -> Option<&Listed> {
        self.listed.get(&format!("sha-256:{hex}")).map(|i| &self.files[*i])
    }

    /// The bytes of a digest the store holds: its `files` has the digest with a path, and the file at that path
    /// has the digest as its SHA-256. A file that cannot be read is not held.
    fn bytes(&self, hex: &str) -> Option<Vec<u8>> {
        let bytes = std::fs::read(self.at(self.entry(hex)?.path.as_deref()?)).ok()?;
        (sha256_hex(&bytes) == hex).then_some(bytes)
    }

    /// Whether the store holds a digest.
    fn holds(&self, hex: &str) -> bool {
        if let Some(known) = self.held.borrow().get(hex) {
            return *known;
        }
        let holds = self.bytes(hex).is_some();
        self.held.borrow_mut().insert(hex.to_owned(), holds);
        holds
    }

    /// The places the store names for a digest: none where its `files` has the digest with a path, or not at all.
    /// The entry's own `repo`, `commit` and `at` where each is a text. Then, for each item of the entry's `also`
    /// where that is a list, the entry's `repo` with the item's `commit` and `at`, where the item is an object and
    /// each is a text.
    fn places(&self, hex: &str, into: &mut Vec<Place>) {
        let Some(entry) = self.entry(hex).filter(|entry| entry.path.is_none()) else { return };
        let Some(repo) = entry.value.str_of("repo") else { return };
        let place = |from: &Value| {
            Some(Place {
                repo: repo.to_owned(),
                commit: from.str_of("commit")?.to_owned(),
                at: from.str_of("at")?.to_owned(),
            })
        };
        let also = entry.value.get("also").and_then(Value::as_list).unwrap_or_default();
        // An item that is no object has no texts, and so names no place.
        for place in std::iter::once(&entry.value).chain(also).filter_map(place) {
            // A place that was listed already, the same three texts, is not listed again.
            if !into.contains(&place) {
                into.push(place);
            }
        }
    }
}

/// What was found for a wanted digest: the first of the six that holds.
pub enum Found {
    /// The blob folder has it.
    Already,
    /// A store given holds it: its bytes, from the first such store.
    Copied(Vec<u8>),
    /// It has no place.
    Unnamed,
    /// No place of it has a repository that a `--source` names.
    NoSource,
    /// The places whose repository has a source, in order. They are asked until one gives the digest: `words` has
    /// the word of each place asked that did not, and `bytes` the file once a place gave it.
    Ask { places: Vec<Place>, words: Vec<&'static str>, bytes: Option<Vec<u8>> },
}

/// One wanted digest, by its 64 hex digits.
pub struct Wanted {
    pub hex: String,
    pub found: Found,
}

impl Wanted {
    /// The bytes to write in the blob folder, where the file was copied or fetched.
    pub fn bytes(&self) -> Option<&[u8]> {
        match &self.found {
            Found::Copied(bytes) => Some(bytes),
            Found::Ask { bytes, .. } => bytes.as_deref(),
            _ => None,
        }
    }

    /// Why the file could not be got, as its line says it, or none where it is there.
    pub fn missing(&self) -> Option<String> {
        match &self.found {
            Found::Unnamed => Some("unnamed".to_owned()),
            Found::NoSource => Some("no_source".to_owned()),
            Found::Ask { places, words, bytes: None } => {
                let asked: Vec<String> = places
                    .iter()
                    .zip(words)
                    .map(|(place, word)| format!("{}@{}:{} {word}", place.repo, place.commit, place.at))
                    .collect();
                Some(format!("not_found: {}", asked.join("; ")))
            }
            _ => None,
        }
    }
}

/// The wanted digests, each with what was found for it before anything is asked of a source.
///
/// They are found in this order: the stores as given; in a store, its records in the order of their ids; in a
/// record, the files it references in the order written. A digest is wanted where the store of the record that
/// references it does not hold it. It is wanted once, where it is first met.
pub fn wanted(stores: &[Store], blobs: &Path, sources: &[Source]) -> Vec<Wanted> {
    let mut met: HashSet<&str> = HashSet::new();
    let mut wanted: Vec<Wanted> = vec![];
    for store in stores {
        for hex in store.references.iter().flatten() {
            if store.holds(hex) || !met.insert(hex.as_str()) {
                continue;
            }
            let found = if blobs::has(blobs, hex) {
                Found::Already
            } else if let Some(bytes) = stores.iter().find_map(|other| other.bytes(hex)) {
                Found::Copied(bytes)
            } else {
                let mut places: Vec<Place> = vec![];
                for other in stores {
                    other.places(hex, &mut places);
                }
                if places.is_empty() {
                    Found::Unnamed
                } else {
                    places.retain(|place| sources.iter().any(|source| source.name == place.repo));
                    match places.is_empty() {
                        true => Found::NoSource,
                        false => Found::Ask { places, words: vec![], bytes: None },
                    }
                }
            };
            wanted.push(Wanted { hex: hex.clone(), found });
        }
    }
    wanted
}

/// Each digest that has places to ask is asked, a place at a time, until one gives it. In one turn every digest
/// that is still not given asks its next place, and the places of one repository are asked together.
pub fn fetch(wanted: &mut [Wanted], git: &mut Git, sources: &[Source]) -> Result<(), Refusal> {
    for turn in 0.. {
        // The places of this turn, by repository, in the order the repositories are first met.
        let mut asks: Vec<(&Source, Vec<(usize, Place)>)> = vec![];
        for (n, one) in wanted.iter().enumerate() {
            let Found::Ask { places, bytes: None, .. } = &one.found else { continue };
            let Some(place) = places.get(turn) else { continue };
            let Some(source) = sources.iter().find(|source| source.name == place.repo) else { continue };
            match asks.iter_mut().find(|(asked, _)| std::ptr::eq(*asked, source)) {
                Some((_, of_source)) => of_source.push((n, place.clone())),
                None => asks.push((source, vec![(n, place.clone())])),
            }
        }
        if asks.is_empty() {
            break;
        }
        for (source, of_source) in asks {
            let places: Vec<(&str, &str)> = of_source.iter().map(|(_, p)| (p.commit.as_str(), p.at.as_str())).collect();
            let gave = git.ask(&source.name, &source.at, &places)?;
            for ((n, _), gave) in of_source.iter().zip(gave) {
                let hex = wanted[*n].hex.clone();
                let Found::Ask { words, bytes, .. } = &mut wanted[*n].found else { continue };
                match gave {
                    // A file is kept only where its SHA-256 is the digest.
                    Ok(file) if sha256_hex(&file) == hex => *bytes = Some(file),
                    Ok(_) => words.push("other"),
                    Err(word) => words.push(word),
                }
            }
        }
    }
    Ok(())
}
