# DE-NU-1 stake: dark energy that does not change and the neutrino sum, one bet, read on DESI's next data release. DRAFT 4, not frozen

DRAFT 4, not frozen. Written 2026-12-19 on branch `forward/predict-de-nu` (worktree from `origin/main` at `664868fe`)
by the CIRISHolon forward study. Draft 3 (`026f686c`) reconciled two parallel mends of draft 1 (draft 2, `fe89df52`;
draft 2B, `47e18cc8`, kept beside this file as `DE_NU1_STAKE_B.md` with `de_nu1_prefreeze/REVIEW_B.md`, superseded).
Draft 4 mends draft 3 after two adversarial readers who had not seen the plan attacked it (three attacks, section 12).
No person and no second model has read this text. What follows before any freeze: an independent read of this mend on
a different model, then `Audit/prereg_audit.py`, then the freeze (the research lead's standing approval of 2026-12-19
covers freezing after that process). No survey release dated after arXiv:2607.27410v3 was opened. No sealed stake was
opened. No Lean or cargo build was run for it. It changes nothing already staked: `NU_GAPS1_STAKE.md` keeps the gap
ratio, the two gaps and the ordering. Every Lean place and every document line below exists where it is named on
`664868fe`, and none of the cited files differs at `origin/main` `89e43059` (checked 2026-12-19 with `git diff`;
`CLAUDE.md` differs only in its Lean build line, not line 122); content is taken as generated, not re-checked.

## WHY THIS WORK

Study's meta-goal (numbered M−1 there), "Promote sustainable adaptive coherence enabling diverse sentient beings to
pursue flourishing", is served by CIRISHolon's mission, "when two walkers meet and separate, how much of their shared
history do we need to predict what happens next?", which is served by the study holon-unify, "Does one rule of the
walk give the particles' masses and the strengths of the forces?", which is served by the clean paper's Predict
section, whose one prediction about nature staked before its measurement is NU-GAPS-1. **This stake serves that
section by fixing, before the deciding release, the frame's answer on dark energy and the neutrino sum as one bet,
with bars derived from the rulings and from the release's own precision, so that a second row about nature can be read
as a test that could fail.** The record already wrote how it reads the next release
(`conformance/unify/COSMOLOGY_THRESHOLDS_RULINGS.md:102-103`): "a sum returning to `61` meV in a fixed-dark-energy fit
and no 5 sigma for a changing `w`". Campaign 142 asks for the frame's answer on the record before the survey's
changing `w` reaches or misses 5 sigma (`CAMPAIGNS.md:953-958`). The arrows mean serves, not depends on.

## The stake block

```
task: C-DE-NU (paper section 5 Predict; not on GANTT.md's route to M4; campaigns 142 and 118 beside it)
experiment: de_nu1 (a read of published numbers; instrument conformance/omega/de_nu1_read.mjs owed before freeze)
status: DRAFT 4, not frozen
kind: NATURE (decided by a survey release)
reference release: DESI's first cosmology release whose BAO sample goes past DR2 (DR3 or later), first posted after the freeze commit, reporting a changing-w significance in 2 or more combinations and a fixed-w fit of the sum (section 4)
frozen point: w = -1, P0 = (w0, wa) = (-1, 0); sum 61.37 +- 0.41 meV given the link; not updated by the release
rule.W.answers: W-NOT-READ | W-KILLED | W-LEANS-AWAY | W-ELSEWHERE | W-HIT | W-NOT-SEPARATED
rule.SUM.answers: SUM-NOT-READ | SUM-KILLED | SUM-LEANS-AWAY | SUM-HIT | SUM-CONSISTENT
rule.FLOOR.answers: FLOOR-NOT-READ | FLOOR-PRESSED | FLOOR-CLEAR   (reported; moves nothing)
rule.JOINT.answers: JOINT-NOT-READ | JOINT-BOTH-STAY | JOINT-SPLIT | JOINT-BOTH-GO | JOINT-OTHER
rule.JOINT3.answers: JOINT3-NOT-READ | JOINT3-EXCLUDED | JOINT3-ALLOWED
expected: W-NOT-SEPARATED or W-HIT; SUM-CONSISTENT; FLOOR-CLEAR; JOINT-NOT-READ; JOINT3-NOT-READ
chance.W-NOT-READ: missing: depends on whether and when DESI publishes, not on the frame
chance.W-KILLED: <= 5.7e-7 per combination under the frame (5 sigma, two-sided, the collaboration's convention for a two-parameter Dchi2 turned into sigma; the frame's 1 + w is under 3.6e-5)
chance.W-LEANS-AWAY: <= 0.0062 per combination with D_c >= 5 under the frame (Phi(-2.5)); <= 0.0062 k over k such combinations
chance.W-ELSEWHERE: <= 0.044 per combination with D_c >= 5 under the frame (exp(-D_c^2/8) at D_c = 5, chi-square with 2 degrees of freedom outside the disc of radius D_c/2 about P0)
chance.W-HIT: missing as a whole: needs the release's (w0, wa) covariance, not on the record; given 2 or more independent combinations with D_c >= 5 read, >= 1 - k (0.044 + 0.0062) over the k combinations with D_c >= 5
chance.W-NOT-SEPARATED: missing: as W-HIT
chance.SUM-NOT-READ: missing: depends on what DESI publishes
chance.SUM-KILLED: per combination under the frame given the link, marginal over the frame's 0.41 meV: <= 2.5e-6 at sigma(sum) = 0.370 meV, rising to 0.067 as sigma(sum) -> 0 (the chance that the frame's own sum, 61.37 +- 0.41, lies outside 60.6-62.1); at today's width near 29 meV, <= 5.7e-7
chance.SUM-LEANS-AWAY: per combination under the frame given the link, marginal: <= 0.0024 at sigma(sum) = 0.370 meV, rising to 0.067 as sigma(sum) -> 0; read only where sigma(sum) <= 0.370
chance.SUM-HIT: missing: needs sigma(sum) <= 0.370 meV; the record holds no forecast of the release's width (today near 29 meV, 78 times too coarse)
chance.SUM-CONSISTENT: missing: as SUM-HIT
chance.FLOOR-*: missing: needs the release's width and prior on the sum; printed with the read
chance.JOINT-NOT-READ: missing as a number; near 1 for the next release, since its sum side needs sigma(sum) <= 0.370 meV
chance.JOINT-BOTH-STAY: <= 0.0062 per combination read, under the frame (bounded by its w side)
chance.JOINT-SPLIT: <= 0.0062 + 0.0011 = 0.0073 per combination read at sigma(sum) = 0.370; the sum term rises to 0.030 as sigma(sum) -> 0
chance.JOINT-BOTH-GO: >= 1 - k (0.044 + 0.0062 + 0.0024) at sigma(sum) = 0.370 over k combinations read; the sum term rises to 0.067 as sigma(sum) -> 0
chance.JOINT-OTHER: <= k (0.044 + 0.0024) at sigma(sum) = 0.370; as above
chance.JOINT3-NOT-READ: missing as a number; expected, because a gaps-held fit with w0, wa and the sum free together, with chains or likelihood, has not been published for DR1 or DR2 in the sources on record (SOURCES1.md)
chance.JOINT3-EXCLUDED: <= 5.7e-7 per combination under the frame where the frame's sum lies in 60.6-62.1 (k = 3); marginal over the 0.41 meV, rising to 0.067 as sigma(sum) -> 0, as SUM-KILLED
chance.JOINT3-ALLOWED: missing: as W-HIT
runs: 1 read of one release; two readers transcribe (G4); two instruments written separately, each from its own transcription, compute every Dchi2, D_c and side (G5, G6); the second reader reads the combinations in reverse order
rerun: node conformance/omega/de_nu1_read.mjs --release <arXiv id> --numbers conformance/omega/de_nu1_numbers.tsv  (both files owed before freeze, section 11)
frozen at: at freeze
```

## 1. The question, and its edges

When DESI's next data release reports both a changing-`w` fit and a fixed-`w` neutrino-sum fit: does the frame's
pair, dark energy at `w = -1` together with three neutrinos summing to `61.37` meV, stand as one bet in the release's
own fits?

**The thing studied** is the frame's pair `(w = -1, sum = 61.37 meV)` against the expansion history and the neutrino
sum that a survey infers. **Its edges.** In: the background expansion (`w0`, `wa`), the sum with the measured gaps
held, and the pair read together in each combination. Out: the gap ratio and the ordering (NU-GAPS-1's), the frame's
own perturbations (campaign 58; the survey's fits use the standard ones), the organised portion's `w(z)` (campaign
142; a stake written after it is new and does not reopen this one), any fourth light state (section 3b), and every
other survey (Euclid and others are printed beside and decide nothing). The thing measured is the survey's posterior
in the standard reader, on data past DR2; the thing named is the frame's pair placed in that posterior. They agree
because the frame's background is the standard one at `w = -1` with three massive neutrinos
(`COSMO_POINT1_RESULTS.md`, point F), and because the reference must carry new distances (section 4), as the record's
own naming of the deciding release does (`PREDICTIONS.md:8-23`, "DESI's third release").

## 2. Seen before this was written (all of it)

Search scope: the tree at `664868fe`, its `*.md`, `*.txt` and `*.py` files outside `archive/` and `docs/history/`,
searched for `DESI`, `DR1`, `DR2`, `DR3`, `2404.03002`, `2503.14738`, `2607.27410`, `2508.10514`, `Planck`, `64.2`,
`61.37`; the scratch draft `predictions-freeze/DE_NU1_STAKE_DRAFT.md` and `FREEZE_LIST.md`; the Study store's records
for CIRISHolon through the evidence tool. Sibling repositories and outside sources were not searched. Every item below
was seen before any number of this stake was written, so none of it earns anything.

1. **The rulings of 2026-12-09** (`COSMOLOGY_THRESHOLDS_RULINGS.md`, all 108 lines): R1 (two combinations are
   independent when a data set differs on at least one side), R2 (the collaboration's own figure for the sum), R3 (a
   changing `w` at 5 sigma in each of two independent combinations, the lower of the collaboration's figure and a
   published re-analysis), R4 (the sum outside `60.6` to `62.1` meV at 5 sigma with the gaps held, in two independent
   combinations; set after every bound below was read: the first clause, "an upper bound below `60.6` meV in two
   combinations ends the join", was read as met under R1 and R2 at `59.2` and `56.5` meV and then rewritten),
   "One bet, not two" (lines 98-103), and "separates in one direction" (line 107).
2. **A changing `w` against `w = -1`, per combination** (`conformance/sources/SOURCES1.md:68-76`): DESI alone `1.7`
   and `1.9` sigma; with the CMB `3.1` and `2.7`; with the CMB and Pantheon+ `2.8` and `3.0`; with the CMB and Union3
   `3.8` and `3.5`; with the CMB and DESY5 or DES-Dovekie `4.2` and `3.2` (arXiv:2503.14738 and arXiv:2607.27410);
   the re-analysis arXiv:2508.10514 `1.1` to `2.3` (rulings, lines 36-38).
3. **DR2 centres.** With the CMB, `w0 = -0.54 +0.19/-0.21`, `wa = -1.39 +0.61/-0.50` (arXiv:2607.27410,
   `SOURCES1.md:78-79`). Four DR2 centres with errors in `conformance/omega/cosmos_two_portion.py:199-200`, their
   correlation assumed `-0.9` (`conformance/review_ledger/OMEGA.md`, row A4); a transcription not checked against the
   paper.
4. **The sum's 95 % bounds**, fixed dark energy, free down to zero: `64.2`, `56.5`, `59.2`, `65.4` meV, and `77.4`,
   `69.1` meV for other likelihoods; with dark energy free `166` and `128` meV (rulings, lines 22-34;
   `SOURCES1.md:61-64`). The floor from the measured gaps, `58.75` meV (`58.42` to `59.08`).
5. **Planck 2018** (`SOURCES1.md:57-59`; `conformance/unify/NU_WORDS_NOTE.md:37`): `Omega_Lambda = 0.6847 +- 0.0073`,
   the sum below `0.12` eV, `N_eff = 2.99 +- 0.17`. The sum's value is computed from the measured dark energy, so it is
   not independent of these.
6. **FRAME-JOIN-1 J2** (sealed before, met): the sum `61.36` meV below DR2 with the CMB's `64.2`; the inverted `101.26`
   above it.
7. **NU-GAPS-1 R3** (`conformance/omega/NU_GAPS1_STAKE.md:63-75`): with the forced fourth state at `3.602` meV the sum
   would be `64.972` meV against `64.2`, and the light-species count against Planck.
8. **COSMO-POINT-1** (`conformance/unify/COSMO_POINT1_RESULTS.md`, sealed before, FITS): the frame's point, `w = -1`
   and neutrinos `2.2404`, `8.96`, `50.17` meV, against DR2's 13 distances at `Dchi2 = 3.753`, `p = 0.153` on the
   graded covariance (`16.712`, `p = 2.35e-4`, on the survey's covariance alone); Planck 2018's point P `0.327`
   farther; the frame's neutrinos lower `chi2` by `0.640`.
9. **The two-portion amendment and base fits to DR2**: `TIERS.md:214-240` (DR2's shape `Dchi2 = -2.13` against a
   constant; the static portion takes the rent ledger from `3.8 / 2.7 / 1.5` to `0.4 / 0.4 / 0.3` standard errors;
   written after DR2 was read); `COSMOS_BASE.md` section 9 (readings A and B, `chi2` on DR2 `8.039`, `8.665`, the
   constant `10.603`); `COSMOS_TWO_PORTION.md` sections 1-3 and 8; `COSMOS_BOUND_FREE.md`; `COSMOS_CMB_CHANNEL.md` (an
   all-sky amplitude `0.96 +- 0.30`); the conditional bound near `0.03` on `1 + w`, UNREAD (`TIERS.md:242-246`).
10. **`PREDICTIONS.md:8-23`** (first `59df6240`, 2026-11-30): "Dark energy never changes ... `w = -1`" and a sum of
    `61.36` meV with masses printed as `2.24`, `8.94` and `50.18` meV (`:20`), named for DESI's third release, with
    no bars. Public since then.
11. **Sealed comparisons that missed and bear on the sum:** MASSES-1 S7 (the seesaw neutrino `0.667` meV, band `0.35`
    to `1.05`, against the frame's `2.2404`, which needs a Dirac Yukawa of `1.10` against the unified `0.60`);
    FRAME-CHECKS-1 A1 (the closed loop at the typed reader converged outside its window at sum `60.280` meV); CELL-1,
    one rule of seven missed. The band rows of FRAME-CHECKS-1 come from its section D, added after the plan, with no
    rule sealed before.
12. **Drafts 1, 2, 2B and 3 of this stake** and the three attacks on draft 3 (section 12), `CLEAN_PAPER.md` section 5
    on `docs/clean-paper`, and the steelman's forward evaluations (row 888: the band is "the spread of an engine run
    over tan beta, not a derivation"; row 657: what is proved for dark energy is "unit arithmetic and the de Sitter
    relation's algebra").
13. **DESI DR1:** no comparison of `w` or of the sum with DR1 was found in the scope above. DR1 full-shape `sigma8`
    and one bin of `f sigma8`, from memory, sit in `conformance/omega/cosmos_bound_free.py:251-252`; they bear on
    growth, not on `w` or the sum, and are out of this stake's scope.

What this stake can earn comes only from the reference release of section 4: data past DR2, posted after the freeze
commit. A DESI paper on DR2 data posted after the freeze goes into this list as seen and decides nothing.

## 3. What is fixed

| line | number | its uncertainty, from the derivation | freedom | where |
|---|---|---|---|---|
| W | `w = -1` for the fixed core at every redshift; the frame's point in the survey's parametrization `P0 = (w0, wa) = (-1, 0)` | today `1 + w` between `-9.3e-6` and `+3.6e-5` at the Landauer share (3a) | no parameter tuned to any data; held by hand in the chain, a derivation owed (3a) | `EndToEnd.lean:141-142`; `StraightLine.lean:1995-2002`; `COSMOS_TWO_PORTION.md:44-45, 194-197` |
| SUM | `61.37` meV: masses `2.2404`, `8.9616`, `50.17` meV (printed `2.24`, `8.94`, `50.18` in `PREDICTIONS.md:20`) | `+- 0.41` meV (one sigma), from the measured dark energy, given the link (3b) | given the link `m1 = rho_Lambda^(1/4)` (`Owed.m1_link`, campaign 118) and given that the rule's state at `(12 - 6 sqrt 3) m1` is not a light state (`Owed.weak_light`, 118); one measured number, the dark energy | `NuMember.lean:158-170`; `EndToEnd.lean:325-331, 473, 2278-2303` |
| SUM's kill range | `60.6` to `62.1` meV (FRAME-CHECKS-1: `60.593` to `62.115`) | the closed loop's spread over tan beta `48.9` to `55`, not a derivation (3b) | the research lead's bar, R4 | `FRAME_CHECKS1_RESULTS.md:41-48`; rulings, lines 88-91; `STEELMAN.md:919-924` |
| floor | `58.75` meV (`58.42` to `59.08`) | from the measured gaps | every theory with the measured gaps | rulings, lines 32-33 |
| ordering | normal | — | — | `NU_GAPS1_STAKE.md` (staked there, not here) |

**The point is frozen.** `w = -1` and the sum `61.37 +- 0.41` meV are fixed at the freeze and are not updated by the
release, though the release re-measures the dark energy the sum is computed from. The read prints the release's own
`rho_Lambda` and the sum it would imply, `27.392 rho_Lambda^(1/4)`, beside the read; that print decides nothing.

### 3a. The freedom of `w = -1`, settled by reading (flagged for the research lead)

The record says two things.

- **Derived.** `CLAUDE.md:122`, under "Derived, on the record": "dark energy (`w = -1`, the count of frames, and the
  cell at `4 sqrt(ln 2) / 3 = 1.110` Planck lengths, the step's one word counted whole, `ClosedGroup.lean` and
  `conformance/unify/CLOSED_GROUP.md`)". `STEELMAN.md:683`: "derived: `w = -1`, and dark energy as a count of frames".
- **By hand, its derivation owed.** `lean/CIRISHolon/EndToEnd.lean:141-142`, the fair table: "dark energy. Lean:
  `link_ground` (Step11: the cell's width, the horizon-heat identity, two portions), `cell_from_one_word`. By hand:
  `w = -1`, `3 / N^2`, `0.685`." `conformance/omega/FRAME_DERIVE1_RESULTS.md:49-53`, "What is still owed": "B: why the
  record's heat gravitates as a constant density, which is the frame's `w = -1` and is tested by the dark-energy
  surveys." `StraightLine.lean:1995-1996` (`lambda_cell_area`): "Taking the de Sitter relations as the definitions".
  No theorem under `lean/` concludes `w = -1`.

**The freedom the record supports:** no parameter of `w` is tuned to any data, and the value is held by hand in the
chain, a derivation owed (FRAME-DERIVE-1 B, campaign 142). Of the two words `CLAUDE.md` ("The maximal") allows for the
frame, "derived" and "a derivation owed", the record supports the second. What the record derives is the count
`Lambda x cell area = 3 / N^2` and the share `(n / N)^2`, from de Sitter relations that already hold `w = -1`. This
stake stakes `w = -1` as the frame's position and claims no derivation of it. **For the research lead:** `CLAUDE.md:122`
and `STEELMAN.md:683` call it derived, against `EndToEnd.lean:142`, `StraightLine.lean:1995` and
`FRAME_DERIVE1_RESULTS.md:52`. This stake edits neither. A second conflict, also the lead's: `STEELMAN.md:852-853`
lists "dark energy with `w = -1`" as "Shared, and so not tests of frames", while the rulings (line 107) say a changing
`w` "separates in one direction". This stake takes both as they stand: W-HIT is shared with a smooth universe holding
a constant and separates nothing; W-KILLED separates in one direction, because a smooth theory absorbs a changing `w`
and the frame does not.

**Its uncertainty.** `1 + w_eff(0) = f (1 + w_org(0))`, and at the largest Landauer share the record gives
`1 + w_org(0) = +0.340` (decaying ledger) or `-0.088` (stock held), so `1 + w(0)` lies between `-9.3e-6` and
`+3.6e-5`, a ceiling with a floor of zero, `1,527` times under the best `sigma(w0) = 0.055` on record
(`COSMOS_TWO_PORTION.md:194-197`; reviewed 2026-11-23). The step that keeps the organised portion from diluting is
marked "IMPORTED, not derived" there (`:190-192`). The share `f` is the Landauer share, `10^-4.0` to `10^-11.8` of dark
energy (`TIERS.md:219`; rulings, lines 8-9: "the organised portion of dark energy is `1e-4` to `1e-11.8` of the
whole"). That is where the task's `1e-4` comes from: a share, not a bound on `1 + w`. The step from that share to
`abs(1 + w) <= 1e-4` needs `abs(1 + w_org) <= 1`, which no record states; it is not staked. Draft 2's `0.537`
(`1 - 0.463` from the control row L3) is not on record and is not staked. **The share is an open ledger row:**
`conformance/review_ledger/OMEGA.md:1646`, row A6, OPEN, THE LEAD'S: "'3.6 dex' rests on the supernova quick-look;
geometry alone allows a share near `0.1`", which would give `1 + w` near `0.034`, the size of the unread conditional
bound near `0.03` (`TIERS.md:242-246`; `COSMOS_TWO_PORTION.md:42`, `10^-2.4`). This stake fixes the share at the
Landauer size. A later reading of A6, or of the `0.03` bound, made the frame's number, is a new stake and does not
reopen W-KILLED here. The organised portion's `wa` is not on record (campaign 142); this stake reads the frame's point
as `P0 = (-1, 0)`, and that is a condition of the stake.

### 3b. The sum's number and its band, settled by reading

- **NU-GAPS-1 removed the band** (`NU_GAPS1_STAKE.md:119-120`, "What the review changed", item 2): "The `m1` band
  (`1.63` to `2.81` meV), which had no source in the record and made R2 untestable, is removed; R2 is read at the
  identity value".
- **The rulings restored it** (`COSMOLOGY_THRESHOLDS_RULINGS.md:83-86`): "The band has a source, the closed loop across
  tan beta, in `FRAME_CHECKS1_RESULTS.md`, four days older than that stake." The bar was then fixed on it (lines
  88-91; `STEELMAN.md:919-924`), and the research lead approved the wording (lines 95-96).

**This stake takes both, in two roles.** The number is `61.37` meV at the identity value `m1 = 2.2404` meV, as
NU-GAPS-1's R2 and `NuMember.masses_at_m1` hold it; NU-GAPS-1's removal stands for that stake's R2, which reads gaps,
and no line here reads a gap. The kill range is the ruled band `60.6` to `62.1` meV, because the later ruling found
the band's source, corrected "no source" in so many words, and set R4 on it. The two are different quantities: the
band is the closed loop's spread over an unfixed tan beta (one tan beta is owed, campaign 136; its statement in
FRAME-CHECKS-1 carries no rule sealed before); the point puts the lightest equal to the measured dark-energy scale.
The rulings' line 11 gives the lightest as `1.66` to `2.82` meV at gaps `7.50e-5` and `2.509e-3 eV^2`;
FRAME-CHECKS-1 gives `1.63` to `2.81` meV. The stake uses the sum's range as ruled, `60.6` to `62.1`, which both
round to, and reads no lightest mass.

**The point's own uncertainty, given the link.** The sum is `(1 + 4 + 12 + 6 sqrt 3) m1 = 27.392 m1`
(`NuMember.lean:161-170`), and `m1 = rho_Lambda^(1/4)` with `ln rho_Lambda` measured to `0.0267`
(`COSMO_POINT1_RESULTS.md:26-27`), so one sigma on the sum is `61.37 x 0.0267 / 4 = 0.410` meV, `1.88` sigma of it to
`60.6` and `1.78` to `62.1`. **The point's `0.41` meV is not inside the ruled range, and the two are not combined:**
the range is the spread over tan beta; the `0.41` is the measured dark energy's. Read as Gaussian, the frame's own sum
lies outside `60.6` to `62.1` with probability `0.030 + 0.037 = 0.067`. That term enters the chances of SUM-KILLED,
SUM-LEANS-AWAY and JOINT3-EXCLUDED once the release's width falls toward the `0.41` meV scale (stake block). The range
is not widened. **For the research lead, beside R4:** whether the kill range should carry the point's `0.41` meV is
the lead's; this stake reads R4 as ruled.

**The sum's freedom: given that link.** That the lightest neutrino equals `rho_Lambda^(1/4)` is owed
(`EndToEnd.lean:326-328, 472-473`, `Owed.m1_link`, campaign 118). The identity value itself is, in NU-GAPS-1's words,
"a choice, stated here" (`NU_GAPS1_STAKE.md:29`). On record against it: the walk's own value is `1.61` meV
(`NU_GAPS1_STAKE.md:25-29`, not used), and MASSES-1 S7 missed (section 2, item 11). A second condition: the rule also
gives a state at `(12 - 6 sqrt 3) m1 = 3.602` meV (`NU_GAPS1_STAKE.md`, R3), which `NU_FOURTH_NOTE.md` reads as a
light state the weak force reads; that it is no light relic is owed (`EndToEnd.lean:136-137`, `Owed.weak_light`, 118).
As a light relic the sum would be `64.972` meV; this stake does not stake that case. Line SUM is the three-state sum,
given both owed conditions.

## 4. The read

- **Reference release (1 per stake).** DESI's first cosmology paper, or set posted the same day, (a) whose BAO sample
  goes past DR2 (DR3 or later: distances from data beyond DR2's), (b) whose arXiv identifier is first posted after
  the freeze commit, by the listing's version history, and (c) that reports the significance of a changing `w`
  against `w = -1` in 2 or more combinations and a fit of the sum with fixed dark energy. The first posted version
  counts; later revisions do not reopen it. A DESI paper on DR2 data posted after the freeze (a DR2 full-shape
  analysis, or DR2 with a new supernova or CMB set) is printed beside the read and decides nothing.
- **The read window.** Material the collaboration posts for the reference release (chains, likelihood code, tables) and
  re-analyses of it count when posted within [WINDOW, the research lead's, section 11] of the reference release's
  first posting. At the window's close each line is read on what is posted; a line whose chains or likelihood are not
  posted by then reads NOT-READ for that combination, and that is said. Until the window closes, every answer is
  printed as provisional.
- **Combinations (R1).** C1 DESI with the CMB; C2 to C4 the same with each supernova set the release publishes. A pair
  is independent under R1 when a data set differs on at least one side; for every pair counted, the read prints what
  the pair shares. R1 counts C1 and C2 as independent although they share DESI and the CMB; that conflict with
  M-LEGS-SHARE-A-FOOT is the research lead's to rule before the freeze (section 11, item 4), and the stake counts by
  the ruling given then.
- **W's figure (R3).** For W-KILLED: the lower of the collaboration's figure and the lowest published re-analysis of
  the same release posted within the read window.
- **The readers, named (M-READER-LEFT-OUT).** Each line in each combination is read on its own fit, and every such
  reader is fresh: no fit carries state into another. Within a combination the readers share the data sets, the
  collaboration's likelihood code and its CMB likelihood; they differ in their free parameters and priors:

  | line | fit | free | prior on `w` | sum |
  |---|---|---|---|---|
  | W | the release's `(w0, wa)` fit | `w0`, `wa` and the standard ones | the release's | the release's stated setting, printed with the read |
  | SUM | fixed `w = -1` | the sum and the standard ones | `w = -1` | gaps held, normal ordering, `>= 58.75` meV |
  | FLOOR | fixed `w = -1` | the sum and the standard ones | `w = -1` | free down to `0` |
  | JOINT | the W fit and the SUM fit, two fresh readers read side by side | as W and SUM | as W and SUM | as W and SUM |
  | JOINT3 | one fit | `w0`, `wa`, the sum and the standard ones | the release's | gaps held |

  Parameters the frame does not fix here (`Omega_m`, `H0`, `omega_b` and the rest) stay free and profiled, as the
  release fits them. **W's setting on the other half of the pair.** Line W reads `w` given the sum as the release's
  `(w0, wa)` fit sets it. DESI's DR2 baseline `(w0, wa)` fits hold the sum fixed, near `0.06` eV in one massive state
  (outside knowledge, not checked here; G3 reads the setting from the release itself). W prints that setting, and
  `Pc` and the release's covariance must come from fits with the same sum setting (G3 refuses a mismatch). **What the
  readers drop, printed with the read:** the frame's own perturbations (58), a fourth light state (3b), any prior
  weight below `58.75` meV (SUM, JOINT3), W's sum setting where it is not the frame's three states at `61.37` meV,
  and the covariance of `w` with the sum, dropped by W, SUM, FLOOR and JOINT; only JOINT3 reads the pair on one
  reader and keeps it.
- **The sum's convention (R4).** SUM and JOINT's sum side read the fixed-`w` fit with the measured gaps held. FLOOR
  reads the fixed-`w` 95 % bound with the sum free down to zero; it is reported and moves nothing, because the
  rulings name that bound as testing nothing the frame says (lines 75-81).
- **Profile reads, one estimator.** Where a line needs a point's `Dchi2`, it is the profile `-2 ln L` at that point
  relative to its minimum, taken from the release's chains: the minimum of the chains' likelihood `chi2` column (or,
  where only a likelihood code is published, that code evaluated on the release's chain samples) over the samples
  within `h` of the point, minus the minimum over all samples, with `h = sigma_p / 10` and `sigma_p` the chains'
  standard deviation in the line's parameter. Its error bound (G5) is printed with each `Dchi2`; a line compares a
  `Dchi2` with a bar only where the whole interval `Dchi2 +- bound` lies on one side, and otherwise reads NOT-READ for
  that combination, printed. Where the release publishes neither chains nor a likelihood for a fit within the read
  window, that line reads NOT-READ for that combination, and that is said.
- **`sigma(sum)`.** Half the width of the profile interval of the gaps-held fit where `Dchi2 <= 1`; where that
  interval reaches the prior edge `58.75` meV, the distance from the profile's minimum to the interval's upper end.
  The centre is the profile's minimum.

**Line W's metric.** For combination `c`, `P0 = (-1, 0)` and `Pc` = the centre of the latest collaboration fit before
the freeze for the same combination and the same sum setting (arXiv:2607.27410v3 where it gives one, else
arXiv:2503.14738); with the CMB, `(-0.54, -1.39)` (`SOURCES1.md:78-79`); the others are copied before the freeze
(section 11, item 5). `Pc` is a number published before this stake, not taken from the release it grades. A
combination for which no `Pc` was published before the freeze reads W and JOINT NOT-READ there, and that is said. In
the release's own `(w0, wa)` covariance for `c`, with `R_c` the release's centre:

- `D_c` = the Mahalanobis distance between `P0` and `Pc`; `d0` between `R_c` and `P0`; `dc` between `R_c` and `Pc`.
- `side_c = GOES` when `d0 < D_c / 2` and the release's own changing-`w` significance in `c` is under 5 sigma (R3's
  figure; the second condition is the rulings' "no 5 sigma for a changing `w`", kept in its own words).
  `side_c = STAYS` when `dc < D_c / 2`. `side_c = ELSEWHERE` otherwise, which includes a centre on the far side of
  `P0` from `Pc`, and an exact tie (`d0` or `dc` equal to `D_c / 2` within G5's bound).
- The two discs of radius `D_c / 2` do not overlap (triangle inequality), so exactly one value holds. On the line
  through `P0` and `Pc` their edges meet at the midpoint, where the two fixed points are equally likely under the
  release's covariance. `D_c >= 5` means the release can separate the two points at the ruled 5 sigma: the 5 is R3's,
  held to both clauses by R4 (rulings, lines 94-96). If `Pc = P0`, `D_c = 0` and the combination is refused.

**Line SUM's precision bar.** SUM-KILLED needs the whole range `60.6` to `62.1` at 5 sigma. The release could have
killed the frame's sum, had the truth been the floor `58.75`, only if the near edge stood 5 sigma from it:
`sigma(sum) <= (60.6 - 58.75) / 5 = 0.370` meV. This is the stake's construction from ruled numbers (R4's range and
5 sigma; the floor of rulings lines 32-33), not a ruling, and is named for the independent reader to check. At the bar,
`60.6 - 2.5 x 0.370 = 59.675` meV is the midpoint of the floor and the near edge, the same construction as W's discs.
Today's width is near `29` meV (rulings, lines 77-78; `61.37` and `58.75` stand `0.09` sigma apart), `78` times too
coarse. The record holds no forecast of the next width (`COSMOS_BASE.md:248`, "by how much is not on the record").

Chi-square bars for `k` freed parameters at the ruled 5 sigma (two-sided tail `5.733e-7`): `Dchi2 = 25.00` (`k = 1`),
`28.74` (`k = 2`), `31.81` (`k = 3`).

## 5. Rules, exactly one answer per line (the first that applies)

**Line W.**

- **W-NOT-READ.** No reference release, or gate G1, G2, G3 or G4 red. (A red G5 or G6 makes W-LEANS-AWAY,
  W-ELSEWHERE and W-HIT unreadable, so W reads W-KILLED where it applies and W-NOT-READ otherwise.)
- **W-KILLED.** A changing `w` at 5 sigma or more in each of 2 independent combinations, by R3's figure. Ends the
  frame's dark energy as written (`STEELMAN.md:929-932`).
- **W-LEANS-AWAY.** In 1 or more combinations with `D_c >= 5`, `side_c = STAYS`. A miss short of a kill.
- **W-ELSEWHERE.** In 1 or more combinations with `D_c >= 5`, `side_c = ELSEWHERE`. The release is near neither point
  there; reported, a hit not earned, earns nothing; each `d0`, `dc` and the release's significance printed.
- **W-HIT.** In 2 or more independent combinations `D_c >= 5` and `side_c = GOES` (and, by order, no combination with
  `D_c >= 5` reads STAYS or ELSEWHERE). A test that could have failed did not; it is shared with a smooth universe
  holding a constant (3a).
- **W-NOT-SEPARATED.** Anything else: fewer than 2 independent combinations reach `D_c >= 5`. Reported, earns
  nothing; each `D_c` and `side_c` printed.

**Line SUM** (gaps held, fixed `w`).

- **SUM-NOT-READ.** No reference release, no gaps-held fit with chains or likelihood in 2 or more combinations within
  the read window, or gate G1 to G6 red.
- **SUM-KILLED.** In each of 2 independent combinations every point of `60.6` to `62.1` meV stands at
  `Dchi2 >= 25.00` (R4). Ends the join (`STEELMAN.md:919-922`).
- **SUM-LEANS-AWAY.** In 1 or more combinations with `sigma(sum) <= 0.370` meV, the centre lies more than
  `2.5 sigma(sum)` outside `60.6` to `62.1` meV (below `60.6 - 2.5 sigma(sum)` or above `62.1 + 2.5 sigma(sum)`).
  A miss short of a kill.
- **SUM-HIT.** In each of 2 or more independent combinations, `sigma(sum) <= 0.370` meV, the centre within
  `2.5 sigma(sum)` of `60.6` to `62.1` meV, and some point of `60.6` to `62.1` at `Dchi2 < 25.00`.
- **SUM-CONSISTENT.** Anything else (0 kills, 0 leans, 0 hits). Reported, earns nothing.

**Line FLOOR** (reported; moves nothing): FLOOR-NOT-READ with no free-to-zero fixed-`w` 95 % bound in 1 or more
combinations; FLOOR-PRESSED when that bound is below `58.75` meV in 2 or more independent combinations (it presses
every theory with the measured gaps alike, R4); FLOOR-CLEAR otherwise.

**Line JOINT** (the pair, per combination: M-LONE-READ-FOR-A-JOINT). The record's one bet (rulings, lines 101-103):
"the pull toward a sum below the floor and the hint of a changing `w` are the same excess in the same data, and with
`w = -1` both go. The frame's reading of the next release is a sum returning to `61` meV in a fixed-dark-energy fit
and no 5 sigma for a changing `w`." JOINT reads that sentence per combination, at the ruled separation on both sides.
A combination `c` is read in JOINT only where **both** sides are separated: `D_c >= 5` (W's metric, with a `Pc`) and
`sigma(sum) <= 0.370` meV in the gaps-held fit. There:

- `w` side: `side_c` as defined in section 4 (GOES, STAYS, ELSEWHERE).
- sum side: GOES when the gaps-held centre lies within `2.5 sigma(sum)` of `60.6` to `62.1` ("returning to `61`");
  STAYS when it lies below `60.6 - 2.5 sigma(sum)`, on the floor's side of the midpoint (the pull toward the floor);
  ELSEWHERE when it lies above `62.1 + 2.5 sigma(sum)`.

**The two changes from the rulings' words, each explained.** (i) "A sum returning to `61` meV in a fixed-dark-energy
fit" is read as the gaps-held fixed-`w` fit with its centre in the ruled range's `2.5 sigma` neighbourhood at
`sigma(sum) <= 0.370`, not as a free-to-zero 95 % bound at or above a number: the rulings themselves call the 95 %
bound a fault, "It took a 95 % bound as a measurement" (lines 80-81), at a width where `61.37` and `58.75` stand
`0.09` sigma apart (lines 77-79); `61` is read as the ruled range (lines 8-9, 88-91); the precision condition is the
one at which the floor and the range separate at the ruled 5. (ii) "No 5 sigma for a changing `w`" is kept word for
word as a condition of GOES, with `D_c >= 5` and the disc added, because "no 5 sigma" alone is met by a release that
measures nothing (M-CONTROL-CANNOT-FAIL, M-BAR-FROM-THE-READ). Both changes are flagged to the research lead (section
11, item 3).

- **JOINT-NOT-READ.** 0 combinations read (both sides separated, a `Pc`, gates G1 to G6 green). Expected for the
  next release, since today's width is `78` times the sum side's bar; then the pair is not read as one bet in any
  combination, and that is printed with the result.
- **JOINT-BOTH-STAY.** Both sides STAY in 1 or more combinations read. The record's one excess, both halves, at the
  ruled separation: a miss of the frame's reading of the pair, short of a kill.
- **JOINT-SPLIT.** One side GOES and the other STAYS in 1 or more combinations read. The two halves do not move as one
  excess there, against the record's one-bet premise; it moves neither W nor SUM, and goes to the research lead as
  evidence against the one-bet reading.
- **JOINT-BOTH-GO.** Both sides GO in every combination read (1 or more). The frame's reading of the pair. It earns
  standing only where W-HIT and SUM-HIT also fire.
- **JOINT-OTHER.** Anything else (a side reads ELSEWHERE in some combination read). Reported, earns nothing.

**Line JOINT3** (the pair as one point of a three-parameter fit, the one line that reads the pair on one reader). The
frame's set is the segment `S = {w0 = -1, wa = 0, sum in [60.6, 62.1] meV}`, read in the release's fit with `w0`,
`wa` and the sum free together, gaps held, as the smallest `Dchi2` over `S` with `k = 3`. `k = 3` treats `S` as a
point; a minimum over a segment is calibrated between `k = 2` (`28.74`) and `k = 3` (`31.81`), and the stake takes
the end that excludes less, `31.81`.

- **JOINT3-NOT-READ.** 0 combinations publish such a fit with chains or likelihood within the read window, or a gate
  red. Then nobody has measured the pair together in this release; that is printed with the result, and JOINT (two
  fresh conditional reads) is no substitute.
- **JOINT3-EXCLUDED.** The smallest `Dchi2` over `S` is `>= 31.81` in each of 2 independent combinations. The
  position excluded as one point. Whether it ends the frame where W-KILLED and SUM-KILLED do not is owed to the
  research lead before the freeze (section 11); until ruled it is reported and ends nothing by itself.
- **JOINT3-ALLOWED.** Anything else (under `31.81` in 1 or more of every independent pair). Reported, earns nothing.

## 6. Gates, each with a planted fault it must convict

Each plant is nonzero in the sector its gate reads, named in the last column. A gate FAILS (reads red) if its check
is not met or its plant is not convicted. G1 to G4 red: no line is read. G5 or G6 red: the lines that use `D_c`,
sides or profile `Dchi2` (W-LEANS-AWAY, W-ELSEWHERE, W-HIT, SUM, JOINT, JOINT3) read NOT-READ; W-KILLED, which reads
R3's published figure, and FLOOR, which reads a published bound, are still read.

| gate | criterion | planted fault | the plant is nonzero in |
|---|---|---|---|
| G1 release | the arXiv identifier's first version, from the arXiv listing's version history (not from any date on the copy), is after the freeze commit's date; the identifier is not on the list of DESI identifiers posted before the freeze (section 2 and item 7 of section 11); the paper's BAO sample is DR3 or later, read from its data section | (a) arXiv:2607.27410v3 with a new date written on it: refused by its identifier; (b) a DESI paper on DR2 data with a post-freeze identifier (synthetic listing entry): refused by its data release | (a) the identifier; (b) the data-release field |
| G2 independence | each pair counted under R1 differs in 1 or more data sets on one side; what it shares is printed | the release's own combination list with one pair's data-set list duplicated into the other: must be refused | the data-set list |
| G3 convention | W against `w = -1` as stated, at a sum setting read from the release and equal to `Pc`'s; SUM and JOINT's sum side with the gaps held; FLOOR free down to `0` | (a) a free-to-zero bound offered as gaps-held: refused; (b) a significance quoted under a `(w0, wa)` prior range other than the release's stated one: refused; (c) a `Pc` from a fit with the sum free offered against a release fit with the sum fixed: refused | (a) the sum prior's lower edge, `0` against `58.75` meV; (b) the `(w0, wa)` prior range; (c) the sum setting field |
| G4 transcription | every number, `Pc` and covariance copied twice by two readers, equal to the last printed digit (EXACT) | one reader's copy with 1 digit changed: must disagree | the changed digit |
| G5 metric | `de_nu1_read.mjs`: (i) `Pc = P0` gives `D_c = 0` and the combination refused; (ii) a release centre at `P0` with `Pc` at C1's value gives `GOES`; (iii) a centre 1 sigma from `P0` in `w0` with 0 correlation gives `d0 = 1` within the arithmetic bound; (iv) a tie `d0 = D_c / 2` reads ELSEWHERE; (v) `Dchi2` at `S` on a synthetic chain in `(w0, wa, sum)` of known Gaussian likelihood, its `chi2` column exact, within the estimator bound | (a) the correlation's sign flipped on C1's offset `Pc - P0 = (+0.46, -1.39)`, `sigma(w0) = 0.20`, `sigma(wa) = 0.55`, `rho = -0.9`: `D_c = 2.528` must change (to `10.795` at `+0.9`); (b) a chain whose sum prior is cut at `0`: refused as not gaps-held | (a) the off-diagonal covariance, on an offset in both axes; (b) the sum prior below `58.75` meV |
| G6 second instrument | a second program written separately (a different author), taking its numbers from its own transcription of the published tables and chains, not from `de_nu1_numbers.tsv`, and using the same estimator, gives every `D_c`, side and `Dchi2` within the arithmetic bound | (a) a covariance with rows swapped in one program's input: the two must disagree; (b) one program reading `rho` with the wrong sign in its code: the other must catch it | (a) the swapped rows; (b) the off-diagonal term in the code |

**The bounds, derived.** Arithmetic: a Cholesky solve of an `n x n` covariance in double precision has relative
forward error at most `kappa gamma_(3n+1)`, `gamma_m = m eps / (1 - m eps)`, `eps = 2^-52 = 2.22e-16`, `kappa` the
covariance's condition number (Higham, *Accuracy and Stability of Numerical Algorithms*, Theorem 10.4 with the usual
condition-number step); for `n <= 3` and `abs(rho) <= 0.99`, at most `199 x 10 x 2.22e-16 = 4.4e-13`. The instrument
prints `kappa` and the bound for each covariance. G6 compares two programs applying the same estimator to the same
EXACT-equal inputs, so the arithmetic bound applies to `D_c` and sides, and to each `Dchi2` as a difference of two
chain values, `2 eps` times their magnitude. Estimator (G5 (v) and every chain read): for a Gaussian profile
`((x - mu) / sigma)^2`, a bin of half-width `h` shifts the minimum by at most `(2 abs(x - mu) h + h^2) / sigma^2`;
the minimum over `n_bin` samples of the excess over the profile (chi-square with `d` degrees of freedom, `d` the
parameters not on the line) exceeds `t` with probability `(1 - F_d(t))^(n_bin)`, and the stake sets that probability
at the ruled 5 sigma tail `5.733e-7`, solving for `t` (for `d = 2`, `t = 28.74 / n_bin`); the same for the global
minimum over all samples with all parameters. The bound is the sum of these terms, computed and printed by the
instrument before each comparison.

G5 also prints its distance of `P0` from the DESI-with-CMB centre of arXiv:2607.27410 beside the collaboration's
quoted `2.7` sigma; the difference is the Gaussian approximation's regime (M-REGIME) and is printed, not gated. The
record's `-0.9` correlation for that centre is assumed (`OMEGA.md` row A4); the print uses the copied covariance of
section 11, item 5.

## 7. What would kill it

W-KILLED, SUM-KILLED, or an established inverted ordering (NU-GAPS-1's branch, not read here). W-KILLED ends the
frame's dark energy as written (`STEELMAN.md:929-932`); SUM-KILLED ends the join (`STEELMAN.md:919-922`). The kill is
not dissolved by the organised portion: at the Landauer share it moves `w` by at most `3.6e-5`, and this stake fixes
that share (3a; ledger row A6 stays the lead's and does not reopen the kill). If the unread conditional bound near
`0.03` (`TIERS.md:242-246`) were made the frame's number, the kill's region would change and the research lead would
need a new stake. W-LEANS-AWAY, SUM-LEANS-AWAY and JOINT-BOTH-STAY are misses short of a kill; JOINT-SPLIT goes to the
lead as evidence against the one-bet reading; JOINT3-EXCLUDED waits on the lead's ruling.

## 8. What the Lean spine settles, and what it does not (M-SPINE-UNREAD)

All in the checked tree (imported by `lean/CIRISHolon.lean`); not built here; taken as generated, not re-checked.

| theorem | file:line | hypotheses | concludes |
|---|---|---|---|
| `NuMember.masses_at_m1` | `NuMember.lean:161-170` | none; `m1` is the definition `2.2404` (`:158`) | `61.36 < m1 + 4 m1 + (12 + 6 sqrt 3) m1 < 61.38` (arithmetic) |
| `EndToEnd.neutrino_gaps` | `EndToEnd.lean:991-1002` | `Measured`, `Owed` (`m1_link`) | the rule's masses at three patterns and the gap ratio; which neutrino takes which pattern is owed (`weak_light`) |
| `EndToEnd.end_to_end`, last clauses | `EndToEnd.lean:2243, 2278-2303` | `Ruled`, `Measured` (`rhoQ = 2.2404`, `:331`), `EngineRead`, `Owed` (`m1_link`, `:473`) | the sum bounds for `o.m1` |
| `StraightLine.lambda_cell_area` | `StraightLine.lean:1999-2002` | the de Sitter relations as definitions (`:1995-1998`) | `Lambda l^2 = 3 / N^2`, `Omega_Lambda = (n / N)^2` |

The read constructs none of these hypotheses: `Owed.m1_link` and `weak_light` stay hypotheses the release does not
build, and the de Sitter relations stay definitions. So the stake tests nothing the spine has proved: the sum's
arithmetic is settled and is not a test; what the release tests is the position `w = -1` and, through the sum, the
owed link.

## 9. LESSONS REGISTERED

| misfit | the lesson | how this plan would have repeated it | what in this stake stops it |
|---|---|---|---|
| M-LONE-READ-FOR-A-JOINT | find what only a set holds by reading the set | draft 1 read W and SUM alone; draft 3's JOINT read a midpoint side and a 95 % bound with no separation, and recast the rulings' one-bet sentence without saying so; draft 3's W left its setting on the sum unnamed | JOINT reads the rulings' sentence (quoted beside it) per combination, only where both sides separate at the ruled 5, each change from the rulings' words explained and flagged; JOINT3 reads the pair as one point on one reader, correlation kept; W names and prints its sum setting and requires `Pc` at the same setting (G3). RelationalEndToEnd's no-gos (`frame_boundary_schedule_one_class`, `stationary_mixing_requires_distinct_reductions`, `rank_one_no_CP`, `heavyDoublet_comm_det`) concern one-body read schedules and CP; this plan searches no schedule space, it reads published fits, so none refuses it |
| M-READER-LEFT-OUT | name the reader, kept or fresh, and what it drops | draft 3 said "one reader kept for every line" within a combination, though each line is a different fit | section 4's table: every line on its own fresh fit, what is shared (data, likelihood code, CMB likelihood) and what differs (free parameters, priors, sum setting) named; the drops printed, the `w`-sum covariance among them for W, SUM, FLOOR and JOINT. In the derivation the rule's masses are read on the kept reader (`ReadStack.lean`, `kept_three_thirds` against `fresh_three_thirds`; KEPT-READ-1, HOP-READ-1); which row the weak read gives each neutrino is owed (118), and the sum is staked given it |
| M-JOINT-NOT-MEASURED | measure what the readers hold together | the combinations treated as separate witnesses whose joint nobody asked; JOINT taken as the pair's joint | JOINT3 is the only read of the pair on one reader; if it is NOT-READ the pair's joint is not measured by this read, printed with the result. The joint across combinations is measured by nobody (they share DESI and most share the CMB): said here, printed at the read, and in not-claimed. Two transcribers (G4) and two instruments (G6), not three, suffice: the transcription is compared EXACT, so two disagreeing copies convict, and two agreeing copies of a deterministic read leave no joint between them to miss; G6's program transcribes for itself, so it does not share G4's file |
| M-BAR-FROM-THE-READ | no bar read off the data it grades | drafts 1 and 2 used a chosen 3 sigma for a hit; draft 3's JOINT used a 95 % bound and an unseparated side; draft 3's tolerances were chosen | every bar: the ruled 5 (R3, R4), `k` from the number of freed parameters (`k = 3` for JOINT3 named as the end of `[2, 3]` that excludes less), the discs from the midpoint of two fixed points, `Pc` published before, `0.370` the stake's construction from the ruled range and floor (named); every tolerance derived (section 6, "The bounds, derived") |
| M-RETRODICTION-AS-PREDICTION | a fit after the data is not a prediction | counting DR2, COSMO-POINT-1 or FRAME-JOIN-1 J2 for the stake; draft 3 admitted a post-freeze DR2 paper as the reference | section 2 lists every comparison as seen; only a release with data past DR2, first posted after the freeze, earns (G1, which refuses a post-freeze DR2 paper) |
| M-KILL-DISSOLVED | an added portion must not absorb the kill | the organised portion absorbing a changing `w` after the release | section 7: shift at most `3.6e-5` at the Landauer share, fixed here; ledger row A6 and the `0.03` bound named and kept out |
| M-SOLVED-THEN-PREDICTED | a number computed from a measured one is not free of it | calling the sum a prediction with no measured number; letting the point move with the release's dark energy | "given the link", with the one measured number, the dark energy, named (3b); the point frozen and the release's implied sum printed, deciding nothing (3) |
| M-SCREEN-SCOPE-UNSTATED | a search that found nothing states its scope | "no DR1 comparison", "not on the record" stated bare | section 2's scope; section 11 item 7 names its sources when made |
| M-CONTROL-CANNOT-FAIL | every line has a way to miss | draft 1's W had no miss short of the kill; draft 3's SUM had none; draft 3's W-HIT fired on a centre far from `P0` on the side away from `Pc`; draft 3's G1 and G5 plants could not convict | W-LEANS-AWAY, W-ELSEWHERE (a hit not earned), SUM-LEANS-AWAY, JOINT-BOTH-STAY; GOES a disc and under 5 sigma; G1 reads the identifier from the listing; G5's sign plant on an offset in both axes; each gate's FAILS condition in section 6 |
| M-LEGS-SHARE-A-FOOT | legs that share data are not independent | R1 counts pairs sharing DESI and the CMB as independent | not stopped by this stake; G2 prints what each pair shares; the research lead's ruling on R1 against this misfit is owed before the freeze (section 11, item 4), and the stake then counts either by R1 or crediting only legs whose data are disjoint |
| M-FIRST-HIT-TAKEN | check a number at its source before using it | taking the task's `1e-4` as a bound on `1 + w` | 3a: the record's `1e-4` is the organised share (rulings 8-9, `TIERS.md:219`); the record's `w` shift is `-9.3e-6` to `+3.6e-5`; `abs(1 + w) <= 1e-4` and `0.537` not staked |
| M-REGIME | a constant carries its regime | the `w` shift quoted without its share | 3a names the Landauer share, the IMPORTED step and open row A6; G5 prints the Gaussian regime |
| M-SPINE-UNREAD | read the spine before staking | testing the sum's arithmetic | section 8 |
| M-PLANT-OBS | a plant fires on the carrier of record | plants on synthetic numbers only | G2 and G4 plants act on the release's own combination list and transcribed numbers; G1 plant (a) on a real arXiv identifier; G1 (b), G5 (v) and G3 (c) are synthetic, and G5's synthetic chain is paired with the CMB-centre print |
| M-PLANT-SECTOR | a plant is nonzero in the sector it acts on | a plant that changes nothing a gate reads (draft 3's G5 sign plant on a one-axis offset with zero correlation) | section 6's last column, each plant's sector named |

Considered and judged not to apply: M-LOOP-BLIND (the "closed loop" here is the engine's leptogenesis loop, no loop-class
marginal is staked); M-COND-PROBE (no operator is applied; the read inside the survey's fit is a reading, not a
dynamics); M-BARE-CHARGE (no charge is read); M-VOLUME-SCALE and M-HOMOG (no grid or field); M-DEVICE-CLASS (no
kernel; arithmetic only).

## 10. What it does not claim

That `w = -1` is derived on the walk (owed, FRAME-DERIVE-1 B, campaign 142); that `abs(1 + w) <= 1e-4` (the record's
`1e-4` is a share); that the lightest neutrino equals the dark-energy scale (owed, 118); that the rule's fourth state is
no light relic (owed, 118); that tan beta is fixed (owed, 136); that the frame's `0.41` meV lies inside the kill range
(it does not, with probability `0.067`); the frame's own perturbations (58); the organised portion's `w(z)` or `wa`
(142); the joint of the combinations (measured by nobody); the joint of `w` and the sum in this release unless JOINT3
is read; that W and SUM, each on its own fresh fit, read anything but the halves of the bet; any chance of W-HIT,
SUM-HIT or JOINT-BOTH-GO before the freeze (no forecast of the release's covariance or width is on record); that R1's
counting is independence in the misfit's sense; that a hit favours the frame over a constant `w` in a smooth universe.
A hit earns only that a test that could fail did not. If frozen, this stake leaves `COSMOS_BASE.md` section 9 and
`COSMOS_TWO_PORTION.md` section 8 unfrozen; whether it answers ledger row A5b (`conformance/review_ledger/OMEGA.md:1645`)
is the research lead's.

## 11. Owed before a freeze (the first four are the research lead's)

1. The read window [WINDOW], for R3's re-analyses and for chains, likelihoods and tables posted after the reference
   release.
2. Whether JOINT3-EXCLUDED ends the frame.
3. The wording of `w = -1`'s freedom: `CLAUDE.md:122` and `STEELMAN.md:683` ("derived") against `EndToEnd.lean:142` and
   `FRAME_DERIVE1_RESULTS.md:52` ("by hand", "owed"); this stake takes the second. And `STEELMAN.md:852` against
   rulings line 107. And JOINT's two changes from the rulings' words at lines 102-103 (section 5). And whether R4's
   range should carry the point's `0.41` meV (3b). And ledger row A6, which this stake fixes at the Landauer share (3a).
4. R1 against M-LEGS-SHARE-A-FOOT.
5. Each `Pc`, its covariance and its sum setting per combination, copied with table and line from arXiv:2607.27410v3
   (else arXiv:2503.14738) by two readers into `conformance/omega/de_nu1_numbers.tsv`; the copy in
   `cosmos_two_portion.py:199-200` is checked against it, not used.
6. `conformance/omega/de_nu1_read.mjs` (G5) and the second program (G6), written and committed, their plants convicted.
7. A check, by title and date only, that no DESI cosmology release with data past DR2 was posted before the freeze
   commit, and the list of DESI identifiers posted before the freeze for G1, naming the listings searched; a DR3 paper
   found posted before the freeze goes into section 2 and the reference becomes the next data release past it.
8. The independent read of this text on a different model, then `Audit/prereg_audit.py`.

## 12. Reviews and the mend

**Draft 3's three reviews** (by its writer, 2026-12-19, on drafts 2 and 2B): the bars (2B's metric replaced draft 2's
3 sigma; SUM-HIT on the range at `0.370`; the `w` shift from the record); the relational misfits (JOINT and JOINT3);
the procedure (the seen list merged; G6 added).

**Draft 4's mend** answers three attacks on draft 3 by two readers who had not seen the plan (2026-12-19). Each hole,
and what changed:

1. GOES was a half-plane; W-HIT fired on a centre far from `P0`, W-KILLED and JOINT-BOTH-GO could hold together:
   GOES is now the disc `d0 < D_c / 2` and the release's significance under 5 sigma; W-ELSEWHERE added (section 4,
   section 5).
2. A post-freeze DR2 paper qualified as the reference: the reference needs data past DR2; G1 reads the identifier
   and the data release; its plants are an old identifier with a new date and a post-freeze DR2 paper.
3. SUM-KILLED's chance left out the point's `0.41` meV: chances are now marginal over it, `0.067` in the limit; the
   range is not widened; flagged beside R4 (3b).
4. G5's sign plant could not convict: moved to C1's two-axis offset with `rho = -0.9`, `D_c = 2.528` against
   `10.795`.
5. G5's first check mixed two centres: split into (i) `Pc = P0` refused and (ii) a release centre at `P0` reads GOES;
   a tie reads ELSEWHERE.
6. JOINT fired on noise and called it a miss: JOINT reads a combination only where both sides separate at the ruled
   5; the sum side is the gaps-held fit at `sigma(sum) <= 0.370`, not the 95 % bound; each JOINT answer now has a
   chance; JOINT-OTHER added; expected JOINT-NOT-READ for the next release.
7. JOINT was not the rulings' sentence: the sentence is quoted beside JOINT and each change from it explained and
   flagged (section 5, section 11 item 3).
8. "One reader kept for every line" was false; W's sum setting was unnamed: section 4's reader table, every fit
   fresh; W's sum setting printed and matched to `Pc`'s (G3 (c)); the `w`-sum covariance added to the drops.
9. Undefined branches: a combination with no `Pc` reads W and JOINT NOT-READ; the read window covers chains posted
   later.
10. Underived tolerances and ambiguous SUM-HIT: tolerances derived (section 6); SUM-HIT per combination with "some
    point of the range at `Dchi2 < 25.00`"; `sigma(sum)` defined; one profile estimator fixed for both programs; a
    red G5 or G6 blocks only the lines it serves.
11. W-KILLED's chance used the one-sided tail: `5.7e-7`, two-sided, named; the task's `1e-4` traced to the share
    (rulings 8-9, `TIERS.md:219`).
12. G1's, G3's and G6's plants: G1 by identifier; G3's sectors named, plant (c) added; G6 plant (b) in the code.
13. Whether the point moves with the release: frozen, the release's implied sum printed and deciding nothing.
14. SUM had no miss short of the kill: SUM-LEANS-AWAY added, and SUM-HIT needs the centre near the range.
15. M-LEGS-SHARE-A-FOOT's row claimed a stop: it now says not stopped, the ruling owed.
16. JOINT3 expected NOT-READ: its chance given with its reason; its NOT-READ says the pair's joint is not measured;
    `k = 3` named as the end that excludes less.
17. Two transcribers and two instruments: the reason two suffice given; G6 transcribes for itself.
18. M-PLANT-OBS row: G2's plant built from the release's own list; the synthetic plants named.
19. Ledger row A6, open: named in 3a and section 7; the share fixed at the Landauer size.
20. Small facts: "a choice" quoted; `PREDICTIONS.md`'s masses as printed; the DR1 `sigma8` lines added as seen; the
    cited lines re-checked at `origin/main` `89e43059`.

misfits: M-LONE-READ-FOR-A-JOINT, M-READER-LEFT-OUT, M-JOINT-NOT-MEASURED, M-BAR-FROM-THE-READ,
M-RETRODICTION-AS-PREDICTION, M-KILL-DISSOLVED, M-SOLVED-THEN-PREDICTED, M-SCREEN-SCOPE-UNSTATED,
M-CONTROL-CANNOT-FAIL, M-LEGS-SHARE-A-FOOT, M-FIRST-HIT-TAKEN, M-REGIME, M-SPINE-UNREAD, M-PLANT-OBS, M-PLANT-SECTOR
(each answered in section 9); M-LOOP-BLIND, M-COND-PROBE, M-BARE-CHARGE (contacted by word only, section 9).

witness: `masses_at_m1` (`NuMember.lean:161`, the sum's arithmetic at `m1 = 2.2404`).
witness: `neutrino_gaps` (`EndToEnd.lean:991`, the rule's masses given `Owed.m1_link`).
witness: `end_to_end` (`EndToEnd.lean:2243`, the sum bounds given `Owed.m1_link`).
witness: `lambda_cell_area` (`StraightLine.lean:1999`, the count of frames with `w = -1` in its definitions).
The stake reads the position these theorems name; it tests no theorem of them.
