# ABSORB-1 stake: the excess with the damping off

Frozen 2026-12-02, before any number below is computed at the staked point. An adversarial reader
reviewed the draft with runs kept off this point (8 modes per axis; `Phi` 1.5, 2 and 3; damping scales
0.025, 0.05, 0.1, 0.2, 0.3, 0.6); its fixes, made before the run, are the pair of scales in A2, the
branch for an undefined A2, and the wording of B5. Campaign 86.

## The question

A baryon excess from a CP-violating phase needs an absorptive part: the theorem of Nanopoulos and
Weinberg, named here from memory; the source is to be opened before this is cited. In the walk the
read is a damping `exp(-h_t)` on the flavour coherence, which makes the step not unitary. The
question is whether the walk's matter excess `D(15)` lives in that damping: switch the damping off
and the excess is zero; scale it and the excess scales; hold the damping still and it is zero again.

## The model

`dial1.rs`'s undriven model: S1R's modes (4,096), beat P's fifteen sub-steps, `g = 1 - cos`, `n` at 60
degrees, `delta_t = (Phi / T)(1 + t / T)`, `h_t = (2 / T)(1.5 - t / T)`, `Phi = 2`. The read after sub-step
`j` keeps the part of `f` along `n` and scales the rest by `exp(-lambda h_t)`; `lambda` is the scale
of the damping. `D_T(j) = T (P(j) - P(0))`, `D(j) = 2 D_512(j) - D_256(j)`. At `lambda = 1` this is
DIAL-1's model and must give `F_1 = 0.333129`, `F_2 = 0.666519` and `D(15) = -8.818109e-2`.

## Paper results (before the run)

Write the walk's beat as the sub-steps `S` (rotations of the flavour vector about `z`) and the read as
`R_h = n n^T + e^{-h} (1 - n n^T)`, a symmetric matrix with `R n = n` and `n^T R = n^T`.

- **With the damping off the read is the identity.** `h = 0` gives `R = 1`. The beat is a pure rotation.
  A read that does nothing has no placement: `P(j)` is the same for every `j`, and `D(15) = 0`. The
  instrument writes the read as `f -= (1 - e)(f - n (f . n))`, equal to the usual form and exact at
  `e = 1` in floating point, so the check is on the model and not on rounding.
- **With the damping on and the history still, no matter.** `P(0)` is `n^T (R S)^T n` read in time order
  `R S R S ...`, and `P(15)` is `S R S R ...`. Since `R n = n` and `n^T R = n^T`, the first read of `P(0)`
  and the last read of `P(15)` act on `n` as the identity, and the remaining products are the same.
  So `D(15) = 0` exactly for constant `delta` and `h`. This is KERNEL-READ-2's plant (ii) again.
- **With the damping still and the travel changing, also zero.** Time order for `P(0)` is
  `R_0 S_0 R_1 S_1 ... R_{T-1} S_{T-1}` and for `P(15)` is `S_0 R_0 S_1 R_1 ... S_{T-1} R_{T-1}`. Drop the
  end reads as above: between `S_t` and `S_{t+1}` the first has `R_{t+1}` and the second `R_t`. If
  `h_t` is the same for all `t` these are equal whatever `delta_t` does, so `D(15) = 0`. The argument
  is exact. So
  the excess is carried by the change of `h` through the history, not by the change of `delta`.
  Conversely a changing `h` with `delta` constant gives `D(15) != 0` generically, since `R_{t+1}`
  and `R_t` differ and do not commute with `S`. That case is reported, not staked.
- **Linear at small damping.** `D(15)` is analytic in `lambda`, zero at `lambda = 0`. At first order it is
  `lambda D'(0)`. The total damping through the history is `2 lambda`. With `D = a lambda (1 + r lambda)` the
  ratio `D(15; 2 lambda) / D(15; lambda)` is `2 (1 + 2 r lambda) / (1 + r lambda)`. The reviewer's
  runs off this point gave `r` near `-1.2` and ratios `1.926` (0.05 over 0.025), `1.856` (0.1 over
  0.05), `1.722` (0.2 over 0.1) and `1.277` (0.6 over 0.3): the linear range ends near `0.05`, and
  `D(15)` peaks near `lambda` of 0.6 to 1.

## Staked

- **A0, instrument.** At `lambda = 1`: `F_1`, `F_2` to six figures as above, and `D(15)` to six figures.
- **A1, no read.** `lambda = 0`, undriven history: `|P(j) - P(0)| < 1e-12` for `j = 5, 10, 15` at
  `T = 256` and `512`, and `|D(15)| < 1e-12`.
- **A2, linear at small damping.** `D(15; 0.05) / D(15; 0.025)` lies in `[1.8, 2.1]`. If
  `|D(15; 0.025)| < 1e-8` the ratio is undefined. Reported: `D(15)` and the fractions at
  `lambda = 0.025, 0.05, 0.1, 0.2, 0.25, 0.5, 1, 2`, and the ratios of neighbours.
- **A3, still history, no matter.** `lambda = 1`: with `delta` and `h` both constant in `t` (`delta_t =
  1.5 Phi / T`, `h_t = 2 / T`), `|D(15)| < 1e-10`. With `h` constant and `delta` moving: `|D(15)| < 1e-10`.
  Reported: `D(5)`, `D(10)` for the constant cases, and `D(15)` with `h` moving and `delta` constant.
- **Plant.** A "no read" arm with `lambda = 1e-3` instead of zero must fail A1: some `|P(j) - P(0)|` at or
  above `1e-12` and `|D(15)| >= 1e-12`. The plant passes when A1's test returns false on it.
- **Branches**, the first that applies. B1: A0 or the plant fails: instrument fault. B2: A1 fails: the
  excess does not live in the damping alone; with the values. B3: A3 fails: the excess depends on
  the history's change of `delta` or on something other than the change of `h`; with the values.
  B4: A2 fails: `D(15)` is not linear at `lambda = 0.025` to `0.05`; with the ratios. B4b: A2 is
  undefined: no scaling shown. B5: all hold: `D(15)` vanishes with the damping off or still, and is
  linear in the damping at `0.025` to `0.05`; where it peaks is reported.

## What it decides, and what it does not

Where the walk's excess gets its imaginary part: in the read's damping, and in its change through
the history. It does not show that the walk's excess is the baryon asymmetry, and the theorem named
above has not been opened.
