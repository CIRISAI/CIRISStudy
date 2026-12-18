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
| `numbers` | no | `name`, `value`, `unit`, and where they apply `out_of`, `low` and `high` | RAT-073 |
| `reads` | no | `readers`, what they were `shown`, what was `kept_from` them, and the `joint` | AGT-026, RAT-099 |
| `lesson` | for a lesson | `spot`, `fix`, and the rule that `refuses` a plan which ignores it | M-PLANT-OBS |
| `field` | no | its one home field: `nature`, `agreement`, `models`, `conduct`, `governance`, `secrecy`, `keeping` or `method` | [`HARVEST.md`](../HARVEST.md) |
| `found` | no | when the result it rests on was put on record, as a day or a full time with its zone | [`HARVEST.md`](../HARVEST.md) |
| `harvested` | no | the day it was written from a finished record. It says the statement came after the result, so it can't pass for a prediction | [`HARVEST.md`](../HARVEST.md) |
| `native` | no | the source's own name and label for it | ONT-012 |

**Strength follows from kind.** A proof is proved, a fact is measured, and a question is open. A conclusion is
measured, open or a wager. A definition, a choice or a lesson has no strength, because nobody measures it.

**"Measured" means somebody looked and reported what they found.** A run counts, and so does an audit. What would have
happened, or why something happened, is a conclusion.

**A lesson is advice, and its cases are the evidence.** Each time it was seen is a fact of its own, with a `case_of` that
names the lesson. Nothing proved or measured can rest on a lesson.

**A ground** has a `role`, a `ref` and, if useful, `how`:

| Role | What it means |
|---|---|
| `proof` | a proof that a machine or a person can check |
| `run` | the record of a measurement |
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
| `sealed`, `sealed_by` | `before`, `after` or `unknown`, and the evidence | RAT-073, ONT-164 |
| `runs` | how many were `planned`, and how many `finished` | OCC-112 |
| `state` | `scored`, `void`, `not_run` or `unfinished` | ONT-142, RAT-086 |
| `match` | `met`, `missed` or `unclear`. Only for a scored one, and left out where the rule favoured no answer | ONT-012 |
| `effect` | `found`, `none` or `unclear`. "None" can be exactly what was predicted. Left out for a rule about the instrument or the record | ONT-021 |
| `verdict` | the source's own word. Needed where the rule favoured no answer | ONT-142 |
| `why` | the reason, for anything missing or void | ONT-142 |

`chance` gives the surprise: the fewer the chances, the bigger the surprise. It's worked out, never written down. A chance
of 1 in 2 is 1 bit, and 1 in 100 is 6.64 bits. The stake says how big a surprise calls for more runs.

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
| `relation` | `tests`, `supports`, `contradicts`, `qualifies`, `corrects`, `repeats`, `same_evidence`, `led_to`, `part_of`, `spoils`, `credits` or `related` |
| `because` | why |
| `native` | the source's own word for the relation |

"Rests on" is never a link. It's a ground, because a statement has to say what it stands on.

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

`falls` lists what needs another look when a record goes. It follows `rests_on` and nothing else. It doesn't say those
records are wrong.

## On CEG

The record is the file, and a row names it by its digest. Every record it names by `id` has to be among the rows in
`cites`, which is what fixes the version. Files go in `evidence_refs`. The draft entry is in
[`../design/CC_ENTRY.md`](../design/CC_ENTRY.md).

## Still weak

- **The checker looks at shape, not sense.** It can't tell a good reason from a bad one, or whether a source really says
  what the record says.
- **It doesn't check signed rows.** A `row` is always pending.
- **`chance` belongs in the stake.** The situation language's stake lists the possible answers and has no place for how
  likely each one is. Until it does, the comparison copies the number.
- **Two grounds where either would do.** Every `rests_on` counts as needed. For two separate arguments, write two records.
- **Only nine findings and two lessons have been moved across.** The rest may show that something doesn't fit.
