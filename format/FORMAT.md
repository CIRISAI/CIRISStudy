# The Study format, `ciris/study/0`

*A draft. Not frozen.*

A record is one JSON file. There are four types. The shape of each is in [`study.schema.json`](study.schema.json), and
[`study.py`](study.py) checks it. [`examples/`](examples) holds real findings written this way.

```
python3 format/study.py check format/examples
python3 format/study.py falls format/examples ratchet.classifier
python3 format/study.py table format/examples
python3 format/test.py
```

## The rule behind it

**One claim for each record.** Split a finding in two when one part could be wrong and the other still right.

Two findings show why. A repair was proved, in a model, to create exactly one bit. On real hardware it created less than
predicted. Both came from one entry marked "proved". As two records, the proof stays proved, and the hardware run is
measured and missed.

## Every record

| Field | What it holds |
|---|---|
| `spec` | `ciris/study/0` |
| `type` | `statement`, `comparison`, `link` or `use` |
| `id` | lower-case words joined by full stops |
| `author` | who wrote the record |

## Statement

| Field | Needed | What it holds | A finding that needs it |
|---|---|---|---|
| `held` | yes | `asserted`: the author stands behind it. `reported`: a source says so | RAT-048 |
| `kind` | yes | `fact`, `proof`, `conclusion`, `lesson`, `definition`, `choice` or `question` | ONT-011, ONT-012, AGT-037 |
| `says` | yes | the claim, in one or two plain sentences | all |
| `about` | yes | `what`: `world`, `model`, `instrument`, `record`, `method` or `value`. `name`: which one | RAT-001, RAT-006 |
| `when` | yes | the conditions it holds under | RAT-009 |
| `strength` | by kind | `proved`, `measured`, `open` or `wager` | ONT-011, ONT-012 |
| `grounds` | yes | what backs it up | all |
| `wrong_if` | if asserted | what would show it's wrong. A definition doesn't need one | ONT-191 |
| `decided_by` | no | what will settle it. Only on a statement of strength `open` or `wager` | Prediction 5.1 of CIRISHolon's paper |
| `owed` | for an owed test | `what` is owed, what `confirms` and what `kills` the claim it tests, its `group`, where it is `registered`, and its `state` | CIRISHolon's 51 owed tests |
| `paper` | no | where a write-up states it: a `ref`, its `number` there, and the `mark` the write-up gives it | CIRISHolon's `one_walk.tex` |
| `numbers` | no | `name`, `value`, `unit`, and where they apply `out_of`, `low` and `high` | RAT-073 |
| `reads` | no | `readers`, what they were `shown`, what was `kept_from` them, and the `joint` | AGT-026, RAT-099 |
| `lesson` | for a lesson | `spot`, `fix`, and the rule that `refuses` a plan which ignores it | M-PLANT-OBS |
| `field` | no | its one home field: `nature`, `agreement`, `models`, `conduct`, `governance`, `secrecy`, `keeping` or `method` | [`HARVEST.md`](../HARVEST.md) |
| `found` | no | when the result it rests on was put on record, as a day or a full time with its zone | [`HARVEST.md`](../HARVEST.md) |
| `harvested` | no | the day it was written from a finished record. It says the statement came after the result, so it can't pass for a prediction | [`HARVEST.md`](../HARVEST.md) |
| `native` | no | the source's own name and label for it | ONT-012 |

**Strength follows from kind.** A proof is proved, a fact is measured, and a question is open. A conclusion is
measured, open or a wager. A definition, a choice or a lesson has no strength, because nobody measures it.

**"Measured" means somebody looked and reported what they found.** A run counts, and so does an audit. A run made again
counts as a run. What would have happened, or why something happened, is a conclusion.

**A lesson is advice, and its cases are the evidence.** Each time it was seen is a fact of its own, with a `case_of` that
names the lesson. Nothing proved or measured can rest on a lesson.

**An owed test is a question.** It says what has still to be done to decide another record, and a `tests` link from it names
that record. `owed` holds `what` is owed, the result that `confirms` the claim and the result that `kills` it, a `group` (one or
more of `math`, `computation` and `measurement`), where it is `registered` (the stakes, or the reason there is none) and a
`state`: `open`, `registered` or `read`. `decided_by` is needed beside it. Once the test has been read, what was found is a
statement of its own, and a comparison scores it.

**A `paper` mark is the write-up's own.** `proved` by a machine, `computed`, `replayed` (computed again, with the same output),
proved on `paper`, `ruled` by a rule that was chosen, or `open`. A mark of `proved` needs a `proof` ground, and `replayed`
needs a `replay`. Where the write-up gives no mark, `mark` says that it is missing.

**A ground** has a `role`, a `ref` and, if useful, `how`:

| Role | What it means |
|---|---|
| `proof` | a proof that a machine or a person can check |
| `run` | the record of a measurement |
| `replay` | a run made again whose output equals the first. `how` is needed: it says what was compared, the bytes or a digest |
| `source` | a document that says so |
| `control` | a check on the instrument |
| `rests_on` | another statement. If that one goes, this one needs another look |
| `case_of` | the lesson this is one case of |
| `mentions` | named, and not relied on |

**A `ref`** is one of four things:

| Form | What it names |
|---|---|
| `record` | another Study record, by id |
| `row` | a signed CEG row, by its digest |
| `file` | a file, by its digest |
| `place` | a path in a repository at a full commit. Good enough for a report, not for a claim of one's own |

## Comparison

One comparison for each rule in a stake. If the rule changes, that's a second comparison, and the first one stays.

| Field | What it holds | A finding that needs it |
|---|---|---|
| `statement` | what was found | all |
| `stake`, `clause` | which version of the plan, and which rule in it | RAT-073 |
| `expected` | what the stake said would happen | ONT-012 |
| `chance` | how likely the stake said the answer that came out was | see below |
| `sealed`, `sealed_by` | `before`, `after` or `unknown`, and the evidence: a list of refs, or a freeze | RAT-073, ONT-164, A9a |
| `runs` | how many were `planned`, and how many `finished` | OCC-112 |
| `state` | `scored`, `void`, `not_run` or `unfinished` | ONT-142, RAT-086 |
| `match` | `met`, `missed` or `unclear`. Only for a scored one, and left out where the rule favoured no answer | ONT-012 |
| `effect` | `found`, `none` or `unclear`. "None" can be exactly what was predicted. Left out for a rule about the instrument or the record | ONT-021 |
| `verdict` | the source's own word. Needed where the rule favoured no answer | ONT-142 |
| `why` | the reason, for anything missing or void | ONT-142 |

`chance` gives the surprise: the fewer the chances, the bigger the surprise. It's worked out, never written down. A chance
of 1 in 2 is 1 bit, and 1 in 100 is 6.64 bits. The stake says how big a surprise calls for more runs.

**Sealed by a freeze.** Where a rule was sealed `before`, `sealed_by` may hold the freeze in place of a list:

| Part | What it holds |
|---|---|
| `freeze` | the plan at the commit that froze it, as a `place` |
| `audit` | the run of the check that admitted the plan |
| `reads` | one entry for each reading before the freeze: who it was `by`, the `model` that read, its `verdict` and a `ref` to where the reading is on record |

A `verdict` is `freeze`, `fix_first`, `redraft` or `do_not_run`. The steps ask that the last reader said `freeze`
([`../PROCESS.md`](../PROCESS.md), step 4). The checker doesn't, so a record shows where it was not so. The example written
from CIRISHolon's A9a plan, [`examples/holon.local_state.content.frozen.json`](examples/holon.local_state.content.frozen.json),
holds six readings that each said `fix_first`, and the plan's own head says nobody read its last mend.

## Judging a comparison

Set on 2026-12-18, after readers who had the report in front of them disagreed over these points 433 times.

- **`match` and `effect` answer two questions.** `match` says whether the result is what the rule expected. `effect` says
  whether the thing the rule is about was seen at all, whatever its size or sign. A difference measured outside the band a
  rule staked is a miss with the effect found.
- **`effect` is for a rule about what the experiment studies.** It is left out for a rule about the instrument or the
  record: a gate that has to pass, an error or tolerance bound, a planted fault that a check has to catch, a count that has
  to come out equal. There `match` says all there is. A rule that says an effect will be absent is about the effect: met,
  with none found.
- **A rule that names its possible outcomes and favours none is not a prediction.** It is scored with no `match`. `verdict`
  gives the outcome that came, in the source's words, and `why` says that none was favoured. A `chance` the stake gave that
  outcome still gives the surprise.
- **A comparison is made to a statement that reports the rule's whole result.** Where one statement gives only part, the
  comparison is made to another statement of the same report that gives it all. If none does, no comparison is made, and the
  result is owed to the harvest.
- **`expected` holds what the plan said.** A reader may put right how the plan's words were taken down. It never drops a
  part of the rule that the result missed.
- **A rule found wrong after its result keeps both comparisons.** The source, or a reader going by the source's words, may
  show that a rule was wrong: a bar set badly, a branch that could not be reached, an instrument that could not answer. The
  comparison to the rule as sealed stays as it is. A second is made to the rule as amended, with a `clause` and a `stake` of
  its own, sealed `after`, and a `why` that says who amended it and on what grounds. It keeps the finding under the amended
  rule. It is tentative: only a run made under the amended rule, sealed before that run, can test it. A comparison sealed
  `after` is counted apart from those sealed before.

## Link and Use

| Link | What it holds |
|---|---|
| `from`, `to` | two records |
| `relation` | `tests`, `supports`, `contradicts`, `qualifies`, `corrects`, `repeats`, `same_evidence`, `led_to`, `part_of`, `spoils`, `credits`, `replaces` or `related` |
| `because` | why |
| `native` | the source's own word for the relation |

"Rests on" is never a link. It's a ground, because a statement has to say what it stands on.

Three rules for whoever counts what is for a record and what is against it. `study.py` counts nothing of the kind. CIRISHolon's
tools do, and each rule comes from a count they got wrong.

- **A `qualifies` from a statement grounded on a proof or a run narrows the claim; it is support with a scope, never counted
  against.** `corrects` and `contradicts` count against. A `corrects` to a record that already carries the correction is
  historical context, and does not count against it.
- **A `tests` link from a `question` held open is an owed test of the record it names.** It lends that record nothing: no
  proof or run of the question's counts toward it, and it turns nothing against it.
- **`replaces` runs from a record of a frozen plan to a record of the draft it replaced.** A record of a replaced draft weighs
  nothing for or against what the frozen plan found. This is not CEG's `supersedes`, where one signer puts a new row in place
  of its own earlier one: the draft and the frozen plan are two documents, and both records stay.

| Use | What it holds |
|---|---|
| `statement`, `task` | which claim, and which task it serves |
| `method` | the signed method it comes under, which leads up to a goal and M-1 |
| `role` | `premise`, `test`, `limit`, `lesson` or `background` |
| `why` | how it bears on the task |

## Saying that something is missing

Where a fact isn't known, the field holds `{"missing": "the reason"}`. Leaving the field out fails the check.

## The answers

| Answer | What it means |
|---|---|
| **holds** | the record is well formed and its parts agree |
| **pending** | it names something that isn't here to look at |
| **fails** | something is wrong, with the reason |

**None of them says the claim is true.** A prediction that missed, written down properly, holds.

## What is never written in a record

Whether a record still stands, how often a lesson has come up, and how surprising an answer was. Those change, so they're
worked out each time. A record that was taken back is taken back by a signed row, and the file stays as it was.

CEG says what that row does to rows. It ends the signer's own record, and "a row that cites a record taken back keeps its own
state" (CC 3.1.12). Which records then need another look is worked out each time, from `rests_on`. Nothing about it is stored,
here or on CEG: [`../LANGUAGE.md`](../LANGUAGE.md), "When a record is taken back".

One field breaks this rule: the `state` of an owed test. It is named under "Still weak".

`falls` lists what needs another look when a record goes. It follows `rests_on` and nothing else. It doesn't say those
records are wrong.

## On CEG

The record is the file, and a row names it by its digest. Every record it names by `id` has to be among the rows in
`cites`, which is what fixes the version. Files go in `evidence_refs`.

The Constitution names this format in CC 3.1.12, published on 2026-12-20 on CIRISConstitution's branch `rc24` at `5134916d`. The
registration is provisional, and the entry says the format is not frozen. It gives the four names for rows, `study:statement`,
`study:comparison`, `study:link` and `study:use`, and says of a record's file: "No rule of this document reads the content of a
blob the row cites, and a node refuses no row for what its blob holds." So every check on this page is the format's and its
reader's alone. A row with a score of +1 says that a signer says these checks held. A node may run them on a file it holds, and
what it finds is "its own report beside the row". [`../design/CC_ENTRY.md`](../design/CC_ENTRY.md) has the entry as published,
and the draft that was sent.

## Still weak

- **The checker looks at shape, not sense.** It can't tell a good reason from a bad one, or whether a source really says
  what the record says.
- **It doesn't check signed rows.** A `row` is always pending.
- **`chance` belongs in the stake.** A stake block's `chance.ANSWER` lines hold it (see `harness/bank.py`). A comparison copies
  the number from there.
- **An owed test's `state` changes.** It is the one thing in a record that does: open, then registered, then read. A record
  whose state has moved is written again. The checker asks only that `open` goes with no registration. It doesn't look for the
  comparison that a state of `read` implies.
- **The additions of 2026-12-21 have nine examples and no store.** They are `decided_by`, `owed`, `paper`, the ground `replay`,
  the freeze in `sealed_by` and the relation `replaces`, proposed from CIRISHolon's forward work. CIRISHolon's own 5,874 forward
  records keep the earlier form, with these parts in sentences and labels, and still pass. Counted in them at `0aa4577b`: 51
  owed tests, of which 50 are questions and 1 is kept as a proof labelled "read: met"; 115 records of the paper's numbered
  results, where the proposal says 111; and 53 run grounds in 47 statements whose `how` begins with "replay". The paper has
  five marks at that commit, and `replayed` is the proposal's sixth.
- **Two grounds where either would do.** Every `rests_on` counts as needed. For two separate arguments, write two records.
- **Only nine findings and two lessons have been moved across.** The rest may show that something doesn't fit.
