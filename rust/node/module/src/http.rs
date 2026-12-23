//! The routes: `design/briefs/NODE.md`, 4.8.
//!
//! All under `/study/v1/`, all `GET`, and none writes. They answer from the commons view as it was when what is
//! held was last brought up to date or a round last ended, so a row at `self` is answered exactly as a row that is
//! not held. Bytes are served only for a store this node itself placed at `federation`.

use crate::json::{self, Json};
use crate::persist::federation::edition2::names::RowId;
use crate::persist::federation::FederationDirectory;
use crate::persist::present::k5::study::Answer;
use crate::read::{self, Held, View};
use crate::row::{self, Entry, FAMILIES};
use crate::SPEC;
use axum::extract::State;
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use ciris_verify_core::cde::Value;
use std::collections::{BTreeMap, HashMap};
use std::ops::Bound;
use std::path::PathBuf;
use std::sync::{Arc, PoisonError, RwLock};

/// What the routes answer from: the commons view, as it was when what is held was last brought up to date or a
/// round last ended.
pub struct Snapshot {
    /// The node's `iss`, or none where it has no key.
    pub iss: Option<String>,
    /// The count of entries in the commons view.
    pub rows: usize,
    /// The rows served: those presented and concluded in the commons view.
    pub served: HashMap<RowId, Arc<Entry>>,
    /// The read of the commons view: for a signer and a `dimension`, the answer for each `record`.
    pub answers: BTreeMap<(String, String), BTreeMap<String, Answer<RowId>>>,
}

impl Snapshot {
    pub fn of(held: &Held, iss: Option<String>) -> Snapshot {
        let seen = read::see(held, View::Commons);
        let mut answers: BTreeMap<(String, String), BTreeMap<String, Answer<RowId>>> = BTreeMap::new();
        for ((signer, dimension, record), answer) in read::read(&seen) {
            answers.entry((signer, dimension)).or_default().insert(record, answer);
        }
        let served =
            seen.concluded.iter().filter_map(|id| seen.entries.get(id).map(|entry| (*id, Arc::clone(entry)))).collect();
        Snapshot { iss, rows: seen.entries.len(), served, answers }
    }
}

/// What one store serves (4.5): for a digest, the file each of its lines holds it from, in the lines' order.
pub type Serves = HashMap<[u8; 32], Vec<PathBuf>>;

/// What the module shows the routes. The module writes it, and a request reads it.
#[derive(Default)]
pub struct Face {
    snapshot: RwLock<Option<Arc<Snapshot>>>,
    /// The bytes each store serves, by the store's place in the configuration.
    serves: RwLock<BTreeMap<usize, Serves>>,
}

impl Face {
    /// The commons view, as it is now that what is held has been brought up to date.
    pub fn show(&self, snapshot: Snapshot) {
        *self.snapshot.write().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(snapshot));
    }

    /// What a store serves from now on, in place of what it served before.
    pub fn serve(&self, store: usize, files: Serves) {
        self.serves.write().unwrap_or_else(PoisonError::into_inner).insert(store, files);
    }

    fn snapshot(&self) -> Option<Arc<Snapshot>> {
        self.snapshot.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// The files of each store that serves the digest, in the configuration's order.
    fn files_of(&self, digest: &[u8; 32]) -> Vec<PathBuf> {
        self.serves
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .filter_map(|files| files.get(digest))
            .flatten()
            .cloned()
            .collect()
    }
}

struct Routes {
    face: Arc<Face>,
    dir: Arc<dyn FederationDirectory>,
}

/// The router: every request under `/study/v1/`, and the one to `/study/v1` itself, which is no route.
pub fn router(face: Arc<Face>, dir: Arc<dyn FederationDirectory>) -> Router {
    let routes = Arc::new(Routes { face, dir });
    let under = ["/study/v1", "/study/v1/", "/study/v1/{*rest}"];
    under.into_iter().fold(Router::new(), |router, path| router.route(path, get(answer))).with_state(routes)
}

fn body(status: StatusCode, value: &Json) -> Response {
    (status, [(header::CONTENT_TYPE, "application/json")], json::write(value)).into_response()
}

fn refused(status: StatusCode, word: &str) -> Response {
    body(status, &Json::obj([("refused", Json::text(word))]))
}

fn bad_request() -> Response {
    refused(StatusCode::BAD_REQUEST, "bad_request")
}

fn not_found() -> Response {
    refused(StatusCode::NOT_FOUND, "not_found")
}

/// The parameters of a query, read with `form_urlencoded`. None where one is there twice or is not named for its
/// route.
fn parameters(query: &str, named: &[&str]) -> Option<HashMap<String, String>> {
    let mut got = HashMap::new();
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        if !named.contains(&name.as_ref()) || got.insert(name.into_owned(), value.into_owned()).is_some() {
            return None;
        }
    }
    Some(got)
}

fn signer_ok(s: &str) -> bool {
    (1..=256).contains(&s.len()) && s.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

fn dimension_ok(s: &str) -> bool {
    s.strip_suffix(":v1").is_some_and(|family| FAMILIES.contains(&family))
}

fn record_ok(s: &str) -> bool {
    (1..=128).contains(&s.len())
}

/// A limit: 1 to 4 decimal digits that name a number from 1 to 1000.
fn limit_of(s: &str) -> Option<usize> {
    let digits = (1..=4).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    let n: usize = if digits { s.parse().ok()? } else { return None };
    (1..=1000).contains(&n).then_some(n)
}

/// One record of an answer. For `one` it has also `score` and `digest`, and where `whole`, `asserted_at`,
/// `evidence`, `prev` and `cites`.
fn record_of(snapshot: &Snapshot, dimension: &str, record: &str, answer: &Answer<RowId>, whole: bool) -> Json {
    let mut members = read::answer_members(dimension, record, answer);
    let Answer::One(head) = answer else {
        return Json::Obj(members);
    };
    let entry = snapshot.served.get(head);
    let payload = entry.and_then(|entry| entry.payload.as_ref());
    let digests: Vec<Json> =
        row::digests_of(payload).unwrap_or_default().iter().map(|d| Json::text(row::digest_text(d))).collect();
    let score = entry.and_then(|entry| entry.score);
    members.insert("score".to_owned(), score.map_or(Json::Null, |score| Json::Int(i128::from(score))));
    members.insert("digest".to_owned(), digests.first().cloned().unwrap_or(Json::Null));
    if whole {
        let at = payload.and_then(|p| p.get_text("asserted_at")).and_then(Value::as_u64);
        members.insert("asserted_at".to_owned(), at.map_or(Json::Null, |at| Json::Int(i128::from(at))));
        members.insert("evidence".to_owned(), Json::List(digests));
        let prev = entry.and_then(|entry| entry.prev());
        members.insert("prev".to_owned(), prev.map_or(Json::Null, |row| Json::text(json::hex(&row.0))));
        let mut cited: Vec<&RowId> = entry.map(|entry| entry.cites().collect()).unwrap_or_default();
        cited.sort();
        cited.dedup();
        let cites = cited.into_iter().map(|row| {
            let of = snapshot.served.get(row);
            Json::obj([
                ("dimension", Json::text_or_null(of.map(|e| e.dimension.as_str()))),
                ("record", Json::text_or_null(of.and_then(|e| e.record.as_deref()))),
                ("row", Json::text(json::hex(&row.0))),
                ("signer", Json::text_or_null(of.map(|e| e.signer.as_str()))),
            ])
        });
        members.insert("cites".to_owned(), Json::List(cites.collect()));
    }
    Json::Obj(members)
}

fn status(snapshot: &Snapshot, query: &str) -> Response {
    if parameters(query, &[]).is_none() {
        return bad_request();
    }
    body(
        StatusCode::OK,
        &Json::obj([
            ("iss", Json::text_or_null(snapshot.iss.as_deref())),
            ("rows", Json::count(snapshot.rows)),
            ("spec", Json::text(SPEC)),
        ]),
    )
}

fn records(snapshot: &Snapshot, query: &str) -> Response {
    let Some(got) = parameters(query, &["signer", "dimension", "after", "limit"]) else {
        return bad_request();
    };
    let (Some(signer), Some(dimension)) = (got.get("signer"), got.get("dimension")) else {
        return bad_request();
    };
    let after = got.get("after");
    let limit = match got.get("limit") {
        Some(limit) => limit_of(limit),
        None => Some(100),
    };
    let Some(limit) = limit else {
        return bad_request();
    };
    if !signer_ok(signer) || !dimension_ok(dimension) || after.is_some_and(|after| !record_ok(after)) {
        return bad_request();
    }
    let mut given: Vec<Json> = vec![];
    let mut next = Json::Null;
    if let Some(of) = snapshot.answers.get(&(signer.clone(), dimension.clone())) {
        let from = after.map_or(Bound::Unbounded, |after| Bound::Excluded(after.clone()));
        let mut last: Option<&String> = None;
        for (record, answer) in of.range((from, Bound::Unbounded)) {
            if given.len() == limit {
                next = Json::text_or_null(last.map(String::as_str));
                break;
            }
            given.push(record_of(snapshot, dimension, record, answer, false));
            last = Some(record);
        }
    }
    body(StatusCode::OK, &Json::obj([("next", next), ("records", Json::List(given))]))
}

fn record(snapshot: &Snapshot, query: &str) -> Response {
    let Some(got) = parameters(query, &["signer", "dimension", "record"]) else {
        return bad_request();
    };
    let (Some(signer), Some(dimension), Some(record)) = (got.get("signer"), got.get("dimension"), got.get("record"))
    else {
        return bad_request();
    };
    if !signer_ok(signer) || !dimension_ok(dimension) || !record_ok(record) {
        return bad_request();
    }
    match snapshot.answers.get(&(signer.clone(), dimension.clone())).and_then(|of| of.get(record)) {
        Some(answer) => {
            body(StatusCode::OK, &Json::obj([("record", record_of(snapshot, dimension, record, answer, true))]))
        }
        None => not_found(),
    }
}

async fn row_of(routes: &Routes, snapshot: &Snapshot, piece: &str, query: &str) -> Response {
    let (Some(_), Some(id)) = (parameters(query, &[]), json::unhex32(piece)) else {
        return bad_request();
    };
    let id = RowId(id);
    if !snapshot.served.contains_key(&id) {
        return not_found();
    }
    // The statement as the node holds it. Where it holds more than one for the row, the first the store gives.
    match routes.dir.edition2_voices(&id).await.ok().and_then(|statements| statements.into_iter().next()) {
        Some(statement) => (StatusCode::OK, [(header::CONTENT_TYPE, "application/cose")], statement).into_response(),
        None => not_found(),
    }
}

fn blob_of(routes: &Routes, piece: &str, query: &str) -> Response {
    let (Some(_), Some(digest)) = (parameters(query, &[]), json::unhex32(piece)) else {
        return bad_request();
    };
    // A store serves the digest, and a file it serves it from, read and hashed again, still has it.
    match routes.face.files_of(&digest).iter().find_map(|file| crate::bytes::bytes_of(file, &digest)) {
        Some(bytes) => (StatusCode::OK, [(header::CONTENT_TYPE, "application/octet-stream")], bytes).into_response(),
        None => not_found(),
    }
}

async fn answer(State(routes): State<Arc<Routes>>, uri: Uri) -> Response {
    let Some(snapshot) = routes.face.snapshot() else {
        return refused(StatusCode::SERVICE_UNAVAILABLE, "not_ready");
    };
    let rest = uri.path().strip_prefix("/study/v1/").unwrap_or_default();
    let query = uri.query().unwrap_or_default();
    // A path is a route's, or it is no route and is answered before its query is read.
    match rest {
        "status" => status(&snapshot, query),
        "records" => records(&snapshot, query),
        "record" => record(&snapshot, query),
        _ => match rest.split_once('/') {
            Some(("row", piece)) if !piece.is_empty() && !piece.contains('/') => {
                row_of(&routes, &snapshot, piece, query).await
            }
            Some(("blob", piece)) if !piece.is_empty() && !piece.contains('/') => blob_of(&routes, piece, query),
            _ => not_found(),
        },
    }
}
