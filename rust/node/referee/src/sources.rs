//! The git sources of the cases: made from their description, and then read.
//!
//! `design/briefs/WORDS.md`, 4.9 and 4.10, and `rust/node/pins-words/PINS_SHAPE.md`, "Making a source". A source is a
//! bare repository of SHA-1 objects, built from `sources.json` with git's plumbing: `hash-object -w` for each blob,
//! `mktree` for each tree and `commit-tree` for each commit. Every commit's id is held to the one the description
//! writes, so a description that git reads another way stops the run.
//!
//! What a place gives is then read from the repository made, in this crate's own way and not the program's (4.4,
//! "The program's own way"): nothing is fetched and no path is given to git. One object is asked for by its id
//! (`cat-file --batch`), and the commit and the trees are read here, byte by byte, a path's parts compared with a
//! tree's names as they are written.
//!
//! Git is run for this with an environment of its own, in which nothing of the machine's configuration is read and
//! nothing of a case's environment is. So what a case's environment names (other objects, another repository) cannot
//! reach what a source gives.

use crate::hash::unhex;
use crate::script::WORDS_PINS;
use ciris_study::json::{read, Value};
use std::collections::{BTreeMap, HashMap};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::rc::Rc;

/// The author and the committer of every commit of a source.
pub const NAME: &str = "Study pins";
pub const EMAIL: &str = "pins@example.invalid";

/// What an entry of a commit's tree is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// A plain file: its bytes, and whether it may be run (mode 100755, and otherwise 100644).
    File { bytes: Vec<u8>, runs: bool },
    /// A link, mode 120000: the text it points to.
    Link(String),
    /// A commit of another repository, mode 160000: its 40 hex digits.
    Commit(String),
}

#[derive(Clone, Debug)]
pub struct Entry {
    /// Written with `/`, with no part empty.
    pub path: String,
    pub what: What,
}

#[derive(Clone, Debug)]
pub struct Commit {
    /// The id the description writes: 40 hex digits.
    pub id: String,
    /// The author's and the committer's time, in whole seconds since 1970.
    pub date: String,
    /// The message, whole.
    pub message: String,
    /// The place in the source's commits of its one parent, which is before it.
    pub parent: Option<usize>,
    pub tree: Vec<Entry>,
}

#[derive(Clone, Debug)]
pub struct Described {
    pub name: String,
    pub commits: Vec<Commit>,
}

/// Whether a text is 40 hex digits in lower case: the one form of a commit a place may have (4.4).
pub fn is_commit(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn member<'a>(v: &'a Value, name: &str) -> Result<&'a Value, String> {
    v.get(name).ok_or(format!("no member {name}"))
}

fn text<'a>(v: &'a Value, name: &str) -> Result<&'a str, String> {
    v.str_of(name).ok_or(format!("no text {name}"))
}

fn list<'a>(v: &'a Value, name: &str) -> Result<&'a [Value], String> {
    member(v, name)?.as_list().ok_or(format!("{name} is no list"))
}

fn entry(given: &Value) -> Result<Entry, String> {
    let path = text(given, "path")?.to_string();
    if path.split('/').any(str::is_empty) || path.contains('\0') {
        return Err(format!("the path {path:?} has an empty part"));
    }
    let runs = match given.get("runs") {
        None => false,
        Some(Value::Bool(runs)) => *runs,
        Some(_) => return Err(format!("{path}: runs is neither true nor false")),
    };
    let kinds = (given.str_of("text"), given.str_of("hex"), given.str_of("link"), given.str_of("commit"));
    let what = match kinds {
        (Some(text), None, None, None) => What::File { bytes: text.as_bytes().to_vec(), runs },
        (None, Some(hex), None, None) => {
            What::File { bytes: unhex(hex).ok_or(format!("{path}: its hex is not hex"))?, runs }
        }
        (None, None, Some(to), None) if !runs => What::Link(to.to_string()),
        (None, None, None, Some(id)) if !runs && is_commit(id) => What::Commit(id.to_string()),
        _ => return Err(format!("{path}: an entry has one of text, hex, link and commit, and only a file may run")),
    };
    Ok(Entry { path, what })
}

/// The sources a `sources.json` describes.
pub fn described(text_of_file: &[u8]) -> Result<Vec<Described>, String> {
    let doc = read(text_of_file).ok_or("the sources are not JSON")?;
    if doc.str_of("spec") != Some(WORDS_PINS) {
        return Err(format!("the sources are not {WORDS_PINS}"));
    }
    let mut sources: Vec<Described> = Vec::new();
    for source in list(&doc, "sources")? {
        let name = text(source, "name")?.to_string();
        // the name stands in a folder's path, and that path in the text of a setting
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(format!("a source's name is lower-case letters, and {name:?} is not"));
        }
        if sources.iter().any(|earlier| earlier.name == name) {
            return Err(format!("two sources are named {name}"));
        }
        let mut commits: Vec<Commit> = Vec::new();
        for (n, commit) in list(source, "commits")?.iter().enumerate() {
            let wrong = |why: String| format!("the source {name}, commit {n}: {why}");
            let id = text(commit, "id").map_err(wrong)?.to_string();
            if !is_commit(&id) {
                return Err(wrong(format!("the id {id:?} is not 40 hex digits")));
            }
            let date = member(commit, "date").map_err(wrong)?.as_int().map(|date| date.text());
            let date = date.filter(|date| !date.starts_with('-')).ok_or_else(|| wrong("date is no count".into()))?;
            let parent = match member(commit, "parent").map_err(wrong)? {
                Value::Null => None,
                place => Some(
                    place
                        .as_int()
                        .and_then(|place| place.as_usize())
                        .filter(|place| *place < n)
                        .ok_or_else(|| wrong("parent is not the place of an earlier commit".into()))?,
                ),
            };
            let tree = list(commit, "tree").map_err(wrong)?.iter().map(entry).collect::<Result<Vec<_>, _>>();
            let message = text(commit, "message").map_err(wrong)?.to_string();
            commits.push(Commit { id, date, message, parent, tree: tree.map_err(wrong)? });
        }
        sources.push(Described { name, commits });
    }
    Ok(sources)
}

/// Git, as this program runs it for its own work: found on this program's own `PATH`, with an environment that has a
/// `PATH`, a home that is an empty folder, and the two variables that keep the machine's configuration out.
pub struct Git {
    environment: Vec<(OsString, OsString)>,
    /// Where it is run: an empty folder that is in no repository.
    folder: PathBuf,
}

impl Git {
    /// `home` is a new and empty folder, and `empty` an empty file. Both stay as they are.
    pub fn new(home: &Path, empty: &Path) -> Result<Git, String> {
        let path = std::env::var_os("PATH").ok_or("there is no PATH to find git on")?;
        let environment = vec![
            ("PATH".into(), path),
            ("HOME".into(), home.into()),
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ("GIT_CONFIG_GLOBAL".into(), empty.into()),
            // no folder above the one git is run in is looked at for a repository
            ("GIT_CEILING_DIRECTORIES".into(), home.parent().unwrap_or(home).into()),
        ];
        let git = Git { environment, folder: home.to_path_buf() };
        git.run(&["--version".as_ref()], b"", &[])
            .map_err(|why| format!("git is needed to make the sources: {why}"))?;
        Ok(git)
    }

    fn output(&self, arguments: &[&OsStr], input: &[u8], more: &[(&str, &str)]) -> Result<Output, String> {
        let wrong = |e: std::io::Error| format!("git could not be run: {e}");
        let mut child = Command::new("git")
            .args(arguments)
            .env_clear()
            .envs(self.environment.iter().map(|(name, value)| (name, value)))
            .envs(more.iter().copied())
            .current_dir(&self.folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(wrong)?;
        // what is given is small, and git reads all of it before it answers
        if let Some(mut stdin) = child.stdin.take() {
            // a command that reads nothing may have closed its end: that is no failure of this one
            let _ = stdin.write_all(input);
        }
        child.wait_with_output().map_err(wrong)
    }

    /// What git printed, where it ended with 0.
    pub fn run(&self, arguments: &[&OsStr], input: &[u8], more: &[(&str, &str)]) -> Result<Vec<u8>, String> {
        let done = self.output(arguments, input, more)?;
        if done.status.success() {
            Ok(done.stdout)
        } else {
            let said = String::from_utf8_lossy(&done.stderr);
            Err(format!("git {arguments:?} ended with {}: {}", done.status, said.trim_end()))
        }
    }

    /// The same, as one line of text without its line feed: an id.
    fn id(&self, arguments: &[&OsStr], input: &[u8], more: &[(&str, &str)]) -> Result<String, String> {
        let said = String::from_utf8(self.run(arguments, input, more)?).map_err(|_| "git printed no text")?;
        let id = said.strip_suffix('\n').unwrap_or(&said).to_string();
        if is_commit(&id) {
            Ok(id)
        } else {
            Err(format!("git {arguments:?} printed {said:?} and no id"))
        }
    }

    /// The variables git lists as belonging to one repository: `git rev-parse --local-env-vars` (4.4).
    pub fn local_variables(&self) -> Result<Vec<String>, String> {
        let said = self.run(&["rev-parse".as_ref(), "--local-env-vars".as_ref()], b"", &[])?;
        let said = String::from_utf8(said).map_err(|_| "git printed no text")?;
        Ok(said.lines().map(str::to_string).collect())
    }
}

/// One object of a source, as git gives it: its kind and its bytes.
struct Object {
    kind: String,
    bytes: Vec<u8>,
}

/// A tree of a description: what is directly in a folder.
#[derive(Default)]
struct Folder<'a> {
    folders: BTreeMap<&'a str, Folder<'a>>,
    entries: BTreeMap<&'a str, &'a What>,
}

/// One source, made.
pub struct Source {
    pub name: String,
    /// The repository's folder, with every link resolved.
    pub folder: PathBuf,
    /// The objects asked for so far, by id. None for an id the source has no object for. A source does not change
    /// once it is made, so an object is asked for once.
    objects: HashMap<String, Option<Rc<Object>>>,
}

pub struct Sources {
    git: Git,
    made: Vec<Source>,
}

impl Sources {
    /// Every source of a description, made in a folder of its own under `under`, which is there and is empty.
    pub fn make(described: &[Described], under: &Path, git: Git) -> Result<Sources, String> {
        let mut made = Vec::with_capacity(described.len());
        for source in described {
            let folder = under.join(&source.name);
            make_one(&git, source, &folder).map_err(|why| format!("the source {}: {why}", source.name))?;
            made.push(Source { name: source.name.clone(), folder, objects: HashMap::new() });
        }
        Ok(Sources { git, made })
    }

    /// The folder of the source with a name.
    pub fn folder(&self, name: &str) -> Option<&Path> {
        self.made.iter().find(|source| source.name == name).map(|source| source.folder.as_path())
    }

    /// Each source's name and its folder.
    pub fn named(&self) -> impl Iterator<Item = (&str, &Path)> {
        self.made.iter().map(|source| (source.name.as_str(), source.folder.as_path()))
    }

    /// The source whose folder this is. The folder is given with every link resolved.
    pub fn at(&self, folder: &Path) -> Option<usize> {
        self.made.iter().position(|source| source.folder == folder)
    }

    /// One object of a source by its id, which is 40 hex digits.
    fn object(&mut self, n: usize, id: &str) -> Result<Option<Rc<Object>>, String> {
        if let Some(known) = self.made[n].objects.get(id) {
            return Ok(known.clone());
        }
        let mut dir = OsString::from("--git-dir=");
        dir.push(&self.made[n].folder);
        let arguments: [&OsStr; 3] = [&dir, "cat-file".as_ref(), "--batch".as_ref()];
        let said = self.git.run(&arguments, format!("{id}\n").as_bytes(), &[])?;
        let found = parse_batch(id, &said)?.map(Rc::new);
        self.made[n].objects.insert(id.to_string(), found.clone());
        Ok(found)
    }

    /// The tree of a commit: its id. None where the source has no object by the commit's id, or has one that is no
    /// commit: a tree's id and a file's id are none (4.4, `commit`).
    pub fn tree_of(&mut self, n: usize, commit: &str) -> Result<Option<String>, String> {
        let Some(object) = self.object(n, commit)?.filter(|object| object.kind == "commit") else {
            return Ok(None);
        };
        // a commit begins with the line `tree ` and the tree's id
        let line = object.bytes.split(|b| *b == b'\n').next().unwrap_or_default();
        let id = line.strip_prefix(b"tree ").and_then(|id| std::str::from_utf8(id).ok()).filter(|id| is_commit(id));
        id.map(|id| Some(id.to_string())).ok_or(format!("the commit {commit} does not begin with its tree"))
    }

    /// The bytes of the plain file a tree has at a path, the path's parts taken as they are written. None where the
    /// tree has nothing there, or has what is no plain file: a folder, a link, a commit of another repository
    /// (4.4, `path`). None too where the source lacks an object its own tree names.
    pub fn file_at(&mut self, n: usize, tree: &str, path: &str) -> Result<Option<Vec<u8>>, String> {
        let mut tree = tree.to_string();
        let mut parts = path.split('/').peekable();
        while let Some(part) = parts.next() {
            let Some(object) = self.object(n, &tree)?.filter(|object| object.kind == "tree") else {
                return Ok(None);
            };
            let Some((mode, id)) =
                entries_of(&object.bytes)?.into_iter().find(|e| e.name == part.as_bytes()).map(|e| (e.mode, e.id))
            else {
                return Ok(None);
            };
            if parts.peek().is_some() {
                // the path goes on: what is here has to be a folder
                if mode != b"40000" {
                    return Ok(None);
                }
                tree = id;
            } else {
                // a plain file is an entry of mode 100644 or 100755
                if mode != b"100644" && mode != b"100755" {
                    return Ok(None);
                }
                let blob = self.object(n, &id)?.filter(|object| object.kind == "blob");
                return Ok(blob.map(|object| object.bytes.clone()));
            }
        }
        Ok(None)
    }
}

/// One entry of a tree, as git writes it: the mode in octal digits, the name, and the id.
struct TreeEntry<'a> {
    mode: &'a [u8],
    name: &'a [u8],
    id: String,
}

/// The entries of a tree object: each is the mode, a space, the name, a byte 0 and the 20 bytes of the id.
fn entries_of(tree: &[u8]) -> Result<Vec<TreeEntry<'_>>, String> {
    let wrong = || "a tree is not written as git writes one".to_string();
    let mut entries = Vec::new();
    let mut rest = tree;
    while !rest.is_empty() {
        let space = rest.iter().position(|b| *b == b' ').ok_or_else(wrong)?;
        let zero = rest.iter().position(|b| *b == 0).filter(|zero| *zero > space).ok_or_else(wrong)?;
        let id = rest.get(zero + 1..zero + 21).ok_or_else(wrong)?;
        entries.push(TreeEntry { mode: &rest[..space], name: &rest[space + 1..zero], id: crate::hash::hex(id) });
        rest = &rest[zero + 21..];
    }
    Ok(entries)
}

/// What `cat-file --batch` said of one id: the object, or none where it says the id is missing.
fn parse_batch(id: &str, said: &[u8]) -> Result<Option<Object>, String> {
    let wrong = || format!("git answered for the object {id} in a way that is not read here");
    let end = said.iter().position(|b| *b == b'\n').ok_or_else(wrong)?;
    let head = std::str::from_utf8(&said[..end]).map_err(|_| wrong())?;
    let words: Vec<&str> = head.split(' ').collect();
    match words.as_slice() {
        [named, "missing"] if *named == id => Ok(None),
        [named, kind, size] if *named == id => {
            let size: usize = size.parse().map_err(|_| wrong())?;
            // the bytes, and then one line feed
            let bytes = said.get(end + 1..end + 1 + size).ok_or_else(wrong)?;
            if said.len() != end + 1 + size + 1 {
                return Err(wrong());
            }
            Ok(Some(Object { kind: kind.to_string(), bytes: bytes.to_vec() }))
        }
        _ => Err(wrong()),
    }
}

/// One source, made in a folder that is not there yet.
fn make_one(git: &Git, source: &Described, folder: &Path) -> Result<(), String> {
    // no template: the repository has what git itself puts in one, and nothing the machine keeps for new ones
    let init: [&OsStr; 6] = [
        "init".as_ref(),
        "--quiet".as_ref(),
        "--bare".as_ref(),
        "--object-format=sha1".as_ref(),
        "--template=".as_ref(),
        folder.as_os_str(),
    ];
    git.run(&init, b"", &[])?;
    let mut dir = OsString::from("--git-dir=");
    dir.push(folder);
    let dir: &OsStr = &dir;
    // it gives any object by its id, and takes a filter
    for setting in ["uploadpack.allowAnySHA1InWant", "uploadpack.allowFilter"] {
        git.run(&[dir, "config".as_ref(), setting.as_ref(), "true".as_ref()], b"", &[])?;
    }

    let mut blobs: HashMap<&[u8], String> = HashMap::new();
    let mut ids: Vec<String> = Vec::with_capacity(source.commits.len());
    for (n, commit) in source.commits.iter().enumerate() {
        let wrong = |why: String| format!("commit {n}: {why}");
        // the folders a path passes through
        let mut root = Folder::default();
        for entry in &commit.tree {
            let mut at = &mut root;
            let mut parts: Vec<&str> = entry.path.split('/').collect();
            let name = parts.pop().unwrap_or_default();
            for part in parts {
                if at.entries.contains_key(part) {
                    return Err(wrong(format!("{} passes through an entry", entry.path)));
                }
                at = at.folders.entry(part).or_default();
            }
            if at.folders.contains_key(name) || at.entries.insert(name, &entry.what).is_some() {
                return Err(wrong(format!("{} is there twice, or is a folder too", entry.path)));
            }
        }
        let tree = make_tree(git, dir, &root, &mut blobs).map_err(wrong)?;
        let when = format!("{} +0000", commit.date);
        let who = [
            ("GIT_AUTHOR_NAME", NAME),
            ("GIT_AUTHOR_EMAIL", EMAIL),
            ("GIT_AUTHOR_DATE", when.as_str()),
            ("GIT_COMMITTER_NAME", NAME),
            ("GIT_COMMITTER_EMAIL", EMAIL),
            ("GIT_COMMITTER_DATE", when.as_str()),
        ];
        let mut arguments: Vec<&OsStr> = vec![dir, OsStr::new("commit-tree"), OsStr::new(&tree)];
        if let Some(parent) = commit.parent {
            arguments.extend([OsStr::new("-p"), OsStr::new(&ids[parent])]);
        }
        let id = git.id(&arguments, commit.message.as_bytes(), &who).map_err(wrong)?;
        // each id is held to the one written
        if id != commit.id {
            return Err(wrong(format!("git gives it the id {id}, and the description writes {}", commit.id)));
        }
        ids.push(id);
    }
    Ok(())
}

/// A folder of a description written as a tree, the trees under it first: its id.
fn make_tree<'a>(
    git: &Git,
    dir: &OsStr,
    folder: &Folder<'a>,
    blobs: &mut HashMap<&'a [u8], String>,
) -> Result<String, String> {
    // one line for each entry, as `ls-tree` writes one, each ended by a byte 0 so that a name is taken as it is
    let mut lines: Vec<u8> = Vec::new();
    let mut line = |mode: &str, kind: &str, id: &str, name: &str| {
        lines.extend_from_slice(format!("{mode} {kind} {id}\t{name}\0").as_bytes());
    };
    for (name, under) in &folder.folders {
        line("040000", "tree", &make_tree(git, dir, under, blobs)?, name);
    }
    for (name, what) in &folder.entries {
        let (mode, bytes): (&str, &'a [u8]) = match what {
            What::File { bytes, runs: true } => ("100755", bytes.as_slice()),
            What::File { bytes, runs: false } => ("100644", bytes.as_slice()),
            What::Link(to) => ("120000", to.as_bytes()),
            What::Commit(id) => {
                // a commit of another repository: the source does not have it
                line("160000", "commit", id, name);
                continue;
            }
        };
        let id = match blobs.get(bytes) {
            Some(id) => id.clone(),
            None => {
                let arguments: [&OsStr; 4] = [dir, "hash-object".as_ref(), "-w".as_ref(), "--stdin".as_ref()];
                let id = git.id(&arguments, bytes, &[])?;
                blobs.insert(bytes, id.clone());
                id
            }
        };
        line(mode, "blob", &id, name);
    }
    git.id(&[dir, "mktree".as_ref(), "-z".as_ref()], &lines, &[])
}

/// A path as bytes, for a name that need not be UTF-8.
pub fn path_of(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_is_read_entry_by_entry() {
        let mut tree = Vec::new();
        for (mode, name, id) in [("100644", "a b", 1u8), ("40000", "docs", 2), ("160000", "ünï", 3)] {
            tree.extend_from_slice(format!("{mode} {name}\0").as_bytes());
            tree.extend_from_slice(&[id; 20]);
        }
        let entries = entries_of(&tree).expect("three entries");
        let read: Vec<(&[u8], &[u8], &str)> = entries.iter().map(|e| (e.mode, e.name, e.id.as_str())).collect();
        let ids = ["01".repeat(20), "02".repeat(20), "03".repeat(20)];
        let want: [(&[u8], &[u8], &str); 3] =
            [(b"100644", b"a b", &ids[0]), (b"40000", b"docs", &ids[1]), (b"160000", "ünï".as_bytes(), &ids[2])];
        assert_eq!(read, want);
        assert!(entries_of(b"").expect("an empty tree").is_empty());
        // cut short: in the id, and before the byte 0
        assert!(entries_of(&tree[..tree.len() - 1]).is_err());
        assert!(entries_of(b"100644 name").is_err());
    }

    #[test]
    fn what_cat_file_says_of_one_id() {
        let id = "0d91f710ad251b7b635a8b4092c8fa66be2b6c82";
        assert!(parse_batch(id, format!("{id} missing\n").as_bytes()).expect("read").is_none());
        let found = parse_batch(id, format!("{id} blob 4\nab\n\n\n").as_bytes()).expect("read").expect("an object");
        assert_eq!((found.kind.as_str(), found.bytes.as_slice()), ("blob", &b"ab\n\n"[..]));
        let empty = parse_batch(id, format!("{id} blob 0\n\n").as_bytes()).expect("read").expect("an object");
        assert!(empty.bytes.is_empty());
        // another id, a length that is not the bytes', and nothing
        for said in [format!("{} blob 0\n\n", "1".repeat(40)), format!("{id} blob 5\nab\n"), String::new()] {
            assert!(parse_batch(id, said.as_bytes()).is_err(), "{said:?}");
        }
    }

    #[test]
    fn a_commit_is_forty_hex_digits_in_lower_case() {
        assert!(is_commit(&"0123456789abcdef".repeat(3)[..40]));
        for other in ["", "main", &"a".repeat(39), &"a".repeat(41), &"A".repeat(40), &"g".repeat(40), &"a".repeat(64)] {
            assert!(!is_commit(other), "{other:?}");
        }
    }

    #[test]
    fn a_description_is_read() {
        let one = |tree: &str| {
            format!(
                "{{\"spec\":\"{WORDS_PINS}\",\"sources\":[{{\"name\":\"a\",\"commits\":[{{\"date\":5,\"id\":\"{}\",\
                 \"message\":\"m\\n\",\"parent\":null,\"tree\":[{tree}]}}]}}]}}",
                "ab".repeat(20)
            )
        };
        let tree = "{\"path\":\"a/b\",\"text\":\"t\",\"runs\":true},{\"path\":\"c\",\"hex\":\"00ff\"},\
                    {\"path\":\"l\",\"link\":\"a/b\"},{\"path\":\"v\",\"commit\":\"0123456789abcdef0123456789abcdef01234567\"}";
        let read = described(one(tree).as_bytes()).expect("read");
        let commit = &read[0].commits[0];
        assert_eq!((read[0].name.as_str(), commit.date.as_str(), commit.parent), ("a", "5", None));
        assert_eq!(commit.tree[0].what, What::File { bytes: b"t".to_vec(), runs: true });
        assert_eq!(commit.tree[1].what, What::File { bytes: vec![0, 0xff], runs: false });
        assert_eq!(commit.tree[2].what, What::Link("a/b".into()));
        assert!(matches!(&commit.tree[3].what, What::Commit(id) if id.starts_with("0123")));
        for wrong in [
            "{\"path\":\"a\"}",
            "{\"path\":\"a\",\"text\":\"t\",\"hex\":\"00\"}",
            "{\"path\":\"a//b\",\"text\":\"t\"}",
            "{\"path\":\"\",\"text\":\"t\"}",
            "{\"path\":\"a\",\"link\":\"b\",\"runs\":true}",
            "{\"path\":\"a\",\"commit\":\"main\"}",
        ] {
            assert!(described(one(wrong).as_bytes()).is_err(), "{wrong}");
        }
    }
}
