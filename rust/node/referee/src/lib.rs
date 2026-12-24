//! The referee of brief 2 and of brief 3: a node that signs a store's rows, and the program that gathers the files
//! its records name, each modelled in structures of its own.
//!
//! The briefs are `design/briefs/NODE.md`, whose part 4.12 says what this crate is, and `design/briefs/WORDS.md`,
//! whose part 4.10 says what it grew into. It depends on `ciris-study` and on `sha2`. Nothing of CIRISServer,
//! CIRISPersist, CIRISVerify or CIRISKernel is under it: it writes CBOR and JSON and takes a row's id with code of
//! its own, and it is written from the briefs' words. Each module names the part it follows. For brief 2:
//!
//! - [`hash`]: SHA-256 and hex;
//! - [`cbor`]: the encoding of a payload (4.2);
//! - [`json`]: the writer (4.1);
//! - [`rows`]: a row's payload, its id and its facts (4.2, 4.6);
//! - [`kernel`]: the Kernel's door of a row and its read, from words (4.6, 4.7);
//! - [`config`]: the configuration (4.3);
//! - [`bytes`]: the bytes a digest names (4.5);
//! - [`held`]: a node's store as the model has one, what the module holds, and the two views (4.6);
//! - [`node`]: a node, and the module started on it;
//! - [`round`]: a round and a pass (4.4), with the refusals of 4.10;
//! - [`files`]: the files written (4.9): three, and the fourth of brief 3;
//! - [`routes`]: every route's answer (4.8);
//! - [`script`]: the scripts run, and the pins (4.11, and `rust/node/pins/PINS_SHAPE.md`).
//!
//! And for brief 3, by its own part numbers:
//!
//! - [`words`]: the node's own check of the records its head rows name, and `words.jsonl` (4.7, 4.8);
//! - [`sources`]: the git sources of the cases, made from their description with git's plumbing, and read (4.9);
//! - [`program`]: the cases of the program `study-words`, and their pins (4.2 to 4.6, and
//!   `rust/node/pins-words/PINS_SHAPE.md`). The program is not run and nothing of it is read.
//!
//! The model of the node takes four things as given (NODE.md, 4.12): a door takes every row a module or a script
//! signs; a store lists a row it was given, and gives it as a row once it holds the key record of its signer; a store
//! concludes a row where it gives it as a row and holds and concludes every row the row names; and a row is in the
//! commons where its `cohort_scope` is `federation`, `species` or `biosphere`, where any node may receive it, and a
//! row at `self` may be received by its signer and by a node of the signer's owner. What the door refuses (4.6) is not
//! modelled: no script signs such a row.
//!
//! What brief 3 adds asks `ciris-study` for what that brief says one crate reads for everyone (WORDS.md, 4.10). For
//! `words.jsonl`: a store's `files`, whether a record fits the schema, and the rules a record fails alone. For the
//! program: a store opened and what makes it refused, its `files`, and the files a record references. So the pins are
//! no second reading of those. The model of the program runs `git` as a program, to make the sources and to read an
//! object of one by its id, and it answers what a place gives from the objects themselves.

pub mod bytes;
pub mod cbor;
pub mod config;
pub mod files;
pub mod hash;
pub mod held;
pub mod json;
pub mod kernel;
pub mod node;
pub mod program;
pub mod round;
pub mod routes;
pub mod rows;
pub mod script;
pub mod sources;
pub mod words;
