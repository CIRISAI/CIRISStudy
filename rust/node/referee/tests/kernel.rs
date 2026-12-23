//! The referee's door of a row and its read, held to the Kernel's own cases: `design/briefs/NODE.md`, 4.12.
//!
//! `fixtures/study.json` is CIRISKernel's file at `kernel-v0.9.0`, byte for byte: `fixtures/README.md` says where it
//! came from. In it a row's `names` are the ids it names, and `wire_ok`, `score`, `record_len`, `evidence` and `act`
//! are the door's facts. As the Kernel's own test does, a row is taken as held where the door answers nothing for it,
//! and as concluded where every row it names is held and concluded. The referee keeps no findings about a blob, so
//! the last part of each answer, which carries them, is not compared.

use ciris_study::json::{read as read_json, Value};
use std::collections::HashSet;
use study_node_referee::hash::{hex, sha256};
use study_node_referee::kernel::{door, read, Act, Answer, DoorFacts, StudyRow};

const FIXTURE: &[u8] = include_bytes!("fixtures/study.json");

fn fixture() -> Value {
    read_json(FIXTURE).expect("the fixture is JSON")
}

fn list<'a>(v: &'a Value, name: &str) -> &'a [Value] {
    v.get(name).and_then(Value::as_list).unwrap_or_else(|| panic!("no list {name}"))
}

fn text<'a>(v: &'a Value, name: &str) -> &'a str {
    v.str_of(name).unwrap_or_else(|| panic!("no text {name}"))
}

/// A member that is a whole number, or null.
fn number(v: &Value, name: &str) -> Option<i64> {
    match v.get(name) {
        Some(Value::Int(n)) => Some(n.text().parse().expect("a number that fits")),
        Some(Value::Null) => None,
        other => panic!("{name} is {other:?}"),
    }
}

fn act(row: &Value) -> Act {
    match text(row, "act") {
        "plain" => Act::Plain,
        "supersedes" => Act::Supersedes,
        "recants" => Act::Recants,
        "withdraws" => Act::Withdraws,
        other => panic!("an act the referee does not know: {other}"),
    }
}

/// What the referee's door says of a row of the fixture.
fn door_says(row: &Value) -> Option<&'static str> {
    let wire_ok = matches!(row.get("wire_ok"), Some(Value::Bool(true)));
    door(&DoorFacts {
        wire_ok,
        dimension: text(row, "dimension"),
        act: act(row),
        score: number(row, "score"),
        record_len: number(row, "record_len").map(|n| usize::try_from(n).expect("a length")),
        evidence: usize::try_from(number(row, "evidence").expect("a count")).expect("a count"),
    })
}

fn names(row: &Value) -> Vec<String> {
    list(row, "names").iter().map(|n| n.as_str().expect("an id").to_string()).collect()
}

/// The read of one case, as the fixture writes an answer: signer, dimension, record, the answer's word and its ids.
fn answers(case: &Value) -> Vec<(String, String, String, &'static str, Vec<String>)> {
    let rows = list(case, "rows");
    let held: Vec<StudyRow<String>> = rows
        .iter()
        .filter(|row| door_says(row).is_none())
        .map(|row| StudyRow {
            id: text(row, "id").to_string(),
            signer: text(row, "signer").to_string(),
            dimension: text(row, "dimension").to_string(),
            record: text(row, "record").to_string(),
            act: act(row),
            names: names(row),
        })
        .collect();
    // a row is concluded where every row it names is held and concluded: no row to begin with, and one is added
    // where that holds, until none can be added
    let mut concluded: HashSet<String> = HashSet::new();
    loop {
        let more: Vec<String> = held
            .iter()
            .filter(|row| !concluded.contains(&row.id) && row.names.iter().all(|n| concluded.contains(n)))
            .map(|row| row.id.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        concluded.extend(more);
    }
    read(&held, &concluded)
        .into_iter()
        .map(|((signer, dimension, record), answer)| match answer {
            Answer::One(id) => (signer, dimension, record, "one", vec![id]),
            Answer::Ended(id) => (signer, dimension, record, "ended", vec![id]),
            Answer::NoAnswer(ids) => (signer, dimension, record, "no_answer", ids),
        })
        .collect()
}

/// What a case wants, in the same shape. The sixth part of an answer, its findings, is left out.
fn wanted(case: &Value) -> Vec<(String, String, String, &'static str, Vec<String>)> {
    list(case, "want")
        .iter()
        .map(|w| {
            let parts = w.as_list().expect("an answer is a list");
            assert_eq!(parts.len(), 6);
            let part = |n: usize| parts[n].as_str().expect("a text").to_string();
            let (word, ids) = match (part(3).as_str(), &parts[4]) {
                ("one", Value::Str(id)) => ("one", vec![id.clone()]),
                ("ended", Value::Str(id)) => ("ended", vec![id.clone()]),
                ("no_answer", Value::List(ids)) => {
                    ("no_answer", ids.iter().map(|id| id.as_str().expect("an id").to_string()).collect())
                }
                other => panic!("an answer the referee does not know: {other:?}"),
            };
            (part(0), part(1), part(2), word, ids)
        })
        .collect()
}

#[test]
fn the_fixture_is_the_kernels_file() {
    assert_eq!(hex(&sha256(FIXTURE)), "16a45fde33546d2ce54fc3a7ebddb9d1a0354d60d44b57c7ad6ef90118d29351");
    let f = fixture();
    assert_eq!((list(&f, "cases").len(), list(&f, "door").len(), list(&f, "sample").len()), (35, 23, 55));
}

#[test]
fn the_read_gives_the_35_answers() {
    let f = fixture();
    let mut names_seen = HashSet::new();
    for case in list(&f, "cases") {
        let name = text(case, "name");
        assert!(names_seen.insert(name), "{name} is there twice");
        assert_eq!(answers(case), wanted(case), "{name}");
    }
    assert_eq!(names_seen.len(), 35);
}

/// The fixture also holds 55 sets of rows drawn by its maker's sweep. Brief 2 asks for the 35 cases. These are read
/// too, since they are beside them.
#[test]
fn the_read_gives_the_answers_of_the_sweep() {
    let f = fixture();
    for case in list(&f, "sample") {
        assert_eq!(answers(case), wanted(case), "{}", text(case, "name"));
    }
}

#[test]
fn the_door_gives_the_23_answers() {
    let f = fixture();
    let mut refusals: HashSet<&str> = HashSet::new();
    for case in list(&f, "door") {
        let want = match case.get("want") {
            Some(Value::Null) => None,
            Some(Value::Str(word)) => Some(word.as_str()),
            other => panic!("a door's answer is {other:?}"),
        };
        assert_eq!(door_says(case.get("row").expect("a row")), want, "{}", text(case, "name"));
        refusals.extend(want);
    }
    let mut seen: Vec<&str> = refusals.into_iter().collect();
    seen.sort_unstable();
    assert_eq!(seen, ["study_row_evidence", "study_row_family", "study_row_record", "study_row_score"]);
}
