//! The bytes a digest names: `design/briefs/NODE.md`, 4.5.
//!
//! A row is signed only where the node holds the bytes of every digest in it. They are looked for in the store and
//! then in the blob folders, and a file is read and hashed each time it is asked.

use crate::row::{digest_of, Line};
use ciris_study::json;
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
    /// Read from the store's folder. A file that is not there lists nothing, and a line that is no object with a
    /// digest is passed over: the crate of brief 1 has read the file before this does.
    pub fn read(store: &Path) -> Listing {
        let mut last = HashMap::new();
        let text = std::fs::read(store.join("files.jsonl")).unwrap_or_default();
        for raw in text.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
            let Some(v) = json::read(raw) else { continue };
            let Some(digest) = v.str_of("digest").and_then(digest_of) else { continue };
            let member = |name: &str| v.str_of(name).map(str::to_owned);
            last.insert(
                digest,
                Listed { path: member("path"), repo: member("repo"), commit: member("commit"), at: member("at") },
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
