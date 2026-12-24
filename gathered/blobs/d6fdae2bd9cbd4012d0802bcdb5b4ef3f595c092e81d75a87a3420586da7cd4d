# CARRY-WALL-1 amendment 1: C-MONO's bound, and G-ERR's precondition

Committed alone, before C-MONO, P-MONO, G-ERR or P-ERR is read again. Ruled by the research lead (2026-12-14). Stake:
`CARRY_WALL1_STAKE.md`, frozen at `5af8892a`. Instrument: `1c9d1b60`. Gate and plant records: `a41fd213`.

## Seen when this was written

- **Gates, on the frozen stake** (`carry_wall1_runs/GATES.txt`, rc 0):
  - G-REPLAY green: the five rows are byte-equal to `TRIPLET_C1_RUN.txt` lines 7 to 11, with gate-only `1/alpha`
    values `26.774046`, `28.161963` and `27.027245`.
  - G-C2B green: `0.1133` and `0.1087`.
  - G-EIGHT green.
  - G-ROOT green: the control `27.0` at the median roots at `x = 1.444548`, residual `0`, `D = -2.2e-12`,
    `alpha_s = 0.117405`.
  - G-ERR green.
- **C-MONO printed NOT MONOTONE on the unplanted control.** Near the root the bisection's points lie within `1e-15` in
  `x`, where `1/alpha` moves by `1e-13`. The check read strict increase on every point, so it read solver noise.
- **Plants** (`carry_wall1_runs/PLANT_*.txt`):
  - P-REPLAY convicts (`T_SUSY` `721.2` against `714.1`, gate-only `1/alpha` `26.776120`).
  - P-C2B convicts (`0.1137`).
  - P-EIGHT convicts (the bits `0x40392147AE147AE1`).
  - P-ROOT convicts (residual `0.215`).
  - P-ERR returns rc 0 and does not convict.
- **P-ERR's fault.** With `m_S = -1`, `solve_fixed_x`'s lower bound is `ln(-1.0001) = NaN`, so it returns `None`.
  `alpha_s_at_fixed_x` maps that to `ABOVE_PLANCK`, a refusal already in the stake's section 2 table, which routes to
  WALL-REFUSED. The plant reached a listed refusal, so it could not convict.
- **Inside G-ERR,** the median's line at `8 pi` printed WALL-NO-ROOT, the stake's own forecast there.
- **No read of line WALL has been taken.** `floors.tsv` is being written and is not yet read.

## The amendments

1. **C-MONO.** The points of a bracket's bisection, sorted by `x`, are monotone unless `1/alpha` falls by more than
   `2.2e-9` between two of them. `2.2e-9` is twice the stake's derived solve tolerance, `1.1e-9` (section 3, "The
   root's tolerance, derived"), and is not chosen. P-MONO, the control's last point negated from `27` to `-27`, falls
   by `54` and must still convict.
2. **G-ERR.** G-ERR gains a precondition, read before each survivor's solve: its `T_SUSY` and the solve's `m_S` are
   finite and positive. A survivor that fails it turns G-ERR red. This is not a new refusal route. P-ERR, `m_S = -1`,
   must fail it.

Nothing else in the stake changes.

witness: `CIRISHolon.ForceWholeCarry.b_zero`

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-LOOP-BLIND.
- **M-PLANT-SECTOR.** Each amended check keeps a plant nonzero in the sector it reads: C-MONO the bisection points,
  G-ERR the setup's scale.
- **M-LOOP-BLIND.** No holonomy is read.
