# HALF-1: a force's coupling as the half, read at the partner scale alpha_em fixes and at the two couplings there

**FROZEN 2026-12-13, committed alone.** Reviewed once by a fresh agent (`half1_prefreeze/REVIEW.md`, verdict
FIX-THEN-FREEZE); every blocker, fault and note is answered in one pass ("What the review changed", at the end).
The text as reviewed is `half1_prefreeze/STAKE_DRAFT_as_reviewed.md`. No code for this stake exists and the engine has
not been run at the staked coupling. Campaign 136 (the gauge couplings' row), with 130. Records will be
`conformance/unify/half1_runs/`.

**Written with these numbers in view** (all on the record, none made for this stake): the one-coupling run of
TABLE-ROWS-2 (`conformance/unify/table_rows2/one_coupling.txt`): at the horizon's meeting scale `1.3530e16` GeV the
coupling that reproduces `1/alpha_em(M_Z) = 127.951` is `1/alpha_U = 25.2511`, giving `sin^2 theta_W = 0.23165` and
`alpha_s = 0.11793`; the same at `1.4938e16`, `1.08e16` and `1.86e16`; RUNNING-1's `1/alpha_U = 25.179` at 1 TeV and
`26.025` at 3 TeV (`RUNNING1_RESULTS.md`). **`8 pi = 25.1327` was in view beside those `25.18` and `25.25` when H2 was
formed.** The look-elsewhere count, stated with that disclosure: in `[25.0, 25.4]` there are four simple values of
`1/alpha_U`, `25`, `101/4 = 25.25`, `76/3 = 25.333` and `8 pi = 25.133` (rationals with denominator up to 4, one integer
multiple of `pi`, `4 pi / g^2` with `g^2 = p/q`, `q <= 6`), plus one contrived form, `pi^3 - 6 = 25.006` (review, N2).
The same lines are printed at `25`, `101/4` and `76/3` (section 6), so a met line for `8 pi` carries weight where those
miss. The drafter's one-loop arithmetic from the record's rows, with the review's slopes, is in section 5. Every
comparison with a number already on the record is arithmetic and counts zero. What this stake reads is new: the
engine's run at a coupling fixed in advance, with one gauge coupling measured.

**Prior art, credited.** The meeting of the gauge couplings at two orders with a common partner threshold is
`PRIOR_ART.md` C23, a convergent finding (Langacker and Polonsky, 1993; PDG 2024, "Grand Unified Theories").
`sin^2 theta_W = 3/8` where the couplings meet, from the same sums over a generation, is Georgi, Quinn and Weinberg
(1974), and the sixteen as one home of a generation is Georgi, and Fritzsch and Minkowski (1975): `PRIOR_ART.md` C9,
convergent findings. The coefficients are Martin and Vaughn (`RUNNING1_RESULTS.md` line 62). From memory, to be opened
at their sources before any page cites them: Dimopoulos, Raby and Wilczek, and Amaldi, de Boer and Furstenau, for the
meeting itself; a unified coupling fixed by a rule and not by a measurement in string unification (Kaplunovsky; Dienes),
and in the reduction of couplings (Kubo, Mondragon and Zoupanos), which relates Yukawa couplings to `g` and not `g` to
a number; Montonen and Olive self-duality, whose self-dual point is `g^2 = 4 pi`, `alpha = 1`, not this value; the
heterotic string-scale relation between `g_string`, `M_string` and `M_Pl` (Ginsparg 1987; Kaplunovsky 1988), which
fixes the scale given the coupling and not the coupling; and, as the precedent for a simple closed form of a coupling,
the numerology of `1/alpha = 137` (Eddington; Wyler 1969), which goes into `PRIOR_ART.md` as one line beside the
look-elsewhere count. Neither the drafter nor the reviewer knows a prior statement that the unified coupling is
`g^2 = 1/2`; `PRIOR_ART.md` is searched again before any page calls it new.

## 0. The spine and the record, read first (each with only what it proves)

- `CIRISHolon.Locks.sixteen_charge_sq` (`lean/CIRISHolon/Locks.lean`, on this branch): the sixteen's squared charge sums
  to `16/3`.
- `CIRISHolon.Whole.isospin_sq` (`lean/CIRISHolon/Whole.lean`, on main since pull request 381 and on this branch): the
  sixteen's squared weak isospin sums to `2`. `Whole.forces_alike`: three fifths of the sixteen's squared
  hypercharge sums to the same `2`.
- `CIRISHolon.Whole.whole_of_sixteen` (same file): for rationals `g2` and `e2`, if `g2` times the sixteen's squared
  isospin sum is `1` and `e2` times their squared charge sum is `1`, then `g2 = 1/2`, `e2 = 3/16` and `e2 = g2 (3/8)`.
  It proves the counts under that hypothesis; that a coupling is such a share is not in it. `Whole.inverse_couplings`:
  `4 pi / (1/2) = 8 pi`. `Whole.eight_pi_window`: `25.1327 < 8 pi < 25.1328`.
- `RUNNING1_RESULTS.md`: the staked verdict is MISS-SCALE-LOW at 3 TeV (line 7; `M_U = 1.0437e16` GeV against the
  epoch's lower edge `1.25e16`, with `D = -0.127` inside its band by a factor 5.4). The meeting falls inside the epoch
  `[1.25e16, 1.85e16]` for `m_S` between `522` and `1724` GeV (line 11).
- `TABLE_ROWS2_RESULTS.md`, (b): started from the meeting scale `1.353e16` GeV and fixed by `alpha_em(M_Z)` alone, the
  engine gives `sin^2 theta_W = 0.2317` and `alpha_s = 0.1179`: one coupling measured.
- The meeting scale's provenance: the literal `1.353e16` in `table_rows1/next.mjs` line 11, with `m1 = 174.10^2 / MU`,
  printed as `m1 2.240 meV` in `table_rows1/next.txt` line 4, and in `one_coupling.rs` line 18. It is `v_u^2 / m1` with
  `m1 = 2.2404` meV, in the regime "unit Dirac coupling, `v_u = 174.10`" GeV; it moves with the engine's Dirac
  coupling (`TABLE_ROWS2_RESULTS.md` line 42, campaign 130). `TABLE_ROWS1_NOTE.md` section 5b, item 2: the chain
  `rho_Lambda^(1/4) = v_u^2 / M` can be spent once; HALF-1 spends it on `M`, which is consistent with that item.

This stake tests none of these. It reads the engine at the coupling H2 names.

## 1. The question

**H2, the half.** At the meeting scale the horizon gives, `M_h = 1.353e16` GeV, the unified gauge coupling is

```
g_U^2 = 1/2,   1/alpha_U = 4 pi / g_U^2 = 8 pi = 25.132741228718345   (bits 0x403921FB54442D18)
```

as the engine's coupling above the partner scale, its DR-bar coupling, at `M_h`, with no threshold at `M_h`.

H2 is a statement about one number. Its reading in the frame is the whole on the sixteen (`Whole.whole_of_sixteen`,
section 0): the sixteen words' squared couplings to one force sum to one whole, and the sixteen's squared isospin sums to
`2`, so a force's coupling squared is `1/2`; with the sixteen's squared charge `16/3` light's is `3/16` and the weak
angle `3/8`. That reading is not part of what this stake reads and is owed as a derivation (section 7).

**The count.** One gauge coupling is measured, `alpha_em(M_Z)`, and it fixes the partner scale. The meeting scale comes
from the horizon, the unified coupling from H2, and the tau fixes the one Yukawa. Two couplings and the partner scale are
read:

- **Line M.** `m_E`, the partner scale at which the engine's `1/alpha_em(M_Z)` is the measured `127.951`, against the
  frame's partner window.
- **Line W.** `sin^2 theta_W(M_Z)` at `m_E`.
- **Line S.** `alpha_s(M_Z)` at `m_E`.

## 2. Definitions

- **The engine**, as `engine/crates/holon-unify/examples/one_coupling.rs` calls it: for a point
  `p = Point::new(m_S, 50.0)` and `g = Gut { m_u: 1.353e16, inv_u: 8 pi }`, `y = solve_yu(p, g)` and
  `s = flow(p, g, [y; 3], 91.1876)`; `1/alpha_em = (5/3) s[0] + s[1]`, `sin^2 theta_W = s[1] / (1/alpha_em)`,
  `alpha_s = 1 / s[2]`. Its regime is RUNNING-1's and MASSES-1's: two orders in the running, one common partner scale
  `m_S` with tree-level matching, the scheme change MS-bar to DR-bar at `m_S` (`RUNNING1_STAKE.md` I5), no threshold at
  the meeting scale, the Standard Model stage with six-flavour gauge coefficients down to `M_Z`.
- **`m_E`**: the root in `m_S` of `1/alpha_em(M_Z) - 127.951` on `[300, 5000]` GeV, by bisection, 45 halvings, or fewer
  when the midpoint equals an end. The read takes the bisection's root; a bracket with no sign change gives no root.
- **The window** is ONE-CONTENT-1's partner window with supersymmetric dilution, stated there at tan beta 50
  (`ONE_CONTENT1_RESULTS.md` line 20): edges `832.7867929490566` GeV (bits `0x408A064B5A1A075F`) and
  `2764.3937694694214` GeV (bits `0x40A598C99C26E2A8`), read as those `f64` values (`ONE_CONTENT1_RUN.txt` line 15). It
  is the pre-image of the supersymmetric-dilution epoch `(1.07180e16, 1.58627e16)` under the engine's own bottom-up
  `M_U(m_S)` (`running::unification_scale` on `Config::stake`), and so it carries the measured `alpha_em` and
  `sin^2 theta_W` (`running.rs` lines 104 to 105 and 138; `ONE_CONTENT1_STAKE.md` line 76). Here the meeting scale is held
  at `M_h` for every `m_S`. Line M compares `m_E` with the window; no other line uses it.
- **The grid**, for the printed lines only: the 25 points `832.7867929490566 (2764.3937694694214 / 832.7867929490566)^(i / 24)`,
  `i = 0..24`.
- **tan beta is 50**, the record's reader, as in `one_coupling.rs`. The gauge couplings feel it at the second order
  only; the values at the tan beta THIRD-JOIN-1 fixes are printed beside if that stake's line T is read, taken from
  `conformance/unify/third_join1_runs/`.
- **The measured values**, as the record carries them (`RUNNING1_STAKE.md` I1, and `units.rs` lines 32 to 37, which label
  them PDG 2024: "Grand Unified Theories" Eqs. 93.4 and 93.5, and the QCD review with Eq. 93.9 for `alpha_s`):
  `1/alpha_em(M_Z) = 127.951 +- 0.009`, `sin^2 theta_W(M_Z) = 0.23122 +- 0.00004`, `alpha_s(M_Z) = 0.1179 +- 0.0009`.
  `one_coupling.rs` line 27 and `TABLE_ROWS2_RESULTS.md` line 40 print `0.1180` for `alpha_s`. The read uses `units.rs`'s
  constants; the figures are to be opened at the source before the read, by amendment if a figure moves.
- **The bar for lines W and S** is MASSES-1's rule with the engine's stated budget for its Standard Model stage,
  `1 %`: `MASSES1_STAKE.md` line 39 lists in its budget "the top-active Standard Model stage inherited from RUNNING1
  under `1 %`", with "**HIT**: the PDG interval (central value plus its quoted uncertainty) overlaps the band". For a
  coupling `X` read as `v` at `m_E`, with measured `c +- s`, the band is `[0.99 v, 1.01 v]`, and `X` meets when the band
  overlaps `[c - s, c + s]`. The bar was chosen with the forecast of section 5 in view, as the review asks.

## 3. Instrument, gates and checks (a red gate means no staked read is taken)

**Kernel tier.** None: the read is `holon-unify`'s running, with no kernel tier, read as RUNNING-1, MASSES-1 and
TABLE-ROWS-2 read it, through a new example `half1.rs`. It holds a copy of `one_coupling.rs`'s `at` and of its
bisection in `1/alpha_U` (60 halvings on `[20, 30]`), calls `gut(&p)` for line 3's meeting scale as
`one_coupling.rs` does, and calls `solve_yu` and `flow` for the read.

| gate | what it reads | green when |
|---|---|---|
| G-PIN | lines 3 to 6 of `table_rows2/one_coupling.txt`, reproduced by `half1.rs` with its copied `at` and bisection | each of the four lines equal as a string to the file's |
| G-BITS | the coupling the read is run at | its bits are `0x403921FB54442D18` |
| G-TAU | `solve_yu` at every point the read calls (the bisection's 45 or fewer points, `m_E`, the grid, the side lines) | the returned `y` lies strictly inside `(0.05, 1.5)`, and `f(y) = s[5] V_EW / sqrt 2 - lepton_mz(M_TAU_POLE)`, each from an `Ok` of `flow`, changes sign or vanishes between `y` and one of its neighbouring `f64` values: the 70 halvings of a bracket `1.45` wide end below one spacing of `f64` at `y`, so the root lies within one spacing |
| G-ERR | every call the read makes | no call returns `Err`, and every printed value is finite |

**The check C-MONO**, printed, gating nothing and read by no branch: whether each of the three couplings is strictly
monotone in `m_S` on the grid, and on the bisection's points for `1/alpha_em`.

## 4. Plants (each must turn its gate red, or its check, and is nonzero in the sector the plant acts on)

| plant | fault | gate | failing number |
|---|---|---|---|
| P-PIN | `1.08e16` in place of `1.353e16` in the file's fourth line | G-PIN | `M_U 1.0800e16`, `25.4216`, `0.23261`, `0.11423` printed against `M_U 1.3530e16`, `25.2511`, `0.23165`, `0.11793` |
| P-BITS | the coupling `25.13` in place of `8 pi` | G-BITS | the bits differ |
| P-TAU | a copy of `solve_yu` with its bracket set to `(0.05, 0.1)` | G-TAU | `y` at the bracket's end `0.1`, with `f` below zero on both sides |
| P-ERR | one grid point at `m_S = -1` | G-ERR | an `Err`, or a value that is not finite, printed |
| P-MONO | `alpha_s` negated at the grid's last point | C-MONO | the last step changes sign, printed as not monotone |

## 5. Staked, before the read

**Arithmetic**, from the draft's one-loop figures on the record's rows and the review's one-loop slopes (N1), nothing
else: at `m_S = 833`, `1/alpha_em` near `127.89`, `sin^2 theta_W` near `0.2318`, `alpha_s` near `0.1180`; at `1000`,
near `127.64`, `0.2313`, `0.1196`; at `2764`, near `126.29`, `0.2284`, `0.1297`. Per e-fold of `m_S`, `1/alpha_em`
moves by `1.33`, `sin^2 theta_W` by `0.0028`, `1/alpha_3` by `0.64`. `1/alpha_em` reaches `127.951` at
`ln(m_E / 833) = (127.89 - 127.951) / 1.33 = -0.046`: `m_E` near `796` GeV (the draft printed `790`). There,
`sin^2 theta_W` near `0.2318 + 0.0028 x 0.046 = 0.2319`, and `1/alpha_3` near `8.475 + 0.64 x 0.046 = 8.504`,
`alpha_s` near `0.1176`.

- Line M: `796` sits `37` GeV, `4.4 %`, under the window's lower edge `832.79`, a distance inside the arithmetic's own
  error.
- Line W: band `[0.2296, 0.2342]` against `[0.23118, 0.23126]`.
- Line S: band `[0.1164, 0.1188]` against `[0.1170, 0.1188]`.

**Forecast: ME-BELOW, W-MET, S-MET.** W-MET and S-MET were forecast by one-loop arithmetic before the read.

## 6. Outcomes: one branch for each line

**Line M**, with `L = 832.7867929490566` and `U = 2764.3937694694214`:

| branch | condition |
|---|---|
| ME-NOT-READ | a gate red, or no sign change of `1/alpha_em(M_Z) - 127.951` on `[300, 5000]` |
| ME-IN | `L <= m_E <= U` |
| ME-BELOW | `m_E < L` |
| ME-ABOVE | `m_E > U` |

The branches of line M carry the prefix `ME` (for `m_E`): the audit reads every `M-` name as a misfit id.

**Lines W and S**, for `X` read as `v` at `m_E`, with measured `c +- s`:

| branch | condition |
|---|---|
| X-NOT-READ | a gate red, or ME-NOT-READ |
| X-MET | `1.01 v >= c - s` and `0.99 v <= c + s` |
| X-HIGH | `0.99 v > c + s` |
| X-LOW | `1.01 v < c - s` |

Exactly one branch fires per line once the values are finite. No edge margin is set: the engine is deterministic, so a
rerun gives the same bits, and the theory budget is the bar's `1 %`.

**Printed beside, deciding no branch:**

- `m_E` and the two couplings there with 17 figures; each line's difference from the measured value in its own units and
  per cent.
- The instrument terms the review names: the top-down against bottom-up closure residual, `1/alpha_em = 127.9583` against
  `127.951`, a gap of `0.0073`, and `sin^2 theta_W` `0.23124` against `0.23122` (`one_coupling.txt` line 2); the DR-bar
  step, which moves `1/alpha_U` by `0.069` (`RUNNING1_RESULTS.md` line 46); the top's threshold, absent from the
  Standard Model stage, one-loop share of `1/alpha_em` between `m_t` and `M_Z` `0.18` (review, B3).
- The three couplings at each of the 25 grid points; whether one grid point holds all three inside their bars at once,
  with `1/alpha_em`'s bar the same `1 %` rule (the review's option (a)); C-MONO.
- The look-elsewhere lines: `m_E`, `sin^2 theta_W` and `alpha_s` there, and line M's, W's and S's branches as they would
  fall, at `1/alpha_U = 25`, `101/4` and `76/3`.
- H2 read in MS-bar, by the review's one-loop shift `1/alpha^MS = 1/alpha^DR + C_A / (12 pi)`: for SU(5), `C_A = 5`,
  `8 pi + 5 / (12 pi)`, a shift of `0.133`; for SO(10), `C_A = 8`, `8 pi + 8 / (12 pi)`, a shift of `0.212`.
- The shift of `1/alpha_em(M_Z)` for `M_h` moved by its own measured error: by the review's one-loop slope
  `d(1/alpha_em(M_Z)) / d ln M = (5/3 x 33/5 + 1) / (2 pi) = 1.91` at fixed `alpha_U`, a `0.4 %` move of
  `rho_Lambda^(1/4)` gives about `0.008`, near one sigma (review, F9).
- The unified Yukawa `y` at `m_E` and at each grid point.

## 7. What each outcome states, and what is owed beside it

- **The count, for every outcome:** one coupling measured, `alpha_em`, which fixes the partner scale; the meeting scale
  from the horizon and the unified coupling from H2; two couplings and the partner scale read.
- **ME-IN:** with the meeting scale from the horizon and the unified coupling at the half, the partner scale `alpha_em`
  fixes lies inside the frame's partner window. The window is ONE-CONTENT-1's: it carries the measured `alpha_em` and
  `sin^2 theta_W` through the engine's own `M_U(m_S)`, while here the meeting scale is held at `M_h` for every `m_S`.
- **ME-BELOW or ME-ABOVE:** the partner scale `alpha_em` fixes lies outside that window, by the printed distance to its
  edge.
- **X-MET:** at the partner scale `alpha_em` fixes, the engine's `X(M_Z)` meets the measured value under MASSES-1's
  `1 %` rule. For W and S this was forecast by one-loop arithmetic before the read (section 5).
- **X-HIGH or X-LOW:** it does not, by the printed difference.
- **Owed beside every outcome, as a derivation (campaigns 136 and 130):** why the sixteen's squared couplings to a force
  sum to one whole. `Whole.whole_of_sixteen` proves that if they do, a force's coupling squared is `1/2`, light's `3/16`
  and the weak angle `3/8`. The derivation has to say what in the walk makes a thing's coupling to an act the share of
  the act it takes; which scheme the half is a statement in; and the walk's own constant between its coupling and the
  engine's DR-bar coupling at `M_h`. This stake reads H2's number and proves no part of that.

misfits: M-SOLVED-THEN-PREDICTED, M-BAR-FROM-THE-READ, M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR,
M-OPTIMUM-AS-VALUE, M-LOOP-BLIND, M-PARITY-PROTECT, M-COND-PROBE, M-JOINT-PASS-REGION

- M-SOLVED-THEN-PREDICTED: `8 pi` is fixed here before the engine is run at it. One gauge coupling, `alpha_em`, is solved
  for, and what it solves is the partner scale `m_E`; lines W and S read the two other couplings there, and line M reads
  `m_E` against a window fixed before this stake. The tau fixes the Yukawa as in every run of this engine. The record's
  figures in view, `8 pi` beside them, and the look-elsewhere count are listed at the top.
- M-BAR-FROM-THE-READ: the bar for W and S is MASSES-1's rule and its `1 %` budget for the Standard Model stage
  (`MASSES1_STAKE.md` line 39); line M's edges are ONE-CONTENT-1's (`ONE_CONTENT1_RUN.txt` line 15). Both are on the
  record before this stake and neither takes a term from this run. The bar was chosen with the forecast in view, and
  says so.
- M-CONTROL-CANNOT-FAIL, M-PLANT-OBS: each gate and the check has a plant with its failing number (section 4). Each
  line can fail: at the record's own `25.4216` the engine's `alpha_s` at `m_S = 1000` is `0.11423`, off the measured
  value by `3.1 %`, outside the `1 %` band.
- M-PLANT-SECTOR: the carrier is one engine, and each plant acts in the sector its gate reads: P-PIN and P-BITS in the
  run's starting point, P-TAU in the Yukawa's solve, P-ERR and P-MONO on the read's values. Each is nonzero there by
  the failing number of section 4.
- M-OPTIMUM-AS-VALUE: no fit is made. `m_E` is a root of one measured coupling's equation, read against a window fixed
  before the stake; no extremum is read as a value.
- M-LOOP-BLIND: "two orders of the running" and "one-loop" name the engine's renormalisation equations and the
  arithmetic's coefficients; no loop marginal of a circuit or a diagram is read.
- M-PARITY-PROTECT: no parity of a state is read and no protection by a parity is claimed; the word stands only in
  the names of the Lean files cited beside.
- M-COND-PROBE: lines W and S are read at `m_E`, the root line M finds; that is the stake's one partner scale, staked as
  such, and W and S are NOT-READ when M is. No other read is conditioned on another's outcome.
- M-JOINT-PASS-REGION: the three lines are read at one partner scale, `m_E`, so they share one point. The grid's joint
  pass, the review's option (a), is printed and decides nothing.
- The regime: every number is at tan beta 50, the supersymmetric content, the partner scale stated with it, the meeting
  scale `1.353e16` GeV with a unit Dirac coupling and `v_u = 174.10` GeV, the engine's DR-bar coupling above `m_S`, and
  the engine's regime as section 2 states it.

## What the review changed

One review, `half1_prefreeze/REVIEW.md`. Each item, and what was done.

| item | the review's point | what changed |
|---|---|---|
| B1 | three lines read at three partner scales predict nothing jointly | option (b): line M reads `m_E`, the root `alpha_em` fixes, against the window; W and S are read at `m_E`; option (a) is printed beside; "no gauge coupling measured" leaves the stake, and sections 1 and 7 state the count |
| B2 | the window carries measured couplings and was derived with a moving meeting scale | sections 2 and 7 state the window is ONE-CONTENT-1's, carries the measured `alpha_em` and `sin^2 theta_W` through `M_U(m_S)`, and that `M_h` is held here; only line M uses it |
| B3 | the bar was not the record's rule and decided line E | W and S use MASSES-1's rule with the `1 %` Standard Model stage budget, quoted from line 39; differences and the instrument terms are printed; the bar's choice with the forecast in view is stated |
| B4 | H2 named no scheme | H2 is the engine's DR-bar coupling at `M_h` with no threshold there; the MS-bar readings for SU(5) and SO(10) are printed; the scheme and the walk's constant join the owed derivation |
| F1 | G-PIN could not be built | G-PIN pins lines 3 to 6, each as a string; `half1.rs` copies `at` and the bisection and calls `gut` for line 3's scale |
| F2 | P-PIN named the wrong line | `1.08e16` in place of `1.353e16` in the fourth line, with its failing numbers |
| F3 | a silent failure of `solve_yu` passed | G-TAU added, with its tolerance derived from the 70 halvings and its plant P-TAU |
| F4 | NaN entered no branch | G-ERR is green only with no `Err` and every printed value finite |
| F5 | G-MONO made physics a red gate | it is the printed check C-MONO with P-MONO its plant; no branch reads it |
| F6 | the window's edges were rounded | the edges are the record's `f64` values, with their bits |
| F7 | section 0 said more than `class_half` proves | the reading is the whole on the sixteen, each theorem quoted with only what it proves; `class_half` and `copy_holds_third` leave the stake; the witness is `Whole.whole_of_sixteen`, on main since the review |
| F8 | section 0 overstated RUNNING-1 | its staked verdict MISS-SCALE-LOW and the `522` to `1724` GeV interval are stated |
| F9 | the meeting scale was cited to the wrong place | cited to `next.mjs` line 11 and `next.txt` line 4 in its regime; the shift of `1/alpha_em` for `M_h`'s measured error is printed |
| F10 | `alpha_s` labelled two ways | the record's values and its label are stated, with `0.1180` where it is printed; opened at the source before the read, by amendment if a figure moves |
| F11 | section 5 nearly decided the read | the forecast is restated as arithmetic for the new lines, and section 7 says W and S were forecast before the read |
| N1 | acceptance widths in `1/alpha_U` | its slopes carry the forecast of section 5 |
| N2 | look-elsewhere | four simple values counted in the header beside the disclosure; the lines are printed at `25`, `101/4`, `76/3` |
| N3 | the branch table works; no margin needed | stated in section 6: no edge margin, the engine is deterministic |
| N4 | two citations | tan beta's file is named; `TABLE_ROWS1_NOTE.md` is cited as section 5b, item 2, and the chain is spent once, on `M` |
| N5 | prior art from memory | its items are added to the prior-art paragraph, each to be opened at its source |

witness: `CIRISHolon.Whole.whole_of_sixteen`

Beside it: `CIRISHolon.Whole.isospin_sq` and `CIRISHolon.Locks.sixteen_charge_sq`.
