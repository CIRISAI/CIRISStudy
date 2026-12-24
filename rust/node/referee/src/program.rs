//! The cases of the program `study-words`, and the pins they give.
//!
//! `design/briefs/WORDS.md`, 4.2 to 4.6 and 4.9, and `rust/node/pins-words/PINS_SHAPE.md`. The program is not run
//! here, and nothing of it is read: for each case this says, from the brief's words, what the command prints to
//! standard output, the number it ends with, the line it refuses with, and what the blob folder holds after.
//!
//! A case's steps are done in a new folder, and the command's own work is then done there too, file by file: the
//! folders are made and the files are written as 4.5 and 4.6 say, so what the blob folder holds after is read from the
//! folder and is not worked out beside it. While a command is modelled, this process works in the case's folder, as
//! the program would, so that a path that does not begin with `/` is taken from there, and a refusal has a store's
//! path as the crate writes the one that was given.
//!
//! Four things are asked of `ciris-study` and are not read a second time here: how a store is opened and what makes
//! it refused (4.2 and 4.6 have the program do both as that crate does), its `files` (4.3: the crate's one reader),
//! the files a record references and their order (4.3: the order of brief 1's 4.5, taken here as the crate has it),
//! and a path as that crate writes it (`PINS_SHAPE.md`). Of the referee the brief says only that it asks the crate
//! for a store's lines (4.10): asking it for the other three is this model's own way, and a pin is no second reading
//! of any of the four. What a source gives is read by [`crate::sources`].

use crate::hash::{hex, sha256, unhex, Hash};
use crate::json::{line, Json};
use crate::script::{copy_folder, under, Temporary, WORDS_PINS};
use crate::sources::{described, is_commit, path_of, Git, Sources};
use ciris_study::check::{sha256_hex, written, Record};
use ciris_study::json::{read, Value};
use ciris_study::schema::Schema;
use ciris_study::store::{Listed, Store};
use ciris_study::Refusal;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard};

/// The two variables of git's own list that stay in the environment git is given (4.4): they carry the settings a
/// caller gives for one call.
pub const KEPT: [&str; 2] = ["GIT_CONFIG_PARAMETERS", "GIT_CONFIG_COUNT"];

/// Two that are taken out though git's list has them not (4.4): each asks git to read a path another way than as it
/// is written, and git 2.43.0 refuses either beside `GIT_LITERAL_PATHSPECS`, which is set.
pub const TAKEN_OUT: [&str; 2] = ["GIT_GLOB_PATHSPECS", "GIT_ICASE_PATHSPECS"];

/// The two variables that are set in it, whatever the caller gave.
pub const SET: [(&str, &str); 2] = [("GIT_TERMINAL_PROMPT", "0"), ("GIT_LITERAL_PATHSPECS", "1")];

/// The environment git is given (4.4): the command's, but for the variables git itself lists as belonging to one
/// repository, of which two stay; but for two more; and with two set.
fn reaching(environment: &BTreeMap<String, String>, local: &[String]) -> BTreeMap<String, String> {
    let mut reaching = environment.clone();
    reaching.retain(|name, _| {
        let name = name.as_str();
        KEPT.contains(&name) || !(TAKEN_OUT.contains(&name) || local.iter().any(|listed| listed == name))
    });
    for (name, value) in SET {
        reaching.insert(name.to_string(), value.to_string());
    }
    reaching
}

/// How a command ended without its lines printed.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Stop {
    /// It was not asked as 4.2 says: how to use it on standard error, and 2.
    Usage,
    /// A refusal whose whole line is known.
    Refused(String),
    /// A refusal that ends in the system's own words: how its line begins.
    Begins(String),
    /// Nothing the program does: the model itself could not go on, and the run ends with these words.
    Failed(String),
}

/// What a command did, as a pin holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    /// Everything on standard output.
    pub out: String,
    pub ends: u8,
    pub refusal: Option<String>,
    pub refusal_begins: Option<String>,
}

impl Ended {
    fn from(done: Result<(String, bool), Stop>) -> Result<Ended, String> {
        let none = |ends: u8| Ended { out: String::new(), ends, refusal: None, refusal_begins: None };
        Ok(match done {
            // 1 where a file is missing or an entry is wrong, and 0 otherwise
            Ok((out, short)) => Ended { out, ..none(u8::from(short)) },
            Err(Stop::Usage) => none(2),
            Err(Stop::Refused(line)) => Ended { refusal: Some(line), ..none(3) },
            Err(Stop::Begins(begins)) => Ended { refusal_begins: Some(begins), ..none(3) },
            Err(Stop::Failed(why)) => return Err(why),
        })
    }
}

/// A refusal of the crate's, in its words. One that ends in the system's own words is known by how it begins:
/// `cannot_read: `, the path, and `: `.
fn of_the_crate(refusal: Refusal) -> Stop {
    let text = refusal.0;
    match text.rfind(": ").filter(|_| text.starts_with("cannot_read: ")) {
        // the system's words have no `: ` in them, so the last one is the one before them
        Some(at) if at >= "cannot_read: ".len() => Stop::Begins(text[..at + 2].to_string()),
        _ => Stop::Refused(text),
    }
}

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
struct Asked<'a> {
    gather: bool,
    /// BLOBS, as given.
    blobs: &'a str,
    /// The text of each `--source`, in the order given.
    sources: Vec<&'a str>,
    stores: Vec<&'a str>,
}

/// The arguments, read (4.2, and step 1 of 4.6).
fn arguments(given: &[Vec<u8>]) -> Result<Asked<'_>, Stop> {
    // the first that is not UTF-8, whatever else is wrong: the command's own word is an argument too
    let mut texts: Vec<&str> = Vec::with_capacity(given.len());
    for argument in given {
        match std::str::from_utf8(argument) {
            Ok(text) => texts.push(text),
            Err(_) => return Err(Stop::Refused(format!("name_not_utf8: {}", String::from_utf8_lossy(argument)))),
        }
    }
    let gather = match texts.first() {
        Some(&"gather") => true,
        Some(&"pack") => false,
        _ => return Err(Stop::Usage),
    };
    let (mut to, mut sources, mut stores) = (Vec::new(), Vec::new(), Vec::new());
    let mut rest = texts[1..].iter().copied();
    while let Some(argument) = rest.next() {
        match argument {
            // each takes the argument after it, whatever it is
            "--to" => to.push(rest.next().ok_or(Stop::Usage)?),
            "--source" => sources.push(rest.next().ok_or(Stop::Usage)?),
            other if other.starts_with("--") => return Err(Stop::Usage),
            store => stores.push(store),
        }
    }
    let [blobs] = to.as_slice() else {
        return Err(Stop::Usage);
    };
    if stores.is_empty() || (!gather && !sources.is_empty()) {
        return Err(Stop::Usage);
    }
    Ok(Asked { gather, blobs, sources, stores })
}

/// Each `--source` cut at its first `=`: the repository text and where the caller says it is (step 2 of 4.6).
fn named<'a>(sources: &[&'a str]) -> Result<Vec<(&'a str, &'a str)>, Stop> {
    let mut named: Vec<(&str, &str)> = Vec::with_capacity(sources.len());
    for text in sources {
        match text.split_once('=') {
            Some((name, at)) if !name.is_empty() && !at.is_empty() && named.iter().all(|(n, _)| *n != name) => {
                named.push((name, at));
            }
            _ => return Err(Stop::Refused(format!("bad_source: {text}"))),
        }
    }
    Ok(named)
}

/// A digest as a store writes it.
fn as_written(digest: &Hash) -> String {
    format!("sha-256:{}", hex(digest))
}

/// One store given, read whole.
struct Opened {
    /// Its path as the crate writes it.
    path: String,
    /// Its `files`: by digest, in the order first seen.
    files: Vec<Listed>,
}

impl Opened {
    fn entry(&self, digest: &Hash) -> Option<&Listed> {
        let written = as_written(digest);
        self.files.iter().find(|entry| entry.digest == written)
    }

    /// The file at a listed path: from the store's folder, or as it is where it starts with `/` (4.3).
    fn at(&self, path: &str) -> PathBuf {
        Path::new(&self.path).join(path)
    }

    /// The bytes of a digest the store holds: its `files` has the digest with a `path`, and the file there has the
    /// digest.
    ///
    /// A file that cannot be read as a file is a file that is not there, and is not held: a folder at the path, or a
    /// file the system will not open. 4.3 says only that the file "has D as its SHA-256". `PINS_SHAPE.md` says the
    /// rest, and a case has a folder there. No case has a file the system will not open.
    fn held(&self, digest: &Hash) -> Option<Vec<u8>> {
        let path = self.entry(digest)?.path.as_deref()?;
        std::fs::read(self.at(path)).ok().filter(|bytes| sha256(bytes) == *digest)
    }

    /// The names in the store's `records` folder. A store that was opened has only record files there.
    fn record_files(&self) -> Result<Vec<String>, String> {
        let folder = Path::new(&self.path).join("records");
        let mut names = Vec::new();
        if folder.is_dir() {
            let wrong = |e: std::io::Error| format!("{}: {e}", folder.display());
            for entry in std::fs::read_dir(&folder).map_err(wrong)? {
                let name = entry.map_err(wrong)?.file_name().into_string();
                names.push(name.map_err(|name| format!("a record file's name is not UTF-8: {name:?}"))?);
            }
        }
        Ok(names)
    }

    fn record_bytes(&self, name: &str) -> Result<Vec<u8>, String> {
        let file = Path::new(&self.path).join("records").join(name);
        std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))
    }
}

/// A place: a repository text, a commit and a path, as a store has them (4.3).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Place {
    repo: String,
    commit: String,
    at: String,
}

/// The places of a digest: for each store given, in order, whose `files` has it with no `path`, the entry's own, and
/// then one for each item of its `also`. A place listed already is not listed again.
fn places(stores: &[Opened], digest: &Hash) -> Vec<Place> {
    let mut found: Vec<Place> = Vec::new();
    let mut add = |repo: Option<&str>, from: &Value| {
        // each of the three is a text. An item of `also` that is no object has no member, and so no text.
        if let (Some(repo), Some(commit), Some(at)) = (repo, from.str_of("commit"), from.str_of("at")) {
            let place = Place { repo: repo.to_string(), commit: commit.to_string(), at: at.to_string() };
            if !found.contains(&place) {
                found.push(place);
            }
        }
    };
    for store in stores {
        let Some(entry) = store.entry(digest).filter(|entry| entry.path.is_none()) else {
            continue;
        };
        let repo = entry.value.str_of("repo");
        add(repo, &entry.value);
        for item in entry.value.get("also").and_then(Value::as_list).unwrap_or_default() {
            add(repo, item);
        }
    }
    found
}

/// Whether git is asked about a path: it is not where the path is empty, begins or ends with `/`, has a part that is
/// empty, `.` or `..`, or holds a byte 0 (4.4).
fn path_is_asked(path: &str) -> bool {
    !path.contains('\0') && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

/// The blob folder has a digest where the file named by its 64 hex digits, directly in it, is a file whose bytes
/// have the digest (4.5).
fn has(blobs: &Path, digest: &Hash) -> bool {
    std::fs::read(blobs.join(hex(digest))).is_ok_and(|bytes| sha256(&bytes) == *digest)
}

/// A file written in the blob folder: under another name there, and then moved into place. Where that cannot be
/// done, nothing is left under the other name.
fn put(blobs: &Path, digest: &Hash, bytes: &[u8]) -> std::io::Result<()> {
    let name = hex(digest);
    let mut n = 0usize;
    let other = loop {
        let other = blobs.join(format!(".{name}.{}.{n}.new", std::process::id()));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&other) {
            Ok(mut file) => {
                if let Err(e) = std::io::Write::write_all(&mut file, bytes) {
                    let _ = std::fs::remove_file(&other);
                    return Err(e);
                }
                break other;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    };
    std::fs::rename(&other, blobs.join(&name)).inspect_err(|_| {
        let _ = std::fs::remove_file(&other);
    })
}

/// A file that cannot be written at step 6: `cannot_read: `, BLOBS as given, a `/` and the 64 hex digits, and then the
/// system's words.
fn not_written(blobs: &str, digest: &Hash) -> Stop {
    Stop::Begins(format!("cannot_read: {blobs}/{}: ", hex(digest)))
}

/// BLOBS made where nothing is there, with the folders above it (step 6 of 4.6).
fn make_blobs(blobs: &str) -> Result<(), Stop> {
    std::fs::create_dir_all(blobs).map_err(|_| Stop::Begins(format!("cannot_read: {blobs}: ")))
}

/// Whether git would find a repository where a path points: git looks for a `.git` in the folder, then at the folder
/// itself, and then does both for the path with `.git` after it. A folder is taken for a repository where it has a
/// file `HEAD` and a folder `objects`, which is less than git asks of one.
fn names_a_repository(path: &str) -> bool {
    let is_one = |folder: &Path| folder.join("HEAD").is_file() && folder.join("objects").is_dir();
    let after = format!("{path}.git");
    [Path::new(path), Path::new(&after)].iter().any(|folder| folder.join(".git").exists() || is_one(folder))
}

/// What is around one command: the folder it is run in, its environment, and the sources that are on this machine.
pub struct Around<'a> {
    pub schema: &'a Schema,
    /// The command's environment, whole.
    pub environment: &'a BTreeMap<String, String>,
    /// The variables git lists as belonging to one repository.
    pub local: &'a [String],
    pub sources: &'a mut Sources,
    /// A folder that is in no repository, in which git is asked how it reads a source's text.
    pub nowhere: &'a Path,
}

impl Around<'_> {
    /// The environment git is given (4.4).
    ///
    /// CHOICE: git's list is the one the git of this machine gives when the pins are made (`rev-parse
    /// --local-env-vars`), and not the 15 names git 2.43.0 gives, written out. A later git may list another, and the
    /// pins of a case whose `env` has such a variable could then differ from one machine to the next.
    fn reaching_git(&self) -> BTreeMap<String, String> {
        reaching(self.environment, self.local)
    }

    /// Git as the command finds it, on the `PATH` of the environment it is given, and with no standard input.
    fn git(reaching: &BTreeMap<String, String>) -> Command {
        let mut git = Command::new("git");
        git.env_clear().envs(reaching).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        git
    }

    /// Whether git can be started: `git --version`, with what reaches git.
    ///
    /// CHOICE: a git that starts and does not answer, ending with another number than 0, is a git that cannot be
    /// started. 4.6 says only "git cannot be started". `PINS_SHAPE.md` says the program gives `no_git` for both, and
    /// for a git that does not give its list of variables too. That last is not modelled: the list is asked of this
    /// program's own git, once. No case of the pins shows either: `tests/program.rs` has one for the first.
    fn git_starts(&self) -> bool {
        Around::git(&self.reaching_git()).arg("--version").output().is_ok_and(|answered| answered.status.success())
    }

    /// The first thing of step 6 of 4.6, where git was started: a new folder is made under the system's temporary
    /// folder, which is `TMPDIR` of the command's environment, or `/tmp` where that is not set. The program keeps
    /// its own repositories in that folder. The model keeps nothing: it makes a folder there and removes it at once,
    /// to say whether one can be made, so the temporary folder is left as it was.
    ///
    /// The refusal has the path of the system's temporary folder as the environment gives it, and not the path of
    /// the folder that could not be made, whose name no pin could hold. And the folders above the new one are not
    /// made: a `TMPDIR` that is not there is one where no folder can be made. `PINS_SHAPE.md` says both, and cases
    /// of the pins set a `TMPDIR` that is not there.
    fn a_folder_for_git(&self) -> Result<(), Stop> {
        let tmp = self.environment.get("TMPDIR").map_or("/tmp", String::as_str);
        let mut n = 0usize;
        loop {
            let folder = Path::new(tmp).join(format!("study-node-referee-{}-{n}.asked", std::process::id()));
            match std::fs::create_dir(&folder) {
                Ok(()) => {
                    let gone = std::fs::remove_dir(&folder);
                    return gone.map_err(|e| Stop::Failed(format!("{}: {e}", folder.display())));
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(_) => return Err(Stop::Begins(format!("cannot_read: {tmp}: "))),
            }
        }
    }

    /// The address git reads a `--source` text as, in the environment that reaches git. None where git will not
    /// say: it then refuses every call that reads its settings, the program's too.
    ///
    /// WHERE is an address or a path, as git takes one for the `url` of a remote, and a setting in the caller's
    /// environment can say that one address is read as another (`url.BASE.insteadOf`). It is never the name of a
    /// remote (4.2). So git itself is asked, and the text is given to it as an address: as the `url` of a remote
    /// that this one call defines, of which git then says the address it would talk to (`git ls-remote --get-url`,
    /// which talks to nothing). Given so, a text that the caller's settings define as a remote's name is a path like
    /// any other. Given outright, git would look it up as a name first.
    ///
    /// The remote this call defines has a name to which the caller's settings give no address: with one, two
    /// addresses would stand under the name, and git would answer with the caller's. Git is asked that first
    /// (`git config --get-all`, which ends with 1 where nothing is set). Eight names are tried, and then the run
    /// stops with words for it.
    fn address_of(&self, at: &str) -> Result<Option<String>, String> {
        let mut reaching = self.reaching_git();
        // no repository's own configuration is read for this: the folder is in none, and nothing above it is looked at
        let above = self.nowhere.parent().unwrap_or(self.nowhere).to_str().ok_or("a path is not UTF-8")?;
        reaching.insert("GIT_CEILING_DIRECTORIES".to_string(), above.to_string());
        let ask = |arguments: &[&str]| {
            let asked = Around::git(&reaching).current_dir(self.nowhere).args(arguments).output();
            asked.map_err(|e| format!("git could not be asked how it reads {at:?}: {e}"))
        };
        let mut n = 0usize;
        let name = loop {
            let name = format!("study-node-referee-{n}");
            match ask(&["config", "--get-all", &format!("remote.{name}.url")])?.status.code() {
                Some(1) => break name,
                Some(0) if n < 7 => n += 1,
                Some(0) => {
                    return Err(format!(
                        "git has an address for each remote it was asked about, for the source {at:?}: such settings \
                         are not modelled"
                    ));
                }
                // git will not read its settings
                _ => return Ok(None),
            }
        };
        let asked = ask(&["-c", &format!("remote.{name}.url={at}"), "ls-remote", "--get-url", "--", &name])?;
        let read = String::from_utf8(asked.stdout).ok().filter(|_| asked.status.success());
        Ok(read.map(|read| read.strip_suffix('\n').unwrap_or(&read).to_string()))
    }

    /// The source a `--source` text names: the one this program made whose folder git reads the text as. None where
    /// git reads it as anything else, or will not read it: such a source gives no object (4.4, `commit`).
    ///
    /// What git answers ([`Around::address_of`]) is taken as a path of this machine, from the case's folder where it
    /// does not begin with `/`.
    ///
    /// Two things are not modelled, and stop the run with words for it and no pin: an address that begins with
    /// `file://`, and a path at which git would find a repository this program did not make.
    ///
    /// CHOICE: this is all that is modelled of what a caller's environment does to a source. A setting that changes
    /// how an address is read is followed. Any other setting a caller could give (one that keeps git from talking
    /// to a folder, say) is not: the source is then read as if the setting were not there. Where git refuses to
    /// say how it reads the text, as it does for a setting it cannot read, the source is taken to give no object,
    /// since every call of the program's would be refused the same way: `PINS_SHAPE.md` says so, and a case holds
    /// it. The cases give two settings: `url.BASE.insteadOf`, which is followed, and `remote.NAME.url`, which
    /// changes nothing.
    fn source_at(&self, at: &str, known: &mut HashMap<String, Option<usize>>) -> Result<Option<usize>, String> {
        if let Some(found) = known.get(at) {
            return Ok(*found);
        }
        let read = self.address_of(at)?;
        let found = match read.as_deref() {
            None => None,
            Some(read) if read.starts_with("file://") => {
                return Err(format!("the source {at:?} is read as {read:?}: an address of that kind is not modelled"));
            }
            // this process works in the case's folder, so a path that does not begin with `/` is taken from there
            Some(read) => match std::fs::canonicalize(read).ok().and_then(|folder| self.sources.at(&folder)) {
                Some(n) => Some(n),
                None if names_a_repository(read) => {
                    return Err(format!(
                        "the source {at:?} is a repository that was not made from the description: what it gives is \
                         not modelled"
                    ));
                }
                None => None,
            },
        };
        known.insert(at.to_string(), found);
        Ok(found)
    }

    /// A place asked of the source its repository is said to be at (4.4): the file's bytes, or the first word that
    /// holds.
    fn ask(
        &mut self,
        place: &Place,
        at: &str,
        digest: &Hash,
        known: &mut HashMap<String, Option<usize>>,
    ) -> Result<Result<Vec<u8>, &'static str>, String> {
        // `commit`: the text is of another form, and git is not asked; the source gives no object by that id,
        // whatever the cause; or the object is no commit
        //
        // The words are asked in the table's order, so a place whose commit the source lacks is `commit` whatever
        // its path is: the form of the path is not looked at before the source is asked for the commit.
        // `PINS_SHAPE.md` says so, and a case has a place with both.
        if !is_commit(&place.commit) {
            return Ok(Err("commit"));
        }
        let Some(n) = self.source_at(at, known)? else {
            return Ok(Err("commit"));
        };
        let Some(tree) = self.sources.tree_of(n, &place.commit)? else {
            return Ok(Err("commit"));
        };
        // `path`: the text is of a form git is not asked about; the tree has nothing there; or what it has is no
        // plain file
        if !path_is_asked(&place.at) {
            return Ok(Err("path"));
        }
        let Some(bytes) = self.sources.file_at(n, &tree, &place.at)? else {
            return Ok(Err("path"));
        };
        // `other`: the bytes are git's, unchanged, and their SHA-256 is not the digest
        Ok(if sha256(&bytes) == *digest { Ok(bytes) } else { Err("other") })
    }

    /// The stores given, each read whole, in order (step 4 of 4.6).
    fn open(&self, asked: &Asked) -> Result<Vec<Opened>, Stop> {
        let mut opened = Vec::with_capacity(asked.stores.len());
        for given in &asked.stores {
            // the store's path as the crate writes it
            let path = written(given, &[]);
            // a store whose path is no folder: nothing of it is read. The refusal has the path as the crate writes
            // it, `nowhere` for `./nowhere/`, as every other refusal of a store has, and not as it was given.
            // `PINS_SHAPE.md` says so, and cases of the pins give a store that way.
            if !Path::new(&path).is_dir() {
                return Err(Stop::Refused(format!("not_a_store: {path}")));
            }
            let mut store = Store::open(given, self.schema).map_err(of_the_crate)?;
            if asked.gather {
                // as `rows` reads it: each record fits the schema and gives its name's id. Nothing is written.
                store.made(self.schema).map_err(of_the_crate)?;
            } else {
                // as `check` reads it: names and bytes, and the rows as they are found
                store.take_rows_as_found().map_err(of_the_crate)?;
            }
            opened.push(Opened { path, files: store.files });
        }
        Ok(opened)
    }

    /// `gather`, from step 5 on: the lines it prints, and whether a file is missing.
    fn gather(&mut self, asked: &Asked, named: &[(&str, &str)], stores: &[Opened]) -> Result<(String, bool), Stop> {
        let failed = Stop::Failed;
        let blobs = Path::new(asked.blobs);

        // 5. What is wanted: the stores as given; a store's records by their ids; a record's files as it references
        // them. A digest is wanted where the store of the record that references it does not hold it, and once.
        //
        // "Once, where it is first met" is the first reference that makes it wanted: a reference by a record of a
        // store that holds the digest is no meeting. The other order, by the first reference of all, gives the same
        // files and the same lines, and differs only in the order the files are written in, which shows where one
        // cannot be written. `PINS_SHAPE.md` says which it is, and in a case of the pins the two orders differ.
        let mut wanted: Vec<Hash> = Vec::new();
        let mut met: HashSet<Hash> = HashSet::new();
        for store in stores {
            let names = store.record_files().map_err(failed)?;
            let mut ids: Vec<&str> = names.iter().filter_map(|name| name.strip_suffix(".json")).collect();
            // by code point, which for UTF-8 is the order of the bytes
            ids.sort_unstable();
            let mut holds: HashMap<Hash, bool> = HashMap::new();
            for id in ids {
                let bytes = store.record_bytes(&format!("{id}.json")).map_err(failed)?;
                let value = read(&bytes).ok_or_else(|| failed(format!("the record {id} is not JSON")))?;
                let record = Record::new(value, sha256_hex(&bytes), self.schema);
                for file in record.files() {
                    let digest: Hash = unhex(file)
                        .and_then(|bytes| bytes.try_into().ok())
                        .ok_or_else(|| failed(format!("the record {id} names a file by {file:?}")))?;
                    let held = *holds.entry(digest).or_insert_with(|| store.held(&digest).is_some());
                    if !held && met.insert(digest) {
                        wanted.push(digest);
                    }
                }
            }
        }

        // What each wanted digest comes to before anything is asked of a source: the first of 4.3's that holds.
        enum Found<'a> {
            Already,
            Copied(Vec<u8>),
            Unnamed,
            NoSource,
            /// It comes to step 5 of 4.3: the places whose repository has a source, in order, each with its source.
            Asked(Vec<(Place, &'a str)>),
        }
        let mut found: Vec<Found> = Vec::with_capacity(wanted.len());
        for digest in &wanted {
            found.push(if has(blobs, digest) {
                Found::Already
            } else if let Some(bytes) = stores.iter().find_map(|store| store.held(digest)) {
                Found::Copied(bytes)
            } else {
                let places = places(stores, digest);
                let source_of = |place: &Place| named.iter().find(|(name, _)| *name == place.repo).map(|(_, at)| *at);
                let with: Vec<(Place, &str)> =
                    places.iter().filter_map(|place| Some((place.clone(), source_of(place)?))).collect();
                match (places.is_empty(), with.is_empty()) {
                    (true, _) => Found::Unnamed,
                    (false, true) => Found::NoSource,
                    (false, false) => Found::Asked(with),
                }
            });
        }
        // Where a digest comes that far, git is started, whatever the form of the digest's places. Where none
        // does, git is not looked for.
        let git_is_started = found.iter().any(|f| matches!(f, Found::Asked(_)));
        if git_is_started && !self.git_starts() {
            return Err(Stop::Begins("no_git: ".to_string()));
        }

        // 6. Where git was started, the folder it works in is made, and where it cannot be, BLOBS is not made
        // either. Then BLOBS is made, and where nothing is wanted too. Then the files are fetched.
        if git_is_started {
            self.a_folder_for_git()?;
        }
        make_blobs(asked.blobs)?;
        let mut known: HashMap<String, Option<usize>> = HashMap::new();
        let mut lines = String::new();
        let mut to_write: Vec<(&Hash, Vec<u8>)> = Vec::new();
        let (mut already, mut copied, mut fetched, mut missing) = (0usize, 0usize, 0usize, 0usize);
        for (digest, found) in wanted.iter().zip(found) {
            let word = match found {
                Found::Already => {
                    already += 1;
                    continue;
                }
                Found::Copied(bytes) => {
                    copied += 1;
                    to_write.push((digest, bytes));
                    continue;
                }
                Found::Unnamed => "unnamed".to_string(),
                Found::NoSource => "no_source".to_string(),
                Found::Asked(places) => {
                    // asked in order, until one gives the file
                    let mut gave = None;
                    let mut words: Vec<String> = Vec::with_capacity(places.len());
                    for (place, at) in &places {
                        match self.ask(place, at, digest, &mut known).map_err(failed)? {
                            Ok(bytes) => {
                                gave = Some(bytes);
                                break;
                            }
                            Err(word) => words.push(format!("{}@{}:{} {word}", place.repo, place.commit, place.at)),
                        }
                    }
                    match gave {
                        Some(bytes) => {
                            fetched += 1;
                            to_write.push((digest, bytes));
                            continue;
                        }
                        None => format!("not_found: {}", words.join("; ")),
                    }
                }
            };
            missing += 1;
            lines.push_str(&format!("  missing  {}: {word}\n", as_written(digest)));
        }
        // Then they are written, in the order of 4.3. The first that cannot be written ends the command: the files
        // before it stay, and nothing is printed.
        for (digest, bytes) in to_write {
            put(blobs, digest, &bytes).map_err(|_| not_written(asked.blobs, digest))?;
        }
        // The lines are printed last.
        let count = wanted.len();
        lines.push_str(&format!(
            "{count} wanted: {already} already there, {copied} copied, {fetched} fetched, {missing} missing\n"
        ));
        Ok((lines, missing > 0))
    }

    /// `pack`, from step 6 on: the lines it prints, and whether an entry is wrong.
    fn pack(&self, asked: &Asked, stores: &[Opened]) -> Result<(String, bool), Stop> {
        let failed = Stop::Failed;
        let blobs = Path::new(asked.blobs);
        // What is taken (4.5): for each store in the order given, each record file in the order of their names; then
        // each entry of `files` that has a `path` and whose file hashes to its digest, in the entries' order.
        let mut taken: Vec<(Hash, Vec<u8>)> = Vec::new();
        let mut lines = String::new();
        let (mut records, mut files, mut wrong) = (0usize, 0usize, 0usize);
        for store in stores {
            let mut names = store.record_files().map_err(failed)?;
            names.sort_unstable();
            for name in &names {
                let bytes = store.record_bytes(name).map_err(failed)?;
                taken.push((sha256(&bytes), bytes));
                records += 1;
            }
            for entry in &store.files {
                let Some(path) = entry.path.as_deref() else {
                    continue;
                };
                match std::fs::read(store.at(path)).ok().map(|bytes| (sha256(&bytes), bytes)) {
                    Some((digest, bytes)) if as_written(&digest) == entry.digest => {
                        taken.push((digest, bytes));
                        files += 1;
                    }
                    // not there, or not the file its digest names: the path as the entry has it. A file that cannot
                    // be read as a file is not there, as for what a store holds, and a case has a folder at the path.
                    _ => {
                        wrong += 1;
                        lines.push_str(&format!("  WRONG    {path}: not the file its digest names\n"));
                    }
                }
            }
        }
        // 6. BLOBS is made, and where nothing is taken too. Then each is written where the folder has not its
        // digest, as the folder is when its turn comes: one that an earlier one of this command wrote is already
        // there. 4.5 says each is `already there` "where the folder has its digest", and not when. `PINS_SHAPE.md`
        // says when, and cases of the pins take a digest twice.
        make_blobs(asked.blobs)?;
        let (mut put_there, mut already) = (0usize, 0usize);
        for (digest, bytes) in &taken {
            if has(blobs, digest) {
                already += 1;
            } else {
                put(blobs, digest, bytes).map_err(|_| not_written(asked.blobs, digest))?;
                put_there += 1;
            }
        }
        // S is how many stores were given, one given twice counted twice, as R and F count "once for every store
        // that has it". `PINS_SHAPE.md` says so, and a case gives one store twice. The line is written as 4.2 has it
        // whatever the counts are: `1 records`, `1 stores`.
        let count = stores.len();
        lines.push_str(&format!(
            "{records} records and {files} files of {count} stores: {put_there} written, {already} already there\n"
        ));
        Ok((lines, wrong > 0))
    }

    /// One command, in the folder this process works in: the steps of 4.6, in order.
    fn command(&mut self, given: &[Vec<u8>]) -> Result<(String, bool), Stop> {
        // 1. the arguments
        let asked = arguments(given)?;
        // 2. each `--source`, in the order given
        let named = named(&asked.sources)?;
        // An empty text for BLOBS is taken as an argument (4.2), and the brief does not say what is then done: no
        // folder has that path, so none can be made, and a file written "in" it would land in the folder the command
        // is run in. No case has one. It is not modelled: the run stops here with words for it, and makes no pin.
        if asked.blobs.is_empty() {
            return Err(Stop::Failed(
                "an empty text for BLOBS is not settled by the brief, and is not modelled".into(),
            ));
        }
        // 3. BLOBS: something is there, a link followed, and is no folder. A link that points at nothing has
        // nothing there. Where the system will not say what is at BLOBS, as for a path that goes through a file,
        // nothing is there in the same way, and the folder cannot be made at step 6: `cannot_read`, after the stores
        // are read. `PINS_SHAPE.md` says so, and cases of the pins have such a path.
        if std::fs::metadata(asked.blobs).is_ok_and(|there| !there.is_dir()) {
            return Err(Stop::Refused(format!("not_a_folder: {}", asked.blobs)));
        }
        // 4. each store, in the order given, read whole
        let stores = self.open(&asked)?;
        // 5. and 6.
        if asked.gather {
            self.gather(&asked, &named, &stores)
        } else {
            self.pack(&asked, &stores)
        }
    }
}

/// One at a time: a command is modelled with this process working in the case's folder.
static WORKING: Mutex<()> = Mutex::new(());

/// This process working in a folder, until this is dropped.
struct Within {
    back: PathBuf,
    _one: MutexGuard<'static, ()>,
}

impl Within {
    fn enter(folder: &Path) -> Result<Within, String> {
        let one = WORKING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let back = std::env::current_dir().map_err(|e| format!("the folder this program works in: {e}"))?;
        std::env::set_current_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        Ok(Within { back, _one: one })
    }
}

impl Drop for Within {
    fn drop(&mut self) {
        let _ = std::env::set_current_dir(&self.back);
    }
}

/// A command with these arguments, modelled in a folder: what it prints, the number it ends with and its refusal.
/// Whatever it writes, it writes in the folder its `--to` names.
pub fn run_in(folder: &Path, given: &[Vec<u8>], around: &mut Around) -> Result<Ended, String> {
    let within = Within::enter(folder)?;
    let done = around.command(given);
    drop(within);
    Ended::from(done)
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

/// Every place where one run of bytes stands in some bytes, replaced by another.
fn replaced(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some(at) = rest.windows(from.len()).position(|window| window == from) {
        out.extend_from_slice(&rest[..at]);
        out.extend_from_slice(to);
        rest = &rest[at + from.len()..];
    }
    out.extend_from_slice(rest);
    out
}

/// What a text of a case names: `{here}` is the case's folder, and `{source:NAME}` the folder of a source.
struct Names<'a> {
    here: &'a str,
    sources: Vec<(String, String)>,
}

impl Names<'_> {
    fn written_out(&self, text: &str) -> Result<String, String> {
        let mut out = text.replace("{here}", self.here);
        for (name, folder) in &self.sources {
            out = out.replace(&format!("{{source:{name}}}"), folder);
        }
        match out.contains("{source:") {
            true => Err(format!("{text:?} names a source that is not described")),
            false => Ok(out),
        }
    }
}

/// A path of a step, from the case's folder, with the folders it needs made. It stays under the case's folder: one
/// that is absolute, or has a `..` in it, is an error of the case.
fn step_path(here: &Path, path: &Path) -> Result<PathBuf, String> {
    let stays = path.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    if !stays || path.as_os_str().is_empty() {
        return Err(format!("the path {path:?} leaves the case's folder"));
    }
    let at = here.join(path);
    if let Some(above) = at.parent() {
        std::fs::create_dir_all(above).map_err(|e| format!("{}: {e}", above.display()))?;
    }
    Ok(at)
}

/// One step of a case that is not its last, done in the case's folder.
fn step(step: &Value, here: &Path, stores: &Path) -> Result<(), String> {
    let Value::Obj(members) = step else {
        return Err("a step is no object".to_string());
    };
    let names: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
    let has = |wanted: &[&str]| names.len() == wanted.len() && wanted.iter().all(|name| names.contains(name));
    let wrong = |at: &Path, e: std::io::Error| format!("{}: {e}", at.display());
    let bytes_of = |hex: &str| unhex(hex).ok_or("a step's hex is not hex".to_string());
    if has(&["tree", "to"]) {
        // the folder `stores/NAME` of the pins, copied: every file under it, a link followed
        let to = step_path(here, Path::new(text(step, "to")?))?;
        copy_folder(&under(stores, text(step, "tree")?)?, &to)
    } else if has(&["put", "text"])
        || has(&["put", "hex"])
        || has(&["put", "text", "here"])
        || has(&["put", "hex", "here"])
    {
        let at = step_path(here, Path::new(text(step, "put")?))?;
        let mut bytes = match step.str_of("text") {
            Some(text) => text.as_bytes().to_vec(),
            None => bytes_of(text(step, "hex")?)?,
        };
        match step.get("here") {
            None | Some(Value::Bool(false)) => {}
            // each `{here}` in the bytes is the full path of the case's folder
            Some(Value::Bool(true)) => {
                bytes = replaced(&bytes, b"{here}", here.to_str().ok_or("a path is not UTF-8")?.as_bytes());
            }
            Some(_) => return Err("here is neither true nor false".to_string()),
        }
        std::fs::write(&at, bytes).map_err(|e| wrong(&at, e))
    } else if has(&["put_named", "hex"]) {
        // a file whose path, in bytes, the first hex gives: for a name that is no UTF-8
        let path = bytes_of(text(step, "put_named")?)?;
        let at = step_path(here, path_of(&path))?;
        std::fs::write(&at, bytes_of(text(step, "hex")?)?).map_err(|e| wrong(&at, e))
    } else if has(&["link", "to"]) {
        let at = step_path(here, Path::new(text(step, "link")?))?;
        std::os::unix::fs::symlink(text(step, "to")?, &at).map_err(|e| wrong(&at, e))
    } else if has(&["mkdir"]) {
        let at = step_path(here, Path::new(text(step, "mkdir")?))?;
        std::fs::create_dir_all(&at).map_err(|e| wrong(&at, e))
    } else if has(&["remove"]) {
        let at = step_path(here, Path::new(text(step, "remove")?))?;
        std::fs::remove_file(&at).map_err(|e| wrong(&at, e))
    } else {
        Err(format!("a step is not known: {names:?}"))
    }
}

/// Each file directly in a folder, with the SHA-256 of its bytes, in the bytewise order of the names. A folder there
/// is no file and is not listed. None where the folder is no folder.
fn blobs_in(folder: &Path) -> Result<Json, String> {
    if !folder.is_dir() {
        return Ok(Json::Null);
    }
    let wrong = |e: std::io::Error| format!("{}: {e}", folder.display());
    let mut found: Vec<(String, String)> = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(wrong)? {
        let entry = entry.map_err(wrong)?;
        let name = entry.file_name().into_string().map_err(|name| format!("a blob's name is not UTF-8: {name:?}"))?;
        if entry.path().is_file() {
            found.push((name, hex(&sha256(&std::fs::read(entry.path()).map_err(wrong)?))));
        }
    }
    found.sort_unstable();
    let files = found.iter().map(|(name, sum)| Json::obj([("name", Json::text(name)), ("sha256", Json::text(sum))]));
    Ok(Json::List(files.collect()))
}

/// What a run counted: the cases, by the number each command ended with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    pub cases: usize,
    /// How many ended with 0, with 1, with 2 and with 3.
    pub ends: [usize; 4],
}

/// The paths a case writes out stand inside the text of a setting, so they have ASCII letters, digits, `/`, `.`, `-`
/// and `_` and nothing else (`PINS_SHAPE.md`).
fn plain(path: &Path) -> Result<&str, String> {
    let ok = |c: char| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '_');
    path.to_str().filter(|text| text.chars().all(ok)).ok_or(format!(
        "the temporary folder {path:?} has a character that cannot stand in a case's setting: set TMPDIR to a folder \
         whose path is ASCII letters, digits, `/`, `.`, `-` and `_`"
    ))
}

/// One case, done in a folder of its own under `around`: its pin.
fn run_one(
    case: &Value,
    around: &Path,
    stores: &Path,
    schema: &Schema,
    sources: &mut Sources,
    local: &[String],
) -> Result<(Json, u8), String> {
    if let Value::Obj(members) = case {
        let known = ["about", "covers", "env", "git", "name", "steps", "withholds"];
        if let Some((name, _)) = members.iter().find(|(name, _)| !known.contains(&name.as_str())) {
            return Err(format!("a case has no member {name}"));
        }
    }
    // the case's folder, and beside it what its environment names: a home and a temporary folder, each new and
    // empty, an empty file, and an empty folder to be the `PATH` of a case that has no git
    let folder = |name: &str| -> Result<PathBuf, String> {
        let at = around.join(name);
        std::fs::create_dir(&at).map_err(|e| format!("{}: {e}", at.display()))?;
        Ok(at)
    };
    let (here, home, tmp, no_git) = (folder("here")?, folder("home")?, folder("tmp")?, folder("path")?);
    let empty = around.join("empty");
    std::fs::write(&empty, b"").map_err(|e| format!("{}: {e}", empty.display()))?;
    let made: Vec<(String, String)> = sources
        .named()
        .map(|(name, folder)| Ok((name.to_string(), plain(folder)?.to_string())))
        .collect::<Result<_, String>>()?;
    let names = Names { here: plain(&here)?, sources: made };

    let steps = list(case, "steps")?;
    let (last, before) = steps.split_last().ok_or("a case has no step")?;
    for (n, one) in before.iter().enumerate() {
        step(one, &here, stores).map_err(|why| format!("step {n}: {why}"))?;
    }
    // the last step, and the only one of its kind: the command's arguments
    let run = match last {
        Value::Obj(members) if members.len() == 1 && members[0].0 == "run" => list(last, "run")?,
        _ => return Err("the last step is not a run alone".to_string()),
    };
    let mut given: Vec<Vec<u8>> = Vec::with_capacity(run.len());
    for argument in run {
        given.push(match argument {
            Value::Str(text) => names.written_out(text)?.into_bytes(),
            Value::Obj(members) if members.len() == 1 => {
                unhex(text(argument, "hex")?).ok_or("an argument's hex is not hex")?
            }
            _ => return Err("an argument is a text, or the hex of its bytes".to_string()),
        });
    }

    // the command's environment: these and nothing else, and then the case's own
    let with_git = match member(case, "git")? {
        Value::Bool(git) => *git,
        _ => return Err("git is neither true nor false".to_string()),
    };
    let path = match with_git {
        true => std::env::var("PATH").map_err(|_| "this program's own PATH is not there, or is not UTF-8")?,
        false => plain(&no_git)?.to_string(),
    };
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in [
        ("PATH", path.as_str()),
        ("HOME", plain(&home)?),
        ("TMPDIR", plain(&tmp)?),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", plain(&empty)?),
    ] {
        environment.insert(name.to_string(), value.to_string());
    }
    match case.get("env") {
        None => {}
        Some(Value::Obj(members)) => {
            for (name, value) in members {
                let value = value.as_str().ok_or(format!("the variable {name} is no text"))?;
                environment.insert(name.clone(), names.written_out(value)?);
            }
        }
        Some(_) => return Err("env is no object".to_string()),
    }

    let mut all = Around { schema, environment: &environment, local, sources, nowhere: &home };
    let ended = run_in(&here, &given, &mut all)?;

    // a pin has the case's folder written back as `{here}`, and no source's folder in it
    let back = |text: &str| -> Result<String, String> {
        let text = text.replace(names.here, "{here}");
        match names.sources.iter().any(|(_, folder)| text.contains(folder.as_str())) {
            true => Err("a pin would hold a source's folder".to_string()),
            false => Ok(text),
        }
    };
    let or_null = |text: &Option<String>| -> Result<Json, String> {
        Ok(match text {
            Some(text) => Json::Text(back(text)?),
            None => Json::Null,
        })
    };
    let pin = Json::obj([
        ("blobs", blobs_in(&here.join("blobs"))?),
        ("ends", Json::Int(i128::from(ended.ends))),
        ("name", Json::text(text(case, "name")?)),
        ("out", Json::Text(back(&ended.out)?)),
        ("refusal", or_null(&ended.refusal)?),
        ("refusal_begins", or_null(&ended.refusal_begins)?),
        ("usage", Json::Bool(ended.ends == 2)),
    ]);
    Ok((pin, ended.ends))
}

/// Every case of the text of a `program.json`, with the sources the text of a `sources.json` describes and the
/// stores of the folder `stores`: the text of the pins, one line, and what was counted. Git has to be on this
/// program's `PATH`, to make the sources.
pub fn run(program: &[u8], sources: &[u8], stores: &Path) -> Result<(String, Counted), String> {
    let schema = Schema::format().map_err(|why| format!("the schema of ciris-study cannot be used: {why}"))?;
    let doc = read(program).ok_or("the cases are not JSON")?;
    if doc.str_of("spec") != Some(WORDS_PINS) {
        return Err(format!("the cases are not {WORDS_PINS}"));
    }
    let described = described(sources)?;
    // a case is done with this process working in another folder, so the stores are named from the root
    let stores = &std::path::absolute(stores).map_err(|e| format!("{}: {e}", stores.display()))?;

    // one folder for the whole run, and in it: what this program's own git is given, the sources, and a folder for
    // each case while it is done
    let work = Temporary::new()?;
    plain(&work.0)?;
    let folder = |name: &str| -> Result<PathBuf, String> {
        let at = work.0.join(name);
        std::fs::create_dir(&at).map_err(|e| format!("{}: {e}", at.display()))?;
        Ok(at)
    };
    let (own, made) = (folder("git")?, folder("sources")?);
    let (home, empty) = (own.join("home"), own.join("empty"));
    std::fs::create_dir(&home).map_err(|e| format!("{}: {e}", home.display()))?;
    std::fs::write(&empty, b"").map_err(|e| format!("{}: {e}", empty.display()))?;
    let git = Git::new(&home, &empty)?;
    let local = git.local_variables()?;
    let mut sources = Sources::make(&described, &made, git)?;

    let mut names: HashSet<&str> = HashSet::new();
    let (mut pins, mut counted) = (Vec::new(), Counted::default());
    for (n, case) in list(&doc, "cases")?.iter().enumerate() {
        let name = text(case, "name")?;
        if !names.insert(name) {
            return Err(format!("two cases are named {name}"));
        }
        let around = folder(&format!("case-{n}"))?;
        let done = run_one(case, &around, stores, &schema, &mut sources, &local);
        let (pin, ends) = done.map_err(|why| format!("the case {name:?}: {why}"))?;
        // the case's folder goes when the case is done, and the rest with `work`
        std::fs::remove_dir_all(&around).map_err(|e| format!("{}: {e}", around.display()))?;
        pins.push(pin);
        counted.cases += 1;
        counted.ends[usize::from(ends)] += 1;
    }
    Ok((line(&Json::obj([("cases", Json::List(pins)), ("spec", Json::text(WORDS_PINS))])), counted))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn given(arguments: &[&str]) -> Vec<Vec<u8>> {
        arguments.iter().map(|argument| argument.as_bytes().to_vec()).collect()
    }

    #[test]
    fn the_arguments_are_read_from_left_to_right() {
        let read = given(&["gather", "--to", "b", "--source", "n=w", "s", "-", "--source", "--to", "-t"]);
        let asked = arguments(&read).expect("read");
        assert_eq!(
            asked,
            Asked { gather: true, blobs: "b", sources: vec!["n=w", "--to"], stores: vec!["s", "-", "-t"] }
        );
        // `--to` takes the argument after it, whatever it is
        let read = given(&["pack", "--to", "--source", "s"]);
        assert_eq!(arguments(&read).expect("read").blobs, "--source");
        for wrong in [
            &[][..],
            &["rows", "--to", "b", "s"],
            &["gather"],
            &["gather", "s"],
            &["gather", "--to", "b"],
            &["gather", "--to", "b", "s", "--to"],
            &["gather", "--to", "b", "s", "--source"],
            &["gather", "--to", "b", "--to", "c", "s"],
            &["gather", "--to", "b", "--", "s"],
            &["gather", "--to", "b", "--help"],
            &["gather", "--to", "b", "s", "--all"],
            &["pack", "--to", "b", "--source", "n=w", "s"],
            &["--to", "b", "gather", "s"],
        ] {
            assert_eq!(arguments(&given(wrong)), Err(Stop::Usage), "{wrong:?}");
        }
    }

    #[test]
    fn an_argument_that_is_not_utf8_is_refused_before_anything_else() {
        let lossy = |bytes: &[u8]| Err(Stop::Refused(format!("name_not_utf8: {}", String::from_utf8_lossy(bytes))));
        // with no command, and where the arguments could not be read either
        assert_eq!(arguments(&[vec![0xfe]]), lossy(&[0xfe]));
        let two = [b"gather".to_vec(), b"--other".to_vec(), vec![b'a', 0xff], vec![b'b', 0xfe]];
        assert_eq!(arguments(&two), lossy(&[b'a', 0xff]));
        assert_eq!(arguments(&[vec![b'c', b'a', b'f', 0xe9]]), Err(Stop::Refused("name_not_utf8: caf\u{fffd}".into())));
    }

    #[test]
    fn a_source_is_cut_at_its_first_equals() {
        assert_eq!(named(&["a/b=c=d", "e=f"]), Ok(vec![("a/b", "c=d"), ("e", "f")]));
        for (texts, refused) in [
            (&["a"][..], "a"),
            (&["=x"], "=x"),
            (&["a="], "a="),
            (&["a=b", "c", "=d"], "c"),
            (&["a=b", "c=d", "a=second"], "a=second"),
            (&[""], ""),
        ] {
            assert_eq!(named(texts), Err(Stop::Refused(format!("bad_source: {refused}"))), "{texts:?}");
        }
    }

    #[test]
    fn the_paths_git_is_not_asked_about() {
        for asked in ["a", "a/b", "docs/[a]*.txt", ":/docs/one.txt", "a b", "...", ".a", "a./.b"] {
            assert!(path_is_asked(asked), "{asked:?}");
        }
        for not in ["", "/", "/a", "a/", "a//b", ".", "..", "a/./b", "a/../b", "./a", "a/..", "a\0b"] {
            assert!(!path_is_asked(not), "{not:?}");
        }
    }

    #[test]
    fn a_refusal_of_the_crate_is_in_its_words() {
        let refused = |text: &str| of_the_crate(Refusal(text.to_string()));
        assert_eq!(refused("unreadable: files.jsonl"), Stop::Refused("unreadable: files.jsonl".into()));
        assert_eq!(refused("not_a_store: s"), Stop::Refused("not_a_store: s".into()));
        // the system's own words are left out, and a path with `: ` in it is kept whole
        assert_eq!(
            refused("cannot_read: s/files.jsonl: Is a directory (os error 21)"),
            Stop::Begins("cannot_read: s/files.jsonl: ".into())
        );
        assert_eq!(refused("cannot_read: a: b/c: words"), Stop::Begins("cannot_read: a: b/c: ".into()));
    }

    #[test]
    fn what_of_an_environment_reaches_git() {
        let environment: BTreeMap<String, String> = [
            ("PATH", "/bin"),
            ("HOME", "/h"),
            ("TMPDIR", "/t"),
            ("GIT_DIR", "/r.git"),
            ("GIT_WORK_TREE", "/w"),
            ("GIT_CONFIG_COUNT", "1"),
            ("GIT_CONFIG_KEY_0", "a.b"),
            ("GIT_CONFIG_VALUE_0", "c"),
            ("GIT_CONFIG_PARAMETERS", "'a.b'='c'"),
            ("GIT_CONFIG", "/elsewhere"),
            ("GIT_GLOB_PATHSPECS", "1"),
            ("GIT_ICASE_PATHSPECS", "1"),
            ("GIT_NOGLOB_PATHSPECS", "1"),
            ("GIT_LITERAL_PATHSPECS", "0"),
            ("GIT_TERMINAL_PROMPT", "1"),
            ("GIT_DEFAULT_HASH", "sha256"),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
        // some of the names git 2.43.0 lists as belonging to one repository, the two that stay among them
        let local: Vec<String> =
            ["GIT_CONFIG", "GIT_CONFIG_PARAMETERS", "GIT_CONFIG_COUNT", "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"]
                .into_iter()
                .map(str::to_string)
                .collect();
        let reached = reaching(&environment, &local);
        let got: Vec<(&str, &str)> = reached.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
        assert_eq!(
            got,
            [
                ("GIT_CONFIG_COUNT", "1"),
                ("GIT_CONFIG_KEY_0", "a.b"),
                ("GIT_CONFIG_PARAMETERS", "'a.b'='c'"),
                ("GIT_CONFIG_VALUE_0", "c"),
                ("GIT_DEFAULT_HASH", "sha256"),
                ("GIT_LITERAL_PATHSPECS", "1"),
                ("GIT_NOGLOB_PATHSPECS", "1"),
                ("GIT_TERMINAL_PROMPT", "0"),
                ("HOME", "/h"),
                ("PATH", "/bin"),
                ("TMPDIR", "/t"),
            ]
        );
        // the two are set where the caller gave neither
        let none = reaching(&BTreeMap::new(), &local);
        assert_eq!(none.len(), 2);
        assert_eq!(none.get("GIT_LITERAL_PATHSPECS").map(String::as_str), Some("1"));
    }

    #[test]
    fn bytes_are_replaced_wherever_they_stand() {
        assert_eq!(replaced(b"a{here}b{here}", b"{here}", b"/x"), b"a/xb/x");
        assert_eq!(replaced(b"{her}", b"{here}", b"/x"), b"{her}");
        assert_eq!(replaced(b"", b"{here}", b"/x"), b"");
    }

    fn entry(line: &str) -> Listed {
        let value = read(line.as_bytes()).expect("JSON");
        let digest = value.str_of("digest").expect("a digest").to_string();
        Listed { digest, path: value.str_of("path").map(str::to_string), value }
    }

    #[test]
    fn the_places_of_a_digest() {
        let digest = [7u8; 32];
        let d = as_written(&digest);
        let place =
            |repo: &str, commit: &str, at: &str| Place { repo: repo.into(), commit: commit.into(), at: at.into() };
        // the entry's own, then each item of `also` that is an object with two texts; one listed already is passed
        let first = entry(&format!(
            "{{\"digest\":\"{d}\",\"repo\":\"r\",\"commit\":\"c1\",\"at\":\"p1\",\"also\":[7,{{\"commit\":\"c2\"}},\
             {{\"commit\":\"c2\",\"at\":5}},{{\"commit\":\"c2\",\"at\":\"p2\"}},{{\"commit\":\"c1\",\"at\":\"p1\"}}]}}"
        ));
        // a store that lists it with a path gives no place, and neither does an `also` that is no list
        let with_path =
            entry(&format!("{{\"digest\":\"{d}\",\"path\":\"f\",\"repo\":\"r\",\"commit\":\"c9\",\"at\":\"p9\"}}"));
        let no_list =
            entry(&format!("{{\"digest\":\"{d}\",\"repo\":\"q\",\"also\":{{\"commit\":\"c3\",\"at\":\"p3\"}}}}"));
        // no `commit` and no `at` of its own: its `also` gives the places, under its `repo`
        let third = entry(&format!(
            "{{\"digest\":\"{d}\",\"repo\":\"q\",\"also\":[{{\"commit\":\"c2\",\"at\":\"p2\"}},{{\"commit\":\"c4\",\"at\":\"\"}}]}}"
        ));
        // a `repo` that is no text gives none, whatever its `also` has
        let no_repo = entry(&format!(
            "{{\"digest\":\"{d}\",\"repo\":7,\"commit\":\"c5\",\"at\":\"p5\",\"also\":[{{\"commit\":\"c6\",\"at\":\"p6\"}}]}}"
        ));
        let stores: Vec<Opened> = [first, with_path, no_list, third, no_repo]
            .into_iter()
            .map(|entry| Opened { path: "s".into(), files: vec![entry] })
            .collect();
        assert_eq!(
            places(&stores, &digest),
            [place("r", "c1", "p1"), place("r", "c2", "p2"), place("q", "c2", "p2"), place("q", "c4", "")]
        );
        assert!(places(&stores, &[8u8; 32]).is_empty());
    }
}
