//! A trial for brief 3, "the words": what CIRISPersist does with the bytes a study row cites. One test file, run inside
//! a checkout of CIRISPersist. Nothing is asserted: every finding is a line that starts with `TRIAL`. Its keys are made
//! from fixed bytes and guard nothing. The helpers are those of `design/briefs/node_trial/study_trial.rs`.
#![cfg(feature = "sqlite")]

use ciris_keyring::MlDsa65SoftwareSigner;
use ciris_persist::ask::audience::{may_receive, placement_of};
use ciris_persist::ask::blobs::{may_offer_blob, may_receive_blob, own_receipt};
use ciris_persist::ask::chunks::plan_file;
use ciris_persist::ask::produce::{
    file_row, found_room, further_voice, ContentFacts, FileAddress, FileBody, Founder, Founding, GroupKind, Pen, RoomVoice,
};
use ciris_persist::federation::custody_ack::CustodyState;
use ciris_persist::present::k5::copy::{LinkFacts, Want};
use ciris_persist::present::k5::planes::LinkShaping;
use ciris_persist::federation::edition2::emit::{key_record_draft, Draft};
use ciris_persist::federation::edition2::names::RowId;
use ciris_persist::federation::edition2::produce::{composite_public_key, signer_identity};
use ciris_persist::signing::LocalSigner;
use ciris_persist::Engine;
use ed25519_dalek::SigningKey;
use sha2::{Digest, Sha256};
use std::sync::Arc;

const T0: u64 = 1_790_000_000_000;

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

fn sha(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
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

fn an_hour_ago() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    now - 3_600_000
}

/// Everything a store holds of the rows `who` signed, put at another store. How many statements the other took.
async fn carry_signed(from: &Engine, to: &Engine, who: &str) -> usize {
    let dir = from.federation_directory();
    let mut moved = 0usize;
    for id in ciris_persist::ask::rows::rows_by_signer(dir.as_ref(), who).await.unwrap_or_default() {
        for st in dir.edition2_voices(&id).await.unwrap_or_default() {
            if to.put_edition2_statement(&st, None).await.is_ok() {
                moved += 1;
            }
        }
    }
    moved
}

/// A node with a key of its own, bound to `owner` at federation scope by the owner's signature.
async fn bound_node(label: &str, seed: u8, owner: &Engine, owner_ref: &str, owner_record: &[Vec<u8>]) -> (Engine, Pen, String) {
    let sig = bare_signer(seed);
    let node_ref = sig.federation_id().await;
    let node = Engine::with_signer_pre_genesis(sig.clone(), "sqlite::memory:").await.expect("node engine");
    println!("TRIAL {label}: registers as node: {:?}", node.register_self_federation_key("node", None, None).await.map(|_| "ok").map_err(|e| e.to_string()));
    for st in owner_record {
        node.put_edition2_statement(st, None).await.expect("the owner's record at the node");
    }
    let draft = node
        .owner_binding_draft(
            &node_ref,
            &["infra:serve".to_owned()],
            owner_ref,
            &hex::encode(ciris_verify_core::edition2::identity_ref_thumbprint(owner_ref).expect("an identity-ref")),
            &ciris_persist::ask::produce::BindingScope::Federation,
            None,
            now_ms(),
        )
        .await;
    match draft {
        Ok(d) => {
            let st = owner.sign_draft(&d).await.expect("owner signs");
            println!("TRIAL {label}: its binding to its owner: {:?}", node.submit_owner_binding(&st).await.map(|_| "ok").map_err(|e| e.to_string()));
        }
        Err(e) => println!("TRIAL {label}: the binding draft is refused: {e}"),
    }
    let (kid, iss) = signer_identity(&sig).await.expect("identity");
    (node, Pen { kid, iss }, node_ref)
}

/// A person with a store of their own, registered as a user now.
async fn person(label: &str, seed: u8) -> (Engine, Pen, String, Vec<Vec<u8>>) {
    let sig = bare_signer(seed);
    let reference = sig.federation_id().await;
    let engine = Engine::with_signer(sig.clone(), "sqlite::memory:").await.expect("a person's engine");
    println!("TRIAL {label}: registers as user: {:?}", engine.register_self_federation_key("user", None, None).await.map(|_| "ok").map_err(|e| e.to_string()));
    let (kid, iss) = signer_identity(&sig).await.expect("identity");
    let record = statements_about(&engine, "key:record", &reference).await;
    (engine, Pen { kid, iss }, reference, record)
}

/// Two people in a room. The first owns two nodes, the second one. A stranger with a node of their own.
struct Scene {
    owner: Engine,
    owner_pen: Pen,
    node1: Engine,
    node1_pen: Pen,
    node2: Engine,
    node2_pen: Pen,
    member: Engine,
    member_pen: Pen,
    node3: Engine,
    node3_pen: Pen,
    stranger_pen: Pen,
    group: String,
    head: RowId,
    at: u64,
}

impl Scene {
    fn stores(&self) -> [(&'static str, &Engine); 5] {
        [("the owner's", &self.owner), ("node 1's", &self.node1), ("node 2's", &self.node2), ("the member's", &self.member), ("node 3's", &self.node3)]
    }

    fn who(&self) -> [(&'static str, String); 7] {
        [
            ("the owner", self.owner_pen.iss.clone()),
            ("node 1, the owner's", self.node1_pen.iss.clone()),
            ("node 2, the owner's", self.node2_pen.iss.clone()),
            ("the member", self.member_pen.iss.clone()),
            ("node 3, the member's", self.node3_pen.iss.clone()),
            ("the stranger", self.stranger_pen.iss.clone()),
            ("an unknown key", "urn:ietf:params:oauth:ckt:sha-256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".to_owned()),
        ]
    }

    fn facts(&self, after_ms: u64) -> ContentFacts<'_> {
        ContentFacts {
            kind: GroupKind::Community,
            group: &self.group,
            head: &self.head.0,
            prev: None,
            further_prev: &[],
            answers: None,
            voice: RoomVoice::Public,
            asserted_at_ms: self.at + after_ms,
        }
    }
}

async fn scene(label: &str) -> Option<Scene> {
    let (owner, owner_pen, owner_ref, owner_record) = person(&format!("{label}: the owner"), 0x41).await;
    let (member, member_pen, member_ref, member_record) = person(&format!("{label}: the member"), 0x43).await;
    let (stranger, stranger_pen, _stranger_ref, stranger_record) = person(&format!("{label}: the stranger"), 0x44).await;
    let (node1, node1_pen, node1_ref) = bound_node(&format!("{label}: node 1"), 0x42, &owner, &owner_ref, &owner_record).await;
    let (node2, node2_pen, node2_ref) = bound_node(&format!("{label}: node 2"), 0x45, &owner, &owner_ref, &owner_record).await;
    let (node3, node3_pen, node3_ref) = bound_node(&format!("{label}: node 3"), 0x46, &member, &member_ref, &member_record).await;
    drop(stranger);

    // Every row below is dated after every key was registered, and is in the past when it is put.
    let at = now_ms();
    std::thread::sleep(std::time::Duration::from_millis(1200));
    let founders = vec![Founder { key: owner_pen.iss.clone(), role: None }, Founder { key: member_pen.iss.clone(), role: None }];
    let nonce = sha(format!("words trial: the room of {label}").as_bytes());
    let founded = match found_room(
        &owner_pen,
        &Founding {
            kind: GroupKind::Community,
            name: "words trial",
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
            println!("TRIAL {label}: found_room refused: {e}");
            return None;
        }
    };
    let fa = owner.sign_draft(&founded.draft).await.expect("sign");
    let fb = match further_voice(&fa, &member_pen) {
        Ok(d) => member.sign_draft(&d).await.expect("sign"),
        Err(e) => {
            println!("TRIAL {label}: further_voice refused: {e}");
            return None;
        }
    };
    let Some(head) = RowId::of_statement(&fa) else {
        println!("TRIAL {label}: the founding has no row id");
        return None;
    };
    let s = Scene {
        owner,
        owner_pen,
        node1,
        node1_pen,
        node2,
        node2_pen,
        member,
        member_pen,
        node3,
        node3_pen,
        stranger_pen,
        group: founded.group.clone(),
        head,
        at,
    };

    // Every store is given the same statements: the key records, the three bindings, the founding and the second voice.
    let mut common: Vec<Vec<u8>> = vec![];
    common.extend(owner_record.iter().cloned());
    common.extend(member_record.iter().cloned());
    common.extend(stranger_record.iter().cloned());
    common.extend(statements_about(&s.node1, "key:record", &node1_ref).await);
    common.extend(statements_about(&s.node2, "key:record", &node2_ref).await);
    common.extend(statements_about(&s.node3, "key:record", &node3_ref).await);
    for (name, e) in s.stores() {
        let mut refused = 0usize;
        for st in &common {
            if let Err(err) = e.put_edition2_statement(st, None).await {
                refused += 1;
                println!("TRIAL {label}: at {name} store, a key record is refused: {err}");
            }
        }
        let b1 = carry_signed(&s.node1, e, &owner_ref).await;
        let b2 = carry_signed(&s.node2, e, &owner_ref).await;
        let b3 = carry_signed(&s.node3, e, &member_ref).await;
        let f = e.put_edition2_statement(&fa, None).await.map(|o| format!("{o:?}")).unwrap_or_else(|e| format!("refused: {e}"));
        let v = e.put_edition2_statement(&fb, None).await.map(|o| format!("{o:?}")).unwrap_or_else(|e| format!("refused: {e}"));
        println!(
            "TRIAL {label}: at {name} store: {} key record statement(s) put, {refused} refused; statements of bindings taken: {b1}, {b2}, {b3}; the founding: {}; the second voice: {}",
            common.len(),
            &f[..f.len().min(60)],
            &v[..v.len().min(60)]
        );
    }
    Some(s)
}

/// What a store says of a file row and of its bytes.
async fn file_at(label: &str, e: &Engine, statement: &[u8], digest: &[u8; 32], who: &[(&'static str, String)]) {
    state_at(label, e, statement).await;
    let dir = e.federation_directory();
    if let Some(id) = RowId::of_statement(statement) {
        match placement_of(dir.as_ref(), &id).await {
            Ok(pl) => {
                let s = format!("{pl:?}");
                println!("TRIAL {label}: placement_of = {}", &s[..s.len().min(200)]);
            }
            Err(e) => println!("TRIAL {label}: placement_of refused: {e}"),
        }
        let mut said = vec![];
        for (name, key) in who {
            said.push(format!("{name}: {}", may_receive(dir.as_ref(), &id, key).await.map(|m| format!("{m:?}")).unwrap_or_else(|e| format!("refused: {e}"))));
        }
        println!("TRIAL {label}: may_receive: {}", said.join("; "));
    }
    println!("TRIAL {label}: file_bytes(the digest) = {:?}", e.file_bytes(digest).await.map(|o| o.map(|x| x.len())).map_err(|e| e.to_string()));
}

/// A file row in the room signed by a node's key, and one signed by its owner's: what the door says of each, who may
/// receive it, and whether another store gives the bytes back.
#[tokio::test(flavor = "multi_thread")]
async fn w01_a_nodes_key_in_its_owners_room() {
    let Some(s) = scene("words node").await else { return };
    let who = s.who();
    let body = FileBody::Public { format: "application/json", name: "words.trial.json", codec: None };
    for (signer, pen, engine, blob) in [
        ("node 1's key", &s.node1_pen, &s.node1, br#"{"spec":"ciris/study/0","type":"statement","id":"words.by.node","statement":"signed by a node"}"#.as_slice()),
        ("the owner's key", &s.owner_pen, &s.owner, br#"{"spec":"ciris/study/0","type":"statement","id":"words.by.owner","statement":"signed by a person"}"#.as_slice()),
    ] {
        let digest_text = format!("sha256:{}", hex::encode(sha(blob)));
        let fr = match file_row(pen, FileAddress::Digest(&digest_text), blob.len() as u64, Some(blob), &body, &s.facts(200)) {
            Ok(bd) => engine.sign_draft(&bd.draft).await.expect("sign"),
            Err(e) => {
                println!("TRIAL words node: a file row by {signer}: file_row refused: {e}");
                continue;
            }
        };
        println!("TRIAL words node: a file row by {signer}: {} bytes in a statement of {}", blob.len(), fr.len());
        for (name, e) in s.stores() {
            file_at(&format!("words node: a file row by {signer}, at {name} store"), e, &fr, &sha(blob), &who).await;
        }
    }
}

/// Bytes that are no text and repeat nowhere soon: SHA-256 in counter mode.
fn noise(seed: &str, len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len + 32);
    let mut i = 0u64;
    while out.len() < len {
        let mut h = Sha256::new();
        h.update(seed.as_bytes());
        h.update(i.to_be_bytes());
        out.extend_from_slice(&h.finalize());
        i += 1;
    }
    out.truncate(len);
    out
}

/// A `file-` stream id as CIRISPersist's own `tests/chunked_files.rs` makes one (CC 5.3.3.8).
fn stream_id(producer: &str, nonce: &[u8; 32]) -> String {
    let mut h = Sha256::new();
    h.update(b"ciris:file-stream:v1");
    h.update((producer.len() as u16).to_be_bytes());
    h.update(producer.as_bytes());
    h.update(nonce);
    format!("file-{}", hex::encode(h.finalize()))
}

/// Files of four sizes in the room, signed by the owner at the owner's store: in the row, as one blob, and in chunks.
/// What each statement weighs, and what the member's node gives back once it holds the statements and the bytes.
#[tokio::test(flavor = "multi_thread")]
async fn w02_sizes() {
    let Some(s) = scene("words sizes").await else { return };
    let body = FileBody::Public { format: "application/octet-stream", name: "words.sizes.bin", codec: None };
    let mut n = 0u64;
    for len in [1usize, 6_171, 16_384, 16_385, 65_536, 582_665] {
        let bytes = noise(&format!("words sizes {len}"), len);
        let d = sha(&bytes);
        let digest_text = format!("sha256:{}", hex::encode(d));
        // (1) the bytes in the row
        n += 10;
        match file_row(&s.owner_pen, FileAddress::Digest(&digest_text), len as u64, Some(&bytes), &body, &s.facts(300 + n)) {
            Ok(bd) => {
                let fr = s.owner.sign_draft(&bd.draft).await.expect("sign");
                println!("TRIAL words sizes: {len} bytes in the row: a statement of {} bytes", fr.len());
                state_at(&format!("words sizes: {len} bytes in the row, at the owner's store"), &s.owner, &fr).await;
                state_at(&format!("words sizes: {len} bytes in the row, at node 3's store"), &s.node3, &fr).await;
                println!(
                    "TRIAL words sizes: {len} bytes in the row: file_bytes at the owner's store {:?}, at node 3's store {:?}",
                    s.owner.file_bytes(&d).await.map(|o| o.map(|x| x == bytes)).map_err(|e| e.to_string()),
                    s.node3.file_bytes(&d).await.map(|o| o.map(|x| x == bytes)).map_err(|e| e.to_string())
                );
            }
            Err(e) => println!("TRIAL words sizes: {len} bytes in the row: file_row refused: {e}"),
        }
        // (2) one blob, named by its digest, the bytes beside the row
        n += 10;
        let other = noise(&format!("words sizes {len} as a blob"), len);
        let od = sha(&other);
        let otext = format!("sha256:{}", hex::encode(od));
        match file_row(&s.owner_pen, FileAddress::Digest(&otext), len as u64, None, &body, &s.facts(300 + n)) {
            Ok(bd) => {
                let fr = s.owner.sign_draft(&bd.draft).await.expect("sign");
                println!("TRIAL words sizes: {len} bytes as one blob: a statement of {} bytes", fr.len());
                let Some(id) = RowId::of_statement(&fr) else { continue };
                for (name, e) in [("the owner's", &s.owner), ("node 3's", &s.node3)] {
                    state_at(&format!("words sizes: {len} bytes as one blob, at {name} store"), e, &fr).await;
                    let before = e.file_bytes(&od).await.map(|o| o.map(|x| x.len())).map_err(|e| e.to_string());
                    let put = e.put_file_bytes(&id, &other).await.map(|o| format!("{o:?}")).unwrap_or_else(|e| format!("refused: {e}"));
                    let after = e.file_bytes(&od).await.map(|o| o.map(|x| x == other)).map_err(|e| e.to_string());
                    println!(
                        "TRIAL words sizes: {len} bytes as one blob, at {name} store: file_bytes before {before:?}; put_file_bytes: {}; file_bytes after, the same bytes: {after:?}",
                        &put[..put.len().min(40)]
                    );
                }
            }
            Err(e) => println!("TRIAL words sizes: {len} bytes as one blob: file_row refused: {e}"),
        }
        // (3) in chunks of 65,536 bytes, as a stream the owner seals
        n += 10;
        let third = noise(&format!("words sizes {len} in chunks"), len);
        let sid = stream_id(&s.owner_pen.iss, &sha(format!("words sizes stream {len}").as_bytes()));
        let plan = match plan_file(&sid, &third, 65_536, None) {
            Ok(p) => p,
            Err(e) => {
                println!("TRIAL words sizes: {len} bytes in chunks: plan_file refused: {e}");
                continue;
            }
        };
        let count = plan.chunks.len() as u64;
        let head = match s.owner.sign_stream_sth(&sid, &plan.leaves(), count).await {
            Ok(h) => h,
            Err(e) => {
                println!("TRIAL words sizes: {len} bytes in chunks: the head is refused: {e}");
                continue;
            }
        };
        match file_row(&s.owner_pen, FileAddress::Stream(&sid), plan.size, None, &body, &s.facts(300 + n)) {
            Ok(bd) => {
                let fr = s.owner.sign_draft(&bd.draft).await.expect("sign");
                println!("TRIAL words sizes: {len} bytes in chunks: {count} chunk(s), a manifest of {} bytes, a statement of {} bytes", plan.manifest.len(), fr.len());
                let Some(id) = RowId::of_statement(&fr) else { continue };
                for (name, e) in [("the owner's", &s.owner), ("node 3's", &s.node3)] {
                    state_at(&format!("words sizes: {len} bytes in chunks, at {name} store"), e, &fr).await;
                    let m = e.put_file_manifest(&id, &plan.manifest, &head).await.map(|o| format!("{o:?}")).unwrap_or_else(|e| format!("refused: {e}"));
                    let mut outs = std::collections::BTreeMap::<String, usize>::new();
                    for (i, c) in plan.chunks.iter().enumerate() {
                        let o = e.put_file_chunk(&id, i as u64, c).await.map(|o| format!("{o:?}")).unwrap_or_else(|e| format!("refused: {e}"));
                        *outs.entry(o[..o.len().min(30)].to_owned()).or_default() += 1;
                    }
                    let back = e.read_file(&id, &[]).await.map(|o| o.map(|x| x == third)).map_err(|e| e.to_string());
                    println!(
                        "TRIAL words sizes: {len} bytes in chunks, at {name} store: the manifest: {}; the chunks: {outs:?}; read_file, the same bytes: {back:?}",
                        &m[..m.len().min(40)]
                    );
                }
            }
            Err(e) => println!("TRIAL words sizes: {len} bytes in chunks: file_row refused: {e}"),
        }
    }
}

fn link(to: &str, whole_size: u64) -> LinkFacts<String> {
    LinkFacts { attributed: Some(to.to_owned()), key_matches_row: true, announced: false, shaping: LinkShaping::None, wants: Want::Bytes, whole_size }
}

/// One blob of 20,000 bytes that a file row of the owner names, its bytes held at node 1. May node 1 offer it, and to
/// whom: with no receipt, then with node 1's own receipt that it holds the bytes. And may node 3 take it from node 1.
#[tokio::test(flavor = "multi_thread")]
async fn w03_the_gates_on_a_blob() {
    let Some(s) = scene("words gates").await else { return };
    let body = FileBody::Public { format: "application/octet-stream", name: "words.gates.bin", codec: None };
    let bytes = noise("words gates", 20_000);
    let d = sha(&bytes);
    let digest_text = format!("sha256:{}", hex::encode(d));
    let fr = match file_row(&s.owner_pen, FileAddress::Digest(&digest_text), bytes.len() as u64, None, &body, &s.facts(300)) {
        Ok(bd) => s.owner.sign_draft(&bd.draft).await.expect("sign"),
        Err(e) => {
            println!("TRIAL words gates: file_row refused: {e}");
            return;
        }
    };
    let Some(id) = RowId::of_statement(&fr) else { return };
    for (name, e) in s.stores() {
        state_at(&format!("words gates: the file row at {name} store"), e, &fr).await;
    }
    println!("TRIAL words gates: the bytes at node 1's store: {:?}", s.node1.put_file_bytes(&id, &bytes).await.map(|o| format!("{o:?}")[..6].to_owned()).map_err(|e| e.to_string()));
    let size = bytes.len() as u64;
    let who = s.who();
    let dir1 = s.node1.federation_directory();
    let offers = |label: &'static str| {
        let dir1 = dir1.clone();
        let who = who.clone();
        let me = s.node1_pen.iss.clone();
        async move {
            let mut said = vec![];
            for (name, key) in &who {
                let v = may_offer_blob(dir1.as_ref(), &me, key, &d, &link(key, size), true).await;
                said.push(format!("{name}: {}", v.map(|v| v.word().to_owned()).unwrap_or_else(|e| format!("refused: {e}"))));
            }
            println!("TRIAL words gates: {label}: may node 1 offer the blob to: {}", said.join("; "));
        }
    };
    offers("with no receipt").await;

    // Node 1's own receipt: it holds the bytes.
    match own_receipt(dir1.as_ref(), &s.node1_pen, &id, CustodyState::Here, RoomVoice::Public, s.at + 600).await {
        Ok(draft) => {
            let here = s.node1.sign_draft(&draft).await.expect("sign");
            println!("TRIAL words gates: node 1's receipt is a statement of {} bytes", here.len());
            for (name, e) in s.stores() {
                state_at(&format!("words gates: node 1's receipt at {name} store"), e, &here).await;
            }
        }
        Err(e) => println!("TRIAL words gates: node 1's receipt: the draft is refused: {e}"),
    }
    offers("with node 1's own receipt").await;

    // The owner's receipt, signed by the person and not by the node that holds the bytes.
    match own_receipt(s.owner.federation_directory().as_ref(), &s.owner_pen, &id, CustodyState::Here, RoomVoice::Public, s.at + 700).await {
        Ok(draft) => {
            let here = s.owner.sign_draft(&draft).await.expect("sign");
            for (name, e) in s.stores() {
                state_at(&format!("words gates: the owner's receipt at {name} store"), e, &here).await;
            }
        }
        Err(e) => println!("TRIAL words gates: the owner's receipt: the draft is refused: {e}"),
    }
    offers("with the owner's receipt too").await;

    for (name, e, me) in [("node 3, the member's", &s.node3, &s.node3_pen.iss), ("node 2, the owner's", &s.node2, &s.node2_pen.iss)] {
        let dir = e.federation_directory();
        let mut said = vec![];
        for (from_name, from) in [("node 1", &s.node1_pen.iss), ("the owner", &s.owner_pen.iss), ("the stranger", &s.stranger_pen.iss)] {
            let v = may_receive_blob(dir.as_ref(), me, from, &d, &link(from, size)).await;
            said.push(format!("{from_name}: {}", v.map(|v| v.word().to_owned()).unwrap_or_else(|e| format!("refused: {e}"))));
        }
        println!("TRIAL words gates: may {name} take the blob from: {}", said.join("; "));
        let put = e.put_file_bytes(&id, &bytes).await.map(|o| format!("{o:?}")[..6].to_owned()).map_err(|e| e.to_string());
        println!("TRIAL words gates: at {name} store, put_file_bytes: {put:?}; file_bytes, the same bytes: {:?}", e.file_bytes(&d).await.map(|o| o.map(|x| x == bytes)).map_err(|e| e.to_string()));
    }
}
