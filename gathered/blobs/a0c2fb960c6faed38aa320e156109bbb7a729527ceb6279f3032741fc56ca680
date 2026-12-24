# SELECT-1 (Heterogeneous Carrier) — Amendment 1 (3-axis consumer score before fresh seed): PREREGISTRATION

*Frozen 2026-11-28, committed alone before running fresh seed `0x5E1E_CAFE_0002`.
On the original freeze (`SELECT1_HETERO_PREREG.md`, commit `25c1ac3`, seed `0x5E1E_CAFE_0001`),
the pilot scored only the single scalar `x`-component of a 3D consumer vector (`dv_x`), missing
strong springs oscillating primarily along `y` or `z` (`SH-2`: `8/12` strong, `P-HETERO-SWAP`:
`8/12`, `SH-1` ratio `1.494` — KILLED as implemented; `SH-3` MET `rel_dE = 7.28e-5, mom = 2.2e-14`).
This is a classic `M-PLANT-OBS` / `M-EMPTY-SECTOR` projection defect (reading 1D of a 3D
consumer). Amendment 1 sums `SELECT-1` held-out description-length bits across all three
orthogonal axes of the 3D consumer (`ΔL_3D = ΔL_x + ΔL_y + ΔL_z`, with the derived null floor
computed on the same 3-axis sum) on fresh seed `0x5E1E_CAFE_0002`. Both reads are reported in
`SELECT1_HETERO_RESULTS.md`.*

## 1. Amended Score & Stakes (Unchanged Thresholds, Fresh Seed `0x5E1E_CAFE_0002`)

- **3-axis compression gain:** `ΔL_3D(u) = Σ_{a ∈ {x, y, z}} ΔL_a(u)` predicting the coupled
  consumer's 3D velocity increment `dv_a` over a 1-step (`dt`) pilot stride (`128` snapshots).
- **Stakes (`SH-1`, `SH-2`, `SH-3`, `P-HETERO-SWAP`):** identical thresholds to
  `SELECT1_HETERO_PREREG.md`:

| stake | criterion | kill |
|---|---|---|
| **SH-1 — Equal-work dominance (`k ∈ {8, 12, 16, 20}`)** | `mean_rms_bits / mean_rms_box <= 0.25`. | Ratio `> 0.25` → **KILLED**. |
| **SH-2 — Carried classification accuracy** | `>= 10/12` distant strong `CARRIED` AND `>= 10/12` near weak `REJECTED` under `3 × max_null` (`20` shuffles). | Either `< 10/12` → **KILLED**. |
| **SH-3 — Reference integrator conservation** | `rel_dE <= 1e-4` AND `mom <= 1e-10`. | Either exceeded → **VOID**. |

---
witness: `Closed` (Object.lean), `mean_reading_le` (SceneCert.lean); SH-1..SH-3 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-FLOOR-UNSTAKED, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY, M-BAR-FROM-THE-READ, M-HOMOG, M-VOLUME-SCALE — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): plant P-HETERO-SWAP names its carrier (the 32-holon heterogeneous symplectic scene with swapped `k_strong`/`k_weak`) and the sector it acts on (the 3D `k_strong = 4.0` force-coupling sector), nonzero in its carrier by construction.
