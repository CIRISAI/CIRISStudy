//! The referee's two commands, run as the program: `rust/node/pins/PINS_SHAPE.md`.
//!
//! `referee pins` is run twice on the pins folder of this repository, each time into a folder of its own. The two
//! runs write the same bytes, they change nothing in the pins folder, they leave no temporary folder behind, and what
//! they write is what the pins folder keeps. So a change to the scripts, to a store or to the referee shows here
//! until `referee pins` is run again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use study_node_referee::hash::{hex, sha256};

/// The pins folder of this repository.
const PINS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../pins");

/// A new and empty folder for one test, under the system's temporary folder. It is removed when the test ends,
/// whichever way it ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let folder = std::env::temp_dir().join(format!("study-node-referee-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        Scratch(folder)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The program, run with these arguments. Its own temporary folders go under `tmp`.
fn referee(arguments: &[&str], tmp: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_referee")).args(arguments).env("TMPDIR", tmp).output().expect("the program runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("UTF-8")
}

/// Every file under a folder, by its path from the folder written with `/`, with the SHA-256 of its bytes.
fn sums_under(folder: &Path) -> BTreeMap<String, String> {
    fn walk(folder: &Path, from: &str, found: &mut BTreeMap<String, String>) {
        for entry in std::fs::read_dir(folder).expect("a folder") {
            let entry = entry.expect("an entry");
            let path = format!("{from}{}", entry.file_name().into_string().expect("a name in UTF-8"));
            if std::fs::metadata(entry.path()).expect("a file or a folder").is_dir() {
                walk(&entry.path(), &format!("{path}/"), found);
            } else {
                found.insert(path, hex(&sha256(&std::fs::read(entry.path()).expect("a file"))));
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(folder, "", &mut found);
    found
}

fn is_empty(folder: &Path) -> bool {
    std::fs::read_dir(folder).expect("a folder").next().is_none()
}

#[test]
fn pins_writes_the_same_bytes_twice_and_they_are_the_pins_kept() {
    let work = Scratch::new("pins");
    let (tmp, first, second) = (work.join("tmp"), work.join("first"), work.join("second"));
    std::fs::create_dir_all(&tmp).expect("a folder");
    let before = sums_under(Path::new(PINS));

    let mut said = Vec::new();
    for out in [&first, &second] {
        let done = referee(&["pins", "--to", out.to_str().expect("UTF-8")], &tmp);
        assert!(done.status.success(), "{}", text(&done.stderr));
        said.push(text(&done.stdout));
    }
    // what is said: the counts, and then each file with its length and its SHA-256
    assert_eq!(said[0], said[1]);
    let lines: Vec<&str> = said[0].lines().collect();
    assert_eq!(lines.len(), 3, "{}", said[0]);
    assert!(lines[0].ends_with(" rows signed") && lines[0].contains(" scripts, "), "{}", lines[0]);

    // the same bytes from both runs
    let cases = std::fs::read(first.join("cases.json")).expect("cases.json");
    let sums = std::fs::read(first.join("pins.sha256")).expect("pins.sha256");
    assert_eq!(cases, std::fs::read(second.join("cases.json")).expect("cases.json"));
    assert_eq!(sums, std::fs::read(second.join("pins.sha256")).expect("pins.sha256"));
    assert_eq!(sums_under(&first).len(), 2, "two files are written and no other");
    assert_eq!(lines[1], format!("cases.json: {} bytes, sha-256 {}", cases.len(), hex(&sha256(&cases))));
    assert!(lines[2].starts_with(&format!("pins.sha256: {} bytes, sha-256 {}, ", sums.len(), hex(&sha256(&sums)))));

    // nothing in the pins folder has changed, and no home is left behind
    assert_eq!(sums_under(Path::new(PINS)), before);
    assert!(is_empty(&tmp), "a temporary folder is left in {}", tmp.display());

    // `cases.json` is one line, written by the rule of 4.1
    assert!(cases.ends_with(b"}\n") && cases.iter().filter(|b| **b == b'\n').count() == 1);
    assert!(cases.starts_with(b"{\"scripts\":[{\"calls\":[{"));

    // `pins.sha256` names every other file of the pins folder, as `sha256sum` writes them, in the order of their
    // paths, and `cases.json` as it was just written
    let mut want = before.clone();
    want.remove("pins.sha256");
    want.insert("cases.json".to_string(), hex(&sha256(&cases)));
    let written: String = want.iter().map(|(path, sum)| format!("{sum}  {path}\n")).collect();
    assert_eq!(text(&sums), written);
    assert!(lines[2].ends_with(&format!(", {} files listed", want.len())), "{}", lines[2]);

    // and both are the files the pins folder keeps
    let kept = |name: &str| std::fs::read(Path::new(PINS).join(name)).unwrap_or_default();
    assert!(cases == kept("cases.json"), "rust/node/pins/cases.json is not what `referee pins` writes: run it again");
    assert!(sums == kept("pins.sha256"), "rust/node/pins/pins.sha256 is not what `referee pins` writes: run it again");
}

#[test]
fn run_writes_the_pins_of_the_scripts_it_is_given() {
    let work = Scratch::new("run");
    let (tmp, out, to) = (work.join("tmp"), work.join("out"), work.join("pins.json"));
    std::fs::create_dir_all(&tmp).expect("a folder");
    let scripts = format!("{PINS}/scripts.json");
    let stores = format!("{PINS}/stores");

    let done = referee(&["run", &scripts, "--stores", &stores, "--to", to.to_str().expect("UTF-8")], &tmp);
    assert!(done.status.success(), "{}", text(&done.stderr));
    let pins = referee(&["pins", "--pins", PINS, "--to", out.to_str().expect("UTF-8")], &tmp);
    assert!(pins.status.success(), "{}", text(&pins.stderr));
    assert_eq!(std::fs::read(&to).expect("the pins"), std::fs::read(out.join("cases.json")).expect("cases.json"));
    assert_eq!(text(&done.stdout).lines().next(), text(&pins.stdout).lines().next());
    assert!(is_empty(&tmp), "a temporary folder is left in {}", tmp.display());
}

#[test]
fn a_command_that_is_not_asked_as_the_usage_says_ends_with_2() {
    let work = Scratch::new("usage");
    for arguments in [
        &[][..],
        &["pin"],
        &["pins", "more"],
        &["pins", "--to"],
        &["pins", "--to", "a", "--to", "b"],
        &["pins", "--stores", "a"],
        &["run"],
        &["run", "scripts.json"],
        &["run", "scripts.json", "--stores", "a"],
        &["run", "scripts.json", "more.json", "--stores", "a", "--to", "b"],
    ] {
        let done = referee(arguments, &work.0);
        assert_eq!(done.status.code(), Some(2), "{arguments:?}");
        assert!(text(&done.stderr).starts_with("usage: referee pins"), "{arguments:?}");
        assert!(done.stdout.is_empty());
    }
    // work that cannot be done ends with 1, and says why
    let nowhere = work.join("nowhere");
    let nowhere = nowhere.to_str().expect("UTF-8");
    for arguments in [&["pins", "--pins", nowhere][..], &["run", nowhere, "--stores", nowhere, "--to", nowhere]] {
        let done = referee(arguments, &work.0);
        assert_eq!(done.status.code(), Some(1), "{arguments:?}");
        assert!(text(&done.stderr).starts_with("referee: "), "{arguments:?}");
    }
    assert!(is_empty(&work.0), "something was written");
}
