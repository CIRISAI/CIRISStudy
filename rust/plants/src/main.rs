//! The planted faults of brief 1 (`design/briefs/ROWS.md`, part 5).
//!
//! Each fault is an edit of the crate's text that matches exactly once. It is built into a copy of the workspace and
//! read by the gate: the whole gate but G1, which does not read the crate, and G8, the cost. A plant is caught when a
//! test is red. A plant that nothing catches is a missing case.
//!
//!     plants [--root DIR] [--work DIR] [--jobs N] [--python PROGRAM] [--only NAME,NAME]
//!
//! It prints a line a plant, in the order of the list, and a last line with the count. It ends with 1 where a plant
//! is missed or does not build, or where a part of the brief has no plant. `--work` is where the copies are built,
//! and without it `rust/target/plants`. Nothing is written anywhere else: the repository is read.
//!
//! No plant touches where `study store rows --to DIR` writes. The gate runs that command on the repository's own
//! stores, and such a plant could write into them. The program checks after every plant that no store's two files
//! have changed, and stops if one has.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

mod list;

/// One planted fault.
pub struct Plant {
    pub name: &'static str,
    /// The part of the brief it is a fault in: `4.6 NAME` is a row of 4.6, `4.2.3` line 3 of 4.2, `rows.2` step 2 of
    /// making the rows, `checking.1` line 1 of checking, `refusal.NAME` a refusal.
    pub covers: &'static str,
    /// The file of `rust/study/src` that is edited.
    pub file: &'static str,
    pub old: &'static str,
    pub new: &'static str,
}

/// Every part of the brief that has to have a plant: 33 rows of 4.6, 7 lines of 4.2, 8 steps of 4.3, 6 steps of
/// making the rows, 4 lines of checking and 8 refusals.
const PARTS: [&str; 66] = [
    "4.6 strength_does_not_fit_kind",
    "4.6 lesson_parts",
    "4.6 reported_without_source",
    "4.6 nothing_could_prove_it_wrong",
    "4.6 ground_not_pinned",
    "4.6 proved_without_proof",
    "4.6 measured_without_run",
    "4.6 decided_by_on_something_settled",
    "4.6 owed_not_on_a_question",
    "4.6 owed_without_decided_by",
    "4.6 owed_state_does_not_fit",
    "4.6 mark_without_its_ground",
    "4.6 replay_does_not_say_what_was_compared",
    "4.6 must_name_a_record",
    "4.6 must_name_a_statement",
    "4.6 lesson_is_not_evidence",
    "4.6 rests_on_something_weaker",
    "4.6 case_of_names_no_lesson",
    "4.6 joint_does_not_fit_readers",
    "4.6 rests_on_itself",
    "4.6 match_does_not_fit_state",
    "4.6 gap_without_reason",
    "4.6 sealed_without_evidence",
    "4.6 freeze_not_sealed_before",
    "4.6 runs_missing_without_reason",
    "4.6 scored_without_a_run",
    "4.6 scored_twice_under_one_rule",
    "4.6 must_name_a_statement, of a comparison or a use",
    "4.6 record_not_held",
    "4.6 file_not_held",
    "4.6 row_not_checked",
    "4.6 no_method_yet",
    "4.6 tests_link_not_held",
    "4.2.1",
    "4.2.2",
    "4.2.3",
    "4.2.4",
    "4.2.5",
    "4.2.6",
    "4.2.7",
    "4.3.1",
    "4.3.2",
    "4.3.3",
    "4.3.4",
    "4.3.5",
    "4.3.6",
    "4.3.7",
    "4.3.8",
    "rows.1",
    "rows.2",
    "rows.3",
    "rows.4",
    "rows.5",
    "rows.6",
    "checking.1",
    "checking.2",
    "checking.3",
    "checking.4",
    "refusal.unreadable",
    "refusal.no_proper_id",
    "refusal.does_not_fit",
    "refusal.already_here",
    "refusal.not_a_record_file",
    "refusal.not_a_store",
    "refusal.name_not_utf8",
    "refusal.cannot_read",
];

/// Parts of the brief that it asks no plant for, and that have some here.
/// `made` is `Store::made`, which brief 2 added (`design/briefs/NODE.md`, 4.1).
const OTHER_PARTS: [&str; 8] = ["4.4", "4.5", "4.6", "4.7", "4.8", "4.9", "4.10", "made"];
const SOURCES: [&str; 6] = ["lib.rs", "json.rs", "schema.rs", "check.rs", "store.rs", "main.rs"];
const USAGE: &str = "plants [--root DIR] [--work DIR] [--jobs N] [--python PROGRAM] [--only NAME,NAME]";

/// What became of a plant.
enum Outcome {
    /// The tests that were red: for each, how many lines and the first one's name.
    Caught(BTreeMap<String, (usize, String)>),
    Missed,
    DoesNotBuild(String),
}

fn main() {
    std::process::exit(match run() {
        Ok(code) => code,
        Err(why) => {
            eprintln!("{why}");
            2
        }
    });
}

fn run() -> Result<i32, String> {
    let mut root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let (mut work, mut jobs, mut python, mut only) = (None, 4usize, "python3".to_owned(), None);
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(USAGE)?;
        match flag.as_str() {
            "--root" => root = PathBuf::from(value),
            "--work" => work = Some(PathBuf::from(value)),
            "--jobs" => jobs = value.parse().ok().filter(|n| *n > 0).ok_or(USAGE)?,
            "--python" => python = value,
            "--only" => only = Some(value.split(',').map(str::to_owned).collect::<BTreeSet<String>>()),
            _ => return Err(USAGE.to_owned()),
        }
    }
    let root = fs::canonicalize(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    let work = work.unwrap_or_else(|| root.join("rust/target/plants"));
    fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let work = fs::canonicalize(&work).map_err(|e| e.to_string())?;

    // the list itself: every edit matches exactly once, every name is its own, and every part has a plant
    let source = root.join("rust/study/src");
    let mut faults = Vec::new();
    let mut names = BTreeSet::new();
    for plant in list::PLANTS {
        let text = fs::read_to_string(source.join(plant.file)).map_err(|e| format!("{}: {e}", plant.file))?;
        let found = text.matches(plant.old).count();
        if found != 1 {
            faults.push(format!(
                "{}: its text is found {found} times in {}, and has to be found once",
                plant.name, plant.file
            ));
        }
        if plant.old == plant.new {
            faults.push(format!("{}: it changes nothing", plant.name));
        }
        if !names.insert(plant.name) {
            faults.push(format!("{}: two plants of one name", plant.name));
        }
        if !PARTS.contains(&plant.covers) && !OTHER_PARTS.contains(&plant.covers) {
            faults.push(format!("{}: {} is no part of the brief", plant.name, plant.covers));
        }
    }
    for part in PARTS {
        if !list::PLANTS.iter().any(|plant| plant.covers == part) {
            faults.push(format!("no plant for {part}"));
        }
    }
    if !faults.is_empty() {
        return Err(faults.join("\n"));
    }
    let chosen: Vec<&Plant> =
        list::PLANTS.iter().filter(|plant| only.as_ref().is_none_or(|names| names.contains(plant.name))).collect();
    if let Some(names) = &only {
        if let Some(name) = names.iter().find(|name| !list::PLANTS.iter().any(|plant| plant.name == *name)) {
            return Err(format!("{name} is no plant"));
        }
    }

    // what the reference makes of every store now, made once for all the plants
    let reference = work.join("reference");
    if reference.exists() {
        fs::remove_dir_all(&reference).map_err(|e| e.to_string())?;
    }
    eprintln!("the reference reads the stores");
    let made = Command::new(&python)
        .args(["-B", "harness/pin_rows.py", "stores", "--to"])
        .arg(&reference)
        .current_dir(&root)
        .output()
        .map_err(|e| format!("{python} did not start: {e}"))?;
    if !made.status.success() {
        return Err(format!("pin_rows.py stores: {}", String::from_utf8_lossy(&made.stderr)));
    }
    let stores = store_files(&root)?;

    let queue: Mutex<Vec<(usize, &Plant)>> = Mutex::new(chosen.iter().copied().enumerate().rev().collect());
    let results: Mutex<BTreeMap<usize, Outcome>> = Mutex::new(BTreeMap::new());
    let stop: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|scope| {
        for worker in 0..jobs.min(chosen.len()) {
            let (root, work, reference, stores) = (&root, &work, &reference, &stores);
            let (queue, results, stop) = (&queue, &results, &stop);
            scope.spawn(move || {
                let copy = work.join(format!("w{worker}"));
                if let Err(why) = prepare(root, &copy) {
                    *stop.lock().unwrap() = Some(why);
                    return;
                }
                loop {
                    if stop.lock().unwrap().is_some() {
                        return;
                    }
                    let Some((n, plant)) = queue.lock().unwrap().pop() else {
                        return;
                    };
                    let outcome = match try_plant(root, &copy, reference, plant) {
                        Ok(outcome) => outcome,
                        Err(why) => {
                            *stop.lock().unwrap() = Some(format!("{}: {why}", plant.name));
                            return;
                        }
                    };
                    if store_files(root).as_ref() != Ok(stores) {
                        *stop.lock().unwrap() = Some(format!(
                            "{}: a store of the repository was written to. Look at `git status`",
                            plant.name
                        ));
                        return;
                    }
                    eprintln!("{:>3} of {}  {}", n + 1, queue.lock().unwrap().len() + n + 1, plant.name);
                    results.lock().unwrap().insert(n, outcome);
                }
            });
        }
    });
    if let Some(why) = stop.into_inner().unwrap() {
        return Err(why);
    }

    let results = results.into_inner().unwrap();
    let (mut caught, mut missed, mut broken) = (0, 0, 0);
    for (n, plant) in chosen.iter().enumerate() {
        match &results[&n] {
            Outcome::Caught(tests) => {
                caught += 1;
                let by: Vec<String> = tests
                    .iter()
                    .map(|(test, (lines, first))| {
                        if *lines == 1 {
                            format!("{test} {first}")
                        } else {
                            format!("{test} {first} and {} more", lines - 1)
                        }
                    })
                    .collect();
                println!("caught  {:<52} {:<52} {}", plant.name, plant.covers, by.join("; "));
            }
            Outcome::Missed => {
                missed += 1;
                println!("MISSED  {:<52} {}", plant.name, plant.covers);
            }
            Outcome::DoesNotBuild(why) => {
                broken += 1;
                println!("BROKEN  {:<52} {}: does not build: {why}", plant.name, plant.covers);
            }
        }
    }
    println!("{} plants: {caught} caught, {missed} missed, {broken} that do not build", chosen.len());
    Ok(i32::from(missed + broken > 0))
}

/// A copy of the workspace for one worker: everything under `rust` but what is built, and the schema the crate reads
/// when it is built.
fn prepare(root: &Path, copy: &Path) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    fs::create_dir_all(copy.join("format")).map_err(io)?;
    fs::copy(root.join("format/study.schema.json"), copy.join("format/study.schema.json")).map_err(io)?;
    let to = copy.join("rust");
    fs::create_dir_all(&to).map_err(io)?;
    for entry in fs::read_dir(&to).map_err(io)? {
        let entry = entry.map_err(io)?;
        if entry.file_name() != "target" {
            let at = entry.path();
            if at.is_dir() { fs::remove_dir_all(&at) } else { fs::remove_file(&at) }.map_err(io)?;
        }
    }
    copy_tree(&root.join("rust"), &to, true).map_err(io)
}

fn copy_tree(from: &Path, to: &Path, top: bool) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if top && entry.file_name() == "target" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &to.join(entry.file_name()), false)?;
        } else {
            fs::copy(entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

/// Plant one fault in a worker's copy, build it, and read it with the gate.
fn try_plant(root: &Path, copy: &Path, reference: &Path, plant: &Plant) -> Result<Outcome, String> {
    let io = |e: std::io::Error| e.to_string();
    let (source, planted) = (root.join("rust/study/src"), copy.join("rust/study/src"));
    for file in SOURCES {
        let text = fs::read_to_string(source.join(file)).map_err(io)?;
        let text = if file == plant.file { text.replacen(plant.old, plant.new, 1) } else { text };
        // written only where it differs, so that what has not changed is not built again
        if fs::read_to_string(planted.join(file)).ok().as_deref() != Some(text.as_str()) {
            fs::write(planted.join(file), text).map_err(io)?;
        }
    }
    let built = Command::new("cargo")
        .args(["build", "--release", "--offline", "--quiet", "-p", "ciris-study", "-p", "study-gate"])
        .current_dir(copy.join("rust"))
        .output()
        .map_err(|e| format!("cargo did not start: {e}"))?;
    if !built.status.success() {
        let said = String::from_utf8_lossy(&built.stderr);
        let first = said.lines().find(|line| line.starts_with("error")).unwrap_or("no line of an error").to_owned();
        return Ok(Outcome::DoesNotBuild(first));
    }
    let read = Command::new(copy.join("rust/target/release/gate"))
        .arg("--root")
        .arg(root)
        .arg("--reference")
        .arg(reference)
        .args(["--skip", "G1,G8"])
        .output()
        .map_err(|e| format!("the gate did not start: {e}"))?;
    let said = String::from_utf8_lossy(&read.stdout);
    let mut red: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for line in said.lines().filter(|line| line.starts_with("RED    ")) {
        let mut words = line["RED    ".len()..].splitn(2, "  ");
        let (test, rest) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
        let name = rest.split(": ").next().unwrap_or_default().to_owned();
        red.entry(test.to_owned()).or_insert((0, name)).0 += 1;
    }
    match (read.status.code(), red.is_empty()) {
        (Some(1), false) => Ok(Outcome::Caught(red)),
        (Some(0), true) => Ok(Outcome::Missed),
        (code, _) => Err(format!("the gate ended with {code:?}: {}", String::from_utf8_lossy(&read.stderr))),
    }
}

/// The two files of every store of the repository, as they are now.
fn store_files(root: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let mut found = Vec::new();
    let fields = root.join("fields");
    for field in fs::read_dir(&fields).map_err(|e| e.to_string())?.filter_map(Result::ok) {
        let Ok(sources) = fs::read_dir(field.path()) else {
            continue;
        };
        for source in sources.filter_map(Result::ok) {
            for name in ["rows.jsonl", "waiting.jsonl"] {
                let at = source.path().join("store").join(name);
                if let Ok(bytes) = fs::read(&at) {
                    found.push((at, bytes));
                }
            }
        }
    }
    found.sort();
    Ok(found)
}
