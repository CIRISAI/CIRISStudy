# BARYO-REPRO-0 — T5's arithmetic on the Holon engine: a second integrator, different in kind, reproduces every number T5 banked, its three passes and its two kills alike. PREREGISTRATION (FROZEN 2026-11-29)

*DRAFT of 2026-11-23, on the lead's word ("yes vendor and prove baryogenesis on our engine"),
REVISED 2026-11-29 on the adversarial reviewer's verdict (FREEZE AFTER NAMED FIXES) and on the
build worker's finding that the first draft's grid was too coarse at stiff points. **The staked comparison with T5 has not been run by anyone.** What HAS been run, and
is recorded below, is the instrument's own tests on problems with known answers and the
convergence ladders at points that are not T5's. The instrument
(`engine/crates/holon-baryo`) compiles; its first draft integrator, the exponential midpoint
rule, was found unable to meet this draft's own bars at stiff points (§"The convergence
ladder") and was replaced as the staked rule by a three-stage Gauss-Legendre rule, with the
midpoint rule kept as a cross-check. Every number below about T5 is read from the vendored
record (`conformance/baryo/t5/`, with its `PROVENANCE.md`); every tolerance is derived on paper
from that record's stated settings and is UNCHANGED from the first draft.*

*FROZEN 2026-11-29, at the code of commit `bed180a` (the last commit that touches
`engine/crates/holon-baryo`; the tests, tolerances, plants and instrument named here are as of
that commit). From this commit the prereg, the tolerances, the plants and the instrument may
not be edited: a change is an AMENDMENT file committed alone before any re-run, stating what
changed and why, and the earlier run stays on the record.*

*What the lead's sentence can and cannot mean. T5's own verdict is: "**The framework does
not solve the matter/antimatter asymmetry and adds nothing to its size.**" That verdict is
vendored and stays in force. Nothing here proves, derives or reproduces baryogenesis, and no
file may say it does. What CAN be done on this engine is a referee's act: integrate T5's
equations again by other means and see whether T5's numbers come back, the passes AND the
kills. That is the whole of this campaign.*

## Why

The sibling seed ran a frozen study of flavoured leptogenesis on 2026-11-15 and 16 (T5). It
is the one piece of work on either record that touches the matter–antimatter asymmetry, it
sits untracked in a scratch folder of another repository, and one instrument produced every
number in it. Today's pricing note on this side (`conformance/crystal/MATTER_SWEEP.md`, on
branch `gantt3-reset-2026-11-23`) was written without knowing T5 existed and owes it credit.

Before anything is built on T5 it should stand on two legs. This campaign is the second leg:
a second integration of the same transcription, with a stake written first, so that
agreement is a result and not a courtesy. It is NOT an independent derivation: the
equations are shared (§"What is shared, and so NOT tested"), and stake EQ0 checks them only
as far as the three items there reach.

## What is already known (credited; none of it is claimed)

- **The equations** are the literature's: the washout `(W/2){P, N}` of Blanchet, Di Bari,
  Jones and Marzola (arXiv:1112.4528, eq. 65) and the tau-Yukawa damping of the flavour
  coherence of Blanchet, Di Bari and Raffelt (hep-ph/0611337; BDJM eq. 52–55).
- **The question, the stakes, the predictions and every reading** are T5's
  (`t5/PREREG.md`, `t5/RESULTS.md`). T5 grades itself "convergent-credited": the Zeno picture
  is Blanchet–Di Bari–Raffelt's, and its two quantitative pieces (a leak rate independent of
  `W`; the size of an overshoot) hold in a toy that omits oscillations, spectators and
  `ΔL = 2` terms. T5's prior-art list is in its results and is not repeated.
- **The method of this instrument** is textbook: the three-stage Gauss-Legendre collocation
  rule (the order-six symmetric Runge-Kutta method) on a fixed grid, with the linear stage
  equations solved by Gaussian elimination; the exponential midpoint rule (the lowest Magnus
  integrator) with Richardson extrapolation and the matrix exponential by scaling and
  squaring, kept as a cross-check; and the integral representation of `K_ν`.
- This campaign adds no physics. If every stake is met, the sentence earned is "T5's
  arithmetic reproduces".

## Carrier — the model exactly as `t5/lepto.py` integrates it

Taken from the code, not from either document; where they differ, §"Disagreements" says so.

- **The state.** `y = (N_N, a, b, c)`: the heavy neutrino's abundance and the real symmetric
  flavour matrix `N = [[a, c],[c, b]]` in the `(τ, τ⊥)` basis.
- **Equations.** `dN_N/dz = −D (N_N − N_eq)`;
  `dN/dz = E·D (N_N − N_eq) − (W/2)(P N + N P) − κ·[[0, c],[c, 0]]`.
- **Coefficients.** `z = M₁/T`; `N_eq = z² K₂(z)/2`; `D = K z K₁(z)/K₂(z)`;
  `W = K z³ K₁(z)/4`. `P = [[C², CS],[CS, S²]]`, `C = cos θ`, `S = sin θ`, `θ = arccos √p`.
  `E = R [[ε₁, Δε],[Δε, 0]] Rᵀ`, `R = [[C, −S],[S, C]]`, `ε₁ = 1`; `Δε = 0`, or `0.3` on the
  rows T5 calls phantom. `κ` does not depend on `z`.
- **Range and start.** `z` from `Z0 = 10⁻²` to `Z1 = 60`; `y(Z0) = (N_eq(Z0), 0, 0, 0)`.
- **Reading.** `Tr N = a + b` at `z = 60`.
- **T5's integrator.** SciPy `solve_ivp`, method `Radau`, `rtol = 10⁻¹⁰`, `atol = 10⁻¹⁵`.
- **The two limits.** Unflavoured: `dN_L/dz = ε₁ D(N_N − N_eq) − W N_L`. Fully flavoured:
  `da/dz = E₀₀ D(·) − p W a`, `db/dz = E₁₁ D(·) − (1 − p) W b`, read as `a + b`.
- **The scan.** `κ` on `geomspace(10⁻⁴, 10⁴, 61)`; `Tr(∞)` is `Tr` at `κ = 10⁷`;
  `f(κ) = (Tr(κ) − Tr(0))/(Tr(10⁷) − Tr(0))`.
- **The crossovers.** `κ½` and `κ90`: the first grid index with `f ≥ 0.5` (or `0.9`) and the
  index before it bracket a zero of `f − level`, found in `ln κ` by `brentq`, `xtol = 10⁻⁶`.
- **The first-order slope.** Measured: `(4(T(h) − T₀) − (T(2h) − T₀))/(2h)`, `h = 10⁻⁴`.
  Predicted: `S1 = ∫ s(z)(1 − e^{−∫_z^{Z1} W}) dz`, `s = 2CS·c(z)` along the `κ = 0`
  trajectory, by a trapezoid on `geomspace(Z0, Z1, 40001)` of Radau's dense output.
- **The predictions.** `κ0 = (Tr_flavoured − Tr_unflavoured)/S1`; `κ½,pred = ln 2·κ0`;
  `κ90,pred = ln 10·κ0`; the edge `2W(z_B)`, `z_B = 2 + 4(pK)^{0.13} e^{−2.5/(pK)}`.
- **The grid of points.** `p ∈ {0.5, 0.3, 0.15}` × `K ∈ {10, 30, 100, 300, 1000}` for the
  fifteen curves; A1 on `K ∈ {10, 100, 1000}` × `p ∈ {0.5, 0.15}` × `Δε ∈ {0, 0.3}`; four
  phantom curves at `p ∈ {0.15, 0.5}`, `K ∈ {30, 300}`.
- **The check on a curve.** Smallest step of `f` along the grid at least `−10⁻⁶`, and
  `−0.01 ≤ f ≤ 1.01`.

## The second instrument, and why agreement would mean something

`engine/crates/holon-baryo` (zero dependencies; builds; its instrument tests pass).

- **What differs from T5's, and what does not.** T5 steps with SciPy's Radau IIA (an
  implicit Runge-Kutta collocation method of order five, L-stable) under adaptive per-step
  error control, with a Newton iteration for the stages. The staked rule here is also a
  collocation Runge-Kutta method, **of the same family**: three-stage Gauss-Legendre
  (order six, A-stable, symmetric), on a FIXED uniform grid in `ln z` with no error control and
  no Newton iteration (the system is linear, so the stage equations are solved exactly by
  elimination). The code shares nothing with SciPy; the family it shares with it. The
  first draft's rule, the exponential midpoint rule (with the constant `1` carried in the
  state the system is linear, `dx/dz = G(z) x`; one step is a matrix exponential on a fixed
  grid in `ln z`), was different in KIND from T5's and is kept in the crate and used as a
  cross-check (gate G-X); it cannot be the staked rule because it does not converge at the
  draft's own bars at `K` of a few hundred or more (§"The convergence ladder").
- **The staked grids.** Three nested grids of `1,000`, `2,000` and `4,000` steps. The reading
  is the value on the finest (`4,000`); the instrument's own estimate is the difference of
  the two finest readings, `|T(4,000) - T(2,000)|`, which bounds the error of the coarser and
  so is cautious for the finer. No extrapolation is made.
- **Different Bessel functions.** `K₀, K₁, K₂` from `∫₀^∞ e^{−z cosh t} cosh(νt) dt` by the
  trapezoid rule at step `0.05`, not from SciPy.
- **A different slope (tangent).** A1's measured slope is taken from the tangent equations (the exact
  derivative with respect to `κ`, integrated beside the state), not from a difference
  quotient. T5's quotient is also coded, for the plants.
- **A different `S1`.** `S1` is not a quadrature of the `κ = 0`
  trajectory afterwards: it is carried in one linear system of twelve entries (the state, the
  state multiplied by `v(z) = exp(-∫_z^{Z1} W)`, and two integrals), with `v(Z0)` from a
  five-point Gauss-Legendre quadrature of `W`; that `v` ends at 1 is a check made on every
  grid.
- **A different zero-finder.** False position (Illinois) in `ln κ` to `10⁻⁹`, returning
  whether it converged; a search that runs out is reported as no crossing, never as one.
- **Nothing shared at run time.** The crate reads no file. T5's numbers are constants in
  `tests/data/t5_record.rs`, generated from the vendored JSON at full precision and cited
  there to file and line, and they are used only on the comparing side of each assertion.
- **What is shared, and so NOT tested:** the equations as transcribed from `lepto.py`. A
  transcription error common to both would pass. The guard is the plants (§"Plants") and the
  three gauges with a known answer: G1 (`κ = 0` is the unflavoured equation), G2 (`κ → ∞` is
  the flavoured one) and G3 (with no washout the trace does not move with `κ`), and the
  checks of EQ0, which read the equations against a published paper and against
  conservation and not against `lepto.py`.

## The convergence ladder (run 2026-11-29, at points that are not T5's)

Run before this draft was frozen, to decide the staked rule, on `p = 0.4`, `Δε = 0.1` (and
`p = 0.13`, `Δε = 0`; `p = 0.7`, `Δε = 0.3`), `κ ∈ {0, 0.7, 10⁷}`, `K ∈ {10, 20, 50, 100, 300,
1000}` (and `3000`, beyond the draft's range). None of these is a point of T5's set of points; no
number of T5's was used. Code: `engine/crates/holon-baryo/examples/ladder.rs` and
`tests/instrument.rs`.

**The exponential midpoint rule at the draft's base of 2,000 FAILED the draft's own bars.**
The estimate (`|r₂ - r₁|/|Tr|`) was `9×10⁻⁸`, `7×10⁻⁷`, `6×10⁻⁶`, `2×10⁻⁶` at `K = 10, 20,
100, 1000` against `T-OURS = 10⁻⁹`; bases 2,000 and 4,000 differed by up to `2.2×10⁻⁶` against
`T-TRACE = 10⁻⁸`. The ladder shows the cause: the rule is second order only once the
stiffness of the washout, `W Δz`, is well below 1 where it acts; before that its Richardson
estimates change sign and their ratio is far from 4 (at `K = 100`, `κ = 0.7`: ratios 4.4, 5.0,
6.1, 9.6, -146). The smallest base at which successive Richardson estimates are monotone and
their ratio within 20 % of 4, and the estimate under `10⁻⁹`:

| `K` | 10 | 20 | 50 | 100 | 300 | 1000 |
|---|---|---|---|---|---|---|
| base steps (midpoint) | 8,000 | 16,000 | 32,000 | 64,000 | not reached by 128,000 | not reached by 128,000 |

so about `640 K` steps, about `4.5×10⁶` steps for a three-grid reading at `K = 1000`, and the
campaign has more than 3,500 trajectories. Not affordable.

Two fixs were tried before a change of rule. (i) Using the step's exact integral of the
generator (five-point Gauss-Legendre in place of the midpoint value) changed the ladder
little (`K = 1000`, `κ = 0.7`: ratios of successive differences 3.3, 3.6, 3.9, 4.2, 4.6 against 3.3, 3.6, 3.9, 4.2,
4.6 before): the error is the ordering of production and washout within a step, not the
sampling of the coefficients. (ii) A two-point Gauss-Magnus variant, tried by the build
worker, blew up at `K = 1000`. A non-uniform grid concentrated where `W` acts would gain a
factor of about four (on paper), not the three decades needed.

**Three-stage Gauss-Legendre, fixed grid.** Raw readings on doubling grids from 125 steps,
relative difference of successive readings (`K = 10`: `2×10⁻¹⁰`, `3×10⁻¹²`, `5×10⁻¹⁴`;
`K = 100`: `1.4×10⁻⁸`, `2.2×10⁻¹⁰`, `3.4×10⁻¹²`; `K = 1000`: `7.1×10⁻⁸`, `1.2×10⁻⁹`,
`7×10⁻¹¹`, then the rounding floor), each halving falling by about 64 (sixth order) until the
floor. The floor rises with `K` (the stage matrix carries `h K z²`): about `10⁻¹²` at `K =
1000`, `10⁻¹⁰` at `K = 3000`. The staked bases (1,000 / 2,000 / 4,000) give, at the 15
stiff off-record points of `tests/instrument.rs`: estimates `1×10⁻¹⁴` to `5×10⁻¹²` for `K ≤
1000` and `3×10⁻¹⁰` at `K = 3000`, all under `T-OURS`; bases 1,000 and 2,000 agree to `7×10⁻¹³`
for `K ≤ 1000` (`1.5×10⁻¹⁰` at `K = 3000`), under `T-TRACE`. The criterion adopted for a
sixth-order rule replaces "ratio within 20 % of 4" (which is the second-order value): each
halving of the step reduces the raw difference at least 32-fold until it is at the rounding
floor `10⁻¹¹` (for `K ≤ 1000`), and the estimate is under `T-OURS`. It holds at all
fifteen points. (That criterion was written after the ladder was read; the bars `T-OURS` and
`T-TRACE` are the first draft's, unchanged.)

**The cross-check.** The two rules, sharing only the coefficients and the transcription,
agree where the midpoint rule is in its asymptotic regime (`K = 10, 20`; `κ = 0.7, 10⁷`): to
`1.7×10⁻¹³`, `1.2×10⁻¹³`, `1.9×10⁻¹³`, `1.5×10⁻¹³` relative (gate G-X, bar `10⁻⁹`).

**No tolerance of §"Tolerances" is changed.** The base is `N0 = 1,000` (finest 4,000) in place
of the first draft's `2,000` (finest 8,000) with a different rule, and the compute bill falls
(a trace is 8 ms).

## Tolerances, each with its reason

No tolerance below was chosen to pass: none could be, since nothing has been run. Each is the
sum of what T5's settings allow and what this instrument's own bar allows.

| id | quantity | tolerance | reason |
|---|---|---|---|
| T-OURS | this instrument's own estimate `|T(4,000) - T(2,000)|` on any trace, slope or `S1` | `≤ 10⁻⁹` relative to the quantity it estimates (the trace, slope or `S1` itself, absolute value), else that number is VOID. The curve gate (`worst_relative_estimate`) takes every trace's estimate on the curve relative to `|Tr(0)|` of that curve | a bar on our side, set a decade under T-TRACE |
| T-TRACE | a trace (`Tr(0)`, `Tr(10⁷)`, the two limits, any grid point) | `10⁻⁸` relative | T5's `rtol = 10⁻¹⁰` bounds each step; `10⁻⁸` allows a hundred steps to add (an assumption: T5's step count is not in its record). T5's own cross-checks sit far within it (`Tr(0)` against the unflavoured equation `2.3 × 10⁻¹³` on the fifteen curves; `rtol 10⁻¹⁰` against `10⁻¹²` at the peaks `4.4 × 10⁻¹⁴` in `f`; Radau against LSODA `2.2 × 10⁻⁹` in `f`). **Named blank B1:** the lead may tighten this to `2 × 10⁻⁹` on that evidence |
| T-F | a value of `f` on the grid | `10⁻⁷` absolute | `δf ≤ δ_rel·(|Tr| + |f||Tr_∞| + |1−f||Tr₀|)/|Tr_∞ − Tr₀|`; with `δ_rel = 1.1 × 10⁻⁸` the worst row (`p = 0.5`, `K = 1000`: numerator `8.5 Tr₀`, denominator `1.146 Tr₀`) gives `8.2 × 10⁻⁸`; the phantom rows give at most `7.5 × 10⁻⁸` |
| T-STEP | the smallest step of `f` | `2 × 10⁻⁷` absolute | two values of `f` |
| T-KAPPA | `κ½`, `κ90` | `2 × 10⁻⁶ + 10⁻⁷/|df/d ln κ|` relative, the slope taken from our own curve across the bracket | `brentq` at `xtol = 10⁻⁶` in `ln κ` leaves the zero within about `2 × 10⁻⁶`; T-F moves it by `δf` over the slope. T5 itself read one midpoint twice (`p = 0.5`, `K = 100`: `0.0440556781` on the curve, `0.4405568173/10` through its `K-scaled` reparametrisation) and the two differ by `8.3 × 10⁻⁸` |
| T-S1 | `S1` | `5 × 10⁻⁷` relative | T5's trapezoid on 40,001 geometric nodes is good to about `5 × 10⁻⁸`; its integrand comes from Radau's dense output, which `rtol` does not control. What T5's A1 leaves unexplained after the quotient's own error is taken out (T-A1) is under `10⁻⁷`; five times that. **Named blank B2** |
| T-A1 | the measured slope, ours (tangent) against T5's (quotient) | `(h²/3)/κ0² + 2 × 10⁻⁷` relative, `h = 10⁻⁴`, `κ0` the smaller of T5's two at that `K`: `2.7 × 10⁻⁷` at `K = 10`, `7.9 × 10⁻⁷` at `100`, `2.1 × 10⁻⁶` at `1000` | T5's quotient departs from the derivative by `(h²/3)·T‴/T′`, and `T‴/T′ ≈ 1/κ0²` for a curve of scale `κ0`. T5's own ratios run `1 − 1.0 × 10⁻⁷` at `K = 10` to `1 − 3.1 × 10⁻⁷` at `K = 1000`, the same trend at up to a seventh of this estimate, so the estimate is a ceiling |
| T-PRED | `κ0`, `κ½,pred`, `κ90,pred` | `6 × 10⁻⁷` relative | T-S1 plus `4 × 10⁻⁸` from two traces |
| T-BESSEL | the edge `2W(z_B)`, a closed form | `10⁻¹¹` relative | two independent evaluations of `K₁`, each good to about `10⁻¹⁴` |
| T-FIT | a slope in `ln K` fitted to five crossovers | `2 × 10⁻⁶` absolute (`4 × 10⁻⁷` for a predicted slope) | the fit's weights on `ln K ∈ ln{10, 30, 100, 300, 1000}` sum in absolute value to `0.523`; times `3 × 10⁻⁶` (or T-PRED) |
| T-RATIO | a ratio of two traces | `2.2 × 10⁻⁸` relative | twice T-TRACE plus twice T-OURS |

Counts and flags (how many curves fail the check; which row breaks A3) carry no tolerance:
they are EXACT, and each has been checked to lie far from its threshold in T5's own numbers
(the one curve the check passes has its smallest step at `+2.27 × 10⁻⁶` against `−10⁻⁶`,
fifteen times T-STEP away; A3's failing row has `κ90 = 2.126` against `1.871`).

## Stakes

- **G0 (the parts; EXACT or to rounding).** `K_ν` against table values at `z = 1, 2` to
  `10⁻¹³` and against `K₂ = K₀ + (2/z)K₁` at seven `z` in `[10⁻², 60]` to `10⁻¹²`; the
  fifteen edges of `t5/predictions.json` to T-BESSEL; the matrix exponential on four known
  answers to `10⁻¹¹` and on the stiff, nearly neutral 2x2 `[[-m, q], [q, -L]]`
  (`m = 10⁻⁷`, `q = 10⁻⁴`, `L = 2.6×10⁶`) against its closed form to `10⁻¹³` relative on
  the slow entries (it read `5.8×10⁻¹⁰` before the fix of `expm`, and `0` after); the
  Richardson combination on a planted series to `10⁻¹³`; the Gauss rule on two problems with
  closed forms at sixth order; the
  zero-finder on `cos` to `10⁻¹⁰`, and its refusal of a non-bracket.
- **G1 (EXACT in structure).** On one grid, `Tr` at `κ = 0` equals the unflavoured equation
  to `10⁻¹⁰` at `K ∈ {10, 100}`, `p ∈ {0.5, 0.15}`, `Δε ∈ {0, 0.3}`: the trace is a closed
  linear functional of the state there, so the two agree step for step and only rounding
  separates them. On the three-grid reading, to `10⁻⁸`.
- **G2.** `|Tr(κ = 10⁶)/Tr_flavoured − 1|` equals each of T5's eight values
  (`2.0 × 10⁻⁷` … `5.1 × 10⁻⁷`, `t5/gauge.log` lines 9–16) to `2.2 × 10⁻⁸` absolute.
- **G3 (the conservation gate).** With `W = 0` in the flavour equations, `Tr` at
  `κ = 0.1, 10, 10³` equals `Tr` at `κ = 0` to `10⁻¹⁰` (`K = 10`, `θ = 0.6`, `Δε = 0.3`,
  T5's configuration). T5 read at most `3.8 × 10⁻¹⁵`. The bar `10⁻¹⁰` is the rounding
  floor of this instrument's stage solves on that carrier, read from the ladder (`10⁻¹⁴` to
  `10⁻¹²` for `K ≤ 100`), with two decades of margin. The first draft's sentence ("a hundred
  times the rounding expected from some twenty squarings a step") described the midpoint rule's
  matrix exponential, which this gate no longer uses, and which lost precision in a slow
  entry at a large norm (about `2×10⁻¹⁶` times the norm per step, the reviewer's finding)
  until `expm` was fixed to carry `exp(A) - I`.
- **G-X (the two rules, bar `10⁻⁹`).** The Gauss reading against the midpoint rule's three-grid reading
  at `K = 10, 20`, `κ = 0.7, 10⁷`, off T5's set of points, to `10⁻⁹` relative.
- **G4.** Unflavoured efficiency over T5's analytic anchor at `K = 10, 30, 100` equals
  `0.98034`, `0.95285`, `0.92824` (`t5/gauge.log` lines 20–22) to T-TRACE.
- **G6, G7.** The slope ratio at `K = 30`, `p = 0.3` against T5's `0.9999998879` within
  T-A1 plus T-S1; the projective-washout shift against T5's `13.059124533769992` to
  `3 × 10⁻⁸` relative.
- **R1 (A1, twelve rows).** Each measured slope to T-A1 and each `S1` to T-S1; every ratio
  within T5's band `[0.995, 1.005]`: A1 PASSES here as it did there.
- **R2 (the predictions).** On fifteen rows: both limits to T-TRACE, `S1` to T-S1, `κ0` and
  the two predicted crossovers to T-PRED, the edge to T-BESSEL; the three predicted slopes
  (`−0.3429`, `−0.3553`, `−0.3631`) to T-FIT.
- **R3 (the fifteen curves).** `Tr(0)` and `Tr(10⁷)` to T-TRACE; all `61` values of `f` on
  each curve to T-F (`915` numbers); smallest step to T-STEP; `f`'s least and greatest to
  T-F; both flags of the check EXACT; `κ½` and `κ90` to T-KAPPA.
- **R4 (A2 PASSES).** Thirteen staked rows, every `κ½/κ½,pred` within `[0.5, 2.0]`, the
  predictions being T5's frozen ones.
- **R5 (A2s PASSES).** The three fitted slopes equal `−0.37919`, `−0.40286`, `−0.44318`
  to T-FIT, and each lies within `0.15` of its prediction.
- **R6 (A3 is KILLED, by the same row for the same reason).** Exactly one of fifteen rows
  is out of band; it is `p = 0.15`, `K = 10`; its ratio clause holds and its edge clause
  fails (`κ90` above a third of the edge).
- **R7 (A4 is KILLED, by the same curves).** Exactly `14` of `15` curves fail the check;
  the one that passes is `p = 0.15`, `K = 10`.
- **R8 (the overshoot table, post hoc in T5).** On each curve the grid maximum sits at T5's
  `κ` (EXACT, to `10⁻¹²`), `f` there to T-F, and `Tr_peak/Tr(10⁷)` and `Tr_peak/Tr(0)` to
  T-RATIO.
- **R9 (the phantom curves, unstaked in T5).** Four curves: the two traces, `61` values of
  `f` each, smallest step, greatest `f` and both flags, to the same tolerances.
- **R10 (T5's two posability plants).** The `W-scaled` and `K-scaled` midpoints at
  `K = 10, 100` to T-KAPPA; the first fires A2 (ratio `4.42`, outside `[0.5, 2]`) and the
  second fires A2s (slope `+0.492`, outside `−0.343 ± 0.15`).

- **EQ0 (the equations, read without `lepto.py` and without a number of T5's).** Three
  parts, each with its status stated.
  - **(a) Detailed balance.** In the code's normalisation `N_eq = z²K₂/2`,
    `D = K z K₁/K₂`, `W = K z³K₁/4`, so `W/D = z²K₂/4 = N_eq/2` for every `K` and `z` (the
    derivation is one line: `(K z³K₁/4)/(K z K₁/K₂)`). It agrees with the literature: BDP
    (Buchmuller, Di Bari, Plumacher, hep-ph/0401240) Eq. (22), `W_ID = ½ D N_{N₁}^eq/N_l^eq`,
    with their Eq. (20), `N_{N₁}^eq = (3/8) z² K₂(z)` and `N_l^eq = 3/4`, whose ratio is
    `z²K₂/2`, the code's `N_eq` (and `N_eq(0) = 1`); their Eq. (21), `W_ID = ¼ K z³ K₁(z)`, and
    Eq. (18), `D = K z K₁/K₂`, are the code's `W` and `D`. Checked on the crate's
    functions at nine `z` in `[10⁻², 60]` to `10⁻¹³` relative (it read `1.4×10⁻¹⁶`). The
    paper was read on 2026-11-29 through an HTML rendering (ar5iv) by a delegated reader and its
    equations are quoted here as that reader transcribed them; the reader's own summary of
    the page was found wrong in places and only its verbatim transcription was used.
    **Unverified by a second reading**: the quotation, not the identity, is the weak link.
  - **(b) Zero washout, thermal start.** With the washout off, `Tr N(Z1) = ε₁ (N_{N}(Z₀) -
    N_{N}(Z₁))` exactly (the trace of `E` is `ε₁` and `D(N_N - N_eq) = -dN_N/dz`), which is
    `N_eq(10⁻²) = 0.999975` less a number below `10⁻²⁰`, at 16 points (`κ ∈ {0, 0.1, 10,
    1000}`, `K ∈ {10, 100}`, `Δε ∈ {0, 0.3}`) to `10⁻¹⁰` relative (it read `4.6×10⁻¹⁵`), and
    within `3×10⁻⁵` of 1 (it read `2.5×10⁻⁵`).
  - **(c) One published value, WEAKLY.** The unflavoured efficiency (`Tr` at `κ = 0`,
    `ε₁ = 1`, thermal start) against BDP Eq. (63), `κ_f = (2/(z_B K))(1 - exp(-½ z_B K))`, with
    Eq. (62), `z_B = 1 + ½ ln(1 + (πK²/1024) [ln(3125πK²/1024)]⁵)` (the text calls it "a rather
    accurate expression for `z_B(K)` for all values of `K`"), at `K = 10, 30, 100`. **The bar is
    30 % relative**, the only accuracy BDP state for the fit (largest discrepancy with their
    numerics "about 30 % around `K ∼ 1`"; none is stated for `K` = 10 to 100). A bar of that
    width can only show that `D`, `W`, `N_eq` are not wrong by a factor of order two (the plant
    P-HALF moves the `K = 10` trace by about 100 %); it cannot show agreement to a few percent.
    **A number read off BDP's Fig. 6, or a table, to 1-2 % is OWED**; the reader found
    no table in the text it read (the figure plots `κ_f` against `K`). Disclosure: the
    formula's values (`0.0383`, `0.00950`, `0.00227` at `K = 10, 30, 100`) were computed, and
    T5's own ratio of its integral to its anchor (`0.98`, `0.95`, `0.93`, where its anchor is
    a different `z_B`, `2 + 4K^0.13 e^{-2.5/K}`, which differs from BDP's by `16 %`, `9 %`, `3 %`
    at these `K`) was already known, BEFORE this bar was written; and instrument readings at
    `K = 10` and `100` had been seen in the ladders. The bar is nevertheless the paper's own
    worst case and not derived from any of those, but a reader should count (c) as a weak
    check that was not blind. If the staked run reads outside 30 %, the verdict is branch (V).
  - A pass of EQ0 shows only that **"a second integration of the same transcription reproduces
    T5's arithmetic"** and that the transcription is not out by a factor of order two in `D`,
    `W` or `N_eq`; it does not check `(W/2){P, N}`, the reading `-κ offdiag N` or `E`.

**A prediction recorded beside the stakes, and not one of them (P1).** With the slope taken
from the tangent equations, `slope/S1` equals `1` to `5 × 10⁻⁸` on all twelve rows of A1:
nearer `1` than any of T5's (`1.0 × 10⁻⁷` to `3.1 × 10⁻⁷` under). The reasoning is the
author's and is in T-A1: `S1` is the exact first-order derivative of the trace (worked out
in §"Open to the reviewer", item 6), so T5's shortfall is its difference quotient's. If P1
fails while R1 holds, `S1` as coded is not the derivative and that is a finding about T5.
P1 could come out otherwise; it is the one sentence here that is not already known.

## What would make a stake vacuous

- **A comparison of T5 with itself.** If the tests read T5's files, or the constants leaked
  into the computing side, every stake would pass by construction. The crate reads no file;
  the constants appear only as the second argument of a comparison.
- **A VOID that hides a miss.** T-OURS turns a number whose estimate is poor into VOID. A
  VOID is not a pass: a VOID in a verdict-determining number puts the campaign in branch (U), in
  any other number in (b), never in (a).
- **Nothing checked.** Each staked block prints how many numbers it compared and fails if
  that count is not the one written here (EQ0: `10`, `32` and `3` numbers; the three added
  plants: `63` compared numbers at the baseline with none mismatched, and at least one
  mismatch in each of P-E01 and P-WUP, and the coarse grid's estimate above T-OURS): `21` on the gauges, `36` on A1, `123` on the
  predictions, `1,138` on the fifteen curves with their arms and the overshoot table, `268`
  on the phantom curves, `8` on T5's two plants. A different count is itself a mismatch.
- **A stop at the first mismatch.** Every block collects all of its mismatches and prints
  them together; a block that returned at its first would hide the shape of a disagreement.
- **A tolerance that admits the plants.** §"Plants" shows on paper where each lands.

## Plants

plants: ten, each with its carrier, the sector it must be nonzero in, and where it lands
ON PAPER. The first seven are the first draft's; P-E01, P-COARSE and P-WUP were added on the
reviewer's finding. The ones with a quick test at a point that is not T5's have been run
(and two of my on-paper claims were wrong and are corrected below); the staked versions
against T5's numbers have not. A plant that does not land where this section says voids the
campaign before any stake is read.

**What the plants can and cannot catch.** P-HALF's figures below are RELATIVE shifts of the
trace. `f` is a ratio, `(Tr(κ) - Tr(0))/(Tr(∞) - Tr(0))`, and does not change when `E` is
multiplied by a constant (a factor in `ε₁`, or a whole-`E` slip): such a slip is caught only
by the trace constants `Tr(0)` and `Tr(10⁷)` (T-TRACE), not by any of the 915 values of `f`.

- **P-DOUBLE** (carrier: `K = 30`, `p = 0.3`, `κ = 0`, the tangent equations; sector: the
  reading rate, which must be nonzero in the flavour coherence `c`, and is, since `E₀₁ ≠ 0`
  for `0 < p < 1`). T5's own: the reading applied twice. On paper `κ` enters the generator
  linearly, so the first-order slope is exactly `2` times the model's: it lands at `2.000`,
  outside A1's `[0.995, 1.005]`. T5 read `1.9999992`.
- **P-SIGN** (carrier: the same; sector: the same). `+κ·offdiag(N)`: the damping's sign
  reversed. By the same linearity the slope is exactly `−1` times the model's: `−1.000`,
  outside A1's band. (At large `κ` this variant grows without bound; it is not run there.)
- **P-ORDER** (carrier: the same, by T5's difference quotient at `h = 10⁻⁴`; sector: the
  antisymmetric part of `N`, carried in a sixth slot, which must be nonzero once `κ > 0`).
  `−κ[I_τ, N]` in place of the double commutator. On paper: `[I_τ, N]` for symmetric `N` is
  antisymmetric, so to first order it writes only the antisymmetric part, which the trace
  and the washout of the symmetric part do not see; the trace moves at order `κ²`. The
  quotient of a pure `κ²` term vanishes identically, so the ratio lands at `0` (bar: within
  `0.01` of zero), outside A1's band.
- **P-HALF** (carrier: `K ∈ {10, 100}`, `p = 0.5`, `κ = 0`; sector: the washout of the
  projected population `pᵀNp`, nonzero wherever `W > 0`). The anticommutator's half left out
  (`W{P, N}`) and applied twice (`(W/4){P, N}`). On paper, with T5's strong-washout formula
  for the efficiency (good to `2–7 %` by its own G4) and the washout's `K` doubled or halved:
  the `κ = 0` trace moves RELATIVELY by about `−0.57` (`K = 10`) and `−0.54` (`K = 100`) in the first
  case, `+1.49` and `+1.19` in the second. G1's bar is `10⁻⁷`; this plant's is `0.2` in
  magnitude with the stated sign.
- **P-PNP** (carrier: `K = 30`, `p = 0.3`, `κ = 3`, `Δε = 0.3`; sector: the washout
  operator, nonzero in every entry of `N`). T5's own: `W·P N P`. T5 read a shift of `13.06`
  in the trace; the bar is `10⁻²`, and on the stake's grid it must equal T5's (G7).
- **P-MONO** (carrier: a synthetic curve on the `κ` grid, no integration; sector: the
  check's two clauses). `1 − e^{−κ/0.1}` must be called monotone and in range, and
  `min(1 − e^{−κ/0.1} + 0.05 e^{−(ln κ)²}, 1.2)` must be refused on both clauses. On paper
  the first has no negative step; T5's checker returned smallest steps `0.0` and `−0.01289`
  and greatest values `1.0` and `1.04995` (`t5/gauge2.log` lines 7–8), and ours must return
  the same to `10⁻¹²`.
- **P-E01** (carrier: `K = 20`, `p = 0.4`, `κ = 0.7`, `Δε = 0.1` for the quick test, the
  curve `p = 0.3`, `K = 30` for the staked one; sector: the flavour coherence `s`, whose CP
  source `E₀₁ = CS ε₁ + Δε (C² - S²)` is nonzero for `0 < p < 1`). `E₀₁` set to zero. On paper
  the trace moves at `κ = 0` and at `κ = 0.7`; bar: more than `10⁻²` relative at both. (It read
  `34` and `3.0` in relative shift. The first run of the test also asserted that the plant
  would equal the fully flavoured equation, on the argument that with `E₀₁ = 0` the coherence
  is never written; that was wrong, since the washout writes it from `a + b`; the claim
  was withdrawn.) Staked: at the T5 curve `p = 0.3`, `K = 30`, at least one of the 63 compared
  numbers must be a mismatch.
- **P-COARSE** (carrier: `K = 1000`, `p = 0.4`, `κ = 0.7` quick; the curve `p = 0.3`, `K = 30`
  staked; sector: the whole trace). A grid whose finest has 100 steps (grids of 25, 50, 100).
  The estimate must exceed T-OURS and the reading must come out VOID, not a pass. On paper
  `~10⁻⁵` (sixth order from the ladder); read `9.4×10⁻⁶`. (A first reading of "100 steps" as
  grids of 100, 200, 400 gave `1.09×10⁻⁹`, VOID by 9 % only; that reading was mine and is replaced.)
- **P-WUP** (carrier: `K = 20` and `100`, `p = 0.4`, `κ = 0`; sector: the washout of the
  projected population, nonzero wherever `W > 0`). The washout multiplied by `1 + 10⁻⁵`, a
  plant near the comparison's tolerance (1,000 times T-TRACE). On paper `d ln Tr/d ln W` is
  between `-0.8` and `-1.3`, so the shift is in `[-2×10⁻⁵, -3×10⁻⁶]`; read `-1.20×10⁻⁵`
  and `-1.14×10⁻⁵`. Staked: at the T5 curve `p = 0.3`, `K = 30`, at least one mismatch.
- **P-G3** (carrier: `K = 10`, `θ = 0.6`, `Δε = 0.3`, `W = 0`; sector: the trace, which
  must be nonzero, and is about `1` there since every decay converts). The conservation
  gate itself. On paper `d(a + b)/dz = ε₁ D(N_N − N_eq) − W pᵀNp`, in which `κ` does not
  appear once `W = 0`: the generator's two trace rows have no entry in the coherence's
  column, so the difference is rounding. Bar `10⁻¹⁰`, about a hundred times the rounding
  expected from some twenty squarings a step over `14,000` steps.

## Branches (in the order they are resolved)

Every number compared is one of three things: AGREE (within its tolerance), DIFFER (outside
it) or VOID (our own estimate above T-OURS, or a search for a crossing that did not converge:
a VOID is never a pass). Every verdict (A1, A2, A2s PASS; A3, A4 KILL, each by the same rows
as in T5) is SAME, DIFFERENT, or UNDETERMINED. A verdict is UNDETERMINED if any number that
determines it is VOID. **The numbers that determine a verdict** are: for A1, the twelve
measured slopes and `S1`s; for A2 and A2s, the thirteen staked rows' `κ½` and `κ½,pred`, the
curves' `f` values at the grid cells that bracket each crossing, and the three fitted slopes;
for A3, the rows' `κ90`, `κ90,pred` and the edge; for A4, every curve's `f` values (the
monotone and range checks) and `Tr(0)`, `Tr(10⁷)`. Every other compared number is
non-determining.

The branches are applied in this order, the first that holds is the outcome, and every possible
result falls in exactly one:

1. **(V) OUR INSTRUMENT IS WRONG.** Any gate with a known answer fails: G0, G1, G2, G3, G-X,
   EQ0 (a), (b) or (c) outside its bar; or any plant (§"Plants") does not land where that
   section says. G1, G3 and EQ0 (a), (b) have answers independent of T5; G2's limit has an
   independent law (a `1/κ` approach), and it is placed here by the lead's instruction. Nothing
   after this line is read. The instrument is mended under an amendment committed alone, and every
   stake is rerun. No claim about T5 is made.
2. **(U) UNDETERMINED.** Not (V), and some verdict-determining number is VOID. It licenses
   nothing about T5; what follows is to fix the instrument (by amendment) and rerun. A VOID in a
   non-determining number is not (U); it is a named exception in (b).
3. **(c) NOT REPRODUCED.** Not (V) or (U), and some verdict is DIFFERENT: an arm that passed
   in T5 fails here, a kill does not fire, or it fires by a different row. T5 may not be cited
   as banked on this record until the disagreement protocol below has been carried out.
4. **(b) REPRODUCED WITH NAMED EXCEPTIONS.** Not (V), (U) or (c): every verdict is SAME, and at
   least one compared number DIFFERs or is VOID (a non-determining one). Each exception is named
   with both values and goes through the disagreement protocol.
5. **(a) REPRODUCED.** Every compared number AGREEs, nothing is VOID, and both kills fire as
   kills by the same rows. The sentence licensed: "a second integration of the same
   transcription reproduces T5's arithmetic." Nothing more.

## The disagreement protocol (for any DIFFER, in (b) or (c))

The third integration is **the same two methods run tighter, not a third method**: ours on
grids of 2,000, 4,000 and 8,000 steps (then 4,000, 8,000, 16,000 if needed), and T5's code at
`rtol = 10⁻¹²`, `atol = 10⁻¹⁷` (its own G5 setting), run on the lead's word. Then, for each
excepted number:

- **The side whose number is stationary under refinement is the one believed**, that is, moved by less than
  its own tolerance. If ours moved by more than T-OURS, ours was not converged and the number
  becomes VOID (branch (U)); if T5's moved by more than the tolerance in question, T5's banked
  number is not good at that digit and the exception is a finding about T5.
- **If both are stationary and they differ, the two instruments integrate different
  equations**: the transcription of the equations differs. T5 is then not to be cited
  until a line-by-line audit of `lepto.py` against the source papers (BDJM eq. 52-55 and 65;
  hep-ph/0611337) has been made; this campaign does not make that audit.
- If both moved, neither is believed, and the report says so.

## Disagreements found between T5's code and its two documents

Read while transcribing; none changes a T5 verdict, and none is corrected in the vendored
copy.

1. **G3 was not run on the instrument the documents name.** `t5/PREREG.md` and
   `t5/gauge_summary.log` give the instrument as "Radau, rtol 1e-10"; `t5/gauge.py` runs G3
   with `method='LSODA'`, at `θ = 0.6` (`p = 0.68`), a point no arm uses.
2. **"Infinity" is three numbers.** The documents write `Tr N(∞)`. The curves use
   `κ = 10⁷`; G2 was gauged at `10⁶`; the `W-scaled` plant uses `10⁹`. `Tr(10⁷)` differs
   from the flavoured equation by `4 × 10⁻⁹` to `4.3 × 10⁻⁸` relative on the fifteen
   curves, a tenth of G2's values, as a `1/κ` approach should.
3. **`S1`'s inner integral stops at `z = 60`,** where the prereg writes `∫_z^∞ W`.
   Immaterial: `W(60)/K` is of order `10⁻²²`.
4. **"Radau at rtol 1e-12 and LSODA agree to 4 digits"** (`t5/RESULTS.md`) understates its
   own file: in `t5/posthoc_overshoot.json` the two agree to `2.2 × 10⁻⁹` in `f`, and
   Radau at `10⁻¹⁰` and `10⁻¹²` to `4.4 × 10⁻¹⁴`.
5. **`kappa_at` would misindex** if `f` reached the level at the grid's first point
   (index `−1`). No curve does.
6. **A1's residual has a cause the results do not name.** The ratios fall from
   `1 − 1.0 × 10⁻⁷` to `1 − 3.1 × 10⁻⁷` as `K` rises; that is the size and trend of the
   difference quotient's own error at `h = 10⁻⁴` (T-A1). The author's reading; P1 tests it.

## In this programme's own terms (a reading to be tested, not a result)

There are two views of the flavour state here. The coarse one keeps the two populations
`(a, b)`; the fine one keeps the whole matrix, coherence included. When the reader is fast
(`κ` large) the coherence is slaved and the populations predict themselves: the coarse view
is closed, and it is the fully flavoured Boltzmann pair. When the reader is absent the
closed coarse view is a different one, the single projected population `pᵀNp`: the
unflavoured equation. Between the two, neither coarse view is closed and the coherence must
be carried.

On that reading the crossover T5 located IS where a coarse view stops being closed, `κ½` is
the boundary of the regime in which the populations suffice, and T5's leak rate
`2κC²S²`, independent of `W`, is the price of dropping the coherence per unit of reading.
A4's kill then says something sharper than "not monotone": between the limits the fine
view holds more asymmetry than either closed coarse view can account for.

None of this is measured here. No closure defect is computed, no budget is declared and no
gate of `engine/crates/holon-closure` is run on this carrier. It is the sentence that would
connect T5 to this programme's object, and it is owed its own freeze, with a defect of the
population view as a function of `κ` and a stake on where it crosses a declared budget.

## What it earns, and what it does not

- **Earns, if (a):** T5's arithmetic integrated twice, the second time in this engine and
  gated there. A second integration of the same transcription reproduces it. Nothing here
  checks the transcription beyond EQ0.
- **Does not earn:** any discovery. A reproduction is a referee's act.
- **It says nothing about** `ε₁`, any source of CP violation, any violation of `B` or `L`, or
  the observed asymmetry `η_B ≈ 6.1 × 10⁻¹⁰`. **The observed asymmetry is not predicted
  here, in T5, or anywhere on either record.** T5's own section on it says the framework
  supplies neither the sign nor the size.
- **Does not extend T5's physics.** The model omits oscillations, spectators, `ΔL = 2`
  terms and the third flavour; T5 says its overshoot's size is a property of that toy.
- **Owes credit:** `conformance/crystal/MATTER_SWEEP.md` missed T5 in its prior-art pass.
  That note is on another branch and is not edited here.

## Compute

Tasks, not durations. **The staked run is made once, after the freeze.**

1. The quick tests (everything not `#[ignore]`d) have been run and pass on the revised crate.
2. The staked group: more than 3,500 trajectories (each three grids of 1,000, 2,000 and 4,000
   steps); a trace costs about 8 ms in an optimised build, the grids about a third of a second to
   build. Memory is a few megabytes.
3. Only in branch (b) or (c): the third integration, which needs T5's Python to be run at its
   tighter setting, on the lead's word.

## Open to the reviewer

Weakest first.

1. **The crate compiled, and what that changed is recorded here.** The first draft's rule
   failed its own bars at stiff points (§"The convergence ladder"); the staked rule was changed
   to Gauss-Legendre, the tolerances not. The new rule is of the same family as T5's
   (collocation Runge-Kutta), so the independence of method is weaker than the first draft
   claimed; the cross-check G-X against the midpoint rule at `K ≤ 20` is the evidence that the
   code is not tuned to one scheme, and no more than that.
2. **T-TRACE is a bound, not a measurement.** "A hundred steps" is assumed; T5's step count
   is not in its record. T5's own cross-checks argue for a bar forty times tighter (B1).
   A loose bar here cannot hide a wrong model (the plants land at `0.01` to `13`), but it
   could hide a real disagreement of `10⁻⁹` to `10⁻⁸`.
3. **The exponential midpoint rule was tested on this problem and failed** (§"The convergence
   ladder"). The Gauss rule at `K = 3000`, beyond the draft's range, sits at a rounding floor
   of `3×10⁻¹⁰`, so a curve at that `K` would be near T-OURS. The draft's largest `K` is 1,000,
   where the floor is `10⁻¹²`.
4. **T-S1 and T-A1 rest on the author's model of T5's errors,** which T5 does not report.
5. **The transcription is shared.** Both instruments integrate what `lepto.py` says. An
   error in reading the papers' equations into `lepto.py` is invisible to this campaign
   except through EQ0 (§"Stakes"), which reaches `D`, `W`, `N_eq` and the thermal start, not
   the density-matrix washout `(W/2){P, N}`, not the reading `-κ offdiag N`, and not `E`.
   Nobody here has checked `lepto.py` against BDJM's eq. 65 at source.
6. **The claim that `S1` is the exact derivative,** on which P1 rests. At `κ = 0`, in the
   `(p, ⊥)` basis, `N_pp` decays at `W`, `N_⊥⊥` is conserved and the trace has no
   off-diagonal part. The trace at the end, pulled back to `z`, weighs `N_pp` by
   `e^{−∫_z W}` and `N_⊥⊥` by `1`. The reading's first-order source is `−offdiag(N₀)`,
   whose `pp` part is `−2CS c` and whose `⊥⊥` part is `+2CS c`. Their weighted sum is
   `2CS c (1 − e^{−∫_z W})`, which is T5's integrand. Worth a second pair of eyes.
7. **Provenance.** The source is untracked; the freeze hashes match, which shows which
   files `RESULTS.md` means and not when they were written.
8. **The "Holon's terms" section is prose.** It is marked untested; a reviewer may still
   find it claims more than a reproduction can bear.

---
witness: none (every stake is a comparison of two numerical integrations; no Lean theorem in `lean/CIRISHolon/` instantiates the density-matrix equation)
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-BAR-FROM-THE-READ, M-VACUOUS-SUCCESS, M-FIRST-VIOLATION-ONLY, M-EXIT-DISCRIMINATOR, M-STALE-INSTRUMENT, M-FORMAT-FLOOR, M-PROVENANCE-OVERREACH, M-VALIDATED-NOT-WIRED, M-TRUNCATION-AS-ERRORBAR, M-ONE-MODEL-DELTA. These are the registered ids this text contacts.

- M-PLANT-OBS: each plant is shown on paper to land outside the band it guards before it is proposed; none has been run, and a plant that misses voids the campaign (branch V).
- M-PLANT-SECTOR: each plant names its carrier and the quantity it must be nonzero in.
- M-BAR-FROM-THE-READ: no tolerance comes from a reading of this instrument; the ladder criterion for the sixth-order rule was written after the ladder was read, and that is stated in §"The convergence ladder"; EQ0(c)'s bar is the paper's own 30 %, written after the instrument's readings at `K = 10` and `100` had been seen (§"Stakes"). Several come from T5's reads (T-A1 from its `κ0`; T-S1 from what its A1 leaves unexplained); those are flagged as the author's model and as blanks B1 and B2.
- M-VACUOUS-SUCCESS: every block prints the count of numbers compared and fails on zero.
- M-FIRST-VIOLATION-ONLY: every block collects all mismatches before it fails.
- M-EXIT-DISCRIMINATOR: the zero-finder returns whether it converged, and a search that ran out is reported as no crossing.
- M-STALE-INSTRUMENT: the instrument (a three-stage Gauss-Legendre rule, after the first draft's midpoint rule failed its bars) was committed and its convergence ladder recorded here before the freeze and before any staked run; after the freeze a fix that touches a stake is an AMENDMENT committed alone.
- M-FORMAT-FLOOR: the record's constants are taken from its JSON at full precision, not from the rounded figures of its results or logs.
- M-PROVENANCE-OVERREACH: the hashes show which files were copied, not when they were made; §"Open to the reviewer" item 7.
- M-VALIDATED-NOT-WIRED: the staked tests call the same public functions the quick tests gate; there is no second code path.
- M-TRUNCATION-AS-ERRORBAR: the instrument's estimate is the difference of two extrapolated values, used as a bar on our side only (T-OURS) and never quoted as T5's error.
- M-ONE-MODEL-DELTA: both instruments integrate one transcription of one model; §"Open to the reviewer" item 5.
