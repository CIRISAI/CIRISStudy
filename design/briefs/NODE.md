# Brief 2: a store's rows, signed on a node

Build mode, as for [brief 1](ROWS.md): CIRISHolon's `BUILD_MODE.md`, read on its branch
`claude/laughing-heisenberg-jrdlp6` at `932ffe3b`, and this brief has its seven parts. The direction is the research
lead's. On 2026-12-22: Study's tools move to Rust, and Study becomes a module of CIRISServer. On 2026-12-23: the
statements are to live as CEG statements on the mesh, replicated by their owner's usual replication, and able to be
shared.

This file is the second capability's basis, its exact build and its tests. It is edited in place as the build learns.
**It was built on 2026-12-23**: [`NODE_RESULTS.md`](NODE_RESULTS.md) holds what was read, and 4.13 lists what the
build mended here. A trial was run for its basis the same day, before the build, and it is kept beside this file with
every line it printed: [`node_trial/`](node_trial/README.md).

The brief was read once, the day it was written, by a fresh session that had no part in writing it and was not told what
to expect. It found 6 findings or numbers stated wrongly, 12 places where two parts disagreed and 12 where two builders
could differ. Each was checked against the files and mended here, and parts 4 and 5 were written again. The mended brief
has not been read a second time.

## 1. What it does

A crate, `ciris-study-node`, that is a module of CIRISServer: it implements that server's `Adapter`, as CIRISStatus
does. A file in the node's home names stores and says where each is placed. For each store the module has the crate of
brief 1 make the rows, and for each row it signs one CEG statement of the row's family with the node's own key and puts
it through the node's own door. A row is signed after the rows it cites. Run again, the module signs only what has
changed in the store, and a changed record gets a row that follows its last one. For every signer whose rows the node
holds, the module writes what CIRISKernel's study read says of each record, in a file in the node's home. To anyone who
asks the node, it serves the rows that are placed in the commons, and the bytes of the stores this node placed there.

**How far this goes toward the lead's sentence.** After this build a node holds a store's rows as signed statements, and
the owner's other nodes may receive them. A record's words stay in the store's folder: another node gets the row and not
the record. Brief 3 moves the words.

**Its demo.** A node made for the gate is given this repository's twelve stores at `self`. Its `study/report.json` then
names, for each store, the records whose rows were signed and those held back: as the stores are today, 12,155 signed,
2,662 that lack a file, and 832 that cite a row held back. Started again, it signs none. On a second node made for the
gate, with a store made for the gate at `federation`, `GET /study/v1/records?signer=ISS&dimension=study:statement:v1`
lists that store's statements, each with one head, and `GET /study/v1/blob/DIGEST` gives a record's bytes.

**Its exports.** The library `ciris_study_node`: the adapter, and the functions it is made of, each taking an engine. A
program, `ciris-study-node`, that starts a node with the adapter: `--home`, `--listen`, `--bootstrap`. Three files in
the node's home: the report, the read, and the list of files wanted.

**What is not in it.**

- A person's own signature on a row. The node signs.
- A route that writes. Nothing a caller sends is signed.
- A record's bytes moving between nodes, and a store placed in a room: brief 3. The trial shows a way that works today.
- The files a row cites that no store holds: 802, each named by repository, commit and path. Gathering them is brief 3.
  Until then 12,155 of the 15,649 rows can be signed.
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

Found on 2026-12-23, after the build: the grammar does. CC 2.6.1.4's table of a study row's payload says "The CWT sub
is the record's id as text", in the same commit as the entry, and so does the comment over each of the four families
in `manifests/family_payloads_v2.cddl`. This brief read neither. Choice 1 and part 4.2 gave `sub` as the signer, and
by that table they were wrong.

CC 2.6.1.1 says what the `sub` of the other rows is: "A `withdraws` or a `recants` carries the family id of its target
and no `dimension`, and its `sub` is its target's. A `supersedes` is a row of its own family and carries its own." So
a row that ends a record names the record itself, in its `sub`. That is what gives it the group of its own that the
entry speaks of: "Such a row acts within its own group only. One that names a row of another group changes nothing
there, and it is not refused for that." Until the mend this brief took an ending row's record from the row it names,
and so could give no meaning to that sentence.

The brief and the build were mended the same day. Part 4.14 lists every change, and the results say what was run
again.

**The trial.** One test file, run inside a checkout of CIRISPersist with SQLite, test keys made from fixed bytes, and
nothing asserted: [`node_trial/study_trial.rs`](node_trial/study_trial.rs). It was run at `v63.4.0` with thirteen
probes, 240 lines, and at `v63.4.1` with four more, 274 lines. On the thirteen the two releases read the same: 25 lines
differ, 5 in a time and 20 only in the id of a row that carries the clock or in a room's name, and two runs at one
release differ by the same counts. Two more probes were added when the build began and run at `9832cee6` only, the
commit the server's branch pinned by then. A twentieth was added with the mend of a row's `sub`, and the whole file
was run at `v63.4.2`, whose files are those of `9832cee6`: 360 lines. No bar was set before it. What brief 1 wrote
down beforehand is said after the table.

| probe | what was done | what was read |
|---|---|---|
| p01 | the four wire names asked of CIRISPersist | each resolves to its family, each authored. `study:statement` without `:v1`, and `study:other:v1`, resolve to none |
| p02 | a person's key signs a row at `self` | the door takes it and its state is `Seated`. The statement is 3,930 bytes. `rows_by_family` and `rows_by_signer` list it, `load_row` gives its members, the signer may receive it and a stranger may not. Put again it is not new |
| p03 | a node's key with no owner binding signs, at `self` and at `federation` | both taken and seated. At `federation` the placement is the commons and a stranger may receive it |
| p04 | each `cohort_scope` | `self` and `federation` are taken. None, `commons` and a word that is no scope are refused. `family`, `community` and `affiliations` are refused for want of the id of the group |
| p05 | fifteen rows that are wrong in one member, and one that is right | the draft refuses one before the door is asked: a digest written as hex. The door refuses 4: a score of +2, no `author`, a `dimension` with no `:v1`, a comparison's `dimension` in the statement family. It takes and seats 10 that the entry does not allow or does not name: a score of 0, a score of 1 where a million is meant, no score, no `record`, an empty one, one of 129 bytes, no `evidence_refs`, no `spec`, no `dimension`, a member the entry does not name. A score of −1 is taken, as it should be |
| p06 | rows that cite and follow | a row that cites a held row is seated. One that cites a row not held is kept and waits (`waits_on_rows`), and `load_row` still gives it as a row. A row naming its record's earlier row in `refs.prev` is seated. A second row for the same record that names nothing is seated too. A `withdraws` of a study row, drafted with an empty payload, is taken |
| p07 | `Engine::statement_draft` from JSON | the same payload bytes, 254, and the same protected header as the row built member by member. With `refs` in the JSON the draft is refused (`malformed:also`) |
| p08 | the statement put in another store | without the signer's key record it waits (`waits_on_key`) and `load_row` calls it `Unproven`. With the key record it is seated |
| p09 | the cost | below |
| p10 | an owner, and two nodes each with an owner binding | a row a node signs at `self` may be received by that node and by the owner's other node, and not by the owner's own key nor by a stranger. A row the owner signs at `self` may be received by both nodes and by the owner |
| p11 | the Kernel's `study::read`, reached through `ciris_persist::present::k5`, over the rows held | one row: one head. A following row: that row is the head. A third row for the record, which names nothing: no answer, with two heads. A `withdraws`: ended. The row with a score of 1 is refused by the Kernel's door (`study_row_score`). The row that cites a row not held is not read |
| p12 | a record signed at `self`, then shared | **a row at `federation` that follows the row at `self` waits for ever in a stranger's store**: the stranger may receive the new row and not the row it names. A row at `federation` that cites a row at `self` waits the same way. A second row at `federation` that names nothing is read as the record by the stranger, and the signer's own node then reads no answer for it |
| p13 | a room of two people | a study row placed in the room with `community_id`, naming no head, is seated: the member may receive it and a stranger may not. **A `file:v1` row in the room carries the record's bytes inside it, and with nothing but the signed statements put into the member's own store, that store gives the record's bytes back by their digest.** Given a record's bytes under a study row alone, at `self`, a store refuses them, since no file row names them (`NoFileRow`, in p02), and asked for them by their digest it has none |
| p14 | `accord_root::owner_of`, asked of a node's own store | a node with no owner binding: no owner. A binding drafted and not yet signed by the owner: no owner. The binding signed by the owner and submitted: that owner, one live binding. The name a node signs under is its own reference |
| p15 | where each held row is placed, and whether it is concluded | below, with the cost |
| p16 | `seats::row_concluded`, the store's own word | for a row that waits on a row it cites, it answers with an error that names the row waited for, and not with false. Once the cited row is held it answers true for both |
| p17 | six rows whose every input is fixed: three that name nothing, a link at −1 with two digests that cites the three, a row that follows and cites one, and a row that follows and cites nothing | the payload's bytes and the row's id for each. The door takes each, and two runs printed the same 15 lines. Made again from the words of 4.2 by Python with no CIRIS code, all six come out the same, bytes and ids ([`vectors.py`](node_trial/vectors.py)) |
| p18 | rows of the acts, drafted member by member as a gate signs one by hand | CIRISPersist's own draft of a `withdraws` has four members: `refs` with `target`, `author`, `asserted_at` and `cohort_scope`. The same four by hand are taken and concluded, and so is a `recants`. **A `withdraws` that carries its own `record` is refused by the draft**: "`record` is not a member of this family's payload". A `supersedes` names the row it replaces under `target`, and under `prev` the draft refuses it. `load_row` gives what a row names under `prev`, `target` and `also:cites` |
| p19 | a row put in a store that does not hold its signer's key record; and an engine whose signer has no ML-DSA half | the door answers `Pending`. `rows_by_family` lists the row, `load_row` gives `Unproven`, and `row_concluded` answers with an error. Once the key record is put, `load_row` gives a row and it is concluded. The engine with no ML-DSA half is made: `composite_signer` and `signer_identity` each answer with an error, its door takes a statement, and `owner_of` answers no owner |
| p20 | added on 2026-12-23, after the build: rows signed with their record's id as `sub`. The six rows of p17 again, the rows of p02 and p04, one payload under two `subs`, a `sub` that is empty, one of 130 bytes and one that is another record's id; and a `withdraws`, a `recants` and a `supersedes`, each with the `sub` CC 2.6.1.1 gives it and with another | **the store asks nothing of a study row's `sub`.** The door takes every one, each is held under the `sub` it was signed with, and every act is concluded, whatever its `sub`. One payload under two `subs` is two rows. Three runs printed the same 64 lines: one of the whole file, and two of the probe alone. Made again from the words of 4.2 by Python with no CIRIS code, all 32 rows have the id the store printed, and the 14 whose bytes it printed have those bytes ([`vectors_sub.py`](node_trial/vectors_sub.py)) |

Of the ten rows the door seats in p05, the Kernel's `study::door` refuses eight by its text. The trial asked it of one.

Brief 1's queue named three things beforehand for this brief. The door of a node on CIRISPersist `v63.4.0` takes a row
of `study:statement:v1`: expected to pass, and it does, in the trial's own rows, which were made by hand with a store's
members and are not a store's. A row reaches a second node of the same owner under the owner's replication: expected to
pass. The store says the second node may receive it, and nothing was sent over a link. The record's bytes reach it:
expected to fail. At `self` a store refuses a record's bytes given under a study row, and has none to give. At
`federation` that was not tried. In a room the bytes travel inside a file row.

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
| order | no ring of cites, and no line cites a line below it in its store. The longest chain is 6 rows: 9,782 rows cite nothing, then 5,138, 475, 168, 65 and 21 |
| a record's id in two stores | none |
| digests on a row | 26,977 in all: 5,117 rows have the record's alone, 10,255 have one more, 277 have three or more. The most is 17 |
| record files | 17,947, 24,688,525 bytes. The mean is 1,376 and the longest 14,224 |
| files the stores list | 5,819: 617 with a path in their store, 7,266,110 bytes, and 5,202 named by repository, commit and path |
| listed files a row cites, held | 571 of the 617, 6,946,327 bytes. 122 are over 16,384 bytes, and the largest is 124,260 |
| listed files a row cites, only named | 802 of the 5,202: 687 named in CIRISHolon at 280 commits, 105 in CIRISOntology at 104 and 17 in RATCHET at 16, 7 of them in two. No row cites the other 4,391 lines, 236 of them in `secrecy/lock`, a store with no record |
| rows whose every digest is held by its store | 12,987. The other 2,662 cite a file their store only names: 1,923 comparisons cite one of 388 plans, and 739 of CIRISHolon's own statements cite some of 416 files of evidence |
| rows a node can sign from the stores alone | **12,155 of 15,649**: 9,489 of the statements, 2,551 of the links and 115 of the comparisons. 832 rows are held back only because a row they cite is |

**The arithmetic that sizes it.** 12,155 rows at 0.71 ms to sign and 2.64 ms through a door on a file are 9 s and 32 s.
Reading a row back, with where it is placed and whether it is concluded, is 0.10, 0.12 and 0.42 ms: 8 s for 12,155.
Making the rows of all twelve stores takes the crate of brief 1 about 1.2 s. A first pass asks for 23,520 files, 176 MB,
counting a file each time a row names it, and reading and hashing them took 1.3 s in Python. So a first pass over
everything is under a minute, a start that finds nothing to sign is about 10 s, and part 6 gives both a bar. Asking the
door for each row's state costs 3.8 ms a row, nine times what `row_concluded` costs, so the module does not ask it.

**What is already built elsewhere**, read on 2026-12-23.

| where | what it holds for this build | what it does not hold |
|---|---|---|
| CIRISServer, branch `next/0.7.7` at `81369eac`, committed at 06:45 UTC on 2026-12-23 | the module seam: `Adapter`, `AdapterContext` with the node's engine, `serve_with_adapter`. It re-exports all of CIRISPersist as `ciris_server::ciris_persist`. It pins CIRISPersist at `93404db9`, CIRISVerify at `v26.1.0` and CIRISEdge at `a52e7469`. Its own test of two nodes starts each on loopback with `--bootstrap`, which replaces the dial set the server is built with: "Neither dials a public peer" (`tests/mesh_two_node.rs`). Its tests claim a node for an owner and join the owner's second node, which then replicates with the first with no grant (`tests/claimed_node_restarts.rs`, `tests/a_second_device_joins.rs`). Those three were read at their heads and not run | no release. The newest, `v0.7.6`, pins CIRISPersist `v63.2.1`, whose Kernel places no study row. Its check that a caller is the node's owner, `owner_gate::owner_caller`, is not public |
| CIRISPersist `v63.4.1` | the door; the reads `rows_by_family`, `rows_by_signer`, `load_row`, `placement_of`, `may_receive`, `seats::row_concluded`, `accord_root::owner_of`; the held statements of a row; and the Kernel as `present::k5` | nothing in it calls `study::door` or `study::read`. No producer of a study row. No bytes for one. No read of a signer's records. These are the four things issue #1365 asks for |
| CIRISEdge at `a52e7469` | replication reads the store's own feed and asks the store whether this peer may receive each row. It names no family | read in `src/mesh/replicate.rs`, and not run |
| CIRISStatus `a2048f2` | the pattern: a crate of its own, a program of twenty lines that starts the node with its adapter | it stands on server `v0.5.206` |

The branch `next/0.7.7` moved three times on 2026-12-23 while this was written. Brief 1 read it at `0cef7e4`, pinning
CIRISPersist `v63.3.0`. At `b43c4026` it pinned `v63.4.0`, and a crate of 74 lines outside it that implements `Adapter`,
takes the node's key, drafts, signs, puts and reads was compiled against it and never run
([`node_trial/seam.rs`](node_trial/seam.rs)). From there to `81369eac` nothing under its `src/` changed, and the same
crate was compiled against it again. By 09:20 UTC it was at `d3c60c8d`, which pins CIRISPersist at `9832cee6`, one
commit after `v63.4.1` that changes how a room is read and, by its changelog, no API, and CIRISEdge at `d6e1587c`, which
was not read. Under the server's `src/` that head adds a layer that reads a small request body before a route runs, a
feature's name and a private module. The trial was run at `9832cee6` and its seventeen probes read the same
([`at_9832cee6.txt`](node_trial/at_9832cee6.txt)). The crate of 74 lines was not compiled against `d3c60c8d`.

**What is not known.**

- Nothing was sent over a link, and no CIRISServer was run. "May receive" is the store's own answer.
- Whether a row the store has concluded can later cease to be concluded. The module asks again at each start.
- Whether the door should seat the ten rows of p05 is CIRISPersist's to say. The module signs none of them.
- How two nodes of different owners come to replicate with each other was not read.
- A node's key signing a row in a room, a private room, and PostgreSQL were not tried.
- Whether a store takes a record's bytes for a study row at `federation` was not tried. At `self` it does not.
- The costs are one run on a shared machine.

## 3. Choices made here

Each is for the research lead to overrule. The first six decide what the build is; the rest decide how.

1. **The node's key signs, and the row's `sub` is the record's id.** A row says that its signer ran the checks, and it
   is the node that runs them. The module holds no person's key and asks for none. CC 2.6.1.4 gives a study row's
   `sub`: "The CWT sub is the record's id as text". A row a person signs in their own client, drafted by the node, is a
   later brief. Until 2026-12-23 this choice gave `sub` as the signer, as CIRISPersist's own producer of a content row
   gives the author and as the trial did. That was wrong, and it is mended (4.14). That the node's key signs is not
   touched by it.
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
   digest. A row that lacks one is not signed and is reported, and so is a row that cites its record. From the stores
   alone that leaves 3,494 rows unsigned today, 2,297 of them comparisons, for want of 802 files.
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
   that has left its store, a record whose head is an end, a record with two heads, and a record with a row of the
   node's own that the node has not concluded are reported, and a person decides. The entry gives the answer for the
   first, a `withdraws`, and the module does not sign one on its own.
10. **A row is not signed again because a row it cites was replaced.** The entry says such a row keeps its own state. So a
    link signed before a mend still cites the row before the mend, and a reader can see that.
11. **The read is the Kernel's function, over the rows the store concludes.** The module asks the store which rows are
    concluded and asks the Kernel's door which of those are study rows at all. It adds one rule of its own, for the
    routes: a row counts for a stranger only if every row it names does. When CIRISPersist offers the read (#1365), this
    part becomes one call.
12. **The routes serve the commons and nothing else**, and what they answer is the read a node would have that held the
    commons alone. A row at `self` is answered exactly as a row that is not held. Bytes are served only for a store
    this node itself placed at `federation`, whoever else names their digest. The owner reads the node's own stores in
    the files the module writes in the node's home. A route for the owner needs the server's owner check to be public.
13. **It stands on CIRISServer's branch `next/0.7.7`, named by its commit, until `v0.7.7` is released.** No release can
    hold a study row. The build takes the head it finds and says which. CIRISPersist is reached through the server and
    has no pin of its own here. CIRISVerify is pinned at the server's tag for one type, the CBOR value. If the two pins
    part, the build stops with a type error.
14. **A workspace of its own, `rust/node/`.** The server brings some 330 crates and a system library. The workspace of
    brief 1 keeps its two dependencies, and its gate its three minutes.
15. **The referee is new Rust with nothing of CIRISServer, CIRISPersist, CIRISVerify or CIRISKernel under it.** It takes
    a store's lines from the crate of brief 1, as the module does. It writes CBOR and takes a row's id with code of its
    own, and is held to nine row ids the trial printed and to the Kernel's 35 cases, a copy of which is kept beside it
    with its commit.
16. **The crate of brief 1 gains one function**, `Store::made`: the text `rows` would write, given back and not written.
    Its gate holds the function to the files.
17. **The measurements that need a link are run on loopback, as CIRISServer's own tests run.** Each node is started in
    a new home with `--listen` on `127.0.0.1` and `--bootstrap` naming the other node or `none`. Nothing of this
    repository's stores is placed at `federation` in them. If the research lead would have no node started outside their
    own machines, the three wait and the results say so.
18. **The build's result is written as a Study record too**, as brief 1's was: `study.rows_on_a_node`, in the field
    Method.
19. **A store is signed only as its row files say.** Where `rows.jsonl` or `waiting.jsonl` is not what the store's
    records make, nothing of the store is signed. So what a node signs is what this repository's tests have read, and a
    record edited by hand is not signed until its rows are made again.

## 4. Build, precisely

### 4.1 The files

```
rust/node/Cargo.toml            a workspace of its own: module, referee, gate, plants, links
rust/node/Cargo.lock
rust/node/rust-toolchain.toml   1.97.0, as CIRISServer's
rust/node/module/src/lib.rs     the adapter, and the configuration (4.3)
rust/node/module/src/json.rs    the writer (below)
rust/node/module/src/row.rs     a store's line to a payload (4.2); a held row to its facts (4.6)
rust/node/module/src/bytes.rs   the bytes a digest names (4.5)
rust/node/module/src/pass.rs    a round and a pass (4.4), and the files written (4.9)
rust/node/module/src/read.rs    what is held, the two views, the read (4.6, 4.7)
rust/node/module/src/http.rs    the routes (4.8)
rust/node/module/src/main.rs    the program: a node with the adapter
rust/node/referee/              4.12
rust/node/pins/                 scripts.json, cases.json, PINS_SHAPE.md, pins.sha256, and the stores the scripts use
harness/pin_node.py             writes the scripts and their stores
rust/node/gate/src/             part 5: main.rs the tests, world.rs the nodes and the calls, cbor.rs a CBOR reader
rust/node/plants/src/           part 5: main.rs the program, list.rs the faults
rust/node/links/src/main.rs     part 6: the program `owner`, CIRISServer's own `identity create`, `claim` and `login`
harness/links_node.py           part 6: F1, F2 and F5, on nodes that are processes of the program
rust/study/src/store.rs         one function more: Store::made
```

The module depends on `ciris-server` at the commit of choice 13, on `ciris-verify-core` at the tag `v26.1.0`, on
`ciris-study` by path, and on `async-trait`, `anyhow`, `axum` 0.8, `tokio`, `form_urlencoded`, `sha2` and `tracing`, for
the node's log. CIRISServer's build needs the system's `libudev` headers.

**`Store::made`.** `pub fn made(&mut self, schema: &Schema) -> Result<(String, String), Refusal>`: the text that `make`
would write to `rows.jsonl` and to `waiting.jsonl`, in that order, and nothing written. After it, `check` reads the
rows made, as it does after `make`.

**JSON.** The module reads JSON with the reader of `ciris-study` (`json::read`), which takes no name twice. It writes
with a writer of its own, by this rule and no other:

- a value has no space and no line break in it;
- an object's members are in the bytewise order of their names;
- a text is its UTF-8 bytes between two `"`, with `"` written `\"`, `\` written `\\`, and a byte below 0x20 written
  `\u00` and its two hex digits in lower case;
- an integer is in decimal, with `-` before it where it is below zero. No other number is written;
- `null`, `true` and `false`.

A file is one value and a line feed. A `.jsonl` file is a value and a line feed for each line. A route's body is one
value and no line feed. A row's id and a digest's bytes are written as 64 hex digits in lower case.

**The library** gives each of these as a function, and the adapter and the gate call the same ones: the configuration
read (4.3); what is held brought up to date (4.6); a round at an instant, given a door, a flag that stops it and,
from the gate alone, lines to take in place of those a named store makes (4.4); the read of a view, written (4.7); the
router (4.8).

**The door.** The module signs and puts through a trait of its own with those two functions. Its put answers a row
with its id, pending, or other, or an error with its text. The node's engine implements it with `Engine::sign_draft`
and `Engine::put_edition2_statement`. The gate has a second door, which wraps an engine and answers the put of a named
record as a script says.

**The adapter.** Its `start` reads the configuration and always answers `Ok`: a refusal is written in the report and
the log, and never stops the node. Its `run_lifecycle` brings what is held up to date, makes a round, and then brings
what is held up to date every 60 seconds, and makes a round at each interval where one is given, until it is told to
stop.

### 4.2 A row's payload

For a line of a store's rows the module signs one statement. `kid` and `iss` are what CIRISPersist's `signer_identity`
gives for the engine's composite signer. `draft_row` of CIRISPersist is given:

| | |
|---|---|
| `kid` | the key's thumbprint |
| `iss` | the node's identity reference: `urn:ietf:params:oauth:ckt:sha-256:` and 43 characters |
| `sub` | the line's `payload.record`: the record's id as text (CC 2.6.1.4). Until the mend of 2026-12-23, the same text as `iss` |
| row type | `scores` |
| family | the line's `payload.dimension` without the `:v1` it ends with, or as it is where it does not end so |
| payload | the map below |

The payload is one CBOR map in CIRISVerify's deterministic encoding. Every name is text. Entries are in the bytewise
order of their encoded names, which here is the order of the table. Every length is definite and every head the
shortest.

| name | value | from |
|---|---|---|
| `refs` | a map. Left out where the row cites nothing and follows nothing | below |
| `spec` | text | the line's `payload.spec` |
| `score` | the integer 1000000 or −1000000 | the line's `payload.score` |
| `author` | text | `iss` |
| `record` | text | the line's `payload.record` |
| `dimension` | text | the line's `payload.dimension` |
| `asserted_at` | an unsigned integer | the round's instant, in milliseconds since 1970 |
| `cohort_scope` | text | the store's placement, `self` or `federation` |
| `evidence_refs` | an array with one `[-16, 32 bytes]` for each digest | the line's `payload.evidence_refs`, each `sha-256:` and 64 hex, in the line's order |

`refs` has at most two entries, in this order. `also` is a map with the one entry `cites`: an array with one row
reference for each record in the line's `cites`, in the bytewise order of the references' encodings. It is left out
where the line cites nothing. `prev` is one row reference, to the row this one follows. It is left out where the row
follows nothing. A row reference is `[2, [-16, 32 bytes]]`, the bytes a row's id. There is no `head`, no `target` and
no `further_prev`.

`author` is the row's, which CIRISPersist asks of every authored family (p05). It is not the record's author: the
record names its own. The line's `payload.type`, its `needs`, its `checks` and its own `spec` are not members.

A row's id is the SHA-256 of the encoding of the array `["CEG-row/2", "scores", family, sub, author, payload]`, the
payload as a byte string: CIRISVerify's `edition2::row_id`. `sub` is in what is hashed, so one payload under two
`subs` is two rows (p20). A row a script signs by hand (4.11) has its own type where `scores` is written, and the
`sub` the script gives it. The gate signs such a row with `draft_row` itself, and the referee's id for it is held to
the one that gives.

The trial prints these bytes and ids for six rows whose every input is fixed, each under its record's id (p20): three
that name nothing, one with two digests and three cites, one with `also` and `prev`, and one with `prev` alone. This
section was held to them: [`node_trial/vectors_sub.py`](node_trial/vectors_sub.py) makes all six again from its
words, and the 26 other rows of p20. Before the mend the same was done for the six rows of p17, which have the signer
as `sub`: [`node_trial/vectors.py`](node_trial/vectors.py).

### 4.3 The configuration

`study/stores.json` in the node's home, read once when the module starts.

```
{"spec": "ciris/study-node/0",
 "every_seconds": 0,
 "blobs": ["/a/folder"],
 "stores": [{"path": "/a/checkout/fields/nature/holon/store", "place": "self"}]}
```

`every_seconds` is a whole number from 0 to 86,400, written with no fraction and no exponent, and 0, which is no
interval, where it is left out. `blobs` is a list of texts, and empty where it is left out. A store has `path`, a
text, and may have `place`, which is `self` or `federation`, and `self` where it is left out. A path, a store's or a
blob folder's, is taken as written where it is absolute, and from the node's home otherwise. A store is known by its
folder with every link, `.` and `..` resolved, as `std::fs::canonicalize` gives it.

Where the file is not there, the module signs nothing, writes nothing, and still answers the routes: a round is then
its first step alone. Otherwise the first of these that holds refuses the configuration, with `study_config` and the
word given, and no round signs anything: a round is then its first step and its last, and the report gives the refusal.

| word | when |
|---|---|
| `unreadable` | the reader refuses the file, or its value is no object |
| `member` | the object, or a store, has a member that is not named here |
| `spec` | `spec` is absent, or is not the text `ciris/study-node/0` |
| `every_seconds` | it is there and is no whole number from 0 to 86,400 |
| `blobs` | it is there and is no list of texts |
| `stores` | it is absent or no list, or an entry is no object, has no text `path`, or has a `place` that is neither word |
| `folder` | a store's path, or a blob folder, is no folder |
| `twice` | two stores are one folder |

A blob folder holds files named by the 64 hex digits of their SHA-256, directly in it.

### 4.4 A round and a pass

One round at a time. A round at the instant T is these steps in this order.

1. What is held is brought up to date (4.6). Where a family cannot be listed, nothing held is changed and the round
   is refused `study_held`, with the store's own words in the node's log.
2. `Engine::composite_signer` answers a signer, or the round is refused `study_key`. Then `owner_of`, asked of the
   node's own store for the node's `iss` as everyone reads it, answers an owner, or the round is refused
   `study_no_owner`. An error is no owner.
3. T is the node's clock, in milliseconds since 1970, read here once. A script gives it.
4. Standing. Each store's `also.json` is read: no file is no entry. An entry is a folder, taken from the store's
   folder and resolved as 4.3 resolves one, and it names the configured store that is that folder. Where the file is
   unreadable, is no list of texts, or has an entry that names no configured store, the store is refused
   `study_stands` with the word `also`. A store refused so still stands on the configured stores its entries name,
   where the file is a list of texts, and on none where it is not.
5. The order. Over and over, the first store in the configuration's order that is not yet in the order, and stands on
   no configured store that is not yet in it, is put in it. A store this never reaches is refused `study_stands` with
   the word `ring`. Every store takes part, one that step 4 refused too, and such a one keeps the word `also`.
6. A pass over each store in the order that step 4 did not refuse.
7. The files are written (4.9). They are written too where the round is refused or stopped.

A pass over a store S with its placement P is these steps in this order. Nothing is signed before step 5, and a
refusal before it leaves the node as it was.

1. No store S stands on is at `self` while P is `federation`, or `study_stands` with the word `wider`. Then every
   store S stands on was passed in this round with no refusal and was not stopped, or `study_stands` with the word
   `refused`.
2. `Store::open`, `Store::made` and `Store::check`, in that order. A refusal of the crate's is `study_store` with the
   refusal's text up to its first `:`. Where the crate cannot make the format's own schema, each store is refused so,
   with those words. Anything the check finds is `study_store` with the word `check`. Then the
   store's `rows.jsonl` and `waiting.jsonl`, a file that is not there read as empty, are byte for byte the two texts
   made, or `study_store` with the word `stale`. The crate's whole words go in the node's log.
3. No line's `record` is the `record` of a line of a store that reached this step earlier in the round, or
   `study_twice` with the first such record. So a record's id names one line among the stores of a round.
4. The plan, made for every line before anything is signed. For each line L, in the store's order, K is L's
   `dimension` and `record`, `mine` is the entries (4.6) signed by the node's `iss` whose `dimension` and `record`
   are K, and A is what the read (4.7) of the node's view answers for the node's `iss` and K. The first of these that
   holds decides L:
   1. An entry of `mine` has a `cohort_scope` that is not P: the store is refused `study_placement` with L's record.
      The door takes a study row at any of the seven scopes of CC 2.1 (4.6), so a row of the node's own key that was
      signed elsewhere can be at a third.
   2. An entry of `mine` is not presented, or is not concluded in the node's view: L is `unsettled`.
   3. A is an end: L is `ended`. A is no answer: L is `split`.
   4. A is one head h, and h says what L says: L is `unchanged`, and h is L's row. It says so where h is a plain
      row; its payload's `score`, `spec` and `evidence_refs`, in order, are L's; every row it cites has an entry
      signed by the node's `iss`; and the `record`s of those entries, put in bytewise order, are the list of records
      L cites.
   5. Otherwise L is to be signed, following h where there is one. First every digest of L is held (4.5), or L is
      `not_held`. Then every record L cites has a row in this round, or L is `cites_unsigned`: the row of its line,
      which is above L or in a store passed earlier in this round, where that line is `unchanged` or to be signed.
      A line that is `ended`, `split`, `unsettled`, `not_held` or `cites_unsigned` has no row in the round, whatever
      rows the node holds for its record. Neither has a line of an earlier store that was to be signed and was not,
      nor any line of a store that was refused before step 5, one its plan had found `unchanged` among them: such a
      store reports no line (4.9). Only a handed line can cite one of those: a store that stands on that store is
      refused in step 1.
      Then the Kernel's `study::door`, asked of the facts 4.6 would give the row, answers nothing, or the store is
      refused with the door's own word and L's record.
5. Signing, for each line to be signed, in order. The flag is asked before each such line and nowhere else, so a
   pass with nothing to sign is never stopped. Where the flag says stop, the pass is stopped here, and so is the
   round. Otherwise: the payload of 4.2, citing the rows step 4 found; `draft_row`; the door's sign; the door's put.
   The put answers `Row` with the id of the statement signed (`RowId::of_statement`), or the pass stops here, refused
   `study_door`: with the error's own text, with `pending` where the answer is `Pending`, and with `other` for any
   other answer, a `Row` with another id among them. An error of `draft_row` or of the door's sign is refused the same
   way, with its text. The row's entry is made at once (4.6), and it is L's row.
6. Where P is `federation` and the pass reached step 5, the bytes the store serves are set (4.5). A pass that was
   stopped or refused in step 5 reached it.

Where a round is stopped, no later store is passed. Where a put is not answered `Row`, `stopped_at` is L's record,
as it is where the flag stops the pass.

**Lines handed to a round.** The gate can hand a round the text of a `rows.jsonl` for one store. Step 2 of that
store's pass is as written, and where it passes, the lines of the text take the place of the lines made, from step 3
on. The report's counts stay those of the lines made. A handed line has every member a store's line has, each of its
kind. The handed lines are the store's lines for `gone` (4.9) too. A text that is not such lines is an error of the
script, and no script hands one. The module refuses its store `study_store` with the word `check`, and gives no
counts for it, where a line is no JSON object, or lacks a member that a round reads, or has it of another kind:
`cites`, a list of texts; `payload`; and the payload's `dimension`, `record` and `spec`, each a text, its `score`, an
integer of 64 bits with its sign, and its `evidence_refs`, a list of texts that are each `sha-256:` and 64 hex in
lower case. A round reads no other member, so a line's `needs`, its own `spec` and its payload's `type` are not looked
at. A text is cut into lines as a store's `rows.jsonl` is: an empty line is passed over, and a text with no line is no
lines and is taken. Two lines of one record are both signed. The referee's author tried 56 such texts on 2026-12-23,
and the module answered each as the referee does, call by call. No pin holds them.

`Store::check` holds that a line a line cites is above it or in a store this one stands on. No line of the twelve
stores cites a line below it.

### 4.5 The bytes a digest names

A source has a digest where its file is there and the SHA-256 of the file's bytes is the digest, whatever the file is
named. For a digest D of a line of a store, the sources are asked in this order, and D is held where one has it:

1. the store's `records/RECORD.json`, where D is the line's first digest;
2. the file at the `path` that the last line of the store's `files.jsonl` with the digest D gives, taken from the
   store's folder;
3. the file named by D's 64 hex digits in each blob folder, in the configuration's order.

A file is read and hashed each time it is asked.

**The bytes a store serves.** At step 6 of a pass over a store at `federation`: for each line that has a row, and each
digest of it that is held, the file of the first source that has it. A line has a row where it is `unchanged` or was
signed in this pass. Two lines can hold one digest from two files, and the store then serves it from each, in the
lines' order. That replaces what the store served before. A store at `self` serves nothing. A store whose pass did not
reach step 5 serves what it served before, which is nothing where it has had no such pass since the module started.

### 4.6 What is held, and the two views

The module keeps, in memory and nowhere else, one entry for each row the node holds in the four families. Bringing
what is held up to date is, in this order: `rows_by_family` for each of the four families; an entry dropped where its
id is no longer listed; an entry made for each id listed that has none; and `row_concluded` asked again of each entry
for which it has not yet answered true. Until the mend of 2026-12-23 the `record` of each ending row was then taken
anew from the row it names. It is the row's own `sub` now, and no fact of an entry is taken from another entry.

No script has an id go from the list, because no door of the pinned store drops a study row. `drop_held_row` drops a
row whose fold state gives a reason, and the store keeps no fold state for a study row: asked on 2026-12-23, at
`9832cee6`, for one that waited and for one concluded, it dropped neither. `drop_erased_row` is called for the row of
a small file alone. So that an entry is dropped is the module's rule, and no test holds it. What a node is to do with
a record whose row a later store erases is not decided here.

An entry is made with `load_row`. Where that gives anything but a row, the id has no entry, is counted as unread, and
is tried again the next time: a row whose signer's key record the store does not hold is one (p19). An entry keeps the
row's payload, which 4.4 and 4.8 read for its `spec`, its `asserted_at` and its digests. A row's facts:

| fact | from |
|---|---|
| id, signer, family, row type, `sub` | the row as `load_row` presents it |
| the rows it names, each with its role | its `refs`, as `load_row` gives them: `prev`, `target` and `also:cites` (p18). The rows it cites are those under `also:cites` |
| act | the row type: `scores` is plain, and `supersedes`, `recants` and `withdraws` are themselves. Any other type: the wire is not in order, and for the facts below the row is read as a plain row |
| `dimension` | the family and `:v1` |
| `record` | for a plain row or a `supersedes`, the payload's `record` where it is a text, and otherwise none. For a `recants` or a `withdraws`, the row's `sub`, whatever text it is, an empty one too: CC 2.6.1.1 says it is its target's, which is the record's id, and CIRISPersist lets such a row carry no `record` (p18). Nothing is taken from the row it names, and such a row always has a `record` |
| the wire is in order | the family is one of the four; and for a plain row or a `supersedes`, the payload's `dimension` is the family and `:v1`, and where the payload's `record` is a text the row's `sub` is that text (CC 2.6.1.4) |
| score | the payload's `score` divided by 1,000,000 where that is exact, and otherwise 0. None where it is absent |
| length of `record` | the bytes of `record`, or none where there is none |
| count of evidence | the entries of the payload's `evidence_refs`, or 0 |
| scope | the payload's `cohort_scope` where it is a text, or none |
| in the commons | `placement_of` answers the commons, for everyone. An error is no. Asked once, when the entry is made |
| concluded by the store | `seats::row_concluded` answers true. False or an error is no: for a row that names a row it does not hold the store answers an error, `waiting on` that row, and no script has it answer false. Asked when the entry is made, in step 5 of a pass too, and again each time what is held is brought up to date, until it answers true |

Which rows these facts are ever asked of is the node's door's to say, and the build tried it at CIRISPersist
`9832cee6`. It takes a plain row with no `score`, no `record`, no `dimension`, no `evidence_refs` or no `spec`, a
`spec` of any text, a `record` of any length, and a row of the type `delegates_to`. At `v63.4.2` it takes a study
row under any `sub`: an empty one, one of 130 bytes, one that is not the row's `record`, and on an ending row one
that is not its target's (p20). So that a row's `sub` is its record is the module's to hold. It refuses a study row with no
`cohort_scope` or one that is none of the seven, a `score` outside ±1,000,000, a `dimension` that is not the family
and `:v1`, an `evidence_refs` that is empty, a family that is not one of the four, a `supersedes` with no target, an
ending row with a `record` of its own, and a row that cites one row twice. `placement_of` answers the commons, for
everyone, for a row at `federation`, at `species` and at `biosphere`: CIRISKernel's table of scopes, `SCOPES`, at
`54c3d513`. The other three scopes, `family`, `community` and `affiliations`, each need a member more that names the
family or the community. The module signs at none of them, and no script does.

A view is a set of entries. In a view, the rows presented are those for which the Kernel's `study::door` answers
nothing.

- **The node's view** is every entry. A presented row is concluded there where the store concludes it and every row it
  names that has an entry is presented and concluded there.
- **The commons view** is the entries in the commons. A presented row is concluded there where the store concludes it
  and every row it names has an entry in this view that is presented and concluded there.

Each rule starts with no row concluded, and a row is added where the rule holds, until none can be added. In the
commons view a study row that names a row with no entry there is not concluded, though a node that held the commons
alone might conclude one that names a row of another family. The module signs no such row.

### 4.7 The read

For a view, `k5::study::read` is given the rows presented, each with its facts, and which of them are concluded, and
answers for each signer, `dimension` and `record`: one head, an end with the row that ends it, or no answer with its
heads. The module adds nothing to the answer and takes nothing from it. A round reads the node's view. The routes read
the commons view.

A `recants` or a `withdraws` is read in the group its own `sub` names. Where that is the group of the row it names, and
it is that group's one head, it is the record's end. Where it is another, it ends nothing of the row it names: it is a
head of the group it names itself, and the Kernel's case "a recants of another record acts in its own group only" is
that. A plain row or a `supersedes` whose payload's `record` is a text other than its `sub` is in no group: the wire
is not in order, the Kernel's door answers `study_row_family`, and the row is held and not read. One whose payload
has no `record` that is a text has no `record`, whatever its `sub`: the Kernel's door answers `study_row_record`.

**A read, written** is one line for each answer, in the bytewise order of signer, then `dimension`, then `record`:
`{"answer", "dimension", "record", "rows", "signer"}`. `answer` is `one`, `ended` or `no_answer`. `rows` is a list: the
head, the row that ends the record, or the heads in bytewise order.

### 4.8 The routes

All under `/study/v1/`, all `GET`, on the node's read listener. They answer from the commons view as it was when what
is held was last brought up to date or a round last ended, whichever came later: a row a round signs is served once
that round has ended. `blob` alone reads what the stores serve as it is when the request comes. Until what is held has
been brought up to date once, every request under `/study/v1/`, and the one to `/study/v1` itself, is answered 503
with `{"refused":"not_ready"}`, whatever its path. A request with another method, or to a path that is not `/study/v1`
and does not begin with `/study/v1/`, is left to the node's router. A row is served where it is presented and
concluded in the commons view. JSON is `application/json`.

A path is a route's where it is `/study/v1/status`, `/study/v1/records` or `/study/v1/record`, or `/study/v1/row/` or
`/study/v1/blob/` and one piece more that is not empty and has no `/` in it. The piece is read as the request writes
it, with nothing decoded. Every other path is no route, `/study/v1` with nothing after it among them, and is answered
before its query is read.

A query is read with `form_urlencoded`. A request is ill-formed, and is answered 400 with `{"refused":"bad_request"}`,
where a parameter is there twice, a parameter is not named for its route, one that is not in square brackets below is
missing, or:

- `signer` is not 1 to 256 bytes, each from 0x21 to 0x7e;
- `dimension` is not one of the four names with `:v1`;
- `record` or `after` is not 1 to 128 bytes;
- `limit` is not 1 to 4 decimal digits that name a number from 1 to 1000;
- ID or DIGEST is not 64 hex digits in lower case.

Everything else that cannot be answered is 404 with `{"refused":"not_found"}`, the same bytes for every cause: a path
that is no route, a record with no answer in the view, a row that is not served, a digest with nothing to serve.

| route | answers |
|---|---|
| `status` | `{"iss", "rows", "spec"}`: the node's `iss`, or null where it has no key; the count of entries in the commons view; and `ciris/study-node/0` |
| `records?signer=S&dimension=D[&after=R][&limit=N]` | `{"next", "records"}`: the answers of the read for that signer and dimension, by `record` in bytewise order, those after R where it is given, at most N, and 100 where it is not given. `next` is the `record` of the last one given where more follow, and null otherwise. A signer with nothing in the view gets no record, and 200. Each record is `{"answer", "dimension", "record", "rows"}`, as 4.7 writes them. For `one` it has also `score`, 1 or −1, and `digest`, the head's first digest as `sha-256:` and 64 hex |
| `record?signer=S&dimension=D&record=R` | `{"record"}`: one such record. For `one` it has also `asserted_at`; `evidence`, every digest in order, each as `sha-256:` and 64 hex; `prev`, the row the head names under `prev`, or null, and a `supersedes` names its row under `target` and so has none; and `cites`, for each row the head cites, in the bytewise order of their ids, `{"dimension", "record", "row", "signer"}` |
| `row/ID` | the signed statement of a served row, as the node holds it: `application/cose`. Where the node holds more than one statement for the row, the first its store gives |
| `blob/DIGEST` | the bytes, as `application/octet-stream`, where a store serves the digest (4.5) and a file it serves it from, read and hashed again, still has it. The stores are asked in the configuration's order, and a store's files in its own |

### 4.9 The files written

Three files in the node's `study` folder. They are written at the end of each round. Once the module has made a
round, each is written again when what is held is brought up to date outside a round and its bytes would differ.
Outside a round the report keeps what the last round gave for `at`, `refused`, `stopped`, `stores` and `gone`, and
`wanted.jsonl` stays as that round left it. Each file is written under another name in that folder and then moved into
place. Where there is no `stores.json`, none is written, and the files an earlier configuration left stay as they
were. Starting the module writes none and removes none: a refused configuration shows at the end of the next round.

**`report.json`**, one object:

| member | value |
|---|---|
| `spec` | `ciris/study-node/0` |
| `iss` | the node's `iss`, or null where it has no key |
| `at` | the T of the last round, since the module was started, that reached step 3, or null |
| `refused` | null, or `{"code", "words"}` where the configuration or the last round was refused |
| `stopped` | true where the last round was stopped, and false otherwise |
| `stores` | a list in the configuration's order, each as below. Empty where the configuration was refused |
| `signers` | a list in the bytewise order of `iss`, each `{"concluded", "iss", "rows"}`: the count of that signer's entries, and of those presented and concluded in the node's view |
| `gone` | a list of `{"dimension", "record"}`, in the bytewise order of `dimension` and then `record`: each one the node's own key has an entry for and no line of a store has. An ending row's `record` is its `sub` (4.6), so a `sub` that never was a record of a store is listed too, an empty one among them. Null where the configuration or the last round was refused, or a store did not reach step 4 of its pass in it |
| `unread` | the count of ids listed that have no entry |
| `names_no_entry` | the count of entries that name a row that has no entry |

A store:

| member | value |
|---|---|
| `path`, `place` | the path as the configuration writes it, and `self` or `federation` |
| `records`, `lines`, `waiting` | the counts of record files, of lines made and of waiting lines made. Null where the store did not pass step 2 |
| `refused` | null, or `{"code", "words"}` |
| `stopped_at` | null, or the record of the first line that was to be signed and was not |
| `signed`, `followed` | the records of the lines signed, in the order signed: those that follow nothing, and those that follow a row |
| `unchanged` | a count |
| `ended`, `split`, `unsettled`, `not_held`, `cites_unsigned` | the records of those lines, in the store's order |

Where a store is refused before step 5, or is not passed, each of its lists is empty and `unchanged` is 0. Where it
is not passed, its counts are null, and so is its `refused` unless step 4 or step 5 of the round refused it.

**`records.jsonl`**: the read of the node's view, written (4.7).

**`wanted.jsonl`**: one line for each digest that a line reported `not_held` lacked in the last round, once, in the
bytewise order of the digests. A store refused before step 5 reports no line, and nothing of it is wanted. A line is
`{"at", "commit", "digest", "repo", "store"}`. `store` is the path, as written, of the first store in the
configuration's order with such a line. `repo`, `commit` and `at` are the texts that the last line of that store's
`files.jsonl` with the digest gives, each null where it gives none or there is no such line. `digest` is `sha-256:`
and 64 hex.

### 4.10 Refusals

| code | words | when | what is left |
|---|---|---|---|
| `study_config` | one of the eight of 4.3 | the module starts | no round signs anything |
| `study_held` | none | step 1 of a round: a family could not be listed | nothing is signed |
| `study_key` | none | step 2 of a round | nothing is signed |
| `study_no_owner` | none | step 2 of a round | nothing is signed |
| `study_stands` | `also`, `ring`, `wider` or `refused` | steps 4 and 5 of a round, step 1 of a pass | nothing of this store is signed |
| `study_store` | the crate's word, `check` or `stale` | step 2 of a pass | nothing of this store is signed |
| `study_twice` | the record | step 3 | nothing of this store is signed |
| `study_placement` | the record | step 4 | nothing of this store is signed |
| `study_row_family`, `study_row_score`, `study_row_record`, `study_row_evidence` | the record | step 4, the Kernel's own codes | nothing of this store is signed |
| `study_door` | the error's text, `pending` or `other` | step 5 | the rows signed before it stay, and the next round goes on from them |

Words that are none are written as an empty text. A refusal of a store stops no other store but those that stand on
it. A refusal of a round is the report's, and a refusal of a store is that store's. No script reaches `study_held`:
a store in the gate lists every family.

### 4.11 The scripts

A script is a list of calls on one, two or three nodes, and the pins hold every value after every call: the payload
bytes and the id of each row signed in it, in order; the bytes of each file of 4.9; and for a read or a request, the
answer. [`PINS_SHAPE.md`](../../rust/node/pins/PINS_SHAPE.md) says how each is written, and `harness/pin_node.py` writes
the scripts. The stores a script uses are small and are made for it, under `rust/node/pins/stores/`. The gate copies
them into the node's home, and a script names them by paths from there. A call is one of:

- the module started on a node, with a configuration or with none. Started again, it holds nothing from before but
  what the node's store holds;
- a round at an instant: with the node's door, with the gate's door told how to answer the put of a named record, or
  with a stop after a number of rows. A put the gate's door answers by such a rule is not counted toward the stop;
- a round in which the lines of a named store are written by hand (4.4);
- an edit of a store: files written or removed, and then its two row files made again by `ciris-study`, or left as
  they were where the script says so;
- a statement signed by hand with a named key, for the rows the module never signs. It is drafted with `draft_row`
  from a payload the script gives member by member (p18), so its id can be made again. Its `sub` is its `record`
  where the script gives no other, and a row with no `record` is given one. An ending row is given its target's,
  but in a script that is about another `sub`. It is put through the door of the nodes the script names, with the
  key's record first or without it;
- a statement signed earlier in the script, put through a node's door;
- what one node holds carried to another: its key records, and then every statement the first says the second may
  receive, in the order they were put;
- what is held brought up to date;
- a read of a view, written;
- a request to a route.

| script | what it covers |
|---|---|
| three | two statements and a link that cites both. A round signs three rows. A second signs none. Started again, a third signs none |
| a mend | a record's bytes change: one row with `prev`. The link that cites it is not signed again |
| a score turns | a record fails a rule and is signed at −1, is mended and followed at +1, and fails again and is followed at −1 |
| a store on a store | cites across two stores, named in the configuration in the other order; a store whose ground was refused; a ring; an `also.json` that names no configured store |
| the extremes | a row with 24 cites, a row with 17 digests, a chain of six |
| waiting | a record that waits gets no row |
| not held | a cited file in the store, in a blob folder, in neither, and in a blob folder under the right name with other bytes; a line that cites a line not held; the list of files wanted |
| placement | `federation` on `self`; a placement changed after the first round |
| stale | a store whose `rows.jsonl` is not what its records make; one whose `waiting.jsonl` is not; one the crate refuses; one its check faults |
| twice | a record's id in two stores |
| the configuration | no file; each of the eight words; each of the three left out; a path from the home and an absolute one; one folder under two names |
| no key, no owner | a node with no composite key, and a node with no owner binding: each signs nothing |
| ends and splits | a `withdraws` and a `recants`, each with its target alone and its target's `sub`, a `supersedes`, and a second head, each signed by hand: reported, and nothing signed but after the `supersedes`, which the next round follows |
| unsettled | a row of the node's own, signed by hand, that waits on a row not held: its line is not signed again. Once that row is held, the line is unchanged |
| gone | a record removed from its store: reported |
| the Kernel's door | each of its four refusals, on a line written by hand; and a row the node's door seats and the Kernel refuses, signed by hand: held, and not read |
| the door refuses | in one round over three stores, the gate's door answers the second row's put with an error, with pending, and with other: each time one row stays and the report names the record. The next round is refused one of them again, and the third signs the rest |
| stopped | a round stopped after its second row; the next signs the rest |
| another signer | rows of a second key at the node: read apart; and a row whose signer's key record is not held: unread |
| a second node | the same owner's node, and a stranger's, at `self` and at `federation` |
| the commons | every route, and every way a request is ill-formed, on a node that holds rows at `self` and at `federation`, a row that waits, a row at `federation` signed by hand that cites a row at `self`, a row at `self` that follows a row at `federation`, and a stranger's row at `federation` that names a digest of a store at `self` |
| another placement | rows signed by hand at a third placement. A row of the node's own key at `species` for a record of a store at `federation`, and an end at `federation` of a record of a store at `self`: each store is refused for the placement, and the second is not reported as ended. A loose key's rows at `species` and at `biosphere`: in the commons, and a stranger's node may receive them |
| not read | rows the node's door seats and the Kernel's door refuses, signed by hand at `federation`: a plain row with no `score`, with no `record`, with an empty one, with one of 65 characters that is 130 bytes, with no `dimension`, with no evidence, and a row of the type `delegates_to`. Each is held, and none is read or served. A row with no `spec` is read. A record of 64 such characters may be asked for, and one of 65 may not |
| a supersedes at the head | a record whose head is a `supersedes`: the route gives it with no `prev`. The next round follows it, and the route gives that |
| what a head says | a head signed by hand with the node's own key that differs from its line in one thing: no `spec`, another `spec`, a cited row of another signer, one cited record fewer. Each line is signed again. A head that differs in nothing is left, and is the line's row |
| an own row not read | rows of the node's own key that the Kernel's door refuses, signed by hand: each line is unsettled |
| a score turns alone | a conclusion whose ground is replaced by a weaker record: its own file is as it was, and its score turns to −1. Both lines are signed again |
| cites a line with no row | a link whose file changes after a record it cites was ended, in its own store and in a store it stands on: reported, and not signed. Until its file changes, the link is left |
| refused and still standing | a store whose `also.json` names a configured store and a folder that is none, in a ring with that store: one is refused `also` and the other `ring` |
| served when stopped | a store at `federation` serves the bytes of its lines that have a row, where its pass was stopped and where the door refused a put. A put that a rule answers is not counted toward the stop |
| a row with another id | the gate's door answers a put with a row whose id is not the statement's: the pass stops there |
| wanted when refused | lines that lack a file, in a store the door refuses a put of, and in one the Kernel's door refuses a line of: reported and wanted in the first, neither in the second |
| wanted by two stores | two stores lack one file, and the one named first in the configuration is passed second: the file is wanted once, for the store named first |
| served from two files | a digest two lines of a store hold from two files: served while either file still has the bytes |
| evidence in another order | a head signed by hand with the node's own key whose digests are its line's in another order: the line is signed again. A head with them in the line's order is left |
| lacks a file and cites a line with no row | a line that lacks a file and cites a line with no row: reported as lacking the file, and the file is wanted |
| also with an entry that is no text | an `also.json` whose texts each name a configured store, with an entry that is no text: the store is refused `also`, and the store it names is passed |
| a second blob folder | a file that only the second blob folder holds: its line is signed, and a store at `federation` serves it |
| no longer served | a record of a store at `federation` stops naming a file: the next round signs the record again, and the store no longer serves the file, which is still where it was |
| a refresh before a round | what is held is brought up to date before the module has made a round: no file is written. After a round it is. A module started again writes none until its own first round |
| unchanged in a refused store | a line handed to a store cites a line of an earlier store, whose plan found that line unchanged before the store was refused for a placement: the line has no row in the round, and the handed line is reported as citing a line with no row |
| another sub | rows of a second key signed by hand at `federation` under a `sub` that is not their record: the signer's name, as the build before the mend had it; another record's id; an empty one; and a `supersedes` of a row that is read, under the signer's name. Each is held, and none is read or served. The row the `supersedes` names stays the record's one head |
| an end under another sub | ending rows of the node's own key signed by hand whose `sub` is not their target's. A `withdraws` under the signer's name: the record it names is not ended, and the read has an end for a record with that name for its id. A `recants` under the id of another record of the store: the record it names is not ended, and that other record is split. A `withdraws` under an empty `sub`: held, and not read. A `recants` under its target's `sub` ends the record |
| an own row under another sub | a row of the node's own key for a line's record, signed by hand under the signer's name, which says what the line says: the line is unsettled, and nothing is signed for it. The store's other line is signed |
| an end that waits | a `withdraws` of the node's own key, signed by hand under a line's record, that names a row the node does not hold: it is held and not concluded, and the line is unsettled. Once the row it names is held, it is the record's end. Before the mend such a row had no record until its target was held, and its line was read as if it were not there |

### 4.12 What the referee is

`rust/node/referee`: a crate that depends on `ciris-study`, for a store's lines, and on `sha2`, and on nothing of
CIRISServer, CIRISPersist, CIRISVerify or CIRISKernel. It holds a model of a node in structures of its own: the keys
held; the rows held, each with its payload bytes, its id, its placement and the rows it names; and the configuration,
the round, the bytes, the two views, the read, every route's answer and the three files as 4.3 to 4.9 state them,
written a second time. It writes CBOR and JSON, and takes a row's id, with code of its own. It runs every script and
writes the pins. It has no node's router: a path that 4.8 leaves to the node it answers as one that is no route, and
no script asks one.

Its model takes four things as given, and the gate's tests hold the node to each: the door takes every row the module
signs and every row a script signs by hand; a store lists a row it was given, and gives it as a row once it holds the
key record of its signer (p19); a store concludes a row where it gives it as a row and holds and concludes every row
the row names; and a row is in the commons where its `cohort_scope` is `federation`, `species` or `biosphere`, and a
node may receive such a row whoever it is, and a row at `self` where it is the signer or a node of the signer's
owner. No script signs a row at any other scope, has an owner sign a study row, or signs by hand a row the door
refuses (4.6).

Its test files hold it to things it does not compute: the encodings of RFC 8949's appendix A that use the forms 4.2
uses; the 32 row ids p20 printed at `v63.4.2`, each made again from the trial's inputs under the `sub` it was signed
with, 14 of them with the payload's bytes beside the id: the six of p17, three of those with `refs`, seven acts
signed by hand, and the store's own draft of a `withdraws`; and, for its read, the 35 cases of the Kernel's
`tests/fixtures/study.json`, kept beside it byte for byte with the commit it came from (`54c3d513`; SHA-256
`16a45fde…118d29351`).

Until the mend of 2026-12-23 the referee was held to nine row ids of p02, p04 and p17, each with the signer as `sub`.

A signature is not pinned: the pins hold a statement's row id and its payload, and not its bytes.

### 4.13 What the build mended here

The brief was shown before any code. These are the places the build changed its words, each marked in place above.

Found by trying the node's door, which the trial had not asked:

- The commons is three scopes and not one: `federation`, `species` and `biosphere` (4.6, 4.12). A row of the node's
  own key can be at a third placement, and its store is then refused (4.4).
- What the door takes and what it refuses of a study row (4.6). A row with no `cohort_scope`, and a row that cites one
  row twice, cannot be held, so the module's care for each is never reached.
- A row signed by hand with another type has that type in its id (4.2).

Found by the referee's author, who had the brief and not the module, as places where two builders could differ. The
referee took one reading of each and marked it; the module had taken the same in every one that a script reached, and
the words now say it:

- an entry made in a round is asked `row_concluded` at once (4.6), and the routes answer from what a round left (4.8);
- the flag is asked only before a line to be signed (4.4); a rule's put is not counted toward the stop (4.11);
- a store refused `also` still stands and keeps its word (4.4); `gone` is null where the configuration is refused
  (4.9); a store that is not passed keeps the refusal of step 4 or 5 (4.9);
- `evidence` is written as `digest` is (4.8); `/study/v1` itself is no route (4.8); a `supersedes` at the head has no
  `prev` (4.8);
- starting the module writes no file (4.9); `wanted.jsonl` follows the lines reported (4.9);
- the handed lines are the store's lines for `gone` (4.4);
- and from the author's reading of these mends: a blob folder's path is taken as a store's (4.3); a line of an earlier
  store that was to be signed and was not has no row, and a handed text that is no lines gives no counts (4.4); the
  door takes a `spec` of any text, and three scopes are signed at by no one here (4.6); a path that is not under
  `/study/v1` is not the module's (4.8).

Found while the module was written: `tracing` is a dependency (4.1); a family that cannot be listed refuses the round
`study_held` (4.4, 4.10); a `Row` with another id, and an error of the draft or the sign, are `study_door` (4.4); a
store whose schema cannot be made is refused `study_store` (4.4); where the node holds two statements for a row,
`row/ID` gives the first (4.8).

One fault of the module's was found by the referee's reading and no script: a digest that two lines hold from two
files was served from the first file only (4.5). The module was mended and a script added. Thirteen scripts were
added for these mends, and the table of 4.11 has them.

Found by the planted faults: of 219 faults the 34 scripts caught 211. Six of the other eight were places no script
reached, and a script was added for each: the order of a head's digests, a line that lacks a file and cites a line
with no row, an entry of `also.json` that is no text, a second blob folder, a file a store stops serving, and a
refresh before a round. The referee had each as the module did, with no change to it, and the pins of the 34 scripts
before them are byte for byte as they were. The other two were changes no script can show, and part 5 names them: an
entry kept when its row is no longer listed, and an error of `row_concluded` taken as true (4.6). The gate gained one
thing of its own for a plant: N5 holds the interval the module takes from a configuration.

Found by the referee's author on its last pass over these words, with the module still unseen: step 4 did not say
whether a line that a plan found `unchanged` keeps its row where its store is then refused. The referee had taken
that it does not, and so had the module. The words now say it (4.4), and a script holds it: the forty-first. The
author also tried 56 handed texts that are not a store's lines, or are so only in a corner. The words said the
module refuses each. The referee refused some and took others, and the module did the same with every one, so the
words now say which (4.4). Four of the referee's marks were left then, in places that no script reaches, and its
`README.md` names them. The mend of a row's `sub` left a fifth (4.14).

Found by the first measurements: F1 was first read with the second node joined by `claim-remote`, and no row reached
it. Joined by pairing, every row did. The brief had not said which, and part 6 now names both. The driver and the
program `owner` were not in the list of files (4.1). The build's own statement adds a row to the twelfth store, so a
node given the twelve stores as they are committed signs 12,156 of 15,650 rows, where every number above is of the
stores before it: 12,155 of 15,649. CIRISServer tagged `v0.7.7` while the last runs were made, at `213aa37c`, with the
`src/` of the commit built on. By choice 13 the module then names the tag. It was moved in the commit after the
build's, and the results say what the tag gave.

### 4.14 The mend of a row's `sub`

Found on 2026-12-23, after the build was pushed and before any row left a test machine: the build gave every row
the signer as its `sub`. The grammar gives the record's id (CC 2.6.1.4), and an ending row its target's (CC
2.6.1.1). Part 2 has the words. What the mend changes, each marked in place above:

- **What is signed (choice 1, 4.2).** A row's `sub` is the line's `record`. Every row id changes with it, since `sub`
  is in what is hashed, and no payload does but through the ids of the rows it names.
- **What is read (4.6, 4.7).** A row has the fact `sub`. For a plain row or a `supersedes` the wire is in order only
  where the `sub` is the payload's `record`. The `record` of a `recants` or a `withdraws` is its own `sub`, and is no
  longer taken from the row it names. So nothing is taken anew when what is held is brought up to date.
- **What a script signs by hand (4.11, `PINS_SHAPE.md`).** A `sign` gives a `sub`, or has its `record` for one.
- **What the referee is held to (4.12).** The rows of p20, which the store printed under these `subs`.
- **Four scripts more (4.11):** `another sub`, `an end under another sub`, `an own row under another sub` and
  `an end that waits`.
- **What `gone` lists (4.9).** An ending row of the node's own key has its `sub` for a `record`, so `gone` lists a
  `sub` that is no line's: the signer's name, an empty text. The script `an end under another sub` holds both.
- **A line can be unsettled by an ending row that waits (4.4).** Such a row of the node's own key is among the line's
  own rows from the time it is held, and until the store concludes it the line is unsettled: the script
  `an end that waits`. Before the mend it had no record until its target was held.
- **A mark of the referee's.** The table of 4.6 gave no `record` for a row whose type is none of the four. The
  referee's author took the payload's `record` where it is a text, as for a plain row, and marked the place. The
  module did the same. The table now says it. A script signs such a row with another key (`not read`), and no pin
  shows the choice: it would show for such a row of the node's own key, as an unsettled line or in `gone`.
- **The gate's own count (N5)** asks of every row the module signed that the `sub` the node holds it under is its
  payload's `record`.

What the mend does not do:

- **It carries no row over.** A node that ran the build before the mend holds rows of its own key under its own name.
  The mended module reads none of them, reports each of their lines as unsettled, and signs nothing for those
  lines: the script `an own row under another sub` is that. No node outside one test machine ran that build, so
  nothing was built to carry such rows over, and such a node starts again with an empty store.
- **It asks nothing of an ending row's `sub` but to read it.** An ending row whose `sub` is not its target's is held
  and read, in the group it names. The entry says such a row is not refused.
- **It does not wait for the store.** CIRISPersist asks nothing of a study row's `sub` at `v63.4.2` (p20). Whether
  its door will come to hold a study row to its `sub` is not known here. A door that does will refuse what the module
  already leaves unread.

Whether a `recants` or a `withdraws` also carries a `record` of its own in its payload is asked in CIRISConstitution
#296 and is open. The mend reads the same under either answer: the row's `sub` is its target's in both.

## 5. Done when

The gate is one program, `rust/node/gate`, built for release. It prints a line a test and a last line with the count,
and it ends with 1 where a test is red. A test that looked at nothing is red. It is green twice, every line equal
across the two runs but the cost's. `gate --show SCRIPT` runs one script and prints what each call gave: it is for
reading a script, and is no test. Its nodes are engines in memory with keys made from fixed bytes, each with an owner
and an owner binding as the trial made them, joined to nothing. Nothing it signs leaves the process.

| test | green when |
|---|---|
| N1 the pins are the referee's | the referee, run again, writes the committed pins byte for byte, and `pins.sha256` checks |
| N2 the referee against what it does not compute | 4.12 |
| N3 the scripts | after every call, the rows the module signed have the pinned payload bytes and ids in the pinned order, the door took each, and each file of 4.9, each read and each route's status, content type and body are the pinned bytes. For `row/ID` the body is the statement the node holds, and its row id is the pinned one |
| N4 the stores | all twelve at `self` on one node, named by paths from a home made for it: for each store the records signed, `not_held` and `cites_unsigned` are the lists the gate takes itself from the stores' files; a second round signs nothing, and every line signed in the first is `unchanged`; the three files after each round have the SHA-256 the referee gives |
| N5 the gate's own count | with a CBOR reader of the gate's own, for every row N3 and N4 signed: the payload has the members of 4.2 and no other; its first digest is the SHA-256 the gate takes of the record file; every digest's bytes are found by the gate's own search; every row it cites was signed above it or held before; the `sub` the node holds it under is the payload's `record`; none is in the commons while a row it names is not. And wherever a script starts the module: the interval it takes is the one the gate reads in the configuration, and none where the configuration is refused or gives 0 |
| N6 concluded | for every row of every script, and of N4: the entry says concluded exactly where `row_concluded` answers true, asked after every round and every refresh, and at a script's end exactly where the door's `submit_voice` answers `Seated`. It is red where no script shows a row that is not concluded |
| N7 a second node | what the first node holds, carried to the second: the same owner's node holds and concludes every row at `self`; a stranger's holds none at `self` and every one at `federation`. The second node's read for the first's `iss` is the first node's own: of its node's view at the same owner's node, and of its commons view at a stranger's |
| N8 the commons | for a row at `self`, its statement and its bytes, each route's status and body are byte for byte those for an id that was never signed; no body of any route holds a row id, a record id or a digest that only rows outside the commons hold; and `blob` gives no bytes of a store at `self` though a stranger's row in the commons names their digest |
| N9 refusals | each code of 4.10 but `study_held`, with each of its words, is given by a script, and leaves what the table says: nothing signed in a round or a store refused before step 5, and for `study_door` the rows signed before it. That the next round goes on from them is N3's to hold |
| N10 the adapter | a context made by hand, with an engine in memory and a home in a new folder: `routers` answers each route through `tower`'s `oneshot`, with no socket; `run_lifecycle` makes one round and stops when told |
| N11 the cost | part 6, F3 and F4 |

**Planted faults.** One program, `rust/node/plants`. Each fault is an edit of the module's text that matches exactly
once, built into a copy of the workspace and read by the scripts' tests, and by N4 where those are green. N1 and N2 do
not read the module, and N11 is not asked. A plant is caught when any test is red. A plant that nothing catches is a
missing script, and one is added until it is caught. At the least one plant for each of these, 149 in all:

| part | what | plants |
|---|---|---|
| 4.2 | the nine members; the five things given to `draft_row` beside the payload; `also` left out, the order of `cites`, `prev`, `prev` left out, the form of a row reference | 19 |
| 4.3 | the eight words; the three left out; a path from the home; a store known by its resolved folder | 13 |
| 4.4, a round | the key, the owner, `also`, `ring`, the order, T | 6 |
| 4.4, a pass | `wider`, `refused`; the four ways to `study_store`; `study_twice`; the first three clauses of the plan, the third in both its halves; the six parts of saying what L says; following h; `not_held`; `cites_unsigned`; the Kernel's door; the stop; the answer `Row`; its id; the entry made at once; the bytes served | 26 |
| 4.5 | the three sources, their order, the hash, the hash when served | 6 |
| 4.6 | the twelve facts, and `sub` apart from the four it is listed with; the record of an ending row; presented, the node's view, the two rules of the commons view; made, asked again | 20 |
| 4.7 | the three answers and the order | 4 |
| 4.8 | not ready; the eight ways to be ill-formed; not found; the three members of `status`; the order, `after`, the limit, `next`, `digest` and `score` of `records`; the four members more of `record`; a row served; a store serving, and the hash again | 26 |
| 4.9 | the ten members of the report; the fifteen of a store; the read's file; a digest once and in order, its store, and what the store says of it | 29 |

The program checks its own list first: every edit matches once, and every part above has a plant. No plant writes
outside its work folder, starts a node, or changes a store of the repository, and the program holds the last after
every plant. The plants a run is given are built one at a time, in one copy with one target folder: the one build of
the server made here took 17 GB. A list may be split among runs, each with a copy and a target folder of its own. In
the copy the module and the gate are built without optimisation and on what the last build left, and the crates they
stand on are built once, as the workspace builds them. A plant then took about 8 s to build and 7 s to be read by the
scripts' tests, where the workspace's own build of the two takes two minutes, and N4 took 2 min 43 s on that build.
Before the first plant the copy is built as it is, and the same tests have to be green.

**Changes no script can show.** They were found while the plants were written and run. None is in the list, and
each is here with why it shows nothing:

- an entry kept when the store no longer lists its row: no door of the pinned store drops a study row (4.6);
- an error of `row_concluded` taken as true: in every script the store answers true or an error, and never false;
- a score that is absent taken as 0, and a score divided down where the division is not exact: the Kernel's door
  refuses the row either way, and the node's door holds no score beyond ±1,000,000;
- the rows a head cites counted once each where one is named twice, and a row of the node's own key with no scope: the
  node's door refuses a row that cites one row twice, and a study row with no `cohort_scope`;
- in the plan, a row of the line's record asked whether it is presented before it is asked whether it is concluded:
  a row that is not presented is concluded in no view;
- the family asked again where the wire is in order: the module lists rows of the four families alone;
- a store that stands on a store whose pass was stopped: a round that is stopped passes no later store, so the word
  `refused` is never given for it, and nothing can clear the round's stop;
- the rows a head cites put in order for `record`: an entry gives them in the order of their ids already;
- a placement in the commons for an audience that is not everyone: the store answers everyone for each of the three
  scopes;
- the record's own file asked for a digest that is not the line's first: the hash decides, and only the first digest
  is that file's.

## 6. First measurements

| | the number nobody has read | estimate | bar, written before the run | if it is missed |
|---|---|---|---|---|
| F1 | a row a node signs at `self` is held and concluded at a second node of the same owner, by the nodes' own replication. Two processes of the program on loopback, as choice 17 says. The store is `agreement/ratchet`, 119 rows | all 119 | all 119, within 120 s of the second node being joined | nothing is built round it. The nodes' own words for it go in the results, and an issue is drafted for the research lead |
| F2 | the same to a node of another owner, with one store made for the gate at `federation` and one at `self` | every row at `federation`, if two strangers' nodes can be made to replicate at all, which was not read. None at `self` | none at `self` after 300 s. Every row at `federation` within 120 s of the two replicating | as F1. A row at `self` that arrives is told to the research lead the same hour, and nothing else is run |
| F3 | the first round over the twelve stores at `self`, on a node made as the gate makes its nodes, but with its store in one file: the median of five processes, each alone, each with a new file | 55 s | 110 s | signing is put on every core, and the door's cost a row goes to CIRISPersist with the trial's numbers |
| F4 | a start on the file an F3 run left, with nothing to sign, from the first read of what is held to the report: the same protocol | 10 s | 20 s | `row_concluded` is asked on more than one core, and its cost a row goes to CIRISPersist |
| F5 | the program starts a node in a new home, with `--bootstrap none`, and answers `status` | it does | within 60 s | the library stays gated in memory, and what the node said goes in the results |

The store's file for 12,155 rows is estimated at 72 MB. It is a price and has no bar.

F1, F2 and F5 are run by `harness/links_node.py`. Before it starts a node it moves itself into a network namespace
that has the loopback interface and no other, and it stops if an address outside can still be reached. That is more
than choice 17 asked. A node's owner is made and claims the node with CIRISServer's own words, run by the program
`owner` of `rust/node/links`. F1 does not say how the second node is joined, and there are two ways: the pairing that
the server's `tests/add_device_v62.rs` drives, and `POST /v1/setup/claim-remote`. The driver has both, and pairing is
its default. All five were read on 2026-12-23: [`NODE_RESULTS.md`](NODE_RESULTS.md).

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

3. **The words.** The 802 files a row cites and no store holds, gathered from three repositories by commit and path
   into a blob folder, so that the other 3,494 rows can be signed. A store placed in a room, each record carried in a
   `file:v1` row, so that a member's node holds the words as well as the row (p13): 122 of the 571 cited files held
   are too large to ride in one. A node's own report on a record it holds, by the Kernel's four findings.
4. **The page**, built from the rows a node holds and served by the module.
5. **CIRISHolon's forward tools**, as reads of the module.
6. **The harvest tools**, if the research lead moves them.

With no place in the order yet: the acts on a record, by the owner's word; and a row a person signs.

## Asked of other repositories

Posted on 2026-12-23, by the research lead's word: CIRISConstitution #296, a comment on CIRISPersist #1365, a comment
on CIRISServer #678, and CIRISServer #1105. [`NODE_RESULTS.md`](NODE_RESULTS.md), "Asked of other repositories", says
what each holds and what changed between the drafts and the posts.

- **CIRISPersist.** Of the three issues of brief 1, #1363 was closed on 2026-12-23 by `v63.4.1`, which answers a number
  too large for a float and no longer stops. #1364 and #1365 are open. The comment on #1365 gives what the trial and
  the module measured for each of its four items.
- **CIRISServer.** What F1 found by `claim-remote` was already an open issue, #678, and went there as a comment. #1105
  asks for two things that would make the module smaller or let it reach further: `owner_gate::owner_caller` made
  public, for a route the owner alone can read, and `ciris_verify_core` re-exported beside `ciris_persist`, so that a
  module has one pin. The release the brief wanted came while the build ran: the tag `v0.7.7` names `213aa37c`, three
  commits past the commit built on.
- **CIRISConstitution.** #296 asks how a signer shares a record more widely after its first row, and whether a
  `recants` or a `withdraws` carries a `record` of its own. Each of the Kernel's ten such rows has a `dimension` and
  a `record`, and CIRISPersist's draft refuses a `record` on one (p18). When the issue was written the module took
  it from the target. CC 2.6.1.1 gives such a row its target's `sub`, which the issue did not read, and since the
  mend the module reads the `record` there (4.14). That is not yet said in the issue. What a study row's `sub` is
  was no open question: CC 2.6.1.4 says it, and this brief missed it.
- **CIRISKernel.** Nothing was posted. Its read and its cases agree with the entry.
