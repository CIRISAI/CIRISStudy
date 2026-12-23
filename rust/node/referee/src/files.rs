//! The three files a module writes in the node's `study` folder.
//!
//! `design/briefs/NODE.md`, 4.9: `report.json`, `records.jsonl` and `wanted.jsonl`. They are written at the end of
//! each round. Once the module has made a round, each is written again when what is held is brought up to date
//! outside a round and its bytes would differ.

use crate::bytes::{written, Listed};
use crate::config::SPEC;
use crate::hash::Hash;
use crate::held::{Looked, View};
use crate::json::{line, Json};
use crate::node::{Last, Module, Refused, StoreReport};
use std::collections::BTreeMap;
use std::path::Path;

/// The names of the three files, in the order they are written.
pub const NAMES: [&str; 3] = ["report.json", "records.jsonl", "wanted.jsonl"];

fn refused(refused: &Option<Refused>) -> Json {
    match refused {
        Some(r) => Json::obj([("code", Json::text(&r.code)), ("words", Json::text(&r.words))]),
        None => Json::Null,
    }
}

fn store(s: &StoreReport) -> Json {
    let count =
        |pick: fn(&(usize, usize, usize)) -> usize| s.counts.as_ref().map_or(Json::Null, |c| Json::count(pick(c)));
    Json::obj([
        ("path", Json::text(&s.path)),
        ("place", Json::text(s.place.word())),
        ("records", count(|c| c.0)),
        ("lines", count(|c| c.1)),
        ("waiting", count(|c| c.2)),
        ("refused", refused(&s.refused)),
        ("stopped_at", Json::text_or_null(s.stopped_at.as_deref())),
        ("signed", Json::texts(&s.signed)),
        ("followed", Json::texts(&s.followed)),
        ("unchanged", Json::count(s.unchanged)),
        ("ended", Json::texts(&s.ended)),
        ("split", Json::texts(&s.split)),
        ("unsettled", Json::texts(&s.unsettled)),
        ("not_held", Json::texts(&s.not_held)),
        ("cites_unsigned", Json::texts(&s.cites_unsigned)),
    ])
}

/// `report.json`: what the last round gave, and what is held now.
fn report(iss: Option<&str>, module: &Module, last: &Last, node_view: &Looked) -> Json {
    // for each signer, the count of its entries, and of those presented and concluded in the node's view
    let mut signers: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for entry in module.held.entries() {
        let counts = signers.entry(entry.row.signer.as_str()).or_default();
        counts.0 += 1;
        counts.1 += usize::from(node_view.settled(&entry.row.id));
    }
    let signers = signers.into_iter().map(|(iss, (rows, concluded))| {
        Json::obj([("concluded", Json::count(concluded)), ("iss", Json::text(iss)), ("rows", Json::count(rows))])
    });
    let gone = last.gone.as_ref().map_or(Json::Null, |gone| {
        Json::List(
            gone.iter().map(|(d, r)| Json::obj([("dimension", Json::text(d)), ("record", Json::text(r))])).collect(),
        )
    });
    Json::obj([
        ("spec", Json::text(SPEC)),
        ("iss", Json::text_or_null(iss)),
        ("at", module.at.map_or(Json::Null, |t| Json::Int(i128::from(t)))),
        ("refused", refused(&last.refused)),
        ("stopped", Json::Bool(last.stopped)),
        ("stores", Json::List(last.stores.iter().map(store).collect())),
        ("signers", Json::List(signers.collect())),
        ("gone", gone),
        ("unread", Json::count(module.held.unread())),
        ("names_no_entry", Json::count(module.held.names_no_entry())),
    ])
}

/// One line of `wanted.jsonl`: a digest a line lacked, the store, as its path is written, and the texts the last
/// line of that store's `files.jsonl` with the digest gives.
pub fn wanted_line(digest: &Hash, store: &str, last: &Listed) -> String {
    line(&Json::obj([
        ("at", Json::text_or_null(last.at.as_deref())),
        ("commit", Json::text_or_null(last.commit.as_deref())),
        ("digest", Json::text(&written(digest))),
        ("repo", Json::text_or_null(last.repo.as_deref())),
        ("store", Json::text(store)),
    ]))
}

/// The text of each of the three files, as the module would write them now. None where it has made no round that
/// writes files: where there is no `stores.json`, none is written.
pub fn texts(iss: Option<&str>, module: &Module) -> Option<[String; 3]> {
    let last = module.last.as_ref()?;
    let node_view = module.held.look(View::Node);
    Some([line(&report(iss, module, last, &node_view)), node_view.written(), last.wanted.clone()])
}

/// The files, written in the `study` folder of a node's home: each under another name there, and then moved into
/// place. At the end of a round all three are written. Outside a round, each one whose bytes would differ.
pub fn write(home: &Path, iss: Option<&str>, module: &Module, in_a_round: bool) -> Result<(), String> {
    let Some(texts) = texts(iss, module) else {
        return Ok(());
    };
    let folder = home.join("study");
    for (name, text) in NAMES.iter().zip(texts) {
        let at = folder.join(name);
        if !in_a_round && std::fs::read(&at).is_ok_and(|bytes| bytes == text.as_bytes()) {
            continue;
        }
        let other = folder.join(format!(".{name}.new"));
        let wrong = |e: std::io::Error| format!("{name} could not be written in {}: {e}", folder.display());
        std::fs::write(&other, &text).map_err(wrong)?;
        std::fs::rename(&other, &at).map_err(wrong)?;
    }
    Ok(())
}
