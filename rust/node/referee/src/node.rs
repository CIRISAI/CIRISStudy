//! A node of the model, and the module started on it.
//!
//! `design/briefs/NODE.md`, 4.12: the keys held and the rows held are the node's [`Shelf`], and the module keeps the
//! configuration (4.3), what is held (4.6), the bytes each store serves (4.5) and what its last round gave (4.9).

use crate::config::{read_config, Place, Read};
use crate::hash::Hash;
use crate::held::{Held, Shelf};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A refusal: its code and its words. Words that are none are an empty text (4.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: String,
    pub words: String,
}

impl Refused {
    pub fn new(code: &str, words: &str) -> Refused {
        Refused { code: code.to_string(), words: words.to_string() }
    }
}

/// What a round gave for one store: the members of a store in `report.json` (4.9).
#[derive(Clone, Debug)]
pub struct StoreReport {
    /// The path as the configuration writes it.
    pub path: String,
    pub place: Place,
    /// The counts of record files, of lines made and of waiting lines made. None where the store did not pass step
    /// 2 of its pass.
    pub counts: Option<(usize, usize, usize)>,
    pub refused: Option<Refused>,
    /// The record of the first line that was to be signed and was not.
    pub stopped_at: Option<String>,
    /// The records of the lines signed that follow nothing, and of those that follow a row, in the order signed.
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
    /// A store that was not passed: its counts and its refusal are none, each list is empty and `unchanged` is 0.
    pub fn not_passed(path: &str, place: Place) -> StoreReport {
        StoreReport {
            path: path.to_string(),
            place,
            counts: None,
            refused: None,
            stopped_at: None,
            signed: Vec::new(),
            followed: Vec::new(),
            unchanged: 0,
            ended: Vec::new(),
            split: Vec::new(),
            unsettled: Vec::new(),
            not_held: Vec::new(),
            cites_unsigned: Vec::new(),
        }
    }

    /// The store refused before step 5 of its pass: each list is empty and `unchanged` is 0. Its counts stay.
    pub fn refuse_before_signing(&mut self, code: &str, words: &str) {
        let (path, place, counts) = (std::mem::take(&mut self.path), self.place, self.counts);
        *self =
            StoreReport { counts, refused: Some(Refused::new(code, words)), ..StoreReport::not_passed(&path, place) };
    }
}

/// What the last round gave, which the report keeps until the next one (4.9).
#[derive(Clone, Debug)]
pub struct Last {
    /// The refusal of the configuration, or of the round.
    pub refused: Option<Refused>,
    pub stopped: bool,
    /// One for each store, in the configuration's order. Empty where the configuration was refused.
    pub stores: Vec<StoreReport>,
    /// Each `dimension` and `record` the node's own key has an entry for and no line of a store has, in order. None
    /// where the configuration or the round was refused, or a store did not reach step 4 of its pass.
    pub gone: Option<Vec<(String, String)>>,
    /// The text of `wanted.jsonl`.
    pub wanted: String,
}

/// The files a store serves: for a digest, each file that was the first source to have it for a line.
pub type Served = HashMap<Hash, Vec<PathBuf>>;

/// The module, as it is from one start to the next.
pub struct Module {
    pub config: Read,
    pub held: Held,
    /// What each store of the configuration serves, in the configuration's order.
    pub served: Vec<Served>,
    /// The T of the last round that reached step 3.
    pub at: Option<u64>,
    /// None until the module has made a round that writes files.
    pub last: Option<Last>,
}

impl Module {
    /// The module made anew: it reads its configuration and holds nothing.
    pub fn start(home: &Path) -> Module {
        let config = read_config(home);
        let stores = match &config {
            Read::Good(config) => config.stores.len(),
            _ => 0,
        };
        // 4.9: `at` is the T of the last round, since the module was started, that reached step 3. It starts as none.
        Module { config, held: Held::default(), served: vec![Served::new(); stores], at: None, last: None }
    }
}

/// A node: its key, its home, its store, and the module where one is started.
pub struct Node {
    pub name: String,
    /// The node's identity reference. None where its signer has no ML-DSA-65 half.
    pub iss: Option<String>,
    /// The node's home, with every link resolved.
    pub home: PathBuf,
    pub shelf: Shelf,
    pub module: Option<Module>,
}
