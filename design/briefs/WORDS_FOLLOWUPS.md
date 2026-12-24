# Two posts from the trial of brief 3

Written on 2026-12-23, and again on 2026-12-24 after a fresh reader read the brief. They come from the trial behind
[`WORDS.md`](WORDS.md), kept in [`words_trial/`](words_trial/). Both were posted on 2026-12-24, by the research
lead's word:

- CIRISEdge [#1224](https://github.com/CIRISAI/CIRISEdge/issues/1224), a new issue;
- CIRISPersist [#1365](https://github.com/CIRISAI/CIRISPersist/issues/1365#issuecomment-8015475763), a comment.

Each is below as it was posted. The drafts are in this file at commit `f5253318`.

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
