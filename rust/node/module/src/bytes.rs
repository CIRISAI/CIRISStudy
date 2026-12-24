//! The bytes a digest names: `design/briefs/NODE.md`, 4.5.
//!
//! A row is signed only where the node holds the bytes of every digest in it. They are looked for in the store and
//! then in the blob folders, and a file is read and hashed each time it is asked.

use crate::row::{digest_of, Line};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// What one line of a store's `files.jsonl` gives for its digest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    pub path: Option<String>,
    pub repo: Option<String>,
    pub commit: Option<String>,
    pub at: Option<String>,
}

/// A store's `files.jsonl`: for each digest, what the last line with it gives.
#[derive(Clone, Debug, Default)]
pub struct Listing {
    last: HashMap<[u8; 32], Listed>,
}

impl Listing {
    /// From a store's `files.jsonl` as the crate of brief 1 read it, by its one reader (`design/briefs/WORDS.md`,
    /// 4.3). An entry whose digest is not `sha-256:` and 64 hex digits names no digest a line can have, and is passed
    /// over.
    pub fn from_entries(files: &[ciris_study::store::Listed]) -> Listing {
        let mut last = HashMap::new();
        for entry in files {
            let Some(digest) = digest_of(&entry.digest) else { continue };
            let member = |name: &str| entry.value.str_of(name).map(str::to_owned);
            last.insert(
                digest,
                Listed { path: entry.path.clone(), repo: member("repo"), commit: member("commit"), at: member("at") },
            );
        }
        Listing { last }
    }

    /// What the last line with this digest gives, or none where no line has it.
    pub fn of(&self, digest: &[u8; 32]) -> Option<&Listed> {
        self.last.get(digest)
    }
}

/// Whether the file is there and the SHA-256 of its bytes is the digest, whatever the file is named.
pub fn has(file: &Path, digest: &[u8; 32]) -> bool {
    match std::fs::read(file) {
        Ok(bytes) => Sha256::digest(&bytes).as_slice() == digest,
        Err(_) => false,
    }
}

/// The bytes of a file where it is there and they still have the digest.
pub fn bytes_of(file: &Path, digest: &[u8; 32]) -> Option<Vec<u8>> {
    let bytes = std::fs::read(file).ok()?;
    (Sha256::digest(&bytes).as_slice() == digest).then_some(bytes)
}

/// The file of the first source that has the digest `d` of the line `line` of the store at `store`, or none: the
/// digest is then not held. The sources, in order: the record's own file, where `d` is the line's first digest; the
/// file the store lists for `d`; and the file named by `d` in each blob folder.
pub fn source(store: &Path, listing: &Listing, blobs: &[PathBuf], line: &Line, d: &[u8; 32]) -> Option<PathBuf> {
    if line.evidence.first() == Some(d) {
        let file = store.join("records").join(format!("{}.json", line.record));
        if has(&file, d) {
            return Some(file);
        }
    }
    if let Some(path) = listing.of(d).and_then(|l| l.path.as_deref()) {
        let file = store.join(path);
        if has(&file, d) {
            return Some(file);
        }
    }
    let name = crate::json::hex(d);
    blobs.iter().map(|folder| folder.join(&name)).find(|file| has(file, d))
}
