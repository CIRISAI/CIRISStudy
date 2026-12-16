# What we have against what we need

2026-12-16. `MISSING.md` was committed first (`18a45a25`). `composite.cddl` holds only what
exists, and names the source of every member. 147 tagged members were looked up in their
sources and all 147 are there.

**Of 25 needs: 8 are there, 14 are partly there, 3 are not there.**

| | Need | | Where it is, and what it lacks |
|---|---|---|---|
| N1 | Expected behaviour of one read | part | The rules language derives the right answer for a request to an agent. A stake's branches say it in prose for a whole run. A read has no such member |
| N2 | Expected joint | **no** | HSL records the joint as measured. The trace names the set of calls behind a verdict and not what they held together |
| N3 | Kept or fresh | part | Visible after the run: `output_of` names the earlier call a judge carries on from. Nothing states it before, and nothing says what is lost |
| N4 | Any kind of reader | part | HSL has a person and no model or instrument. The context manifest has models and nothing else |
| N5 | Three reads by default | part | `witness_diversity` defaults to 3, for the witnesses of a contribution. A read asks for nothing |
| N6 | Shown and withheld | yes | Context policy before, context manifest after, and violations already computed. Model calls only |
| N7 | Order | yes | HSL, with a word for "order made no difference". The trace lists the calls in the order read |
| N8 | Acting on what is read | yes | HSL `acts` |
| N9 | Value | part | A goal names the axis it serves, and principles can be scored. Nothing states a value or which one yields |
| N10 | Goal | yes | The `goal` family |
| N11 | Rule | part | What and who are in the rules language. Authority and end date are in the signed row. Nothing joins them |
| N12 | Lesson | part | The `.ks` misfit has the mistake, the rule and the kind of change. No cost, the kind is unchecked, and no signed family |
| N13 | Step | part | The rules language's stages, closed to the agent's own. The eleven steps cannot be written |
| N14 | Instrument | part | An engine's path, or the model that answered. Nothing says what it was checked against |
| N15 | Check | yes | HSL `plants`, with planted and caught |
| N16 | Conclusion | **no** | A claim row says the checks held, and says that this is not a conclusion |
| N17 | Credit | **no** | Nothing. The `credits` family is voting weight, so the word is taken |
| N18 | Rule on | yes | `deferral` and `wa_adjudication` |
| N19 | Amend | part | `supersedes`, and a stake's amendments. Neither says why, or what had already been seen |
| N20 | Withdraw | yes | Row type `withdraws` |
| N21 | Recant | yes | Row type `recants` |
| N22 | Diagnose | part | The `.ks` diagnosis, with a test that could refute it. The kind of fault is not checked |
| N23 | Linked by digest | part | Claim to stake, claim to cut, trace to manifest, manifest to policy. A trace cannot name its stake or its read |
| N24 | Disagreement | part | `reconsideration`, `objection`, and a judge's veto with its discharge. No row names a mediator |
| N25 | Theory as a premise | part | HSL `kill` says what would count against. Nothing names the premise |

## The three gaps that matter together

N1, N2 and the end of N23 are one gap. With no expected value on a read, no expected joint on a
set, and no way for a trace to say which read it records, nobody can compute expected minus
actual. Everything on either side of that gap exists.

## Said more than once

| Thing | Said in | Same? |
|---|---|---|
| What a reader is shown | HSL `reads` and `drops`; the context policy; rules language `shown` and `not_shown` | Three forms. An HSL policy cut can name the policy by digest, which would leave one |
| The readers, their order and their joint | HSL; the `holon:claim` row | Same words, copied on purpose |
| A stake | HSL; `.ks`; the `holon:stake` row | The row cites the HSL one. The `.ks` one stands alone, and is the only one a machine can score |
| A goal | The `goal` family; `.ks` | Different. Only the family must name what it serves |
| The four facts of a call | The manifest; the trace's last component; the rules language | Same four names |
| A stage's role | The manifest; the rules language | Same four words |
| The kind of change | The rules language; `.ks`; the grammar of every family | Same twelve kinds. Checked in the first, unchecked in the second |

## Found on the way, and not on the list

- **Both drafts are behind the release.** They cite the 4.0.0 schema at blob `ed234a62` on a
  development branch. Agent v3.0.11 ships blob `bfc209b1`, and its context policy is version 8
  where the cited one is version 4. `reasoning_manifest_sha256` is in the release and in neither
  draft.
- **The rules language knows context policies up to version 7.**
- **HSL's relational members are unused.** Across the 76 files of the register, `acts`, a
  reader's `drops`, `position` and `plants` appear in none. The one cut is a frame, so the join
  to the context policy has never been made.
- **The manifest is carried at the `detailed` level.** At `generic` a trace carries the manifests'
  digests and not the manifests, so shown and withheld cannot be checked from it alone.
