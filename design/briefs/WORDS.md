# Brief 3: the words, gathered and checked

Build mode, as for [brief 1](ROWS.md) and [brief 2](NODE.md): CIRISHolon's `BUILD_MODE.md`, and this brief has its
seven parts. The direction is the research lead's: Study's tools move to Rust, Study becomes a module of CIRISServer,
and the statements are to live as CEG statements on the mesh, replicated by their owner's usual replication, and able
to be shared.

**Built on 2026-12-24.** [`WORDS_RESULTS.md`](WORDS_RESULTS.md) has what was found, and what the build changed in
this brief after it began. Each such change is also in its place below, and the brief as it stood before the build is
at this repository's commit `2072422e`. It was written for the research lead to read before any code, and part 3
holds what is theirs to overrule. A trial was run for its basis on 2026-12-23 and 2026-12-24, and it is kept beside
this file with the lines each part printed: [`words_trial/`](words_trial/README.md).

The brief was read once, on 2026-12-24, by a fresh session that had no part in writing it and was not told what to
expect. It named 39 things: 7 stated wrongly or beyond their source, 5 where two parts disagreed, 10 where two
builders could differ, 9 that would not work as written and 8 of wording. Each was checked against the files, each
held, and the brief was written again for them. The four largest:

- The fourth file was to be written at a round's end alone, and a node that only receives rows makes one round,
  before any row has come. 4.8 now writes it wherever `records.jsonl` is written.
- Git was to be run with the caller's whole environment. Inside a git hook that would have written into the caller's
  own repository. 4.4 now takes out what names a repository, and t7 tried it.
- The shapes the two builders share were left to a file nobody had written. 4.9 now has them.
- What CIRISPersist lacks was named wrongly: the Kernel's rule is inside the two gates it already asks. Part 2 and the
  comment for #1365 now say what is missing, and where.

Four things were tried or counted for it, and are in the trial: t7, `sizes.py`, `arrivals.py` and `wanted.py`. The
brief as mended has not been read a second time.

Brief 2 says in its part 1: "A record's words stay in the store's folder: another node gets the row and not the
record. Brief 3 moves the words." Its queue gave this brief three parts: the files a row cites and no store holds,
gathered into a blob folder; a store placed in a room, each record carried in a `file:v1` row; and a node's own report
on a record it holds. The trial found that the words cannot yet move on the mesh by anything a module may do, and
part 2 says why. So this brief builds the first part and the third. Of the second it builds nothing. The room is a
brief of its own, about rows (choice 4). A `file:v1` row is not a module's to sign (part 2). And what is asked of
CIRISPersist is another thing, which brief 2's queue did not name: that it keep and serve the bytes a study row names.

One name used below. **The change of `sub`** is the mend made to brief 2's module on 2026-12-23, after its build: a
row is now signed under its record's id (CC 2.6.1.4). [`NODE_RESULTS.md`](NODE_RESULTS.md) has it, under "The mend of
a row's `sub`". It added two records to the store of the field Method.

## 1. What it does

Two things.

**A program, `study-words`**, with two commands. Neither needs a node, and neither signs anything.

- `gather` reads stores. For each file that a record references and its store does not hold, it takes the place the
  store's own `files.jsonl` names, which is a repository, a commit and a path. It fetches the file by git from a source
  the caller gives for that repository, and keeps it in a blob folder only where its SHA-256 is the digest the record
  gives.
- `pack` copies each record of a store, and each file the store holds, into a blob folder under its digest.

A blob folder is the one brief 2 reads (its 4.3): files named by the 64 hex digits of their SHA-256, directly in it.

**A fourth file from the module, `study/words.jsonl`.** For each record whose head row the node holds, whoever signed
it: whether the node holds the record's bytes, how many of the row's digests it holds, and what the node's own check of
the record found, in the four words CIRISKernel has for that. It is written wherever `records.jsonl` is: at the end
of a round, and each time what the node holds is brought up to date, which is every 60 s.

**How far this goes toward the direction above.** After this build every row of the twelve stores can be a signed
statement, where 12,158 of 15,652 can be today. In the trial, made on the stores two records earlier, the owner's
second node then held and concluded all 15,650 by the owner's usual replication, 18 minutes after it joined: 12,320 in
the first four minutes, 706 more after nine minutes, and the last 2,624 after seventeen. Part 2 sets CIRISEdge's own
source beside those times, and nothing in this build changes them. A node whose keeper has a checkout of this
repository, and can reach the sources, holds the words too, and says of each row whether the words it holds are the
ones the row names and whether they pass the format. The words do not travel with the rows. CIRISKernel has had the
rule that would let them since 0.9.0, inside the two gates CIRISPersist already asks. What is missing is in
CIRISPersist: it presents no study row to those gates, and it keeps no bytes for one. It is asked there (#1365,
item 2).

**Its demo.** A node made for the gate is given this repository's twelve stores at `self`, and a blob folder that
`gather` filled. Its report names every line signed and none held back. Its `words.jsonl` has a line for each row,
with the record held and every digest held. A second node made for the gate, of the same owner, has no store. It is
given what the first holds and a blob folder that `pack` and `gather` filled: its `words.jsonl` says the same of the
first node's rows. A third, given the rows and no folder, says of each row that it holds no words for it.

**Its exports.** The program `study-words`. The file `words.jsonl` in a node's home. Nothing is added to the routes,
to the report or to the configuration.

**What is not in it.**

- **The words on the mesh.** No row and no byte of a record is sent to another node by this build.
- **A store placed in a room.** Inside CIRISPersist, a study row placed at a private room and signed by a node's own
  key is taken at the door. Asked who may receive it, the store answers yes for the members' nodes and the room's
  keys, and no for a stranger's node (w4). Nothing was served to anyone, and no real node was tried. It is the next
  brief, and it is about rows.
- **A record carried in a `file:v1` row by the module**, which brief 2's queue named. CIRISServer `v0.7.7` gives a
  module no key that may sign one (part 2).
- **A tool that puts the words in the owner's own room through CIRISServer's file routes.** It works today, and part 2
  says what it costs. Choice 3.
- **Any gathered file in this repository.** The blob folder is outside it. Choice 2.
- **A repository of SHA-256 objects.** A commit is 40 hex digits here. Choice 19.
- A fetch of bytes from another node's `blob/DIGEST` route.
- The acts on a record, a person's own signature, the page, CIRISHolon's forward tools: as in brief 2.

## 2. Basis and justification

**What the build stands on.**

| what | number | where |
|---|---|---|
| A store's rows are made in Rust, byte for byte as the Python makes them | twelve stores, 15,650 rows when it was read | [`ROWS_RESULTS.md`](ROWS_RESULTS.md) |
| A node signs a store's rows with its own key and reads them by the Kernel's function | 12,158 of 15,652 signed from the stores alone, 3,494 held back; the gate green three times after the change of `sub` | [`NODE_RESULTS.md`](NODE_RESULTS.md) |
| The module takes bytes from a blob folder, and writes what it lacked | `blobs` in the configuration, the third source of a digest, `wanted.jsonl` | [`NODE.md`](NODE.md), 4.3, 4.5 and 4.9 |
| A store says where a file it only names can be found | 5,202 lines of the twelve `files.jsonl` give a repository, a commit and a path, and 25 of them a second place | [`words_trial/sizes.txt`](words_trial/sizes.txt) |
| The registered entry lets a node check a blob it holds | one sentence, quoted below | CC 3.1.12, CIRISConstitution `rc24` at `38b1742d` |
| The Kernel names what such a check can find | four findings; `Study::findings` carries those of the head rows, "and they change no answer and refuse no row" | CIRISKernel `kernel-v0.9.0` (`54c3d513`), `crates/ciris-kernel/src/study.rs` |
| The crate of brief 1 says whether a record fits the format and which rules it fails | `Schema::fits`, `check` | `rust/study` |

The module is built on CIRISServer `v0.7.7` (`213aa37c`), which pins CIRISPersist `v63.4.2` (`e43d5a78`), CIRISEdge
`v47.7.0` (`c1ba362c`) and CIRISKernel `kernel-v0.9.0`. Read from the remotes on 2026-12-23 at 23:33 UTC, those are
the newest tags of the first three. CIRISKernel has two later tags, `kernel-v0.9.1` and `kernel-v0.10.0` (`f5616dea`,
made that day at 21:09 UTC). At the later one the five files with `study` in their names, and `blob.rs` and
`planes.rs`, have the git ids they have at `kernel-v0.9.0`. Nothing here was built on either.

**The registered entry, in the sentences this build turns on.** Each is quoted from CC 3.1.12.

- "The signer cites only digests whose blobs it holds for that scope's audience." This is why 3,494 lines are held
  back today, and why gathering comes before signing.
- "A path is not evidence." A row gives digests. The place a file can be fetched from is the store's own list, and
  no row carries it.
- "A reader that cannot fetch a cited blob has no evidence for the record, and that is no refusal of the row."
- "No rule of this document reads the content of a blob the row cites, and a node refuses no row for what its blob
  holds. A node MAY check a blob it holds against the format, and what it finds is its own report beside the row."
- "A row of the four families MAY be placed at any `cohort_scope` of CC 2.1."

**The trial.** Scripts and two test files, in [`words_trial/`](words_trial/README.md), with the lines each printed.
Nothing in it is asserted and no bar was set before it. The nodes are real processes of `ciris-study-node` as the
change of `sub` left it, each shut in a network namespace that has the loopback interface alone, with keys made for
the run. The planted faults of that change ran on the same machine at the same time, so no time below is a
measurement. t1 to t6 ran on the stores as they stood before that change's two records: 15,650 rows. t7 and the
counts further down were made on 2026-12-24, on the stores as they are committed with those two.

| | what was done | what was read |
|---|---|---|
| t1 | the twelve stores' own lines counted | 15,650 rows cite 17,026 digests. The stores hold the bytes of 16,224 of them. 802 are held by no store, and every one is named by repository, commit and path: 687 in CIRISHolon, 105 in CIRISOntology and 17 in RATCHET, 7 of them in two. 873 places at 428 commits. 2,662 rows cite one of them |
| t2 | each fetched by its file address at one host, six at a time | 802 of 802 came back with the digest listed, each at the first place tried: 13,906,705 bytes. It ran twice, in 27 s and in 24 s, and the lines kept are the second run's. 389 are plans, 351 evidence, 59 data and 3 reports. The two sizes in the middle are 6,162 and 6,171 bytes, and the largest is 582,665 (`sizes.txt`) |
| t3 | each fetched by git alone: a bare repository, every named commit fetched by its id with no file, each path turned into its blob's id from the trees, and the blobs fetched in calls of 200 | 873 of 873 places gave a file with the digest listed, in each of two runs. The 802 files are byte for byte those of t2. The lines kept are the second run's: RATCHET 2 s, CIRISOntology 3 s and CIRISHolon 11 s. The first run took 2 s, 3 s and 9 s. The three bare repositories took about 12 MB, which no kept line says |
| t4 | one node, the twelve stores at `self`, no blob folder | 12,156 of 15,650 lines signed in the first round, and none in the next. 2,662 not held and 832 that cite a line with no row. `wanted.jsonl` lists 802 digests, the same 802 |
| t5 | the same with the blob folder of t2 | 15,650 of 15,650 signed in the first round, and none in the next. Nothing wanted |
| t6 | the node of t5, and then a second node joined to its owner by pairing, with no store of its own | the first node signed 15,650 of 15,650. The second held and concluded every one: the script's last line came 1,098.8 s after the join. The script asks the second node's report twice a second and prints a change only where 10 s have passed since its last line, so its lines do not say when each row came. The second node's own store does: it keeps the time it first held each row, and `arrivals.py` counts from the first of them. 12,180 rows in the first 194 s, 119 at 215 s and 21 at 236 s. None from 236 s to 547 s. 706 between 547 s and 574 s. None from 574 s to 1,025 s. The last 2,624 between 1,025 s and 1,094 s. The store file keeps the 15,650 rows in 62,357,934 bytes, 3,881 to 5,118 a row. The second node's log counts offers it dropped for want of room, `mesh_have_dropped`: four lines within 25 s, about two minutes after the join, of 772, 2,448, 2,205 and 1,219, and one more that the log left out. One run |
| t7 | the plan of 4.4 on one machine with no network, against a source made by git's own plumbing as 4.9 says, with a caller's environment that names another repository (`GIT_DIR`, `GIT_WORK_TREE`), asks for another hash (`GIT_DEFAULT_HASH=sha256`) and gives a setting (`GIT_CONFIG_COUNT`) | the caller's repository is not touched, the work repository is SHA-1, and the caller's setting is read: a source named only through such a setting is fetched from, and is not once the setting is taken out. A call that asks for one id the source lacks fails whole, for commits and for blobs, and each other id asked alone comes. A tree's id asked as a commit is fetched, and is a tree. `ls-tree`, with paths taken as they are written, gives a file's entry with its mode, 100644 or 100755, a folder as a tree, a link as 120000 and another repository's commit as 160000, and nothing for a path that is not there, one with `*` in it among them. The bytes come back unchanged, a carriage return among them. Run twice with the same 40 lines: the source's two commit ids were the same both times. git 2.43.0 |
| w1 | inside CIRISPersist `v63.4.2`: a `file:v1` row of 95 bytes in a public room that an owner and a member founded, signed by the key of the owner's node | the door, which is the store's one way in for a signed row, takes it and answers `Seated` at all five stores: the owner's, the member's and their three nodes'. Each gives the 95 bytes back by digest. Each of the five may receive it. A stranger may not, and neither may a key nobody knows |
| w2 | files of 1, 6,171, 16,384, 16,385, 65,536 and 582,665 bytes in that room | up to 16,384 bytes a file rides in its row, and the member's node reads it back from the statement alone. Over that it is refused in the row, and is one blob put beside the row, or a stream of chunks. Both read back the same at the member's node |
| w3 | the gates on a blob of 20,000 bytes | nothing may be offered until the holder has signed its own receipt. Then the offer was asked for the two people and their three nodes, and each may be offered it. A stranger and a key nobody knows may not. The take was asked of two nodes, the member's and the owner's second: each may take it from the first node and from the owner, and not from a stranger, who has signed no receipt. No person was asked whether it may take |
| w4 | inside CIRISPersist `v63.4.2`, in its own test's private room of two: a study row placed at the room, signed by the key of the founder's node | the door takes it and answers `Seated`. Asked at the founder's node who may receive it, the store answers yes for that node, the member's node and both room keys, and no for a stranger's node and for the member's own key as a person. Handed to the member's node by the two replication verbs, the row was admitted there. That last shows what a door takes and nothing of the room: a row at `self` was handed over and admitted the same way |
| s1 | CIRISServer `v0.7.7` read: what a module is given, and who signs in a room | a module is given the engine, the node's key id and the configuration, and nothing else: no way to make or read a room, no person's key and no room key. Every row of a private room is signed by a room key, made on the node for one person and one room, and the server's own words begin: "The node key never signs a room row". A file in a private room is kept under the writer's room key, which the server calls sealed |
| s2 | two real nodes of one owner, CIRISServer's own file routes, with the owner's session | a room that is not private is refused, 403 `community.public_rooms_off`. Six files written to the owner's own room, 582,693 bytes the largest, were read back with the same bytes at the second node between 1.2 s and 2.0 s after it joined. The digest the node keeps is not that of the bytes written, because the node keeps them sealed. Neither node's store names the SHA-256 of what was written |

**What CIRISEdge's source says of t6.** CIRISEdge `v47.7.0` says in `src/mesh/driver.rs`: "A `Have` over the session's
bound is dropped and counted by the session and is advertised again on the peer's next refresh." A `Have` is an offer
of rows by their ids, and the bound is 4,096 ids waiting to be asked for (`max_backlog`). In `src/mesh/replicate.rs`
a sender repeats its offers in passes. The first is due 30 s after the session's first page, and begins once no page
is on its way. The wait after each pass is twice the wait before it: 60 s, 120 s, 240 s, 480 s, and then 600 s each
time (`readvertise_ms`, `readvertise_max_ms`). The first pass repeats everything. A later pass repeats the rows of
identity and trust, and what is new since the pass before it. Of the older rows it repeats one slice of at most 4,096
(`readvertise_slice`): "Each pass takes one slice of the old range, from where the last slice ended, wrapping at the
end." The source's own reckoning: "a row whose first copies were lost waits at most one full cycle for its next
repeat: about 100,000 / 4,096 = 25 passes, a little over four hours." The slice goes in turn to one of two classes of
row: rosters, grants and consent are one, and everything else is the other. A study row is of the second
(`serving_class` in `src/store_port/persist.rs`). Neither node's store held a row of the first, so in this run the
study rows had a slice at each pass.

15,650 rows are four such slices. The two late stretches of t6 began 478 s apart, and the wait between the fourth pass
and the fifth is 480 s. Counted back from the first late stretch by the waits before it, 240 s, 120 s and 60 s, the
first pass would have begun 127 s after the first row. The second node's log has its dropped offers between 117 s
and 142 s after the first row. So what was read fits this: the first pass offered everything again, the second node
dropped what it had no room for, and those rows came when a later pass reached their slice, at the fourth pass and
the fifth. That is the source set beside the times. No line of either node's log says when a pass began or which rows
it carried, and it was not looked into further. If it is right, the wait grows with the store: a store of 100,000
rows could take hours to reach a second node, by CIRISEdge's own numbers. And at a node that holds rosters, grants
or consent rows too, a study row's slice would come at every second pass. That was read and not run.

**How the words could move, and what each way met.**

| way | today | why it is not this build |
|---|---|---|
| The module puts each record in a room as a `file:v1` row, signed by the node's key | the store would take it in a public room (w1) | no public room can be made on a node (s2), a private room's rows are signed by a room key the module is not given, and the server says the node's key signs no room row (s1) |
| The owner puts the words in their own room through CIRISServer's file routes, and reads them back at the other node | works (s2) | it is a client of the owner's, and no module. The node keeps other bytes than were written, so nothing can be found by the digest a row gives: a tool has to keep its own list. 19,329 files in a person's room, or an archive a store. It would be put away the day the next way comes |
| CIRISPersist serves the bytes a study row names to the row's own audience | CIRISKernel has the rule since 0.9.0: "A row's `evidence_refs` names the blobs it cites, served under the row's own family and audience". It is inside the two gates CIRISPersist `v63.4.2` already asks, `may_offer_under` and `may_receive`. What is missing is in CIRISPersist, in `src/ask/blobs.rs`. It presents those gates the file rows and the manifest rows that name a digest, and no other row. It keeps bytes for a file row or a manifest row alone (`NoFileRow` otherwise, brief 2's p13). And nothing in it calls `arrived`, the Kernel's check of such a blob when it comes. CIRISEdge `v47.7.0` reads no `evidence_refs` | asked in CIRISPersist #1365, item 2, which is open |
| The words are gathered again where they are wanted, from the sources the store names, and held to the digests | works (t2, t3, t5) | this build |

The last way needs the reader to have the store's lists, which a row does not carry: a checkout of this repository.
For the twelve stores that is no loss, because the repository and its sources are public. For a store whose sources
are not, it is no answer, and that store waits for the third way.

**The node's own check.** CIRISPersist has one, `schema::study::check_blob`. It is not used here: brief 1 found that
three of the six additions to the format have another form in its schema (#1364, open), so it would find fault with
records this repository's own checker passes. The check here is the crate of brief 1, asked about the one record
alone. `rests_on_something_weaker` reads another record, and a record read alone cannot fail it. So the 28 records of
`holon-forward` that fail that rule have a row with −1 and no finding here, and that is as the entry has it: the
finding is the node's own report, and it is no second opinion on the score. Three rules can fail a record that names
itself, read alone: `must_name_a_statement`, `case_of_names_no_lesson` and `rests_on_itself`. No record of the twelve
stores does.

**Counted on 2026-12-24**, by code, on the stores as they are committed:
[`words_trial/sizes.txt`](words_trial/sizes.txt).

- Records: 17,950 files in 24,702,119 bytes. None is over 16,384 bytes, and the largest is 14,224. 15,652 have a row.
  2,298 wait and have none, and no row names their bytes: 1,252,443 bytes.
- Other files a row cites that a store holds: 577, in 7,076,097 bytes. 124 are over 16,384 bytes, and the largest is
  124,260.
- Other files a row cites that no store holds: 802, in 13,906,705 bytes. 192 are over 16,384 bytes.
- So the rows name 17,031 files in 44,432,478 bytes, 316 of them over 16,384 bytes. With the records that wait, the
  stores have 19,329 files in 45,684,921 bytes.
- A file is named by more than one row: counted once for each row that names it, the rows name 26,986 files in
  254,034,404 bytes. One file of 118,587 bytes is cited by 89 rows.
- Lines of the twelve `files.jsonl`: 623 with a path, which the store holds, and 5,202 with a repository, a commit and
  a path. Five repositories are named: CIRISHolon 3,194, CIRISOntology 1,022, coherence-ratchet 511, RATCHET 239 and
  CIRISLock 236. Those lines name 5,047 files, and the rows cite 802 of them. So gathering all that is named would
  fetch more than six times as many files as the rows cite.

**What is weak.**

- The owner's second node took 18 minutes to hold every row, on loopback. That is one run, made while other work ran
  on the machine. Why it waited is read from CIRISEdge's source and set beside the times: no log shows it. Which rows
  came late was not looked at. Over a link that is not loopback nothing was tried.
- Git was tried against a host from one machine, through its proxy, and against one host. A host that will not give
  a commit by its id gives nothing here, and no other way of asking is built. t7 is one git, 2.43.0, against a folder
  on the same machine.
- All 428 commits were given on 2026-12-23. Whether each is still on a branch was not looked at. CIRISHolon freezes a
  stake, which is a plan's rule written before its result, on a branch, and a host may drop a commit that no branch
  holds.
- Nobody has read the licences of the three repositories for the 802 files. That is why choice 2 keeps them out of
  this repository. **Read on 2026-12-24, after the build:** the `LICENSE` file of each of the three is the GNU Affero
  General Public License, version 3, as this repository's is.
- The first runs of t2 and t3 have no kept line: their times are from the trial's notes.
- t4 to t6 and s2 were each run once or twice, beside other work.
- w3 asked the take of two nodes. w4 is one probe inside CIRISPersist's own test, and it served nothing to anyone. No
  real node has placed a row at a room.
- In s2 the files went to the owner's own room. A room shared with a second person was not tried.
- Whether a `file:v1` row signed by a node's key counts among a room's content was not asked.
- The Kernel's rule for a blob a study row names was read and not run.
- What the node's check costs each time it is made is a reckoning (choice 12). Nothing of it has been run.
- What a helper of the caller's asks when git needs a password was not tried (choice 6).

## 3. Choices made here

Each is for the research lead to overrule. The first four decide what the build is.

1. **The words are gathered from their sources, and are not sent between nodes.** A node's keeper runs `gather` and
   `pack` on a checkout. Until CIRISPersist serves the bytes a study row names, a node with no checkout holds rows and
   no words, and its `words.jsonl` says so.
2. **Nothing gathered is committed.** The blob folder is outside this repository, and it is made again at need: 16 s by
   git in the trial's second run. The 802 files are other repositories' files, 13.9 MB, and their licences and the
   credit owed are the research lead's to weigh before a copy is kept here.
   **Decided on 2026-12-24 by the research lead, after the build:** a copy of the 802 files is kept, in
   [`gathered/`](../../gathered). The blob folder that a node reads stays outside this repository.
3. **No tool for CIRISServer's file routes is built.** It would move the words to the owner's other node today, and
   to a room's members, kept under a room key. It is not built because it is a second copy of what the mesh is to do,
   it needs the owner's session and a list of its own, and it is to be put away once CIRISPersist serves a study row's
   blobs. If the research lead wants the words on a second node before then, it is a brief of its own, and the trial's
   `owner_files.py` is where it would start.
4. **A store placed at a room is the next brief, and is not in this one.** It changes brief 2's rule of placement, it
   is about rows, and its basis on real nodes is not on record yet.
5. **By git, and by nothing that knows a host.** A source is named by the caller for each repository text a store
   uses, and it may be a URL or a folder. The program has no default and builds no address. This is the rule that
   nothing in a tool may be true of CIRIS only.
6. **Git is run as a program, with the caller's own configuration and helpers**, so that their access to a source
   applies. What names a repository in the caller's environment is taken out first, so git works in the program's own
   folder and nowhere else. The settings a caller gives through the environment stay, as git itself keeps them when
   it goes into another repository (4.4, t7). Git's own questions at a terminal are turned off, and it is given no
   standard input. A helper of the caller's can still ask what it asks: that is theirs. No checkout is made, and
   nothing fetched is run: a file is hashed and kept, or not kept.
7. **Only what a record references is gathered**: 802 files, and not the 5,047 the stores name.
8. **A file is kept only where its SHA-256 is the digest.** A place that gives other bytes is reported, and the next
   place is tried.
9. **The node's check is the crate of brief 1 on the one record alone**, and not CIRISPersist's checker (#1364). It
   finds what a record breaks by itself. It does not find what it breaks beside another record.
10. **The check is made of every head row, whoever signed it**, where the node holds the record's bytes and the row's
    `spec` is `ciris/study/0`. A node's own rows are checked too. That costs a second reading of each record, and it
    makes one rule for every row.
11. **`words.jsonl` is a file in the node's home, and no route serves it.** What a node finds is its own report.
    Served without a signature, another node could not tell who said it, and a signed finding would be a row of its
    own that nobody has designed.
12. **The file is written wherever `records.jsonl` is**: at the end of a round, and each time what is held is brought
    up to date, every 60 s. Each time, every file is read and hashed again, once. At a node that holds every row and
    every file of the twelve stores that is 17,031 files in 44 MB and the check of 15,652 records: about 2 s in each
    60 s, by a reckoning from brief 1's times. G6 measures it. At ten times the stores it would be too much, and what
    was found for a file would have to be kept while its size and its time stand. That is not in this build.
13. **The pins of brief 2 stay byte for byte.** The new scripts and their pins are in a folder of their own, and the
    three files brief 2 pins are not changed by this build. Its timed test is the one thing restated: every round
    gains a step, so N11's two bars each gain that step's bar (part 5).
14. **The program is a member of the node's workspace**, `rust/node/words`, and stands on the crate of brief 1 and
    on `sha2`.
15. **The referee of brief 2 grows, by a fresh author who reads this brief and nothing of the module.** It asks a
    source in its own way. Where a file is kept, its digest holds both builders to one answer. Where none is kept,
    the cases alone do, and 4.9 says which there must be.
16. **The gate makes its own sources**, small git repositories built from a description by git's own plumbing, and it
    reaches nothing outside the machine.
17. **The build's result is written as a Study record too**, in the field Method.
18. **No folder is kept between two runs of `gather`.** It works in a new folder and removes it. A second run fetches
    only the files the blob folder still lacks, and their commits again.
19. **A commit is 40 hex digits.** A repository of SHA-256 objects is not served. The twelve stores give 5,227 places
    at 2,081 commits, and each commit is 40 hex digits in lower case.
20. **`gather` goes by the records and not by the lines.** A record that waits and has no row has its files gathered
    too. Today the two ways want the same 802 files (`words_trial/wanted.txt`).

## 4. Build, precisely

### 4.1 The files

```
rust/study/src/store.rs     one change: an entry of `files` keeps its line's whole value (4.3)
rust/node/words/            the crate study-node-words: the program study-words
  src/main.rs               the commands and the refusals (4.2, 4.6)
  src/want.rs               what the stores want, and where each is named (4.3)
  src/git.rs                a place asked of a source (4.4)
  src/blobs.rs              the blob folder (4.5)
rust/node/module/src/words.rs   the node's own check, and words.jsonl (4.7, 4.8)
rust/node/module/src/bytes.rs   its own reader of files.jsonl goes, and the crate's is used (4.7)
rust/node/referee/          grows, by its own author (4.10)
rust/node/gate/             grows: the tests of part 5
rust/node/plants/           grows: the planted faults of part 5
rust/node/pins-words/       PINS_SHAPE.md, scripts.json, stores/, sources.json, program.json, cases.json,
                            program.pins.json, pins.sha256 (4.9)
harness/pin_words.py        writes the scripts, the cases, the sources' description and the stores of the pins
harness/words_node.py       the first measurements (part 6)
fields/method/study/store/  the build's own statement, and the runs it names
design/briefs/WORDS_RESULTS.md  what was read, and what the build changed after it began
```

`rust/node/pins/` and `rust/pins/` are not touched. After the change to `rust/study`, brief 1's gate is run again and
is green with its pins as they are.

### 4.2 The commands

- `study-words gather --to BLOBS [--source NAME=WHERE]... STORE...`
- `study-words pack --to BLOBS STORE...`

The arguments after the command are read from left to right. `--to` and `--source` each take the argument after
them, whatever it is. Any other argument that begins with `--` is not taken. Every other argument is a store. `--to`
is given once, at least one store is given, and `pack` takes no `--source`. Anything else prints how to use the
program and ends with 2, with nothing on standard output: no command or another one, an option with nothing after
it, an option that is not taken, `--to` twice or never, no store, a `--source` for `pack`. Those words are the
program's own.

`NAME` is a store's `repo` text, exactly. `WHERE` is an address or a path, as git takes one for the `url` of a remote,
and the caller's settings may rewrite it (`url.BASE.insteadOf`). It is never the name of a remote. The first draft
said "whatever git takes as a repository", which a remote's name is too. The program's git works in a repository of
its own (4.4), where a remote of the caller's repository could not be meant, so the build settled it on 2026-12-24,
and a case holds it. The text of a `--source` is cut at its first `=`.

`gather` opens each store as the crate of brief 1 opens one for `rows` (`Store::open`, its 4.8). Every part of the
store is read, each record must fit the schema and give its name's id, and whatever makes `rows` refuse a store makes
`gather` refuse it. It then uses the records and `files` alone. `pack` reads names and bytes only, as that crate's
`check` does.

`gather` prints one line for each file it could not get, in the order of 4.3, and then one line:

```
  missing  sha-256:HEX: WORD
  missing  sha-256:HEX: not_found: NAME@COMMIT:PATH WORD; NAME@COMMIT:PATH WORD
N wanted: A already there, C copied, F fetched, M missing
```

It ends with 1 where a file is missing, and with 0 otherwise.

`pack` prints a line `  WRONG    PATH: not the file its digest names` for each entry of a store's `files` (4.3) that
has a `path` whose file is not there or does not hash to its digest, the path as the entry has it, in the stores'
order and then the entries' order. Then `R records and F files of S stores: W written, A already there`. It ends with
1 where an entry is wrong, and with 0 otherwise.

### 4.3 What the stores want

For a store, `files` is its `files.jsonl` as brief 1's 4.8 keeps it: by digest, in the order first seen, a later line
with the same digest replacing the earlier one's value and keeping its place. Since this build an entry keeps its
line's whole value, and the crate's one reader reads the file for the program and the module too. A store **holds** a
digest D where its `files` has D with a `path` that is a text, and the file at that path, taken from the store's
folder or as it is where it starts with `/`, has D as its SHA-256.

The wanted digests are found in this order: the stores as given; in a store, its records in the order of their ids by
code point; in a record, the files it references in the order of brief 1's 4.5. A digest is wanted where the store of
the record that references it does not hold it. It is wanted once, where it is first met.

For a wanted digest D, the first of these that holds decides it:

1. `already`: the blob folder has D (4.5).
2. `copied`: a store given holds D. Its bytes are taken from the first such store, in the order given.
3. `unnamed`: D has no place. Its places are, for each store given, in order, whose `files` has D with no `path`: the
   entry's own `repo`, `commit` and `at` where each is a text; then, for each item of the entry's `also` where that is
   a list, in order, the entry's `repo` with the item's `commit` and `at`, where the item is an object and each is a
   text. A place that was listed already, the same three texts, is not listed again.
4. `no_source`: no place of D has a `repo` that a `--source` names.
5. `fetched`: the places whose `repo` has a source are asked, in order, until one gives D (4.4).
6. `not_found`: none did. Its line names each place asked, with the word 4.4 gave.

### 4.4 A place asked of a source

A place is a repository text, a commit and a path, and its source is where the caller said that repository is. Asked,
it gives the bytes of a file or one word. The first of these that holds gives the word:

| word | when |
|---|---|
| `commit` | the commit is not 40 hex digits in lower case, and git is then not asked; or the source does not give an object by that id, whatever the cause: it cannot be reached, does not have it, or will not give it by its id; or the object it gives is no commit |
| `path` | the path is empty, begins or ends with `/`, has a part between two `/` that is empty, `.` or `..`, or holds a byte 0, and git is then not asked; or the commit's tree has nothing at the path; or what it has there is no plain file, which is an entry of mode 100644 or 100755: a folder, a link and a commit of another repository are none; or the source does not give the file its own tree names, which no case shows |
| `other` | the file's SHA-256 is not the digest |

The bytes of a file are what git gives for its blob with no change: no line ending is turned, and no filter is run.

**The program's own way**, which the referee does not have to share. t7 tried it. Git is found on the caller's `PATH`
and run with the caller's environment, but for five things. The variables that git itself lists as belonging to one
repository are taken out: `git rev-parse --local-env-vars` gives the list, and git 2.43.0 lists 15, `GIT_DIR` and
`GIT_WORK_TREE` among them. Two of the list stay, `GIT_CONFIG_PARAMETERS` and `GIT_CONFIG_COUNT`: they carry the
settings a caller gives for one call, access to a source among them, and git itself hands them on when it goes into
a submodule. `GIT_GLOB_PATHSPECS` and `GIT_ICASE_PATHSPECS` are taken out too. They are not in git's list, and with
either set beside the next one git 2.43.0 stops at `ls-tree`, saying "global 'literal' pathspec setting is
incompatible with all other global pathspec settings": every place would be `path`. The build found that on
2026-12-24, and two cases hold it. `GIT_TERMINAL_PROMPT=0` and `GIT_LITERAL_PATHSPECS=1` are set. Every call is given
`-c maintenance.auto=false -c gc.auto=0` before anything else, so that git starts no upkeep of the repository it
works in. A setting given that way stands over one the caller's environment gives. After a fetch git starts
`maintenance run --auto`, and once a repository has more than fifty packs that upkeep goes on in the background: it
outlives the command, and writes into the folder the command removes. The gate found it on 2026-12-24, on a busy
machine, where a case with sixty commits left that folder behind in 7 of 12 runs. And git is given no standard input.
Where git cannot be started at all, the command is refused (4.6).

A new folder is made under the system's temporary folder and removed at the end, whatever the end is. 4.6 says when
it is made, and what follows where it cannot be. For each source it has one bare repository, named by the first 16
hex digits of the SHA-256 of the repository text and made with `git init --quiet --bare --object-format=sha1`. Every
later call names it with `--git-dir`. It is given a remote `origin` at WHERE by `config remote.origin.url WHERE`, so
that a WHERE that begins with `-` is a value and no option, with `remote.origin.promisor` true and
`remote.origin.partialclonefilter` `blob:none`: git may then ask that remote later for a file it left out. Then, for
the places to be asked of that source:

1. the commits, 50 to a call: `fetch --quiet --no-tags --depth 1 --filter=blob:none origin COMMIT...`. Where a call
   fails, each of its commits is fetched alone. A commit is `commit` where it fails alone, or where
   `cat-file -t COMMIT` does not answer `commit`;
2. each path: `ls-tree COMMIT -- PATH` gives the entry there, with its mode and its blob's id, or the place is
   `path`;
3. the blobs' ids, 200 to a call: `fetch --quiet --no-tags --filter=blob:none origin ID...`. Where a call fails, each
   of its ids is fetched alone, and a failure alone is passed over;
4. each place: `cat-file blob ID` gives the bytes. Where it gives none, the source's own tree names a blob the source
   does not give, and the place is `path`.

### 4.5 The blob folder

The folder has D where the file named by D's 64 hex digits, directly in it, is a file whose bytes have D as their
SHA-256. A file is written under another name in the folder and then moved into place. A file that is there under
the name and has other bytes is written over, and is counted as written. No file is removed: one that is there under
a digest's name with other bytes, and that the command does not get, stays as it was.

`pack` takes, for each store in the order given: each file of its `records` folder that is named for an id and
`.json`, in the order of their names by code point; then each entry of `files` that has a `path` and whose file hashes
to its digest, in the entries' order. Each is `already there` where the folder has its digest, and is otherwise
written. R is the record files and F the entries taken, each counted once for every store that has it.

### 4.6 Refusals, and the order of what is done

A refusal stops the command, prints one line to standard error and ends with 3. The first six are the crate of
brief 1's own, in its words (its 4.11).

| the line | when |
|---|---|
| `unreadable: NAME`, `does_not_fit: NAME`, `not_a_record_file: NAME`, `not_a_store: PATH`, `name_not_utf8: PATH`, `cannot_read: PATH: WORDS` | as brief 1's 4.11 gives them for `rows`, and for `pack` as it gives them for `check`. A store whose path is no folder is `not_a_store` for both commands. WORDS are the system's own, so a pin holds only how the line begins |
| `bad_source: TEXT` | a `--source` has no `=`, or nothing before it, or nothing after it, or its NAME was given before |
| `not_a_folder: PATH` | something is at BLOBS, a link followed, and is no folder. A link that points at nothing has nothing there |
| `no_git: WORDS` | git cannot be started. WORDS are the system's own, so a pin holds only how the line begins |

A command does these in this order, and the first refusal met ends it:

1. the arguments: the first that is not UTF-8 is `name_not_utf8`, whatever else is wrong. Then they are read, and
   what 4.2 does not take ends the command with 2;
2. each `--source`, in the order given: `bad_source`;
3. BLOBS: `not_a_folder`;
4. each store, in the order given, is read whole: the crate's refusals;
5. `gather` works out what is wanted and where each is named (4.3). Where a wanted digest comes to step 5 of 4.3,
   git is started, first with `--version`: `no_git` where it cannot be. That holds whatever the form of the digest's
   places, one that git is then not asked about among them. Where no digest comes that far, git is not looked for;
6. where git was started, the folder it works in (4.4) is made new under the system's temporary folder:
   `cannot_read`, with the temporary folder's path, where it cannot be. Then BLOBS is made where nothing is there,
   with the folders above it, by `pack` as by `gather` and where nothing is wanted too. Then the files are fetched.
   Then they are written, in the order of 4.3, and for `pack` of 4.5. The lines are printed last.

So nothing is fetched or written before step 6, and every refusal but `cannot_read` comes before it. A `cannot_read`
can come at any step, and at step 6 it can leave files written: where a file cannot be written, the files before it
in that order stay written, no later one is written, nothing is left in the folder under another name, and nothing
is printed to standard output. A folder that is there under a digest's name is such a case. Where the folder git
works in cannot be made, BLOBS is not made either. The first build made that folder when the first place was asked,
after BLOBS: a command could then be refused with an empty blob folder left behind, and the order was changed on
2026-12-24.

### 4.7 The node's own check

For a head row with the `record` R, the node **holds** an entry of its payload's `evidence_refs` where the entry is
`[-16, 32 bytes]`, those bytes are a digest D, and one of these has D. An entry of any other form is held by nothing.

1. where the entry is the first and R is a name the format's id allows: the file `records/R.json` of a store of the
   configuration, in the configuration's order, where its bytes hash to D;
2. for each store of the configuration, in order: the file at the `path` its `files` gives for D, taken as 4.3 takes
   it, where its bytes hash to D. `files.jsonl` is read when it is asked, as brief 1's 4.8 reads it, and where it
   cannot be read so it lists nothing;
3. the file named by D's 64 hex digits in a blob folder of the configuration, in order, where its bytes hash to D.

A file that cannot be read is not held. Where the configuration was refused, no store and no blob folder is known,
and nothing is held.

This is brief 2's 4.5, asked of every store and not of the line's own alone, because a head row may be another
signer's and belong to no line. Brief 2's 4.5 says of the second source "taken from the store's folder", and its code
takes a path from `/` as it is, as brief 1's 4.8 does. No store has such a path, and no pin of brief 2 shows one.
The module's own reader of `files.jsonl` passed over a line it could not read. It read only files the crate had read
before it, so no pin of brief 2 changes when the crate's reader takes its place.

The record is **checked** where the node holds the row's first entry and the payload's `spec` is the text
`ciris/study/0`. The check is of those bytes, B, and gives a list of the Kernel's tokens:

1. B is read as brief 1's 4.2 reads a file. Where that gives no value, or a value that is no object:
   `study_record_not_json`, and nothing more is asked.
2. Where the value does not fit the schema (brief 1's 4.3): `study_record_schema`, and nothing more is asked.
3. Where `check` (brief 1's 4.6 and 4.7) of a folder that holds this one record, with no `--also` folder, answers
   `fails`: `study_record_fails`. The names it fails are kept. `pending` and `holds` are no finding.
4. Where the value's `type` is not the one the row's `dimension` names, which is `study:TYPE:v1`, or its `id` is not
   the text R: `study_blob_not_the_rows`.

Steps 3 and 4 are both asked. That the blob's digest is the row's is not asked again: the bytes were found by it.
Where the crate cannot make the format's schema, no record is checked.

### 4.8 `words.jsonl`

Written wherever brief 2's 4.9 writes `records.jsonl`, and in the same way: at step 7 of each round, a refused or a
stopped one too; and, once the module has made a round, each time what is held is brought up to date outside a round,
where its bytes would differ. Where there is no `stores.json` it is not written.

One line for each head that is a plain row or a `supersedes`, of each answer `one` or `no_answer` in the read of the
node's view, as `records.jsonl` has it at that writing: in the order of that file's lines, and within a line in the
order of its `rows`. A head that is a `recants` or a `withdraws` has no line, under `no_answer` as under `ended`: it
ends a record and has no score.

A line is `{"digests", "dimension", "fails", "findings", "held", "record", "row", "score", "signer", "words"}`,
written by the rule of brief 2's 4.1.

| member | value |
|---|---|
| `signer`, `dimension`, `record` | the answer's |
| `row` | the head's id, 64 hex digits |
| `score` | the row's score, 1 or −1 |
| `digests` | the count of the entries of the payload's `evidence_refs`, whatever their form |
| `held` | the count of them the node holds (4.7), each entry by itself, so that one that is there twice is counted twice |
| `words` | true where the node holds the first of them |
| `findings` | null where the record is not checked. Otherwise the tokens the check gave, in bytewise order, and an empty list where it gave none |
| `fails` | null where `findings` is null. Otherwise the names the record fails, in bytewise order, and an empty list where `study_record_fails` is not among the findings |

Within one writing a file is read and hashed once, however many rows name it. Nothing found in one writing is kept
for the next. Brief 2's `digests_of` gives nothing for a payload in which one entry has another form. This file
reads the entries one by one, by one function of the module's that is given a payload and nothing else. The door of
CIRISPersist `v63.4.2` takes no row that has an entry of another form (4.9), so no head row has one today, and the
gate hands that function payloads no door would take (W5).

### 4.9 The scripts, the cases, the sources and the pins

`rust/node/pins-words/` holds these. `PINS_SHAPE.md` there repeats this part with every member spelled out. It is
written in task 2, before the referee and the program are begun, and both builders are given it. Where it and this
brief differ, the brief is mended first.

| file | written by | what it is |
|---|---|---|
| `scripts.json` | `harness/pin_words.py` | scripts for the module, in the shape of brief 2's, with `spec` `ciris/study-words-pins/0` |
| `stores/` | `harness/pin_words.py` | the folders a script or a case copies |
| `sources.json` | `harness/pin_words.py` | the git repositories the cases fetch from |
| `program.json` | `harness/pin_words.py` | the cases of `study-words` |
| `cases.json` | the referee | the pins of the scripts, in the shape of brief 2's |
| `program.pins.json` | the referee | the pins of the cases |
| `pins.sha256` | the referee | as brief 2's |

**The scripts.** Where a `scripts.json` has this `spec`, a pin's `files` has a fourth member, `words.jsonl`, and the
referee and the gate hold four files after every call. Where it has brief 2's `spec` they hold three, as before. No
new kind of call is needed. A blob folder is a folder in the node's home that the configuration names, and an `edit`
call writes its files. A row of another signer is a `sign` call. In this folder's scripts an entry of a `sign` call's
`evidence_refs` may also be `{"cbor": HEX}`: one CBOR item put in as it is, for an entry of another form. And a
`put` of an `edit` may have `"home": true`: each `{home}` in its `text` is then written as the node's home, as in a
`config_text`, so that a `files.jsonl` can name a path from `/`.

**`sources.json`** is `{"sources", "spec"}`. A source is `{"commits", "name"}`. A commit is `{"date", "id", "message",
"parent", "tree"}`: `date` in whole seconds; `id`, the commit's 40 hex digits; `parent`, the place in `commits` of its
one parent, counted from 0, or null; and `tree`, a list of entries. An entry has a `path`, written with `/`, and one
of `text` or `hex`, a plain file's bytes; `link`, the text a link points to; or `commit`, 40 hex digits, a commit of
another repository. A plain file may have `"runs": true`, and its mode is then 100755 and otherwise 100644. A folder
is there where a path passes through it.

Whoever makes a source makes a bare SHA-1 repository and builds each commit with `git hash-object -w`, `git mktree`
and `git commit-tree`. The author and the committer are both `Study pins <pins@example.invalid>`, the date is `date`
with the zone `+0000`, and the message is given on standard input as `message` has it. Each id is held to the one
written. The source has no branch and no tag. It is made to give any object by its id and to take a filter:
`uploadpack.allowAnySHA1InWant` and `uploadpack.allowFilter`. t7 made one so twice, with the same ids.

**`program.json`** is `{"cases", "spec"}`. A case is `{"about", "covers", "env", "git", "name", "steps",
"withholds"}`. `covers` names the parts of this brief it is a case for, and `withholds` the words of 4.3, 4.4 and 4.6
that it comes near and does not give. Its steps are done in order in a new and empty folder. They are brief 1's, as
`rust/pins/PINS_SHAPE.md` has them: `put` with `text` or `hex`, and with `"here": true`; `put_named`; `link`;
`mkdir`; `remove`. One is new: `{"tree": NAME, "to": PATH}` copies the folder `stores/NAME` of the pins. The last
step, and the only one of its kind, is `{"run": ARGS}`, with nothing else in it: what the command does is the
referee's to pin. In an argument, `{here}` is the full path of the case's folder and `{source:NAME}` that of the
source's folder, which is made outside the case's folder. An argument written `{"hex": HEX}` is the bytes HEX gives.
Every case whose command comes to step 6 of 4.6 gives `--to {here}/blobs`, but for one whose blob folder is to be
under a file, and what the blob folder holds before is what its steps put there. `git` is
true, or false for a case that is run with no git on its `PATH`.

The program is run in the case's folder, with no standard input, and with an environment the gate makes, which
has these and nothing else: a `PATH`; a home that is a new and empty folder; `TMPDIR` at a new and empty folder;
`GIT_CONFIG_NOSYSTEM=1`; and `GIT_CONFIG_GLOBAL` at a file of the gate's. The three are outside the case's folder. So
no configuration of the machine reaches a case. `env`, where a case has it, is an object of variables added to
those, with `{here}` and `{source:NAME}` written out as in an argument.

That file of the gate's is a trap for git's own upkeep (4.4), and it gives git nothing else. It names a folder of
hooks with the one hook git runs before that upkeep, `pre-auto-gc`, and it sets `gc.auto` and `gc.autoPackLimit` to
1, so that the upkeep would start as soon as a repository has two packs. The hook leaves a mark outside the case's
folder, and the gate holds that no command leaves it. The file was empty until 2026-12-24. With the trap, and before
the mend of 4.4, 39 of the 157 cases started the upkeep.

**A case's pin** is `{"blobs", "ends", "name", "out", "refusal", "refusal_begins", "usage"}`. `out` is what was
printed to standard output, with the case's folder written back as `{here}`. `ends` is the number the command ended
with. `refusal` is the one line on standard error, or null; where the line ends in the system's own words,
`refusal_begins` holds its beginning in its place: `cannot_read: PATH: ` with the path, or `no_git: `. `usage` is
true where the command ended with 2. Nothing else is on standard error but where `usage` is true. `blobs` is each
file directly in `{here}/blobs` after the command, `{"name", "sha256"}`, in the bytewise order of the names, or null
where that is no folder. The command changes nothing else in the case's folder, and the gate holds it to that. It
holds too that the folder `TMPDIR` names is empty again after the command.

**What there must be.** At the least one case for each word of 4.3 and of 4.4, each of them given and withheld; each
cause of `commit` and of `path` in 4.4's table that needs no broken source: a commit text of another form, an id the
source lacks, a tree's id, each form of path that is not asked, a path that is not there, a folder, a link and a
commit of another repository; a digest wanted by two stores; a digest the second place gives where the first does
not; a file under the right name with other bytes, one that is then fetched and one that is not; a source that is no
repository; a caller's environment that names another repository, with that repository in the case's folder; a
source that only a setting in the caller's environment resolves; each refusal of 4.6, `no_git` by a case with no
git; a bad `--source` with a store that cannot be read, which is `bad_source`; nothing to fetch and no git, which
ends with 0; and `pack` with an entry whose file is wrong, and with a digest that two lines give.

At the least one script for each of the four tokens, alone and where two come together; a row of another signer whose
record the node holds in a blob folder, in a store of its own, and nowhere; a head whose `spec` is another text; a
`no_answer` of two plain heads, and one where a head is a `withdraws`; an answer that is ended; a record whose row is
−1 with no finding; a refused configuration, whose every line has `held` 0; a row that comes after the one round, and
a blob folder filled after it, each shown by a `refresh`; and a row whose second entry has another form, where the
node's door takes one. The pins' author tries that door first, and the results say what it answered. It was tried on
2026-12-24, and the door takes none: `PINS_SHAPE.md` has each form and what was answered. So no script has such a
row, and W5 hands the module's reading of a payload's entries such a payload itself.

### 4.10 What the referee is

The referee of brief 2, grown by a fresh author who is given this brief, brief 2, brief 1 and `PINS_SHAPE.md`, and
reads nothing of the module, the gate or the program. It writes `cases.json`, `program.pins.json` and `pins.sha256`
of `rust/node/pins-words/`. Run on `rust/node/pins/` it writes what it wrote before, byte for byte.

For a case it makes the sources itself from `sources.json`, and answers what each place gives from what it made, in
its own way. It asks the crate of brief 1 for a store's lines, as in brief 2, and for whether a record fits the
schema and which rules it fails alone. So steps 2 and 3 of 4.7 are read by one crate in the module, the referee and
the gate, and the pins are no second reading of them. The second reading of that crate is brief 1's own gate, against
the Python.

Its test file holds it to what it does not compute the same way: each commit id of `sources.json` against git's own;
each blob's SHA-256 against the name it is kept under; and the four tokens against the texts of `Finding::as_str` in
CIRISKernel's `crates/ciris-kernel/src/study.rs`, kept beside the test byte for byte with the commit it came from
(`54c3d513`) and its SHA-256.

## 5. Done when

The gate of brief 2 grows by these tests. It is green twice with every test of brief 2. N1 to N10 are as they are,
and no line of theirs changes. N11's two bars each gain the bar of the new step, 4 s (G6): F3's is 114 s and F4's is
24 s. F4 has been read between 12.5 s and 17.4 s against 20 s, and brief 2's results say it can turn red on a busy
machine with no fault in the module.

| test | green when |
|---|---|
| W1 the pins are the referee's | the referee, run again, writes the committed pins of `pins-words` byte for byte, and `pins.sha256` checks. `rust/node/pins/pins.sha256` checks too, unchanged |
| W2 the sources | each source the gate makes from `sources.json` has the commit ids written there |
| W3 the cases | for every case, `study-words` prints the pinned lines to each of the two outputs, ends with the pinned number, leaves in the blob folder the pinned names, each with the pinned SHA-256, and changes nothing else in the case's folder |
| W4 the scripts | after every call, the four files of each node are the pinned bytes, and everything N3 holds of a script holds |
| W5 the gate's own count | with the gate's own reading of each store and of each blob folder, and its own SHA-256: for every line of `words.jsonl`, `digests`, `held` and `words` are what the gate counts. For every case, the four counts of `gather`'s last line, and each missing file's word and places, are what the gate takes from the stores and the sources' description, without asking git. And the module's reading of a payload's entries, handed payloads in which an entry has each other form the door was tried with, counts every entry and gives a digest for none but those of the form `[-16, 32 bytes]` |
| W6 gathered, then signed | a store made for the gate, with lines that lack a named file: a round reports them `not_held`; after `gather` from a source the gate made, the next round signs each of them, and `words.jsonl` has every digest held |
| W7 the stores | all twelve at `self` on one node with no blob folder: `words.jsonl` has one line for each row signed, each with `words` true and `held` equal to `digests`. A second node of the same owner, with no store, is carried what the first holds and given a blob folder that `pack` filled from the twelve stores: it has the same lines for the first node's rows. A third, carried the rows and given no folder, has each line with `held` 0, `words` false and `findings` null. At the first two, each line's findings are those the gate takes itself by asking brief 1's crate about the record alone. On today's stores every such list is empty, so the four tokens are shown by the scripts alone |

**Planted faults.** The program of brief 2 grows. At the least one plant for each of these:

| part | what | plants |
|---|---|---|
| 4.2 | the four counts and the last line of `gather`; the line of a missing file, with its places; the two endings; the line and the counts of `pack`; an option given twice | 10 |
| 4.3 | the order of stores, of records and of references; wanted once; held by its own store alone; the six words in their order; the places, `also` among them, and one listed once | 13 |
| 4.4 | the three words; the commit's form; an object that is no commit; a path that is not asked; a folder, a link and another repository's commit; the bytes unchanged; the caller's `GIT_DIR` taken out; the caller's setting kept | 12 |
| 4.5 | the hash when a file is asked; written over; the records and the entries `pack` takes | 4 |
| 4.6 | the three refusals of this brief; a bad source before a bad store; nothing written before a refusal | 5 |
| 4.7 | the three sources, each asked of every store; the first entry alone for a record's file; the name the id allows; a path from `/`; a `files.jsonl` that cannot be read; `spec`; the four tokens and the two stops; alone, with no other record | 15 |
| 4.8 | the ten members; the order; no line for an end, and none for a head that ends a record; null where not checked; written at a round's end, and outside a round with `records.jsonl`; an entry of another form | 17 |

That is 76. A plant is caught when any test is red. One that nothing catches is a missing case or script, and one is
added until it is caught. The program still checks its own list first, and still holds after every plant that no
store of the repository and no file of either pins folder has changed.

The whole list is run on the tree as it is committed, and a plant that does not build fails the run. The change of
`sub` fell short of this: one of its plants called a function it had removed, it was written again after the run and
run alone, and [`NODE_RESULTS.md`](NODE_RESULTS.md) says so.

That run was made on 2026-12-24, and it caught 372 of 373. The one it missed left the caller's `GIT_DIR` in, alone,
and no case can show that: every call but `init` names its repository with `--git-dir`, and `init` is given the
folder, which stands over the variable in git 2.43.0. So the part of 4.4 named "the caller's `GIT_DIR` taken out"
is held for the variables beside it and not for `GIT_DIR` itself. The plant in its place leaves `GIT_WORK_TREE` in,
with which git makes no repository to fetch into, and another leaves every variable in. An earlier pass, on a tree
that was not committed, had counted the missed plant caught. It stopped early, and never printed what had turned
red. Lines kept from the passes of the next minutes show the race in git's own upkeep (4.4) turning a case red
beside what a plant had done, in 7 of 60, and that is the likely cause. The list was committed again with that one
plant changed, as `a208e84a`, and the whole list was run again on that tree: the results say what it caught.

## 6. First measurements

| | the number nobody has read | estimate | bar, written before the run | if it is missed |
|---|---|---|---|---|
| G1 | `gather` over the twelve stores, from the three public repositories | 802 of 802, in 16 s | all 802, each with its digest. The time is printed and has no bar: it is the network's | what is missing is listed with its word, the stores' lines for it are read, and the research lead decides whether a row may cite it |
| G2 | a node made as the gate makes one, the twelve stores at `self`, that folder: lines signed in the first round, and in the next | every line, then none | every line, then none | the lines held back are listed with what each lacks |
| G3 | the first round of G2 by F3's protocol: the median of five processes, each alone, each with a new file | 100 s: the median of F3's nine readings, 75.7 s for about 12,156 rows, makes 97.5 s for 15,652, and the new step 2 s | 145 s: F3's bar for each row, 110 s for 12,155 rows, makes 141.6 s for 15,652 rows, and the new step's bar is 4 s. Rounded down | as F3: signing goes on every core. The new step's own time is printed apart |
| G4 | the rows of G2 at a second node of the same owner, joined by pairing, on loopback as F1: how many it holds and concludes | all of them, about 1,100 s after it joined, as in the trial | all of them within 2,400 s of its first row. The trial's last stretch began 1,025 s after the first row and took 69 s. CIRISEdge's next two passes would be due 600 s and 1,200 s after it. A run that needs both, with a last stretch twice as long, ends at 2,363 s. The time is CIRISEdge's and the store's, and this build has no part in it | nothing is built round it. The nodes' own words go in the results, and an issue is drafted for the research lead |
| G5 | `words.jsonl` at that second node, which has no store and is given a folder that `pack` and `gather` filled from a checkout: read 120 s after G4's last row | a line for each row, each with `held` equal to `digests`, and the findings of the first node | the same | the lines that differ are listed |
| G6 | the new step alone, by the gate's own timer as F4, on the file a G3 run left: the time one writing of `words.jsonl` takes at a node that holds every row and every file, the median of five processes | 2 s | 4 s, twice the estimate, as brief 2 set its bars | what is found for a file is kept between two writings while its size and its time stand. That changes choice 12, and is the research lead's |

G2, G4 and G5 are run by `harness/words_node.py`, shut in a network namespace as `harness/links_node.py` shuts
itself. G3 and G6 are the gate's, by the protocol of F3 and F4, given the folder G1 filled. G1 needs the network and
is run apart, before anything is shut in.

## 7. Tasks

1. This brief, read by the research lead.
2. `harness/pin_words.py` and `PINS_SHAPE.md`: the scripts, the cases, the sources' description and the stores. The
   change to `rust/study`, with brief 1's gate run again.
3. The referee grown by its own author, its test file, and the pins.
4. `study-words`, and the module's fourth file.
5. The gate's seven tests, green twice with the eleven of brief 2.
6. The planted faults, every one caught, the whole list run on the tree as it is committed.
7. G1 to G6.
8. Ship in one batch: the results, with the finding first and what is not claimed last; the statement in the field
   Method. Then a push on the lead's word.

Tasks 2 to 8 were done on 2026-12-24. The push was made that day too, on the research lead's word.

## The queue

A brief each. None is written.

4. **A store shared with a room.** A third placement, a private room, so that a store's rows reach the nodes of the
   people the owner chose and no other. Inside CIRISPersist the door takes such a row from a node's key, and the store
   says the members' nodes may receive it and a stranger's may not (w4). First a trial on real nodes: two owners, a
   room made through CIRISServer's own routes, and a row placed at it.
5. **The page**, built from the rows a node holds and served by the module.
6. **CIRISHolon's forward tools**, as reads of the module.
7. **The harvest tools**, if the research lead moves them.

When CIRISPersist serves the bytes a study row names: **the words on the mesh**, which is then a small brief, because
the module already holds each row's bytes and says which it lacks.

With no place in the order yet: the acts on a record, by the owner's word; and a row a person signs.

## Asked of other repositories

Two were posted on 2026-12-24, by the research lead's word: a comment on CIRISPersist #1365 and a new issue,
CIRISEdge #1224. [`WORDS_FOLLOWUPS.md`](WORDS_FOLLOWUPS.md) holds each as it was posted, and what changed between the
drafts and the posts. The question for CIRISServer was posted later that day, as CIRISServer #1107.

- **CIRISPersist #1365, item 2, "The bytes".** The issue asks that the bytes a study row names be kept and served. The
  comment adds what was found since. CIRISKernel has the rule for it since 0.9.0, inside the two gates
  CIRISPersist already asks. What is missing is on CIRISPersist's side, in three places: it presents those gates no
  study row, it keeps no bytes for one, and nothing calls the Kernel's check of such a blob when it comes. And the
  sizes, so that whoever builds it knows what a study store asks: the rows of the twelve stores name 17,031 blobs in
  44.4 MB, 316 of them over 16,384 bytes, the largest 582,665.
- **CIRISEdge #1224.** What t6 read: two nodes of one owner on loopback, the second joined by pairing to a
  first that held 15,650 rows at `self`, 62.4 MB, and 18 minutes until the second held them all, in three stretches.
  The question is whether a first catch-up is meant to wait for the sender's slices of 4,096 rows a pass, and whether
  a person's node may be given other limits: CIRISServer `v0.7.7` logs that "a person's node keeps edge's defaults".
  Nothing is asked for Study alone.
- **CIRISServer.** One question, for the next brief and not for this one: whether a module's own key may place a
  `scores` row at a private room that its owner is in. The server's rule is that the node's key signs no room row, and
  a study row placed at a room is not a row of the room's own content. w4 shows the door takes it.
  **Posted on 2026-12-24**, by the research lead's word, as
  [#1107](https://github.com/CIRISAI/CIRISServer/issues/1107), with what the source says at `v0.7.8` and at
  `next/0.7.9`. `WORDS_FOLLOWUPS.md` has it as posted.
