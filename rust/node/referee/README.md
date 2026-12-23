# The referee

`design/briefs/NODE.md`, 4.12. This crate is a model of a node that signs the rows of Study's stores, written from the
brief's words a second time and apart from the module. It runs the scripts of `rust/node/pins/scripts.json` on that
model and writes the pins: every value after every call. The gate holds the node to them.

It depends on `ciris-study`, for a store's lines, and on `sha2`. Nothing of CIRISServer, CIRISPersist, CIRISVerify or
CIRISKernel is under it. It writes CBOR and JSON, takes a row's id, and has the Kernel's door and its read, in code of
its own. It makes no signature: a pin holds a row's id and its payload, and not its statement.

A row's `sub` is its record's id, as the brief has it since the mend of 2026-12-23 (4.14). A row the model signs for a
line has the line's `record` for its `sub`. A row a script signs by hand has the `sub` its call gives, or the `record`
of its `row` where the call gives none. A held row's `sub` is one of its facts: a plain row or a `supersedes` is read
only where its `sub` is its payload's `record`, and the `record` of a `recants` or a `withdraws` is its own `sub`.
Nothing is taken from the row an ending row names.

## What is in it

| file | what it is | brief |
|---|---|---|
| `src/cbor.rs`, `src/hash.rs` | the six forms of CBOR a payload uses, and SHA-256 | 4.2 |
| `src/json.rs` | the one rule JSON is written by | 4.1 |
| `src/rows.rs` | a row's payload, its `sub` and its id, and the facts of a held row | 4.2, 4.6 |
| `src/kernel.rs` | the Kernel's door of a row, and its read | 4.6, 4.7 |
| `src/config.rs` | `study/stores.json` and its eight refusals | 4.3 |
| `src/bytes.rs` | the bytes a digest names | 4.5 |
| `src/held.rs` | a node's store, what the module holds of it, and the two views | 4.6, 4.12 |
| `src/round.rs` | a round and a pass, with the gate's door rules, its stop flag and lines handed to a round | 4.4, 4.10 |
| `src/files.rs` | `report.json`, `records.jsonl` and `wanted.jsonl` | 4.9 |
| `src/routes.rs` | what each `GET` under `/study/v1/` is answered | 4.8 |
| `src/script.rs` | the calls of a script, and the pin of each | 4.11, `PINS_SHAPE.md` |
| `src/main.rs` | the two commands | `PINS_SHAPE.md` |

## Running it

The crate is a member of the workspace of `rust/node`, and it builds without the rest of it: `cargo tree -p
study-node-referee` names what is under it. From `rust/node`:

```
cargo build --release -p study-node-referee
target/release/referee pins
target/release/referee pins --to OUT
target/release/referee run SCRIPTS --stores DIR --to FILE
```

- `referee pins [--pins DIR] [--to OUT]` runs the scripts of `DIR/scripts.json` with the homes of `DIR/stores`, and
  writes `cases.json` and `pins.sha256` in DIR, or in OUT where it is given. DIR is `rust/node/pins` of the checkout
  the program was built in, unless it is given. `pins.sha256` has the SHA-256 of every other file under DIR, as
  `sha256sum` writes them, in the bytewise order of their paths. With `--to`, nothing in DIR changes.
- `referee run SCRIPTS --stores DIR --to FILE` runs the scripts of any such file with the homes of DIR, and writes
  their pins to FILE.

Each prints what it counted and the SHA-256 of what it wrote. It ends with 0, with 1 where the work could not be done,
and with 2 where it was not asked as above. Two runs write the same bytes.

A node's home is a new folder under the system's temporary folder (`TMPDIR`). The script's home is copied into it, a
link followed, and every edit is made there. The folder is removed when its script ends. Nothing under `stores/` is
changed.

## What the model takes as given

The four things 4.12 lists, and no more: the door takes every row; a store lists a row it was given, and gives it as
a row once it holds the key record of its signer; a store concludes a row where it gives it and holds and concludes
every row the row names; and a row is in the commons where its `cohort_scope` is `federation`, `species` or
`biosphere`, which any node may receive, while a row at `self` may be received by its signer and by a node of the
signer's owner.

So the model is not CIRISPersist. What the node's door refuses (4.6) is not modelled: a script that signs such a row
by hand is in error, and the model takes the row all the same. The model's store asks nothing of a row's `sub`, as
CIRISPersist asks nothing of a study row's at `v63.4.2` (p20): it holds a row under the `sub` it was signed with, and
concludes it whatever that is. Where a node and a pin differ, either can be the one that is wrong.

## What its tests hold it to

`cargo test --release -p study-node-referee`. The first three files hold the crate to things it does not compute.

- `tests/cbor.rs`: the encodings of RFC 8949, appendix A, for the forms a payload uses. The expected bytes are written
  out from the RFC.
- `tests/row_ids.rs`: the 32 rows the trial's last probe, p20, printed at CIRISPersist `v63.4.2`
  (`design/briefs/node_trial/at_v63.4.2.txt`). Each is made again from the probe's inputs under the `sub` it was
  signed with, and has the id the store printed. 14 have the payload's bytes beside the id, and the payload made here
  is those bytes: the six rows of p17, three of them with `refs`, seven acts signed by hand, and the store's own draft
  of a `withdraws`. Every id and every byte a row is held to is read from the kept lines. A row that names another is
  given the id the store printed for it. Until the mend of 2026-12-23 the file held nine row ids of p02, p04 and p17,
  each with the signer as `sub`.
- `tests/kernel.rs`: CIRISKernel's own cases, `tests/fixtures/study.json`, kept byte for byte. The read is held to
  the 35 cases, and to the 55 sets of its sweep, and the door to the 23 cases of `door`. The findings an answer
  carries about a blob are not compared: the referee keeps none.
- `tests/commands.rs`: the two commands, run as the program. `referee pins` twice writes the same bytes, changes
  nothing in the pins folder, leaves no temporary folder, and writes the two files the pins folder keeps. It fails
  when a script, a store or the referee has changed and `referee pins` has not been run since.

The unit tests in `src/` hold single parts to the brief's words: the order of a payload's members, what a row's `sub`
does to its id and to its facts, the group an ending row is read in, the `sub` a script's `sign` gives, the eight
words of the configuration, the order the sources of a digest are asked in, the two views, and how a query is read.

What no test here holds: that a round, the files and the routes are what the brief means. They are one reading of
it. The gate compares that reading with the node.

## Where the brief leaves a choice

Each such place has a comment that starts `// CHOICE:` and says the reading taken. Part 4.13 of the brief lists the
places its words have settled since, and those marks are gone. Four were left before the mend of 2026-12-23, and no
script reaches any of them:

- `src/config.rs`: a `stores.json` that is there and cannot be read is refused `unreadable`;
- `src/held.rs`: a row at a scope that is neither the commons nor `self` may be received by those who may receive a
  row at `self`;
- `src/round.rs`: the records a head cites, put in order, are held to a line's `cites` as the line lists them;
- `src/rows.rs`: a `score` that is there and is no integer is 0.

The mend left one more, in `src/rows.rs`: a row whose type is none of the four has the `record` of its payload where
that is a text, as a plain row has. 4.6 gives the `record` of a row of each of the four types, and says nothing of a
row of another. The other reading gives such a row no `record`. Its wire is not in order under either, so it is never
read. The script "not read" signs one such row, with a loose key, and no pin shows which reading was taken: only a
row of the node's own key would show it, in a line reported unsettled and in `gone`.

One mark more was settled as the model had it: no line of a store refused before step 5 has a row in the round (4.4).
The script "unchanged in a refused store" reaches that place.

The model has no node's router (4.12): `src/routes.rs` answers a path that 4.8 leaves to the node as one that is no
route, and no script asks one.
