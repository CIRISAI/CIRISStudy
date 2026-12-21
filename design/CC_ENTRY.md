# The entry in the Constitution, and the draft that was sent

*Adopted. The Constitution published the entry as CC 3.1.12 on its `rc24` branch at
[`5134916d`](https://github.com/CIRISAI/CIRISConstitution/commit/5134916d), on 2026-12-20. It is not in a tagged release yet.
The published text is the one that counts. What follows the first section is the draft as it was sent, kept as a working paper.*

*Read for this page on 2026-12-21: `constitution/part_3_the_namespace.md` and `constitution/part_2_the_grammar.md` at
`5134916d`. The branch was at `9a0e2572` that day, two commits later, and neither commit changes a line that names study.*

## Where the published entry differs from the draft

The Constitution registers four families under an eleventh component, `study`. Each is a `scores` row whose wire leaf is the
prefix followed by `:v1`. The registration is provisional (CC 3.1.7 R2(a)), because `ciris/study/0` is not frozen. These points
are in the published entry and not in the draft below. They were listed in issue #1 of this repository, and each was checked
against the published text.

- **What a blob holds is never a reason to refuse a row.** "No rule of this document reads the content of a blob the row cites,
  and a node refuses no row for what its blob holds. A node MAY check a blob it holds against the format, and what it finds is its
  own report beside the row." A row that scores −1 says the checks were run and did not hold, so it is a good row over a record
  that fails them.
- **A row does not wait for its blob.** "A reader that cannot fetch a cited blob has no evidence for the record, and that is no
  refusal of the row."
- **Taking back acts within one group.** A `supersedes`, a `recants` or a `withdraws` "acts within its own group only. One that
  names a row of another group changes nothing there, and it is not refused for that."
- **`study:link`** is "one relation between two records". The draft's "where neither rests on the other" is not in the entry.
- **The format is named.** "The format of the four families is the Study format, version 0, whose spec string is `ciris/study/0`.
  The format is not frozen. `spec` names the format whose checks were run." `spec` is any text of 1 to 128 bytes.
- **The payload has no `confidence` member**, where a `holon` row has one. The score is +10^6 or −10^6, "no other value", and
  "No row of the four families is without a score."
- **`refs`** carries the row a row follows under `prev`, further heads of its group under `further_prev`, the row acted on under
  `target`, and the rows it cites under the also role `cites`. Issue #1 says a head or `stands_on` is refused. The entry's own
  words are "The role `stands_on` is about authority and is never used here" and "The row names no head."
- **Every digest in the payload is bytes**, never hex.
- **Two of the three steps below were done on the Constitution's side:** the rows its tables are generated from, and the four
  families' place in CC 2.4.1.1, which now says they are read as CC 3.1.12 states.

Readers named in issue #1, not checked here: CIRISPersist, on its 63.3 branch, and CIRISVerify, which holds the registry at
`5134916d`.

## What is left

1. **Freeze the format.** Test T1 of CC 1.2 is the one still open. Until `ciris/study/0` is frozen the registration stays
   provisional. When to freeze it is the research lead's decision.
2. **Sign rows.** `harness/store.py` writes each row unsigned, with its payload as the published entry has it. Nothing has been
   signed.

## The entry, as drafted

### 3.1.12 `study` — CIRISStudy — the records of a study

**Steward**: the study repository.

| Prefix | Description | Polarity | Reserved? |
|---|---|---|---|
| `study:statement` | A signer's statement that the checks of the Study format held for one statement over the digests the row cites. A lesson is a statement, and so is each time the lesson was seen. | boolean-via-score | No |
| `study:comparison` | The same, for one comparison of what a stake expected with what was found. | boolean-via-score | No |
| `study:link` | The same, for one relation between two records, where neither rests on the other. | boolean-via-score | No |
| `study:use` | The same, for one use of a statement by a task, under a method of CC 3.1.9.7. | boolean-via-score | No |

There are four families and not one, so that a reader can tell what kind of record a row is for without fetching the blob.

Each row's type is `scores`, and its wire leaf is the prefix followed by `:v1`. The registration is provisional (CC 3.1.7
R2(a)).

**The score.** A score of +1 says the signer says the checks held. A score of −1 says the signer ran the checks and they
did not hold. A result the signer cannot decide is no row. A prediction that failed, written down properly, scores +1.

**The record is a blob.** A record is an unsigned blob, hashed as its stored bytes with SHA-256. `spec` names its format,
and `record` holds its id, text of at most 128 bytes. `evidence_refs` MUST hold the record's digest first, then the
digest of every file the record cites, in the record's order. A path is not evidence.

**What a row cites.** A row names other rows in `refs` under the also role `cites`.

- A `study:statement` row cites the rows it rests on or mentions. The blob says which is which.
- A `study:comparison` row cites the row of the statement and the row of the stake, where those rows exist.
- A `study:link` row cites the rows at both its ends.
- A `study:use` row cites the statement's row and the method's row. The method leads to an approach, a goal and M-1.

The role `stands_on` is about authority and is never used here. A row waits for the rows it cites (CC 2.7.3), so a signer
cites only rows that the row's own audience can hold.

**How rows are read.** Rows are read for each signer apart, by (`iss`, `dimension`, `record`). Within a group they are
read as the rows of CC 3.1.11 are: a row replaces those in its causal past, and two heads are no answer until a row names
both. A row of another signer never voids or replaces a record.

**Taking a record back.** `supersedes`, `withdraws` and `recants` name the row in `refs.target`. A `recants` or a
`withdraws` that is its group's one head is the record's end, and no row it replaced comes back. No such row acts on a row
of another group. A row that cites it keeps its own state. Whether the citing record is still supported is a question for a reader
of the blobs, and no rule of this document answers it.

**Where a row is placed.** A row MAY be placed at any `cohort_scope` of CC 2.1. The signer cites only digests whose blobs
it holds for that scope's audience.

**What a row does not say.** It does not say that the statement is true, or that its grounds are enough. It does not say
that the signer wrote the record or agrees with it: the blob names its author. A row of these families is never the sole
evidence for `slashing:*`.

**Who signs.** Any key MAY sign a row under its own name. One signature carries the row.

## The payload

| Member | Type | When |
|---|---|---|
| `author` | `identity-ref` | always |
| `dimension` | text | always |
| `cohort_scope`, with `community_id` or `family_id` | as `holon-claim` | always, with the group where the scope has one |
| `spec` | text, 1 to 128 bytes | always |
| `record` | text, 1 to 128 bytes | always |
| `evidence_refs` | `[+ hash-digest]` | always |
| `score` | `fixed6-score`, +10^6 or −10^6 | always |
| `refs` | `refs` | where the row names a row |
| `asserted_at` | `ms-time` | always |

## The four tests of CC 1.2

| Test | Today |
|---|---|
| **T1** published, pinned rules, kept apart from verdicts | **not yet:** the format is written and public, and isn't frozen |
| **T2** names a mechanism, not a quality | passes: it names a kind of record and whether its checks held |
| **T3** old verdicts can be checked again | passes: `:v1`, `spec` and the pinned digests, with a checker to run again |
| **T4** never the sole evidence for `slashing:*` | passes: the entry says so |

## Before it can be sent, as the draft had it

1. Publish the format in [`../format/`](../format/FORMAT.md), with its digest, by making this repository public or putting
   it in one that is. *Done: the repository is public.*
2. Add the rows the Constitution generates its tables from, as `holon` has. *Done on the Constitution's side.*
3. Add the four families to the exemption in CC 2.4.1.1, because their rows are read in groups. *Done on the Constitution's
   side.*

The draft went on: "Until then, a trial can use the private range, `x_private:`." With the entry published, a trial uses the four
names themselves.
