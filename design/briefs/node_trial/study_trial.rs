//! A trial: what CIRISPersist does with a row of a study family (CC 3.1.12). It is one test file, run inside a checkout
//! of CIRISPersist, at `v63.4.0` and then at `v63.4.1`, and it is kept in CIRISStudy under `design/briefs/node_trial/`,
//! beside the lines it printed. Nothing is asserted: every finding is a line that starts with `TRIAL`. Its keys are made
//! from fixed bytes and guard nothing. The helper `party` follows CIRISPersist's own `tests/ask_scoring.rs` and
//! `tests/ask_claims.rs`, and the room follows its `tests/blobs_gather_rooms.rs`. The owner and its two nodes are made
//! with `Engine::with_signer`, `register_self_federation_key`, `owner_binding_draft` and `submit_owner_binding`. The run
//! at `v63.4.0` had the first thirteen probes. `p14` to `p17` were added for the runs at `v63.4.1`, and `p18` and `p19` after them.
//! `p20` was added on 2026-12-23, after the build: CC 2.6.1.4 says a study row's `sub` is the record's id, every probe
//! above gives the signer, and `p20` gives the record's id.
#![cfg(feature = "sqlite")]

use ciris_keyring::MlDsa65SoftwareSigner;
use ciris_persist::ask::audience::{may_receive, placement_of};
use ciris_persist::ask::produce::Pen;
use ciris_persist::ask::rows::{decode_statement, load_row, rows_by_family, rows_by_signer, Loaded};
use ciris_persist::federation::edition2::emit::{
    draft_row, family_is_authored, family_of_dimension, key_record_draft, sorted_map, Draft,
};
use ciris_persist::federation::edition2::names::RowId;
use ciris_persist::federation::edition2::produce::{composite_public_key, signer_identity};
use ciris_persist::signing::LocalSigner;
use ciris_persist::Engine;
use ciris_verify_core::cde::Value;
use ciris_verify_core::edition2::row_ref;
use ed25519_dalek::SigningKey;
use sha2::{Digest, Sha256};
use std::sync::Arc;

const T0: u64 = 1_790_000_000_000;
const STATEMENT: &str = "study:statement:v1";

struct Party {
    engine: Engine,
    pen: Pen,
    record: Vec<u8>,
}

async fn party(seed: u8, dsn: &str, identity: &[&str]) -> Party {
    let mldsa = MlDsa65SoftwareSigner::from_seed_bytes(&[seed; 32], "study-trial").unwrap();
    let signer = Arc::new(LocalSigner::from_parts(
        SigningKey::from_bytes(&[seed; 32]),
        format!("study-trial-{seed}"),
        Some(Arc::new(mldsa)),
        Some("study-trial".into()),
    ));
    let engine = Engine::with_signer_pre_genesis(signer.clone(), dsn).await.expect("engine");
    let (kid, iss) = signer_identity(&signer).await.expect("identity");
    let key = composite_public_key(&signer).await.expect("key");
    // A person's record as CIRISPersist's own tests make it (tests/ask_claims.rs): from 0, with no end. A node's as
    // tests/ask_scoring.rs makes it: it has to end.
    let (from, until) = if identity.contains(&"user") { (0, None) } else { (T0 - 1_000, Some(T0 + 30 * 86_400_000)) };
    let rec: Draft = key_record_draft(&key, identity, from, until, None).expect("record draft");
    let record = engine.sign_draft(&rec).await.expect("sign record");
    Party { engine, pen: Pen { kid, iss }, record }
}

fn t(s: &str) -> Value {
    Value::Text(s.to_owned())
}

fn sha(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn digest(bytes: &[u8]) -> Value {
    Value::Array(vec![Value::Nint(15), Value::Bytes(sha(bytes).to_vec())])
}

fn int(n: i64) -> Value {
    if n >= 0 {
        Value::Uint(n.unsigned_abs())
    } else {
        Value::Nint(n.unsigned_abs() - 1)
    }
}

/// One row of a study family, as a trial states it.
#[derive(Clone)]
struct Row {
    dimension: Option<String>,
    record: Option<String>,
    score: Option<i64>,
    spec: Option<String>,
    evidence: Vec<Vec<u8>>,
    scope: Option<String>,
    author: bool,
    cites: Vec<[u8; 32]>,
    prev: Option<[u8; 32]>,
    head: Option<[u8; 32]>,
    extra: Vec<(String, Value)>,
    at: u64,
}

fn good(record: &str, blob: &[u8]) -> Row {
    Row {
        dimension: Some(STATEMENT.into()),
        record: Some(record.into()),
        score: Some(1_000_000),
        spec: Some("ciris/study/0".into()),
        evidence: vec![blob.to_vec()],
        scope: Some("self".into()),
        author: true,
        cites: vec![],
        prev: None,
        head: None,
        extra: vec![],
        at: T0,
    }
}

fn payload(r: &Row, iss: &str) -> Value {
    let mut m: Vec<(Value, Value)> = vec![(t("asserted_at"), Value::Uint(r.at))];
    if r.author {
        m.push((t("author"), t(iss)));
    }
    if let Some(d) = &r.dimension {
        m.push((t("dimension"), t(d)));
    }
    if let Some(x) = &r.record {
        m.push((t("record"), t(x)));
    }
    if let Some(s) = r.score {
        m.push((t("score"), int(s)));
    }
    if let Some(s) = &r.spec {
        m.push((t("spec"), t(s)));
    }
    if !r.evidence.is_empty() {
        m.push((t("evidence_refs"), Value::Array(r.evidence.iter().map(|b| digest(b)).collect())));
    }
    if let Some(s) = &r.scope {
        m.push((t("cohort_scope"), t(s)));
    }
    let mut refs: Vec<(Value, Value)> = vec![];
    if !r.cites.is_empty() {
        let mut set: Vec<Value> = r.cites.iter().map(row_ref).collect();
        set.sort_by_key(ciris_verify_core::cde::encode);
        refs.push((t("also"), sorted_map(vec![(t("cites"), Value::Array(set))])));
    }
    if let Some(p) = &r.prev {
        refs.push((t("prev"), row_ref(p)));
    }
    if let Some(h) = &r.head {
        refs.push((t("head"), row_ref(h)));
    }
    if !refs.is_empty() {
        m.push((t("refs"), sorted_map(refs)));
    }
    for (k, v) in &r.extra {
        m.push((t(k), v.clone()));
    }
    sorted_map(m)
}

/// Sign `r` with `signer` and put it through the door of `door`. Prints what happened.
async fn try_row(label: &str, door: &Engine, signer: &Party, family: &str, r: &Row) -> Option<(RowId, Vec<u8>)> {
    let p = payload(r, &signer.pen.iss);
    let d = match draft_row(&signer.pen.kid, &signer.pen.iss, &signer.pen.iss, "scores", family, &p) {
        Ok(d) => d,
        Err(e) => {
            println!("TRIAL {label}: the draft is refused: {e:?}");
            return None;
        }
    };
    let st = signer.engine.sign_draft(&d).await.expect("sign");
    match door.put_edition2_statement(&st, None).await {
        Ok(out) => println!("TRIAL {label}: the door took it: {out:?}"),
        Err(e) => {
            println!("TRIAL {label}: the door refused it: {e}");
            return None;
        }
    }
    match door.submit_voice(&st).await {
        Ok(v) => println!("TRIAL {label}: its state: {v:?}"),
        Err(e) => println!("TRIAL {label}: its state could not be read: {e}"),
    }
    RowId::of_statement(&st).map(|id| (id, st))
}

async fn with_record(seed: u8, identity: &[&str]) -> Party {
    let p = party(seed, "sqlite::memory:", identity).await;
    let out = p.engine.put_edition2_statement(&p.record, None).await;
    println!("TRIAL setup: key record of a {identity:?} key: {}", match &out {
        Ok(o) => format!("{o:?}"),
        Err(e) => format!("refused: {e}"),
    });
    p
}

#[tokio::test(flavor = "multi_thread")]
async fn p01_names() {
    for leaf in ["study:statement:v1", "study:comparison:v1", "study:link:v1", "study:use:v1", "study:statement", "study:other:v1"] {
        let f = family_of_dimension(leaf);
        let authored = f.as_deref().map(|f| family_is_authored(f, Some(leaf)));
        println!("TRIAL names: dimension {leaf:?} -> family {f:?}, authored {authored:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn p02_a_person_signs_at_self() {
    let p = with_record(11, &["user"]).await;
    let blob = br#"{"spec":"ciris/study/0","type":"statement","id":"trial.one"}"#;
    let got = try_row("person, self", &p.engine, &p, "study:statement", &good("trial.one", blob)).await;
    let dir = p.engine.federation_directory();
    println!("TRIAL person, self: rows_by_family(study:statement) = {:?}", rows_by_family(dir.as_ref(), "study:statement").await.map(|v| v.len()).map_err(|e| e.to_string()));
    println!("TRIAL person, self: rows_by_signer = {:?}", rows_by_signer(dir.as_ref(), &p.pen.iss).await.map(|v| v.len()).map_err(|e| e.to_string()));
    if let Some((id, st)) = got {
        match load_row(dir.as_ref(), &id).await {
            Ok(Loaded::Row(row)) => {
                let s = format!("{row:?}");
                println!("TRIAL person, self: load_row gives a row; family {:?}; text of {} bytes; starts {}", row.family, s.len(), &s[..s.len().min(900)]);
            }
            Ok(other) => println!("TRIAL person, self: load_row gives {other:?}"),
            Err(e) => println!("TRIAL person, self: load_row refused: {e}"),
        }
        match decode_statement(&st) {
            Ok(a) => {
                let s = format!("{a:?}");
                println!("TRIAL person, self: decode_statement: {}", &s[..s.len().min(700)]);
            }
            Err(e) => println!("TRIAL person, self: decode_statement refused: {e}"),
        }
        println!("TRIAL person, self: the statement is {} bytes", st.len());
        match placement_of(dir.as_ref(), &id).await {
            Ok(pl) => println!("TRIAL person, self: placement_of = {pl:?}"),
            Err(e) => println!("TRIAL person, self: placement_of refused: {e}"),
        }
        println!("TRIAL person, self: may_receive(own key) = {:?}", may_receive(dir.as_ref(), &id, &p.pen.iss).await.map_err(|e| e.to_string()));
        println!("TRIAL person, self: may_receive(a stranger) = {:?}", may_receive(dir.as_ref(), &id, &"ed25519:stranger".to_string()).await.map_err(|e| e.to_string()));
        // The bytes.
        match p.engine.put_file_bytes(&id, blob).await {
            Ok(o) => println!("TRIAL person, self: put_file_bytes(the study row, the record's bytes) = {o:?}"),
            Err(e) => println!("TRIAL person, self: put_file_bytes refused: {e}"),
        }
        println!("TRIAL person, self: file_bytes(the record's digest) = {:?}", p.engine.file_bytes(&sha(blob)).await.map(|b| b.map(|b| b.len())).map_err(|e| e.to_string()));
        println!("TRIAL person, self: blob_len(the record's digest) = {:?}", p.engine.blob_len(&sha(blob)).await.map_err(|e| e.to_string()));
        // The same statement again.
        println!("TRIAL person, self: put again: {:?}", p.engine.put_edition2_statement(&st, None).await.map_err(|e| e.to_string()));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn p03_a_node_signs() {
    let p = with_record(12, &["node"]).await;
    try_row("node with no owner binding, self", &p.engine, &p, "study:statement", &good("trial.one", b"one")).await;
    let mut r = good("trial.two", b"two");
    r.scope = Some("federation".into());
    let got = try_row("node with no owner binding, federation", &p.engine, &p, "study:statement", &r).await;
    if let Some((id, _)) = got {
        let dir = p.engine.federation_directory();
        match placement_of(dir.as_ref(), &id).await {
            Ok(pl) => println!("TRIAL node, federation: placement_of = {pl:?}"),
            Err(e) => println!("TRIAL node, federation: placement_of refused: {e}"),
        }
        println!("TRIAL node, federation: may_receive(a stranger) = {:?}", may_receive(dir.as_ref(), &id, &"ed25519:stranger".to_string()).await.map_err(|e| e.to_string()));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn p04_placements() {
    let p = with_record(13, &["user"]).await;
    let dir = p.engine.federation_directory();
    for (i, scope) in [None, Some("self"), Some("federation"), Some("commons"), Some("family"), Some("community"), Some("affiliations"), Some("nowhere")].into_iter().enumerate() {
        let mut r = good(&format!("trial.place{i}"), format!("blob {i}").as_bytes());
        r.scope = scope.map(str::to_owned);
        let label = format!("placed at {scope:?}");
        if let Some((id, _)) = try_row(&label, &p.engine, &p, "study:statement", &r).await {
            match placement_of(dir.as_ref(), &id).await {
                Ok(pl) => println!("TRIAL {label}: placement_of = {pl:?}"),
                Err(e) => println!("TRIAL {label}: placement_of refused: {e}"),
            }
            println!("TRIAL {label}: may_receive(a stranger) = {:?}", may_receive(dir.as_ref(), &id, &"ed25519:stranger".to_string()).await.map_err(|e| e.to_string()));
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn p05_rows_the_entry_refuses() {
    let p = with_record(14, &["user"]).await;
    let base = |n: &str| good(&format!("trial.bad.{n}"), n.as_bytes());
    let mut cases: Vec<(&str, &str, Row)> = vec![];
    let mut r = base("score2");
    r.score = Some(2_000_000);
    cases.push(("a score of +2", "study:statement", r));
    let mut r = base("score0");
    r.score = Some(0);
    cases.push(("a score of 0", "study:statement", r));
    let mut r = base("scoreone");
    r.score = Some(1);
    cases.push(("a score of 1 (not 1,000,000)", "study:statement", r));
    let mut r = base("noscore");
    r.score = None;
    cases.push(("no score", "study:statement", r));
    let mut r = base("minus");
    r.score = Some(-1_000_000);
    cases.push(("a score of -1", "study:statement", r));
    let mut r = base("norecord");
    r.record = None;
    cases.push(("no record", "study:statement", r));
    let mut r = base("emptyrecord");
    r.record = Some(String::new());
    cases.push(("an empty record", "study:statement", r));
    let mut r = base("longrecord");
    r.record = Some("r".repeat(129));
    cases.push(("a record of 129 bytes", "study:statement", r));
    let mut r = base("noevidence");
    r.evidence = vec![];
    cases.push(("no evidence_refs", "study:statement", r));
    let mut r = base("nospec");
    r.spec = None;
    cases.push(("no spec", "study:statement", r));
    let mut r = base("noauthor");
    r.author = false;
    cases.push(("no author", "study:statement", r));
    let mut r = base("nodimension");
    r.dimension = None;
    cases.push(("no dimension", "study:statement", r));
    let mut r = base("bareleaf");
    r.dimension = Some("study:statement".into());
    cases.push(("a dimension with no :v1", "study:statement", r));
    let mut r = base("otherleaf");
    r.dimension = Some("study:comparison:v1".into());
    cases.push(("a statement family with a comparison's dimension", "study:statement", r));
    let mut r = base("extra");
    r.extra = vec![("surprise".into(), Value::Uint(7))];
    cases.push(("a member the entry does not name", "study:statement", r));
    let mut r = base("hexdigest");
    r.evidence = vec![];
    r.extra = vec![("evidence_refs".into(), Value::Array(vec![Value::Text("ab".repeat(32))]))];
    cases.push(("a digest written as hex text", "study:statement", r));
    for (label, family, r) in &cases {
        try_row(label, &p.engine, &p, family, r).await;
    }
    let dir = p.engine.federation_directory();
    println!("TRIAL refusals: rows of the family held afterwards = {:?}", rows_by_family(dir.as_ref(), "study:statement").await.map(|v| v.len()).map_err(|e| e.to_string()));
}

#[tokio::test(flavor = "multi_thread")]
async fn p06_cites_and_follows() {
    let p = with_record(15, &["user"]).await;
    let a = try_row("row A", &p.engine, &p, "study:statement", &good("trial.a", b"a1")).await;
    let Some((a_id, _)) = a else { return };
    let mut r = good("trial.b", b"b1");
    r.cites = vec![a_id.0];
    try_row("row B cites A (held)", &p.engine, &p, "study:statement", &r).await;
    let mut r = good("trial.c", b"c1");
    r.cites = vec![[7u8; 32]];
    let c = try_row("row C cites a row not held", &p.engine, &p, "study:statement", &r).await;
    if let Some((c_id, _)) = c {
        let dir = p.engine.federation_directory();
        match load_row(dir.as_ref(), &c_id).await {
            Ok(Loaded::Row(_)) => println!("TRIAL row C: load_row gives a row"),
            Ok(other) => {
                let s = format!("{other:?}");
                println!("TRIAL row C: load_row gives {}", &s[..s.len().min(300)]);
            }
            Err(e) => println!("TRIAL row C: load_row refused: {e}"),
        }
    }
    // A second row for the record of A, that names A as the row before it.
    let mut r = good("trial.a", b"a2");
    r.prev = Some(a_id.0);
    r.at = T0 + 1;
    try_row("row A2 follows A (refs.prev)", &p.engine, &p, "study:statement", &r).await;
    // A second row for the record of A that names nothing: two heads.
    let mut r = good("trial.a", b"a3");
    r.at = T0 + 2;
    try_row("row A3, same record, names nothing", &p.engine, &p, "study:statement", &r).await;
    let dir = p.engine.federation_directory();
    println!("TRIAL cites: rows of the family held = {:?}", rows_by_family(dir.as_ref(), "study:statement").await.map(|v| v.len()).map_err(|e| e.to_string()));
    // A withdrawal of A, drafted from JSON by the engine.
    let kid_hex = hex::encode(p.pen.kid);
    match p.engine.statement_draft("withdraws", &serde_json::json!({}), &p.pen.iss, &kid_hex, &p.pen.iss, T0 + 3, Some(&a_id.hex())).await {
        Ok(d) => {
            let st = p.engine.sign_draft(&d).await.expect("sign");
            match p.engine.put_edition2_statement(&st, None).await {
                Ok(out) => println!("TRIAL withdraws of A: the door took it: {out:?}"),
                Err(e) => println!("TRIAL withdraws of A: the door refused it: {e}"),
            }
            match p.engine.submit_voice(&st).await {
                Ok(v) => println!("TRIAL withdraws of A: its state: {v:?}"),
                Err(e) => println!("TRIAL withdraws of A: its state could not be read: {e}"),
            }
        }
        Err(e) => println!("TRIAL withdraws of A: the draft is refused: {e}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn p07_the_draft_from_json() {
    let p = with_record(16, &["user"]).await;
    let blob = b"the record's bytes";
    let hand = payload(&good("trial.json", blob), &p.pen.iss);
    let by_hand = draft_row(&p.pen.kid, &p.pen.iss, &p.pen.iss, "scores", "study:statement", &hand).expect("draft");
    let envelope = serde_json::json!({
        "dimension": STATEMENT,
        "record": "trial.json",
        "score": 1.0,
        "spec": "ciris/study/0",
        "evidence_refs": [hex::encode(sha(blob))],
        "cohort_scope": "self",
    });
    let kid_hex = hex::encode(p.pen.kid);
    match p.engine.statement_draft("scores", &envelope, &p.pen.iss, &kid_hex, &p.pen.iss, T0, None).await {
        Ok(d) => {
            println!("TRIAL json draft: made. Payload the same bytes as the one built by hand: {}. Protected the same: {}. Payload {} bytes, by hand {} bytes", d.payload == by_hand.payload, d.protected == by_hand.protected, d.payload.len(), by_hand.payload.len());
            if d.payload != by_hand.payload {
                println!("TRIAL json draft: json    {}", hex::encode(&d.payload));
                println!("TRIAL json draft: by hand {}", hex::encode(&by_hand.payload));
            }
            let st = p.engine.sign_draft(&d).await.expect("sign");
            println!("TRIAL json draft: the door: {:?}", p.engine.put_edition2_statement(&st, None).await.map_err(|e| e.to_string()));
        }
        Err(e) => println!("TRIAL json draft: refused: {e}"),
    }
    // With a row cited, stated the only way JSON can: text.
    let envelope = serde_json::json!({
        "dimension": STATEMENT,
        "record": "trial.json2",
        "score": 1.0,
        "spec": "ciris/study/0",
        "evidence_refs": [hex::encode(sha(blob))],
        "cohort_scope": "self",
        "refs": {"also": {"cites": ["07".repeat(32)]}},
    });
    match p.engine.statement_draft("scores", &envelope, &p.pen.iss, &kid_hex, &p.pen.iss, T0, None).await {
        Ok(d) => {
            let st = p.engine.sign_draft(&d).await.expect("sign");
            println!("TRIAL json draft with refs as text: the door: {:?}", p.engine.put_edition2_statement(&st, None).await.map_err(|e| e.to_string()));
        }
        Err(e) => println!("TRIAL json draft with refs as text: refused: {e}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn p08_another_node_takes_the_statement() {
    let a = with_record(17, &["user"]).await;
    let b = with_record(18, &["node"]).await;
    let got = try_row("signed at A, put at A", &a.engine, &a, "study:statement", &good("trial.moved", b"moved")).await;
    let Some((id, st)) = got else { return };
    println!("TRIAL moved: B without A's key record: {:?}", b.engine.put_edition2_statement(&st, None).await.map_err(|e| e.to_string()));
    match b.engine.submit_voice(&st).await {
        Ok(v) => println!("TRIAL moved: state at B without A's key record: {v:?}"),
        Err(e) => println!("TRIAL moved: state at B without A's key record: refused: {e}"),
    }
    {
        let dir = b.engine.federation_directory();
        match load_row(dir.as_ref(), &id).await {
            Ok(Loaded::Row(row)) => println!("TRIAL moved: at B, waiting for the key, load_row gives a row with {} voice(s)", row.voices.len()),
            Ok(Loaded::Absent) => println!("TRIAL moved: at B, waiting for the key, load_row gives Absent"),
            Ok(other) => {
                let s = format!("{other:?}");
                println!("TRIAL moved: at B, waiting for the key, load_row gives {}", &s[..s.len().min(200)]);
            }
            Err(e) => println!("TRIAL moved: at B, waiting for the key, load_row: {e}"),
        }
        println!("TRIAL moved: at B, waiting for the key, rows_by_family = {:?}", rows_by_family(dir.as_ref(), "study:statement").await.map(|v| v.len()).map_err(|e| e.to_string()));
        println!("TRIAL moved: at B, waiting for the key, held statements of the row = {:?}", dir.edition2_voices(&id).await.map(|v| v.len()).map_err(|e| e.to_string()));
    }
    println!("TRIAL moved: A's key record put at B: {:?}", b.engine.put_edition2_statement(&a.record, None).await.map_err(|e| e.to_string()));
    println!("TRIAL moved: the statement put at B again: {:?}", b.engine.put_edition2_statement(&st, None).await.map_err(|e| e.to_string()));
    match b.engine.submit_voice(&st).await {
        Ok(v) => println!("TRIAL moved: state at B: {v:?}"),
        Err(e) => println!("TRIAL moved: state at B: refused: {e}"),
    }
    let dir = b.engine.federation_directory();
    println!("TRIAL moved: B holds rows of the family: {:?}", rows_by_family(dir.as_ref(), "study:statement").await.map(|v| v.len()).map_err(|e| e.to_string()));
    println!("TRIAL moved: at B, may_receive(B's own key) = {:?}", may_receive(dir.as_ref(), &id, &b.pen.iss).await.map_err(|e| e.to_string()));
}

#[tokio::test(flavor = "multi_thread")]
async fn p09_the_cost_of_the_door() {
    let n: usize = std::env::var("TRIAL_ROWS").ok().and_then(|s| s.parse().ok()).unwrap_or(500);
    for (what, dsn) in [("memory", "sqlite::memory:".to_string()), ("file", {
        let dir = std::env::var("TRIAL_DIR").unwrap_or_else(|_| std::env::temp_dir().display().to_string());
        let path = format!("{dir}/study_trial_{}.sqlite", uuid::Uuid::new_v4().simple());
        // An absolute path takes four slashes: the engine strips `sqlite:///`.
        format!("sqlite:///{path}")
    })] {
        let p = party(19, &dsn, &["user"]).await;
        p.engine.put_edition2_statement(&p.record, None).await.expect("record");
        let rows: Vec<Row> = (0..n).map(|i| good(&format!("trial.cost.{i}"), format!("record {i}").as_bytes())).collect();
        let t0 = std::time::Instant::now();
        let mut drafts = Vec::with_capacity(n);
        for r in &rows {
            let pl = payload(r, &p.pen.iss);
            drafts.push(draft_row(&p.pen.kid, &p.pen.iss, &p.pen.iss, "scores", "study:statement", &pl).expect("draft"));
        }
        let t_draft = t0.elapsed();
        let t1 = std::time::Instant::now();
        let mut signed = Vec::with_capacity(n);
        for d in &drafts {
            signed.push(p.engine.sign_draft(d).await.expect("sign"));
        }
        let t_sign = t1.elapsed();
        let t2 = std::time::Instant::now();
        let mut taken = 0usize;
        for st in &signed {
            if p.engine.put_edition2_statement(st, None).await.is_ok() {
                taken += 1;
            }
        }
        let t_put = t2.elapsed();
        let bytes: usize = signed.iter().map(Vec::len).sum();
        println!(
            "TRIAL cost ({what}): {n} rows: draft {:.3} s, sign {:.3} s, door {:.3} s; {taken} taken; {:.2} ms a row through the door; a statement is {} bytes on average",
            t_draft.as_secs_f64(),
            t_sign.as_secs_f64(),
            t_put.as_secs_f64(),
            t_put.as_secs_f64() * 1000.0 / n as f64,
            bytes / n
        );
        let dir = p.engine.federation_directory();
        let t3 = std::time::Instant::now();
        let held = rows_by_family(dir.as_ref(), "study:statement").await.map(|v| v.len()).map_err(|e| e.to_string());
        println!("TRIAL cost ({what}): rows_by_family = {held:?} in {:.3} s", t3.elapsed().as_secs_f64());
        // reading back: each row loaded, each row's state asked, and the Kernel's read over all of them
        let ids = rows_by_family(dir.as_ref(), "study:statement").await.unwrap_or_default();
        let t4 = std::time::Instant::now();
        let mut loaded = 0usize;
        for id in &ids {
            if let Ok(Loaded::Row(_)) = load_row(dir.as_ref(), id).await {
                loaded += 1;
            }
        }
        let t_load = t4.elapsed();
        let t5 = std::time::Instant::now();
        let mut seated = 0usize;
        for id in &ids {
            for st in dir.edition2_voices(id).await.unwrap_or_default() {
                if let Ok(v) = p.engine.submit_voice(&st).await {
                    if format!("{v:?}").starts_with("Seated") {
                        seated += 1;
                    }
                }
            }
        }
        let t_state = t5.elapsed();
        let t6 = std::time::Instant::now();
        let rows = presented(&p.engine).await;
        let t_present = t6.elapsed();
        let t7 = std::time::Instant::now();
        let held: Vec<&SRow> = rows.iter().filter(|r| k5::study::door(*r).is_none()).collect();
        let g = k5::graph::Graph::new(held.iter().copied());
        let c = k5::layers::Concluded::with(g, None);
        let answers = k5::study::read(&c);
        let ones = answers.values().filter(|s| matches!(s.answer, k5::study::Answer::One(_))).count();
        println!(
            "TRIAL cost ({what}): reading back {n} rows: load_row each {:.3} s ({loaded} loaded); the state of each asked of the door {:.3} s ({seated} seated); all four families presented {:.3} s; the Kernel's read {:.3} s ({} groups, {ones} with one head)",
            t_load.as_secs_f64(),
            t_state.as_secs_f64(),
            t_present.as_secs_f64(),
            t7.elapsed().as_secs_f64(),
            answers.len()
        );
    }
}

fn now_ms() -> u64 {
    u64::try_from(chrono::Utc::now().timestamp_millis()).expect("clock")
}

fn bare_signer(seed: u8) -> Arc<LocalSigner> {
    let pq_id = format!("study-trial-mldsa-{seed}");
    let pq = MlDsa65SoftwareSigner::from_seed_bytes(&[seed.wrapping_add(100); 32], &pq_id).expect("ml-dsa seed");
    Arc::new(LocalSigner::from_parts(
        SigningKey::from_bytes(&[seed; 32]),
        format!("study-trial-{seed}"),
        Some(Arc::new(pq) as Arc<dyn ciris_keyring::PqcSigner>),
        Some(pq_id),
    ))
}

/// Every held statement of the rows about `who` in `family`, at `from`.
async fn statements_about(from: &Engine, family: &str, who: &str) -> Vec<Vec<u8>> {
    let dir = from.federation_directory();
    let mut out = vec![];
    for id in ciris_persist::ask::rows::rows_about_in_family(dir.as_ref(), family, who).await.unwrap_or_default() {
        out.extend(dir.edition2_voices(&id).await.unwrap_or_default());
    }
    out
}

/// An owner, two nodes bound to that owner, and a study row signed by a node and one signed by the owner: who may be
/// served each, as the first node's store reads it.
#[tokio::test(flavor = "multi_thread")]
async fn p10_an_owners_nodes() {
    let owner_sig = bare_signer(0x31);
    let owner_ref = owner_sig.federation_id().await;
    let owner = Engine::with_signer(owner_sig.clone(), "sqlite::memory:").await.expect("owner engine");
    println!("TRIAL owner: registers as user: {:?}", owner.register_self_federation_key("user", None, None).await.map_err(|e| e.to_string()));
    let owner_record = statements_about(&owner, "key:record", &owner_ref).await;
    println!("TRIAL owner: {} statement(s) of the owner's key record", owner_record.len());

    let mut nodes = vec![];
    for seed in [0x32u8, 0x33u8] {
        let sig = bare_signer(seed);
        let node_ref = sig.federation_id().await;
        let node = Engine::with_signer_pre_genesis(sig.clone(), "sqlite::memory:").await.expect("node engine");
        println!("TRIAL owner: node {seed:#x} registers as node: {:?}", node.register_self_federation_key("node", None, None).await.map(|_| "ok").map_err(|e| e.to_string()));
        for st in &owner_record {
            node.put_edition2_statement(st, None).await.expect("the owner's record at the node");
        }
        let draft = node
            .owner_binding_draft(
                &node_ref,
                &["infra:serve".to_owned()],
                &owner_ref,
                &hex::encode(ciris_verify_core::edition2::identity_ref_thumbprint(&owner_ref).expect("an identity-ref")),
                &ciris_persist::ask::produce::BindingScope::Federation,
                None,
                now_ms(),
            )
            .await;
        match draft {
            Ok(d) => {
                let st = owner.sign_draft(&d).await.expect("owner signs");
                println!("TRIAL owner: binding of node {seed:#x}: {:?}", node.submit_owner_binding(&st).await.map_err(|e| e.to_string()));
            }
            Err(e) => println!("TRIAL owner: binding draft of node {seed:#x} refused: {e}"),
        }
        nodes.push((node, sig, node_ref));
    }
    // The first node's store learns of the second node: its key record and its binding.
    let (n1, n1_sig, n1_ref) = (&nodes[0].0, &nodes[0].1, nodes[0].2.clone());
    let (n2, n2_ref) = (&nodes[1].0, nodes[1].2.clone());
    for family in ["key:record"] {
        for st in statements_about(n2, family, &n2_ref).await {
            println!("TRIAL owner: node 2's {family} at node 1: {:?}", n1.put_edition2_statement(&st, None).await.map_err(|e| e.to_string()));
        }
    }
    let dir2 = n2.federation_directory();
    let mut moved = 0usize;
    for id in ciris_persist::ask::rows::rows_by_signer(dir2.as_ref(), &owner_ref).await.unwrap_or_default() {
        for st in dir2.edition2_voices(&id).await.unwrap_or_default() {
            if n1.put_edition2_statement(&st, None).await.is_ok() {
                moved += 1;
            }
        }
    }
    println!("TRIAL owner: {moved} statement(s) of rows the owner signed at node 2, put at node 1");

    let dir1 = n1.federation_directory();
    let (kid, iss) = signer_identity(n1_sig).await.expect("identity");
    println!("TRIAL owner: node 1 signs as iss {iss} (its own reference is {n1_ref}; the owner is {owner_ref})");
    // A study row signed by node 1 at self.
    let mut r = good("trial.owned", b"owned");
    r.at = now_ms();
    let pl = payload(&r, &iss);
    let d = draft_row(&kid, &iss, &iss, "scores", "study:statement", &pl).expect("draft");
    let st = n1.sign_draft(&d).await.expect("sign");
    match n1.put_edition2_statement(&st, None).await {
        Ok(out) => println!("TRIAL owner: node 1's row at self: {out:?}"),
        Err(e) => println!("TRIAL owner: node 1's row at self: refused: {e}"),
    }
    if let Some(id) = RowId::of_statement(&st) {
        match placement_of(dir1.as_ref(), &id).await {
            Ok(pl) => println!("TRIAL owner: node 1's row at self: placement_of = {pl:?}"),
            Err(e) => println!("TRIAL owner: node 1's row at self: placement_of refused: {e}"),
        }
        for (who, key) in [("node 1", &n1_ref), ("the owner", &owner_ref), ("node 2", &n2_ref), ("a stranger", &"ed25519:stranger".to_string())] {
            println!("TRIAL owner: node 1's row at self: may_receive({who}) = {:?}", may_receive(dir1.as_ref(), &id, key).await.map_err(|e| e.to_string()));
        }
    }
    // A study row signed by the owner at self, put at node 1.
    let (okid, oiss) = signer_identity(&owner_sig).await.expect("identity");
    let mut r = good("trial.owners", b"owners");
    r.at = now_ms();
    let pl = payload(&r, &oiss);
    let d = draft_row(&okid, &oiss, &oiss, "scores", "study:statement", &pl).expect("draft");
    let st = owner.sign_draft(&d).await.expect("sign");
    match n1.put_edition2_statement(&st, None).await {
        Ok(out) => println!("TRIAL owner: the owner's row at self, put at node 1: {out:?}"),
        Err(e) => println!("TRIAL owner: the owner's row at self, put at node 1: refused: {e}"),
    }
    if let Some(id) = RowId::of_statement(&st) {
        match placement_of(dir1.as_ref(), &id).await {
            Ok(pl) => println!("TRIAL owner: the owner's row at self: placement_of = {pl:?}"),
            Err(e) => println!("TRIAL owner: the owner's row at self: placement_of refused: {e}"),
        }
        for (who, key) in [("node 1", &n1_ref), ("the owner", &owner_ref), ("node 2", &n2_ref), ("a stranger", &"ed25519:stranger".to_string())] {
            println!("TRIAL owner: the owner's row at self: may_receive({who}) = {:?}", may_receive(dir1.as_ref(), &id, key).await.map_err(|e| e.to_string()));
        }
    }
    println!("TRIAL owner: owned_nodes(the owner) at node 1 = {:?}", ciris_persist::ask::audience::owned_nodes(dir1.as_ref(), &owner_ref).await.map(|v| v.len()).map_err(|e| e.to_string()));
}

// ---- the Kernel's study read, asked through CIRISPersist as it is ------------------------------------------------

use ciris_persist::present::k5;

/// A held row of a study family, as a host presents it to the Kernel (`k5::study::StudyRow`).
struct SRow {
    id: RowId,
    signer: String,
    names: Vec<RowId>,
    dimension: String,
    record: String,
    act: k5::study::Act,
    score: Option<i64>,
    record_len: Option<usize>,
    evidence: usize,
    wire_ok: bool,
}

impl k5::Row for SRow {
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

impl k5::study::StudyRow for SRow {
    fn dimension(&self) -> &str {
        &self.dimension
    }
    fn record(&self) -> &str {
        &self.record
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
        self.record_len
    }
    fn evidence_count(&self) -> usize {
        self.evidence
    }
}

const FAMILIES: [&str; 4] = ["study:statement", "study:comparison", "study:link", "study:use"];

/// Every held row of the four families at `e`, presented. A row that ends another takes its dimension and record from
/// the row it names in `refs.target`.
async fn presented(e: &Engine) -> Vec<SRow> {
    let dir = e.federation_directory();
    let mut loaded = vec![];
    for family in FAMILIES {
        for id in rows_by_family(dir.as_ref(), family).await.unwrap_or_default() {
            if let Ok(Loaded::Row(row)) = load_row(dir.as_ref(), &id).await {
                loaded.push(row);
            }
        }
    }
    let text = |row: &ciris_persist::present::row::PRow, k: &str| {
        row.payload.as_ref().and_then(|p| p.get_text(k)).and_then(Value::as_text).map(str::to_owned)
    };
    let key_of: std::collections::BTreeMap<RowId, (Option<String>, Option<String>)> =
        loaded.iter().map(|r| (r.id, (text(r, "dimension"), text(r, "record")))).collect();
    loaded
        .iter()
        .map(|row| {
            let act = match row.row_type.as_str() {
                "withdraws" => k5::study::Act::Withdraws,
                "recants" => k5::study::Act::Recants,
                "supersedes" => k5::study::Act::Supersedes,
                _ => k5::study::Act::Plain,
            };
            let target = row.refs.iter().find(|n| n.role == "target").map(|n| n.row);
            let (dimension, record) = match (act, target.and_then(|t| key_of.get(&t))) {
                (k5::study::Act::Withdraws | k5::study::Act::Recants, Some((d, r))) => (d.clone(), r.clone()),
                _ => (text(row, "dimension"), text(row, "record")),
            };
            let raw = row.payload.as_ref().and_then(|p| p.get_text("score")).and_then(Value::as_i64);
            SRow {
                id: row.id,
                signer: row.signer.clone(),
                names: row.names.clone(),
                wire_ok: FAMILIES.contains(&row.family.as_str())
                    && (act != k5::study::Act::Plain
                        || (row.row_type == "scores" && dimension.as_deref() == Some(&format!("{}:v1", row.family)))),
                record_len: record.as_ref().map(String::len),
                dimension: dimension.unwrap_or_default(),
                record: record.unwrap_or_default(),
                act,
                // The wire holds a score scaled by a million. One that is no whole number of millions is given as 0,
                // which the Kernel's door refuses.
                score: raw.map(|s| if s % 1_000_000 == 0 { s / 1_000_000 } else { 0 }),
                evidence: row
                    .payload
                    .as_ref()
                    .and_then(|p| p.get_text("evidence_refs"))
                    .and_then(Value::as_array)
                    .map_or(0, <[Value]>::len),
            }
        })
        .collect()
}

fn kernel_read(label: &str, rows: &[SRow]) {
    for r in rows {
        if let Some(d) = k5::study::door(r) {
            println!("TRIAL {label}: the Kernel's door refuses {:?} ({}, record {:?}): {}", r.id, r.dimension, r.record, d.as_str());
        }
    }
    let held: Vec<&SRow> = rows.iter().filter(|r| k5::study::door(*r).is_none()).collect();
    let g = k5::graph::Graph::new(held.iter().copied());
    let mut done = vec![false; g.len()];
    while let Some(i) =
        (0..g.len()).find(|&i| !done[i] && k5::Row::names(g.row(i)).iter().all(|n| g.idx(n).is_some_and(|j| done[j])))
    {
        done[i] = true;
    }
    let concluded = done.iter().filter(|d| **d).count();
    let c = k5::layers::Concluded::with(g, Some(done));
    let answers = k5::study::read(&c);
    println!("TRIAL {label}: {} rows presented, {} pass the Kernel's door, {concluded} concluded, {} groups answered", rows.len(), held.len(), answers.len());
    for ((signer, dimension, record), st) in &answers {
        let who = &signer[signer.len().saturating_sub(6)..];
        println!("TRIAL {label}: signer ..{who}, {dimension}, record {record:?}: {:?}", st.answer);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn p11_the_kernels_read() {
    let p = with_record(21, &["user"]).await;
    let a = try_row("read: row A", &p.engine, &p, "study:statement", &good("trial.a", b"a1")).await;
    let Some((a_id, _)) = a else { return };
    let mut r = good("trial.b", b"b1");
    r.cites = vec![a_id.0];
    try_row("read: row B cites A", &p.engine, &p, "study:statement", &r).await;
    let mut r = good("trial.c", b"c1");
    r.cites = vec![[7u8; 32]];
    try_row("read: row C cites a row not held", &p.engine, &p, "study:statement", &r).await;
    let mut r = good("trial.d", b"d1");
    r.score = Some(1);
    try_row("read: row D, a score of 1 and not a million", &p.engine, &p, "study:statement", &r).await;
    let mut r = good("trial.e", b"e1");
    r.dimension = Some("study:link:v1".into());
    try_row("read: row E, a link", &p.engine, &p, "study:link", &r).await;
    kernel_read("read, first", &presented(&p.engine).await);

    let mut r = good("trial.a", b"a2");
    r.prev = Some(a_id.0);
    r.at = T0 + 1;
    let a2 = try_row("read: row A2 follows A", &p.engine, &p, "study:statement", &r).await;
    kernel_read("read, after A2", &presented(&p.engine).await);

    let mut r = good("trial.a", b"a3");
    r.at = T0 + 2;
    try_row("read: row A3, same record, names nothing", &p.engine, &p, "study:statement", &r).await;
    kernel_read("read, after A3", &presented(&p.engine).await);

    let kid_hex = hex::encode(p.pen.kid);
    for (what, kind, target) in [("B", "withdraws", None), ("A2", "recants", a2.as_ref().map(|x| x.0))] {
        let dir = p.engine.federation_directory();
        let target = match target {
            Some(t) => Some(t),
            None => {
                let mut found = None;
                for id in rows_by_family(dir.as_ref(), "study:statement").await.unwrap_or_default() {
                    if let Ok(Loaded::Row(row)) = load_row(dir.as_ref(), &id).await {
                        let rec = row.payload.as_ref().and_then(|p| p.get_text("record")).and_then(Value::as_text);
                        if rec == Some("trial.b") {
                            found = Some(id);
                        }
                    }
                }
                found
            }
        };
        let Some(target) = target else { continue };
        match p.engine.statement_draft(kind, &serde_json::json!({}), &p.pen.iss, &kid_hex, &p.pen.iss, T0 + 5, Some(&target.hex())).await {
            Ok(d) => {
                let st = p.engine.sign_draft(&d).await.expect("sign");
                match p.engine.submit_voice(&st).await {
                    Ok(v) => println!("TRIAL read: a {kind} of {what}: {v:?}"),
                    Err(e) => println!("TRIAL read: a {kind} of {what}: refused: {e}"),
                }
            }
            Err(e) => println!("TRIAL read: a {kind} of {what}: the draft is refused: {e}"),
        }
        let dir = p.engine.federation_directory();
        match load_row(dir.as_ref(), &target).await {
            Ok(Loaded::Row(_)) => println!("TRIAL read: after the {kind}, {what} is still held as a row"),
            Ok(Loaded::Absent) => println!("TRIAL read: after the {kind}, {what} is absent"),
            Ok(other) => {
                let s = format!("{other:?}");
                println!("TRIAL read: after the {kind}, {what} loads as {}", &s[..s.len().min(160)]);
            }
            Err(e) => println!("TRIAL read: after the {kind}, {what}: {e}"),
        }
        kernel_read(&format!("read, after the {kind} of {what}"), &presented(&p.engine).await);
    }
}

// ---- a row shared more widely after it was signed -----------------------------------------------------------------

async fn state_at(label: &str, e: &Engine, st: &[u8]) {
    match e.put_edition2_statement(st, None).await {
        Ok(out) => println!("TRIAL {label}: the door took it: {out:?}"),
        Err(err) => {
            println!("TRIAL {label}: the door refused it: {err}");
            return;
        }
    }
    match e.submit_voice(st).await {
        Ok(v) => println!("TRIAL {label}: its state: {v:?}"),
        Err(err) => println!("TRIAL {label}: its state could not be read: {err}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn p12_shared_later() {
    let a = with_record(41, &["user"]).await;
    let b = with_record(42, &["user"]).await;
    println!("TRIAL wider: the signer's key record at the stranger's store: {:?}", b.engine.put_edition2_statement(&a.record, None).await.map_err(|e| e.to_string()));
    let dir = a.engine.federation_directory();

    // one record, first at self, then a following row at federation
    let Some((w1, _)) = try_row("wider: W1 at self", &a.engine, &a, "study:statement", &good("trial.w", b"w")).await else { return };
    let mut r = good("trial.w", b"w");
    r.scope = Some("federation".into());
    r.prev = Some(w1.0);
    r.at = T0 + 1;
    let Some((w2, w2_st)) = try_row("wider: W2 at federation, following W1", &a.engine, &a, "study:statement", &r).await else { return };
    println!("TRIAL wider: may_receive(the stranger, W1) = {:?}", may_receive(dir.as_ref(), &w1, &b.pen.iss).await.map_err(|e| e.to_string()));
    println!("TRIAL wider: may_receive(the stranger, W2) = {:?}", may_receive(dir.as_ref(), &w2, &b.pen.iss).await.map_err(|e| e.to_string()));
    state_at("wider: W2 alone at the stranger's store", &b.engine, &w2_st).await;

    // a row at federation that cites a row at self
    let Some((s1, _)) = try_row("wider: S1 at self", &a.engine, &a, "study:statement", &good("trial.s", b"s")).await else { return };
    let mut r = good("trial.l", b"l");
    r.dimension = Some("study:link:v1".into());
    r.scope = Some("federation".into());
    r.cites = vec![s1.0];
    let Some((_, l_st)) = try_row("wider: L at federation cites S1 at self", &a.engine, &a, "study:link", &r).await else { return };
    state_at("wider: L alone at the stranger's store", &b.engine, &l_st).await;

    // one record, at self, and a second row at federation that names nothing
    try_row("wider: Y1 at self", &a.engine, &a, "study:statement", &good("trial.y", b"y")).await;
    let mut r = good("trial.y", b"y");
    r.scope = Some("federation".into());
    r.at = T0 + 1;
    let Some((_, y2_st)) = try_row("wider: Y2 at federation, same record, names nothing", &a.engine, &a, "study:statement", &r).await else { return };
    state_at("wider: Y2 alone at the stranger's store", &b.engine, &y2_st).await;

    kernel_read("wider, at the signer's store", &presented(&a.engine).await);
    kernel_read("wider, at the stranger's store", &presented(&b.engine).await);
}

// ---- a study row and its record's bytes in a room ---------------------------------------------------------------

use ciris_persist::ask::produce::{
    file_row, found_room, further_voice, ContentFacts, FileAddress, FileBody, Founder, Founding, GroupKind, RoomVoice,
};

fn an_hour_ago() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    now - 3_600_000
}

#[tokio::test(flavor = "multi_thread")]
async fn p13_a_room() {
    let a = with_record(51, &["user"]).await;
    let b = party(52, "sqlite::memory:", &["user"]).await;
    let c = party(53, "sqlite::memory:", &["user"]).await;
    for (who, p) in [("a member", &b), ("a stranger", &c)] {
        println!("TRIAL room: the key record of {who} at the signer's store: {:?}", a.engine.put_edition2_statement(&p.record, None).await.map_err(|e| e.to_string()));
    }
    let at = an_hour_ago();
    let founders = vec![Founder { key: a.pen.iss.clone(), role: None }, Founder { key: b.pen.iss.clone(), role: None }];
    let nonce = sha(&at.to_be_bytes());
    let founded = match found_room(
        &a.pen,
        &Founding {
            kind: GroupKind::Community,
            name: "study trial",
            founders: &founders,
            duty_holders: &[],
            consensus_protocol: "majority",
            founded_at_ms: at,
            nonce: &nonce,
            membership: None,
            cites: &[],
            voice: None,
        },
    ) {
        Ok(f) => f,
        Err(e) => {
            println!("TRIAL room: found_room refused: {e}");
            return;
        }
    };
    let fa = a.engine.sign_draft(&founded.draft).await.expect("sign");
    println!("TRIAL room: the founding, signed by the signer: {:?}", a.engine.put_edition2_statement(&fa, None).await.map_err(|e| e.to_string()));
    let Some(head) = RowId::of_statement(&fa) else {
        println!("TRIAL room: the founding has no row id");
        return;
    };
    let fb = match further_voice(&fa, &b.pen) {
        Ok(d) => b.engine.sign_draft(&d).await.expect("sign"),
        Err(e) => {
            println!("TRIAL room: further_voice refused: {e}");
            return;
        }
    };
    println!("TRIAL room: the member's voice on the founding: {:?}", a.engine.put_edition2_statement(&fb, None).await.map_err(|e| e.to_string()));
    let group = founded.group.clone();
    let dir = a.engine.federation_directory();

    let blob: &[u8] = br#"{"spec":"ciris/study/0","type":"statement","id":"trial.room","statement":"a record of the trial"}"#;
    let mut moved: Option<Vec<u8>> = None;
    for (label, record, with_head) in [
        ("room: a study row in the room, naming no head", "trial.room.nohead", false),
        ("room: a study row in the room, naming the room's head", "trial.room", true),
    ] {
        let mut r = good(record, blob);
        r.scope = Some("community".into());
        r.extra = vec![("community_id".into(), t(&group))];
        r.head = with_head.then_some(head.0);
        r.at = at + 100;
        if let Some((id, st)) = try_row(label, &a.engine, &a, "study:statement", &r).await {
            match placement_of(dir.as_ref(), &id).await {
                Ok(pl) => {
                    let s = format!("{pl:?}");
                    println!("TRIAL {label}: placement_of = {}", &s[..s.len().min(260)]);
                }
                Err(e) => println!("TRIAL {label}: placement_of refused: {e}"),
            }
            for (who, key) in [("the signer", &a.pen.iss), ("the member", &b.pen.iss), ("the stranger", &c.pen.iss)] {
                println!("TRIAL {label}: may_receive({who}) = {:?}", may_receive(dir.as_ref(), &id, key).await.map_err(|e| e.to_string()));
            }
            if with_head {
                moved = Some(st);
            }
        }
    }

    let digest_text = format!("sha256:{}", hex::encode(sha(blob)));
    let facts = ContentFacts {
        kind: GroupKind::Community,
        group: &group,
        head: &head.0,
        prev: None,
        further_prev: &[],
        answers: None,
        voice: RoomVoice::Public,
        asserted_at_ms: at + 200,
    };
    let body = FileBody::Public { format: "application/json", name: "trial.room.json", codec: None };
    let fr = match file_row(&a.pen, FileAddress::Digest(&digest_text), blob.len() as u64, Some(blob), &body, &facts) {
        Ok(bd) => a.engine.sign_draft(&bd.draft).await.expect("sign"),
        Err(e) => {
            println!("TRIAL room: file_row refused: {e}");
            return;
        }
    };
    println!("TRIAL room: a file row with the record's {} bytes in it is a statement of {} bytes", blob.len(), fr.len());
    state_at("room: the file row at the signer's store", &a.engine, &fr).await;
    println!("TRIAL room: at the signer's store, file_bytes(the record's digest) = {:?}", a.engine.file_bytes(&sha(blob)).await.map(|o| o.map(|x| x.len())).map_err(|e| e.to_string()));
    println!("TRIAL room: at the signer's store, blob_len(the record's digest) = {:?}", a.engine.blob_len(&sha(blob)).await.map_err(|e| e.to_string()));
    if let Some(id) = RowId::of_statement(&fr) {
        for (who, key) in [("the member", &b.pen.iss), ("the stranger", &c.pen.iss)] {
            println!("TRIAL room: the file row: may_receive({who}) = {:?}", may_receive(dir.as_ref(), &id, key).await.map_err(|e| e.to_string()));
        }
    }

    // the same statements, put at the member's own store and nothing else
    let mut all: Vec<(&str, &[u8])> = vec![
        ("the signer's key record", &a.record),
        ("the member's key record", &b.record),
        ("the founding", &fa),
        ("the member's voice", &fb),
    ];
    if let Some(st) = &moved {
        all.push(("the study row", st));
    }
    all.push(("the file row", &fr));
    for (what, st) in all {
        println!("TRIAL room: at the member's store, {what}: {:?}", b.engine.put_edition2_statement(st, None).await.map_err(|e| e.to_string()));
    }
    if let Some(st) = &moved {
        match b.engine.submit_voice(st).await {
            Ok(v) => println!("TRIAL room: at the member's store, the study row's state: {v:?}"),
            Err(e) => println!("TRIAL room: at the member's store, the study row's state could not be read: {e}"),
        }
    }
    match b.engine.file_bytes(&sha(blob)).await {
        Ok(Some(bytes)) => println!("TRIAL room: at the member's store, file_bytes(the record's digest) gives {} bytes; the record's own: {}", bytes.len(), bytes == blob),
        Ok(None) => println!("TRIAL room: at the member's store, file_bytes(the record's digest) = None"),
        Err(e) => println!("TRIAL room: at the member's store, file_bytes refused: {e}"),
    }
    kernel_read("room, at the member's store", &presented(&b.engine).await);
}

// ---- added for the run at v63.4.1 ---------------------------------------------------------------------------------

fn owner_said(got: &Result<ciris_persist::ask::seats::OwnerReading, ciris_persist::ask::root::RootError>, owner: &str) -> String {
    match got {
        Ok(r) => format!(
            "owner = {}, {} live binding(s)",
            match &r.owner {
                Some(k) if k == owner => "the owner".to_string(),
                Some(k) => format!("another key ({k})"),
                None => "none".to_string(),
            },
            r.live.len()
        ),
        Err(e) => format!("refused: {e}"),
    }
}

/// Who owns a node, asked of the node's own store by the call a module would make before it signs:
/// `accord_root::owner_of`. A node with no owner binding, and a node its owner has bound.
#[tokio::test(flavor = "multi_thread")]
async fn p14_who_owns_a_node() {
    use ciris_persist::ask::accord_root::owner_of;
    use ciris_persist::ask::seats::Reader;
    let owner_sig = bare_signer(0x51);
    let owner_ref = owner_sig.federation_id().await;
    let owner = Engine::with_signer(owner_sig.clone(), "sqlite::memory:").await.expect("owner engine");
    println!("TRIAL owns: the owner registers as user: {:?}", owner.register_self_federation_key("user", None, None).await.map(|_| "ok").map_err(|e| e.to_string()));
    let owner_record = statements_about(&owner, "key:record", &owner_ref).await;

    let lone_sig = bare_signer(0x52);
    let lone_ref = lone_sig.federation_id().await;
    let lone = Engine::with_signer_pre_genesis(lone_sig.clone(), "sqlite::memory:").await.expect("node engine");
    println!("TRIAL owns: a node registers as node: {:?}", lone.register_self_federation_key("node", None, None).await.map(|_| "ok").map_err(|e| e.to_string()));
    let (_, lone_iss) = signer_identity(&lone_sig).await.expect("identity");
    println!("TRIAL owns: the name that node signs under is its own reference: {}", lone_iss == lone_ref);
    let got = owner_of(lone.federation_directory().as_ref(), &lone_ref, Reader::Everyone).await;
    println!("TRIAL owns: a node with no owner binding: {}", owner_said(&got, &owner_ref));

    let sig = bare_signer(0x53);
    let node_ref = sig.federation_id().await;
    let node = Engine::with_signer_pre_genesis(sig.clone(), "sqlite::memory:").await.expect("node engine");
    println!("TRIAL owns: a second node registers as node: {:?}", node.register_self_federation_key("node", None, None).await.map(|_| "ok").map_err(|e| e.to_string()));
    for st in &owner_record {
        node.put_edition2_statement(st, None).await.expect("the owner's record at the node");
    }
    let draft = node
        .owner_binding_draft(
            &node_ref,
            &["infra:serve".to_owned()],
            &owner_ref,
            &hex::encode(ciris_verify_core::edition2::identity_ref_thumbprint(&owner_ref).expect("an identity-ref")),
            &ciris_persist::ask::produce::BindingScope::Federation,
            None,
            now_ms(),
        )
        .await;
    let got = owner_of(node.federation_directory().as_ref(), &node_ref, Reader::Everyone).await;
    println!("TRIAL owns: the second node, a binding drafted and not yet signed by the owner: {}", owner_said(&got, &owner_ref));
    match draft {
        Ok(d) => {
            let st = owner.sign_draft(&d).await.expect("owner signs");
            println!("TRIAL owns: the binding, signed by the owner and submitted at the node: {:?}", node.submit_owner_binding(&st).await.map(|v| format!("{v:?}").split(' ').next().unwrap_or("").to_string()).map_err(|e| e.to_string()));
        }
        Err(e) => println!("TRIAL owns: binding draft refused: {e}"),
    }
    let got = owner_of(node.federation_directory().as_ref(), &node_ref, Reader::Everyone).await;
    println!("TRIAL owns: the second node, bound: {}", owner_said(&got, &owner_ref));
    let got = owner_of(lone.federation_directory().as_ref(), &node_ref, Reader::Everyone).await;
    println!("TRIAL owns: the second node, asked of a store that does not hold the binding: {}", owner_said(&got, &owner_ref));
}

/// What it costs to ask the store where each held row is placed, and whether a stranger may receive it: the two calls
/// a module would make to know which rows it may serve to anyone.
#[tokio::test(flavor = "multi_thread")]
async fn p15_the_cost_of_placement() {
    let n: usize = std::env::var("TRIAL_ROWS").ok().and_then(|s| s.parse().ok()).unwrap_or(500);
    let p = party(23, "sqlite::memory:", &["user"]).await;
    p.engine.put_edition2_statement(&p.record, None).await.expect("record");
    let mut ids = Vec::with_capacity(n);
    for i in 0..n {
        let mut r = good(&format!("trial.placed.{i}"), format!("placed {i}").as_bytes());
        if i % 2 == 1 {
            r.scope = Some("federation".into());
        }
        let pl = payload(&r, &p.pen.iss);
        let d = draft_row(&p.pen.kid, &p.pen.iss, &p.pen.iss, "scores", "study:statement", &pl).expect("draft");
        let st = p.engine.sign_draft(&d).await.expect("sign");
        if p.engine.put_edition2_statement(&st, None).await.is_ok() {
            if let Some(id) = RowId::of_statement(&st) {
                ids.push(id);
            }
        }
    }
    let dir = p.engine.federation_directory();
    let t0 = std::time::Instant::now();
    let mut commons = 0usize;
    for id in &ids {
        if let Ok(pl) = placement_of(dir.as_ref(), id).await {
            if format!("{pl:?}").starts_with("Placed(Commons, Everyone)") {
                commons += 1;
            }
        }
    }
    let t_place = t0.elapsed();
    let t1 = std::time::Instant::now();
    let stranger = "ed25519:stranger".to_string();
    let mut yes = 0usize;
    for id in &ids {
        if let Ok(v) = may_receive(dir.as_ref(), id, &stranger).await {
            if format!("{v:?}") == "Yes" {
                yes += 1;
            }
        }
    }
    let t_may = t1.elapsed();
    let t2 = std::time::Instant::now();
    let mut concluded = 0usize;
    for id in &ids {
        if let Ok(true) = ciris_persist::ask::seats::row_concluded(dir.as_ref(), id).await {
            concluded += 1;
        }
    }
    let t_concluded = t2.elapsed();
    println!(
        "TRIAL placed: {} rows held, every second one at federation: placement_of each {:.3} s ({commons} in the commons for everyone); may_receive(a stranger) each {:.3} s ({yes} yes); row_concluded each {:.3} s ({concluded} concluded)",
        ids.len(),
        t_place.as_secs_f64(),
        t_may.as_secs_f64(),
        t_concluded.as_secs_f64()
    );
}

/// What the store's own read says of a row that waits for a row it cites, and of the same row once that row is held:
/// `seats::row_concluded`, beside `load_row` and the state the door gives.
#[tokio::test(flavor = "multi_thread")]
async fn p16_a_row_that_waits() {
    use ciris_persist::ask::seats::row_concluded;
    let p = party(29, "sqlite::memory:", &["user"]).await;
    p.engine.put_edition2_statement(&p.record, None).await.expect("record");
    let dir = p.engine.federation_directory();
    let sign = |r: Row| {
        let pl = payload(&r, &p.pen.iss);
        draft_row(&p.pen.kid, &p.pen.iss, &p.pen.iss, "scores", "study:statement", &pl).expect("draft")
    };
    let cited_st = p.engine.sign_draft(&sign(good("trial.waits.cited", b"cited"))).await.expect("sign");
    let cited_id = RowId::of_statement(&cited_st).expect("an id");
    let mut citing = good("trial.waits.citing", b"citing");
    citing.cites = vec![cited_id.0];
    let citing_st = p.engine.sign_draft(&sign(citing)).await.expect("sign");
    let citing_id = RowId::of_statement(&citing_st).expect("an id");
    let say = |v: Result<bool, ciris_persist::ask::seats::AskError>| match v {
        Ok(b) => b.to_string(),
        Err(e) => format!("refused: {e}"),
    };
    let loaded = |v: Result<Loaded, ciris_persist::ask::rows::Error>| match v {
        Ok(Loaded::Row(_)) => "a row".to_string(),
        Ok(other) => format!("{other:?}").chars().take(40).collect(),
        Err(e) => format!("refused: {e}"),
    };
    state_at("waits: the citing row, the cited row not held", &p.engine, &citing_st).await;
    println!("TRIAL waits: the citing row, the cited row not held: load_row gives {}; row_concluded = {}", loaded(load_row(dir.as_ref(), &citing_id).await), say(row_concluded(dir.as_ref(), &citing_id).await));
    println!("TRIAL waits: the cited row, not held: load_row gives {}; row_concluded = {}", loaded(load_row(dir.as_ref(), &cited_id).await), say(row_concluded(dir.as_ref(), &cited_id).await));
    state_at("waits: the cited row", &p.engine, &cited_st).await;
    println!("TRIAL waits: the cited row, held: row_concluded = {}", say(row_concluded(dir.as_ref(), &cited_id).await));
    match p.engine.submit_voice(&citing_st).await {
        Ok(v) => println!("TRIAL waits: the citing row, the cited row now held: its state: {}", format!("{v:?}").split(' ').next().unwrap_or("")),
        Err(e) => println!("TRIAL waits: the citing row, the cited row now held: its state could not be read: {e}"),
    }
    println!("TRIAL waits: the citing row, the cited row now held: row_concluded = {}", say(row_concluded(dir.as_ref(), &citing_id).await));
}

/// Vectors for a second reader: the payload bytes and the row id of rows whose every input is fixed, with the name they
/// were signed under. Three rows that name nothing; a link with a score of -1, two digests and three cites; a row that
/// follows and cites one; and a row that follows and cites nothing.
#[tokio::test(flavor = "multi_thread")]
async fn p17_vectors() {
    let p = party(41, "sqlite::memory:", &["user"]).await;
    p.engine.put_edition2_statement(&p.record, None).await.expect("record");
    println!("TRIAL vector: the signer's iss, sub and author: {}", p.pen.iss);
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let mut ids: Vec<[u8; 32]> = vec![];
    let mut rows: Vec<(&str, &str, Row)> = vec![];
    for (name, blob) in [("trial.vector.a", &b"a"[..]), ("trial.vector.b", &b"b"[..]), ("trial.vector.c", &b"c"[..])] {
        rows.push((name, "study:statement", good(name, blob)));
    }
    for (n, (name, family, r)) in rows.iter().enumerate() {
        let _ = n;
        let pl = payload(r, &p.pen.iss);
        let d = draft_row(&p.pen.kid, &p.pen.iss, &p.pen.iss, "scores", family, &pl).expect("draft");
        let st = p.engine.sign_draft(&d).await.expect("sign");
        let id = RowId::of_statement(&st).expect("an id");
        let door = p.engine.put_edition2_statement(&st, None).await.map(|o| format!("{o:?}").split(' ').next().unwrap_or("").to_string()).map_err(|e| e.to_string());
        println!("TRIAL vector: {name}, {family}: payload {}", hex(&ciris_verify_core::cde::encode(&pl)));
        println!("TRIAL vector: {name}, {family}: row id {}; the door: {door:?}", hex(&id.0));
        ids.push(id.0);
    }
    let mut link = good("trial.vector.d", b"d1");
    link.dimension = Some("study:link:v1".into());
    link.score = Some(-1_000_000);
    link.evidence = vec![b"d1".to_vec(), b"d2".to_vec()];
    link.cites = vec![ids[0], ids[1], ids[2]];
    let mut follows = good("trial.vector.a", b"a2");
    follows.prev = Some(ids[0]);
    follows.cites = vec![ids[1]];
    follows.at = T0 + 1;
    let mut alone = good("trial.vector.b", b"b2");
    alone.prev = Some(ids[1]);
    alone.at = T0 + 1;
    for (name, family, r) in [
        ("trial.vector.d", "study:link", link),
        ("trial.vector.a, the row that follows and cites one", "study:statement", follows),
        ("trial.vector.b, the row that follows and cites nothing", "study:statement", alone),
    ] {
        let pl = payload(&r, &p.pen.iss);
        let d = draft_row(&p.pen.kid, &p.pen.iss, &p.pen.iss, "scores", family, &pl).expect("draft");
        let st = p.engine.sign_draft(&d).await.expect("sign");
        let id = RowId::of_statement(&st).expect("an id");
        let door = p.engine.put_edition2_statement(&st, None).await.map(|o| format!("{o:?}").split(' ').next().unwrap_or("").to_string()).map_err(|e| e.to_string());
        println!("TRIAL vector: {name}, {family}: payload {}", hex(&ciris_verify_core::cde::encode(&pl)));
        println!("TRIAL vector: {name}, {family}: row id {}; the door: {door:?}", hex(&id.0));
    }
    println!("TRIAL vector: every row above has asserted_at {T0}, but the two that follow, which have {}", T0 + 1);
    println!("TRIAL vector: a digest is the SHA-256 of the bytes a, b, c, d1, d2, a2 or b2; d cites a, b and c");
}

/// The acts, drafted member by member with `draft_row`, as a gate makes a row by hand: what the door does with each,
/// and how `load_row` presents it. First the engine's own draft of a withdrawal, for its payload.
#[tokio::test(flavor = "multi_thread")]
async fn p18_acts_by_hand() {
    let p = party(43, "sqlite::memory:", &["user"]).await;
    p.engine.put_edition2_statement(&p.record, None).await.expect("record");
    let dir = p.engine.federation_directory();
    let hexs = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let mut ids: Vec<RowId> = vec![];
    for (name, blob) in [("trial.hand.a", &b"ha"[..]), ("trial.hand.b", &b"hb"[..]), ("trial.hand.c", &b"hc"[..]), ("trial.hand.d", &b"hd"[..]), ("trial.hand.e", &b"he"[..]), ("trial.hand.f", &b"hf"[..])] {
        let pl = payload(&good(name, blob), &p.pen.iss);
        let d = draft_row(&p.pen.kid, &p.pen.iss, &p.pen.iss, "scores", "study:statement", &pl).expect("draft");
        let st = p.engine.sign_draft(&d).await.expect("sign");
        ids.push(RowId::of_statement(&st).expect("an id"));
        p.engine.put_edition2_statement(&st, None).await.expect("put");
    }
    let base = |at: u64| vec![(t("asserted_at"), Value::Uint(at)), (t("author"), t(&p.pen.iss)), (t("cohort_scope"), t("self"))];
    let with = |mut m: Vec<(Value, Value)>, more: Vec<(Value, Value)>| { m.extend(more); sorted_map(m) };
    let refs = |role: &str, id: &RowId| (t("refs"), sorted_map(vec![(t(role), row_ref(&id.0))]));
    let mut full = |record: &str, blob: &[u8]| {
        let mut r = good(record, blob);
        r.at = T0 + 5;
        payload(&r, &p.pen.iss)
    };
    let own = vec![(t("record"), t("trial.hand.c")), (t("dimension"), t("study:statement:v1"))];
    let mut cases: Vec<(String, &str, Value)> = vec![
        ("a withdraws of b with its target alone".into(), "withdraws", with(base(T0 + 3), vec![refs("target", &ids[1])])),
        ("a withdraws of c that carries its own record and dimension".into(), "withdraws", with(base(T0 + 3), [vec![refs("target", &ids[2])], own].concat())),
        ("a recants of d with its target alone".into(), "recants", with(base(T0 + 3), vec![refs("target", &ids[3])])),
    ];
    for (role, n, name) in [("target", 4usize, "trial.hand.e"), ("prev", 5usize, "trial.hand.f")] {
        let pl = full(name, b"again");
        let Value::Map(mut m) = pl else { panic!("a map") };
        m.push(refs(role, &ids[n]));
        cases.push((format!("a supersedes that names its row under {role}"), "supersedes", sorted_map(m)));
    }
    // the engine's own draft of a withdrawal of a
    let kid_hex = hex::encode(p.pen.kid);
    match p.engine.statement_draft("withdraws", &serde_json::json!({}), &p.pen.iss, &kid_hex, &p.pen.iss, T0 + 3, Some(&ids[0].hex())).await {
        Ok(d) => {
            let st = p.engine.sign_draft(&d).await.expect("sign");
            let id = RowId::of_statement(&st).expect("an id");
            let out = p.engine.put_edition2_statement(&st, None).await.map(|o| format!("{o:?}")).map_err(|e| e.to_string());
            println!("TRIAL by hand: the engine's own withdraws of a: the door: {:?}", out.map(|o| o.split(' ').next().unwrap_or("").to_string()));
            if let Ok(Loaded::Row(r)) = load_row(dir.as_ref(), &id).await {
                println!("TRIAL by hand: the engine's own withdraws of a: type {}, family {}, payload {}", r.row_type, r.family, r.payload.as_ref().map(|v| hexs(&ciris_verify_core::cde::encode(v))).unwrap_or_default());
                println!("TRIAL by hand: the engine's own withdraws of a: names {} row(s), under {:?}", r.names.len(), r.refs.iter().map(|n| n.role.clone()).collect::<Vec<_>>());
            }
        }
        Err(e) => println!("TRIAL by hand: the engine's own withdraws of a: the draft is refused: {e}"),
    }
    for (label, row_type, pl) in cases {
        match draft_row(&p.pen.kid, &p.pen.iss, &p.pen.iss, row_type, "study:statement", &pl) {
            Err(e) => println!("TRIAL by hand: {label}: the draft is refused: {e:?}"),
            Ok(d) => {
                let st = p.engine.sign_draft(&d).await.expect("sign");
                let id = RowId::of_statement(&st).expect("an id");
                let out = p.engine.put_edition2_statement(&st, None).await.map(|o| format!("{o:?}").split(' ').next().unwrap_or("").to_string()).map_err(|e| e.to_string());
                println!("TRIAL by hand: {label}: the door: {out:?}; payload {} bytes", ciris_verify_core::cde::encode(&pl).len());
                match load_row(dir.as_ref(), &id).await {
                    Ok(Loaded::Row(r)) => println!("TRIAL by hand: {label}: held as type {}, names {} row(s), under {:?}; concluded: {:?}", r.row_type, r.names.len(), r.refs.iter().map(|n| n.role.clone()).collect::<Vec<_>>(), ciris_persist::ask::seats::row_concluded(dir.as_ref(), &id).await.map_err(|e| e.to_string())),
                    Ok(_) => println!("TRIAL by hand: {label}: load_row gives no row"),
                    Err(e) => println!("TRIAL by hand: {label}: load_row: {e}"),
                }
            }
        }
    }
    // how a plain row's cites and prev are presented
    let mut r = good("trial.hand.a", b"ha2");
    r.prev = Some(ids[0].0);
    r.cites = vec![ids[1].0, ids[2].0];
    r.at = T0 + 6;
    let pl = payload(&r, &p.pen.iss);
    let d = draft_row(&p.pen.kid, &p.pen.iss, &p.pen.iss, "scores", "study:statement", &pl).expect("draft");
    let st = p.engine.sign_draft(&d).await.expect("sign");
    let id = RowId::of_statement(&st).expect("an id");
    let out = p.engine.put_edition2_statement(&st, None).await.map(|o| format!("{o:?}").split(' ').next().unwrap_or("").to_string()).map_err(|e| e.to_string());
    if let Ok(Loaded::Row(r)) = load_row(dir.as_ref(), &id).await {
        println!("TRIAL by hand: a plain row that follows a and cites b and c: the door: {out:?}; names {} row(s), under {:?}", r.names.len(), r.refs.iter().map(|n| n.role.clone()).collect::<Vec<_>>());
    }
}

/// What a store lists of a row whose signer's key record it does not hold, and what an engine with no ML-DSA half does.
#[tokio::test(flavor = "multi_thread")]
async fn p19_listed_and_classical() {
    let a = with_record(45, &["user"]).await;
    let b = with_record(46, &["user"]).await;
    let pl = payload(&good("trial.listed.a", b"la"), &a.pen.iss);
    let d = draft_row(&a.pen.kid, &a.pen.iss, &a.pen.iss, "scores", "study:statement", &pl).expect("draft");
    let st = a.engine.sign_draft(&d).await.expect("sign");
    let id = RowId::of_statement(&st).expect("an id");
    let out = b.engine.put_edition2_statement(&st, None).await.map(|o| format!("{o:?}").split(' ').next().unwrap_or("").to_string()).map_err(|e| e.to_string());
    let dir = b.engine.federation_directory();
    let listed = rows_by_family(dir.as_ref(), "study:statement").await.map(|v| v.contains(&id)).map_err(|e| e.to_string());
    let loaded = match load_row(dir.as_ref(), &id).await {
        Ok(Loaded::Row(_)) => "a row".to_string(),
        Ok(other) => format!("{other:?}").split(' ').next().unwrap_or("").to_string(),
        Err(e) => format!("error: {e}"),
    };
    println!("TRIAL listed: a row whose signer's key record is not held: the door: {out:?}; rows_by_family lists it: {listed:?}; load_row: {loaded}");
    println!("TRIAL listed: the same row: placement_of: {:?}; row_concluded: {:?}", placement_of(dir.as_ref(), &id).await.map(|p| format!("{p:?}").split(' ').next().unwrap_or("").to_string()).map_err(|e| e.to_string()), ciris_persist::ask::seats::row_concluded(dir.as_ref(), &id).await.map_err(|e| e.to_string().chars().take(60).collect::<String>()));
    let rec = b.engine.put_edition2_statement(&a.record, None).await.map(|o| format!("{o:?}").split(' ').next().unwrap_or("").to_string()).map_err(|e| e.to_string());
    let loaded = match load_row(dir.as_ref(), &id).await {
        Ok(Loaded::Row(_)) => "a row".to_string(),
        Ok(other) => format!("{other:?}").split(' ').next().unwrap_or("").to_string(),
        Err(e) => format!("error: {e}"),
    };
    println!("TRIAL listed: then the key record is put: {rec:?}; load_row: {loaded}; row_concluded: {:?}", ciris_persist::ask::seats::row_concluded(dir.as_ref(), &id).await.map_err(|e| e.to_string().chars().take(60).collect::<String>()));

    // an engine whose signer has no ML-DSA half
    let classical = Arc::new(LocalSigner::from_parts(SigningKey::from_bytes(&[47u8; 32]), "study-trial-47".to_string(), None, None));
    match Engine::with_signer_pre_genesis(classical.clone(), "sqlite::memory:").await {
        Err(e) => println!("TRIAL classical: the engine is refused: {e}"),
        Ok(e) => {
            println!("TRIAL classical: the engine is made; composite_signer: {:?}", e.composite_signer("study").map(|_| "a signer").map_err(|x| x.to_string()));
            println!("TRIAL classical: signer_identity: {:?}", signer_identity(&classical).await.map(|(_, iss)| iss.len()).map_err(|x| x.to_string()));
            let dir = e.federation_directory();
            println!("TRIAL classical: rows_by_family: {:?}", rows_by_family(dir.as_ref(), "study:statement").await.map(|v| v.len()).map_err(|x| x.to_string()));
            println!("TRIAL classical: the door takes another's row: {:?}", e.put_edition2_statement(&a.record, None).await.map(|o| format!("{o:?}").split(' ').next().unwrap_or("").to_string()).map_err(|x| x.to_string()));
            println!("TRIAL classical: owner_of its own federation id: {:?}", ciris_persist::ask::accord_root::owner_of(dir.as_ref(), &classical.federation_id().await, ciris_persist::ask::seats::Reader::Everyone).await.map(|o| format!("{o:?}").chars().take(40).collect::<String>()).map_err(|x| x.to_string()));
        }
    }
}

/// CC 2.6.1.4 says of a study row: "The CWT sub is the record's id as text." Every probe above gave the signer as `sub`.
/// This one gives the record's id: the six rows of `p17` again, under the same signer; the row of `p02` and the two of
/// `p04` that a second reader is held to; one payload under both subs; and what the draft and the door do with a `sub`
/// that is empty, one of 130 bytes, and one that is not the row's `record`. Then the acts. CC 2.6.1.1 says: "A
/// `withdraws` or a `recants` carries the family id of its target and no `dimension`, and its `sub` is its target's. A
/// `supersedes` is a row of its own family and carries its own." Each is signed with its target's `sub` and with
/// another, and the store is asked what it holds.
#[tokio::test(flavor = "multi_thread")]
async fn p20_sub_is_the_record() {
    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }
    /// One `scores` row signed under `sub` and put through the signer's own door: its id, and what the door said.
    async fn one(p: &Party, sub: &str, family: &str, pl: &Value) -> (Option<RowId>, String) {
        any(p, sub, "scores", family, pl).await
    }
    /// The same for a row of any type.
    async fn any(p: &Party, sub: &str, row_type: &str, family: &str, pl: &Value) -> (Option<RowId>, String) {
        let d = match draft_row(&p.pen.kid, &p.pen.iss, sub, row_type, family, pl) {
            Ok(d) => d,
            Err(e) => return (None, format!("the draft is refused: {e:?}")),
        };
        let st = p.engine.sign_draft(&d).await.expect("sign");
        let id = RowId::of_statement(&st);
        let door = match p.engine.put_edition2_statement(&st, None).await {
            Ok(o) => format!("{o:?}").split(' ').next().unwrap_or("").to_string(),
            Err(e) => format!("refused: {e}"),
        };
        let state = match p.engine.submit_voice(&st).await {
            Ok(v) => format!("{v:?}").split(' ').next().unwrap_or("").to_string(),
            Err(e) => format!("not read: {e}"),
        };
        (id, format!("the door: {door}; its state: {state}"))
    }
    fn id_of(id: &Option<RowId>) -> String {
        id.as_ref().map(|i| hex(&i.0)).unwrap_or_else(|| "none".into())
    }

    // The six rows of p17, with the same signer, each under its own record's id.
    let p = party(41, "sqlite::memory:", &["user"]).await;
    p.engine.put_edition2_statement(&p.record, None).await.expect("record");
    println!("TRIAL sub vector: the signer's iss and author: {}; each row's sub is its record", p.pen.iss);
    let mut ids: Vec<[u8; 32]> = vec![];
    for (name, blob) in [("trial.vector.a", &b"a"[..]), ("trial.vector.b", &b"b"[..]), ("trial.vector.c", &b"c"[..])] {
        let pl = payload(&good(name, blob), &p.pen.iss);
        let (id, said) = one(&p, name, "study:statement", &pl).await;
        println!("TRIAL sub vector: {name}, study:statement: payload {}", hex(&ciris_verify_core::cde::encode(&pl)));
        println!("TRIAL sub vector: {name}, study:statement: row id {}; {said}", id_of(&id));
        ids.push(id.expect("an id").0);
    }
    let mut link = good("trial.vector.d", b"d1");
    link.dimension = Some("study:link:v1".into());
    link.score = Some(-1_000_000);
    link.evidence = vec![b"d1".to_vec(), b"d2".to_vec()];
    link.cites = vec![ids[0], ids[1], ids[2]];
    let mut follows = good("trial.vector.a", b"a2");
    follows.prev = Some(ids[0]);
    follows.cites = vec![ids[1]];
    follows.at = T0 + 1;
    let mut alone = good("trial.vector.b", b"b2");
    alone.prev = Some(ids[1]);
    alone.at = T0 + 1;
    for (label, record, family, r) in [
        ("trial.vector.d", "trial.vector.d", "study:link", link),
        ("trial.vector.a, the row that follows and cites one", "trial.vector.a", "study:statement", follows),
        ("trial.vector.b, the row that follows and cites nothing", "trial.vector.b", "study:statement", alone),
    ] {
        let pl = payload(&r, &p.pen.iss);
        let (id, said) = one(&p, record, family, &pl).await;
        println!("TRIAL sub vector: {label}, {family}: payload {}", hex(&ciris_verify_core::cde::encode(&pl)));
        println!("TRIAL sub vector: {label}, {family}: row id {}; {said}", id_of(&id));
    }
    println!("TRIAL sub vector: every row above has asserted_at {T0}, but the two that follow, which have {}", T0 + 1);
    println!("TRIAL sub vector: a digest is the SHA-256 of the bytes a, b, c, d1, d2, a2 or b2; d cites a, b and c");

    // One payload under both subs: two rows.
    let pl = payload(&good("trial.sub.both", b"both"), &p.pen.iss);
    let (as_signer, said_signer) = one(&p, &p.pen.iss, "study:statement", &pl).await;
    let (as_record, said_record) = one(&p, "trial.sub.both", "study:statement", &pl).await;
    println!("TRIAL sub: one payload, sub the signer: row id {}; {said_signer}", id_of(&as_signer));
    println!("TRIAL sub: one payload, sub the record: row id {}; {said_record}", id_of(&as_record));
    let dir = p.engine.federation_directory();
    if let Some(id) = &as_record {
        match load_row(dir.as_ref(), id).await {
            Ok(Loaded::Row(row)) => {
                let s = format!("{row:?}");
                let at = s.find("sub: ").unwrap_or(0);
                let end = s[at..].find(", ").map(|n| at + n).unwrap_or(s.len().min(at + 80));
                println!("TRIAL sub: one payload, sub the record: load_row gives {}", &s[at..end]);
            }
            Ok(other) => println!("TRIAL sub: one payload, sub the record: load_row gives {other:?}"),
            Err(e) => println!("TRIAL sub: one payload, sub the record: load_row refused: {e}"),
        }
    }

    // A sub that is not the record's id.
    let long: String = "\u{e9}".repeat(65);
    for (what, sub, record) in [
        ("an empty sub", String::new(), "trial.sub.empty".to_string()),
        ("a sub of 130 bytes, the record the same text", long.clone(), long.clone()),
        ("a sub of 130 bytes, the record another", long.clone(), "trial.sub.long".to_string()),
        ("a sub that is another record's id", "trial.sub.elsewhere".to_string(), "trial.sub.other".to_string()),
        ("a sub with a colon and a space", "trial: sub".to_string(), "trial: sub".to_string()),
    ] {
        let pl = payload(&good(&record, what.as_bytes()), &p.pen.iss);
        let (id, said) = one(&p, &sub, "study:statement", &pl).await;
        println!("TRIAL sub: {what}: row id {}; {said}", id_of(&id));
    }

    // The row of p02, and the two of p04, each under its record's id.
    let q = party(11, "sqlite::memory:", &["user"]).await;
    q.engine.put_edition2_statement(&q.record, None).await.expect("record");
    let blob = br#"{"spec":"ciris/study/0","type":"statement","id":"trial.one"}"#;
    let pl = payload(&good("trial.one", blob), &q.pen.iss);
    let (id, said) = one(&q, "trial.one", "study:statement", &pl).await;
    println!("TRIAL sub: the signer of p02 is {}", q.pen.iss);
    println!("TRIAL sub: trial.one at self, as in p02: row id {}; {said}", id_of(&id));

    let w = party(13, "sqlite::memory:", &["user"]).await;
    w.engine.put_edition2_statement(&w.record, None).await.expect("record");
    println!("TRIAL sub: the signer of p04 is {}", w.pen.iss);
    let wdir = w.engine.federation_directory();
    for (i, scope) in [(1, "self"), (2, "federation")] {
        let record = format!("trial.place{i}");
        let mut r = good(&record, format!("blob {i}").as_bytes());
        r.scope = Some(scope.to_owned());
        let pl = payload(&r, &w.pen.iss);
        let (id, said) = one(&w, &record, "study:statement", &pl).await;
        println!("TRIAL sub: {record} at {scope}, as in p04: row id {}; {said}", id_of(&id));
        if let Some(id) = &id {
            println!(
                "TRIAL sub: {record} at {scope}: placement_of = {}; may_receive(a stranger) = {:?}",
                placement_of(wdir.as_ref(), id).await.map(|pl| format!("{pl:?}")).unwrap_or_else(|e| format!("refused: {e}")),
                may_receive(wdir.as_ref(), id, &"ed25519:stranger".to_string()).await.map_err(|e| e.to_string())
            );
        }
    }

    // The acts, on rows whose sub is their record.
    let a = party(45, "sqlite::memory:", &["user"]).await;
    a.engine.put_edition2_statement(&a.record, None).await.expect("record");
    let adir = a.engine.federation_directory();
    println!("TRIAL sub act: the signer is {}", a.pen.iss);
    let names = ["trial.act.a", "trial.act.b", "trial.act.c", "trial.act.d", "trial.act.e", "trial.act.f", "trial.act.g", "trial.act.h"];
    let mut targets: Vec<RowId> = vec![];
    for name in names {
        let pl = payload(&good(name, name.as_bytes()), &a.pen.iss);
        let (id, said) = one(&a, name, "study:statement", &pl).await;
        println!("TRIAL sub act: {name}, a plain row under its record: row id {}; {said}", id_of(&id));
        targets.push(id.expect("an id"));
    }
    let base = |at: u64| vec![(t("asserted_at"), Value::Uint(at)), (t("author"), t(&a.pen.iss)), (t("cohort_scope"), t("self"))];
    let target = |id: &RowId| (t("refs"), sorted_map(vec![(t("target"), row_ref(&id.0))]));
    let iss = a.pen.iss.clone();
    let mut acts: Vec<(String, &str, String, Value)> = vec![];
    for (label, row_type, n, sub) in [
        ("a withdraws of a, its sub its target's", "withdraws", 0usize, names[0].to_string()),
        ("a withdraws of b, its sub the signer", "withdraws", 1, iss.clone()),
        ("a recants of c, its sub its target's", "recants", 2, names[2].to_string()),
        ("a recants of d, its sub the id of another record", "recants", 3, "trial.act.elsewhere".to_string()),
    ] {
        let mut m = base(T0 + 3);
        m.push(target(&targets[n]));
        acts.push((label.to_string(), row_type, sub, sorted_map(m)));
    }
    for (label, n, record, sub) in [
        ("a supersedes of e that states e again, its sub its record", 4usize, names[4], names[4].to_string()),
        ("a supersedes of f that states f again, its sub the signer", 5, names[5], iss.clone()),
        ("a supersedes of g that states another record, its sub that record", 6, "trial.act.other", "trial.act.other".to_string()),
    ] {
        let mut r = good(record, b"again");
        r.at = T0 + 5;
        let Value::Map(mut m) = payload(&r, &a.pen.iss) else { panic!("a map") };
        m.push(target(&targets[n]));
        acts.push((label.to_string(), "supersedes", sub, sorted_map(m)));
    }
    for (label, row_type, sub, pl) in &acts {
        let (id, said) = any(&a, sub, row_type, "study:statement", pl).await;
        println!("TRIAL sub act: {label}: payload {}", hex(&ciris_verify_core::cde::encode(pl)));
        println!("TRIAL sub act: {label}: row id {}; {said}", id_of(&id));
        if let Some(id) = &id {
            match load_row(adir.as_ref(), id).await {
                Ok(Loaded::Row(r)) => println!(
                    "TRIAL sub act: {label}: held as type {}, sub {:?}, under {:?}; concluded: {:?}",
                    r.row_type,
                    r.sub,
                    r.refs.iter().map(|n| n.role.clone()).collect::<Vec<_>>(),
                    ciris_persist::ask::seats::row_concluded(adir.as_ref(), id).await.map_err(|e| e.to_string())
                ),
                Ok(_) => println!("TRIAL sub act: {label}: load_row gives no row"),
                Err(e) => println!("TRIAL sub act: {label}: load_row: {e}"),
            }
        }
    }
    // The engine's own draft of a withdrawal, given its target's sub.
    let kid_hex = hex(&a.pen.kid);
    match a.engine.statement_draft("withdraws", &serde_json::json!({}), &a.pen.iss, &kid_hex, names[7], T0 + 3, Some(&targets[7].hex())).await {
        Ok(d) => {
            let st = a.engine.sign_draft(&d).await.expect("sign");
            let id = RowId::of_statement(&st).expect("an id");
            let out = a.engine.put_edition2_statement(&st, None).await.map(|o| format!("{o:?}").split(' ').next().unwrap_or("").to_string()).map_err(|e| e.to_string());
            println!("TRIAL sub act: the engine's own withdraws of h, given its target's sub: row id {}; the door: {out:?}", hex(&id.0));
            if let Ok(Loaded::Row(r)) = load_row(adir.as_ref(), &id).await {
                println!(
                    "TRIAL sub act: the engine's own withdraws of h: type {}, family {}, sub {:?}, payload {}",
                    r.row_type,
                    r.family,
                    r.sub,
                    r.payload.as_ref().map(|v| hex(&ciris_verify_core::cde::encode(v))).unwrap_or_default()
                );
            }
        }
        Err(e) => println!("TRIAL sub act: the engine's own withdraws of h: the draft is refused: {e}"),
    }
    println!("TRIAL sub act: a plain row has asserted_at {T0}, a withdraws and a recants {}, a supersedes {}", T0 + 3, T0 + 5);
    println!("TRIAL sub act: a plain row's digest is the SHA-256 of its record's id as bytes, and a supersedes has the one of the bytes again");
}
