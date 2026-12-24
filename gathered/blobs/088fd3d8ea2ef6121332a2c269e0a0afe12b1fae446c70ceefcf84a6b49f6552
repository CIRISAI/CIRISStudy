# DIAL-2 stake: the shape of the slow handle

Frozen 2026-12-02 after one adversarial review (a Sonnet reader; its runs were off this stake's point: 8 modes per axis, other strengths and cycle counts). Its runs saw E4's pattern hold to about 1 %, so E4 is not blind in kind, only at this point. Campaign 105, second run.

## Where DIAL-1 left it

`DIAL1_RESULTS.md`: a slow drive alike on the three axes leaves the placement shares; a zero-mean
drive on axis 1 moves them as a sinusoid in its phase, the three frames' shares by `+d, -2d, +d`;
a constant drive on axis 1 reversed sign between strengths `0.03` and `0.06` and failed its stake.
Three things are owed: the constant drive's curve, the swinging drive's size against strength and
cycle count, and whether `+d, -2d, +d` is what it looks like, the frame that holds the driven axis
as one double step losing to the two that hold it as two unit steps.

## The model

DIAL-1's, unchanged (`dial1.rs`: S1R's modes, beat P, the moving history, `Phi = 2`), with a third
history length `T = 1024`. Two estimates of every quantity: `E_a = 2 D_512 - D_256` (DIAL-1's) and
`E_b = 2 D_1024 - D_512`. Shares of the three frames: `s_1 = F_1`, `s_2 = F_2 - F_1`, `s_3 = 1 - F_2`; `ds_i` their
shifts from the undriven values of the same estimate. A swinging drive on axis `a` with `m` cycles
is `c(t) = cos(2 pi m t / T + phi)` on that axis's sub-steps; for it, each share's shift over the
four phases `0, pi/2, pi, 3 pi/2` is fitted by `A_i cos phi + B_i sin phi + C_i`, and `z_i = (A_i, B_i)`, with
`|z|` its length as a two-vector.
In beat P the double step is on axis 3 in the first frame, axis 1 in the second, axis 2 in the
third.

## Paper results (before the run)

To first order in the drive, a share's shift is linear in it, so the three `z_i` are fixed
vectors times `eps`, and they sum to zero because the shares sum to one. If the shift is set by
which frame holds the driven axis's double step, driving axis 3 or axis 2 turns the pattern:
the frame with the double step moves by `-2 z` and the other two by `+z` each. This is not exact:
the read's place in the history is not carried to itself by turning the axes, so the two
single-step frames can differ. I stake that they differ by less than a quarter.
The constant drive is the swinging drive's `m = 0` case and has the same first-order form; its
failure in DIAL-1 was either curvature (the strengths were past the linear range) or the
Richardson remainder. The two estimates separate these.

## Staked

- **E0.** `E_a` undriven reproduces `0.333129`, `0.666519`. `E_b` undriven is within `0.0003` of exact thirds.
- **E1, the constant drive converges.** Axis 1, `eps = 0.03` and `0.06`: `ds_1` from `E_b` agrees with `E_a`
  within the larger of 25 % and `0.0001`. If it does, DIAL-1's sign reversal is the model's and
  not the remainder's.
- **E2, the constant drive is linear when weak.** Axis 1, by `E_b`: the largest `|ds_i|` at `eps = 0.01`
  is between 1.6 and 2.4 times its value at `eps = 0.005`, with the same sign, the frame `i` chosen
  at `eps = 0.005`. If that value is under `0.0001` the ratio is undefined and E2 is neither held nor
  failed. Reported: the curve at `eps = 0.005, 0.01, 0.02, 0.03, 0.04, 0.06, 0.08, 0.10` and where it
  turns; a turn at `eps = 0.02` or above is expected and is not a failure.
- **E3, the swinging drive is linear in strength.** Axis 1, `m = 4`, by `E_b`: `|z_1|` at `eps = 0.05` is
  between 1.7 and 2.3 times its value at `eps = 0.025`. Reported: `eps = 0.1`.
- **E4, the double step loses.** `m = 4`, `eps = 0.05`, by `E_b`, for each driven axis `a = 1, 2, 3`: with `i`
  the frame that holds `a` as a double step and `j, k` the others, `|z_j - z_k| < 0.25 |z_j|`,
  `|z_i + 2 z_j| < 0.25 |z_i|`, and `|z_j| > 0.0003`. Reported: whether `z_j` is the same for the three
  driven axes, and the three-point estimate `(8 D_1024 - 6 D_512 + D_256) / 3` of the undriven thirds.
- **E5, reported, not staked.** `|z_1|` on axis 1 at `m = 1, 2, 4, 8, 16`, `eps = 0.05`.
- **Plant.** E4's test on a drive that is on all three axes alike: `|z_i| < 0.0002` for every frame.
- **Branches**, the first that applies. B1: E0 or the plant fails: instrument fault. B2: E1 fails:
  the two estimates disagree for the constant drive; lengthen and rerun before reading it.
  B3: E4 fails for some axis: the pattern is not the double step's, with the three `z` vectors.
  B4: E2 or E3 fails: the handle is not linear even when weak, with the curves. B5: all hold: the
  handle is linear between `0.005` and `0.01` (constant) and between `0.025` and `0.05` (swinging, four
  cycles); the share of the frame that holds the driven axis as one double step moves by `-2z`
  and each of the other two by `+z`, `z` set by the drive's phase.

## What it decides, and what it does not

The shape of the model's slow handle on the step bits. It does not say that any laboratory field
acts as such a drive, and it is not an experiment on matter.
