//! The referee's payload and row id, held to nine row ids the trial printed: `design/briefs/NODE.md`, 4.12.
//!
//! The trial is `design/briefs/node_trial/study_trial.rs`, run inside CIRISPersist at `v63.4.1`, and the lines it
//! printed are kept beside it. Six of the nine ids are those of probe p17, which printed each payload's bytes too.
//! Three are made again from the inputs of probes p02 and p04, which printed the ids alone. Each id is written here,
//! and each is looked for in the kept lines, so that this file can be held to them.

use study_node_referee::hash::{hash_of, hex, sha256, unhex};
use study_node_referee::rows::{row_id, sign, Members, Row};

/// The 274 lines the trial printed at `v63.4.1`.
const KEPT: &str = include_str!("../../../../design/briefs/node_trial/at_v63.4.1.txt");

/// The trial's fixed instant.
const T0: u64 = 1_790_000_000_000;
const STATEMENT: &str = "study:statement";
const LINK: &str = "study:link";

/// The six ids of p17, in the order printed, each with the name its two lines begin with.
const VECTORS: [(&str, &str, &str); 6] = [
    ("trial.vector.a", STATEMENT, "9cd501fc9bec8c268ea9331c7108f589e43e31ffe0df785f342f92eb741ef6b4"),
    ("trial.vector.b", STATEMENT, "bba426c291e24b97725fe9dc9c9f9257d61244e00c48c186a25b770ff6a216dd"),
    ("trial.vector.c", STATEMENT, "0bcb2fcc2d384d59943cae98053a4721911e9757480ff7aa35c3805e3b5aee65"),
    ("trial.vector.d", LINK, "dd4809f42da1f0cfaa4d4f8678bf5f9a94ce437f214a8d4e17af7a0cd8db7f5d"),
    (
        "trial.vector.a, the row that follows and cites one",
        STATEMENT,
        "40b9811b2c052e4cb4caf82546335ac55b6c52ba28abb063844367e2cbe145e9",
    ),
    (
        "trial.vector.b, the row that follows and cites nothing",
        STATEMENT,
        "0243957efdd77c362d1a20ed49530ecf1f678551b12dbd632e6ca289ddbe240f",
    ),
];

/// What a kept line of p17 says after its name and family: the payload's hex, or the row id's.
fn printed(name: &str, family: &str, what: &str) -> String {
    let start = format!("TRIAL vector: {name}, {family}: {what} ");
    let mut found = KEPT.lines().filter_map(|line| line.strip_prefix(start.as_str()));
    let rest = found.next().unwrap_or_else(|| panic!("no kept line starts with {start:?}"));
    assert!(found.next().is_none(), "two kept lines start with {start:?}");
    rest.chars().take_while(char::is_ascii_hexdigit).collect()
}

/// The key p17 signed with: its `iss`, which is also each row's `sub` and `author`.
fn vector_iss() -> &'static str {
    let start = "TRIAL vector: the signer's iss, sub and author: ";
    KEPT.lines().find_map(|line| line.strip_prefix(start)).expect("the line that names the key")
}

/// A statement's row as the trial's `good` makes one, with what a probe changes.
fn members(dimension: &str, record: &str, score: i64, blobs: &[&[u8]], at: u64, scope: &str) -> Members {
    Members {
        spec: Some("ciris/study/0".into()),
        score: Some(score),
        record: Some(record.into()),
        dimension: Some(format!("{dimension}:v1")),
        asserted_at: Some(at),
        cohort_scope: Some(scope.into()),
        evidence_refs: Some(blobs.iter().map(|b| sha256(b)).collect()),
        ..Members::default()
    }
}

/// The six rows of p17, made from the words of 4.2 and the inputs the probe's last two lines state.
fn vectors() -> Vec<Row> {
    let iss = vector_iss();
    let plain = |record: &str, blob: &[u8]| {
        sign("scores", STATEMENT, iss, &members(STATEMENT, record, 1_000_000, &[blob], T0, "self"))
    };
    let (a, b, c) = (plain("trial.vector.a", b"a"), plain("trial.vector.b", b"b"), plain("trial.vector.c", b"c"));
    let mut d = members(LINK, "trial.vector.d", -1_000_000, &[b"d1", b"d2"], T0, "self");
    d.cites = Some(vec![a.id, b.id, c.id]);
    let mut follows = members(STATEMENT, "trial.vector.a", 1_000_000, &[b"a2"], T0 + 1, "self");
    follows.cites = Some(vec![b.id]);
    follows.prev = Some(a.id);
    let mut alone = members(STATEMENT, "trial.vector.b", 1_000_000, &[b"b2"], T0 + 1, "self");
    alone.prev = Some(b.id);
    let (d, follows, alone) = (
        sign("scores", LINK, iss, &d),
        sign("scores", STATEMENT, iss, &follows),
        sign("scores", STATEMENT, iss, &alone),
    );
    vec![a, b, c, d, follows, alone]
}

#[test]
fn the_kept_lines_are_the_ones_read() {
    assert_eq!(KEPT.lines().count(), 274);
    assert_eq!(KEPT.lines().filter(|line| line.starts_with("TRIAL vector")).count(), 15);
    assert_eq!(vector_iss(), "urn:ietf:params:oauth:ckt:sha-256:p6aBvGzGtH2Z_LvrtbjEm6YfmkpUqXVQ9dTZbFiP2zI");
    for (name, family, id) in VECTORS {
        assert_eq!(printed(name, family, "row id"), id, "{name}");
    }
}

/// The id of each of the six, taken from the payload bytes the trial printed: the id alone, with no payload made
/// here.
#[test]
fn six_ids_from_the_printed_payloads() {
    let iss = vector_iss();
    for (name, family, id) in VECTORS {
        let payload = unhex(&printed(name, family, "payload")).expect("hex");
        assert_eq!(hex(&row_id("scores", family, iss, iss, &payload)), id, "{name}");
    }
}

/// The payload of each of the six, made here, is the printed bytes, and so is its id. The fourth has a score of
/// -1,000,000, two digests and three cites in order; the fifth has `also` and `prev`; the sixth has `prev` alone.
#[test]
fn six_payloads_made_again() {
    for (row, (name, family, id)) in vectors().iter().zip(VECTORS) {
        assert_eq!(hex(&row.bytes), printed(name, family, "payload"), "the payload of {name}");
        assert_eq!(hex(&row.id), id, "the id of {name}");
        assert_eq!(Some(row.id), hash_of(id));
    }
}

/// p02: a person's key, made from the byte 11, signs `trial.one` at `self` (`study_trial.rs`, lines 198 to 201). The
/// kept line 12 gives the signer, and line 9 the row's id.
#[test]
fn the_row_of_p02() {
    let iss = "urn:ietf:params:oauth:ckt:sha-256:9bZ9YQgT2r7kZ6Q1GckbY0hUbqOJEv-F4iui-s5Pfjk";
    let id = "326e5895cfccfdbee342cfba897660bb51234f60db460132958f7cb8633a34b1";
    let kept: Vec<&str> = KEPT.lines().collect();
    assert_eq!(kept[8], format!("TRIAL person, self: its state: Seated {{ row_id: \"{id}\" }}"));
    assert!(kept[11].contains(&format!("signer: \"{iss}\"")) && kept[11].contains(&format!("sub: \"{iss}\"")));
    let blob: &[u8] = br#"{"spec":"ciris/study/0","type":"statement","id":"trial.one"}"#;
    let row = sign("scores", STATEMENT, iss, &members(STATEMENT, "trial.one", 1_000_000, &[blob], T0, "self"));
    assert_eq!(hex(&row.id), id);
}

/// p04: a person's key, made from the byte 13, signs `trial.place1` at `self` and `trial.place2` at `federation`
/// (`study_trial.rs`, lines 258 to 265). The kept line 33 gives the signer, and lines 32 and 36 the two ids.
#[test]
fn the_two_rows_of_p04() {
    let iss = "urn:ietf:params:oauth:ckt:sha-256:9SQQnpflfLFNrxFhW-1jBgwTD9dhJL0HaSYZnEKRCPA";
    let at_self = "da11d03e5d99898ac155ce29141fa028b6c4f8fe07efdc62c7ac16aaf5972527";
    let at_federation = "b2c85c9d448a8a9c82ef7e700c9a02b7c06476f2f58140b389020ebb4cc96578";
    let kept: Vec<&str> = KEPT.lines().collect();
    assert_eq!(kept[31], format!("TRIAL placed at Some(\"self\"): its state: Seated {{ row_id: \"{at_self}\" }}"));
    assert_eq!(
        kept[32],
        format!("TRIAL placed at Some(\"self\"): placement_of = Placed(SelfCollective, Keys({{\"{iss}\"}}))")
    );
    assert_eq!(
        kept[35],
        format!("TRIAL placed at Some(\"federation\"): its state: Seated {{ row_id: \"{at_federation}\" }}")
    );
    for (n, scope, id) in [(1, "self", at_self), (2, "federation", at_federation)] {
        let (record, blob) = (format!("trial.place{n}"), format!("blob {n}"));
        let m = members(STATEMENT, &record, 1_000_000, &[blob.as_bytes()], T0, scope);
        assert_eq!(hex(&sign("scores", STATEMENT, iss, &m).id), id, "{record}");
    }
}
