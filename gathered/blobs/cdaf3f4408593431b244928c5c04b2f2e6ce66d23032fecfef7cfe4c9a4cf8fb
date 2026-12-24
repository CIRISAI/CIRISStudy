# FIRST-FILL-1 amendment 1: the `K` of the cell's two record rows, and P-RICH's failing number

Committed alone on `omega/first-fill1-run`, after the first gate run and before any rerun or read. The frozen stake
(`FIRST_FILL1_STAKE.md`, `be5e791f`) and `SPEC_S1X_AMEND8_A3.md` (`d87f6aa2`) stand in every line this file does not replace. It
moves no bar, no branch and no forecast; no line Y, line G or beside value has been computed.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-BAR-FROM-THE-READ, M-STALE-INSTRUMENT.
- **The regime.** A record number is a price at the `K` it was made at; item 1 reads each record row at its own `K`.
- **M-BAR-FROM-THE-READ.** No edge moves; item 1 changes the argument at which two record rows are reproduced, to the one the
  record states, and item 2 the printed failing number of a plant.
- **M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL.** P-RICH acts in the rungs and is nonzero in that sector (the rung a table is built at); item 2 states the failing
  number by the rule the gate applies, with its value from the first run.
- **M-STALE-INSTRUMENT.** The instrument of the first run is `125cc8a6`; the host's change for item 2 is committed after this
  file and before the rerun.

witness: `step5_no_change_no_matter` (the stake's; nothing here touches the read or the travel)

## What was seen

The first gate run, `first_fill1_runs/GATES.txt` (host at `125cc8a6`, lane W's certified kernel `488faa8a`), in full. Every gate
green and every plant convicted except:
- **G-ZERO (ii) at the cell:** `A_X = -2.9550604e-3` against the record's `-2.9549530e-3`; at `a = 1` and `3.53` the record's
  `-2.7193110e-3` and `-6.4239781e-3` were reproduced in every printed figure, and at every width the `g`, `w`, `wc` tables
  equal `late_on`'s in every bit.
- **G-A2 at the cell:** `A2 = +1.2540075e-3` against `+1.2539937e-3`; at `a = 1` and `3.53` `+1.1526444e-3` and `+2.7845896e-3`
  reproduced in every printed figure.
- **P-RICH MISSED:** the clean filled cell at `G_Y` has order `1.0011`, `e = 5.1965e-4`; under the plant the order is `1.5011`,
  and the host's check, which applied the order test to the one run, did not convict it.
- Also printed (green): G-FAST `R_fill = 0.99999981` at `G = 2^16` against `tol_R + b_F = 4.4335e-5`; G-ARITH's closed forms
  at the three widths, among them `G_Y = 2.3377e-3` at the cell. These are a gate's figures, not reads.

## 1. The cell's record rows are reproduced at the `K` they were made at

FIRST-HEAT-3 amendment 5 made the cell's A2 and its empty start at `Z0` at `K = 2.864` (`first_heat3_run/a_cell/A2_READ1.txt`
line 1, "K = 2.864"; `engine/kernel/gate_w/fh3_a2.mjs` line 20, `const K = '2.864'`). The cell's `K = 2.8641865924810377` is
the `K` of its width row's fixed point (`FIRST_HEAT3_CELL_RESULTS.md`, "The width's row"), at which those two rows were not
made. So **G-ZERO (ii) and G-A2 at the cell are read at `K = 2.864`**, against the same strings. Every other run at the cell,
G-FAST, G-X, G-RICH's plant and the whole read, keeps the stake's `K = 2.8641865924810377`.

## 2. P-RICH's failing number

The stake prints P-RICH's failing number as "order `1.5011` against `[0.98, 1.05]`". By the stake's own G-RICH rule the order
test is taken only where `e <= 0.1`, and a deciding cell is NOT READ where `tol_R > 0.02`. Under the plant the Richardson
extrapolation's error is large, so the gate convicts through `tol_R`, not through the order. The plant is therefore read on a
pair (empty and filled, both built at `32, 64, 256` and labelled `32, 64, 128`) at the cell and `G_Y`, and convicts when the
full G-RICH rule fails on it: `e > 0.01` where `e <= 0.1`, or the order out of `[0.98, 1.05]` there, or `tol_R > 0.02`. The
host prints the pair's `e`, order and `tol_R`.
