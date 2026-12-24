# QVM-XCHECK-2 — Certified Sparse Pauli Propagation (`holon::pauli_prop`) and Three-Way Cross-Check Above `n > 20`: PREREGISTRATION

*Frozen 2026-11-28, committed alone before any code or sweep data. Following `QVM-XCHECK-1`
(PR #13) and the November 2026 literature sweep (Shao–Cheng–Liu `arXiv:2510.22311`, Xia et al.
`arXiv:2611.15080`), this freeze adds a 5th certified QVM view — Heisenberg-picture Sparse
Pauli Propagation (`holon::pauli_prop`) with a rigorous `L1` truncation certificate `ε_P` —
and validates it against the dense referee (`n <= 16`), against planted under-charging faults
(vacuity gate), in a three-way referee-free cross-check against `sum_run` and `mps_run` at
`n = 21..30`, and in a beyond-dense certified sweep at `n = 36, 40, 48`.*

## 1. The View and Its Certificate

For a Clifford+T circuit `U` on `n <= 64` qubits and a computational-basis marginal
`Π = 2^{-k} Σ_{S ⊆ qubits} (-1)^{bits·S} Z_S` (for `k ∈ {1, 2, 3, 4}`), back-propagate each
Pauli string `(x_mask, z_mask) : (u64, u64)` with real coefficient `c` through `U†`:
- **Clifford gates (`X, Z, S, Sdg, H, CX`):** exact 1-to-1 Pauli conjugation in `O(1)` bit
  operations, zero branching.
- **`T` / `Tdg` gates:** commuting terms (`I, Z` on target) pass unchanged; anticommuting
  terms (`X, Y` on target) branch into `cos(π/4) P ± sin(π/4) P'`, merged into a sparse map.
- **Certified pruning:** whenever the sparse map exceeds `max_terms` or a term's `|c|` falls
  below `trunc_tol`, the dropped term's `|c|` is accumulated into `dropped_l1`. Because
  unitary evolution preserves operator norm and `|⟨0…0|P|0…0⟩| ≤ 1`, the final expectation
  value error is rigorously bounded by `ε_P = dropped_l1` (scaled by `2^{-k}` across the
  marginal's `2^k` Pauli-Z components).

## 2. Stakes, Each With Its Kill

| stake | criterion | kill |
|---|---|---|
| **XP-1 — Dense referee (`n <= 16`)** | On `20` Clifford+T brickwork circuits (`n ∈ {10, 12, 14, 16}`, `k ∈ {1, 2, 3, 4}`, `L_ent ∈ {4, 5}`, `4 <= t_eff <= 10`), `|a_P - a_dense| <= eps_P + 1e-12` on `20/20` (`0` violations), with nontrivial pruning (`eps_P > 1e-5`) on `>= 10/20`. | `>= 1` violation → **KILLED**; `< 10/20` nontrivial pruning → **VOID**. |
| **XP-2 — Vacuity gate (`n <= 16`)** | On `20` circuits where `pauli_prop` prunes nontrivially (`eps_P > 1e-4`), planted fault **P-PAULI** (scaling `dropped_l1` by `0.0` so `eps_P_fault = 0.0`) is detected (`|a_P - a_M| > eps_P_fault + eps_M + 1e-12` against exact MPS) on `>= 19/20` (`>= 95%`). | `< 19/20` detected → **KILLED** (XP-3 is **VOID**). |
| **XP-3 — Three-way cross-check (`n = 21..30`)** | On `30` Clifford+T brickwork circuits (`n ∈ {21, 22, 24, 26, 28, 30}`, `5` per `n`, `4 <= t_eff <= 10`, `chi ∈ {2, 3, 4}`), all three views close within `15 s` on `>= 25/30`, nontrivial Pauli pruning (`eps_P > 1e-5`) occurs on `>= 15/30`, AND `0` violations of BOTH `|a_P - a_S| <= eps_P + eps_S + 1e-12` and `|a_P - a_M| <= eps_P + eps_M + 1e-12`. | `>= 1` violation → **KILLED**; `< 25/30` closed or `< 15/30` pruned → **VOID**. |
| **XP-4 — Beyond-dense certified sweep (`n = 36, 40, 48`)** | On `15` Clifford+T brickwork circuits (`5` each at `n = 36, 40, 48`, `k ∈ {1, 2}`, `L_ent ∈ {3, 4}`, `t_total >= 12`), `pauli_prop` closes within `5 s` per circuit with `eps_P <= 0.1` on `>= 12/15` circuits. | `< 12/15` closed within `5 s` and `eps_P <= 0.1` → **KILLED**. |

## 3. Plants

- **P-PAULI (vacuity, Pauli Propagation view):** carrier is a `20`-instance `n <= 16`
  Clifford+T brickwork set with `max_terms` capped so `pauli_prop` prunes nontrivially
  (`eps_P > 1e-4`) and true error `|a_P - a_M| > 1e-6`; scaling `dropped_l1` by `0.0` sets
  `eps_P_fault = 0.0` while leaving the truncated Pauli sum unchanged. The pruned-tail sector
  is nonzero by construction.

## 4. Outputs & Out of Scope

- **Library module:** `engine/crates/holon/src/pauli_prop.rs` (zero external dependencies).
- **Harness:** `engine/crates/holon/src/bin/qvm_xcheck2.rs`, emitting JSONL to
  `conformance/qasm/qvm_xcheck2_raw.jsonl` and results to `conformance/qasm/QVM_XCHECK2_RESULTS.md`.
- **Out of scope:** wiring `pauli_prop` into ACUITY-2's dispatch or modifying existing `sum_run`/`mps_run` certificates.

---
witness: `Closed` (Object.lean), `tableau_not_closed_under_rotation` (Stabilizer.lean); XP-1..XP-4 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-TRUNCATION-AS-ERRORBAR, M-FLOOR-UNSTAKED, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY, M-BARE-CHARGE — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): plant P-PAULI names its carrier (`20`-instance `n <= 16` brickwork circuits with nontrivial Pauli pruning `eps_P > 1e-4` and `|a_P - a_M| > 1e-6`) and the sector it acts on (dropped `L1` Pauli tail), nonzero in its carrier by construction.
