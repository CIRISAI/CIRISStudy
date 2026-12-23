//! The bytes a digest names: `design/briefs/NODE.md`, 4.5.
//!
//! A source has a digest where its file is there and the SHA-256 of the file's bytes is the digest, whatever the file
//! is named. A file is read and hashed each time it is asked.

use crate::hash::{hex, sha256, Hash};
use crate::json::read_lines;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A digest as a line of a store writes it: `sha-256:` and 64 hex digits.
pub fn written(digest: &Hash) -> String {
    format!("sha-256:{}", hex(digest))
}

/// What the last line of a store's `files.jsonl` with a digest gives: each text it has of these four.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    pub path: Option<String>,
    pub repo: Option<String>,
    pub commit: Option<String>,
    pub at: Option<String>,
}

/// A store's `files.jsonl`, by digest as written: the last line with each digest. A file that is not there, or that
/// the store's own reader would refuse, lists nothing.
pub fn listed(folder: &Path) -> HashMap<String, Listed> {
    let mut by_digest = HashMap::new();
    let text = std::fs::read(folder.join("files.jsonl")).ok().and_then(|bytes| String::from_utf8(bytes).ok());
    for line in text.as_deref().and_then(read_lines).unwrap_or_default() {
        let text_of = |name: &str| line.str_of(name).map(str::to_string);
        if let Some(digest) = text_of("digest") {
            let last =
                Listed { path: text_of("path"), repo: text_of("repo"), commit: text_of("commit"), at: text_of("at") };
            by_digest.insert(digest, last);
        }
    }
    by_digest
}

/// The bytes of a file, where it is there and their SHA-256 is the digest.
pub fn bytes_with(file: &Path, digest: &Hash) -> Option<Vec<u8>> {
    std::fs::read(file).ok().filter(|bytes| sha256(bytes) == *digest)
}

/// One line of a store, as far as asking for its bytes goes.
pub struct Asking<'a> {
    /// The store's folder.
    pub folder: &'a Path,
    /// The line's `record`.
    pub record: &'a str,
    /// The line's first digest.
    pub first: Option<&'a Hash>,
    pub listed: &'a HashMap<String, Listed>,
    /// The blob folders, in the configuration's order.
    pub blobs: &'a [PathBuf],
}

impl Asking<'_> {
    /// The file of the first source that has a digest of the line. The sources, in order: the store's
    /// `records/RECORD.json`, where the digest is the line's first; the file at the `path` that the last line of the
    /// store's `files.jsonl` with the digest gives, taken from the store's folder; and the file named by the digest's
    /// 64 hex digits in each blob folder.
    pub fn source(&self, digest: &Hash) -> Option<PathBuf> {
        let mut sources: Vec<PathBuf> = Vec::new();
        if self.first == Some(digest) {
            sources.push(self.folder.join("records").join(format!("{}.json", self.record)));
        }
        if let Some(path) = self.listed.get(&written(digest)).and_then(|last| last.path.as_deref()) {
            sources.push(self.folder.join(path));
        }
        let name = hex(digest);
        sources.extend(self.blobs.iter().map(|folder| folder.join(&name)));
        sources.into_iter().find(|file| bytes_with(file, digest).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sources_are_asked_in_order() {
        let home = std::env::temp_dir().join(format!("study-node-referee-bytes-{}", std::process::id()));
        let (store, blobs) = (home.join("store"), home.join("blobs"));
        for folder in [store.join("records"), store.join("kept"), blobs.clone()] {
            std::fs::create_dir_all(folder).expect("a folder");
        }
        let (record, cited, other) = (b"a record".as_slice(), b"a cited file".as_slice(), b"other bytes".as_slice());
        let (d_record, d_cited, d_other) = (sha256(record), sha256(cited), sha256(other));
        std::fs::write(store.join("records/r.1.json"), record).expect("written");
        std::fs::write(store.join("kept/cited.txt"), cited).expect("written");
        std::fs::write(blobs.join(hex(&d_cited)), cited).expect("written");
        // a file under the right name with other bytes, and a listed file that an earlier line placed and the last
        // does not
        std::fs::write(blobs.join(hex(&d_record)), other).expect("written");
        std::fs::write(store.join("kept/other.txt"), other).expect("written");
        let lines = [
            format!("{{\"digest\":\"{}\",\"path\":\"kept/cited.txt\"}}", written(&d_cited)),
            format!("{{\"digest\":\"{}\",\"path\":\"kept/other.txt\"}}", written(&d_other)),
            format!("{{\"digest\":\"{}\",\"repo\":\"a/b\",\"commit\":\"c\",\"at\":\"docs/x\"}}", written(&d_other)),
        ];
        std::fs::write(store.join("files.jsonl"), lines.join("\n") + "\n").expect("written");

        let listed = listed(&store);
        let last = Listed { path: None, repo: Some("a/b".into()), commit: Some("c".into()), at: Some("docs/x".into()) };
        assert_eq!(listed.get(&written(&d_other)), Some(&last));
        let blob_folders = [blobs.clone()];
        let line =
            Asking { folder: &store, record: "r.1", first: Some(&d_record), listed: &listed, blobs: &blob_folders };
        assert_eq!(line.source(&d_record), Some(store.join("records/r.1.json")));
        assert_eq!(line.source(&d_cited), Some(store.join("kept/cited.txt")), "the store before a blob folder");
        assert_eq!(line.source(&d_other), None, "the last line gives no path");
        let another = Asking { record: "r.2", first: Some(&d_cited), ..line };
        assert_eq!(another.source(&d_record), None, "not this line's first digest, and the blob has other bytes");
        std::fs::remove_file(store.join("kept/cited.txt")).expect("removed");
        assert_eq!(another.source(&d_cited), Some(blobs.join(hex(&d_cited))));
        std::fs::remove_dir_all(&home).expect("removed");
    }
}
