//! A row: its payload, its id, and the facts a store's reader gives of it.
//!
//! `design/briefs/NODE.md`, 4.2 for the payload and the id, and 4.6 for the facts. A row a script signs by hand has
//! the members `rust/node/pins/PINS_SHAPE.md` lists under "sign", and is written by the same rules. No signature is
//! made: the pins hold a row's id and its payload, and not its statement (4.12).

use crate::cbor::{encode, Value};
use crate::hash::{sha256, Hash};
use crate::kernel::{Act, DoorFacts};

/// A row's id.
pub type Id = Hash;

/// The four families of CC 3.1.12.
pub const FAMILIES: [&str; 4] = ["study:statement", "study:comparison", "study:link", "study:use"];
/// What a `dimension` ends with: a family and this is its wire leaf.
pub const LEAF: &str = ":v1";
/// A score of one, as a payload writes it.
pub const ONE: i128 = 1_000_000;

/// How a row names another row, as a store's reader gives it (4.6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// `refs.also.cites`
    Cites,
    /// `refs.prev`
    Prev,
    /// `refs.target`
    Target,
}

/// The members of a payload beside `author`. Each is written where it is there.
#[derive(Clone, Debug, Default)]
pub struct Members {
    pub spec: Option<String>,
    pub score: Option<i64>,
    pub record: Option<String>,
    pub dimension: Option<String>,
    pub asserted_at: Option<u64>,
    pub cohort_scope: Option<String>,
    /// The digests, in order.
    pub evidence_refs: Option<Vec<Hash>>,
    /// The rows cited, in any order. They are written in the bytewise order of their references' encodings.
    pub cites: Option<Vec<Id>>,
    pub prev: Option<Id>,
    pub target: Option<Id>,
}

/// A digest as a payload writes it: `[-16, 32 bytes]`.
pub fn digest_ref(digest: &Hash) -> Value {
    Value::Array(vec![Value::Nint(15), Value::Bytes(digest.to_vec())])
}

/// A row reference: `[2, [-16, 32 bytes]]`, the bytes a row's id.
pub fn row_ref(id: &Id) -> Value {
    Value::Array(vec![Value::Uint(2), digest_ref(id)])
}

/// The payload: one map with `author` and each member that is there. `refs` is there where the row cites, follows
/// or acts on a row, and has `also` with the one entry `cites`, `prev` and `target`, each where it is there.
pub fn payload(author: &str, m: &Members) -> Value {
    let mut entries: Vec<(Value, Value)> = vec![(Value::text("author"), Value::text(author))];
    let mut add = |name: &str, v: Option<Value>| {
        if let Some(v) = v {
            entries.push((Value::text(name), v));
        }
    };
    add("spec", m.spec.as_deref().map(Value::text));
    add("score", m.score.map(Value::int));
    add("record", m.record.as_deref().map(Value::text));
    add("dimension", m.dimension.as_deref().map(Value::text));
    add("asserted_at", m.asserted_at.map(Value::Uint));
    add("cohort_scope", m.cohort_scope.as_deref().map(Value::text));
    add(
        "evidence_refs",
        m.evidence_refs.as_ref().map(|digests| Value::Array(digests.iter().map(digest_ref).collect())),
    );
    let mut refs: Vec<(Value, Value)> = Vec::new();
    if let Some(cites) = &m.cites {
        let mut set: Vec<Value> = cites.iter().map(row_ref).collect();
        set.sort_by_cached_key(encode);
        refs.push((Value::text("also"), Value::map([("cites", Value::Array(set))])));
    }
    if let Some(prev) = &m.prev {
        refs.push((Value::text("prev"), row_ref(prev)));
    }
    if let Some(target) = &m.target {
        refs.push((Value::text("target"), row_ref(target)));
    }
    if !refs.is_empty() {
        add("refs", Some(Value::Map(refs)));
    }
    Value::Map(entries)
}

/// A row's id: the SHA-256 of the encoding of `["CEG-row/2", row type, family, sub, author, payload]`, the payload
/// as a byte string.
pub fn row_id(row_type: &str, family: &str, sub: &str, author: &str, payload: &[u8]) -> Id {
    // 4.2: a row a script signs by hand with another type has that type where `scores` is written.
    let named = Value::Array(vec![
        Value::text("CEG-row/2"),
        Value::text(row_type),
        Value::text(family),
        Value::text(sub),
        Value::text(author),
        Value::Bytes(payload.to_vec()),
    ]);
    sha256(&encode(&named))
}

/// A signed statement, as far as the referee holds one.
#[derive(Clone, Debug)]
pub struct Row {
    pub id: Id,
    pub row_type: String,
    pub family: String,
    /// The signer's `iss`, which is also the row's `sub` and its `author`.
    pub signer: String,
    pub payload: Value,
    /// The payload's encoding.
    pub bytes: Vec<u8>,
    /// The rows it names, each with its role: those it cites in the order written, then `prev`, then `target`.
    pub names: Vec<(Role, Id)>,
}

/// A row drafted for a key and signed: the row type, the family, and the members of its payload. `kid`, `iss` and
/// `sub` are the key's, and `author` is its `iss`.
pub fn sign(row_type: &str, family: &str, iss: &str, m: &Members) -> Row {
    let payload = payload(iss, m);
    let bytes = encode(&payload);
    let mut cites: Vec<Id> = m.cites.clone().unwrap_or_default();
    cites.sort();
    let mut names: Vec<(Role, Id)> = cites.into_iter().map(|id| (Role::Cites, id)).collect();
    names.extend(m.prev.map(|id| (Role::Prev, id)));
    names.extend(m.target.map(|id| (Role::Target, id)));
    Row {
        id: row_id(row_type, family, iss, iss, &bytes),
        row_type: row_type.to_string(),
        family: family.to_string(),
        signer: iss.to_string(),
        payload,
        bytes,
        names,
    }
}

/// A line's family: its `dimension` without the `:v1` it ends with, or as it is where it does not end so.
pub fn family_of(dimension: &str) -> &str {
    dimension.strip_suffix(LEAF).unwrap_or(dimension)
}

impl Row {
    /// A member of the payload that is a text.
    pub fn text_of(&self, name: &str) -> Option<&str> {
        self.payload.get(name).and_then(Value::as_text)
    }

    /// The digests of the payload's `evidence_refs`, in order.
    pub fn digests(&self) -> Vec<Hash> {
        let entries = self.payload.get("evidence_refs").and_then(Value::as_array).unwrap_or(&[]);
        entries
            .iter()
            .filter_map(|entry| match entry.as_array() {
                Some([Value::Nint(15), Value::Bytes(b)]) => b.as_slice().try_into().ok(),
                _ => None,
            })
            .collect()
    }

    /// The rows it names under one role.
    pub fn named(&self, role: Role) -> impl Iterator<Item = &Id> {
        self.names.iter().filter(move |(r, _)| *r == role).map(|(_, id)| id)
    }
}

/// What 4.6 says of a held row, from the row alone. Its `record` is not here: an ending row takes it from the row it
/// names.
#[derive(Clone, Debug)]
pub struct Facts {
    /// `scores` is plain, and `supersedes`, `recants` and `withdraws` are themselves. None for any other type: the
    /// wire is then not in order.
    pub act: Option<Act>,
    /// The family and `:v1`.
    pub dimension: String,
    /// The family is one of the four, and for a plain row or a `supersedes` the payload's `dimension` is the family
    /// and `:v1`.
    pub wire_ok: bool,
    /// The payload's `score` divided by 1,000,000 where that is exact, and otherwise 0. None where it is absent.
    pub score: Option<i64>,
    /// The entries of the payload's `evidence_refs`, or 0.
    pub evidence: usize,
    /// The payload's `cohort_scope` where it is a text.
    pub scope: Option<String>,
}

pub fn facts(row: &Row) -> Facts {
    facts_from(&row.row_type, &row.family, &row.payload)
}

/// The same facts from a row type, a family and a payload: a round asks the Kernel's door of the facts a row would
/// have before the row is signed (4.4, step 4 of a pass).
pub fn facts_from(row_type: &str, family: &str, payload: &Value) -> Facts {
    let text_of = |name: &str| payload.get(name).and_then(Value::as_text);
    let act = match row_type {
        "scores" => Some(Act::Plain),
        "supersedes" => Some(Act::Supersedes),
        "recants" => Some(Act::Recants),
        "withdraws" => Some(Act::Withdraws),
        _ => None,
    };
    let dimension = format!("{family}{LEAF}");
    let said = matches!(act, Some(Act::Recants | Act::Withdraws)) || text_of("dimension") == Some(dimension.as_str());
    let wire_ok = act.is_some() && FAMILIES.contains(&family) && said;
    // CHOICE: a `score` that is there and is no integer is 0, as one that a million does not divide is. No script
    // signs such a row.
    let score = payload.get("score").map(|v| match v.as_int() {
        Some(n) if n % ONE == 0 => i64::try_from(n / ONE).unwrap_or(0),
        _ => 0,
    });
    let evidence = payload.get("evidence_refs").and_then(Value::as_array).map_or(0, <[Value]>::len);
    let scope = text_of("cohort_scope").map(str::to_string);
    Facts { act, dimension, wire_ok, score, evidence, scope }
}

impl Facts {
    /// The facts the Kernel's door is asked of, with the row's `record`.
    pub fn for_door<'a>(&'a self, record: Option<&str>) -> DoorFacts<'a> {
        DoorFacts {
            wire_ok: self.wire_ok,
            dimension: &self.dimension,
            // a type that is no act has a wire that is not in order, and the door reads nothing more of it
            act: self.act.unwrap_or(Act::Plain),
            score: self.score,
            record_len: record.map(str::len),
            evidence: self.evidence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::door;

    fn full() -> Members {
        Members {
            spec: Some("ciris/study/0".into()),
            score: Some(1_000_000),
            record: Some("a.b".into()),
            dimension: Some("study:statement:v1".into()),
            asserted_at: Some(7),
            cohort_scope: Some("self".into()),
            evidence_refs: Some(vec![[1; 32]]),
            ..Members::default()
        }
    }

    #[test]
    fn the_members_are_in_the_order_of_the_table() {
        let m = Members { cites: Some(vec![[9; 32], [3; 32]]), prev: Some([5; 32]), ..full() };
        let Value::Map(entries) = payload("x", &m) else { panic!("a map") };
        let mut written: Vec<(Vec<u8>, &str)> =
            entries.iter().map(|(k, _)| (encode(k), k.as_text().unwrap_or_default())).collect();
        written.sort();
        let names: Vec<&str> = written.iter().map(|(_, name)| *name).collect();
        let table =
            ["refs", "spec", "score", "author", "record", "dimension", "asserted_at", "cohort_scope", "evidence_refs"];
        assert_eq!(names, table);
        let row = sign("scores", "study:statement", "x", &m);
        assert_eq!(row.names, [(Role::Cites, [3; 32]), (Role::Cites, [9; 32]), (Role::Prev, [5; 32])]);
        let refs = row.payload.get("refs").expect("refs");
        let cites = refs.get("also").and_then(|also| also.get("cites")).and_then(Value::as_array).expect("cites");
        assert_eq!(cites, [row_ref(&[3; 32]), row_ref(&[9; 32])]);
        assert_eq!(row.digests(), [[1; 32]]);
    }

    #[test]
    fn refs_is_left_out_where_nothing_is_named() {
        assert!(payload("x", &full()).get("refs").is_none());
        let target = Members { target: Some([2; 32]), ..Members::default() };
        let Value::Map(entries) = payload("x", &target) else { panic!("a map") };
        assert_eq!(entries.len(), 2, "author and refs");
    }

    #[test]
    fn the_facts_of_a_row() {
        let row = sign("scores", "study:statement", "x", &full());
        let f = facts(&row);
        assert_eq!((f.act, f.wire_ok, f.score, f.evidence), (Some(Act::Plain), true, Some(1), 1));
        assert_eq!((f.dimension.as_str(), f.scope.as_deref()), ("study:statement:v1", Some("self")));
        assert_eq!(door(&f.for_door(Some("a.b"))), None);

        let one = facts(&sign("scores", "study:statement", "x", &Members { score: Some(1), ..full() }));
        assert_eq!(one.score, Some(0), "a score of 1 where a million is meant");
        let none = facts(&sign("scores", "study:statement", "x", &Members { score: None, ..full() }));
        assert_eq!(none.score, None);
        let minus = facts(&sign("scores", "study:statement", "x", &Members { score: Some(-1_000_000), ..full() }));
        assert_eq!(minus.score, Some(-1));

        let leaf = Members { dimension: Some("study:statement".into()), ..full() };
        assert!(!facts(&sign("scores", "study:statement", "x", &leaf)).wire_ok);
        assert!(!facts(&sign("scores", "study:other", "x", &full())).wire_ok);
        assert!(!facts(&sign("endorses", "study:statement", "x", &full())).wire_ok);
        let ends = Members { target: Some([2; 32]), cohort_scope: Some("self".into()), ..Members::default() };
        let f = facts(&sign("withdraws", "study:statement", "x", &ends));
        assert!(f.wire_ok && f.score.is_none() && f.evidence == 0);
        assert_eq!(door(&f.for_door(Some("a.b"))), None);
        assert_eq!(door(&f.for_door(None)), Some("study_row_record"));
    }

    #[test]
    fn a_family_is_a_dimension_without_its_leaf() {
        assert_eq!(family_of("study:link:v1"), "study:link");
        assert_eq!(family_of("study:link"), "study:link");
        assert_eq!(family_of("study:other:v1"), "study:other");
    }
}
