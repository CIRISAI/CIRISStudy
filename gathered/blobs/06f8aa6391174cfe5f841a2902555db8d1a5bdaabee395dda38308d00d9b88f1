# SELECT-1 (Heterogeneous Carrier) — Bits Allocator vs. Geometric Box Where Distance Is Not Coupling: PREREGISTRATION

*Frozen 2026-11-28, committed alone before any code or sweep data (GitHub issue #4 §3a
follow-up). `SELECT1_RESULTS.md` honestly killed the bits allocator on `ACUITY-B`'s
spatially uniform, isotropic 64-atom periodic lattice (where Chebyshev distance *is* the
exact coupling strength). This freeze tests the complementary heterogeneous regime — where
distant holons carry strong coupling to the observed consumer while nearer holons are
weakly coupled spectators — using the exact same `SELECT-1` linear-Gaussian compression rule
`ΔL = (N/2)·log₂(RSS_without / RSS_with)` and derived `3 × max_null` time-shuffled threshold.*

## 1. Carrier (32-Holon Heterogeneous Symplectic Scene)

A 32-holon 3D Velocity-Verlet symplectic scene (`dt = 0.01`, exact Newton pairs, zero
3-/4-body terms so momentum and energy are exact):
- **4 observed consumer holons** at radius `r < 0.8` around the origin.
- **12 near spectators** at geometric radius `r ∈ [1.0, 2.5]` with weak coupling
  `k_weak = 0.01` to the consumer.
- **12 distant load-bearing holons** at geometric radius `r ∈ [5.0, 8.0]` with strong
  coupling `k_strong = 4.0` to the consumer (representing long-range / structural / scene-graph
  links where geometric proximity does not equal relevance).
- **4 medium background holons** at radius `r ∈ [3.0, 4.5]` with `k_med = 0.2`.

Pilot window: `64` snapshots (`16` substeps each) from `t = 0`. Evaluation window: `64`
frames (`32` substeps each) from the post-pilot checkpoint, compared against the full
32-holon symplectic reference. Both allocators receive identical fine-holon budgets
`k ∈ {4, 8, 12, 16, 20, 24, 28, 32}` (the 4 observed holons plus `k - 4` unobserved holons;
coarse holons freeze their coupling forces to the consumer).

## 2. Stakes, Each With Its Kill

| stake | criterion | kill |
|---|---|---|
| **SH-1 — Equal-work dominance (`k ∈ {8, 12, 16, 20}`)** | Across intermediate budgets `k ∈ {8, 12, 16, 20}`, mean observed-holon RMS deviation of the `SELECT-1` bits allocator is `<= 0.25 ×` that of the geometric box allocator (`mean_rms_bits / mean_rms_box <= 0.25`) at equal fine-holon count. | Ratio `> 0.25` → **KILLED** (bits allocator fails to dominate even on a heterogeneous carrier). |
| **SH-2 — Carried classification accuracy** | Under the derived `3 × max_null` threshold (`20` time shuffles), `SELECT-1` marks `>= 10/12` (`>= 83%`) of the distant strong-coupled holons `CARRIED` and rejects `>= 10/12` (`>= 83%`) of the near weak spectators. | Either rate `< 10/12` → **KILLED**. |
| **SH-3 — Reference integrator conservation** | Full 32-holon Velocity-Verlet reference holds relative energy drift `<= 1e-4` and total momentum residual `<= 1e-10`. | Either bound exceeded → **VOID** (instrument defective). |

## 3. Plants

- **P-HETERO-SWAP (carrier: the 32-holon scene with `k_strong` and `k_weak` swapped):**
  when the near holons carry `k_strong = 4.0` and the distant holons carry `k_weak = 0.01`,
  `SELECT-1` must flip its ranking so `>= 10/12` of the *near* holons are `CARRIED` and
  `>= 10/12` of the *distant* holons are rejected (proving the allocator tracks actual
  coupling, not inverse distance). The coupling sector is nonzero by construction.

---
witness: `Closed` (Object.lean), `mean_reading_le` (SceneCert.lean); SH-1..SH-3 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-FLOOR-UNSTAKED, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY, M-BAR-FROM-THE-READ, M-HOMOG, M-VOLUME-SCALE — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): plant P-HETERO-SWAP names its carrier (the 32-holon heterogeneous symplectic scene with swapped `k_strong`/`k_weak`) and the sector it acts on (the `k_strong = 4.0` force-coupling sector), nonzero in its carrier by construction.
