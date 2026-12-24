# THIRD-JOIN-1 amendment 4: the reader's coefficient located at the cell's own length

Committed alone, before any run of it. It changes no branch of the frozen stake (`13a8fe73`) and no number of the
records it follows: the read stands as recorded, T-MET and J-WIDE (`THIRD_JOIN1_RESULTS.md`), with amendment 1's
located cell (`third_join1_runs/LOCATE.txt`), amendment 2's four located points (`third_join1_runs/LOCM.txt`,
`THIRD_JOIN1_AMEND_RESULTS.md`) and amendment 3's statement of the reader's regime.

**Seen when this was written.** The whole of `THIRD_JOIN1_AMEND_RESULTS.md` and `LOCM.txt`: amendment 2's four points,
`m_a = 1.34026 +- 2.98e-4` at `a = 1`, `1.41992 +- 3.21e-4` at `0.9559`, `1.21224 +- 2.63e-4` at `1.08333`, `1.03155 +-
2.15e-4` at `1.23667`, with amendment 1's `(m, a) = (1, 1.26919)`, and the closing cell falling between neighbouring
points as the coefficient to the power `-0.836`, `-0.820`, `-0.797`, `-0.781`. `JOIN_RATE1_RESULTS.md`, read
2026-12-13: line H, `F_half = 1/2` (to `1.1e-16`); line C, `F_coup = 1.53446`. The research lead's arithmetic by the
curve's slope: the coefficient near `1.18` at the cell's own length, and the product asked of the three factors still
owed, `X = m / (F_half F_coup)`, near `1.53`. Nothing was run for this amendment.

## Why

The cell is `4 sqrt(ln 2) / 3` Planck lengths: the step of three cells holds one word counted whole, four bits
(`lean/CIRISHolon/ClosedGroup.lean`, `cell_of_sixteen`; `conformance/unify/CLOSED_GROUP.md`). Amendment 2 located the
join's coefficient at four cells of the record; the cell the walk gives lies between two of them, `1.08333` and
`1.23667`. This amendment takes the same located read at that one cell.

## What is added

- **The cell `a_c = 4 sqrt(ln 2) / 3`,** formed in the instrument as `4 * Math.sqrt(Math.LN2) / 3`: the double
  `0x3ff1c2dbb6413385` = `1.1100728148769303`, the same bits as `holon-closure`'s `cell_length::cell_in_planck_lengths`.
  The instrument prints the bits and stops red if they differ.
- **`m_c`, the coefficient at which the join closes at `a_c`,** in units of this record's `c = 4.83e-3`, exactly as
  amendment 2 defines `m_a`: the root of `r_c(y_H, a_c; m) - 1` in `m`, with `y = y_H = 1 / sqrt 3`, the unit Dirac
  coupling, the scan, the closed loop and its stop of the stake's section 2.
- **How: amendment 2's rule, unchanged.** Bisection in `m` on `[m_0 / 1.15, 1.15 m_0]` with `m_0 = (1.26919 / a_c)^1.2286`
  `= 1.17889`, so the bracket is `[1.0251235, 1.3557258]`. Each point is a closed loop under G-KREF, G-ARITH, G-RES and
  G-CONV. It stops after 12 halvings, or sooner when `|r_c - 1| <= e_J` at both ends. `m_c` is the final bracket's
  midpoint; `e_m` is half the final bracket's width plus `e_J / s`, as amendment 2 states them.
- **The gates, amendment 2's, rerun on this run:** G-M1 (with `m = 1` the loop at `a = 1` gives `1.73303736286`,
  `2.176038987`, `1.875832023e4`, each string equal); G-MY (at `a = 1`, `m = 1.3` on the coefficient and `sqrt 1.3` on
  the coupling give `r_c` within `1e-6` relative); G-LOC-M at `a_c` (every loop green on its four gates; the first
  bracket has `r_c(lo) > 1 > r_c(hi)`; the final bracket has `r_c(lo) >= 1 >= r_c(hi)`). Red: NOT LOCATED, and nothing
  is printed as `m_c`. One cell, one verdict.
- **The plants, amendment 2's:** P-LM, the bisection at `a = 1` keeping the half without the sign change, must turn
  G-LOC-M red; P-MD, the multiplier on the conversion `d`, must turn G-MY red. Each names the gate it must turn and is
  nonzero in the sector it acts on, as in amendment 2.

Printed: every bisection point's `a`, `m`, `r_c`, `K`, `n'`, `kappa`, passes, `q`, `e_J`; the final bracket; `m_c`,
`e_m` and `s`; the slope `d ln a / d ln m` between `(m_c, a_c)` and each of its neighbours among amendment 2's located
points, `(1.21224, 1.08333)` and `(1.03155, 1.23667)`; and beside them, deciding nothing, `X_c = m_c / (F_half F_coup)`
with JOIN-RATE-1's `F_half = 1/2` and `F_coup = 1.53446`. Records: `third_join1_runs/LOCM4_raw.jsonl`, committed alone,
then `LOCM4.txt`.

## Forecast

`m_c` near `1.177` to `1.179`, within `0.5 %` (the curve between amendment 2's neighbouring points, `1.17672` by their
slope `-0.820`, and `m_0 = 1.17889` by amendment 2's power law), `e_m` near `2.6e-4`; `X_c` near `1.53`. The forecast
counts zero.

## What it states

- `m_c` is the reader's coefficient, in units of this record's `4.83e-3`, at which the closed loop, with the reader's
  coupling at `1 / sqrt 3` and the unit Dirac coupling, lands on the measured horizon at the cell the walk gives,
  `4 sqrt(ln 2) / 3` Planck lengths.
- With amendments 1 and 2 it is one more point of the curve, the closing cell against the reader's coefficient, and
  the point the frame asks for. Which coefficient nature has is the supersymmetric damping's value, a calculation owed
  (campaign 136), with the three factors JOIN-RATE-1 names.
- It decides no branch here.

misfits: M-BAR-FROM-THE-READ, M-PLANT-OBS, M-PLANT-SECTOR, M-LOOP-BLIND, M-OPTIMUM-AS-VALUE, M-COND-PROBE, M-REGIME

- M-BAR-FROM-THE-READ: no bar is set here. `m_c` becomes a bar only in a later stake, which cites this record as it
  stands before that stake's read.
- M-PLANT-OBS, M-PLANT-SECTOR: P-LM acts in the bisection's own choice of half, the sector G-LOC-M reads; P-MD acts
  in where the multiplier enters, the sector G-MY reads. Each names its failing number.
- M-LOOP-BLIND: "closed loop" is the stake's fixed-point iteration; no loop marginal is read.
- M-OPTIMUM-AS-VALUE: `m_c` is a root located by sign changes, not a fit.
- M-COND-PROBE: the location is taken after the frozen read and conditions nothing in it.
- M-REGIME: the reader is this record's, at amendment 3's statement of its regime; `X_c` restates `m_c` in the paper's
  units and decides nothing.

witness: `CIRISHolon.ClosedGroup.cell_of_sixteen`
