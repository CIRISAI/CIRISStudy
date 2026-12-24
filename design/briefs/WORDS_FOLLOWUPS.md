# Two posts from the trial of brief 3

Written on 2026-12-23, and again on 2026-12-24 after a fresh reader read the brief. They come from the trial behind
[`WORDS.md`](WORDS.md), kept in [`words_trial/`](words_trial/). Both were posted on 2026-12-24, by the research
lead's word:

- CIRISEdge [#1224](https://github.com/CIRISAI/CIRISEdge/issues/1224), a new issue;
- CIRISPersist [#1365](https://github.com/CIRISAI/CIRISPersist/issues/1365#issuecomment-8015475763), a comment.

Each is below as it was posted. The drafts are in this file at commit `f5253318`.

A third post came after the build: a comment on CIRISEdge #1224 with a second reading, posted on 2026-12-24 by the
research lead's word. It is further down in this file, and it had no draft here.

A fourth came the same day: the question for CIRISServer, which [`WORDS.md`](WORDS.md) had drafted in one paragraph.
It was posted as a new issue, CIRISServer [#1107](https://github.com/CIRISAI/CIRISServer/issues/1107), by the
research lead's word. It is at the end of this file, with the answers that three earlier posts had by then.

What changed between the drafts and the posts:

- **The lines.** A draft's lines were cut at 120 characters. A post has one line a paragraph, because the host
  breaks a comment's line where it is cut. No word changed by that.
- **CIRISEdge's own issues were read for one on this wait.** Before the post, the titles of the newest 430 were
  searched. After it, all 757 that are no pull request, open and closed, by the words `advertis`, `slice`, `backlog`,
  `catch-up`, `first sync`, `joiner` and a dropped `Have`. Four were read: #1060, open since 2026-11-30, on what
  re-advertising costs; #1103, where a person fetch meets the same drop at a session's bound; #968, a late joiner's
  catch-up at 44.1; and #1182, closed, a walk of the whole feed at each re-ask. None is on this wait. The post names
  #1060 in one added line, and #1103 was added to that line two minutes after the post.
- **The source at CIRISEdge's `main`.** The three files quoted, `src/mesh/replicate.rs`, `src/mesh/driver.rs` and
  `src/store_port/persist.rs`, are the same at `main`, `6d56732`, as at the tag `v47.7.0`.
- **Three sentences of the comment for #1365.** Of `may_receive`, "without asking the plane" was added, after its
  lines were read again: the gate answers `Go` for such a blob once the row rules it in and the sender holds a
  receipt. Of `put_for_row`, "a row that is neither" became "a row that is no file row", the function's own word: it
  presents a manifest row as a file row. And "CIRISStudy's next brief proposes to gather them" became "CIRISStudy's
  brief 3 (`design/briefs/WORDS.md`) gathers them", since the lead gave the word to build it.
- **A last line on each**, as on the posts of 2026-12-23: "Written from a session working in CIRISStudy." Under it
  the host shows one line more, which the tool that sent the post adds and which names that tool. It is not below.

## CIRISEdge #1224

Its title: **A second node of one owner took 18 minutes on loopback to hold 15,650 rows of the first**

> **What was run.** Two nodes of one owner on one machine, in a network namespace with the loopback interface alone. Each is CIRISServer `v0.7.7` (`213aa37c`) with CIRISEdge `v47.7.0` (`c1ba362c`) and CIRISPersist `v63.4.2`, started with CIRISStudy's module as its adapter, with `--bootstrap` naming the other node or `none`, and with software keys. The first node held 15,650 `scores` rows that its module had signed with the node's key and placed at `self`. The second node's store file later kept them in 62,357,934 bytes, 3,881 to 5,118 bytes a row. The second node began with none of them and was joined to the first node's owner by pairing, the way CIRISServer's `tests/add_device_v62.rs` drives it.
>
> **What was read.** The second node held and concluded all 15,650. When each came is from its own store, which keeps the time it first held each statement. Counted from the first row, which came a second or two after the join:
>
> | seconds after the first row | rows first held | in all |
> |---|---|---|
> | 0 to 194 | 12,180 | 12,180 |
> | 215 | 119 | 12,299 |
> | 236 | 21 | 12,320 |
> | 547 to 554 | 650 | 12,970 |
> | 574 | 56 | 13,026 |
> | 1,025 to 1,052 | 2,475 | 15,501 |
> | 1,073 | 126 | 15,627 |
> | 1,094 | 23 | 15,650 |
>
> No row was first held between 236 s and 547 s, or between 574 s and 1,025 s.
>
> The second node's log has `ciris_field: refused token="mesh_have_dropped"` four times, 118 s to 143 s after it joined, with the counts 772, 2,448, 2,205 and 1,219. Its summary of repeated lines counts a fifth, 5 s later, that it did not print. No such line comes after that.
>
> **What the source says.** `src/mesh/driver.rs`, at its head: "`PeerSession::accepting` is not consulted: holding back a `Have` would hold back the `Want`s queued behind it on the same channel, and two peers each doing that could deadlock. A `Have` over the session's bound is dropped and counted by the session and is advertised again on the peer's next refresh." In `src/mesh/replicate.rs` the defaults are `max_backlog: 4_096`, `readvertise_ms: 30_000`, `readvertise_max_ms: 600_000` and `readvertise_slice: 4_096`, and over the last: "Each pass takes one slice of the old range, from where the last slice ended, wrapping at the end. With the defaults (4,096 rows, passes 600 s apart at the cap) a row whose first copies were lost waits at most one full cycle for its next repeat: about 100,000 / 4,096 = 25 passes, a little over four hours."
>
> Set beside the times: 15,650 rows are four slices of 4,096. The waits between passes are 60 s, 120 s, 240 s, 480 s and then 600 s, and the two late stretches began 478 s apart. Counted back from the first of them by 240 s, 120 s and 60 s, the first pass would have begun 127 s after the first row, and the drops were logged between 117 s and 142 s after it. So what was read looks like what is built: the first pass offered the whole feed again, the second node dropped what it had no room for, and those rows came when the fourth pass and the fifth reached their slices. That is a reading. Neither node's log says when a pass began, and it was not looked into further.
>
> One thing more, from `plan_slices`: "The class whose turn it is takes the slice, unless its old range is empty; then the other does." Neither node here held a row of class 1, so class 2 had a slice at each pass. A person's node that has rosters or grants would give class 2 a slice at every second pass. That was read and not run.
>
> **The question.** Is this what is meant for a first catch-up between two nodes of one owner, on a link with no shaping? The source speaks of a row "whose first copies were lost". Here no copy was lost: the second node dropped the offers itself in its first two and a half minutes, and then received nothing for five minutes, and again for seven and a half. By the source's own numbers a store of 100,000 rows could take hours. If that is as meant, nothing is asked. If it is not, two things might shorten it, for whoever knows the design: a receiver that asks again for what it dropped once it has room, or a sender that repeats sooner to a peer that has just joined. CIRISServer `v0.7.7` logs at start that "a person's node keeps edge's defaults", so an owner has no setting for it today.
>
> **What is weak**
>
> - One run.
> - Other work ran on the machine's 4 cores at the time: a build and its tests. The first stretch may be slower for it. The waits between the stretches are timers.
> - Loopback only, and rows of one node's own key at `self` only.
> - Which rows came late was not looked at.
> - That the late stretches are the sender's passes is read from the source and from the times. No log shows it.
>
> The driver is `design/briefs/words_trial/second_node.py` in CIRISAI/CIRISStudy, with the lines it printed beside it. `arrivals.py` there counts the times from a copy of the second node's store file. The rows are CIRISStudy's four families, CC 3.1.12.
>
> Related: #1060, on what re-advertising costs, and #1103, where the same drop at a session's bound is seen from a person fetch.
>
> _Written from a session working in CIRISStudy._

## CIRISPersist #1365, a comment on its item 2, "The bytes"

The issue asks that the bytes a study row names be kept and served. The comment adds what was found since.

> On item 2, "The bytes": what was found since, and the sizes.
>
> **CIRISKernel has had the rule since 0.9.0, and CIRISPersist already asks the gates it is in.** `crates/ciris-kernel/src/blob.rs`, "A blob whose size no row declares (0.9.0; CC 2.6.1.4, CC 5.4.3)": "A row's `evidence_refs` names the blobs it cites, served under the row's own family and audience". At `kernel-v0.9.0` that is inside `may_offer_under`, which gives `declared(files, digest)` to `copy::route_blob`, and inside `may_receive`, which answers `Go` for a blob whose size no row declares without asking the plane, and leaves its bound to `arrived`. CIRISPersist `v63.4.2` calls both gates in `src/ask/blobs.rs`. So what is missing looks to be on CIRISPersist's side, in three places:
>
> - `gather` presents the gates the file rows at the digest and the manifest rows that name it, and no other row. A study row that names the digest in its `evidence_refs` is not among them.
> - `put_for_row` answers `NoFileRow` for a row that is no file row, so no bytes are kept for a study row.
> - Nothing calls the Kernel's `arrived`, which holds the bound for a blob whose size no row declares.
>
> At `kernel-v0.10.0` the Kernel's `blob.rs`, `copy.rs` and `planes.rs` are unchanged.
>
> **What a study store asks.** Counted by code over CIRISStudy's twelve stores on 2026-12-24, 15,652 rows:
>
> | | blobs | bytes | over 16,384 bytes | the largest |
> |---|---|---|---|---|
> | record files, each the first digest of a row | 15,652 | 23,449,676 | 0 | 14,224 |
> | other files a row cites that its store holds | 577 | 7,076,097 | 124 | 124,260 |
> | other files a row cites that no store holds, named by repository, commit and path | 802 | 13,906,705 | 192 | 582,665 |
> | all that the rows name | 17,031 | 44,432,478 | 316 | 582,665 |
>
> A file is named by more than one row. Counted once for each row that names it, the rows name 26,986 blobs in 254,034,404 bytes, and one file is cited by 89 rows. 2,298 records more wait and have no row, so no row names their bytes.
>
> **What was tried meanwhile.** With the 802 files fetched from their sources and put in a folder, a node signed all 15,650 rows of the stores as they then were, where it had signed 12,156. The bytes themselves stay where each node's keeper put them: a second node of the same owner held every row and none of the bytes. CIRISStudy's brief 3 (`design/briefs/WORDS.md`) gathers them again at each node from the sources, and checks each against its digest. That is a way round, and it ends when the store serves them.
>
> **What is weak**
>
> - The Kernel's rule and the three places in CIRISPersist were read and not run.
> - The sizes are of one repository's stores.
>
> _Written from a session working in CIRISStudy._

## CIRISEdge #1224, a comment after the build: a second reading

Posted on 2026-12-24 at 15:52 UTC, by the research lead's word:
[the comment](https://github.com/CIRISAI/CIRISEdge/issues/1224#issuecomment-8038515102). The issue had no comment
before it. The reading is G4 of [`WORDS_RESULTS.md`](WORDS_RESULTS.md), made at 05:00 UTC the same day.

What was read before the post, between 15:30 and 15:50 UTC:

- **The issue as it stood.** Its numbers are the trial's, and the comment sets G4 beside them.
- **CIRISEdge's newest tags and its open release.** `v47.7.1` was the newest tag. A pull request for 47.8.0, #1234,
  was open and not merged. Its description lists ten issues it closes, and does not name #1224. Three of those ten
  were read: #1222, #1229 and #1231. #1229 is about the same doubling wait, where a session's list was lost with its
  link, and the comment quotes its last sentence. Neither `v47.7.1` nor that branch was run.
- **What else ran on the machine during G4**, from the session's own record of its commands between the start of
  the two nodes and their end: files were read, and it waited. No build, no test and no gate.

The comment's table is not the one in `WORDS_RESULTS.md`. That one has what the harness printed, which gives the end
of a stretch to 15 s. This one is counted from a copy of the second node's store file by
[`words_trial/arrivals.py`](words_trial/arrivals.py), as the trial's table was. What it printed:

    15652 study rows, of 1 signer(s); by family: {'study:comparison': 2412, 'study:link': 2952, 'study:statement': 10288}; by placement: {'self': 15652}; bytes: 62366041, from 3881 to 5118 a row
    other statements in the store: 32; by family: {'(no family)': 5, 'identity:occurrence': 11, 'key:record': 11, 'ownership:.relation:.target_kind:.version': 4, 'trust:.job:.version': 1}
    the first row was first held at 2026-12-24 05:00:42 UTC
    first held: stretches with no more than 20 s between two rows, counted from the first row
           0.0 s to    167.5 s:  11381 rows,  11381 in all
         187.9 s to    189.0 s:    131 rows,  11512 in all
         209.2 s to    209.4 s:     15 rows,  11527 in all
         531.2 s to    546.3 s:   1548 rows,  13075 in all
         566.7 s to    567.5 s:    116 rows,  13191 in all
        1010.1 s to   1030.5 s:   2308 rows,  15499 in all
        1050.8 s to   1051.6 s:    132 rows,  15631 in all
        1071.9 s to   1072.0 s:     21 rows,  15652 in all
    admitted: stretches with no more than 20 s between two rows, counted from the first row
           0.0 s to    167.5 s:  11381 rows,  11381 in all
         187.9 s to    189.0 s:    131 rows,  11512 in all
         209.2 s to    209.4 s:     15 rows,  11527 in all
         531.2 s to    546.3 s:   1548 rows,  13075 in all
         566.7 s to    567.5 s:    116 rows,  13191 in all
        1010.1 s to   1030.5 s:   2308 rows,  15499 in all
        1050.8 s to   1051.6 s:    132 rows,  15631 in all
        1071.9 s to   1072.0 s:     21 rows,  15652 in all

The comment gives the five lines of the second node's log by their times and counts. The times are counted from the
first row's time in that store, 05:00:42.908 UTC, which the script prints to the second. The log is not kept here,
and neither is the store file.

The comment, as it was posted. Under it the host shows one line more, which the tool that sent it adds.

> **A second reading, with nothing else run beside it.** The issue names as weak that it was one run, with a build and its tests on the machine. The same thing was read again on 2026-12-24: two nodes of one owner on one machine, in a network namespace with the loopback interface alone, on the same versions (CIRISServer `v0.7.7`, CIRISEdge `v47.7.0`, CIRISPersist `v63.4.2`), with software keys, the second node joined by pairing. The first node held 15,652 rows at `self` this time. The session that drove the run started no build and no test while it ran.
>
> **What was read.** The second node held and concluded all 15,652. Its first row came 3.5 s after the join and its last 1,072 s after the first, where the first run read 1,094 s. When each came is again from the second node's own store, counted from the first row:
>
> | seconds after the first row | rows first held | in all |
> |---|---|---|
> | 0 to 168 | 11,381 | 11,381 |
> | 188 to 189 | 131 | 11,512 |
> | 209 | 15 | 11,527 |
> | 531 to 546 | 1,548 | 13,075 |
> | 567 | 116 | 13,191 |
> | 1,010 to 1,031 | 2,308 | 15,499 |
> | 1,051 | 132 | 15,631 |
> | 1,072 | 21 | 15,652 |
>
> No row was first held between 209 s and 531 s, or between 568 s and 1,010 s: 322 s and 443 s with nothing. The first run had 311 s and 451 s.
>
> In the first stretch the rows came at about 47 a second for 100 s, and at about 99 a second from then until 168 s.
>
> The second node's log has `ciris_field: refused token="mesh_have_dropped"` five times, 101 s to 126 s after the first row, with the counts 497, 2,899, 2,840, 907 and 3,218. No such line comes after that.
>
> **Set beside the first run.** The two late stretches began 479 s apart, and 478 s apart the first time. Counted back from the first of them by 240 s, 120 s and 60 s, the first pass would have begun 111 s after the first row, where the first run gives 127 s. Against the first run the drops began 16 s earlier, and the two late stretches 16 s and 15 s earlier: the same times, moved as one. So the two waits are there without the other work on the machine, and the reading in the issue fits a second time. It is still a reading: neither node's log says when a pass began.
>
> What moved is how much came before the first wait: 11,527 rows here and 12,320 the first time. So 4,125 rows waited for the late passes here, and 3,330 there.
>
> **What is weak**
>
> - Two runs now, both on one machine, on loopback, on the same versions.
> - Not run on `v47.7.1`, nor on the branch of the pull request for 47.8.0 (#1234), which does not name this issue. #1229, which that pull request closes, is about the same doubling wait where a list was lost with its link, and says: "The doubling wait stays for a list that overflows."
> - The machine is shared, and its load was not measured.
> - Rows of one node's own key at `self` only. Which rows came late was not looked at.
>
> **Where it is kept.** CIRISAI/CIRISStudy at `e840ce8c`. The driver is `harness/words_node.py nodes`, and the lines it printed are those that begin `G4` in `fields/method/study/store/runs/words.measure.txt`. `design/briefs/WORDS_RESULTS.md` has the account, under "First measurements". The table here was counted from a copy of the second node's store file by `design/briefs/words_trial/arrivals.py`, as the first run's was.
>
> _Written from a session working in CIRISStudy._

## CIRISServer #1107, the question about a private room

Posted on 2026-12-24 at 17:21 UTC, by the research lead's word:
[the issue](https://github.com/CIRISAI/CIRISServer/issues/1107). Its draft was one paragraph of
[`WORDS.md`](WORDS.md), under "Asked of other repositories". The post is longer, because the source was read again
first.

What was read before the post, between 16:50 and 17:20 UTC:

- **CIRISServer at the tag `v0.7.8`, `04c66e84`, and at its branch `next/0.7.9`, `5397d877`.** The head of
  `src/rooms.rs`, `AdapterContext` in `src/adapter.rs`, `rows_of_room` in `src/rooms/opened.rs` and the head of
  `src/room_moderation.rs`: the same at both. At the branch, every place under `src/` that asks for a room's rows by
  family was looked for by `content_of` and `family_of_dimension`. Each asks for one named family. At the branch,
  `src/owner_gate.rs` has `owner_caller`, `OwnerCaller` and `GateRefusal` public. Nothing was run.
- **CIRISServer's issues**, searched for one that asks this, by the words `adapter room`, `module room key`,
  `node key room row`, `scores room adapter`, `study` and `adapter key sign`. None does. #1035 tracks the moderation
  that is being restored and #919 a room's governance, and neither is about a module.
- **The answers given that day** on #1105 and #678, which are below. #1105's answer is why the post names the owner
  gate.
- **CC 3.1.12** on CIRISConstitution's `rc24`, at `12a643c8`, and the rows of the four families in
  `signers_table.rs` and `audience_table.rs` of CIRISKernel `kernel-v0.9.0`.
- **The trial's own lines for w4**, [`words_trial/words_private.txt`](words_trial/words_private.txt), and its probe.

Under the post the host shows one line more, which the tool that sent it adds and which names that tool. It is not
below.

Its title: **For a module: may the node's key place a `scores` row at a private room its owner is in?**

> CIRISStudy's module for CIRISServer, `ciris-study-node`, signs each record of a store as a `scores` row of one of four families: `study:statement`, `study:comparison`, `study:link` and `study:use` (CC 3.1.12, on the Constitution's branch `rc24`). Today it places a store with its owner alone or with everyone. Its next brief is a third placement, a private room, so that a store's rows reach the nodes of the people the owner chose and no other. One question comes before that brief is written. Nothing here blocks what is built.
>
> Read on 2026-12-24 at the tag `v0.7.8` (`04c66e84`) and at `next/0.7.9` (`5397d877`). The places quoted are the same in both.
>
> ## The question
>
> May a module sign such a row with the node's own key and place it at a private room that the node's owner is in?
>
> Or is every row placed at a private room to be signed by the owner's room key, as a message is?
>
> ## What the source says
>
> - `src/rooms.rs`, at its head: "Every private-room row is signed by that key and names its voice head (the key's own record, a voice of one key) under `refs.also.voice`. The node key never signs a room row and is never a leaf."
> - `src/adapter.rs`: an adapter is given an `AdapterContext`, which has `engine`, `key_id` and `cfg`. The `key_id` is the node's. An adapter is given no room key, and no way to ask for a signature by one.
> - `src/rooms/opened.rs`, `rows_of_room`: "Every message and file row held in `group`". Every read of a room that was found asks for one family by its dimension: a message, a file, a call, a key grant, a proposal, a removal. None asks for the rows of another family placed at the room.
>
> A study row placed at a room is not a row of the room's own content. It is no message, no file and no row of the roster. So the sentence at the head of `src/rooms.rs` may not be about it. That is the question.
>
> ## What the layers under the server say
>
> - **The Constitution**, CC 3.1.12 at `rc24` (`12a643c8`): "Any key MAY sign a row of the four families under its own name." And: "A node's key or an agent's key signs under its owner-binding". And: "A row of the four families MAY be placed at any `cohort_scope`".
> - **CIRISKernel** `kernel-v0.9.0`: `signers_table.rs` gives each of the four families `Who::AnyRegistered` with `Via::None`, and `audience_table.rs` allows each `Placement::TargetedRoom`.
> - **CIRISPersist** `v63.4.2`, run: one probe, put after the last line of a copy of its own `tests/blob_gate_private_room.rs`, in that test's own room of two. The row is a `study:statement:v1` with `cohort_scope` `community` and the room as its `community_id`, signed by the key of the founder's node. That node is bound to its person and, in the room, is owned by the founder's room key, as the test makes it.
>   - The door took the row, and its state is `Seated`.
>   - `may_receive`, asked at the founder's node, answers yes for that node, for the member's node and for both room keys. It answers no for a stranger's node, and no for the member's own key as a person.
>
> ## If the answer is yes
>
> Two things follow, and it would help to know whether both are meant.
>
> 1. Such a row is read by a module on each member's node, from the engine. Nothing of the server's reads it, and no route shows it.
> 2. A moderator's hold does not reach it today, because `src/room_moderation.rs` asks the hold for a room's messages and files. CC 3.1.12 says: "A community's moderation reaches a row placed in it as it reaches any other row there." Is that the server's to do for every family placed at a room, or a module's to do for its own families?
>
> ## If the answer is no
>
> What should a module use in its place? It has no room key. On `next/0.7.9` the owner gate is public (#1105), so a module's route can know that the owner asks. A way to have the owner's room key sign a draft at a room, behind that gate, would be the seam.
>
> ## Where it is
>
> In CIRISStudy at commit `6107f667b25fe9a031a7426f9095b0367c0a3275`: `design/briefs/words_trial/words_private_append.rs` is the probe, and `words_private.txt` has the ten lines it printed. `design/briefs/WORDS.md`, "The queue", item 4, is the brief that waits for this.
>
> **What is weak in this issue**
>
> - The probe ran inside CIRISPersist, with stores in memory and keys made from fixed bytes. No real node was started, and no room was made through the server's routes.
> - `may_receive` says who may be served. Nothing was served to anyone.
> - The server was read and not run. Its reads of a room were looked for by `content_of` and `family_of_dimension` under `src/`. A search is not proof of absence.
> - The row in the probe is not sealed. Whether a row placed at a private room should be was not looked into.
>
> _Written from a session working in CIRISStudy._

## Answers, read on 2026-12-24

Three posts had an answer by 17:10 UTC. Each answer is its repository's own. A few of its words are given here, and
the link has the rest.

- **CIRISEdge #1224**, [answered](https://github.com/CIRISAI/CIRISEdge/issues/1224#issuecomment-8040306846) at
  16:59 UTC: "No, this is not what is meant." The slow repeats were made for a copy that a broken link lost, and not
  for offers that a receiver drops for want of room. 47.8.0 does not change it, which its author read and did not
  run. The answer says it meets every second device of a person whose store holds more than about four thousand
  rows when it joins. The cure intended is neither of the two the issue suggested: the sender is not to walk more
  than about two thousand offers past what the peer has asked for. It is to come right after 47.8.0, and the answer
  asks that Study's driver be run once more on the result.
- **CIRISServer #678**, [answered](https://github.com/CIRISAI/CIRISServer/issues/678#issuecomment-8040530593) at
  17:07 UTC: the reading is right. `claim-remote` "claims a node for an owner and nothing more", and the step its
  comment describes no longer exists. Pairing is the way to add a node that should hold the owner's rows. A
  person's own server that the app claims through `claim-remote` holds none of its owner's rows today. The mend, to
  let `claim-remote` finish as pairing does, is not in 0.7.9.
- **CIRISServer #1105**, [answered](https://github.com/CIRISAI/CIRISServer/issues/1105#issuecomment-8040530044) at
  17:07 UTC: both things asked are on the branch `next/0.7.9`, at `5397d877`, "compiled, not released yet". And: "An
  adapter's routes are not meant to be public reads only." The branch was read here: `src/owner_gate.rs` has the
  three public, and `src/lib.rs` has `pub use ciris_verify_core`.

CIRISPersist #1364 and #1365 and CIRISConstitution #296 had no answer then.

What follows for Study, none of it done:

- When 0.7.9 is out, the module's own pin of `ciris-verify-core` can go, and a route for the owner can ask the
  server's gate.
- `harness/links_node.py --join claim-remote` reads a way that is now known to carry no rows.
- A run of `harness/words_node.py nodes` is asked for once CIRISEdge's cure is out.

The module was checked against CIRISServer `v0.7.8` that day, in a copy of this repository's tree with the three
tags changed: `cargo check` of the workspace ended with 0 and no warning. Nothing was run, and the repository still
names `v0.7.7`.
