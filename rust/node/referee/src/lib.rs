//! The referee of brief 2: a node that signs a store's rows, modelled in structures of its own.
//!
//! The brief is `design/briefs/NODE.md`, and its part 4.12 says what this crate is. It depends on `ciris-study`, for
//! a store's lines, and on `sha2`. Nothing of CIRISServer, CIRISPersist, CIRISVerify or CIRISKernel is under it: it
//! writes CBOR and JSON and takes a row's id with code of its own, and it is written from the brief's words. Each
//! module names the part it follows:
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
//! - [`files`]: the three files written (4.9);
//! - [`routes`]: every route's answer (4.8);
//! - [`script`]: the scripts run, and the pins (4.11, and `rust/node/pins/PINS_SHAPE.md`).
//!
//! The model takes four things as given (4.12): a door takes every row a module or a script signs; a store lists a
//! row it was given, and gives it as a row once it holds the key record of its signer; a store concludes a row where
//! it gives it as a row and holds and concludes every row the row names; and a row is in the commons where its
//! `cohort_scope` is `federation`, `species` or `biosphere`, where any node may receive it, and a row at `self` may
//! be received by its signer and by a node of the signer's owner. What the door refuses (4.6) is not modelled: no
//! script signs such a row.

pub mod bytes;
pub mod cbor;
pub mod config;
pub mod files;
pub mod hash;
pub mod held;
pub mod json;
pub mod kernel;
pub mod node;
pub mod round;
pub mod routes;
pub mod rows;
pub mod script;
