//! The blob folder: `design/briefs/WORDS.md`, 4.5.
//!
//! Files named by the 64 hex digits of their SHA-256, directly in it. It is the folder a node's configuration
//! names under `blobs` (`design/briefs/NODE.md`, 4.3).

use ciris_study::check::sha256_hex;
use ciris_study::Refusal;
use std::path::{Path, PathBuf};

fn cannot_read(at: &Path, e: std::io::Error) -> Refusal {
    Refusal(format!("cannot_read: {}: {e}", at.display()))
}

/// Refused where something is at the folder's path, a link followed, and is no folder. A link that points at
/// nothing has nothing there.
pub fn is_no_folder(given: &str) -> Result<(), Refusal> {
    match std::fs::metadata(given) {
        Ok(found) if !found.is_dir() => Err(Refusal(format!("not_a_folder: {given}"))),
        _ => Ok(()),
    }
}

/// The folder made where nothing is there, with the folders above it.
pub fn make(given: &str) -> Result<(), Refusal> {
    std::fs::create_dir_all(given).map_err(|e| cannot_read(Path::new(given), e))
}

/// Whether the folder has a digest: the file named by its 64 hex digits, directly in it, is a file whose bytes
/// have the digest as their SHA-256. The file is read and hashed each time it is asked.
pub fn has(folder: &Path, hex: &str) -> bool {
    std::fs::read(folder.join(hex)).is_ok_and(|bytes| sha256_hex(&bytes) == hex)
}

/// Writes files into the folder.
pub struct Writer {
    folder: PathBuf,
}

impl Writer {
    pub fn new(given: &str) -> Writer {
        Writer { folder: PathBuf::from(given) }
    }

    /// A file written under another name in the folder and then moved into place, over whatever file is there
    /// under the name. Where it cannot be, nothing is left under the other name.
    pub fn put(&mut self, hex: &str, bytes: &[u8]) -> Result<(), Refusal> {
        let file = self.folder.join(hex);
        let other = self.folder.join(format!(".{hex}.{}.new", std::process::id()));
        let moved = std::fs::write(&other, bytes).and_then(|()| std::fs::rename(&other, &file));
        moved.map_err(|e| {
            let _ = std::fs::remove_file(&other);
            cannot_read(&file, e)
        })
    }
}
