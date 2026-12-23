//! What is held, the two views, and the read: `design/briefs/NODE.md`, 4.6 and 4.7.
//!
//! The module keeps one entry for each row the node holds in the four families, in memory and nowhere else. A view
//! is a set of entries: every entry, or the entries in the commons. CIRISKernel's `study::read` is given the rows a
//! view presents and which of them are concluded there, and its answer is passed on as it is.

use crate::json::{self, Json};
use crate::persist::ask::audience::placement_of;
use crate::persist::ask::rows::{load_row, rows_by_family, Loaded};
use crate::persist::ask::seats::row_concluded;
use crate::persist::federation::edition2::names::RowId;
use crate::persist::federation::FederationDirectory;
use crate::persist::present::k5;
use crate::persist::present::k5::audience::{Audience, Placed, Placement};
use crate::persist::present::k5::study::Answer;
use crate::row::{Entry, FAMILIES};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

/// What a view answers for one signer, `dimension` and `record`.
pub type Answers = BTreeMap<(String, String, String), Answer<RowId>>;

/// The entries: one for each row the node holds in the four families.
#[derive(Clone, Default)]
pub struct Held {
    pub entries: BTreeMap<RowId, Arc<Entry>>,
    /// The ids the store lists that have no entry.
    pub unread: usize,
}

/// One entry, made with `load_row`: none where that gives anything but a row.
async fn make<D: FederationDirectory + ?Sized>(dir: &D, id: &RowId) -> Option<Entry> {
    let Ok(Loaded::Row(row)) = load_row(dir, id).await else {
        return None;
    };
    let mut entry = Entry::of_row(&row);
    entry.commons = matches!(placement_of(dir, id).await, Ok(Placed::Placed(Placement::Commons, Audience::Everyone)));
    entry.concluded = matches!(row_concluded(dir, id).await, Ok(true));
    Some(entry)
}

impl Held {
    /// Bring what is held up to date (4.6). Where a family cannot be listed, nothing is changed and the store's
    /// words are given back.
    pub async fn bring_up_to_date<D: FederationDirectory + ?Sized>(&mut self, dir: &D) -> Result<(), String> {
        let mut listed: BTreeSet<RowId> = BTreeSet::new();
        for family in FAMILIES {
            listed.extend(rows_by_family(dir, family).await.map_err(|e| e.to_string())?);
        }
        self.entries.retain(|id, _| listed.contains(id));
        let mut unread = 0;
        for id in &listed {
            if self.entries.contains_key(id) {
                continue;
            }
            match make(dir, id).await {
                Some(entry) => {
                    self.entries.insert(*id, Arc::new(entry));
                }
                None => unread += 1,
            }
        }
        self.unread = unread;
        let again: Vec<RowId> = self.entries.values().filter(|e| !e.concluded).map(|e| e.id).collect();
        for id in again {
            if matches!(row_concluded(dir, &id).await, Ok(true)) {
                if let Some(entry) = self.entries.get_mut(&id) {
                    Arc::make_mut(entry).concluded = true;
                }
            }
        }
        self.take_records();
        Ok(())
    }

    /// The entry of a row the node has just signed, made at once. Whether it was made.
    pub async fn make_now<D: FederationDirectory + ?Sized>(&mut self, dir: &D, id: &RowId) -> bool {
        match make(dir, id).await {
            Some(entry) => {
                self.entries.insert(*id, Arc::new(entry));
                self.take_records();
                true
            }
            None => false,
        }
    }

    /// The `record` of each ending row, taken anew: its payload's own, or that of the payload of the row it names
    /// under `target`, where that row has an entry.
    fn take_records(&mut self) {
        let mut changed: Vec<(RowId, Option<String>)> = vec![];
        for entry in self.entries.values().filter(|e| e.ends()) {
            let record = entry
                .own_record()
                .or_else(|| entry.target().and_then(|t| self.entries.get(t)).and_then(|target| target.own_record()));
            if record != entry.record {
                changed.push((entry.id, record));
            }
        }
        for (id, record) in changed {
            if let Some(entry) = self.entries.get_mut(&id) {
                Arc::make_mut(entry).record = record;
            }
        }
    }

    /// How many entries name a row that has no entry.
    pub fn names_no_entry(&self) -> usize {
        self.entries.values().filter(|e| e.names.iter().any(|n| !self.entries.contains_key(n))).count()
    }
}

/// Which entries a view is of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    /// Every entry.
    Node,
    /// The entries in the commons.
    Commons,
}

/// A view: its entries, those it presents, and those concluded in it.
pub struct Seen<'a> {
    pub entries: HashMap<RowId, &'a Arc<Entry>>,
    /// The rows for which the Kernel's door answers nothing.
    pub presented: HashSet<RowId>,
    /// The presented rows that are concluded in this view.
    pub concluded: HashSet<RowId>,
}

/// A view of what is held (4.6). A rule starts with no row concluded, and a row is added where the rule holds,
/// until none can be added.
pub fn see(held: &Held, view: View) -> Seen<'_> {
    let entries: HashMap<RowId, &Arc<Entry>> =
        held.entries.iter().filter(|(_, e)| view == View::Node || e.commons).map(|(id, e)| (*id, e)).collect();
    let presented: HashSet<RowId> = entries.values().filter(|e| e.presented()).map(|e| e.id).collect();
    let mut waits: HashMap<RowId, usize> = HashMap::new();
    let mut named_by: HashMap<RowId, Vec<RowId>> = HashMap::new();
    let mut ready: Vec<RowId> = vec![];
    for entry in entries.values().filter(|e| e.concluded && presented.contains(&e.id)) {
        // In the node's view a row waits for the rows it names that have an entry. In the commons view it waits for
        // every row it names, and one that has no entry there never comes.
        let mut on = 0;
        let mut never = false;
        for name in &entry.names {
            if entries.contains_key(name) {
                on += 1;
                named_by.entry(*name).or_default().push(entry.id);
            } else if view == View::Commons {
                never = true;
            }
        }
        if never {
            continue;
        }
        if on == 0 {
            ready.push(entry.id);
        } else {
            waits.insert(entry.id, on);
        }
    }
    let mut concluded: HashSet<RowId> = HashSet::new();
    while let Some(id) = ready.pop() {
        concluded.insert(id);
        for dependent in named_by.get(&id).map(Vec::as_slice).unwrap_or_default() {
            if let Some(n) = waits.get_mut(dependent) {
                *n -= 1;
                if *n == 0 {
                    waits.remove(dependent);
                    ready.push(*dependent);
                }
            }
        }
    }
    Seen { entries, presented, concluded }
}

/// The read of a view (4.7): the Kernel's `study::read` over the rows presented, with which of them are concluded.
pub fn read(seen: &Seen<'_>) -> Answers {
    let rows: Vec<&Entry> =
        seen.entries.values().filter(|e| seen.presented.contains(&e.id)).map(|e| e.as_ref()).collect();
    let graph = k5::graph::Graph::new(rows.iter().copied());
    let done: Vec<bool> = (0..graph.len()).map(|i| seen.concluded.contains(&graph.row(i).id)).collect();
    let concluded = k5::layers::Concluded::with(graph, Some(done));
    k5::study::read(&concluded).into_iter().map(|(key, study)| (key, study.answer)).collect()
}

/// The word for an answer, and its rows: the head, the row that ends the record, or the heads in bytewise order.
pub fn answer_of(answer: &Answer<RowId>) -> (&'static str, Vec<RowId>) {
    match answer {
        Answer::One(head) => ("one", vec![*head]),
        Answer::Ended(end) => ("ended", vec![*end]),
        Answer::NoAnswer(heads) => {
            let mut heads = heads.clone();
            heads.sort();
            ("no_answer", heads)
        }
    }
}

/// The four members every written answer has: `answer`, `dimension`, `record`, `rows`.
pub fn answer_members(dimension: &str, record: &str, answer: &Answer<RowId>) -> BTreeMap<String, Json> {
    let (word, rows) = answer_of(answer);
    let rows = rows.iter().map(|id| Json::text(json::hex(&id.0))).collect();
    BTreeMap::from([
        ("answer".to_owned(), Json::text(word)),
        ("dimension".to_owned(), Json::text(dimension)),
        ("record".to_owned(), Json::text(record)),
        ("rows".to_owned(), Json::List(rows)),
    ])
}

/// A read, written (4.7): one line for each answer, in the bytewise order of signer, then `dimension`, then
/// `record`.
pub fn written(answers: &Answers) -> String {
    let mut out = String::new();
    for ((signer, dimension, record), answer) in answers {
        let mut members = answer_members(dimension, record, answer);
        members.insert("signer".to_owned(), Json::text(signer.as_str()));
        out.push_str(&json::line(&Json::Obj(members)));
    }
    out
}
