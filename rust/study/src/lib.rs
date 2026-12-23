//! Study's checker and store, in Rust.
//!
//! This does what `format/study.py check` and `harness/store.py` do, and its output is theirs to the
//! byte. The brief it is built to is `design/briefs/ROWS.md`, and each module names the part it follows:
//!
//! - [`json`]: reading a file as one JSON value, and writing a row (4.2, 4.9);
//! - [`schema`]: whether a value fits the format's schema (4.3);
//! - [`check`]: a folder's records, the rules, and the answer for each record (4.4 to 4.7);
//! - [`store`]: a store of records and the row each becomes (4.8).
//!
//! A row says its signer ran these checks on a record. It never says that the record is true.

pub mod check;
pub mod json;
pub mod schema;
pub mod store;

/// Why a command stops before it writes anything: the one line it prints to standard error.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Refusal(pub String);

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
