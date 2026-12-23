//! What a node holds, and the two views of it.
//!
//! `design/briefs/NODE.md`, 4.6. A [`Shelf`] is a node's own store as far as the model goes: the four things 4.12
//! takes as given are its functions. [`Held`] is what the module keeps in memory: one entry for each row the store
//! gives in the four families. A view is a set of entries, and [`Held::look`] gives what is presented and concluded
//! in one, with the read of 4.7.

use crate::json::{line, Json};
use crate::kernel::{door, read, Answer, Key, StudyRow};
use crate::rows::{facts, Facts, Id, Role, Row, FAMILIES};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

/// The scopes that are the commons: `placement_of` answers the commons, for everyone, for a row at one of them (4.6).
pub const COMMONS: [&str; 3] = ["federation", "species", "biosphere"];

/// A node's store: the key records and owner bindings it holds, and the rows put through its door.
#[derive(Default)]
pub struct Shelf {
    /// The key records held, each by its `iss`.
    keys: HashSet<String>,
    /// The owner bindings held: a node's `iss`, and its owner's.
    owners: HashMap<String, String>,
    /// The rows given, in the order each was first put.
    rows: Vec<Rc<Row>>,
    at: HashMap<Id, usize>,
    /// The rows the store has concluded. A row once concluded stays so: nothing leaves a shelf.
    concluded: HashSet<Id>,
}

impl Shelf {
    /// A key record put through the door.
    pub fn give_key(&mut self, iss: &str) {
        self.keys.insert(iss.to_string());
    }

    /// An owner binding: the node with this `iss` is its owner's.
    pub fn bind(&mut self, node: &str, owner: &str) {
        self.owners.insert(node.to_string(), owner.to_string());
    }

    /// The key records held.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.keys.iter().map(String::as_str)
    }

    /// The owner of a node, as this store has it: `owner_of` of 4.4, step 2.
    pub fn owner_of(&self, iss: &str) -> Option<&str> {
        self.owners.get(iss).map(String::as_str)
    }

    /// A statement put through the door. The door takes every row the module signs and every row a script signs by
    /// hand: the first thing 4.12 takes as given. A row put a second time changes nothing.
    pub fn put(&mut self, row: &Rc<Row>) {
        if !self.at.contains_key(&row.id) {
            self.at.insert(row.id, self.rows.len());
            self.rows.push(Rc::clone(row));
        }
    }

    /// Every row given, in the order each was first put.
    pub fn rows(&self) -> &[Rc<Row>] {
        &self.rows
    }

    /// The rows the store lists in the four families: it lists a row it was given.
    pub fn listed(&self) -> impl Iterator<Item = &Rc<Row>> {
        self.rows.iter().filter(|row| FAMILIES.contains(&row.family.as_str()))
    }

    /// A row as the store gives it: once it holds the key record of the row's signer. The second thing taken as
    /// given.
    pub fn load(&self, id: &Id) -> Option<&Rc<Row>> {
        self.at.get(id).map(|n| &self.rows[*n]).filter(|row| self.keys.contains(&row.signer))
    }

    /// Whether the store concludes a row: it gives it as a row, and holds and concludes every row the row names.
    /// The third thing taken as given.
    pub fn concludes(&mut self, id: &Id) -> bool {
        let mut asked = HashSet::new();
        self.concludes_within(id, &mut asked)
    }

    fn concludes_within(&mut self, id: &Id, asked: &mut HashSet<Id>) -> bool {
        if self.concluded.contains(id) {
            return true;
        }
        // an id is a digest of what the row names, so no row names itself through others; one asked twice is not
        // concluded
        if !asked.insert(*id) {
            return false;
        }
        let Some(row) = self.load(id).cloned() else {
            return false;
        };
        let all = row.names.iter().all(|(_, named)| self.concludes_within(named, asked));
        if all {
            self.concluded.insert(*id);
        }
        all
    }

    /// Whether a row is in the commons: its `cohort_scope` is `federation`, `species` or `biosphere` (4.6, 4.12). The
    /// fourth thing taken as given.
    pub fn in_commons(row: &Row) -> bool {
        row.text_of("cohort_scope").is_some_and(|scope| COMMONS.contains(&scope))
    }

    /// Whether a node may receive a row: any node where the row is in the commons, and otherwise the signer and a
    /// node of the signer's owner. A node of an owner is one this store holds a binding for.
    pub fn may_receive(&self, row: &Row, receiver: Option<&str>) -> bool {
        if Shelf::in_commons(row) {
            return true;
        }
        // CHOICE: 4.12 gives the three scopes of the commons, and `self`. A row at any other scope is taken as one
        // at `self`: its signer and a node of the signer's owner may receive it. The other reading gives it to the
        // signer alone. No script signs a row at any other scope (4.12), and the door takes none with no scope (4.6).
        let Some(receiver) = receiver else {
            return false;
        };
        let owner = self.owner_of(&row.signer);
        receiver == row.signer || (owner.is_some() && owner == self.owner_of(receiver))
    }
}

/// One held row, as the module keeps it.
#[derive(Clone, Debug)]
pub struct Entry {
    pub row: Rc<Row>,
    pub facts: Facts,
    /// The payload's `record`, or for a `recants` or a `withdraws` that has none, the one of the row it names under
    /// `target`. That one is taken anew each time what is held is brought up to date.
    pub record: Option<String>,
    /// Asked once, when the entry is made.
    pub in_commons: bool,
    /// Whether the store concludes the row. Asked again each time, until it is true.
    pub concluded: bool,
}

/// Which entries a view is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    /// Every entry.
    Node,
    /// The entries in the commons.
    Commons,
}

/// A view, looked at: the rows presented, those concluded, and the read.
pub struct Looked {
    /// The rows for which the Kernel's door answers nothing.
    pub presented: HashSet<Id>,
    pub concluded: HashSet<Id>,
    /// What the read answers for each signer, `dimension` and `record` (4.7).
    pub answers: BTreeMap<Key, Answer<Id>>,
}

/// One answer as 4.7 writes it, without its signer: `answer`, `dimension`, `record` and `rows`.
pub fn answer_members(key: &Key, answer: &Answer<Id>) -> Vec<(String, Json)> {
    let ids = |ids: &[Id]| Json::List(ids.iter().map(|id| Json::text(&crate::hash::hex(id))).collect());
    let (word, rows) = match answer {
        Answer::One(id) => ("one", ids(&[*id])),
        Answer::Ended(id) => ("ended", ids(&[*id])),
        Answer::NoAnswer(heads) => ("no_answer", ids(heads)),
    };
    vec![
        ("answer".to_string(), Json::text(word)),
        ("dimension".to_string(), Json::text(&key.1)),
        ("record".to_string(), Json::text(&key.2)),
        ("rows".to_string(), rows),
    ]
}

impl Looked {
    /// A read, written: one line for each answer, in the bytewise order of signer, then `dimension`, then `record`.
    pub fn written(&self) -> String {
        let mut text = String::new();
        for (key, answer) in &self.answers {
            let mut members = answer_members(key, answer);
            members.push(("signer".to_string(), Json::text(&key.0)));
            text.push_str(&line(&Json::Obj(members)));
        }
        text
    }

    /// Whether a row is presented and concluded in the view.
    pub fn settled(&self, id: &Id) -> bool {
        self.presented.contains(id) && self.concluded.contains(id)
    }
}

/// What the module keeps of the rows the node holds.
#[derive(Default)]
pub struct Held {
    entries: BTreeMap<Id, Entry>,
    /// The ids listed that have no entry.
    unread: usize,
    /// Whether what is held has been brought up to date at least once.
    ready: bool,
}

impl Held {
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.values()
    }

    pub fn entry(&self, id: &Id) -> Option<&Entry> {
        self.entries.get(id)
    }

    pub fn unread(&self) -> usize {
        self.unread
    }

    pub fn ready(&self) -> bool {
        self.ready
    }

    /// The count of entries that name a row that has no entry.
    pub fn names_no_entry(&self) -> usize {
        let lacks = |e: &&Entry| e.row.names.iter().any(|(_, named)| !self.entries.contains_key(named));
        self.entries.values().filter(lacks).count()
    }

    /// The `record` of an entry's row: the table of 4.6.
    fn record_of(&self, row: &Row, facts: &Facts) -> Option<String> {
        if let Some(record) = row.text_of("record") {
            return Some(record.to_string());
        }
        if !facts.act.is_some_and(|act| act.ends()) {
            return None;
        }
        let target = self.entries.get(row.named(Role::Target).next()?)?;
        target.row.text_of("record").map(str::to_string)
    }

    fn make(&self, row: &Rc<Row>) -> Entry {
        let facts = facts(row);
        let record = self.record_of(row, &facts);
        Entry { row: Rc::clone(row), facts, record, in_commons: Shelf::in_commons(row), concluded: false }
    }

    /// What is held, brought up to date: the rows of the four families listed; an entry dropped where its id is no
    /// longer listed; an entry made for each id listed that has none; whether the store concludes a row asked again
    /// of each entry for which it has not yet answered true; and the `record` of each ending row taken anew.
    pub fn bring_up_to_date(&mut self, shelf: &mut Shelf) {
        let listed: HashSet<Id> = shelf.listed().map(|row| row.id).collect();
        self.entries.retain(|id, _| listed.contains(id));
        self.unread = 0;
        let lacking: Vec<Id> = shelf.listed().map(|row| row.id).filter(|id| !self.entries.contains_key(id)).collect();
        for id in lacking {
            // a row whose signer's key record the store does not hold is not given as a row: it has no entry, is
            // counted, and is tried again the next time
            match shelf.load(&id) {
                Some(row) => {
                    let entry = self.make(row);
                    self.entries.insert(id, entry);
                }
                None => self.unread += 1,
            }
        }
        for entry in self.entries.values_mut() {
            if !entry.concluded {
                entry.concluded = shelf.concludes(&entry.row.id);
            }
        }
        let ending: Vec<Id> =
            self.entries.values().filter(|e| e.facts.act.is_some_and(|a| a.ends())).map(|e| e.row.id).collect();
        for id in ending {
            let anew = self.record_of(&self.entries[&id].row, &self.entries[&id].facts);
            if let Some(entry) = self.entries.get_mut(&id) {
                entry.record = anew;
            }
        }
        self.ready = true;
    }

    /// The entry of a row the module has just signed and put, made at once (4.4, step 5 of a pass).
    pub fn make_at_once(&mut self, shelf: &mut Shelf, row: &Rc<Row>) {
        if shelf.load(&row.id).is_some() && FAMILIES.contains(&row.family.as_str()) {
            // 4.6: the store is asked whether it concludes the row when the entry is made, in step 5 of a pass too.
            let mut entry = self.make(row);
            entry.concluded = shelf.concludes(&row.id);
            self.entries.insert(row.id, entry);
        }
    }

    /// A view, looked at.
    ///
    /// In the node's view a presented row is concluded where the store concludes it and every row it names that has
    /// an entry is presented and concluded there. In the commons view every row it names has to have an entry in
    /// the view, presented and concluded there. Each rule starts with no row concluded, and a row is added where the
    /// rule holds, until none can be added.
    pub fn look(&self, view: View) -> Looked {
        let within = |e: &Entry| view == View::Node || e.in_commons;
        let members: Vec<&Entry> = self.entries.values().filter(|e| within(e)).collect();
        let presented: HashSet<Id> = members
            .iter()
            .filter(|e| door(&e.facts.for_door(e.record.as_deref())).is_none())
            .map(|e| e.row.id)
            .collect();

        // how many rows each row still waits on, and which rows wait on each
        let mut waits: HashMap<Id, usize> = HashMap::new();
        let mut waited_on_by: HashMap<Id, Vec<Id>> = HashMap::new();
        let mut free: Vec<Id> = Vec::new();
        for e in members.iter().filter(|e| e.concluded && presented.contains(&e.row.id)) {
            let mut names: Vec<Id> = e.row.names.iter().map(|(_, named)| *named).collect();
            names.sort_unstable();
            names.dedup();
            let has_entry = |named: &Id| self.entries.get(named).is_some_and(within);
            if view == View::Commons && !names.iter().all(has_entry) {
                continue;
            }
            names.retain(has_entry);
            match names.len() {
                0 => free.push(e.row.id),
                n => {
                    waits.insert(e.row.id, n);
                    for named in names {
                        waited_on_by.entry(named).or_default().push(e.row.id);
                    }
                }
            }
        }
        let mut concluded: HashSet<Id> = HashSet::new();
        while let Some(id) = free.pop() {
            concluded.insert(id);
            for waiting in waited_on_by.get(&id).map(Vec::as_slice).unwrap_or_default() {
                if let Some(left) = waits.get_mut(waiting) {
                    *left -= 1;
                    if *left == 0 {
                        free.push(*waiting);
                    }
                }
            }
        }

        let rows: Vec<StudyRow<Id>> = members
            .iter()
            .filter(|e| presented.contains(&e.row.id))
            .filter_map(|e| {
                Some(StudyRow {
                    id: e.row.id,
                    signer: e.row.signer.clone(),
                    dimension: e.facts.dimension.clone(),
                    record: e.record.clone()?,
                    act: e.facts.act?,
                    names: e.row.names.iter().map(|(_, named)| *named).collect(),
                })
            })
            .collect();
        let answers = read(&rows, &concluded);
        Looked { presented, concluded, answers }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows::{sign, Members};

    const A: &str = "node-a";
    const OTHER: &str = "someone";

    fn plain(signer: &str, record: &str, scope: &str, m: Members) -> Rc<Row> {
        let m = Members {
            spec: Some("ciris/study/0".into()),
            score: Some(1_000_000),
            record: Some(record.into()),
            dimension: Some("study:statement:v1".into()),
            asserted_at: Some(1),
            cohort_scope: Some(scope.into()),
            evidence_refs: Some(vec![[7; 32]]),
            ..m
        };
        Rc::new(sign("scores", "study:statement", signer, &m))
    }

    fn key(signer: &str, record: &str) -> Key {
        (signer.to_string(), "study:statement:v1".to_string(), record.to_string())
    }

    #[test]
    fn a_row_is_read_once_its_signers_key_is_held() {
        let (mut shelf, mut held) = (Shelf::default(), Held::default());
        assert!(!held.ready());
        let row = plain(OTHER, "r", "self", Members::default());
        shelf.put(&row);
        held.bring_up_to_date(&mut shelf);
        assert!(held.ready());
        assert_eq!((held.entries().count(), held.unread()), (0, 1));
        shelf.give_key(OTHER);
        held.bring_up_to_date(&mut shelf);
        assert_eq!((held.entries().count(), held.unread()), (1, 0));
        assert_eq!(held.look(View::Node).answers.get(&key(OTHER, "r")), Some(&Answer::One(row.id)));
        assert!(held.look(View::Commons).answers.is_empty());
    }

    #[test]
    fn a_row_waits_on_the_rows_it_names() {
        let (mut shelf, mut held) = (Shelf::default(), Held::default());
        shelf.give_key(A);
        let first = plain(A, "r", "self", Members::default());
        let second =
            plain(A, "r", "self", Members { prev: Some(first.id), asserted_at: Some(2), ..Members::default() });
        shelf.put(&second);
        held.bring_up_to_date(&mut shelf);
        let looked = held.look(View::Node);
        assert!(looked.presented.contains(&second.id) && !looked.concluded.contains(&second.id));
        assert!(looked.answers.is_empty());
        assert_eq!(held.names_no_entry(), 1);
        shelf.put(&first);
        held.bring_up_to_date(&mut shelf);
        assert_eq!(held.look(View::Node).answers.get(&key(A, "r")), Some(&Answer::One(second.id)));
        assert_eq!(held.names_no_entry(), 0);
    }

    #[test]
    fn the_commons_view_asks_for_an_entry_of_every_row_named() {
        let (mut shelf, mut held) = (Shelf::default(), Held::default());
        shelf.give_key(A);
        let own = plain(A, "kept", "self", Members::default());
        let wide = plain(A, "wide", "federation", Members { cites: Some(vec![own.id]), ..Members::default() });
        let alone = plain(A, "alone", "federation", Members::default());
        for row in [&own, &wide, &alone] {
            shelf.put(row);
        }
        held.bring_up_to_date(&mut shelf);
        let node = held.look(View::Node);
        assert_eq!(node.answers.len(), 3);
        let commons = held.look(View::Commons);
        assert!(commons.presented.contains(&wide.id) && !commons.concluded.contains(&wide.id));
        assert_eq!(commons.answers.keys().collect::<Vec<_>>(), [&key(A, "alone")]);
        assert_eq!(commons.written().lines().count(), 1);
    }

    #[test]
    fn an_ending_row_takes_its_record_from_its_target() {
        let (mut shelf, mut held) = (Shelf::default(), Held::default());
        shelf.give_key(A);
        let first = plain(A, "r", "self", Members::default());
        let ends = Members { target: Some(first.id), cohort_scope: Some("self".into()), ..Members::default() };
        let end = Rc::new(sign("withdraws", "study:statement", A, &ends));
        shelf.put(&end);
        held.bring_up_to_date(&mut shelf);
        assert_eq!(held.entry(&end.id).and_then(|e| e.record.clone()), None);
        assert!(held.look(View::Node).presented.is_empty());
        shelf.put(&first);
        held.bring_up_to_date(&mut shelf);
        assert_eq!(held.entry(&end.id).and_then(|e| e.record.clone()), Some("r".to_string()));
        assert_eq!(held.look(View::Node).answers.get(&key(A, "r")), Some(&Answer::Ended(end.id)));
    }

    #[test]
    fn who_may_receive_a_row() {
        let mut shelf = Shelf::default();
        shelf.bind("a", "owner");
        shelf.bind("b", "owner");
        shelf.bind("c", "another");
        let kept = plain("a", "r", "self", Members::default());
        let wide = plain("a", "r", "federation", Members::default());
        let loose = plain("loose", "r", "self", Members::default());
        assert!(shelf.may_receive(&kept, Some("a")) && shelf.may_receive(&kept, Some("b")));
        assert!(!shelf.may_receive(&kept, Some("c")) && !shelf.may_receive(&kept, None));
        assert!(shelf.may_receive(&wide, Some("c")) && shelf.may_receive(&wide, None));
        assert!(shelf.may_receive(&loose, Some("loose")) && !shelf.may_receive(&loose, Some("a")));
        // the commons is three scopes, and a stranger's node may receive a row at any of them
        for scope in ["federation", "species", "biosphere"] {
            let row = plain("loose", "r", scope, Members::default());
            assert!(Shelf::in_commons(&row) && shelf.may_receive(&row, Some("c")), "{scope}");
        }
        assert!(!Shelf::in_commons(&kept) && !Shelf::in_commons(&loose));
    }
}
