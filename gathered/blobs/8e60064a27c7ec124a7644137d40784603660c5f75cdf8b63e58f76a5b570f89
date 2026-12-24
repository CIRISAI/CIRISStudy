# ACD-2 Amendment 1 — Blind 2024 NASA OMNI-2 Test with Increment Targets & Rectifier Escalation

*Frozen 2026-11-28 before downloading `omni2_2024.dat` or writing `acd2_a1.py`. Preserves
`ACD2_PREREG.md` (`9bc2010`) and `ACD2_RESULTS.md` (`64cf1f1`) unchanged; incorporates the
two estimator defects diagnosed on 2023 (level-vs-increment autocorrelation suppression and
heavy-tail kurtosis blow-up in raw 3rd-moment asymmetry) and tests them blind on a never-read
year (`2024`, Solar Cycle 25 peak).*

- `witness: CIRISHolon.Object.Closed, CIRISHolon.Object.NonFactoring, CIRISHolon.Object.nonfactoring_iff_not_closed`
- `misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-NULL-MISSTAKE`
- **Carrier-sector statement (`M-PLANT-SECTOR`, `M-PLANT-OBS`):** The sector the plant acts on
  is nonzero in all `6` calibration plants (`P-CONSERVED`, `P-DISJOINT`, `P-AUTONOMOUS`,
  `P-BILINEAR`, `P-HEAVY-TAIL`, `P-RECTIFIER`, verified `6/6` in `test_factors_tool.py`)
  running the exact same `factors_tool.py` estimator used on `omni2_2024.dat`.

## 1. Frozen Changes (Never-Read 2024 Dataset)
- **Fresh blind dataset:** `https://spdf.gsfc.nasa.gov/pub/data/omni/low_res_omni/omni2_2024.dat`
  (`8,784` hourly rows, leap year 2024 — never previously downloaded or inspected).
  Precondition: `N_valid >= 2000` consecutive valid `(t, t+1)` hourly pairs.
- **Increment targets `Δu = u(t+1) - u(t)`:** Every Earth consumer (`dDst, dKp, dap, dPCN`)
  and negative control (`dF107`) is evaluated on its **1-hour increment** conditioned on
  `w_u = [u(t), B_mag, T_p, n_p, V_sw, P_dyn]` so autocorrelation never suppresses `d = 2`
  escalation inconsistently across consumers.
- **Enhanced `d = 2` nonlinear basis (`factors_tool.py`):** Includes centered rectifiers
  `abs(s_i)` (spanning half-wave `max(0, +/-s_i)`) alongside pairwise products `s_i * s_j`.
- **Rank-normal blind ranker (`robust=True`, `lag=1`):** Uses Gaussian-copula `time_asym` so
  heavy-tail kurtosis (`beta`) stays `< 0.05` and cannot fake time-reversal asymmetry; cross-system
  blind prediction is explicitly expected to miss (`< 3/4`) per the within-system vs cross-system boundary.

## 2. Stakes and Kills (Blind 2024)
- **S1-A1 (Negative control `dF107`):** `0` carried OR max defect reduction `< 0.02` (`< 2%`).
  *Kill:* any topological candidate reduces `dF107` defect by `>= 2%` above threshold.
- **S2-A1 (Exp 1 — `A″` vs `C` on `dDst` + automatic rectifier discovery):**
  (a) `>= 1` `d = 1` topological candidate cuts `dDst` defect by `>= 15%`, AND
  (b) vertical recursion automatically selects `abs(Bz_gsm)` or `abs(E_y)` (half-wave
  reconnection) at `d = 2`, adding `>= 2%` extra held-out defect reduction on top of `d = 1`.
  *Kill:* linear defect reduction `< 15%` OR rectifier escalation misses both `abs(Bz_gsm)` and `abs(E_y)`.
- **S3-A1 (Exp 2 — `d = 1` and `d = 1+2` multi-consumer invariance across `dDst, dKp, dap, dPCN`):**
  On `d = 1`, mean pairwise Jaccard `>= 0.60` AND `['Bz_gsm', 'E_y']` are in the `4/4`
  intersection; across `d = 1+2` (with all `4/4` consumers escalating consistently on increments),
  `len(intersection_core) >= 2` (`>= 2` features carried by all `4/4` Earth networks).
  *Kill:* `d = 1` Jaccard `< 0.60` OR `['Bz_gsm', 'E_y']` missing from `4/4` core.
- **S4-A1 (Cross-system boundary check — `beta` kurtosis fix):** Rank-normal `time_asym(beta)`
  is `< 0.05` (confirming raw `0.315` was kurtosis artifact), and blind upstream `s*` still
  does not uniquely recover Earth's `4/4` dipole core (confirming cross-system `D` scope).
