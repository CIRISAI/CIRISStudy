# Draft entry for the Constitution

*A draft, sent nowhere. It follows the shape of CC 3.1.11, the entry for `holon`.*

## The entry

### 3.1.12 `study` — CIRISStudy — the records of a study

**Steward**: the study repository.

| Prefix | Description | Polarity | Reserved? |
|---|---|---|---|
| `study:statement` | A signer's statement that the checks of the Study format held for one statement over the digests the row cites. A lesson is a statement, and so is each time the lesson was seen. | boolean-via-score | No |
| `study:comparison` | The same, for one comparison of what a stake expected with what was found. | boolean-via-score | No |
| `study:link` | The same, for one relation between two records, where neither rests on the other. | boolean-via-score | No |
| `study:use` | The same, for one use of a statement by a task, under a method of CC 3.1.9.7. | boolean-via-score | No |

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

**Taking a record back.** `supersedes`, `withdraws` and `recants` name the row in `refs.target`. Each acts on that row
alone. A row that cites it keeps its own state. Whether the citing record is still supported is a question for a reader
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
| **T1** published, pinned rules, kept apart from verdicts | **not yet:** the format isn't written, and this repository is private |
| **T2** names a mechanism, not a quality | passes: it names a kind of record and whether its checks held |
| **T3** old verdicts can be checked again | by design: `:v1`, `spec` and the pinned digests. It needs a checker to exist |
| **T4** never the sole evidence for `slashing:*` | passes: the entry says so |

## Before it can be sent

1. Write the fields of the records, as a format with a name and a version.
2. Build the checker, with examples it must accept and examples it must refuse.
3. Make this repository public, or publish the format somewhere that is.
4. Add the rows the Constitution generates its tables from, as `holon` has.

Until then, a trial can use the private range, `x_private:`. Rows there never leave for the wider network, and they can't
be promoted later under the same name (CC 3.1.7).
