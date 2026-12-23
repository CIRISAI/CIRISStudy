//! The scripts, run on the model, and the pins they give.
//!
//! `design/briefs/NODE.md`, 4.11, and `rust/node/pins/PINS_SHAPE.md`, which says what a script, a call and a pin are.
//! A node's home is a new folder under the system's temporary folder, into which the script's home is copied. Every
//! edit is made there, and the folder is removed when the script ends.

use crate::config;
use crate::files::{self, NAMES};
use crate::hash::{hash_of, hex};
use crate::held::{Shelf, View};
use crate::json::{line, Json};
use crate::node::{Module, Node};
use crate::round::{round, Instead, Options, Rule, Signed};
use crate::routes::{self, Body};
use crate::rows::{sign, Id, Members, Row};
use ciris_study::json::{read, Value};
use ciris_study::schema::Schema;
use ciris_study::store::Store;
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

/// What `scripts.json` and `cases.json` say they are.
pub const PINS: &str = "ciris/study-node-pins/0";

/// A folder made for one script's homes, and removed when it is dropped.
struct Temporary(PathBuf);

impl Temporary {
    /// A new and empty folder under the system's temporary folder, with every link resolved.
    fn new() -> Result<Temporary, String> {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let under = std::env::temp_dir();
        loop {
            let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let folder = under.join(format!("study-node-referee-{}-{n}", std::process::id()));
            match std::fs::create_dir(&folder) {
                Ok(()) => {
                    return match std::fs::canonicalize(&folder) {
                        Ok(resolved) => Ok(Temporary(resolved)),
                        Err(e) => {
                            // the folder is removed where it cannot be used, too
                            let _ = std::fs::remove_dir(&folder);
                            Err(format!("{}: {e}", folder.display()))
                        }
                    };
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("no temporary folder could be made in {}: {e}", under.display())),
            }
        }
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The files of a folder copied into another, a link followed and never copied as a link.
fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
    let wrong = |at: &Path, e: std::io::Error| format!("{}: {e}", at.display());
    std::fs::create_dir_all(to).map_err(|e| wrong(to, e))?;
    for entry in std::fs::read_dir(from).map_err(|e| wrong(from, e))? {
        let entry = entry.map_err(|e| wrong(from, e))?;
        let (source, copy) = (entry.path(), to.join(entry.file_name()));
        if std::fs::metadata(&source).map_err(|e| wrong(&source, e))?.is_dir() {
            copy_folder(&source, &copy)?;
        } else {
            std::fs::copy(&source, &copy).map_err(|e| wrong(&source, e))?;
        }
    }
    Ok(())
}

/// A path of a script, taken from a folder of a node's home. It is written with `/`, and it stays under the folder:
/// one that is absolute, or has a `..` in it, is an error of the script.
fn under(folder: &Path, path: &str) -> Result<PathBuf, String> {
    let given = Path::new(path);
    if given.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
        Ok(folder.join(given))
    } else {
        Err(format!("the path {path:?} leaves the node's home"))
    }
}

fn member<'a>(v: &'a Value, name: &str) -> Result<&'a Value, String> {
    v.get(name).ok_or(format!("no member {name}"))
}

fn text<'a>(v: &'a Value, name: &str) -> Result<&'a str, String> {
    v.str_of(name).ok_or(format!("no text {name}"))
}

fn list<'a>(v: &'a Value, name: &str) -> Result<&'a [Value], String> {
    member(v, name)?.as_list().ok_or(format!("{name} is no list"))
}

/// A whole number of a script, as its decimal text: a seed, an instant, a count.
fn number(v: &Value) -> Result<String, String> {
    v.as_int().map(|n| n.text()).ok_or("a number is asked for".to_string())
}

fn parsed<N: std::str::FromStr>(v: &Value, what: &str) -> Result<N, String> {
    number(v)?.parse().map_err(|_| format!("{what} is out of range"))
}

fn flag(v: &Value, name: &str, otherwise: bool) -> Result<bool, String> {
    match v.get(name) {
        None => Ok(otherwise),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("{name} is neither true nor false")),
    }
}

/// One script as it runs.
struct Running<'a> {
    /// The identity reference of each key, by its seed as decimal text.
    keys: &'a HashMap<String, String>,
    schema: &'a Schema,
    nodes: Vec<Node>,
    /// The keys that are a node's or a node's owner's. Every other key is loose.
    bound: HashSet<String>,
    /// The rows signed in each call so far, in order.
    signed: Vec<Vec<Rc<Row>>>,
}

impl Running<'_> {
    fn iss_of(&self, seed: &Value) -> Result<&str, String> {
        let seed = number(seed)?;
        self.keys.get(&seed).map(String::as_str).ok_or(format!("the key {seed} is not among the keys"))
    }

    fn node(&mut self, name: &Value) -> Result<&mut Node, String> {
        let name = name.as_str().ok_or("a node's name is asked for")?;
        self.nodes.iter_mut().find(|node| node.name == name).ok_or(format!("the script has no node {name}"))
    }

    /// A row named in a script: `[C, I]`, the row signed I-th in call C.
    fn row(&self, named: &Value) -> Result<&Rc<Row>, String> {
        let Some([call, nth]) = named.as_list() else {
            return Err("a row is named by a call and a count".to_string());
        };
        let (call, nth): (usize, usize) = (parsed(call, "a call")?, parsed(nth, "a row's count")?);
        self.signed.get(call).and_then(|rows| rows.get(nth)).ok_or(format!("no row was signed {nth}-th in call {call}"))
    }

    /// The id of a row named in a script, which may also be 64 hex digits: an id given outright.
    fn id(&self, named: &Value) -> Result<Id, String> {
        match named.as_str() {
            Some(outright) => hash_of(outright).ok_or(format!("{outright:?} is not 64 hex digits")),
            None => self.row(named).map(|row| row.id),
        }
    }

    /// The module of a node, which a call needs started.
    fn module(node: &mut Node) -> Result<&mut Module, String> {
        node.module.as_mut().ok_or(format!("the module is not started on {}", node.name))
    }

    /// `start`: `study/stores.json` is written with the text, or removed, and the module is made anew.
    fn start(&mut self, call: &Value) -> Result<(), String> {
        let node = self.node(member(call, "start")?)?;
        let at = config::file(&node.home);
        let wrong = |e: std::io::Error| format!("{}: {e}", at.display());
        match call.get("config_text") {
            Some(given) => {
                let given = given.as_str().ok_or("config_text is no text")?;
                let home = node.home.to_str().ok_or("a home's path is not UTF-8")?;
                std::fs::create_dir_all(node.home.join("study")).map_err(wrong)?;
                std::fs::write(&at, given.replace("{home}", home)).map_err(wrong)?;
            }
            None => match std::fs::remove_file(&at) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(wrong(e)),
                _ => {}
            },
        }
        // 4.9: starting the module writes none of the three files and removes none. A refused configuration shows
        // at the end of the next round.
        node.module = Some(Module::start(&node.home));
        Ok(())
    }

    /// `round`: a round at an instant, with the door's rules, the stop flag and the lines handed to it.
    fn round(&mut self, call: &Value) -> Result<Vec<Signed>, String> {
        let mut options = Options::default();
        for rule in call.get("door").map(|_| list(call, "door")).transpose()?.unwrap_or_default() {
            let answer = match text(rule, "answer")? {
                "error" => Instead::Error(text(rule, "text")?.to_string()),
                "pending" => Instead::Pending,
                "other" => Instead::Other,
                "row" => Instead::Row,
                word => return Err(format!("a door answers error, pending, other or row, and not {word}")),
            };
            options.door.push(Rule { record: text(rule, "record")?.to_string(), answer });
        }
        options.stop_after = call.get("stop_after").map(|n| parsed(n, "stop_after")).transpose()?;
        if let Some(lines) = call.get("lines") {
            options.lines = Some((text(lines, "store")?.to_string(), text(lines, "text")?.to_string()));
        }
        let at: u64 = parsed(member(call, "at")?, "at")?;
        let schema = self.schema;
        round(self.node(member(call, "round")?)?, at, &options, schema)
    }

    /// `edit`: files of a folder are written and removed, and where the script says so the store's two row files
    /// are made again.
    fn edit(&mut self, call: &Value) -> Result<(), String> {
        let schema = self.schema;
        let node = self.node(member(call, "edit")?)?;
        let folder = under(&node.home, text(call, "in")?)?;
        let wrong = |at: &Path, e: std::io::Error| format!("{}: {e}", at.display());
        for put in call.get("put").map(|_| list(call, "put")).transpose()?.unwrap_or_default() {
            let at = under(&folder, text(put, "path")?)?;
            let bytes = match (put.str_of("text"), put.str_of("hex")) {
                (Some(text), None) => text.as_bytes().to_vec(),
                (None, Some(hex)) => crate::hash::unhex(hex).ok_or("a file's hex is not hex")?,
                _ => return Err("a file is put with a text or with hex".to_string()),
            };
            if let Some(above) = at.parent() {
                std::fs::create_dir_all(above).map_err(|e| wrong(above, e))?;
            }
            std::fs::write(&at, bytes).map_err(|e| wrong(&at, e))?;
        }
        for path in call.get("remove").map(|_| list(call, "remove")).transpose()?.unwrap_or_default() {
            let at = under(&folder, path.as_str().ok_or("a path to remove is no text")?)?;
            std::fs::remove_file(&at).map_err(|e| wrong(&at, e))?;
        }
        if flag(call, "rows", false)? {
            let given = folder.to_str().ok_or("a store's path is not UTF-8")?;
            let made = Store::open(given, schema).and_then(|mut store| store.make(schema, None));
            made.map_err(|refusal| format!("the rows of {given} could not be made again: {refusal}"))?;
        }
        Ok(())
    }

    /// `sign`: a statement signed by hand with a key, and put through the door of each node named.
    fn sign(&mut self, call: &Value) -> Result<Rc<Row>, String> {
        let seed = member(call, "sign")?;
        let iss = self.iss_of(seed)?.to_string();
        let row = member(call, "row")?;
        let known = [
            "asserted_at",
            "cohort_scope",
            "dimension",
            "record",
            "spec",
            "score",
            "evidence_refs",
            "cites",
            "prev",
            "target",
        ];
        if let Value::Obj(members) = row {
            if let Some((name, _)) = members.iter().find(|(name, _)| !known.contains(&name.as_str())) {
                return Err(format!("a row signed by hand has no member {name}"));
            }
        }
        let text_of = |name: &str| {
            row.get(name).map(|v| v.as_str().map(str::to_string).ok_or(format!("{name} is no text"))).transpose()
        };
        let id_of = |name: &str| row.get(name).map(|named| self.id(named)).transpose();
        let evidence = |v: &Value| {
            v.as_str().and_then(hash_of).ok_or("a digest of evidence_refs is not 64 hex digits".to_string())
        };
        let evidence_refs = match row.get("evidence_refs") {
            Some(_) => Some(list(row, "evidence_refs")?.iter().map(evidence).collect::<Result<Vec<_>, String>>()?),
            None => None,
        };
        let cites = match row.get("cites") {
            Some(_) => {
                Some(list(row, "cites")?.iter().map(|named| self.id(named)).collect::<Result<Vec<_>, String>>()?)
            }
            None => None,
        };
        let members = Members {
            spec: text_of("spec")?,
            score: row.get("score").map(|n| parsed(n, "score")).transpose()?,
            record: text_of("record")?,
            dimension: text_of("dimension")?,
            asserted_at: row.get("asserted_at").map(|n| parsed(n, "asserted_at")).transpose()?,
            cohort_scope: text_of("cohort_scope")?,
            evidence_refs,
            cites,
            prev: id_of("prev")?,
            target: id_of("target")?,
        };
        let signed = Rc::new(sign(text(call, "type")?, text(call, "family")?, &iss, &members));
        // a loose key's record is put through each node's door before the statement, unless the script says no
        let with_key = flag(call, "known", true)? && !self.bound.contains(&number(seed)?);
        for name in list(call, "to")? {
            let node = self.node(name)?;
            if with_key {
                node.shelf.give_key(&iss);
            }
            node.shelf.put(&signed);
        }
        Ok(signed)
    }

    /// `carry`: every key record the first node holds, and then every row it says the second may receive, in the
    /// order each was first put through its door.
    fn carry(&mut self, call: &Value) -> Result<Vec<Id>, String> {
        let from = self.node(member(call, "carry")?)?;
        let keys: Vec<String> = from.shelf.keys().map(str::to_string).collect();
        let rows: Vec<Rc<Row>> = from.shelf.rows().to_vec();
        let to = self.node(member(call, "to")?)?;
        let receiver = to.iss.clone();
        for key in &keys {
            to.shelf.give_key(key);
        }
        // the first node's store is asked, for the second node's `iss`
        // a row is carried once in this carry: one carried before is carried again, and is pinned again
        let from = self.node(member(call, "carry")?)?;
        let carried: Vec<Rc<Row>> =
            rows.into_iter().filter(|row| from.shelf.may_receive(row, receiver.as_deref())).collect();
        let to = self.node(member(call, "to")?)?;
        for row in &carried {
            to.shelf.put(row);
        }
        Ok(carried.iter().map(|row| row.id).collect())
    }

    /// The three files of each node, by the node's name: each file's text, the home's own path written back as
    /// `{home}`, or null where the file is not there.
    fn files(&self) -> Result<Json, String> {
        let mut by_node = Vec::with_capacity(self.nodes.len());
        for node in &self.nodes {
            let home = node.home.to_str().ok_or("a home's path is not UTF-8")?;
            let mut members = Vec::with_capacity(NAMES.len());
            for name in NAMES {
                let at = node.home.join("study").join(name);
                let found = match std::fs::read(&at) {
                    Ok(bytes) => {
                        let text = String::from_utf8(bytes).map_err(|_| format!("{} is not UTF-8", at.display()))?;
                        Json::Text(text.replace(home, "{home}"))
                    }
                    Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => {
                        Json::Null
                    }
                    Err(e) => return Err(format!("{}: {e}", at.display())),
                };
                members.push((name.to_string(), found));
            }
            by_node.push((node.name.clone(), Json::Obj(members)));
        }
        Ok(Json::Obj(by_node))
    }

    /// One call, done, and its pin.
    fn call(&mut self, call: &Value) -> Result<Json, String> {
        let Value::Obj(members) = call else {
            return Err("a call is no object".to_string());
        };
        let what = members.first().map(|(name, _)| name.as_str()).unwrap_or_default();
        let mut signed: Vec<Signed> = Vec::new();
        let mut pin: Vec<(String, Json)> = Vec::new();
        match what {
            "start" => self.start(call)?,
            "round" => signed = self.round(call)?,
            "edit" => self.edit(call)?,
            "sign" => signed.push(Signed { row: self.sign(call)?, taken: true }),
            "put" => {
                let row = Rc::clone(self.row(member(call, "row")?)?);
                self.node(member(call, "put")?)?.shelf.put(&row);
            }
            "carry" => {
                let carried = self.carry(call)?;
                pin.push(("carried".to_string(), Json::List(carried.iter().map(|id| Json::text(&hex(id))).collect())));
            }
            "refresh" => {
                let node = self.node(member(call, "refresh")?)?;
                let Node { iss, home, shelf, module, .. } = node;
                let module = module.as_mut().ok_or("the module is not started on the node to refresh")?;
                module.held.bring_up_to_date(shelf);
                files::write(home, iss.as_deref(), module, false)?;
            }
            "read" => {
                let view = match text(call, "view")? {
                    "node" => View::Node,
                    "commons" => View::Commons,
                    word => return Err(format!("a view is node or commons, and not {word}")),
                };
                let node = self.node(member(call, "read")?)?;
                let written = Running::module(node)?.held.look(view).written();
                pin.push(("read".to_string(), Json::Text(written)));
            }
            "get" => {
                let mut target = String::new();
                for piece in list(call, "path")? {
                    match piece.as_str() {
                        Some(written) => target.push_str(written),
                        None => target.push_str(&hex(&self.id(member(piece, "row")?)?)),
                    }
                }
                let node = self.node(member(call, "get")?)?;
                let iss = node.iss.clone();
                let answered = routes::get(iss.as_deref(), Running::module(node)?, &target);
                pin.push(("status".to_string(), Json::Int(i128::from(answered.status))));
                pin.push(("type".to_string(), Json::text(answered.content_type())));
                pin.push(match &answered.body {
                    Body::Json(body) => ("body".to_string(), Json::text(body)),
                    Body::Row(id) => ("row".to_string(), Json::text(&hex(id))),
                    Body::Bytes(bytes) => ("body_hex".to_string(), Json::text(&hex(bytes))),
                });
            }
            other => return Err(format!("a call is not known: {other:?}")),
        }
        pin.push(("files".to_string(), self.files()?));
        let rows = signed.iter().map(|s| {
            Json::obj([
                ("id", Json::text(&hex(&s.row.id))),
                ("payload", Json::text(&hex(&s.row.bytes))),
                ("taken", Json::Bool(s.taken)),
            ])
        });
        pin.push(("signed".to_string(), Json::List(rows.collect())));
        self.signed.push(signed.into_iter().map(|s| s.row).collect());
        Ok(Json::Obj(pin))
    }
}

/// What a run counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    pub scripts: usize,
    pub calls: usize,
    /// The rows signed, by a round or by hand.
    pub rows: usize,
}

/// One script, run from its start: its nodes made, each call done, and the pins of the calls.
fn run_one(
    script: &Value,
    keys: &HashMap<String, String>,
    stores: &Path,
    schema: &Schema,
) -> Result<(Json, Counted), String> {
    let homes = Temporary::new()?;
    let iss_of = |seed: &Value| -> Result<String, String> {
        let seed = number(seed)?;
        keys.get(&seed).cloned().ok_or(format!("the key {seed} is not among the keys"))
    };
    let mut nodes: Vec<Node> = Vec::new();
    let mut owners: Vec<Option<String>> = Vec::new();
    let mut bound: HashSet<String> = HashSet::new();
    for (n, given) in list(script, "nodes")?.iter().enumerate() {
        let name = text(given, "name")?.to_string();
        if nodes.iter().any(|node| node.name == name) {
            return Err(format!("two nodes are named {name}"));
        }
        let key = member(given, "key")?;
        bound.insert(number(key)?);
        // a node whose signer has no ML-DSA-65 half has no `iss`
        let iss = flag(given, "composite", true)?.then(|| iss_of(key)).transpose()?;
        let owner = match member(given, "owner")? {
            Value::Null => None,
            seed => {
                bound.insert(number(seed)?);
                Some(iss_of(seed)?)
            }
        };
        let home = homes.0.join(format!("home-{n}"));
        match member(given, "home")? {
            Value::Null => std::fs::create_dir(&home).map_err(|e| format!("{}: {e}", home.display()))?,
            from => copy_folder(&under(stores, from.as_str().ok_or("a home is no text")?)?, &home)?,
        }
        if home.to_str().is_none_or(|path| path.chars().any(|c| c == '"' || c == '\\' || c.is_control())) {
            return Err(format!("the home {home:?} has a character that JSON writes with a backslash"));
        }
        nodes.push(Node { name, iss, home, shelf: Shelf::default(), module: None });
        owners.push(owner);
    }
    // When a script begins, each node holds its own key record and its owner's, and its own owner binding. It
    // holds those of every other node of the script too.
    let known: Vec<(Option<String>, Option<String>)> = nodes.iter().map(|node| node.iss.clone()).zip(owners).collect();
    for node in &mut nodes {
        for (iss, owner) in &known {
            for key in iss.iter().chain(owner) {
                node.shelf.give_key(key);
            }
            if let (Some(iss), Some(owner)) = (iss, owner) {
                node.shelf.bind(iss, owner);
            }
        }
    }

    let mut running = Running { keys, schema, nodes, bound, signed: Vec::new() };
    let name = text(script, "name")?;
    let mut pins = Vec::new();
    for (n, call) in list(script, "calls")?.iter().enumerate() {
        pins.push(running.call(call).map_err(|why| format!("{name}, call {n}: {why}"))?);
    }
    let counted = Counted { scripts: 1, calls: pins.len(), rows: running.signed.iter().map(Vec::len).sum() };
    Ok((Json::obj([("calls", Json::List(pins)), ("name", Json::text(name))]), counted))
}

/// Every script of the text of a `scripts.json`, run with the homes of the folder `stores`: the text of the pins,
/// one line, and what was counted.
pub fn run(scripts: &[u8], stores: &Path) -> Result<(String, Counted), String> {
    // 4.4: where the crate cannot make the format's own schema, the module refuses each store `study_store`. Here
    // the run ends instead: the schema is the crate's own, and an edit that makes a store's rows needs it too.
    let schema = Schema::format().map_err(|why| format!("the schema of ciris-study cannot be used: {why}"))?;
    let doc = read(scripts).ok_or("the scripts are not JSON")?;
    if doc.str_of("spec") != Some(PINS) {
        return Err(format!("the scripts are not {PINS}"));
    }
    let mut keys: HashMap<String, String> = HashMap::new();
    if let Some(Value::Obj(members)) = doc.get("keys") {
        for (seed, iss) in members {
            keys.insert(seed.clone(), iss.as_str().ok_or("a key's identity reference is no text")?.to_string());
        }
    }
    let mut names: HashSet<&str> = HashSet::new();
    let (mut pins, mut counted) = (Vec::new(), Counted::default());
    for script in list(&doc, "scripts")? {
        let name = text(script, "name")?;
        if !names.insert(name) {
            return Err(format!("two scripts are named {name}"));
        }
        let (pin, one) =
            run_one(script, &keys, stores, &schema).map_err(|why| format!("the script {name:?}: {why}"))?;
        pins.push(pin);
        counted = Counted {
            scripts: counted.scripts + one.scripts,
            calls: counted.calls + one.calls,
            rows: counted.rows + one.rows,
        };
    }
    Ok((line(&Json::obj([("scripts", Json::List(pins)), ("spec", Json::text(PINS))])), counted))
}
