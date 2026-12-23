//! The configuration: `study/stores.json` in the node's home, read once when the module starts.
//!
//! `design/briefs/NODE.md`, 4.3. Where the file is refused, the first of eight words that holds says why.

use ciris_study::json::{read, Value};
use std::path::{Path, PathBuf};

/// What the configuration, the report and `status` say they are.
pub const SPEC: &str = "ciris/study-node/0";

/// The longest interval, in seconds: a day.
pub const MAX_EVERY: usize = 86_400;

/// Where a store's rows are placed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// `self`: the signer and the nodes of its owner.
    Own,
    /// `federation`: the commons.
    Federation,
}

impl Place {
    /// The word a configuration, a report and a payload's `cohort_scope` write.
    pub fn word(self) -> &'static str {
        match self {
            Place::Own => "self",
            Place::Federation => "federation",
        }
    }
}

/// One store of the configuration.
#[derive(Clone, Debug)]
pub struct StoreAt {
    /// The path as the configuration writes it.
    pub path: String,
    pub place: Place,
    /// The folder with every link, `.` and `..` resolved: what the store is known by.
    pub folder: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Config {
    /// 0 is no interval. The referee makes a round when a script asks for one, so this is read and not used.
    pub every_seconds: u64,
    /// The blob folders, in order, each taken from the node's home where it is not absolute.
    pub blobs: Vec<PathBuf>,
    pub stores: Vec<StoreAt>,
}

/// What reading the configuration gave.
#[derive(Clone, Debug)]
pub enum Read {
    /// The file is not there: the module signs nothing, writes nothing, and still answers the routes.
    NoFile,
    /// `study_config`, with this word.
    Refused(&'static str),
    Good(Config),
}

/// Where the configuration is, in a node's home.
pub fn file(home: &Path) -> PathBuf {
    home.join("study").join("stores.json")
}

/// The configuration of a node's home.
pub fn read_config(home: &Path) -> Read {
    let bytes = match std::fs::read(file(home)) {
        Ok(bytes) => bytes,
        Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => {
            return Read::NoFile
        }
        // CHOICE: a file that is there and cannot be read is `unreadable`, as one the reader refuses is.
        Err(_) => return Read::Refused("unreadable"),
    };
    match decide(&bytes, home) {
        Ok(config) => Read::Good(config),
        Err(word) => Read::Refused(word),
    }
}

/// The eight refusals, in the order of the brief's table.
fn decide(bytes: &[u8], home: &Path) -> Result<Config, &'static str> {
    let v = read(bytes).filter(Value::is_obj).ok_or("unreadable")?;

    let named = |v: &Value, names: &[&str]| match v {
        Value::Obj(members) => members.iter().all(|(name, _)| names.contains(&name.as_str())),
        _ => true,
    };
    let entries = v.get("stores").and_then(Value::as_list);
    if !named(&v, &["spec", "every_seconds", "blobs", "stores"])
        || !entries.unwrap_or(&[]).iter().all(|store| named(store, &["path", "place"]))
    {
        return Err("member");
    }

    if v.str_of("spec") != Some(SPEC) {
        return Err("spec");
    }

    let every_seconds = match v.get("every_seconds") {
        None => 0,
        Some(n) => n.as_int().and_then(|n| n.as_usize()).filter(|n| *n <= MAX_EVERY).ok_or("every_seconds")? as u64,
    };

    let blobs: Vec<&str> = match v.get("blobs") {
        None => Vec::new(),
        Some(list) => list.as_list().and_then(|items| items.iter().map(Value::as_str).collect()).ok_or("blobs")?,
    };

    let mut stores: Vec<(&str, Place)> = Vec::new();
    for entry in entries.ok_or("stores")? {
        // an entry that is no object has no member, so it has no text `path`
        let path = entry.str_of("path").ok_or("stores")?;
        let place = match entry.get("place") {
            None => Place::Own,
            Some(Value::Str(word)) if word == "self" => Place::Own,
            Some(Value::Str(word)) if word == "federation" => Place::Federation,
            Some(_) => return Err("stores"),
        };
        stores.push((path, place));
    }

    // a path is taken as written where it is absolute, and from the node's home otherwise
    let mut found: Vec<StoreAt> = Vec::new();
    for (path, place) in stores {
        let folder = std::fs::canonicalize(home.join(path)).ok().filter(|f| f.is_dir()).ok_or("folder")?;
        found.push(StoreAt { path: path.to_string(), place, folder });
    }
    // a blob folder's path is taken as a store's is: as written where it is absolute, and from the node's home
    // otherwise (4.3). The script "the configuration" writes one both ways.
    let blobs: Vec<PathBuf> = blobs.into_iter().map(|b| home.join(b)).collect();
    if !blobs.iter().all(|b| b.is_dir()) {
        return Err("folder");
    }

    for (n, store) in found.iter().enumerate() {
        if found[..n].iter().any(|earlier| earlier.folder == store.folder) {
            return Err("twice");
        }
    }
    Ok(Config { every_seconds, blobs, stores: found })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The word a configuration is refused with in a home that has the folders `s` and `blobs` and the file `f`.
    fn word(text: &str) -> Option<&'static str> {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("study-node-referee-config-{}-{n}", std::process::id()));
        for folder in ["s", "blobs", "study"] {
            std::fs::create_dir_all(home.join(folder)).expect("a folder");
        }
        std::fs::write(home.join("f"), "a file").expect("a file");
        std::fs::write(file(&home), text).expect("the configuration");
        let got = read_config(&home);
        std::fs::remove_dir_all(&home).expect("removed");
        match got {
            Read::Refused(word) => Some(word),
            Read::Good(_) => None,
            Read::NoFile => panic!("the file was written"),
        }
    }

    #[test]
    fn the_first_word_that_holds() {
        let spec = "\"spec\":\"ciris/study-node/0\"";
        assert_eq!(word(&format!("{{{spec},\"stores\":[{{\"path\":\"s\"}}],\"blobs\":[\"blobs\"]}}")), None);
        assert_eq!(word(&format!("{{{spec},\"stores\":[],\"every_seconds\":86400}}")), None);
        assert_eq!(word("["), Some("unreadable"));
        assert_eq!(word("[]"), Some("unreadable"));
        assert_eq!(word("{\"spec\":1,\"more\":2}"), Some("member"));
        assert_eq!(word("{\"stores\":[{\"path\":\"s\",\"more\":2}]}"), Some("member"));
        assert_eq!(word("{\"stores\":[],\"every_seconds\":-1}"), Some("spec"));
        for wrong in ["-1", "86401", "1.0", "1e2", "\"60\"", "null"] {
            assert_eq!(word(&format!("{{{spec},\"every_seconds\":{wrong},\"blobs\":5}}")), Some("every_seconds"));
        }
        assert_eq!(word(&format!("{{{spec},\"blobs\":[1],\"stores\":5}}")), Some("blobs"));
        for wrong in ["5", "{}", "[\"s\"]", "[{}]", "[{\"path\":1}]", "[{\"path\":\"s\",\"place\":\"commons\"}]"] {
            assert_eq!(word(&format!("{{{spec},\"stores\":{wrong}}}")), Some("stores"), "{wrong}");
        }
        assert_eq!(
            word(&format!("{{{spec},\"stores\":[{{\"path\":\"nowhere\"}},{{\"path\":\"s\"}}]}}")),
            Some("folder")
        );
        assert_eq!(word(&format!("{{{spec},\"stores\":[{{\"path\":\"f\"}}]}}")), Some("folder"));
        assert_eq!(word(&format!("{{{spec},\"stores\":[],\"blobs\":[\"f\"]}}")), Some("folder"));
        assert_eq!(
            word(&format!("{{{spec},\"stores\":[{{\"path\":\"s\"}},{{\"path\":\"blobs/../s\"}}]}}")),
            Some("twice")
        );
    }

    #[test]
    fn no_file_is_no_refusal() {
        let home = std::env::temp_dir().join(format!("study-node-referee-config-{}-none", std::process::id()));
        assert!(matches!(read_config(&home), Read::NoFile));
    }
}
