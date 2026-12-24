# ACD-1 Amendment 1 — True Homogeneous Control `R0'` on Fresh Seed

*Frozen 2026-11-28 before Amendment 1 code runs. Preserves `ACD1_PREREG.md` (`b381751`) and
`ACD1_RESULTS.md` (`9454b5e`) unchanged; remedies only the `R0` control-regime defect where
`(F = 0.025, k = 0.055)` formed `25.7%` active patterns instead of relaxing to homogeneous `v = 0`.*

- `witness: CIRISHolon.Object.Closed, CIRISHolon.Object.NonFactoring, CIRISHolon.Object.nonfactoring_iff_not_closed`
- `misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-NULL-MISSTAKE`
- **Carrier-sector statement (`M-PLANT-SECTOR`, `M-PLANT-OBS`):** The sector the plant acts on
  is nonzero in every calibration case (`P-CONSERVED`, `P-DISJOINT`, `P-AUTONOMOUS`,
  `P-BILINEAR`, verified `4/4` in `test_factors_tool.py`); Amendment 1 uses the exact same
  `factors_tool.py` estimator, observable dictionary, and null parameters as `ACD1_PREREG.md`.

## 1. Frozen Changes (Fresh Seed)
- **Fresh seed:** `0x4143_4431_0002` (never previously read).
- **True homogeneous control `R0'`:** `F = 0.010`, `k = 0.065`, additive noise `1e-4` per step
  (strictly outside the Gray–Scott pattern-forming region; verified by `mean(active_area) < 0.001`
  after `4000`-step burn-in).
- **Driven chaotic regime `R1'`:** `F = 0.026`, `k = 0.051`, zero external forcing noise
  (re-run on fresh seed `0x4143_4431_0002` to replicate `S2`, `S3`, `S4` out-of-seed).

## 2. Stakes and Kills (Amendment 1)
- **S2-A1 (Exp 1 — `A″` vs `C` on `u_mass`, `R1'` vs `R0'`):** `R0'` satisfies the homogeneity
  precondition `mean(active_area) < 0.001` AND yields `0` carried structural candidates on
  `u_mass`; simultaneously `R1'` yields `>= 1` carried structural candidate on `u_mass` with
  `frac_defect_reduced >= 0.10`.
  *Kill for `A″`:* `R0'` fails homogeneity (`>= 0.001`), OR `R0'` leaks `>= 1` carried
  structural candidate on `u_mass`, OR `R1'` has `0` carried candidates / `< 10%` defect reduction.
- **S3-A1 (Exp 2 replication on fresh seed `0x4143_4431_0002`):** In `R1'` across `u_1..u_6`,
  mean pairwise Jaccard `>= 0.50` AND `len(majority_core) >= 1`.
  *Kill:* Jaccard `< 0.50` OR `len(majority_core) == 0`.
- **S4-A1 (Exp 3 blind `s*` replication on fresh seed `0x4143_4431_0002`):** Zero-consumer
  blind top-1 `s*` belongs to `majority_core` (`>= 4/6` unseen consumers).
  *Kill:* `s*` carried by `< 4/6` unseen consumers.
