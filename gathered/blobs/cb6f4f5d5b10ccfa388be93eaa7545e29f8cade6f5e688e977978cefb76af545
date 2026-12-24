# FREEZE-1 Preregistration — 1,000-Holon Water Freezing (Phase I → Phase II on RTX 4090)

*Frozen 2026-11-28 before writing or running `freeze1_mw.cu` / `freeze1.py`. Closes the
open `the network` row in `TIERS.md` §6 ("a target on which it might be carried: freezing")
by testing whether the H-bond / tetrahedral network flips from Phase I (`uncarried` at
300 K equilibrium liquid) to Phase II (`Carried` across conserved macro consumers during
supercooled ice nucleation at 205 K) in a `1,000`-molecule GPU mW water box.*

- `witness: CIRISHolon.Object.Closed, CIRISHolon.Object.NonFactoring, CIRISHolon.Object.nonfactoring_iff_not_closed, CIRISHolon.Object.phase_I_not_carried_of_factors, CIRISHolon.Object.phase_II_within_system_core`
- `misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-NULL-MISSTAKE, M-DEVICE-CLASS`
- **Carrier-sector statement (`M-PLANT-SECTOR`, `M-PLANT-OBS`):** The sector the plant acts on
  is nonzero in all `6` calibration plants (`P-CONSERVED`, `P-DISJOINT`, `P-AUTONOMOUS`,
  `P-BILINEAR`, `P-HEAVY-TAIL`, `P-RECTIFIER`, verified `6/6` in `conformance/acd/test_factors_tool.py`),
  running the exact same `factors_tool.py` estimator (chronological `60/40` split, circular-shift
  null, `d = 1 -> d = 2` products + `abs(s)` rectifiers) used on the `1,000`-holon water trajectories.

## 1. Carrier, Physics Model, and Scale (Frozen)
- **Model:** Standard peer-reviewed monatomic tetrahedral water model (**mW**, Molinero & Moore
  *J. Phys. Chem. B* 113, 4008 (2009)), Stillinger–Weber 2-body + 3-body tetrahedral potential:
  `epsilon = 6.189 kcal/mol`, `sigma = 2.3925 A`, `a = 1.80`, `A = 7.049556277`,
  `B = 0.6022245584`, `gamma = 1.20`, `lambda = 23.15`, `cos(theta_0) = -1/3`, mass `18.015 Da`.
- **Box size:** `N = 1,000` water holons in a periodic cubic box (`L = 31.05 A`, liquid density
  `~1.00 g/cm^3`), integrated in CUDA `float64` on one RTX 4090 (`dt = 5.0 fs`, velocity-Verlet +
  weak Langevin thermostat `gamma_L = 0.002 fs^-1`).
- **Seed:** `0x4652_455A_0001`.
- **Two regimes (identical `N = 1,000` box, `N_snap = 1,200` snapshots spaced by `50` steps = `0.25 ps`):**
  1. **R_liq (`300 K` equilibrium liquid — Phase I control):** Equilibrated `20,000` steps (`100 ps`)
     at `300 K`, then `1,200` snapshots (`300 ps`).
  2. **R_freeze (`205 K` supercooled / nucleating — Phase I → Phase II):** Quenched from `300 K`
     liquid to `205 K`, sampled across `1,200` snapshots (`300 ps`, capturing nucleation/crystallization
     transition where potential energy drops and tetrahedral ice order rises).

## 2. Baseline `w`, Network Candidates `s`, and Macro Consumers `u_1..u_4`
- **Conserved / thermodynamic macro baseline `w` at `t` (3 features):**
  `E_pot(t)` (potential energy per molecule), `E_kin(t)` (kinetic energy / temperature),
  `P_vir(t)` (virial pressure).
- **Non-conserved H-bond / tetrahedral network candidates `s` at `t` (5 features):**
  `q_tet` (mean Errington–Debenedetti tetrahedral order parameter),
  `f_ice` (fraction of ice-like holons with `q_i > 0.75`),
  `n_hb` (mean H-bond coordination within `3.5 A`),
  `var_q` (spatial variance of `q_i` — liquid/ice coexistence heterogeneity),
  `e3_frac` (3-body tetrahedral energy fraction `E_3body / |E_pot|`).
- **Macro increment consumers at `t + 1` (`0.25 ps` lag, `K = 4`):**
  1. `dE_pot`: `E_pot(t+1) - E_pot(t)` (latent-heat release / enthalpy flux).
  2. `dP_vir`: `P_vir(t+1) - P_vir(t)` (virial pressure increment).
  3. `dE_kin`: `E_kin(t+1) - E_kin(t)` (kinetic / thermal flux).
  4. `msd_step`: mean squared displacement over `[t, t+1]` (mobility / dynamical arrest).
- **Estimator:** `factors_tool.py`, `train_frac = 0.6`, `n_null = 200` circular shifts,
  `thresh_mult = 2.0`, `min_bits = 1.0`, `ridge = 1e-6`, `robust=True` blind ranker.

## 3. Stakes and Kills
- **S1 (Nucleation precondition):** In `R_liq (300 K)`, `mean(f_ice) < 0.20`; in `R_freeze (205 K)`,
  `max(f_ice) - min(f_ice) >= 0.15` (genuine supercooled ordering / freezing transition occurs
  within the `300 ps` trajectory). *Kill:* `R_freeze` fails to nucleate (`< 0.15` rise in `f_ice`).
- **S2 (Phase I at `300 K` liquid):** On `dE_pot` at `300 K`, `0` network candidates are `Carried`
  OR maximum held-out defect reduction is `< 0.03` (`< 3%`).
  *Kill:* any network candidate cuts `300 K` `dE_pot` defect by `>= 3%` above threshold.
- **S3 (Phase II at `205 K` freezing — `TIERS.md` §6 `the network` gate):** On `dE_pot` or
  `msd_step` during `205 K` freezing, `>= 1` network candidate (`q_tet`, `f_ice`, `n_hb`, `var_q`,
  or `d = 2` product/rectifier) is `Carried` with held-out defect reduction `>= 0.05` (`>= 5%`),
  strictly exceeding its `300 K` equilibrium price.
  *Kill:* `0` network candidates carried with `>= 5%` defect reduction at `205 K`.
- **S4 (Multi-consumer core & blind `s*` at `205 K`):** Report `4/4` / `>= 3/4` majority core across
  `dE_pot, dP_vir, dE_kin, msd_step` and whether zero-consumer blind `s*` (`robust=True`) lands
  in the `>= 3/4` carried core.
