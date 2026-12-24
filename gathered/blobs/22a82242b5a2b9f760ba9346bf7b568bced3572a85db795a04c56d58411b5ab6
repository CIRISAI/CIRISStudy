# STABFID-1 — Exact Certified Stabilizer-Fidelity Alignment, Multiplicativity, and CCZ-Hypergraph Transversal Conjecture (`n <= 5`): PREREGISTRATION

*Frozen 2026-11-28, committed alone before any code or sweep data (Hail Mary #3, `CAMPAIGNS.md`
#3). Bravyi–Browne–Calpin–Campbell–Gosset–Howard (`Quantum 3, 181 (2019)` §5.3) left open
(i) whether stabilizer fidelity `F_stab(ψ) = max_{φ ∈ STAB} |⟨φ|ψ⟩|²` is multiplicative on
all Clifford magic states (with no explicit finite counterexample known) and (ii) the
CCZ-hypergraph transversal-number conjecture `F_stab(|G_H⟩) = 2^{-τ(H)}` for 3-uniform
hypergraph states `|G_H⟩`. Because every stabilizer state has unnormalised entries in `ℤ[i]`
(`holon::stabrank::Gi`) and every CCZ-hypergraph state has `±1` entries scaled by `2^{-n/2}`,
every overlap `|⟨φ|G_H⟩|²` is an EXACT dyadic rational computed in checked `i128` with zero
floating-point error.*

## 1. Exact Enumeration & Target Family

- **Complete stabilizer set `STAB_n`:** enumerate all canonical stabilizer states `(W, x0, l, Q)`
  over `F₂^n` for `n = 1, 2, 3, 4, 5` and verify exact cardinality `|STAB_n| = 2^n Π_{j=1}^n (2^j + 1)`
  (`6`, `60`, `1,080`, `36,720`, `2,423,520`).
- **Target states (all exact in `ℤ[i]`):**
  1. Single-CCZ (`n = 3`, `τ = 1`, expected `F = 9/16 = 0.5625`? Wait: for `|CCZ⟩`, `F_stab = 9/16`,
     whereas `2^{-τ} = 1/2`! Note: BBCCGH's transversal bound is `F_stab(|G_H⟩) >= 2^{-τ(H)}`
     with equality conjectured/tested on specific families — we compute the EXACT dyadic
     rational `F_stab(|G_H⟩)` for EVERY non-isomorphic 3-uniform hypergraph on `n = 3, 4, 5`
     vertices and compare directly against `2^{-τ(H)}` AND against `F_stab` of factorized
     sub-hypergraphs!).
  2. All 3-uniform hypergraph states on `n = 3` (1 nonempty), `n = 4` (4 nonempty up to
     isomorphism), and a complete basis of `n = 5` hypergraphs (including `K_5^(3)` complete
     3-uniform hypergraph, 2-edge overlapping, 3-edge wheel, and disjoint `CCZ ⊗ I` checks)
     evaluated exhaustively over ALL `|STAB_n|` states (`2,423,520` at `n = 5`).
  3. Exact multiplicativity check on `|CCZ⟩ ⊗ |T⟩` (`n = 4`, exact in `ℤ[ω]` `Cyc`) and
     `F_stab(|G_1⟩ ⊗ |G_2⟩)` vs `F_stab(|G_1⟩) · F_stab(|G_2⟩)` on `n = 4, 5`.

## 2. Stakes, Each With Its Kill

| stake | criterion | kill |
|---|---|---|
| **SF-1 — Exact stabilizer cardinality** | Enumerated unique canonical states equal `EXACT` formula `6, 60, 1080, 36720, 2423520` for `n = 1..5`. | Any count mismatch → **KILLED** (enumerator defective; SF-2/SF-3 are **VOID**). |
| **SF-2 — Exact CCZ-hypergraph fidelity & transversal audit (`n = 3, 4, 5`)** | Exact dyadic rational `F_stab(|G_H⟩)` computed over `100%` of `STAB_n` for all staked `n = 3, 4, 5` 3-uniform hypergraphs; every state verified `F_stab >= 2^{-τ(H)}` (lower bound theorem) and every strict exceedance `F_stab > 2^{-τ(H)}` or non-multiplicativity hit recorded with its exact maximizing `Stab` witness. | Any violation of the proven lower bound `F_stab < 2^{-τ(H)}` → **KILLED** (bug in inner product). |
| **SF-3 — Certified shard invariance (`n = 5`)** | Sharding the `2,423,520`-state exhaustive max-reduction across `S ∈ {1, 4, 8}` shards produces bit-identical exact rational `(num, den)` maxima (`0` discrepancies). | Any shard discrepancy → **KILLED**. |

## 3. Plants

- **P-CLIFF-INV (Clifford invariance plant):** carrier is `|CCZ⟩` (`n = 3`) conjugated by a
  non-trivial Clifford circuit `C` (`H`, `S`, `CX`) so its maximizing stabilizer state is NOT
  computational-basis aligned; exhaustive search over `STAB_3` must recover the `EXACT` same
  dyadic rational `F_stab(C|CCZ⟩) == F_stab(|CCZ⟩) = 9/16`. The non-aligned stabilizer sector
  is nonzero by construction.

---
witness: `Closed` (Object.lean), `tableau_closed_under_hadamard` (Stabilizer.lean); SF-1..SF-3 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-FLOOR-UNSTAKED, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): plant P-CLIFF-INV names its carrier (Clifford-rotated `|CCZ⟩` at `n = 3`) and the sector it acts on (non-computational-basis stabilizer maximizers in `STAB_3`), nonzero in its carrier by construction.
