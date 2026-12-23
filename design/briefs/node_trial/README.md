# The trial behind brief 2

One test file, run inside CIRISPersist on 2026-12-23, to see what a node already does with a row of a study family. It
is the measured part of the basis of [`../NODE.md`](../NODE.md). It is no part of a build and no gate reads it.

| file | what |
|---|---|
| `study_trial.rs` | the trial: 20 probes. Nothing is asserted. Every finding is a line that starts with `TRIAL` |
| `at_v63.4.0.txt` | the 240 lines one run printed at CIRISPersist `v63.4.0`: the first 13 probes, 2,000 rows in the cost probe |
| `at_v63.4.0_15649.txt` | the 6 lines of the cost probe alone at `v63.4.0`, with as many rows as the stores hold |
| `at_v63.4.1.txt` | the 274 lines one run printed at `v63.4.1`: all 17 probes, 2,000 rows in the two cost probes |
| `at_v63.4.1_15649.txt` | the 7 lines of the two cost probes alone at `v63.4.1`, with as many rows as the stores hold |
| `at_9832cee6.txt` | the 296 lines one run printed at CIRISPersist `9832cee6`, one commit after `v63.4.1`: all 19 probes |
| `at_v63.4.2.txt` | the 360 lines one run printed at `v63.4.2`: all 20 probes. The last 64 are `p20`'s |
| `vectors.py` | 50 lines of Python with no CIRIS code: it makes the six rows of `p17` again from the words of the brief's 4.2 as they stood before the mend of 2026-12-23, with the signer for a row's `sub` |
| `vectors_sub.py` | 98 lines of Python with no CIRIS code: it makes the 32 rows of `p20` again from the words of the brief's 4.2 as mended, with the record's id for a row's `sub` |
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

The file grew twice, each time at its end, and nothing above the new probes changed but the head comment.

- The run at `v63.4.0` was made with 13 probes.
- `p14`, `p15` and `p16` were added for `v63.4.1`. That file of 16 probes is in this repository's history at commit
  `c168a899`, with the 259 lines it printed.
- `p17` was added the same day, after an independent read of the brief found that nothing outside the brief held the
  bytes of a row that cites or follows. It prints the payload bytes and the row id of six rows whose every input is
  fixed. The whole file was then built again at `v63.4.1` and run twice, and the 274 lines kept are the first of those
  runs.
- `p18` and `p19` were added when the build began: how a gate can sign a `withdraws`, a `recants` and a `supersedes` by
  hand, and what a store lists of a row whose signer's key record it does not hold. They were run at `9832cee6` only,
  and their 22 lines are the last of that file.
- `p20` was added later the same day, after the build. CC 2.6.1.4 says a study row's `sub` is its record's id, and
  CC 2.6.1.1 that a `withdraws` or a `recants` has its target's `sub`. Every probe above gives a row its signer for a
  `sub`, as the brief then did. `p20` signs rows under the record's id, under the signer's name, under another
  record's id, under an empty text and under one of 130 bytes: plain rows, the rows of `p02`, `p04` and `p17` again,
  four ending rows, three `supersedes` and the store's own draft of a `withdraws`. It prints what the door answers and
  what the store then holds for each. Nothing above it changed but the head comment. The whole file was built at
  `v63.4.2` (`e43d5a782e6b9135dc3bbee946cfbdadaf2ba147`), in 4 m 06 s on what the earlier builds had left, and run once.
  `p20` was also run alone, twice. One character of the file was changed after those runs, and the file was not built
  again: the comment above `p20` gave the section of the sentence it quotes as CC 2.6.1.3, and it is CC 2.6.1.1.

The files with 15,649 rows are the same program run with `TRIAL_ROWS=15649` and the cost probes named after the
options: `p09` at `v63.4.0`, and `p09` and `p15` at `v63.4.1`, with the file of 16 probes. Each time, the store file was
93,106,176 bytes when the run ended, with a write-ahead log of 4,680,352 bytes beside it, read with `ls`.

## How far a run repeats

Each file was run twice at its release. Between two runs of one file, 25 lines differ: 5 in a time, and 20 only in the
id of a row or in a room's name: 5 lines of `p10` and 15 of `p13`, the two probes whose rows carry the clock. An owner
binding and a room each hold the instant they were made. Nothing else differs. The 15 lines of `p17` are the same in
both of its runs: a row's id is taken from what is signed and not from the signature.

Between the run kept at `v63.4.0` and the first 240 lines of the run kept at `v63.4.1`, the count is the same: 25 lines,
5 in a time and 20 only in such an id or name. So the thirteen probes read the same at both releases. Between the 259
lines of the file of 16 probes and the first 259 kept now, it is the same again.

By 09:20 UTC the same day CIRISServer's branch pinned CIRISPersist at `9832cee69316f9aa9a4b51216bab81a91e729517`, one
commit after `v63.4.1`, which its changelog calls 63.4.2: it changes how `ask::audience` reads a room, and says "no
change to the API". The file was built there and run, and the run kept is the one with all 19 probes. Against the run
kept at `v63.4.1`, 25 of its first 274 lines differ: 5 in a time, and the same 20 in an id or a room's name. So the
seventeen probes read the same there.

CIRISPersist's `v63.4.2` has the files of `9832cee6`: `git diff --stat` between the two printed nothing. Against the
run kept at `9832cee6`, 26 of the first 296 lines of the run at `v63.4.2` differ: 6 in a time, and the same 20 in an id
or a room's name. So the nineteen probes read the same there. The 64 lines of `p20` are the same in its two runs alone
and in the run of the whole file: every input of its rows is fixed, the clock included.

The times at 15,649 rows are one run at each release. Each of the 14 is higher at `v63.4.0`, by 5% to 27%. That is one
run on a shared machine and no finding.

## The brief's 4.2, held to the node

```
python3 -I design/briefs/node_trial/vectors.py design/briefs/node_trial/at_v63.4.1.txt
```

It writes each payload in CBOR and takes each row's id as the brief's 4.2 says, with code of its own and Python's
`hashlib`, and compares them with the lines `p17` printed. Run on 2026-12-23: 6 of 6, the payload's bytes and the row's
id each time. The six cover a row that names nothing, a score of −1, two digests, three cites in order, `also` with
`prev`, and `prev` alone. It does not check a signature, a placement other than `self`, or a comparison or a use.

That file holds the brief to the rows as they were signed before the mend: `sub` is the signer. For the rows as mended:

```
python3 -I design/briefs/node_trial/vectors_sub.py design/briefs/node_trial/at_v63.4.2.txt
```

Run on 2026-12-23: 32 of 32 row ids, and for the 14 rows whose payload `p20` printed, the payload's bytes too. The 32
are the six rows of `p17` under their records' ids, one payload under two `subs`, five rows under an odd `sub` (an
empty one, two of 130 bytes, another record's id, and one with a colon and a space), the rows of `p02` and `p04`
again, eight plain rows, and eight that end or replace one of those: four ending rows and three `supersedes` signed by
hand, and the store's own draft of a `withdraws`. A row's id is taken
over its `sub` with the rest, so one payload under two `subs` is two rows. It does not check a signature, a comparison
or a use.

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
- The store's own draft of a `supersedes` was not tried. `p18` and `p20` sign one by hand.
- A store that holds a study row to its `sub` was not at hand: at `v63.4.2` the door takes a study row under any `sub`
  (`p20`). What such a store would answer for the rows of `p20` is not known.
- A row's placement, and whether the store concludes it, were timed with the store in memory only.
