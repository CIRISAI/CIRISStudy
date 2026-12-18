# What CIRISStudy has on record for CIRISHolon's M4, and how to use it

Written for the work on milestone M4, "Common cone", in CIRISHolon. Everything here was read from CIRISHolon at `fd430a56`,
the commit that was `origin/main` on 2026-12-18. The research lead decides what of it is taken up.

## What there is

- [`M4/index.md`](M4/index.md): the 35 tasks M4 needs, in the order the plan needs them, with a file for each. A task's file
  gives what it needs first and what needs it. It also gives:
  - every statement tied to it, with the report's words and their place;
  - the ties still disputed;
  - the rules on its path that were not met;
  - every experiment on its path: plans, report, whether the plan came first, what it lacks to be banked, every statement,
    every rule compared with its result, and every link to another experiment.
- [`M4.json`](M4.json): the same, as ids, for code. The records themselves are in `../store/records/` and
  `../../holon-documents/store/records/`, one JSON file each.
- `../ledger.md`: the counts for each task, from the experiments' records alone.
- `../bank.tsv`: for each of the 289 experiments, which of seven things it has.
- `../sealed.tsv`: whether each plan was on record before its report, read from every pushed branch.
- `harness/runs/holon_*/`: the log of every call. Each `disputed.tsv` lists what readers still disagree on, with both sides.

All of it but this note was written by code from the stores: `harness/brief.py`, `ledger.py`, `bank.py` and `path.py`. Run
again, they give the same files. This note was written by hand from those files and from `design/M4.md`.

## How to read a record

- A **statement** is what a report says, in other words, with its conditions in `when`. It quotes the report, and code found
  the quote at the place given. It says what the report says, not that it is so.
- A **tie** (`use`) says a statement bears on a task, as a premise, a test, a limit, a lesson or background. It is where to
  read. It is not a finding.
- A **comparison** sets a result beside the rule its plan staked. `met` says the readers and the checks agreed that the result
  is what the rule expected. It never says the claim is true. `sealed: before` says the plan was on record first.
  `format/FORMAT.md`, "Judging a comparison", says how one is judged.
- A **link** ties statements of two experiments: one repeats, agrees with, qualifies, corrects or contradicts the other.

Each record was made by one reader and checked by a second. A reader from another maker then read it. Mistakes were planted
to test the checks, and what a later reader refused was taken back to the report.

## Where M4 stands, by these records

- Every one of the 35 tasks has statements tied to it. B16 has no experiment with a report on its path. A1, A5 and B1 have ties
  only from the papers and notes.
- On the 113 experiments on M4's path, 460 rules were compared with a result: 354 met, 66 missed, and the rest unclear or
  not scored. Many experiments are on several tasks' paths, so the index counts some rules more than once.
- The tasks with the most rules missed on their paths are A11 (7 of 17), A3 (6 of 18), B13 (6 of 25), B11 (5 of 15),
  A12 (5 of 22), A5 (5 of 23) and F10 (5 of 71). A6 has 4 missed of 8. Each task's file lists them.
- Across all 289 reports, 166 pairs of statements were first called a contradiction. None stood as one once both reports were
  read: 126 were withdrawn, and 34 were found to qualify the other statement rather than contradict it.

## Lessons for the work ahead

Each comes from what the harvest found. The cases are in the records and in `design/M4.md`.

1. **Bank an experiment the day it ends.** `bank.py` looks for seven things. Of the 113 experiments on M4's path, none has
   more than three:

   | Has | Of 113 |
   |---|---:|
   | the plan on record before the result | 68 |
   | a plan that names the task it serves | 27 |
   | a rule that lists every answer, with a chance for each and how many runs | 0 |
   | a report that says which answer came, rule by rule | 61 |
   | every number in a kept file | 8 |
   | the full commit and the command to run it again | 0 |
   | when the run started and ended | 2 |

   Of 12,938 numbers in the 289 reports, 6,866 were found in a kept file, 3,781 only weakly and 2,291 not at all. A plan that
   names its GANTT task by id would tie its result to the task by code, with no reader.
2. **Keep the order on record.** CIRISHolon freezes a stake on a branch, then lands the stake and its result on main in one
   commit. Main alone cannot show that the stake came first, and a deleted branch takes that order with it. Keep the branch, or
   put the freeze commit in full in the report.
3. **Say which answer the rule expects.** A rule that names its outcomes and favours none is not a prediction. It is scored
   with no `met`, only the outcome that came. To make it a prediction, say which outcome is expected, and how likely each is.
4. **Keep `match` and `effect` apart.** `match` says whether the result is what the rule expected. `effect` says whether the
   thing studied was seen at all. A gate, an error bound, a planted fault or a count has no effect to find. Readers disagreed
   over this 118 times.
5. **Report each rule's whole result in one place.** 62 comparisons were disputed because the statement gave only part of what
   the rule asked.
6. **Never narrow a rule after its result.** A rule found wrong after its result keeps its comparison as sealed. The amended
   rule is a second comparison, sealed after. It is tentative, and only a run made under it, with the rule sealed first, can
   test it. A miss alone is not a reason to amend.
7. **Name keys and links in the plan of work.** 30 of M4's 35 tasks name nothing exact, so search by words had to find their
   path. A third of the ties kept, 62 of 186, were to statements the path did not reach.

## Process and tools

- `PROCESS.md` in CIRISStudy: the eleven steps for new work. CIRISStudy's `CLAUDE.md` says a copy is kept in CIRISHolon.
  None is at CIRISHolon's root on `fd430a56`.
- `HARVEST.md`: the eight steps for past work.
- `format/`: the format the records are in, with a checker (`python3 format/test.py`).
- These run on a clone of CIRISHolon kept at `~/CIRISHolon`, with no network and no cost. `bank.py` needs the environment built
  as `CLAUDE.md` says.

  ```
  python3 harness/survey.py fields/nature/holon
  python3 harness/path.py fields/nature/holon M4
  python3 harness/ledger.py fields/nature/holon M4
  harness/.venv/bin/python harness/bank.py fields/nature/holon
  python3 harness/brief.py fields/nature/holon M4 --also fields/nature/holon-documents --waiting FILE ...
  ```

  `survey.py` and `path.py` read the repository as it is now. The others read what the harvest wrote. So a new experiment
  shows on a task's path at once, but has no statements until it is harvested.
- Harvesting a new report costs money and is run from CIRISStudy with its keys: about $1.09 an experiment. The research lead
  starts it.

## What is weak

- **The readers leaned toward `met`.** 84% of the rules scored met or missed came out met. A later reader refused 59% of the
  misses but only 42% of the mets. Treat a count of `met` as the most it could be.
- **Ties hold poorly when the reader has not seen the report.** Of 339 ties to tasks that a later reader refused, 221 were
  withdrawn once the report was read. The first runs kept 1,960 records of the three kinds with no reader seeing the report, and
  those have not been read against one.
- **Still waiting for a person:** 333 comparisons, 33 links and 28 ties to tasks. Each task's file lists those that touch it.
  They are to be read again under the rules above, priced at about $105 for the comparisons and $8 for the links. That run
  has not been made.
- **One reading in seven came out differently when it was made again.** A tie is now settled by two readings of three.
- **The form of the seven things** a plan and report should carry in CIRISHolon is not chosen. It is the research lead's choice.
