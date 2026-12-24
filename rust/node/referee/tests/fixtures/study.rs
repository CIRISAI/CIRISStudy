//! The study record read (CC 3.1.12, on rc24; kernel 0.9.0). `models/causal_kernel/study.py`.
//!
//! Four families, `study:statement`, `study:comparison`, `study:link` and `study:use` (each a `scores` row, wire leaf
//! `study:{kind}:v1`), are read for each signer apart, by (`iss`, `dimension`, `record`): the rows of one signer on one such
//! key are a GROUP. Within a group a row replaces every row of the group that it has in its causal past (CC 2.7.7), and no
//! instant decides. The group's heads are the rows no other row of the group has in its past.
//!
//! - **One head** is the signer's record ([`Answer::One`]), or the record's end ([`Answer::Ended`]) where that head is a
//!   `recants` or a `withdraws` ([`Act`]); no row it replaced comes back.
//! - **Two heads or more** are the signer saying two things, and the signer has no record for that key until a row names
//!   both ([`Answer::NoAnswer`], the heads by id).
//! - **The same fold as the holon claims.** [`read`] calls [`crate::derived::claims`] over the rows of the four families,
//!   with the key (`dimension`, `record`); the group read is not written twice.
//! - A row of another signer is in no group but its own and never voids or replaces a record, whatever it names; it may lie on
//!   the path by which a row of the group has another in its past. A row that names a row of another group (another signer's, or
//!   the same signer's other record) changes nothing there, and is no refusal.
//! - A row waits for the rows it cites (CC 2.7.3) and for no blob: no function here takes a blob. A node's findings about a
//!   blob it holds ([`Finding`]) ride beside the row: [`Study::findings`] carries those of the head rows, and they change no
//!   answer and refuse no row.
//!
//! # The door of a row
//!
//! [`door`] decides, from facts the decoder gives through [`StudyRow`], the four refusals of a ROW: `study_row_family` (the
//! decoder's word that the row is a `scores` row of the wire leaf, and the dimension is one of the four families),
//! `study_row_score` (a score other than +1 or -1; not asked of a recants or a withdraws), `study_row_record` (`record` absent,
//! empty or over 128 bytes), `study_row_evidence` (no `evidence_refs`; not asked of a recants or a withdraws). The order is this
//! crate's. What stays the decoder's: that every digest is a `hash-digest` of bytes and never hex, that the first one is the
//! record's own, that one signature carries the row, and that it names no head. A caller holds no row for which `door` answers.
//!
//! The reference is `models/causal_kernel/study.py`, checked by `check_study.py`; `tests/study.rs` replays its fixture.

use crate::derived::{claims, Claim};
use crate::layers::Concluded;
use crate::Row;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The most bytes `record` holds.
pub const MAX_RECORD_BYTES: usize = 128;

/// What a row of a study family does to its group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// A statement, a comparison, a link or a use.
    Plain,
    /// A revision that is no correction.
    Supersedes,
    /// A correction: the group's one head ends the record.
    Recants,
    /// The signer has ceased to maintain the record: the group's one head ends it.
    Withdraws,
}

/// What a node found when it checked a blob it holds against the format: its own report beside the row, never a refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finding {
    /// `study_record_not_json`.
    RecordNotJson,
    /// `study_record_schema`.
    RecordSchema,
    /// `study_record_fails`.
    RecordFails,
    /// `study_blob_not_the_rows`.
    BlobNotTheRows,
}

impl Finding {
    /// The finding's token.
    pub fn as_str(&self) -> &'static str {
        match self {
            Finding::RecordNotJson => "study_record_not_json",
            Finding::RecordSchema => "study_record_schema",
            Finding::RecordFails => "study_record_fails",
            Finding::BlobNotTheRows => "study_blob_not_the_rows",
        }
    }
}

/// Why a row is refused at the door.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    /// `study_row_family`.
    Family,
    /// `study_row_score`.
    Score,
    /// `study_row_record`.
    Record,
    /// `study_row_evidence`.
    Evidence,
}

impl Door {
    /// The refusal's token.
    pub fn as_str(&self) -> &'static str {
        match self {
            Door::Family => "study_row_family",
            Door::Score => "study_row_score",
            Door::Record => "study_row_record",
            Door::Evidence => "study_row_evidence",
        }
    }
}

/// A row of a study family, as this module reads it. The caller has verified and decoded it.
pub trait StudyRow: Row {
    /// The row's `dimension`: the family, `study:statement`, `study:comparison`, `study:link` or `study:use`, with or
    /// without the leaf's `:v1`.
    fn dimension(&self) -> &str;
    /// The row's `record`: the record's id.
    fn record(&self) -> &str;
    /// What the row does. Default: [`Act::Plain`].
    fn act(&self) -> Act {
        Act::Plain
    }
    /// The decoder's word that the row is a `scores` row of the family's wire leaf. Default: true.
    fn wire_ok(&self) -> bool {
        true
    }
    /// The row's score, `None` where it states none.
    fn score(&self) -> Option<i64> {
        None
    }
    /// The byte length of `record`, `None` where it is absent.
    fn record_len(&self) -> Option<usize> {
        None
    }
    /// How many digests `evidence_refs` holds.
    fn evidence_count(&self) -> usize {
        0
    }
    /// What the caller's own check of the blob found. Default: none.
    fn findings(&self) -> &[Finding] {
        &[]
    }
}

fn is_family(d: &str) -> bool {
    let d = d.strip_suffix(":v1").unwrap_or(d);
    matches!(d, "study:statement" | "study:comparison" | "study:link" | "study:use")
}

/// The refusal of the row `r` at the door, or `None`: from facts only, never from a blob or a finding.
pub fn door<R: StudyRow>(r: &R) -> Option<Door> {
    if !(r.wire_ok() && is_family(r.dimension())) {
        return Some(Door::Family);
    }
    let acts = matches!(r.act(), Act::Plain | Act::Supersedes);
    if acts && !matches!(r.score(), Some(1) | Some(-1)) {
        return Some(Door::Score);
    }
    if !r.record_len().is_some_and(|n| (1..=MAX_RECORD_BYTES).contains(&n)) {
        return Some(Door::Record);
    }
    if acts && r.evidence_count() < 1 {
        return Some(Door::Evidence);
    }
    None
}

/// What one signer says for one (`dimension`, `record`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer<I> {
    /// The signer's record: the one head.
    One(I),
    /// The record is ended: the one head is a recants or a withdraws.
    Ended(I),
    /// Two heads or more (ascending by id): no record until a row names them all.
    NoAnswer(Vec<I>),
}

/// An answer and the findings of the head rows, each (row, finding) ascending by row then by token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Study<I> {
    /// The answer.
    pub answer: Answer<I>,
    /// What the caller's checks found on the heads' blobs; they change no answer.
    pub findings: Vec<(I, Finding)>,
}

/// Every group of the concluded rows of the four families (the caller presents the concluded set: a row that names a row not held,
/// or one that waits, is not concluded and is not read), by (signer, dimension, record). A row `door` refuses is not read.
pub fn read<R: StudyRow>(c: &Concluded<'_, R>) -> BTreeMap<(R::Key, String, String), Study<R::Id>> {
    let rows: Vec<usize> = c.cs().iter().copied().filter(|&i| door(c.g.row(i)).is_none()).collect();
    let got = claims(
        c,
        &rows,
        |r: &R| Some((r.dimension().to_string(), r.record().to_string())),
        |r: &R| matches!(r.act(), Act::Recants | Act::Withdraws),
    );
    got.into_iter()
        .map(|((signer, (dimension, record)), claim)| {
            let id = |i: usize| c.g.row(i).id().clone();
            let (answer, heads) = match claim {
                Claim::Stands(h) => (Answer::One(id(h)), alloc::vec![h]),
                Claim::Ended(h) => (Answer::Ended(id(h)), alloc::vec![h]),
                Claim::Split(hs) => (Answer::NoAnswer(hs.iter().map(|&h| id(h)).collect()), hs),
            };
            let mut findings: Vec<(R::Id, Finding)> =
                heads.iter().flat_map(|&h| c.g.row(h).findings().iter().map(move |f| (id(h), *f))).collect();
            findings.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.as_str().cmp(b.1.as_str())));
            ((signer, dimension, record), Study { answer, findings })
        })
        .collect()
}
