# Brief 2: a store's rows, signed on a node

Build mode, as for [brief 1](ROWS.md): CIRISHolon's `BUILD_MODE.md`, read on its branch
`claude/laughing-heisenberg-jrdlp6` at `932ffe3b`, and this brief has its seven parts. The direction is the research lead's.
On 2026-12-22: Study's tools move to Rust, and Study becomes a module of CIRISServer. On 2026-12-23: the statements are to
live as CEG statements on the mesh, replicated by their owner's usual replication, and able to be shared.

This file is the second capability's basis, its exact build and its tests. It is edited in place as the build learns.
**Nothing of it is built.** A trial was run for its basis on 2026-12-23, and it is kept beside this file with every line it
printed: [`node_trial/`](node_trial/README.md).

## 1. What it does

A crate, `ciris-study-node`, that is a module of CIRISServer: it implements that server's `Adapter`, as CIRISStatus does. A
file in the node's home names stores and says where each is placed. For each store the module has the crate of brief 1 make
the rows, and for each row it signs one CEG statement of the row's family with the node's own key and puts it through the
node's own door. A row is signed after the rows it cites. Run again, the module signs only what has changed in the store,
and a changed record gets a row that follows its last one. For any signer whose rows the node holds, the module answers
what CIRISKernel's study read says of each record. To anyone who asks the node, it serves the rows that are placed in the
commons, and the bytes they cite.

**How far this goes toward the lead's sentence.** After this build a node holds a store's rows as signed statements, and
the owner's other nodes may receive them. A record's words stay in the store's folder: another node gets the row and not
the record. Brief 3 moves the words.

**Its demo.** A node made for the gate is given this repository's twelve stores at `self`. Its `study/report.json` then
says, for each store, how many rows were signed and how many wait for a file the node does not hold: 12,155 and 3,494 as
the stores are today. Started again, it signs none. On a second node made for the gate, with the one store `method/study`
at `federation`, `GET /study/v1/records?signer=ISS&dimension=study:statement:v1` lists `study.rows_in_rust` with one head,
and `GET /study/v1/blob/DIGEST` gives the record's bytes.

**Its exports.** The library `ciris_study_node`: the adapter, and the functions it is made of, each taking an engine. A
program, `ciris-study-node`, that starts a node with the adapter: `--home`, `--listen`, `--bootstrap`. Two files in the
node's home: the report, and the list of files wanted.

**What is not in it.**

- A person's own signature on a row. The node signs.
- A route that writes. Nothing a caller sends is signed.
- A record's bytes moving between nodes, and a store placed in a room: brief 3. The trial shows a way that works today.
- The files a row cites that no store holds. 5,202 are named by repository, commit and path, and gathering them is
  brief 3. Until then 12,155 of the 15,649 rows can be signed.
- The acts on a record: `supersedes`, `recants`, `withdraws`. A record that has left its store is reported.
- A node's own report on a record it holds, which the registered entry allows: brief 3.
- Sharing a store more widely after its first row is signed. The trial shows why a following row cannot do it.
- The page: brief 4. CIRISHolon's forward tools: brief 5. The harvest tools that call models: no brief yet.

## 2. Basis and justification

**What the build stands on.**

| what | number | where |
|---|---|---|
| A store's rows are made in Rust, byte for byte as the Python makes them | eleven stores, 15,648 rows; 389 tests green twice with the twelfth; 255 of 255 planted faults caught | [`ROWS_RESULTS.md`](ROWS_RESULTS.md), commit `0b7c2786` |
| A line of a store says what it lacks to be a row | `needs`: `author`, `asserted_at`, `cohort_scope`, `signature`. It has `dimension`, `record`, `score`, `spec`, `evidence_refs`, and the records it cites | every line of every `rows.jsonl` |
| The four row names are registered, and the entry says what a row holds, who signs it, where it is placed and how it is read | CC 3.1.12: type `scores`; `score` +10^6 or −10^6; `spec`; `record` of 1 to 128 bytes; `evidence_refs` led by the record's own digest | CIRISConstitution `rc24`, published at `5134916d` |
| The entry's four refusals of a row, and its read, are functions | `study::door`: `study_row_family`, `study_row_score`, `study_row_record`, `study_row_evidence`. `study::read`: for each signer, `dimension` and `record`, one head, an end, or no answer. Its own test replays 35 cases | CIRISKernel `kernel-v0.9.0` (`54c3d513`), `crates/ciris-kernel/src/study.rs`, 205 lines, read in full |
| A released CIRISPersist takes a study row through its door, and a module can reach it | the trial below | CIRISPersist `v63.4.0` (`9467cc96`) and `v63.4.1` (`89750151`). CIRISServer's branch `next/0.7.7` at `81369eac` pins the commit `93404db9`, whose files are `v63.4.1`'s |
| The stores are ready to sign in their own order | no ring among 9,260 cites; every cited record has a row; the longest chain of cites is 6 | counted below |

**The registered entry, in the sentences this build turns on.** Each is quoted from CC 3.1.12.

- "A result the signer cannot decide is no row." A record that waits in a store gets no row.
- "`evidence_refs` MUST hold the record's digest first, then the digest of every file the record cites, in the record's
  order." The crate of brief 1 writes them so.
- "A row waits for the rows it cites, so a signer cites only rows that the row's own audience can hold."
- "A row that follows an earlier row of its group names it in `refs.prev`."
- "The signer cites only digests whose blobs it holds for that scope's audience."
- "A row that cites a record taken back keeps its own state."
- "A node's key or an agent's key signs under its owner-binding. The row names no head."
- "A node MAY check a blob it holds against the format, and what it finds is its own report beside the row."

The entry does not say what a row's `sub` is.

**The trial.** One test file, run inside a checkout of CIRISPersist with SQLite, test keys made from fixed bytes, and
nothing asserted: [`node_trial/study_trial.rs`](node_trial/study_trial.rs). It was run at `v63.4.0` with thirteen probes,
240 lines, and at `v63.4.1` with three more, 259 lines. On the thirteen the two releases read the same: 25 lines differ,
5 in a time and 20 only in the id of a row that carries the clock or in a room's name, and two runs at one release differ
by the same counts. No bar was set before it. What brief 1 wrote down beforehand is said after the table.

| probe | what was done | what was read |
|---|---|---|
| p01 | the four wire names asked of CIRISPersist | each resolves to its family, each authored. `study:statement` without `:v1`, and `study:other:v1`, resolve to none |
| p02 | a person's key signs a row at `self` | the door takes it and its state is `Seated`. The statement is 3,930 bytes. `rows_by_family` and `rows_by_signer` list it, `load_row` gives its members, the signer may receive it and a stranger may not. Put again it is not new |
| p03 | a node's key with no owner binding signs, at `self` and at `federation` | both taken and seated. At `federation` the placement is the commons and a stranger may receive it |
| p04 | each `cohort_scope` | `self` and `federation` are taken. None, `commons` and a word that is no scope are refused. `family`, `community` and `affiliations` are refused for want of the id of the group |
| p05 | sixteen rows that are wrong in one member | the door refuses 5: a score of +2, no `author`, a `dimension` with no `:v1`, a comparison's `dimension` in the statement family, a digest written as hex. It takes and seats 10 that the entry does not allow or does not name: a score of 0, a score of 1 where a million is meant, no score, no `record`, an empty one, one of 129 bytes, no `evidence_refs`, no `spec`, no `dimension`, a member the entry does not name. A score of −1 is taken, as it should be |
| p06 | rows that cite and follow | a row that cites a held row is seated. One that cites a row not held is kept and waits (`waits_on_rows`), and `load_row` still gives it as a row. A row naming its record's earlier row in `refs.prev` is seated. A second row for the same record that names nothing is seated too. A `withdraws` of a study row, drafted with an empty payload, is taken |
| p07 | `Engine::statement_draft` from JSON | the same payload bytes, 254, and the same protected header as the row built member by member. With `refs` in the JSON the draft is refused (`malformed:also`) |
| p08 | the statement put in another store | without the signer's key record it waits (`waits_on_key`) and `load_row` calls it `Unproven`. With the key record it is seated |
| p09 | the cost | below |
| p10 | an owner, and two nodes each with an owner binding | a row a node signs at `self` may be received by that node and by the owner's other node, and not by the owner's own key nor by a stranger. A row the owner signs at `self` may be received by both nodes and by the owner |
| p11 | the Kernel's `study::read`, reached through `ciris_persist::present::k5`, over the rows held | one row: one head. A following row: that row is the head. Two rows that name nothing: no answer. A `withdraws`: ended. The row with a score of 1 is refused by the Kernel's door (`study_row_score`). The row that cites a row not held is not read |
| p12 | a record signed at `self`, then shared | **a row at `federation` that follows the row at `self` waits for ever in a stranger's store**: the stranger may receive the new row and not the row it names. A row at `federation` that cites a row at `self` waits the same way. A second row at `federation` that names nothing is read as the record by the stranger, and the signer's own node then reads no answer for it |
| p13 | a room of two people | a study row placed in the room with `community_id`, naming no head, is seated: the member may receive it and a stranger may not. **A `file:v1` row in the room carries the record's bytes inside it, and with nothing but the signed statements put into the member's own store, that store gives the record's bytes back by their digest.** Asked for the same bytes under the study row alone, a store answers that no file row names them (`NoFileRow`, in p02) |
| p14 | `accord_root::owner_of`, asked of a node's own store | a node with no owner binding: no owner. A binding drafted and not yet signed by the owner: no owner. The binding signed by the owner and submitted: that owner, one live binding. The name a node signs under is its own reference |
| p15 | where each held row is placed, and whether it is concluded | below, with the cost |
| p16 | `seats::row_concluded`, the store's own word | for a row that waits on a row it cites, it answers with an error that names the row waited for, and not with false. Once the cited row is held it answers true for both |

Of the ten rows the door seats in p05, the Kernel's `study::door` refuses eight by its text. The trial asked it of one.

Brief 1's queue named three things beforehand for this brief. The door of a node on CIRISPersist `v63.4.0` takes a row of
`study:statement:v1`: expected to pass, and it does, in the trial's own rows, which were made by hand with a store's
members and are not a store's. A row reaches a second node of the same owner under the owner's replication: expected to
pass. The store says the second node may receive it, and nothing was sent over a link. The record's bytes reach it:
expected to fail, and at `self` and `federation` no bytes are kept for a study row at all. In a room they travel inside a
file row.

**What a signed row costs**, on this machine, a shared one whose load was not measured, in a release build at `v63.4.1`.
One run with 15,649 rows, as many as the stores hold ([`at_v63.4.1_15649.txt`](node_trial/at_v63.4.1_15649.txt)). Each
row had one digest and cited nothing.

| | store in memory | store in one file |
|---|---|---|
| signing | 11.1 s, 0.71 ms a row | 11.2 s |
| the door | 35.8 s, 2.29 ms a row | 41.3 s, 2.64 ms a row |
| `load_row` of every row | 1.5 s, 0.10 ms a row | 1.6 s |
| `placement_of` of every row | 1.9 s, 0.12 ms a row | not run |
| `row_concluded` of every row | 6.6 s, 0.42 ms a row | not run |
| `may_receive` of every row, for a stranger | 3.1 s, 0.20 ms a row | not run |
| every row's state asked of the door again | 60.0 s | 61.8 s |
| the Kernel's read over all of them | 0.015 s | 0.016 s |

A statement is 3,937 bytes on average. The store's file was 93,106,176 bytes at the end, 5,950 bytes a row, against
24,688,525 bytes for all 17,947 record files. The same run at `v63.4.0` read 12.1 and 11.8 s for signing and 41.8 and
46.8 s for the door, 5% to 17% more. It is one run each on a shared machine, and the difference is no finding.

**Counted in the stores** on 2026-12-23, by code, at commit `0b7c2786`. Twelve stores, eleven with rows.

| what | number |
|---|---|
| rows | 15,649: 10,286 statements, 2,951 links, 2,412 comparisons, no use. 2,298 records wait and have no row |
| members | every `spec` is `ciris/study/0`. The score is +1,000,000 on 15,621 rows and −1,000,000 on 28. The longest `record` is 108 bytes |
| rows that cite a row | 5,867, with 9,260 cites. The most on one row is 24. 671 cites are of a row in another store. None is of a record with no row |
| order | no ring of cites. The longest chain is 6 rows: 9,782 rows cite nothing, then 5,138, 475, 168, 65 and 21 |
| a record's id in two stores | none |
| digests on a row | 26,977 in all: 5,117 rows have the record's alone, 10,255 have one more, 277 have three or more. The most is 17 |
| record files | 17,947, 24,688,525 bytes. The mean is 1,375 and the longest 14,224 |
| cited files the stores hold | 617 of the 5,819 listed, 7,266,110 bytes. 124 are over 16,384 bytes, and the largest is 124,260 |
| cited files the stores only name | 5,202, each by repository, commit and path: CIRISHolon 3,194 at 1,328 commits, CIRISOntology 1,022, coherence-ratchet 511, RATCHET 239, CIRISLock 236 |
| rows whose every digest is held by its store | 12,987. The other 2,662 cite a file their store only names: 1,923 comparisons cite their plan, and 739 of CIRISHolon's own statements cite evidence |
| rows a node can sign from the stores alone | **12,155 of 15,649**: 9,489 of the statements, 2,551 of the links and 115 of the comparisons. 832 rows are held back only because a row they cite is |

**The arithmetic that sizes it.** 12,155 rows at 0.71 ms to sign and 2.64 ms through a door on a file are 9 s and 32 s.
Reading a row back, with where it is placed and whether it is concluded, is 0.10, 0.12 and 0.42 ms: 8 s for 12,155.
Making the rows of all twelve stores takes the crate of brief 1 about 1.2 s, and hashing the 32 MB of files a row can
cite takes less. So a first pass over everything is under a minute, a start that finds nothing to sign is about 10 s, and
part 6 gives both a bar. Asking the door for each row's state costs 3.8 ms a row, nine times what `row_concluded` costs,
so the module does not ask it.

**What is already built elsewhere**, read on 2026-12-23.

| where | what it holds for this build | what it does not hold |
|---|---|---|
| CIRISServer, branch `next/0.7.7` at `81369eac`, committed at 06:45 UTC on 2026-12-23 | the module seam: `Adapter`, `AdapterContext` with the node's engine, `serve_with_adapter`. It re-exports all of CIRISPersist as `ciris_server::ciris_persist`. It pins CIRISPersist at `93404db9`, CIRISVerify at `v26.1.0` and CIRISEdge at `a52e7469`. Its own test of two nodes starts each on loopback with `--bootstrap`, which replaces the dial set the server is built with: "Neither dials a public peer" (`tests/mesh_two_node.rs`). Its tests claim a node for an owner and join the owner's second node, which then replicates with the first with no grant (`tests/claimed_node_restarts.rs`, `tests/a_second_device_joins.rs`). Those three were read at their heads and not run | no release. The newest, `v0.7.6`, pins CIRISPersist `v63.2.1`, whose Kernel places no study row. Its check that a caller is the node's owner, `owner_gate::owner_caller`, is not public |
| CIRISPersist `v63.4.1` | the door; the reads `rows_by_family`, `rows_by_signer`, `load_row`, `placement_of`, `may_receive`, `seats::row_concluded`, `accord_root::owner_of`; the held statements of a row; and the Kernel as `present::k5` | nothing in it calls `study::door` or `study::read`. No producer of a study row. No bytes for one. No read of a signer's records. These are the four things issue #1365 asks for |
| CIRISEdge at `a52e7469` | replication reads the store's own feed and asks the store whether this peer may receive each row. It names no family | read in `src/mesh/replicate.rs`, and not run |
| CIRISStatus `a2048f2` | the pattern: a crate of its own, a program of twenty lines that starts the node with its adapter | it stands on server `v0.5.206` |

The branch `next/0.7.7` moved twice on 2026-12-23. Brief 1 read it at `0cef7e4`, pinning CIRISPersist `v63.3.0`. At
`b43c4026` it pinned `v63.4.0`, and a crate of 74 lines outside it that implements `Adapter`, takes the node's key, drafts,
signs, puts and reads was compiled against it and never run ([`node_trial/seam.rs`](node_trial/seam.rs)). From there to
`81369eac` nothing under its `src/` changed, and the same crate was compiled against it again.

**What is not known.**

- Nothing was sent over a link, and no CIRISServer was run. "May receive" is the store's own answer.
- Whether a row the store has concluded can later cease to be concluded. The module asks again at each start.
- Whether the door should seat the ten rows of p05 is CIRISPersist's to say. The module signs none of them.
- How two nodes of different owners come to replicate with each other was not read.
- A node's key signing a row in a room, a private room, and PostgreSQL were not tried.
- The costs are one run on a shared machine.

## 3. Choices made here

Each is for the research lead to overrule. The first six decide what the build is; the rest decide how.

1. **The node's key signs, and the row's `sub` is the signer.** A row says that its signer ran the checks, and it is the
   node that runs them. The module holds no person's key and asks for none. CIRISPersist's own producer of a content row
   gives `sub` as the author, and the trial did the same. A row a person signs in their own client, drafted by the node,
   is a later brief.
2. **The node signs only where it has an owner.** The entry says a node's key signs under its owner binding. The door
   seats a row from a node with none (p03), so the module asks `owner_of` first (p14), as CIRISServer's own code does,
   and signs nothing where it answers no owner.
3. **One placement for a store, `self` or `federation`, fixed when its first row is signed.** The default is `self`. A
   store is never placed more widely than a store it stands on, which is the entry's sentence on cites. A change of
   placement is refused, because a following row cannot share a record more widely (p12).
4. **Placing a store at `federation` publishes it, and that is the research lead's to decide, store by store.** It
   publishes the rows, and by the routes the records and every file they cite that the node holds. While `ciris/study/0`
   is not frozen, a row in the commons can be followed or ended and cannot be unsaid. The gate places there only stores
   made for the gate, on nodes joined to nothing.
5. **A row is signed only where the node holds the bytes of every digest in it**, which is the entry's sentence on
   digests. Bytes are looked for in the store, and then in folders the configuration names, where a file is named by its
   digest. A row that lacks one is not signed and is reported, and so is a row that cites it. From the stores alone that
   leaves 3,494 rows unsigned today, 2,297 of them comparisons.
6. **The record's bytes stay where they are.** Three ways were weighed. The module serves them over HTTP for rows in the
   commons and moves nothing between nodes: that is this brief. A `file:v1` row in a room carries a record of up to
   16,384 bytes inside it, and every record held is under that: it works today for a person's key (p13), it needs a room,
   and it is brief 3. CIRISPersist keeping the bytes a study row names is what the entry describes, and it is asked for
   in #1365.
7. **What a node signs is named in a file in its home, and no route writes.** Whoever can write that file, or a store
   it names, can have the node sign study rows. That is the whole of the authority, and it is the operator's. A round is
   made when the node starts. The file can give an interval; the default is none.
8. **The module asks the Kernel's door about each row before it signs it.** CIRISPersist's door does not (p05). The
   crate of brief 1 makes no such row, so this is a second line, with planted faults of its own.
9. **Run again, it signs only what changed, as a row that follows.** It ends no record and mends no split: a record
   that has left its store, a record whose head is an end, and a record with two heads are reported, and a person
   decides. The entry gives the answer for the first, a `withdraws`, and the module does not sign one on its own.
10. **A row is not signed again because a row it cites was replaced.** The entry says such a row keeps its own state. So a
    link signed before a mend still cites the row before the mend, and a reader can see that.
11. **The read is the Kernel's function, over the rows the store concludes.** The module asks the store which rows are
    concluded and asks the Kernel's door which of those are study rows at all. It adds one rule of its own, for the
    routes: a row counts for a stranger only if every row it names does. When CIRISPersist offers the read (#1365), this
    part becomes one call.
12. **The routes serve the commons and nothing else**, and what they answer is the read a node would have that held the
    commons alone. A row at `self` is answered exactly as a row that is not held. The owner reads the node's own stores
    in the report file. A route for the owner needs the server's owner check to be public.
13. **It stands on CIRISServer's branch `next/0.7.7`, named by its commit, until `v0.7.7` is released.** No release can
    hold a study row. The build takes the head it finds and says which. CIRISPersist is reached through the server and
    has no pin of its own here. CIRISVerify is pinned at the server's tag for one type, the CBOR value. If the two pins
    part, the build stops with a type error.
14. **A workspace of its own, `rust/node/`.** The server brings some 330 crates and a system library. The workspace of
    brief 1 keeps its two dependencies, and its gate its three minutes.
15. **The referee is new Rust with no CIRIS crate under it.** It writes CBOR and takes a row's id with code of its own,
    and is held to row ids the trial printed and to the Kernel's 35 cases, a copy of which is kept beside it with its
    commit.
16. **The crate of brief 1 gains one function**, the lines `rows` would write, given back and not written. Its gate
    holds the function to the files.
17. **The measurements that need a link are run on loopback, as CIRISServer's own tests run.** Each node is started in
    a new home with `--listen` on `127.0.0.1` and `--bootstrap` naming the other node or `none`. Nothing of this
    repository's stores is placed at `federation` in them. If the research lead would have no node started outside their
    own machines, the three wait and the results say so.
18. **The build's result is written as a Study record too**, as brief 1's was: `study.rows_on_a_node`, in the field
    Method.

## 4. Build, precisely

### 4.1 The files

```
rust/node/Cargo.toml            a workspace of its own: module, referee, gate, plants
rust/node/Cargo.lock
rust/node/rust-toolchain.toml   1.97.0, as CIRISServer's
rust/node/module/src/lib.rs     the adapter, and the configuration (4.3)
rust/node/module/src/row.rs     a store's line to a payload (4.2); a held row to its facts (4.6)
rust/node/module/src/bytes.rs   the bytes a digest names (4.5)
rust/node/module/src/pass.rs    a round and a pass (4.4), and the report (4.9)
rust/node/module/src/read.rs    what is held, the two views, the read (4.6, 4.7)
rust/node/module/src/http.rs    the routes (4.8)
rust/node/module/src/main.rs    the program: a node with the adapter
rust/node/referee/              4.12
rust/node/pins/                 cases.json, PINS_SHAPE.md, pins.sha256, and the stores the scripts use
rust/node/gate/src/main.rs      part 5
rust/node/plants/src/main.rs    part 5
rust/study/src/store.rs         one function more: Store::made
```

The module depends on `ciris-server` at the commit of choice 13, on `ciris-verify-core` at the tag `v26.1.0`, on
`ciris-study` by path, and on `async-trait`, `anyhow`, `axum` 0.8, `tokio` and `sha2`. It writes JSON with the writer of
`ciris-study`: names sorted, no space. CIRISServer's build needs the system's `libudev` headers.

The adapter's `start` reads the configuration and always answers `Ok`: a refusal is written in the report and the log,
and never stops the node. Its `run_lifecycle` builds what is held (4.6), makes a round (4.4), and then brings what is
held up to date every 60 seconds, and makes a round at each interval where one is given, until it is told to stop. It
stops between two rows.

### 4.2 A row's payload

For a line of a store's rows the module signs one statement. `kid` and `iss` are what CIRISPersist's `signer_identity`
gives for the engine's composite signer. `draft_row` of CIRISPersist is given:

| | |
|---|---|
| `kid` | the key's thumbprint |
| `iss` | the node's identity reference: `urn:ietf:params:oauth:ckt:sha-256:` and 43 characters |
| `sub` | the same text as `iss` |
| row type | `scores` |
| family | the line's `dimension` without its `:v1` |
| payload | the map below |

The payload is one CBOR map in CIRISVerify's deterministic encoding. Every name is text. Entries are in the bytewise
order of their encoded names, which here is the order of the table. Every length is definite and every head the shortest.

| name | value | from |
|---|---|---|
| `refs` | a map. Left out where the row cites nothing and follows nothing | below |
| `spec` | text | the line's `payload.spec` |
| `score` | the integer 1000000 or −1000000 | the line's `payload.score` |
| `author` | text | `iss` |
| `record` | text | the line's `payload.record` |
| `dimension` | text | the line's `payload.dimension` |
| `asserted_at` | an unsigned integer | the pass's instant, in milliseconds since 1970 |
| `cohort_scope` | text | the store's placement, `self` or `federation` |
| `evidence_refs` | an array with one `[-16, 32 bytes]` for each digest | the line's `payload.evidence_refs`, each `sha-256:` and 64 hex, in the line's order |

`refs` has at most two entries, in this order. `also` is a map with the one entry `cites`: an array with one row
reference for each record the line cites, in the bytewise order of their encodings, none twice. `prev` is one row
reference, to the row this one follows. A row reference is `[2, [-16, 32 bytes]]`, the bytes a row's id. There is no
`head`, no `target` and no `further_prev`.

`author` is the row's, which CIRISPersist asks of every authored family (p05). It is not the record's author: the
record names its own. The line's `payload.type`, its `needs` and its `checks` are not members.

A row's id is the SHA-256 of the encoding of the array `["CEG-row/2", "scores", family, sub, author, payload]`, the
payload as a byte string: CIRISVerify's `edition2::row_id`.

### 4.3 The configuration

`study/stores.json` in the node's home, read once when the node starts.

```
{"spec": "ciris/study-node/0",
 "every_seconds": 0,
 "blobs": ["/a/folder"],
 "stores": [{"path": "/a/checkout/fields/nature/holon/store", "place": "self"}]}
```

`every_seconds` and `blobs` may be left out, and are then 0 and none. A path is absolute. `place` is `self` or
`federation`, and `self` where it is left out. No file is no store: the module signs nothing and still answers the
routes. Anything else is refused with `study_config`, and the module signs nothing: a member not named here, a store
twice, a path that is no folder, an entry of a store's `also.json` that is not the path of a named store, a ring of
stores standing on each other.

A blob folder holds files named by the 64 hex of their SHA-256, directly in it.

### 4.4 A round and a pass

A round is one pass over each store, in an order in which a store comes after every store it stands on, and otherwise in
the file's order. One round at a time. Before the first pass of a round: the node has a composite key, or `study_key`;
and `owner_of`, asked for the node's `iss` as everyone reads it, answers an owner, or `study_no_owner`. Either refusal
ends the round.

A pass over one store, with its placement P, is these steps in this order. Nothing is signed before step 7, and a
refusal before it leaves the node as it was.

1. What is held is brought up to date (4.6).
2. Every store this one stands on was passed in this round without a refusal, and none of them is at `self` while this
   one is at `federation`. Or `study_stands`.
3. `ciris-study` opens the store, makes its lines (`Store::made`) and checks it. A refusal of the crate's, or anything
   its check finds wrong, is `study_store`.
4. No line's `record` is the `record` of a line of a store passed earlier in this round. Or `study_twice`. So a cited
   id names one line: a line above in this store, or a line of a store this one stands on.
5. The instant T is read from the node's clock, once.
6. The plan. For each line L, in the store's order, with K its `dimension` and `record`, and A the answer of the read
   (4.7) in the node's view for the node's own `iss` and K:
   - A is an end: L is `ended`. A is no answer: L is `split`. Neither is signed.
   - A is one head h, and h's `cohort_scope` is not P: `study_placement`, for the store.
   - A is one head h that says what L says: L is `unchanged`. It says so where h is a `scores` row, its `score`, its
     `spec` and its `evidence_refs`, in order, are L's, and the rows it cites are signed by this node and are rows of
     exactly the records L cites.
   - Otherwise L is to be signed, with `prev` h where there is an h. First, the bytes of every digest of L are held
     (4.5), or L is `not_held`. Then every record L cites has a row to cite: the row to be signed for a line above, or
     the one head the read gives for it. Or L is `cites_unsigned`. Then the Kernel's `study::door`, asked of the row's
     facts as 4.6 gives them, answers nothing, or the store is refused with the door's own word.
7. Signing. For each line to be signed, in order: the payload of 4.2; `draft_row`; `Engine::sign_draft`;
   `Engine::put_edition2_statement`. The door answers `Row` with the id of 4.2, or the pass stops there with
   `study_door` and the door's words.
8. The report is written (4.9).

### 4.5 The bytes a digest names

For a digest of a line of a store, in this order, the first that is there:

1. the store's record file, where the digest is the line's first;
2. the file at the `path` the store's `files.jsonl` gives for the digest;
3. the file named by the digest's hex in a blob folder, in the configuration's order.

The bytes are read and hashed each time they are asked for. They are held where their SHA-256 is the digest, and not
otherwise, whatever the file is named. The module remembers where a pass found each digest. A route asks there first,
and then in the blob folders.

### 4.6 What is held, and the two views

The module keeps, in memory and nowhere else, one entry for each row the node holds in the four families. It is built
when the node starts and brought up to date as 4.1 and 4.4 say: `rows_by_family` for each family, an entry made for
each id that has none, and an entry dropped where the node no longer lists the id.

An entry is made with `load_row`. Where that gives anything but a row, the id is counted as unread, has no entry, and
is tried again the next time. A row's facts:

| fact | from |
|---|---|
| id, signer, family, row type | the row as `load_row` presents it |
| the rows it names, each with its role | its `refs` |
| act | from the row type: `scores` is plain, and `supersedes`, `recants` and `withdraws` are themselves. Any other type: the wire is not in order |
| `dimension` | the family and `:v1` |
| `record` | the payload's. Where a `recants` or a `withdraws` has none, that of the row it names under `target`, where that row has an entry |
| the wire is in order | the family is one of the four, and for a plain row or a `supersedes` the payload's `dimension` is the family and `:v1` |
| score | the payload's `score` divided by 1,000,000 where that is exact, and otherwise 0. None where it is absent |
| length of `record` | its bytes, or none where there is no record |
| count of evidence | the entries of `evidence_refs`, or 0 |
| scope | the payload's `cohort_scope` |
| in the commons | `placement_of` answers the commons, for everyone. An error is no. Asked once |
| concluded by the store | `seats::row_concluded` answers true. False or an error is no. Asked when the entry is made, and again each time what is held is brought up to date, until it is true |

A view is a set of entries. In a view, the rows presented are those for which the Kernel's `study::door` answers
nothing.

- **The node's view** is every entry. A presented row is concluded there where the store concludes it and every row it
  names that has an entry is presented and concluded.
- **The commons view** is the entries in the commons. A presented row is concluded there where the store concludes it
  and every row it names has an entry in this view, presented and concluded.

Each rule is taken to its fixed point from the rows that name nothing. In the commons view a study row that names a row
of another family is not concluded, though a node that held the commons alone might conclude it. The module signs no
such row, and the report counts the rows held that name one.

### 4.7 The read

For a view, `k5::study::read` is given the graph of the rows presented and which of them are concluded, and answers for
each signer, `dimension` and `record`: one head, an end, or no answer with its heads. The module adds nothing to the
answer and takes nothing from it. A pass reads the node's view. The routes read the commons view.

### 4.8 The routes

All under `/study/v1/`, all `GET`, on the node's read listener. They read the commons view, so a row at `self`, its
statement and its bytes are answered exactly as an id the node does not hold. An answer is JSON as 4.1 writes it. Until
what is held has been built once, every route answers 503 with `{"refused":"not_ready"}`.

| route | answers |
|---|---|
| `status` | `{"iss", "rows", "spec"}`: the node's `iss`, the count of entries in the commons view, and `ciris/study-node/0` |
| `records?signer=ISS&dimension=DIMENSION&after=RECORD&limit=N` | `{"next", "records"}`: that signer's records of that dimension in the commons view, by `record` in bytewise order, after RECORD where one is given, at most N, 100 where none is given and never over 1,000. `next` is the last record given where more follow, and null otherwise. Each record is `{"answer", "dimension", "record", "rows"}`: `answer` is `one`, `ended` or `no_answer`, and `rows` the head or heads as hex, in bytewise order. For `one` it has `score`, 1 or −1, and `digest`, the head's first digest as `sha-256:` and hex |
| `record?signer=ISS&dimension=DIMENSION&record=RECORD` | `{"record"}`: one such record. For `one` it also has `asserted_at`, `evidence`, every digest in order, `prev`, hex or null, and `cites`: for each row the head cites, in bytewise order, `{"dimension", "iss", "record", "row"}` |
| `row/ID` | the signed statement of a row in the commons view, as the node holds it: `application/cose` |
| `blob/DIGEST` | the bytes, as `application/octet-stream`, where a row in the commons view has the digest in its `evidence_refs` and 4.5 finds them |

A parameter that is missing or ill-formed is 400 with `{"refused":"bad_request"}`. Everything else that cannot be
answered is 404 with `{"refused":"not_found"}`, the same bytes for every cause.

### 4.9 The report

After each round, and each time an entry is made or changed outside one, two files are written in the node's `study`
folder, each under another name first and then moved into place.

`report.json`: the node's `iss`, the instant, and what refused the round, or null. For each store: its path, its
placement, the counts of records, lines and waiting lines, the count of each of `signed`, `followed`, `unchanged`,
`ended`, `split`, `not_held` and `cites_unsigned`, the record ids of each but `unchanged`, a refusal with its code and
words, or null, and the record the pass stopped at, or null. Then, for each signer the node holds rows of, the count of
entries and of those concluded in the node's view. Then every `dimension` and `record` the node's own key has a head
for that no named store has a line for. Then the counts of ids unread, and of rows that name a row of another family.

`wanted.jsonl`: one line for each digest a line lacked, once, with what the store's `files.jsonl` says of it: its
repository, commit and path.

### 4.10 Refusals

| code | when | what is left |
|---|---|---|
| `study_config` | 4.3 | nothing is signed |
| `study_key` | the node has no composite key | nothing is signed |
| `study_no_owner` | `owner_of` answers no owner, or an error | nothing is signed |
| `study_stands` | step 2 | nothing of this store is signed |
| `study_store` | step 3 | nothing of this store is signed |
| `study_twice` | step 4 | nothing of this store is signed |
| `study_placement` | step 6 | nothing of this store is signed |
| `study_row_family`, `study_row_score`, `study_row_record`, `study_row_evidence` | step 6, the Kernel's own words | nothing of this store is signed |
| `study_door` | step 7 | the rows signed before it stay, and the next round goes on from them |

A refusal of a store stops no other store but those that stand on it.

### 4.11 The scripts

A script is a list of calls on one or two nodes, and the pins hold every value after every call. The stores a script
uses are small and are made for it, under `rust/node/pins/stores/`. A call is one of: a round at an instant; an edit of
a store, as a list of files written or removed; a statement signed by hand and put through the door, for the rows the
module never signs; every statement one node holds that the other may receive, put there in the order it was signed; a
read; a request to a route.

| script | what it covers |
|---|---|
| three | two statements and a link that cites both. A round signs three rows. A second signs none |
| a mend | a record's bytes change: one row with `prev`. The link that cites it is not signed again |
| a score turns | a record fails a rule and is signed at −1, is mended, and is followed at +1 |
| a store on a store | cites across two stores; a store whose ground was refused is refused |
| the extremes | a row with 24 cites, a row with 17 digests, a chain of six |
| waiting | a record that waits gets no row |
| not held | a cited file is in the store, in a blob folder, in neither, and in a blob folder under a name that is not its digest |
| placement | `federation` on `self` is refused; a placement changed after the first round is refused |
| ends and splits | a `withdraws` with an empty payload, one that carries its own `record`, and a second head, each signed by hand: reported, and nothing signed |
| gone | a record removed from its store: reported |
| no owner | a node with no owner binding signs nothing |
| the door | each of the Kernel's four refusals, on a line made wrong by hand; and a row the door would seat and the Kernel refuses, signed by hand: held, and not read |
| another signer | rows of a second key at the node: read apart; and a row whose signer's key record is not held: unread |
| a second node | the same owner's node, and a stranger's, at `self` and at `federation` |
| the commons | every route, on a node that holds rows at `self` and at `federation`, a row that waits, a row at `federation` that cites a row at `self`, and a row at `self` that follows a row at `federation` |
| stopped | a round stopped after its second row; the next signs the rest |

### 4.12 What the referee is

`rust/node/referee`: a crate that depends on `ciris-study` and `sha2`, and on nothing of CIRISServer, CIRISPersist,
CIRISVerify or CIRISKernel. It holds a model of a node in structures of its own: the keys held; the rows held, each
with its payload bytes, its id, its placement and the rows it names; which of them a store would conclude; and the
plan, the two views, the read and every route's answer as 4.4 to 4.9 state them, written a second time. It writes CBOR
and takes a row's id with code of its own. It runs every script and writes the pins.

Its test file holds it to things it does not compute: the encodings of RFC 8949's appendix A that use the forms 4.2
uses; the ids of rows the trial printed, made again from the trial's inputs; and, for its read, the 35 cases of the
Kernel's `tests/fixtures/study.json`, kept beside it byte for byte with the commit it came from (`54c3d513`; SHA-256
`16a45fde…118d29351`).

A signature is not pinned: the pins hold a statement's row id and its payload, and not its bytes.

## 5. Done when

The gate is one program, `rust/node/gate`, built for release. It prints a line a test and a last line with the count,
and it ends with 1 where a test is red. It is green twice, every line equal across the two runs but the cost's. Its
nodes are engines in memory with keys made from fixed bytes, each with an owner and an owner binding as the trial made
them, joined to nothing. Nothing it signs leaves the process.

| test | green when |
|---|---|
| N1 the pins are the referee's | the referee, run again, writes the committed pins byte for byte, and `pins.sha256` checks |
| N2 the referee against what it does not compute | 4.12 |
| N3 the scripts | after every call, the rows the module signed have the pinned payload bytes and ids in the pinned order, the door took each, and the report, the read in both views and each route's status and body are the pinned bytes. For `row/ID` the bytes are the statement the node holds, and its row id is the pinned one |
| N4 the stores | all twelve at `self` on one node: the counts of rows signed, `not_held` and `cites_unsigned` for each store are the counts the gate takes itself from the stores' files; a second round signs nothing; for each store, a digest over its records and their row ids is the referee's |
| N5 the gate's own count | with a CBOR reader of the gate's own, for every row N3 and N4 signed: the payload has the members of 4.2 and no other; its first digest is the SHA-256 the gate takes of the record file; every digest's bytes are found by the gate's own search; every row it cites was signed above it or held before; none is in the commons while a row it names is not |
| N6 concluded | for every row of every script, and of N4: the entry says concluded exactly where `row_concluded` answers true, and exactly where the door's `submit_voice` answers `Seated` |
| N7 a second node | the statements the first node says the second may receive, put there in order: for the same owner's node every row at `self`; for a stranger none at `self` and every one at `federation`. The second node's read for the first's `iss` is the first node's own: of its node's view at the same owner's node, and of its commons view at a stranger's |
| N8 the commons | for a row at `self`, its statement and its bytes, each route's status and body are byte for byte those for an id that was never signed; and no body of any route holds a row id, a record id or a digest that only rows outside the commons hold |
| N9 refusals | each row of 4.10 is given by a script, and leaves what the table says |
| N10 the adapter | a context made by hand, with an engine in memory and a home in a new folder: `routers` answers each route through `tower`'s `oneshot`, with no socket; `run_lifecycle` makes one round and stops when told |
| N11 the cost | part 6, F3 and F4 |

**Planted faults.** One program, `rust/node/plants`. Each fault is an edit of the module's text that matches exactly
once, built into a copy of the workspace and read by the whole gate but N1 and N2, which do not read the module, and
N11. A plant is caught when any test is red. A plant that nothing catches is a missing script, and one is added until
it is caught. At the least one plant for each: member and name of 4.2 (17), fact of 4.6 (12), rule of a view (5), clause
of the plan (13), step of a round (7), source of 4.5 (4), check at the door (3), rule of bringing up to date (4), route
and its rules (12), part of the report (7), refusal of 4.3 (6). That is 90. The program checks its own list first.

No plant writes outside the copy, starts a node, or changes a store of the repository. The plants are built one at a
time in one copy with one target folder: the one build of the server made here took 17 GB.

## 6. First measurements

| | the number nobody has read | estimate | bar, written before the run | if it is missed |
|---|---|---|---|---|
| F1 | a row a node signs at `self` is held and concluded at a second node of the same owner, by the nodes' own replication. Two processes of the program on loopback, as choice 17 says. The store is `agreement/ratchet`, 119 rows | all 119 | all 119, within 120 s of the second node being joined | nothing is built round it. The nodes' own words for it go in the results, and an issue is drafted for the research lead |
| F2 | the same to a node of another owner, with one store made for the gate at `federation` and one at `self` | every row at `federation`, if two strangers' nodes can be made to replicate at all, which was not read. None at `self` | none at `self` after 300 s. Every row at `federation` within 120 s of the two replicating | as F1. A row at `self` that arrives is told to the research lead the same hour, and nothing else is run |
| F3 | the first round over the twelve stores at `self`, on a node made as the gate makes its nodes, but with its store in one file: the median of five processes, each alone, each with a new file | 55 s | 110 s | signing is put on every core, and the door's cost a row goes to CIRISPersist with the trial's numbers |
| F4 | a start on the file an F3 run left, with nothing to sign, from the first read of what is held to the report: the same protocol | 10 s | 20 s | `row_concluded` is asked on more than one core, and its cost a row goes to CIRISPersist |
| F5 | the program starts a node in a new home, with `--bootstrap none`, and answers `status` | it does | within 60 s | the library stays gated in memory, and what the node said goes in the results |

The store's file for 12,155 rows is estimated at 72 MB. It is a price and has no bar.

## 7. Tasks

1. This brief, shown to the research lead.
2. `Store::made` in the crate of brief 1, with its gate.
3. The referee, its test file, the scripts and the pins.
4. The module: the row, the bytes, the round, what is held, the read, the routes, the report, the adapter, the program.
5. The gate, green twice.
6. The planted faults, every one caught.
7. F3 and F4 by the protocol. F1, F2 and F5 on loopback.
8. Ship in one batch: the results, with the finding first and what is not claimed last; the statement in the field
   Method; the gate as a test in `CLAUDE.md`, in the research lead's words. Then a push on the lead's word.

## The queue

A brief each. None is written.

3. **The words.** The files a row cites, gathered from their repositories by commit and path into a blob folder, so
   that the other 3,494 rows can be signed. A store placed in a room, each record carried in a `file:v1` row, so that a
   member's node holds the words as well as the row (p13): 124 of the 617 cited files held are too large to ride in
   one. A node's own report on a record it holds, by the Kernel's four findings.
4. **The page**, built from the rows a node holds and served by the module.
5. **CIRISHolon's forward tools**, as reads of the module.
6. **The harvest tools**, if the research lead moves them.

With no place in the order yet: the acts on a record, by the owner's word; and a row a person signs.

## Asked of other repositories

- **CIRISPersist.** Of the three issues of brief 1, #1363 was closed on 2026-12-23 by `v63.4.1`, which answers a number
  too large for a float and no longer stops. #1364 and #1365 are open, with no answer. The trial answers one line of
  #1365, which said that whether the door takes a study row was not tried: it does, it does not ask the Kernel's door,
  and it keeps no bytes for the row. Posting that there waits for the research lead.
- **CIRISServer.** Nothing is posted. Three things would make the module smaller or reach further: a release of the
  0.7.7 line; `owner_gate::owner_caller` made public, for a route the owner alone can read; and `ciris_verify_core`
  re-exported beside `ciris_persist`, so that a module has one pin.
- **CIRISConstitution and CIRISKernel.** Nothing is posted. Three questions the entry leaves open: what a study row's
  `sub` is; how a signer shares a record more widely after its first row; and whether a `recants` or a `withdraws` of a
  study row carries its own `dimension` and `record`, as each of the Kernel's ten such cases does, or its target alone,
  as the one CIRISPersist drafted in the trial does.
