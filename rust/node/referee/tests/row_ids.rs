//! The referee's payload and row id, held to the 32 rows the trial's last probe printed: `design/briefs/NODE.md`,
//! 4.12.
//!
//! The trial is `design/briefs/node_trial/study_trial.rs`, and the 360 lines it printed inside CIRISPersist at
//! `v63.4.2` are kept beside it. Its last probe, `p20_sub_is_the_record`, signs 32 rows, each under a `sub` it
//! states, and prints 64 lines: the id of every row, and the payload's bytes of 14 of them. Here each of the 32 is
//! made again by the words of 4.2 from the probe's inputs, under the `sub` it was signed with.
//!
//! Every id and every byte a row is held to is read from the kept lines, and none is worked out here. A row that
//! names another row is given the id the store printed for that row, so each of the 32 is held on its own.
//!
//! Until the mend of 2026-12-23 this file held the referee to nine row ids of the probes p02, p04 and p17, each with
//! the signer as `sub`.

use std::collections::HashSet;
use study_node_referee::hash::{hash_of, hex, sha256, unhex, Hash};
use study_node_referee::rows::{row_id, sign, Members, Row};

/// The 360 lines the trial printed at `v63.4.2`. The last 64 are those of p20.
const KEPT: &str = include_str!("../../../../design/briefs/node_trial/at_v63.4.2.txt");

/// The trial's fixed instant.
const T0: u64 = 1_790_000_000_000;
const STATEMENT: &str = "study:statement";
const LINK: &str = "study:link";

/// The records of the eight plain rows the acts of p20 name.
const ACTED_ON: [&str; 8] = [
    "trial.act.a",
    "trial.act.b",
    "trial.act.c",
    "trial.act.d",
    "trial.act.e",
    "trial.act.f",
    "trial.act.g",
    "trial.act.h",
];

/// The lines p20 printed: every kept line that starts with `TRIAL sub`.
fn of_p20() -> Vec<&'static str> {
    KEPT.lines().filter(|line| line.starts_with("TRIAL sub")).collect()
}

/// What the one kept line that starts with `start` says after it.
fn after(start: &str) -> &'static str {
    let mut found = KEPT.lines().filter_map(|line| line.strip_prefix(start));
    let rest = found.next().unwrap_or_else(|| panic!("no kept line starts with {start:?}"));
    assert!(found.next().is_none(), "two kept lines start with {start:?}");
    rest
}

/// The hex digits the one kept line that starts with `start` has after it: a row's id, or a payload's bytes.
fn printed(start: &str) -> String {
    after(start).chars().take_while(|c| c.is_ascii_digit() || ('a'..='f').contains(c)).collect()
}

/// A row's id as the store printed it after `start`.
fn printed_id(start: &str) -> Hash {
    hash_of(&printed(start)).unwrap_or_else(|| panic!("the kept line that starts with {start:?} has no row id"))
}

/// The `iss` of each key p20 signs with, as its lines give them.
struct Signers {
    /// The key of p17, made from the byte 41: it signs the six vectors and the rows of `TRIAL sub:` before p02's.
    vectors: &'static str,
    /// The key of p02, made from the byte 11.
    p02: &'static str,
    /// The key of p04, made from the byte 13.
    p04: &'static str,
    /// The key the acts are signed with, made from the byte 45.
    acts: &'static str,
}

fn signers() -> Signers {
    let vectors = after("TRIAL sub vector: the signer's iss and author: ");
    Signers {
        vectors: vectors.strip_suffix("; each row's sub is its record").expect("the line that names the key of p17"),
        p02: after("TRIAL sub: the signer of p02 is "),
        p04: after("TRIAL sub: the signer of p04 is "),
        acts: after("TRIAL sub act: the signer is "),
    }
}

/// The members of a statement as the trial's `good` gives them: at `self` and at T0, with a score of a million and
/// one digest, the SHA-256 of `blob`.
fn good(record: &str, blob: &[u8]) -> Members {
    Members {
        spec: Some("ciris/study/0".into()),
        score: Some(1_000_000),
        record: Some(record.into()),
        dimension: Some(format!("{STATEMENT}:v1")),
        asserted_at: Some(T0),
        cohort_scope: Some("self".into()),
        evidence_refs: Some(vec![sha256(blob)]),
        ..Members::default()
    }
}

/// The members of a `withdraws` or a `recants` as p20 drafts one by hand, and as the store's own draft of a
/// `withdraws` has them: `refs` with `target`, `author`, `asserted_at` and `cohort_scope`, and no `record`.
fn ending(target: Hash) -> Members {
    Members { asserted_at: Some(T0 + 3), cohort_scope: Some("self".into()), target: Some(target), ..Members::default() }
}

/// One row p20 signed, made again here.
struct Made {
    /// What the kept line with the row's id starts with, up to the id.
    id_line: String,
    /// What the kept line with the payload's bytes starts with, up to the bytes, for the 14 rows that have one.
    payload_line: Option<String>,
    row: Row,
}

impl Made {
    /// A row whose two kept lines start alike: one goes on with `payload`, the other with `row id`.
    fn with_payload(start: &str, row: Row) -> Made {
        Made { id_line: format!("{start}row id "), payload_line: Some(format!("{start}payload ")), row }
    }

    /// A row whose id the trial printed, and not its payload.
    fn id_alone(start: &str, row: Row) -> Made {
        Made { id_line: format!("{start}row id "), payload_line: None, row }
    }
}

/// What the kept lines of one of the six vectors start with.
fn vector(name: &str, family: &str) -> String {
    format!("TRIAL sub vector: {name}, {family}: ")
}

/// What the kept line of one of the eight plain rows the acts name starts with.
fn acted_on(name: &str) -> String {
    format!("TRIAL sub act: {name}, a plain row under its record: ")
}

/// What the kept lines of an act signed by hand start with.
fn act(label: &str) -> String {
    format!("TRIAL sub act: {label}: ")
}

/// The four `withdraws` and `recants` p20 signs by hand: the label, the row type, which of the eight rows it names,
/// and its `sub`.
fn endings(signer: &'static str) -> [(&'static str, &'static str, usize, &'static str); 4] {
    [
        ("a withdraws of a, its sub its target's", "withdraws", 0, ACTED_ON[0]),
        ("a withdraws of b, its sub the signer", "withdraws", 1, signer),
        ("a recants of c, its sub its target's", "recants", 2, ACTED_ON[2]),
        ("a recants of d, its sub the id of another record", "recants", 3, "trial.act.elsewhere"),
    ]
}

/// The three `supersedes` p20 signs by hand: the label, which of the eight rows it names, the `record` it states,
/// and its `sub`.
fn superseding(signer: &'static str) -> [(&'static str, usize, &'static str, &'static str); 3] {
    [
        ("a supersedes of e that states e again, its sub its record", 4, ACTED_ON[4], ACTED_ON[4]),
        ("a supersedes of f that states f again, its sub the signer", 5, ACTED_ON[5], signer),
        ("a supersedes of g that states another record, its sub that record", 6, "trial.act.other", "trial.act.other"),
    ]
}

/// The 32 rows of p20, in the order the probe signs them, each made from the inputs the probe states
/// (`study_trial.rs`, `p20_sub_is_the_record`).
fn rows() -> Vec<Made> {
    let s = signers();
    let mut made = Vec::new();

    // The six rows of p17 again, each under its own record's id. Three name nothing.
    for (name, blob) in [("trial.vector.a", b"a"), ("trial.vector.b", b"b"), ("trial.vector.c", b"c")] {
        let row = sign("scores", STATEMENT, s.vectors, name, &good(name, blob));
        made.push(Made::with_payload(&vector(name, STATEMENT), row));
    }
    // The other three name those, by the ids the store printed: a link at -1 with two digests that cites the three,
    // a row that follows the first and cites the second, and a row that follows the second and cites nothing.
    let [a, b, c] = ["trial.vector.a", "trial.vector.b", "trial.vector.c"]
        .map(|name| printed_id(&format!("{}row id ", vector(name, STATEMENT))));
    let link = Members {
        dimension: Some(format!("{LINK}:v1")),
        score: Some(-1_000_000),
        evidence_refs: Some(vec![sha256(b"d1"), sha256(b"d2")]),
        cites: Some(vec![a, b, c]),
        ..good("trial.vector.d", b"d1")
    };
    let follows =
        Members { prev: Some(a), cites: Some(vec![b]), asserted_at: Some(T0 + 1), ..good("trial.vector.a", b"a2") };
    let alone = Members { prev: Some(b), asserted_at: Some(T0 + 1), ..good("trial.vector.b", b"b2") };
    for (label, record, family, members) in [
        ("trial.vector.d", "trial.vector.d", LINK, link),
        ("trial.vector.a, the row that follows and cites one", "trial.vector.a", STATEMENT, follows),
        ("trial.vector.b, the row that follows and cites nothing", "trial.vector.b", STATEMENT, alone),
    ] {
        let row = sign("scores", family, s.vectors, record, &members);
        made.push(Made::with_payload(&vector(label, family), row));
    }

    // One payload under both subs: the signer's name, and the record's id.
    let both = good("trial.sub.both", b"both");
    for (what, sub) in [("sub the signer", s.vectors), ("sub the record", "trial.sub.both")] {
        let row = sign("scores", STATEMENT, s.vectors, sub, &both);
        made.push(Made::id_alone(&format!("TRIAL sub: one payload, {what}: "), row));
    }

    // Three rows under a `sub` that is not their record's id, and two under one that is and is no usual text. The
    // digest of each is the SHA-256 of its label's own bytes.
    let long = "\u{e9}".repeat(65);
    for (what, sub, record) in [
        ("an empty sub", "", "trial.sub.empty"),
        ("a sub of 130 bytes, the record the same text", long.as_str(), long.as_str()),
        ("a sub of 130 bytes, the record another", long.as_str(), "trial.sub.long"),
        ("a sub that is another record's id", "trial.sub.elsewhere", "trial.sub.other"),
        ("a sub with a colon and a space", "trial: sub", "trial: sub"),
    ] {
        let row = sign("scores", STATEMENT, s.vectors, sub, &good(record, what.as_bytes()));
        made.push(Made::id_alone(&format!("TRIAL sub: {what}: "), row));
    }

    // The row of p02 and the two of p04, each under its record's id.
    let blob: &[u8] = br#"{"spec":"ciris/study/0","type":"statement","id":"trial.one"}"#;
    let row = sign("scores", STATEMENT, s.p02, "trial.one", &good("trial.one", blob));
    made.push(Made::id_alone("TRIAL sub: trial.one at self, as in p02: ", row));
    for (n, scope) in [(1, "self"), (2, "federation")] {
        let record = format!("trial.place{n}");
        let members = Members { cohort_scope: Some(scope.into()), ..good(&record, format!("blob {n}").as_bytes()) };
        let row = sign("scores", STATEMENT, s.p04, &record, &members);
        made.push(Made::id_alone(&format!("TRIAL sub: {record} at {scope}, as in p04: "), row));
    }

    // The acts. Eight plain rows, each under its record's id, with the SHA-256 of that id's bytes for its digest.
    for name in ACTED_ON {
        let row = sign("scores", STATEMENT, s.acts, name, &good(name, name.as_bytes()));
        made.push(Made::id_alone(&acted_on(name), row));
    }
    // Each act names one of the eight by the id the store printed for it.
    let target = |n: usize| printed_id(&format!("{}row id ", acted_on(ACTED_ON[n])));
    // A `withdraws` and a `recants`, each with its target's `sub` and with another.
    for (label, row_type, n, sub) in endings(s.acts) {
        let row = sign(row_type, STATEMENT, s.acts, sub, &ending(target(n)));
        made.push(Made::with_payload(&act(label), row));
    }
    // A `supersedes` states a record in full, at T0 + 5, with the SHA-256 of the bytes `again` for its digest.
    for (label, n, record, sub) in superseding(s.acts) {
        let members = Members { asserted_at: Some(T0 + 5), target: Some(target(n)), ..good(record, b"again") };
        let row = sign("supersedes", STATEMENT, s.acts, sub, &members);
        made.push(Made::with_payload(&act(label), row));
    }
    // The store's own draft of a `withdraws` of the eighth row, given its target's `sub`. The probe gives the draft
    // no payload: the four members are the store's, and p18 found them to be these.
    made.push(Made {
        id_line: "TRIAL sub act: the engine's own withdraws of h, given its target's sub: row id ".to_string(),
        payload_line: Some(format!(
            "TRIAL sub act: the engine's own withdraws of h: type withdraws, family {STATEMENT}, sub {:?}, payload ",
            ACTED_ON[7]
        )),
        row: sign("withdraws", STATEMENT, s.acts, ACTED_ON[7], &ending(target(7))),
    });
    made
}

#[test]
fn the_kept_lines_are_the_ones_read() {
    assert_eq!(KEPT.lines().count(), 360);
    let lines = of_p20();
    assert_eq!(lines.len(), 64);
    assert!(KEPT.lines().skip(360 - 64).all(|line| line.starts_with("TRIAL sub")), "they are the last 64");
    // 32 rows, and the payload's bytes of 14
    assert_eq!(lines.iter().filter(|line| line.contains(" row id ")).count(), 32);
    assert_eq!(lines.iter().filter(|line| line.contains(": payload ") || line.contains(", payload ")).count(), 14);
    // the four keys, each held to a literal copied from its line. The first is the key of p17, as p17's own line,
    // above those of p20, has it
    let s = signers();
    assert_eq!(s.vectors, "urn:ietf:params:oauth:ckt:sha-256:p6aBvGzGtH2Z_LvrtbjEm6YfmkpUqXVQ9dTZbFiP2zI");
    assert_eq!(s.vectors, after("TRIAL vector: the signer's iss, sub and author: "));
    assert_eq!(s.p02, "urn:ietf:params:oauth:ckt:sha-256:9bZ9YQgT2r7kZ6Q1GckbY0hUbqOJEv-F4iui-s5Pfjk");
    assert_eq!(s.p04, "urn:ietf:params:oauth:ckt:sha-256:9SQQnpflfLFNrxFhW-1jBgwTD9dhJL0HaSYZnEKRCPA");
    assert_eq!(s.acts, "urn:ietf:params:oauth:ckt:sha-256:FGrxkwWgncGB9MFvqh_shDqWPSD_0NFlQzfXGb4z_fw");
    // the instants the last lines state
    assert_eq!(
        after("TRIAL sub vector: every row above has asserted_at "),
        format!("{T0}, but the two that follow, which have {}", T0 + 1)
    );
    assert_eq!(
        after("TRIAL sub act: a plain row has asserted_at "),
        format!("{T0}, a withdraws and a recants {}, a supersedes {}", T0 + 3, T0 + 5)
    );
}

/// Each of the 32 rows, made again under the `sub` it was signed with, has the id the store printed. No row p20
/// printed is left out, and the door took every one.
#[test]
fn the_32_rows_have_the_ids_the_store_printed() {
    let made = rows();
    assert_eq!(made.len(), 32);
    let mut held_to: HashSet<String> = HashSet::new();
    for one in &made {
        let id = printed(&one.id_line);
        assert_eq!(id.len(), 64, "{}", one.id_line);
        assert_eq!(hex(&one.row.id), id, "{}", one.id_line);
        assert!(held_to.insert(id), "two rows are held to one id: {}", one.id_line);
        let said = after(&one.id_line);
        assert!(
            said.ends_with("; the door: Row; its state: Seated") || said.ends_with("; the door: Ok(\"Row\")"),
            "{}{said}",
            one.id_line
        );
    }
    let every: HashSet<String> = of_p20()
        .iter()
        .filter_map(|line| line.split_once(" row id "))
        .map(|(_, rest)| rest.chars().take_while(char::is_ascii_hexdigit).collect())
        .collect();
    assert_eq!(every.len(), 32);
    assert_eq!(held_to, every);
}

/// The payload of each of the 14 rows whose bytes p20 printed, made here, is those bytes: the six vectors, three of
/// them with `refs`; the seven acts signed by hand; and the store's own draft of a `withdraws`.
#[test]
fn the_14_payloads_have_the_bytes_the_store_printed() {
    let made = rows();
    let mut held_to = 0;
    for one in &made {
        let Some(line) = &one.payload_line else { continue };
        let bytes = printed(line);
        assert!(!bytes.is_empty() && bytes.len() == after(line).len(), "{line}");
        assert_eq!(hex(&one.row.bytes), bytes, "{line}");
        held_to += 1;
    }
    assert_eq!(held_to, 14);
    let kinds = |from: usize, to: usize| made[from..to].iter().filter(|one| one.payload_line.is_some()).count();
    assert_eq!((kinds(0, 6), kinds(6, 24), kinds(24, 31), kinds(31, 32)), (6, 0, 7, 1));
    assert_eq!(made[..6].iter().filter(|one| one.row.payload.get("refs").is_some()).count(), 3);
}

/// The id of each of the 14, taken from the payload bytes the trial printed: the id alone, with no payload made
/// here.
#[test]
fn fourteen_ids_from_the_printed_payloads() {
    let mut taken = 0;
    for one in rows() {
        let Some(line) = &one.payload_line else { continue };
        let payload = unhex(&printed(line)).expect("hex");
        let id = row_id(&one.row.row_type, &one.row.family, &one.row.sub, &one.row.signer, &payload);
        assert_eq!(hex(&id), printed(&one.id_line), "{line}");
        taken += 1;
    }
    assert_eq!(taken, 14);
}

/// One payload under two `subs` is two rows (4.2), and the store gives a row back under the `sub` it was signed with.
#[test]
fn one_payload_under_two_subs_is_two_rows() {
    let made = rows();
    let (as_signer, as_record) = (&made[6], &made[7]);
    assert_eq!(as_signer.id_line, "TRIAL sub: one payload, sub the signer: row id ");
    assert_eq!(as_record.id_line, "TRIAL sub: one payload, sub the record: row id ");
    assert_eq!(as_signer.row.bytes, as_record.row.bytes);
    assert_eq!((as_signer.row.sub.as_str(), as_record.row.sub.as_str()), (signers().vectors, "trial.sub.both"));
    assert_ne!(printed(&as_signer.id_line), printed(&as_record.id_line));
    assert_eq!(
        after("TRIAL sub: one payload, sub the record: load_row gives sub: "),
        format!("{:?}", as_record.row.sub)
    );
}

/// The `sub` each act is made under here is the one the store printed that it holds the row under, and so is its
/// type. The store concluded every one, whatever its `sub`.
#[test]
fn the_store_holds_each_act_under_the_sub_it_was_signed_with() {
    let made = rows();
    let acts = &made[24..31];
    assert_eq!(acts.len(), 7);
    for one in acts {
        let start = one.id_line.strip_suffix("row id ").expect("an act's line");
        assert_eq!(
            after(&format!("{start}held as type ")),
            format!("{}, sub {:?}, under [\"target\"]; concluded: Ok(true)", one.row.row_type, one.row.sub),
            "{start}"
        );
    }
    // the second and the fourth are ending rows under a `sub` that is not their target's, and the sixth is a
    // `supersedes` under one that is not its `record`: the store asks nothing of a study row's `sub`
    let signer = signers().acts;
    let subs: Vec<&str> = acts.iter().map(|one| one.row.sub.as_str()).collect();
    assert_eq!(
        subs,
        ["trial.act.a", signer, "trial.act.c", "trial.act.elsewhere", "trial.act.e", signer, "trial.act.other"]
    );
}
