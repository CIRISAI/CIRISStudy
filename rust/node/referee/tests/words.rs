//! What the referee of brief 3 does not compute the way its inputs were: `design/briefs/WORDS.md`, 4.10.
//!
//! Three things are held here. Each commit id of `sources.json` is held to git's own: whoever wrote the description
//! worked each id out from the bytes git hashes and ran no git, and here each source is made with git's plumbing and
//! git is then asked what it holds. Each blob kept in a blob folder under `stores/` is held to its name: the name was
//! given by another program's SHA-256, and here the bytes are hashed by this crate's. And the four tokens of
//! `words.jsonl` are held to the texts of `Finding::as_str` in CIRISKernel's `study.rs`, which `fixtures/` keeps byte
//! for byte.
//!
//! One thing more, because a pin of a case rests on it: what the referee reads from a source it made, object by
//! object, is held to what the description says is there and to what git lists there.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use study_node_referee::hash::{hex, sha256};
use study_node_referee::sources::{described, Described, Git, Sources, What, EMAIL, NAME};
use study_node_referee::words;

/// The pins folder of brief 3 in this repository.
const PINS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../pins-words");

/// CIRISKernel's `crates/ciris-kernel/src/study.rs`, as `fixtures/README.md` says, and its SHA-256.
const KERNEL: &[u8] = include_bytes!("fixtures/study.rs");
const KERNEL_SHA256: &str = "a2699ea593cbd1c2329b789dde564edc199e141c1111f0e4eb8407652bfa3f98";

/// A new and empty folder for one test, under the system's temporary folder. It is removed when the test ends,
/// whichever way it ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let folder = std::env::temp_dir().join(format!("study-node-referee-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        Scratch(std::fs::canonicalize(&folder).expect("the folder, with every link resolved"))
    }

    /// A new folder in it.
    fn folder(&self, name: &str) -> PathBuf {
        let at = self.0.join(name);
        std::fs::create_dir(&at).expect("a folder");
        at
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Git as this test asks it, which is not through the referee: one repository, named by its folder, with nothing of
/// the machine's configuration read.
struct Asked<'a> {
    repository: &'a Path,
    home: &'a Path,
    empty: &'a Path,
}

impl Asked<'_> {
    /// What git prints for these arguments, given this on standard input. It has to end with 0.
    fn says(&self, arguments: &[&str], input: &[u8]) -> Vec<u8> {
        let mut child = Command::new("git")
            .arg(format!("--git-dir={}", self.repository.display()))
            .args(arguments)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("a PATH"))
            .env("HOME", self.home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.empty)
            .current_dir(self.home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("git runs");
        // written from a thread of its own, so that a long answer cannot wait on a long question
        let mut stdin = child.stdin.take().expect("its standard input");
        let input = input.to_vec();
        let writer = std::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
        let done = child.wait_with_output().expect("git ends");
        writer.join().expect("the question was written");
        assert!(done.status.success(), "git {arguments:?}: {}", String::from_utf8_lossy(&done.stderr));
        done.stdout
    }

    fn text(&self, arguments: &[&str]) -> String {
        String::from_utf8(self.says(arguments, b"")).expect("git prints text")
    }

    /// The entries of a commit's tree at every depth, as `ls-tree -r` lists them: by path, the mode, the kind and
    /// the id. A folder is not listed: its files are.
    fn listed(&self, commit: &str) -> BTreeMap<String, (String, String, String)> {
        let said = self.says(&["ls-tree", "-r", "-z", commit], b"");
        let mut listed = BTreeMap::new();
        for entry in said.split(|b| *b == 0).filter(|entry| !entry.is_empty()) {
            let entry = std::str::from_utf8(entry).expect("a path in UTF-8");
            let (before, path) = entry.split_once('\t').expect("a tab before the path");
            let words: Vec<&str> = before.split(' ').collect();
            let [mode, kind, id] = words.as_slice() else { panic!("ls-tree wrote {entry:?}") };
            let was = listed.insert(path.to_string(), (mode.to_string(), kind.to_string(), id.to_string()));
            assert!(was.is_none(), "{path} is listed twice");
        }
        listed
    }

    /// The bytes of each of these blobs, by one call of `cat-file --batch`.
    fn blobs(&self, ids: &BTreeSet<String>) -> BTreeMap<String, Vec<u8>> {
        let asked: String = ids.iter().map(|id| format!("{id}\n")).collect();
        let said = self.says(&["cat-file", "--batch"], asked.as_bytes());
        let (mut blobs, mut rest) = (BTreeMap::new(), said.as_slice());
        for id in ids {
            let end = rest.iter().position(|b| *b == b'\n').expect("a first line");
            let head = std::str::from_utf8(&rest[..end]).expect("text");
            let size = head.strip_prefix(&format!("{id} blob ")).unwrap_or_else(|| panic!("git says {head:?}"));
            let size: usize = size.parse().expect("a length");
            blobs.insert(id.clone(), rest[end + 1..end + 1 + size].to_vec());
            assert_eq!(rest[end + 1 + size], b'\n');
            rest = &rest[end + 2 + size..];
        }
        assert!(rest.is_empty(), "git said more than it was asked");
        blobs
    }
}

/// The sources of the pins, described and then made by the referee in a folder of the scratch.
fn made(scratch: &Scratch) -> (Vec<Described>, Sources, PathBuf, PathBuf) {
    let text = std::fs::read(Path::new(PINS).join("sources.json")).expect("sources.json");
    let described = described(&text).expect("the description is read");
    let (home, under) = (scratch.folder("home"), scratch.folder("sources"));
    let empty = scratch.0.join("empty");
    std::fs::write(&empty, b"").expect("an empty file");
    let git = Git::new(&home, &empty).expect("git is on the PATH");
    // making a source holds each commit's id to the one written: git's own `commit-tree` gives it
    let sources = Sources::make(&described, &under, git).expect("each commit has the id written for it");
    (described, sources, home, empty)
}

#[test]
fn each_commit_of_the_sources_has_the_id_git_gives_it() {
    let scratch = Scratch::new("ids");
    let (described, sources, home, empty) = made(&scratch);
    assert!(!described.is_empty(), "no source is described");
    let (mut commits, mut files) = (0usize, 0usize);
    for source in &described {
        let folder = sources.folder(&source.name).expect("the source was made");
        let git = Asked { repository: folder, home: &home, empty: &empty };

        // no branch and no tag, and it gives any object by its id and takes a filter
        assert_eq!(git.text(&["for-each-ref"]), "", "{}: it has a branch or a tag", source.name);
        for setting in ["uploadpack.allowAnySHA1InWant", "uploadpack.allowFilter"] {
            assert_eq!(git.text(&["config", "--get", setting]), "true\n", "{}: {setting}", source.name);
        }

        let mut trees: Vec<BTreeMap<String, (String, String, String)>> = Vec::new();
        let mut blobs: BTreeSet<String> = BTreeSet::new();
        for (n, commit) in source.commits.iter().enumerate() {
            let at = format!("{}, commit {n}", source.name);
            // git has an object by the id written, it is a commit, and it says what the description says
            assert_eq!(git.text(&["cat-file", "-t", &commit.id]), "commit\n", "{at}");
            let said = git.text(&["cat-file", "commit", &commit.id]);
            let (head, message) = said.split_once("\n\n").expect("a blank line before the message");
            let mut lines = head.lines();
            assert!(lines.next().is_some_and(|line| line.starts_with("tree ")), "{at}");
            if let Some(parent) = commit.parent {
                assert_eq!(lines.next(), Some(format!("parent {}", source.commits[parent].id).as_str()), "{at}");
            }
            let who = format!("{NAME} <{EMAIL}> {} +0000", commit.date);
            assert_eq!(lines.next(), Some(format!("author {who}").as_str()), "{at}");
            assert_eq!(lines.next(), Some(format!("committer {who}").as_str()), "{at}");
            assert_eq!(lines.next(), None, "{at}: a line the description has not");
            assert_eq!(message, commit.message, "{at}");

            // and its tree has the entries of the description, each of its kind
            let listed = git.listed(&commit.id);
            let paths: Vec<&str> = commit.tree.iter().map(|entry| entry.path.as_str()).collect();
            let described: BTreeSet<&str> = paths.iter().copied().collect();
            assert_eq!(listed.keys().map(String::as_str).collect::<BTreeSet<_>>(), described, "{at}");
            assert_eq!(listed.len(), paths.len(), "{at}: a path is described twice");
            for entry in &commit.tree {
                let (mode, kind, id) = &listed[&entry.path];
                let want = match &entry.what {
                    What::File { runs: true, .. } => ("100755", "blob"),
                    What::File { runs: false, .. } => ("100644", "blob"),
                    What::Link(_) => ("120000", "blob"),
                    What::Commit(other) => {
                        assert_eq!(id, other, "{at}: {}", entry.path);
                        ("160000", "commit")
                    }
                };
                assert_eq!((mode.as_str(), kind.as_str()), want, "{at}: {}", entry.path);
                if kind == "blob" {
                    blobs.insert(id.clone());
                }
            }
            trees.push(listed);
            commits += 1;
        }

        // each blob has the bytes the description gives for it
        let bytes = git.blobs(&blobs);
        for (commit, listed) in source.commits.iter().zip(&trees) {
            for entry in &commit.tree {
                let want: &[u8] = match &entry.what {
                    What::File { bytes, .. } => bytes,
                    What::Link(to) => to.as_bytes(),
                    What::Commit(_) => continue,
                };
                assert_eq!(bytes[&listed[&entry.path].2], want, "{}: {}", source.name, entry.path);
                files += 1;
            }
        }
    }
    // the description of this repository: three sources, of 3, 1 and 61 commits
    assert!(commits >= 65 && files >= 300, "{commits} commits and {files} files were held, and more are described");
}

#[test]
fn what_the_referee_reads_from_a_source_is_what_is_there() {
    let scratch = Scratch::new("read");
    let (described, mut sources, home, empty) = made(&scratch);
    let absent = "0123456789abcdef0123456789abcdef01234567";
    let (mut plain, mut other) = (0usize, 0usize);
    for source in &described {
        let folder = sources.folder(&source.name).expect("the source was made").to_path_buf();
        let n = sources.at(&folder).expect("the source is known by its folder");
        let git = Asked { repository: &folder, home: &home, empty: &empty };
        // an id the source has no object for is no commit
        assert_eq!(sources.tree_of(n, absent), Ok(None));
        for commit in &source.commits {
            let said = git.text(&["cat-file", "commit", &commit.id]);
            let tree = said.lines().next().and_then(|line| line.strip_prefix("tree ")).expect("a tree");
            assert_eq!(sources.tree_of(n, &commit.id), Ok(Some(tree.to_string())), "{}", commit.id);
            // a tree's id is no commit, and neither is a file's
            assert_eq!(sources.tree_of(n, tree), Ok(None));
            let listed = git.listed(&commit.id);
            let mut folders: BTreeSet<&str> = BTreeSet::new();
            for entry in &commit.tree {
                let at = format!("{} at {}", entry.path, commit.id);
                let read = sources.file_at(n, tree, &entry.path).expect("the source is read");
                match &entry.what {
                    // a plain file gives its bytes, with no change
                    What::File { bytes, .. } => {
                        assert_eq!(read.as_ref(), Some(bytes), "{at}");
                        assert_eq!(sources.tree_of(n, &listed[&entry.path].2), Ok(None), "{at}: a file is no commit");
                        plain += 1;
                    }
                    // a link and a commit of another repository are no plain file
                    What::Link(_) | What::Commit(_) => {
                        assert_eq!(read, None, "{at}");
                        other += 1;
                    }
                }
                // nothing is under a file, and nothing is at a name that only begins as this one does
                for more in [format!("{}/more", entry.path), format!("{}x", entry.path)] {
                    if !commit.tree.iter().any(|e| e.path == more || e.path.starts_with(&format!("{more}/"))) {
                        assert_eq!(sources.file_at(n, tree, &more), Ok(None), "{more} at {}", commit.id);
                    }
                }
                let mut path = entry.path.as_str();
                while let Some((above, _)) = path.rsplit_once('/') {
                    folders.insert(above);
                    path = above;
                }
            }
            // a folder is no plain file
            for folder in folders {
                assert_eq!(sources.file_at(n, tree, folder), Ok(None), "{folder} at {}", commit.id);
                other += 1;
            }
        }
    }
    assert!(plain >= 300 && other >= 10, "{plain} plain files and {other} other paths were read");
}

/// Whether a name is 64 hex digits in lower case: the name a blob is kept under.
fn is_a_digest(name: &str) -> bool {
    name.len() == 64 && name.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The folders under a folder, itself among them, that hold blobs: a file directly in one is named as a digest is,
/// or is the `keep` that `PINS_SHAPE.md` puts in a blob folder so that it is never empty.
fn blob_folders(folder: &Path, found: &mut Vec<PathBuf>) {
    let mut holds = false;
    for entry in std::fs::read_dir(folder).expect("a folder") {
        let entry = entry.expect("an entry");
        let name = entry.file_name().into_string().expect("a name in UTF-8");
        if entry.path().is_dir() {
            blob_folders(&entry.path(), found);
        } else {
            holds |= name == "keep" || is_a_digest(&name);
        }
    }
    if holds {
        found.push(folder.to_path_buf());
    }
}

#[test]
fn each_blob_is_kept_under_the_name_its_bytes_give() {
    let mut folders = Vec::new();
    blob_folders(&Path::new(PINS).join("stores"), &mut folders);
    let mut blobs = 0usize;
    for folder in &folders {
        for entry in std::fs::read_dir(folder).expect("a folder") {
            let entry = entry.expect("an entry");
            let name = entry.file_name().into_string().expect("a name in UTF-8");
            if name == "keep" {
                continue;
            }
            // nothing else is in a blob folder, and each blob's SHA-256, by this crate's function, is its name
            assert!(is_a_digest(&name) && entry.path().is_file(), "{} is no blob", entry.path().display());
            let bytes = std::fs::read(entry.path()).expect("a blob");
            assert_eq!(hex(&sha256(&bytes)), name, "{}", entry.path().display());
            blobs += 1;
        }
    }
    // the stores of this repository: nine blob folders, seven of them with a blob, and thirty blobs
    assert!(folders.len() >= 9 && blobs >= 30, "{} blob folders and {blobs} blobs were found", folders.len());
}

#[test]
fn the_four_tokens_are_the_kernels() {
    // the file is the one `fixtures/README.md` names
    assert_eq!(hex(&sha256(KERNEL)), KERNEL_SHA256, "fixtures/study.rs is not CIRISKernel's file at 54c3d513");
    let text = std::str::from_utf8(KERNEL).expect("UTF-8");
    // `Finding::as_str`: from the head of the block that has it to the first line that closes a block at the margin
    let from = text.find("\nimpl Finding {\n").expect("the block of `Finding`");
    let block = &text[from..from + text[from..].find("\n}\n").expect("the block's end")];
    assert!(block.contains("pub fn as_str(&self) -> &'static str {"), "{block}");
    let mut written: Vec<(&str, &str)> = Vec::new();
    for line in block.lines() {
        if let Some((finding, token)) = line.trim().strip_prefix("Finding::").and_then(|rest| rest.split_once(" => ")) {
            let token = token.strip_prefix('"').and_then(|token| token.strip_suffix("\",")).expect("a text");
            written.push((finding, token));
        }
    }
    let want = [
        ("RecordNotJson", words::NOT_JSON),
        ("RecordSchema", words::SCHEMA),
        ("RecordFails", words::FAILS),
        ("BlobNotTheRows", words::NOT_THE_ROWS),
    ];
    assert_eq!(written, want);
}
