# PERIOD-SPEEDS-1 stake: how fast the returning patterns move, period by period

Written 2026-12-03 and committed alone before the code. It extends MASS-PERIOD-1
(`MASS_PERIOD1_RESULTS.md`), which sorted the walk's `32,768` modes by the number of frames after
which they return (1, 2, 3, 4, 6, 8, 16, 32, or never) and did not record their speeds.

## What is computed

On the same lattice (32 modes per axis), for the frame and for beat P, each mode's group velocity
`v_a = d omega / d k_a` in cells per frame (for beat P the beat's phase divided by three), light
being `1`. `omega` is the mode's phase, `atan2(|v|, u_0)` of the walk's unit quaternion, as in
MASS-PERIOD-1. The derivative is a central difference with step `1e-6`. A mode whose phase is `0`
or `pi` (periods 1 and 2) sits on a cone and has no single velocity; it is counted and left out.

For each period the run prints: the number of modes, the smallest and largest speed along each
axis, the smallest and largest of `|v|`, and the number of modes at rest (`|v| < 1e-9`).

## Gates

- **G1.** The period counts equal MASS-PERIOD-1's: the frame `4, 4, 48, 5768, 48, 48, 96, 192`
  for periods `1, 2, 3, 4, 6, 8, 16, 32`; beat P `8, 8, 72, 720, 72, 96, 192, 384`.
- **G2.** On the frame the central difference equals the closed form
  `sin k_a cos k_b cos k_c / sin omega` to `1e-6` at every mode with `sin omega > 1e-3`.

## Stakes

- **P1 (the limit).** No mode, returning or not, has `|v_a| > 1 + 1e-6` on any axis, on the frame
  or on beat P.
- **P2 (rest).** On the frame the modes at rest are `368`, all of period 4 (MASS-PERIOD-1's M4,
  reached here by the derivative).
- **P3 (light).** On the frame a mode has `|v_a| > 1 - 1e-6` on some axis only if its other two
  momenta are each `0` or `pi`.

Reported, not staked: every entry of the table by period; whether beat P has modes at rest and at
which periods; whether any period's modes all share one speed.

## Plant

Beat P's velocity not divided by three: P1 must fail on beat P.

## Outcomes

- **A.** G1, G2 hold, P1 to P3 hold, the plant fails P1: the table is banked.
- **B.** G1 or G2 fails: the instrument is at fault; nothing is read.
- **C.** G1 and G2 hold and P1 fails: a mode outruns light, and the mode is printed.
- **D.** G1, G2 and P1 hold and P2 or P3 fails: the limit holds and the record's account of rest or
  of light is wrong in the way printed.
- **E.** G1, G2 and P1 to P3 hold and the plant passes P1: the gate cannot see the fault it was
  built for; nothing is banked.
