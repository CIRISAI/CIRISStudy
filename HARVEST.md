# The harvest

*How work that has already been done becomes records. It began on the first field, CIRISLock. By 2026-12-21 it had read
CIRISHolon, RATCHET, coherence-ratchet and CIRISOntology.*

Most findings were never written down as findings. They sit in commits, test runs, reviews and logs. The harvest goes
back to that original record and brings them out, with their evidence attached.

## The rule

**A statement is never changed to fit what was found.** If its evidence is missing, the search isn't finished. The
statement stands in its own words, with "not found yet" and where the search has been.

## Eight fields

Work is sorted by the question it asked, not by the repository it's in. Claims belong together when the same sort of
evidence settles them.

| Field | The question | Mostly from | What counts as evidence |
|---|---|---|---|
| **Nature** | How does the physical world work? | Holon, Ontology | proofs, runs, measurements |
| **Agreement** | When do many voices really know more than one? | RATCHET, Ontology, Agent | proofs, simulations, agent traces |
| **Models** | What happens inside a language model? | RATCHET, Ontology | probes and edits, with controls |
| **Conduct** | Does an agent behave as it should, in every language? | Agent, Bench | test batteries, live traces |
| **Governance** | What are people owed, and who may decide? | Constitution, Kernel | reasons, proofs, people's decisions |
| **Secrecy and origin** | Can it be read, forged or faked? | Lock, Verify | attacks tried, proofs |
| **Keeping and moving** | Does a record survive, arrive and stay the same? | Persist, Edge, Server | tests, model checks, incidents |
| **Method** | How is self-deception avoided? | all of them | the lessons and their cases |

Each statement has one home field, and can link to any other. A repository can feed several fields. A commitment such as
"people must be able to leave" isn't settled by a run. Its record is the reason for it, and who decided it.

The word is *field* because the Constitution already uses *domain* for who may decide on things like medicine and law.

## Eight steps

| | Step | Who does it | What comes out |
|---|---|---|---|
| 1 | **List the evidence**: every stake, run, result, review, proof and test, with its digest and commit | code | `evidence.tsv` |
| 2 | **List the experiments**: what was asked, what was expected, what ran, what came out. Runs that died count | code | one file for each |
| 3 | **Run it again**, wherever the original can still be run | code | what still holds today |
| 4 | **Harvest the statements** each experiment supports, marked as harvested later, so none can pass for a prediction | a model, checked by code | statements |
| 5 | **Match the statements made at the time** to that evidence, word for word, each with its strongest honest case | a model, then a person | grounds |
| 6 | **Search for prior art.** Say what was searched, where and when. Arriving where somebody else did is a finding, credited to them | a model, then a person | credits |
| 7 | **Challenge.** A simple check passes what is plain, and the rest goes to a stronger one. Then a different maker's model reads every statement. An objection sends the search further back. It never edits a statement | a model, then a person for what is still disputed | what's agreed, and what isn't |
| 8 | **Draw the answer** to each study's question from its agreed statements. Every point names the statements it rests on, what speaks against it is listed too, and a different maker's model checks it | a model, checked by code and another maker's model | `harness/conclusions.json` |

What the proofs, the code and the checks agree on is kept, with a confidence set by how far they reach. A person settles what is still
disputed, and says where to go next. An objection that nobody has checked holds the statement back.

**Lessons carry forward. Findings don't.** When a harvest goes wrong in some way, that becomes a lesson in
[`harness/lessons.json`](harness/lessons.json), with its real cases. Code refuses the mistake where it can. Where it can't, the next
harvest is told about it, and mistakes of the same kind are planted to see whether the lesson took. What a study *found* is never shown to
the next harvest. A reader who knows the last answer tends to find it again, and that would look like a second confirmation. Findings
meet when they're sorted.

**Dates are harvested too.** Every version of every file, every pull request and every experiment keeps the time it was put on
record, and a statement carries the time of the result it rests on. `harness/timeline.py` puts them in one list. A time says
when something was recorded, so the work itself came before it.

**Where to look when evidence is missing.** Older commits and other branches first, then issues and pull requests, then
the saved sessions of the work itself. In the first harvest, a report said six tests had passed and the repository held
two. The six were in the session that wrote them, and they still pass.

A session can hold private things. Only the evidence itself is copied out, into the field's `recovered/` folder, with a
note of where it came from.

## The order of work

1. **Harvest** each field, prior art included.
2. **Sort** the records: the same finding told twice, two findings that disagree, one piece of evidence counted as two.
   Then harvest again, because sorting shows what's missing.
3. **Automate the lessons.** Each one becomes a check that can refuse a plan. Where that can't be done, the record
   says why.
4. **Go forward.** The same steps, records and checks then run new work from a repository's plan: a task graph, a
   roadmap or its open issues. The records made at the time go in the repository's own forward store
   (`study/forward/<experiment>/records/`), beside copies of the older records they stand on (`cited/`), with a list
   made by code of the older records that need another look (`NEEDS_ANOTHER_LOOK.tsv`) and a folder holding both
   that the checker reads (`held/`). [`PROCESS_FORWARD.md`](forward/PROCESS_FORWARD.md) says how each step was run.

## Where things are kept

A field has a folder under [`fields/`](fields), and records are kept in a store of plain files:

| File | What it holds |
|---|---|
| `experiments/ID.json` | one experiment: what was asked, what was read, the findings in the report's own words, and what happened when it was run again |
| `records/ID.json` | one record, byte for byte what its digest is of |
| `files.jsonl` | every file the records cite: its digest, and where its bytes are |
| `rows.jsonl` | one unsigned CEG row for each record, always after the rows it cites |
| `waiting.jsonl` | the records that can't have a row, and why |

The last two are made from the records and `files.jsonl`, so they can be thrown away and made again. A row still needs an author, a time,
a scope and a composite signature (CC 2.6.1.7).

A store may stand on others. `also.json` in a store names them, by their paths from it. A record or a file one of them holds counts
as held, and a row one of them has made counts as made already. That is how a repository's forward records are kept here without a
second copy of the harvested records they rest on: `harness/forward.py` takes them in byte for byte, and
`fields/nature/holon-forward/` is the first.
