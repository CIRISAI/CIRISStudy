//! The planted faults. Each `old` is found exactly once in its file, and the program checks that before it builds.
//!
//! No plant here is a change that no script can show. `design/briefs/NODE.md`, part 5, names the changes of that
//! kind that were found, and why each shows nothing: an entry kept when the store no longer lists its row is one,
//! since no door of the pinned store drops a study row.

use crate::Plant;

#[rustfmt::skip]
pub const PLANTS: &[Plant] = &[
    // ---- 4.2, the payload ----
    Plant { name: "refs_kept_where_it_is_empty", covers: "4.2 refs", file: "row.rs",
        old: r#"if !refs.is_empty() {"#,
        new: r#"if !refs.is_empty() || line.cites.is_empty() {"# },
    Plant { name: "spec_is_the_modules_own", covers: "4.2 spec", file: "row.rs",
        old: r#"m.push((t("spec"), t(&line.spec)));"#,
        new: r#"m.push((t("spec"), t(crate::SPEC)));"# },
    Plant { name: "score_written_as_one", covers: "4.2 score", file: "row.rs",
        old: r#"m.push((t("score"), Value::int(line.score)));"#,
        new: r#"m.push((t("score"), Value::int(line.score / 1_000_000)));"# },
    Plant { name: "author_is_the_record", covers: "4.2 author", file: "row.rs",
        old: r#"m.push((t("author"), t(iss)));"#,
        new: r#"m.push((t("author"), t(&line.record)));"# },
    Plant { name: "record_is_its_files_name", covers: "4.2 record", file: "row.rs",
        old: r#"m.push((t("record"), t(&line.record)));"#,
        new: r#"m.push((t("record"), t(&format!("{}.json", line.record))));"# },
    Plant { name: "dimension_written_without_v1", covers: "4.2 dimension", file: "row.rs",
        old: r#"m.push((t("dimension"), t(&line.dimension)));"#,
        new: r#"m.push((t("dimension"), t(line.family())));"# },
    Plant { name: "asserted_at_in_seconds", covers: "4.2 asserted_at", file: "row.rs",
        old: r#"m.push((t("asserted_at"), Value::Uint(at)));"#,
        new: r#"m.push((t("asserted_at"), Value::Uint(at / 1000)));"# },
    Plant { name: "cohort_scope_always_self", covers: "4.2 cohort_scope", file: "row.rs",
        old: r#"m.push((t("cohort_scope"), t(scope)));"#,
        new: r#"m.push((t("cohort_scope"), t("self")));"# },
    Plant { name: "evidence_refs_backwards", covers: "4.2 evidence_refs", file: "row.rs",
        old: r#"let digests = line.evidence.iter().map(|d|"#,
        new: r#"let digests = line.evidence.iter().rev().map(|d|"# },
    Plant { name: "evidence_refs_the_first_alone", covers: "4.2 evidence_refs", file: "row.rs",
        old: r#"let digests = line.evidence.iter().map(|d|"#,
        new: r#"let digests = line.evidence.iter().take(1).map(|d|"# },
    Plant { name: "evidence_refs_under_another_number", covers: "4.2 evidence_refs", file: "row.rs",
        old: r#"let digests = line.evidence.iter().map(|d| Value::Array(vec![Value::Nint(15), Value::Bytes(d.to_vec())]));"#,
        new: r#"let digests = line.evidence.iter().map(|d| Value::Array(vec![Value::Nint(43), Value::Bytes(d.to_vec())]));"# },
    Plant { name: "kid_is_nothing", covers: "4.2 kid", file: "pass.rs",
        old: r#"draft_row(&round.kid, round.iss, &line.record, "scores", line.family(), payload)"#,
        new: r#"draft_row(&[0u8; 32], round.iss, &line.record, "scores", line.family(), payload)"# },
    Plant { name: "iss_is_the_kid_in_hex", covers: "4.2 iss", file: "pass.rs",
        old: r#"draft_row(&round.kid, round.iss, &line.record, "scores", line.family(), payload)"#,
        new: r#"draft_row(&round.kid, &json::hex(&round.kid), &line.record, "scores", line.family(), payload)"# },
    // The build before the mend of 2026-12-23: a row under its signer's name.
    Plant { name: "sub_is_the_signer", covers: "4.2 sub", file: "pass.rs",
        old: r#"draft_row(&round.kid, round.iss, &line.record, "scores", line.family(), payload)"#,
        new: r#"draft_row(&round.kid, round.iss, round.iss, "scores", line.family(), payload)"# },
    Plant { name: "sub_is_the_dimension", covers: "4.2 sub", file: "pass.rs",
        old: r#"draft_row(&round.kid, round.iss, &line.record, "scores", line.family(), payload)"#,
        new: r#"draft_row(&round.kid, round.iss, &line.dimension, "scores", line.family(), payload)"# },
    Plant { name: "row_type_is_another", covers: "4.2 row type", file: "pass.rs",
        old: r#"draft_row(&round.kid, round.iss, &line.record, "scores", line.family(), payload)"#,
        new: r#"draft_row(&round.kid, round.iss, &line.record, "delegates_to", line.family(), payload)"# },
    Plant { name: "family_keeps_its_v1", covers: "4.2 family", file: "pass.rs",
        old: r#"draft_row(&round.kid, round.iss, &line.record, "scores", line.family(), payload)"#,
        new: r#"draft_row(&round.kid, round.iss, &line.record, "scores", &line.dimension, payload)"# },
    Plant { name: "family_cut_one_short", covers: "4.2 family", file: "row.rs",
        old: r#"self.dimension.strip_suffix(":v1").unwrap_or(&self.dimension)"#,
        new: r#"self.dimension.strip_suffix("v1").unwrap_or(&self.dimension)"# },
    Plant { name: "also_kept_where_a_row_only_follows", covers: "4.2 also left out", file: "row.rs",
        old: r#"if !cites.is_empty() {"#,
        new: r#"if !cites.is_empty() || prev.is_some() {"# },
    Plant { name: "cites_in_the_lines_order", covers: "4.2 the order of cites", file: "row.rs",
        old: r#"        set.sort_by_key(ciris_verify_core::cde::encode);
"#,
        new: r#""# },
    Plant { name: "cites_in_the_other_order", covers: "4.2 the order of cites", file: "row.rs",
        old: r#"set.sort_by_key(ciris_verify_core::cde::encode);"#,
        new: r#"set.sort_by_key(|reference| std::cmp::Reverse(ciris_verify_core::cde::encode(reference)));"# },
    Plant { name: "prev_named_target", covers: "4.2 prev", file: "row.rs",
        old: r#"refs.push((t("prev"), row_ref(p)));"#,
        new: r#"refs.push((t("target"), row_ref(p)));"# },
    Plant { name: "prev_where_a_row_follows_nothing", covers: "4.2 prev left out", file: "row.rs",
        old: r#"if let Some(p) = prev {"#,
        new: r#"if let Some(p) = prev.or(cites.first()) {"# },
    Plant { name: "row_reference_under_another_number", covers: "4.2 a row reference", file: "row.rs",
        old: r#"Value::Array(vec![Value::Uint(2), Value::Array(vec![Value::Nint(15), Value::Bytes(id.0.to_vec())])])"#,
        new: r#"Value::Array(vec![Value::Uint(1), Value::Array(vec![Value::Nint(15), Value::Bytes(id.0.to_vec())])])"# },
    Plant { name: "row_reference_is_a_bare_digest", covers: "4.2 a row reference", file: "row.rs",
        old: r#"Value::Array(vec![Value::Uint(2), Value::Array(vec![Value::Nint(15), Value::Bytes(id.0.to_vec())])])"#,
        new: r#"Value::Array(vec![Value::Nint(15), Value::Bytes(id.0.to_vec())])"# },

    // ---- 4.3, the configuration ----
    Plant { name: "config_unreadable_is_as_no_file", covers: "4.3 unreadable", file: "lib.rs",
        old: r#"            Err(word) => Configured::Refused(word),"#,
        new: r#"            Err("unreadable") => Configured::NoFile,
            Err(word) => Configured::Refused(word),"# },
    Plant { name: "config_no_object_is_called_spec", covers: "4.3 unreadable", file: "lib.rs",
        old: r#"    let Value::Obj(members) = &value else {
        return Err("unreadable");
    };"#,
        new: r#"    let Value::Obj(members) = &value else {
        return Err("spec");
    };"# },
    Plant { name: "config_member_not_named_is_taken", covers: "4.3 member", file: "lib.rs",
        old: r#"if !named(members, &["spec", "every_seconds", "blobs", "stores"]) || !stores_named {"#,
        new: r#"if !stores_named {"# },
    Plant { name: "config_store_member_not_named_is_taken", covers: "4.3 member", file: "lib.rs",
        old: r#"if !named(members, &["spec", "every_seconds", "blobs", "stores"]) || !stores_named {"#,
        new: r#"if !named(members, &["spec", "every_seconds", "blobs", "stores"]) {"# },
    Plant { name: "config_spec_asked_before_member", covers: "4.3 which word comes first", file: "lib.rs",
        old: r#"    if !named(members, &["spec", "every_seconds", "blobs", "stores"]) || !stores_named {
        return Err("member");
    }
    if value.str_of("spec") != Some(SPEC) {
        return Err("spec");
    }"#,
        new: r#"    if value.str_of("spec") != Some(SPEC) {
        return Err("spec");
    }
    if !named(members, &["spec", "every_seconds", "blobs", "stores"]) || !stores_named {
        return Err("member");
    }"# },
    Plant { name: "config_spec_may_be_absent", covers: "4.3 spec", file: "lib.rs",
        old: r#"if value.str_of("spec") != Some(SPEC) {"#,
        new: r#"if value.str_of("spec").is_some_and(|spec| spec != SPEC) {"# },
    Plant { name: "config_every_seconds_one_more", covers: "4.3 every_seconds", file: "lib.rs",
        old: r#".filter(|n| *n <= 86_400)"#,
        new: r#".filter(|n| *n <= 86_401)"# },
    Plant { name: "config_every_seconds_as_minutes", covers: "4.3 every_seconds", file: "lib.rs",
        old: r#".ok_or("every_seconds")? as u64"#,
        new: r#".ok_or("every_seconds")? as u64 * 60"# },
    Plant { name: "config_blobs_passes_over_what_is_no_text", covers: "4.3 blobs", file: "lib.rs",
        old: r#"let texts = blobs.as_list().and_then(|list| list.iter().map(|t| t.as_str().map(str::to_owned)).collect());"#,
        new: r#"let texts = blobs.as_list().map(|list| list.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect());"# },
    Plant { name: "config_stores_absent_is_none", covers: "4.3 stores", file: "lib.rs",
        old: r#"for store in value.get("stores").and_then(Value::as_list).ok_or("stores")? {"#,
        new: r#"for store in value.get("stores").and_then(Value::as_list).unwrap_or_default() {"# },
    Plant { name: "config_place_of_another_word_is_self", covers: "4.3 stores", file: "lib.rs",
        old: r#"                _ => return Err("stores"),"#,
        new: r#"                _ => Place::Own,"# },
    Plant { name: "config_one_blob_folder_is_enough", covers: "4.3 folder", file: "lib.rs",
        old: r#"if blobs.iter().any(|folder| !folder.is_dir()) {"#,
        new: r#"if !blobs.is_empty() && blobs.iter().all(|folder| !folder.is_dir()) {"# },
    Plant { name: "config_store_may_be_a_file", covers: "4.3 folder", file: "lib.rs",
        old: r#".ok().filter(|folder| folder.is_dir()).ok_or("folder")?"#,
        new: r#".ok().ok_or("folder")?"# },
    Plant { name: "config_twice_by_the_path_written", covers: "4.3 twice", file: "lib.rs",
        old: r#"known[..i].iter().any(|other| other.folder == store.folder)"#,
        new: r#"known[..i].iter().any(|other| other.written == store.written)"# },
    Plant { name: "config_every_seconds_left_out_is_a_minute", covers: "4.3 every_seconds left out", file: "lib.rs",
        old: r#"        None => 0,"#,
        new: r#"        None => 60,"# },
    Plant { name: "config_blobs_left_out_is_refused", covers: "4.3 blobs left out", file: "lib.rs",
        old: r#"        None => vec![],"#,
        new: r#"        None => return Err("blobs"),"# },
    Plant { name: "config_place_left_out_is_federation", covers: "4.3 place left out", file: "lib.rs",
        old: r#"            None => Place::Own,"#,
        new: r#"            None => Place::Federation,"# },
    Plant { name: "config_path_from_where_the_node_runs", covers: "4.3 a path from the home", file: "lib.rs",
        old: r#"let from_home = |path: &str| home.join(path);"#,
        new: r#"let from_home = |path: &str| std::path::PathBuf::from(path);"# },
    Plant { name: "config_absolute_path_from_the_home", covers: "4.3 a path from the home", file: "lib.rs",
        old: r#"let from_home = |path: &str| home.join(path);"#,
        new: r#"let from_home = |path: &str| home.join(path.trim_start_matches('/'));"# },
    Plant { name: "config_folder_not_resolved", covers: "4.3 a resolved folder", file: "lib.rs",
        old: r#"let folder = std::fs::canonicalize(from_home(path)).ok().filter(|folder| folder.is_dir()).ok_or("folder")?;"#,
        new: r#"let folder = Some(from_home(path)).filter(|folder| folder.is_dir()).ok_or("folder")?;"# },

    // ---- 4.4, a round ----
    Plant { name: "round_no_key_is_called_no_owner", covers: "4.4 round: the key", file: "pass.rs",
        old: r#"self.end(Some(Refused::new("study_key", "")), false, not_passed, None, String::new());"#,
        new: r#"self.end(Some(Refused::new("study_no_owner", "")), false, not_passed, None, String::new());"# },
    Plant { name: "round_an_answer_is_an_owner", covers: "4.4 round: the owner", file: "pass.rs",
        old: r#"matches!(owner_of(dir.as_ref(), &iss, Reader::Everyone).await, Ok(reading) if reading.owner.is_some())"#,
        new: r#"owner_of(dir.as_ref(), &iss, Reader::Everyone).await.is_ok()"# },
    Plant { name: "also_entry_that_names_no_store_is_passed_over", covers: "4.4 round: also", file: "pass.rs",
        old: r#"            None => refused = true,"#,
        new: r#"            None => {}"# },
    Plant { name: "also_refused_stands_on_nothing", covers: "4.4 round: also", file: "pass.rs",
        old: r#"    (on, refused)
}"#,
        new: r#"    (if refused { vec![] } else { on }, refused)
}"# },
    Plant { name: "also_that_is_no_list_is_no_entry", covers: "4.4 round: also", file: "pass.rs",
        old: r#"    let Some(list) = value.as_ref().and_then(|v| v.as_list()) else {
        return (vec![], true);
    };"#,
        new: r#"    let Some(list) = value.as_ref().and_then(|v| v.as_list()) else {
        return (vec![], false);
    };"# },
    Plant { name: "also_entry_that_is_no_text_is_passed_over", covers: "4.4 round: also", file: "pass.rs",
        old: r#"    if list.iter().any(|entry| entry.as_str().is_none()) {
        return (vec![], true);
    }"#,
        new: r#""# },
    Plant { name: "ring_takes_the_place_of_also", covers: "4.4 round: ring", file: "pass.rs",
        old: r#"            if round.reports[i].refused.is_none() {
                round.reports[i].refused = Some(Refused::new("study_stands", "ring"));
            }"#,
        new: r#"            round.reports[i].refused = Some(Refused::new("study_stands", "ring"));"# },
    Plant { name: "ring_is_called_refused", covers: "4.4 round: ring", file: "pass.rs",
        old: r#"round.reports[i].refused = Some(Refused::new("study_stands", "ring"));"#,
        new: r#"round.reports[i].refused = Some(Refused::new("study_stands", "refused"));"# },
    Plant { name: "order_is_the_configurations", covers: "4.4 round: the order", file: "pass.rs",
        old: r#"(0..n).find(|i| !order.contains(i) && round.stands[*i].iter().all(|on| order.contains(on)))"#,
        new: r#"(0..n).find(|i| !order.contains(i))"# },
    Plant { name: "order_takes_the_last_store_first", covers: "4.4 round: the order", file: "pass.rs",
        old: r#"(0..n).find(|i| !order.contains(i) && round.stands[*i].iter().all(|on| order.contains(on)))"#,
        new: r#"(0..n).rev().find(|i| !order.contains(i) && round.stands[*i].iter().all(|on| order.contains(on)))"# },
    Plant { name: "t_is_a_millisecond_late", covers: "4.4 round: T", file: "pass.rs",
        old: r#"let at = clock();"#,
        new: r#"let at = clock() + 1;"# },

    // ---- 4.4, a pass ----
    Plant { name: "wider_asked_the_other_way", covers: "4.4 pass: wider", file: "pass.rs",
        old: r#"if place == Place::Federation && on.iter().any(|j| config.stores[*j].place == Place::Own) {"#,
        new: r#"if place == Place::Own && on.iter().any(|j| config.stores[*j].place == Place::Federation) {"# },
    Plant { name: "wider_not_asked", covers: "4.4 pass: wider", file: "pass.rs",
        old: r#"if place == Place::Federation && on.iter().any(|j| config.stores[*j].place == Place::Own) {"#,
        new: r#"if place == Place::Federation && on.iter().all(|j| config.stores[*j].place == Place::Own) && on.len() > 1 {"# },
    Plant { name: "refused_only_where_a_store_was_not_passed", covers: "4.4 pass: refused", file: "pass.rs",
        old: r#"round.passed[*j] != Passed::Yes { refused: false, stopped: false }"#,
        new: r#"round.passed[*j] == Passed::No"# },
    Plant { name: "crate_refusal_in_its_whole_words", covers: "4.4 pass: the crate refuses", file: "pass.rs",
        old: r#"words.split(':').next().unwrap_or_default().to_owned()"#,
        new: r#"words.to_owned()"# },
    Plant { name: "check_not_asked", covers: "4.4 pass: check", file: "pass.rs",
        old: r#"if !faults.is_empty() {"#,
        new: r#"if !faults.is_empty() && faults.len() > 1000 {"# },
    Plant { name: "stale_rows_not_asked", covers: "4.4 pass: stale rows", file: "pass.rs",
        old: r#"if on_disk("rows.jsonl") != rows_text.as_bytes() || on_disk("waiting.jsonl") != waiting_text.as_bytes() {"#,
        new: r#"if on_disk("waiting.jsonl") != waiting_text.as_bytes() {"# },
    Plant { name: "stale_waiting_not_asked", covers: "4.4 pass: stale waiting", file: "pass.rs",
        old: r#"if on_disk("rows.jsonl") != rows_text.as_bytes() || on_disk("waiting.jsonl") != waiting_text.as_bytes() {"#,
        new: r#"if on_disk("rows.jsonl") != rows_text.as_bytes() {"# },
    Plant { name: "twice_not_asked", covers: "4.4 pass: study_twice", file: "pass.rs",
        old: r#"if let Some(record) = twice {"#,
        new: r#"if let Some(record) = twice.filter(|_| false) {"# },
    Plant { name: "twice_gives_the_last_such_record", covers: "4.4 pass: study_twice", file: "pass.rs",
        old: r#"let twice = lines.iter().find(|line| round.records.contains(&line.record))"#,
        new: r#"let twice = lines.iter().rev().find(|line| round.records.contains(&line.record))"# },
    Plant { name: "placement_not_asked", covers: "4.4 pass: placement", file: "pass.rs",
        old: r#"let one = if own.iter().any(|entry| entry.scope.as_deref() != Some(place.word())) {"#,
        new: r#"let one = if own.iter().any(|entry| entry.scope.is_none()) {"# },
    Plant { name: "placement_knows_two_words", covers: "4.4 pass: placement", file: "pass.rs",
        old: r#"let one = if own.iter().any(|entry| entry.scope.as_deref() != Some(place.word())) {"#,
        new: r#"let one = if own.iter().any(|entry| (entry.scope.as_deref() == Some("self")) != (place == Place::Own)) {"# },
    Plant { name: "unsettled_only_where_not_presented", covers: "4.4 pass: unsettled", file: "pass.rs",
        old: r#".any(|entry| !seen.presented.contains(&entry.id) || !seen.concluded.contains(&entry.id))"#,
        new: r#".any(|entry| !seen.presented.contains(&entry.id))"# },
    Plant { name: "ended_is_called_split", covers: "4.4 pass: ended", file: "pass.rs",
        old: r#"                } else if let Some(Answer::Ended(_)) = answer {
                    Decided::Ended"#,
        new: r#"                } else if let Some(Answer::Ended(_)) = answer {
                    Decided::Split"# },
    Plant { name: "ended_is_signed_anew", covers: "4.4 pass: ended", file: "pass.rs",
        old: r#"} else if let Some(Answer::Ended(_)) = answer {"#,
        new: r#"} else if let Some(Answer::Ended(_)) = answer.filter(|_| false) {"# },
    Plant { name: "split_is_called_ended", covers: "4.4 pass: split", file: "pass.rs",
        old: r#"                } else if let Some(Answer::NoAnswer(_)) = answer {
                    Decided::Split"#,
        new: r#"                } else if let Some(Answer::NoAnswer(_)) = answer {
                    Decided::Ended"# },
    Plant { name: "split_is_signed_anew", covers: "4.4 pass: split", file: "pass.rs",
        old: r#"} else if let Some(Answer::NoAnswer(_)) = answer {"#,
        new: r#"} else if let Some(Answer::NoAnswer(_)) = answer.filter(|_| false) {"# },
    Plant { name: "says_whatever_the_heads_type", covers: "4.4 pass: says, a plain row", file: "pass.rs",
        old: r#"    if head.act != Act::Plain {
        return false;
    }
"#,
        new: r#""# },
    Plant { name: "says_whatever_the_score", covers: "4.4 pass: says, score", file: "pass.rs",
        old: r#"    if payload.and_then(|p| p.get_text("score")).and_then(Value::as_i64) != Some(line.score) {
        return false;
    }
"#,
        new: r#""# },
    Plant { name: "says_whatever_the_spec", covers: "4.4 pass: says, spec", file: "pass.rs",
        old: r#"    if row::text_of(payload, "spec").as_deref() != Some(line.spec.as_str()) {
        return false;
    }
"#,
        new: r#""# },
    Plant { name: "says_whatever_the_evidence", covers: "4.4 pass: says, evidence_refs", file: "pass.rs",
        old: r#"    if row::digests_of(payload).as_deref() != Some(line.evidence.as_slice()) {
        return false;
    }
"#,
        new: r#""# },
    Plant { name: "says_with_the_evidence_in_any_order", covers: "4.4 pass: says, evidence_refs", file: "pass.rs",
        old: r#"    if row::digests_of(payload).as_deref() != Some(line.evidence.as_slice()) {
        return false;
    }
"#,
        new: r#"    let (mut theirs, mut ours) = (row::digests_of(payload).unwrap_or_default(), line.evidence.clone());
    theirs.sort();
    ours.sort();
    if theirs != ours {
        return false;
    }
"# },
    Plant { name: "says_with_cited_rows_of_any_signer", covers: "4.4 pass: says, cited rows signed by the node", file: "pass.rs",
        old: r#"Some(entry) if entry.signer == iss => match &entry.record {"#,
        new: r#"Some(entry) => match &entry.record {"# },
    Plant { name: "says_with_fewer_cited_records", covers: "4.4 pass: says, the cited records", file: "pass.rs",
        old: r#"    records.sort();
    records == line.cites
}"#,
        new: r#"    records.sort();
    records.len() <= line.cites.len()
}"# },
    Plant { name: "says_with_cited_records_as_they_come", covers: "4.4 pass: says, the cited records", file: "pass.rs",
        old: r#"    records.sort();
    records == line.cites
}"#,
        new: r#"    records == line.cites
}"# },
    Plant { name: "signed_row_follows_nothing", covers: "4.4 pass: following h", file: "pass.rs",
        old: r#"Decided::Sign { prev: head, cites }"#,
        new: r#"Decided::Sign { prev: None, cites }"# },
    Plant { name: "not_held_lets_one_file_through", covers: "4.4 pass: not_held", file: "pass.rs",
        old: r#"if !lacks.is_empty() {"#,
        new: r#"if lacks.len() > 1 {"# },
    Plant { name: "cites_unsigned_asked_before_not_held", covers: "4.4 pass: not_held before cites_unsigned", file: "pass.rs",
        old: r#"                        if !lacks.is_empty() {
                            Decided::NotHeld(lacks)
                        } else if cites.len() != line.cites.len() {
                            Decided::CitesUnsigned
                        } else if"#,
        new: r#"                        if cites.len() != line.cites.len() {
                            Decided::CitesUnsigned
                        } else if !lacks.is_empty() {
                            Decided::NotHeld(lacks)
                        } else if"# },
    Plant { name: "cites_unsigned_only_where_no_cited_line_has_a_row", covers: "4.4 pass: cites_unsigned", file: "pass.rs",
        old: r#"} else if cites.len() != line.cites.len() {"#,
        new: r#"} else if cites.is_empty() && !line.cites.is_empty() {"# },
    Plant { name: "cites_unsigned_for_a_line_of_another_store", covers: "4.4 pass: cites_unsigned", file: "pass.rs",
        old: r#"                                None => {
                                    if let Some(row) = round.rows.get(cited) {
                                        cites.push(Cite::Row(*row));
                                    }
                                }"#,
        new: r#"                                None => {}"# },
    Plant { name: "cited_line_with_no_row_takes_a_held_one", covers: "4.4 pass: cites_unsigned", file: "pass.rs",
        old: r#"                                    Decided::Sign { .. } => cites.push(Cite::Line(*k)),
                                    _ => {}"#,
        new: r#"                                    Decided::Sign { .. } => cites.push(Cite::Line(*k)),
                                    _ => {
                                        let held = seen.entries.values().filter(|e| e.signer == iss);
                                        let mut held: Vec<RowId> =
                                            held.filter(|e| e.record.as_deref() == Some(cited.as_str())).map(|e| e.id).collect();
                                        held.sort();
                                        if let Some(row) = held.first() {
                                            cites.push(Cite::Row(*row));
                                        }
                                    }"# },
    Plant { name: "kernels_door_not_asked", covers: "4.4 pass: the Kernel's door", file: "pass.rs",
        old: r#"} else if let Some(word) = row::door_of_line(line, iss, at, place.word()) {"#,
        new: r#"} else if let Some(word) = row::door_of_line(line, iss, at, place.word()).filter(|_| false) {"# },
    Plant { name: "stop_not_asked", covers: "4.4 pass: the stop", file: "pass.rs",
        old: r#"if round.stop.load(Ordering::SeqCst) {"#,
        new: r#"if round.stop.load(Ordering::SeqCst) && lines.is_empty() {"# },
    Plant { name: "stop_lets_the_later_stores_pass", covers: "4.4 pass: the stop", file: "pass.rs",
        old: r#"if round.reports[i].refused.is_none() && !round.stopped {"#,
        new: r#"if round.reports[i].refused.is_none() {"# },
    Plant { name: "stop_asked_where_nothing_is_to_be_signed", covers: "4.4 pass: the flag is asked before a line to be signed", file: "pass.rs",
        old: r#"        let mut stopped = false;
        for (n, (line, one)) in lines.iter().zip(&decided).enumerate() {
            let Decided::Sign { prev, cites } = one else {"#,
        new: r#"        let mut stopped = round.stop.load(Ordering::SeqCst);
        for (n, (line, one)) in lines.iter().zip(&decided).enumerate() {
            let Decided::Sign { prev, cites } = one else {"# },
    Plant { name: "pending_is_called_other", covers: "4.4 pass: the answer Row", file: "pass.rs",
        old: r#"Put::Pending => Err("pending".to_owned()),"#,
        new: r#"Put::Pending => Err("other".to_owned()),"# },
    Plant { name: "pass_goes_on_after_the_door_refuses", covers: "4.4 pass: the answer Row", file: "pass.rs",
        old: r#"                    report.refused = Some(Refused::new("study_door", &words));
                    report.stopped_at = Some(line.record.clone());
                    break;"#,
        new: r#"                    report.refused = Some(Refused::new("study_door", &words));
                    report.stopped_at = Some(line.record.clone());"# },
    Plant { name: "row_of_any_id_is_the_lines", covers: "4.4 pass: its id", file: "pass.rs",
        old: r#"Put::Row(row) if Some(row) == signed => Ok(row),"#,
        new: r#"Put::Row(row) if signed.is_some() => Ok(row),"# },
    Plant { name: "entry_not_made_at_once", covers: "4.4 pass: the entry made at once", file: "pass.rs",
        old: r#"                    self.held.make_now(dir.as_ref(), &row).await;
"#,
        new: r#""# },
    Plant { name: "serves_for_a_line_with_no_row", covers: "4.4 pass: the bytes served", file: "pass.rs",
        old: r#"                if row.is_none() {
                    continue;
                }
                for d in &line.evidence {"#,
        new: r#"                let _ = row;
                for d in &line.evidence {"# },
    Plant { name: "serves_nothing_new_where_the_pass_was_cut_short", covers: "4.4 pass: the bytes served", file: "pass.rs",
        old: r#"        if place == Place::Federation {
            let mut serves"#,
        new: r#"        if place == Place::Federation && report.refused.is_none() && !stopped {
            let mut serves"# },

    // ---- 4.5, the bytes a digest names ----
    Plant { name: "own_file_not_asked", covers: "4.5 the record's own file", file: "bytes.rs",
        old: r#"if line.evidence.first() == Some(d) {"#,
        new: r#"if line.evidence.first() == Some(d) && line.record.is_empty() {"# },
    Plant { name: "listed_file_by_the_first_line_with_the_digest", covers: "4.5 the listed file", file: "bytes.rs",
        old: r#"            last.insert(
                digest,
                Listed { path: member("path"), repo: member("repo"), commit: member("commit"), at: member("at") },
            );"#,
        new: r#"            last.entry(digest).or_insert(Listed {
                path: member("path"),
                repo: member("repo"),
                commit: member("commit"),
                at: member("at"),
            });"# },
    Plant { name: "listed_file_taken_from_the_records_folder", covers: "4.5 the listed file", file: "bytes.rs",
        old: r#"let file = store.join(path);"#,
        new: r#"let file = store.join("records").join(path);"# },
    Plant { name: "blob_in_the_first_folder_alone", covers: "4.5 a blob folder", file: "bytes.rs",
        old: r#"blobs.iter().map(|folder| folder.join(&name)).find(|file| has(file, d))"#,
        new: r#"blobs.iter().take(1).map(|folder| folder.join(&name)).find(|file| has(file, d))"# },
    Plant { name: "blob_named_with_sha_256_before_it", covers: "4.5 a blob folder", file: "bytes.rs",
        old: r#"let name = crate::json::hex(d);"#,
        new: r#"let name = crate::row::digest_text(d);"# },
    Plant { name: "listed_file_asked_before_the_records_own", covers: "4.5 the order of the sources", file: "bytes.rs",
        old: r#"    if line.evidence.first() == Some(d) {
        let file = store.join("records").join(format!("{}.json", line.record));
        if has(&file, d) {
            return Some(file);
        }
    }
    if let Some(path) = listing.of(d).and_then(|l| l.path.as_deref()) {
        let file = store.join(path);
        if has(&file, d) {
            return Some(file);
        }
    }"#,
        new: r#"    if let Some(path) = listing.of(d).and_then(|l| l.path.as_deref()) {
        let file = store.join(path);
        if has(&file, d) {
            return Some(file);
        }
    }
    if line.evidence.first() == Some(d) {
        let file = store.join("records").join(format!("{}.json", line.record));
        if has(&file, d) {
            return Some(file);
        }
    }"# },
    Plant { name: "blob_folders_asked_before_the_store", covers: "4.5 the order of the sources", file: "bytes.rs",
        old: r#"    if line.evidence.first() == Some(d) {
        let file = store.join("records").join(format!("{}.json", line.record));"#,
        new: r#"    let first = crate::json::hex(d);
    if let Some(file) = blobs.iter().map(|folder| folder.join(&first)).find(|file| has(file, d)) {
        return Some(file);
    }
    if line.evidence.first() == Some(d) {
        let file = store.join("records").join(format!("{}.json", line.record));"# },
    Plant { name: "file_has_a_digest_whatever_its_bytes", covers: "4.5 the hash", file: "bytes.rs",
        old: r#"        Ok(bytes) => Sha256::digest(&bytes).as_slice() == digest,"#,
        new: r#"        Ok(bytes) => !bytes.is_empty() || digest.is_empty(),"# },
    Plant { name: "bytes_served_whatever_they_are_now", covers: "4.5 the hash when served", file: "bytes.rs",
        old: r#"(Sha256::digest(&bytes).as_slice() == digest).then_some(bytes)"#,
        new: r#"(!digest.is_empty()).then_some(bytes)"# },

    // ---- 4.6, what is held, and the two views ----
    Plant { name: "signer_in_lower_case", covers: "4.6 id, signer, family, row type", file: "row.rs",
        old: r#"signer: signer.to_owned(),"#,
        new: r#"signer: signer.to_lowercase(),"# },
    Plant { name: "every_row_is_of_the_type_scores", covers: "4.6 id, signer, family, row type", file: "row.rs",
        old: r#"Entry::of(row.id, &row.signer, &row.sub, &row.family, &row.row_type, refs, row.payload.clone())"#,
        new: r#"Entry::of(row.id, &row.signer, &row.sub, &row.family, "scores", refs, row.payload.clone())"# },
    Plant { name: "sub_is_taken_from_the_signer", covers: "4.6 sub", file: "row.rs",
        old: r#"Entry::of(row.id, &row.signer, &row.sub, &row.family, &row.row_type, refs, row.payload.clone())"#,
        new: r#"Entry::of(row.id, &row.signer, &row.signer, &row.family, &row.row_type, refs, row.payload.clone())"# },
    Plant { name: "names_leave_out_what_is_cited", covers: "4.6 the rows it names", file: "row.rs",
        old: r#"let refs = row.refs.iter().map(|n| (n.role.clone(), n.row)).collect();"#,
        new: r#"let refs = row.refs.iter().filter(|n| n.role != "also:cites").map(|n| (n.role.clone(), n.row)).collect();"# },
    Plant { name: "cites_are_every_row_but_the_target", covers: "4.6 the rows it names", file: "row.rs",
        old: r#"self.refs.iter().filter(|(role, _)| role == "also:cites").map(|(_, row)| row)"#,
        new: r#"self.refs.iter().filter(|(role, _)| role != "target").map(|(_, row)| row)"# },
    Plant { name: "withdraws_is_a_plain_row", covers: "4.6 act", file: "row.rs",
        old: r#""withdraws" => (k5::study::Act::Withdraws, true),"#,
        new: r#""withdraws" => (k5::study::Act::Plain, true),"# },
    Plant { name: "supersedes_is_a_plain_row", covers: "4.6 act", file: "row.rs",
        old: r#""supersedes" => (k5::study::Act::Supersedes, true),"#,
        new: r#""supersedes" => (k5::study::Act::Plain, true),"# },
    Plant { name: "another_type_is_in_order", covers: "4.6 act", file: "row.rs",
        old: r#"_ => (k5::study::Act::Plain, false),"#,
        new: r#"_ => (k5::study::Act::Plain, true),"# },
    Plant { name: "dimension_is_the_family_alone", covers: "4.6 dimension", file: "row.rs",
        old: r#"let dimension = format!("{family}:v1");"#,
        new: r#"let dimension = family.to_owned();"# },
    Plant { name: "record_is_its_files_name_where_held", covers: "4.6 record", file: "row.rs",
        old: r#"record: if states { stated } else { Some(sub.to_owned()) },"#,
        new: r#"record: if states { stated.map(|record| format!("{record}.json")) } else { Some(sub.to_owned()) },"# },
    Plant { name: "wire_in_order_whatever_the_dimension", covers: "4.6 the wire is in order", file: "row.rs",
        old: r#"                || (text_of(payload.as_ref(), "dimension").as_deref() == Some(dimension.as_str())"#,
        new: r#"                || (!dimension.is_empty()"# },
    // The build before the mend of 2026-12-23 asked nothing of a row's `sub`.
    Plant { name: "wire_in_order_whatever_the_sub", covers: "4.6 the wire is in order", file: "row.rs",
        old: r#"                    && stated.as_deref().is_none_or(|record| record == sub)));"#,
        new: r#"                    && stated.as_deref().is_none_or(|_| true)));"# },
    Plant { name: "score_not_divided", covers: "4.6 score", file: "row.rs",
        old: r#"Some(s) if s % 1_000_000 == 0 => s / 1_000_000,"#,
        new: r#"Some(s) if s % 1_000_000 == 0 => s,"# },
    Plant { name: "score_that_is_not_exact_is_one", covers: "4.6 score", file: "row.rs",
        old: r#"            _ => 0,
        });"#,
        new: r#"            _ => 1,
        });"# },
    Plant { name: "record_length_in_characters", covers: "4.6 length of record", file: "row.rs",
        old: r#"self.record.as_ref().map(String::len)"#,
        new: r#"self.record.as_ref().map(|record| record.chars().count())"# },
    Plant { name: "evidence_counted_as_one_where_there_is_none", covers: "4.6 count of evidence", file: "row.rs",
        old: r#".map_or(0, <[Value]>::len),"#,
        new: r#".map_or(1, <[Value]>::len),"# },
    Plant { name: "scope_in_upper_case", covers: "4.6 scope", file: "row.rs",
        old: r#"scope: text_of(payload.as_ref(), "cohort_scope"),"#,
        new: r#"scope: text_of(payload.as_ref(), "cohort_scope").map(|scope| scope.to_uppercase()),"# },
    Plant { name: "commons_is_the_word_federation", covers: "4.6 in the commons", file: "read.rs",
        old: r#"entry.commons = matches!(placement_of(dir, id).await, Ok(Placed::Placed(Placement::Commons, Audience::Everyone)));"#,
        new: r#"entry.commons = entry.scope.as_deref() == Some("federation");"# },
    Plant { name: "commons_is_any_placement", covers: "4.6 in the commons", file: "read.rs",
        old: r#"entry.commons = matches!(placement_of(dir, id).await, Ok(Placed::Placed(Placement::Commons, Audience::Everyone)));"#,
        new: r#"entry.commons = matches!(placement_of(dir, id).await, Ok(Placed::Placed(..)));"# },
    Plant { name: "concluded_whatever_the_store_says", covers: "4.6 concluded by the store", file: "read.rs",
        old: r#"entry.concluded = matches!(row_concluded(dir, id).await, Ok(true));"#,
        new: r#"entry.concluded = true;"# },
    Plant { name: "ending_row_has_no_record", covers: "4.6 the record of an ending row", file: "row.rs",
        old: r#"record: if states { stated } else { Some(sub.to_owned()) },"#,
        new: r#"record: stated,"# },
    Plant { name: "ending_row_is_read_under_its_signers_name", covers: "4.6 the record of an ending row", file: "row.rs",
        old: r#"record: if states { stated } else { Some(sub.to_owned()) },"#,
        new: r#"record: if states { stated } else { Some(signer.to_owned()) },"# },
    Plant { name: "ending_row_with_an_empty_sub_has_no_record", covers: "4.6 the record of an ending row", file: "row.rs",
        old: r#"record: if states { stated } else { Some(sub.to_owned()) },"#,
        new: r#"record: if states { stated } else { (!sub.is_empty()).then(|| sub.to_owned()) },"# },
    // The build before the mend of 2026-12-23: an ending row's record is that of the row it names under `target`.
    Plant { name: "ending_rows_record_is_its_targets", covers: "4.6 the record of an ending row", file: "read.rs",
        old: r#"        self.unread = unread;"#,
        new: r#"        self.unread = unread;
        let theirs: Vec<(RowId, Option<String>)> = self
            .entries
            .values()
            .filter(|e| matches!(e.act, k5::study::Act::Recants | k5::study::Act::Withdraws))
            .map(|e| {
                let target = e.refs.iter().find(|(role, _)| role == "target").and_then(|(_, row)| self.entries.get(row));
                (e.id, target.and_then(|target| target.record.clone()))
            })
            .collect();
        for (id, record) in theirs {
            if let Some(entry) = self.entries.get_mut(&id) {
                Arc::make_mut(entry).record = record;
            }
        }"# },
    Plant { name: "ending_row_has_a_record_only_once_its_target_is_held", covers: "4.6 the record of an ending row", file: "read.rs",
        old: r#"        self.unread = unread;"#,
        new: r#"        self.unread = unread;
        let lone: Vec<RowId> = self
            .entries
            .values()
            .filter(|e| matches!(e.act, k5::study::Act::Recants | k5::study::Act::Withdraws))
            .filter(|e| !e.refs.iter().any(|(role, row)| role == "target" && self.entries.contains_key(row)))
            .map(|e| e.id)
            .collect();
        for id in lone {
            if let Some(entry) = self.entries.get_mut(&id) {
                Arc::make_mut(entry).record = None;
            }
        }"# },
    Plant { name: "presented_whatever_the_kernels_door_says", covers: "4.6 presented", file: "read.rs",
        old: r#"entries.values().filter(|e| e.presented()).map(|e| e.id).collect();"#,
        new: r#"entries.values().map(|e| e.id).collect();"# },
    Plant { name: "nodes_view_is_the_commons", covers: "4.6 the node's view", file: "read.rs",
        old: r#"held.entries.iter().filter(|(_, e)| view == View::Node || e.commons)"#,
        new: r#"held.entries.iter().filter(|(_, e)| e.commons)"# },
    Plant { name: "nodes_view_waits_for_no_row", covers: "4.6 the node's view", file: "read.rs",
        old: r#"            if entries.contains_key(name) {
                on += 1;"#,
        new: r#"            if entries.contains_key(name) && view == View::Commons {
                on += 1;"# },
    Plant { name: "commons_view_is_every_entry", covers: "4.6 the commons view: its entries", file: "read.rs",
        old: r#"held.entries.iter().filter(|(_, e)| view == View::Node || e.commons)"#,
        new: r#"held.entries.iter().filter(|(_, e)| view == View::Node || view == View::Commons || e.commons)"# },
    Plant { name: "commons_view_concludes_what_names_a_row_outside_it", covers: "4.6 the commons view: a named row with no entry", file: "read.rs",
        old: r#"            } else if view == View::Commons {
                never = true;
            }"#,
        new: r#"            }"# },
    Plant { name: "entries_made_only_the_first_time", covers: "4.6 made", file: "read.rs",
        old: r#"        let mut unread = 0;
        for id in &listed {
            if self.entries.contains_key(id) {"#,
        new: r#"        let mut unread = 0;
        let later = !self.entries.is_empty();
        for id in &listed {
            if later || self.entries.contains_key(id) {"# },
    Plant { name: "concluded_not_asked_again", covers: "4.6 asked again", file: "read.rs",
        old: r#"let again: Vec<RowId> = self.entries.values().filter(|e| !e.concluded).map(|e| e.id).collect();"#,
        new: r#"let again: Vec<RowId> = self.entries.values().filter(|e| !e.concluded && e.concluded).map(|e| e.id).collect();"# },

    // ---- 4.7, the read ----
    Plant { name: "one_is_called_head", covers: "4.7 one", file: "read.rs",
        old: r#"Answer::One(head) => ("one", vec![*head]),"#,
        new: r#"Answer::One(head) => ("head", vec![*head]),"# },
    Plant { name: "ended_gives_no_row", covers: "4.7 ended", file: "read.rs",
        old: r#"Answer::Ended(end) => ("ended", vec![*end]),"#,
        new: r#"Answer::Ended(_) => ("ended", vec![]),"# },
    Plant { name: "no_answer_heads_in_the_other_order", covers: "4.7 no_answer", file: "read.rs",
        old: r#"            heads.sort();
"#,
        new: r#"            heads.sort();
            heads.reverse();
"# },
    Plant { name: "read_written_in_the_other_order", covers: "4.7 the order", file: "read.rs",
        old: r#"for ((signer, dimension, record), answer) in answers {"#,
        new: r#"for ((signer, dimension, record), answer) in answers.iter().rev() {"# },

    // ---- 4.8, the routes ----
    Plant { name: "not_ready_is_called_not_found", covers: "4.8 not ready", file: "http.rs",
        old: r#"return refused(StatusCode::SERVICE_UNAVAILABLE, "not_ready");"#,
        new: r#"return not_found();"# },
    Plant { name: "parameter_twice_the_last_counts", covers: "4.8 ill-formed: a parameter twice", file: "http.rs",
        old: r#"if !named.contains(&name.as_ref()) || got.insert(name.into_owned(), value.into_owned()).is_some() {"#,
        new: r#"if !named.contains(&name.as_ref()) || got.insert(name.into_owned(), value.into_owned()).is_some() && named.is_empty() {"# },
    Plant { name: "parameter_not_named_is_passed_over", covers: "4.8 ill-formed: a parameter not named", file: "http.rs",
        old: r#"if !named.contains(&name.as_ref()) || got.insert(name.into_owned(), value.into_owned()).is_some() {"#,
        new: r#"if named.contains(&name.as_ref()) && got.insert(name.into_owned(), value.into_owned()).is_some() {"# },
    Plant { name: "records_parameter_missing_is_not_found", covers: "4.8 ill-formed: a parameter missing", file: "http.rs",
        old: r#"    let (Some(signer), Some(dimension)) = (got.get("signer"), got.get("dimension")) else {
        return bad_request();
    };"#,
        new: r#"    let (Some(signer), Some(dimension)) = (got.get("signer"), got.get("dimension")) else {
        return not_found();
    };"# },
    Plant { name: "record_parameter_missing_is_not_found", covers: "4.8 ill-formed: a parameter missing", file: "http.rs",
        old: r#"    else {
        return bad_request();
    };
    if !signer_ok(signer) || !dimension_ok(dimension) || !record_ok(record) {"#,
        new: r#"    else {
        return not_found();
    };
    if !signer_ok(signer) || !dimension_ok(dimension) || !record_ok(record) {"# },
    Plant { name: "signer_of_one_byte_more", covers: "4.8 ill-formed: signer", file: "http.rs",
        old: r#"(1..=256).contains(&s.len())"#,
        new: r#"(1..=257).contains(&s.len())"# },
    Plant { name: "signer_may_be_empty", covers: "4.8 ill-formed: signer", file: "http.rs",
        old: r#"(1..=256).contains(&s.len())"#,
        new: r#"(0..=256).contains(&s.len())"# },
    Plant { name: "signer_may_hold_a_space", covers: "4.8 ill-formed: signer", file: "http.rs",
        old: r#"(0x21..=0x7e).contains(&b)"#,
        new: r#"(0x20..=0x7e).contains(&b)"# },
    Plant { name: "signer_may_hold_a_delete", covers: "4.8 ill-formed: signer", file: "http.rs",
        old: r#"(0x21..=0x7e).contains(&b)"#,
        new: r#"(0x21..=0x7f).contains(&b)"# },
    Plant { name: "dimension_without_v1_is_taken", covers: "4.8 ill-formed: dimension", file: "http.rs",
        old: r#"s.strip_suffix(":v1").is_some_and(|family| FAMILIES.contains(&family))"#,
        new: r#"FAMILIES.contains(&s.strip_suffix(":v1").unwrap_or(s))"# },
    Plant { name: "dimension_of_any_family_is_taken", covers: "4.8 ill-formed: dimension", file: "http.rs",
        old: r#"s.strip_suffix(":v1").is_some_and(|family| FAMILIES.contains(&family))"#,
        new: r#"s.strip_suffix(":v1").is_some_and(|family| family.starts_with("study:"))"# },
    Plant { name: "record_asked_by_its_characters", covers: "4.8 ill-formed: record or after", file: "http.rs",
        old: r#"(1..=128).contains(&s.len())"#,
        new: r#"(1..=128).contains(&s.chars().count())"# },
    Plant { name: "record_may_be_empty", covers: "4.8 ill-formed: record or after", file: "http.rs",
        old: r#"(1..=128).contains(&s.len())"#,
        new: r#"(0..=128).contains(&s.len())"# },
    Plant { name: "after_is_not_asked", covers: "4.8 ill-formed: record or after", file: "http.rs",
        old: r#" || after.is_some_and(|after| !record_ok(after))"#,
        new: r#""# },
    Plant { name: "limit_of_nothing_is_taken", covers: "4.8 ill-formed: limit", file: "http.rs",
        old: r#"(1..=1000).contains(&n).then_some(n)"#,
        new: r#"(0..=1000).contains(&n).then_some(n)"# },
    Plant { name: "limit_of_one_more_is_taken", covers: "4.8 ill-formed: limit", file: "http.rs",
        old: r#"(1..=1000).contains(&n).then_some(n)"#,
        new: r#"(1..=1001).contains(&n).then_some(n)"# },
    Plant { name: "limit_of_five_digits_is_taken", covers: "4.8 ill-formed: limit", file: "http.rs",
        old: r#"let digits = (1..=4).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());"#,
        new: r#"let digits = (1..=5).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());"# },
    Plant { name: "limit_with_a_sign_is_taken", covers: "4.8 ill-formed: limit", file: "http.rs",
        old: r#"let digits = (1..=4).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());"#,
        new: r#"let digits = (1..=4).contains(&s.len());"# },
    Plant { name: "id_in_upper_case_is_taken", covers: "4.8 ill-formed: ID or DIGEST", file: "json.rs",
        old: r#"        b'a'..=b'f' => Some(c - b'a' + 10),"#,
        new: r#"        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),"# },
    Plant { name: "no_record_is_called_a_bad_request", covers: "4.8 not found", file: "http.rs",
        old: r#"            body(StatusCode::OK, &Json::obj([("record", record_of(snapshot, dimension, record, answer, true))]))
        }
        None => not_found(),"#,
        new: r#"            body(StatusCode::OK, &Json::obj([("record", record_of(snapshot, dimension, record, answer, true))]))
        }
        None => bad_request(),"# },
    Plant { name: "no_route_is_called_a_bad_request", covers: "4.8 not found", file: "http.rs",
        old: r#"            Some(("blob", piece)) if !piece.is_empty() && !piece.contains('/') => blob_of(&routes, piece, query),
            _ => not_found(),"#,
        new: r#"            Some(("blob", piece)) if !piece.is_empty() && !piece.contains('/') => blob_of(&routes, piece, query),
            _ => bad_request(),"# },
    Plant { name: "row_path_may_have_a_piece_more", covers: "4.8 a path", file: "http.rs",
        old: r#"Some(("row", piece)) if !piece.is_empty() && !piece.contains('/') => {"#,
        new: r#"Some(("row", piece)) if !piece.is_empty() => {"# },
    Plant { name: "status_iss_is_empty_where_there_is_none", covers: "4.8 status: iss", file: "http.rs",
        old: r#"("iss", Json::text_or_null(snapshot.iss.as_deref())),"#,
        new: r#"("iss", Json::text(snapshot.iss.as_deref().unwrap_or_default())),"# },
    Plant { name: "status_rows_are_those_served", covers: "4.8 status: rows", file: "http.rs",
        old: r#"("rows", Json::count(snapshot.rows)),"#,
        new: r#"("rows", Json::count(snapshot.served.len())),"# },
    Plant { name: "status_spec_is_the_formats", covers: "4.8 status: spec", file: "http.rs",
        old: r#"("spec", Json::text(SPEC)),"#,
        new: r#"("spec", Json::text("ciris/study/0")),"# },
    Plant { name: "records_in_the_other_order", covers: "4.8 records: the order", file: "http.rs",
        old: r#"for (record, answer) in of.range((from, Bound::Unbounded)) {"#,
        new: r#"for (record, answer) in of.range((from, Bound::Unbounded)).rev() {"# },
    Plant { name: "records_after_gives_that_one_too", covers: "4.8 records: after", file: "http.rs",
        old: r#"Bound::Excluded(after.clone())"#,
        new: r#"Bound::Included(after.clone())"# },
    Plant { name: "records_ten_where_no_limit_is_given", covers: "4.8 records: the limit", file: "http.rs",
        old: r#"        None => Some(100),"#,
        new: r#"        None => Some(10),"# },
    Plant { name: "records_one_more_than_the_limit", covers: "4.8 records: the limit", file: "http.rs",
        old: r#"if given.len() == limit {"#,
        new: r#"if given.len() > limit {"# },
    Plant { name: "records_next_is_the_first_not_given", covers: "4.8 records: next", file: "http.rs",
        old: r#"next = Json::text_or_null(last.map(String::as_str));"#,
        new: r#"next = Json::text(record.as_str());"# },
    Plant { name: "records_digest_is_the_last", covers: "4.8 records: digest", file: "http.rs",
        old: r#"digests.first().cloned().unwrap_or(Json::Null)"#,
        new: r#"digests.last().cloned().unwrap_or(Json::Null)"# },
    Plant { name: "records_score_in_millionths", covers: "4.8 records: score", file: "http.rs",
        old: r#"score.map_or(Json::Null, |score| Json::Int(i128::from(score)))"#,
        new: r#"score.map_or(Json::Null, |score| Json::Int(i128::from(score) * 1_000_000))"# },
    Plant { name: "record_asserted_at_in_seconds", covers: "4.8 record: asserted_at", file: "http.rs",
        old: r#"at.map_or(Json::Null, |at| Json::Int(i128::from(at)))"#,
        new: r#"at.map_or(Json::Null, |at| Json::Int(i128::from(at / 1000)))"# },
    Plant { name: "record_evidence_without_the_first", covers: "4.8 record: evidence", file: "http.rs",
        old: r#"members.insert("evidence".to_owned(), Json::List(digests));"#,
        new: r#"members.insert("evidence".to_owned(), Json::List(digests.into_iter().skip(1).collect()));"# },
    Plant { name: "record_prev_of_a_supersedes_is_its_target", covers: "4.8 record: prev", file: "http.rs",
        old: r#"let prev = entry.and_then(|entry| entry.prev());"#,
        new: r#"let prev = entry.and_then(|entry| entry.prev().or(entry.refs.iter().find(|(role, _)| role == "target").map(|(_, row)| row)));"# },
    Plant { name: "record_cites_every_row_named", covers: "4.8 record: cites", file: "http.rs",
        old: r#"entry.map(|entry| entry.cites().collect()).unwrap_or_default()"#,
        new: r#"entry.map(|entry| entry.names.iter().collect()).unwrap_or_default()"# },
    Plant { name: "record_cites_in_the_other_order", covers: "4.8 record: cites", file: "http.rs",
        old: r#"        cited.sort();
"#,
        new: r#"        cited.sort();
        cited.reverse();
"# },
    Plant { name: "row_given_whatever_the_view", covers: "4.8 a row served", file: "http.rs",
        old: r#"    if !snapshot.served.contains_key(&id) {
        return not_found();
    }
"#,
        new: r#"    let _ = snapshot;
"# },
    Plant { name: "rows_served_are_those_presented", covers: "4.8 a row served", file: "http.rs",
        old: r#"seen.concluded.iter().filter_map(|id| seen.entries.get(id).map(|entry| (*id, Arc::clone(entry)))).collect();"#,
        new: r#"seen.presented.iter().filter_map(|id| seen.entries.get(id).map(|entry| (*id, Arc::clone(entry)))).collect();"# },
    Plant { name: "store_at_self_serves", covers: "4.8 a store serving", file: "pass.rs",
        old: r#"        if place == Place::Federation {
            let mut serves"#,
        new: r#"        if place == Place::Federation || place == Place::Own {
            let mut serves"# },
    Plant { name: "blob_from_the_first_file_alone", covers: "4.8 a store serving", file: "http.rs",
        old: r#"routes.face.files_of(&digest).iter().find_map(|file| crate::bytes::bytes_of(file, &digest))"#,
        new: r#"routes.face.files_of(&digest).first().and_then(|file| crate::bytes::bytes_of(file, &digest))"# },
    Plant { name: "blob_not_hashed_again", covers: "4.8 the hash again", file: "http.rs",
        old: r#"routes.face.files_of(&digest).iter().find_map(|file| crate::bytes::bytes_of(file, &digest))"#,
        new: r#"routes.face.files_of(&digest).iter().find_map(|file| std::fs::read(file).ok())"# },
    Plant { name: "serves_added_to_what_was_served", covers: "4.5 what was served before", file: "http.rs",
        old: r#"self.serves.write().unwrap_or_else(PoisonError::into_inner).insert(store, files);"#,
        new: r#"self.serves.write().unwrap_or_else(PoisonError::into_inner).entry(store).or_default().extend(files);"# },
    Plant { name: "routes_not_shown_what_a_round_left", covers: "4.8 what the routes answer from", file: "pass.rs",
        old: r#"        self.face.show(crate::http::Snapshot::of(&self.held, self.iss.clone()));
        self.write_files(false);"#,
        new: r#"        self.write_files(false);"# },

    // ---- 4.9, the files written ----
    Plant { name: "report_spec_is_the_formats", covers: "4.9 report: spec", file: "pass.rs",
        old: r#"("spec", Json::text(SPEC)),"#,
        new: r#"("spec", Json::text("ciris/study/0")),"# },
    Plant { name: "report_iss_is_empty_where_there_is_none", covers: "4.9 report: iss", file: "pass.rs",
        old: r#"("iss", Json::text_or_null(self.iss.as_deref())),"#,
        new: r#"("iss", Json::text(self.iss.as_deref().unwrap_or_default())),"# },
    Plant { name: "report_at_in_seconds", covers: "4.9 report: at", file: "pass.rs",
        old: r#"|at| Json::Int(i128::from(at))"#,
        new: r#"|at| Json::Int(i128::from(at / 1000))"# },
    Plant { name: "at_given_where_no_round_reached_step_3", covers: "4.9 report: at, where no round reached step 3", file: "pass.rs",
        old: r#"self.last = Last { made: true, at: self.last.at, refused, stopped, stores, gone, wanted };"#,
        new: r#"self.last = Last { made: true, at: self.last.at.or(Some(0)), refused, stopped, stores, gone, wanted };"# },
    Plant { name: "report_never_refused", covers: "4.9 report: refused", file: "pass.rs",
        old: r#"("refused", self.last.refused.as_ref().map_or(Json::Null, Refused::json)),"#,
        new: r#"("refused", self.last.refused.as_ref().filter(|r| r.code.is_empty()).map_or(Json::Null, Refused::json)),"# },
    Plant { name: "report_never_stopped", covers: "4.9 report: stopped", file: "pass.rs",
        old: r#"let (stopped, reports) = (round.stopped, round.reports);"#,
        new: r#"let (stopped, reports) = (round.stopped && round.reports.is_empty(), round.reports);"# },
    Plant { name: "report_stores_in_the_other_order", covers: "4.9 report: stores", file: "pass.rs",
        old: r#"self.last.stores.iter().map(StoreReport::json)"#,
        new: r#"self.last.stores.iter().rev().map(StoreReport::json)"# },
    Plant { name: "signers_concluded_as_the_store_says", covers: "4.9 report: signers", file: "pass.rs",
        old: r#"            if seen.concluded.contains(&entry.id) {
                counts.1 += 1;"#,
        new: r#"            if entry.concluded {
                counts.1 += 1;"# },
    Plant { name: "gone_where_any_store_reached_its_plan", covers: "4.9 report: gone", file: "pass.rs",
        old: r#"round.reached_4.iter().all(|reached| *reached).then(|| {"#,
        new: r#"round.reached_4.iter().any(|reached| *reached).then(|| {"# },
    Plant { name: "gone_of_every_signer", covers: "4.9 report: gone", file: "pass.rs",
        old: r#"for entry in self.held.entries.values().filter(|e| e.signer == iss) {"#,
        new: r#"for entry in self.held.entries.values().filter(|e| !e.signer.is_empty()) {"# },
    Plant { name: "gone_where_a_store_was_refused_twice", covers: "4.9 gone: a store that did not reach step 4", file: "pass.rs",
        old: r#"        report.counts = Some([opened.records(), count_lines(&rows_text), count_lines(&waiting_text)]);
"#,
        new: r#"        report.counts = Some([opened.records(), count_lines(&rows_text), count_lines(&waiting_text)]);
        round.reached_4[i] = true;
"# },
    Plant { name: "unread_not_counted", covers: "4.9 report: unread", file: "read.rs",
        old: r#"                None => unread += 1,"#,
        new: r#"                None => unread += 0,"# },
    Plant { name: "names_no_entry_where_all_it_names_have_none", covers: "4.9 report: names_no_entry", file: "read.rs",
        old: r#".filter(|e| e.names.iter().any(|n| !self.entries.contains_key(n)))"#,
        new: r#".filter(|e| e.names.iter().all(|n| !self.entries.contains_key(n)))"# },
    Plant { name: "store_path_is_its_folder", covers: "4.9 store: path", file: "pass.rs",
        old: r#"StoreReport { path: store.written.clone(), place: store.place.word(), ..StoreReport::default() }"#,
        new: r#"StoreReport { path: store.folder.to_string_lossy().into_owned(), place: store.place.word(), ..StoreReport::default() }"# },
    Plant { name: "store_place_is_always_self", covers: "4.9 store: place", file: "pass.rs",
        old: r#"StoreReport { path: store.written.clone(), place: store.place.word(), ..StoreReport::default() }"#,
        new: r#"StoreReport { path: store.written.clone(), place: Place::Own.word(), ..StoreReport::default() }"# },
    Plant { name: "store_records_are_its_lines", covers: "4.9 store: records", file: "pass.rs",
        old: r#"("records", count(0)),"#,
        new: r#"("records", count(1)),"# },
    Plant { name: "store_lines_are_its_records", covers: "4.9 store: lines", file: "pass.rs",
        old: r#"("lines", count(1)),"#,
        new: r#"("lines", count(0)),"# },
    Plant { name: "store_lines_are_those_handed", covers: "4.9 the counts of a store", file: "pass.rs",
        old: r#"report.counts = Some([opened.records(), count_lines(&rows_text), count_lines(&waiting_text)]);"#,
        new: r#"report.counts = Some([opened.records(), lines.len(), count_lines(&waiting_text)]);"# },
    Plant { name: "store_waiting_are_its_lines", covers: "4.9 store: waiting", file: "pass.rs",
        old: r#"("waiting", count(2)),"#,
        new: r#"("waiting", count(1)),"# },
    Plant { name: "refusal_code_and_words_the_other_way", covers: "4.9 store: refused", file: "pass.rs",
        old: r#"Json::obj([("code", Json::text(self.code.as_str())), ("words", Json::text(self.words.as_str()))])"#,
        new: r#"Json::obj([("code", Json::text(self.words.as_str())), ("words", Json::text(self.code.as_str()))])"# },
    Plant { name: "stopped_at_not_given_where_the_flag_stops", covers: "4.9 store: stopped_at", file: "pass.rs",
        old: r#"            if round.stop.load(Ordering::SeqCst) {
                report.stopped_at = Some(line.record.clone());
"#,
        new: r#"            if round.stop.load(Ordering::SeqCst) {
"# },
    Plant { name: "stopped_at_not_given_where_the_door_refuses", covers: "4.9 store: stopped_at", file: "pass.rs",
        old: r#"                    report.refused = Some(Refused::new("study_door", &words));
                    report.stopped_at = Some(line.record.clone());
"#,
        new: r#"                    report.refused = Some(Refused::new("study_door", &words));
"# },
    Plant { name: "signed_the_newest_first", covers: "4.9 store: signed", file: "pass.rs",
        old: r#"report.signed.push(line.record.clone());"#,
        new: r#"report.signed.insert(0, line.record.clone());"# },
    Plant { name: "followed_among_the_signed", covers: "4.9 store: followed", file: "pass.rs",
        old: r#"report.followed.push(line.record.clone());"#,
        new: r#"report.signed.push(line.record.clone());"# },
    Plant { name: "unchanged_is_one", covers: "4.9 store: unchanged", file: "pass.rs",
        old: r#"report.unchanged += 1;"#,
        new: r#"report.unchanged = 1;"# },
    Plant { name: "ended_among_the_unsettled", covers: "4.9 store: ended", file: "pass.rs",
        old: r#"Decided::Ended => report.ended.push(line.record.clone()),"#,
        new: r#"Decided::Ended => report.unsettled.push(line.record.clone()),"# },
    Plant { name: "split_among_the_ended", covers: "4.9 store: split", file: "pass.rs",
        old: r#"Decided::Split => report.split.push(line.record.clone()),"#,
        new: r#"Decided::Split => report.ended.push(line.record.clone()),"# },
    Plant { name: "unsettled_among_the_split", covers: "4.9 store: unsettled", file: "pass.rs",
        old: r#"Decided::Unsettled => report.unsettled.push(line.record.clone()),"#,
        new: r#"Decided::Unsettled => report.split.push(line.record.clone()),"# },
    Plant { name: "not_held_among_the_cites_unsigned", covers: "4.9 store: not_held", file: "pass.rs",
        old: r#"report.not_held.push(line.record.clone());"#,
        new: r#"report.cites_unsigned.push(line.record.clone());"# },
    Plant { name: "cites_unsigned_among_the_not_held", covers: "4.9 store: cites_unsigned", file: "pass.rs",
        old: r#"Decided::CitesUnsigned => report.cites_unsigned.push(line.record.clone()),"#,
        new: r#"Decided::CitesUnsigned => report.not_held.push(line.record.clone()),"# },
    Plant { name: "read_file_is_of_the_commons", covers: "4.9 the read's file", file: "pass.rs",
        old: r#"write_file(&folder, "records.jsonl", &self.read_written(View::Node), outside_a_round);"#,
        new: r#"write_file(&folder, "records.jsonl", &self.read_written(View::Commons), outside_a_round);"# },
    Plant { name: "wanted_in_the_other_order", covers: "4.9 wanted: once and in order", file: "pass.rs",
        old: r#"for (digest, store) in &round.wanted {"#,
        new: r#"for (digest, store) in round.wanted.iter().rev() {"# },
    Plant { name: "wanted_for_the_store_named_last", covers: "4.9 wanted: its store", file: "pass.rs",
        old: r#"*first = (*first).min(i);"#,
        new: r#"*first = (*first).max(i);"# },
    Plant { name: "wanted_for_the_store_passed_first", covers: "4.9 wanted: its store", file: "pass.rs",
        old: r#"            let first = round.wanted.entry(d).or_insert(i);
            *first = (*first).min(i);"#,
        new: r#"            round.wanted.entry(d).or_insert(i);"# },
    Plant { name: "wanted_repo_is_the_commit", covers: "4.9 wanted: what the store says", file: "pass.rs",
        old: r#"("repo", member(listed.and_then(|l| l.repo.as_ref()))),"#,
        new: r#"("repo", member(listed.and_then(|l| l.commit.as_ref()))),"# },
    Plant { name: "wanted_at_is_the_path", covers: "4.9 wanted: what the store says", file: "pass.rs",
        old: r#"("at", member(listed.and_then(|l| l.at.as_ref()))),"#,
        new: r#"("at", member(listed.and_then(|l| l.path.as_ref()))),"# },
    Plant { name: "wanted_nothing_of_a_store_the_door_refused", covers: "4.9 wanted: a store refused in step 5", file: "pass.rs",
        old: r#"        for d in lacking {
            let first"#,
        new: r#"        for d in lacking.into_iter().filter(|_| report.refused.is_none()) {
            let first"# },
    Plant { name: "files_written_before_any_round", covers: "4.9 written outside a round", file: "pass.rs",
        old: r#"        if self.last.made {
            self.write_files(true);
        }"#,
        new: r#"        self.write_files(true);"# },
    Plant { name: "files_not_written_again_outside_a_round", covers: "4.9 written outside a round", file: "pass.rs",
        old: r#"        if self.last.made {
            self.write_files(true);
        }"#,
        new: r#"        if self.last.made && self.last.stores.len() > 1000 {
            self.write_files(true);
        }"# },

    // ---- 4.1, the adapter ----
    Plant { name: "adapter_makes_no_round_when_it_starts", covers: "4.1 the adapter", file: "lib.rs",
        old: r#"        module.round(engine, engine, &stop, &now_ms, None).await;
        let every = module.every();"#,
        new: r#"        let every = module.every();"# },
];
