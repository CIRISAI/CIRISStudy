
// ---- Appended for CIRISStudy's trial for brief 3, "the words". Everything above this line is CIRISPersist's own
// ---- `tests/blob_gate_private_room.rs` at v63.4.2, unchanged. Nothing is asserted below: each finding is a line
// ---- that starts with `TRIAL`.

/// A study row placed at the private room, signed by node A's own key. Node A is bound to its person and, in the
/// room, owned by the founder's room key. What the door says, who may receive the row, and whether the replication
/// verbs hand it to the member's node.
#[test]
fn words_trial_a_study_row_placed_at_a_private_room() {
    big(|| async {
        use ciris_persist::ask::audience::may_receive;
        use ciris_persist::federation::edition2::emit::{draft_row, sorted_map};
        use ciris_verify_core::cde::Value;
        let w = pair("sqlite::memory:", "sqlite::memory:").await;
        seed(&w).await;
        let t = |s: &str| Value::Text(s.to_owned());
        let dir_a = w.store_a.federation_directory();
        let peers: [(&str, &str); 6] = [
            ("node A, the signer", w.na.pen.iss.as_str()),
            ("node B, the member's", w.nb.pen.iss.as_str()),
            ("node X, a stranger's", w.nx.pen.iss.as_str()),
            ("the founder's room key", w.ra.pen.iss.as_str()),
            ("the member's room key", w.rb.pen.iss.as_str()),
            ("the member, the person", w.pb.pen.iss.as_str()),
        ];
        for (label, record, scope, in_room) in [
            ("a study row at the private room", "words.private.room", "community", true),
            ("a study row at self, for comparison", "words.private.self", "self", false),
        ] {
            let blob = format!(r#"{{"spec":"ciris/study/0","type":"statement","id":"{record}","statement":"a record"}}"#);
            let digest = Value::Array(vec![Value::Nint(15), Value::Bytes(sha2::Sha256::digest(blob.as_bytes()).to_vec())]);
            let mut m = vec![
                (t("asserted_at"), Value::Uint(2_000)),
                (t("author"), t(&w.na.pen.iss)),
                (t("dimension"), t("study:statement:v1")),
                (t("record"), t(record)),
                (t("score"), Value::Uint(1_000_000)),
                (t("spec"), t("ciris/study/0")),
                (t("evidence_refs"), Value::Array(vec![digest])),
                (t("cohort_scope"), t(scope)),
            ];
            if in_room {
                m.push((t("community_id"), t(&w.group)));
            }
            let payload = sorted_map(m);
            let draft = match draft_row(&w.na.pen.kid, &w.na.pen.iss, record, "scores", "study:statement", &payload) {
                Ok(d) => d,
                Err(e) => {
                    println!("TRIAL words private: {label}: the draft is refused: {e:?}");
                    continue;
                }
            };
            let st = w.na.engine.sign_draft(&draft).await.expect("sign");
            match w.store_a.put_edition2_statement(&st, None).await {
                Ok(out) => println!("TRIAL words private: {label}: node A's door took it: {out:?}"),
                Err(e) => {
                    println!("TRIAL words private: {label}: node A's door refused it: {e}");
                    continue;
                }
            }
            match w.store_a.submit_voice(&st).await {
                Ok(v) => println!("TRIAL words private: {label}: its state at node A: {v:?}"),
                Err(e) => println!("TRIAL words private: {label}: its state could not be read: {e}"),
            }
            let Some(id) = RowId::of_statement(&st) else { continue };
            let mut said = vec![];
            for (name, key) in &peers {
                let v = may_receive(dir_a.as_ref(), &id, &(*key).to_owned()).await;
                said.push(format!("{name}: {}", v.map(|m| format!("{m:?}")).unwrap_or_else(|e| format!("refused: {e}"))));
            }
            println!("TRIAL words private: {label}: may_receive, asked at node A: {}", said.join("; "));
            for (name, to_node, to) in [("node B, the member's", &w.nb, &w.store_b)] {
                match w.store_a.statement_for_peer(&to_node.pen.iss, &id).await {
                    Ok(Some(sent)) => {
                        let out = to.apply_replicated_statement_from(&sent, &id.0, &w.na.pen.iss).await;
                        println!(
                            "TRIAL words private: {label}: sent to {name} by the replication verbs: {}",
                            out.map(|o| format!("{o:?}")).unwrap_or_else(|e| format!("refused: {e}"))
                        );
                        match to.submit_voice(&sent).await {
                            Ok(v) => println!("TRIAL words private: {label}: its state at {name}: {v:?}"),
                            Err(e) => println!("TRIAL words private: {label}: its state at {name} could not be read: {e}"),
                        }
                    }
                    Ok(None) => println!("TRIAL words private: {label}: statement_for_peer({name}) = None: node A has nothing to send that peer"),
                    Err(e) => println!("TRIAL words private: {label}: statement_for_peer({name}) refused: {e}"),
                }
            }
        }
    });
}
