# The trial behind brief 2

One test file, run inside CIRISPersist on 2026-12-23, to see what a node already does with a row of a study family. It
is the measured part of the basis of [`../NODE.md`](../NODE.md). It is no part of a build and no gate reads it.

| file | what |
|---|---|
| `study_trial.rs` | the trial: 16 probes. Nothing is asserted. Every finding is a line that starts with `TRIAL` |
| `at_v63.4.0.txt` | the 240 lines one run printed at CIRISPersist `v63.4.0`: the first 13 probes, 2,000 rows in the cost probe |
| `at_v63.4.0_15649.txt` | the 6 lines of the cost probe alone at `v63.4.0`, with as many rows as the stores hold |
| `at_v63.4.1.txt` | the 259 lines one run printed at `v63.4.1`: all 16 probes, 2,000 rows in the two cost probes |
| `at_v63.4.1_15649.txt` | the 7 lines of the two cost probes alone at `v63.4.1`, with as many rows as the stores hold |
| `seam.rs` | 74 lines that were compiled and never run: a crate outside CIRISServer that implements its `Adapter` |

## How it was run

In a checkout of CIRISAI/CIRISPersist with the file put into its `tests/` folder, first at the tag `v63.4.0`
(`9467cc9693ec4200bb3529502bb8be0f8d529335`) and then at `v63.4.1` (`897501516124f22477aac90ba522c19b98736b8e`), which
was released the same day:

```
cargo test --locked --release --features sqlite --test study_trial --no-run
TRIAL_ROWS=2000 TRIAL_DIR=FOLDER target/release/deps/study_trial-HASH --nocapture --test-threads=1
```

`TRIAL_DIR` is where the cost probe makes its store file. Rust 1.97.0, on Linux, on a shared machine with 4 cores whose
load was not measured. The release build took 10 m 54 s the first time, and 8 m 17 s more at the second tag.

The lines kept are every part of the output from `TRIAL` to the end of its line. The test harness puts the first line of
each probe after the probe's name, on one line.

The run at `v63.4.0` was made with this file as it was before three probes were added. The text of `p01` to `p13`, and
of everything they call, is the same in both, byte for byte: the head comment grew by a line, and `p14`, `p15` and `p16`
were added at the end.

The files with 15,649 rows are the same program run with `TRIAL_ROWS=15649` and the cost probes named after the
options: `p09` at `v63.4.0`, `p09` and `p15` at `v63.4.1`. Each time, the store file was 93,106,176 bytes when the run
ended, with a write-ahead log of 4,680,352 bytes beside it, read with `ls`.

## How far a run repeats

Each was run twice at its release. Between the two runs, 25 lines differ: 5 in a time, and 20 only in the id of a row
or in a room's name: 5 lines of `p10` and 15 of `p13`, the two probes whose rows carry the clock. An owner binding and a
room each hold the instant they were made. Nothing else differs.

Between the run kept at `v63.4.0` and the first 240 lines of the run kept at `v63.4.1`, the count is the same: 25 lines,
5 in a time and 20 only in such an id or name. So the thirteen probes read the same at both releases.

The times at 15,649 rows are one run at each release. Each of the 14 is higher at `v63.4.0`, by 5% to 27%. That is one
run on a shared machine and no finding.

## The seam

`seam.rs` was the `src/lib.rs` of a crate of its own, with these dependencies: `ciris-server` by path, from a checkout of
CIRISAI/CIRISServer's branch `next/0.7.7`; `ciris-verify-core` from CIRISAI/CIRISVerify at the tag `v26.1.0`, as that
server pins it; `async-trait` 0.1, `anyhow` 1, `axum` 0.8 and `tokio` 1. CIRISServer's own `Cargo.lock` was copied
beside it. It was built twice, and each build ended with no error:

- against `b43c402650e34995efa6a53030dcc73ede8a7ae7`, which pins CIRISPersist `v63.4.0`;
- against `81369eacad07fe54906f7fbe03c4b7aee410b703`, the head later the same day, which pins CIRISPersist at
  `93404db9fabc07c4da838032488525d4dc19c588`, a commit whose files are those of `v63.4.1`. Nothing under the server's
  `src/` differs between the two commits.

It shows that a module outside the server can name the adapter's types, take the node's key as the server's own code
does, draft, sign and put a row, and reach CIRISPersist's reads and CIRISKernel's study types through
`ciris_server::ciris_persist`.

Building CIRISServer needs the system's `libudev` headers, `libudev-dev` on Ubuntu. Its library took 10 m 56 s to build
the first time, and the second build 9 m 38 s. The build folder held 17 GB.

## What is in it that is not CIRISStudy's

CIRISPersist is public, and its licence is this repository's, AGPL-3.0-or-later. It was read at the tags above.

- The helper `party` follows CIRISPersist's `tests/ask_scoring.rs` and `tests/ask_claims.rs`: how a test key and its key
  record are made.
- The room of `p13` follows its `tests/blobs_gather_rooms.rs`: the founding, the second voice and the file row.
- Everything else calls CIRISPersist's public functions, and CIRISKernel's through `ciris_persist::present::k5`.

## Its keys

Every key is made from fixed bytes written in the file, by CIRISPersist's software signer. They are test keys. They
guard nothing and are on no node.

## What it does not show

- Nothing moved over a link. Where a row is said to reach another store, the trial put the signed statement there
  itself.
- No CIRISServer ran. The trial calls the engine a server holds, and `seam.rs` was compiled and never run.
- The store was SQLite, in memory or in one file. PostgreSQL was not tried.
- A private room was not tried, nor a row signed in a room by a node's key.
- `supersedes` was not tried.
- A row's placement, and whether the store concludes it, were timed with the store in memory only.
