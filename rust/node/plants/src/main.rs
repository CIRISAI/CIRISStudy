//! The planted faults of brief 2 (`design/briefs/NODE.md`, part 5) and of brief 3 (`design/briefs/WORDS.md`, part 5).
//!
//! Each fault is an edit of one file's text that matches exactly once: a file of the module, or of the program
//! `study-words`. It is built into a copy of the workspace and read by the gate: first by the tests that read the
//! scripts and the cases, and by the tests of the twelve stores, N4 and W7, where those are green. A fault in the
//! program is read by the tests that run the program, W3, W5, W6 and then W7: no other test reads it. N1, N2 and W1
//! read neither the module nor the program, and N11, the cost, is not asked. A plant is caught when a test is red. A
//! plant that nothing catches is a missing script or a missing case.
//!
//!     plants [--root DIR] [--work DIR] [--target DIR] [--only NAME,NAME] [--words] [--scripts-only] [--list]
//!
//! It prints a line a plant, in the order of the two lists, and a last line with the count. It ends with 1 where a
//! plant is missed, does not build, or ends the gate some other way, and with 2 where its own list is at fault.
//! `--list` checks the lists and builds nothing. `--words` takes the plants of brief 3 alone. `--scripts-only` does
//! not ask the twelve stores: a plant that the first tests leave green is then counted as missed. It is for finding
//! the scripts and the cases that are missing, and a run that is to count is made without it.
//!
//! `--work` is where the copy is made and where the gate keeps its nodes' homes, and without it
//! `rust/node/target/plants`. `--target` is the folder the copy is built in, and without it `target` in the work
//! folder. The plants are built one at a time, in one copy with one target folder. The module, the gate and the
//! program are built without optimisation and with what the last build left, so that a plant costs seconds: the
//! crates they stand on are built once, as the workspace's own build builds them. The referee is not built: no test
//! that is asked runs it. Before the first plant the copy is built as it is, and the same tests have to be green.
//!
//! Nothing is written outside the work folder and the target folder, and no node is started: the gate's nodes are
//! engines in memory. The repository is read. After every plant the program holds that no file of either pins
//! folder or of a store of the repository has another length or another time than before, and stops if one has.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

mod list;
mod words;

/// One planted fault.
pub struct Plant {
    pub name: &'static str,
    /// The part of its brief it is a fault in, as [`PARTS`], [`OTHER_PARTS`], [`WORDS_PARTS`] or
    /// [`WORDS_OTHER_PARTS`] names it.
    pub covers: &'static str,
    /// The file that is edited: one of `rust/node/module/src`, or, where it has a `/`, one of `rust/node`.
    pub file: &'static str,
    pub old: &'static str,
    pub new: &'static str,
}

/// Every part that the table of part 5 asks a plant for: 149.
const PARTS: [&str; 149] = [
    // 4.2: the nine members; the five things given to `draft_row` beside the payload; and five of `refs`
    "4.2 refs",
    "4.2 spec",
    "4.2 score",
    "4.2 author",
    "4.2 record",
    "4.2 dimension",
    "4.2 asserted_at",
    "4.2 cohort_scope",
    "4.2 evidence_refs",
    "4.2 kid",
    "4.2 iss",
    "4.2 sub",
    "4.2 row type",
    "4.2 family",
    "4.2 also left out",
    "4.2 the order of cites",
    "4.2 prev",
    "4.2 prev left out",
    "4.2 a row reference",
    // 4.3: the eight words; the three left out; a path from the home; a store known by its resolved folder
    "4.3 unreadable",
    "4.3 member",
    "4.3 spec",
    "4.3 every_seconds",
    "4.3 blobs",
    "4.3 stores",
    "4.3 folder",
    "4.3 twice",
    "4.3 every_seconds left out",
    "4.3 blobs left out",
    "4.3 place left out",
    "4.3 a path from the home",
    "4.3 a resolved folder",
    // 4.4, a round
    "4.4 round: the key",
    "4.4 round: the owner",
    "4.4 round: also",
    "4.4 round: ring",
    "4.4 round: the order",
    "4.4 round: T",
    // 4.4, a pass
    "4.4 pass: wider",
    "4.4 pass: refused",
    "4.4 pass: the crate refuses",
    "4.4 pass: check",
    "4.4 pass: stale rows",
    "4.4 pass: stale waiting",
    "4.4 pass: study_twice",
    "4.4 pass: placement",
    "4.4 pass: unsettled",
    "4.4 pass: ended",
    "4.4 pass: split",
    "4.4 pass: says, a plain row",
    "4.4 pass: says, score",
    "4.4 pass: says, spec",
    "4.4 pass: says, evidence_refs",
    "4.4 pass: says, cited rows signed by the node",
    "4.4 pass: says, the cited records",
    "4.4 pass: following h",
    "4.4 pass: not_held",
    "4.4 pass: cites_unsigned",
    "4.4 pass: the Kernel's door",
    "4.4 pass: the stop",
    "4.4 pass: the answer Row",
    "4.4 pass: its id",
    "4.4 pass: the entry made at once",
    "4.4 pass: the bytes served",
    // 4.5
    "4.5 the record's own file",
    "4.5 the listed file",
    "4.5 a blob folder",
    "4.5 the order of the sources",
    "4.5 the hash",
    "4.5 the hash when served",
    // 4.6: the thirteen facts; the record of an ending row; presented and the views; made, asked again
    "4.6 id, signer, family, row type",
    "4.6 sub",
    "4.6 the rows it names",
    "4.6 act",
    "4.6 dimension",
    "4.6 record",
    "4.6 the wire is in order",
    "4.6 score",
    "4.6 length of record",
    "4.6 count of evidence",
    "4.6 scope",
    "4.6 in the commons",
    "4.6 concluded by the store",
    "4.6 the record of an ending row",
    "4.6 presented",
    "4.6 the node's view",
    "4.6 the commons view: its entries",
    "4.6 the commons view: a named row with no entry",
    "4.6 made",
    "4.6 asked again",
    // 4.7
    "4.7 one",
    "4.7 ended",
    "4.7 no_answer",
    "4.7 the order",
    // 4.8
    "4.8 not ready",
    "4.8 ill-formed: a parameter twice",
    "4.8 ill-formed: a parameter not named",
    "4.8 ill-formed: a parameter missing",
    "4.8 ill-formed: signer",
    "4.8 ill-formed: dimension",
    "4.8 ill-formed: record or after",
    "4.8 ill-formed: limit",
    "4.8 ill-formed: ID or DIGEST",
    "4.8 not found",
    "4.8 status: iss",
    "4.8 status: rows",
    "4.8 status: spec",
    "4.8 records: the order",
    "4.8 records: after",
    "4.8 records: the limit",
    "4.8 records: next",
    "4.8 records: digest",
    "4.8 records: score",
    "4.8 record: asserted_at",
    "4.8 record: evidence",
    "4.8 record: prev",
    "4.8 record: cites",
    "4.8 a row served",
    "4.8 a store serving",
    "4.8 the hash again",
    // 4.9: the ten members of the report; the fifteen of a store; the read's file; three of `wanted.jsonl`
    "4.9 report: spec",
    "4.9 report: iss",
    "4.9 report: at",
    "4.9 report: refused",
    "4.9 report: stopped",
    "4.9 report: stores",
    "4.9 report: signers",
    "4.9 report: gone",
    "4.9 report: unread",
    "4.9 report: names_no_entry",
    "4.9 store: path",
    "4.9 store: place",
    "4.9 store: records",
    "4.9 store: lines",
    "4.9 store: waiting",
    "4.9 store: refused",
    "4.9 store: stopped_at",
    "4.9 store: signed",
    "4.9 store: followed",
    "4.9 store: unchanged",
    "4.9 store: ended",
    "4.9 store: split",
    "4.9 store: unsettled",
    "4.9 store: not_held",
    "4.9 store: cites_unsigned",
    "4.9 the read's file",
    "4.9 wanted: once and in order",
    "4.9 wanted: its store",
    "4.9 wanted: what the store says",
];

/// Parts the table asks no plant for, and that have some here.
const OTHER_PARTS: [&str; 12] = [
    "4.1 the adapter",
    "4.3 which word comes first",
    "4.4 pass: not_held before cites_unsigned",
    "4.4 pass: the flag is asked before a line to be signed",
    "4.5 what was served before",
    "4.8 a path",
    "4.8 what the routes answer from",
    "4.9 gone: a store that did not reach step 4",
    "4.9 wanted: a store refused in step 5",
    "4.9 written outside a round",
    "4.9 the counts of a store",
    "4.9 report: at, where no round reached step 3",
];

/// Every part that the table of brief 3's part 5 asks a plant for: 76.
const WORDS_PARTS: [&str; 76] = [
    // 4.2: the four counts and the last line of `gather`; the line of a missing file, with its places; the two
    // endings; the line and the counts of `pack`; an option given twice
    "words 4.2 gather: wanted",
    "words 4.2 gather: already there",
    "words 4.2 gather: copied",
    "words 4.2 gather: fetched",
    "words 4.2 gather: the last line",
    "words 4.2 gather: the line of a missing file",
    "words 4.2 gather: how it ends",
    "words 4.2 pack: how it ends",
    "words 4.2 pack: the line and the counts",
    "words 4.2 an option given twice",
    // 4.3: the order of stores, of records and of references; wanted once; held by its own store alone; the six
    // words in their order; the places, `also` among them, and one listed once
    "words 4.3 the order of stores",
    "words 4.3 the order of records",
    "words 4.3 the order of references",
    "words 4.3 wanted once",
    "words 4.3 held by its own store alone",
    "words 4.3 already",
    "words 4.3 copied",
    "words 4.3 unnamed",
    "words 4.3 no_source",
    "words 4.3 fetched",
    "words 4.3 not_found",
    "words 4.3 the places, also among them",
    "words 4.3 a place listed once",
    // 4.4: the three words; the commit's form; an object that is no commit; a path that is not asked; a folder, a
    // link and another repository's commit; the bytes unchanged; the caller's `GIT_DIR` taken out; the caller's
    // setting kept
    "words 4.4 the word commit",
    "words 4.4 the word path",
    "words 4.4 the word other",
    "words 4.4 the commit's form",
    "words 4.4 an object that is no commit",
    "words 4.4 a path that is not asked",
    "words 4.4 a folder",
    "words 4.4 a link",
    "words 4.4 another repository's commit",
    "words 4.4 the bytes unchanged",
    "words 4.4 the caller's GIT_DIR taken out",
    "words 4.4 the caller's setting kept",
    // 4.5: the hash when a file is asked; written over; the records and the entries `pack` takes
    "words 4.5 the hash when a file is asked",
    "words 4.5 written over",
    "words 4.5 the records pack takes",
    "words 4.5 the entries pack takes",
    // 4.6: the three refusals of this brief; a bad source before a bad store; nothing written before a refusal
    "words 4.6 bad_source",
    "words 4.6 not_a_folder",
    "words 4.6 no_git",
    "words 4.6 a bad source before a bad store",
    "words 4.6 nothing written before a refusal",
    // 4.7: the three sources, each asked of every store; the first entry alone for a record's file; the name the id
    // allows; a path from `/`; a `files.jsonl` that cannot be read; `spec`; the four tokens and the two stops;
    // alone, with no other record
    "words 4.7 the record's own file",
    "words 4.7 the listed file",
    "words 4.7 a blob folder",
    "words 4.7 the first entry alone",
    "words 4.7 the name the id allows",
    "words 4.7 a path from /",
    "words 4.7 a files.jsonl that cannot be read",
    "words 4.7 spec",
    "words 4.7 study_record_not_json",
    "words 4.7 study_record_schema",
    "words 4.7 study_record_fails",
    "words 4.7 study_blob_not_the_rows",
    "words 4.7 nothing more after not_json",
    "words 4.7 nothing more after schema",
    "words 4.7 alone, with no other record",
    // 4.8: the ten members; the order; no line for an end, and none for a head that ends a record; null where not
    // checked; written at a round's end, and outside a round with `records.jsonl`; an entry of another form
    "words 4.8 signer",
    "words 4.8 dimension",
    "words 4.8 record",
    "words 4.8 row",
    "words 4.8 score",
    "words 4.8 digests",
    "words 4.8 held",
    "words 4.8 words",
    "words 4.8 findings",
    "words 4.8 fails",
    "words 4.8 the order",
    "words 4.8 no line for an end",
    "words 4.8 no line for a head that ends a record",
    "words 4.8 null where not checked",
    "words 4.8 written at a round's end",
    "words 4.8 written outside a round",
    "words 4.8 an entry of another form",
];

/// Parts of brief 3 that its table asks no plant for, and that have some here.
const WORDS_OTHER_PARTS: [&str; 19] = [
    "words 4.2 what is not taken",
    "words 4.2 a source cut at its first =",
    "words 4.2 a source is an address or a path",
    "words 4.4 a repository git does not make",
    "words 4.4 git's own upkeep is not started",
    "words 4.2 pack reads names and bytes only",
    "words 4.2 gather opens a store as rows does",
    "words 4.3 what a store holds",
    "words 4.4 a path as it is written",
    "words 4.4 a plain file that runs",
    "words 4.4 each commit alone where a call fails",
    "words 4.4 the folder git works in",
    "words 4.6 git is not looked for where nothing is asked",
    "words 4.6 the order of the refusals",
    "words 4.6 a file that cannot be written",
    "words 4.7 every store and every folder",
    "words 4.7 a file's bytes hash to the digest",
    "words 4.8 a line for a supersedes",
    "words 4.8 nothing kept for the next writing",
];
/// The files of the module, in `rust/node/module/src`, and of the program, in `rust/node`.
const SOURCES: [&str; 9] =
    ["lib.rs", "json.rs", "row.rs", "bytes.rs", "pass.rs", "read.rs", "http.rs", "main.rs", "words.rs"];
const PROGRAM: [&str; 4] = ["words/src/main.rs", "words/src/want.rs", "words/src/git.rs", "words/src/blobs.rs"];
const USAGE: &str =
    "plants [--root DIR] [--work DIR] [--target DIR] [--only NAME,NAME] [--words] [--scripts-only] [--list]";
/// How long the gate may take: the tests that read the scripts and the cases, and those of the twelve stores.
const SCRIPTS_LIMIT: Duration = Duration::from_secs(600);
const STORES_LIMIT: Duration = Duration::from_secs(3600);
/// What the gate is not asked, for a fault in the module: first the scripts and the cases, then the twelve stores.
const MODULE_FIRST: &str = "N1,N2,N4,N11,W1,W7";
const MODULE_STORES: &str = "N1,N2,N3,N10,N11,W1,W2,W3,W4,W5,W6";
/// And for a fault in the program, which only the tests that run it can show: W3, W5 and W6, then W7.
const PROGRAM_FIRST: &str = "N1,N2,N3,N4,N5,N6,N7,N8,N9,N10,N11,W1,W4,W7";
const PROGRAM_STORES: &str = "N1,N2,N3,N4,N5,N6,N7,N8,N9,N10,N11,W1,W2,W3,W4,W5,W6";

/// Every plant, brief 2's first.
fn plants() -> impl Iterator<Item = &'static Plant> {
    list::PLANTS.iter().chain(words::PLANTS)
}

/// Whether a plant is a fault in the program.
fn in_program(plant: &Plant) -> bool {
    plant.file.contains('/')
}

/// Where a plant's file is, from `rust/node`.
fn path_of(file: &str) -> PathBuf {
    match file.contains('/') {
        true => PathBuf::from(file),
        false => Path::new("module/src").join(file),
    }
}

/// What a run of the gate gave: its code, or none where it did not end in time, and the tests that were red, each
/// with its words.
type Ran = (Option<i32>, Vec<(String, String)>);

/// What became of a plant.
enum Outcome {
    /// The tests that were red, each with its words.
    Caught(Vec<(String, String)>),
    Missed,
    DoesNotBuild(String),
    /// The gate ended with neither 0 nor 1, or did not end: no test was red, and none was green.
    GateFailed(String),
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

struct Bench {
    root: PathBuf,
    work: PathBuf,
    target: PathBuf,
    copy: PathBuf,
    /// Whether N4 and W7 were green on the copy as it is, once they have been asked.
    stores_green: Option<bool>,
    /// Whether the twelve stores are left unasked.
    scripts_only: bool,
    began: Instant,
}

fn run() -> Result<i32, String> {
    let mut root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.."));
    let (mut work, mut target, mut only, mut list_only, mut scripts_only) = (None, None, None, false, false);
    let mut words_only = false;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--list" {
            list_only = true;
            continue;
        }
        if flag == "--words" {
            words_only = true;
            continue;
        }
        if flag == "--scripts-only" {
            scripts_only = true;
            continue;
        }
        let value = args.next().ok_or(USAGE)?;
        match flag.as_str() {
            "--root" => root = PathBuf::from(value),
            "--work" => work = Some(PathBuf::from(value)),
            "--target" => target = Some(PathBuf::from(value)),
            "--only" => only = Some(value.split(',').map(str::to_owned).collect::<BTreeSet<String>>()),
            _ => return Err(USAGE.to_owned()),
        }
    }
    let root = fs::canonicalize(&root).map_err(|e| format!("{}: {e}", root.display()))?;

    // The lists themselves: every edit matches exactly once, every name is its own, and every part has a plant.
    let source = root.join("rust/node");
    let mut faults = Vec::new();
    let mut names = BTreeSet::new();
    for plant in plants() {
        if !SOURCES.contains(&plant.file) && !PROGRAM.contains(&plant.file) {
            faults.push(format!("{}: {} is no file of the module or of the program", plant.name, plant.file));
            continue;
        }
        let text = fs::read_to_string(source.join(path_of(plant.file))).map_err(|e| format!("{}: {e}", plant.file))?;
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
        // A plant of brief 2 is in a part of brief 2, and one of brief 3 in a part of brief 3.
        let of_brief_3 = plant.covers.starts_with("words ");
        let known = match of_brief_3 {
            false => PARTS.contains(&plant.covers) || OTHER_PARTS.contains(&plant.covers),
            true => WORDS_PARTS.contains(&plant.covers) || WORDS_OTHER_PARTS.contains(&plant.covers),
        };
        if !known {
            faults.push(format!("{}: {} is no part of the brief", plant.name, plant.covers));
        }
    }
    for plant in list::PLANTS.iter().filter(|plant| plant.covers.starts_with("words ")) {
        faults.push(format!("{}: a plant of brief 3 in the list of brief 2", plant.name));
    }
    for plant in words::PLANTS.iter().filter(|plant| !plant.covers.starts_with("words ")) {
        faults.push(format!("{}: a plant of brief 2 in the list of brief 3", plant.name));
    }
    for part in PARTS.iter().chain(&WORDS_PARTS) {
        if !plants().any(|plant| plant.covers == *part) {
            faults.push(format!("no plant for {part}"));
        }
    }
    if !faults.is_empty() {
        return Err(faults.join("\n"));
    }
    if let Some(names) = &only {
        if let Some(name) = names.iter().find(|name| !plants().any(|plant| plant.name == *name)) {
            return Err(format!("{name} is no plant"));
        }
    }
    let chosen: Vec<&Plant> = plants()
        .filter(|plant| only.as_ref().is_none_or(|names| names.contains(plant.name)))
        .filter(|plant| !words_only || plant.covers.starts_with("words "))
        .collect();
    if list_only {
        let other = list::PLANTS.iter().filter(|plant| OTHER_PARTS.contains(&plant.covers)).count();
        println!(
            "brief 2: {} plants: {} for the {} parts of the table, and {other} for other parts",
            list::PLANTS.len(),
            list::PLANTS.len() - other,
            PARTS.len()
        );
        let other = words::PLANTS.iter().filter(|plant| WORDS_OTHER_PARTS.contains(&plant.covers)).count();
        let program = words::PLANTS.iter().filter(|plant| in_program(plant)).count();
        println!(
            "brief 3: {} plants: {} for the {} parts of the table, and {other} for other parts; {program} in the program and {} in the module",
            words::PLANTS.len(),
            words::PLANTS.len() - other,
            WORDS_PARTS.len(),
            words::PLANTS.len() - program
        );
        return Ok(0);
    }

    let work = work.unwrap_or_else(|| root.join("rust/node/target/plants"));
    fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let work = fs::canonicalize(&work).map_err(|e| e.to_string())?;
    let target = target.unwrap_or_else(|| work.join("target"));
    fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
    let target = fs::canonicalize(&target).map_err(|e| e.to_string())?;
    let copy = work.join("copy");
    let mut bench = Bench { copy, root, work, target, stores_green: None, scripts_only, began: Instant::now() };
    bench.prepare()?;
    let before = bench.repository_files()?;

    // The copy as it is: the same build and the same tests have to be green, or a red test says nothing of a plant.
    eprintln!("the copy as it is");
    bench.plant(None)?;
    if let Some(why) = bench.build()? {
        return Err(format!("the copy does not build as it is: {why}"));
    }
    match bench.gate(&["--skip", MODULE_FIRST], SCRIPTS_LIMIT)? {
        (Some(0), red) if red.is_empty() => {}
        (code, red) => return Err(format!("the copy as it is: the gate ended with {code:?}, and {} red", red.len())),
    }

    let mut results: Vec<Outcome> = Vec::new();
    for (n, plant) in chosen.iter().enumerate() {
        let outcome = bench.try_plant(plant)?;
        if bench.repository_files()? != before {
            return Err(format!(
                "{}: a file of a pins folder or of a store of the repository was changed. Look at `git status`",
                plant.name
            ));
        }
        let word = match &outcome {
            Outcome::Caught(_) => "caught",
            Outcome::Missed => "MISSED",
            Outcome::DoesNotBuild(_) => "BROKEN",
            Outcome::GateFailed(_) => "FAILED",
        };
        eprintln!("{:>3} of {}  {:>5} s  {word}  {}", n + 1, chosen.len(), bench.began.elapsed().as_secs(), plant.name);
        results.push(outcome);
    }
    // The copy is left as the module is.
    bench.plant(None)?;

    let (mut caught, mut missed, mut broken, mut failed) = (0, 0, 0, 0);
    for (plant, outcome) in chosen.iter().zip(&results) {
        match outcome {
            Outcome::Caught(tests) => {
                caught += 1;
                let by: Vec<String> = tests.iter().map(|(test, words)| format!("{test} {words}")).collect();
                println!("caught  {:<52} {:<50} {}", plant.name, plant.covers, by.join("; "));
            }
            Outcome::Missed => {
                missed += 1;
                println!("MISSED  {:<52} {}", plant.name, plant.covers);
            }
            Outcome::DoesNotBuild(why) => {
                broken += 1;
                println!("BROKEN  {:<52} {}: does not build: {why}", plant.name, plant.covers);
            }
            Outcome::GateFailed(why) => {
                failed += 1;
                println!("FAILED  {:<52} {}: {why}", plant.name, plant.covers);
            }
        }
    }
    println!(
        "{} plants: {caught} caught, {missed} missed, {broken} that do not build, {failed} that end the gate another way",
        chosen.len()
    );
    Ok(i32::from(missed + broken + failed > 0))
}

impl Bench {
    /// The copy: the workspace of brief 2 but what is built and the two pins folders, the crate of brief 1 with the
    /// manifest of its workspace, and the schema that crate reads when it is built.
    fn prepare(&self) -> Result<(), String> {
        let io = |e: std::io::Error| e.to_string();
        if self.copy.exists() {
            fs::remove_dir_all(&self.copy).map_err(io)?;
        }
        fs::create_dir_all(self.copy.join("format")).map_err(io)?;
        fs::copy(self.root.join("format/study.schema.json"), self.copy.join("format/study.schema.json")).map_err(io)?;
        fs::create_dir_all(self.copy.join("rust")).map_err(io)?;
        fs::copy(self.root.join("rust/Cargo.toml"), self.copy.join("rust/Cargo.toml")).map_err(io)?;
        copy_tree(&self.root.join("rust/study"), &self.copy.join("rust/study"), &[]).map_err(io)?;
        copy_tree(&self.root.join("rust/node"), &self.copy.join("rust/node"), &["target", "pins", "pins-words"])
            .map_err(io)
    }

    /// The text of the module and of the program in the copy: as it is, or with one fault. A file is written only
    /// where it differs, so that what has not changed is not built again.
    fn plant(&self, plant: Option<&Plant>) -> Result<(), String> {
        let io = |e: std::io::Error| e.to_string();
        let (source, planted) = (self.root.join("rust/node"), self.copy.join("rust/node"));
        for file in SOURCES.iter().chain(&PROGRAM) {
            let at = path_of(file);
            let text = fs::read_to_string(source.join(&at)).map_err(io)?;
            let text = match plant {
                Some(plant) if plant.file == *file => text.replacen(plant.old, plant.new, 1),
                _ => text,
            };
            if fs::read_to_string(planted.join(&at)).ok().as_deref() != Some(text.as_str()) {
                fs::write(planted.join(&at), text).map_err(io)?;
            }
        }
        Ok(())
    }

    /// The gate and the program built in the copy. The first line of an error where it does not build.
    fn build(&self) -> Result<Option<String>, String> {
        let built = Command::new("cargo")
            .args(["build", "--release", "--locked", "--offline", "--quiet"])
            .args(["-p", "study-node-gate", "-p", "study-node-words"])
            .args(["--config", "profile.release.package.ciris-study-node.opt-level=0"])
            .args(["--config", "profile.release.package.study-node-gate.opt-level=0"])
            .args(["--config", "profile.release.package.study-node-words.opt-level=0"])
            .env("CARGO_TARGET_DIR", &self.target)
            .env("CARGO_INCREMENTAL", "1")
            .current_dir(self.copy.join("rust/node"))
            .output()
            .map_err(|e| format!("cargo did not start: {e}"))?;
        if built.status.success() {
            return Ok(None);
        }
        let said = String::from_utf8_lossy(&built.stderr);
        Ok(Some(said.lines().find(|line| line.starts_with("error")).unwrap_or("no line of an error").to_owned()))
    }

    /// The gate run on the copy's build, with the repository's pins and stores. Its code, or none where it did not
    /// end in time, and the tests that were red, each with its words. Its nodes' homes are kept in the work folder
    /// and removed after.
    fn gate(&self, args: &[&str], limit: Duration) -> Result<Ran, String> {
        let io = |e: std::io::Error| e.to_string();
        let tmp = self.work.join("tmp");
        if tmp.exists() {
            fs::remove_dir_all(&tmp).map_err(io)?;
        }
        fs::create_dir_all(&tmp).map_err(io)?;
        let said = self.work.join("gate.txt");
        let out = fs::File::create(&said).map_err(io)?;
        let mut child = Command::new(self.target.join("release/gate"))
            .arg("--root")
            .arg(&self.root)
            .args(args)
            .env("TMPDIR", &tmp)
            .current_dir(&self.work)
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("the gate did not start: {e}"))?;
        let began = Instant::now();
        let code = loop {
            match child.try_wait().map_err(io)? {
                Some(status) => break status.code(),
                None if began.elapsed() > limit => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                None => std::thread::sleep(Duration::from_millis(200)),
            }
        };
        let said = fs::read_to_string(&said).map_err(io)?;
        let mut red = Vec::new();
        for line in said.lines() {
            if let Some((test, words)) = line.split_once(": RED: ") {
                let test = test.split(' ').next().unwrap_or_default().to_owned();
                red.push((test, words.chars().take(110).collect()));
            }
        }
        let _ = fs::remove_dir_all(&tmp);
        Ok((code, red))
    }

    /// One fault planted in the copy, built, and read by the gate.
    fn try_plant(&mut self, plant: &Plant) -> Result<Outcome, String> {
        self.plant(Some(plant))?;
        if let Some(why) = self.build()? {
            return Ok(Outcome::DoesNotBuild(why));
        }
        let (first, stores) = match in_program(plant) {
            true => (PROGRAM_FIRST, PROGRAM_STORES),
            false => (MODULE_FIRST, MODULE_STORES),
        };
        match self.gate(&["--skip", first], SCRIPTS_LIMIT)? {
            (Some(1), red) if !red.is_empty() => return Ok(Outcome::Caught(red)),
            (Some(0), red) if red.is_empty() => {}
            (None, _) => return Ok(Outcome::GateFailed("the gate did not end".to_owned())),
            (code, red) => {
                return Ok(Outcome::GateFailed(format!("the gate ended with {code:?} and {} red", red.len())))
            }
        }
        if self.scripts_only {
            return Ok(Outcome::Missed);
        }
        // Green on the scripts and the cases: the twelve stores. N4 and W7 have to be green on the copy as it is,
        // asked once.
        if self.stores_green.is_none() {
            eprintln!("the copy as it is, on the twelve stores");
            self.plant(None)?;
            if let Some(why) = self.build()? {
                return Err(format!("the copy does not build as it is: {why}"));
            }
            let (code, red) = self.gate(&["--skip", MODULE_STORES], STORES_LIMIT)?;
            self.stores_green = Some(code == Some(0) && red.is_empty());
            self.plant(Some(plant))?;
            if let Some(why) = self.build()? {
                return Ok(Outcome::DoesNotBuild(why));
            }
        }
        if self.stores_green != Some(true) {
            return Err("N4 and W7 are not green on the copy as it is".to_owned());
        }
        match self.gate(&["--skip", stores], STORES_LIMIT)? {
            (Some(1), red) if !red.is_empty() => Ok(Outcome::Caught(red)),
            (Some(0), red) if red.is_empty() => Ok(Outcome::Missed),
            (None, _) => Ok(Outcome::GateFailed("the gate did not end on the stores".to_owned())),
            (code, red) => Ok(Outcome::GateFailed(format!("the gate ended with {code:?} and {} red", red.len()))),
        }
    }

    /// Every file of the two pins folders and of each store of the repository, with its length and its time.
    fn repository_files(&self) -> Result<BTreeMap<PathBuf, (u64, Option<SystemTime>)>, String> {
        let mut found = BTreeMap::new();
        list_tree(&self.root.join("rust/node/pins"), &mut found).map_err(|e| e.to_string())?;
        list_tree(&self.root.join("rust/node/pins-words"), &mut found).map_err(|e| e.to_string())?;
        let fields = self.root.join("fields");
        for field in fs::read_dir(&fields).map_err(|e| e.to_string())?.filter_map(Result::ok) {
            let Ok(sources) = fs::read_dir(field.path()) else {
                continue;
            };
            for source in sources.filter_map(Result::ok) {
                let store = source.path().join("store");
                if store.is_dir() {
                    list_tree(&store, &mut found).map_err(|e| e.to_string())?;
                }
            }
        }
        Ok(found)
    }
}

fn copy_tree(from: &Path, to: &Path, but: &[&str]) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if but.iter().any(|name| entry.file_name() == *name) {
            continue;
        }
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &to.join(entry.file_name()), &[])?;
        } else {
            fs::copy(entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn list_tree(folder: &Path, found: &mut BTreeMap<PathBuf, (u64, Option<SystemTime>)>) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        if meta.is_dir() {
            list_tree(&entry.path(), found)?;
        } else {
            found.insert(entry.path(), (meta.len(), meta.modified().ok()));
        }
    }
    Ok(())
}
