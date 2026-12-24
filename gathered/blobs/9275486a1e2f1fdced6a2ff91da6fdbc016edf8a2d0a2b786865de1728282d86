# DE-NU-1 stake: dark energy that does not change and the neutrino sum, one bet, read on DESI's next data release. DRAFT 6, not frozen

DRAFT 6, not frozen. Written 2026-12-19 on branch `forward/predict-de-nu` (worktree from `origin/main` at `664868fe`)
by the CIRISHolon forward study. Draft 3 (`026f686c`) reconciled two parallel mends of draft 1 (draft 2, `fe89df52`;
draft 2B, `47e18cc8`, kept beside this file as `DE_NU1_STAKE_B.md` with `de_nu1_prefreeze/REVIEW_B.md`, superseded).
Draft 4 (`bd551939`) mended draft 3 after three attacks by two readers who had not seen the plan (section 12). Draft 5
mends draft 4 after an independent read that said MEND AGAIN, and after the research lead's ruling of 2026-12-19 on
the freedom of `w = -1` (section 13, which maps every item of that read to its fix). Draft 6 mends the kill reads after
the same reader's read of draft 5 (section 14, "Mend 3"). What follows before any freeze:
`Audit/prereg_audit.py`, the steps of section 11, then the freeze (the research lead's standing approval of 2026-12-19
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
experiment: de_nu1 (a read of published numbers; numbers file conformance/omega/de_nu1_numbers.tsv committed with the freeze; gate script de_nu1_gates.mjs, instrument de_nu1_read.mjs and second program de_nu1_read2.mjs written after the freeze, before any read)
status: DRAFT 6, not frozen
kind: NATURE (decided by a survey release)
reference release: DESI's first cosmology paper whose BAO sample goes past DR2 (DR3 or later), arXiv v1 submitted after the freeze commit, with DESI companion papers on the same data release posted within 365 days of that v1 (section 4); none ever posted: every line NOT-READ, and that stands
read window: 365 days from the reference paper's arXiv v1 submission timestamp (UTC)
frozen point: w = -1, P0 = (w0, wa) = (-1, 0); sum 61.37 +- 0.41 meV given the link; not updated by the release
numbers pin: sha256 of conformance/omega/de_nu1_numbers.tsv, written here in the freeze commit that adds the file
rule.W.answers: W-NOT-READ | W-KILLED | W-LEANS-AWAY | W-ELSEWHERE | W-HIT | W-NOT-SEPARATED
rule.SUM.answers: SUM-NOT-READ | SUM-KILLED | SUM-LEANS-AWAY | SUM-HIT | SUM-CONSISTENT
rule.FLOOR.answers: FLOOR-NOT-READ | FLOOR-PRESSED | FLOOR-CLEAR   (reported; moves nothing)
rule.JOINT.answers: JOINT-NOT-READ | JOINT-BOTH-STAY | JOINT-SPLIT | JOINT-BOTH-GO | JOINT-OTHER
rule.JOINT3.answers: JOINT3-NOT-READ | JOINT3-EXCLUDED | JOINT3-ALLOWED   (reported; ends nothing by itself)
expected: W-NOT-SEPARATED or W-HIT; SUM-CONSISTENT; FLOOR-CLEAR; JOINT-NOT-READ; JOINT3-NOT-READ
chance.W-NOT-READ: missing: depends on whether and when DESI publishes, not on the frame
chance.W-KILLED: <= 5.7e-7 per combination under the frame (5 sigma, two-sided, the collaboration's convention for a two-parameter Dchi2 turned into sigma; the frame's 1 + w is under 3.6e-5)
chance.W-LEANS-AWAY: <= 0.0037 per combination with D_c >= 5.361 under the frame (Phi(-D_c/2) at D_c = 5.361); <= 0.0037 k over k such combinations
chance.W-ELSEWHERE: <= 0.028 per combination with D_c >= 5.361 under the frame (exp(-D_c^2/8) = exp(-28.74/8) = 0.0275, chi-square with 2 degrees of freedom outside the disc of radius D_c/2 about P0)
chance.W-HIT: missing as a whole: needs the release's (w0, wa) covariance, not on the record; given 2 or more independent combinations with D_c >= 5.361 read, >= 1 - k (0.0275 + 0.0037) over the k combinations with D_c >= 5.361
chance.W-NOT-SEPARATED: missing: as W-HIT
chance.SUM-NOT-READ: missing: depends on what DESI publishes
chance.SUM-KILLED: per combination under the frame given the link, marginal over the frame's 0.41 meV: <= 2.5e-6 at sigma(sum) = 0.370 meV, rising to 0.067 as sigma(sum) -> 0 (the chance that the frame's own sum, 61.37 +- 0.41, lies outside 60.6-62.1); at today's width near 29 meV, <= 5.7e-7; reachable by profile minimisation of the release's likelihood, or by the chain estimator only where its bound lies wholly above the bar (section 4); otherwise NOT-READ
chance.SUM-LEANS-AWAY: per combination under the frame given the link, marginal: <= 0.0024 at sigma(sum) = 0.370 meV, rising to 0.067 as sigma(sum) -> 0; read only where sigma(sum) <= 0.370
chance.SUM-HIT: missing: needs sigma(sum) <= 0.370 meV; the record holds no forecast of the release's width (today near 29 meV, 78 times too coarse)
chance.SUM-CONSISTENT: missing: as SUM-HIT
chance.FLOOR-*: missing: needs the release's width and prior on the sum; printed with the read
chance.JOINT-NOT-READ: missing as a number; near 1 for the next release, since its sum side needs sigma(sum) <= 0.370 meV
chance.JOINT-BOTH-STAY: <= 0.0037 per combination read, under the frame (bounded by its w side)
chance.JOINT-SPLIT: <= 0.0037 + 0.0011 = 0.0048 per combination read at sigma(sum) = 0.370; the sum term rises to 0.030 as sigma(sum) -> 0
chance.JOINT-BOTH-GO: >= 1 - k (0.0275 + 0.0037 + 0.0024) = 1 - 0.0336 k at sigma(sum) = 0.370 over k combinations read; the sum term rises to 0.067 as sigma(sum) -> 0
chance.JOINT-OTHER: <= k (0.0275 + 0.0024) = 0.0299 k at sigma(sum) = 0.370; as above
chance.JOINT3-NOT-READ: missing as a number; expected, because a gaps-held fit with w0, wa and the sum free together, with chains or likelihood, has not been published for DR1 or DR2 in the sources on record (SOURCES1.md)
chance.JOINT3-EXCLUDED: <= 5.7e-7 per combination under the frame where the frame's sum lies in 60.6-62.1 (k = 3); marginal over the 0.41 meV, rising to 0.067 as sigma(sum) -> 0, as SUM-KILLED; reachable as SUM-KILLED is
chance.JOINT3-ALLOWED: missing: as W-HIT
runs: 1 read of one release; two readers transcribe (G4); two instruments written separately, each from its own transcription, compute every Dchi2, D_c and side (G5, G6); the second reader reads the combinations in reverse order
rerun: node conformance/omega/de_nu1_gates.mjs --release <arXiv id> && node conformance/omega/de_nu1_read.mjs --release <arXiv id> --numbers conformance/omega/de_nu1_numbers.tsv --transcript conformance/omega/de_nu1_release_A.tsv  (the three programs written after the freeze, before any read, section 11)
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

Search scope, exactly. (i) This repository's tree at `664868fe`: its `*.md`, `*.txt` and `*.py` files outside
`archive/` and `docs/history/` (draft 4's search), and, for draft 5, its tracked `*.mjs`, `*.rs`, `*.lean`, `*.tsv` and
`*.json` files outside the same two directories at `a0a8301d` (10,016 files), each searched with `grep -E` for
`DESI`, `DR1`, `DR2`, `DR3`, `2404.03002`, `2503.14738`, `2607.27410`, `2508.10514`, `Planck`, `64.2`, `61.37`; this
stake's own records under `study/forward/predict.de_nu1/` excluded. 227 files were hit. 59 hit the DESI,
data-release or arXiv terms: 47 of them only through words such as `DESIGN`, and the other 12 were read at the hit
(items 6 and 15, the evidence tool's list of nature words in `tools/evidence/config.json` and `predictions.mjs`, and a
constant `GEODESIC_...` in `holon-sandbox/src/sim.rs`). The files hit only by `61.37` or `64.2` were read at the hit:
the frame's sum or J2's bound already named (items 6, 8, 10; `NuThirdRead.lean:17`, `gate_w/dl2.mjs:418`,
`rank_join1.mjs:134`) or digits inside other numbers (`564.2`, `15661.373`, `1664.2`). The files hit only by `Planck`
were listed and not each read: by their names and a second search for `Planck 2018`, `Planck PR3`, `Planck PR4`,
`N_eff` and `Omega_Lambda` they carry the Planck length, the Planck scale, or Planck 2018's numbers (item 5). (ii) `/Users/macmini/CIRISOntology` at
`28ead4a`, read only: its 1,499 tracked `*.md`, `*.txt`, `*.py`, `*.mjs`, `*.rs`, `*.lean`, `*.tsv` and `*.json` files,
searched for `DESI`, `DR1`, `DR2`, `DR3`, the four arXiv identifiers, `61.37` and `64.2 meV`; of 78 files hit, 11 also
name `w0`, `wa`, `w = -1`, neutrinos or dark energy, and those were read at the hit (item 14). (iii) The scratch draft
`predictions-freeze/DE_NU1_STAKE_DRAFT.md` and `FREEZE_LIST.md`; the Study store's records for CIRISHolon through the
evidence tool. Not searched: other sibling repositories, and every outside source but the survey papers already on
the record. Every item below was seen before any number of this stake was written, or, for items 14 and 15, before
any number of draft 5 was changed; none of it earns anything.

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
13. **DESI DR1:** no comparison of `w` or of the sum with DR1 was found in scopes (i) to (iii). DR1 full-shape `sigma8`
    and one bin of `f sigma8`, from memory, sit in `conformance/omega/cosmos_bound_free.py:251-252`; they bear on
    growth, not on `w` or the sum, and are out of this stake's scope.
14. **The legacy dark-energy bets in `CIRISOntology`** (scope (ii)): `CIRISOntology/Stance.lean:2627-2660`, a wager
    killed if DESI DR3's geometry-only reading shows a phantom past at four sigma, and its rival, "the grand-total
    reading", which predicts a phantom past; `scratchpad/temporal-share/DE_LEDGER_MODEL.md:385-400`, a ledger model
    with kill K1 "If DR3 pulls dark energy back toward w = -1 ... the ledger dies outright", `lambda -> 0` giving
    `(-0.97, -1.01)`, and K2, the line `wa = -1.223 w0 - 2.201`; `scratchpad/FLOW_PRICING_PREREG.md:273`, DR2's `w0`,
    `wa` per combination from its Table IV; `translations/for-aurora.md:383-409`, the same bets in plain words. None is
    this frame's `w = -1`; none is staked here; they are named so that a DR3 read under them is not counted for this
    stake.
15. **Instruments and registry entries in this repository** (scope (i), draft 5): `engine/crates/holon-unify/examples/
    uncert_table1.rs:202, 241` (row 1, "w = -1 (by construction)"; row 3, the sum and the bound `64.2` meV);
    `standard/registry/cosmos.frame_join.json:276, 295` (FRAME-JOIN-1 J2, item 6); `standard/registry/
    cosmos.ledger_wager.json:25-50` ("DESI DR3 can neither kill nor support the wager at the Landauer size", and "What
    'DESI DR3 fires' means: the threshold is not stated anywhere in this repository"); `study/forward/
    harvest.conformance.uncert_table1/` (the same rows harvested); `study/forward/steelman_evaluation.json:3402` (the
    rulings' numbers). The ledger wager is the organised portion's: it reads dark energy as the record's ledger
    (`TIERS.md` section 4, "The cosmological rung"), and at the Landauer share that portion moves `w` by at most
    `3.6e-5` (3a), far under any survey's reach, which is why `TIERS.md:238` says DR3 "can neither kill nor support
    the wager at the Landauer size". W-KILLED is not that wager: it reads the fixed core, the whole dark energy at
    `w = -1`, against a changing `w` at 5 sigma (R3), which the organised portion cannot absorb (section 7). The
    wager's open threshold is not this stake's to fill; this stake states its own.

What this stake can earn comes only from the reference release of section 4: data past DR2, posted after the freeze
commit. A DESI paper on DR2 data posted after the freeze goes into this list as seen and decides nothing.

## 3. What is fixed

| line | number | its uncertainty, from the derivation | freedom | where |
|---|---|---|---|---|
| W | `w = -1` for the fixed core at every redshift; the frame's point in the survey's parametrization `P0 = (w0, wa) = (-1, 0)` | today `1 + w` between `-9.3e-6` and `+3.6e-5` at the Landauer share (3a) | derived: the count of frames (`CLAUDE.md:122`, "Derived, on the record"; the research lead's ruling of 2026-12-19); in Lean the de Sitter relations are held as definitions (3a) | `CLAUDE.md:122`; `StraightLine.lean:1995-2002`; `COSMOS_TWO_PORTION.md:44-45, 194-197` |
| SUM | `61.37` meV: masses `2.2404`, `8.9616`, `50.17` meV (printed `2.24`, `8.94`, `50.18` in `PREDICTIONS.md:20`) | `+- 0.41` meV (one sigma), from the measured dark energy, given the link (3b) | given the link `m1 = rho_Lambda^(1/4)` (`Owed.m1_link`, campaign 118) and given that the rule's state at `(12 - 6 sqrt 3) m1` is not a light state (`Owed.weak_light`, 118); one measured number, the dark energy | `NuMember.lean:158-170`; `EndToEnd.lean:325-331, 473, 2278-2303` |
| SUM's kill range | `60.6` to `62.1` meV (FRAME-CHECKS-1: `60.593` to `62.115`) | the closed loop's spread over tan beta `48.9` to `55`, not a derivation (3b) | the research lead's bar, R4 | `FRAME_CHECKS1_RESULTS.md:41-48`; rulings, lines 88-91; `STEELMAN.md:919-924` |
| floor | `58.75` meV (`58.42` to `59.08`) | from the measured gaps | every theory with the measured gaps | rulings, lines 32-33 |
| ordering | normal | — | — | `NU_GAPS1_STAKE.md` (staked there, not here) |

**The point is frozen.** `w = -1` and the sum `61.37 +- 0.41` meV are fixed at the freeze and are not updated by the
release, though the release re-measures the dark energy the sum is computed from. The read prints the release's own
`rho_Lambda` and the sum it would imply, `27.392 rho_Lambda^(1/4)`, beside the read; that print decides nothing.

### 3a. The freedom of `w = -1`: derived, the count of frames

**Derived.** `CLAUDE.md:122`, under "Derived, on the record": "dark energy (`w = -1`, the count of frames, and the
cell at `4 sqrt(ln 2) / 3 = 1.110` Planck lengths, the step's one word counted whole, `ClosedGroup.lean` and
`conformance/unify/CLOSED_GROUP.md`)"; `STEELMAN.md:683`: "derived: `w = -1`, and dark energy as a count of frames".
The research lead ruled this word for this stake on 2026-12-19, and the ruling is not reopened here. In Lean, the
count is `StraightLine.lambda_cell_area` (`StraightLine.lean:1995-2002`): the de Sitter relations, `Lambda = 3 / R^2`
for a final horizon of `N` cells and `Omega_Lambda = Lambda / (3 H^2)`, are held as definitions, and the theorem gives
`Lambda l^2 = 3 / N^2` and `Omega_Lambda = (n / N)^2`. A density fixed by a count of frames is constant, which is
`w = -1`. What the release tests is that position (section 8); the spine's algebra is not tested.

**Shared and separating** (`STEELMAN.md:852-853`; rulings, line 107). `STEELMAN.md` lists "dark energy with `w = -1`"
among what the frame shares with a smooth universe; the rulings say a changing `w` "separates in one direction". Both
hold as written, and this stake reads them together: W-HIT is shared with a smooth universe holding a constant and
separates nothing; W-KILLED separates in one direction, because a smooth theory absorbs a changing `w` and the frame
does not.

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
Landauer size, because the rulings state it so in "What the frame says, with nothing added" (lines 9-10: "the
organised portion of dark energy is `1e-4` to `1e-11.8` of the whole"); row A6 stays open in its ledger. A later reading of A6, or of the `0.03` bound, made the frame's number, is a new stake and does not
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
is not widened, because R4 fixes the range in so many words, "a measured sum outside `60.6` to `62.1` meV" (rulings,
lines 88-91), with no allowance for the point's own width; the `0.41` enters only the chances.

**The sum's freedom: given that link.** That the lightest neutrino equals `rho_Lambda^(1/4)` is owed
(`EndToEnd.lean:326-328, 472-473`, `Owed.m1_link`, campaign 118). The identity value itself is, in NU-GAPS-1's words,
"a choice, stated here" (`NU_GAPS1_STAKE.md:29`). On record against it: the walk's own value is `1.61` meV
(`NU_GAPS1_STAKE.md:25-29`, not used), and MASSES-1 S7 missed (section 2, item 11). A second condition: the rule also
gives a state at `(12 - 6 sqrt 3) m1 = 3.602` meV (`NU_GAPS1_STAKE.md`, R3), which `NU_FOURTH_NOTE.md` reads as a
light state the weak force reads; that it is no light relic is owed (`EndToEnd.lean:136-137`, `Owed.weak_light`, 118).
As a light relic the sum would be `64.972` meV; this stake does not stake that case. Line SUM is the three-state sum,
given both owed conditions.

## 4. The read

- **Reference release (1 per stake).** The *reference paper* is DESI's first cosmology paper (a paper reporting
  cosmological parameter fits, `w0`, `wa` or the sum, from its BAO distances) (a) whose BAO sample goes past DR2 (DR3
  or later: distances from data beyond DR2's), read from its data section, and (b) whose arXiv v1 submission
  timestamp (UTC, from the listing's submission history) is after the freeze commit's committer timestamp (UTC). Its
  *companions* are the DESI papers on the same data release whose arXiv v1 is submitted within the read window; a
  DESI neutrino paper posted later than the cosmology paper is a companion and counts, within the window, for the
  lines it supplies. The *reference release* is the reference paper with its companions. Each line takes each
  number from the first v1 within the window that reports it (the reference paper first, then companions by v1
  timestamp); later versions and later papers do not replace it. A line or combination no paper within the window
  supplies reads NOT-READ there, and that is said. A DESI paper on DR2 data posted after the freeze (a DR2 full-shape
  analysis, or DR2 with a new supernova or CMB set) is printed beside the read and decides nothing; so is a paper on
  a later data release than the reference paper's. **If no reference paper is ever posted, every line reads NOT-READ,
  and that stands:** the stake has no deadline that turns a missing release into any other answer.
- **The read window.** 365 days from the reference paper's arXiv v1 submission timestamp. Companions, chains,
  likelihood code and data vectors, tables, and re-analyses of the release (R3) count when posted within it. The
  rulings set no window; this stake fixes 365 days so that a neutrino companion posted months after the cosmology
  paper, as DESI's DR1 neutrino analysis was (a year after DR1's BAO cosmology paper; outside knowledge, from memory,
  not checked here), is inside it, and so that the read closes. At the window's close each line is read on what is
  posted; until then every answer is printed as provisional.
- **Combinations (R1).** C1 DESI with the CMB; C2 to C4 the same with each supernova set the release publishes. A pair
  is independent under R1 when a data set differs on at least one side, and the stake counts by R1. Read against the
  record: R1 is the research lead's ruling for exactly these clauses (rulings, line 15, 2026-12-09), later than and
  specific beside M-LEGS-SHARE-A-FOOT (`conformance/gravity/MISFITS.md:80`, 2026-11-29), whose DETECT is "name what
  it shares with the first ... and credit it only for what it does not share". The stake meets both: it counts by
  R1, and for every pair counted G2 prints what the pair shares and the data sets it does not share, which is the
  only thing the pair is credited for. C1 and C2 share DESI and the CMB and are credited for the supernova set.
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
- **Profile reads, two estimators, in order.** Where a line needs `Dchi2` at a point or the smallest `Dchi2` over a
  set (the range `60.6` to `62.1` for SUM; the segment `S` for JOINT3), it is the profile `chi2 = -2 ln L` there
  relative to its global minimum, read by the first of these that the release supplies within the read window.
  (A) **Profile minimisation of the release's published likelihood**: its data vectors and covariances, run through
  its public likelihood code with the CMB and supernova likelihoods it names. The line's parameters are held at the
  point (or held to the set by box constraints) and `chi2` is minimised over the rest from `M = 8` starts (the
  release's best fit and 7 of its chain samples, the first 7 in file order with weight above zero); the global
  minimum the same way with every parameter free. (B) **The chain estimator**: the minimum of the release's chains'
  likelihood `chi2` column over the samples within the box of half-width `h_i = sigma_i / 10` about the point in
  each held parameter `i` (`sigma_i` the chains' weighted standard deviation in it; for a set, the box about the set),
  minus the minimum over all samples. Each estimator's error bound is derived below and printed with each `Dchi2`; a
  line compares `Dchi2` with a bar only where the whole interval lies on one side. Where (A) is not supplied, or its
  convexity checks fail, the read falls to (B); where (B) is not supplied either, or (B)'s interval straddles the bar,
  that comparison reads NOT-READ for that combination, and that is said. In the 5 sigma tail a chain holds few samples, so SUM-KILLED and JOINT3-EXCLUDED are in practice read by (A)
  or not at all.
- **(A)'s bound, derived.** Work in units of each free parameter's chain standard deviation `sigma_i`, where `chi2`
  has curvature near `2`. Write `f` for `chi2` over the `m` free parameters, `x^` for the point a run returns, `g` its
  gradient (projected on the free, unconstrained directions) and `mu` the smallest eigenvalue of `f`'s Hessian.
  **The noise, an estimate.** `delta` is the absolute difference of `f(x^)` at the code's default accuracy and at its
  accuracy settings doubled. It is an estimate of the code's noise, not a bound, and the stake uses `2 delta` wherever
  a noise term enters. **The steps, derived from `delta`.** A central difference of step `h` has error at most
  `h^2 M3 / 6 + 2 delta / h` for a first derivative and `h^2 M4 / 12 + 8 delta / h^2` for a second, with `M3`, `M4`
  bounds on the third and fourth derivatives; the stake takes `M3 = M4 = 2`, the curvature's own scale in these units.
  Minimising each gives `h_g = (6 delta / M3)^(1/3) = (3 delta)^(1/3)` for the gradient and
  `h_H = (96 delta / M4)^(1/4) = (48 delta)^(1/4)` for the Hessian, and errors `eps_g` and `eps_mu` (the formulas at
  those steps, per component, summed in quadrature over the `m` components for `eps_g`, and times `m` for `eps_mu` by
  Gershgorin), printed. Draft 5's fixed `1e-4 sigma_i` is replaced: at a noise `delta` its Hessian error was near
  `delta / 1e-8`. **The bound.** With `mu_lo = mu - eps_mu` and `g_hi = |g| + eps_g`: if `f` is `mu_lo`-strongly
  convex on a region holding `x^` and the true minimiser, then `0 <= f(x^) - f_min <= g_hi^2 / (2 mu_lo)` (the
  strong-convexity inequality: `f(y) >= f(x) + g.(y - x) + mu |y - x|^2 / 2`, minimised over `y`). Write
  `e = g_hi^2 / (2 mu_lo)`. The profile at the point then lies in `[f^_p - e_p - 2 delta, f^_p + 2 delta]` and the
  global minimum in `[f^_G - e_G - 2 delta, f^_G + 2 delta]`, so `Dchi2` lies in
  `[Dchi2^ - e_p - 4 delta, Dchi2^ + e_G + 4 delta]`, an interval resting on the `delta` estimate and on the convexity
  checks below. **The convexity checks, along the segments.** For each of the `M = 8` runs, `x^` is the lowest end
  point and `x_j` each other end point: (1) `mu_lo > 0` at `x^`, at every `x_j`, and at the midpoint of every segment
  `[x^, x_j]`; (2) along every segment, `f` at the midpoint and at the quarter points lies at or below the chord
  between the ends plus `4 delta` (convexity along the segment); (3) the `M` end values agree within `e + 4 delta` of
  the lowest. A stalled run in a flat or curved valley fails (1), (2) or (3), because its end point and the true
  minimiser are joined through a region where `f` is not convex or the values differ. If any check fails, (A) is not
  used for that comparison and the read falls to (B), printed with the check that failed.
- **(B)'s bound, derived.** For a Gaussian profile `((x - mu) / sigma)^2` in each held parameter, the box of half-width
  `h` shifts the minimum by at most the sum over held parameters of `(2 abs(x - mu) h + h^2) / sigma^2`; the minimum
  over the `n_bin` samples in the box of their excess over the profile (chi-square with `d` degrees of freedom, `d`
  the parameters not held) exceeds `t` with probability `(1 - F_d(t))^(n_bin)`, and the stake sets that probability
  at the ruled 5 sigma tail `5.733e-7` and solves for `t` (for `d = 2`, `t = 28.74 / n_bin`); the same for the global
  minimum over all samples. The bound is the sum of these terms. With `n_bin = 0` the read is NOT-READ.
- **`sigma(sum)`.** Half the width of the profile interval of the gaps-held fit where `Dchi2 <= 1`; where that
  interval reaches the prior edge `58.75` meV, the distance from the profile's minimum to the interval's upper end.
  The centre is the profile's minimum. **Each carries an interval:** with `Dchi2` read at each sum as
  `[Dchi2_lo, Dchi2_hi]` by the estimator used, `sigma(sum)` lies between its value on `Dchi2_hi` and its value on
  `Dchi2_lo`, and the centre lies in the set of sums where `Dchi2_lo <= 0`. Every comparison built on them, `sigma(sum)
  <= 0.370` meV and the centre against `60.6 - 2.5 sigma(sum)` and `62.1 + 2.5 sigma(sum)`, is read with both ends of
  both intervals; where the result is not the same at every end (the interval straddles the edge), that comparison
  reads NOT-READ for that combination, printed.
- **Answers under unread comparisons (SUM, JOINT, JOINT3).** A line's answer is the one its rules give under every way
  of settling its NOT-READ comparisons (each taken both ways, every combination of them). Where the ways give one
  answer, it stands, and the unread comparisons are printed with it; where they give different answers, the line
  reads NOT-READ, printed with the answers it lies between. So a kill read in 2 independent combinations by intervals
  wholly above the bar fires whatever a third combination reads.

**Line W's metric.** For combination `c`, `P0 = (-1, 0)` and `Pc` = the centre of the latest collaboration fit before
the freeze for the same combination and the same sum setting (arXiv:2607.27410v3 where it gives one, else
arXiv:2503.14738); with the CMB, `(-0.54, -1.39)` (`SOURCES1.md:78-79`); the others are copied before the freeze
(section 11, item 1). `Pc` is a number published before this stake, not taken from the release it grades. A
combination for which no `Pc` was published before the freeze reads W and JOINT NOT-READ there, and that is said. The
release's `(w0, wa)` covariance for `c` is the one it publishes, as a table or as the covariance file published with
its chains for that fit; a combination with no published covariance reads W-LEANS-AWAY, W-ELSEWHERE, W-HIT and JOINT
NOT-READ there (it enters none of their conditions), and that is said; W-KILLED, which reads R3's published figure,
is still read. In that covariance, with `R_c` the release's centre:

- `D_c` = the Mahalanobis distance between `P0` and `Pc`; `d0` between `R_c` and `P0`; `dc` between `R_c` and `Pc`.
- `side_c = GOES` when `d0 < D_c / 2` and the release's own changing-`w` significance in `c` is under 5 sigma (R3's
  figure; the second condition is the rulings' "no 5 sigma for a changing `w`", kept in its own words).
  `side_c = STAYS` when `dc < D_c / 2`. `side_c = ELSEWHERE` otherwise, which includes a centre on the far side of
  `P0` from `Pc`, and an exact tie (`d0` or `dc` equal to `D_c / 2` within G5's bound).
- The two discs of radius `D_c / 2` do not overlap (triangle inequality), so exactly one value holds. On the line
  through `P0` and `Pc` their edges meet at the midpoint, where the two fixed points are equally likely under the
  release's covariance. **The separation bar is `D_c >= sqrt(28.74) = 5.361`:** `D_c^2` is the `Dchi2` between two
  points of a two-parameter fit, and the ruled 5 sigma (R3's, held to both clauses by R4, rulings lines 94-96) for
  `k = 2` is `Dchi2 = 28.74` (below). Draft 4's `D_c >= 5` was the one-parameter bar and is replaced. If `Pc = P0`,
  `D_c = 0` and the combination is refused.

**Line SUM's precision bar.** SUM-KILLED needs the whole range `60.6` to `62.1` at 5 sigma. The release could have
killed the frame's sum, had the truth been the floor `58.75`, only if the near edge stood 5 sigma from it:
`sigma(sum) <= (60.6 - 58.75) / 5 = 0.370` meV. This is the stake's construction from ruled numbers (R4's range and
5 sigma; the floor of rulings lines 32-33), not a ruling, and is named for the independent reader to check. At the bar,
`60.6 - 2.5 x 0.370 = 59.675` meV is the midpoint of the floor and the near edge, the same construction as W's discs.
Today's width is near `29` meV (rulings, lines 77-78; `61.37` and `58.75` stand `0.09` sigma apart), `78` times too
coarse. The record holds no forecast of the next width (`COSMOS_BASE.md:248`, "by how much is not on the record").

Chi-square bars for `k` freed parameters at the ruled 5 sigma (two-sided tail `5.733e-7`): `Dchi2 = 25.00` (`k = 1`),
`28.74` (`k = 2`), `31.81` (`k = 3`). W's separation uses `k = 2`; SUM's bars use `k = 1` (the sum alone is held,
and `0.370` is its 5 sigma at `k = 1`); JOINT3 uses `k = 3`.

## 5. Rules, exactly one answer per line (the first that applies)

**Line W.**

- **W-NOT-READ.** No reference release, or gate G1, G2, G3 or G4 red. (A red G5 or G6 makes W-LEANS-AWAY,
  W-ELSEWHERE and W-HIT unreadable, so W reads W-KILLED where it applies and W-NOT-READ otherwise.)
- **W-KILLED.** A changing `w` at 5 sigma or more in each of 2 independent combinations, by R3's figure. Ends the
  frame's dark energy as written (`STEELMAN.md:929-932`).
- **W-LEANS-AWAY.** In 1 or more combinations with `D_c >= 5.361`, `side_c = STAYS`. A miss short of a kill.
- **W-ELSEWHERE.** In 1 or more combinations with `D_c >= 5.361`, `side_c = ELSEWHERE`. The release is near neither point
  there; reported, a hit not earned, earns nothing; each `d0`, `dc` and the release's significance printed.
- **W-HIT.** In 2 or more independent combinations `D_c >= 5.361` and `side_c = GOES` (and, by order, no combination with
  `D_c >= 5.361` reads STAYS or ELSEWHERE). A test that could have failed did not; it is shared with a smooth universe
  holding a constant (3a).
- **W-NOT-SEPARATED.** Anything else: no combination with `D_c >= 5.361` reads STAYS or ELSEWHERE, and the
  combinations with `D_c >= 5.361` (all GOES, if any) do not include 2 independent ones; combinations with no `Pc` or
  no published covariance count among the unseparated. Reported, earns nothing; each `D_c` and `side_c` printed.

**Line SUM** (gaps held, fixed `w`).

- **SUM-NOT-READ.** No reference release, no gaps-held fit with chains or likelihood in 2 or more combinations within
  the read window, or gate G1 to G6 red.
- **SUM-KILLED.** In each of 2 independent combinations every point of `60.6` to `62.1` meV stands at
  `Dchi2 >= 25.00` (R4): the smallest `Dchi2` over the range, read by (A), or by (B) where (A) is not supplied or
  fails its checks, has its whole interval at or above `25.00`. This fires first, whatever any other combination
  reads, including a combination whose kill is NOT-READ. Ends the join (`STEELMAN.md:919-922`).
- **SUM-NOT-READ (a kill that could hold).** Otherwise, if some 2 independent combinations are each killed or
  kill-NOT-READ (the interval straddles `25.00`), with at least one kill-NOT-READ, the line reads SUM-NOT-READ, and
  that is said: a kill that could hold is not passed over to a later answer.
- **SUM-LEANS-AWAY.** In 1 or more combinations with `sigma(sum) <= 0.370` meV, the centre lies more than
  `2.5 sigma(sum)` outside `60.6` to `62.1` meV (below `60.6 - 2.5 sigma(sum)` or above `62.1 + 2.5 sigma(sum)`).
  A miss short of a kill.
- **SUM-HIT.** In each of 2 or more independent combinations, `sigma(sum) <= 0.370` meV, the centre within
  `2.5 sigma(sum)` of `60.6` to `62.1` meV, and some point of `60.6` to `62.1` at `Dchi2 < 25.00`.
- **SUM-CONSISTENT.** Anything else (0 kills, 0 leans, 0 hits). Reported, earns nothing.

**Line FLOOR** (reported; moves nothing): FLOOR-NOT-READ when no combination (0 of them) has a free-to-zero
fixed-`w` 95 % bound published within the read window; FLOOR-PRESSED when that bound is below `58.75` meV in 2 or more independent combinations (it presses
every theory with the measured gaps alike, R4); FLOOR-CLEAR otherwise.

**Line JOINT** (the pair, per combination: M-LONE-READ-FOR-A-JOINT). The record's one bet (rulings, lines 101-103):
"the pull toward a sum below the floor and the hint of a changing `w` are the same excess in the same data, and with
`w = -1` both go. The frame's reading of the next release is a sum returning to `61` meV in a fixed-dark-energy fit
and no 5 sigma for a changing `w`." JOINT reads that sentence per combination, at the ruled separation on both sides.
A combination `c` is read in JOINT only where **both** sides are separated: `D_c >= 5.361` (W's metric, with a `Pc`) and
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
word as a condition of GOES, with `D_c >= 5.361` and the disc added, because "no 5 sigma" alone is met by a release that
measures nothing (M-CONTROL-CANNOT-FAIL, M-BAR-FROM-THE-READ). Both are this stake's readings of the rulings' sentence,
each made from the rulings' own words quoted above; neither changes a ruled bar, and no ruling is owed for them.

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
- **JOINT3-EXCLUDED.** The smallest `Dchi2` over `S` is `>= 31.81` in each of 2 independent combinations, read by
  (A), or by (B) where (A) is not supplied or fails its checks, with the whole interval at or above `31.81`. It fires
  before the exclusion-NOT-READ clause below, whatever any other combination reads. The position excluded as one
  point. It is
  reported and ends nothing by itself, settled by reading the rulings: what ends the frame is ruled in two clauses
  only, a changing `w` at 5 sigma in two independent combinations (R3) and a sum outside `60.6` to `62.1` meV at
  5 sigma with the gaps held in two independent combinations (R4, "What would end the frame", lines 88-91); "One bet,
  not two" (lines 98-103) reads the two clauses as one position and sets no third bar. JOINT3-EXCLUDED is neither
  clause (it excludes a point of `(w0, wa, sum)`, not the sum outside the range), so it carries the weight of a
  reported answer, printed beside W and SUM.
- **JOINT3-NOT-READ (an exclusion that could hold).** Otherwise, if some 2 independent combinations are each excluded
  or exclusion-NOT-READ (the interval of the smallest `Dchi2` over `S` straddles `31.81`), with at least one
  exclusion-NOT-READ, the line reads JOINT3-NOT-READ, and that is said.
- **JOINT3-ALLOWED.** Anything else (under `31.81` in 1 or more of every independent pair). Reported, earns nothing.

## 6. Gates, each with a planted fault it must convict

**The programs and their order (CLAUDE.md, "How a campaign runs", steps 1 to 5).** Before the freeze only the
numbers file is required: `conformance/omega/de_nu1_numbers.tsv` (each `Pc`, its covariance and sum setting, and the
list of DESI identifiers posted before the freeze; section 11), committed in the freeze commit with its sha256 written
into the stake block's `numbers pin:` line, because `Pc` must be published before the release it grades. After the
freeze and before any read, three Node `.mjs` programs (no Python) are written and committed, each in a commit of its
own: the gate script `conformance/omega/de_nu1_gates.mjs` (G1 to G4), the instrument
`conformance/omega/de_nu1_read.mjs` (G5, and every staked read), and the second program
`conformance/omega/de_nu1_read2.mjs` (G6), by a different author from its own transcription. Every plant runs and is
convicted before any staked read; a rule changed after the freeze goes by an amendment committed alone, saying what
was already seen. The release is transcribed twice, by readers A and B, into `conformance/omega/de_nu1_release_A.tsv`
and `de_nu1_release_B.tsv`, columns `combination`, `line` (`W`, `SUM`, `FLOOR`, `JOINT3`, `META`), `field`,
`value`, `unit`, `source` (arXiv id, version, table or equation, line); `META` rows carry the identifier, the data
release and the data-set list of each combination.

Each plant is nonzero in the sector its gate reads, named in the last column. A gate FAILS (reads red) if its check
is not met or its plant is not convicted. G1 to G4 red: no line is read. G5 or G6 red: the lines that use `D_c`,
sides or profile `Dchi2` (W-LEANS-AWAY, W-ELSEWHERE, W-HIT, SUM, JOINT, JOINT3) read NOT-READ; W-KILLED, which reads
R3's published figure, and FLOOR, which reads a published bound, are still read.

| gate | program, and what it computes | planted fault | the plant is nonzero in |
|---|---|---|---|
| G1 release | `de_nu1_gates.mjs`: takes the `[v1]` line of the arXiv abstract page's submission history (UTC) for the identifier and compares it with `git log -1 --format=%cI <freeze commit>` turned to UTC; green only when v1 is strictly later. Then checks the identifier against the pre-freeze DESI list in `de_nu1_numbers.tsv`; then the `META` data-release field (DR3 or later), the same in A and B; for each companion, the same v1 check against the reference paper's v1 plus 365 days | (a) arXiv:2607.27410v3 with a new date written on its copy: refused by its v1 timestamp and its identifier; (b) a DESI paper on DR2 data with a post-freeze identifier (a synthetic history entry): refused by its data-release field; (c) a synthetic history entry with v1 one minute before the freeze commit's timestamp on the same day: refused by the timestamp | (a) the identifier and the v1 line; (b) the data-release field; (c) the v1 timestamp |
| G2 independence | `de_nu1_gates.mjs`: for each pair of combinations counted, the set differences of their `META` data-set lists; green when at least one difference is nonempty; prints the intersection (what the pair shares) and the differences (what it is credited for) | the release's own combination list with one pair's data-set list duplicated into the other: must be refused | the data-set list |
| G3 convention | `de_nu1_gates.mjs`: W's fit has `w` free against `w = -1` as stated and a sum setting equal, field for field, to `Pc`'s in `de_nu1_numbers.tsv`; SUM's and JOINT's sum side have the sum prior's lower edge at `58.75` meV with the gaps held; FLOOR's at `0`; the `(w0, wa)` prior range equals the release's stated one | (a) a free-to-zero bound offered as gaps-held: refused; (b) a significance quoted under a `(w0, wa)` prior range other than the release's stated one: refused; (c) a `Pc` from a fit with the sum free offered against a release fit with the sum fixed: refused | (a) the sum prior's lower edge, `0` against `58.75` meV; (b) the `(w0, wa)` prior range; (c) the sum setting field |
| G4 transcription | `de_nu1_gates.mjs`: A and B compared row by row, `value` and `unit` as strings, equal to the last printed digit (EXACT); any difference red | one reader's copy with 1 digit changed: must disagree | the changed digit |
| G5 metric | `de_nu1_read.mjs`: (i) `Pc = P0` gives `D_c = 0` and the combination refused; (ii) a release centre at `P0` with `Pc` at C1's value gives `GOES`; (iii) a centre 1 sigma from `P0` in `w0` with 0 correlation gives `d0 = 1` within the arithmetic bound; (iv) a tie `d0 = D_c / 2` reads ELSEWHERE; (v) estimator (B) at `S` on a synthetic chain in `(w0, wa, sum)` of known Gaussian likelihood, its `chi2` column exact, within (B)'s bound; (vi) estimator (A) on a synthetic Gaussian likelihood of known profile, `Dchi2` at `S` within (A)'s bound | (a) the correlation's sign flipped on C1's offset `Pc - P0 = (+0.46, -1.39)`, `sigma(w0) = 0.20`, `sigma(wa) = 0.55`, `rho = -0.9`: `D_c = 2.528` must change (to `10.795` at `+0.9`); (b) a chain whose sum prior is cut at `0`: refused as not gaps-held; (c) a synthetic likelihood with a Hessian of one negative eigenvalue at the returned point: (A) must fail its checks and fall to (B); (d) a non-convex banana likelihood, `chi2 = (x2 - x1^2)^2 / 0.01 + x1^2` in two free parameters plus a held parameter of known Gaussian profile, with one of the 8 starts stalled in the curved valley (its run capped at one iteration): (A)'s interval must contain the true profile, or (A) must fail its checks and fall to (B) or NOT-READ; an interval on the kill side that excludes the true profile convicts the program | (a) the off-diagonal covariance, on an offset in both axes; (b) the sum prior below `58.75` meV; (c) the Hessian's smallest eigenvalue; (d) the curvature along the segment from the stalled end point to the minimiser |
| G6 second instrument | `de_nu1_read2.mjs` (Node `.mjs`, a different author), input schema below; it takes its numbers from its own transcription of the published tables, chains and likelihood, not from `de_nu1_numbers.tsv` or A or B, uses the same two estimators, and gives every `D_c`, side and `Dchi2` within the arithmetic bound of `de_nu1_read.mjs`'s | (a) a covariance with rows swapped in one program's input: the two must disagree; (b) one program reading `rho` with the wrong sign in its code: the other must catch it | (a) the swapped rows; (b) the off-diagonal term in the code |

**G6's input schema.** One TSV of its author's transcription, columns `combination`, `fit` (`W`, `SUM`, `FLOOR`,
`JOINT3`), `field`, `value`, `unit`, `source`, with fields `Pc_w0`, `Pc_wa`, `R_w0`, `R_wa`, `cov_w0w0`, `cov_w0wa`,
`cov_wawa` (dimensionless), `sigma_w` (sigma), `sum_lo_prior`, `sum_bound95` (meV), and per fit a `chains` row giving
a path and a JSON column map `{"weight": i, "chi2": j, "w0": k, "wa": l, "mnu": m, "mnu_unit": "eV"}`; or a
`likelihood` row giving the release's likelihood code and data paths. Parameter order is `(w0, wa, sum)`; the sum is
carried in meV (eV columns times 1000); chains are the release's published text chains (one sample a row, weight
first); the neighbourhood is (B)'s box, half-width `sigma_i / 10` in each held parameter. Output: one TSV, columns
`combination`, `line`, `quantity` (`D_c`, `d0`, `dc`, `side`, `Dchi2`, `bound_lo`, `bound_hi`, `estimator`, `n_bin`,
`kappa`), `value`, compared with `de_nu1_read.mjs`'s output of the same layout.

**The arithmetic bound, derived.** A Cholesky solve of an `n x n` covariance in double precision has relative forward
error at most `kappa gamma_(3n+1)`, `gamma_m = m eps / (1 - m eps)`, `eps = 2^-52 = 2.22e-16`, `kappa` the
covariance's condition number (Higham, *Accuracy and Stability of Numerical Algorithms*, Theorem 10.4 with the usual
condition-number step); for `n <= 3` and `abs(rho) <= 0.99`, at most `199 x 10 x 2.22e-16 = 4.4e-13`. The instrument
prints `kappa` and the bound for each covariance. G6 compares two programs applying the same estimators to equal
published inputs, so the arithmetic bound applies to `D_c` and sides, and to each `Dchi2` as a difference of two
values, `2 eps` times their magnitude (for (A), the two programs' minimiser end values are compared within (A)'s own
bound, section 4, not the arithmetic one). The estimators' bounds are derived in section 4.

G5 also prints its distance of `P0` from the DESI-with-CMB centre of arXiv:2607.27410 beside the collaboration's
quoted `2.7` sigma; the difference is the Gaussian approximation's regime (M-REGIME) and is printed, not gated. The
record's `-0.9` correlation for that centre is assumed (`OMEGA.md` row A4); the print uses the copied covariance of
`de_nu1_numbers.tsv`.

## 7. What would kill it

W-KILLED, SUM-KILLED, or an established inverted ordering (NU-GAPS-1's branch, not read here). W-KILLED ends the
frame's dark energy as written (`STEELMAN.md:929-932`); SUM-KILLED ends the join (`STEELMAN.md:919-922`). The kill is
not dissolved by the organised portion: at the Landauer share it moves `w` by at most `3.6e-5`, and this stake fixes
that share, as the rulings state it (3a; ledger row A6 stays open in its ledger and does not reopen the kill). If the unread conditional bound near
`0.03` (`TIERS.md:242-246`) were made the frame's number, the kill's region would change and the research lead would
need a new stake. W-LEANS-AWAY, SUM-LEANS-AWAY and JOINT-BOTH-STAY are misses short of a kill; JOINT-SPLIT goes to the
lead as evidence against the one-bet reading; JOINT3-EXCLUDED is reported and ends nothing by itself (section 5).
A kill that the estimators cannot read reads NOT-READ (section 5), never a pass.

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
arithmetic is settled and is not a test; what the release tests is the derived position `w = -1` and, through the sum, the
owed link.

## 9. LESSONS REGISTERED

| misfit | the lesson | how this plan would have repeated it | what in this stake stops it |
|---|---|---|---|
| M-LONE-READ-FOR-A-JOINT | find what only a set holds by reading the set | draft 1 read W and SUM alone; draft 3's JOINT read a midpoint side and a 95 % bound with no separation, and recast the rulings' one-bet sentence without saying so; draft 3's W left its setting on the sum unnamed | JOINT reads the rulings' sentence (quoted beside it) per combination, only where both sides separate at the ruled 5, each change from the rulings' words explained from the rulings' own text; JOINT3 reads the pair as one point on one reader, correlation kept; W names and prints its sum setting and requires `Pc` at the same setting (G3). RelationalEndToEnd's no-gos (`frame_boundary_schedule_one_class`, `stationary_mixing_requires_distinct_reductions`, `rank_one_no_CP`, `heavyDoublet_comm_det`) concern one-body read schedules and CP; this plan searches no schedule space, it reads published fits, so none refuses it |
| M-READER-LEFT-OUT | name the reader, kept or fresh, and what it drops | draft 3 said "one reader kept for every line" within a combination, though each line is a different fit | section 4's table: every line on its own fresh fit, what is shared (data, likelihood code, CMB likelihood) and what differs (free parameters, priors, sum setting) named; the drops printed, the `w`-sum covariance among them for W, SUM, FLOOR and JOINT. In the derivation the rule's masses are read on the kept reader (`ReadStack.lean`, `kept_three_thirds` against `fresh_three_thirds`; KEPT-READ-1, HOP-READ-1); which row the weak read gives each neutrino is owed (118), and the sum is staked given it |
| M-JOINT-NOT-MEASURED | measure what the readers hold together | the combinations treated as separate witnesses whose joint nobody asked; JOINT taken as the pair's joint | JOINT3 is the only read of the pair on one reader; if it is NOT-READ the pair's joint is not measured by this read, printed with the result. The joint across combinations is measured by nobody (they share DESI and most share the CMB): said here, printed at the read, and in not-claimed. Two reads and an argument, with a third check: two transcribers (G4) compared EXACT, so two disagreeing copies convict; two instruments (G6), the second from its own transcription, so it does not share G4's files; the argument that two agreeing copies of a deterministic read leave no joint between them to miss; and, as the third check, the second reader reads the combinations in reverse order. Not three independent reads and not a proof |
| M-BAR-FROM-THE-READ | no bar read off the data it grades | drafts 1 and 2 used a chosen 3 sigma for a hit; draft 3's JOINT used a 95 % bound and an unseparated side; draft 3's tolerances were chosen | every bar: the ruled 5 (R3, R4), `k` from the number of freed parameters (W's separation `D_c >= 5.361` at `k = 2`, draft 4's `5` replaced) (`k = 3` for JOINT3 named as the end of `[2, 3]` that excludes less), the discs from the midpoint of two fixed points, `Pc` published before, `0.370` the stake's construction from the ruled range and floor (named); every tolerance derived (section 6, "The bounds, derived") |
| M-RETRODICTION-AS-PREDICTION | a fit after the data is not a prediction | counting DR2, COSMO-POINT-1 or FRAME-JOIN-1 J2 for the stake; draft 3 admitted a post-freeze DR2 paper as the reference | section 2 lists every comparison as seen; only a release with data past DR2, first posted after the freeze, earns (G1, which refuses a post-freeze DR2 paper) |
| M-KILL-DISSOLVED | an added portion must not absorb the kill | the organised portion absorbing a changing `w` after the release | section 7: shift at most `3.6e-5` at the Landauer share, fixed here; ledger row A6 and the `0.03` bound named and kept out |
| M-SOLVED-THEN-PREDICTED | a number computed from a measured one is not free of it | calling the sum a prediction with no measured number; letting the point move with the release's dark energy | "given the link", with the one measured number, the dark energy, named (3b); the point frozen and the release's implied sum printed, deciding nothing (3) |
| M-SCREEN-SCOPE-UNSTATED | a search that found nothing states its scope | "no DR1 comparison", "not on the record" stated bare | section 2's scope, stated exactly, widened in draft 5 to `*.mjs`, `*.rs`, `*.lean`, `*.tsv`, `*.json` and to `CIRISOntology` (read only), with what was listed and not read named; section 11 item 2 names its listings when made |
| M-CONTROL-CANNOT-FAIL | every line has a way to miss | draft 1's W had no miss short of the kill; draft 3's SUM had none; draft 3's W-HIT fired on a centre far from `P0` on the side away from `Pc`; draft 3's G1 and G5 plants could not convict | W-LEANS-AWAY, W-ELSEWHERE (a hit not earned), SUM-LEANS-AWAY, JOINT-BOTH-STAY; SUM-KILLED and JOINT3-EXCLUDED reachable by profile minimisation (A), and NOT-READ where no estimator reads them; GOES a disc and under 5 sigma; G1 reads the identifier from the listing; G5's sign plant on an offset in both axes; each gate's FAILS condition in section 6 |
| M-LEGS-SHARE-A-FOOT | legs that share data are not independent | R1 counts pairs sharing DESI and the CMB as independent | settled by reading: the stake counts by R1, the lead's ruling for these clauses, and meets the misfit's DETECT, since G2 prints for every pair what it shares and the data sets it is credited for (section 4, "Combinations") |
| M-FIRST-HIT-TAKEN | check a number at its source before using it | taking the task's `1e-4` as a bound on `1 + w` | 3a: the record's `1e-4` is the organised share (rulings 8-9, `TIERS.md:219`); the record's `w` shift is `-9.3e-6` to `+3.6e-5`; `abs(1 + w) <= 1e-4` and `0.537` not staked |
| M-REGIME | a constant carries its regime | the `w` shift quoted without its share | 3a names the Landauer share, the IMPORTED step and open row A6; G5 prints the Gaussian regime |
| M-SPINE-UNREAD | read the spine before staking | testing the sum's arithmetic | section 8 |
| M-PLANT-OBS | a plant fires on the carrier of record | plants on synthetic numbers only | G2 and G4 plants act on the release's own combination list and transcribed numbers; G1 plant (a) on a real arXiv identifier; G1 (b), G5 (v) and G3 (c) are synthetic, and G5's synthetic chain is paired with the CMB-centre print |
| M-PLANT-SECTOR | a plant is nonzero in the sector it acts on | a plant that changes nothing a gate reads (draft 3's G5 sign plant on a one-axis offset with zero correlation) | section 6's last column, each plant's sector named |
| M-PROVENANCE-OVERREACH | a pin names what it measured, never what is inferred beside it | the sha256 of `de_nu1_numbers.tsv` read as proof that its numbers are the papers' | the `numbers pin:` names the file's bytes at the freeze and nothing more; that the numbers are the papers' rests on the two readers' EXACT copies with table and line (section 11, item 1), and that the release is past DR2 and posted after the freeze rests on G1's reads of the listing and the data section, not on any hash |

Considered and judged not to apply: M-LOOP-BLIND (the "closed loop" here is the engine's leptogenesis loop, no loop-class
marginal is staked); M-COND-PROBE (no operator is applied; the read inside the survey's fit is a reading, not a
dynamics); M-BARE-CHARGE (no charge is read); M-VOLUME-SCALE and M-HOMOG (no grid or field); M-DEVICE-CLASS (no
kernel; arithmetic only).

## 10. What it does not claim

That the release tests the spine's algebra (it reads the position `w = -1`, derived, section 8); that `abs(1 + w) <= 1e-4` (the record's
`1e-4` is a share); that the lightest neutrino equals the dark-energy scale (owed, 118); that the rule's fourth state is
no light relic (owed, 118); that tan beta is fixed (owed, 136); that the frame's `0.41` meV lies inside the kill range
(it does not, with probability `0.067`); the frame's own perturbations (58); the organised portion's `w(z)` or `wa`
(142); the joint of the combinations (measured by nobody); the joint of `w` and the sum in this release unless JOINT3
is read; that W and SUM, each on its own fresh fit, read anything but the halves of the bet; any chance of W-HIT,
SUM-HIT or JOINT-BOTH-GO before the freeze (no forecast of the release's covariance or width is on record); that a pair counted
under R1 is independent in what it shares (it is credited only for what it does not share); that a hit favours the frame over a constant `w` in a smooth universe.
A hit earns only that a test that could fail did not. If frozen, this stake leaves `COSMOS_BASE.md` section 9 and
`COSMOS_TWO_PORTION.md` section 8 unfrozen, and it does not claim to answer ledger row A5b
(`conformance/review_ledger/OMEGA.md:1645`).

## 11. Before the freeze, and after it before any read

**Settled in this text, by the ruling or by reading the rulings (no bracket and no open ruling remains):** the
freedom of `w = -1`, derived, the count of frames (the research lead's ruling of 2026-12-19; 3a); `STEELMAN.md:852`
beside rulings line 107, both as written (3a); the share fixed at the Landauer size as the rulings state it, row A6
open in its ledger (3a); R4's range not widened by the point's `0.41` meV (3b); the read window, 365 days from the
reference paper's v1 (section 4); companions (section 4); R1 counted, with M-LEGS-SHARE-A-FOOT's credit printed
(section 4); JOINT's two readings of the rulings' sentence (section 5); JOINT3-EXCLUDED reported and ending nothing by
itself (section 5).

**Required before the freeze, in this order:**

1. `conformance/omega/de_nu1_numbers.tsv`: each `Pc`, its `(w0, wa)` covariance and its sum setting per combination,
   copied with table and line from arXiv:2607.27410v3 (else arXiv:2503.14738) by two readers and compared EXACT; the
   copy in `cosmos_two_portion.py:199-200` is checked against it, not used. The file is committed in the freeze
   commit, and its sha256 is written into the stake block's `numbers pin:` line in that same commit.
2. In the same file, the list of DESI arXiv identifiers posted before the freeze, from a check by title and v1 date
   only (no abstract or body of any paper dated after arXiv:2607.27410v3 opened), naming the listings searched; a
   DESI paper with BAO data past DR2 found posted before the freeze goes into section 2, and the reference becomes the
   next data release past it, by amendment before the freeze.
3. `Audit/prereg_audit.py` admits this text.

**After the freeze and before any read** (section 6): `de_nu1_gates.mjs`, `de_nu1_read.mjs` and `de_nu1_read2.mjs`
written and committed, each alone, and every plant of G1 to G6 convicted; then the two transcriptions; then the gates
on the release; then the read.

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
   range is not widened (3b; draft 5 settles it by R4's words, section 13).
4. G5's sign plant could not convict: moved to C1's two-axis offset with `rho = -0.9`, `D_c = 2.528` against
   `10.795`.
5. G5's first check mixed two centres: split into (i) `Pc = P0` refused and (ii) a release centre at `P0` reads GOES;
   a tie reads ELSEWHERE.
6. JOINT fired on noise and called it a miss: JOINT reads a combination only where both sides separate at the ruled
   5; the sum side is the gaps-held fit at `sigma(sum) <= 0.370`, not the 95 % bound; each JOINT answer now has a
   chance; JOINT-OTHER added; expected JOINT-NOT-READ for the next release.
7. JOINT was not the rulings' sentence: the sentence is quoted beside JOINT and each change from it explained and
   read from the rulings' words (section 5; draft 5, section 13).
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
15. M-LEGS-SHARE-A-FOOT's row claimed a stop: it now said not stopped, the ruling owed (settled by reading in draft 5,
    section 13).
16. JOINT3 expected NOT-READ: its chance given with its reason; its NOT-READ says the pair's joint is not measured;
    `k = 3` named as the end that excludes less.
17. Two transcribers and two instruments: the reason two suffice given; G6 transcribes for itself.
18. M-PLANT-OBS row: G2's plant built from the release's own list; the synthetic plants named.
19. Ledger row A6, open: named in 3a and section 7; the share fixed at the Landauer size.
20. Small facts: "a choice" quoted; `PREDICTIONS.md`'s masses as printed; the DR1 `sigma8` lines added as seen; the
    cited lines re-checked at `origin/main` `89e43059`.

## 13. Mend 2

Draft 5 answers the independent read of draft 4 (verdict MEND AGAIN; seven must-fix items M1 to M7 and three smaller,
S1 to S3) and the research lead's nine items of 2026-12-19. Each item was checked against draft 4's text before it
was changed. Every item, and its fix:

| item | the read (draft 4 line) and the lead's item | checked against the text | the fix in draft 5 |
|---|---|---|---|
| M1 | `w`'s freedom said "held by hand, a derivation owed" (151, 161-185, 495, 512); lead 1 | held: draft 4 took "owed" against `CLAUDE.md:122` | stake table row W and 3a: derived, the count of frames (`CLAUDE.md:122`), the de Sitter relations held as definitions in Lean (`StraightLine.lean:1995-2002`), the research lead's ruling of 2026-12-19; "held by hand", "derivation owed" and the flag removed from 3, 3a, 10 and 11; `STEELMAN.md:852` beside rulings 107 read as both standing (3a) |
| M2 | SUM-KILLED and JOINT3-EXCLUDED unreachable by the chain estimator alone (285-292, 433); lead 2 | held: with `n_bin = 1`, `t = 28.74 > 25` | section 4: estimator (A), profile minimisation of the release's published likelihood and its public code, first; (B), the chains, only where its whole interval lies on one side; both bounds derived ((A) by the strong-convexity inequality `f(x^) - f_min <= abs(g)^2 / (2 mu)` with the code's noise, convexity checked at 8 starts); otherwise the kill reads NOT-READ and, where a kill could hold, the line reads SUM-NOT-READ or JOINT3-NOT-READ (section 5); G5 (vi) and plant (c) test (A) |
| M3 | G1 to G4 with no named checker; G1 by date (416); lead 3 | held | section 6: `de_nu1_gates.mjs`, written after the freeze and before any read, and what each gate computes; G1 by the arXiv v1 submission timestamp (UTC) against the freeze commit's committer timestamp, with a same-day plant (c) |
| M4 | the reference release: a later companion, and a release that never comes (243-247); lead 4 | held | section 4: reference paper plus companions on the same data release posted within 365 days of its v1, a later neutrino paper counting; each number from the first v1 that reports it; no reference paper ever: every line NOT-READ, and that stands |
| M5 | brackets and open rulings at freeze: [WINDOW] (250, 509), R1 (257), JOINT3's weight (404), `Pc` and the tsv (517), the pre-freeze check (521); lead 5 | held for the window and the rulings. Not held for 517 and 521: those are acts done before the freeze, not brackets in the text; draft 5 keeps them as steps and pins their product | window 365 days (section 4); R1 counted, with M-LEGS-SHARE-A-FOOT's credit printed, read from rulings line 15 and `MISFITS.md:80` (section 4); JOINT3-EXCLUDED reported, ending nothing, read from rulings 88-91 and 98-103 (section 5); R4's range and row A6 settled by reading (3a, 3b); `de_nu1_numbers.tsv` committed in the freeze commit with its sha256 in the stake block's `numbers pin:` line (stake block, section 11) |
| M6 | seen-list scope only `*.md`, `*.txt`, `*.py`; `CIRISOntology` not searched (88-91, 140); lead 6 | held | section 2: scope widened to `*.mjs`, `*.rs`, `*.lean`, `*.tsv`, `*.json` (10,016 files) and to `CIRISOntology` at `28ead4a` (1,499 files, read only), with counts, what was read at the hit and what was listed and not read; new items 14 (the legacy DR3 dark-energy bets) and 15 (instruments and registry entries); item 13's scope restated |
| M7 | instrument required before freeze (7, 33, 65, 520); G6's language and schema missing; lead 7 | held | stake block and section 6: only the numbers file before the freeze; `de_nu1_gates.mjs`, `de_nu1_read.mjs` and `de_nu1_read2.mjs` after it and before any read, plants first; G6 in Node `.mjs` with its input schema (columns, units, parameter order, chain column map, the box neighbourhood) and output layout |
| S1 | `D_c >= 5` is the one-parameter bar (310); lead 8 | held | `D_c >= sqrt(28.74) = 5.361` throughout; chances recomputed: W-LEANS-AWAY `0.0037`, W-ELSEWHERE `0.0275`, JOINT-SPLIT `0.0048`, JOINT-BOTH-GO `1 - 0.0336 k`, JOINT-OTHER `0.0299 k`; G5 plant (a)'s `D_c = 2.528` stays below the bar and still convicts (it tests the sign, not the bar) |
| S2 | FLOOR-NOT-READ's "1 or more"; W with no covariance; NOT-SEPARATED's text (339, 355); lead 9 | held; NOT-SEPARATED's mismatch could not fire, as the read said | FLOOR-NOT-READ when 0 combinations publish the bound; a combination with no published covariance reads W's metric lines and JOINT NOT-READ there, W-KILLED still read (section 4); NOT-SEPARATED's text states its condition (section 5) |
| S3 | M-JOINT-NOT-MEASURED's row claimed three reads or a proof (474) | held | the row now says two reads and an argument, with the reverse-order reading as a third check, not three independent reads and not a proof |

The read's checks that passed stand, with the numbers that depended on `D_c >= 5` recomputed above.

## 14. Mend 3

The same reader read draft 5 (`554b6ec5`) and closed M1, M3, M4, M6, M7 and S1 to S3. It found M5's declined part
safe provided the freeze commit changes only the `numbers pin:` line and the status line, so that the text audited is
the text frozen; this stake takes that as a condition of its freeze. It found seven new holes, all in the kill reads.
Each was checked against draft 5's text before it was changed, and each held:

| item | the read (draft 5 line) | checked against the text | the fix in draft 6 |
|---|---|---|---|
| N1 | SUM-NOT-READ and JOINT3-NOT-READ carried "2 combinations each killed or kill-NOT-READ"; with A and B killed and C kill-NOT-READ, the pair (A, C) fired NOT-READ ahead of KILLED (410-418, 470-472) | held: the clause sat inside SUM-KILLED and could be read either way | SUM-KILLED and JOINT3-EXCLUDED fire first when 2 independent combinations are killed by intervals wholly above the bar, whatever another combination reads; the could-hold NOT-READ is a separate answer after them (section 5); the general rule for unread comparisons gives the same order (section 4) |
| N2 | (A)'s strong convexity checked only at end points; a stalled run gives a false kill; `delta` a one-shot estimate (334-345) | held | convexity checked along every segment from the lowest end point to each other end point: `mu_lo > 0` at the midpoints, and `f` at the midpoint and quarter points at or below the chord plus `4 delta`; `delta` called an estimate and used as `2 delta` wherever noise enters (section 4) |
| N3 | Hessian step `1e-4 sigma_i` against the code's noise makes `mu` noise (336) | held: the Hessian error was near `delta / 1e-8` | steps derived from `delta`: `h_g = (3 delta)^(1/3)`, `h_H = (48 delta)^(1/4)` in units of `sigma_i`, from the central-difference error terms with `M3 = M4 = 2`; `eps_g` and `eps_mu` enter the bound as `|g| + eps_g` and `mu - eps_mu` (section 4) |
| N4 | G5's plants for (A) test a convex Gaussian only | held | G5 plant (d): a banana likelihood with one start stalled in the curved valley; (A)'s interval must contain the true profile or (A) must fail its checks (section 6) |
| N5 | an (A) run that failed its checks read NOT-READ with no fall to (B) (344) | held | a failed check falls to (B), printed with the check that failed (section 4) |
| N6 | `sigma(sum)`, the centre, the `0.370` and the `2.5 sigma` edges carried no interval | held | each carries an interval from the estimator's `Dchi2` bounds; a comparison that straddles its edge reads NOT-READ for that combination; a line's answer stands only if every way of settling its unread comparisons gives it, else NOT-READ (section 4) |
| N7 | item 15 quoted the ledger wager without saying whose it is | held | item 15: the wager is the organised portion's (`TIERS.md` section 4), moving `w` by at most `3.6e-5` at the Landauer share, hence `TIERS.md:238`; W-KILLED reads the fixed core at `w = -1` against a changing `w` at 5 sigma, which that portion cannot absorb |

misfits: M-LONE-READ-FOR-A-JOINT, M-READER-LEFT-OUT, M-JOINT-NOT-MEASURED, M-BAR-FROM-THE-READ,
M-RETRODICTION-AS-PREDICTION, M-KILL-DISSOLVED, M-SOLVED-THEN-PREDICTED, M-SCREEN-SCOPE-UNSTATED,
M-CONTROL-CANNOT-FAIL, M-LEGS-SHARE-A-FOOT, M-FIRST-HIT-TAKEN, M-REGIME, M-SPINE-UNREAD, M-PLANT-OBS, M-PLANT-SECTOR,
M-PROVENANCE-OVERREACH (each answered in section 9); M-LOOP-BLIND, M-COND-PROBE, M-BARE-CHARGE (contacted by word only, section 9).

witness: `masses_at_m1` (`NuMember.lean:161`, the sum's arithmetic at `m1 = 2.2404`).
witness: `neutrino_gaps` (`EndToEnd.lean:991`, the rule's masses given `Owed.m1_link`).
witness: `end_to_end` (`EndToEnd.lean:2243`, the sum bounds given `Owed.m1_link`).
witness: `lambda_cell_area` (`StraightLine.lean:1999`, the count of frames with `w = -1` in its definitions).
The stake reads the position these theorems name; it tests no theorem of them.
