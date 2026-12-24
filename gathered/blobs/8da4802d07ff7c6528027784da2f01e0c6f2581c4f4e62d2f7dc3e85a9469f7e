# DISCOVER-1 — Blind Failure-Mode Discovery on an Unread 2D Nonlinear Kolmogorov Flow Seam: PREREGISTRATION

*Frozen 2026-11-28, committed alone before any code or data (Hail Mary #1 for Object A″).
Every physical measurement in CIRISHolon to date has re-found known physics (`GANTT3.md` §0).
This freeze tests Object A″'s core discovery claim on an UNREAD nonlinear 2D incompressible
Navier–Stokes (Kolmogorov-forced) spectral vorticity flow: can the closure defect of the
conservation-only coarse view (`|k| <= 1`) paired with `SELECT-1` (upgraded with
circular-shift nulls) predict IN ADVANCE — from a sub-critical laminar pilot alone — which
exact non-conserved organised Fourier modes will carry the instability when the Reynolds
number is raised above `Re_crit`?*

## 1. Carrier (Unread 2D Periodic Kolmogorov Vorticity Flow)

A `16 × 16` pseudo-spectral 2D incompressible vorticity solver (`∂_t ω + u·∇ω = ν ∇²ω + f`,
exact dealiasing, RK4 time stepping, forcing `f(x, y) = A cos(k_f y)` with `k_f = 2`):
- **Coarse view (static conservation core):** modes with `|k| <= 1` plus the forced mode
  `(0, ±k_f)` (the laminar shear base).
- **Sub-critical pilot (`ν = 0.08`, `A = 1.0`, laminar stable):** small broadband random perturbation
  across all candidate modes `|k| ∈ [2, 5]`; record macro closure defect `e_t = v(T(x_t)) − h(v(x_t))`
  and candidate mode amplitudes `a_m(t)` over `200` snapshots.
- **Blind prediction (`SELECT-1` with circular-shift null):** for each candidate non-forced
  mode `m`, compute held-out linear-Gaussian description-length gain `ΔL(m)` predicting
  `e_{t+1}` from `(e_t, |a_m(t)|²)` against `20` circular-shift nulls (`threshold = 3 × max_null`).
  Rank modes descending by `ΔL(m)` and record the top-3 predicted breakdown modes **before**
  running the supercritical trajectory.
- **Supercritical unblind (`ν = 0.025`, `A = 1.0`, unseen during pilot):** run the nonlinear
  solver from a fresh random perturbation until the instability saturates;
  measure the true top-3 non-forced energy-carrying breakdown modes.

## 2. Stakes, Each With Its Kill

| stake | criterion | kill |
|---|---|---|
| **D1 — Blind discovery recall** | The top-3 modes predicted blind by `SELECT-1` from the sub-critical pilot achieve recall `>= 2/3` (`>= 66.7%`) on the true supercritical top-3 breakdown modes AND strictly beat the sub-critical energy-only baseline (`recall_select1 > recall_energy`). | Recall `< 2/3` or `<= recall_energy` → **KILLED** (closure-defect + `SELECT-1` fails to discover the breakdown mode ahead of energy-only on an unread PDE). |
| **D2 — Circular-shift null plant (`P-OSC`)** | On `10` planted decoupled deterministic oscillating modes (frequency matched to the flow, zero coupling into `e_t`), the circular-shift null (`3 × max_null`, `20` shifts) rejects `>= 9/10` (`>= 90%`). | `< 9/10` rejected → **KILLED** (instrument defective; D1 is **VOID**). |
| **D3 — Two-portion closure-defect reduction** | At `Re_super`, augmenting the coarse view with the top-3 `SELECT-1`-discovered modes reduces the macro closure defect RMS by `>= 50%` (`defect_aug / defect_coarse <= 0.50`). | Ratio `> 0.50` → **KILLED** (discovered modes do not close the macro leak). |

## 3. Plants

- **P-OSC (decoupled oscillatory null plant):** carrier is the `200`-snapshot sub-critical
  macro defect series paired with `10` independent deterministic cosine oscillators
  `cos(ω_j t + φ_j)` (zero coupling to `e_t`); the oscillatory autocorrelation sector is
  nonzero in the candidate and zero in `e_t` by construction. Must be rejected `>= 9/10`.

---
witness: `Closed` (Object.lean), `mean_reading_le` (SceneCert.lean); D1–D3 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-FLOOR-UNSTAKED, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY, M-BAR-FROM-THE-READ, M-VOLUME-SCALE — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): plant P-OSC names its carrier (`200`-snapshot sub-critical macro defect series + `10` decoupled cosine oscillators) and the sector it acts on (autocorrelated oscillatory candidate with zero coupling to `e_t`), nonzero in the candidate and zero in `e_t` by construction.
