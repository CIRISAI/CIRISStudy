//! The tests brief 3 adds to the gate (`design/briefs/WORDS.md`, part 5): W1 to W7.
//!
//! W2 makes the sources of `rust/node/pins-words/sources.json` with git. W3 runs `study-words` once for each case,
//! and W6 and W7 run it once more each. Git and the program are run in the environment of the brief's 4.9, which
//! the gate makes, so that no configuration of the machine reaches them.
//!
//! W5 is the gate's own count. What a node holds is counted from the gate's own reading of its stores and its blob
//! folders, with `serde_json`, the gate's CBOR reader and its own SHA-256. What `gather` gets is counted from the
//! stores and from `sources.json`, and git is asked nothing. The files a record references are asked of brief 1's
//! crate, which the module, the program and the referee ask too: its second reading is brief 1's own gate.

use super::*;
use ciris_study::check::{check, FileIn, Folder, Record, Word};
use ciris_study::schema::Schema;
use ciris_verify_core::cde;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::process::{Output, Stdio};

/// The author and the committer of every commit of a source (4.9).
const WHO: (&str, &str) = ("Study pins", "pins@example.invalid");
/// The SHA-256 of `rust/node/pins/pins.sha256` as brief 2 left it. That file names every other file of its folder
/// with its SHA-256, so this one text holds the pins of brief 2 byte for byte.
const PINS_OF_BRIEF_2: &str = "ab0cd4f78a1f4f7d901d468f04d6af55d7c699f439e0b337a28a0bbae590558a";
/// The four tokens of the brief's 4.7, as CIRISKernel's `Finding::as_str` writes them.
const NOT_JSON: &str = "study_record_not_json";
const NO_FIT: &str = "study_record_schema";
const FAILS: &str = "study_record_fails";
const NOT_THE_ROWS: &str = "study_blob_not_the_rows";

/// The plain files of one commit, by their paths.
type Tree = HashMap<String, Vec<u8>>;
/// The variables of an environment.
type Env = Vec<(OsString, OsString)>;

/// The sources of `sources.json`, once made.
pub struct Sources {
    /// The folder of each, by its name.
    folders: BTreeMap<String, PathBuf>,
    /// What each gives, by the gate's reading of `sources.json`: for a commit's id, its plain files.
    gives: BTreeMap<String, HashMap<String, Tree>>,
    commits: usize,
}

/// The mark the gate's hook leaves in `base` where git starts its own upkeep of a repository.
const UPKEEP: &str = "upkeep-started";

/// The environment of the brief's 4.9: these and nothing else. `base` is a folder outside any case's folder. The
/// home, the temporary folder and git's file of settings are made in it, and the temporary folder is given back.
///
/// With `trap`, that file is not empty. It names a folder of hooks of the gate's, which has the one hook git runs
/// before its own upkeep of a repository, and it has that upkeep start as soon as a repository has two packs. The
/// hook leaves a mark in `base`, and `upkeep_started` says whether it is there. The program is to start no upkeep
/// (4.4): it would go on after the command has ended, in a folder that is removed.
fn environment(base: &Path, git: bool, trap: bool) -> Result<(Env, PathBuf), String> {
    use std::os::unix::fs::PermissionsExt;
    let io = |e: std::io::Error| format!("{}: {e}", base.display());
    let (home, tmp, nothing) = (base.join("home"), base.join("tmp"), base.join("no-git"));
    for folder in [&home, &tmp, &nothing] {
        std::fs::create_dir_all(folder).map_err(io)?;
    }
    let empty = base.join("gitconfig");
    let mut settings = String::new();
    if trap {
        let hooks = base.join("hooks");
        if !is_plain(&hooks) {
            return Err(format!("{}: a setting cannot hold this path. Give the gate another TMPDIR", hooks.display()));
        }
        std::fs::create_dir_all(&hooks).map_err(io)?;
        let hook = hooks.join("pre-auto-gc");
        std::fs::write(&hook, format!("#!/bin/sh\n: > \"$(dirname \"$0\")/../{UPKEEP}\"\n")).map_err(io)?;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).map_err(io)?;
        match std::fs::remove_file(base.join(UPKEEP)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(io(e)),
            _ => {}
        }
        settings = format!("[core]\n\thooksPath = {}\n[gc]\n\tauto = 1\n\tautoPackLimit = 1\n", hooks.display());
    }
    std::fs::write(&empty, settings).map_err(io)?;
    // With git, the path of the gate itself. Without, a new and empty folder.
    let path = if git { std::env::var_os("PATH").unwrap_or_default() } else { nothing.into_os_string() };
    let env = vec![
        ("PATH".into(), path),
        ("HOME".into(), home.into_os_string()),
        ("TMPDIR".into(), tmp.clone().into_os_string()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        ("GIT_CONFIG_GLOBAL".into(), empty.into_os_string()),
    ];
    Ok((env, tmp))
}

/// Whether git started its own upkeep of a repository since the environment of `base` was made with its trap.
fn upkeep_started(base: &Path) -> bool {
    std::fs::symlink_metadata(base.join(UPKEEP)).is_ok()
}

/// Git run on one repository, given `input` on standard input. What it printed, without the space round it.
fn git(repo: &Path, env: &Env, more: &[(&str, String)], args: &[&str], input: &[u8]) -> Result<String, String> {
    use std::io::Write;
    let mut child = Command::new("git")
        .arg("--git-dir")
        .arg(repo)
        .args(args)
        .env_clear()
        .envs(env.iter().map(|(name, value)| (name, value)))
        .envs(more.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git: {e}"))?;
    child.stdin.take().ok_or("git has no standard input")?.write_all(input).map_err(|e| format!("git: {e}"))?;
    let ran = child.wait_with_output().map_err(|e| format!("git: {e}"))?;
    if !ran.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&ran.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&ran.stdout).trim().to_owned())
}

/// The bytes of a plain file or of a link of `sources.json`, and its mode. None for a commit of another repository.
fn entry_bytes(entry: &Json) -> Result<Option<(&'static str, Vec<u8>)>, String> {
    let mode = if entry["runs"].as_bool() == Some(true) { "100755" } else { "100644" };
    match (entry["commit"].as_str(), entry["link"].as_str(), entry["text"].as_str(), entry["hex"].as_str()) {
        (Some(_), _, _, _) => Ok(None),
        (None, Some(link), _, _) => Ok(Some(("120000", link.as_bytes().to_vec()))),
        (None, None, Some(text), _) => Ok(Some((mode, text.as_bytes().to_vec()))),
        (None, None, None, Some(hex)) => Ok(Some((mode, world::unhex(hex).ok_or(format!("no hex: {hex}"))?))),
        _ => Err(format!("an entry of a tree has nothing: {entry}")),
    }
}

/// A tree made in a repository from its entries, each a path from this tree and what is there. The tree's id.
fn tree(
    repo: &Path,
    env: &Env,
    entries: &[(&str, &Json)],
    blobs: &mut HashMap<Vec<u8>, String>,
) -> Result<String, String> {
    // What is directly in this folder, in the order first met: a folder with what is under it, or one entry.
    let mut names: Vec<&str> = vec![];
    let mut under: HashMap<&str, Vec<(&str, &Json)>> = HashMap::new();
    let mut own: HashMap<&str, &Json> = HashMap::new();
    for (path, entry) in entries {
        let (name, rest) = match path.split_once('/') {
            Some((name, rest)) => (name, Some(rest)),
            None => (*path, None),
        };
        if !names.contains(&name) {
            names.push(name);
        }
        match rest {
            Some(rest) => under.entry(name).or_default().push((rest, entry)),
            None => {
                own.insert(name, entry);
            }
        }
    }
    let mut rows: Vec<u8> = vec![];
    for name in names {
        let row = match (under.get(name), own.get(name)) {
            (Some(inside), _) => format!("040000 tree {}\t{name}", tree(repo, env, inside, blobs)?),
            (None, Some(entry)) => match entry_bytes(entry)? {
                None => format!("160000 commit {}\t{name}", entry["commit"].as_str().unwrap_or_default()),
                Some((mode, bytes)) => {
                    let id = match blobs.get(&bytes) {
                        Some(id) => id.clone(),
                        None => {
                            let id = git(repo, env, &[], &["hash-object", "-w", "--stdin"], &bytes)?;
                            blobs.insert(bytes, id.clone());
                            id
                        }
                    };
                    format!("{mode} blob {id}\t{name}")
                }
            },
            (None, None) => return Err(format!("nothing is at {name}")),
        };
        rows.extend_from_slice(row.as_bytes());
        rows.push(0);
    }
    git(repo, env, &[], &["mktree", "-z"], &rows)
}

/// A text of the pins with `{here}` and each `{source:NAME}` written out.
fn written(text: &str, here: &Path, sources: &BTreeMap<String, PathBuf>) -> String {
    let mut text = text.replace("{here}", &here.to_string_lossy());
    for (name, folder) in sources {
        text = text.replace(&format!("{{source:{name}}}"), &folder.to_string_lossy());
    }
    text
}

/// Whether a path can stand inside the text of a setting: ASCII letters, digits, `/`, `.`, `-` and `_` alone.
fn is_plain(path: &Path) -> bool {
    path.as_os_str().as_bytes().iter().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'-' | b'_'))
}

/// A case's folder made by its steps, in a folder that is new and empty. The arguments of its last step.
fn make_case(
    pins: &Path,
    case: &Json,
    here: &Path,
    sources: &BTreeMap<String, PathBuf>,
) -> Result<Vec<OsString>, String> {
    let io = |e: std::io::Error| e.to_string();
    let above = |file: &Path| match file.parent() {
        Some(folder) => std::fs::create_dir_all(folder).map_err(io),
        None => Ok(()),
    };
    let mut args = None;
    for step in case["steps"].as_array().ok_or("a case has no steps")? {
        if let Some(name) = step["tree"].as_str() {
            let to = step["to"].as_str().ok_or("a tree is copied to no folder")?;
            world::copy_folder(&pins.join("stores").join(name), &here.join(to))?;
        } else if let Some(path) = step["put"].as_str() {
            let bytes = match (step["text"].as_str(), step["hex"].as_str()) {
                (Some(text), _) if step["here"].as_bool() == Some(true) => {
                    text.replace("{here}", &here.to_string_lossy()).into_bytes()
                }
                (Some(text), _) => text.as_bytes().to_vec(),
                (None, Some(hex)) => world::unhex(hex).ok_or(format!("no hex: {hex}"))?,
                (None, None) => return Err(format!("a put has no bytes: {step}")),
            };
            let file = here.join(path);
            above(&file)?;
            std::fs::write(&file, bytes).map_err(io)?;
        } else if let Some(name) = step["put_named"].as_str() {
            let name = world::unhex(name).ok_or(format!("no hex: {name}"))?;
            let bytes = step["hex"].as_str().and_then(world::unhex).ok_or("a put_named has no bytes")?;
            let file = here.join(OsString::from_vec(name));
            above(&file)?;
            std::fs::write(&file, bytes).map_err(io)?;
        } else if let Some(path) = step["link"].as_str() {
            let file = here.join(path);
            above(&file)?;
            std::os::unix::fs::symlink(step["to"].as_str().ok_or("a link points at nothing")?, &file).map_err(io)?;
        } else if let Some(path) = step["mkdir"].as_str() {
            std::fs::create_dir_all(here.join(path)).map_err(io)?;
        } else if let Some(path) = step["remove"].as_str() {
            std::fs::remove_file(here.join(path)).map_err(io)?;
        } else if let Some(run) = step["run"].as_array() {
            let arg = |arg: &Json| match arg.as_str() {
                Some(text) => Some(OsString::from(written(text, here, sources))),
                None => arg["hex"].as_str().and_then(world::unhex).map(OsString::from_vec),
            };
            args = Some(run.iter().map(arg).collect::<Option<Vec<OsString>>>().ok_or("an argument has no bytes")?);
        } else {
            return Err(format!("no such step: {step}"));
        }
    }
    args.ok_or("a case runs nothing".to_owned())
}

/// What is at a path, a link not followed.
#[derive(Clone, Debug, PartialEq, Eq)]
enum What {
    Folder,
    Link(PathBuf),
    File([u8; 32]),
    Other,
}

/// Everything under a folder, at any depth, by its path's bytes.
fn snapshot(folder: &Path, into: &mut BTreeMap<Vec<u8>, What>) -> Result<(), String> {
    let io = |e: std::io::Error| format!("{}: {e}", folder.display());
    for entry in std::fs::read_dir(folder).map_err(io)? {
        let path = entry.map_err(io)?.path();
        let kind = std::fs::symlink_metadata(&path).map_err(io)?.file_type();
        let what = if kind.is_symlink() {
            What::Link(std::fs::read_link(&path).map_err(io)?)
        } else if kind.is_dir() {
            What::Folder
        } else if kind.is_file() {
            What::File(sha(&std::fs::read(&path).map_err(io)?))
        } else {
            What::Other
        };
        let entered = what == What::Folder;
        into.insert(path.as_os_str().as_bytes().to_vec(), what);
        if entered {
            snapshot(&path, into)?;
        }
    }
    Ok(())
}

/// W3: what one case's command did, held to its pin.
fn hold_case(name: &str, here: &Path, base: &Path, ran: &Output, pin: &Json, changed: &[String], found: &mut Found) {
    let tmp = base.join("tmp");
    let at = here.to_string_lossy();
    let said = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).ok().map(|text| text.replace(&*at, "{here}"));
    let (out, err) = (said(&ran.stdout), said(&ran.stderr));
    found.hold(out.is_some() && out.as_deref() == pin["out"].as_str(), || {
        format!("{name}: it prints {:?}", String::from_utf8_lossy(&ran.stdout))
    });
    let ends = ran.status.code();
    found.hold(ends.is_some() && ends.map(i64::from) == pin["ends"].as_i64(), || {
        format!("{name}: it ends with {ends:?} where the pin has {}", pin["ends"])
    });
    found.hold(pin["usage"].as_bool() == Some(ends == Some(2)), || {
        format!("{name}: it ends with {ends:?} and the pin's `usage` is {}", pin["usage"])
    });
    // Standard error: one line for a refusal, how the program is used where it ends with 2, and else nothing.
    let one_line = |text: &str| text.strip_suffix('\n').filter(|line| !line.contains('\n')).map(str::to_owned);
    let refusal = (pin["refusal"].as_str(), pin["refusal_begins"].as_str(), pin["usage"].as_bool());
    let right = match (err.as_deref(), refusal) {
        (Some(err), (Some(line), None, Some(false))) => one_line(err).as_deref() == Some(line),
        (Some(err), (None, Some(begins), Some(false))) => {
            one_line(err).is_some_and(|line| line.len() > begins.len() && line.starts_with(begins))
        }
        (Some(err), (None, None, Some(true))) => !err.is_empty(),
        (Some(err), (None, None, Some(false))) => err.is_empty(),
        _ => false,
    };
    found.hold(right, || format!("{name}: on standard error: {:?}", String::from_utf8_lossy(&ran.stderr)));
    // The blob folder: each file directly in it, in the bytewise order of the names.
    let folder = here.join("blobs");
    let listed = std::fs::metadata(&folder).is_ok_and(|there| there.is_dir()).then(|| {
        let mut files: Vec<(Vec<u8>, String)> = std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|entry| std::fs::metadata(entry.path()).is_ok_and(|there| there.is_file()))
            .filter_map(|entry| {
                let bytes = std::fs::read(entry.path()).ok()?;
                Some((entry.file_name().as_bytes().to_vec(), hex(&sha(&bytes))))
            })
            .collect();
        files.sort();
        files.into_iter().map(|(name, sum)| (String::from_utf8_lossy(&name).into_owned(), sum)).collect::<Vec<_>>()
    });
    let text = |value: &Json| value.as_str().unwrap_or_default().to_owned();
    let pinned: Option<Vec<(String, String)>> =
        pin["blobs"].as_array().map(|list| list.iter().map(|b| (text(&b["name"]), text(&b["sha256"]))).collect());
    found.hold(listed == pinned && (pin["blobs"].is_array() || pin["blobs"].is_null()), || match &listed {
        Some(files) => format!("{name}: the blob folder has {} files, and not the pinned ones", files.len()),
        None => format!("{name}: there is no blob folder"),
    });
    found.hold(changed.is_empty(), || format!("{name}: changed outside the blob folder: {}", changed.join(", ")));
    let left = std::fs::read_dir(tmp).map_or(usize::MAX, Iterator::count);
    found.hold(left == 0, || format!("{name}: the temporary folder is not empty after the command"));
    found.hold(!upkeep_started(base), || format!("{name}: git's own upkeep of a repository was started"));
}

/// `files.jsonl` of a store by the gate's reading: by digest, in the order first seen, the last line of a digest
/// giving its value. None where the file is there and cannot be read as brief 1's 4.8 reads it: its bytes are no
/// UTF-8, a line is no JSON, a line has no `digest` that is a text, or it has a `path` that is no text.
fn files_by_gate(store: &Path) -> Option<Vec<(String, Json)>> {
    let file = store.join("files.jsonl");
    if std::fs::metadata(&file).is_err() {
        return Some(vec![]);
    }
    let text = String::from_utf8(std::fs::read(&file).ok()?).ok()?;
    let mut files: Vec<(String, Json)> = vec![];
    for line in text.lines().filter(|line| !line.is_empty()) {
        let value: Json = serde_json::from_str(line).ok()?;
        let digest = value.get("digest")?.as_str()?.to_owned();
        if value.get("path").is_some_and(|path| !path.is_string()) {
            return None;
        }
        match files.iter().position(|(held, _)| *held == digest) {
            Some(earlier) => files[earlier].1 = value,
            None => files.push((digest, value)),
        }
    }
    Some(files)
}

/// Whether a text is a name the format's id allows: `^[a-z0-9_]+(\.[a-z0-9_]+)*$`, of at most 128 characters.
fn is_id(text: &str) -> bool {
    let part = |part: &str| !part.is_empty() && part.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'));
    text.len() <= 128 && text.split('.').all(part)
}

/// W5: each line of a node's `words.jsonl`, held to the gate's own count of what the node holds (4.7). It is asked
/// where a call left the file written: `digests`, `held` and `words` of every line.
pub fn own_words(world: &World, n: usize, at: &str, found: &mut Found) {
    let node = &world.nodes[n];
    let Some(module) = node.module.as_ref() else {
        return;
    };
    // With no `stores.json` the file is not written.
    if matches!(module.configured, Configured::NoFile) {
        return;
    }
    let Ok(text) = std::fs::read_to_string(node.home.join("study/words.jsonl")) else {
        return found.wrong(format!("{at}: node {} has no words.jsonl", node.name));
    };
    // Where the configuration was refused, no store and no blob folder is known.
    let taken = matches!(module.configured, Configured::Is(_));
    let (stores, blobs) = if taken { configured(node) } else { (vec![], vec![]) };
    let lists: Vec<HashMap<String, Json>> =
        stores.iter().map(|store| files_by_gate(store).unwrap_or_default().into_iter().collect()).collect();
    let payloads: HashMap<String, &[u8]> =
        world.rows.iter().flatten().map(|row| (hex(&row.id.0), row.payload.as_slice())).collect();
    let mut hashes: HashMap<PathBuf, Option<[u8; 32]>> = HashMap::new();
    let mut hash = |file: PathBuf| {
        *hashes.entry(file.clone()).or_insert_with(|| std::fs::read(&file).ok().map(|bytes| sha(&bytes)))
    };
    for line in text.lines() {
        let line: Json = serde_json::from_str(line).unwrap_or(Json::Null);
        let row = line["row"].as_str().unwrap_or_default();
        let Some(payload) = payloads.get(row).and_then(|payload| cbor::read(payload)) else {
            found.wrong(format!("{at}: node {} has a line for a row the gate cannot read: {line}", node.name));
            continue;
        };
        let record = payload.get("record").and_then(Cbor::text).unwrap_or_default();
        let entries = payload.get("evidence_refs").and_then(Cbor::array).unwrap_or_default();
        let mut held: Vec<bool> = vec![];
        for (k, entry) in entries.iter().enumerate() {
            let digest: Option<[u8; 32]> = match entry.array() {
                Some([Cbor::Nint(15), Cbor::Bytes(bytes)]) => bytes.as_slice().try_into().ok(),
                _ => None,
            };
            // An entry of any other form is held by nothing.
            let Some(digest) = digest else {
                held.push(false);
                continue;
            };
            let named = format!("sha-256:{}", hex(&digest));
            let own = k == 0
                && is_id(record)
                && stores
                    .iter()
                    .any(|store| hash(store.join("records").join(format!("{record}.json"))) == Some(digest));
            let by_list = stores.iter().zip(&lists).any(|(store, list)| {
                let path = list.get(&named).and_then(|entry| entry["path"].as_str());
                path.is_some_and(|path| hash(store.join(path)) == Some(digest))
            });
            let in_blobs = blobs.iter().any(|folder| hash(folder.join(hex(&digest))) == Some(digest));
            held.push(own || by_list || in_blobs);
        }
        let count = held.iter().filter(|held| **held).count();
        let right = line["digests"].as_u64() == Some(entries.len() as u64)
            && line["held"].as_u64() == Some(count as u64)
            && line["words"].as_bool() == Some(held.first().copied().unwrap_or(false));
        found.hold(right, || {
            format!(
                "{at}: node {} has `digests` {}, `held` {} and `words` {} for {record}, where the gate counts {} and {count}",
                node.name,
                line["digests"],
                line["held"],
                line["words"],
                entries.len()
            )
        });
    }
}

/// W5: the module's reading of a payload's entries, handed payloads in which an entry has each other form the
/// node's door was tried with (`rust/node/pins-words/PINS_SHAPE.md`), and a few more. It counts every entry, and
/// gives a digest for none but those of the form `[-16, 32 bytes]`.
fn entries_by_gate(found: &mut Found) {
    use cde::Value;
    let bytes = |n: u8, len: usize| Value::Bytes(vec![n; len]);
    let good = |n: u8| Value::Array(vec![Value::Nint(15), bytes(n, 32)]);
    let others: Vec<(&str, Value)> = vec![
        ("a text", Value::Text(format!("sha-256:{}", "07".repeat(32)))),
        ("a digest of 31 bytes", Value::Array(vec![Value::Nint(15), bytes(7, 31)])),
        ("a digest of 33 bytes", Value::Array(vec![Value::Nint(15), bytes(7, 33)])),
        ("[-44, 64 bytes]", Value::Array(vec![Value::Nint(43), bytes(7, 64)])),
        ("[-17, 32 bytes]", Value::Array(vec![Value::Nint(16), bytes(7, 32)])),
        ("bare bytes", bytes(7, 32)),
        ("an integer", Value::Uint(7)),
        ("an empty map", Value::Map(vec![])),
        ("an empty list", Value::Array(vec![])),
        ("a list of three", Value::Array(vec![Value::Nint(15), bytes(7, 32), bytes(8, 32)])),
        ("null", Value::Null),
        // Not tried at the door: near forms that a reading could take for the one form.
        ("[-15, 32 bytes]", Value::Array(vec![Value::Nint(14), bytes(7, 32)])),
        ("[15, 32 bytes]", Value::Array(vec![Value::Uint(15), bytes(7, 32)])),
        ("[16, 32 bytes]", Value::Array(vec![Value::Uint(16), bytes(7, 32)])),
        ("[-16, a text]", Value::Array(vec![Value::Nint(15), Value::Text("07".repeat(16))])),
        ("[-16]", Value::Array(vec![Value::Nint(15)])),
        ("[32 bytes, -16]", Value::Array(vec![bytes(7, 32), Value::Nint(15)])),
    ];
    let payload =
        |entries: Vec<Value>| Value::Map(vec![(Value::Text("evidence_refs".to_owned()), Value::Array(entries))]);
    let read = |payload: &Value| ciris_study_node::words::entries(payload);
    // One of another form between two of the one form, then first, then alone.
    for (name, other) in &others {
        let between = payload(vec![good(1), other.clone(), good(2)]);
        found.hold(read(&between) == vec![Some([1; 32]), None, Some([2; 32])], || {
            format!("an entry that is {name}, between two digests: {:?}", read(&between))
        });
        let first = payload(vec![other.clone(), good(3)]);
        found.hold(read(&first) == vec![None, Some([3; 32])], || {
            format!("an entry that is {name}, before a digest: {:?}", read(&first))
        });
        let alone = payload(vec![other.clone()]);
        found.hold(read(&alone) == vec![None], || format!("an entry that is {name}, alone: {:?}", read(&alone)));
        // The same payload as it comes off the wire, where the encoding takes it.
        if let Ok(decoded) = cde::decode(&cde::encode(&between)) {
            found.hold(read(&decoded) == vec![Some([1; 32]), None, Some([2; 32])], || {
                format!("an entry that is {name}, in a payload that was encoded and read again")
            });
        }
    }
    let all = payload(others.iter().map(|(_, other)| other.clone()).collect());
    found.hold(read(&all) == vec![None; others.len()], || "every other form in one payload".to_owned());
    let twice = payload(vec![good(4), good(4)]);
    found.hold(read(&twice) == vec![Some([4; 32]); 2], || "one digest given twice is two entries".to_owned());
    let none = payload(vec![]);
    found.hold(read(&none).is_empty(), || "an empty list has no entry".to_owned());
    // A payload with no such list has no entry.
    let no_member = Value::Map(vec![(Value::Text("record".to_owned()), Value::Text("s.a".to_owned()))]);
    found.hold(read(&no_member).is_empty(), || "a payload with no `evidence_refs` has an entry".to_owned());
    let no_list = Value::Map(vec![(Value::Text("evidence_refs".to_owned()), good(5))]);
    found.hold(read(&no_list).len() == 2, || {
        // `[-16, 32 bytes]` given as the member itself is a list of two entries, an integer and bare bytes.
        "a member that is one digest is read as two entries of another form".to_owned()
    });
    found.hold(read(&no_list) == vec![None, None], || "a member that is one digest gives a digest".to_owned());
    let a_text = Value::Map(vec![(Value::Text("evidence_refs".to_owned()), Value::Text("none".to_owned()))]);
    found.hold(read(&a_text).is_empty(), || "a member that is a text has an entry".to_owned());
}

/// One store by the gate's reading.
struct StoreRead {
    folder: PathBuf,
    /// `files.jsonl`, by digest.
    files: Vec<(String, Json)>,
    /// Each record's id and the files it references, as hex, in the order of the ids by code point.
    records: Vec<(String, Vec<String>)>,
}

impl StoreRead {
    fn read(folder: PathBuf, schema: &Schema) -> Result<StoreRead, String> {
        let files = files_by_gate(&folder).ok_or(format!("{}: files.jsonl cannot be read", folder.display()))?;
        let mut ids: Vec<String> = std::fs::read_dir(folder.join("records"))
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter_map(|name| name.strip_suffix(".json").map(str::to_owned))
            .collect();
        ids.sort();
        let mut records = vec![];
        for id in ids {
            let file = folder.join("records").join(format!("{id}.json"));
            let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            let value = ciris_study::json::read(&bytes).ok_or(format!("{}: no JSON", file.display()))?;
            let record = Record::new(value, hex(&sha(&bytes)), schema);
            records.push((id, record.files().map(str::to_owned).collect()));
        }
        Ok(StoreRead { folder, files, records })
    }

    /// The entry of the store's list for a digest.
    fn entry(&self, digest: &str) -> Option<&Json> {
        let named = format!("sha-256:{digest}");
        self.files.iter().find(|(held, _)| *held == named).map(|(_, value)| value)
    }

    /// 4.3: the list has the digest with a path, and the file there has it as its SHA-256.
    fn holds(&self, digest: &str) -> bool {
        let path = self.entry(digest).and_then(|entry| entry["path"].as_str());
        let bytes = path.and_then(|path| std::fs::read(self.folder.join(path)).ok());
        bytes.is_some_and(|bytes| hex(&sha(&bytes)) == digest)
    }
}

/// `GIT_CONFIG_COUNT` as the cases give it: a number, or a text that is none. None where it is no number: git then
/// starts, and ends badly whenever it reads its settings. An empty text is no count at all.
fn count_of(text: &str) -> Option<usize> {
    if text.is_empty() {
        return Some(0);
    }
    text.parse().ok()
}

/// Whether a case's environment gives git a count of settings that git cannot read. It then makes no repository
/// to fetch into, and no source gives an object.
fn settings_cannot_be_read(env: &[(String, String)]) -> bool {
    env.iter().any(|(key, value)| key == "GIT_CONFIG_COUNT" && count_of(value).is_none())
}

/// The settings `url.BASE.insteadOf` that a case's environment gives git, each as BASE and the text that stands
/// for it: by `GIT_CONFIG_COUNT` with its keys and values, and by `GIT_CONFIG_PARAMETERS` written `'KEY'='VALUE'`.
/// Any other setting is passed over: a remote that a setting names is not looked up.
fn insteads(env: &[(String, String)]) -> Vec<(String, String)> {
    let get = |name: &str| env.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str());
    let mut settings: Vec<(String, String)> = vec![];
    let count = get("GIT_CONFIG_COUNT").and_then(count_of).unwrap_or(0);
    for i in 0..count {
        if let (Some(key), Some(value)) = (get(&format!("GIT_CONFIG_KEY_{i}")), get(&format!("GIT_CONFIG_VALUE_{i}"))) {
            settings.push((key.to_owned(), value.to_owned()));
        }
    }
    let mut rest = get("GIT_CONFIG_PARAMETERS").unwrap_or_default().trim_start();
    while let Some(after) = rest.strip_prefix('\'') {
        let Some((key, after)) = after.split_once("'='") else { break };
        let Some((value, after)) = after.split_once('\'') else { break };
        settings.push((key.to_owned(), value.to_owned()));
        rest = after.trim_start();
    }
    let base = |key: &str| {
        let lower = key.to_ascii_lowercase();
        (lower.starts_with("url.") && lower.ends_with(".insteadof") && key.len() > "url..insteadof".len())
            .then(|| key["url.".len()..key.len() - ".insteadof".len()].to_owned())
    };
    settings.into_iter().filter_map(|(key, value)| Some((base(&key)?, value))).collect()
}

/// What a place gives, by `sources.json`: the bytes of a plain file, or the word of the brief's 4.4. `source` is
/// none where the caller's WHERE is nothing the gate made, and such a source gives no object.
fn place_gives<'a>(
    source: Option<&'a HashMap<String, Tree>>,
    commit: &str,
    path: &str,
) -> Result<&'a [u8], &'static str> {
    let in_form = commit.len() == 40 && commit.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    let tree = source.filter(|_| in_form).and_then(|commits| commits.get(commit)).ok_or("commit")?;
    // A path of a form that is not asked names no file of a tree, and neither does a folder, a link or a commit.
    tree.get(path).map(Vec::as_slice).ok_or("path")
}

/// Where the caller said a repository is: what a source the gate made gives, or none where WHERE is nothing the
/// gate made. A setting of the caller's is followed first, the longest that fits.
fn source_of<'a>(
    repo: &str,
    named: &[(&str, &str)],
    settings: &[(String, String)],
    sources: &'a Sources,
) -> Option<&'a HashMap<String, Tree>> {
    let (_, said) = named.iter().find(|(name, _)| *name == repo)?;
    let instead = settings.iter().filter(|(_, stands)| said.starts_with(stands.as_str())).max_by_key(|(_, s)| s.len());
    let at = match instead {
        Some((base, stands)) => format!("{base}{}", &said[stands.len()..]),
        None => (*said).to_owned(),
    };
    let name = sources.folders.iter().find(|(_, folder)| folder.to_str() == Some(at.as_str()))?.0;
    sources.gives.get(name)
}

/// W5: what `gather` prints and the number it ends with, by the gate's count. The stores and the blob folder are
/// read as they are before the command, and each place is answered from `sources.json`. Git is asked nothing.
fn gather_by_gate(
    args: &[String],
    here: &Path,
    env: &[(String, String)],
    sources: &Sources,
    schema: &Schema,
) -> Result<(String, i32), String> {
    let (mut blobs, mut named, mut given): (Option<&String>, Vec<(&str, &str)>, Vec<&String>) = (None, vec![], vec![]);
    let mut rest = args.iter().skip(1);
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--to" => blobs = rest.next(),
            "--source" => named.push(rest.next().and_then(|text| text.split_once('=')).ok_or("a source with no `=`")?),
            _ => given.push(arg),
        }
    }
    let blobs = here.join(blobs.ok_or("no blob folder is given")?);
    let stores = given
        .iter()
        .map(|path| StoreRead::read(here.join(path), schema))
        .collect::<Result<Vec<StoreRead>, String>>()?;
    let settings = insteads(env);
    let unread = settings_cannot_be_read(env);
    // 4.3: the stores as given, a store's records by their ids, a record's files as written. Wanted once.
    let mut wanted: Vec<&str> = vec![];
    for store in &stores {
        for digest in store.records.iter().flat_map(|(_, files)| files) {
            if !wanted.contains(&digest.as_str()) && !store.holds(digest) {
                wanted.push(digest);
            }
        }
    }
    let (mut already, mut copied, mut fetched, mut lines) = (0, 0, 0, vec![]);
    for digest in &wanted {
        if std::fs::read(blobs.join(digest)).is_ok_and(|bytes| hex(&sha(&bytes)) == *digest) {
            already += 1;
            continue;
        }
        if stores.iter().any(|store| store.holds(digest)) {
            copied += 1;
            continue;
        }
        // The places: of each store whose list has the digest with no path, the entry's own and then its `also`.
        let mut places: Vec<(&str, &str, &str)> = vec![];
        for entry in stores.iter().filter_map(|store| store.entry(digest)) {
            let (None, Some(repo)) = (entry.get("path"), entry["repo"].as_str()) else {
                continue;
            };
            let also = entry["also"].as_array().map(Vec::as_slice).unwrap_or_default();
            for one in std::iter::once(entry).chain(also) {
                if let (Some(commit), Some(at)) = (one["commit"].as_str(), one["at"].as_str()) {
                    if !places.contains(&(repo, commit, at)) {
                        places.push((repo, commit, at));
                    }
                }
            }
        }
        if places.is_empty() {
            lines.push(format!("  missing  sha-256:{digest}: unnamed"));
            continue;
        }
        places.retain(|(repo, _, _)| named.iter().any(|(name, _)| name == repo));
        if places.is_empty() {
            lines.push(format!("  missing  sha-256:{digest}: no_source"));
            continue;
        }
        let mut asked = vec![];
        let mut given = false;
        for (repo, commit, at) in places {
            let source = if unread { None } else { source_of(repo, &named, &settings, sources) };
            let word = match place_gives(source, commit, at) {
                Ok(bytes) if hex(&sha(bytes)) == *digest => {
                    given = true;
                    break;
                }
                Ok(_) => "other",
                Err(word) => word,
            };
            asked.push(format!("{repo}@{commit}:{at} {word}"));
        }
        if given {
            fetched += 1;
        } else {
            lines.push(format!("  missing  sha-256:{digest}: not_found: {}", asked.join("; ")));
        }
    }
    let missing = lines.len();
    lines.push(format!(
        "{} wanted: {already} already there, {copied} copied, {fetched} fetched, {missing} missing",
        wanted.len()
    ));
    Ok((lines.join("\n") + "\n", i32::from(missing > 0)))
}

/// The findings of the brief's 4.7 for a record's bytes and the names it fails, each in bytewise order: by asking
/// brief 1's crate about the record alone.
fn findings_by_gate(bytes: &[u8], dimension: &str, record: &str, schema: &Schema) -> (Vec<&'static str>, Vec<String>) {
    let Some(value) = ciris_study::json::read(bytes).filter(ciris_study::json::Value::is_obj) else {
        return (vec![NOT_JSON], vec![]);
    };
    if !schema.fits(&value) {
        return (vec![NO_FIT], vec![]);
    }
    let alone = FileIn { path: format!("{record}.json"), name: format!("{record}.json"), bytes: bytes.to_vec() };
    let answers = check(&Folder::from_files([alone], schema), &[]);
    let failed = answers.into_values().find(|answer| answer.word == Word::Fails).map(|answer| answer.why);
    let mut findings = vec![];
    if failed.is_some() {
        findings.push(FAILS);
    }
    let kind = dimension.strip_prefix("study:").and_then(|rest| rest.strip_suffix(":v1"));
    if value.str_of("type") != kind || value.str_of("id") != Some(record) {
        findings.push(NOT_THE_ROWS);
    }
    findings.sort_unstable();
    let mut fails: Vec<String> = failed.unwrap_or_default().into_iter().map(str::to_owned).collect();
    fails.sort();
    (findings, fails)
}

/// Every other file of a pins folder, in the bytewise order of its path, summed: `pins.sha256` has to be that.
/// How many files were summed.
fn sums_check(pins: &Path) -> Result<usize, String> {
    let mut files = vec![];
    list_files(pins, pins, &mut files)?;
    files.retain(|path| path != "pins.sha256");
    files.sort();
    let mut sums = String::new();
    for path in &files {
        let bytes = std::fs::read(pins.join(path)).map_err(|e| format!("{path}: {e}"))?;
        sums.push_str(&format!("{}  {path}\n", hex(&sha(&bytes))));
    }
    if std::fs::read(pins.join("pins.sha256")).ok().as_deref() != Some(sums.as_bytes()) {
        return Err(format!("{}: pins.sha256 is not the SHA-256 of every other file of the folder", pins.display()));
    }
    Ok(files.len())
}

/// The lines of a `words.jsonl`.
fn lines_of_words(home: &Path) -> Vec<Json> {
    let text = std::fs::read_to_string(home.join("study/words.jsonl")).unwrap_or_default();
    text.lines().map(|line| serde_json::from_str(line).unwrap_or(Json::Null)).collect()
}

fn texts(list: &Json) -> Vec<String> {
    list.as_array().map(|l| l.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

/// Several counts as one.
fn together(parts: &[&Found]) -> Found {
    Found {
        wrong: parts.iter().map(|found| found.wrong).sum(),
        first: parts.iter().flat_map(|found| found.first.iter()).take(3).cloned().collect(),
        looked: parts.iter().map(|found| found.looked).sum(),
    }
}

/// A count as a test's answer, for a test that keeps its own count.
fn answer(found: &Found, counted: String) -> Result<String, String> {
    match (found.wrong, found.looked) {
        (0, 0) => Err("nothing was looked at".to_owned()),
        (0, _) => Ok(counted),
        (n, looked) => Err(format!("{n} wrong of {looked}; the first: {}", found.first.join(" | "))),
    }
}

impl Gate {
    /// W1 to W7, a line each.
    pub(crate) async fn words_tests(&mut self) {
        let w1 = if self.skips("W1") { Ok(String::new()) } else { self.w1() };
        self.line("W1", w1);

        // W2, and the sources for the tests that run git or the program.
        let asked = ["W2", "W3", "W6"].iter().any(|test| !self.skips(test));
        let sources = if asked { self.sources() } else { Err("not asked".to_owned()) };
        let w2 = match &sources {
            Ok(made) => {
                Ok(format!("{} sources, {} commits, each with the id written", made.folders.len(), made.commits))
            }
            Err(why) => Err(why.clone()),
        };
        self.line("W2", w2);
        let not_made = || Err("not run: the sources are not made".to_owned());

        // W3, and what it leaves for W5.
        let (mut cases, mut gathers) = (Found::default(), Found::default());
        let w3 = match &sources {
            _ if self.skips("W3") => Ok(String::new()),
            Ok(made) => self.cases(made, &mut cases, &mut gathers),
            Err(_) => not_made(),
        };
        match w3 {
            Ok(counted) => self.found("W3", &cases, counted),
            Err(why) => self.line("W3", Err(why)),
        }

        // W4, and what it leaves for W5.
        let mut notes = Notes::default();
        let w4 = self.words_scripts(&mut notes).await;
        let held = together(&[&notes.scripts, &notes.concluded, &notes.refusals]);
        match w4 {
            Ok(n) => self.found(
                "W4",
                &held,
                format!(
                    "{n} scripts, {} calls, {} rows signed by the module, {} things held",
                    notes.calls, notes.rows, held.looked
                ),
            ),
            Err(why) => self.line("W4", Err(why)),
        }

        // W5: the lines of the scripts, the cases of `gather`, and the module's reading of a payload's entries.
        let mut entries = Found::default();
        if !self.skips("W5") {
            entries_by_gate(&mut entries);
        }
        let mut own = together(&[&notes.words, &notes.count, &gathers, &entries]);
        if !self.skips("W4") {
            own.hold(notes.words.looked > 0, || "no line of a words.jsonl was counted".to_owned());
        }
        if !self.skips("W3") {
            own.hold(gathers.looked > 0, || "no case of `gather` was counted".to_owned());
        }
        let counted = format!(
            "{} lines of words.jsonl, {} cases of gather, {} payloads read, {} things of the rows signed",
            notes.words.looked, gathers.looked, entries.looked, notes.count.looked
        );
        self.found("W5", &own, counted);

        let w6 = match &sources {
            _ if self.skips("W6") => Ok(String::new()),
            Ok(made) => self.gathered(made).await,
            Err(_) => not_made(),
        };
        self.line("W6", w6);

        let w7 = if self.skips("W7") {
            Ok(String::new())
        } else if self.red > 0 {
            Err("not run: a test above is red".to_owned())
        } else {
            self.stores_words().await
        };
        self.line("W7", w7);
    }

    /// W1: the referee, run again, writes the committed pins of brief 3 byte for byte, and `pins.sha256` checks.
    /// The pins of brief 2 check too, and are the ones brief 2 left.
    fn w1(&self) -> Result<String, String> {
        let (pins, out) = (self.pins_words(), self.tmp.join("pins-words-again"));
        let ran = Command::new(&self.referee)
            .args(["pins", "--pins"])
            .arg(&pins)
            .arg("--to")
            .arg(&out)
            .output()
            .map_err(|e| format!("{}: {e}", self.referee.display()))?;
        if !ran.status.success() {
            return Err(format!(
                "the referee ended with {}: {}",
                ran.status,
                String::from_utf8_lossy(&ran.stderr).trim()
            ));
        }
        for name in ["cases.json", "program.pins.json", "pins.sha256"] {
            match (std::fs::read(pins.join(name)), std::fs::read(out.join(name))) {
                (Ok(kept), Ok(again)) if kept == again => {}
                (Ok(_), Ok(_)) => return Err(format!("{name} is not what the referee writes now")),
                _ => return Err(format!("{name} is not there")),
            }
        }
        let summed = sums_check(&pins)?;
        let earlier = sums_check(&self.pins())?;
        let list = std::fs::read(self.pins().join("pins.sha256")).map_err(|e| e.to_string())?;
        if hex(&sha(&list)) != PINS_OF_BRIEF_2 {
            return Err("rust/node/pins/pins.sha256 is not the file brief 2 left".to_owned());
        }
        Ok(format!(
            "cases.json, program.pins.json and pins.sha256 byte for byte; {summed} files summed, and the {earlier} of brief 2 unchanged"
        ))
    }

    /// W2: each source of `sources.json` made as the brief's 4.9 says, and each commit's id held to the one written.
    fn sources(&self) -> Result<Sources, String> {
        let described = read_json(&self.pins_words().join("sources.json"))?;
        let top = self.tmp.join("sources");
        let (env, _) = environment(&self.tmp.join("sources-env"), true, false)?;
        let mut made = Sources { folders: BTreeMap::new(), gives: BTreeMap::new(), commits: 0 };
        for source in described["sources"].as_array().ok_or("sources.json has no sources")? {
            let name = source["name"].as_str().ok_or("a source has no name")?;
            let repo = top.join(name);
            std::fs::create_dir_all(&top).map_err(|e| e.to_string())?;
            let init = Command::new("git")
                .args(["init", "--quiet", "--bare", "--object-format=sha1"])
                .arg(&repo)
                .env_clear()
                .envs(env.iter().map(|(name, value)| (name, value)))
                .stdin(Stdio::null())
                .output()
                .map_err(|e| format!("git: {e}"))?;
            if !init.status.success() {
                return Err(format!("git init: {}", String::from_utf8_lossy(&init.stderr).trim()));
            }
            let (mut ids, mut blobs): (Vec<String>, HashMap<Vec<u8>, String>) = (vec![], HashMap::new());
            let mut gives: HashMap<String, Tree> = HashMap::new();
            for commit in source["commits"].as_array().ok_or("a source has no commits")? {
                let entries: Vec<(&str, &Json)> = commit["tree"]
                    .as_array()
                    .ok_or("a commit has no tree")?
                    .iter()
                    .map(|entry| entry["path"].as_str().map(|path| (path, entry)).ok_or("an entry has no path"))
                    .collect::<Result<_, _>>()?;
                let top_tree = tree(&repo, &env, &entries, &mut blobs)?;
                let when = format!("{} +0000", commit["date"].as_u64().ok_or("a commit has no date")?);
                let who = [
                    ("GIT_AUTHOR_NAME", WHO.0.to_owned()),
                    ("GIT_AUTHOR_EMAIL", WHO.1.to_owned()),
                    ("GIT_AUTHOR_DATE", when.clone()),
                    ("GIT_COMMITTER_NAME", WHO.0.to_owned()),
                    ("GIT_COMMITTER_EMAIL", WHO.1.to_owned()),
                    ("GIT_COMMITTER_DATE", when),
                ];
                let mut args = vec!["commit-tree", top_tree.as_str()];
                let parent = commit["parent"].as_u64().and_then(|n| ids.get(usize::try_from(n).ok()?)).cloned();
                if let Some(parent) = &parent {
                    args.extend(["-p", parent.as_str()]);
                } else if !commit["parent"].is_null() {
                    return Err(format!("{name}: a commit's parent is not above it"));
                }
                let message = commit["message"].as_str().ok_or("a commit has no message")?;
                let id = git(&repo, &env, &who, &args, message.as_bytes())?;
                if commit["id"].as_str() != Some(id.as_str()) {
                    return Err(format!(
                        "{name}: commit {} is {id} by git, and sources.json has {}",
                        ids.len(),
                        commit["id"]
                    ));
                }
                // The plain files of the commit, for the gate's own count.
                let mut plain = Tree::new();
                for (path, entry) in &entries {
                    if let Some((mode, bytes)) = entry_bytes(entry)? {
                        if mode != "120000" {
                            plain.insert((*path).to_owned(), bytes);
                        }
                    }
                }
                gives.insert(id.clone(), plain);
                ids.push(id);
            }
            for setting in ["uploadpack.allowAnySHA1InWant", "uploadpack.allowFilter"] {
                git(&repo, &env, &[], &["config", setting, "true"], b"")?;
            }
            if !is_plain(&repo) {
                return Err(format!(
                    "{}: a setting cannot hold this path. Give the gate another TMPDIR",
                    repo.display()
                ));
            }
            made.commits += ids.len();
            made.folders.insert(name.to_owned(), repo);
            made.gives.insert(name.to_owned(), gives);
        }
        Ok(made)
    }

    /// `study-words` run in a folder, with the environment of the brief's 4.9 and then what `more` gives. What it
    /// did, and the temporary folder it was given.
    fn run_words(
        &self,
        base: &Path,
        folder: &Path,
        git: bool,
        more: &[(String, String)],
        args: &[OsString],
    ) -> Result<(Output, PathBuf), String> {
        let (env, tmp) = environment(base, git, true)?;
        let ran = Command::new(&self.words)
            .args(args)
            .current_dir(folder)
            .env_clear()
            .envs(env.iter().map(|(name, value)| (name, value)))
            .envs(more.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("{}: {e}", self.words.display()))?;
        Ok((ran, tmp))
    }

    /// W3: every case, held to its pin. And for W5: every case of `gather` that ends with 0 or 1, held to the
    /// gate's own count.
    fn cases(&self, sources: &Sources, found: &mut Found, gathers: &mut Found) -> Result<String, String> {
        let pins = self.pins_words();
        let schema = Schema::format()?;
        let program = read_json(&pins.join("program.json"))?;
        let pinned = read_json(&pins.join("program.pins.json"))?;
        let cases = program["cases"].as_array().ok_or("program.json has no cases")?;
        let pinned = pinned["cases"].as_array().ok_or("program.pins.json has no cases")?;
        found.hold(cases.len() == pinned.len(), || "the pins are not of these cases".to_owned());
        let mut ends: BTreeMap<i64, usize> = BTreeMap::new();
        for (n, (case, pin)) in cases.iter().zip(pinned).enumerate() {
            let name = case["name"].as_str().ok_or("a case has no name")?;
            found.hold(pin["name"].as_str() == Some(name), || format!("{name}: its pin is another case's"));
            let base = self.tmp.join(format!("case-{n}"));
            std::fs::create_dir_all(base.join("here")).map_err(|e| e.to_string())?;
            let here = std::fs::canonicalize(base.join("here")).map_err(|e| e.to_string())?;
            if !is_plain(&here) {
                return Err(format!(
                    "{}: a setting cannot hold this path. Give the gate another TMPDIR",
                    here.display()
                ));
            }
            let args = make_case(&pins, case, &here, &sources.folders).map_err(|e| format!("{name}: {e}"))?;
            let mut more: Vec<(String, String)> = vec![];
            for (key, value) in case["env"].as_object().into_iter().flatten() {
                let value = value.as_str().ok_or(format!("{name}: a variable is no text"))?;
                more.push((key.clone(), written(value, &here, &sources.folders)));
            }
            let git = case["git"].as_bool() != Some(false);
            // The gate's own count, made before the command changes the blob folder.
            let said: Option<Vec<String>> = args.iter().map(|arg| arg.to_str().map(str::to_owned)).collect();
            let by_gate = match (pin["ends"].as_i64(), said) {
                (Some(0 | 1), Some(said)) if said.first().map(String::as_str) == Some("gather") => {
                    match gather_by_gate(&said, &here, &more, sources, &schema) {
                        Ok(counted) => Some(counted),
                        Err(why) => {
                            gathers.wrong(format!("{name}: the gate cannot count it: {why}"));
                            None
                        }
                    }
                }
                _ => None,
            };
            let (mut before, mut after) = (BTreeMap::new(), BTreeMap::new());
            snapshot(&here, &mut before)?;
            let (ran, _) = self.run_words(&base.join("env"), &here, git, &more, &args)?;
            snapshot(&here, &mut after)?;
            // What changed outside the blob folder. The blob folder itself may be made, and nothing else.
            let blobs = here.join("blobs").as_os_str().as_bytes().to_vec();
            let under = [blobs.as_slice(), b"/"].concat();
            let changed: Vec<String> = before
                .keys()
                .chain(after.keys())
                .filter(|path| before.get(*path) != after.get(*path) && !path.starts_with(&under))
                .filter(|path| **path != blobs || before.contains_key(*path) || after.get(*path) != Some(&What::Folder))
                .map(|path| String::from_utf8_lossy(path).replace(&*here.to_string_lossy(), "{here}"))
                .collect::<BTreeSet<String>>()
                .into_iter()
                .collect();
            hold_case(name, &here, &base.join("env"), &ran, pin, &changed, found);
            if let Some((out, number)) = by_gate {
                gathers.hold(ran.stdout == out.as_bytes() && ran.status.code() == Some(number), || {
                    format!("{name}: by the gate's count it prints {:?} and ends with {number}", out.trim_end())
                });
            }
            *ends.entry(pin["ends"].as_i64().unwrap_or(-1)).or_default() += 1;
            let _ = std::fs::remove_dir_all(&base);
        }
        let by_end: Vec<String> = ends.iter().map(|(number, cases)| format!("{cases} end with {number}")).collect();
        Ok(format!("{} cases: {}; {} things held", cases.len(), by_end.join(", "), found.looked))
    }

    /// W4: every script of brief 3, call by call, against the pins, with four files a node. How many were run.
    async fn words_scripts(&self, notes: &mut Notes) -> Result<usize, String> {
        if self.skips("W4") {
            return Ok(0);
        }
        let pins = self.pins_words();
        let scripts = read_json(&pins.join("scripts.json"))?;
        let cases = read_json(&pins.join("cases.json"))?;
        let held = files_held(scripts["spec"].as_str());
        notes.scripts.hold(held == FILES.len(), || "scripts.json has not the `spec` of brief 3".to_owned());
        for (seed, iss) in scripts["keys"].as_object().ok_or("scripts.json has no keys")? {
            let key = Key::make(seed.parse().map_err(|_| format!("no seed: {seed}"))?, true, "sqlite::memory:").await?;
            notes
                .scripts
                .hold(key.iss() == iss.as_str(), || format!("the key of seed {seed} is not the one the scripts name"));
        }
        let scripts = scripts["scripts"].as_array().ok_or("scripts.json has no scripts")?;
        let cases = cases["scripts"].as_array().ok_or("cases.json has no scripts")?;
        notes.scripts.hold(scripts.len() == cases.len(), || "the pins are not of these scripts".to_owned());
        for (n, (script, pinned)) in scripts.iter().zip(cases).enumerate() {
            let homes = self.tmp.join(format!("words-script-{n}"));
            self.script(script, Some(pinned), &pins.join("stores"), &homes, held, notes).await?;
            let _ = std::fs::remove_dir_all(&homes);
        }
        Ok(scripts.len())
    }

    /// W6: a store whose lines lack files that a source has. A round reports them `not_held`, `gather` gets them
    /// from the source the gate made, and the next round signs each of them.
    async fn gathered(&self, sources: &Sources) -> Result<String, String> {
        let schema = Schema::format()?;
        let script = serde_json::json!({"nodes": [{"name": "a", "key": 81, "owner": 86, "home": "gathered"}]});
        let homes = self.tmp.join("gathered");
        let mut world = World::begin(&script, &self.pins_words().join("stores"), &homes).await?;
        let config = r#"{"spec": "ciris/study-node/0", "blobs": ["blobs"], "stores": [{"path": "s"}]}"#;
        world.call(&serde_json::json!({"start": "a", "config_text": config})).await?;
        let first = world.call(&serde_json::json!({"round": "a", "at": T0})).await?;
        let home = world.nodes[0].home.clone();
        let mut found = Found::default();

        // Before: the lines that lack a file, by the gate's own lists, are the ones the round reports.
        let lists = own_lists(&home, &["s".to_owned()])?;
        let (signs, lacks) = (&lists[0].0, &lists[0].1);
        found.hold(!lacks.is_empty() && !signs.is_empty(), || "the store has no line that lacks a file".to_owned());
        let report = read_json(&home.join("study/report.json"))?;
        let one = &report["stores"][0];
        found.hold(report["refused"].is_null() && texts(&one["not_held"]) == *lacks, || {
            format!("the first round reports {} as `not_held` where the gate counts {lacks:?}", one["not_held"])
        });
        found.hold(texts(&one["signed"]) == *signs && first.signed.len() == signs.len(), || {
            format!("the first round signed {} where the gate counts {signs:?}", one["signed"])
        });
        own_words(&world, 0, "gathered, after the first round", &mut found);

        // `gather`, from every source the gate made, into the node's blob folder.
        let mut args: Vec<String> = vec!["gather".into(), "--to".into(), "blobs".into()];
        for (name, folder) in &sources.folders {
            args.extend(["--source".to_owned(), format!("pins/{name}={}", folder.display())]);
        }
        args.push("s".into());
        let (out, number) = gather_by_gate(&args, &home, &[], sources, &schema)?;
        let given: Vec<OsString> = args.iter().map(OsString::from).collect();
        let (ran, _) = self.run_words(&self.tmp.join("gathered-env"), &home, true, &[], &given)?;
        found.hold(!upkeep_started(&self.tmp.join("gathered-env")), || {
            "`gather` started git's own upkeep of a repository".to_owned()
        });
        found.hold(number == 0 && ran.status.code() == Some(0) && ran.stderr.is_empty(), || {
            format!("`gather` ended with {:?}: {}", ran.status.code(), String::from_utf8_lossy(&ran.stderr).trim())
        });
        found.hold(ran.stdout == out.as_bytes(), || {
            format!("`gather` prints {:?} where the gate counts {out:?}", String::from_utf8_lossy(&ran.stdout))
        });

        // After: the next round signs each of them, and every digest of every line is held.
        let second = world.call(&serde_json::json!({"round": "a", "at": T0 + 1000})).await?;
        let report = read_json(&home.join("study/report.json"))?;
        let one = &report["stores"][0];
        found.hold(report["refused"].is_null() && texts(&one["signed"]) == *lacks, || {
            format!("the next round signed {} where the gate counts {lacks:?}", one["signed"])
        });
        found.hold(texts(&one["not_held"]).is_empty(), || format!("the next round reports {}", one["not_held"]));
        found.hold(second.signed.len() == lacks.len() && second.signed.iter().all(|row| row.taken), || {
            format!("the next round signed {} rows", second.signed.len())
        });
        let lines = lines_of_words(&home);
        found.hold(lines.len() == signs.len() + lacks.len(), || {
            format!("words.jsonl has {} lines for {} records", lines.len(), signs.len() + lacks.len())
        });
        for line in &lines {
            let all = line["digests"].as_u64().is_some_and(|n| n > 0) && line["held"] == line["digests"];
            found.hold(all && line["words"] == true, || format!("a line has not every digest held: {line}"));
        }
        own_words(&world, 0, "gathered, after the next round", &mut found);
        let _ = std::fs::remove_dir_all(&homes);
        answer(
            &found,
            format!(
                "{} lines not_held; gather: {}; then each of them signed, and {} lines with every digest held",
                lacks.len(),
                out.lines().last().unwrap_or_default(),
                lines.len()
            ),
        )
    }

    /// W7: the twelve stores at `self` on one node with no blob folder; a second node of the same owner with no
    /// store and a blob folder that `pack` filled from them; and a third with no folder.
    async fn stores_words(&self) -> Result<String, String> {
        let schema = Schema::format()?;
        let fields = self.root.join("fields");
        let mut stores: Vec<String> = vec![];
        for field in sorted_dirs(&fields)? {
            for source in sorted_dirs(&fields.join(&field))? {
                if fields.join(&field).join(&source).join("store").is_dir() {
                    stores.push(format!("{field}/{source}/store"));
                }
            }
        }
        let one =
            |name: &str, key: u8, home: Json| serde_json::json!({"name": name, "key": key, "owner": 86, "home": home});
        let script = serde_json::json!({"nodes": [one("a", 81, "fields".into()), one("b", 82, Json::Null), one("c", 83, Json::Null)]});
        let homes = self.tmp.join("stores-words");
        let mut world = World::begin(&script, &self.root, &homes).await?;
        let config = serde_json::json!({
            "spec": "ciris/study-node/0",
            "stores": stores.iter().map(|path| serde_json::json!({"path": path, "place": "self"})).collect::<Vec<_>>(),
        });
        world.call(&serde_json::json!({"start": "a", "config_text": config.to_string()})).await?;
        let first = world.call(&serde_json::json!({"round": "a", "at": T0})).await?;
        let homes_of: Vec<PathBuf> = world.nodes.iter().map(|node| node.home.clone()).collect();
        let mut found = Found::default();
        found.hold(!first.signed.is_empty() && first.signed.iter().all(|row| row.taken), || {
            "the first node's round signed nothing, or a row was not taken".to_owned()
        });

        // The second node's blob folder, filled by `pack` from the twelve stores as the first node has them.
        let mut args: Vec<OsString> = vec!["pack".into(), "--to".into(), homes_of[1].join("blobs").into_os_string()];
        args.extend(stores.iter().map(OsString::from));
        let (ran, _) = self.run_words(&self.tmp.join("stores-words-env"), &homes_of[0], true, &[], &args)?;
        let said = String::from_utf8_lossy(&ran.stdout).into_owned();
        let wrong = said.lines().filter(|line| line.starts_with("  WRONG")).count();
        found.hold(matches!(ran.status.code(), Some(0 | 1)) && ran.stderr.is_empty(), || {
            format!("`pack` ended with {:?}: {}", ran.status.code(), String::from_utf8_lossy(&ran.stderr).trim())
        });
        let packed = said.lines().last().unwrap_or_default().to_owned();

        world
            .call(&serde_json::json!({"start": "b", "config_text": r#"{"spec": "ciris/study-node/0", "blobs": ["blobs"], "stores": []}"#}))
            .await?;
        world
            .call(&serde_json::json!({"start": "c", "config_text": r#"{"spec": "ciris/study-node/0", "stores": []}"#}))
            .await?;
        for (to, at) in [("b", T0 + 1000), ("c", T0 + 2000)] {
            let carried = world.call(&serde_json::json!({"carry": "a", "to": to})).await?;
            found.hold(carried.carried.as_ref().map(Vec::len) == Some(first.signed.len()), || {
                format!("{:?} rows were carried to {to}", carried.carried.as_ref().map(Vec::len))
            });
            let round = world.call(&serde_json::json!({"round": to, "at": at})).await?;
            found.hold(round.signed.is_empty(), || format!("node {to} signed a row"));
        }

        // The first node: a line for each row signed, each with every digest held.
        let (at_a, at_b, at_c) =
            (lines_of_words(&homes_of[0]), lines_of_words(&homes_of[1]), lines_of_words(&homes_of[2]));
        let signed: BTreeSet<String> = first.signed.iter().map(|row| hex(&row.id.0)).collect();
        let lined: BTreeSet<String> = at_a.iter().filter_map(|line| line["row"].as_str().map(str::to_owned)).collect();
        found.hold(at_a.len() == first.signed.len() && lined == signed, || {
            format!("the first node has {} lines for the {} rows it signed", at_a.len(), first.signed.len())
        });
        let mut with_findings = 0;
        for line in &at_a {
            let all = line["held"] == line["digests"] && line["words"] == true;
            found.hold(all, || format!("the first node has a line with a digest not held: {line}"));
            // Its findings, by asking brief 1's crate about the record alone.
            let (record, dimension) =
                (line["record"].as_str().unwrap_or_default(), line["dimension"].as_str().unwrap_or_default());
            let file =
                stores.iter().map(|store| homes_of[0].join(store).join("records").join(format!("{record}.json")));
            let Some(bytes) = file.filter_map(|file| std::fs::read(file).ok()).next() else {
                found.wrong(format!("no store has the record {record}"));
                continue;
            };
            let (findings, fails) = findings_by_gate(&bytes, dimension, record, &schema);
            with_findings += usize::from(!findings.is_empty());
            found.hold(texts(&line["findings"]) == findings && line["findings"].is_array(), || {
                format!("{record}: the findings are {} where the gate takes {findings:?}", line["findings"])
            });
            found.hold(texts(&line["fails"]) == fails && line["fails"].is_array(), || {
                format!("{record}: it fails {} where the gate takes {fails:?}", line["fails"])
            });
        }
        // The second: the same lines. The third: each line with nothing held and nothing checked.
        found.hold(at_b == at_a, || format!("the second node has {} lines, and not the first node's", at_b.len()));
        found.hold(at_c.len() == at_a.len(), || format!("the third node has {} lines", at_c.len()));
        for (line, first) in at_c.iter().zip(&at_a) {
            let same = ["digests", "dimension", "record", "row", "score", "signer"].iter().all(|m| line[m] == first[m]);
            let nothing =
                line["held"] == 0 && line["words"] == false && line["findings"].is_null() && line["fails"].is_null();
            found.hold(same && nothing && line.as_object().map(serde_json::Map::len) == Some(10), || {
                format!("the third node has the line {line}")
            });
        }
        for n in 0..3 {
            own_words(&world, n, &format!("the stores, node {}", world.nodes[n].name), &mut found);
        }
        let _ = std::fs::remove_dir_all(&homes);
        answer(
            &found,
            format!(
                "{} stores, {} lines at each of three nodes, {with_findings} with a finding; pack: {packed}, {wrong} entries wrong; {} things held",
                stores.len(),
                at_a.len(),
                found.looked
            ),
        )
    }
}
