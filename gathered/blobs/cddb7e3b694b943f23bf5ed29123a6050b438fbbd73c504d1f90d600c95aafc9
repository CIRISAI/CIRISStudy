# DE-NU-1 stake: dark energy that does not change and the neutrino sum, one bet, read on DESI's third release. DRAFT 2, not frozen

DRAFT 2, not frozen. Draft 1 was written 2026-12-19 in a scratch folder from the record on `docs/clean-paper` at
`1071ab8b`; this text was mended the same day, after three adversarial reviews by its author (section 12), on branch
`forward/predict-de-nu` from `origin/main` at `664868fe`. No one else has reviewed it. Next: an independent read of
the mend on a different model, then the prereg audit, then the freeze (the research lead's standing approval of
2026-12-19 covers freezing after that process). Nothing after arXiv:2607.27410v3 was opened while writing it. It
changes nothing frozen: `NU_GAPS1_STAKE.md` keeps the gap ratio, the two gaps and the ordering. No Lean or cargo build
was run for it; every Lean place below is in the checked tree (imported by `lean/CIRISHolon.lean`) and is cited as it
stands, taken as generated, not re-checked.

## WHY THIS WORK

M-1 (sustainable adaptive coherence for diverse sentient beings) is served by CIRISHolon's mission ("when two walkers
meet and separate, how much of their shared history do we need to predict what happens next?"), which is served by
the study holon-unify ("Does one rule of the walk give the particles' masses and the strengths of the forces?"),
which is served by the clean paper's Predict section (`papers/drafts/CLEAN_PAPER.md:305`), whose only prediction
about nature frozen before its measurement is NU-GAPS-1. **This stake serves that section by fixing, before the
deciding release, the frame's answer on dark energy and the neutrino sum as one bet, with bars derived from the
release's own precision, so that one more no-input row can be read as a test and not as a fit after the data.** The
record wrote the reading (`conformance/unify/COSMOLOGY_THRESHOLDS_RULINGS.md:102-103`): "a sum returning to `61` meV
in a fixed-dark-energy fit and no 5 sigma for a changing `w`"; campaign 142 asks that the frame's answer be on the
record "before the survey's changing `w` reaches or misses 5 sigma" (`CAMPAIGNS.md:953-957`).

## The stake block

```
task: C-DE-NU (paper section 5; campaigns 142 and 58 beside it; not a task on the GANTT route to M4)
experiment: none (a read of published numbers and published chains)
status: DRAFT 2, not frozen; three self-reviews applied (section 12); independent read, prereg audit, freeze owed
kind: NATURE (decided by a survey release)
reference release: DESI's third data release, its first cosmology results posted after the freeze commit (section 4)
rule.W.answers: W-NOT-READ | W-KILLED | W-TENSION | W-HIT | W-CONSISTENT
rule.SUM.answers: SUM-NOT-READ | SUM-KILLED | SUM-HIT | SUM-CONSISTENT
rule.FLOOR.answers: FLOOR-NOT-READ | FLOOR-PRESSED | FLOOR-CLEAR   (reported; moves nothing)
rule.JOINT.answers: JOINT-NOT-READ | JOINT-EXCLUDED | JOINT-HIT | JOINT-CONSISTENT
rule.ONE-EXCESS.answers: ONE-EXCESS-NOT-READ | ONE-EXCESS-HOLDS | ONE-EXCESS-SPLIT   (reported; moves nothing)
chance: W-HIT and JOINT-HIT from the release's own covariance, printed with the read (section 5); SUM-HIT needs
        sigma(sum) <= 0.369 meV, which no release in view reaches
runs: 1 read by two readers from the same sources (G4); the chain reads by one instrument written after the freeze
      and convicted on G5's plants before the release is opened
```

## 1. The question

When DESI's third release posts its cosmology: with the frame's dark energy held at `w = -1` and its three neutrinos
at the sum it fixes, is the pair `(w = -1, sum)` still allowed, read as one point in the release's own fit, and does
each half stand on its own line?

## 2. Seen before this was written (all of it)

Every comparison the record has made with DESI DR1, DR2, a later DESI paper or Planck on `w` or the sum:

- **The rulings of 2026-12-09** (`conformance/unify/COSMOLOGY_THRESHOLDS_RULINGS.md`, whole): R1 (independent: a data
  set differs on at least one side), R2 (the collaboration's own figure for the sum), R3 (a changing `w` established
  at 5 sigma in each of two independent combinations, the lower of the collaboration's figure and a published
  re-analysis), R4 (the sum's bar as fixed: outside `60.6` to `62.1` meV at 5 sigma with the gaps held, in two
  independent combinations; a bound that also excludes `58.75` meV presses every theory alike).
- **A changing `w`:** `2.7` sigma (distances with the CMB) and `3.2` sigma (with supernovae), arXiv:2607.27410v3,
  abstract; `3.1` to `4.2` sigma, DR2, arXiv:2503.14738; `1.1` to `2.3` sigma in the re-analysis arXiv:2508.10514
  (rulings, lines 36-38).
- **DR2's central `(w0, wa)` with errors**, four combinations, held in `conformance/omega/cosmos_two_portion.py:199-200`:
  DESI+CMB `(-0.42 +- 0.21, -1.75 +- 0.58)`; +Pantheon+ `(-0.838 +- 0.055, -0.62 +- 0.205)`; +Union3
  `(-0.667 +- 0.088, -1.09 +- 0.29)`; +DESY5 `(-0.752 +- 0.057, -0.86 +- 0.215)`; their correlation assumed `-0.9`
  (`conformance/review_ledger/OMEGA.md`, row A4). Taken as generated, not re-checked against the paper.
- **The two-portion and base fits to DR2** (`conformance/omega/COSMOS_TWO_PORTION.md` sections 1-3; `COSMOS_BASE.md`
  section 9, readings A and B with `chi2` on DR2 `8.039`, `8.665`, constant `10.603`; `TIERS.md:230-240`, DR2's shape
  `Dchi2 = -2.13` against a constant); `COSMOS_BOUND_FREE.md` section 8 (a draft stake, not frozen); the "staked bound,
  UNREAD" of `TIERS.md:242-246` (about `0.03` on `1 + w` today if the organised portion is tied to collapsed
  structure; a note not on the main branch; no fit made).
- **The sum's bounds at 95 %, fixed dark energy, free to zero:** `64.2` meV (DR2 with the CMB), `56.5` and `59.2` meV
  (arXiv:2607.27410v3 without and with the Lyman-alpha full shape), `65.4` meV (with a supernova sample); with dark
  energy free, `166` and `128` meV (rulings, lines 22-34); Planck 2018 alone "sum m_nu < 0.12 eV" and
  "N_eff = 2.99 +- 0.17" (`conformance/unify/NU_WORDS_NOTE.md:37`). The oscillation floor with JUNO's gaps,
  `58.75` meV (`58.42` to `59.08`).
- **NU-GAPS-1 R3** (`conformance/omega/NU_GAPS1_STAKE.md:63-75`): with the fourth state at `3.602` meV the sum is
  `64.972` meV against DR2's `64.2`, and the light-species count (Planck, about 5 sigma). `NU_FOURTH_NOTE.md` reads
  that state as a light weak-charged state.
- **COSMO-POINT-1** (`conformance/unify/COSMO_POINT1_RESULTS.md`): the frame's background point, with `w = -1` and its
  three neutrinos, fits DR2's 13 distances at `Dchi2 = 3.753`, `p = 0.153`; Planck 2018's point (point P) reads
  `14.362` against the frame's `14.035`.
- **Draft 1 of this stake and its ranked list** (scratch, `predictions-freeze/`), and `CLEAN_PAPER.md` section 5.1.

So both numbers below were written after DR2, after arXiv:2607.27410v3 and after the Planck and COSMO-POINT-1
comparisons. Nothing read so far earns anything. What this stake can earn is only from a release dated after its
freeze commit.

## 3. What is fixed

| line | the number | its uncertainty, from the derivation | freedom | where |
|---|---|---|---|---|
| W | `w = -1` at every redshift | `abs(1 + w) <= 1e-4` (3a) | none; `w = -1` is held by hand (`EndToEnd.lean:142`), a derivation owed (campaign 142; 3a) | `lean/CIRISHolon/EndToEnd.lean:141-142`; `StraightLine.lean:1995-2002`; `TIERS.md:218-227` |
| SUM | `61.37` meV: masses `2.2404`, `8.9616`, `50.17` meV | `+- 0.41` meV (one sigma) from the measured dark energy, given the link (3b); the kill band `60.6` to `62.1` meV from the closed loop over the reader (3b) | given the link `m1 = rho_Lambda^(1/4)` (owed, `Owed.m1_link`, campaign 118), and given that the row at `12 - 6 sqrt 3` is not a light state (owed, `Owed.weak_light`, 118) | `lean/CIRISHolon/NuMember.lean:158-170`; `EndToEnd.lean:2278-2303`; `conformance/omega/FRAME_CHECKS1_RESULTS.md:37-48` |
| ordering | normal | — | none | `NU_GAPS1_STAKE.md` (staked there, not here) |

### 3a. The freedom of `w = -1` (settled by reading; flagged for the research lead)

The record says two things.

- **Derived.** `CLAUDE.md:122`, under "Derived, on the record": "dark energy (`w = -1`, the count of frames, and the
  cell at `4 sqrt(ln 2) / 3 = 1.110` Planck lengths, the step's one word counted whole, `ClosedGroup.lean` and
  `conformance/unify/CLOSED_GROUP.md`)". `STEELMAN.md:683`: "derived: `w = -1`, and dark energy as a count of
  frames".
- **By hand, its derivation owed.** `lean/CIRISHolon/EndToEnd.lean:141-142`: "dark energy. Lean: `link_ground`
  (Step11: the cell's width, the horizon-heat identity, two portions), `cell_from_one_word`. By hand: `w = -1`,
  `3 / N^2`, `0.685`." `lean/CIRISHolon/StraightLine.lean:1995-1996` (`lambda_cell_area`): "Taking the de Sitter
  relations as the definitions". `conformance/omega/FRAME_DERIVE1_RESULTS.md:53-55`, under "What is still owed": "B:
  why the record's heat gravitates as a constant density, which is the frame's `w = -1` and is tested by the
  dark-energy surveys."

**The freedom the record supports:** none, and `w = -1` is no output of the walk on the record: of the two words
`CLAUDE.md` ("The maximal") allows for the frame, "derived" and "a derivation owed", the record supports the second
(campaign 142; `FRAME_DERIVE1_RESULTS.md:53-55`, "What is still owed", B), and the chain holds it
"by hand" (`EndToEnd.lean:142`). What the record derives is the count `Lambda x cell area = 3 / N^2` and
the share `(n / N)^2` from the de Sitter relations, which already hold `w = -1`. This stake reads
`w = -1` as the frame's position, staked, and claims no derivation of it. **For the research lead:** `CLAUDE.md:122`
and `STEELMAN.md:683` call `w = -1` derived, against `EndToEnd.lean:142`, `StraightLine.lean:1995` and
`FRAME_DERIVE1_RESULTS.md:55`; this stake does not edit either text. `STEELMAN.md:852-853` also lists "dark energy
with `w = -1`" as "Shared, and so not tests of frames", while the rulings (lines 105-108) say a changing `w`
"separates in one direction". Both are taken here: a W-HIT is shared with a smooth universe holding a constant and
separates nothing; a W-KILLED separates in one direction, because a smooth theory absorbs a changing `w` and the frame
cannot.

**Its uncertainty.** `1 + w = share x (1 + w_organised)` for any growth law (`COSMOS_TWO_PORTION.md:57-59`), with the
organised share `1e-4` to `1e-11.8` of dark energy (`TIERS.md:219-221`; rulings, line 9). The record's admitted laws
L1-L6 give `abs(1 + w_organised)` today of at most `0.537` (L3, `w = -0.463`; `COSMOS_TWO_PORTION.md`, section 2), so
`abs(1 + w(0)) <= 5.4e-5`; at other redshifts the record gives no bound on `w_organised`, and `abs(1 + w_organised)
<= 1` is this stake's stated assumption there, giving `abs(1 + w) <= 1e-4`. Both are three orders below any width a
release in view prints; on every read below the frame's point is `(w0, wa) = (-1, 0)`.

### 3b. The sum's number and its band (settled by reading)

- **NU-GAPS-1 removed the band** (`NU_GAPS1_STAKE.md:119-120`, "What the review changed", item 2): "The `m1` band
  (`1.63` to `2.81` meV), which had no source in the record and made R2 untestable, is removed; R2 is read at the
  identity value".
- **The rulings of 2026-12-09 restored it** (`COSMOLOGY_THRESHOLDS_RULINGS.md:83-86`): "The session said the band
  behind the edge was unsourced, quoting `NU_GAPS1_STAKE.md` ('had no source in the record'). The band has a source,
  the closed loop across tan beta, in `FRAME_CHECKS1_RESULTS.md`, four days older than that stake." The bar as fixed
  (lines 88-91) and `STEELMAN.md:919-922` use `60.6` to `62.1` meV.

**This stake takes both, in two roles, and says why.** The number is `61.37` meV at the identity value
(`m1 = 2.2404` meV), as NU-GAPS-1 R2 and `NuMember.masses_at_m1` hold it; NU-GAPS-1's removal stands for that stake's
R2 and is not reopened here. The kill line is the band `60.593` to `62.115` meV (`FRAME_CHECKS1_RESULTS.md:41-43`,
the closed loop at tan beta `48.9`, `50`, `55`), because the later ruling found the band's source, corrected the
"no source" statement in so many words, and fixed the bar on it with the research lead's approval (line 95-96,
"excellent, that wording seems sound"). The two are different quantities: the band is the spread of the closed loop,
where the lightest neutrino is computed from the walk and the join with the measured horizon left out of the loop, over the reader's tan
beta; the point is the lightest put equal to the measured dark-energy scale.

**The point's own uncertainty, given the link.** The sum is `(1 + 4 + 12 + 6 sqrt 3) m1 = 27.3923 m1`
(`NuMember.lean:161-170`), and `m1 = rho_Lambda^(1/4)` with `ln rho_Lambda` measured to `0.0267`
(`COSMO_POINT1_RESULTS.md`, the graded covariance; taken as generated, not re-checked), so one sigma on the sum is
`61.37 x 0.0267 / 4 = 0.41` meV, inside the band.

**The sum's freedom: given that link.** That the lightest neutrino equals `rho_Lambda^(1/4)` is owed
(`EndToEnd.lean:326-328` and `:472-473`, `Owed.m1_link`, campaign 118; `NU_MEMBER_NOTE.md:70-73`, "The derivation of
that link is owed with the sign"). The walk's own value, `1.61` meV, is not used (`NU_GAPS1_STAKE.md:25-29`); that the
identity value is used is a choice the record states. A second condition: the sum counts three states. The rule
also forces a state at `(12 - 6 sqrt 3) m1 = 3.602` meV (`NU_GAPS1_STAKE.md`, R3), which `NU_FOURTH_NOTE.md` reads as
a light weak-charged state; that it is not a light weak-read state is owed (`EndToEnd.lean:136-137`,
`Owed.weak_light`, 118). If it were a light relic the cosmological sum would be `64.972` meV and the light species
four; this stake does not stake that case, and its SUM line is the three-state sum, given both owed conditions.

## 4. The read

- **Reference release.** The DESI collaboration's first paper or set of papers posted the same day, after the freeze
  commit, that reports from its third data release (a) the significance of a changing `w` against `w = -1` for at
  least two combinations of data and (b) a bound or posterior on the neutrino sum with fixed dark energy. The version
  posted first counts; later revisions do not reopen it. A release by another survey (Euclid, for one) is reported
  beside and decides no line.
- **Combinations.** Each combination the release publishes among: C1 DESI with the CMB; C2, C3, C4 the same with each
  supernova set it publishes (Pantheon+, Union3, DESY5 or their successors, as the release names them). Independent
  under R1 when a data set differs on at least one side.
- **W's figure (R3).** The lower of the collaboration's figure and the lowest published re-analysis of the same
  release posted within the window the research lead rules at freeze (section 11). Until the window closes, W is
  read on the collaboration's figure and marked provisional.
- **The sum's convention (R4).** With the measured gaps held: normal ordering, sum `>= 58.75` meV. A fit with the sum
  free to zero is read for line FLOOR only.
- **The reader, named and kept** (M-READER-LEFT-OUT). The reader is the collaboration's own fit: its likelihoods, its
  CMB likelihood, its parametrization `(w0, wa)`, its priors and its published chains. One chain set per combination
  is read for all of W, SUM and JOINT (a kept reader, not a fresh fit for each line). Every parameter the frame does
  not fix here (`Omega_m`, `H0`, `omega_b`, the rest) is left free and profiled, as the release fits it; COSMO-POINT-1
  fixed them, this stake does not. What the reader drops, printed with the read: the frame's own perturbations (the
  standard ones are used; computing the frame's is campaign 58), any fourth light state (3b), and any prior that puts
  weight below `58.75` meV.
- **Chain reads.** Where a line needs a point's `Dchi2`, it is read from the release's published chains or likelihood
  as `-2 ln` of the profile likelihood relative to its maximum over the prior's range. The instrument that does this
  is written after the freeze and before the release is opened, and it must pass G5 first. Where the release
  publishes neither chains nor likelihood for a fit, that line reads NOT-READ for that combination, and that is said.

## 5. Rules, exactly one answer per line

The 5 sigma bars are R3's and R4's (the research lead's). The 3 sigma bar for a hit is the record's convention
(`NU_GAPS1_STAKE.md:86`, "Three sigma is the convention here"). Every bar on precision is computed from the
release's own covariance at the read; the expected precision of the third release is not on the record
(`COSMOS_BASE.md:248`, "DR3's errors are smaller, by how much is not on the record"), so no width is assumed. For
`k` parameters, 5 sigma is `Dchi2 >= 25.00` (`k = 1`), `28.74` (`k = 2`), `31.81` (`k = 3`); 3 sigma is `9.00`,
`11.83`, `14.16` (two-sided tail `5.733e-7` and `2.700e-3`).

**Line W** (the first that applies):

- **W-NOT-READ.** No reference release, or a gate (G1, G2, G3, G4) red.
- **W-KILLED.** A changing `w` at 5 sigma or more in each of two independent combinations, by R3's figure. Ends the
  frame's dark energy as written (`STEELMAN.md:929-932`).
- **W-TENSION.** 3 sigma or more in some combination, and W-KILLED does not fire. Reported; earns nothing.
- **W-HIT.** Under 3 sigma in every combination read, **and** the release could have killed: with the release's own
  `(w0, wa)` covariance for that combination, DR2's central point for the same combination
  (`cosmos_two_portion.py:199-200`) stands at `Dchi2 >= 28.74` from `(-1, 0)`, in at least two independent
  combinations. A test that could have failed did not; no branch confirms the frame, and the hit is shared with a
  smooth universe holding a constant (3a). The chance of W-HIT if DR2's centre were true is the probability, under the
  release's covariance, that a noncentral `chi2` with 2 degrees of freedom and that point's `Dchi2` falls under
  `11.83`; printed with the read for each combination.
- **W-CONSISTENT.** Under 3 sigma everywhere, and the release could not have killed. Reported; earns nothing.

**Line SUM** (gaps held):

- **SUM-NOT-READ.** No reference release, no gaps-held fit with chains or likelihood published, or a gate red.
- **SUM-KILLED.** In each of two independent combinations, the fixed-`w` gaps-held fit puts every point of
  `60.593` to `62.115` meV at `Dchi2 >= 25.00` (R4). Ends the join (`STEELMAN.md:918-922`).
- **SUM-HIT.** The release's `sigma(sum) <= 0.369` meV, and the band not at `Dchi2 >= 9.00` in any combination. The
  bar is where the release could have killed: a true sum at the floor `58.75` meV would put the band's near edge
  `60.593` at 5 sigma only when `sigma <= (60.593 - 58.75) / 5`. Not reachable on any release in view: today's
  95 % widths are near `30` meV (rulings, line 77).
- **SUM-CONSISTENT.** Anything else. Reported; earns nothing.

**Line FLOOR** (reported; moves nothing): FLOOR-NOT-READ with no free-to-zero fixed-`w` bound published;
FLOOR-PRESSED when the collaboration's 95 % bound with the sum free to zero is below `58.75` meV in some combination
(it presses every theory with the measured gaps alike, R4); FLOOR-CLEAR otherwise.

**Line JOINT** (the pair as one point; M-LONE-READ-FOR-A-JOINT). The frame's point is the segment
`P = {w0 = -1, wa = 0, sum in [60.593, 62.115] meV}`. It is read in the release's fit with `w0`, `wa` and the sum free
together, gaps held (the fit in which the record's `166` and `128` meV were seen), as the smallest `Dchi2` over `P`,
3 parameters.

- **JOINT-NOT-READ.** No such fit with chains or likelihood published, or a gate red.
- **JOINT-EXCLUDED.** The smallest `Dchi2` over `P` is `>= 31.81` in each of two independent combinations. The
  record calls the two numbers "one position" (rulings, lines 98-103), so this is that position excluded. Whether it
  ends the frame where W-KILLED and SUM-KILLED each do not is the research lead's to rule before the freeze
  (section 11); until ruled it is reported as the pair excluded and ends nothing by itself.
- **JOINT-HIT.** The smallest `Dchi2` over `P` is under `14.16` in every combination read, **and** W-HIT's
  could-have-killed condition holds. Its chance is W-HIT's, printed with it. No branch confirms the frame.
- **JOINT-CONSISTENT.** Anything else. Reported; earns nothing.

**Line ONE-EXCESS** (reported; moves nothing). The record's reading that the pull toward a sum below the floor and
the hint of a changing `w` are "the same excess in the same data, and with `w = -1` both go" (rulings, lines
101-103) is a statement about the data, read per combination:

- **ONE-EXCESS-NOT-READ.** W or FLOOR not read.
- **ONE-EXCESS-SPLIT.** In some combination one pull stays while the other goes: a changing `w` under 3 sigma while
  the free-to-zero fixed-`w` 95 % bound stays below `58.75` meV, or a changing `w` at 3 sigma or more while that
  bound is above `61.37` meV.
- **ONE-EXCESS-HOLDS.** Otherwise.

## 6. Gates, each with a planted fault

| gate | what it checks | planted fault it must convict |
|---|---|---|
| G1 date | the reference release is DESI's, posted after the freeze commit, first version | a copy of arXiv:2607.27410v3 relabelled as the third release |
| G2 independence | each pair counted under R1 differs in a data set on one side | two combinations sharing every data set, one run with a different likelihood code |
| G3 convention | W read against `w = -1` as the collaboration states it; SUM and JOINT with the gaps held | a free-to-zero sum bound offered as gaps-held; a `(w0, wa)` significance quoted under a changed prior |
| G4 transcription | each number copied twice by two readers from the release, equal to the last digit printed | one reader's copy with one digit changed |
| G5 chain read | the instrument's `Dchi2` at a point, from a chain | a synthetic Gaussian chain in `(w0, wa, sum)` with known covariance: `Dchi2` at `P` returned to `1e-3` of the exact value; a chain whose sum prior is cut at zero must be refused as not gaps-held |

## 7. What would kill it

W-KILLED, or SUM-KILLED, or an established inverted ordering (NU-GAPS-1's branch, not read here). W-KILLED ends the
frame's dark energy as written (`STEELMAN.md:929-932`); SUM-KILLED ends the join (`STEELMAN.md:918-922`).
JOINT-EXCLUDED is the pair excluded; whether it kills is owed to the research lead (section 11).

## 8. The three relational misfits, for a prediction about nature (`conformance/gravity/MISFITS.md:96-98`)

- **M-LONE-READ-FOR-A-JOINT** ("before a freeze, show that one thing alone can hold the quantity staked, or stake the
  set"). The set is staked. The record calls `w` and the sum one bet (rulings, lines 98-103), and in the survey's fits
  they are correlated: with `w` free the sum's bound moves from `64.2` to `166` meV. Neither number alone holds the
  bet, so line JOINT reads the pair as one point of the three-parameter fit, with their correlation kept; W and SUM
  are read beside it, each as the lead's own clause. Draft 1's joint line was a conjunction of two lone reads; it is
  replaced (section 12, R2.1).
- **M-READER-LEFT-OUT** ("name the reader, say whether it is kept or fresh, and say what is dropped"). Named in
  section 4: the collaboration's fit and chains, one kept chain set per combination for all lines; dropped and
  printed: the frame's own perturbations (campaign 58), a fourth light state, prior weight below the floor.
- **M-JOINT-NOT-MEASURED** ("take three reads, each with its reader, order or setting changed, and measure the joint
  ... where nobody measured it, say so"). Three readers at least: C1 and C1 with each supernova set, each a reader with
  one data set changed, and line JOINT read on each. Their joint is not measured by anyone: the supernova sets share
  low-redshift supernovae and are not published combined, and two combinations that are independent under R1 still
  share DESI and the CMB, whose correlation across combinations no release publishes. This stake reads R1 as ruled and
  says here, and at the read, that the joint of the three readers is not measured.

## 9. What it does not claim

That `w = -1` is derived on the walk (owed: `FRAME_DERIVE1_RESULTS.md:55`, campaign 142); that the lightest neutrino
equals the dark-energy scale (owed: `Owed.m1_link`, 118); that the row at `12 - 6 sqrt 3` is not a light state (owed:
`Owed.weak_light`, 118); the frame's own perturbations (58). A hit earns only that a test that could fail did not.
Campaign 142's `w(z)`, if written later, is a new stake and does not reopen this one. If frozen, this stake leaves
`COSMOS_BASE.md` section 9 unfrozen; whether that answers ledger row A5b (`conformance/review_ledger/OMEGA.md`) is the
research lead's.

## 10. What the Lean spine settles, and what it does not (M-SPINE-UNREAD)

All in the checked tree on `664868fe` (imported by `lean/CIRISHolon.lean`; built by `.github/workflows/verify.yml`);
no build was run for this stake; cited as they stand, taken as generated, not re-checked.

| theorem | file:line | assumes | concludes |
|---|---|---|---|
| `NuMember.masses_at_m1` | `NuMember.lean:161-170` | nothing; `m1` is the definition `2.2404` (`:158`) | `4 m1 = 8.9616`; `50.16 < (12 + 6 sqrt 3) m1 < 50.18`; `61.36 < m1 + 4 m1 + (12 + 6 sqrt 3) m1 < 61.38` (arithmetic) |
| `EndToEnd.neutrino_gaps` | `EndToEnd.lean:991-1002` | `m : Measured`, `o : Owed m e` (uses `o.m1_link`, `m.rhoQ_pos`) | the rule's masses at its three patterns are `m1`, `4 m1`, `(12 + 6 sqrt 3) m1` and the gap ratio is in `(33.36, 33.362)`; which neutrino takes which pattern is owed (`weak_light`) |
| `EndToEnd.end_to_end`, last clauses | `EndToEnd.lean:2243`, `:2278-2303` | `Ruled`, `Measured` (`rhoQ_value : rhoQ = 2.2404`, `:331`), `EngineRead`, `Owed` (`m1_link : m1 = m.rhoQ`, `:473`) | `61.36 < o.m1 + 4 o.m1 + (12 + 6 sqrt 3) o.m1 < 61.38`, by rewriting `m1_link` and `rhoQ_value` into `masses_at_m1` |
| `StraightLine.lambda_cell_area` | `StraightLine.lean:1999-2002` | `ℓ ≠ 0`, `N ≠ 0`, and the de Sitter relations taken as definitions (`:1995-1998`) | `Lambda ℓ^2 = 3 / N^2`, `Omega_Lambda = (n / N)^2` (algebra) |
| `StraightLine.two_portions` | `StraightLine.lean:1987-1994` | a held map and a closed map on the same step | the pair is closed (structure; no equation of state) |
| `StraightLine.step11_cell_and_two_portions` | `StraightLine.lean:2015-2026` | none beyond the definitions | `Step11`: cell width, `cellWidth 1 = 2`, the horizon-heat identity (`horizon_heat`, `:1979`), two portions |

**What the proofs do not reach.** `w = -1`: no theorem concludes it; it sits in the definitions of
`lambda_cell_area`. The link `m1 = rho_Lambda^(1/4)`: a field of `Owed`, met by any value with the property
(`EndToEnd.lean:460-461`). That the row at `12 - 6 sqrt 3` is not light (`weak_light`). The band `60.6` to `62.1` meV
(an engine run, `FRAME_CHECKS1_RUN.txt`, not Lean). The point's `0.41` meV (from the measured dark energy). Every survey read. So the
stake tests nothing the spine has proved: the arithmetic of the sum is settled and is not a test; what the release
can test is the position and the owed link.

## 11. Owed before a freeze (each named; the first three are the research lead's)

1. The re-analysis window for R3 (a blank for the lead).
2. Whether JOINT-EXCLUDED ends the frame (a ruling for the lead; until it, the pair excluded ends nothing by itself).
3. The wording of `w = -1`'s freedom: "derived" (`CLAUDE.md:122`, `STEELMAN.md:683`) or "by hand, derivation owed"
   (`EndToEnd.lean:142`, `FRAME_DERIVE1_RESULTS.md:55`); this stake takes the second.
4. A check, by title and date only, that no DESI third-release cosmology was posted before the freeze commit; if one
   was, it goes into section 2 and the stake is not frozen as written.
5. The independent read of this mend (a different model), then the prereg audit.

## 12. The three reviews and what each changed

All three by this draft's author, 2026-12-19, adversarially, on draft 1; none by another person or model.

**Review 1, the numbers and their derivation.**
1. Draft 1 took `abs(1 + w_organised) <= 1` as its largest without a source. Mended: the record's laws give at most
   `0.537` today (`5.4e-5` on `1 + w(0)`); `<= 1` elsewhere is stated as this stake's assumption (3a).
2. W's freedom "none" stood beside "By hand" in the same row. Mended: 3a quotes both sides and states the freedom the
   record supports, flagged for the lead.
3. The sum's uncertainty mixed the closed loop's band with the identity value's point. Mended: two roles, two numbers,
   both cited; the point's own `0.41` meV from the measured dark energy (3b).
4. The fourth state (NU-GAPS-1 R3; `NU_FOURTH_NOTE.md`) was missing; it would make the sum `64.972` meV. Mended: the
   sum's freedom is given the link and given `Owed.weak_light` (3b).
5. SUM-HIT's `0.87` meV was three sigma from the floor while W-HIT was "could have killed" at 5 sigma. Mended: both on
   could-have-killed; `0.369` meV.
6. "5 sigma" for a sum is not a number the collaboration prints. Mended: read as a profile `Dchi2 >= 25` from chains,
   NOT-READ where none are published (section 4).

**Review 2, the relational misfits.**
1. The joint line was a conjunction of two lone reads, not a statement about the pair. Mended: line JOINT reads the
   pair as one point of the three-parameter fit, correlation kept; the record's "one excess" moved to its own reported
   line.
2. The reader was named but not said kept or fresh, and what it drops was partial. Mended: one kept chain set per
   combination; drops listed (section 4).
3. "Their joint is what R1 and R3 ask" answered the misfit with the ruling. Mended: the joint of the readers is said
   to be measured by no one, and why (section 8).

**Review 3, the procedure.**
1. "The survey collaboration" named no survey. Mended: DESI; another survey decides no line.
2. The seen list lacked DR2's central `(w0, wa)`, Planck's sum and species count, NU-GAPS-1 R3's `64.972`, the TIERS
   staked bound and the bound-free draft. Mended: section 2.
3. "Supersedes `COSMOS_BASE.md` section 9" decided a question the ledger holds open for the lead (A5b). Mended:
   the stake leaves it unfrozen and the answer to A5b is the lead's (section 9).
4. The chain reads had no gate. Mended: G5 with two plants.
5. W-HIT earned standing without saying a constant is shared with a smooth universe (`STEELMAN.md:852-853`). Mended:
   said in 3a and in W-HIT.
