//! The planted faults of brief 3 (`design/briefs/WORDS.md`, part 5). Each `old` is found exactly once in its file,
//! and the program checks that before it builds.
//!
//! A file with a `/` is one of the program `study-words`, taken from `rust/node`. Every other is one of the module.
//!
//! No plant here is a change that no case and no script can show. Some that were thought of and left out, with why:
//!
//! - a commit of another length than 40, or a name, asked of git: git gives no object for it, and the word is
//!   `commit` either way;
//! - a path that holds a byte 0 asked of git: the system starts no program with such an argument, and the word is
//!   `path` either way;
//! - a folder or a commit of another repository taken as a plain file: git gives no file for its id, and the word is
//!   `path` either way. The plants for those two change what is asked, and the word;
//! - the bytes of `copied` taken from another store than the first that holds them: they are the same bytes;
//! - git's own questions left on, or git given a standard input: no source of the gate's asks anything;
//! - one of the two settings that keep git's own upkeep off taken away: either alone keeps it off in git 2.43.0.
//!   The plant takes both;
//! - the caller's `GIT_DIR` left in, alone: every call but `init` names its repository with `--git-dir`, and `init`
//!   is given the folder, which stands over the variable in git 2.43.0. So nothing the program does changes. It was
//!   in this list until the whole list was first run on a committed tree, on 2026-12-24, and nothing caught it. An
//!   earlier pass had counted it caught, most likely by a race in git's own upkeep, which the program then still
//!   started. The plant in its place leaves `GIT_WORK_TREE` in, and with that git makes no repository to fetch into.

use crate::Plant;

#[rustfmt::skip]
pub const PLANTS: &[Plant] = &[
    // ---- 4.2, the commands ----
    Plant { name: "gather_wanted_counts_what_was_got", covers: "words 4.2 gather: wanted", file: "words/src/main.rs",
        old: r#"        "{} wanted: {already} already there, {copied} copied, {fetched} fetched, {missing} missing\n",
        wanted.len()"#,
        new: r#"        "{} wanted: {already} already there, {copied} copied, {fetched} fetched, {missing} missing\n",
        wanted.len() - missing"# },
    Plant { name: "gather_already_counted_as_copied", covers: "words 4.2 gather: already there", file: "words/src/main.rs",
        old: r#"want::Found::Already => already += 1,"#,
        new: r#"want::Found::Already => copied += 1,"# },
    Plant { name: "gather_copied_counted_as_fetched", covers: "words 4.2 gather: copied", file: "words/src/main.rs",
        old: r#"want::Found::Copied(_) => copied += 1,"#,
        new: r#"want::Found::Copied(_) => fetched += 1,"# },
    Plant { name: "gather_fetched_counted_as_copied", covers: "words 4.2 gather: fetched", file: "words/src/main.rs",
        old: r#"_ => fetched += 1,"#,
        new: r#"_ => copied += 1,"# },
    Plant { name: "gather_last_line_comes_first", covers: "words 4.2 gather: the last line", file: "words/src/main.rs",
        old: r#"    out.push_str(&format!(
        "{} wanted: {already} already there, {copied} copied, {fetched} fetched, {missing} missing\n",
        wanted.len()
    ));"#,
        new: r#"    out.insert_str(0, &format!(
        "{} wanted: {already} already there, {copied} copied, {fetched} fetched, {missing} missing\n",
        wanted.len()
    ));"# },
    Plant { name: "gather_last_line_counts_in_another_order", covers: "words 4.2 gather: the last line", file: "words/src/main.rs",
        old: r#""{} wanted: {already} already there, {copied} copied, {fetched} fetched, {missing} missing\n","#,
        new: r#""{} wanted: {already} already there, {fetched} fetched, {copied} copied, {missing} missing\n","# },
    Plant { name: "missing_line_without_sha_256", covers: "words 4.2 gather: the line of a missing file", file: "words/src/main.rs",
        old: r#"out.push_str(&format!("  missing  sha-256:{}: {why}\n", one.hex));"#,
        new: r#"out.push_str(&format!("  missing  {}: {why}\n", one.hex));"# },
    Plant { name: "missing_places_joined_by_a_comma", covers: "words 4.2 gather: the line of a missing file", file: "words/src/want.rs",
        old: r#"Some(format!("not_found: {}", asked.join("; ")))"#,
        new: r#"Some(format!("not_found: {}", asked.join(", ")))"# },
    Plant { name: "missing_place_written_path_first", covers: "words 4.2 gather: the line of a missing file", file: "words/src/want.rs",
        old: r#".map(|(place, word)| format!("{}@{}:{} {word}", place.repo, place.commit, place.at))"#,
        new: r#".map(|(place, word)| format!("{}@{}:{} {word}", place.repo, place.at, place.commit))"# },
    Plant { name: "gather_ends_with_0_where_a_file_is_missing", covers: "words 4.2 gather: how it ends", file: "words/src/main.rs",
        old: r#"Ok(if missing > 0 { SHORT } else { 0 })"#,
        new: r#"Ok(0)"# },
    Plant { name: "pack_ends_with_0_where_an_entry_is_wrong", covers: "words 4.2 pack: how it ends", file: "words/src/main.rs",
        old: r#"Ok(if wrong.is_empty() { 0 } else { SHORT })"#,
        new: r#"Ok(0)"# },
    Plant { name: "pack_wrong_line_names_the_digest", covers: "words 4.2 pack: the line and the counts", file: "words/src/main.rs",
        old: r#"_ => wrong.push(format!("  WRONG    {path}: not the file its digest names\n")),"#,
        new: r#"_ => wrong.push(format!("  WRONG    {}: not the file its digest names\n", entry.digest)),"# },
    Plant { name: "pack_written_and_already_the_other_way", covers: "words 4.2 pack: the line and the counts", file: "words/src/main.rs",
        old: r#""{records} records and {files} files of {} stores: {written} written, {already} already there\n","#,
        new: r#""{records} records and {files} files of {} stores: {already} written, {written} already there\n","# },
    Plant { name: "pack_wrong_lines_come_last", covers: "words 4.2 pack: the line and the counts", file: "words/src/main.rs",
        old: r#"    out.extend(wrong.iter().map(String::as_str));
    out.push_str(&format!(
        "{records} records and {files} files of {} stores: {written} written, {already} already there\n",
        stores.len()
    ));"#,
        new: r#"    out.push_str(&format!(
        "{records} records and {files} files of {} stores: {written} written, {already} already there\n",
        stores.len()
    ));
    out.extend(wrong.iter().map(String::as_str));"# },
    Plant { name: "pack_counts_the_records_of_its_last_store", covers: "words 4.2 pack: the line and the counts", file: "words/src/main.rs",
        old: r#"            take(&store.record_file(name)?)?;
            records += 1;"#,
        new: r#"            take(&store.record_file(name)?)?;
            records = store.record_names.len();"# },
    Plant { name: "pack_counts_an_entry_it_does_not_take", covers: "words 4.2 pack: the line and the counts", file: "words/src/main.rs",
        old: r#"            let Some(path) = entry.path.as_deref() else { continue };
            match std::fs::read(store.at(path)) {"#,
        new: r#"            files += usize::from(entry.path.is_none());
            let Some(path) = entry.path.as_deref() else { continue };
            match std::fs::read(store.at(path)) {"# },
    Plant { name: "to_given_twice_takes_the_last", covers: "words 4.2 an option given twice", file: "words/src/main.rs",
        old: r#"                    if to.replace(folder).is_some() {
                        return None;
                    }"#,
        new: r#"                    to = Some(folder);"# },
    Plant { name: "an_option_not_taken_is_a_store", covers: "words 4.2 what is not taken", file: "words/src/main.rs",
        old: r#"other if other.starts_with("--") => return None,"#,
        new: r#"other if other.starts_with("---") => return None,"# },
    Plant { name: "pack_takes_a_source", covers: "words 4.2 what is not taken", file: "words/src/main.rs",
        old: r#"if stores.is_empty() || (command == Command::Pack && !sources.is_empty()) {"#,
        new: r#"if stores.is_empty() {"# },
    Plant { name: "no_store_is_taken", covers: "words 4.2 what is not taken", file: "words/src/main.rs",
        old: r#"if stores.is_empty() || (command == Command::Pack && !sources.is_empty()) {"#,
        new: r#"if command == Command::Pack && !sources.is_empty() {"# },
    Plant { name: "a_source_cut_at_its_last_equals", covers: "words 4.2 a source cut at its first =", file: "words/src/main.rs",
        old: r#"let source = match text.split_once('=') {"#,
        new: r#"let source = match text.rsplit_once('=') {"# },
    Plant { name: "pack_opens_a_store_as_gather_does", covers: "words 4.2 pack reads names and bytes only", file: "words/src/want.rs",
        old: r#"Store::open(given, schema, |opened, _| opened.take_rows_as_found())"#,
        new: r#"Store::open(given, schema, |opened, schema| opened.made(schema).map(|_| ()))"# },
    Plant { name: "gather_opens_a_store_as_pack_does", covers: "words 4.2 gather opens a store as rows does", file: "words/src/want.rs",
        old: r#"let mut store = Store::open(given, schema, |opened, schema| opened.made(schema).map(|_| ()))?;"#,
        new: r#"let mut store = Store::open(given, schema, |opened, _| opened.take_rows_as_found())?;"# },

    // ---- 4.3, what the stores want ----
    Plant { name: "stores_wanted_in_the_other_order", covers: "words 4.3 the order of stores", file: "words/src/want.rs",
        old: r#"    for store in stores {
        for hex in store.references.iter().flatten() {"#,
        new: r#"    for store in stores.iter().rev() {
        for hex in store.references.iter().flatten() {"# },
    Plant { name: "wanted_records_in_the_other_order", covers: "words 4.3 the order of records", file: "words/src/want.rs",
        old: r#"ids.sort_unstable();"#,
        new: r#"ids.sort_unstable_by(|a, b| b.cmp(a));"# },
    Plant { name: "records_in_the_order_of_their_files_names", covers: "words 4.3 the order of records", file: "words/src/want.rs",
        old: r#"        ids.sort_unstable();
"#,
        new: r#""# },
    Plant { name: "references_in_the_other_order", covers: "words 4.3 the order of references", file: "words/src/want.rs",
        old: r#"references.push(record.files().map(str::to_owned).collect());"#,
        new: r#"references.push(record.files().map(str::to_owned).collect::<Vec<String>>().into_iter().rev().collect());"# },
    Plant { name: "wanted_each_time_it_is_met", covers: "words 4.3 wanted once", file: "words/src/want.rs",
        old: r#"if store.holds(hex) || !met.insert(hex.as_str()) {"#,
        new: r#"if store.holds(hex) || (!met.insert(hex.as_str()) && hex.is_empty()) {"# },
    Plant { name: "not_wanted_where_another_store_holds_it", covers: "words 4.3 held by its own store alone", file: "words/src/want.rs",
        old: r#"if store.holds(hex) || !met.insert(hex.as_str()) {"#,
        new: r#"if stores.iter().any(|other| other.holds(hex)) || !met.insert(hex.as_str()) {"# },
    Plant { name: "a_store_holds_a_file_whatever_its_bytes", covers: "words 4.3 what a store holds", file: "words/src/want.rs",
        old: r#"(sha256_hex(&bytes) == hex).then_some(bytes)"#,
        new: r#"Some(bytes)"# },
    Plant { name: "a_path_from_the_root_taken_from_the_store", covers: "words 4.3 what a store holds", file: "words/src/want.rs",
        old: r#"Path::new(&self.given).join(path)"#,
        new: r#"Path::new(&self.given).join(path.trim_start_matches('/'))"# },
    Plant { name: "already_is_not_asked", covers: "words 4.3 already", file: "words/src/want.rs",
        old: r#"let found = if blobs::has(blobs, hex) {"#,
        new: r#"let found = if blobs::has(blobs, hex) && hex.is_empty() {"# },
    Plant { name: "copied_before_already", covers: "words 4.3 already", file: "words/src/want.rs",
        old: r#"            let found = if blobs::has(blobs, hex) {
                Found::Already
            } else if let Some(bytes) = stores.iter().find_map(|other| other.bytes(hex)) {
                Found::Copied(bytes)
            } else {"#,
        new: r#"            let found = if let Some(bytes) = stores.iter().find_map(|other| other.bytes(hex)) {
                Found::Copied(bytes)
            } else if blobs::has(blobs, hex) {
                Found::Already
            } else {"# },
    Plant { name: "copied_is_not_asked", covers: "words 4.3 copied", file: "words/src/want.rs",
        old: r#"} else if let Some(bytes) = stores.iter().find_map(|other| other.bytes(hex)) {"#,
        new: r#"} else if let Some(bytes) = stores.iter().find_map(|other| other.bytes(hex)).filter(|_| hex.is_empty()) {"# },
    Plant { name: "unnamed_called_no_source", covers: "words 4.3 unnamed", file: "words/src/want.rs",
        old: r#"                if places.is_empty() {
                    Found::Unnamed"#,
        new: r#"                if places.is_empty() {
                    Found::NoSource"# },
    Plant { name: "no_source_called_unnamed", covers: "words 4.3 no_source", file: "words/src/want.rs",
        old: r#"true => Found::NoSource,"#,
        new: r#"true => Found::Unnamed,"# },
    Plant { name: "no_source_where_one_place_has_none", covers: "words 4.3 no_source", file: "words/src/want.rs",
        old: r#"                    places.retain(|place| sources.iter().any(|source| source.name == place.repo));
                    match places.is_empty() {"#,
        new: r#"                    let all = places.len();
                    places.retain(|place| sources.iter().any(|source| source.name == place.repo));
                    match places.len() < all {"# },
    Plant { name: "fetched_asks_the_first_place_alone", covers: "words 4.3 fetched", file: "words/src/want.rs",
        old: r#"let Some(place) = places.get(turn) else { continue };"#,
        new: r#"let Some(place) = places.get(turn).filter(|_| turn == 0) else { continue };"# },
    Plant { name: "places_asked_in_the_other_order", covers: "words 4.3 fetched", file: "words/src/want.rs",
        old: r#"let Some(place) = places.get(turn) else { continue };"#,
        new: r#"let Some(place) = places.iter().rev().nth(turn) else { continue };"# },
    Plant { name: "not_found_names_the_last_place_alone", covers: "words 4.3 not_found", file: "words/src/want.rs",
        old: r#"Some(format!("not_found: {}", asked.join("; ")))"#,
        new: r#"Some(format!("not_found: {}", asked.last().cloned().unwrap_or_default()))"# },
    Plant { name: "not_found_names_a_place_that_was_not_asked", covers: "words 4.3 not_found", file: "words/src/want.rs",
        old: r#"                    places.retain(|place| sources.iter().any(|source| source.name == place.repo));
                    match places.is_empty() {"#,
        new: r#"                    match !places.iter().any(|place| sources.iter().any(|source| source.name == place.repo)) {"# },
    Plant { name: "also_is_not_read", covers: "words 4.3 the places, also among them", file: "words/src/want.rs",
        old: r#"let also = entry.value.get("also").and_then(Value::as_list).unwrap_or_default();"#,
        new: r#"let also: &[Value] = &[];"# },
    Plant { name: "also_before_the_entrys_own_place", covers: "words 4.3 the places, also among them", file: "words/src/want.rs",
        old: r#"for place in std::iter::once(&entry.value).chain(also).filter_map(place) {"#,
        new: r#"for place in also.iter().chain(std::iter::once(&entry.value)).filter_map(place) {"# },
    Plant { name: "an_item_of_also_takes_its_own_repo", covers: "words 4.3 the places, also among them", file: "words/src/want.rs",
        old: r#"repo: repo.to_owned(),"#,
        new: r#"repo: from.str_of("repo").unwrap_or(repo).to_owned(),"# },
    Plant { name: "a_place_of_an_entry_that_has_a_path", covers: "words 4.3 the places, also among them", file: "words/src/want.rs",
        old: r#"let Some(entry) = self.entry(hex).filter(|entry| entry.path.is_none()) else { return };"#,
        new: r#"let Some(entry) = self.entry(hex) else { return };"# },
    Plant { name: "a_place_is_listed_each_time", covers: "words 4.3 a place listed once", file: "words/src/want.rs",
        old: r#"            if !into.contains(&place) {
                into.push(place);
            }"#,
        new: r#"            into.push(place);"# },

    // ---- 4.4, a place asked of a source ----
    Plant { name: "a_commit_the_source_lacks_is_called_path", covers: "words 4.4 the word commit", file: "words/src/git.rs",
        old: r#"                if known.get(*commit) != Some(&true) {
                    return Err("commit");"#,
        new: r#"                if known.get(*commit) != Some(&true) {
                    return Err("path");"# },
    Plant { name: "a_path_not_asked_is_called_commit", covers: "words 4.4 the word path", file: "words/src/git.rs",
        old: r#"                if !can_be_asked(path) {
                    return Err("path");"#,
        new: r#"                if !can_be_asked(path) {
                    return Err("commit");"# },
    Plant { name: "nothing_at_the_path_is_called_other", covers: "words 4.4 the word path", file: "words/src/git.rs",
        old: r#"plain_file(&entry).ok_or("path")"#,
        new: r#"plain_file(&entry).ok_or("other")"# },
    Plant { name: "other_bytes_are_called_path", covers: "words 4.4 the word other", file: "words/src/want.rs",
        old: r#"Ok(_) => words.push("other"),"#,
        new: r#"Ok(_) => words.push("path"),"# },
    Plant { name: "a_file_is_kept_whatever_its_hash", covers: "words 4.4 the word other", file: "words/src/want.rs",
        old: r#"Ok(file) if sha256_hex(&file) == hex => *bytes = Some(file),"#,
        new: r#"Ok(file) if !hex.is_empty() => *bytes = Some(file),"# },
    Plant { name: "a_commit_in_capitals_is_asked", covers: "words 4.4 the commit's form", file: "words/src/git.rs",
        old: r#"commit.len() == 40 && commit.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))"#,
        new: r#"commit.len() == 40 && commit.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F'))"# },
    Plant { name: "an_object_of_any_kind_is_a_commit", covers: "words 4.4 an object that is no commit", file: "words/src/git.rs",
        old: r#"&& self.gives(dir, ["cat-file", "-t", *commit]).is_some_and(|kind| kind == b"commit\n");"#,
        new: r#"&& self.gives(dir, ["cat-file", "-t", *commit]).is_some();"# },
    Plant { name: "a_path_with_an_empty_part_is_asked", covers: "words 4.4 a path that is not asked", file: "words/src/git.rs",
        old: r#"!path.contains('\0') && path.split('/').all(|part| !matches!(part, "" | "." | ".."))"#,
        new: r#"!path.contains('\0') && path.split('/').all(|part| !matches!(part, "." | ".."))"# },
    Plant { name: "a_path_with_a_part_that_is_a_dot_is_asked", covers: "words 4.4 a path that is not asked", file: "words/src/git.rs",
        old: r#"!path.contains('\0') && path.split('/').all(|part| !matches!(part, "" | "." | ".."))"#,
        new: r#"!path.contains('\0') && path.split('/').all(|part| !matches!(part, "" | ".."))"# },
    Plant { name: "a_path_with_a_part_that_is_two_dots_is_asked", covers: "words 4.4 a path that is not asked", file: "words/src/git.rs",
        old: r#"!path.contains('\0') && path.split('/').all(|part| !matches!(part, "" | "." | ".."))"#,
        new: r#"!path.contains('\0') && path.split('/').all(|part| !matches!(part, "" | "."))"# },
    Plant { name: "a_folder_is_listed_to_its_files", covers: "words 4.4 a folder", file: "words/src/git.rs",
        old: r#"["ls-tree", *commit, "--", *path]"#,
        new: r#"["ls-tree", "-r", *commit, "--", *path]"# },
    Plant { name: "a_link_is_a_plain_file", covers: "words 4.4 a link", file: "words/src/git.rs",
        old: r#"(matches!(mode, "100644" | "100755") && kind == "blob" && parts.next().is_none())"#,
        new: r#"(matches!(mode, "100644" | "100755" | "120000") && kind == "blob" && parts.next().is_none())"# },
    Plant { name: "another_repositorys_commit_is_called_commit", covers: "words 4.4 another repository's commit", file: "words/src/git.rs",
        old: r#"plain_file(&entry).ok_or("path")"#,
        new: r#"plain_file(&entry).ok_or(if entry.starts_with(b"160000 ") { "commit" } else { "path" })"# },
    Plant { name: "a_file_that_runs_is_no_plain_file", covers: "words 4.4 a plain file that runs", file: "words/src/git.rs",
        old: r#"(matches!(mode, "100644" | "100755") && kind == "blob" && parts.next().is_none())"#,
        new: r#"(matches!(mode, "100644") && kind == "blob" && parts.next().is_none())"# },
    Plant { name: "line_endings_turned", covers: "words 4.4 the bytes unchanged", file: "words/src/git.rs",
        old: r#"ids.into_iter().map(|id| self.gives(dir, ["cat-file", "blob", &id?]).ok_or("path")).collect()"#,
        new: r#"ids.into_iter()
            .map(|id| {
                let bytes = self.gives(dir, ["cat-file", "blob", &id?]).ok_or("path")?;
                Ok(bytes.into_iter().filter(|b| *b != b'\r').collect())
            })
            .collect()"# },
    Plant { name: "the_callers_work_tree_stays", covers: "words 4.4 the caller's GIT_DIR taken out", file: "words/src/git.rs",
        old: r#"listed.split_whitespace().filter(|name| !STAY.contains(name)).chain(MATCHING).map(OsString::from).collect();"#,
        new: r#"listed.split_whitespace().filter(|name| !STAY.contains(name) && *name != "GIT_WORK_TREE").chain(MATCHING).map(OsString::from).collect();"# },
    Plant { name: "nothing_of_the_callers_is_taken_out", covers: "words 4.4 the caller's GIT_DIR taken out", file: "words/src/git.rs",
        old: r#"        for name in &self.taken_out {
            git.env_remove(name);
        }"#,
        new: r#"        let _ = &self.taken_out;"# },
    Plant { name: "git_config_count_is_taken_out", covers: "words 4.4 the caller's setting kept", file: "words/src/git.rs",
        old: r#"const STAY: [&str; 2] = ["GIT_CONFIG_PARAMETERS", "GIT_CONFIG_COUNT"];"#,
        new: r#"const STAY: [&str; 2] = ["GIT_CONFIG_PARAMETERS", "GIT_CONFIG_PARAMETERS"];"# },
    Plant { name: "git_config_parameters_is_taken_out", covers: "words 4.4 the caller's setting kept", file: "words/src/git.rs",
        old: r#"const STAY: [&str; 2] = ["GIT_CONFIG_PARAMETERS", "GIT_CONFIG_COUNT"];"#,
        new: r#"const STAY: [&str; 2] = ["GIT_CONFIG_COUNT", "GIT_CONFIG_COUNT"];"# },
    Plant { name: "a_path_is_matched_as_a_pattern", covers: "words 4.4 a path as it is written", file: "words/src/git.rs",
        old: r#"git.env("GIT_TERMINAL_PROMPT", "0").env("GIT_LITERAL_PATHSPECS", "1");"#,
        new: r#"git.env("GIT_TERMINAL_PROMPT", "0");"# },
    Plant { name: "the_callers_way_with_paths_stays", covers: "words 4.4 a path as it is written", file: "words/src/git.rs",
        old: r#"listed.split_whitespace().filter(|name| !STAY.contains(name)).chain(MATCHING).map(OsString::from).collect();"#,
        new: r#"listed.split_whitespace().filter(|name| !STAY.contains(name)).chain(MATCHING.into_iter().skip(2)).map(OsString::from).collect();"# },
    Plant { name: "a_failed_call_fails_each_of_its_commits", covers: "words 4.4 each commit alone where a call fails", file: "words/src/git.rs",
        old: r#"let is = (all || self.fetch(dir, true, std::slice::from_ref(commit)))"#,
        new: r#"let is = all"# },
    Plant { name: "the_folder_git_works_in_stays", covers: "words 4.4 the folder git works in", file: "words/src/git.rs",
        old: r#"        let _ = std::fs::remove_dir_all(&self.0);"#,
        new: r#"        let _ = &self.0;"# },

    // ---- 4.5, the blob folder ----
    Plant { name: "a_file_under_the_name_is_had", covers: "words 4.5 the hash when a file is asked", file: "words/src/blobs.rs",
        old: r#"std::fs::read(folder.join(hex)).is_ok_and(|bytes| sha256_hex(&bytes) == hex)"#,
        new: r#"std::fs::read(folder.join(hex)).is_ok_and(|bytes| sha256_hex(&bytes).len() == hex.len())"# },
    Plant { name: "a_file_under_the_name_is_not_written_over", covers: "words 4.5 written over", file: "words/src/blobs.rs",
        old: r#"let moved = std::fs::write(&other, bytes).and_then(|()| std::fs::rename(&other, &file));"#,
        new: r#"let moved = match file.is_file() {
            true => Ok(()),
            false => std::fs::write(&other, bytes).and_then(|()| std::fs::rename(&other, &file)),
        };"# },
    Plant { name: "pack_takes_no_record", covers: "words 4.5 the records pack takes", file: "words/src/main.rs",
        old: r#"            take(&store.record_file(name)?)?;
            records += 1;"#,
        new: r#"            store.record_file(name)?;
            records += 1;"# },
    Plant { name: "pack_takes_the_records_in_the_other_order", covers: "words 4.5 the records pack takes", file: "words/src/main.rs",
        old: r#"for name in &store.record_names {"#,
        new: r#"for name in store.record_names.iter().rev() {"# },
    Plant { name: "pack_takes_an_entry_whatever_its_bytes", covers: "words 4.5 the entries pack takes", file: "words/src/main.rs",
        old: r#"Ok(bytes) if ciris_study::store::digest(&bytes) == entry.digest => {"#,
        new: r#"Ok(bytes) if !entry.digest.is_empty() => {"# },
    Plant { name: "pack_takes_no_entry", covers: "words 4.5 the entries pack takes", file: "words/src/main.rs",
        old: r#"                    take(&bytes)?;
                    files += 1;"#,
        new: r#"                    files += 1;"# },

    // ---- 4.6, refusals, and the order of what is done ----
    Plant { name: "a_source_with_nothing_before_is_taken", covers: "words 4.6 bad_source", file: "words/src/main.rs",
        old: r#"Some((name, at)) if !name.is_empty() && !at.is_empty() && sources.iter().all(|s| s.name != name) => {"#,
        new: r#"Some((name, at)) if !at.is_empty() && sources.iter().all(|s| s.name != name) => {"# },
    Plant { name: "a_source_with_nothing_after_is_taken", covers: "words 4.6 bad_source", file: "words/src/main.rs",
        old: r#"Some((name, at)) if !name.is_empty() && !at.is_empty() && sources.iter().all(|s| s.name != name) => {"#,
        new: r#"Some((name, at)) if !name.is_empty() && sources.iter().all(|s| s.name != name) => {"# },
    Plant { name: "a_source_named_twice_is_taken", covers: "words 4.6 bad_source", file: "words/src/main.rs",
        old: r#"Some((name, at)) if !name.is_empty() && !at.is_empty() && sources.iter().all(|s| s.name != name) => {"#,
        new: r#"Some((name, at)) if !name.is_empty() && !at.is_empty() => {"# },
    Plant { name: "a_link_to_a_folder_is_no_folder", covers: "words 4.6 not_a_folder", file: "words/src/blobs.rs",
        old: r#"match std::fs::metadata(given) {"#,
        new: r#"match std::fs::symlink_metadata(given) {"# },
    Plant { name: "a_file_at_blobs_is_not_refused", covers: "words 4.6 not_a_folder", file: "words/src/blobs.rs",
        old: r#"Ok(found) if !found.is_dir() => Err(Refusal(format!("not_a_folder: {given}"))),"#,
        new: r#"Ok(found) if found.is_symlink() => Err(Refusal(format!("not_a_folder: {given}"))),"# },
    Plant { name: "no_git_is_called_cannot_read", covers: "words 4.6 no_git", file: "words/src/git.rs",
        old: r#"let no_git = |words: String| Refusal(format!("no_git: {words}"));"#,
        new: r#"let no_git = |words: String| Refusal(format!("cannot_read: git: {words}"));"# },
    Plant { name: "git_is_looked_for_where_a_place_can_be_asked", covers: "words 4.6 no_git", file: "words/src/main.rs",
        old: r#"let mut git = match wanted.iter().any(|w| matches!(w.found, want::Found::Ask { .. })) {"#,
        new: r#"let mut git = match wanted.iter().any(|w| {
        matches!(&w.found, want::Found::Ask { places, .. } if places.iter().any(|p| p.commit.len() == 40))
    }) {"# },
    Plant { name: "git_is_looked_for_where_anything_is_wanted", covers: "words 4.6 git is not looked for where nothing is asked", file: "words/src/main.rs",
        old: r#"let mut git = match wanted.iter().any(|w| matches!(w.found, want::Found::Ask { .. })) {"#,
        new: r#"let mut git = match wanted.iter().any(|w| !matches!(w.found, want::Found::Already)) {"# },
    Plant { name: "a_bad_store_before_a_bad_source", covers: "words 4.6 a bad source before a bad store", file: "words/src/main.rs",
        old: r#"    let mut sources: Vec<want::Source> = Vec::with_capacity(asked.sources.len());"#,
        new: r#"    if let Some(given) = asked.stores.iter().find(|given| !Path::new(given).is_dir()) {
        return Err(Refusal(format!("not_a_store: {given}")).into());
    }
    let mut sources: Vec<want::Source> = Vec::with_capacity(asked.sources.len());"# },
    Plant { name: "not_a_folder_before_a_bad_source", covers: "words 4.6 the order of the refusals", file: "words/src/main.rs",
        old: r#"    let mut sources: Vec<want::Source> = Vec::with_capacity(asked.sources.len());"#,
        new: r#"    blobs::is_no_folder(asked.to)?;
    let mut sources: Vec<want::Source> = Vec::with_capacity(asked.sources.len());"# },
    Plant { name: "blobs_is_looked_at_after_the_stores", covers: "words 4.6 the order of the refusals", file: "words/src/main.rs",
        old: r#"    blobs::is_no_folder(asked.to)?;
"#,
        new: r#""# },
    Plant { name: "not_utf8_after_what_is_not_taken", covers: "words 4.6 the order of the refusals", file: "words/src/main.rs",
        old: r#"    let mut texts: Vec<&str> = Vec::with_capacity(args.len());
    for arg in args {
        match arg.to_str() {
            Some(text) => texts.push(text),
            None => return Err(Refusal(format!("name_not_utf8: {}", arg.to_string_lossy())).into()),
        }
    }
    let asked = Asked::read(&texts).ok_or(Stop::UsedWrongly)?;"#,
        new: r#"    let lossy: Vec<String> = args.iter().map(|arg| arg.to_string_lossy().into_owned()).collect();
    let texts: Vec<&str> = lossy.iter().map(String::as_str).collect();
    let asked = Asked::read(&texts).ok_or(Stop::UsedWrongly)?;
    if let Some(arg) = args.iter().find(|arg| arg.to_str().is_none()) {
        return Err(Refusal(format!("name_not_utf8: {}", arg.to_string_lossy())).into());
    }"# },
    Plant { name: "the_folder_is_made_before_git_is_looked_for", covers: "words 4.6 nothing written before a refusal", file: "words/src/main.rs",
        old: r#"    let mut wanted = want::wanted(&stores, Path::new(asked.to), sources);"#,
        new: r#"    blobs::make(asked.to)?;
    let mut wanted = want::wanted(&stores, Path::new(asked.to), sources);"# },
    Plant { name: "the_folder_is_made_before_the_stores_are_read", covers: "words 4.6 nothing written before a refusal", file: "words/src/main.rs",
        old: r#"    let schema = Schema::format().map_err(Stop::Fault)?;
    match asked.command {"#,
        new: r#"    let schema = Schema::format().map_err(Stop::Fault)?;
    blobs::make(asked.to)?;
    match asked.command {"# },
    Plant { name: "the_folder_is_made_before_the_one_git_works_in", covers: "words 4.6 nothing written before a refusal", file: "words/src/main.rs",
        old: r#"    if let Some(git) = git.as_mut() {
        git.folder()?;
    }
    blobs::make(asked.to)?;"#,
        new: r#"    blobs::make(asked.to)?;
    if let Some(git) = git.as_mut() {
        git.folder()?;
    }"# },
    Plant { name: "a_file_is_left_under_another_name", covers: "words 4.6 a file that cannot be written", file: "words/src/blobs.rs",
        old: r#"            let _ = std::fs::remove_file(&other);"#,
        new: r#"            let _ = &other;"# },
    Plant { name: "the_files_after_one_that_cannot_be_written", covers: "words 4.6 a file that cannot be written", file: "words/src/main.rs",
        old: r#"            folder.put(&one.hex, bytes)?;"#,
        new: r#"            let _ = folder.put(&one.hex, bytes);"# },

    // ---- 4.7, the node's own check ----
    Plant { name: "a_records_own_file_is_not_asked", covers: "words 4.7 the record's own file", file: "words.rs",
        old: r#"if let Some(record) = record.filter(|record| self.schema.is_some_and(|schema| allowed(schema, record))) {"#,
        new: r#"if let Some(record) = record.filter(|record| record.is_empty() && self.schema.is_some_and(|schema| allowed(schema, record))) {"# },
    Plant { name: "a_records_own_file_in_the_first_store_alone", covers: "words 4.7 every store and every folder", file: "words.rs",
        old: r#"if config.stores.iter().any(|store| self.has(store.folder.join("records").join(&name), d)) {"#,
        new: r#"if config.stores.iter().take(1).any(|store| self.has(store.folder.join("records").join(&name), d)) {"# },
    Plant { name: "a_listed_file_is_not_asked", covers: "words 4.7 the listed file", file: "words.rs",
        old: r#"for store in 0..config.stores.len() {"#,
        new: r#"for store in 0..config.stores.len().min(0) {"# },
    Plant { name: "a_listed_file_of_the_first_store_alone", covers: "words 4.7 every store and every folder", file: "words.rs",
        old: r#"for store in 0..config.stores.len() {"#,
        new: r#"for store in 0..config.stores.len().min(1) {"# },
    Plant { name: "a_blob_folder_is_not_asked", covers: "words 4.7 a blob folder", file: "words.rs",
        old: r#"config.blobs.iter().any(|folder| self.has(folder.join(&name), d))"#,
        new: r#"config.blobs.iter().any(|folder| name.is_empty() && self.has(folder.join(&name), d))"# },
    Plant { name: "the_first_blob_folder_alone", covers: "words 4.7 every store and every folder", file: "words.rs",
        old: r#"config.blobs.iter().any(|folder| self.has(folder.join(&name), d))"#,
        new: r#"config.blobs.iter().take(1).any(|folder| self.has(folder.join(&name), d))"# },
    Plant { name: "a_file_is_held_whatever_its_bytes", covers: "words 4.7 a file's bytes hash to the digest", file: "words.rs",
        old: r#"        self.hashed.insert(file, hash);
        hash.as_ref() == Some(d)"#,
        new: r#"        self.hashed.insert(file, hash);
        hash.is_some() && d.len() == 32"# },
    Plant { name: "a_records_file_for_every_entry", covers: "words 4.7 the first entry alone", file: "words.rs",
        old: r#"if writing.holds(d, (n == 0).then_some(record.as_str())) {"#,
        new: r#"if writing.holds(d, Some(record.as_str())) {"# },
    Plant { name: "a_records_file_under_any_name", covers: "words 4.7 the name the id allows", file: "words.rs",
        old: r#"record.filter(|record| self.schema.is_some_and(|schema| allowed(schema, record)))"#,
        new: r#"record.filter(|record| self.schema.is_some_and(|schema| allowed(schema, record) || !record.is_empty()))"# },
    Plant { name: "a_listed_path_from_the_root_taken_from_the_store", covers: "words 4.7 a path from /", file: "words.rs",
        old: r#"list.get(&digest_text(d)).map(|path| folder.join(path))"#,
        new: r#"list.get(&digest_text(d)).map(|path| folder.join(path.trim_start_matches('/')))"# },
    // The module's own reader before this brief: a line that cannot be read is passed over.
    Plant { name: "a_list_read_line_by_line", covers: "words 4.7 a files.jsonl that cannot be read", file: "words.rs",
        old: r#"let entries = listed(folder).unwrap_or_default();"#,
        new: r#"let entries = listed(folder).unwrap_or_else(|_| {
                let text = std::fs::read(folder.join("files.jsonl")).unwrap_or_default();
                text.split(|b| *b == b'\n')
                    .filter_map(|raw| {
                        let value = files::read(raw)?;
                        let digest = value.str_of("digest")?.to_owned();
                        let path = value.str_of("path").map(str::to_owned);
                        Some(ciris_study::store::Listed { digest, path, value })
                    })
                    .collect()
            });"# },
    Plant { name: "a_record_checked_whatever_its_spec", covers: "words 4.7 spec", file: "words.rs",
        old: r#"text_of(entry.payload.as_ref(), "spec").as_deref() == Some(FORMAT)"#,
        new: r#"text_of(entry.payload.as_ref(), "spec").is_some_and(|spec| !spec.is_empty() || spec == FORMAT)"# },
    Plant { name: "not_json_is_called_schema", covers: "words 4.7 study_record_not_json", file: "words.rs",
        old: r#"Record::NotJson => findings.push(Finding::RecordNotJson),"#,
        new: r#"Record::NotJson => findings.push(Finding::RecordSchema),"# },
    Plant { name: "a_value_that_is_no_object_is_read_on", covers: "words 4.7 study_record_not_json", file: "words.rs",
        old: r#"let Some(value) = files::read(bytes).filter(files::Value::is_obj) else {"#,
        new: r#"let Some(value) = files::read(bytes) else {"# },
    Plant { name: "no_fit_is_called_not_json", covers: "words 4.7 study_record_schema", file: "words.rs",
        old: r#"Record::NoFit => findings.push(Finding::RecordSchema),"#,
        new: r#"Record::NoFit => findings.push(Finding::RecordNotJson),"# },
    Plant { name: "fails_is_no_finding", covers: "words 4.7 study_record_fails", file: "words.rs",
        old: r#"                findings.push(Finding::RecordFails);
                names.extend(fails);"#,
        new: r#"                names.extend(fails);"# },
    Plant { name: "pending_is_a_finding", covers: "words 4.7 study_record_fails", file: "words.rs",
        old: r#"find(|answer| answer.word == Word::Fails)"#,
        new: r#"find(|answer| answer.word != Word::Holds)"# },
    Plant { name: "another_type_is_no_finding", covers: "words 4.7 study_blob_not_the_rows", file: "words.rs",
        old: r#"if named != Some(kind.as_str()) || id != record {"#,
        new: r#"if named.is_none() || id != record {"# },
    Plant { name: "another_id_is_no_finding", covers: "words 4.7 study_blob_not_the_rows", file: "words.rs",
        old: r#"if named != Some(kind.as_str()) || id != record {"#,
        new: r#"if named != Some(kind.as_str()) || id.is_empty() {"# },
    Plant { name: "more_is_asked_after_not_json", covers: "words 4.7 nothing more after not_json", file: "words.rs",
        old: r#"Record::NotJson => findings.push(Finding::RecordNotJson),"#,
        new: r#"Record::NotJson => findings.extend([Finding::RecordNotJson, Finding::RecordSchema]),"# },
    Plant { name: "more_is_asked_after_schema", covers: "words 4.7 nothing more after schema", file: "words.rs",
        old: r#"Record::NoFit => findings.push(Finding::RecordSchema),"#,
        new: r#"Record::NoFit => findings.extend([Finding::RecordSchema, Finding::BlobNotTheRows]),"# },
    Plant { name: "a_record_that_does_not_fit_is_checked_on", covers: "words 4.7 nothing more after schema", file: "words.rs",
        old: r#"    if !schema.fits(&value) {
        return Record::NoFit;
    }"#,
        new: r#"    if !schema.fits(&value) && value.str_of("id").is_none() {
        return Record::NoFit;
    }"# },
    Plant { name: "a_record_checked_with_its_folder", covers: "words 4.7 alone, with no other record", file: "words.rs",
        old: r#"self.records.entry(hash).or_insert_with(|| record_of(&bytes, schema));"#,
        new: r#"self.records.entry(hash).or_insert_with(|| {
                    let mut said = record_of(&bytes, schema);
                    if let Record::Fits { id, fails, .. } = &mut said {
                        let beside = file.parent().and_then(|folder| std::fs::read_dir(folder).ok());
                        let mut beside: Vec<FileIn> = beside
                            .into_iter()
                            .flatten()
                            .filter_map(|entry| {
                                let entry = entry.ok()?;
                                let name = entry.file_name().into_string().ok()?;
                                Some(FileIn { path: name.clone(), name, bytes: std::fs::read(entry.path()).ok()? })
                            })
                            .collect();
                        beside.sort_by(|a, b| a.path.cmp(&b.path));
                        let answers = check(&Folder::from_files(beside, schema), &[]);
                        let failed = answers.get(id.as_str()).filter(|answer| answer.word == Word::Fails);
                        *fails = failed.map(|answer| answer.why.clone());
                    }
                    said
                });"# },

    // ---- 4.8, `words.jsonl` ----
    Plant { name: "words_signer_is_the_record", covers: "words 4.8 signer", file: "words.rs",
        old: r#"("signer", Json::text(signer.as_str())),"#,
        new: r#"("signer", Json::text(record.as_str())),"# },
    Plant { name: "words_dimension_without_v1", covers: "words 4.8 dimension", file: "words.rs",
        old: r#"("dimension", Json::text(dimension.as_str())),"#,
        new: r#"("dimension", Json::text(dimension.trim_end_matches(":v1"))),"# },
    Plant { name: "words_record_is_the_signer", covers: "words 4.8 record", file: "words.rs",
        old: r#"("record", Json::text(record.as_str())),"#,
        new: r#"("record", Json::text(signer.as_str())),"# },
    Plant { name: "words_row_is_half_its_id", covers: "words 4.8 row", file: "words.rs",
        old: r#"("row", Json::text(json::hex(&entry.id.0))),"#,
        new: r#"("row", Json::text(json::hex(&entry.id.0[..16]))),"# },
    Plant { name: "words_score_without_its_sign", covers: "words 4.8 score", file: "words.rs",
        old: r#"("score", Json::Int(i128::from(entry.score.unwrap_or_default()))),"#,
        new: r#"("score", Json::Int(i128::from(entry.score.unwrap_or_default()).abs())),"# },
    Plant { name: "words_digests_counts_one_that_is_there_twice_once", covers: "words 4.8 digests", file: "words.rs",
        old: r#"("digests", Json::count(digests.len())),"#,
        new: r#"("digests", Json::count(digests.iter().collect::<HashSet<_>>().len())),"# },
    Plant { name: "words_held_counts_one_that_is_there_twice_once", covers: "words 4.8 held", file: "words.rs",
        old: r#"if writing.holds(d, (n == 0).then_some(record.as_str())) {"#,
        new: r#"if !digests[..n].contains(digest) && writing.holds(d, (n == 0).then_some(record.as_str())) {"# },
    Plant { name: "words_true_where_any_is_held", covers: "words 4.8 words", file: "words.rs",
        old: r#"words |= n == 0;"#,
        new: r#"words = true;"# },
    Plant { name: "words_findings_in_the_other_order", covers: "words 4.8 findings", file: "words.rs",
        old: r#"tokens.sort_unstable();"#,
        new: r#"tokens.sort_unstable_by(|a, b| b.cmp(a));"# },
    Plant { name: "words_findings_null_where_none_was_found", covers: "words 4.8 findings", file: "words.rs",
        old: r#"(Json::texts(&findings), Json::texts(&fails))"#,
        new: r#"(if findings.is_empty() { Json::Null } else { Json::texts(&findings) }, Json::texts(&fails))"# },
    Plant { name: "words_fails_in_the_other_order", covers: "words 4.8 fails", file: "words.rs",
        old: r#"names.sort_unstable();"#,
        new: r#"names.sort_unstable_by(|a, b| b.cmp(a));"# },
    Plant { name: "words_fails_null_where_nothing_fails", covers: "words 4.8 fails", file: "words.rs",
        old: r#"(Json::texts(&findings), Json::texts(&fails))"#,
        new: r#"(Json::texts(&findings), if fails.is_empty() { Json::Null } else { Json::texts(&fails) })"# },
    Plant { name: "words_lines_in_the_other_order", covers: "words 4.8 the order", file: "words.rs",
        old: r#"    for (key, answer) in answers {
        for row in read::answer_of(answer).1 {"#,
        new: r#"    for (key, answer) in answers.iter().rev() {
        for row in read::answer_of(answer).1 {"# },
    Plant { name: "words_rows_of_a_line_in_the_other_order", covers: "words 4.8 the order", file: "words.rs",
        old: r#"for row in read::answer_of(answer).1 {"#,
        new: r#"for row in read::answer_of(answer).1.into_iter().rev() {"# },
    Plant { name: "words_a_line_for_every_row_of_an_answer", covers: "words 4.8 no line for an end", file: "words.rs",
        old: r#"let Some(entry) = seen.entries.get(&row).filter(|entry| matches!(entry.act, Act::Plain | Act::Supersedes))"#,
        new: r#"let Some(entry) = seen.entries.get(&row).filter(|entry| entry.id == row)"# },
    Plant { name: "words_a_line_for_a_head_that_ends_a_record", covers: "words 4.8 no line for a head that ends a record", file: "words.rs",
        old: r#"let Some(entry) = seen.entries.get(&row).filter(|entry| matches!(entry.act, Act::Plain | Act::Supersedes))"#,
        new: r#"let Some(entry) = seen.entries.get(&row).filter(|entry| {
                matches!(entry.act, Act::Plain | Act::Supersedes)
                    || matches!(answer, crate::persist::present::k5::study::Answer::NoAnswer(_))
            })"# },
    Plant { name: "words_no_line_for_a_supersedes", covers: "words 4.8 a line for a supersedes", file: "words.rs",
        old: r#"let Some(entry) = seen.entries.get(&row).filter(|entry| matches!(entry.act, Act::Plain | Act::Supersedes))"#,
        new: r#"let Some(entry) = seen.entries.get(&row).filter(|entry| matches!(entry.act, Act::Plain))"# },
    Plant { name: "words_empty_lists_where_not_checked", covers: "words 4.8 null where not checked", file: "words.rs",
        old: r#"None => (Json::Null, Json::Null),"#,
        new: r#"None => (Json::List(vec![]), Json::List(vec![])),"# },
    Plant { name: "words_not_written_at_a_rounds_end", covers: "words 4.8 written at a round's end", file: "pass.rs",
        old: r#"        write_file(&folder, "words.jsonl", &words::written(config, &seen, &answers), outside_a_round);"#,
        new: r#"        if outside_a_round {
            write_file(&folder, "words.jsonl", &words::written(config, &seen, &answers), outside_a_round);
        }"# },
    Plant { name: "words_not_written_outside_a_round", covers: "words 4.8 written outside a round", file: "pass.rs",
        old: r#"        write_file(&folder, "words.jsonl", &words::written(config, &seen, &answers), outside_a_round);"#,
        new: r#"        if !outside_a_round {
            write_file(&folder, "words.jsonl", &words::written(config, &seen, &answers), outside_a_round);
        }"# },
    Plant { name: "an_entry_under_another_number_is_a_digest", covers: "words 4.8 an entry of another form", file: "words.rs",
        old: r#"[Value::Nint(15), Value::Bytes(digest)] => <[u8; 32]>::try_from(digest.as_slice()).ok(),"#,
        new: r#"[Value::Nint(_), Value::Bytes(digest)] => <[u8; 32]>::try_from(digest.as_slice()).ok(),"# },
    Plant { name: "an_entry_of_three_is_a_digest", covers: "words 4.8 an entry of another form", file: "words.rs",
        old: r#"[Value::Nint(15), Value::Bytes(digest)] => <[u8; 32]>::try_from(digest.as_slice()).ok(),"#,
        new: r#"[Value::Nint(15), Value::Bytes(digest), ..] => <[u8; 32]>::try_from(digest.as_slice()).ok(),"# },
    Plant { name: "an_entry_of_another_form_is_not_counted", covers: "words 4.8 an entry of another form", file: "words.rs",
        old: r#"        .map(|entry| match entry.as_array()? {
            [Value::Nint(15), Value::Bytes(digest)] => <[u8; 32]>::try_from(digest.as_slice()).ok(),
            _ => None,
        })
        .collect()"#,
        new: r#"        .filter_map(|entry| match entry.as_array()? {
            [Value::Nint(15), Value::Bytes(digest)] => <[u8; 32]>::try_from(digest.as_slice()).ok(),
            _ => None,
        })
        .map(Some)
        .collect()"# },
    Plant { name: "bare_bytes_are_a_digest", covers: "words 4.8 an entry of another form", file: "words.rs",
        old: r#"        .map(|entry| match entry.as_array()? {"#,
        new: r#"        .map(|entry| match entry.as_array().unwrap_or(std::slice::from_ref(entry)) {
            [Value::Bytes(digest)] => <[u8; 32]>::try_from(digest.as_slice()).ok(),"# },
    // What a writing found is kept for the next: a file read once is not read again.
    Plant { name: "a_file_read_once_for_every_writing", covers: "words 4.8 nothing kept for the next writing", file: "words.rs",
        old: r#"        let hash = std::fs::read(&file).ok().map(|bytes| {"#,
        new: r#"        static KEPT: std::sync::Mutex<Vec<(PathBuf, Vec<u8>)>> = std::sync::Mutex::new(Vec::new());
        let read = |file: &PathBuf| {
            let mut kept = KEPT.lock().ok()?;
            if let Some((_, bytes)) = kept.iter().find(|(at, _)| at == file) {
                return Some(bytes.clone());
            }
            let bytes = std::fs::read(file).ok()?;
            kept.push((file.clone(), bytes.clone()));
            Some(bytes)
        };
        let hash = read(&file).map(|bytes| {"# },

    // ---- what two builders could read in two ways, each the other way round (`PINS_SHAPE.md`) ----
    // A digest met at its first reference of all, by a record of a store that holds it too.
    Plant { name: "wanted_where_it_is_first_referenced", covers: "words 4.3 wanted once", file: "words/src/want.rs",
        old: r#"if store.holds(hex) || !met.insert(hex.as_str()) {"#,
        new: r#"if stores.iter().all(|other| other.holds(hex) || !other.references.iter().flatten().any(|h| h == hex))
                || !met.insert(hex.as_str())
            {"# },
    Plant { name: "pack_counts_a_store_given_twice_once", covers: "words 4.2 pack: the line and the counts", file: "words/src/main.rs",
        old: r#"{written} written, {already} already there\n",
        stores.len()"#,
        new: r#"{written} written, {already} already there\n",
        asked.stores.iter().collect::<std::collections::BTreeSet<_>>().len()"# },
    // The folder asked once, before anything is written: a digest taken twice is written twice.
    Plant { name: "pack_asks_the_folder_before_it_writes", covers: "words 4.2 pack: the line and the counts", file: "words/src/main.rs",
        old: r#"    let mut take = |bytes: &[u8]| -> Result<(), Refusal> {
        let hex = sha256_hex(bytes);
        if blobs::has(Path::new(asked.to), &hex) {"#,
        new: r#"    let before: Vec<String> = std::fs::read_dir(asked.to)
        .map(|all| all.filter_map(Result::ok).filter_map(|entry| entry.file_name().into_string().ok()).collect())
        .unwrap_or_default();
    let before: Vec<String> = before.into_iter().filter(|name| blobs::has(Path::new(asked.to), name)).collect();
    let mut take = |bytes: &[u8]| -> Result<(), Refusal> {
        let hex = sha256_hex(bytes);
        if before.contains(&hex) {"# },
    Plant { name: "not_a_folder_where_the_system_will_not_say", covers: "words 4.6 not_a_folder", file: "words/src/blobs.rs",
        old: r#"        Ok(found) if !found.is_dir() => Err(Refusal(format!("not_a_folder: {given}"))),
        _ => Ok(()),"#,
        new: r#"        Ok(found) if !found.is_dir() => Err(Refusal(format!("not_a_folder: {given}"))),
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Refusal(format!("not_a_folder: {given}"))),
        _ => Ok(()),"# },
    Plant { name: "the_folder_git_works_in_where_git_is_asked", covers: "words 4.4 the folder git works in", file: "words/src/main.rs",
        old: r#"    if let Some(git) = git.as_mut() {
        git.folder()?;
    }
    blobs::make(asked.to)?;"#,
        new: r#"    let hex = |commit: &str| commit.len() == 40 && commit.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    let asks = wanted
        .iter()
        .any(|w| matches!(&w.found, want::Found::Ask { places, .. } if places.iter().any(|p| hex(&p.commit))));
    if let Some(git) = git.as_mut().filter(|_| asks) {
        git.folder()?;
    }
    blobs::make(asked.to)?;"# },
    Plant { name: "a_remotes_name_is_looked_up", covers: "words 4.2 a source is an address or a path", file: "words/src/git.rs",
        old: r#"            && set("remote.origin.url", at)"#,
        new: r#"            && set(
                "remote.origin.url",
                String::from_utf8_lossy(&self.gives(&dir, ["ls-remote", "--get-url", at]).unwrap_or_default()).trim(),
            )"# },
    Plant { name: "no_repository_to_fetch_into_is_a_refusal", covers: "words 4.4 a repository git does not make", file: "words/src/git.rs",
        old: r#"            None => places.iter().map(|_| Err("commit")).collect(),"#,
        new: r#"            None => return Err(Refusal("no_git: no repository to fetch into".to_owned())),"# },
    // Found by the gate on 2026-12-24: after a fetch git starts its own upkeep, which can outlive the command.
    Plant { name: "gits_own_upkeep_is_left_on", covers: "words 4.4 git's own upkeep is not started", file: "words/src/git.rs",
        old: r#"        git.args(UPKEEP_OFF);"#,
        new: r#"        let _ = UPKEEP_OFF;"# },
];
