//! The commands, and what each prints. `design/briefs/ROWS.md`, 4.10 and 4.11.

use ciris_study::check::{check, Folder, Word};
use ciris_study::schema::Schema;
use ciris_study::store::Store;
use ciris_study::Refusal;
use std::io::Write;

const USAGE: &str = "\
Check records of the Study format, ciris/study/0, and keep a store of them.

    study check FOLDER                     one answer for each record: holds, pending or fails
    study check FOLDER --also FOLDER...    the same, with what the other folders hold counted as held
    study store add STORE FOLDER...        copy records in, then write the rows again
    study store rows STORE [--to DIR]      write rows.jsonl and waiting.jsonl again from what is there
    study store check STORE                is every digest right, and does every row follow the rows it cites

The checks say that a record is well formed and its parts agree. They never say that it is true.

It ends with 0 where nothing fails and nothing is wrong, with 1 where a record fails or something is
wrong in a store, with 2 where the command is none of these, and with 3 where it refuses: then it
writes nothing and says why in one line.
";

/// The numbers the program ends with.
const USED_WRONGLY: i32 = 2;
const REFUSED: i32 = 3;
const OWN_FAULT: i32 = 101;

fn main() {
    let mut args: Vec<String> = Vec::new();
    for a in std::env::args_os().skip(1) {
        match a.into_string() {
            Ok(a) => args.push(a),
            Err(a) => {
                eprintln!("name_not_utf8: {}", a.to_string_lossy());
                std::process::exit(REFUSED);
            }
        }
    }
    let schema = Schema::format().unwrap_or_else(|why| {
        eprintln!("{why}");
        std::process::exit(OWN_FAULT);
    });
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    let ended = run(&args, &schema, &mut out);
    let code = match ended {
        Ok(code) => code,
        Err(Stop::Refused(Refusal(why))) => {
            eprintln!("{why}");
            REFUSED
        }
        // nobody reads what is printed any more
        Err(Stop::NotPrinted) => OWN_FAULT,
    };
    if out.flush().is_err() && code == 0 {
        std::process::exit(OWN_FAULT);
    }
    drop(out);
    std::process::exit(code);
}

enum Stop {
    Refused(Refusal),
    NotPrinted,
}

impl From<Refusal> for Stop {
    fn from(r: Refusal) -> Stop {
        Stop::Refused(r)
    }
}

impl From<std::io::Error> for Stop {
    fn from(_: std::io::Error) -> Stop {
        Stop::NotPrinted
    }
}

fn run(args: &[String], schema: &Schema, out: &mut impl Write) -> Result<i32, Stop> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["check", folder] => answers(folder, &[], schema, out),
        ["check", folder, "--also", also @ ..] if !also.is_empty() => answers(folder, also, schema, out),
        ["store", "add", store, folders @ ..] => {
            let mut s = Store::open(store, schema)?;
            s.add(folders, schema)?;
            summary(&s, out)
        }
        ["store", "rows", store] => {
            let mut s = Store::open(store, schema)?;
            s.make(schema, None)?;
            summary(&s, out)
        }
        ["store", "rows", store, "--to", dir] => {
            let mut s = Store::open(store, schema)?;
            s.make(schema, Some(dir))?;
            summary(&s, out)
        }
        ["store", "check", store] => {
            let mut s = Store::open(store, schema)?;
            s.take_rows_as_found()?;
            summary(&s, out)
        }
        _ => {
            eprint!("{USAGE}");
            Ok(USED_WRONGLY)
        }
    }
}

/// `study check`: one line for each answer, and the count.
fn answers(folder: &str, also: &[&str], schema: &Schema, out: &mut impl Write) -> Result<i32, Stop> {
    let mine = Folder::load(folder, schema)?;
    let mut others: Vec<Folder> = Vec::with_capacity(also.len());
    for f in also {
        others.push(Folder::load(f, schema)?);
    }
    let found = check(&mine, &others.iter().collect::<Vec<_>>());
    let (mut hold, mut pending, mut fail) = (0, 0, 0);
    for (key, answer) in &found {
        match answer.word {
            Word::Holds => hold += 1,
            Word::Pending => pending += 1,
            Word::Fails => fail += 1,
        }
        if answer.why.is_empty() {
            writeln!(out, "{:<8} {key}", answer.word.word())?;
        } else {
            writeln!(out, "{:<8} {key}: {}", answer.word.word(), answer.why.join(", "))?;
        }
    }
    writeln!(out, "{} records: {hold} hold, {pending} pending, {fail} fail", found.len())?;
    Ok(if fail > 0 || found.is_empty() { 1 } else { 0 })
}

/// What every `study store` command ends with: the counts, what waits, and what is wrong.
fn summary(s: &Store, out: &mut impl Write) -> Result<i32, Stop> {
    let wrong = s.check();
    writeln!(
        out,
        "{} records, {} rows ready to sign, {} waiting, {} files",
        s.records(),
        s.rows.len(),
        s.waiting.len(),
        s.files.len()
    )?;
    let mut lines: Vec<String> =
        s.waiting.iter().map(|w| format!("  waiting  {}: {}", w.record, w.why.join(", "))).collect();
    lines.extend(wrong.iter().map(|b| format!("  WRONG    {b}")));
    writeln!(out, "{}", lines.join("\n"))?;
    Ok(if wrong.is_empty() { 0 } else { 1 })
}
