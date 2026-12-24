# ACD-1 Preregistration — Separating A″, C, and D on 2D Gray–Scott Reaction–Diffusion

*Frozen 2026-11-28 before any Gray–Scott carrier code (`acd1.py`) is written or run.
Tooling (`factors_tool.py`, `test_factors_tool.py`) is built, plant-tested, and committed
with this freeze.*

- `witness: CIRISHolon.Object.Closed, CIRISHolon.Object.NonFactoring, CIRISHolon.Object.nonfactoring_iff_not_closed`
- `misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-NULL-MISSTAKE`
- **Carrier-sector statement (`M-PLANT-SECTOR`, `M-PLANT-OBS`):** The sector the plant acts on
  is nonzero in every calibration case (`P-CONSERVED`, `P-DISJOINT`, `P-AUTONOMOUS`,
  `P-BILINEAR`): all 4 plants run through the exact same `Carried` estimator
  (`factors_tool.py`, chronological `60/40` split, circular-shift null, vertical `d = 1 -> d = 2`
  recursion) and scalar-summary observable interface used for the 2D Gray–Scott carrier,
  isolating conserved-only, consumer-disjoint, autonomous dissipative, and pure bilinear joint
  sectors so a zero on Gray–Scott is the PDE's and not an estimator blind spot.

## 1. Objective
Test the three physical readings of `OBJECT.md` (`A″`: conserved core + priced organised
portion; `C`: conservation alone; `D`: consumer-indexed with no observer-free core) on a
driven dissipative PDE using the DRY-collapsed `Factors` / `Carried` contract
(`lean/CIRISHolon/Object.lean`):
1. **Experiment 1 (`A″` vs `C`):** Does a non-conserved organised sector carry a nonzero,
   non-removable price into a pure conservation-balance macro consumer (`u_mass`) in a
   driven spatiotemporal-chaos regime (`R1`) while vanishing in a near-homogeneous control (`R0`)?
2. **Experiment 2 (`A″` vs `D`):** Across `6` distinct macro consumers (`u_1..u_6`) at the
   same coarse scale, do carried sets converge on a shared non-conserved core (`A″`) or
   splinter into disjoint consumer-dependent sets (`D`)?
3. **Experiment 3 (Zero-consumer blind `s*`):** Given zero consumer input, does the top
   sector `s*` ranked by `self_closure_r2 * time_reversal_asymmetry` predict the carried core
   of unseen downstream consumers `u_1..u_6`?

## 2. Carrier, Regimes, and Seed (Frozen)
- **PDE:** 2D periodic Gray–Scott reaction–diffusion on a `128 x 128` grid (`float64`, CuPy
  on RTX 4090), `D_u = 0.16`, `D_v = 0.08`, `dt = 1.0`, 9-point isotropic Laplacian:
  `du/dt = D_u lap(u) - u * v^2 + F * (1 - u)`,
  `dv/dt = D_v lap(v) + u * v^2 - (F + k) * v`.
- **Seed:** `0x4143_4431_0001` (deterministic initial perturbation: `24` seeded square nuclei
  plus `1e-3` Gaussian jitter).
- **Sampling:** Burn-in `4000` steps, then `N = 1500` snapshots spaced by `20` steps
  (chronological `60%` train / `40%` held-out test, lag `1` sample = `20` steps).
- **Regime R0 (control):** `F = 0.025`, `k = 0.055`, additive noise `1e-4` per step
  (relaxing near-homogeneous bath, no sustained dissipative patterns).
- **Regime R1 (driven chaos):** `F = 0.026`, `k = 0.051`, zero external forcing noise
  (Pearson chaotic pulsing/splitting regime with sustained non-equilibrium chemical flux).

## 3. Baseline `w`, Structural Candidates `s`, and Consumer Battery `u_1..u_6`
- **Baseline `w` (4 macro balance variables at `t`):**
  `mean_u`, `mean_v`, `total_mass = mean(u + v)`, `net_balance = F * (1 - mean_u) - (F + k) * mean_v`.
- **Non-conserved structural candidates `s` (6 summaries at `t`):**
  `grad_u2 = mean(|grad u|^2)`, `grad_v2 = mean(|grad v|^2)`, `var_v = var(v)`,
  `skew_v = skewness(v)`, `active_area = mean(v > 0.25)`, `lap_v2 = mean((lap v)^2)`.
  Vertical recursion (`d = 2` centered products `s_i * s_j`) is enabled whenever held-out
  `R^2 < 0.95` after `d = 1`.
- **Consumer battery (`K = 6` targets at `t + 1` sample):**
  1. `u_mass`: `total_mass(t+1) - total_mass(t)` (pure conservation-balance consumer).
  2. `u_fuel`: `mean_u(t+1) - mean_u(t)` (fuel depletion flux).
  3. `u_rxn`: `mean(u * v^2)(t+1)` (global chemical dissipation rate).
  4. `u_ent`: `16`-bin Shannon entropy of `v(t+1)` (field disorder).
  5. `u_spec`: high-wavenumber Fourier energy fraction (`|k| > 16`) of `v(t+1)`.
  6. `u_peak`: `max(v(t+1))` (peak activator amplitude).
- **Null & threshold:** `n_null = 200` circular shifts (`min_shift = 150`), `thresh_mult = 2.0`,
  `min_bits = 1.0`, `ridge = 1e-6`.

## 4. Stakes and Kills
- **S1 (Tool plants):** `4/4` synthetic calibration plants (`P-CONSERVED`, `P-DISJOINT`,
  `P-AUTONOMOUS`, `P-BILINEAR`) pass in `test_factors_tool.py` before any PDE data is read.
  *Kill:* any plant fails (`< 4/4`).
- **S2 (Exp 1 — `A″` vs `C` on `u_mass`):** In `R1`, `>= 1` structural candidate (at `d = 1`
  or `d = 2`) is `Carried` on `u_mass` with `frac_defect_reduced >= 0.10`, while `0` structural
  candidates are `Carried` on `u_mass` in control `R0`.
  *Kill for `A″` (favors `C`):* `0` structural candidates carried on `u_mass` in `R1`, OR
  defect reduction `< 0.10`, OR control `R0` leaks `>= 1` false carried candidate.
- **S3 (Exp 2 — `A″` vs `D` multi-consumer sweep):** In `R1` across `u_1..u_6`, mean pairwise
  Jaccard `>= 0.50` AND `len(majority_core) >= 1` (`>= 4/6` consumers carry the same feature).
  *Kill for `A″` (favors `D`):* mean pairwise Jaccard `< 0.25` OR `len(majority_core) == 0`.
  (Values in `[0.25, 0.50)` with `len(majority_core) >= 1` are recorded as partial overlap.)
- **S4 (Exp 3 — Zero-consumer blind `s*`):** In `R1`, the top-1 candidate `s*` returned by
  `blind_rent_closure_rank(candidates, lag=1)` (with zero consumer input) belongs to
  `majority_core` (`Carried` by `>= 4/6` unseen consumers).
  *Kill for blind `A″`:* `s*` is carried by `< 4/6` unseen consumers.
