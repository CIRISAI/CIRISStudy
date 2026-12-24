# CIRISStudy

**A way for people to learn together safely and openly.**

That is what Study is meant to be once it is ready. It is not ready, and [how far this is so](#how-far-this-is-so)
is set out below. On the CIRIS mesh it is meant to give three things:

1. **Publishing with no publisher.** A record travels as a signed row in CEG, the grammar. Any key may sign under its
   own name, and the signer chooses who receives it: own devices, a family, a room, or everyone.
   [CEWP](https://ciris.ai/cewp) is the network of nodes that pass the rows.
2. **Disagreeing with no editor.** The [Constitution](https://github.com/CIRISAI/CIRISConstitution)'s entry for Study
   says: "Two signers that disagree are two records, and the reader's trust set decides which it believes." Only its
   signer takes a record back.
3. **Keeping order with no owner.** An open record that nobody keeps in order fills with noise, and one that an owner
   keeps in order is the owner's. The mesh splits the job:
   - each reader chooses whose records and labels count;
   - each community moderates its own room, through moderators the members can overrule and recall;
   - nobody can ban a community.

   The entry says this reaches Study: "A community's moderation reaches a row placed in it as it reaches any other
   row there."

None of it decides what is true. A signed row says that its signer says the checks held.

## What it is today

**A careful way to find things out, with people in charge of it.**

CIRISStudy exists so that a claim has grounds, a step has permission, and a person can always say stop.

*This is a draft. The process grew out of a working project. CIRISHolon reports that six of its registrations went
through the eleven steps in order on 2026-12-18 and 2026-12-19, and that five of the steps asked too little. The steps
were amended from that account on 2026-12-21. Study hasn't checked the account against the records. The record format
has a checker that runs. It isn't frozen.*

## Five rules

1. **If in doubt, stop.** When something is missing, unclear or unmeasured, the answer is "you may not go on".
2. **Permission is narrow, and it runs out.** It says which step, how far, and who said yes. Finishing one step never
   permits the next.
3. **Ask first whether to ask.** Some questions should be left alone, for now or for good. "No" is an answer, and the
   reason gets written down.
4. **A person can always halt it.** Nothing can switch that off ahead of time.
5. **Stopping counts.** It's written down with the same care as a finding.

## What it looks like

Say you want to know whether music makes bean plants grow faster. You write down every possible answer before you look.
Someone who hasn't seen your work tries to find holes in the plan. You seal it, grow the beans, and measure them three
times. Then you open the envelope and say only what you earned.

The whole thing is eleven steps, told with the beans, in [`PROCESS.md`](PROCESS.md).

Work that was done before any of this existed gets its own route, the [harvest](HARVEST.md). It goes back to the original
record, lists what was tried, and brings out the findings with their evidence attached.

## Where it has been used

Two pieces of work that people outside the project have been asked to check. Neither shows that the process works,
and neither outside page names Study.

**New work: a paper.** [One walk: the object, its constants, and what they are
named](https://askully.org/posts/ASK-2612.00021/) was posted on Askully on 22 December 2026, where it is open for
collaboration. Its code is CIRISHolon at the tag `one-walk`. There `PROCESS.md` calls itself "the copy of
CIRISStudy's `PROCESS.md`", and the paper's results are kept as 322 Study records: 166 statements and 156 links.
The store here holds all 322 with the same bytes, and the checker passes each.

- The page says how the work was checked on the way: "a review of a computation's registered plan before it was
  frozen, a second program written without sight of the first, and a separate read of the result".
- Of the 38 registrations the paper lists, 6 were frozen on 2026-12-18 or 2026-12-19, the days that `PROCESS.md`
  says the process was run. 31 were frozen before Study's first commit on 2026-12-16, in the project the steps grew
  out of. One has no freeze on record.
- The page says what is not established: "that these mathematical objects are the physical ones".
- The page says: "The paper is not peer reviewed." On 2026-12-24 it had no part for reviews.
- A record that passes the checker has its parts in order. That does not make the paper right.

**Past work: a run.** RATCHET ran CIRISAgent against market 4 of the challenges at ai-safety-claims.com on
2026-12-09, a week before Study's first commit. The [harvest](HARVEST.md) read the run afterwards. It wrote 12
statements from the report and compared 7 rules with what was found. The rules were on record on 2026-12-05, four
days before the result.

- A [post on LessWrong](https://www.lesswrong.com/posts/Mur5whnHkhdhCYyNa/instead-of-p-doom-predict-ai-safety-subproblems)
  by Gunnar_Zarncke, who wrote the challenges, says: "The most promising prior art seems to be Eric Moore's CIRIS."
  It says its author found evidence that the implementation addresses "at least some aspects of the challenges
  from markets 3, 4, 5, 6, 8, 11, 13, and 15".
- The post says the sketch has runs that meet the bars "and all qualification criteria except adversarial selection
  of the episodes on which CIRIS is tested". Study's record agrees: the cases are "author-written and not
  adversarially selected".
- Of the 7 rules, Study's record has 6 met and 1 missed. Under the scoring as frozen, authority-change uptake was
  35/40, short of its 0.90 bar. The run's report says every bar is met under a scoring rule amended after the run
  was read.
- The run was not made by Study's steps. RATCHET took them up on 2026-12-22, for plans drafted from that day. A
  branch there holds a draft milestone, which says it "stakes nothing". Neither that branch nor RATCHET's `master`
  held a Study record of RATCHET's own on 2026-12-24.

The two statements are `study.in_use.one_walk` and `study.in_use.market_4`, in
[`fields/method/study/store`](fields/method/study/store). What each page said, and the count behind every number
here, are kept beside them.

## Where the records live

Today every record here is a file in this repository, and a repository has an owner. For one project that is right:
a person is in charge. For research shared by people who answer to no one owner, it is the weak point.

So the records are made to travel as signed rows on the CIRIS mesh. CEG is the grammar of those rows, and CEWP is the
network that passes them: nodes that people run themselves, with no operator in the middle. The Constitution's branch
`rc24` registers Study's four kinds of row, provisionally, as CC 3.1.12. Its paper on the mesh calls such a network
[Web4](https://github.com/CIRISAI/CIRISConstitution/blob/main/web4/CIRIS_Web4.md).

Study brings what a record has to hold, the steps that earn one, and the check. The rest is the mesh's, and without
it Study could not be open.

Study needs no network to be used. Every record here was made in a plain repository.

### How far this is so

| | |
|---|---|
| A node signs a store's rows with its own key, and its owner's second node receives them | run on one machine with the network shut out: all 15,652 rows that the twelve stores then held |
| A stranger's node receives what was placed for everyone, and nothing else | run on one machine: 3 of 3 rows, and none of 3 placed for the owner alone |
| A person's own key signs a record | not built: a node's key has signed every row |
| A record's own words reach another node | not on the mesh, which keeps no bytes for a study row (CIRISPersist #1365). A second keeper fetches the cited files from their repositories, and each is held to its digest |
| A record placed in a family or a room | not built |
| A signer takes a record back on a node | not built: the module signs no end. Its read knows one, and the gate's scripts show it |
| A reader's trust set choosing between two signers | staged in the Constitution's register. Study's read shows each signer's record apart and weighs none |
| A room's moderation of a study record | the rule is CC 3.1.12's. In CIRISServer `v0.7.8` a moderator's hold is on a message or a room file, and nothing in its source names a study row |
| Members overruling a moderator, or electing one | staged in the Constitution's register |
| A room that anyone may join | switched off in CIRISServer `v0.7.8` |
| A store on the live mesh | none |
| That such a network resists capture | a research thesis, by the Constitution's own paper |

## Trying it

```
python3 format/study.py check format/examples
python3 format/study.py table format/examples
python3 format/test.py
```

That needs Python and nothing else.

## What's here

| File | What it is |
|---|---|
| [`PROCESS.md`](PROCESS.md) | the eleven steps, the thirteen things you write down, and the six things you can do with them |
| [`LANGUAGE.md`](LANGUAGE.md) | how to write it all down so that a person can read it and a computer can check it |
| [`HARVEST.md`](HARVEST.md) | how past work becomes records: eight fields, eight steps, and the order of work |
| [`format/`](format/FORMAT.md) | the record format, its checker, and real findings written in it |
| [`harness/`](harness) | the workflow that writes and challenges records, and the store that keeps them |
| [`rust/`](rust) | a store's rows made in Rust, and the module that signs them on a CIRIS node. Each is held to a gate, pins and planted faults |
| [`fields/`](fields) | what each harvest has found so far |
| [`gathered/`](gathered) | a copy of the 802 files that the records cite and no store here holds, each under its SHA-256 |
| [`forward/`](forward) | what CIRISHolon wrote for going forward: its account, its checklist, its proposal, and the tools and workflows it runs them with, each copied with where it came from |
| [`docs/`](docs) | the page for exploring it: <https://cirisai.github.io/CIRISStudy/> |
| [`CREDITS.md`](CREDITS.md) | whose ideas these are, and which credits have been checked |
| [`design/`](design) | the working papers: what's missing, what exists already, and an outside review |

## What it won't do

- **It doesn't do research by itself.** Models write and challenge records in fixed steps, and a person settles disputes and says where to go next.
- **It can't tell whether a claim is true.** It checks that a record is complete and that its parts agree.
- **It keeps no order by itself.** Whom a reader believes and what a community shows are settled on the mesh, by its
  readers and its communities.
- **It can't hold back anyone who doesn't use it.**
- **It hasn't been shown to work.** Whether it catches more mistakes than a simpler way is the first thing to test.

## Why "Study"

It's a plain word. Behind it is an old idea: Thomas Aquinas called the good kind of wanting to know *studiousness*, and
[counted it as a form of self-restraint](https://www.newadvent.org/summa/3166.htm).

Philosophers would call this an epistemology, an account of what it takes to know something.

## Licence

GNU AGPL-3.0, in [`LICENSE`](LICENSE).
