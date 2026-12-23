//! The routes: what a `GET` under `/study/v1/` is answered.
//!
//! `design/briefs/NODE.md`, 4.8. Every route answers from the commons view. No listener is here: a request is its
//! path and query as one text, and an answer is a status, a content type and a body.

use crate::bytes::{bytes_with, written};
use crate::cbor::Value;
use crate::config::SPEC;
use crate::hash::{hash_of, hex};
use crate::held::{answer_members, Held, View};
use crate::json::{write, Json};
use crate::kernel::{Answer, Key};
use crate::node::Module;
use crate::rows::{Id, Role, FAMILIES, LEAF};

/// What a body is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    /// `application/json`: one value and no line feed.
    Json(String),
    /// `application/cose`: the signed statement of this row. The model keeps no statement, so it gives the row.
    Row(Id),
    /// `application/octet-stream`.
    Bytes(Vec<u8>),
}

/// An answer to a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    pub status: u16,
    pub body: Body,
}

impl Answered {
    pub fn content_type(&self) -> &'static str {
        match self.body {
            Body::Json(_) => "application/json",
            Body::Row(_) => "application/cose",
            Body::Bytes(_) => "application/octet-stream",
        }
    }
}

fn refused(status: u16, word: &str) -> Answered {
    Answered { status, body: Body::Json(write(&Json::obj([("refused", Json::text(word))]))) }
}

fn json(value: &Json) -> Answered {
    Answered { status: 200, body: Body::Json(write(value)) }
}

/// A text with its `%` and two hex digits read as a byte, and its `+` as a space, as `form_urlencoded` reads one.
/// Bytes that are not UTF-8 are read as U+FFFD.
fn decoded(piece: &str) -> String {
    let bytes = piece.as_bytes();
    let hex_digit = |b: u8| char::from(b).to_digit(16);
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let both = if bytes[at] == b'%' && at + 2 < bytes.len() {
            hex_digit(bytes[at + 1]).zip(hex_digit(bytes[at + 2]))
        } else {
            None
        };
        match (bytes[at], both) {
            (_, Some((high, low))) => {
                out.push((high * 16 + low) as u8);
                at += 3;
            }
            (b'+', None) => {
                out.push(b' ');
                at += 1;
            }
            (byte, None) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The parameters of a query, in order: split at `&`, an empty piece left out, each split at its first `=`.
fn parameters(query: &str) -> Vec<(String, String)> {
    let pieces = query.split('&').filter(|piece| !piece.is_empty());
    pieces
        .map(|piece| piece.split_once('=').unwrap_or((piece, "")))
        .map(|(name, value)| (decoded(name), decoded(value)))
        .collect()
}

/// The parameters a route names, each with whether it may be left out.
struct Named<'a> {
    found: Vec<(&'a str, Option<String>)>,
}

impl<'a> Named<'a> {
    /// None where a parameter is there twice, one is not named for the route, or one that must be there is missing.
    fn read(query: &str, names: &[(&'a str, bool)]) -> Option<Named<'a>> {
        let mut found: Vec<(&str, Option<String>)> = names.iter().map(|(name, _)| (*name, None)).collect();
        for (name, value) in parameters(query) {
            let slot = found.iter_mut().find(|(known, _)| *known == name)?;
            if slot.1.replace(value).is_some() {
                return None;
            }
        }
        let all =
            names.iter().zip(&found).all(|((_, may_be_left_out), (_, value))| *may_be_left_out || value.is_some());
        all.then_some(Named { found })
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.found.iter().find(|(known, _)| *known == name).and_then(|(_, value)| value.as_deref())
    }
}

/// `signer` is 1 to 256 bytes, each from 0x21 to 0x7e.
fn is_signer(text: &str) -> bool {
    (1..=256).contains(&text.len()) && text.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

/// `dimension` is one of the four names with `:v1`.
fn is_dimension(text: &str) -> bool {
    text.strip_suffix(LEAF).is_some_and(|family| FAMILIES.contains(&family))
}

/// `record` and `after` are 1 to 128 bytes.
fn is_record(text: &str) -> bool {
    (1..=128).contains(&text.len())
}

/// `limit` is 1 to 4 decimal digits that name a number from 1 to 1000.
fn limit_of(text: &str) -> Option<usize> {
    let digits = (1..=4).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    text.parse::<usize>().ok().filter(|n| digits && (1..=1000).contains(n))
}

/// One record as a route gives it: what 4.7 writes without the signer, and for `one` the head's `score` and its
/// first digest. `record` gives more of the head: `asserted_at`, every digest, the row it follows, and the rows it
/// cites.
fn record(held: &Held, key: &Key, answer: &Answer<Id>, whole: bool) -> Json {
    let mut members = answer_members(key, answer);
    let head = match answer {
        Answer::One(head) => held.entry(head),
        _ => None,
    };
    if let Some(head) = head {
        let mut add = |name: &str, value: Json| members.push((name.to_string(), value));
        let digests = head.row.digests();
        add("score", head.facts.score.map_or(Json::Null, |score| Json::Int(i128::from(score))));
        add("digest", digests.first().map_or(Json::Null, |d| Json::text(&written(d))));
        if whole {
            let asserted_at = match head.row.payload.get("asserted_at") {
                Some(Value::Uint(at)) => Json::Int(i128::from(*at)),
                _ => Json::Null,
            };
            add("asserted_at", asserted_at);
            // every digest in order, each as `sha-256:` and 64 hex
            add("evidence", Json::List(digests.iter().map(|d| Json::text(&written(d))).collect()));
            // the row the head names under `prev`, or null. A `supersedes` names its row under `target` and so has
            // none (4.8)
            add("prev", head.row.named(Role::Prev).next().map_or(Json::Null, |id| Json::text(&hex(id))));
            let mut cited: Vec<&Id> = head.row.named(Role::Cites).collect();
            cited.sort_unstable();
            let cites = cited.into_iter().map(|id| {
                let entry = held.entry(id);
                Json::obj([
                    ("dimension", Json::text_or_null(entry.map(|e| e.facts.dimension.as_str()))),
                    ("record", Json::text_or_null(entry.and_then(|e| e.facts.record.as_deref()))),
                    ("row", Json::text(&hex(id))),
                    ("signer", Json::text_or_null(entry.map(|e| e.row.signer.as_str()))),
                ])
            });
            add("cites", Json::List(cites.collect()));
        }
    }
    Json::Obj(members)
}

/// The answer to a `GET` whose path and query are `target`, on a node with this `iss` and this module.
pub fn get(iss: Option<&str>, module: &Module, target: &str) -> Answered {
    // 4.8: the routes answer from the commons view as it was when what is held was last brought up to date or a
    // round last ended, whichever came later. A script's requests come between its calls, so that is the entries the
    // module holds when the request comes. `blob` alone reads what the stores serve as it is then.
    if !module.held.ready() {
        return refused(503, "not_ready");
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    // `/study/v1` with nothing after it is no route, and is answered 503 like every other until what is held has
    // been brought up to date (4.8).
    // A path that is not `/study/v1` and does not begin with `/study/v1/` is not the module's: 4.8 leaves it to the
    // node's router. The referee has no node's router, and answers such a path as one that is no route (4.12). No
    // script asks one.
    let Some(rest) = path.strip_prefix("/study/v1/") else {
        return refused(404, "not_found");
    };
    // a path that is no route is answered before its query is read
    let piece_of = |rest: &'_ str, route: &str| -> Option<String> {
        let piece = rest.strip_prefix(route)?.strip_prefix('/')?;
        (!piece.is_empty() && !piece.contains('/')).then(|| piece.to_string())
    };
    let (row, blob) = (piece_of(rest, "row"), piece_of(rest, "blob"));
    let names: &[(&str, bool)] = match rest {
        "status" => &[],
        "records" => &[("signer", false), ("dimension", false), ("after", true), ("limit", true)],
        "record" => &[("signer", false), ("dimension", false), ("record", false)],
        _ if row.is_some() || blob.is_some() => &[],
        _ => return refused(404, "not_found"),
    };

    // an ill-formed request
    let bad = || refused(400, "bad_request");
    let Some(named) = Named::read(query, names) else {
        return bad();
    };
    let well_formed = named.get("signer").is_none_or(is_signer)
        && named.get("dimension").is_none_or(is_dimension)
        && named.get("record").is_none_or(is_record)
        && named.get("after").is_none_or(is_record)
        && named.get("limit").is_none_or(|limit| limit_of(limit).is_some());
    if !well_formed {
        return bad();
    }
    // the piece is read as the request writes it, with nothing decoded
    let id = match row.as_deref().or(blob.as_deref()) {
        Some(piece) => match hash_of(piece) {
            Some(id) => Some(id),
            None => return bad(),
        },
        None => None,
    };

    let held = &module.held;
    let looked = held.look(View::Commons);
    let of = |name: &str| named.get(name).unwrap_or_default();
    match (rest, id) {
        ("status", _) => {
            let rows = held.entries().filter(|e| e.in_commons).count();
            json(&Json::obj([
                ("iss", Json::text_or_null(iss)),
                ("rows", Json::count(rows)),
                ("spec", Json::text(SPEC)),
            ]))
        }
        ("records", _) => {
            let limit = named.get("limit").and_then(limit_of).unwrap_or(100);
            let after = named.get("after");
            let all: Vec<(&Key, &Answer<Id>)> = looked
                .answers
                .iter()
                .filter(|(key, _)| {
                    key.0 == of("signer") && key.1 == of("dimension") && after.is_none_or(|a| key.2.as_str() > a)
                })
                .collect();
            let given = &all[..limit.min(all.len())];
            let next = given.last().filter(|_| all.len() > given.len()).map(|(key, _)| key.2.as_str());
            let records = given.iter().map(|(key, answer)| record(held, key, answer, false)).collect();
            json(&Json::obj([("next", Json::text_or_null(next)), ("records", Json::List(records))]))
        }
        ("record", _) => {
            let key = (of("signer").to_string(), of("dimension").to_string(), of("record").to_string());
            match looked.answers.get(&key) {
                Some(answer) => json(&Json::obj([("record", record(held, &key, answer, true))])),
                None => refused(404, "not_found"),
            }
        }
        // a row is served where it is presented and concluded in the commons view
        (_, Some(id)) if row.is_some() && looked.settled(&id) => Answered { status: 200, body: Body::Row(id) },
        // the bytes, where a store serves the digest and its file, read and hashed again, still has it
        (_, Some(digest)) if blob.is_some() => {
            // the bytes, where a file a store serves the digest from, read and hashed again, still has them. The
            // stores are asked in the configuration's order, and a store's files in its own (4.8)
            let files = module.served.iter().filter_map(|served| served.get(&digest)).flatten();
            match files.filter_map(|file| bytes_with(file, &digest)).next() {
                Some(bytes) => Answered { status: 200, body: Body::Bytes(bytes) },
                None => refused(404, "not_found"),
            }
        }
        _ => refused(404, "not_found"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_is_read_as_form_urlencoded_reads_one() {
        let pairs = parameters("a=1&&b=x%3Ay+z&c&d=%zz%4&=e&f=g=h");
        let want = [("a", "1"), ("b", "x:y z"), ("c", ""), ("d", "%zz%4"), ("", "e"), ("f", "g=h")];
        assert_eq!(pairs, want.map(|(name, value)| (name.to_string(), value.to_string())));
        assert_eq!(decoded("%C3%A9%c3%a9"), "\u{e9}\u{e9}");
        assert_eq!(decoded("%FF"), "\u{fffd}");
        assert_eq!(decoded("%"), "%");
        assert_eq!(decoded("%4"), "%4");
        assert_eq!(decoded("%41"), "A");
        assert!(parameters("").is_empty() && parameters("&&").is_empty());
    }

    #[test]
    fn what_a_parameter_may_be() {
        assert!(is_signer("a") && is_signer(&"s".repeat(256)) && !is_signer(&"s".repeat(257)));
        assert!(!is_signer("") && !is_signer("a b") && !is_signer("a\u{7f}b") && !is_signer("\u{e9}"));
        assert!(is_dimension("study:use:v1") && !is_dimension("study:use") && !is_dimension("study:other:v1"));
        assert!(!is_dimension("STUDY:USE:V1") && !is_dimension(""));
        assert!(is_record("r") && is_record(&"r".repeat(128)) && !is_record("") && !is_record(&"r".repeat(129)));
        assert_eq!([limit_of("1"), limit_of("0001"), limit_of("1000")], [Some(1), Some(1), Some(1000)]);
        for wrong in ["0", "1001", "00001", "", "+1", "1.0", "-1", "ten"] {
            assert_eq!(limit_of(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_parameters_a_route_names() {
        let names = [("signer", false), ("limit", true)];
        assert!(
            Named::read("signer=a", &names).is_some_and(|n| n.get("signer") == Some("a") && n.get("limit").is_none())
        );
        assert!(Named::read("limit=1&signer=a", &names).is_some());
        assert!(Named::read("limit=1", &names).is_none(), "one that must be there is missing");
        assert!(Named::read("signer=a&signer=a", &names).is_none(), "there twice");
        assert!(Named::read("signer=a&x=", &names).is_none(), "not named for the route");
        assert!(Named::read("", &[]).is_some() && Named::read("x=1", &[]).is_none());
    }
}
