//! `study-words`: the files a store's records reference, gathered into a blob folder, and a store packed into one.
//!
//! `design/briefs/WORDS.md`, 4.2 to 4.6. A store names where a file it does not hold can be found: a repository, a
//! commit and a path. `gather` fetches such a file by git from a source the caller gives for that repository, and
//! keeps it only where its SHA-256 is the digest the record gives. `pack` copies a store's own records and files
//! into a blob folder. Neither needs a node, and neither signs anything.
//!
//! A file kept says that its bytes have the digest a record names. It never says that the record is true.

mod blobs;
mod git;
mod want;

use ciris_study::check::sha256_hex;
use ciris_study::schema::Schema;
use ciris_study::Refusal;
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

const USAGE: &str = "\
Gather the files that the records of a store reference, and pack a store, into a blob folder.

    study-words gather --to BLOBS [--source NAME=WHERE]... STORE...
    study-words pack --to BLOBS STORE...

A blob folder holds files named by the 64 hex digits of their SHA-256, directly in it.

gather takes each file that a record references and its own store does not hold. Where the folder lacks
it, it is copied from a store given that holds it, or fetched by git from the place a store's files.jsonl
names: a repository, a commit and a path. NAME is that repository as the store writes it, and WHERE is
whatever git takes as a repository. A file is kept only where its SHA-256 is the digest the record gives.

pack copies each record of a store, and each file the store holds, into the folder.

It ends with 0 where nothing is missing and nothing is wrong, with 1 where a file is missing or an entry
of a store is wrong, with 2 where the command is none of these, and with 3 where it refuses: then it
says why in one line.
";

/// The numbers the program ends with.
const SHORT: i32 = 1;
const USED_WRONGLY: i32 = 2;
const REFUSED: i32 = 3;
const OWN_FAULT: i32 = 101;

/// How a command ends where it does not end with its lines.
enum Stop {
    /// The arguments are none the program takes.
    UsedWrongly,
    Refused(Refusal),
    /// The crate cannot make the format's schema.
    Fault(String),
}

impl From<Refusal> for Stop {
    fn from(refusal: Refusal) -> Stop {
        Stop::Refused(refusal)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Command {
    Gather,
    Pack,
}

/// The arguments, read (4.2).
struct Asked<'a> {
    command: Command,
    to: &'a str,
    /// The text of each `--source`, as given.
    sources: Vec<&'a str>,
    stores: Vec<&'a str>,
}

impl<'a> Asked<'a> {
    /// The arguments after the command are read from left to right. `--to` and `--source` each take the argument
    /// after them, whatever it is. Any other argument that begins with `--` is not taken. Every other argument is
    /// a store. None where the arguments are none the program takes.
    fn read(args: &[&'a str]) -> Option<Asked<'a>> {
        let mut rest = args.iter().copied();
        let command = match rest.next()? {
            "gather" => Command::Gather,
            "pack" => Command::Pack,
            _ => return None,
        };
        let (mut to, mut sources, mut stores) = (None, vec![], vec![]);
        while let Some(arg) = rest.next() {
            match arg {
                "--to" => {
                    let folder = rest.next()?;
                    if to.replace(folder).is_some() {
                        return None;
                    }
                }
                "--source" => sources.push(rest.next()?),
                other if other.starts_with("--") => return None,
                store => stores.push(store),
            }
        }
        if stores.is_empty() || (command == Command::Pack && !sources.is_empty()) {
            return None;
        }
        Some(Asked { command, to: to?, sources, stores })
    }
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut out = String::new();
    // Everything a command holds is let go inside `run`, the folder git works in among it, before the program ends.
    // The lines are printed last: a command that is refused prints nothing to standard output.
    let code = match run(&args, &mut out) {
        // nobody reads what is printed any more
        Ok(_) if std::io::stdout().write_all(out.as_bytes()).is_err() => OWN_FAULT,
        Ok(code) => code,
        Err(Stop::UsedWrongly) => {
            eprint!("{USAGE}");
            USED_WRONGLY
        }
        Err(Stop::Refused(Refusal(why))) => {
            eprintln!("{why}");
            REFUSED
        }
        Err(Stop::Fault(why)) => {
            eprintln!("{why}");
            OWN_FAULT
        }
    };
    std::process::exit(code);
}

/// A command, in the order of 4.6. The first refusal met ends it.
fn run(args: &[OsString], out: &mut String) -> Result<i32, Stop> {
    // Step 1. The first argument that is no UTF-8, whatever else is wrong. Then the arguments are read.
    let mut texts: Vec<&str> = Vec::with_capacity(args.len());
    for arg in args {
        match arg.to_str() {
            Some(text) => texts.push(text),
            None => return Err(Refusal(format!("name_not_utf8: {}", arg.to_string_lossy())).into()),
        }
    }
    let asked = Asked::read(&texts).ok_or(Stop::UsedWrongly)?;
    // Step 2. Each `--source`, in the order given.
    let mut sources: Vec<want::Source> = Vec::with_capacity(asked.sources.len());
    for text in &asked.sources {
        let source = match text.split_once('=') {
            Some((name, at)) if !name.is_empty() && !at.is_empty() && sources.iter().all(|s| s.name != name) => {
                want::Source { name: name.to_owned(), at: at.to_owned() }
            }
            _ => return Err(Refusal(format!("bad_source: {text}")).into()),
        };
        sources.push(source);
    }
    // Step 3. BLOBS.
    blobs::is_no_folder(asked.to)?;
    // Step 4. Each store, in the order given, read whole.
    let schema = Schema::format().map_err(Stop::Fault)?;
    match asked.command {
        Command::Gather => gather(&asked, &sources, &schema, out),
        Command::Pack => pack(&asked, &schema, out),
    }
}

/// `gather`, from step 4 on.
fn gather(asked: &Asked<'_>, sources: &[want::Source], schema: &Schema, out: &mut String) -> Result<i32, Stop> {
    let mut stores: Vec<want::Store> = Vec::with_capacity(asked.stores.len());
    for given in &asked.stores {
        stores.push(want::Store::for_gather(given, schema)?);
    }
    // Step 5. What is wanted, and where each is named. Git is started where a digest has a place to ask.
    let mut wanted = want::wanted(&stores, Path::new(asked.to), sources);
    let mut git = match wanted.iter().any(|w| matches!(w.found, want::Found::Ask { .. })) {
        true => Some(git::Git::start()?),
        false => None,
    };
    // Step 6. Where git was started, a folder for it to work in is made. BLOBS is made, the files are fetched, and
    // then they are written, in the order they are wanted.
    if let Some(git) = git.as_mut() {
        git.folder()?;
    }
    blobs::make(asked.to)?;
    if let Some(git) = git.as_mut() {
        want::fetch(&mut wanted, git, sources)?;
    }
    let mut folder = blobs::Writer::new(asked.to);
    for one in &wanted {
        if let Some(bytes) = one.bytes() {
            folder.put(&one.hex, bytes)?;
        }
    }
    let (mut already, mut copied, mut fetched, mut missing) = (0, 0, 0, 0);
    for one in &wanted {
        match one.missing() {
            Some(why) => {
                missing += 1;
                out.push_str(&format!("  missing  sha-256:{}: {why}\n", one.hex));
            }
            None => match one.found {
                want::Found::Already => already += 1,
                want::Found::Copied(_) => copied += 1,
                _ => fetched += 1,
            },
        }
    }
    out.push_str(&format!(
        "{} wanted: {already} already there, {copied} copied, {fetched} fetched, {missing} missing\n",
        wanted.len()
    ));
    Ok(if missing > 0 { SHORT } else { 0 })
}

/// `pack`, from step 4 on (4.5).
fn pack(asked: &Asked<'_>, schema: &Schema, out: &mut String) -> Result<i32, Stop> {
    let mut stores: Vec<want::Store> = Vec::with_capacity(asked.stores.len());
    for given in &asked.stores {
        stores.push(want::Store::for_pack(given, schema)?);
    }
    // Step 6.
    blobs::make(asked.to)?;
    let mut folder = blobs::Writer::new(asked.to);
    let (mut records, mut files, mut written, mut already) = (0, 0, 0, 0);
    let mut wrong: Vec<String> = vec![];
    // One file taken: already there where the folder has its digest, and otherwise written.
    let mut take = |bytes: &[u8]| -> Result<(), Refusal> {
        let hex = sha256_hex(bytes);
        if blobs::has(Path::new(asked.to), &hex) {
            already += 1;
        } else {
            folder.put(&hex, bytes)?;
            written += 1;
        }
        Ok(())
    };
    for store in &stores {
        // Each record file, in the order of their names. Then each entry that has a path and whose file has its digest.
        for name in &store.record_names {
            take(&store.record_file(name)?)?;
            records += 1;
        }
        for entry in &store.files {
            let Some(path) = entry.path.as_deref() else { continue };
            match std::fs::read(store.at(path)) {
                Ok(bytes) if ciris_study::store::digest(&bytes) == entry.digest => {
                    take(&bytes)?;
                    files += 1;
                }
                _ => wrong.push(format!("  WRONG    {path}: not the file its digest names\n")),
            }
        }
    }
    out.extend(wrong.iter().map(String::as_str));
    out.push_str(&format!(
        "{records} records and {files} files of {} stores: {written} written, {already} already there\n",
        stores.len()
    ));
    Ok(if wrong.is_empty() { 0 } else { SHORT })
}
