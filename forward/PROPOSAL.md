# Going forward: the process and the tools, carried back from CIRISHolon

*The body of a pull request to CIRISStudy, for the research lead to open. Written against Study `77074cf`, from
CIRISHolon `6dcb090d`. Three files beside this one hold the detail: [`PROCESS_FORWARD.md`](PROCESS_FORWARD.md) (the
steps as run, with each rule's incident), [`TOOLING.md`](TOOLING.md) (what in the tools is general, and what
CIRISOntology and RATCHET each need) and [`CHECKLIST.md`](CHECKLIST.md) (one page, before a freeze and after a run).*

## Read this first

**Merge as is:** the new text of `PROCESS.md` (steps 3 to 9, the Amend verb, "Writing it up"), `HARVEST.md`'s step 4,
the two text rules in `FORMAT.md` (qualifies as support with a scope; `chance` held in the stake block), the
`LANGUAGE.md` notes, the `CLAUDE.md` fixes, and `PROCESS_FORWARD.md` and `CHECKLIST.md` as new files. None of these
changes a record's shape. **Study's own decision, one at a time:** each of the six format additions (an owed test as
a question with a `tests` link and its labelled fields; `decided_by`; the `replay` ground role; the `sealed_by`
shape; the `replaces` relation; the `paper` field), the stake block that `bank.py` would read, and whether
and in which language Study takes the tools. **Order:** first the process text and the checklist; then the stake
block and `bank.py`, because the `sealed_by` shape and `chance` rest on it; then the format additions, each changing
`FORMAT.md`, the schema, the checker, the examples and the tests together, owed tests first (they are already written
in CIRISHolon) and `paper` last; then the tools, after the seven names in their code move into `config.json`.

## What Study gains

`HARVEST.md`'s last step of the order of work is "Go forward". On 2026-12-18 and 2026-12-19 the CIRISHolon session
did that, end to end, under Meta-Goal M-1. Six registrations went from draft to freeze to run to an independent read
of their results (A9a, A5/A4a, A12 SO(10), B14a, B16a, F3a). Two predictions about nature were registered before
their measurement. Over 300 theorems were checked. A paper was written as a blueprint of the repository, with its
appendices generated from it.

That run tested Study's eleven steps on new work for the first time. They held in their order. Five of them proved
too thin in what they ask, and the session paid for each gap with a mistake on record. Study gains:

1. **A freeze procedure that worked**, in place of "look for holes, once".
2. **Rules for the second instrument and its blind author**, from three cases where the second instrument could not
   do its job.
3. **An amendment rule**: one independent question for every mid-run change.
4. **The read after the run**, in which a reader, not the run, writes the sentence that gets quoted, and a defect
   that reader finds becomes a gate.
5. **A form for the stake block**, which `harness/bank.py` asks for in its own words: "That form is not chosen yet".
6. **Six additions to `ciris/study/0`**, each for a case the forward records had to fake in free text.
7. **The forward tools**, general once seven CIRISHolon names move from code into configuration.

## The changes, file by file

### `PROCESS.md`

**Step 3, Stake.** After "Say now what would surprise you enough to run it again, whether or not you'd like the
answer." add:

> Write the start of the plan so a computer can read it: what it's for, every answer for each rule, which one you
> expect, how likely each one is, and how to run it again. Exactly one answer can come true for each rule. Ask whether
> one plant alone could show what you want, or only the whole tray; who's looking, and whether it's the same person
> every time; and whether anyone looks at all the plants together. If it's a guess about the world, say what
> measurement will settle it, what would prove it wrong, and everything you'd already seen when you wrote it.
> *One plant was studied alone, three times, for what only the whole tray could show.*

Why: the relational misfits (`M-LONE-READ-FOR-A-JOINT`, `M-READER-LEFT-OUT`, `M-JOINT-NOT-MEASURED`) retired three
lines of CIRISHolon's work, and DE-NU-1 is the case of a prediction written with what decides it, what kills it and
what was seen.

**Step 4, Attack, then freeze.** Replace "Let them look for holes, once." with:

> Let three of them look for holes, and at least one should be a different kind of AI. Fix every hole, and keep the
> old paper. Then someone new, of a different kind from whoever fixed it, reads the fix and says "seal it" or "fix it
> again". Check what each of them says before you change anything: they can be wrong too. When you seal it, change
> nothing but the word "sealed".

and add to its incident: *A plan was attacked once, refused by all three readers, and sealed after six readings.*

**Step 5, Build.** After "A second one is made separately, and the two have to agree." add:

> Whoever makes the second one gets a sheet that says which plants to measure, in what units, and how to write the
> answers down. The sheet gives no heights and doesn't say what you're testing. They work somewhere else, and they
> write down every page they had open. *A second chart's maker had the expected numbers on the desk without opening
> them.*

**Step 6, Check.** After "If the chart misses it, fix it, and write down what you changed before you go on." add:

> A trick only counts if the chart gets it wrong on that plant. If the chart just gives up, it hasn't caught anything.
> *A check "caught" a planted mistake by running out of time.*

**Step 7, Run.** Add at the end of the step:

> If you have to change the plan now, write down the change on its own and what you'd seen. Then someone else answers
> one question: does this change what counts? *Three changes said they changed nothing that counted, and did.*

The three, in CIRISHolon: SO(10) amendment 1 (`conformance/unify/SO10_FORCED_AMEND1.md`, lines 1 and 46 to 66: what
counts as a plant breaking a theorem); A5 amendment 2 (`A5_OMITTED_BOUND_AMEND2.md`, lines 89 to 91, 111 and 129: gate
G-SET19 added as a pass condition of CLOSED, and a VIOLATED path to LOOSE, under "answers unchanged"); B14a amendment 3
(`B14A_SPECIES_AMENDMENT_3.md`, lines 1, 8 and 52: the axiom wording, written after the second instrument's axiom lists
were seen).

**Step 9, Conclude.** After the first two sentences add:

> The run gives one answer for each rule and where its evidence is. It writes no headline. A different kind of AI
> reads the answers first and writes the sentence people will quote. Check what it says before you use it. If it
> finds a mistake no check was watching for, add a check, and make that mistake its trick. A result that narrows
> a claim isn't a result against it. *A mistake was found after the run that no check covered.*

**After step 11**, add a section "Writing it up":

> The write-up says the maths plainly and marks every result: proved by a machine, computed, computed twice with the
> same answer, proved on paper, decided by a rule you chose, or still open. Each result carries a line a computer can
> read, naming what it rests on. The tables at the back are made by the computer from the record at one named
> version, and pasted in unchanged. Tests still owed sit beside the results that owe them.

**The six things you can do with them.** Replace "**Amend** it: change something already sealed, and say what you'd
seen by then." with "**Amend** it: change something already sealed, say what you'd seen by then, and have someone else
say whether it changes what counts."

**Where this comes from.** Add the CIRISHolon records each new line comes from (the table at the end of
`PROCESS_FORWARD.md`). None of the new lessons has a misfit id in CIRISHolon's `MISFITS.md` yet; registering them there
is CIRISHolon's.

### `HARVEST.md`

Replace "4. **Go forward.** The same steps, records and checks then run new work from the task graph in CIRISHolon."
with:

> 4. **Go forward.** The same steps, records and checks then run new work from a repository's plan: a task graph, a
>    roadmap or its open issues. The records made at the time go in the repository's own forward store
>    (`study/forward/<experiment>/records/`), beside copies of the older records they stand on (`cited/`), with a list
>    made by code of the older records that need another look (`NEEDS_ANOTHER_LOOK.tsv`) and a folder holding both
>    that the checker reads (`held/`). [`PROCESS_FORWARD.md`] says how each step was run.

### `format/FORMAT.md` and the schema, checker, examples and tests together

Each addition is for a case the forward records met and wrote in free text, where code now has to parse words.

| Addition | The case that needed it | Today's workaround |
|---|---|---|
| **An owed test**: a `question` statement, strength `open`, with a `tests` link to the result it decides, and labelled fields `what`, `confirms`, `kills`, `decided_by`, `registered`, a `group` (`math`, `computation`, `measurement`) and a `state` (`open`, `registered`, `read`). A `tests` link from an open question is not support, and an open test turns nothing amber or red | the 51 owed-test records `paper.clean.test.*` on main (`358b66d7`), one for each identification, each prediction not yet compared, Conjecture 2.32 and the owed parts of Computations C.6 and C.7; the `--owed` view groups them, and each identification keeps thick green with a second tag, test open, registered or read; also B16a's tolerance F (`cone.b16a.quantitative.owed.tolerance_f`) and CIRISOntology's `promote` | Study's existing `tests` relation, with the five fields as labelled sentences in `when` and the group and state in `native.label`; a `tests` link from one had lent its proof grounds to the result it tests, and turned Computation C.7 thick green, until a rule in `owed.mjs` stopped it |
| **`decided_by`** on any statement of strength `open` or `wager`, not only an owed test: the measurement that will settle it | Prediction 5.1, whose record puts "Decided by: the first result stating the ratio at 0.5 % or better" inside `says`; DE-NU-1's reference release and 365-day window | in `says` and `when` |
| **Ground role `replay`**: a run made again whose outputs equal the first, with `how` saying what was compared (bytes, a digest) | `paper.clean.comp.c_1` names two runs with `how` "replay: ... byte-equal (cmp)"; the tool's `replayOf` reads that word | role `run`, with "replay" as the first word of `how` |
| **A form for `sealed_by`** when `sealed` is `before`: `{"freeze": place at the freeze commit, "audit": run, "reads": [{"by", "model", "verdict", "ref"}]}` | A9a's freeze at `2082dcf2` after six readings; `found.a9a.local_state_2.run.freeze_check` records the freeze as a fact about a file, and the reads are only in the commit message | a separate statement, and prose |
| **Link relation `replaces`**: from a frozen registration's record to a record of the draft it replaced. A record of a replaced draft weighs nothing in a standing | A9a draft 1 (`found.a9a.local_state`) and draft 2 (`found.a9a.local_state_2`); DE-NU-1 draft 2B, kept beside draft 6 | the tool reads each registration's head for a sentence saying it replaces another |
| **`paper`** on a statement: `{"ref", "number", "mark"}`, mark one of `proved`, `computed`, `replayed`, `paper`, `ruled`, `open` | the 111 records of `study/forward/paper.clean/`, one per numbered result of `one_walk.tex` | in `native.label` and `when` |

Two rules to add to the text:

- Under **Link and Use**, after the relation list: "**A `qualifies` from a statement grounded on a proof or a run
  narrows the claim; it is support with a scope, never counted against.** `corrects` and `contradicts` count
  against." The case: the tool counted every qualifies against, and its "against" count fell from 21 to 9 when the
  rule was applied (`tools/evidence/HANDOVER.md`).
- Under **Link and Use**, for `tests` (already in Study's relation list, used here with a new case): "**A `tests` link
  from a `question` held open is an owed test of the record it names.** It lends that record nothing: no proof or run
  of the question's counts toward it, and it turns nothing against it." The case: the 51 owed-test records of
  main (`358b66d7`), and Computation C.7, which turned thick green through such a link before
  `owed.mjs` refused it.
- Under **Still weak**, replace "**`chance` belongs in the stake.** The situation language's stake lists the possible
  answers and has no place for how likely each one is. Until it does, the comparison copies the number." with: "A
  stake block's `chance.ANSWER` lines hold it (see `harness/bank.py`). A comparison copies the number from there."

Not proposed: a field for Ontology's `plain` (the gloss for a general reader). `native` holds it.

### `harness/bank.py`

In the docstring, replace "Those five become checks when a stake and a report carry these things in a form code can
read. That form is not chosen yet." with: "Those five become checks when a stake carries a stake block (one line each:
`task:`, `rule.NAME.answers:`, `expected:`, `chance.ANSWER:`, `runs:`, `rerun:`, `frozen at:`; CIRISHolon's
`conformance/omega/DE_NU1_STAKE.md`, lines 33 to 71, is an example) and a report names each rule's answer in the
stake's answer words." Then read the block where it is present, and keep the patterns as the fallback.

### `LANGUAGE.md`, "Still to settle"

- "**How likely each answer was.** A stake in HSL has no place for it yet." Add: "The stake block's `chance.ANSWER`
  lines are one place."
- "**Records for other instruments:** a ruler, a graphics card or a person." Add: "or a model used as a judge, as in
  RATCHET, where the second instrument is a second judge or a person, and its prompt is a sheet."
- "**A list of every attempt.**" Add: "A blind author's log of what its harness loaded and what it opened is such a
  list for one author."

### `CLAUDE.md`

- The row for `PROCESS.md` says "A copy is in CIRISHolon: change both together." CIRISHolon's `main` at `6dcb090d`
  held no `PROCESS.md`. This branch adds it at the repository root: `PROCESS.md` is the copy that sentence refers to,
  with the forward steps added. The sentence stands once this branch lands.
- Add a row: `forward/` holds the forward workflow (`study-forward.js`, four stages) and `PROCESS_FORWARD.md`.

### The tools

Bring the general modules of `tools/evidence/` (listed in `TOOLING.md`) into Study after seven names move from their
code into `config.json`: the Lean namespace, root and project folder; nested Lean modules; the folders and file names
`runs.mjs` searches; the task read after `GANTT.md`; and the word "steelman" in printed text. The tools are Node with no
dependencies; Study's harness is Python. Which language Study holds them in is the research lead's choice. A test runs
them on CIRISHolon and on one more repository before they move.

Bring `study/workflows/study-forward.js` with them: it refuses its `run` stage without a freeze commit, and every
handoff is a record Study's checker reads.

**Owed tests:** `tools/evidence/owed.mjs` and the `--owed` view (on main) read the
owed-test records back: `--paper` prints a test line and tag under each identification and prediction, and `--owed`
lists every owed test grouped as math, computation and measurement. They move with the other general modules.

## What stays project-specific

- CIRISHolon's plan tree (`GANTT.md`, task ids, milestones M1 to M5), its steelman claim records, its short chain, its
  Lean layout, its kernel tiers, its misfit register and its lists of words. `TOOLING.md` lists each and the config key
  that names it.
- Each project's mistake register: CIRISHolon's `MISFITS.md`, CIRISOntology's `DEFECTS_REGISTRY.md`. Study's
  process says to keep one and to make the audit read it; it does not hold them.
- CIRISHolon's six stages (define, derive, identify, prove, predict, explain) as the sections of its paper. The tool
  that places work at a stage is general; the six words are the programme's.
- Which model reads what. The process says "a different model"; which one is each project's.
- CIRISHolon's own `CLAUDE.md`, "How a campaign runs", step 2 still says "Review once". That is CIRISHolon's to
  change, after this.

## For CIRISOntology and RATCHET

- **CIRISOntology** already keeps most of the shapes: claims with a required kill and the four strengths in
  `Stance.lean`, gates with their stored bad case in `GateSpec`, a registration standard and audit (`PREREG_STANDARD.md`,
  `Audit/prereg_audit.py`; CIRISHolon's audit is a port of it) and a defects register. What works unchanged and what
  needs an adapter is in `TOOLING.md`: chiefly the Lean layout keys, a reader for its gates, and a plan to follow.
- **RATCHET** uses Study's four strengths word for word, registers and amends its experiments, and Study already holds
  three stores of it. Its file names need `runs.mjs`'s patterns; its second instrument is a second judge or a person.
  Its `formal/` layout, its gates' form and its plan were not read, and `TOOLING.md` says so.
