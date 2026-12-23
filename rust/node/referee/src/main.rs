//! The referee's two commands, as `rust/node/pins/PINS_SHAPE.md` gives them.
//!
//! `referee pins [--pins DIR] [--to OUT]` runs the scripts of `DIR/scripts.json` with the homes of `DIR/stores`, and
//! writes `cases.json` and `pins.sha256` in DIR, or in OUT where it is given. `referee run SCRIPTS --stores DIR --to
//! FILE` runs the scripts of any such file and writes their pins to FILE. Neither changes a file under a `stores`
//! folder: a node's home is a new folder elsewhere, removed when its script ends.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use study_node_referee::hash::{hex, sha256};
use study_node_referee::script::{run, Counted};

const USAGE: &str = "usage: referee pins [--pins DIR] [--to OUT]\n       referee run SCRIPTS --stores DIR --to FILE";

/// The pins folder of the repository this program was built in: DIR, unless it is given.
const PINS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../pins");

/// The two files `pins` writes.
const CASES: &str = "cases.json";
const SUMS: &str = "pins.sha256";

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
/// bytewise order of their paths. `cases.json` is the text just made, wherever it is written.
fn sums(dir: &Path, cases: &str) -> Result<(String, usize), String> {
    // every other file under the folder, at any depth. A path is written from the folder, with no `./` before it, so
    // `sha256sum -c` reads the file from inside the folder
    let mut paths = Vec::new();
    files_under(dir, "", &mut paths)?;
    paths.retain(|path| path != CASES && path != SUMS);
    paths.push(CASES.to_string());
    paths.sort_unstable();
    let mut text = String::new();
    for path in &paths {
        // `sha256sum` writes a name with a backslash or a line break in another way, and no file here has one
        if path.contains(['\\', '\n', '\r']) {
            return Err(format!("the path {path:?} has a character sha256sum does not write as it is"));
        }
        let digest = if path == CASES { sha256(cases.as_bytes()) } else { sha256(&read(&dir.join(path))?) };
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

fn described(name: &str, text: &str) -> String {
    format!("{name}: {} bytes, sha-256 {}", text.len(), hex(&sha256(text.as_bytes())))
}

fn pins(given: &[String]) -> Result<(), Stop> {
    let (plain, values) = arguments(given, &["--pins", "--to"])?;
    if !plain.is_empty() {
        return Err(Stop::Usage);
    }
    let dir = PathBuf::from(values[0].as_deref().unwrap_or(PINS));
    let out = values[1].as_deref().map_or(dir.clone(), PathBuf::from);
    let (cases, count) = run(&read(&dir.join("scripts.json"))?, &dir.join("stores"))?;
    let (sums, listed) = sums(&dir, &cases)?;
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    write(&out.join(CASES), &cases)?;
    write(&out.join(SUMS), &sums)?;
    say(&counted(count));
    say(&described(CASES, &cases));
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
