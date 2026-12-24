//! A row: its payload, its id, and the facts a store's reader gives of it.
//!
//! `design/briefs/NODE.md`, 4.2 for the payload and the id, and 4.6 for the facts. A row a script signs by hand has
//! the members `rust/node/pins/PINS_SHAPE.md` lists under "sign", and is written by the same rules. No signature is
//! made: the pins hold a row's id and its payload, and not its statement (4.12).
//!
//! A row's `sub` is the id of its record (CC 2.6.1.4), and since the mend of 2026-12-23 (4.14) it is no longer the
//! signer. A row the module signs for a line has the line's `record` for it, and a row a script signs by hand has
//! the `sub` the script gives. The `sub` is no member of the payload. It is in what a row's id is the digest of, so
//! one payload under two `subs` is two rows.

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
    /// The entries of `evidence_refs` as items, for a row in which a script gives one in another form
    /// (`rust/node/pins-words/PINS_SHAPE.md`). Where this is there, it is what is written, and `evidence_refs` is
    /// not read.
    pub evidence_items: Option<Vec<Value>>,
    /// The rows cited, in any order. They are written in the bytewise order of their references' encodings.
    pub cites: Option<Vec<Id>>,
    pub prev: Option<Id>,
    pub target: Option<Id>,
}

/// A digest as a payload writes it: `[-16, 32 bytes]`.
pub fn digest_ref(digest: &Hash) -> Value {
    Value::Array(vec![Value::Nint(15), Value::Bytes(digest.to_vec())])
}

/// The digest of one entry of `evidence_refs`, where the entry is `[-16, 32 bytes]`. None for an entry of any other
/// form (`design/briefs/WORDS.md`, 4.7).
///
/// CHOICE: an item a script gives as its bytes has that form where the bytes are the form's one deterministic
/// encoding: 0x82, 0x2f, 0x58, 0x20 and the 32 bytes. The same array encoded another way, with a longer head, is read
/// here as another form. Nothing decodes CBOR in this crate, so whether a node would read it so is not known here. No
/// script of the pins gives an item as its bytes.
pub fn digest_of(entry: &Value) -> Option<Hash> {
    match entry {
        Value::Array(items) => match items.as_slice() {
            [Value::Nint(15), Value::Bytes(b)] => b.as_slice().try_into().ok(),
            _ => None,
        },
        Value::Raw(bytes) => match bytes.as_slice() {
            [0x82, 0x2f, 0x58, 0x20, digest @ ..] => digest.try_into().ok(),
            _ => None,
        },
        _ => None,
    }
}

/// The entries of a payload's `evidence_refs`, one by one and in order: each entry's digest, or none where the entry
/// has another form. A payload with no such member, or one that is no array, has no entry.
pub fn entries_of(payload: &Value) -> Vec<Option<Hash>> {
    payload.get("evidence_refs").and_then(Value::as_array).unwrap_or(&[]).iter().map(digest_of).collect()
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
    let evidence = match (&m.evidence_items, &m.evidence_refs) {
        (Some(items), _) => Some(Value::Array(items.clone())),
        (None, Some(digests)) => Some(Value::Array(digests.iter().map(digest_ref).collect())),
        (None, None) => None,
    };
    add("evidence_refs", evidence);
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
    // 4.2: a row a script signs by hand with another type has that type where `scores` is written, and the `sub`
    // the script gives it.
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
    /// The signer's `iss`, which is also the payload's `author`.
    pub signer: String,
    /// The `sub` the row was signed under. A store's reader gives it back as it was given (4.6).
    pub sub: String,
    pub payload: Value,
    /// The payload's encoding.
    pub bytes: Vec<u8>,
    /// The rows it names, each with its role: those it cites in the order written, then `prev`, then `target`.
    pub names: Vec<(Role, Id)>,
}

/// A row drafted for a key and signed: the row type, the family, the `sub`, and the members of its payload. `kid`
/// and `iss` are the key's, and `author` is its `iss`. The `sub` is the one given: the line's `record` for a row the
/// module signs (4.2), and what the script gives for a row signed by hand.
pub fn sign(row_type: &str, family: &str, iss: &str, sub: &str, m: &Members) -> Row {
    let payload = payload(iss, m);
    let bytes = encode(&payload);
    let mut cites: Vec<Id> = m.cites.clone().unwrap_or_default();
    cites.sort();
    let mut names: Vec<(Role, Id)> = cites.into_iter().map(|id| (Role::Cites, id)).collect();
    names.extend(m.prev.map(|id| (Role::Prev, id)));
    names.extend(m.target.map(|id| (Role::Target, id)));
    Row {
        id: row_id(row_type, family, sub, iss, &bytes),
        row_type: row_type.to_string(),
        family: family.to_string(),
        signer: iss.to_string(),
        sub: sub.to_string(),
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

    /// The digests of the payload's `evidence_refs`, in order: what the routes of brief 2 give.
    ///
    /// CHOICE: where one entry has another form than `[-16, 32 bytes]`, this gives no digest at all. Brief 2 says
    /// "every digest in order" and no more. `design/briefs/WORDS.md`, 4.8, says of the module's function that it
    /// "gives nothing for a payload in which one entry has another form", and that is followed here. The other
    /// reading gives the entries that have the form and passes over the rest, as this function did before brief 3.
    /// No script signs such a row: the node's door takes none (`rust/node/pins-words/PINS_SHAPE.md`), so no pin
    /// shows either reading. `words.jsonl` reads the entries one by one ([`entries_of`]).
    pub fn digests(&self) -> Vec<Hash> {
        entries_of(&self.payload).into_iter().collect::<Option<Vec<Hash>>>().unwrap_or_default()
    }

    /// The rows it names under one role.
    pub fn named(&self, role: Role) -> impl Iterator<Item = &Id> {
        self.names.iter().filter(move |(r, _)| *r == role).map(|(_, id)| id)
    }
}

/// What 4.6 says of a held row. Every fact is from the row alone: its type, its family, its `sub` and its payload.
/// None is taken from another row.
#[derive(Clone, Debug)]
pub struct Facts {
    /// `scores` is plain, and `supersedes`, `recants` and `withdraws` are themselves. None for any other type: the
    /// wire is then not in order.
    pub act: Option<Act>,
    /// The family and `:v1`.
    pub dimension: String,
    /// For a plain row or a `supersedes`, the payload's `record` where it is a text, and otherwise none. For a
    /// `recants` or a `withdraws`, the row's `sub`, whatever text it is, an empty one too: such a row always has a
    /// `record`, and nothing is taken from the row it names.
    pub record: Option<String>,
    /// The family is one of the four; and for a plain row or a `supersedes`, the payload's `dimension` is the family
    /// and `:v1`, and where the payload's `record` is a text the row's `sub` is that text.
    pub wire_ok: bool,
    /// The payload's `score` divided by 1,000,000 where that is exact, and otherwise 0. None where it is absent.
    pub score: Option<i64>,
    /// The entries of the payload's `evidence_refs`, or 0.
    pub evidence: usize,
    /// The payload's `cohort_scope` where it is a text.
    pub scope: Option<String>,
}

pub fn facts(row: &Row) -> Facts {
    facts_from(&row.row_type, &row.family, &row.sub, &row.payload)
}

/// The same facts from a row type, a family, a `sub` and a payload: a round asks the Kernel's door of the facts a
/// row would have before the row is signed (4.4, step 4 of a pass).
pub fn facts_from(row_type: &str, family: &str, sub: &str, payload: &Value) -> Facts {
    let text_of = |name: &str| payload.get(name).and_then(Value::as_text);
    let act = match row_type {
        "scores" => Some(Act::Plain),
        "supersedes" => Some(Act::Supersedes),
        "recants" => Some(Act::Recants),
        "withdraws" => Some(Act::Withdraws),
        _ => None,
    };
    let dimension = format!("{family}{LEAF}");
    let ends = act.is_some_and(Act::ends);
    let record = if ends {
        // the row's `sub`, whatever text it is. A `record` of its own in the payload is not read: the node's door
        // refuses an ending row that has one (4.6), and no script signs one.
        Some(sub.to_string())
    } else {
        // CHOICE: 4.6 gives the `record` of a row of each of the four types, and says nothing of a row of another
        // type. Such a row is read here as a plain row is: the payload's `record` where it is a text. So it was
        // before the mend, and 4.14 lists no change to it. The other reading gives such a row no `record`: a line
        // whose record it carries, under the node's own key, would then be signed and not reported unsettled, and
        // `gone` would not list it. Its wire is not in order under either, so it is never read. The one such row a
        // script signs is a loose key's, and no pin shows its `record`.
        text_of("record").map(str::to_string)
    };
    // For a plain row or a `supersedes`: the payload says its family, and where it says a record, the row is signed
    // under that record's id (CC 2.6.1.4). Where the payload's `record` is no text, nothing is asked of the `sub`.
    let said = text_of("dimension") == Some(dimension.as_str()) && text_of("record").is_none_or(|said| said == sub);
    let wire_ok = act.is_some() && FAMILIES.contains(&family) && (ends || said);
    // CHOICE: a `score` that is there and is no integer is 0, as one that a million does not divide is. No script
    // signs such a row.
    let score = payload.get("score").map(|v| match v.as_int() {
        Some(n) if n % ONE == 0 => i64::try_from(n / ONE).unwrap_or(0),
        _ => 0,
    });
    let evidence = payload.get("evidence_refs").and_then(Value::as_array).map_or(0, <[Value]>::len);
    let scope = text_of("cohort_scope").map(str::to_string);
    Facts { act, dimension, record, wire_ok, score, evidence, scope }
}

impl Facts {
    /// The facts the Kernel's door is asked of. The length of `record` is its bytes, or none where there is none.
    pub fn for_door(&self) -> DoorFacts<'_> {
        DoorFacts {
            wire_ok: self.wire_ok,
            dimension: &self.dimension,
            // a type that is no act has a wire that is not in order, and the door reads nothing more of it
            act: self.act.unwrap_or(Act::Plain),
            score: self.score,
            record_len: self.record.as_deref().map(str::len),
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
        let row = sign("scores", "study:statement", "x", "a.b", &m);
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

    /// A statement signed under its own record's id, with what a case changes.
    fn stated(m: &Members) -> Facts {
        facts(&sign("scores", "study:statement", "x", "a.b", m))
    }

    #[test]
    fn the_facts_of_a_row() {
        let f = stated(&full());
        assert_eq!((f.act, f.wire_ok, f.score, f.evidence), (Some(Act::Plain), true, Some(1), 1));
        assert_eq!((f.dimension.as_str(), f.scope.as_deref()), ("study:statement:v1", Some("self")));
        assert_eq!(f.record.as_deref(), Some("a.b"));
        assert_eq!(door(&f.for_door()), None);

        let one = stated(&Members { score: Some(1), ..full() });
        assert_eq!(one.score, Some(0), "a score of 1 where a million is meant");
        let none = stated(&Members { score: None, ..full() });
        assert_eq!(none.score, None);
        let minus = stated(&Members { score: Some(-1_000_000), ..full() });
        assert_eq!(minus.score, Some(-1));

        let leaf = Members { dimension: Some("study:statement".into()), ..full() };
        assert!(!stated(&leaf).wire_ok);
        assert!(!facts(&sign("scores", "study:other", "x", "a.b", &full())).wire_ok);
        // a type that is none of the four: the wire is not in order, and its `record` is read as a plain row's is
        let other = facts(&sign("endorses", "study:statement", "x", "a.b", &full()));
        assert!(!other.wire_ok && other.act.is_none());
        assert_eq!(other.record.as_deref(), Some("a.b"));
        assert_eq!(door(&other.for_door()), Some("study_row_family"));
    }

    #[test]
    fn the_sub_is_in_the_id_and_not_in_the_payload() {
        let under_record = sign("scores", "study:statement", "x", "a.b", &full());
        let under_signer = sign("scores", "study:statement", "x", "x", &full());
        assert_eq!(under_record.bytes, under_signer.bytes, "one payload");
        assert_ne!(under_record.id, under_signer.id, "two rows");
        assert_eq!((under_record.sub.as_str(), under_signer.sub.as_str()), ("a.b", "x"));
        assert_eq!((under_record.signer.as_str(), under_signer.signer.as_str()), ("x", "x"));
        assert_eq!(under_record.id, row_id("scores", "study:statement", "a.b", "x", &under_record.bytes));
        assert_eq!(under_signer.id, row_id("scores", "study:statement", "x", "x", &under_record.bytes));
        assert_eq!(under_record.text_of("author"), Some("x"));
        assert!(under_record.payload.get("sub").is_none());
    }

    #[test]
    fn a_plain_row_and_a_supersedes_are_in_order_only_under_their_record() {
        for row_type in ["scores", "supersedes"] {
            let m = Members { target: (row_type == "supersedes").then_some([2; 32]), ..full() };
            let own = facts(&sign(row_type, "study:statement", "x", "a.b", &m));
            assert!(own.wire_ok, "{row_type}");
            assert_eq!(door(&own.for_door()), None, "{row_type}");
            // the signer's name, another record's id, an empty text, and the record with a byte more
            for sub in ["x", "a.c", "", "a.b "] {
                let f = facts(&sign(row_type, "study:statement", "x", sub, &m));
                assert!(!f.wire_ok, "{row_type} under {sub:?}");
                assert_eq!(f.record.as_deref(), Some("a.b"), "the record stays the payload's");
                assert_eq!(door(&f.for_door()), Some("study_row_family"), "{row_type} under {sub:?}");
            }
            // where the payload's `record` is no text, nothing is asked of the `sub`
            let none = Members { record: None, ..m.clone() };
            let f = facts(&sign(row_type, "study:statement", "x", "anything", &none));
            assert!(f.wire_ok && f.record.is_none(), "{row_type}");
            assert_eq!(door(&f.for_door()), Some("study_row_record"), "{row_type}");
            // and an empty `record` is a text: the row is in order under an empty `sub`, and the door refuses it
            let empty = Members { record: Some(String::new()), ..m.clone() };
            let f = facts(&sign(row_type, "study:statement", "x", "", &empty));
            assert!(f.wire_ok && f.record.as_deref() == Some(""), "{row_type}");
            assert_eq!(door(&f.for_door()), Some("study_row_record"), "{row_type}");
            assert!(!facts(&sign(row_type, "study:statement", "x", "a.b", &empty)).wire_ok, "{row_type}");
        }
    }

    #[test]
    fn an_ending_row_has_its_sub_for_its_record() {
        let ends = Members {
            target: Some([2; 32]),
            asserted_at: Some(7),
            cohort_scope: Some("self".into()),
            ..Members::default()
        };
        let (longest, too_long) = ("r".repeat(128), "r".repeat(129));
        for row_type in ["recants", "withdraws"] {
            let cases = [
                ("a.b", None),
                ("x", None),
                (longest.as_str(), None),
                ("", Some("study_row_record")),
                (too_long.as_str(), Some("study_row_record")),
            ];
            for (sub, refused) in cases {
                let f = facts(&sign(row_type, "study:statement", "x", sub, &ends));
                assert!(f.wire_ok && f.score.is_none() && f.evidence == 0, "{row_type} under {sub:?}");
                assert_eq!(f.record.as_deref(), Some(sub), "whatever text it is");
                assert_eq!(f.dimension, "study:statement:v1");
                assert_eq!(door(&f.for_door()), refused, "{row_type} under {sub:?}");
            }
            // a `record` of its own is not read, and neither is a `dimension`
            let own = Members { record: Some("a.c".into()), dimension: Some("study:link:v1".into()), ..ends.clone() };
            let f = facts(&sign(row_type, "study:statement", "x", "a.b", &own));
            assert!(f.wire_ok);
            assert_eq!((f.record.as_deref(), f.dimension.as_str()), (Some("a.b"), "study:statement:v1"));
            // its family is still one of the four
            assert!(!facts(&sign(row_type, "study:other", "x", "a.b", &ends)).wire_ok);
        }
    }

    #[test]
    fn the_entries_are_read_one_by_one() {
        let digest = [7u8; 32];
        let as_bytes = [vec![0x82, 0x2f, 0x58, 0x20], digest.to_vec()].concat();
        // the form, the form given as its bytes, and then other forms: a text, a digest of 31 bytes, `[-17, 32
        // bytes]`, and the form with a head that is not the shortest
        let longer_head = [vec![0x82, 0x38, 0x0f, 0x58, 0x20], digest.to_vec()].concat();
        let items = vec![
            digest_ref(&digest),
            Value::Raw(as_bytes.clone()),
            Value::Raw(vec![0x61, b'a']),
            Value::Array(vec![Value::Nint(15), Value::Bytes(vec![7; 31])]),
            Value::Array(vec![Value::Nint(16), Value::Bytes(digest.to_vec())]),
            Value::Raw(longer_head),
        ];
        let m = Members { evidence_items: Some(items), ..full() };
        let row = sign("scores", "study:statement", "x", "a.b", &m);
        assert_eq!(entries_of(&row.payload), [Some(digest), Some(digest), None, None, None, None]);
        assert_eq!(facts(&row).evidence, 6, "each entry is counted, whatever its form");
        assert!(row.digests().is_empty(), "one entry of another form, and brief 2's routes are given no digest");

        // the form given as its bytes is the same payload, and so the same row
        let given = Members { evidence_items: Some(vec![Value::Raw(as_bytes)]), ..full() };
        let plain = Members { evidence_refs: Some(vec![digest]), ..full() };
        let (given, plain) = (
            sign("scores", "study:statement", "x", "a.b", &given),
            sign("scores", "study:statement", "x", "a.b", &plain),
        );
        assert_eq!((given.id, &given.bytes), (plain.id, &plain.bytes));
        assert_eq!(given.digests(), [digest]);
        assert!(entries_of(&payload("x", &Members::default())).is_empty());
    }

    #[test]
    fn a_family_is_a_dimension_without_its_leaf() {
        assert_eq!(family_of("study:link:v1"), "study:link");
        assert_eq!(family_of("study:link"), "study:link");
        assert_eq!(family_of("study:other:v1"), "study:other");
    }
}
