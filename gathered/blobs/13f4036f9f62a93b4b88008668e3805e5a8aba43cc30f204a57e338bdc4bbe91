# DISCOVER-1 — Amendment 1 (Stationary Pilot After Misfits Screen, Unread `k_f = 3` Carrier): PREREGISTRATION

*Frozen 2026-11-28, committed alone before any amended code or data runs on the UNREAD
`k_f = 3` (`24 × 24`) carrier. The original freeze (`DISCOVER1_PREREG.md`, commit `dc740c6`,
`k_f = 2`, `16 × 16`, `ν = 0.08 → 0.025`) is **SPENT** (`M-RETRODICTION-AS-PREDICTION`) and
was honestly KILLED (`D1 = 0/3`, `D3 = 1.0000`, `D2 = 10/10` MET). Misfits diagnosis:
a single initial perturbation in a laminar decaying flow creates a shared viscous-decay clock
across all modes (`M-PLANT-OBS` / `M-COND-PROBE`), causing linear `SELECT-1` to lock onto
fast-decaying high-`k` modes instead of the shear-instability triad. This amendment fixes
the pilot to be **statistically stationary** (white-in-time isotropic stochastic forcing on
all non-forced modes so no decay clock exists) and tests blind discovery on a **fresh, unread**
carrier (`k_f = 3`, `24 × 24`, `ν_pilot = 0.06` → `ν_super = 0.012`, `A = 2.0`).*

## 1. Fresh Unread Carrier (`k_f = 3`, `24 × 24`, Never Read Before)

- **Grid & PDE:** `24 × 24` pseudo-spectral 2D incompressible Kolmogorov vorticity flow
  (`2/3` dealiasing `|kx|, |ky| <= 7`, RK4 `dt = 0.01`, forcing `f = A cos(3 y)`, `A = 2.0`).
- **Coarse view (static conservation core):** ONLY the forced shear mode `(0, ±3)` (the exact
  laminar base flow — no other modes included in `coarse_mask`, so ALL non-forced modes
  `|k| ∈ [1, 7]` are equally unobserved candidates!).
- **Stationary sub-critical pilot (`ν_pilot = 0.06`, laminar stable):** after `200` burn-in
  steps, inject small i.i.d. white-in-time isotropic Gaussian vorticity kicks (`σ = 0.08`)
  equally across all non-forced modes every step for `300` snapshots. At each snapshot, record:
  - the **instantaneous macro closure defect** `e_t = |ω_full(0, 3; t + dt) − ω_coarse(0, 3; t + dt)|`
    (the exact 1-step nonlinear advection drain out of `(0, 3)` caused by unresolved modes), and
  - every candidate non-forced mode's energy `|a_m(t)|²`.
- **Blind prediction (`SELECT-1` with circular-shift nulls):** rank all non-forced modes
  descending by held-out `ΔL(m)` predicting `e_t` (same-step nonlinear drain, eliminating
  decay-clock lag) from `|a_m(t)|²` against `20` circular-shift nulls (`3 × max_null`).
  Record top-5 `SELECT-1` modes and top-5 sub-critical energy-only modes **before** unblinding.
- **Supercritical unblind (`ν_super = 0.012`, fresh seed, zero stochastic forcing):** evolve
  from a tiny random perturbation until nonlinear saturation (`1500` steps) and measure the
  true top-5 non-forced kinetic-energy breakdown modes + closure-defect reduction (`D3`).

## 2. Stakes (Standing Kills Preserved, `M-KILL-DISSOLVED` Discharged)

| stake | criterion | kill |
|---|---|---|
| **D1 — Blind discovery recall (top-5 on unread `k_f = 3`)** | Top-5 `SELECT-1` modes achieve recall `>= 3/5` (`>= 60%`) on the true supercritical top-5 breakdown modes AND `recall_select1 >= recall_energy` (matching or beating sub-critical energy-only without using energy ranking). | Recall `< 3/5` or `< recall_energy` → **KILLED**. |
| **D2 — Plants (`P-OSC` & `P-TRIAD`)** | Circular-shift null rejects `>= 9/10` (`>= 90%`) decoupled oscillators (`P-OSC`) AND accepts `10/10` (`100%`) planted nonlinear couplings (`P-TRIAD`). | Either plant misses → **KILLED** (`D1`/`D3` **VOID**). |
| **D3 — Two-portion closure-defect reduction (`Re_super`)** | Augmenting the coarse view `(0, ±3)` with the top-5 `SELECT-1`-discovered modes reduces supercritical macro closure defect RMS by `>= 50%` (`defect_aug / defect_coarse <= 0.50`). | Ratio `> 0.50` → **KILLED**. |

## 3. Plants

- **P-OSC:** `10` independent deterministic cosine oscillators paired with the stationary
  `300`-snapshot `e_t` series (zero coupling into `e_t`). Must be rejected `>= 9/10`.
- **P-TRIAD:** `10` synthetic series `e_syn(t) = 0.5 · |a_plant(t)|² + noise(0.1)` where
  `a_plant` is a stationary AR(1) mode. Must be `CARRIED` `10/10`.

---
witness: `Closed` (Object.lean), `mean_reading_le` (SceneCert.lean); D1–D3 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-COND-PROBE, M-RETRODICTION-AS-PREDICTION, M-KILL-DISSOLVED, M-JOINT-PASS-REGION, M-FLOOR-UNSTAKED, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY, M-BAR-FROM-THE-READ, M-VOLUME-SCALE, M-BARE-CHARGE — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): plants P-OSC and P-TRIAD name their carriers (`300`-snapshot stationary `e_t` series + `10` decoupled cosines / `10` planted quadratic couplings) and the sectors they act on (autocorrelated zero-coupling vs. `0.5 |a|^2` quadratic coupling), each nonzero in its declared sector by construction.
