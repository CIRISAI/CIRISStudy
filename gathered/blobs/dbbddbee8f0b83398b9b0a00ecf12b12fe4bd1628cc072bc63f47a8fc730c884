# DIAL-3 stake: the constant drive at a longer history

Frozen 2026-12-02, before any number below is computed at the staked point. An adversarial reader
reviewed the draft with runs kept off this point (8 modes per axis, `Phi` 1.5 and 2, strengths 0.015,
0.035, 0.05, 0.07); its fixes, made before the run, are F0's parenthesis, the plant's bar, B5's
wording and the last paragraph's second sentence. Campaign 105, third run.

## Where DIAL-2 left it

`DIAL2_RESULTS.md`: a constant drive on axis 1 moves the three placement shares by `+d, -2d, +d`,
linear when weak, turning near strength `0.025` and changing sign near `0.05`. DIAL-2's stake E1 (the
first share at `0.06` agreeing between `E_a = 2 D_512 - D_256` and `E_b = 2 D_1024 - D_512` within the
larger of 25 % and `0.0001`) came out `0.000116` against `0.000100`. The second share agreed to
`0.6 %`. Owed: the same drive at `T = 2048`, and the turn derived.

## The model

DIAL-2's, unchanged (`dial2.rs`: S1R's modes, beat P, the moving history, `Phi = 2`), with a fourth
history length `T = 2048`. The drive is constant (`c = 1`) on axis 1: every axis-1 sub-step turns by
`(1 + eps)` times its undriven angle. Four estimates of `D = T (P(j) - P(0))`:
`E_a = 2 D_512 - D_256`, `E_b = 2 D_1024 - D_512`, `E_c = 2 D_2048 - D_1024`, and the three-point
`E_3 = (8 D_2048 - 6 D_1024 + D_512) / 3`. Shares `s_1 = F_1`, `s_2 = F_2 - F_1`, `s_3 = 1 - F_2` as
in DIAL-2; `ds_i` is a share's shift from the undriven value of the same estimate.

## Paper results (before the run)

**Argument, no measurement.** In beat `t` the mode's phase is `delta_t` times the sum over sub-steps
of the sub-step's `g`. The constant drive on axis 1 multiplies the `g` of axis 1's sub-steps by
`1 + eps` and no others. So the history's total phase on axis 1 is `Phi_1 = Phi (1 + eps)` while
`Phi_2 = Phi_3 = Phi`. The shares are a function `s_i(Phi_1, Phi_2, Phi_3)` of the three per-axis
total phases, and the drive is the line `Phi_1 = Phi (1 + eps)` through the symmetric point
`(Phi, Phi, Phi)`. The drive does nothing else: the read, the damping and the mode set are untouched.

- At the symmetric point the three shares are thirds for every `Phi` (the symmetry argument of
  `KERNEL_READ2_STAKE.md`; DIAL-1's even drive). So the sum of the three partial derivatives
  `d s_i / d Phi_a` over `a` is zero for each `i`: that is the plant. The shares sum to one, so the
  sum over `i` is zero for each `a`. The 3 x 3 matrix `M_{ia} = d s_i / d Phi_a` has zero row sums and
  zero column sums.
- The first-order coefficient of the constant drive is `ds_i = eps Phi M_{i1}`. The column sum rule
  gives `ds_1 + ds_2 + ds_3 = 0` at first order. It does not give the pattern `+d, -2d, +d`. That
  needs `M_{11} = M_{31}`, which the argument does not supply: the beat is not carried to itself by
  turning the axes. DIAL-2 measured it for the swinging drive. Here it is staked (iii), not derived.
- The second-order term is `ds_i = eps Phi M_{i1} + (1/2) eps^2 Phi^2 d^2 s_i / d Phi_1^2 + ...`.
  The shift is zero again where the two terms cancel, at `eps_0 = -2 M_{i1} / (Phi d^2 s_i / d Phi_1^2)`,
  and it has its extremum at half of that, `eps_0 / 2`, if the cubic term is small. DIAL-2's curve
  has its extremum between `0.02` and `0.03` and its zero near `0.05`: the ratio the quadratic
  predicts. That ratio is read in the run (reported), not staked.
- Why the turn is at such a small `eps`. A smooth function of a phase varies on a scale of order one
  radian. The turn at `eps` about `0.025` is a change of `Phi_1` of `0.05`, a twentieth of that scale.
  The cause the argument gives: the first-order coefficient `M_{i1}` is small, not the curvature
  large, so `Phi = 2` sits near a zero of `d s_i / d Phi_1`. The same argument says the first-order
  coefficient changes sign at a nearby `Phi`. DIAL-1's reviewer found the direction of the one-axis
  shift reversing between `Phi = 1.5` and `3`, which fits. This is argument. The size of `M_{i1}` and
  of the curvature are the model's and are measured, and the location of the zero of `M_{i1}` in
  `Phi` is owed as its own run.

## Staked

- **F0, instrument.** `E_a` undriven reproduces `0.333129`, `0.666519` to six figures. `E_c`
  undriven is within `0.0001` of exact thirds, and `E_3` within `0.00002`. (The last two bars are set
  from the remainder falling with `T`: `E_a` was `0.0002` off thirds, `E_b` `0.00005`, DIAL-2's three-point `0.000001`; `E_c` is predicted
  `0.000013`.)
- **F1, the constant drive converges.** Axis 1, `eps = 0.03` and `0.06`, for each of the three shares:
  `|ds_i(E_c) - ds_i(E_b)|` is below the larger of `0.15 |ds_i(E_c)|` and `0.00006`.
- **F2, the second share changes sign.** Axis 1, in each of the four estimates `E_a, E_b, E_c, E_3`:
  `ds_2` at `eps = 0.04` is negative and at `eps = 0.06` is positive.
- **F3, the pattern.** Axis 1, by `E_3`, at `eps = 0.01, 0.03, 0.08`: `|ds_1 - ds_3| < 0.10 |ds_1|`.
- **Reported, not staked.** The zero crossing of `ds_2(E_c)` between `eps = 0.04` and `0.06` by five
  bisection steps; the quadratic through `ds_2(E_c)` at `0.01` and `0.03`, with its predicted
  extremum and zero; the table of all four estimates at the staked strengths.
- **Plant.** The same constant drive on all three axes alike at `eps = 0.06`: `|ds_i(E_c)| < 0.00005`
  for each share. On paper it is zero (a rescaling of `Phi`), so the bar is the remainder's.
- **Cost.** `T = 2048` cases: undriven, axis 1 at `0.01, 0.03, 0.04, 0.06, 0.08`, the plant, and five
  bisection midpoints: twelve, under sixteen.
- **Branches**, the first that applies. B1: F0 or the plant fails: instrument fault. B2: F1 fails:
  `E_c` and `E_b` still disagree; the remainder has not converged at `0.03` or `0.06`; the next run
  is `T = 4096` before the curve is read. B3: F2 fails: the sign change of the second share is not
  the same in all four estimates; it is not yet the model's, with the four values. B4: F3 fails: the
  constant drive's shares are not `+d, -2d, +d` within 10 % at the three-point estimate, with the
  values. B5: all hold: the remainder at `0.06` has converged (`E_c - E_b` below the bar, against `0.000116`
  for `E_b - E_a` in DIAL-2; the ratio of the two differences is reported); the constant drive's second share changes sign between
  `0.04` and `0.06` in every estimate and the first and third shares move alike within 10 %; the
  zero is reported.

## What it decides, and what it does not

Whether the constant drive's curve and its sign change belong to the model and not to the history's
length. It does not say the turn or the sign change holds at another mode count or another `Phi`: the
reviewer's 8-mode set at `Phi = 2` shows no turn below `0.07`. It does not measure `M_{i1}` against `Phi`, and it does not say that any laboratory field
acts as such a drive.
