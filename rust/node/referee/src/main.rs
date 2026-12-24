//! The referee's two commands, as `rust/node/pins/PINS_SHAPE.md` and `rust/node/pins-words/PINS_SHAPE.md` give them.
//!
//! `referee pins [--pins DIR] [--to OUT]` runs the scripts of `DIR/scripts.json` with the homes of `DIR/stores`, and
//! writes `cases.json` and `pins.sha256` in DIR, or in OUT where it is given. Where DIR has a `program.json`, it
//! works out the cases of that file too, with the sources of `DIR/sources.json`, and writes `program.pins.json`: it
//! then needs `git` on its `PATH`, to make the sources. `referee run SCRIPTS --stores DIR --to FILE` runs the scripts
//! of any such file and writes their pins to FILE. Neither changes a file under a `stores` folder: a node's home and
//! a case's folder are new folders elsewhere, removed when the script or the case ends.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use study_node_referee::hash::{hex, sha256};
use study_node_referee::program;
use study_node_referee::script::{run, Counted};

const USAGE: &str = "usage: referee pins [--pins DIR] [--to OUT]\n       referee run SCRIPTS --stores DIR --to FILE";

/// The pins folder of the repository this program was built in: DIR, unless it is given.
const PINS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../pins");

/// The two files `pins` writes.
const CASES: &str = "cases.json";
const SUMS: &str = "pins.sha256";

/// The cases of the program, the sources they ask, and the file `pins` writes for them.
const PROGRAM: &str = "program.json";
const SOURCES: &str = "sources.json";
const PROGRAM_PINS: &str = "program.pins.json";

/// Why a command ended without its work done: it was not asked as the usage says, or it could not be done.
enum Stop {
    Usage,
    Failed(String),
}

impl From<String> for Stop {
    fn from(why: String) -> Stop {
        Stop::Failed(why)
    }
}

/// The arguments after the command: those with no name before them, and the value of each option named.
fn arguments(given: &[String], options: &[&str]) -> Result<(Vec<String>, Vec<Option<String>>), Stop> {
    let (mut plain, mut values) = (Vec::new(), vec![None; options.len()]);
    let mut given = given.iter();
    while let Some(argument) = given.next() {
        match options.iter().position(|option| option == argument) {
            Some(n) => {
                let value = given.next().ok_or(Stop::Usage)?;
                if values[n].replace(value.clone()).is_some() {
                    return Err(Stop::Usage);
                }
            }
            None if argument.starts_with("--") => return Err(Stop::Usage),
            None => plain.push(argument.clone()),
        }
    }
    Ok((plain, values))
}

fn read(at: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(at).map_err(|e| format!("{}: {e}", at.display()))
}

fn write(at: &Path, text: &str) -> Result<(), String> {
    std::fs::write(at, text).map_err(|e| format!("{}: {e}", at.display()))
}

/// Every file under a folder, by its path from the folder, written with `/`. A link is followed.
fn files_under(folder: &Path, from: &str, found: &mut Vec<String>) -> Result<(), String> {
    let wrong = |at: &Path, e: std::io::Error| format!("{}: {e}", at.display());
    for entry in std::fs::read_dir(folder).map_err(|e| wrong(folder, e))? {
        let entry = entry.map_err(|e| wrong(folder, e))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|name| format!("a name under {} is not UTF-8: {name:?}", folder.display()))?;
        let (at, path) = (entry.path(), format!("{from}{name}"));
        if std::fs::metadata(&at).map_err(|e| wrong(&at, e))?.is_dir() {
            files_under(&at, &format!("{path}/"), found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

/// The text of `pins.sha256`: the SHA-256 of every other file in the pins folder, as `sha256sum` writes them, in the
/// bytewise order of their paths. A file this run makes is the text just made, wherever it is written.
fn sums(dir: &Path, made: &[(&str, &str)]) -> Result<(String, usize), String> {
    // every other file under the folder, at any depth. A path is written from the folder, with no `./` before it, so
    // `sha256sum -c` reads the file from inside the folder
    let mut paths = Vec::new();
    files_under(dir, "", &mut paths)?;
    let just_made = |path: &str| made.iter().find(|(name, _)| *name == path).map(|(_, text)| *text);
    paths.retain(|path| path != SUMS && just_made(path).is_none());
    paths.extend(made.iter().map(|(name, _)| name.to_string()));
    paths.sort_unstable();
    let mut text = String::new();
    for path in &paths {
        // `sha256sum` writes a name with a backslash or a line break in another way, and no file here has one
        if path.contains(['\\', '\n', '\r']) {
            return Err(format!("the path {path:?} has a character sha256sum does not write as it is"));
        }
        let digest = match just_made(path) {
            Some(text) => sha256(text.as_bytes()),
            None => sha256(&read(&dir.join(path))?),
        };
        text.push_str(&format!("{}  {path}\n", hex(&digest)));
    }
    Ok((text, paths.len()))
}

/// A line said to whoever ran the command. By then the work is done, so a reader that has gone away is no failure.
fn say(line: &str) {
    let _ = writeln!(std::io::stdout(), "{line}");
}

fn counted(c: Counted) -> String {
    format!("{} scripts, {} calls, {} rows signed", c.scripts, c.calls, c.rows)
}

fn counted_cases(c: program::Counted) -> String {
    let [zero, one, two, three] = c.ends;
    format!("{} cases: {zero} end with 0, {one} with 1, {two} with 2, {three} with 3", c.cases)
}

fn described(name: &str, text: &str) -> String {
    format!("{name}: {} bytes, sha-256 {}", text.len(), hex(&sha256(text.as_bytes())))
}

/// The cases of the program, where the pins folder has them: the text of their pins, and what was counted.
fn program_pins(dir: &Path) -> Result<Option<(String, program::Counted)>, String> {
    let at = dir.join(PROGRAM);
    let cases = match std::fs::read(&at) {
        Ok(cases) => cases,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", at.display())),
    };
    program::run(&cases, &read(&dir.join(SOURCES))?, &dir.join("stores")).map(Some)
}

fn pins(given: &[String]) -> Result<(), Stop> {
    let (plain, values) = arguments(given, &["--pins", "--to"])?;
    if !plain.is_empty() {
        return Err(Stop::Usage);
    }
    let dir = PathBuf::from(values[0].as_deref().unwrap_or(PINS));
    let out = values[1].as_deref().map_or(dir.clone(), PathBuf::from);
    let (cases, count) = run(&read(&dir.join("scripts.json"))?, &dir.join("stores"))?;
    let program = program_pins(&dir)?;
    let mut made = vec![(CASES, cases.as_str())];
    made.extend(program.iter().map(|(pins, _)| (PROGRAM_PINS, pins.as_str())));
    let (sums, listed) = sums(&dir, &made)?;
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    for (name, text) in &made {
        write(&out.join(name), text)?;
    }
    write(&out.join(SUMS), &sums)?;
    say(&counted(count));
    if let Some((_, count)) = &program {
        say(&counted_cases(*count));
    }
    for (name, text) in &made {
        say(&described(name, text));
    }
    say(&format!("{}, {listed} files listed", described(SUMS, &sums)));
    Ok(())
}

fn run_scripts(given: &[String]) -> Result<(), Stop> {
    let (plain, values) = arguments(given, &["--stores", "--to"])?;
    let ([scripts], [Some(stores), Some(to)]) = (plain.as_slice(), values.as_slice()) else {
        return Err(Stop::Usage);
    };
    let (cases, count) = run(&read(Path::new(scripts))?, Path::new(stores))?;
    write(Path::new(to), &cases)?;
    say(&counted(count));
    say(&described(to, &cases));
    Ok(())
}

fn main() -> ExitCode {
    let given: Result<Vec<String>, _> = std::env::args_os().skip(1).map(|argument| argument.into_string()).collect();
    let done = match given.as_deref() {
        Ok([command, rest @ ..]) if command == "pins" => pins(rest),
        Ok([command, rest @ ..]) if command == "run" => run_scripts(rest),
        _ => Err(Stop::Usage),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(Stop::Usage) => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
        Err(Stop::Failed(why)) => {
            eprintln!("referee: {why}");
            ExitCode::FAILURE
        }
    }
}
