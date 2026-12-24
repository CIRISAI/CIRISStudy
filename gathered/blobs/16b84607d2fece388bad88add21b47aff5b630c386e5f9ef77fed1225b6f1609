# ACD-2 Preregistration — Real-World A″ / C / D Test on NASA SPDF OMNI-2 (2023)

*Frozen 2026-11-28 before downloading `omni2_2023.dat` or writing `acd2.py`. Reuses the
plant-calibrated recursive `Factors` / `Carried` engine (`factors_tool.py`, `4/4` plants
verified in `test_factors_tool.py`).*

- `witness: CIRISHolon.Object.Closed, CIRISHolon.Object.NonFactoring, CIRISHolon.Object.nonfactoring_iff_not_closed`
- `misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-NULL-MISSTAKE`
- **Carrier-sector statement (`M-PLANT-SECTOR`, `M-PLANT-OBS`):** The sector the plant acts on
  is nonzero in every calibration case (`P-CONSERVED`, `P-DISJOINT`, `P-AUTONOMOUS`,
  `P-BILINEAR`, verified `4/4` in `test_factors_tool.py`); `ACD-2` uses the exact same
  `factors_tool.py` estimator (chronological `60/40` split, circular-shift null, vertical
  `d = 1 -> d = 2` recursion) on real hourly space-plasma and ground-magnetometer records.

## 1. Real-World Dataset (Frozen Before Download)
- **Source:** NASA Space Physics Data Facility `OMNI-2` hourly record for calendar year `2023`
  (`https://spdf.gsfc.nasa.gov/pub/data/omni/low_res_omni/omni2_2023.dat`, `8,760` hourly rows;
  format per `omni2.text`).
- **Valid-pair filter:** Keep all consecutive hourly pairs `(t, t + 1)` where every baseline,
  candidate, and active consumer column is strictly below its NASA fill sentinel (`999.9`,
  `9999.`, `99999`, `99.99`, `99`, `999`, `9999999.`). Precondition: `N_valid >= 2000` pairs.

## 2. Baseline `w`, Topological Candidates `s`, and Independent Earth Consumers
- **Conserved bulk solar-wind baseline `w_u` at hour `t` (6 features):**
  `u(t)` (consumer's own lag-1 state, removing pure autocorrelation), `B_mag` (word 9, `|B|`),
  `T_p` (word 23, proton temperature), `n_p` (word 24, proton density), `V_sw` (word 25, bulk
  flow speed), `P_dyn` (word 29, dynamic flow pressure).
- **Non-conserved topological / turbulence candidates `s` at hour `t` (6 features):**
  `Bz_gsm` (word 17, IMF `B_z` GSM), `By_gsm` (word 16, IMF `B_y` GSM), `sigma_B` (word 19,
  RMS magnetic vector fluctuation), `sigma_V` (word 32, RMS velocity fluctuation), `E_y`
  (word 36, dawn-dusk electric field `-V * B_z`), `beta` (word 37, plasma beta).
  Vertical recursion (`d = 2` centered products `s_i * s_j`) enabled whenever held-out `R^2 < 0.95`.
- **Independent Earth magnetospheric consumers at hour `t + 1` (`K = 4`):**
  1. `u_Dst` (word 41): Kyoto equatorial ring-current storm index `Dst(t+1)`.
  2. `u_Kp` (word 39): Planetary mid-latitude geomagnetic index `Kp(t+1)`.
  3. `u_ap` (word 50): Linear planetary geomagnetic amplitude `ap(t+1)`.
  4. `u_PCN` (word 52): Polar Cap North convection index `PC(N)(t+1)`.
- **Negative-control consumer at hour `t + 1`:**
  - `u_F107` (word 51): Solar `10.7 cm` coronal radio flux `F10.7(t+1)` (causally upstream of
    1-AU reconnection; conditional on `w_F107`, 1-AU IMF topology should not carry `F10.7(t+1)`).
- **Estimator parameters:** `train_frac = 0.6`, `n_null = 200` circular shifts,
  `thresh_mult = 2.0`, `min_bits = 1.0`, `ridge = 1e-6`.

## 3. Stakes and Kills
- **S1 (Negative control `u_F107`):** Conditional on `w_F107`, `0` topological candidates are
  `Carried` on `F10.7(t+1)` OR maximum held-out defect reduction is `< 0.02` (`< 2%`).
  *Kill:* any topological candidate reduces `u_F107` defect by `>= 2%` above threshold.
- **S2 (Exp 1 — `A″` vs `C` on `u_Dst`):** Conditional on `w_Dst` (own lag + all conserved bulk
  solar-wind fluxes), `>= 1` topological candidate is `Carried` on `Dst(t+1)` with held-out
  defect reduction `>= 0.05` (`>= 5%`).
  *Kill for `A″` (favors `C`):* `0` topological candidates carried on `u_Dst` OR defect reduction `< 5%`.
- **S3 (Exp 2 — `A″` vs `D` multi-consumer sweep across `u_Dst, u_Kp, u_ap, u_PCN`):** Mean
  pairwise Jaccard `>= 0.50` AND `len(intersection_core) >= 1` (`>= 1` non-conserved feature
  carried by all `4/4` independent magnetometer networks).
  *Kill for `A″` (favors `D`):* mean pairwise Jaccard `< 0.25` OR `len(intersection_core) == 0`.
- **S4 (Exp 3 — Zero-consumer blind `s*`):** Run `blind_rent_closure_rank(candidates, lag=1)`
  on the 6 solar-wind candidates with zero Earth magnetometer input. Top-1 `s*` is carried by
  `>= 3/4` unseen Earth consumers (`s* in majority_core`).
  *Kill for blind `A″`:* `s*` is carried by `< 3/4` unseen consumers.
