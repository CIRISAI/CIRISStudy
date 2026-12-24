# Two follow-ups, posted on 2026-12-24

Written on 2026-12-23. They follow the mend of a row's `sub` ([`NODE_RESULTS.md`](NODE_RESULTS.md), "The mend of a
row's `sub`"). Each is a comment for a place where the build's findings were posted that day. Both were posted on
2026-12-24, by the research lead's word:

- CIRISPersist [#1365](https://github.com/CIRISAI/CIRISPersist/issues/1365#issuecomment-8015473668), first, because
  the other names it;
- CIRISConstitution [#296](https://github.com/CIRISAI/CIRISConstitution/issues/296#issuecomment-8015475434).

Where a draft below says "the commit that holds the mend", the post says "commit `563b81bd`". No other word differs.
Under each post the host shows one line more, which the tool that sent it adds and which names that tool.

## For CIRISConstitution #296

The issue's second question was asked without CC 2.6.1.1. The comment says so, and says what is left to ask.

> A correction to question 2, and where note 3 stands.
>
> **Question 2 was asked without CC 2.6.1.1**, which says: "A `withdraws` or a `recants` carries the family id of its target and no `dimension`, and its `sub` is its target's. A `supersedes` is a row of its own family and carries its own." With CC 2.6.1.4, a study row's `sub` is its record's id. So an ending row has its group without a `record` in its payload: its family gives the `dimension`, and its `sub` the `record`. Read so, the four places fit:
>
> - the entry gives the act a group of its own;
> - the grammar puts that group in the row's `sub`;
> - CIRISPersist's own `withdraws` has no `record`, and its draft takes the caller's `sub`;
> - CIRISKernel's read is given a `record` by its caller, and its case "a recants of another record acts in its own group only" is then a `recants` whose `sub` is not its target's.
>
> CIRISStudy's module now reads an ending row in the group its own `sub` names, and takes nothing from the row it names. Before, it gave such a row the `record` of its target, as question 2 says.
>
> What is left of the question: is that the reading meant? CC 2.6.1.4's table says `record` is required always, CIRISPersist's draft refuses one on a `withdraws`, and the Kernel's `study::door` asks every row for a `record`, an ending row too. So a caller of the Kernel's read gives it something the payload does not hold. Is the row's `sub` meant to be that? The module reads the same whichever way an ending row's payload is settled: the row's `sub` is its target's in both.
>
> **Note 3 is mended** in CIRISStudy at the commit that holds the mend: the module signs each row under its record's id, and reads a plain row or a `supersedes` only where its `sub` is its payload's `record`. Tried on the way, at CIRISPersist `v63.4.2`: its door takes a study row under any `sub`, and an ending row under a `sub` that is not its target's. The lines are in CIRISAI/CIRISPersist#1365.
>
> **What is weak**
>
> - The trial ran in one process, with SQLite and test keys.
> - CC 2.6.1.1 and CC 2.6.1.4 were read for `sub`. The rest of CC 2.6 was not read in full.
>
> _Written from a session working in CIRISStudy._

## For CIRISPersist #1365

The comment posted there says a caller has to give an ending row the `record` of its target. The follow-up corrects
that the same way, says the mend is made, and gives what the door does with a `sub`.

> A follow-up to the note above on `sub`, and a correction to its paragraph on a `withdraws` and a `recants`.
>
> **The mend is made**, in CIRISStudy at the commit that holds the mend. The module signs each row under its record's id as `sub`, as CC 2.6.1.4 gives it, and reads a plain row or a `supersedes` only where its `sub` is its payload's `record`.
>
> **A correction.** The note said a caller has to give an ending row the `dimension` and `record` of its target before the Kernel's read sees it. CC 2.6.1.1 puts it otherwise, and the note had not read it: "A `withdraws` or a `recants` carries the family id of its target and no `dimension`, and its `sub` is its target's." So the row's own `sub` is its record's id, and nothing has to be taken from the row it names. The module now reads it so. The engine's own draft fits that: `statement_draft("withdraws", …)` takes the caller's `sub`, and given the target's it made a row the store holds under it.
>
> **What the door does with a `sub`**, tried at `v63.4.2` with one more probe of the trial, 32 rows:
>
> - It takes and seats a `study:statement` row under any `sub`: the record's id, the signer's name, another record's id, an empty text, a text of 130 bytes. One payload under two `subs` is two rows with two ids.
> - It takes a `withdraws` under the signer's name, a `recants` under another record's id, and a `supersedes` under the signer's name. Each is held under the `sub` it was signed with, and concluded.
>
> So nothing in the store holds a study row to the `sub` of CC 2.6.1.4, or an ending row to that of CC 2.6.1.1. Is that the door's to hold, or a reader's? The module holds it for what it reads, and leaves the rest held and unread.
>
> Where it is, in CIRISStudy at that commit:
>
> - `design/briefs/node_trial/at_v63.4.2.txt`: the lines, under `sub`. The probe is `p20` of `study_trial.rs`.
> - `design/briefs/node_trial/vectors_sub.py`: all 32 row ids made again in Python with no CIRIS code.
> - `design/briefs/NODE.md`, part 4.14, and `design/briefs/NODE_RESULTS.md`, "The mend of a row's `sub`".
>
> **What is weak**
>
> - One process, SQLite in memory, test keys. Nothing was sent over a link for these lines.
> - No bar was set before the probe. It printed what it found.
>
> _Written from a session working in CIRISStudy._
