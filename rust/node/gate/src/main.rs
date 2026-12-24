//! The gate of brief 2 (`design/briefs/NODE.md`, part 5), and of brief 3 (`design/briefs/WORDS.md`, part 5).
//!
//! One program. It prints a line a test, and a last line with the count. It holds the module `ciris-study-node` to
//! the pins the referee wrote, and to the node under it: every script is run on engines in memory, with keys made
//! from fixed bytes, each node with an owner and an owner binding. Nothing it signs leaves the process.
//!
//! The tests of brief 2 are N1 to N11. Those of brief 3 are W1 to W7, in `words.rs`: they hold the program
//! `study-words` to its cases and the module's fourth file to its scripts. They are run after N10 and before N11,
//! the cost, which is the long one.
//!
//!     gate [--root DIR] [--referee PROGRAM] [--words PROGRAM] [--skip N1,N11] [--cost-runs N]
//!     gate [--root DIR] [--pins DIR] --show SCRIPT
//!     gate --measure BLOBS [--root DIR] [--cost-runs N]
//!
//! `--measure` is no test. It takes two of brief 3's first measurements, G3 and G6, by the protocol of N11, with a
//! node that is given the blob folder BLOBS beside the twelve stores, and it reads G2 at that node: what the first
//! round signs, and the next. It ends with 1 where a bar is missed.
//!
//! With `--show` it runs no test: it runs one script, by its name, and prints what each call gave, for a person who
//! is looking for why a test is red. The script is looked for in the pins of brief 2 and then in those of brief 3,
//! or in the folder `--pins` names, which needs only a `scripts.json` and its `stores`.
//!
//! `--root` is the repository, and without it the one this program was built in. `--referee` is the referee's
//! program and `--words` is `study-words`, and without them the ones beside this program. W2, W3 and W6 run `git`,
//! which has to be on the path. A test named after `--skip` is not run and is counted as
//! skipped: the planted faults are read without N1 and N2, which do not read the module, and without N11, the cost.
//! N2 runs `cargo test` on the referee, so `cargo` has to be on the path.
//!
//! It ends with 1 where a test is red, and else 0. Every line is the same from run to run but N11's, which gives
//! times. It reads JSON with `serde_json` and CBOR with a reader of its own, never with the module's.

mod cbor;
mod words;
mod world;

use cbor::Cbor;
use ciris_server::ciris_persist as persist;
use ciris_server::{Adapter, AdapterContext, ServerConfig};
use ciris_study_node::read::View;
use ciris_study_node::{Configured, Module, Study};
use persist::ask::audience::placement_of;
use persist::ask::rows::{load_row, Loaded};
use persist::ask::seats::row_concluded;
use persist::federation::edition2::names::RowId;
use persist::federation::edition2::second_signer_voice::VoiceOutcome;
use persist::present::k5::audience::{Audience, Placed, Placement};
use serde_json::Value as Json;
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};
use world::{files_held, hex, Key, Node, Seen, World, FILES, T0};

const TESTS: [(&str, &str); 18] = [
    ("N1", "the pins are the referee's"),
    ("N2", "the referee against what it does not compute"),
    ("N3", "the scripts"),
    ("N4", "the stores"),
    ("N5", "the gate's own count"),
    ("N6", "concluded"),
    ("N7", "a second node"),
    ("N8", "the commons"),
    ("N9", "refusals"),
    ("N10", "the adapter"),
    ("N11", "the cost"),
    ("W1", "the pins of the words are the referee's"),
    ("W2", "the sources"),
    ("W3", "the cases"),
    ("W4", "the scripts of the words"),
    ("W5", "the gate's own count of the words"),
    ("W6", "gathered, then signed"),
    ("W7", "the stores' words"),
];
const USAGE: &str = "gate [--root DIR] [--referee PROGRAM] [--words PROGRAM] [--skip N1,N11] [--cost-runs N] [--pins DIR] [--show SCRIPT]";
/// The members a payload has (4.2), in the order of their encoded names. `refs` may be left out.
const MEMBERS: [&str; 9] =
    ["refs", "spec", "score", "author", "record", "dimension", "asserted_at", "cohort_scope", "evidence_refs"];
/// Each code of 4.10 with each of its words. A record, an error's own text and a word of the crate's are named by
/// their kind.
const REFUSALS: [(&str, &str); 26] = [
    ("study_config", "unreadable"),
    ("study_config", "member"),
    ("study_config", "spec"),
    ("study_config", "every_seconds"),
    ("study_config", "blobs"),
    ("study_config", "stores"),
    ("study_config", "folder"),
    ("study_config", "twice"),
    ("study_key", ""),
    ("study_no_owner", ""),
    ("study_stands", "also"),
    ("study_stands", "ring"),
    ("study_stands", "wider"),
    ("study_stands", "refused"),
    ("study_store", "(the crate's word)"),
    ("study_store", "check"),
    ("study_store", "stale"),
    ("study_twice", "(a record)"),
    ("study_placement", "(a record)"),
    ("study_row_family", "(a record)"),
    ("study_row_score", "(a record)"),
    ("study_row_record", "(a record)"),
    ("study_row_evidence", "(a record)"),
    ("study_door", "(an error's text)"),
    ("study_door", "pending"),
    ("study_door", "other"),
];
/// The bars of part 6, in milliseconds: F3 and F4. Each has gained the bar of the step brief 3 adds, 4 s (its G6).
const BARS: [u128; 2] = [114_000, 24_000];
/// The bars of brief 3's part 6, in milliseconds: G3 and G6.
const WORDS_BARS: [u128; 2] = [145_000, 4_000];
const MEASURE: &str = "gate --measure BLOBS [--root DIR] [--cost-runs N]";
/// An id that no script signs, for N8.
const NEVER_SIGNED: &str = "abababababababababababababababababababababababababababababababab";

fn sha(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// What one test found wrong: how many things, and the first few in words.
#[derive(Default)]
struct Found {
    wrong: usize,
    first: Vec<String>,
    /// How many things were looked at.
    looked: usize,
}

impl Found {
    fn wrong(&mut self, what: String) {
        self.wrong += 1;
        if self.first.len() < 3 {
            self.first.push(what);
        }
    }

    fn hold(&mut self, ok: bool, what: impl FnOnce() -> String) {
        self.looked += 1;
        if !ok {
            self.wrong(what());
        }
    }
}

/// What the scripts' runs leave for the tests that read them.
#[derive(Default)]
struct Notes {
    scripts: Found,
    count: Found,
    concluded: Found,
    second: Found,
    commons: Found,
    refusals: Found,
    /// For a script of brief 3: each line of a `words.jsonl`, against the gate's own count (W5).
    words: Found,
    /// Each code and kind of words a report gave.
    refused: BTreeSet<(String, String)>,
    calls: usize,
    rows: usize,
    /// How many times N6 looked at a row that was not concluded.
    unconcluded: usize,
}

struct Gate {
    root: PathBuf,
    referee: PathBuf,
    /// The program `study-words`.
    words: PathBuf,
    skip: BTreeSet<String>,
    cost_runs: usize,
    show: Option<String>,
    /// The folder `--show` reads its script from, where one is given.
    shown_from: Option<PathBuf>,
    /// A new folder for this run's homes and files.
    tmp: PathBuf,
    lines: usize,
    red: usize,
    skipped: usize,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("no runtime: {e}");
            std::process::exit(2);
        }
    };
    // The cost is taken in a process of its own: `gate --cost first|again|words FILE HOME [BLOBS]`. It prints the
    // milliseconds, and what it counted on the other stream.
    if args.first().map(String::as_str) == Some("--cost") {
        let code = match runtime.block_on(cost_run(&args[1..])) {
            Ok((ms, counted)) => {
                println!("{ms}");
                eprintln!("{counted}");
                0
            }
            Err(why) => {
                eprintln!("{why}");
                2
            }
        };
        std::process::exit(code);
    }
    if args.first().map(String::as_str) == Some("--measure") {
        let code = match measure(&args[1..]) {
            Ok(code) => code,
            Err(why) => {
                eprintln!("{why}");
                2
            }
        };
        std::process::exit(code);
    }
    let code = match Gate::from_args(&args) {
        Ok(mut gate) => runtime.block_on(gate.all()),
        Err(why) => {
            eprintln!("{why}");
            2
        }
    };
    std::process::exit(code);
}

fn read_json(file: &Path) -> Result<Json, String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", file.display()))
}

impl Gate {
    fn from_args(args: &[String]) -> Result<Gate, String> {
        let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut referee = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("referee");
        let mut words = referee.with_file_name("study-words");
        let (mut skip, mut cost_runs, mut show, mut shown_from) = (BTreeSet::new(), 5, None, None);
        let mut it = args.iter();
        while let Some(arg) = it.next() {
            let mut value = || it.next().ok_or(USAGE.to_owned());
            match arg.as_str() {
                "--root" => root = PathBuf::from(value()?),
                "--referee" => referee = PathBuf::from(value()?),
                "--words" => words = PathBuf::from(value()?),
                "--skip" => skip.extend(value()?.split(',').map(str::to_owned)),
                "--cost-runs" => cost_runs = value()?.parse().map_err(|_| USAGE.to_owned())?,
                "--show" => show = Some(value()?.clone()),
                "--pins" => shown_from = Some(PathBuf::from(value()?)),
                _ => return Err(USAGE.to_owned()),
            }
        }
        if let Some(unknown) = skip.iter().find(|name| !TESTS.iter().any(|(test, _)| test == name)) {
            return Err(format!("no test {unknown}\n{USAGE}"));
        }
        // N5 to N9 read what the scripts' runs leave, so without N3 there is nothing for them to read.
        if skip.contains("N3") {
            skip.extend(["N5", "N6", "N7", "N8", "N9"].map(str::to_owned));
        }
        let root = std::fs::canonicalize(&root).map_err(|e| format!("{}: {e}", root.display()))?;
        let tmp = std::env::temp_dir().join(format!("study-node-gate-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        let tmp = std::fs::canonicalize(&tmp).map_err(|e| e.to_string())?;
        // The program is run in other folders, so its path is made whole. One that is not there is left as given.
        let words = std::fs::canonicalize(&words).unwrap_or(words);
        Ok(Gate { root, referee, words, skip, cost_runs, show, shown_from, tmp, lines: 0, red: 0, skipped: 0 })
    }

    fn pins(&self) -> PathBuf {
        self.root.join("rust/node/pins")
    }

    /// The pins of brief 3 (`design/briefs/WORDS.md`, 4.9).
    fn pins_words(&self) -> PathBuf {
        self.root.join("rust/node/pins-words")
    }

    fn skips(&self, test: &str) -> bool {
        self.skip.contains(test)
    }

    /// One line for a test: green with what was counted, or red with the first things wrong.
    fn line(&mut self, test: &str, result: Result<String, String>) {
        let about = TESTS.iter().find(|(name, _)| *name == test).map_or("", |(_, about)| about);
        self.lines += 1;
        if self.skips(test) {
            self.skipped += 1;
            return println!("{test} {about}: skipped");
        }
        match result {
            Ok(counted) => println!("{test} {about}: green: {counted}"),
            Err(why) => {
                self.red += 1;
                println!("{test} {about}: RED: {why}");
            }
        }
    }

    /// A test that looked at nothing is red: it held nothing.
    fn found(&mut self, test: &str, found: &Found, counted: String) {
        let result = match (found.wrong, found.looked) {
            (0, 0) => Err("nothing was looked at".to_owned()),
            (0, _) => Ok(counted),
            (n, looked) => Err(format!("{n} wrong of {looked}; the first: {}", found.first.join(" | "))),
        };
        self.line(test, result);
    }

    /// One script run, and what each call gave printed. No test.
    async fn show(&self, name: &str) -> Result<(), String> {
        let folders = match &self.shown_from {
            Some(folder) => vec![folder.clone()],
            None => vec![self.pins(), self.pins_words()],
        };
        let mut found = None;
        for pins in folders {
            let Ok(scripts) = read_json(&pins.join("scripts.json")) else { continue };
            let held = files_held(scripts["spec"].as_str());
            let script =
                scripts["scripts"].as_array().and_then(|l| l.iter().find(|s| s["name"].as_str() == Some(name)));
            if let Some(script) = script {
                found = Some((pins, script.clone(), held));
                break;
            }
        }
        let (pins, script, held) = found.ok_or(format!("no script {name}"))?;
        let script = &script;
        let homes = self.tmp.join("show");
        let mut world = World::begin(script, &pins.join("stores"), &homes).await?;
        for (c, call) in script["calls"].as_array().ok_or("a script has no calls")?.iter().enumerate() {
            let mut said = call.to_string();
            if said.len() > 300 {
                said = format!("{} ...", said.chars().take(300).collect::<String>());
            }
            println!("--- call {c}: {said}");
            let seen = world.call(call).await?;
            for (i, row) in seen.signed.iter().enumerate() {
                let record = read_payload(&row.payload).and_then(|read| read.record).unwrap_or_default();
                println!("    signed {i}: {} {record} taken {} seated {}", hex(&row.id.0), row.taken, row.seated);
            }
            for answer in &seen.door {
                println!("    the door of {answer}");
            }
            if seen.round_on.is_some() || call.get("start").is_some() || call.get("refresh").is_some() {
                for node in &world.nodes {
                    for (file, text) in FILES.into_iter().zip(node.files()).take(held) {
                        println!("    {} {file}: {}", node.name, text.as_deref().unwrap_or("not there").trim_end());
                    }
                }
            }
            if let Some(carried) = &seen.carried {
                println!("    carried: {}", carried.join(" "));
            }
            if let Some(read) = &seen.read {
                println!("    read: {}", read.trim_end().replace('\n', "\n          "));
            }
            if let Some((status, kind, body)) = &seen.got {
                let text = match kind.as_deref() {
                    Some("application/json") => String::from_utf8_lossy(body).into_owned(),
                    _ => format!("{} bytes, SHA-256 {}", body.len(), hex(&sha(body))),
                };
                println!("    {status} {}: {text}", kind.as_deref().unwrap_or("no type"));
            }
        }
        // The tests that read no pin, on a second run of the script.
        let mut notes = Notes::default();
        self.script(script, None, &pins.join("stores"), &self.tmp.join("show-again"), held, &mut notes).await?;
        for (test, found) in [
            ("N5", &notes.count),
            ("N6", &notes.concluded),
            ("N7", &notes.second),
            ("N8", &notes.commons),
            ("N9", &notes.refusals),
            ("W5", &notes.words),
        ] {
            println!("=== {test}: {} wrong of {}: {}", found.wrong, found.looked, found.first.join(" | "));
        }
        println!("=== N6 saw a row that was not concluded {} times", notes.unconcluded);
        for (code, words) in &notes.refused {
            println!("=== refused: {code} {words:?}");
        }
        Ok(())
    }

    async fn all(&mut self) -> i32 {
        if let Some(name) = self.show.clone() {
            let shown = self.show(&name).await;
            let _ = std::fs::remove_dir_all(&self.tmp);
            return match shown {
                Ok(()) => 0,
                Err(why) => {
                    println!("stopped: {why}");
                    2
                }
            };
        }
        let n1 = if self.skips("N1") { Ok(String::new()) } else { self.n1() };
        self.line("N1", n1);
        let n2 = if self.skips("N2") { Ok(String::new()) } else { self.n2() };
        self.line("N2", n2);

        // N3, and what it leaves for N5 to N9.
        let mut notes = Notes::default();
        let scripts = self.scripts(&mut notes).await;
        let counted = format!(
            "{} calls, {} rows signed by the module, {} things held",
            notes.calls, notes.rows, notes.scripts.looked
        );
        match scripts {
            Ok(n) => self.found("N3", &notes.scripts, format!("{n} scripts, {counted}")),
            Err(why) => self.line("N3", Err(why)),
        }
        // N4 reads the scripts' tests where those are green.
        let mut stores = Notes::default();
        let n4 = if self.skips("N4") {
            Ok(String::new())
        } else if self.red > 0 {
            Err("not run: a test above is red".to_owned())
        } else {
            self.n4(&mut stores).await
        };
        match n4 {
            Ok(counted) => self.found("N4", &stores.scripts, counted),
            Err(why) => self.line("N4", Err(why)),
        }
        for (name, own) in [("N5", true), ("N6", false)] {
            let (a, b) = if own { (&notes.count, &stores.count) } else { (&notes.concluded, &stores.concluded) };
            let mut both = Found {
                wrong: a.wrong + b.wrong,
                first: a.first.iter().chain(&b.first).take(3).cloned().collect(),
                looked: a.looked + b.looked,
            };
            let mut counted = format!("{} things held, {} of them of the stores", both.looked, b.looked);
            if !own {
                // A test that only ever saw concluded rows would pass a module that says every row is concluded.
                both.hold(notes.unconcluded > 0, || "no script leaves a row that is not concluded".to_owned());
                counted = format!("{counted}; {} times a row was not concluded", notes.unconcluded);
            }
            self.found(name, &both, counted);
        }
        self.found("N7", &notes.second, format!("{} things held", notes.second.looked));
        self.found("N8", &notes.commons, format!("{} things held", notes.commons.looked));
        for (code, words) in REFUSALS {
            let given = notes.refused.contains(&(code.to_owned(), words.to_owned()));
            notes.refusals.hold(given, || format!("no script gives {code} with {words:?}"));
        }
        let unknown: Vec<String> = notes
            .refused
            .iter()
            .filter(|(code, words)| !REFUSALS.contains(&(code.as_str(), words.as_str())))
            .map(|(code, words)| format!("{code} with {words:?}"))
            .collect();
        notes
            .refusals
            .hold(unknown.is_empty(), || format!("a report gives what 4.10 does not have: {}", unknown.join(", ")));
        self.found(
            "N9",
            &notes.refusals,
            format!("{} codes and words, {} things held", REFUSALS.len(), notes.refusals.looked),
        );
        let n10 = if self.skips("N10") { Ok(String::new()) } else { self.n10().await };
        self.line("N10", n10);
        // The tests of brief 3, before the cost.
        self.words_tests().await;
        let n11 = if self.skips("N11") { Ok(String::new()) } else { self.n11() };
        self.line("N11", n11);

        let _ = std::fs::remove_dir_all(&self.tmp);
        println!(
            "{} tests: {} green, {} red, {} skipped",
            self.lines,
            self.lines - self.red - self.skipped,
            self.red,
            self.skipped
        );
        i32::from(self.red > 0)
    }

    /// N1: the referee, run again, writes the committed pins byte for byte, and `pins.sha256` checks.
    fn n1(&self) -> Result<String, String> {
        let (pins, out) = (self.pins(), self.tmp.join("pins-again"));
        let ran = Command::new(&self.referee)
            .args(["pins", "--pins"])
            .arg(&pins)
            .arg("--to")
            .arg(&out)
            .output()
            .map_err(|e| format!("{}: {e}", self.referee.display()))?;
        if !ran.status.success() {
            return Err(format!(
                "the referee ended with {}: {}",
                ran.status,
                String::from_utf8_lossy(&ran.stderr).trim()
            ));
        }
        for name in ["cases.json", "pins.sha256"] {
            let (kept, again) = (std::fs::read(pins.join(name)), std::fs::read(out.join(name)));
            match (kept, again) {
                (Ok(kept), Ok(again)) if kept == again => {}
                (Ok(_), Ok(_)) => return Err(format!("{name} is not what the referee writes now")),
                _ => return Err(format!("{name} is not there")),
            }
        }
        // Every other file of the folder, in the bytewise order of its path, with its SHA-256.
        let mut files = vec![];
        list_files(&pins, &pins, &mut files)?;
        files.retain(|path| path != "pins.sha256");
        files.sort();
        let mut sums = String::new();
        for path in &files {
            let bytes = std::fs::read(pins.join(path)).map_err(|e| format!("{path}: {e}"))?;
            sums.push_str(&format!("{}  {path}\n", hex(&sha(&bytes))));
        }
        if std::fs::read(pins.join("pins.sha256")).ok().as_deref() != Some(sums.as_bytes()) {
            return Err("pins.sha256 is not the SHA-256 of every other file of the folder".to_owned());
        }
        Ok(format!("cases.json and pins.sha256 byte for byte; {} files summed", files.len()))
    }

    /// N2: the referee's own test file, which holds it to things it does not compute.
    fn n2(&self) -> Result<String, String> {
        let ran = Command::new("cargo")
            .args(["test", "--release", "--locked", "-p", "study-node-referee"])
            .current_dir(self.root.join("rust/node"))
            .output()
            .map_err(|e| format!("cargo: {e}"))?;
        let said = String::from_utf8_lossy(&ran.stdout);
        let mut passed = 0usize;
        for line in said.lines().filter(|line| line.starts_with("test result: ")) {
            let count =
                line.split(". ").nth(1).and_then(|rest| rest.split(' ').next()).and_then(|n| n.parse::<usize>().ok());
            passed += count.ok_or(format!("a result line could not be read: {line}"))?;
            if !line.starts_with("test result: ok.") {
                return Err(line.to_owned());
            }
        }
        if !ran.status.success() || passed == 0 {
            return Err(format!("cargo test ended with {} and {passed} tests passed", ran.status));
        }
        Ok(format!("{passed} tests of the referee's passed"))
    }

    /// N3: every script, call by call, against the pins. How many scripts were run.
    async fn scripts(&self, notes: &mut Notes) -> Result<usize, String> {
        if self.skips("N3") {
            return Ok(0);
        }
        let pins = self.pins();
        let scripts = read_json(&pins.join("scripts.json"))?;
        let cases = read_json(&pins.join("cases.json"))?;
        for (seed, iss) in scripts["keys"].as_object().ok_or("scripts.json has no keys")? {
            let key = Key::make(seed.parse().map_err(|_| format!("no seed: {seed}"))?, true, "sqlite::memory:").await?;
            notes
                .scripts
                .hold(key.iss() == iss.as_str(), || format!("the key of seed {seed} is not the one the scripts name"));
        }
        let scripts = scripts["scripts"].as_array().ok_or("scripts.json has no scripts")?;
        let cases = cases["scripts"].as_array().ok_or("cases.json has no scripts")?;
        notes.scripts.hold(scripts.len() == cases.len(), || "the pins are not of these scripts".to_owned());
        for (n, (script, pinned)) in scripts.iter().zip(cases).enumerate() {
            let homes = self.tmp.join(format!("script-{n}"));
            self.script(script, Some(pinned), &pins.join("stores"), &homes, 3, notes).await?;
            let _ = std::fs::remove_dir_all(&homes);
        }
        Ok(scripts.len())
    }

    /// One script run, and every call held to its pin. With no pins, as `--show` runs it, only the tests that read
    /// no pin are made. `held` is how many of a node's files a pin holds: three, or four for a script of brief 3.
    async fn script(
        &self,
        script: &Json,
        pinned: Option<&Json>,
        stores: &Path,
        homes: &Path,
        held: usize,
        notes: &mut Notes,
    ) -> Result<(), String> {
        let name = script["name"].as_str().ok_or("a script has no name")?;
        let calls = script["calls"].as_array().ok_or("a script has no calls")?;
        let none = vec![Json::Null; calls.len()];
        let pins = match pinned {
            Some(pinned) => {
                let pins = pinned["calls"].as_array().ok_or("the pins of a script have no calls")?;
                notes.scripts.hold(pinned["name"].as_str() == Some(name) && pins.len() == calls.len(), || {
                    format!("{name}: the pins are not of this script")
                });
                pins
            }
            None => &none,
        };
        let mut world = World::begin(script, stores, homes).await.map_err(|e| format!("{name}: {e}"))?;
        let mut bodies: Vec<Vec<u8>> = vec![];
        // For a script of brief 3: whether each node's module has made a round since it was started.
        let mut made = vec![false; world.nodes.len()];
        let mut checked_second = false;
        let mut checked_commons = false;
        for (c, (call, pin)) in calls.iter().zip(pins).enumerate() {
            let at = format!("{name}, call {c}");
            let before: Vec<Vec<RowId>> = world.nodes.iter().map(|node| node.study_rows.clone()).collect();
            let seen = world.call(call).await.map_err(|e| format!("{at}: {e}"))?;
            notes.calls += 1;
            if pinned.is_some() {
                hold_to_pin(&world, &seen, pin, &at, held, &mut notes.scripts).await;
            }
            if let Some(n) = seen.round_on {
                notes.rows += seen.signed.len();
                own_count(&world, n, &seen, &before[n], call.get("lines").is_some(), &at, &mut notes.count);
                refusals(&world, n, &seen, &at, notes).await;
            }
            if let Some((_, _, body)) = &seen.got {
                bodies.push(body.clone());
            }
            // N5, where a module was just started: the interval it takes, by the gate's own reading.
            if let Some(n) = call["start"].as_str().and_then(|node| world.node(node).ok()) {
                interval(&world.nodes[n], call["config_text"].as_str(), &at, &mut notes.count);
                made[n] = false;
            }
            // W5, for a script of brief 3, where the call left a node's files written: a round, or what is held
            // brought up to date once the module has made a round. Each line of its `words.jsonl`.
            if held == FILES.len() {
                let refreshed = call["refresh"].as_str().and_then(|node| world.node(node).ok()).filter(|n| made[*n]);
                if let Some(n) = seen.round_on {
                    made[n] = true;
                }
                if let Some(n) = seen.round_on.or(refreshed) {
                    words::own_words(&world, n, &at, &mut notes.words);
                }
            }
            // N6, wherever the script itself brings a node up to date, outside a round or in one: what its entries
            // say, and what its store says.
            let brought = call["refresh"].as_str().or(call["round"].as_str());
            if let Some(n) = brought.and_then(|node| world.node(node).ok()) {
                concluded_now(&world.nodes[n], &at, notes).await;
            }
            // N7, once the second and the third node have been brought up to date with what was carried to them.
            if name == "a second node" && !checked_second && call["refresh"].as_str() == Some("c") {
                checked_second = true;
                second_node(&world, &mut notes.second).await?;
            }
            // N8, once the node has been brought up to date with the rows signed by hand.
            if name == "the commons" && !checked_commons && call["refresh"].as_str() == Some("a") {
                checked_commons = true;
                commons_now(&world, &mut notes.commons).await?;
            }
        }
        if name == "the commons" {
            commons_bodies(&world, &bodies, &mut notes.commons).await?;
        }
        concluded(&mut world, &format!("{name}, at its end"), notes).await
    }

    /// N4: all twelve stores at `self` on one node, in a home made for it, against the referee's own run of them and
    /// against the lists the gate takes itself from the stores' files.
    async fn n4(&self, notes: &mut Notes) -> Result<String, String> {
        let fields = self.root.join("fields");
        let mut stores: Vec<String> = vec![];
        for field in sorted_dirs(&fields)? {
            for source in sorted_dirs(&fields.join(&field))? {
                if fields.join(&field).join(&source).join("store").is_dir() {
                    stores.push(format!("{field}/{source}/store"));
                }
            }
        }
        let config = serde_json::json!({
            "spec": "ciris/study-node/0",
            "stores": stores.iter().map(|path| serde_json::json!({"path": path, "place": "self"})).collect::<Vec<_>>(),
        });
        let iss = |seed: u8| async move {
            Key::make(seed, true, "sqlite::memory:").await.map(|k| k.iss().unwrap_or_default().to_owned())
        };
        // Written by hand: a call's first member says what it is, and `serde_json` writes members in the order of
        // their names.
        let text = format!(
            concat!(
                r#"{{"spec": "ciris/study-node-pins/0", "keys": {{"81": {}, "86": {}}}, "scripts": [{{"name": "the stores", "#,
                r#""about": "All twelve stores of the repository at self on one node: a first round, and a second that signs nothing.", "#,
                r#""nodes": [{{"name": "a", "key": 81, "owner": 86, "home": "fields"}}], "#,
                r#""calls": [{{"start": "a", "config_text": {}}}, {{"round": "a", "at": {}}}, {{"round": "a", "at": {}}}]}}]}}"#,
                "\n"
            ),
            Json::from(iss(81).await?),
            Json::from(iss(86).await?),
            Json::from(config.to_string()),
            T0,
            T0 + 1000
        );
        let scripts: Json = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let (asked, answered) = (self.tmp.join("stores-scripts.json"), self.tmp.join("stores-cases.json"));
        std::fs::write(&asked, &text).map_err(|e| e.to_string())?;
        let ran = Command::new(&self.referee)
            .arg("run")
            .arg(&asked)
            .arg("--stores")
            .arg(&self.root)
            .arg("--to")
            .arg(&answered)
            .output()
            .map_err(|e| format!("{}: {e}", self.referee.display()))?;
        if !ran.status.success() {
            return Err(format!(
                "the referee ended with {}: {}",
                ran.status,
                String::from_utf8_lossy(&ran.stderr).trim()
            ));
        }
        let cases = read_json(&answered)?;
        let homes = self.tmp.join("stores-homes");
        self.script(&scripts["scripts"][0], Some(&cases["scripts"][0]), &self.root, &homes, 3, notes).await?;

        // The lists the gate takes itself, held to the two reports.
        let home = std::fs::canonicalize(homes.join("0-a")).map_err(|e| e.to_string())?;
        let own = own_lists(&home, &stores)?;
        let pins = cases["scripts"][0]["calls"].as_array().ok_or("the referee gave no calls")?;
        let report = |c: usize| -> Result<Json, String> {
            let text = pins[c]["files"]["a"]["report.json"].as_str().ok_or("the referee gave no report")?;
            serde_json::from_str(text).map_err(|e| e.to_string())
        };
        let (first, second) = (report(1)?, report(2)?);
        let texts = |list: &Json| -> Vec<String> {
            list.as_array()
                .map(|l| l.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect())
                .unwrap_or_default()
        };
        let (mut signed, mut lacking) = (0, 0);
        for (n, path) in stores.iter().enumerate() {
            let (one, two, mine) = (&first["stores"][n], &second["stores"][n], &own[n]);
            notes.scripts.hold(one["path"].as_str() == Some(path) && one["refused"].is_null(), || {
                format!("{path}: refused, or not in its place")
            });
            for (member, list) in [("signed", &mine.0), ("not_held", &mine.1), ("cites_unsigned", &mine.2)] {
                notes.scripts.hold(&texts(&one[member]) == list, || {
                    format!(
                        "{path}: `{member}` has {} records where the gate counts {}",
                        texts(&one[member]).len(),
                        list.len()
                    )
                });
            }
            notes.scripts.hold(texts(&one["followed"]).is_empty(), || format!("{path}: a first round followed a row"));
            let nothing = texts(&two["signed"]).is_empty() && texts(&two["followed"]).is_empty();
            notes.scripts.hold(nothing, || format!("{path}: the second round signed a row"));
            notes.scripts.hold(two["unchanged"].as_u64() == Some(mine.0.len() as u64), || {
                format!(
                    "{path}: {} lines unchanged in the second round where the first signed {}",
                    two["unchanged"],
                    mine.0.len()
                )
            });
            signed += mine.0.len();
            lacking += mine.1.len() + mine.2.len();
        }
        let _ = std::fs::remove_dir_all(&homes);
        Ok(format!("{} stores, {signed} rows signed, {lacking} lines that lack a file or a cited row", stores.len()))
    }

    /// N10: the adapter, with a context made by hand: its routes with no socket, and its lifecycle, which makes one
    /// round and stops when told.
    async fn n10(&self) -> Result<String, String> {
        let home = self.tmp.join("adapter-home");
        world::copy_folder(&self.pins().join("stores/extremes"), &home)?;
        let home = std::fs::canonicalize(&home).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(home.join("study")).map_err(|e| e.to_string())?;
        let config = r#"{"spec": "ciris/study-node/0", "stores": [{"path": "s", "place": "federation"}]}"#;
        std::fs::write(home.join("study/stores.json"), config).map_err(|e| e.to_string())?;
        // A node as a script's node is, but at the instant of the node's own clock, which the adapter signs by: a key
        // record that holds now, and its owner's word now.
        let now = ciris_study_node::now_ms();
        let (node, owner) =
            (Key::make(89, true, "sqlite::memory:").await?, Key::make(90, true, "sqlite::memory:").await?);
        node.owned(&owner, now).await?;
        let said = |e: &dyn std::fmt::Display| e.to_string();
        let node_iss = node.iss().ok_or("the node has no identity")?;

        let cfg = ServerConfig::from_home(home.clone(), "study-gate".to_owned()).map_err(|e| said(&e))?;
        let ctx = AdapterContext { engine: node.engine.clone(), key_id: "study-gate".to_owned(), cfg };
        let adapter = Arc::new(Study::new());
        adapter.start(&ctx).await.map_err(|e| said(&e))?;
        let routers = adapter.routers(&ctx);
        let [router] = routers.as_slice() else {
            return Err(format!("the adapter gives {} routers", routers.len()));
        };
        let get = |path: String| {
            let router = router.clone();
            async move {
                use http_body_util::BodyExt;
                use tower::ServiceExt;
                let request = axum::http::Request::builder()
                    .uri(path)
                    .body(axum::body::Body::empty())
                    .map_err(|e| e.to_string())?;
                let response = router.oneshot(request).await.map_err(|e| e.to_string())?;
                let status = response.status().as_u16();
                let body = response.into_body().collect().await.map_err(|e| e.to_string())?.to_bytes().to_vec();
                Ok::<(u16, Vec<u8>), String>((status, body))
            }
        };
        let mut found = Found::default();
        let (status, body) = get("/study/v1/status".to_owned()).await?;
        found.hold(status == 503 && body == br#"{"refused":"not_ready"}"#, || {
            format!("before its lifecycle, status answers {status}")
        });

        let (tell, told) = tokio::sync::watch::channel(false);
        let lifecycle = {
            let (adapter, ctx) = (adapter.clone(), ctx.clone());
            tokio::spawn(async move { adapter.run_lifecycle(&ctx, told).await })
        };
        // One round, and no second: the configuration gives no interval.
        let report = home.join("study/report.json");
        let waited = Instant::now();
        while !report.exists() && waited.elapsed() < Duration::from_secs(120) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        let said_report = read_json(&report)?;
        let signed = said_report["stores"][0]["signed"].as_array().map_or(0, Vec::len);
        let lines = said_report["stores"][0]["lines"].as_u64().unwrap_or(0) as usize;
        found.hold(said_report["refused"].is_null() && signed == lines && lines > 0, || {
            format!("the lifecycle's round signed {signed} of {lines} lines; refused: {}", said_report["refused"])
        });
        found.hold(said_report["at"].as_u64().is_some_and(|at| at >= now), || {
            "the round's instant is not the node's clock".to_owned()
        });
        found.hold(adapter.status().running, || "the adapter does not say it is running".to_owned());

        // Each route, through the router.
        let (status, body) = get("/study/v1/status".to_owned()).await?;
        let said_status: Json = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
        found.hold(
            status == 200
                && said_status["iss"].as_str() == Some(node_iss)
                && said_status["rows"].as_u64() == Some(signed as u64),
            || format!("status answers {status} {}", String::from_utf8_lossy(&body)),
        );
        let listed = format!("/study/v1/records?signer={node_iss}&dimension=study:statement:v1&limit=1000");
        let (status, body) = get(listed).await?;
        let records: Json = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
        let records = records["records"].as_array().cloned().unwrap_or_default();
        found.hold(status == 200 && !records.is_empty(), || {
            format!("records answers {status} with {} records", records.len())
        });
        let mut served = 0;
        for record in &records {
            let (Some(name), Some(row), Some(digest)) =
                (record["record"].as_str(), record["rows"][0].as_str(), record["digest"].as_str())
            else {
                found.wrong(format!("a record has no name, row or digest: {record}"));
                continue;
            };
            let (status, body) =
                get(format!("/study/v1/record?signer={node_iss}&dimension=study:statement:v1&record={name}")).await?;
            let one: Json = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
            found.hold(status == 200 && one["record"]["rows"][0].as_str() == Some(row), || {
                format!("record {name} answers {status}")
            });
            let (status, body) = get(format!("/study/v1/row/{row}")).await?;
            let is_row = RowId::of_statement(&body).is_some_and(|id| hex(&id.0) == row);
            found.hold(status == 200 && is_row, || format!("row {row} answers {status}"));
            let (status, body) = get(format!("/study/v1/blob/{}", digest.trim_start_matches("sha-256:"))).await?;
            found.hold(status == 200 && format!("sha-256:{}", hex(&sha(&body))) == digest, || {
                format!("blob {digest} answers {status}")
            });
            served += 1;
        }
        // Told to stop, it stops.
        tell.send(true).map_err(|e| e.to_string())?;
        let ended = tokio::time::timeout(Duration::from_secs(30), lifecycle).await;
        found.hold(matches!(ended, Ok(Ok(Ok(())))), || "the lifecycle did not stop when told".to_owned());
        found.hold(!adapter.status().running, || "the adapter says it is running after it stopped".to_owned());
        found.hold(read_json(&report).ok().as_ref() == Some(&said_report), || "a second round was made".to_owned());
        match found.wrong {
            0 => Ok(format!(
                "{signed} rows signed by the lifecycle's one round, {served} records served through the router"
            )),
            n => Err(format!("{n} wrong of {}; the first: {}", found.looked, found.first.join(" | "))),
        }
    }

    /// N11: F3 and F4 of part 6. Each is the median of `cost_runs` processes, each alone, each with a new file.
    fn n11(&self) -> Result<String, String> {
        let home = self.tmp.join("cost-home");
        world::copy_folder(&self.root.join("fields"), &home)?;
        let me = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut times: [Vec<u128>; 2] = [vec![], vec![]];
        for run in 0..self.cost_runs {
            let file = self.tmp.join(format!("cost-{run}.db"));
            for (which, word) in ["first", "again"].into_iter().enumerate() {
                let ran = Command::new(&me)
                    .args(["--cost", word])
                    .arg(&file)
                    .arg(&home)
                    .output()
                    .map_err(|e| e.to_string())?;
                if !ran.status.success() {
                    return Err(format!(
                        "a {word} run ended with {}: {}",
                        ran.status,
                        String::from_utf8_lossy(&ran.stderr).trim()
                    ));
                }
                let said = String::from_utf8_lossy(&ran.stdout);
                times[which].push(said.trim().parse().map_err(|_| format!("a {word} run printed no time: {said}"))?);
            }
            let _ = std::fs::remove_file(&file);
        }
        let median = |times: &mut Vec<u128>| {
            times.sort_unstable();
            times[times.len() / 2]
        };
        let (f3, f4) = (median(&mut times[0]), median(&mut times[1]));
        let said = format!(
            "F3 {:.1} s (the bar is {} s), F4 {:.1} s (the bar is {} s): the medians of {} processes",
            f3 as f64 / 1000.0,
            BARS[0] / 1000,
            f4 as f64 / 1000.0,
            BARS[1] / 1000,
            self.cost_runs
        );
        if f3 > BARS[0] || f4 > BARS[1] {
            return Err(said);
        }
        Ok(said)
    }
}

/// G3 and G6 of `design/briefs/WORDS.md`, part 6, by the protocol of F3 and F4: each is the median of some
/// processes, each alone. A process of G3 makes a new file and times the first round of a node that has the twelve
/// stores at `self` and the blob folder. A process of G6 starts on the file that one left and times one writing of
/// `words.jsonl`. A third process makes the next round on that file, which has no bar here: it is G2's second
/// half, at a node made as the gate makes one. It prints three lines, each with every reading, and gives 1 where a
/// bar is missed. A process ends with an error, and so does this, where its round did not sign what it should.
fn measure(args: &[String]) -> Result<i32, String> {
    let mut it = args.iter();
    let blobs = it.next().ok_or(MEASURE)?;
    let (mut root, mut runs) = (PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.."), 5_usize);
    while let Some(arg) = it.next() {
        let value = it.next().ok_or(MEASURE)?;
        match arg.as_str() {
            "--root" => root = PathBuf::from(value),
            "--cost-runs" => runs = value.parse().ok().filter(|runs| *runs > 0).ok_or(MEASURE)?,
            _ => return Err(MEASURE.to_owned()),
        }
    }
    let blobs = std::fs::canonicalize(blobs).map_err(|e| format!("{blobs}: {e}"))?;
    let tmp = std::env::temp_dir().join(format!("study-node-gate-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let home = tmp.join("cost-home");
    world::copy_folder(&root.join("fields"), &home)?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut times: [Vec<u128>; 3] = [vec![], vec![], vec![]];
    let mut counted = [String::new(), String::new(), String::new()];
    for run in 0..runs {
        let file = tmp.join(format!("measure-{run}.db"));
        for (which, word) in ["first", "words", "again"].into_iter().enumerate() {
            let ran = Command::new(&me)
                .args(["--cost", word])
                .arg(&file)
                .arg(&home)
                .arg(&blobs)
                .output()
                .map_err(|e| e.to_string())?;
            let words = String::from_utf8_lossy(&ran.stderr).trim().to_owned();
            if !ran.status.success() {
                return Err(format!("a {word} run ended with {}: {words}", ran.status));
            }
            let said = String::from_utf8_lossy(&ran.stdout);
            times[which].push(said.trim().parse().map_err(|_| format!("a {word} run printed no time: {said}"))?);
            if run > 0 && counted[which] != words {
                return Err(format!("two {word} runs counted differently: {} and {words}", counted[which]));
            }
            counted[which] = words;
        }
        let _ = std::fs::remove_file(&file);
    }
    let _ = std::fs::remove_dir_all(&tmp);
    let mut missed = false;
    let names = ["G3 the first round, with every file held", "G6 one writing of words.jsonl", "the next round"];
    for which in 0..3 {
        let readings: Vec<String> = times[which].iter().map(|ms| format!("{:.1}", *ms as f64 / 1000.0)).collect();
        times[which].sort_unstable();
        let median = times[which][times[which].len() / 2];
        let bar = match WORDS_BARS.get(which) {
            Some(bar) => {
                missed |= median > *bar;
                format!("the bar is {} s", bar / 1000)
            }
            None => "it has no bar here".to_owned(),
        };
        println!(
            "{}: {:.1} s ({bar}), the median of {runs} processes that read {} s; each counted {}",
            names[which],
            median as f64 / 1000.0,
            readings.join(", "),
            counted[which]
        );
    }
    Ok(i32::from(missed))
}

/// One process of the cost: a node made as the gate makes its nodes, but with its store in one file, and one round
/// over the twelve stores at `self`. `first` makes the file, and `again` starts on the file a `first` left. The
/// milliseconds the round took, from its first read of what is held to the report, and what it counted.
///
/// With a blob folder the node is given it, and no line of a round may lack a file. `words` starts on the file a
/// `first` left, brings what is held up to date, and gives the milliseconds one writing of `words.jsonl` takes:
/// the module's own function, handed the read that `records.jsonl` is written from, as a round hands it, and the
/// file written as the module writes one, under another name and then moved into place.
async fn cost_run(args: &[String]) -> Result<(u128, String), String> {
    let (which, file, home, blobs) = match args {
        [which, file, home] => (which, file, home, None),
        [which, file, home, blobs] => (which, file, home, Some(blobs)),
        _ => return Err("gate --cost first|again|words FILE HOME [BLOBS]".to_owned()),
    };
    let first = which == "first";
    let home = std::fs::canonicalize(home).map_err(|e| e.to_string())?;
    let mut stores = vec![];
    for field in sorted_dirs(&home)? {
        for source in sorted_dirs(&home.join(&field))? {
            if home.join(&field).join(&source).join("store").is_dir() {
                stores.push(serde_json::json!({"path": format!("{field}/{source}/store"), "place": "self"}));
            }
        }
    }
    std::fs::create_dir_all(home.join("study")).map_err(|e| e.to_string())?;
    let mut config = serde_json::json!({"spec": "ciris/study-node/0", "stores": stores});
    if let Some(blobs) = blobs {
        let blobs = std::fs::canonicalize(blobs).map_err(|e| format!("{blobs}: {e}"))?;
        config["blobs"] = serde_json::json!([blobs]);
    }
    std::fs::write(home.join("study/stores.json"), config.to_string()).map_err(|e| e.to_string())?;
    let script = serde_json::json!({"nodes": [{"name": "a", "key": 81, "owner": 86, "home": null}]});
    let mut world = World::in_file(&script, &home, &format!("sqlite:///{file}"), first).await?;
    let node = &mut world.nodes[0];
    let mut module = Module::start(&home, node.face.clone());
    if which == "words" {
        module.refresh(node.engine()).await?;
        let Configured::Is(config) = &module.configured else {
            return Err("the configuration was not taken".to_owned());
        };
        let seen = ciris_study_node::read::see(&module.held, View::Node);
        let answers = ciris_study_node::read::read(&seen);
        let folder = home.join("study");
        let began = Instant::now();
        let text = ciris_study_node::words::written(Some(config), &seen, &answers);
        let other = folder.join("words.jsonl.new");
        std::fs::write(&other, &text)
            .and_then(|()| std::fs::rename(&other, folder.join("words.jsonl")))
            .map_err(|e| format!("words.jsonl: {e}"))?;
        let took = began.elapsed().as_millis();
        let mut lines = 0_usize;
        for line in text.lines() {
            let line: Json = serde_json::from_str(line).map_err(|e| e.to_string())?;
            if line["held"] != line["digests"] || line["words"] != true || !line["findings"].is_array() {
                return Err(format!("a line has not every digest held, or is not checked: {line}"));
            }
            lines += 1;
        }
        if lines == 0 || lines != answers.len() {
            return Err(format!("{lines} lines for {} answers", answers.len()));
        }
        return Ok((took, format!("{lines} lines, each with every digest held and its record checked")));
    }
    let stop = std::sync::atomic::AtomicBool::new(false);
    let clock = move || if first { T0 } else { T0 + 1000 };
    let began = Instant::now();
    module.round(node.engine(), node.engine(), &stop, &clock, None).await;
    let took = began.elapsed().as_millis();
    let report = read_json(&home.join("study/report.json"))?;
    let count = |member: &str| -> usize {
        report["stores"]
            .as_array()
            .map_or(0, |stores| stores.iter().map(|s| s[member].as_array().map_or(0, Vec::len)).sum())
    };
    let unchanged: u64 =
        report["stores"].as_array().map_or(0, |stores| stores.iter().filter_map(|s| s["unchanged"].as_u64()).sum());
    let right = match first {
        true => report["refused"].is_null() && count("signed") > 0 && unchanged == 0,
        false => report["refused"].is_null() && count("signed") == 0 && unchanged > 0,
    };
    // With the blob folder no line lacks a file, and none cites a line with no row.
    let all = blobs.is_none() || count("not_held") + count("cites_unsigned") == 0;
    if !right || !all {
        return Err(format!(
            "the {which} round signed {} and left {unchanged} unchanged, with {} not held and {} that cite a line with no row; refused: {}",
            count("signed"),
            count("not_held"),
            count("cites_unsigned"),
            report["refused"]
        ));
    }
    let counted = format!(
        "{} rows signed, {} of them after a row they cite, {unchanged} lines with a row already, and {} lines not held",
        count("signed") + count("followed"),
        count("followed"),
        count("not_held")
    );
    Ok((took, counted))
}

fn sorted_dirs(folder: &Path) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    Ok(names)
}

fn list_files(top: &Path, folder: &Path, out: &mut Vec<String>) -> Result<(), String> {
    for entry in std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            list_files(top, &path, out)?;
        } else if let Ok(rest) = path.strip_prefix(top) {
            out.push(rest.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

/// N3: what a call did, held to its pin.
async fn hold_to_pin(world: &World, seen: &Seen, pin: &Json, at: &str, held: usize, found: &mut Found) {
    // The rows signed: their payload bytes and ids, in order, and whether the door took each.
    let pinned = pin["signed"].as_array().cloned().unwrap_or_default();
    found.hold(pinned.len() == seen.signed.len(), || {
        format!("{at}: {} rows signed where the pins have {}", seen.signed.len(), pinned.len())
    });
    for (i, (row, pin)) in seen.signed.iter().zip(&pinned).enumerate() {
        found.hold(pin["id"].as_str() == Some(hex(&row.id.0).as_str()), || {
            format!("{at}: row {i} has another id than the pinned one")
        });
        found.hold(pin["payload"].as_str() == Some(hex(&row.payload).as_str()), || {
            format!("{at}: row {i} has another payload than the pinned one: {}", hex(&row.payload))
        });
        found.hold(pin["taken"].as_bool() == Some(row.taken), || format!("{at}: row {i} was taken: {}", row.taken));
        if seen.round_on.is_some() && row.taken {
            found.hold(row.seated, || format!("{at}: the node's door did not answer row {i} with a row"));
        }
    }
    // The files of each node: three, or four for a script of brief 3, whose pin has a member for each of the four.
    // What is held of a script of brief 2 is what was held before brief 3, and is counted as it was.
    for node in &world.nodes {
        let files = node.files();
        if held == FILES.len() {
            let pinned_files = pin["files"][&node.name].as_object().map_or(0, serde_json::Map::len);
            found.hold(pinned_files == held, || {
                format!("{at}: the pin of node {} has {pinned_files} files where {held} are held", node.name)
            });
        }
        for (name, text) in FILES.into_iter().zip(files).take(held) {
            let pinned = &pin["files"][&node.name][name];
            found.hold(pinned.as_str() == text.as_deref() && (pinned.is_string() || pinned.is_null()), || {
                format!(
                    "{at}: {name} of node {} is not the pinned one: {}",
                    node.name,
                    text.as_deref().unwrap_or("not there").trim_end()
                )
            });
        }
    }
    if let Some(carried) = &seen.carried {
        let pinned: Option<Vec<&str>> = pin["carried"].as_array().map(|l| l.iter().filter_map(Json::as_str).collect());
        found.hold(pinned.as_deref() == Some(&carried.iter().map(String::as_str).collect::<Vec<_>>()), || {
            format!("{at}: {} rows were carried, and the pins have others", carried.len())
        });
    }
    if let Some(read) = &seen.read {
        found.hold(pin["read"].as_str() == Some(read), || {
            format!("{at}: the read is not the pinned one: {}", read.trim_end())
        });
    }
    if let Some((status, kind, body)) = &seen.got {
        found.hold(pin["status"].as_u64() == Some(u64::from(*status)), || format!("{at}: the status is {status}"));
        found.hold(pin["type"].as_str() == kind.as_deref(), || format!("{at}: the content type is {kind:?}"));
        match kind.as_deref() {
            Some("application/json") => found.hold(pin["body"].as_str().map(str::as_bytes) == Some(body), || {
                format!("{at}: the body is not the pinned one: {}", String::from_utf8_lossy(body))
            }),
            Some("application/cose") => {
                let id = RowId::of_statement(body);
                found.hold(pin["row"].as_str() == id.map(|id| hex(&id.0)).as_deref(), || {
                    format!("{at}: the statement is another row's")
                });
                // The body is the statement the node holds.
                let node = seen.got_on.map(|n| &world.nodes[n]);
                let held = match (id, node) {
                    (Some(id), Some(node)) => {
                        node.dir().edition2_voices(&id).await.is_ok_and(|held| held.contains(body))
                    }
                    _ => false,
                };
                found.hold(held, || format!("{at}: the body is not a statement the node holds"));
            }
            Some("application/octet-stream") => {
                found.hold(pin["body_hex"].as_str() == Some(hex(body).as_str()), || {
                    format!("{at}: the bytes are not the pinned ones")
                });
            }
            _ => {}
        }
    }
}

/// The record a payload names, its scope and the rows it names, by the gate's own reading.
struct Read {
    record: Option<String>,
    author: Option<String>,
    scope: Option<String>,
    digests: Vec<[u8; 32]>,
    names: Vec<RowId>,
    /// Whether the payload has the members of 4.2 and no other, each of its kind and in order.
    in_form: bool,
}

fn row_of_ref(value: &Cbor) -> Option<RowId> {
    match value.array()? {
        [Cbor::Uint(2), digest] => match digest.array()? {
            [Cbor::Nint(15), Cbor::Bytes(bytes)] => bytes.as_slice().try_into().ok().map(RowId),
            _ => None,
        },
        _ => None,
    }
}

fn read_payload(payload: &[u8]) -> Option<Read> {
    let map = cbor::read(payload)?;
    let names = map.names()?;
    let mut in_form = map.in_order() && names.iter().all(|name| MEMBERS.contains(name));
    in_form &= MEMBERS[1..].iter().all(|member| names.contains(member));
    let text = |name: &str| map.get(name).and_then(Cbor::text).map(str::to_owned);
    in_form &= ["spec", "author", "record", "dimension", "cohort_scope"].iter().all(|name| text(name).is_some());
    in_form &= matches!(map.get("score"), Some(Cbor::Uint(1_000_000) | Cbor::Nint(999_999)));
    in_form &= matches!(map.get("asserted_at"), Some(Cbor::Uint(_)));
    let mut digests = vec![];
    for digest in map.get("evidence_refs").and_then(Cbor::array).unwrap_or_default() {
        match digest.array() {
            Some([Cbor::Nint(15), Cbor::Bytes(bytes)]) if bytes.len() == 32 => {
                digests.push(bytes.as_slice().try_into().ok()?)
            }
            _ => in_form = false,
        }
    }
    in_form &= map.get("evidence_refs").and_then(Cbor::array).is_some();
    let mut named = vec![];
    if let Some(refs) = map.get("refs") {
        let roles = refs.names().unwrap_or_default();
        in_form &=
            refs.in_order() && !roles.is_empty() && roles.iter().all(|role| ["also", "prev", "target"].contains(role));
        if let Some(also) = refs.get("also") {
            in_form &= also.names() == Some(vec!["cites"]);
            let cited = also.get("cites").and_then(Cbor::array).unwrap_or_default();
            in_form &= !cited.is_empty();
            for cite in cited {
                match row_of_ref(cite) {
                    Some(row) => named.push(row),
                    None => in_form = false,
                }
            }
        }
        for role in ["prev", "target"] {
            if let Some(one) = refs.get(role) {
                match row_of_ref(one) {
                    Some(row) => named.push(row),
                    None => in_form = false,
                }
            }
        }
    }
    Some(Read {
        record: text("record"),
        author: text("author"),
        scope: text("cohort_scope"),
        digests,
        names: named,
        in_form,
    })
}

/// The folders a node's configuration names, by the gate's own reading of the file: its stores and its blob folders.
fn configured(node: &Node) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let config = read_json(&node.home.join("study/stores.json")).unwrap_or(Json::Null);
    let folder = |path: &Json| path.as_str().map(|path| node.home.join(path));
    let stores =
        config["stores"].as_array().map(|l| l.iter().filter_map(|s| folder(&s["path"])).collect()).unwrap_or_default();
    let blobs = config["blobs"].as_array().map(|l| l.iter().filter_map(folder).collect()).unwrap_or_default();
    (stores, blobs)
}

fn hash_under(folder: &Path, into: &mut HashSet<[u8; 32]>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            hash_under(&path, into);
        } else if let Ok(bytes) = std::fs::read(&path) {
            into.insert(sha(&bytes));
        }
    }
}

/// N5, where a module was just started: the interval between its rounds is the one the gate reads in the
/// configuration. That is `every_seconds` where the module takes the configuration and the number is more than 0,
/// and otherwise none. No round of a script waits for an interval, so nothing else of the gate's shows it.
fn interval(node: &Node, config_text: Option<&str>, at: &str, found: &mut Found) {
    let Some(module) = node.module.as_ref() else {
        return;
    };
    let read = config_text.and_then(|text| serde_json::from_str::<Json>(text).ok());
    let seconds = read.as_ref().and_then(|config| config["every_seconds"].as_u64()).unwrap_or(0);
    let taken = matches!(module.configured, Configured::Is(_));
    let wanted = (taken && seconds > 0).then(|| Duration::from_secs(seconds));
    found.hold(module.every() == wanted, || {
        format!("{at}: the interval is {:?} where the configuration gives {wanted:?}", module.every())
    });
}

/// N5: every row the module signed in a round, by the gate's own reading and its own search.
fn own_count(world: &World, n: usize, seen: &Seen, before: &[RowId], handed: bool, at: &str, found: &mut Found) {
    if seen.signed.is_empty() {
        return;
    }
    let node = &world.nodes[n];
    let (stores, blobs) = configured(node);
    let mut there: HashSet<[u8; 32]> = HashSet::new();
    for folder in stores.iter().chain(&blobs) {
        hash_under(folder, &mut there);
    }
    // The scope of every row of the script so far, by the gate's reading.
    let mut scopes: HashMap<RowId, Option<String>> = HashMap::new();
    for row in world.rows.iter().flatten() {
        scopes.insert(row.id, read_payload(&row.payload).and_then(|read| read.scope));
    }
    let mut held: HashSet<RowId> = before.iter().copied().collect();
    for (i, row) in seen.signed.iter().enumerate() {
        let Some(read) = read_payload(&row.payload) else {
            found.hold(false, || format!("{at}: row {i} has a payload the gate cannot read"));
            continue;
        };
        found.hold(read.in_form, || format!("{at}: row {i} has not the members of 4.2, each of its kind and in order"));
        found.hold(read.author.as_deref() == node.key.iss(), || {
            format!("{at}: row {i} has another author than the node")
        });
        // CC 2.6.1.4: a study row's `sub` is the record's id. It is read from the statement as it was signed.
        let sub = cbor::sub_of(&row.statement);
        found.hold(sub.is_some() && sub == read.record, || {
            format!("{at}: row {i} is signed under the sub {sub:?} and its record is {:?}", read.record)
        });
        if !handed {
            let record = read.record.clone().unwrap_or_default();
            let files = stores.iter().map(|store| store.join("records").join(format!("{record}.json")));
            let own = files
                .filter_map(|file| std::fs::read(file).ok())
                .any(|bytes| Some(&sha(&bytes)) == read.digests.first());
            found.hold(own, || format!("{at}: the first digest of row {i} is not that of the record file of {record}"));
        }
        found.hold(read.digests.iter().all(|digest| there.contains(digest)), || {
            format!("{at}: a digest of row {i} names bytes the gate does not find")
        });
        found.hold(read.names.iter().all(|named| held.contains(named)), || {
            format!("{at}: row {i} names a row that was not signed above it or held before")
        });
        if read.scope.as_deref() == Some("federation") {
            let wide =
                read.names.iter().all(|named| scopes.get(named).and_then(Option::as_deref) == Some("federation"));
            found.hold(wide, || format!("{at}: row {i} is at federation and names a row that is not"));
        }
        if row.taken {
            held.insert(row.id);
        }
    }
}

/// N9: what a round's report says was refused, and that nothing was signed that the report does not account for.
async fn refusals(world: &World, n: usize, seen: &Seen, at: &str, notes: &mut Notes) {
    let node = &world.nodes[n];
    let Ok(report) = read_json(&node.home.join("study/report.json")) else {
        // No file: the module has no configuration, and such a round signs nothing.
        notes.refusals.hold(seen.signed.is_empty(), || format!("{at}: rows were signed and no report was written"));
        return;
    };
    let kind = |code: &str, words: &str| -> String {
        match code {
            "study_twice" | "study_placement" | "study_row_family" | "study_row_score" | "study_row_record"
            | "study_row_evidence" => "(a record)".to_owned(),
            "study_door" if words != "pending" && words != "other" => "(an error's text)".to_owned(),
            "study_store" if words != "check" && words != "stale" => "(the crate's word)".to_owned(),
            _ => words.to_owned(),
        }
    };
    let mut note = |refused: &Json| {
        if let (Some(code), Some(words)) = (refused["code"].as_str(), refused["words"].as_str()) {
            notes.refused.insert((code.to_owned(), kind(code, words)));
        }
    };
    note(&report["refused"]);
    let found = &mut notes.refusals;
    if !report["refused"].is_null() {
        found.hold(seen.signed.is_empty(), || {
            format!("{at}: the round was refused and {} rows were signed", seen.signed.len())
        });
    }
    let texts = |list: &Json| -> Vec<String> {
        list.as_array().map(|l| l.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect()).unwrap_or_default()
    };
    // Every row handed to the door is one a store's report names, and no other was handed.
    let mut accounted: Vec<String> = vec![];
    for store in report["stores"].as_array().map(Vec::as_slice).unwrap_or_default() {
        note(&store["refused"]);
        let code = store["refused"]["code"].as_str();
        let signed: Vec<String> = texts(&store["signed"]).into_iter().chain(texts(&store["followed"])).collect();
        if code.is_some() && code != Some("study_door") {
            found.hold(signed.is_empty(), || format!("{at}: a store refused {code:?} signed {} rows", signed.len()));
        }
        accounted.extend(signed);
        if code == Some("study_door") {
            accounted.extend(store["stopped_at"].as_str().map(str::to_owned));
        }
    }
    let mut handed: Vec<String> = seen.signed.iter().filter_map(|row| read_payload(&row.payload)?.record).collect();
    handed.sort();
    accounted.sort();
    found.hold(handed == accounted, || {
        format!("{at}: {} rows were handed to the door and the report accounts for {}", handed.len(), accounted.len())
    });
    // The rows the door took stay: the node holds each as a row.
    let dir = node.dir();
    for row in seen.signed.iter().filter(|row| row.taken) {
        let stays = matches!(load_row(dir.as_ref(), &row.id).await, Ok(Loaded::Row(_)));
        found.hold(stays, || format!("{at}: a row the door took is not held as a row"));
    }
}

/// N6, where a node was just brought up to date: for every study row put through its door, the module's entry says
/// concluded exactly where the store's `row_concluded` answers true. A row with no entry is not concluded. It asks
/// the store and changes nothing.
async fn concluded_now(node: &Node, at: &str, notes: &mut Notes) {
    let Some(module) = node.module.as_ref() else { return };
    let dir = node.dir();
    for id in &node.study_rows {
        let entry = module.held.entries.get(id).is_some_and(|entry| entry.concluded);
        let store = matches!(row_concluded(dir.as_ref(), id).await, Ok(true));
        notes.unconcluded += usize::from(!store);
        notes.concluded.hold(entry == store, || {
            format!("{at}: node {}: the entry says {entry} and row_concluded {store}", node.name)
        });
    }
}

/// N6, at a script's end: each node is brought up to date and asked as above, and then every row is handed to the
/// door's `submit_voice`, which answers `Seated` exactly where the entry says concluded.
async fn concluded(world: &mut World, at: &str, notes: &mut Notes) -> Result<(), String> {
    let statements: HashMap<RowId, Vec<u8>> =
        world.rows.iter().flatten().map(|row| (row.id, row.statement.clone())).collect();
    for node in &mut world.nodes {
        let Some(module) = node.module.as_mut() else { continue };
        module.refresh(&node.key.engine).await?;
        concluded_now(node, at, notes).await;
        let Some(module) = node.module.as_ref() else { continue };
        for id in &node.study_rows {
            let entry = module.held.entries.get(id).is_some_and(|entry| entry.concluded);
            let Some(statement) = statements.get(id) else { continue };
            let seated = matches!(node.key.engine.submit_voice(statement).await, Ok(VoiceOutcome::Seated { .. }));
            notes.unconcluded += usize::from(!seated);
            notes.concluded.hold(entry == seated, || {
                format!("{at}: node {}: the entry says {entry} and submit_voice seated {seated}", node.name)
            });
        }
    }
    Ok(())
}

fn lines_of(read: &str, signer: &str) -> Vec<String> {
    let of = |line: &&str| serde_json::from_str::<Json>(line).is_ok_and(|v| v["signer"].as_str() == Some(signer));
    read.lines().filter(of).map(str::to_owned).collect()
}

/// N7: what the first node holds, carried to a node of the same owner and to a stranger's.
async fn second_node(world: &World, found: &mut Found) -> Result<(), String> {
    let (a, b, c) = (&world.nodes[world.node("a")?], &world.nodes[world.node("b")?], &world.nodes[world.node("c")?]);
    let iss = a.key.iss().ok_or("the first node has no identity")?;
    let (dir_b, dir_c) = (b.dir(), c.dir());
    let (mut own, mut wide) = (0, 0);
    for row in world.rows.iter().flatten().filter(|row| row.taken) {
        let Some(read) = read_payload(&row.payload) else { continue };
        if read.author.as_deref() != Some(iss) {
            continue;
        }
        own += 1;
        wide += usize::from(read.scope.as_deref() == Some("federation"));
        let at_b = matches!(load_row(dir_b.as_ref(), &row.id).await, Ok(Loaded::Row(_)))
            && matches!(row_concluded(dir_b.as_ref(), &row.id).await, Ok(true));
        found.hold(at_b, || format!("the same owner's node does not hold and conclude a row of {:?}", read.record));
        let at_c = matches!(load_row(dir_c.as_ref(), &row.id).await, Ok(Loaded::Row(_)));
        let concluded_c = matches!(row_concluded(dir_c.as_ref(), &row.id).await, Ok(true));
        match read.scope.as_deref() {
            Some("federation") => found.hold(at_c && concluded_c, || {
                format!("a stranger's node does not hold and conclude a row at federation of {:?}", read.record)
            }),
            _ => found.hold(!at_c && !c.study_rows.contains(&row.id), || {
                format!("a stranger's node holds a row at self of {:?}", read.record)
            }),
        }
    }
    found.hold(wide > 0 && own > wide, || {
        format!("the first node signed {own} rows, {wide} of them at federation: both placements are needed")
    });
    let read =
        |node: &Node, view: View| node.module.as_ref().map(|module| module.read_written(view)).unwrap_or_default();
    let (mine, common) = (lines_of(&read(a, View::Node), iss), lines_of(&read(a, View::Commons), iss));
    found.hold(!mine.is_empty() && lines_of(&read(b, View::Node), iss) == mine, || {
        "the same owner's node does not read the first node's rows as the first node does".to_owned()
    });
    found
        .hold(!common.is_empty() && common.len() < mine.len() && lines_of(&read(c, View::Node), iss) == common, || {
            "a stranger's node does not read the first node's rows as the first node's commons view does".to_owned()
        });
    Ok(())
}

/// Whether the node's own store places a row in the commons, for everyone.
async fn in_commons(node: &Node, id: &RowId) -> bool {
    matches!(placement_of(node.dir().as_ref(), id).await, Ok(Placed::Placed(Placement::Commons, Audience::Everyone)))
}

/// What a node holds outside the commons, and inside it.
struct Outside {
    /// The rows outside the commons.
    rows: Vec<RowId>,
    /// The records and the digests that only rows outside the commons hold.
    records: BTreeSet<String>,
    digests: BTreeSet<[u8; 32]>,
    /// The digests that a row in the commons names.
    wide: BTreeSet<[u8; 32]>,
}

async fn outside(world: &World, node: &Node) -> Outside {
    let (mut rows, mut records, mut digests) = (vec![], BTreeSet::new(), BTreeSet::new());
    let (mut wide_records, mut wide) = (BTreeSet::new(), BTreeSet::new());
    for row in world.rows.iter().flatten().filter(|row| node.study_rows.contains(&row.id)) {
        let Some(read) = read_payload(&row.payload) else { continue };
        if in_commons(node, &row.id).await {
            wide_records.extend(read.record);
            wide.extend(read.digests);
        } else {
            rows.push(row.id);
            records.extend(read.record);
            digests.extend(read.digests);
        }
    }
    Outside { rows, records: &records - &wide_records, digests: &digests - &wide, wide }
}

/// The digests whose bytes only a store at `self` has, by the gate's own reading of the configuration and of each
/// store's `rows.jsonl`.
fn only_at_self(node: &Node) -> BTreeSet<[u8; 32]> {
    let config = read_json(&node.home.join("study/stores.json")).unwrap_or(Json::Null);
    let (mut own, mut wide) = (BTreeSet::new(), BTreeSet::new());
    for store in config["stores"].as_array().map(Vec::as_slice).unwrap_or_default() {
        let Some(path) = store["path"].as_str() else { continue };
        let text = std::fs::read_to_string(node.home.join(path).join("rows.jsonl")).unwrap_or_default();
        for line in text.lines().filter_map(|line| serde_json::from_str::<Json>(line).ok()) {
            for digest in line["payload"]["evidence_refs"].as_array().map(Vec::as_slice).unwrap_or_default() {
                let named = digest
                    .as_str()
                    .and_then(|d| world::unhex(d.trim_start_matches("sha-256:")))
                    .and_then(|b| <[u8; 32]>::try_from(b).ok());
                match store["place"].as_str() {
                    Some("federation") => wide.extend(named),
                    _ => own.extend(named),
                }
            }
        }
    }
    &own - &wide
}

/// N8, asked of the node itself: a row at `self`, its record and its bytes are answered byte for byte as an id that
/// was never signed.
async fn commons_now(world: &World, found: &mut Found) -> Result<(), String> {
    let n = world.node("a")?;
    let node = &world.nodes[n];
    let iss = node.key.iss().ok_or("the node has no identity")?;
    let out = outside(world, node).await;
    found.hold(out.rows.len() >= 3 && !out.records.is_empty() && !out.digests.is_empty(), || {
        format!(
            "the script leaves {} rows, {} records and {} digests outside the commons",
            out.rows.len(),
            out.records.len(),
            out.digests.len()
        )
    });
    let never = world.get(n, &format!("/study/v1/row/{NEVER_SIGNED}")).await?;
    found.hold(never.0 == 404, || format!("a row never signed is answered {}", never.0));
    for id in &out.rows {
        let got = world.get(n, &format!("/study/v1/row/{}", hex(&id.0))).await?;
        found.hold(got == never, || {
            format!("a row outside the commons is answered {} and not as one never signed", got.0)
        });
    }
    // A store at `self` serves no bytes, though a stranger's row in the commons names their digest.
    let never = world.get(n, &format!("/study/v1/blob/{NEVER_SIGNED}")).await?;
    let own = only_at_self(node);
    for digest in &own {
        let got = world.get(n, &format!("/study/v1/blob/{}", hex(digest))).await?;
        found.hold(got == never, || format!("bytes of a store at self are answered {}", got.0));
    }
    found.hold(own.intersection(&out.wide).count() > 0, || {
        "no row in the commons names a digest of a store at self".to_owned()
    });
    let asked = |record: &str| format!("/study/v1/record?signer={iss}&dimension=study:statement:v1&record={record}");
    let never = world.get(n, &asked("never.signed.at.all")).await?;
    for record in &out.records {
        let got = world.get(n, &asked(record)).await?;
        found.hold(got == never, || {
            format!("a record outside the commons is answered {} and not as one never signed", got.0)
        });
    }
    Ok(())
}

/// N8, over every body a route gave in the script: none holds a row id, a record id or a digest that only rows
/// outside the commons hold.
async fn commons_bodies(world: &World, bodies: &[Vec<u8>], found: &mut Found) -> Result<(), String> {
    let node = &world.nodes[world.node("a")?];
    let Outside { rows, records, digests, .. } = outside(world, node).await;
    let has = |body: &[u8], part: &[u8]| body.windows(part.len()).any(|window| window == part);
    for body in bodies {
        for id in &rows {
            found.hold(!has(body, hex(&id.0).as_bytes()) && !has(body, &id.0), || {
                "a body holds the id of a row outside the commons".to_owned()
            });
        }
        for record in &records {
            found.hold(!has(body, format!("\"{record}\"").as_bytes()), || {
                format!("a body holds the record {record}, which only rows outside the commons hold")
            });
        }
        for digest in &digests {
            found.hold(!has(body, hex(digest).as_bytes()) && !has(body, digest), || {
                "a body holds a digest that only rows outside the commons hold".to_owned()
            });
        }
    }
    found.hold(!bodies.is_empty(), || "the script made no request".to_owned());
    Ok(())
}

/// For N4: for each store, the records the first round signs, those `not_held` and those `cites_unsigned`, taken by
/// the gate from the stores' files: `rows.jsonl`, `files.jsonl`, and the files they name.
type Lists = (Vec<String>, Vec<String>, Vec<String>);

fn own_lists(home: &Path, stores: &[String]) -> Result<Vec<Lists>, String> {
    struct Line {
        record: String,
        held: bool,
        cites: Vec<String>,
    }
    let mut hashes: HashMap<PathBuf, Option<[u8; 32]>> = HashMap::new();
    let mut hash = |file: PathBuf| {
        *hashes.entry(file.clone()).or_insert_with(|| std::fs::read(&file).ok().map(|bytes| sha(&bytes)))
    };
    let jsonl = |file: PathBuf| -> Result<Vec<Json>, String> {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        text.lines()
            .filter(|l| !l.is_empty())
            .map(|l| serde_json::from_str(l).map_err(|e| format!("{}: {e}", file.display())))
            .collect()
    };
    let mut all: Vec<Vec<Line>> = vec![];
    for path in stores {
        let store = home.join(path);
        // What the last line of the list with a digest gives for its path.
        let mut listed: HashMap<String, Option<String>> = HashMap::new();
        for line in jsonl(store.join("files.jsonl"))? {
            if let Some(digest) = line["digest"].as_str() {
                listed.insert(digest.to_owned(), line["path"].as_str().map(str::to_owned));
            }
        }
        let mut lines = vec![];
        for line in jsonl(store.join("rows.jsonl"))? {
            let record = line["payload"]["record"].as_str().ok_or("a line has no record")?.to_owned();
            let digests = line["payload"]["evidence_refs"].as_array().ok_or("a line has no evidence_refs")?;
            let mut held = true;
            for (k, digest) in digests.iter().enumerate() {
                let digest = digest.as_str().ok_or("a digest is no text")?;
                let named =
                    world::unhex(digest.trim_start_matches("sha-256:")).and_then(|b| <[u8; 32]>::try_from(b).ok());
                let own = k == 0 && hash(store.join("records").join(format!("{record}.json"))) == named;
                let by_list =
                    listed.get(digest).and_then(Option::as_ref).is_some_and(|path| hash(store.join(path)) == named);
                held &= named.is_some() && (own || by_list);
            }
            let cites =
                line["cites"].as_array().map(|l| l.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect());
            lines.push(Line { record, held, cites: cites.unwrap_or_default() });
        }
        all.push(lines);
    }
    // A line has a row where every file is held and every record it cites has a row. A cited line is above its line,
    // or in a store its store stands on, so one pass in any order that takes cited lines first is enough.
    let place: HashMap<&str, (usize, usize)> = all
        .iter()
        .enumerate()
        .flat_map(|(s, lines)| lines.iter().enumerate().map(move |(l, line)| (line.record.as_str(), (s, l))))
        .collect();
    let mut rowed: HashMap<(usize, usize), bool> = HashMap::new();
    fn has_row(
        at: (usize, usize),
        all: &[Vec<Line>],
        place: &HashMap<&str, (usize, usize)>,
        rowed: &mut HashMap<(usize, usize), bool>,
        depth: usize,
    ) -> bool {
        if let Some(known) = rowed.get(&at) {
            return *known;
        }
        let line = &all[at.0][at.1];
        let answer = depth < 10_000
            && line.held
            && line.cites.iter().all(|cited| {
                place.get(cited.as_str()).is_some_and(|there| has_row(*there, all, place, rowed, depth + 1))
            });
        rowed.insert(at, answer);
        answer
    }
    let mut lists = vec![];
    for (s, lines) in all.iter().enumerate() {
        let mut mine: Lists = (vec![], vec![], vec![]);
        for (l, line) in lines.iter().enumerate() {
            if !line.held {
                mine.1.push(line.record.clone());
            } else if has_row((s, l), &all, &place, &mut rowed, 0) {
                mine.0.push(line.record.clone());
            } else {
                mine.2.push(line.record.clone());
            }
        }
        lists.push(mine);
    }
    Ok(lists)
}
