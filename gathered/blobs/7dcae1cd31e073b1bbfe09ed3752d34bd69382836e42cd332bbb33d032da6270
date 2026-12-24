# STABFID-2 — Exhaustive Exact Stabilizer Fidelity at `n = 6` (`315,057,600` states) and `n = 7` (`81,284,860,800` states) on RTX 4090: PREREGISTRATION

*Frozen 2026-11-28, committed alone before any CUDA or sweep code (`CAMPAIGNS.md` #3).
`STABFID-1` (`PR #19`) certified exact stabilizer fidelities over 100% of `STAB_n` for
`n = 1..5` (`2,423,520` states in `14 ms` on 8 CPU cores). This freeze scales the exact
integer Gaussian-FWHT kernel onto the RTX 4090 GPU (`16 GiB`, CUDA 12.0, zero floating-point
arithmetic — exact `int32`/`uint64` inner products), gated on bit-identity against the CPU
reference (`M-DEVICE-CLASS`), to certify exhaustive `n = 6` (`315,057,600` states) and
`n = 7` (`81,284,860,800` states) CCZ-hypergraph and tensor-product Clifford magic states.*

## 1. Exact Targets

1. **Cardinality & bit-identity gate (`n = 5, 6, 7`):**
   - Exact canonical counts `|STAB_6| = 315,057,600` and `|STAB_7| = 81,284,860,800`.
   - Exact bit-identical `(num, den)` agreement between the RTX 4090 CUDA kernel and the
     CPU `i128` reference on `n = 5` (`K_5^(3)`) and `n = 6` (`|CCZ⟩ ⊗ |CCZ⟩`).
2. **`n = 6` exhaustive sweep (all `315,057,600` stabilizer states per target):**
   - `n6_CCZ_x2`: `|CCZ⟩ ⊗ |CCZ⟩` (`{(0,1,2), (3,4,5)}`, `τ = 2`) — exact multiplicativity test
     against `(9/16)² = 81/256`.
   - `n6_octa`: 8-edge 3-uniform octahedron (`τ = 2`).
   - `n6_K6_3`: complete 20-edge 3-uniform hypergraph `K_6^(3)` (`τ = 4`).
   - `n6_2star`: 6-edge overlapping 3-uniform hypergraph (`τ = 2`).
3. **`n = 7` exhaustive multiplicativity sweep (all `81,284,860,800` stabilizer states on RTX 4090):**
   - `n7_CCZ_x_K4`: `|CCZ⟩ ⊗ |K_4^(3)⟩` (`{(0,1,2), (3,4,5), (3,4,6), (3,5,6), (4,5,6)}`,
     `τ = 3`) — exact multiplicativity test against `(9/16) · (9/16) = 81/256` across all
     `81,284,860,800` 7-qubit stabilizer states!

## 2. Stakes, Each With Its Kill

| stake | criterion | kill |
|---|---|---|
| **SF2-1 — Exact `n = 6, 7` cardinalities** | Canonical subspace enumeration sums to `EXACT` `315057600` (`n = 6`) and `81284860800` (`n = 7`). | Any mismatch → **KILLED** (all sweeps **VOID**). |
| **SF2-2 — GPU vs. CPU bit-identity (`M-DEVICE-CLASS`)** | RTX 4090 CUDA kernel matches CPU `i128` reference `EXACT`ly (`0` discrepancies) on `n = 5` (`K_5^(3)`) and `n = 6` (`|CCZ⟩ ⊗ |CCZ⟩`). | Any mismatch → **KILLED** (`n = 7` GPU sweep **VOID**). |
| **SF2-3 — Exhaustive `n = 6` & `n = 7` multiplicativity & transversal audit** | Every target satisfies the proven lower bound `F_stab >= 2^{-τ(H)}` (`0` violations) AND `F_stab(|A⟩ ⊗ |B⟩) >= F_stab(|A⟩) · F_stab(|B⟩)` (`81/256`), with any strict exceedance (`> 81/256`) flagged immediately as a certified finite counterexample to stabilizer-fidelity multiplicativity! | Any violation of the proven lower bounds → **KILLED** (kernel bug). |

## 3. Plants

- **P-GPU-FAULT (planted GPU kernel fault):** carrier is `n = 5` `K_5^(3)` with a planted
  wrong phase sign (`+i` instead of `-i` on `c_mask`) in the CUDA kernel; the GPU-vs-CPU
  gate (`SF2-2`) must detect the discrepancy and refuse. The phase sector is nonzero by
  construction.

---
witness: `Closed` (Object.lean), `tableau_closed_under_hadamard` (Stabilizer.lean); SF2-1..SF2-3 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-DEVICE-CLASS, M-FLOOR-UNSTAKED, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): plant P-GPU-FAULT names its carrier (`n = 5` `K_5^(3)` on RTX 4090 CUDA) and the sector it acts on (imaginary-phase sign in `c_mask`), nonzero in its carrier by construction.
