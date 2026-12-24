# DE-NU-1 before the freeze: three adversarial reviews of draft 1 and the mend that made draft 2B

Written 2026-12-19 on `forward/predict-de-nu` from `origin/main` at `664868fe`. The draft under review is
`DE_NU1_STAKE_DRAFT.md`, draft 1, written the same day in a scratch folder from `docs/clean-paper` at `1071ab8b`.
Reviewer and mender: the same writer, on one model (Claude, the forward study's session). This file is not the
independent read. That read follows on a different model and reads `DE_NU1_STAKE_B.md` (draft 2B) against this list, beside
`DE_NU1_STAKE.md` (draft 2, `fe89df52`), a parallel mend of the same draft 1 by another agent with its own review in
its section 12. No
release after arXiv:2607.27410v3 was opened, and no sealed stake was opened.

Each finding gives what draft 1 said, why it fails, and the mend in draft 2B.

## Review 1: numbers and their sources

1. **Line W's uncertainty is not a number the record holds.** Draft 1: "`abs(1 + w) <= 1e-4` ... `abs(1 +
   w_organised) <= 1` taken as its largest". The record bounds the share (`TIERS.md:218-220`, `1e-4.0` to `1e-11.8`).
   It computes the shift itself as `+3.6e-5` (decaying ledger, `1 + w_org(0) = +0.340`) or `-9.3e-6` (stock held), a
   ceiling with a floor of zero (`COSMOS_TWO_PORTION.md:44-45, 194-197`). The bound `abs(1 + w_org) <= 1` is draft 1's
   own step. **Mend (2B):** the record's figure. The `1e-4` is kept only as the share's ceiling.
2. **Line SUM's uncertainty mixes two routes.** Draft 1 gave `60.6` to `62.1` meV as "its uncertainty from the
   derivation". Given the link, `m1` is the measured `rho_Lambda^(1/4)`. Its uncertainty is the measured dark energy's,
   `ln rho_Lambda +- 0.0267` (`COSMO_POINT1_RESULTS.md:26-27`), and the sum is `27.392 m1`, so `+- 0.41` meV. The band
   is the closed loop's spread over an unfixed tan beta (`FRAME_CHECKS1_RESULTS.md:41-48`). The steelman's evaluation
   of row 888 says "not a derivation" (taken as generated, not re-checked). **Mend (2B):** the number `61.37 +- 0.41` meV,
   and the band as the ruled kill range.
3. **SUM-HIT's bar used 3 sigma, a choice.** Draft 1: `sigma(sum) <= 0.87` meV, "three sigma of it is the `2.62`
   meV". **Mend (2B):** the ruled 5 sigma (R3, held for the sum by R4), with the derivation's `0.41` included:
   `(0.524^2 - 0.41^2)^(1/2) = 0.33` meV.
4. **W-TENSION and W-HIT used 3 sigma, a choice.** **Mend (2B):** line W reads a midpoint in the release's own covariance
   between two fixed points published before the stake, `(-1, 0)` and the survey's own centre for the combination. It
   earns only when the release separates them at the ruled 5 sigma. No threshold is chosen here.
5. **The anchors for W-HIT were all owed.** Draft 1 left every DR2 centre for later. One is on record:
   `SOURCES1.md:78-79`, with the CMB, `w0 = -0.54`, `wa = -1.39` (arXiv:2607.27410). **Mend (2B):** cited. The rest stay
   owed, under G4.
6. **Line numbers came from another tree.** Draft 1 cited `STEELMAN.md:887-901` and `:821` on `docs/clean-paper`.
   **Mend (2B):** every line cited in the tree at `664868fe` (`STEELMAN.md:852-853, 918-932`).

## Review 2: the logic of the read, and the relational misfits

1. **Line JOINT did not state the pair (M-LONE-READ-FOR-A-JOINT).** Draft 1's JOINT-ONE-BET-HOLDS was the complement
   of one cell. It counted as "holds" the cases where only one hint goes, and those are exactly the cases that
   contradict "one excess". **Mend (2B):** four answers, each a statement about the pair in one combination: NOT-READ,
   SPLIT, BOTH-STAY, BOTH-GO. Each side is defined by a published quantity.
2. **No miss short of a kill (M-CONTROL-CANNOT-FAIL).** Draft 1 made every read under 5 sigma TENSION, CONSISTENT or
   HIT, so it earned or was neutral. **Mend (2B):** W-LEANS-AWAY (the release separates the two points and sides with the
   evolving centre) and JOINT-BOTH-STAY.
3. **R1's independence against M-LEGS-SHARE-A-FOOT.** Combinations that differ only in the supernova set share DESI
   and the CMB. **Mend (2B):** the stake follows R1 (a ruling), prints for each pair what it shares, and flags the conflict
   for the research lead.
4. **M-KILL-DISSOLVED and M-RETRODICTION-AS-PREDICTION.** Draft 1 did not test whether the two-portion amendment
   dissolves line W's kill. **Mend (2B):** at the Landauer size the shift is at most `3.6e-5`, so an evolving `w` at
   5 sigma still refutes the staked constant. The conditional bound near `0.03` (`TIERS.md:242-245`, UNREAD) is named
   and kept out. Every DR2 comparison is listed as spent.
5. **No answer was named as expected, and no chance was given per answer** (the brief's lesson 3, "Say which answer the
   rule expects"). **Mend (2B):** expected W-HIT or W-NOT-SEPARATED, SUM-CONSISTENT and JOINT-BOTH-GO. Each answer's chance
   is derived: `2.9e-7` per combination for each kill under the frame; `0.0062` per combination for LEANS-AWAY under the
   frame and for HIT under the evolving centre (the midpoint at `2.5` sigma or more). JOINT's chance is a formula
   evaluated at the read from the release's own width, because the record holds no forecast of it.
6. **The reader went unnamed (M-READER-LEFT-OUT).** **Mend (2B):** the collaboration's fit per combination, fresh for each
   one, with its parametrization, its prior on the sum and its CMB likelihood. It drops the frame's own perturbations
   and background (campaign 58).
7. **The joint was never measured (M-JOINT-NOT-MEASURED).** **Mend (2B):** three combinations or more, plus the
   three-parameter fit as the one place the pair is measured jointly. That fit is printed and decides nothing,
   because the record has no bar for it. The joint of the combinations is said to be measured by nobody.
8. **M-JOINT-PASS-REGION.** Is a release with W-HIT, SUM-CONSISTENT and JOINT-BOTH-GO all at once possible? Yes: a
   release with `D_c >= 5` in two combinations, a centre nearer `(-1, 0)`, and a bound with the sum free down to zero
   at or above `58.75` meV. Today's widths, near `29` meV, put the frame's `61.37` well inside such a bound. The
   expected answers can be met together. No change was needed.

## Review 3: what was seen, the two freedoms, and the wording

1. **The freedom of `w = -1` was left in two voices.** Draft 1's table said "none", while its prose said "by hand".
   **Mend (2B):** `CLAUDE.md:122`, `EndToEnd.lean:141-142` and `FRAME_DERIVE1_RESULTS.md:49-53` quoted, with
   `STEELMAN.md:76` and `COSMOS_TWO_PORTION.md:190-192` beside them. The freedom the record supports: no parameter
   tuned to data, the value worked by hand, its derivation owed. Flagged for the research lead.
2. **The band was named without its history.** **Mend (2B):** `NU_GAPS1_STAKE.md:119-120` (removed, 2026-12-06,
   `fbbae90b`) and `COSMOLOGY_THRESHOLDS_RULINGS.md:83-91` (source found and bar fixed, 2026-12-09) quoted. The stake
   takes the ruled band as the kill range and says why. NU-GAPS-1's R2 is untouched.
3. **"Seen" was missing items.** **Mend (2B):** added `PREDICTIONS.md:8-23` (both numbers public since `59df6240`,
   2026-11-30), the significance table per combination (`SOURCES1.md:68-76`), Planck 2018 (`SOURCES1.md:57-59`, the
   dark energy that sets `m1`), `COSMOS_BOUND_FREE.md`, the planned COSMO-POINT-2, and the steelman's evaluations.
4. **The search had no stated scope (M-SCREEN-SCOPE-UNSTATED).** **Mend (2B):** section 2 names the tree, the files, the
   terms, and that siblings were not searched. The check for a newer release names its sources when it is made.
5. **The sum's freedom left out the rows.** The sum rests on the link and also on the rule's three rows, whose weak
   read is owed (`EndToEnd.lean:135-137`, 118). **Mend (2B):** "given the link `m1 = rho_Lambda^(1/4)` and the rule's
   three rows".
6. **What a hit earns.** `STEELMAN.md:852-853` calls `w = -1` "shared, and so not tests of frames", and the rulings
   (lines 107-108) say a changing `w` separates in one direction. **Mend (2B):** W-HIT states that it does not favour the
   frame over a constant in a smooth universe.
7. **Words.** Draft 2B was checked for the hedge words `CLAUDE.md` lists and for "input", "put in" and "fitted" said of
   the frame. The fair table's own "By hand" is quoted as its word.

## Left for the research lead and for the freeze (draft 2B, section 10)

The re-analysis window; the check for a newer release; the `Pc` per combination copied twice; G5's instrument; the
two flags (`CLAUDE.md:122` against the fair table; R1 against M-LEGS-SHARE-A-FOOT).
