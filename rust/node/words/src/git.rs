//! A place asked of a source: `design/briefs/WORDS.md`, 4.4, "the program's own way".
//!
//! A place is a repository text, a commit and a path, and its source is where the caller said that repository is.
//! Asked, it gives the bytes of a file or one word. Git does the asking, in a folder of its own that is removed at
//! the end. What a source gives is hashed by whoever asked, and never run.

use ciris_study::check::sha256_hex;
use ciris_study::Refusal;
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// How many commits, and how many files, one call asks a source for.
const COMMITS_A_CALL: usize = 50;
const FILES_A_CALL: usize = 200;

/// The two variables of git's own list that stay: they carry the settings a caller gives for one call.
const STAY: [&str; 2] = ["GIT_CONFIG_PARAMETERS", "GIT_CONFIG_COUNT"];

/// Two variables that make git match a path another way than as it is written. They are taken out: with either
/// set, git refuses to take a path as it is written, and every place would be `path`.
const MATCHING: [&str; 2] = ["GIT_GLOB_PATHSPECS", "GIT_ICASE_PATHSPECS"];

/// The folder git works in. It is removed when this is let go, whatever the end is.
struct Work(PathBuf);

impl Work {
    /// A new folder under the system's temporary folder, for this program alone. Where it cannot be made, the
    /// refusal names the temporary folder and not the new one, whose name no caller chose.
    fn new() -> Result<Work, Refusal> {
        let under = std::env::temp_dir();
        let mut n = 0;
        loop {
            let folder = under.join(format!("study-words.{}.{n}", std::process::id()));
            let mut make = std::fs::DirBuilder::new();
            #[cfg(unix)]
            std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
            match make.create(&folder) {
                Ok(()) => return Ok(Work(folder)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < 1000 => n += 1,
                Err(e) => return Err(Refusal(format!("cannot_read: {}: {e}", under.display()))),
            }
        }
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The work repository of one source.
#[derive(Default)]
struct Repo {
    /// Where it is, or none where it could not be made.
    dir: Option<PathBuf>,
    /// For each id asked so far: whether the source gave a commit by it.
    commits: HashMap<String, bool>,
}

/// Git, as the program runs it.
pub struct Git {
    /// The variables taken out of the caller's environment for every call.
    taken_out: Vec<OsString>,
    work: Option<Work>,
    /// The work repository of each source, by the repository text.
    repos: HashMap<String, Repo>,
}

/// Given to every call of git, before anything else: git's own upkeep of a repository is not started. A setting
/// given this way stands over one the caller's environment gives.
const UPKEEP_OFF: [&str; 4] = ["-c", "maintenance.auto=false", "-c", "gc.auto=0"];

/// Whether a commit is 40 hex digits in lower case.
fn is_commit_id(commit: &str) -> bool {
    commit.len() == 40 && commit.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether a path can be asked: it is not empty, neither begins nor ends with `/`, has no part between two `/`
/// that is empty, `.` or `..`, and holds no byte 0.
fn can_be_asked(path: &str) -> bool {
    !path.contains('\0') && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

impl Git {
    /// Git is started, first with `--version`, and asked which variables belong to one repository. It is found
    /// on the caller's `PATH`. Refused where it cannot be started.
    pub fn start() -> Result<Git, Refusal> {
        let no_git = |words: String| Refusal(format!("no_git: {words}"));
        let version = Command::new("git").arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).status();
        match version {
            Ok(ended) if ended.success() => {}
            Ok(ended) => return Err(no_git(format!("git --version: {ended}"))),
            Err(e) => return Err(no_git(e.to_string())),
        }
        let listed = Command::new("git").args(["rev-parse", "--local-env-vars"]).stdin(Stdio::null()).output();
        let listed = match listed {
            Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
            Ok(out) => return Err(no_git(format!("git rev-parse --local-env-vars: {}", out.status))),
            Err(e) => return Err(no_git(e.to_string())),
        };
        let taken_out =
            listed.split_whitespace().filter(|name| !STAY.contains(name)).chain(MATCHING).map(OsString::from).collect();
        Ok(Git { taken_out, work: None, repos: HashMap::new() })
    }

    /// One call of git: the caller's environment without the variables taken out, with git's own questions off
    /// and paths taken as they are written, with git's own upkeep off, and with no standard input. What git says
    /// of itself is not passed on.
    ///
    /// The upkeep: after a fetch git starts `maintenance run --auto`, and where a repository has gathered more
    /// than fifty packs that goes on in the background, after this program has ended and removed the folder.
    fn git<I: IntoIterator<Item = S>, S: AsRef<OsStr>>(&self, dir: Option<&Path>, args: I) -> Command {
        let mut git = Command::new("git");
        git.args(UPKEEP_OFF);
        for name in &self.taken_out {
            git.env_remove(name);
        }
        git.env("GIT_TERMINAL_PROMPT", "0").env("GIT_LITERAL_PATHSPECS", "1");
        git.stdin(Stdio::null()).stderr(Stdio::null());
        if let Some(dir) = dir {
            git.arg("--git-dir").arg(dir);
        }
        git.args(args);
        git
    }

    /// Whether a call ended well.
    fn does<I: IntoIterator<Item = S>, S: AsRef<OsStr>>(&self, dir: Option<&Path>, args: I) -> bool {
        self.git(dir, args).stdout(Stdio::null()).status().is_ok_and(|ended| ended.success())
    }

    /// What a call printed, where it ended well.
    fn gives<I: IntoIterator<Item = S>, S: AsRef<OsStr>>(&self, dir: &Path, args: I) -> Option<Vec<u8>> {
        let out = self.git(Some(dir), args).output().ok()?;
        out.status.success().then_some(out.stdout)
    }

    /// The work repository of a source, made where it is not there yet: bare, with a remote `origin` at the
    /// source that git may ask later for a file it left out. None where git does not make it.
    fn made(&self, work: &Path, name: &str, at: &str) -> Option<PathBuf> {
        let dir = work.join(&sha256_hex(name.as_bytes())[..16]);
        let set = |key: &str, value: &str| self.does(Some(&dir), ["config", key, value]);
        let init = ["init", "--quiet", "--bare", "--object-format=sha1"].map(OsStr::new);
        let made = self.does(None, init.into_iter().chain([dir.as_os_str()]))
            && set("remote.origin.url", at)
            && set("remote.origin.promisor", "true")
            && set("remote.origin.partialclonefilter", "blob:none");
        made.then_some(dir)
    }

    /// Objects fetched from the source by their ids, in one call. A commit is fetched alone, without what came
    /// before it, and a file's bytes are left out of what comes with a commit.
    fn fetch(&self, dir: &Path, commits: bool, ids: &[&str]) -> bool {
        let fetch: &[&str] = match commits {
            true => &["fetch", "--quiet", "--no-tags", "--depth", "1", "--filter=blob:none", "origin"],
            false => &["fetch", "--quiet", "--no-tags", "--filter=blob:none", "origin"],
        };
        self.does(Some(dir), fetch.iter().chain(ids))
    }

    /// The folder git works in, made where it is not there yet. Refused where it cannot be made.
    pub fn folder(&mut self) -> Result<(), Refusal> {
        if self.work.is_none() {
            self.work = Some(Work::new()?);
        }
        Ok(())
    }

    /// Places asked of one source: for each, in the order given, the bytes of the file there, or the word.
    ///
    /// `name` is the repository text and `at` where the caller said it is. A place is a commit and a path.
    pub fn ask(
        &mut self,
        name: &str,
        at: &str,
        places: &[(&str, &str)],
    ) -> Result<Vec<Result<Vec<u8>, &'static str>>, Refusal> {
        self.folder()?;
        let mut repo = self.repos.remove(name).unwrap_or_default();
        if repo.dir.is_none() {
            repo.dir = self.work.as_ref().and_then(|work| self.made(&work.0, name, at));
        }
        let gave = match repo.dir.clone() {
            Some(dir) => self.ask_in(&dir, &mut repo.commits, places),
            // No repository to fetch into: the source gives no object, whatever the cause.
            None => places.iter().map(|_| Err("commit")).collect(),
        };
        self.repos.insert(name.to_owned(), repo);
        Ok(gave)
    }

    fn ask_in(
        &self,
        dir: &Path,
        known: &mut HashMap<String, bool>,
        places: &[(&str, &str)],
    ) -> Vec<Result<Vec<u8>, &'static str>> {
        // 1. The commits, some to a call. Where a call fails, each of its commits is fetched alone.
        let mut new: Vec<&str> = vec![];
        for (commit, _) in places {
            if is_commit_id(commit) && !known.contains_key(*commit) && !new.contains(commit) {
                new.push(*commit);
            }
        }
        for together in new.chunks(COMMITS_A_CALL) {
            let all = self.fetch(dir, true, together);
            for commit in together {
                let is = (all || self.fetch(dir, true, std::slice::from_ref(commit)))
                    && self.gives(dir, ["cat-file", "-t", *commit]).is_some_and(|kind| kind == b"commit\n");
                known.insert((*commit).to_owned(), is);
            }
        }
        // 2. Each path: the entry the commit's tree has there, with its mode and its file's id.
        let ids: Vec<Result<String, &'static str>> = places
            .iter()
            .map(|(commit, path)| {
                if known.get(*commit) != Some(&true) {
                    return Err("commit");
                }
                if !can_be_asked(path) {
                    return Err("path");
                }
                let entry = self.gives(dir, ["ls-tree", *commit, "--", *path]).ok_or("path")?;
                plain_file(&entry).ok_or("path")
            })
            .collect();
        // 3. The files' ids, some to a call. Where a call fails, each is fetched alone, and a failure alone is
        //    passed over: the next step says whether the file is there.
        let mut wanted: Vec<&str> = vec![];
        for id in ids.iter().flatten() {
            if !wanted.contains(&id.as_str()) {
                wanted.push(id);
            }
        }
        for together in wanted.chunks(FILES_A_CALL) {
            if !self.fetch(dir, false, together) {
                for id in together {
                    self.fetch(dir, false, std::slice::from_ref(id));
                }
            }
        }
        // 4. Each place: the bytes, as git gives them for the file, with no change.
        ids.into_iter().map(|id| self.gives(dir, ["cat-file", "blob", &id?]).ok_or("path")).collect()
    }
}

/// The id of the file an entry names, where what `ls-tree` printed is one entry and it is a plain file: mode
/// 100644 or 100755. A folder, a link and a commit of another repository are none.
fn plain_file(printed: &[u8]) -> Option<String> {
    let line = printed.strip_suffix(b"\n").filter(|line| !line.contains(&b'\n'))?;
    let head = std::str::from_utf8(line.split(|b| *b == b'\t').next()?).ok()?;
    let mut parts = head.split(' ');
    let (mode, kind, id) = (parts.next()?, parts.next()?, parts.next()?);
    (matches!(mode, "100644" | "100755") && kind == "blob" && parts.next().is_none()).then(|| id.to_owned())
}
