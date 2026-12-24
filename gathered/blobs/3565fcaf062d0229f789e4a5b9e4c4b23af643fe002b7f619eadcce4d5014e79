# HAND-6: light's price at zero momentum on the four-band beat, at the walk's strength and on a ladder in the window `(0.79448, 1]`

FROZEN 2026-12-13 by the lead, after one adversarial review (the revision is `35dda54a`). The review (`hand6_prefreeze/REVIEW.md`: FIX, THEN FREEZE;
2 blockers, 4 majors, 4 should-fix, 8 notes) read the draft at `3661f1a1` (`hand6_prefreeze/STAKE_DRAFT_as_reviewed.md`);
every finding is accepted and applied in one pass (`hand6_prefreeze/REVIEW_RESPONSE.md`). No code for this stake
exists. Campaigns 44 and 133, the first owed edge of `STEELMAN.md` ("the hand"). Records will be
`conformance/unify/hand6_runs/`. The derivations are `conformance/kernel_spike/SURVEY_HAND6.md`. `HAND5_STAKE.md` with
amendment 1, `HAND1_STAKE.md` with amendments 1 to 6 and `LORENTZ3C_ROUTE_R.md` are used by reference where named.

## 0. The spine and the record, read first

- `CIRISHolon.StraightLine.step2_three_frames_one_beat`, `beat_axes_alike`: on the beat the three directions are
  alike.
- `CIRISHolon.ConeCount.origin_cancels`: the origin's cone weighs electric `+1` and magnetic `+1`, so its logarithm in
  light's speed is zero. `ConeCount.all_36`: all 36 cones give `L = -1.845477`; `corners_cancel`: the eight corners
  give zero.
- `CIRISHolon.MirrorCarrier.node_carrier`, `CIRISHolon.WilsonRead.gap_iff`: at a node the carrier is `s · mix (m)`,
  and its gap closes exactly when `m` is a multiple of `π`.
- `CIRISHolon.ReadLaw.law_zero_iff`, `CIRISHolon.ReadLeak.beat_leak`: the mass `m = λ G / 3` is zero at the origin
  and nowhere else; at `λ = 1` it is the colour-axis read's leak, `G / 3` a beat.
- `CIRISHolon.LinkRead.turnOp_dress`: a link enters the mass's turns as it enters the hops, so at zero momentum a
  uniform link shifts `k` in every factor of the carrier.
- On main (#420, #423), the ground of this stake: `NoLogAtOne.massless_at_one` (at `λ = 1` the origin is the only
  massless node), `gapped_at_one` (every other orbit gapped, its half-gap `dist (m, π Z)` in closed form, the corners'
  `2π - 6 = 0.2832` the smallest), `no_log_at_one` (the massless count's share is zero), `mix_scalar_iff` (a gap closes
  exactly at `sin m = 0`), `closing_cases` (the closings at `λ = j π / M`) and `closing_above_quarter` (in `(π/4, 1]`
  only the orbit at `π - θ` closes, at `2π / M_9 = 0.79448`). `GappedNoLog.bounded_no_log` and `gapped_no_log` (a
  response bounded as `q -> 0` has no logarithm; the massive cone's is bounded), `NodeGap.node_sep_lower` (on the 2 by
  2 block the levels stay apart by `2 sin μ - 2 ε`), `NodeVertex.node_no_log` (every vertex bounded; on the block model
  a gapped node has no logarithm). The 4 by 4 carrier's gap near a node is carried by this stake as a numeric gate,
  G-Z8, as the research lead ruled (`NODE_VERTEX.md`).
- The record: HAND-1 stage 1 read light on the massless beat as RUNS, `L = -1.92640` against the 36 cones'
  `-1.845477`. HAND-5 (frozen) reads light by a fit in `q` on six momenta and the electron by Route R. Route R reads
  the electron's price as `X = -[(2 π)^-3 PV ∫_F g d^3 l + 1/(24 π^2)]`: a principal value plus the origin's constant
  (`LORENTZ3C_ROUTE_R.md`). This stake reads light the same way.
- The hypotheses each cited theorem needs, and where the run constructs them: `node_carrier` needs `U = s · 1`, true
  at the 36 nodes (HAND-5's G-W0, `8.08e-16`, `hand5_runs/CHECKS_MATRIX.txt`); `origin_cancels` needs the origin's
  velocity matrix `V = I`, constructed by G-W0's origin speed `1.0000000000` on 26 directions and read again as the
  origin's form by G-Z2; `gap_iff` needs `v = 0`, at the nodes; `turnOp_dress` needs the link on every hop and every
  turn, which the certified point carries (HAND-5's G-W3, `1.40e-15` at `λ = 1`); `bounded_no_log` and `node_no_log`
  need the denominators bounded below and the response bounded near each gapped node, which G-Z8 constructs on every
  point the read evaluates off the origin's own cone.

**What has been seen before this draft:** section 8. In short: the continuum cone's constants; the certified point
pointwise at `λ = 0` and `λ = 0.5` only; the four-band band structure (no integrand) at `λ = 1` and at the ladder's
strengths; HAND-5's measured cost law for `I0` and HAND-1's ridge records, read; the review's own computations, all off
the staked point. No zone integral of any integrand exists at any `λ` on the four-band carrier, and no value of the
integrand at `λ = 1` or at a ladder strength.

## 1. The question

**At the walk's own strength `λ = 1`, is light's one-loop price on the four-band carrier, read at zero external
momentum as a principal value plus the origin's constant, the electron's?** And on a ladder in the window
`(0.79448, 1]`, where light's price is a smooth function of the strength next to the walk's own, where does the
difference change sign?

## 2. Definitions

- **The carrier.** HAND-5 section 2 with amendment 1, unchanged: the beat `U(k)` of `beat_list()`, the mirror
  `U(k)†`, the mass `m(k) = λ G(k) / 3`, `W = E · diag(U, U†) · E`, `E = mix (m / 2)`, the vacuum (the two bands with
  phase in `(0, π)`), the static scalar and link with their vertices.
- **The gap.** In each spin sector `cos Φ = cos ω cos m`; the gap is the half-gap `min (Φ, π - Φ)` of the four-band
  carrier, `dist (m, π Z)` at a node (`NoLogAtOne.gapped_at_one`). HAND-5's records print the node gap whole,
  `2 min (Φ, π - Φ)` (`0.5664 = 2 × 0.2832` at `λ = 1`); every gap in this stake is the half-gap.
- **The point.** `I_X(k; q)`: the real part of the certified point `h5_eval_args(field, 0, λ, q, k)` (`SPEC_HAND5.md`,
  `kernel_h5.wasm`), field `X` the scalar `φ` (0) or the link `A_a` (`a + 1`); `E2[X, q] = (2 π)^-3 ∫ I_X(k; q) d^3 k`.
- **The coefficient of `q^2`.** `[I_X]_2(k; e) = lim_{q -> 0} [I_X(k; q e) + I_X(k; -q e) - 2 I_X(k; 0)] / (2 q^2)` at
  fixed `k ≠ 0`, `e` a unit axis.
- **Light's speed at zero momentum, per block and per frame.** For light along `j` with polarisation `a` (`c` the
  third axis): `S_{j,a}(k) = -[I_φ]_2(k; e_a) / 6 - [I_{A_a}]_2(k; e_j) / 6` (the `6` is `2 N_f`, HAND-5 section 2).
- **The principal value at the origin.** `PV_O ∫ = lim_{r -> 0}` of the integral over the zone less the ball
  `|k|_T < r` (`|k|_T` the distance to the origin on the torus), in the filled state's momentum `k`. The excision is a
  sphere: a cube moves the transverse value by `-4.26e-4` (21 `b`) and the longitudinal by `-8.52e-4` (review, item 3).
- **The origin's constants**, the continuum cone's static responses on that sphere (survey section 2; derived again by
  the review, item 1): `C_O = -1 / (40 π^2) = -0.0025330296` for a transverse pair, `C_long = 1 / (30 π^2) =
  0.0033773727` for a link along its own axis.
- **The read.** `D0(j, a) = (2 π)^-3 PV_O ∫ S_{j,a} d^3 k + C_O`; `delta(j; a) = D0 / 2`; the polarisations
  `delta_plus,j = delta(j; j + 1)` and `delta_minus,j = delta(j; j + 2)`, axes counted cyclically; `delta_plus`,
  `delta_minus` their means over `j`; `delta_gamma` the mean of the two (HAND-1 section 2).
- **The longitudinal identity.** `S_long,a(k) = [I_{A_a}]_2(k; e_a) / 6`; a longitudinal static link is pure gauge up
  to the mixed hops (`E2 = O(q^4)`), so `Z_long,a(0) = (2 π)^-3 PV_O ∫ S_long,a d^3 k + C_long = 0`.
- **The origin's forms** (the continuum cone's, survey section 2; `n = k / |k|`):
  `S_{j,a} = f_{j,a}(n) / |k|^3 + O(1 / |k|)` with `f_{j,a} = -1/4 + n_a^2 / 2 + (3/4) n_j^2 - (5/2) n_a^2 n_j^2`, mean
  zero on the sphere; `S_long,a = (1 - n_a^2)(1 - 5 n_a^2) / (2 |k|^3) + O(1 / |k|)`; and at the scale `|k| ~ q`, with
  `u = k / q`, `q [I_even - I_0] / 6` (the scalar's with `-1`, the link's with `+1`) tends to the continuum cone's
  `Φ_E(u) = Σ_± (1 - û·(u ± e_a)^) / (2 (|u| + |u ± e_a|))` and
  `Φ_B(u) = -[Σ_± M(u, u ± e_j) / (|u| + |u ± e_j|) - (1 - û_a^2) / |u|]`, `M(u, w) = (1 - 2 û_a ŵ_a + û·ŵ) / 2`.
- **The origin's gap law.** Near the origin the half-gap is `3 |k|` a beat (G-W0's speed, one cell a frame): its
  minimum over 4,000 directions at `|k| = 0.1` is `0.30003` to `0.30012` at the five strengths read, and `3 |k|` within
  `4e-4` relative out to `|k| = 0.27`. The origin is massless at every strength (`ReadLaw.law_zero_iff`).
- **Light massless at zero momentum.** `m0_a = (2 π)^-3 ∫ I_{A_a}(k; 0) d^3 k / 6`, zero because the link's `q^0`
  integrand is `∂_a^2` of the filled phases; the scalar's `q^0` integrand is zero mode by mode.
- **The origin's mean.** `μ_O(j, a) = (2 π)^-3 lim_{r -> 0} r^3 ∫ dΩ S_{j,a}(r n)`; zero by `origin_cancels`.
- **The electron's read.** `delta_f(λ)`: HAND-5's, Route R on the four-band line with amendment 1's `Q`, readout
  `(κ, ξ, p) = (3, 1.8, 0.8) μ`. At `λ = 1` it is HAND-5's own read; at the ladder's strengths it is read on HAND-5's
  certified electron instrument at levels 3 and 4, its error `e_f(λ) = |delta_f(level 4) - delta_f(level 3)|` (at
  `λ = 0` the record's step from level 3 to level 4 is `6e-7` and from level 2 to level 3 `4.4e-5`).
- **The strengths.** `λ = 1` (staked) and the ladder `λ = 0.82, 0.86, 0.90, 0.95`, in the window `(0.79448, 1]`,
  where light's price is a smooth function of the strength next to the walk's own.
- **The closings** (`m = n π` at a node; `NoLogAtOne.closing_cases`; survey section 4): `λ = π/8 = 0.392699`
  (`(π, π, π)`, `n = 1`), `0.397241` (the orbit at `π - θ`, `G = 23.725613`, `n = 1`), `π/6 = 0.523599` (the corners,
  `n = 1`), `3π/16 = 0.589049` (`(π, π, 0)`, `n = 1`), `π/4 = 0.785398` (`(π, π, π)`, `n = 2`), `0.794481` (the orbit
  at `π - θ`, `n = 2`; the one closing in `(π/4, 1]`, `closing_above_quarter`), `π/3 = 1.047198` (the corners,
  `n = 2`). `λ = 1` lies in `(0.794481, π/3)`.
- **The bar.** `b = 2e-5`.

## 3. Instrument, gates and checks (a red gate means no staked read is taken)

**Kernel tier.** The certified HAND-5 point, unchanged: `kernel_h5.wasm` (digest `3cb5be4c`, as its pins record it;
gate and plants green, `hand5_runs/GATE_HAND5_amend2.txt`) and its certified device layout, the register layout's
second form (`0d99acd9`, G-DWg `4d98a42d`, branch `hand1/h5-light-gpu`), bit for bit with the Rust referee
`holon_kernel_ref::hand5`. No new integrand code. The driver `engine/kernel/hand6_drive.mjs` (a specification of its
own, committed alone before code) takes the layout, the step rule, the Richardson pair and every sum in a binding
order; its twin `hand6_drive_ref.rs` is bit for bit with it. The mathematics referee `holon_unify::hand6` (Rust) holds
the band structure, the strips, the closings, the constants and the forms, and `S` exactly: a second-order jet in `q`
along `e` through `hand5::pol_integrand_f`, made generic in its scalar type. At `q = 0` every branch of that function
is on its series side (`phi1` below `|z| = 1e-3`, `phi2` below `1e-2`, each exact through `z^4`), and the projector's
`1e-14` cuts are met only at nodes, which the modes avoid. Every stencil point of the instrument stays on the series
side too: `|z| <= 0.5 · max |∂_j m| · 2^-10 = 0.5 · 1.732 · 9.77e-4 = 8.5e-4 < 1e-3` at `λ <= 1`, so no stencil
straddles a branch of the certified point. Rust is the referee.

**The layout.** A radial partition `ψ(r) = erfc ((r - 0.45) / 0.05) / 2` of `r = |k|_T`. The origin's ball `r < 0.9` in
spherical coordinates: Gauss-Legendre in `r` on the panels `[0, 0.3]` and `[0.3, 0.9]`, `48` nodes each, a product
rule of `48` Gauss-Legendre nodes in `cos θ` and `96` periodic nodes in `φ`, the angular sum taken first (exact on
`f`'s degree-4 polynomial, so the principal value is realised on every sphere). The exterior `(1 - ψ) S` on the
periodic product grid of `N^3` points shifted by half a step, `N` a multiple of `32`. The grid from the strip:
`δ_λ` the smallest strip (G-Z0), `N' = 32 ⌈17.5 / (32 δ_λ)⌉`, `N = N' + 32`, `N'' = N - 64`; at `λ = 1`, `δ = 0.0687`,
`N = 288`, `N' = 256`, `N'' = 224`; on the ladder `N = 160, 128, 160, 160` at `0.82, 0.86, 0.90, 0.95`. The step rule
`h(k) = min (|k|_T / 64, 2^-10)`, and `S = (4 S(h/2) - S(h)) / 3` with `S(h)` the even second difference at `h`: five
calls of the point per field and axis, 52 a point for the twelve combinations (the scalar on 3 axes, each link on 3
axes of `q`).

**The count** (survey sections 5 and 10). A tolerance `τ` on each line's `(2 π)^-3 PV ∫ [I_X]_2` moves `D0` by at most
`τ / 3`; G-Z3's bar allows `|ΔD0| <= 2b/9 = 4.4e-6`, so the read needs `τ <= 1.3e-5`, where the fit route's `I0` needs
`2.5e-11` (it divides by `q^2 = 3.9e-5`). The grid's count is exact before it runs. At `λ = 1`: the read at `N = 288`
with the ball, `2.43e7` points and `1.27e9` calls; the checks at `N' = 256` and `N'' = 224` and the ball at three
quarters of its orders, `2.82e7` points and `1.47e9` calls; G-Z3's step-halved line on the `N'` layout with its ball,
`S(h/2)` reused and `I(k; ±h/4 e)` new, 24 calls a point, `4.1e8`; in all `3.15e9` calls. On the ladder `1.62e9`. On the
register layout's second form (7.4 to 8.7 million scalar calls a second, 3.7 to 5.1 million link) the read at `λ = 1`
is about 250 card seconds and `λ = 1` with every check about 630. HAND-5's measured law for `I0`
(`points = 7.14e8 (tol / 2.5e-8)^-0.50`, `hand5_runs/COST_I0.txt` on `hand1/h5-light-gpu`) puts an adaptive driver for
`S` at `3.1e7` to `5.4e7` points a line, a floor: `S`'s peaks go as `Φ^-3` where `I0`'s go as `Φ^-1`, and its origin
needs the ball. HAND-1's ridges, the slow cones' valleys at `λ = 0`, are lifted in the window by the bound of section 5
to a half-gap of at least `0.96` (`1.17` at `λ = 1`), which G-Z0 reads at HAND-1's recorded ridge points, so no ridge
crosses the grid in the window.

- **G-Z0, the carrier and its gaps.** On the referee's matrices (`examples/hand5_checks.rs`), at each `λ` read and
  before its integrals: HAND-5's G-W0, G-W3, G-W8 and G-W9, each at its own bar (the record has G-W0, G-W8, G-W9 at
  `λ = 1`, `1/4`, `1/16`, `1/64` and G-W3 at `λ = 1`, `CHECKS_MATRIX.txt`). Then, before any integral: the gap's minima
  off the origin (a 60-point grid and descent on `cos Φ = cos ω cos m`) and the strip, the smaller of the nearest
  complex zero of `1 - cos^2 ω cos^2 m` on the three axis lines through each minimum and on every line of a `3 x 48^2`
  family (512 samples a line, the origin's ball left out); the smallest gap `g_λ` is at least `0.05`, else NOT READ at
  that `λ`. At `λ = 1` the referee reproduces the survey's `0.11104` and `0.0687` within `1e-4`. The ridges: at HAND-1's
  20 recorded ridge points (`hand1_runs/DRIVE3_POINTWISE2.txt`: the climbs about `(π/3) e_0` and `(π/3) e_1` and the
  two polished off-axis ends), the half-gap is at least the bound `max (dist (ω, π Z), dist (λ G / 3, π Z))` of section 5
  within `1e-12`, and the bound is at least `0.95` (`G` runs `3.773` to `4.803` there; the bound reads `1.031` at
  `λ = 0.82` and `1.258` at `λ = 1`).
- **G-ZT, the twin.** At `λ = 0.3` (off every read strength), `N = 32`, the ball's orders halved: the driver on 1 and 4
  threads and the twin, every bit pattern and count equal; values are not printed.
- **G-Z1, the zero-momentum integrand (a).** At each `λ` read, at 1,400 fixed modes (1,000 uniform on the zone, 200 on
  spheres `|k| = 0.01, 0.003, 0.001` about the origin, 200 within `0.1` of the eight near-closings; an LCG with seed
  `0x4836_2026`) and the twelve combinations: the instrument's `S` against the referee's jet within `1e-7 (1 + |S|)`.
  The Richardson pair's own error is `1.5e-8` relative near the origin and `1.0e-8` at the near-closings, its rounding
  `4e-12` relative near the origin and `1e-8` absolute elsewhere (review, item 6).
- **G-Z2, the origin against its closed forms (b).** At each `λ` read: (i) on 98 directions (the 26 of `{-1, 0, 1}^3`
  and 72 of a seeded draw), `r^3 S_{j,a}(r n) - f_{j,a}(n)` falls by at least `3` at each halving from `r = 0.01` to
  `0.0025`, and the value extrapolated in `r^2`, `(4 X(0.0025) - X(0.005)) / 3` with `X = r^3 S`, equals `f_{j,a}(n)`
  within `1e-6`; (ii) the inner limit: at `q = 1e-3` and `5e-4`, at 96 points `u` (`|u| = 0.3, 0.8, 1.2, 3`), the
  point's `q [I_even - I_0] / 6` against `Φ_E` and `Φ_B` within `2 q^2`; (iii) the longitudinal identity on the read's
  own layout: `|Z_long,a(0)| <= b / 10` on each axis; (iv) the constants: the referee integrates `Φ_E - Φ_B` and the
  longitudinal `Φ` over `|u| < U` at `U = 24, 48, 96` (spherical, the angular rule first), extrapolates in `U^-2` (the
  steps fall by `4.00`) and matches `C_O` and `C_long` within `1e-9`. (ii) and (iv) close the chain from the point to the
  constant. (iii)'s reach: a cube excision moves the longitudinal value by `-8.52e-4`, 426 times its bar.
- **G-Z3, resolution (c).** `N_gamma = 3 max_{(j, a)} max (|D0(N) - D0(N')|, |D0(N) - D0(N'')|, |D0(ball) - D0(ball at
  3/4 orders)|, |D0(h) - D0(h/2)|) / 2 <= b / 3`, the last with the step rule halved on the `N'` layout. The derived
  forecast at `λ = 1`, from the strip and the corner regions' weight (`2 P (δN)^{1/2} e^{-δN}` for each of 3
  directions, `P ≈ 0.4`): `2e-6` at `N'' = 224`, `2.3e-7` at `N' = 256`, `2.7e-8` at `N = 288`. The `(δN)^{1/2}` is the
  one-dimensional form of an order-`3/2` peak; on a synthetic periodic massive cone the review measured the error at
  `3e-4` to `0.27` of this law (review, item 5), so the forecast is conservative. The alias oscillates with `N`, which
  is why `N_gamma` takes the larger of two grid differences.
- **G-Z4, the record (d).** At `λ = 0`, about each of the 36 nodes on ellipsoids `|V_n δk| = ρ`, `ρ = 1e-3` and
  `5e-4` (`V_n` the node's velocity matrix per frame, from the referee), step `h = ρ / 1024`:
  `(2 π)^-3 |det V_n|^-1 ρ^3 ∫ dΩ S_{j,a}`, extrapolated in `ρ^2` and averaged over the six pairs, equals the node's
  electric less magnetic part (`hand1_runs/logs_from_nodes.txt`, the pair averages) over `12 π^2` within `3e-6` (four
  times the table's rounding, `1e-4` in units of `1 / (12 π^2)`), and the sum over the 36 nodes equals the record's
  `L = -1.845477` within `1e-5` on each pair (`ConeCount.all_36`).
- **G-Z5, light massless at zero momentum.** On each `λ`'s layout: `|m0_a| <= b / 30` on each axis, and the scalar's
  `|(2 π)^-3 ∫ I_φ(k; 0) d^3 k / 6| <= 1e-12`.
- **G-Z6, the axes.** Within each polarisation the 3 values of `delta` over `j` agree within `b / 3`.
- **G-Z7, the reversed carrier, an identity.** On the layout `N = 64`, ball orders halved (the grid and the ball are
  symmetric under `k -> -k`): the carrier built on `beat_rev_list()` (point bit `0x10`, `τ_x W(-k) τ_x`) gives
  `delta_gamma` within `1e-10` of the forward carrier's on the same layout. It is an instrument check.
- **G-Z8, the 4 by 4 gap and the gapped nodes** (the numeric gate `NODE_VERTEX.md` assigns to this stake). At each `λ`
  read: (i) at every point the read evaluates (grid, ball, steps) with `|k|_T >= r_c(λ) = max (0.1, 2 g_λ / 3)`, the gap
  is at least `0.99 g_λ` (`0.11104` at `λ = 1`), so every denominator of the integrand at `q = 0` there is at most
  `1 / (2 sin (0.99 x 0.11104)) = 4.56` at `λ = 1`. The cut comes from the origin's gap law: the origin's own cone
  reaches the bar at `|k| = 0.99 g_λ / 3` (`0.0366` at `λ = 1`), and at `r_c` its gap is `3 r_c >= 2 g_λ`
  (`r_c = 0.1, 0.125, 0.267, 0.230, 0.155` at `1, 0.82, 0.86, 0.90, 0.95`). Within `r_c` the origin is held by G-Z2 and
  the principal value, its denominators by `1 / (2 sin (3 |k|))`. (ii) At each of the 35 nodes off the origin, `S` is
  finite: the node's mean `(2 π)^-3 ρ^3 ∫ dΩ S_{j,a}(k_n + ρ n)` falls by at least `500` from `ρ = 1e-2` to `ρ = 1e-3`
  on every pair, or is below `1e-12` at both (a bounded `S` falls by `1000`; a massless cone's mean is its weight, the
  same at both).

## 4. Plants (each nonzero in the sector the plant acts on: the read's integrand, its origin, its grid, its reader)

A plant fails when its gate stays green with the plant in, at the gate's number.

- **P-Z0:** the carrier's strength in the driver and the referee moved onto the closing `0.794481`, every bar kept from
  `λ = 0.82` (`0.99 g = 0.1857`). G-Z0 must read NOT READ at that strength (the gap at the closing node is `2e-6`,
  below `0.05`), and G-Z8 (i) must fail: the gap rises from the closing node at most at the beat's top speed, `3` a beat
  with the mass's gradient `0.242` beside it, so at the grid's points nearest the four nodes at `π - θ`, within `0.034`
  at `N = 160`, it is at most `0.10`, below `0.1857`.
- **P-Z0b:** G-Z0's ridge clause read at `λ = 0.082`, a tenth of the ladder's lowest strength, where the ridges return.
  G-Z0 must fail (the bound reads `0.103` at the recorded ridge points, against `0.95`).
- **P-ZT:** the driver at `λ = 0.30000000000000004` against the twin at `0.3`. G-ZT must fail (some bit differs).
- **P-Z1:** `S` from the one-sided difference `2 [I(k; h e) - I(k; 0)] / h^2`. G-Z1 must fail (above `1e-3 (1 + |S|)`
  at some mode: the pointwise `O(q)` part enters at `1 / h`).
- **P-Z1b:** the referee's jet with the second-order part of `phi1` dropped. G-Z1 must fail on the link combinations
  (above `1e-7 (1 + |S|)` at some mode: the dropped term is `(∂_e m)^2 / 24` in each of `E`'s divided differences,
  `0.125` at `|∂_e m| = 1.732`).
- **P-Z2a:** the step rule `|k|_T / 2` within the ball. G-Z2 (i) must fail (the Richardson remainder is `1.6 %` of
  `f`, against `1e-6`).
- **P-Z2b:** both origin's constants taken as `0` in the reader. G-Z2 (iii) must fail (by `1 / (30 π^2) = 3.4e-3`,
  169 times `b`).
- **P-Z2c:** `C_O = +1 / (40 π^2)` with `C_long` kept. G-Z2 (iv) must fail (by `5.07e-3`).
- **P-Z2d:** the link's `q = 0` term subtracted at `k + q e_j / 2` (the representation shift of survey section 2).
  G-Z2 (ii) must fail (the inner limit moves off `Φ_B` by `O(1)` at `|u| <= 1.2`, against `2 q^2`).
- **P-Z3:** `N'` taken as `32` at `λ = 1` (`δ N' = 2.2`). G-Z3 must fail. Neither the strip nor the partition holds
  the alias there: `e^{-2.2} = 0.11`, and the partition's spectrum at `ω = 32` is `e^{-σ^2 ω^2 / 4} = 0.53`. On the
  review's synthetic cone the error at `δN = 3.1` is `8e-3` to `1.6e-2` of `P`; with `P = 0.4` the planted difference is
  above `3e-3`, 680 times G-Z3's `|ΔD0| <= 4.4e-6`, and above it if the two corner sets cancel to 1 %.
- **P-Z4:** the division by `N_f` in place of `2 N_f`. G-Z4 must fail (the sum reads `-3.690954`).
- **P-Z5a:** the point's plant P-W3 (bit `0x02`, the first sum of `E`'s second-order vertex left out). G-Z5 must fail
  (`|m0| > 10 b / 30` on some axis); its expected `|m0|` is computed by the referee on the `N = 64` layout before the
  read and recorded beside the bar.
- **P-Z5b:** the point's plant P-W8 (bit `0x08`, the mirror's scalar as the adjoint). G-Z5's scalar clause must fail
  (above `1e-3`, HAND-5's G-W9 bar for P-W8).
- **P-Z6:** `delta_plus` on one axis moved by `1e-4` in the reader. G-Z6 must fail.
- **P-Z7:** the point's plant P-W10 (bit `0x20`). G-Z7 must fail (above `1e-3`).
- **P-Z8:** G-Z8 (ii) read at `λ = 0`, where every node is massless. G-Z8 must fail (the means are the node weights of
  G-Z4, the same at both radii: a fall of `1`, against `500`).
- **P-Z9, in the reader** (as HAND-5's P-W6 and HAND-1 amendment 4's P-H6): `(2 π)^-3 · 4π / 6 = 1 / (12 π^2)`, one
  cone's logarithm, added to the two values of `(2 π)^-3 r^3 ∫ dΩ S` at the ball's two smallest radial nodes from which
  `μ_O` is taken, every gate read on the unplanted lines. Outcome 2's test must fire (planted `μ_O = 8.4e-3`, the test's
  left side `8.4e-3 x ln (0.9 / 1.8e-4) = 0.072` against `b / 3 = 6.7e-6`).

## 5. Derived and staked before the read

- **No logarithm at any strength read.** Every strength read is off every closing (G-Z0), so the 35 cones are gapped
  (`node_carrier`, `gap_iff`; off the nodes `|cos ω| < 1`), and the origin's logarithm cancels (`origin_cancels`):
  `μ_O = 0`. Outcome 2 is the instrument's failure, and P-Z9 shows it can fire.
- **Zeros of `d = delta_gamma - delta_f` forced by the closings.** At a closing `W = s (-1)^n` at the node, so the
  orbit's weight in `HAND1_AMEND1.md`'s table returns with the sign `(-1)^n` and `delta_gamma` goes as
  `(w / (24 π^2)) ln (1 / |λ - λ_c|)`: `w = +2.6667` at `π/8`, `+10.0388` at `0.397241`, `0` at `π/6` and `π/3`
  (`corners_cancel`), `-8.0001` at `3π/16`, `-2.6667` at `π/4`, `-10.0388` at `0.794481`; as `λ -> 0`,
  `D0 ~ -1.845477 ln (1/λ)`. At `(π, π, π)` and `(π, π, 0)` the mass has no gradient and the weights are exact; at the
  corners the sum is zero by symmetry, each corner's response being even in its mass; at the orbit at `π - θ` the mass
  has a gradient (`|∇m| = 0.305 λ`, `0.121` at `0.397241` and `0.242` at `0.794481`), the cone's velocity matrix is the
  4 by 3 `(J; ∇m^T) / 3`, and the weight changes by a few percent with its sign, all this section uses, unchanged.
  The electron's line holds the photon in its first band `F`, which holds the origin and the six points `±(π/3) e_a`,
  none of which closes in `(0, π/3]` (`(π/3) e_a` closes at `λ = 6π/7`), so `delta_f` is continuous on `(0, π/3]`. Hence
  `d` has a zero in `(0, π/8)` and one in `(0.397241, 0.589049)`, both below the closing at `0.79448`, across which
  light's price is not continuous with its value at the walk's strength: they are the branch below the closing, derived
  here and not read. In the window `(0.79448, 1]` the price rises from `-∞` at `0.79448`, so a zero of `d` lies in the
  window exactly when `d > 0` somewhere in it.
- **The ridges' floor, bounded.** In each spin sector `cos Φ = cos ω cos m`, so `|cos Φ| <= |cos ω|` and
  `|cos Φ| <= |cos m|`, and at every mode the half-gap obeys
  `min (Φ, π - Φ) >= max (dist (ω, π Z), dist (λ G / 3, π Z))`. `G` depends on neither `λ` nor the beat's gap. On
  HAND-1's ridges `G` runs `3.57` to `5.85` (the low-beat-gap points of the survey's `96^3` grid away from the nodes;
  `3.773` to `4.803` at the 20 recorded ridge points), between the end nodes' `3.5` at `(π/3) e_a` and `4.858` at `θ ε`.
  So the floor's half-gap is at least `0.96` at `λ = 0.82` (`0.957` at the end node `(π/3) e_a` itself), `1.05` at `0.90`
  and `1.17` at `λ = 1` (`1.167` at that end node); its denominators there are at most `1 / (2 sin 0.957) = 0.61` and the projector's `1 / sin Φ`
  at most `1.22`. The floor's `m` reaches `π Z` only where `λ G / 3 = π`, which needs `λ >= 3π / 5.85 = 1.61`: no closing
  is reachable on a ridge in the window. The ridges return as `λ -> 0`, where `m -> 0`.
- No value of `delta_gamma` or `delta_f` at any `λ > 0` is forecast.

## 6. Outcomes: exactly one, taken in this order, at `λ = 1`

1. **NOT READ.** A gate is red, a plant is not caught, or HAND-5's electron at `λ = 1` is not read. Light's
   `delta_gamma` is reported whenever its own gates are green.
2. **RUNS.** `|μ_O| ln (0.9 / r_1) > b / 3` on a pair (`μ_O` from the ball's two smallest radial nodes extrapolated in
   `r^2`, `r_1` the smallest, `1.8e-4`): a logarithm at the origin.
3. **TWO.** `|delta_plus - delta_minus| > b`.
4. Otherwise, with `d = delta_gamma - delta_f`:

| cell | name | reading |
|---|---|---|
| `d < -b` | **LIGHT-FASTER** | light's deficit is smaller than the electron's by `|d|` |
| `-b <= d <= b` | **ONE-SPEED** | light and the electron have one one-loop deficit at the walk's strength |
| `d > b` | **LIGHT-SLOWER** | light's deficit is larger than the electron's by `d` |

**The ladder, its own line, deciding nothing in the table above.** At each ladder strength and at `λ = 1`, `d` takes a
sign only where `|d| > N_gamma(λ) + e_f(λ)` (light's resolution from G-Z3 at that strength; the electron's error, at
`λ = 1` HAND-5's Route R error under its G-W5); otherwise that strength is unresolved. The sequence is `-` at the closing
`0.79448` (section 5), then the signs at `λ = 0.82, 0.86, 0.90, 0.95, 1`. Exactly one branch, taken in this order:

| branch | when | reading |
|---|---|---|
| **UNRESOLVED** | a strength of the ladder or `λ = 1` is unresolved | the ladder's signs are not fixed by its reads; the values and their errors are reported |
| **IN THE WINDOW (n)** | every strength resolved, and the sequence changes sign `n >= 1` times | `n` sign changes at the ladder's strengths, each zero `λ*` of `d` located by linear interpolation in `λ` between two ladder strengths, or bracketed in `(0.79448, 0.82)` |
| **BELOW THE CLOSING OR ABOVE 1** | every strength resolved, and no sign change | no sign change at the ladder's strengths; the strengths of one speed nearest the walk's are not located by this read: below the closing at `0.79448` lie the forced zeros of section 5 |

Five samples do not exclude two zeros between adjacent strengths, or a crossing and a return within `(0.79448, 0.82)`:
each branch reads the signs at the ladder's strengths, no more. Reported with it: `delta_gamma`, `delta_f`, `d`,
`N_gamma` and `e_f` at each ladder strength, and HAND-5's light read at `λ = 1` if it is taken.

**One end-to-end line, reported, deciding nothing.** At `λ = 0.86` (strip `0.1908`, `N = 128`): `Delta(q)` at
`q = 0.01` and `0.005` on the same layout, the ball's radial panels resolving `|k| ~ q`, extrapolated in `q^2` and set
against `D0`. The extrapolation leaves `c q^2 ln 2 / 3 = 2.3e-5 c` beside `D0` for the origin's `c q^2 ln (1/q)` term,
against `C_O = 2.5e-3`: it reads the route's constant at the definition HAND-1 and HAND-5 read.

## 7. What each outcome states, and what is owed beside it

- **ONE-SPEED:** on the carrier, with the read's leak as the mass at its own strength, light and the electron have one
  one-loop price. It is a hit on the carrier, and the strength of one speed is the walk's own, `G / 3` a beat.
- **LIGHT-FASTER or LIGHT-SLOWER:** the gap `d` as a number, and the ladder's branch. The carrier has strengths of one
  speed in `(0, π/8)` and in `(0.397241, 0.589049)` (section 5) in every outcome, below the closing; the read says how
  far `λ = 1` is from one.
- **RUNS (outcome 2):** the instrument's origin is not the carrier's, and no statement about light's price is made.
- **TWO:** the carrier gives light two prices at one loop at `λ = 1`.
- **Owed, as runs of their own:** that the record's read is this one, one read along colour after each hop, where
  floor 4 takes one a beat; that a read's leak is a mass between a thing and its mirror (R-ONE); the partners on
  light's side beside `0.0103789`; the two-loop prices; and, outside ONE-SPEED, what in the walk fixes the read's
  strength at a zero of `d` (campaign 100b).
- No outcome moves a row of the fair table. A row moves by a derivation with its record.

## 8. Seen when this was written

- **On the record.** HAND-1 stage 1: `L = -1.92640` (six pairs, `-1.926359` to `-1.926427`; 5-point fits `-1.898159` to
  `-1.898271`; `N_L = 0.028203`), RUNS. Amendment 1: `c_E = -1.882315`, `c_B = -0.036838`, `L = -1.845477`, the node
  table (`hand1_runs/logs_from_nodes.txt`). `X_F = 0.0205139` (six resolutions on the GPU kernel); Route R:
  `0.0204696` (level 2), `0.0205132` (level 3), `0.0205138` (level 4), the band part `X_B = 0.0247356`, the origin's
  constant `1 / (24 π^2) = 0.0042217`, the principal value `-6.13551` at level 3. HAND-5's electron at `λ = 0`, level 3:
  `delta_f(0) = 0.02051324615` (the axis mean; `PV_0 = -6.1355135115`; level 2 `0.0204695969`;
  `hand5_runs/ELECTRON_GW1_lam0_L3.txt`). HAND-5's pointwise gates at `λ = 1`: smallest node gap `0.5664`,
  `q* = 0.2832`, G-W3 `1.40e-15`, G-W8 `9.99e-16`, G-W9 `1.26e-14` (`CHECKS_MATRIX.txt`).
- **The continuum cone** (survey section 2): `C_O = -1/(40 π^2)`, `C_long = 1/(30 π^2)` in closed form; a ball integral
  gives `Z_E - Z_B = -0.00253250, -0.00253290, -0.00253300, -0.00253302` at `U = 20, 40, 80, 160` and
  `Z_long = 0.003377373`. The review's spherical integral: `-0.0025326631, -0.0025329380, -0.0025330067` at
  `U = 24, 48, 96`, `-0.0025330296` extrapolated in `U^-2`; the cube excision's moves `-4.26e-4` and `-8.52e-4`.
- **The certified point, pointwise, at `λ = 0` and `λ = 0.5` only** (survey section 2's table): the origin's forms to
  `3.6e-5` at `r = 0.005` (falling four times at each halving), the inner limit to `3.5e-7` at `q = 5e-4` (the same),
  for the scalar, the transverse link and the longitudinal link.
- **The band structure, no integrand:** at `λ = 1` the gap's minima `0.11104` (4), `0.11178` (4), `0.34744` (12),
  `0.45680` (12) and five more, strips `0.0687`, `0.0689`, `0.1291`, `0.1616`; below the window, not read, the smallest
  gap and strip `0.2886`, `0.0963` (`1/4`; `0.0977` on the line family), `0.2551`, `0.1701` (`0.46`), `0.1198`,
  `0.0961` (`0.556`), `0.4967`, `0.2272` (`0.687`); at `λ = 0.5` the smallest gap `0.0922`; the gap at the closing node
  `3e-6` at `λ = 0.397241` and `2e-6` at `0.794481`; the origin's gap law at the five strengths read (section 2).
- **The window's band structure, no integrand:** the smallest gap and strip `0.1876`, `0.1387` (`0.82`), `0.4008`,
  `0.1908` (`0.86`), `0.3453`, `0.1702` (`0.90`), `0.2318`, `0.1497` (`0.95`); the `3 x 48^2` line scan at `λ = 1`:
  smallest strip `0.0687`, 1 % of the lines' minima below `0.149`, median `0.537`.
- **The ridges** (HAND-1's records, `DRIVE3_POINTWISE2.txt`): `|f| / q^2` from `3e3` to `2e4` along them at `λ = 0`; the
  valley floor from `(π/3) e_0` to `(θ, -θ, θ)` at a beat gap of `0.010` to `0.075`, and at `λ = 1` a four-band gap of
  `1.17` to `1.57` there; the valley points of a `96^3` grid (`0.03 %` of the zone) at a four-band gap of `1.19` and more
  at `λ = 1`; at the 20 recorded ridge points `G` from `3.773` to `4.803`, the half-gap above the section 5 bound at every
  point, the smallest `1.0324` at `λ = 0.82` and `1.2583` at `λ = 1`, and `0.1187` at `λ = 0.082`.
- **HAND-5's `I0` law** (`COST_I0.txt`): 361,502,720 points at `1e-7`, 714,004,480 at `2.5e-8`, 2.22 million a second.
- **The review's synthetic cone** (review, item 5): the grid's error at `3e-4` to `0.27` of the forecast law.
- **Main's Lean** (#420, #423): `NoLogAtOne.lean`, `GappedNoLog.lean`, `NodeGap.lean`, `NodeVertex.lean` and their
  records.
- **Not seen:** any zone integral of `S`, `Delta`, `Z`, `E2`, `delta_gamma` or `delta_f` at any `λ > 0` on the four-band
  carrier; any value of the point at `λ = 1` or at a ladder strength; HAND-5's electron at `λ = 1` (running).

The regime of every number read here: the beat of `beat_list()`; the four-band carrier of HAND-5 section 2 with
`m = λ G / 3` read once a beat; `λ = 1` and the ladder `0.82, 0.86, 0.90, 0.95` in `(0.79448, 1]`; zero external
momentum as the coefficient of `q^2` at fixed `k` (the Richardson pair at `h = min (|k|_T / 64, 2^-10)`); the principal
value on spheres about the origin in the filled state's momentum, with `C_O = -1/(40 π^2)`; per block and per frame
(`1 / (2 N_f)`); the grid `N` from the strip (`288` at `λ = 1`, `52` calls a point, `3.15e9` calls with every check);
the point on the register layout's second form (`0d99acd9`); the electron by Route R at the readout `(3, 1.8, 0.8) μ`,
at levels 3 and 4 at `λ = 1` and at every ladder strength.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-LOOP-BLIND, M-VOLUME-SCALE, M-CONTROL-CANNOT-FAIL, M-BOUND-HYPOTHESIS-UNMET,
M-BARE-CHARGE, M-DEVICE-CLASS, M-BAR-FROM-THE-READ, M-SPINE-UNREAD, M-REFEREE-FIT-FORM, M-CHEAPER-THAN-ITS-PRICE.

- M-PLANT-OBS, M-PLANT-SECTOR: each gate carries a plant that names its failing number, nonzero in the sector the
  plant acts on (section 4); G-Z0 and G-Z8 (i) carry P-Z0, G-Z0's ridge clause P-Z0b, G-Z2 (ii) P-Z2d, G-Z2 (iv)
  P-Z2c, G-Z1's referee P-Z1b.
- M-CONTROL-CANNOT-FAIL: G-Z7 is an identity and carries P-Z7; G-Z2 (iii) is an identity and carries P-Z2b; G-Z8 (ii)
  holds by `gapped_at_one` and carries P-Z8; outcome 2 is forced not to fire and carries P-Z9, applied in the reader so
  that no gate turns red first.
- M-BOUND-HYPOTHESIS-UNMET: each cited theorem's hypotheses and where the run constructs them are in section 0.
- M-LOOP-BLIND: no loop marginal is read; the read is light's static response at one loop, gauge-invariant by G-Z2
  (iii) and G-Z5.
- M-VOLUME-SCALE: the grid samples the continuum zone; `N` is a quadrature resolution, judged by G-Z3; nothing scales
  with a volume.
- M-BARE-CHARGE: "dressed" is LinkRead's word for a hop carrying its link's phase; no bare charge is read.
- M-DEVICE-CLASS: the device layout is bit for bit with the CPU point (G-DWg), so the device does not enter a value.
- M-BAR-FROM-THE-READ: `b` is HAND-5's, from `X_F`; the grid rule and every gate's bar come from the band structure,
  the continuum constants and the pointwise checks at `λ = 0` and `0.5`, before any value of the read exists; G-Z8's
  cut comes from the origin's gap law, a band-structure number.
- M-SPINE-UNREAD: section 0 reads the spine's step 2 and the cone counts; `μ_O = 0` is the spine's and is not what the
  run tests; the run reads light's price at zero momentum, which no theorem fixes.
- M-REFEREE-FIT-FORM: the read takes no extrapolation in `q`; the record's light reads by fits carry their basis
  (HAND-5's at `λ = 1` holds no `q^2 ln q` term, survey section 8), and this read is reported beside them, not graded
  against them.
- M-CHEAPER-THAN-ITS-PRICE: a fixed grid's count is exact before it runs (section 3, every check and the step-halved
  line in it); a line that reports fewer calls than its layout's count is not the read, and the driver prints the count
  beside every value.

witness: `CIRISHolon.StraightLine.step2_three_frames_one_beat`, `CIRISHolon.ConeCount.origin_cancels`,
`CIRISHolon.ConeCount.all_36`, `CIRISHolon.ConeCount.corners_cancel`, `CIRISHolon.MirrorCarrier.node_carrier`,
`CIRISHolon.WilsonRead.gap_iff`, `CIRISHolon.LinkRead.turnOp_dress`, `CIRISHolon.ReadLeak.beat_leak`, and on main
`CIRISHolon.NoLogAtOne.massless_at_one`, `no_log_at_one`, `gapped_at_one`, `closing_cases`, `closing_above_quarter`,
`CIRISHolon.GappedNoLog.bounded_no_log`, `CIRISHolon.NodeGap.node_sep_lower`, `CIRISHolon.NodeVertex.node_no_log`.
