# A9a LOCAL-STATE-2 results: every rule read; the kept reader is needed per walker and per site, and the triple's record is not fixed by its pairs, at all three classes

2026-12-19. Stake `conformance/unify/A9A_LOCAL_STATE_STAKE_2.md`, frozen at `2082dcf2bc2f38e44e1b41c191664f66943bdc08`
(committed alone; the text is unchanged since: `git diff 2082dcf2 -- conformance/unify/A9A_LOCAL_STATE_STAKE_2.md` is
empty). Amendment 1 (`A9A_LOCAL_STATE_AMEND1.md`, 18811d81) added 21 plants for the walk regime; amendment 2
(`A9A_LOCAL_STATE_AMEND2.md`, e2868459) briefed the second instrument with G5's box. Neither changed a rule. Read by the
CIRISHolon forward study of A9a (Claude), steps 7 and 8 of the stake's order of work. No person has reviewed this result,
and the Lean proofs of the four walkAll cases (pass 5, commit 8c801136) have had no independent review.

## The result

**Every gate is green and every plant convicted; all 31 owed statements are proved as stated in
`lean/CIRISHolon/LocalState.lean`, none refuted and none with an added hypothesis. So, at each of the three classes of
read operator (`spin`, `walkOn`, `walkAll`):** READER-W reads KEPT-NEEDED-PER-WALKER (lone, repeated), READER-S reads
KEPT-NEEDED-SET, JOINT reads JOINT-TRIPLE-SEES-BOTH; CONTENT reads CONTENT-DIFFERS; OCC3 reads OCC3-SPLIT-BOTH under Q1
reading (a) and OCC3-SPLIT-BY-CELL-ONLY under reading (b). The answers do not differ between the classes `walkOn` and
`walkAll`, so that surprise of section 9 did not fire; no other surprise of section 9 fired.

Which class counts for A9b is Q3 (ii), the research lead's, and is not ruled: the three classes are reported and none is
selected. Q3 (i), one `A` for every occupant, stands as the stake takes it, from `ONE_READ1_STAKE.md` and
`ReaderWalks.lean`, taken as generated. JOINT at `spin` per walker is a CONTROL-LIKE reading of the classical record of
the spin patterns (`walker_spin_record_patterns`), not a result about the set (stake section 5, mend 4). Every
per-walker answer is the lone walker's result carried to N occupants (`walker_walk_is_lone`).

What a reader can retell: a cell holds a set of up to three walkers, each read by a reader. If the reader is kept
across the beat instead of being reset each frame, the walkers' own state comes out different. That holds whether each
walker carries its own reader or each site has one shared reader. With shared site readers, the set also comes out
different from the same walkers each holding a private reader. And for three walkers there are two states with the same
pairs whose readers hold different records, so the pairs do not fix what the readers hold.

| rule | spin | walkOn | walkAll | instances (each class) | forecast at the freeze |
|---|---|---|---|---|---|
| READER-W | KEPT-NEEDED-PER-WALKER (lone, repeated) | the same | the same | 12 of 12 PROVED | `spin`: KEPT-NEEDED-PER-WALKER (lone, repeated); `walkOn`, `walkAll`: not forecast |
| READER-S | KEPT-NEEDED-SET | the same | the same | 16 of 16 PROVED | not forecast |
| JOINT | JOINT-TRIPLE-SEES-BOTH | the same | the same | 4 of 4 PROVED | no single answer forecast |
| CONTENT | CONTENT-DIFFERS (one answer, no class) | | | 12 of 12 PROVED | CONTENT-DIFFERS |
| OCC3 | (a) OCC3-SPLIT-BOTH; (b) OCC3-SPLIT-BY-CELL-ONLY (no class) | | | the table, proved | a count already seen, the same |

The instances, as section 5 lists them: READER-W `walker_kept_not_divisible` (6) and `walker_kept_not_divisible_walk`
(6); READER-S `site_kept_not_divisible` (6), `site_kept_not_divisible_walk` (6), `site_walk_not_lone` (4); JOINT
`walker_joint_triple_sees` (2), `site_joint_triple_sees` (2); CONTENT `walker_sector_record` (6), `site_sector_record`
(6). The controls, all proved: `walker_noread_divisible`, `walker_walk_is_lone`, `site_noread_divisible`,
`siteOnly_kept_fixes_R`, `joint_noread_blind`, `joint_siteOnly_blind`. Each answer was read by
`conformance/unify/a9a_local_state/read/read.mjs` from the committed logs and the frozen file, in the stake's order
(NOT-READ, CONTROL-BROKEN, NOT-DECIDED, then the rest); its output is `read/reads.txt`.

## The runs

The block plans three runs.

- **Run 1** (gates the read): `lake env lean CIRISHolon/LocalState.lean` from `lean/` at 38521d22, 2026-12-19 08:24:23 to
  08:27:49 -0600, 206 s wall, exit 0, 0 errors, 0 `sorry` (`read/run1_lean.log`).
- **Run 2** (CI's Lean job with `full=true`, confirming only): NOT MADE. It needs a push, which is the research lead's
  word. As the stake says, the read stands on G1-local: CI not run.
- **Run 3** (the second instrument in three orders): the program is `enumerate3.mjs`, as amendment 2 and G5 run 3 made
  it. Forward 08:24:36 to 08:27:01 (145 s) and `ORDER=reversed` 08:27:01 to 08:29:25 (144 s), both exit 0. Both outputs
  have sha256 `748fd64dfea1853123a18e91594dde7f49f12f85ef2d95e4a81e948b6a9629dd` (46,893,006 bytes) and are byte-equal
  to each other and to G5 run 3's output (`read/run3_second.log`, `logs/g5_run3_sha256.log`). The third order, a second
  Node major, was not made: the only Node on this machine is 26.3.0 (the Homebrew link `node@25` points to it).

So 2 of the 3 planned runs were made, and run 3 was made in 2 of its 3 orders. No run differs from another.

## The gates

| gate | state | log |
|---|---|---|
| G1-local | green: 0 errors, 0 `sorry`; P-G1 convicted (the draft reports 31 `sorry`) | `read/run1_lean.log`; `logs/g1_local.log`, `logs/pg1_draft.log` (86c42624) |
| G1-CI | not run (needs a push); confirming only | none |
| G2 | green: 736 declarations printed, every one on `propext`, `Classical.choice`, `Quot.sound` only; P-G2 convicted (34 of 87 draft declarations carry `sorryAx`) | `logs/g2_axioms_LocalState.log`, `logs/g2_axioms_LocalStateDraft.log` (86c42624) |
| G3 | green: the conviction theorems and the `#guard_msgs` blocks of `LocalState.lean` elaborate in run 1; their links (`walker_coherence_still`, `site_sector_record`, `site_fresh_record`, `walker_spin_record_patterns`) are proved; amendment 1's three Lean plants check (exit 0, no message); P-HW, P-HSW and amendment 1's 21 numeric plants are convicted by G5 | `read/run1_lean.log`, `read/g3_plants_amend1.log`, `logs/g5_run3_gate.log` |
| G4 | green: 0 differences against the draft at 2082dcf2, 31 `sorry` proofs replaced; P-K, P-L, P-Q convicted | `logs/g4_sigcheck.log`, `logs/g4_plants.log` (86c42624) |
| G5 | green (run 3, 3c4e4e93, not rerun here): 656 comparisons hold, 0 differ, 0 missing; 23 of 23 numeric plants and P-M convicted | `logs/g5_run3_gate.log`, `logs/g5_compare_run3.log` |
| G6 | green: the table below is complete, with both Q1 columns, no entry blank, the reader axis changes entries, and every entry equals Lean's; P-N (walker (a) copied from none) refused | `read/g6.log`, `read/g6_plant_PN.log` |

The gates G1-local, G2 and G4 were rerun after the proofs of pass 5 (commit 86c42624). G5 was not rerun: its
comparisons do not depend on how the owed statements are proved, and its verdict stands from 3c4e4e93. The pass-5 proofs
did not use G5's output.

## The joint table (section 5; G6 reads this table)

Each entry: labelled / multiset / exclusion, from `table_fine`, `table_walk` and `table_readingB` in `LocalState.lean`
(proved by `decide`). The walker (b) column is under Q1 reading (b), exclusion only.

| N | words | cell | none | site | walker (a) | walker (b), exclusion |
|---|---|---|---|---|---|---|
| 1 | one | fine | 2 / 2 / 2 | 4 / 4 / 4 | 4 / 4 / 4 | 4 |
| 2 | one | fine | 4 / 3 / 1 | 8 / 6 / 2 | 16 / 10 / 6 | 4 |
| 2 | two | fine | 4 / 4 / 4 | 8 / 8 / 8 | 16 / 16 / 16 | formula only, not staked |
| 3 | one | fine | 8 / 4 / 0 | 16 / 8 / 0 | 64 / 20 / 4 | 0 |
| 3 | 2 + 1 | fine | 8 / 6 / 2 | 16 / 12 / 4 | 64 / 40 / 24 | not staked |
| 3 | three | fine | 8 / 8 / 8 | 16 / 16 / 16 | 64 / 64 / 64 | not staked |
| 3 | one | walk's | 216 / 56 / 20 | 1728 / 448 / 160 | 1728 / 364 / 220 | 160 |

OCC3 reads the N = 3 one-word rows. Under (a): at the fine cell under exclusion, none 0 and site 0 against walker 4 (a
reader split), and with no reader under exclusion, fine 0 against walk's 20 (a cell split): OCC3-SPLIT-BOTH. Under (b),
with the walker column replaced by (b): at the fine cell under exclusion every reader gives 0 and at the walk's cell
none is 0 (20, 160, 160), so the reader split is gone and the cell split stays: OCC3-SPLIT-BY-CELL-ONLY.

## What this is and is not

The answers at `spin` for READER-W and CONTENT were forecast on paper at the freeze and are met. The other answers were
not forecast. Before the read, amendment 1 and amendment 2 recorded outcomes seen at the rational turn `(4/5, 3/5)` that
bear on READER-W at `walkOn` and `walkAll`, READER-S and JOINT. Those amendments call every comparison they bear on
sealed after; none of those comparisons scores a forecast. The staked statements are at `pi/12`, and Lean proves them
there. This read is a proof check of statements staked before any of them was proved. Which class counts for A9b, and
whether the walk's read is one `A` for every occupant, are the research lead's.

```
experiment: found.a9a.local_state_2
task: A9a
stake: conformance/unify/A9A_LOCAL_STATE_STAKE_2.md at 2082dcf2bc2f38e44e1b41c191664f66943bdc08
amendments: A9A_LOCAL_STATE_AMEND1.md (18811d81), A9A_LOCAL_STATE_AMEND2.md (e2868459)
commit_run: 38521d22cdd7e2af05a4d0cef692352b87abbf05
commit_proofs: 8c801136 (lean/CIRISHolon/LocalState.lean, sha256 f8fbbefcf3332354d3393881e62491583ae026371bed459c567a323282e3f735)
command: node conformance/unify/a9a_local_state/read/read.mjs > conformance/unify/a9a_local_state/read/reads.txt
command_runs: run 1 (from lean/) lake env lean CIRISHolon/LocalState.lean; run 3 node conformance/unify/a9a_local_state/enumerate3.mjs, forward and ORDER=reversed; G3 (from lean/) lake env lean ../conformance/unify/a9a_local_state/plants_amend1/PlantsAmend1.lean; G6 node conformance/unify/a9a_local_state/read/g6_check.mjs conformance/unify/A9A_LOCAL_STATE_RESULTS.md [--plant]
machine: this Mac (CIRISHolon box), Lean 4.14.0 with the pinned Mathlib, Node v26.3.0
started: 2026-12-19 08:24:23 -0600
ended: 2026-12-19 08:30:40 -0600
run1: 2026-12-19 08:24:23 to 08:27:49 -0600 (206 s; read/run1_lean.log)
run2: not made (CI's Lean job needs a push, the research lead's word); the read stands on G1-local, CI not run
run3: forward 2026-12-19 08:24:36 to 08:27:01 -0600, reversed 08:27:01 to 08:29:25 -0600, sha256 748fd64dfea1853123a18e91594dde7f49f12f85ef2d95e4a81e948b6a9629dd both, byte-equal; second Node major not available (read/run3_second.log)
runs_planned: 3
runs_made: 2
gates: G1-local G2 G3 G4 G5 G6 green, every plant convicted; G1-CI not run (confirming only)
q3: not ruled; answered per class, none selected
rule.READER-W.spin: KEPT-NEEDED-PER-WALKER (lone, repeated)
rule.READER-W.walkOn: KEPT-NEEDED-PER-WALKER (lone, repeated)
rule.READER-W.walkAll: KEPT-NEEDED-PER-WALKER (lone, repeated)
rule.READER-S.spin: KEPT-NEEDED-SET
rule.READER-S.walkOn: KEPT-NEEDED-SET
rule.READER-S.walkAll: KEPT-NEEDED-SET
rule.CONTENT: CONTENT-DIFFERS
rule.JOINT.spin: JOINT-TRIPLE-SEES-BOTH
rule.JOINT.walkOn: JOINT-TRIPLE-SEES-BOTH
rule.JOINT.walkAll: JOINT-TRIPLE-SEES-BOTH
rule.OCC3.a: OCC3-SPLIT-BOTH
rule.OCC3.b: OCC3-SPLIT-BY-CELL-ONLY
kept: conformance/unify/a9a_local_state/read/read.mjs sha256 c527946c60a0ab2801fcb5bee91f76197a1b495258e95bff8d3f6a6940f21ee0
kept: conformance/unify/a9a_local_state/read/reads.txt sha256 e7f3f383c466591da87100b8fe70f25bb23222990d9e6729a34b3c200c308c13
kept: conformance/unify/a9a_local_state/read/run1_lean.log sha256 baaac46b1ebb8a70057bcbeaa3a921369c637f88c7debc03e08a5df12c63ee42
kept: conformance/unify/a9a_local_state/read/run3_second.log sha256 178bdc8ef1f62b0ecb9c617cfb04c73d448c5b5f61a042bab2685d90f2a30bda
kept: conformance/unify/a9a_local_state/read/g3_plants_amend1.log sha256 10853cb4cda0e0fac86717eae9513820e379830d61d89c42c9064e106c0cbc5b
kept: conformance/unify/a9a_local_state/read/g6_check.mjs sha256 916ce033c0cac832ffb73bf0a6302914705e2c9cce1899c330cf893ad71c2ffd
kept: conformance/unify/a9a_local_state/read/g6.log sha256 a886f362264e5df7cffc891d4e877072316419aacfeb2dc92a4d220e150a6d1f
kept: conformance/unify/a9a_local_state/read/g6_plant_PN.log sha256 a947dd7794c01e7713c48b5208960ac32cb44aa571adfc8f07994856a900c017
kept: lean/CIRISHolon/LocalState.lean sha256 f8fbbefcf3332354d3393881e62491583ae026371bed459c567a323282e3f735
kept: conformance/unify/a9a_local_state/logs/g1_local.log sha256 929584bde5a423dd3150f9f36ac878e2f56048f86139f0dee8529ca4736918c1
kept: conformance/unify/a9a_local_state/logs/pg1_draft.log sha256 479a63eb28c4cecb323f975b70d8d953c2df8773b629aef15836005ac75d749b
kept: conformance/unify/a9a_local_state/logs/g2_axioms_LocalState.log sha256 aa14c1685ef4c3510cf9fe11a816543d05a35182632aad909fce23b3ef60f593
kept: conformance/unify/a9a_local_state/logs/g2_axioms_LocalStateDraft.log sha256 8ab4e0537c87534acdfded648fd8e02eafd25a2778047d03538563ac287aac7b
kept: conformance/unify/a9a_local_state/logs/g4_sigcheck.log sha256 203a51428c9fbeb2a737759601bb777bf9c525fffcac75450efd1183a97455f8
kept: conformance/unify/a9a_local_state/logs/g4_plants.log sha256 69d8681c2d36be384da2ebe3a76a30bbfacee24321111d5d4bad5e920c327648
kept: conformance/unify/a9a_local_state/logs/g5_run3_gate.log sha256 59fd3e215b9864526a314103e2b6e36f1a1a536166eb809eb104da5a95a65500
kept: conformance/unify/a9a_local_state/logs/g5_compare_run3.log sha256 e51f3158e9a9d80c5a16a1fc2c2ec7d04f05c785ccc6e5181866ed9878b2cd09
kept: conformance/unify/a9a_local_state/logs/g5_run3_sha256.log sha256 84c0a010b096ca54c3e5212a12c3e2a8172bf6345db3c1a481d5c1f0b2924825
```
