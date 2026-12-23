//! The Kernel's door of a row and its read, written a second time from words.
//!
//! `design/briefs/NODE.md`, 4.6 and 4.7. The words are those of the registered entry, CC 3.1.12, and of the head of
//! CIRISKernel's `study.rs` at `kernel-v0.9.0`. Nothing of the Kernel's code is here. The test file holds both
//! functions to the Kernel's own cases, kept in `tests/fixtures/study.json`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::Hash;

/// What a row does: a plain row says something, and the other three act on a row they name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Plain,
    Supersedes,
    Recants,
    Withdraws,
}

impl Act {
    /// A `recants` or a `withdraws`: where it is its group's one head, the record is ended.
    pub fn ends(self) -> bool {
        matches!(self, Act::Recants | Act::Withdraws)
    }
}

/// The facts the door is asked of.
#[derive(Clone, Debug)]
pub struct DoorFacts<'a> {
    /// The decoder's word that the row is a `scores` row of its wire leaf.
    pub wire_ok: bool,
    pub dimension: &'a str,
    pub act: Act,
    /// The score in ones. None where the row has none.
    pub score: Option<i64>,
    /// The bytes of `record`. None where the row has none.
    pub record_len: Option<usize>,
    /// How many `evidence_refs` the row has.
    pub evidence: usize,
}

/// Whether a `dimension` is one of the four families, written as the family or as its wire leaf.
fn is_family(dimension: &str) -> bool {
    let family = dimension.strip_suffix(":v1").unwrap_or(dimension);
    matches!(family, "study:statement" | "study:comparison" | "study:link" | "study:use")
}

/// The door of a row: the first of the four refusals that holds, or nothing.
///
/// The family is read first, then the score, then the record, then the evidence. The score and the evidence are not
/// asked of a `recants` or a `withdraws`.
pub fn door(f: &DoorFacts) -> Option<&'static str> {
    if !f.wire_ok || !is_family(f.dimension) {
        return Some("study_row_family");
    }
    if !f.act.ends() && !matches!(f.score, Some(1 | -1)) {
        return Some("study_row_score");
    }
    if !matches!(f.record_len, Some(1..=128)) {
        return Some("study_row_record");
    }
    if !f.act.ends() && f.evidence == 0 {
        return Some("study_row_evidence");
    }
    None
}

/// A row the door let through, as the read takes it.
#[derive(Clone, Debug)]
pub struct StudyRow<I> {
    pub id: I,
    pub signer: String,
    pub dimension: String,
    pub record: String,
    pub act: Act,
    /// Every row it names, under any role.
    pub names: Vec<I>,
}

/// What the read says of one signer's record.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Answer<I> {
    /// One head: the signer's record.
    One(I),
    /// One head that is a `recants` or a `withdraws`: the record's end.
    Ended(I),
    /// Two heads or more, in the order of their ids.
    NoAnswer(Vec<I>),
}

/// A signer, a `dimension` and a `record`: what the rows of one group share.
pub type Key = (String, String, String);

/// The read: for each signer, `dimension` and `record`, one head, an end, or no answer.
///
/// It is given the rows presented and which of them are concluded, and reads the concluded ones alone: a row that
/// waits is in no group. Within a group a row replaces every row of the group that it has in its past, which is every
/// row reached from it by the rows that rows name. A row of another group may lie on that path. No instant decides.
pub fn read<I: Clone + Ord + Hash>(rows: &[StudyRow<I>], concluded: &HashSet<I>) -> BTreeMap<Key, Answer<I>> {
    let at: HashMap<&I, usize> = rows.iter().enumerate().map(|(n, r)| (&r.id, n)).collect();
    let mut groups: BTreeMap<Key, Vec<usize>> = BTreeMap::new();
    for (n, r) in rows.iter().enumerate() {
        if concluded.contains(&r.id) {
            groups.entry((r.signer.clone(), r.dimension.clone(), r.record.clone())).or_default().push(n);
        }
    }
    let mut answers = BTreeMap::new();
    for (key, group) in groups {
        let mut heads: Vec<usize> = if group.len() == 1 { group } else { heads_of(rows, &at, &group) };
        heads.sort_by(|a, b| rows[*a].id.cmp(&rows[*b].id));
        let answer = match heads.as_slice() {
            [one] if rows[*one].act.ends() => Answer::Ended(rows[*one].id.clone()),
            [one] => Answer::One(rows[*one].id.clone()),
            more => Answer::NoAnswer(more.iter().map(|n| rows[*n].id.clone()).collect()),
        };
        answers.insert(key, answer);
    }
    answers
}

/// The rows of a group that no other row of the group has in its past.
fn heads_of<I: Eq + Hash>(rows: &[StudyRow<I>], at: &HashMap<&I, usize>, group: &[usize]) -> Vec<usize> {
    let members: HashSet<usize> = group.iter().copied().collect();
    let mut replaced: HashSet<usize> = HashSet::new();
    for &from in group {
        let mut seen: HashSet<usize> = HashSet::new();
        let mut todo: Vec<usize> = vec![from];
        while let Some(n) = todo.pop() {
            for name in &rows[n].names {
                if let Some(&next) = at.get(name) {
                    if next != from && seen.insert(next) {
                        if members.contains(&next) {
                            replaced.insert(next);
                        }
                        todo.push(next);
                    }
                }
            }
        }
    }
    group.iter().copied().filter(|n| !replaced.contains(n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, signer: &str, act: Act, names: &[&str]) -> StudyRow<String> {
        StudyRow {
            id: id.to_string(),
            signer: signer.to_string(),
            dimension: "study:statement:v1".to_string(),
            record: "r".to_string(),
            act,
            names: names.iter().map(|n| n.to_string()).collect(),
        }
    }

    fn all(rows: &[StudyRow<String>]) -> HashSet<String> {
        rows.iter().map(|r| r.id.clone()).collect()
    }

    #[test]
    fn a_row_between_of_another_signer_puts_the_earlier_row_in_the_past() {
        let rows =
            [row("a", "s", Act::Plain, &[]), row("t", "other", Act::Plain, &["a"]), row("b", "s", Act::Plain, &["t"])];
        let got = read(&rows, &all(&rows));
        let key = ("s".to_string(), "study:statement:v1".to_string(), "r".to_string());
        assert_eq!(got.get(&key), Some(&Answer::One("b".to_string())));
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn a_row_that_is_not_concluded_is_in_no_group() {
        let rows = [row("a", "s", Act::Plain, &[]), row("b", "s", Act::Withdraws, &["a"])];
        let only_a: HashSet<String> = ["a".to_string()].into();
        let key = ("s".to_string(), "study:statement:v1".to_string(), "r".to_string());
        assert_eq!(read(&rows, &only_a).get(&key), Some(&Answer::One("a".to_string())));
        assert_eq!(read(&rows, &all(&rows)).get(&key), Some(&Answer::Ended("b".to_string())));
        assert!(read(&rows, &HashSet::new()).is_empty());
    }

    #[test]
    fn the_door_reads_the_family_first() {
        let good = DoorFacts {
            wire_ok: true,
            dimension: "study:use:v1",
            act: Act::Plain,
            score: Some(-1),
            record_len: Some(128),
            evidence: 1,
        };
        assert_eq!(door(&good), None);
        assert_eq!(
            door(&DoorFacts { dimension: "study:other:v1", score: None, ..good.clone() }),
            Some("study_row_family")
        );
        assert_eq!(door(&DoorFacts { score: Some(0), record_len: None, ..good.clone() }), Some("study_row_score"));
        assert_eq!(door(&DoorFacts { record_len: Some(129), evidence: 0, ..good.clone() }), Some("study_row_record"));
        assert_eq!(door(&DoorFacts { evidence: 0, ..good.clone() }), Some("study_row_evidence"));
        assert_eq!(door(&DoorFacts { act: Act::Recants, score: None, evidence: 0, ..good }), None);
    }
}
