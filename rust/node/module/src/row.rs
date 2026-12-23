//! A store's line to a payload, and a held row to its facts: `design/briefs/NODE.md`, 4.2 and 4.6.
//!
//! A line of a store's `rows.jsonl` says everything a row holds but four things: who signs it, when, where it is
//! placed, and the signature. [`payload`] adds the first three. [`Entry`] is what the module keeps of a row the
//! node holds, and it is the row as CIRISKernel's study read is given it.

use crate::persist::federation::edition2::names::RowId;
use crate::persist::present::k5;
use crate::persist::present::row::PRow;
use ciris_study::json;
use ciris_verify_core::cde::Value;

/// The four families, in the order they are listed.
pub const FAMILIES: [&str; 4] = ["study:statement", "study:comparison", "study:link", "study:use"];

/// One line of a store's rows: what the crate of brief 1 wrote for one record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub record: String,
    pub dimension: String,
    pub spec: String,
    pub score: i64,
    /// Each digest of `payload.evidence_refs`, in the line's order. The first is the record's own.
    pub evidence: Vec<[u8; 32]>,
    /// The records the line cites.
    pub cites: Vec<String>,
}

impl Line {
    /// The family given to `draft_row`: the dimension without the `:v1` it ends with, or as it is.
    pub fn family(&self) -> &str {
        self.dimension.strip_suffix(":v1").unwrap_or(&self.dimension)
    }
}

/// The digest that `sha-256:` and 64 hex digits in lower case name.
pub fn digest_of(text: &str) -> Option<[u8; 32]> {
    crate::json::unhex32(text.strip_prefix("sha-256:")?)
}

/// A digest as a file names it: `sha-256:` and 64 hex.
pub fn digest_text(d: &[u8; 32]) -> String {
    format!("sha-256:{}", crate::json::hex(d))
}

fn one_line(text: &str) -> Option<Line> {
    let v = json::read(text.as_bytes())?;
    let p = v.get("payload")?;
    let texts = |list: &json::Value| -> Option<Vec<String>> {
        list.as_list()?.iter().map(|t| t.as_str().map(str::to_owned)).collect()
    };
    Some(Line {
        record: p.str_of("record")?.to_owned(),
        dimension: p.str_of("dimension")?.to_owned(),
        spec: p.str_of("spec")?.to_owned(),
        score: p.get("score")?.as_int()?.text().parse().ok()?,
        evidence: texts(p.get("evidence_refs")?)?.iter().map(|t| digest_of(t)).collect::<Option<_>>()?,
        cites: texts(v.get("cites")?)?,
    })
}

/// The lines of a `rows.jsonl`, or none where a line is not a store's line.
pub fn lines(text: &str) -> Option<Vec<Line>> {
    text.split('\n').filter(|l| !l.is_empty()).map(one_line).collect()
}

fn t(s: &str) -> Value {
    Value::Text(s.to_owned())
}

/// A reference to a row: `[2, [-16, 32 bytes]]`.
pub fn row_ref(id: &RowId) -> Value {
    Value::Array(vec![Value::Uint(2), Value::Array(vec![Value::Nint(15), Value::Bytes(id.0.to_vec())])])
}

/// The payload of the row a line becomes (4.2): one map, its entries in the bytewise order of their encoded names.
/// `cites` is the row of each record the line cites, and `prev` the row this one follows.
pub fn payload(line: &Line, iss: &str, at: u64, scope: &str, cites: &[RowId], prev: Option<&RowId>) -> Value {
    let mut m: Vec<(Value, Value)> = Vec::with_capacity(9);
    let mut refs: Vec<(Value, Value)> = Vec::with_capacity(2);
    if !cites.is_empty() {
        let mut set: Vec<Value> = cites.iter().map(row_ref).collect();
        set.sort_by_key(ciris_verify_core::cde::encode);
        refs.push((t("also"), Value::Map(vec![(t("cites"), Value::Array(set))])));
    }
    if let Some(p) = prev {
        refs.push((t("prev"), row_ref(p)));
    }
    if !refs.is_empty() {
        m.push((t("refs"), Value::Map(refs)));
    }
    m.push((t("spec"), t(&line.spec)));
    m.push((t("score"), Value::int(line.score)));
    m.push((t("author"), t(iss)));
    m.push((t("record"), t(&line.record)));
    m.push((t("dimension"), t(&line.dimension)));
    m.push((t("asserted_at"), Value::Uint(at)));
    m.push((t("cohort_scope"), t(scope)));
    let digests = line.evidence.iter().map(|d| Value::Array(vec![Value::Nint(15), Value::Bytes(d.to_vec())]));
    m.push((t("evidence_refs"), Value::Array(digests.collect())));
    Value::Map(m)
}

/// What the module keeps of one row the node holds in the four families (4.6).
#[derive(Clone, Debug)]
pub struct Entry {
    pub id: RowId,
    pub signer: String,
    pub family: String,
    pub row_type: String,
    /// Every row it names, once each, in the order `load_row` gives them.
    pub names: Vec<RowId>,
    /// The same, each with its role: `prev`, `target`, `also:cites`.
    pub refs: Vec<(String, RowId)>,
    /// The row's payload, kept for its `spec`, its `asserted_at` and its digests.
    pub payload: Option<Value>,
    pub act: k5::study::Act,
    /// The family and `:v1`.
    pub dimension: String,
    /// The record the row is of. An ending row takes it from the row it names under `target`.
    pub record: Option<String>,
    pub wire_ok: bool,
    pub score: Option<i64>,
    pub evidence: usize,
    /// The payload's `cohort_scope`.
    pub scope: Option<String>,
    /// Whether the store places the row in the commons, for everyone.
    pub commons: bool,
    /// Whether the store concludes the row.
    pub concluded: bool,
}

/// A member of a payload that is a text.
pub fn text_of(payload: Option<&Value>, name: &str) -> Option<String> {
    payload?.get_text(name)?.as_text().map(str::to_owned)
}

/// The digests of a payload's `evidence_refs`, in order: each `[-16, 32 bytes]`. None where the member is no list of
/// such digests.
pub fn digests_of(payload: Option<&Value>) -> Option<Vec<[u8; 32]>> {
    payload?
        .get_text("evidence_refs")?
        .as_array()?
        .iter()
        .map(|d| match d.as_array()? {
            [Value::Nint(15), Value::Bytes(b)] => <[u8; 32]>::try_from(b.as_slice()).ok(),
            _ => None,
        })
        .collect()
}

impl Entry {
    /// The facts of a row, from its type, its family, what it names and its payload: the table of 4.6. The two the
    /// store answers, `commons` and `concluded`, start as no.
    pub fn of(
        id: RowId,
        signer: &str,
        family: &str,
        row_type: &str,
        refs: Vec<(String, RowId)>,
        payload: Option<Value>,
    ) -> Entry {
        let (act, known) = match row_type {
            "scores" => (k5::study::Act::Plain, true),
            "supersedes" => (k5::study::Act::Supersedes, true),
            "recants" => (k5::study::Act::Recants, true),
            "withdraws" => (k5::study::Act::Withdraws, true),
            _ => (k5::study::Act::Plain, false),
        };
        let dimension = format!("{family}:v1");
        let states = matches!(act, k5::study::Act::Plain | k5::study::Act::Supersedes);
        let wire_ok = known
            && FAMILIES.contains(&family)
            && (!states || text_of(payload.as_ref(), "dimension").as_deref() == Some(dimension.as_str()));
        // A `score` that is there and is no integer is divided exactly by nothing.
        let score = payload.as_ref().and_then(|p| p.get_text("score")).map(|score| match score.as_i64() {
            Some(s) if s % 1_000_000 == 0 => s / 1_000_000,
            _ => 0,
        });
        let mut names: Vec<RowId> = Vec::with_capacity(refs.len());
        for (_, row) in &refs {
            if !names.contains(row) {
                names.push(*row);
            }
        }
        Entry {
            id,
            signer: signer.to_owned(),
            family: family.to_owned(),
            row_type: row_type.to_owned(),
            names,
            refs,
            act,
            dimension,
            record: text_of(payload.as_ref(), "record"),
            wire_ok,
            score,
            evidence: payload
                .as_ref()
                .and_then(|p| p.get_text("evidence_refs"))
                .and_then(Value::as_array)
                .map_or(0, <[Value]>::len),
            scope: text_of(payload.as_ref(), "cohort_scope"),
            payload,
            commons: false,
            concluded: false,
        }
    }

    /// The facts of a row as `load_row` presents it.
    pub fn of_row(row: &PRow) -> Entry {
        let refs = row.refs.iter().map(|n| (n.role.clone(), n.row)).collect();
        Entry::of(row.id, &row.signer, &row.family, &row.row_type, refs, row.payload.clone())
    }

    /// Whether the row ends a record: a `recants` or a `withdraws`.
    pub fn ends(&self) -> bool {
        matches!(self.act, k5::study::Act::Recants | k5::study::Act::Withdraws)
    }

    /// The row it names under `target`.
    pub fn target(&self) -> Option<&RowId> {
        self.refs.iter().find(|(role, _)| role == "target").map(|(_, row)| row)
    }

    /// The row it names under `prev`.
    pub fn prev(&self) -> Option<&RowId> {
        self.refs.iter().find(|(role, _)| role == "prev").map(|(_, row)| row)
    }

    /// The rows it cites: those under `also:cites`.
    pub fn cites(&self) -> impl Iterator<Item = &RowId> {
        self.refs.iter().filter(|(role, _)| role == "also:cites").map(|(_, row)| row)
    }

    /// The payload's own `record`, where it is a text.
    pub fn own_record(&self) -> Option<String> {
        text_of(self.payload.as_ref(), "record")
    }

    /// Whether the Kernel's door answers nothing for the row: it is presented.
    pub fn presented(&self) -> bool {
        k5::study::door(self).is_none()
    }
}

impl k5::Row for Entry {
    type Id = RowId;
    type Key = String;
    fn id(&self) -> &RowId {
        &self.id
    }
    fn names(&self) -> &[RowId] {
        &self.names
    }
    fn signer(&self) -> &String {
        &self.signer
    }
}

impl k5::study::StudyRow for Entry {
    fn dimension(&self) -> &str {
        &self.dimension
    }
    fn record(&self) -> &str {
        self.record.as_deref().unwrap_or("")
    }
    fn act(&self) -> k5::study::Act {
        self.act
    }
    fn wire_ok(&self) -> bool {
        self.wire_ok
    }
    fn score(&self) -> Option<i64> {
        self.score
    }
    fn record_len(&self) -> Option<usize> {
        self.record.as_ref().map(String::len)
    }
    fn evidence_count(&self) -> usize {
        self.evidence
    }
}

/// What the Kernel's door answers for the row a line would become: its word, or none. The facts are those 4.6 would
/// give the row once it is held.
pub fn door_of_line(line: &Line, iss: &str, at: u64, scope: &str) -> Option<&'static str> {
    let would =
        Entry::of(RowId([0; 32]), iss, line.family(), "scores", vec![], Some(payload(line, iss, at, scope, &[], None)));
    k5::study::door(&would).map(|d| d.as_str())
}
