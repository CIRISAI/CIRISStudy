# ORDER_LIMIT1 stake: the strong-washout limit of the order coefficient

Written and committed alone, before any derivation is carried out in `engine/crates/holon-unify/src/order_limit.rs` and before any number of this campaign is computed. Blinding: the stake on washout K = 50 to 60 (branch `baryo/two-sector-k60`, PR #83) is not read; no walk is run at K above 46; every numerical check here uses K <= 46 only.

## The question

The order coefficient is `c(kappa; K, p) = d ln Tr_sym / d ln kappa` (`conformance/baryo/overshoot1/CONST_TAU_WALK.md`, S1; equal to the first-order defect coefficient `lim n D(n)` of `FRAME_COEFF.md`). Its maximum over the reader's rate on the fixed-count ladder, at flavour mix p = 0.5, is banked (`FRAME_COEFF.md` table 4, column `c@max`, the 121-point grid with parabolic refinement):

| K | 8 | 12 | 20 | 30 | 46 |
|---|---|---|---|---|---|
| c_max(K), p = 0.5 | 0.306652 | 0.321502 | 0.333815 | 0.341650 | 0.349026 |
| c_max(K), p = 0.3 | 0.294581 | 0.314147 | 0.330053 | 0.339432 | 0.347772 |

The question: **c_inf(p) = lim_{K -> infinity} max over kappa of c(kappa; K, p)**, its closed form, its dependence on p, and whether c_inf(0.5) = 3/8 (sin^2 theta_W at SU(5) unification).

## What counts as "the limit is 3/8"

Two independent routes, each with its own verdict; the derivation decides, the fit is reported beside it.

**Route D (the derivation, decisive).** The model of `walk.rs` is linear. In the continuum limit it is a linear ODE system for (A, B, X); the strong-washout reduction (steepest descent at the freeze-out zone) gives `Tr(kappa; K, p)` at leading order in 1/K; `c = d ln Tr / d ln kappa`; maximise over kappa; K -> infinity. The verdict is read from the closed form:

- D1 "the limit is 3/8": the closed form for c_inf(p) equals 3/8 identically at p = 0.5 (exactly, as an algebraic or transcendental identity, not to a tolerance).
- D2 "the limit is another candidate": the closed form equals a candidate of the list below, exactly.
- D3 "the limit is none of the list": c_inf has a closed form not on the list; it is reported as derived.
- D4 "the limit is not a finite constant": the maximum has no K -> infinity limit as a number (it grows without bound, or oscillates).
- If the derivation yields c_inf(p) as a function of p and p = 0.5 does not give 3/8, the results file states which p would (solved from the closed form, or "none").

**Route F (the fit on the banked rungs).** Written before looking at whether the band contains 3/8. Data: the five p = 0.5 values above (K <= 46 only). Fit form P (power in K): `c(K) = c_inf - a / K^s`, three parameters (c_inf, a, s) by least squares on the five points; then the five leave-one-rung-out refits (four points, three parameters). The band is `[min, max]` of c_inf over those six fits. Fit form L (power in 1/ln K, the form the derivation of route D is expected to favour because the freeze-out position z_B grows like ln K): `c(K) = c_inf - a / (ln K)^s`, same procedure. Verdicts:

- F1 "the fit extrapolates to 3/8": 3/8 lies inside the band of form P AND inside the band of form L.
- F2 "inside one band only": 3/8 inside exactly one of the two bands; reported with which, and that the forms disagree.
- F3 "excluded": 3/8 outside both bands.
- F4 "the fit does not constrain": either form's band is wider than 0.5 (a fit that can reach 1 cannot say 3/8) or a fit does not converge; then no statement is made from the fit.

Route F alone never gives "the limit is 3/8"; if D and F disagree, D stands and the disagreement is stated with its cause.

## Candidates, written before deriving

3/8 = 0.375; 1/e = 0.367879; pi/8 = 0.392699; 2/5 = 0.4; 1/2; 1. The derivation may also produce an expression in p, in which case it is evaluated at p = 0.5 and compared with the list.

## Prediction of the form (stated before the derivation is written down, and not a result)

The strong-washout source obeys `g = (2 / (K z)) W` up to the lag of the heavy neutrino, so the unwashed direction collects a flux `lambda g / W` for as long as the washout is strong, which is a logarithm of K. If that holds the maximum slope is set by a logarithm in K, c_inf is reached only as `ln K -> infinity`, and the five banked values are a slow rise, not a plateau. This is the form to be tested by the derivation; it is not assumed in the verdicts above.

## Tests (written before `order_limit.rs`)

`tests/order_limit.rs` carries: (i) the closed form `c_limit(p)` against route D's verdict; (ii) `c_max(k, p)` against the five banked p = 0.5 values and the five p = 0.3 values, each within `eps(K) = 0.15 / zbar(K)` where `zbar(K) = 2 / (K Tr0(K))` is the freeze-out position of the unread yield (about 6 at K = 8, about 9 at K = 46, so the bound is about 0.025 falling to about 0.017); the bound is the size of the neglected order, namely the relative variation of the source `2/(K z)` across the freeze-out zone of unit width (1 / zbar) times the zone's fraction of the yield (a number below 1/3 at the maximum, bounded in the derivation); (iii) the monotone rise of `c_max(K)` across the five rungs; (iv) p = 0.3 and p = 0.5 differ by less than the K = 8 gap 0.012, and by less at K = 46; (v) the K -> infinity limit of the implemented formula equals `c_limit`. A test that fails is reported and amended in a dated CORRECTION; the bound is not widened quietly.

## Plants

P1: the formula with the source's logarithm removed (the lower cutoff of the flux set to the freeze-out zone) must fail the banked values by more than `eps(K)` at every rung (it is the model without the plateau flux). P2: the formula with `lambda` replaced by `2 kappa` (wrong flavour weight) is a rescaling of kappa and must leave `c_max` unchanged: this is a prediction that the maximum does not see p at leading order; if it does change, the claim of p-independence at leading order is false.

## Outputs

`conformance/unify/ORDER_LIMIT1_RESULTS.md`: c_inf with its closed form first and its verdict (D1 to D4, F1 to F4), then the derivation, the comparison table at K = 8, 12, 20, 30, 46, and what p would give 3/8 if c_inf(0.5) is not 3/8. One push when the results file is written; no PR.
