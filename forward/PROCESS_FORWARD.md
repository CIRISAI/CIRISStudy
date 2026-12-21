# Going forward: the eleven steps as they were run

*Proposed for CIRISStudy, from the CIRISHolon session of 2026-12-18 and 2026-12-19. Read against Study at `77074cf`
and CIRISHolon at `6dcb090d`. Written as Study would hold it. It changes no step of `PROCESS.md`'s order. It says what
each step took in practice, and adds the rules that the session's own mistakes forced.*

Over those two days the session took six registrations from draft to result, each read afterwards by an independent
reader: A9a (the local state of a cell), A5/A4a (the omitted bound), A12 (SO(10): how much of one generation the walk
forces), B14a (the species set), B16a (the cone theorem) and F3a (what a contact must do to turn the walk). Every
mistake below happened in one of them or in the papers and tools around them. Each rule carries its incident in one
line.

Some words used here, glossed once:

- **Registration** (also *stake*): the plan, written down and frozen before any look. It holds every possible answer.
- **Gate**: a check that has to pass before a result is read. **Plant** (planted fault): a deliberate error that a
  gate has to catch. A gate that has never caught its plant is not yet a gate.
- **Second instrument**: a separate program, written by someone who has not seen the first, that has to agree with it.
- **Amendment**: a change to a frozen registration, committed alone, saying what had been seen by then.
- **Reader**: an AI or a person who reads a draft, a mend or a result without having written it.
- **Different model**: a model from another family or maker than the one that wrote the thing read.

## The steps

### 1. Ask (the person who asks)

Unchanged. The value, the goal, the rules, and whether to ask at all.

### 2. Read (the AI)

Unchanged in order. Two additions:

- **Read what is already proved before staking anything.** A registration names the proved result its subject rests
  on (in CIRISHolon, a `witness:` line naming a Lean theorem). A registration does not test what a proof settles.
  *Incident: the word-cost stakes of 2026-12-07 staked what the spine already proved (`M-SPINE-UNREAD`).*
- **Take what was written as true at the time it was written, and check it afterwards.** When tying new work to old
  records, check that each cited thing exists where it is named, and take its content as it was stated. Mark what was
  taken unchecked, so a later pass finds it. Re-check in depth after a connected chain of evidence exists, or where
  the step is a freeze, a run, or anything public. *Incident: on 2026-12-18 agents re-opened and re-judged every
  theorem and harvested statement before tying it, and no chain was finished; the research lead ruled "lean on the
  statements' veracity at time of generation, and once there is a green chain, go back and strengthen."*

### 3. Stake (the AI)

As in `PROCESS.md`, plus:

- **The stake block.** The registration opens with a block that code can read: the task it serves, the experiment,
  its status, one `rule.NAME.answers` line per rule listing every answer, `expected`, a `chance.ANSWER` line for each
  answer (or `missing:` with the reason), `runs`, the command that reruns it, and `frozen at`. *Incident: Study's
  `bank.py` finds five of its seven things only by pattern, because "the form is not chosen yet"; CIRISHolon's stake
  block is that form (`conformance/omega/DE_NU1_STAKE.md`, lines 33 to 71).*
- **Exactly one answer fires per rule.** Bars sit on the edges of table cells. Every answer has a branch; no two
  answers can both come true.
- **The relational rows are required.** Every registration answers three questions, each with a proof or a
  measurement, never with "does not apply" alone: can one thing alone hold the quantity staked, or does it take the
  set (`M-LONE-READ-FOR-A-JOINT`)? Who reads, and is the reader kept or replaced fresh at each read
  (`M-READER-LEFT-OUT`)? Is what the readers hold together measured, or only each reader alone
  (`M-JOINT-NOT-MEASURED`)? *Incident: three lines of earlier work (campaigns 131, 135 and 118) studied one thing
  alone for what only a set holds, and all three were retired; A9a's first draft repeated the fault in its own types
  and all three of its readers refused it.*
- **A prediction is a prediction only with what decides it and what kills it, registered before the measurement,
  with every earlier comparison it has seen listed.** The registration names the measurement that will decide it
  (which release, which window of time), the reading that kills it, and a section "Seen before this was written (all
  of it)". *Incident: DE-NU-1 (dark energy and the neutrino sum, read on DESI's next release) lists in its section 2
  every survey number, earlier comparison and never-frozen draft seen before it was written, and its stake block names
  the reference release and a 365-day read window; it was frozen before that release.*
- **The lessons registered.** A section that lists each lesson from the project's mistake register that applies, how
  this plan would have repeated it, and the rule, gate or plant that stops it. The audit refuses a registration whose
  words touch a registered mistake without citing it.

### 4. Attack, mend, read the mend, freeze

`PROCESS.md` says "Let them look for holes, once." Once was not enough. The freeze procedure that worked:

1. **Three adversarial reviews** of the draft by readers who have not seen the plan, each looking for holes and for
   what is missing. At least one is on a different model from the writer.
2. **A mend** that answers every hole, maps each to its fix in a section of the draft, and keeps every earlier draft
   on file unchanged.
3. **An independent read of the mend, on a different model from the one that mended it.** Its verdict is one of
   freeze, fix first, redraft or do not run. Anything but "freeze" sends the draft back to step 2, and the next mend
   is read again.
4. **The registration audit** (in CIRISHolon, `Audit/prereg_audit.py`) admits it: every proved result it names
   exists, every mistake it touches is cited, every gate has a numeric criterion, every plant names where it acts.
5. **The freeze commit changes only the status lines**: the title's FROZEN mark, `status:`, `frozen at:`. No rule,
   answer, definition, bar, gate or plant. Its message says that, and says what the readers found.

Before the freeze, verify each reader's claims; do not apply them on trust. *Incident: A9a's first draft was refused
by all three readers; its second took six readings over four mends before its freeze (`2082dcf2`), and the last
reader's claim that a plant's value was wrong did not check (the value was right per site; the reader had computed
the per-walker case).*

### 5. Build

As in `PROCESS.md`, plus two rules for the second instrument:

- **The sheet given to the second instrument's author fixes the box of quantities, the parameters, and the output
  names and formats. It gives no values, and it does not state the rule under test.** *Incidents: A9a's sheet gave
  "definitions in words, no counts" and no box, so the two programs computed over different ranges (amendment 2);
  SO(10)'s sheet fixed no output names or formats, so the comparison could not be made (gate G5 red on run 4,
  amendment 3); A5's sheet stated the zeroing that was the fix under test, so the second program could not catch its
  absence.*
- **The blind author runs as a separate session, started outside the repository, and logs every file its harness
  loaded and every file it opened.** The gate refuses an author whose log shows a forbidden file. *Incident: SO(10)'s
  second author ran in a session whose harness loaded the repository's `CLAUDE.md` at start, and that file held two of
  the integers the stake staked; G5 run 3 was red and a new author was started under amendment 2.*

### 6. Check

As in `PROCESS.md`, plus:

- **Every planted fault must fail by an error in the thing it breaks, never by a timeout.** A plant that stops the
  program by running out of time or memory convicts nothing; the gate reports each broken item's status, not only a
  verdict. *Incident: in SO(10)'s gate G3, plant PD4 stopped on a deterministic timeout with no position, and PD3 broke
  a theorem only through the lemma its proof used, so no error landed in the theorem named (amendment 1); A9a
  amendment 3 writes the rule as "a timeout convicts nothing".*
- **Gates before reads.** A red gate means no staked result is read.

### 7. Run

As in `PROCESS.md`, plus the amendment rule:

- **A fault found during the run is fixed by an amendment committed alone, before anything is rerun, that says what
  had been seen by then.**
- **Every amendment gets an independent read on one question: does it change any criterion?** A criterion is a rule,
  an answer, a bar, an expected value, or what a gate counts as caught. If the reader says yes, the amendment says so
  in its title and the change goes to the person who asked. *Incident: three of the session's amendments changed a
  criterion while saying they did not:*
  - *SO(10) amendment 1 (`conformance/unify/SO10_FORCED_AMEND1.md`, lines 1 and 46 to 66) changed what counts as a
    plant breaking a theorem (`sorryAx` dependence, and a stop with no position) and said it changed no bar; the
    results say so (`SO10_FORCED1_RESULTS.md`, lines 192 and 281).*
  - *A5 amendment 2 (`A5_OMITTED_BOUND_AMEND2.md`, lines 89 to 91, 111 and 129) added gate G-SET19 as a pass condition
    of rule CLOSED and a VIOLATED path to rule LOOSE through the new column K, under the heading "answers unchanged".*
  - *B14a amendment 3 (`B14A_SPECIES_AMENDMENT_3.md`, lines 1, 8 and 52) re-read "the three standard axioms" as "no
    axiom beyond the three standard ones", written after the second instrument's axiom lists were seen; the result
    graded AS-STATED where the literal words give NOT-DECIDED (`B14A_SPECIES_RESULTS.md`, line 36).*

### 8. Score

As in `PROCESS.md`. The run reports one answer per rule, in the registration's own answer words, with the path of
the evidence for each. It writes no headline.

### 9. Conclude: the read after the run

- **After a run, an independent reader on a different model reads the results before anyone writes a headline.** The
  run reports answers and evidence paths; the reader writes the sentence that gets quoted.
- **Verify every claim the reader makes before applying it.** Readers were wrong repeatedly. *Incidents: the F3a and
  B16a results were reworded by amendments after independent reads (F3a amendment 2, B16a amendment 1); the A9a
  reader's wrong plant value under step 4.*
- **A defect the reader finds that no gate covered becomes a gate, with the defect as its plant.** *Incident: the
  post-run read of A5 found that the profile had not zeroed complete samples; no gate covered it. Amendment 3 withdrew
  the answer that rested on it and added gate G-COMPLETE, whose plant is the unfixed code (it fails 459 checks).*
- **"Qualifies" from a proved or run result is support with a scope, not evidence against.** A careful result that
  narrows a claim does not darken the picture of that claim. *Incident: the evidence tool counted every "qualifies"
  link against a claim, and so did the session's own reports; counting a qualifies from a proved or run result as
  support with scope moved the tool's "against" legs from 21 to 9 (`legs.mjs`, `--against-compare`).*

### 10. Rule (the person who asks)

Unchanged. A standing approval to freeze and run, where a person gives one, covers the steps above when they have all
been done. It does not cover a changed criterion, a bar changed after a look, or anything public.

### 11. Learn

As in `PROCESS.md`. A lesson becomes a row in the project's mistake register, with its keywords, so that the
registration audit refuses a plan that touches it without citing it.

## After the steps: writing it up

The paper is a blueprint of the repository, not a second account of it.

- **The body is clean mathematics.** It names no file and no formal declaration.
- **Every numbered result carries a mark and a marker.** The mark says what kind of standing it has, and the kinds are
  kept apart: proved and machine-checked, computed, replayed, proved on paper only, ruled (follows from an adopted
  principle), open. The marker is a comment line under the result that names its formal declarations, its run, its
  registration and the results it uses. Code reads the markers.
- **The appendices are generated from the repository at a named commit and pasted unedited**: the formal declarations
  of each result (F), each computation's registration and results file with its digest (C), each registration with its
  freeze date and commit and whether it has been read (P), and what each result uses (D).
- **The paper is landed in one order.** The body is committed first. The records are rebuilt at that commit and
  committed alone, so each cites a commit at which its statement stands on the line it names. The appendices are then
  generated at the records' commit and pasted, and the branch is merged with a merge commit, with the tag on the
  merge. Made in any other order, the appendices and the records name a commit whose text is not the text they were
  made from: CIRISHolon's paper carried that fault on 2026-12-19 (its appendices said "with changes not committed",
  and 168 citations named lines that did not resolve) until `tools/evidence/paper_land.mjs` was written to do the
  steps and to check a landed paper at its tag.
- **Owed tests are shown beside proved-and-identified results.** A result that is proved but still owes the test that
  would tie it to the world says which test, in the same table. Each owed test is a record of its own: a question
  held open, with a `tests` link to the result it decides, saying what it is, what confirms it, what kills it, what
  decides it and whether a registration covers it. An open test darkens nothing: an identification stays thick green
  and carries a second tag, test open, registered or read.

*Incident: `papers/one_walk/one_walk.tex` was written this way; its records (`study/forward/paper.clean/`) are made
from the markers by code, and a test reports every result's standing from them. On main, the same generator writes 51 owed-test records, and `--owed` lists them grouped as math, computation and
measurement.*

## Where this comes from

| Rule | Where the incident is on record in CIRISHolon |
|---|---|
| Three reviews, a mend, a read of the mend, the audit | `conformance/unify/A9A_LOCAL_STATE_STAKE_2.md` (head); commit `2082dcf2` |
| The sheet | `A9A_LOCAL_STATE_AMEND2.md`; `SO10_FORCED_AMEND3.md`; `A5_OMITTED_BOUND_RESULTS.md`, line 225 |
| The blind author's session | `SO10_FORCED_AMEND2.md`, lines 32 to 33; `SO10_FORCED1_RESULTS.md`, line 167 |
| Plants fail by error | `SO10_FORCED_AMEND1.md`; `A9A_LOCAL_STATE_AMEND3.md`, line 145 |
| The amendment read | `SO10_FORCED_AMEND1.md`; `A5_OMITTED_BOUND_AMEND2.md`, lines 89 to 91, 111, 129; `B14A_SPECIES_AMENDMENT_3.md`, lines 1, 8, 52 |
| The post-run read, and the defect made a gate | `A5_OMITTED_BOUND_AMEND3.md`; `F3A_G6_AMEND2.md`; `B16A_CONE_THEOREM_AMEND1.md` |
| A prediction | `conformance/omega/DE_NU1_STAKE.md`, sections 2 and 7 |
| Qualifies | `tools/evidence/legs.mjs`; `tools/evidence/HANDOVER.md`, "The against rule applied" |
| The relational rows | `conformance/gravity/MISFITS.md`, lines 96 to 98 |
| The paper | `papers/one_walk/one_walk.tex`, lines 12 to 36 and 1300 to 1306 |
