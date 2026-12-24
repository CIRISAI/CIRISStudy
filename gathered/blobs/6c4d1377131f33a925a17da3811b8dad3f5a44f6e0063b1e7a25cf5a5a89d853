# QVM-XCHECK-1 — Amendment 1 (carrier repairs before amended seed): PREREGISTRATION

*Frozen 2026-11-28, committed alone before any amended code or data runs on the fresh master
seed `0x5843_484B_0002`. The original freeze (`QVM_XCHECK1_PREREG.md`, commit `305c4a6`) ran
on seed `0x5843_484B_0001` and failed honestly on carrier construction: X1 was VOID (`10/60`
nontrivial-truncation overlaps vs `>= 20` staked, because single-CX brickwork of depth 3–5
caps bond dimension at 4 so `chi = 4, 8` never truncated), X2 was KILLED (`16/20` P-SUM and
`18/20` P-MPS vs `>= 19/20`, because 4 instances hit zero-marginal or zero-branch-0 sectors
and 2 P-MPS instances truncated only on spectator bonds outside the observable's light cone),
and X4's `T -> Tdg` fault was nearly invisible even to the dense referee (`1/20`) due to
complex-conjugation invariance of computational-basis probabilities on real-dominated
circuits. All four are `M-PLANT-SECTOR` / `M-EMPTY-SECTOR` carrier defects. Nothing in
`QVM_XCHECK1_PREREG.md` is altered; both the original read and this amended read are reported
in `QVM_XCHECK1_RESULTS.md`.*

## 1. Amended carrier & fault definitions (fresh seed `0x5843_484B_0002`)

1. **Main sweep (`n = 21..30`, `60` instances, `10` per $n \in \{21, 22, 24, 26, 28, 30\}$):**
   - Depth $L_{\text{ent}} \in \{4, 5\}$ alternating 1D brickwork with single-qubit Cliffords
     (biased toward $H$ and $S/S^\dagger$ so phases are genuinely complex) and sparse
     $T/T^\dagger$ gates giving $4 \le t_{\text{eff}} \le 10$.
   - Bond caps $\chi \in \{2, 3, 4\}$ (with `chi = 2` on half the instances and `chi = 3, 4`
     on the rest) so that nontrivial truncation (`eps_M > 1e-6`) occurs across the sweep,
     matching ACUITY-2 Note 4's bond-dimension bound for single-CX brickwork.
2. **P-SUM (vacuity, Sum view, `20` instances, `n in {12, 14, 16}`):**
   - Carrier requires nonzero marginal probability (`a_M > 1e-3`).
   - Fault multiplies all even-indexed branches (`branch % 2 == 0`) by `2` in `amplitude_of`
     while leaving `branch_bound` unchanged, ensuring the fault acts on a nonzero sector
     (`M-PLANT-SECTOR`).
3. **P-MPS (vacuity, MPS view, `20` instances, `n in {12, 14, 16}`):**
   - Carrier requires `a_M > 1e-3` AND nonzero discarded weight on a bond *inside* the
     observable's backward light cone (`per_cut[b] > 1e-4` for some bond `b` between
     `cone_lo` and `cone_hi`) at `chi = 2`, so truncation acts on the measured marginal
     rather than an unmeasured spectator bond.
   - Fault scales SVD discarded-weight charging by `0.0` (`eps_M_fault = 0.0`).
4. **P-SHARED (common-mode probe, `20` instances, `n in {12, 14, 16}`):**
   - Shared front-end fault replaces `Gate::T(q)` with `Gate::S(q)` ($\pi/2$ instead of
     $\pi/4$, breaking complex-conjugation symmetry) in the `affine::Gate` stream handed to
     both `sum_run` and `mps_run`, while the dense referee evaluates the uncorrupted circuit.
     Carrier ensures at least `2` `Gate::T` gates lie inside the observable's light cone.

## 2. Stakes (unchanged thresholds from `QVM_XCHECK1_PREREG.md`)

| stake | criterion | kill |
|---|---|---|
| **X1 — overlap threshold** | `>= 50/60` closed overlaps within `15 s` per view, AND `>= 20/60` closed overlaps with `eps_M > 1e-6`. | `< 50` closed or `< 20` truncated → **VOID**. |
| **X2 — vacuity gate (`n <= 20`)** | P-SUM detected `>= 19/20` (`>= 95%`) AND P-MPS detected `>= 19/20` (`>= 95%`). | Either `< 95%` → **KILLED** (main sweep **VOID**). |
| **X3 — certificate inequality (`n > 20`)** | `0` violations (`100%` pass) of `|a_S - a_M| <= eps_S + eps_M + 1e-12` on all closed `n > 20` overlaps. | `>= 1` violation → **KILLED** (file defect with instance). |
| **X4 — common-mode probe (`n <= 20`)** | Runs all `20` instances and records both cross-check detection rate and dense-referee detection rate (threshold `0`). | Recorded as **MET** on completion. |

---
witness: `Closed` (Object.lean), `tableau_not_closed_under_rotation` (Stabilizer.lean); X1–X4 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-TRUNCATION-AS-ERRORBAR, M-FLOOR-UNSTAKED, M-VACUOUS-SUCCESS, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY, M-BARE-CHARGE, M-COND-PROBE, M-MAINTENANCE-LENS — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): every amended plant (P-SUM, P-MPS, P-SHARED) explicitly requires its carrier (`20`-instance `n <= 20` brickwork) to be nonzero in the perturbed sector (even-branch marginal contribution with `a_M > 1e-3`, in-cone bond truncation `per_cut > 1e-4` with `a_M > 1e-3`, and `>= 2` in-cone `Gate::T` gates).
