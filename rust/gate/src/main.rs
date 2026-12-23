//! The gate of brief 1 (`design/briefs/ROWS.md`, part 5).
//!
//! One program. It prints a line a test, and a last line with the count. It holds the program `study`, found beside
//! itself, to the Python reference: the pinned cases, and every store of the repository. It reads JSON with
//! `serde_json`, never with the crate it holds. Only G7 calls that crate as a library, to ask it about one record
//! alone.
//!
//!     gate [--root DIR] [--study PROGRAM] [--python PROGRAM] [--reference DIR] [--skip G1,G8]
//!
//! `--root` is the repository, and without it the one this program was built in. `--reference DIR` names a folder that
//! `harness/pin_rows.py stores --to DIR` wrote for this state of the repository. Without it the gate runs that
//! command itself. A test named after `--skip` is not run and is counted as skipped: the planted faults are read
//! without G1, which does not read the crate, and without G8, the cost.
//!
//! It ends with 1 where a test is red, and else 0. Every line is the same from run to run but G8's, which gives
//! times. It runs on a Unix system: one case has a file whose name is not UTF-8.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use ciris_study::check::{check, FileIn, Folder, Word};
use ciris_study::schema::Schema;
use serde_json::{Map, Value as Json};
use sha2::{Digest, Sha256};

/// CIRISPersist's `src/schema/study.rs` at `v63.3.0`, byte for byte. `persist/FROM.md` says where it came from.
#[rustfmt::skip]
#[allow(dead_code, unused, clippy::all, clippy::pedantic)]
#[path = "../persist/study.rs"]
mod persist;

const PERSIST_RS: &[u8] = include_bytes!("../persist/study.rs");
const PERSIST_SCHEMA: &[u8] = include_bytes!("../persist/study_0.schema.json");
const PERSIST_RS_SHA256: &str = "99156c112be61883367f27ce3ec793bcab2abdb7d16c09f7255b69ed73c63c17";
const PERSIST_SCHEMA_SHA256: &str = "5cfa42371012c68b013bade2a063f8882c75172860c02d007ebd2714b681cf26";

/// The rules that one record alone can break and that both checkers have: the name here, and the name there.
const BOTH: [(&str, &str); 19] = [
    ("decided_by_on_something_settled", "decided_by_needs_open_or_wager"),
    ("freeze_not_sealed_before", "sealed_form_is_for_before"),
    ("gap_without_reason", "gap_without_reason"),
    ("ground_not_pinned", "ground_not_pinned"),
    ("joint_does_not_fit_readers", "joint_does_not_fit_readers"),
    ("lesson_parts", "lesson_parts"),
    ("match_does_not_fit_state", "match_does_not_fit_state"),
    ("measured_without_run", "measured_without_run"),
    ("must_name_a_record", "must_name_a_record"),
    ("must_name_a_statement", "must_name_a_statement"),
    ("nothing_could_prove_it_wrong", "nothing_could_prove_it_wrong"),
    ("owed_not_on_a_question", "owed_test_is_a_question"),
    ("owed_without_decided_by", "owed_test_without_decided_by"),
    ("proved_without_proof", "proved_without_proof"),
    ("reported_without_source", "reported_without_source"),
    ("runs_missing_without_reason", "runs_missing_without_reason"),
    ("scored_without_a_run", "scored_without_a_run"),
    ("sealed_without_evidence", "sealed_without_evidence"),
    ("strength_does_not_fit_kind", "strength_does_not_fit_kind"),
];

const TESTS: [&str; 8] = ["G1", "G2", "G3", "G4", "G5", "G6", "G7", "G8"];
const HERE: &[u8] = b"{here}";
const USAGE: &str = "gate [--root DIR] [--study PROGRAM] [--python PROGRAM] [--reference DIR] [--skip G1,G8]";

fn main() {
    let code = match Gate::from_args(std::env::args_os().skip(1).collect()) {
        Ok(mut gate) => gate.all(),
        Err(why) => {
            eprintln!("{why}");
            2
        }
    };
    std::process::exit(code);
}

struct Gate {
    root: PathBuf,
    study: PathBuf,
    python: OsString,
    reference: Option<PathBuf>,
    skip: BTreeSet<String>,
    /// A folder of the gate's own, made when it starts and removed when it ends.
    work: PathBuf,
    /// What `study store rows STORE --to DIR` made for each store, made once.
    made: BTreeMap<String, Result<PathBuf, String>>,
    green: usize,
    red: usize,
    skipped: usize,
}

/// What a program printed and the number it ended with.
struct Ran {
    out: Vec<u8>,
    err: Vec<u8>,
    ends: Option<i32>,
}

/// What `pin_rows.py stores` wrote: the folder, and its `stores.json`.
struct Reference {
    dir: PathBuf,
    stores: Json,
}

impl Gate {
    fn from_args(args: Vec<OsString>) -> Result<Gate, String> {
        let mut root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let (mut study, mut python, mut reference, mut skip) = (None, OsString::from("python3"), None, BTreeSet::new());
        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let value = args.next().ok_or(USAGE)?;
            match flag.to_str() {
                Some("--root") => root = PathBuf::from(value),
                Some("--study") => study = Some(PathBuf::from(value)),
                Some("--python") => python = value,
                Some("--reference") => reference = Some(PathBuf::from(value)),
                Some("--skip") => {
                    for test in value.to_str().ok_or(USAGE)?.split(',') {
                        if !TESTS.contains(&test) {
                            return Err(format!("{test} is no test of the gate\n{USAGE}"));
                        }
                        skip.insert(test.to_owned());
                    }
                }
                _ => return Err(USAGE.to_owned()),
            }
        }
        let root = fs::canonicalize(&root).map_err(|e| format!("{}: {e}", root.display()))?;
        let study = match study {
            Some(given) => given,
            None => std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("study"),
        };
        let study = fs::canonicalize(&study).map_err(|_| {
            format!("No program at {}. Build the workspace first: cargo build --release", study.display())
        })?;
        let reference = match reference {
            Some(dir) => Some(fs::canonicalize(&dir).map_err(|e| format!("{}: {e}", dir.display()))?),
            None => None,
        };
        let tmp = fs::canonicalize(std::env::temp_dir()).map_err(|e| e.to_string())?;
        let work = tmp.join(format!("study-gate-{}", std::process::id()));
        Ok(Gate { root, study, python, reference, skip, work, made: BTreeMap::new(), green: 0, red: 0, skipped: 0 })
    }

    fn all(&mut self) -> i32 {
        if let Err(e) = fs::create_dir(&self.work) {
            eprintln!("{}: {e}", self.work.display());
            return 2;
        }
        self.pins();
        let stores = self.stores();
        let reference = self.reference();
        self.rows(&reference, &stores);
        self.answers(&reference, &stores);
        self.held(&reference, &stores);
        self.cases();
        self.count(&stores);
        self.second_opinion(&stores);
        self.cost(&stores);
        let _ = fs::remove_dir_all(&self.work);
        let skipped = if self.skipped > 0 { format!(", {} skipped", self.skipped) } else { String::new() };
        println!("{} tests: {} green, {} red{skipped}", self.green + self.red + self.skipped, self.green, self.red);
        i32::from(self.red > 0)
    }

    /// One line for one test.
    fn say(&mut self, test: &str, name: &str, bad: Option<String>) {
        match bad {
            None => {
                self.green += 1;
                println!("green  {test}  {name}");
            }
            Some(why) => {
                self.red += 1;
                println!("RED    {test}  {name}: {why}");
            }
        }
    }

    fn skips(&mut self, test: &str) -> bool {
        if self.skip.contains(test) {
            self.skipped += 1;
            println!("skipped  {test}");
            return true;
        }
        false
    }

    /// The program held, run where the reference was run, with nothing in its environment.
    fn study<S: AsRef<OsStr>>(&self, args: &[S], cwd: &Path) -> Result<Ran, String> {
        let mut command = Command::new(&self.study);
        command.args(args).current_dir(cwd).env_clear();
        ran(command, "study")
    }

    fn python(&self, args: &[&OsStr]) -> Result<Ran, String> {
        let mut command = Command::new(&self.python);
        command.arg("-B").args(args).current_dir(&self.root);
        ran(command, "python")
    }

    /// The repository's stores, by name: `fields/FIELD/SOURCE/store`.
    fn stores(&self) -> Vec<String> {
        let mut found = Vec::new();
        for field in entries(&self.root.join("fields")) {
            for source in entries(&self.root.join("fields").join(&field)) {
                let name = format!("fields/{field}/{source}/store");
                if self.root.join(&name).is_dir() {
                    found.push(name);
                }
            }
        }
        found.sort();
        found
    }

    /// What the reference makes of every store now.
    fn reference(&mut self) -> Result<Reference, String> {
        if ["G2", "G3", "G4"].iter().all(|test| self.skip.contains(*test)) {
            return Err("not asked".to_owned());
        }
        let dir = match &self.reference {
            Some(dir) => dir.clone(),
            None => {
                let dir = self.work.join("reference");
                let args = ["harness/pin_rows.py".as_ref(), "stores".as_ref(), "--to".as_ref(), dir.as_os_str()];
                let ran = self.python(&args)?;
                if ran.ends != Some(0) {
                    return Err(format!("pin_rows.py stores ended with {}: {}", ends(&ran), last_line(&ran)));
                }
                dir
            }
        };
        let stores = read_json(&dir.join("stores.json")).map_err(|e| format!("the reference's stores.json: {e}"))?;
        Ok(Reference { dir, stores })
    }

    // ------------------------------------------------------------------------------------------------ G1

    /// G1: the pins are the reference's.
    fn pins(&mut self) {
        if self.skips("G1") {
            return;
        }
        let bad = self.pins_are_the_references().err();
        self.say("G1", "the pins are the reference's", bad);
    }

    fn pins_are_the_references(&self) -> Result<(), String> {
        let kept = self.root.join("rust/pins");
        let names = ["PINS_SHAPE.md", "cases.json", "pins.sha256"];
        let found = entries(&kept);
        if found != names {
            return Err(format!("rust/pins holds {}, and the reference writes {}", found.join(", "), names.join(", ")));
        }
        let again = self.work.join("pins");
        let args = ["harness/pin_rows.py".as_ref(), "cases".as_ref(), "--to".as_ref(), again.as_os_str()];
        let ran = self.python(&args)?;
        if ran.ends != Some(0) {
            return Err(format!("pin_rows.py cases ended with {}: {}", ends(&ran), last_line(&ran)));
        }
        for name in names {
            if read(&kept.join(name))? != read(&again.join(name))? {
                return Err(format!("rust/pins/{name} is not what the reference writes now"));
            }
        }
        let list = String::from_utf8(read(&kept.join("pins.sha256"))?).map_err(|_| "pins.sha256 is not UTF-8")?;
        for line in list.lines() {
            let (digest, name) = line.split_once("  ").ok_or("pins.sha256 has a line that is no digest and name")?;
            if sha(&read(&kept.join(name))?) != digest {
                return Err(format!("{name} is not the file pins.sha256 names"));
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------ G2

    /// The folder where the program held wrote a store's two files. The command is run once for each store.
    fn made(&mut self, name: &str) -> Result<PathBuf, String> {
        if let Some(known) = self.made.get(name) {
            return known.clone();
        }
        let to = self.work.join("made").join(flat(name));
        let result = match self
            .study(&[OsStr::new("store"), "rows".as_ref(), name.as_ref(), "--to".as_ref(), to.as_os_str()], &self.root)
        {
            Ok(ran) if matches!(ran.ends, Some(0 | 1)) => Ok(to),
            Ok(ran) => Err(format!("`study store rows` ended with {}: {}", ends(&ran), self.show(&ran.err))),
            Err(why) => Err(why),
        };
        self.made.insert(name.to_owned(), result.clone());
        result
    }

    /// G2: the stores' rows. Three things are the same bytes.
    fn rows(&mut self, reference: &Result<Reference, String>, stores: &[String]) {
        if self.skips("G2") {
            return;
        }
        for name in listed(reference, stores) {
            let bad = self.rows_of(reference, &name).err();
            self.say("G2", &name, bad);
        }
    }

    fn rows_of(&mut self, reference: &Result<Reference, String>, name: &str) -> Result<(), String> {
        let reference = reference.as_ref().map_err(|why| format!("the reference did not run: {why}"))?;
        let store = self.root.join(name);
        if !store.is_dir() {
            return Err("the reference names a store that is not there".to_owned());
        }
        let two = |dir: &Path| -> Result<[Vec<u8>; 2], String> {
            Ok([read(&dir.join("rows.jsonl"))?, read(&dir.join("waiting.jsonl"))?])
        };
        let before = two(&store)?;
        let made = self.made(name)?;
        let after = two(&store)?;
        let mine = two(&made)?;
        let theirs = two(&reference.dir.join(flat(name)))?;
        for (n, file) in ["rows.jsonl", "waiting.jsonl"].iter().enumerate() {
            if after[n] != before[n] {
                return Err(format!("`study store rows --to` changed the store's own {file}"));
            }
            if let Some(at) = differs(&before[n], &theirs[n]) {
                return Err(format!("the committed {file} is not what the reference makes now: {at}"));
            }
            if let Some(at) = differs(&mine[n], &theirs[n]) {
                return Err(format!("{file} is not what the reference makes: {at}"));
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------ G3 and G4

    /// G3: the stores' answers. `study check` prints the lines the reference prints now.
    fn answers(&mut self, reference: &Result<Reference, String>, stores: &[String]) {
        if self.skips("G3") {
            return;
        }
        let mut names = listed(reference, stores);
        names.push("format/examples".to_owned());
        for name in names {
            let bad = self.answers_of(reference, &name).err();
            self.say("G3", &name, bad);
        }
    }

    fn answers_of(&self, reference: &Result<Reference, String>, name: &str) -> Result<(), String> {
        let reference = reference.as_ref().map_err(|why| format!("the reference did not run: {why}"))?;
        let entry = &reference.stores[name];
        let args: Vec<&str> = entry["check_args"]
            .as_array()
            .ok_or("the reference has no answers for it")?
            .iter()
            .filter_map(Json::as_str)
            .collect();
        let said = if name == "format/examples" {
            reference.dir.join("examples_check.txt")
        } else {
            reference.dir.join(flat(name)).join("check.txt")
        };
        let ran = self.study(&args, &self.root)?;
        self.same(&ran, &read(&said)?, entry["check_ends"].as_i64())
    }

    /// G4: the stores hold. `study store check` prints the lines the reference prints now, and nothing is wrong.
    fn held(&mut self, reference: &Result<Reference, String>, stores: &[String]) {
        if self.skips("G4") {
            return;
        }
        for name in listed(reference, stores) {
            let bad = self.held_of(reference, &name).err();
            self.say("G4", &name, bad);
        }
    }

    fn held_of(&self, reference: &Result<Reference, String>, name: &str) -> Result<(), String> {
        let reference = reference.as_ref().map_err(|why| format!("the reference did not run: {why}"))?;
        let entry = &reference.stores[name];
        let said = read(&reference.dir.join(flat(name)).join("store_check.txt"))?;
        let ran = self.study(&["store", "check", name], &self.root)?;
        self.same(&ran, &said, entry["store_check_ends"].as_i64())?;
        if ran.ends != Some(0) || said.split(|b| *b == b'\n').any(|line| line.starts_with(b"  WRONG")) {
            return Err("something is wrong in the store".to_owned());
        }
        Ok(())
    }

    /// The program printed these bytes and ended with this number, and printed nothing to standard error.
    fn same(&self, ran: &Ran, out: &[u8], ended: Option<i64>) -> Result<(), String> {
        if let Some(at) = differs(&ran.out, out) {
            return Err(format!("prints something else: {at}"));
        }
        if ran.ends.map(i64::from) != ended || ended.is_none() {
            return Err(format!(
                "ends with {}, and the reference with {}",
                ends(ran),
                ended.map_or("no number".to_owned(), |n| n.to_string())
            ));
        }
        if !ran.err.is_empty() {
            return Err(format!("prints to standard error: {}", self.show(&ran.err)));
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------ G5

    /// G5: the cases.
    fn cases(&mut self) {
        if self.skips("G5") {
            return;
        }
        let doc = match read_json(&self.root.join("rust/pins/cases.json")) {
            Ok(doc) => doc,
            Err(why) => return self.say("G5", "rust/pins/cases.json", Some(why)),
        };
        let Some(cases) = doc["cases"].as_array().filter(|_| doc["spec"] == "ciris/study-pins/0") else {
            return self.say("G5", "rust/pins/cases.json", Some("not a file of ciris/study-pins/0".to_owned()));
        };
        for case in cases {
            let bad = self.case(case).err();
            self.say("G5", case["name"].as_str().unwrap_or("a case with no name"), bad);
        }
    }

    fn case(&self, case: &Json) -> Result<(), String> {
        let work = self.work.join("case");
        if work.exists() {
            fs::remove_dir_all(&work).map_err(|e| e.to_string())?;
        }
        fs::create_dir(&work).map_err(|e| e.to_string())?;
        let steps = case["steps"].as_array().ok_or("no steps")?;
        for (n, step) in steps.iter().enumerate() {
            let step = step.as_object().ok_or("a step that is no object")?;
            let done = if step.contains_key("run") { self.command(step, &work) } else { self.apply(step, &work) };
            done.map_err(|why| format!("step {}: {why}", n + 1))?;
        }
        Ok(())
    }

    /// A step that is no command.
    fn apply(&self, step: &Map<String, Json>, work: &Path) -> Result<(), String> {
        let text = |name: &str| step.get(name).and_then(Json::as_str);
        let io = |e: std::io::Error| e.to_string();
        if let Some(from) = text("copy") {
            known(step, &["copy", "to"])?;
            let to = below(work, text("to").ok_or("a copy to nowhere")?)?;
            fs::copy(self.root.join(from), to).map_err(io)?;
        } else if let Some(path) = text("put") {
            known(step, &["put", "text", "hex", "here"])?;
            let mut bytes = match (text("text"), text("hex")) {
                (Some(text), None) => text.as_bytes().to_vec(),
                (None, Some(hex)) => unhex(hex)?,
                _ => return Err("a put with neither text nor hex, or with both".to_owned()),
            };
            if step.get("here") == Some(&Json::Bool(true)) {
                bytes = replace(&bytes, HERE, work.as_os_str().as_bytes());
            }
            fs::write(below(work, path)?, bytes).map_err(io)?;
        } else if let Some(name) = text("put_named") {
            known(step, &["put_named", "hex"])?;
            let to = work.join(OsStr::from_bytes(&unhex(name)?));
            fs::create_dir_all(to.parent().ok_or("a path with no folder")?).map_err(io)?;
            fs::write(to, unhex(text("hex").ok_or("a put_named with no bytes")?)?).map_err(io)?;
        } else if let Some(path) = text("link") {
            known(step, &["link", "to"])?;
            std::os::unix::fs::symlink(text("to").ok_or("a link to nothing")?, below(work, path)?).map_err(io)?;
        } else if let Some(path) = text("mkdir") {
            known(step, &["mkdir"])?;
            fs::create_dir_all(work.join(path)).map_err(io)?;
        } else if let Some(path) = text("remove") {
            known(step, &["remove"])?;
            fs::remove_file(work.join(path)).map_err(io)?;
        } else {
            return Err("a step the gate does not know".to_owned());
        }
        Ok(())
    }

    /// A command, and what it has to do.
    fn command(&self, step: &Map<String, Json>, work: &Path) -> Result<(), String> {
        known(
            step,
            &[
                "run",
                "usage",
                "refusal",
                "refusal_begins",
                "differs",
                "stand_in",
                "out",
                "out_hex",
                "ends",
                "wrote",
                "made",
                "reference",
            ],
        )?;
        let here = work.as_os_str().as_bytes();
        // an argument is text, or `{"hex": HEX}` for one that is no UTF-8
        let (mut given, mut args): (Vec<String>, Vec<OsString>) = (Vec::new(), Vec::new());
        for a in step["run"].as_array().ok_or("a run that is no list")? {
            let bytes = match (a.as_str(), a.get("hex").and_then(Json::as_str)) {
                (Some(text), _) => replace(text.as_bytes(), HERE, here),
                (None, Some(hex)) => unhex(hex)?,
                (None, None) => return Err("an argument that is neither text nor hex".to_owned()),
            };
            given.push(a.as_str().map_or_else(|| String::from_utf8_lossy(&bytes).into_owned(), str::to_owned));
            args.push(OsString::from_vec(bytes));
        }
        let fault = |why: String| format!("`study {}`: {why}", given.join(" "));

        let before = snapshot(work)?;
        let ran = self.study(&args, work)?;
        let after = snapshot(work)?;
        let (wrote, made, other) = changes(&before, &after);
        if let Some(what) = other.first() {
            return Err(fault(what.clone()));
        }
        let nothing_written = |what: &str| -> Result<(), String> {
            if wrote.is_empty() && made.is_empty() {
                return Ok(());
            }
            let names: Vec<String> =
                wrote.keys().chain(made.iter()).map(|p| String::from_utf8_lossy(p).into_owned()).collect();
            Err(format!("{what}, and it wrote {}", names.join(", ")))
        };

        if step.get("usage") == Some(&Json::Bool(true)) {
            if ran.ends != Some(2) {
                return Err(fault(format!("no command of the program, and it ends with {}", ends(&ran))));
            }
            if !ran.out.is_empty() {
                return Err(fault(format!("no command of the program, and it prints {}", self.show(&ran.out))));
            }
            return nothing_written("no command of the program").map_err(fault);
        }

        let refusal = step.get("refusal").and_then(Json::as_str);
        let begins = step.get("refusal_begins").and_then(Json::as_str);
        if refusal.is_some() || begins.is_some() {
            if ran.ends != Some(3) {
                return Err(fault(format!(
                    "ends with {} where it has to refuse: {}{}",
                    ends(&ran),
                    self.show(&ran.out),
                    self.show(&ran.err)
                )));
            }
            if !ran.out.is_empty() {
                return Err(fault(format!("refuses, and prints {}", self.show(&ran.out))));
            }
            let line_feeds = ran.err.iter().filter(|b| **b == b'\n').count();
            let fits = match (refusal, begins) {
                (Some(line), _) => ran.err == [replace(line.as_bytes(), HERE, here), b"\n".to_vec()].concat(),
                (None, Some(start)) => {
                    ran.err.starts_with(&replace(start.as_bytes(), HERE, here))
                        && line_feeds == 1
                        && ran.err.ends_with(b"\n")
                }
                (None, None) => false,
            };
            if !fits {
                return Err(fault(format!(
                    "refuses with {}, and was asked for {:?}",
                    self.show(&ran.err),
                    refusal.or(begins).unwrap_or_default()
                )));
            }
            return nothing_written("refuses").map_err(fault);
        }

        let asked = match (step.get("out").and_then(Json::as_array), step.get("out_hex").and_then(Json::as_str)) {
            (Some(lines), None) => {
                let mut bytes = Vec::new();
                for line in lines {
                    bytes.extend_from_slice(line.as_str().ok_or("a line that is no text")?.as_bytes());
                    bytes.push(b'\n');
                }
                bytes
            }
            (None, Some(hex)) => unhex(hex)?,
            _ => return Err("a command with nothing asked of it".to_owned()),
        };
        if let Some(at) = differs(&ran.out, &replace(&asked, HERE, here)) {
            return Err(fault(format!("prints something else: {}", at.replace(&*work.to_string_lossy(), "{here}"))));
        }
        if ran.ends.map(i64::from) != step.get("ends").and_then(Json::as_i64) {
            return Err(fault(format!(
                "ends with {}, and was asked for {}",
                ends(&ran),
                step.get("ends").unwrap_or(&Json::Null)
            )));
        }
        if !ran.err.is_empty() {
            return Err(fault(format!("prints to standard error: {}", self.show(&ran.err))));
        }
        let mut asked_wrote = BTreeMap::new();
        for (path, digest) in step.get("wrote").and_then(Json::as_object).ok_or("no `wrote`")? {
            asked_wrote.insert(path.as_bytes().to_vec(), digest.as_str().ok_or("a digest that is no text")?.to_owned());
        }
        if wrote != asked_wrote {
            let name = |map: &BTreeMap<Vec<u8>, String>| {
                map.iter()
                    .map(|(p, d)| format!("{} {}", String::from_utf8_lossy(p), &d[..d.len().min(8)]))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            return Err(fault(format!("wrote [{}], and was asked for [{}]", name(&wrote), name(&asked_wrote))));
        }
        let asked_made: Vec<Vec<u8>> = step
            .get("made")
            .and_then(Json::as_array)
            .ok_or("no `made`")?
            .iter()
            .filter_map(Json::as_str)
            .map(|p| p.as_bytes().to_vec())
            .collect();
        if made != asked_made {
            let name = |list: &[Vec<u8>]| {
                list.iter().map(|p| String::from_utf8_lossy(p).into_owned()).collect::<Vec<_>>().join(", ")
            };
            return Err(fault(format!(
                "made the folders [{}], and was asked for [{}]",
                name(&made),
                name(&asked_made)
            )));
        }
        Ok(())
    }

    /// Bytes a program printed, for a line of the gate: on one line, cut short, with the gate's own folder left out.
    fn show(&self, bytes: &[u8]) -> String {
        let text = String::from_utf8_lossy(bytes).replace(&*self.work.to_string_lossy(), "{work}");
        let short: String = text.chars().take(300).collect();
        format!("{short:?}")
    }

    // ------------------------------------------------------------------------------------------------ G6

    /// G6: the gate's own count.
    fn count(&mut self, stores: &[String]) {
        if self.skips("G6") {
            return;
        }
        for name in stores {
            let bad = self.count_of(name).err();
            self.say("G6", name, bad);
        }
    }

    fn count_of(&mut self, name: &str) -> Result<(), String> {
        let made = self.made(name)?;
        let store = self.root.join(name);
        let rows = jsonl(&made.join("rows.jsonl"))?;
        let waiting = jsonl(&made.join("waiting.jsonl"))?;

        let records = store.join("records");
        let mut names = BTreeSet::new();
        for entry in entries(&records) {
            let id = entry.strip_suffix(".json").ok_or(format!("records holds {entry}, which is no record file"))?;
            names.insert(id.to_owned());
        }
        let mut rowed = HashSet::new();
        if store.join("also.json").exists() {
            let also = read_json(&store.join("also.json"))?;
            for entry in also.as_array().ok_or("also.json is no list")? {
                let entry = entry.as_str().ok_or("also.json names something that is no text")?;
                let other = if entry.starts_with('/') { PathBuf::from(entry) } else { store.join(entry) };
                for row in jsonl(&other.join("rows.jsonl"))? {
                    rowed.insert(
                        row["payload"]["record"].as_str().ok_or("a row elsewhere that names no record")?.to_owned(),
                    );
                }
            }
        }

        let mut lines: BTreeMap<String, usize> = BTreeMap::new();
        let mut above = HashSet::new();
        for (n, row) in rows.iter().enumerate() {
            let payload = &row["payload"];
            let id = payload["record"].as_str().ok_or(format!("row {} names no record", n + 1))?;
            let at = format!("row {}, {id}", n + 1);
            *lines.entry(id.to_owned()).or_default() += 1;
            let bytes = fs::read(records.join(format!("{id}.json")))
                .map_err(|_| format!("{at}: the store has no such record file"))?;
            if payload["evidence_refs"][0].as_str() != Some(&format!("sha-256:{}", sha(&bytes))) {
                return Err(format!("{at}: its first digest is not its record's"));
            }
            for cited in row["cites"].as_array().ok_or(format!("{at}: no `cites`"))? {
                let cited = cited.as_str().ok_or(format!("{at}: cites something that is no text"))?;
                if !above.contains(cited) && !rowed.contains(cited) {
                    return Err(format!(
                        "{at}: cites {cited}, which has no row above it and none in a store this one stands on"
                    ));
                }
            }
            match (payload["score"].as_i64(), row.get("checks").is_some()) {
                (Some(1_000_000), false) | (Some(-1_000_000), true) => {}
                (score, checks) => {
                    return Err(format!(
                        "{at}: a score of {score:?} {} `checks`",
                        if checks { "with" } else { "without" }
                    ))
                }
            }
            above.insert(id.to_owned());
        }
        for (n, line) in waiting.iter().enumerate() {
            let id = line["record"].as_str().ok_or(format!("waiting line {} names no record", n + 1))?;
            *lines.entry(id.to_owned()).or_default() += 1;
        }
        if let Some((id, n)) = lines.iter().find(|(_, n)| **n != 1) {
            return Err(format!("{id} has {n} lines, a row or a waiting line counted alike"));
        }
        let have: BTreeSet<String> = lines.into_keys().collect();
        if let Some(id) = names.difference(&have).next() {
            return Err(format!("{id} has neither a row nor a waiting line"));
        }
        if let Some(id) = have.difference(&names).next() {
            return Err(format!("{id} has a line and no record file"));
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------ G7

    /// G7: the second opinion. CIRISPersist's `check_record` and this crate, each asked about one record file alone.
    fn second_opinion(&mut self, stores: &[String]) {
        if self.skips("G7") {
            return;
        }
        match self.opinions(stores) {
            Ok((summary, bad, lines)) => {
                self.say("G7", &summary, bad);
                for line in lines {
                    println!("           {line}");
                }
            }
            Err(why) => self.say("G7", "the second opinion", Some(why)),
        }
    }

    fn opinions(&self, stores: &[String]) -> Result<(String, Option<String>, Vec<String>), String> {
        if sha(PERSIST_RS) != PERSIST_RS_SHA256 || sha(PERSIST_SCHEMA) != PERSIST_SCHEMA_SHA256 {
            return Err("a file under rust/gate/persist is not the one FROM.md names".to_owned());
        }
        let schema = Schema::format().map_err(|why| format!("the crate cannot read its schema: {why}"))?;
        let doc = read_json(&self.root.join("rust/pins/cases.json"))?;
        let mut known = BTreeMap::new();
        for entry in doc["known_differences"].as_array().ok_or("cases.json lists no known differences")? {
            let (file, reason) = (entry["file"].as_str(), entry["persist"].as_str());
            known.insert(
                file.ok_or("a known difference with no file")?.to_owned(),
                reason.ok_or("a known difference with no reason")?.to_owned(),
            );
        }

        let mut files = Vec::new();
        for folder in stores.iter().map(|name| format!("{name}/records")).chain(["format/examples".to_owned()]) {
            for entry in entries(&self.root.join(&folder)) {
                if entry.ends_with(".json") {
                    files.push((format!("{folder}/{entry}"), entry));
                }
            }
        }

        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let (mut both_take, mut both_refuse, mut listed, mut lines, mut unlisted) =
            (0usize, 0usize, 0usize, Vec::new(), 0usize);
        for (path, name) in &files {
            let bytes = read(&self.root.join(path))?;
            // there
            let there = match std::panic::catch_unwind(|| persist::check_record(&bytes)) {
                Ok(Ok(_)) => None,
                Ok(Err(refusal)) => Some((refusal.reason.to_owned(), refusal.detail)),
                Err(_) => Some(("a panic".to_owned(), String::new())),
            };
            // here
            let folder = Folder::from_files([FileIn { path: path.clone(), name: name.clone(), bytes }], &schema);
            let answers = check(&folder, &[]);
            let here: Vec<&str> = match answers.values().next() {
                Some(answer) if answers.len() == 1 && answer.word == Word::Fails => answer
                    .why
                    .iter()
                    .copied()
                    .filter(|why| {
                        ["unreadable", "shape", "id_used_twice"].contains(why)
                            || BOTH.iter().any(|(mine, _)| mine == why)
                    })
                    .collect(),
                Some(_) if answers.len() == 1 => Vec::new(),
                _ => vec!["no one answer"],
            };
            match (&there, here.is_empty()) {
                (None, true) => both_take += 1,
                (Some(_), false) => both_refuse += 1,
                _ => {
                    let theirs = there
                        .as_ref()
                        .map_or("takes it".to_owned(), |(reason, detail)| format!("refuses it ({reason}: {detail})"));
                    let mine = if here.is_empty() {
                        "takes it".to_owned()
                    } else {
                        format!("refuses it ({})", here.join(", "))
                    };
                    let is_listed =
                        here.is_empty() && there.as_ref().is_some_and(|(reason, _)| known.get(path) == Some(reason));
                    if is_listed {
                        listed += 1;
                        known.remove(path);
                    } else {
                        unlisted += 1;
                    }
                    if is_listed || unlisted <= 20 {
                        lines.push(format!(
                            "{path}: CIRISPersist's checker {theirs}, this crate {mine}{}",
                            if is_listed { ". Listed" } else { ". NOT LISTED" }
                        ));
                    }
                }
            }
        }
        std::panic::set_hook(hook);

        let summary = format!(
            "the second opinion: {} record files, both take {both_take}, both refuse {both_refuse}, {} differ",
            files.len(),
            listed + unlisted
        );
        let bad = if unlisted > 0 {
            Some(format!("{unlisted} differences that cases.json does not list"))
        } else {
            known.keys().next().map(|file| format!("cases.json lists {file} as a difference, and the two agree on it"))
        };
        Ok((summary, bad, lines))
    }

    // ------------------------------------------------------------------------------------------------ G8

    /// G8: the cost. The eleven stores' rows, one store after another: the median of five, against the reference's.
    fn cost(&mut self, stores: &[String]) {
        if self.skips("G8") {
            return;
        }
        match self.costs(stores) {
            Ok((mine, theirs)) => {
                let name = format!("the cost: rows for {} stores, the median of 5: study {mine:.3} s, the reference {theirs:.3} s, one part in {:.1}", stores.len(), theirs / mine);
                self.say(
                    "G8",
                    &name,
                    if mine * 10.0 <= theirs {
                        None
                    } else {
                        Some("more than a tenth of the reference's time".to_owned())
                    },
                );
            }
            Err(why) => self.say("G8", "the cost", Some(why)),
        }
    }

    fn costs(&self, stores: &[String]) -> Result<(f64, f64), String> {
        let ran = self.python(&["harness/pin_rows.py".as_ref(), "time".as_ref()])?;
        if ran.ends != Some(0) {
            return Err(format!("pin_rows.py time ended with {}: {}", ends(&ran), last_line(&ran)));
        }
        let said: Json = serde_json::from_slice(ran.out.trim_ascii()).map_err(|e| format!("pin_rows.py time: {e}"))?;
        let theirs = said["median"].as_f64().ok_or("pin_rows.py time gave no median")?;
        let mut times = Vec::new();
        for pass in 0..5 {
            let started = Instant::now();
            for name in stores {
                let to = self.work.join("cost").join(pass.to_string()).join(flat(name));
                let ran = self.study(
                    &[OsStr::new("store"), "rows".as_ref(), name.as_ref(), "--to".as_ref(), to.as_os_str()],
                    &self.root,
                )?;
                if ran.ends != Some(0) {
                    return Err(format!("`study store rows {name}` ended with {}", ends(&ran)));
                }
            }
            times.push(started.elapsed().as_secs_f64());
        }
        times.sort_by(f64::total_cmp);
        Ok((times[2], theirs))
    }
}

// ---------------------------------------------------------------------------------------------------- helpers

fn ran(mut command: Command, what: &str) -> Result<Ran, String> {
    let output = command.output().map_err(|e| format!("{what} did not start: {e}"))?;
    Ok(Ran { out: output.stdout, err: output.stderr, ends: output.status.code() })
}

fn ends(ran: &Ran) -> String {
    ran.ends.map_or("a signal".to_owned(), |n| n.to_string())
}

fn last_line(ran: &Ran) -> String {
    String::from_utf8_lossy(&ran.err).lines().last().unwrap_or_default().to_owned()
}

/// The stores the gate found, and any the reference names that it did not find.
fn listed(reference: &Result<Reference, String>, stores: &[String]) -> Vec<String> {
    let mut names: BTreeSet<String> = stores.iter().cloned().collect();
    if let Ok(Some(theirs)) = reference.as_ref().map(|r| r.stores.as_object()) {
        names.extend(theirs.keys().filter(|name| *name != "format/examples").cloned());
    }
    names.into_iter().collect()
}

/// The names in a folder, in order. A folder that is not there has none.
fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = match fs::read_dir(dir) {
        Ok(entries) => entries.filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).collect(),
        Err(_) => Vec::new(),
    };
    names.sort();
    names
}

fn flat(name: &str) -> String {
    name.replace('/', "_")
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.file_name().unwrap_or_default().to_string_lossy()))
}

fn read_json(path: &Path) -> Result<Json, String> {
    serde_json::from_slice(&read(path)?)
        .map_err(|e| format!("{}: {e}", path.file_name().unwrap_or_default().to_string_lossy()))
}

/// A file of one JSON value a line.
fn jsonl(path: &Path) -> Result<Vec<Json>, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut values = Vec::new();
    for (n, line) in read(path)?.split(|b| *b == b'\n').enumerate() {
        if !line.is_empty() {
            values.push(serde_json::from_slice(line).map_err(|e| format!("{name}, line {}: {e}", n + 1))?);
        }
    }
    Ok(values)
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Result<Vec<u8>, String> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return Err("hex of an odd length".to_owned());
    }
    (0..text.len())
        .step_by(2)
        .map(|n| u8::from_str_radix(&text[n..n + 2], 16).map_err(|_| "not hex".to_owned()))
        .collect()
}

fn replace(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut n = 0;
    while n < bytes.len() {
        if bytes[n..].starts_with(from) {
            out.extend_from_slice(to);
            n += from.len();
        } else {
            out.push(bytes[n]);
            n += 1;
        }
    }
    out
}

/// Where two texts first differ, by line. None where they are the same bytes.
fn differs(got: &[u8], asked: &[u8]) -> Option<String> {
    if got == asked {
        return None;
    }
    let (a, b): (Vec<&[u8]>, Vec<&[u8]>) =
        (got.split(|c| *c == b'\n').collect(), asked.split(|c| *c == b'\n').collect());
    let n = (0..a.len().min(b.len())).find(|n| a[*n] != b[*n]).unwrap_or(a.len().min(b.len()));
    let line = |lines: &[&[u8]]| {
        lines.get(n).map_or("nothing".to_owned(), |l| {
            format!("{:?}", String::from_utf8_lossy(l).chars().take(160).collect::<String>())
        })
    };
    Some(format!("line {}: {} where {} was asked", n + 1, line(&a), line(&b)))
}

/// A path inside a case's folder, with the folders it needs made.
fn below(work: &Path, path: &str) -> Result<PathBuf, String> {
    let to = work.join(path);
    fs::create_dir_all(to.parent().ok_or("a path with no folder")?).map_err(|e| e.to_string())?;
    Ok(to)
}

/// Every member of a step is one the gate knows.
fn known(step: &Map<String, Json>, names: &[&str]) -> Result<(), String> {
    match step.keys().find(|name| !names.contains(&name.as_str())) {
        Some(name) => Err(format!("a step with a member the gate does not know, {name}")),
        None => Ok(()),
    }
}

/// Every file, link and folder under a folder: `folder`, `link`, or a file's digest.
fn snapshot(root: &Path) -> Result<BTreeMap<Vec<u8>, String>, String> {
    fn walk(dir: &Path, prefix: &[u8], out: &mut BTreeMap<Vec<u8>, String>) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let mut path = prefix.to_vec();
            if !path.is_empty() {
                path.push(b'/');
            }
            path.extend_from_slice(entry.file_name().as_bytes());
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                out.insert(path, "link".to_owned());
            } else if kind.is_dir() {
                out.insert(path.clone(), "folder".to_owned());
                walk(&entry.path(), &path, out)?;
            } else {
                out.insert(path, sha(&fs::read(entry.path())?));
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    walk(root, b"", &mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

type Wrote = BTreeMap<Vec<u8>, String>;

/// What a command did to a folder: the files it made or changed, the folders it made, and anything else, which no
/// command may do.
fn changes(
    before: &BTreeMap<Vec<u8>, String>,
    after: &BTreeMap<Vec<u8>, String>,
) -> (Wrote, Vec<Vec<u8>>, Vec<String>) {
    let (mut wrote, mut made, mut other) = (BTreeMap::new(), Vec::new(), Vec::new());
    let name = |path: &[u8]| String::from_utf8_lossy(path).into_owned();
    for path in before.keys().filter(|path| !after.contains_key(*path)) {
        other.push(format!("it removed {}", name(path)));
    }
    for (path, now) in after {
        let was = before.get(path);
        match (now.as_str(), was.map(String::as_str)) {
            ("folder", None) => made.push(path.clone()),
            ("folder", Some("folder")) | ("link", Some("link")) => {}
            ("folder" | "link", _) => other.push(format!("it made {} a {now}", name(path))),
            (_, Some("folder" | "link")) => other.push(format!("it made {} a file", name(path))),
            (digest, was) if was != Some(digest) => {
                wrote.insert(path.clone(), now.clone());
            }
            _ => {}
        }
    }
    (wrote, made, other)
}
