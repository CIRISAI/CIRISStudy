# QVM-XCHECK-1 — cross-checking two certified views where no referee exists (`n > 20`): PREREGISTRATION

*Frozen 2026-11-28, committed alone before any code or sweep data (GitHub issue #7).
Above the dense state-vector crossing (`n > 20`), there is no brute-force referee:
`QVM_ACUITY2_RESULTS.md:110` notes "n > 20, no referee: only the certificate speaks."
The Sum view (`holon::views::sum_run`) and the MPS view (`holon::views::mps_run`) are
written independently and certify their errors independently. Wherever both close on the
same query, their certificates imply*

$$|a_S - a_M| \le \varepsilon_S + \varepsilon_M + \tau$$

*where $\tau = 10^{-12}$ is the staked `f64` rounding floor (matching ACUITY-2's referee
floor; raw $\tau = 0$ margins are also recorded on every row). A violation proves at least
one view's kernel or certificate is wrong, without needing a referee.*

## 1. Instance family (main sweep, `n > 20`)

Sixty deterministic Clifford+T circuits generated from a fixed master seed (`seed = 0x5843_484B_0001`),
10 instances at each qubit count $n \in \{21, 22, 24, 26, 28, 30\}$:

- **Architecture:** 1D nearest-neighbour shallow brickwork with $L_{\text{ent}} \in \{3, 4, 5\}$
  entangling layers (alternating even/odd `CX` pairs across the chain). Before each entangling
  layer and after the final layer, every qubit receives a deterministic single-qubit Clifford
  from $\{H, S, S^\dagger, X, Z\}$ (biased toward $H$ so superposition and entanglement build
  nontrivially across every cut).
- **Sparse non-Clifford layer (`4 <= t_eff <= 10`):** $T$ and $T^\dagger$ gates are placed sparsely across the
  circuit so that the effective T-count inside the observable's backward light cone satisfies
  $4 \le t_{\text{eff}} \le 10$ (keeping `sum_run` within cap while ensuring non-Clifford
  magic is active on every instance).
- **Observables:** computational-basis marginals on $k \in \{1, 2, 3, 4\}$ contiguous interior
  qubits (exact bitstring drawn deterministically per instance).
- **View parameters:**
  - `sum_run`: half of the instances at exact acuity $\varepsilon_S^{\text{req}} = 0$ and half
    at budgeted acuity $\varepsilon_S^{\text{req}} = 10^{-2}$, with wall-clock cap `15 s`.
  - `mps_run`: bond cap $\chi \in \{2, 4, 8\}$ cycled across instances (so both truncated
    $\varepsilon_M > 0$ and exact/tight $\varepsilon_M \approx 0$ regimes are exercised), with
    `MpsStop::Never` and wall-clock cap `15 s`.

## 2. Stakes, each with its kill

| stake | criterion | kill |
|---|---|---|
| **X1 — overlap threshold** | Both `sum_run` and `mps_run` close within their `15 s` caps on at least `50` of `60` instances (`N >= 50`), and at least `20` closed instances have nontrivial truncation (`eps_M > 1e-6`). | Fewer than `50` closed overlaps or fewer than `20` nontrivial-truncation overlaps → **VOID** (insufficient overlap to test the certificate inequality). |
| **X2 — vacuity gate (`n <= 20`)** | On `20` independent circuits at $n \in \{12, 14, 16\}$ (same brickwork family, `chi = 2`, $L_{\text{ent}} \in \{4, 5\}$ so MPS truncates nontrivially), planted fault **P-SUM** (perturbed branch coefficient in Sum) is detected on `>= 19/20` (`>= 95%`) instances, AND planted fault **P-MPS** (under-charged SVD discarded weight in MPS) is detected on `>= 19/20` (`>= 95%`) instances. | Detection rate `< 95%` on either planted fault → **KILLED** (the cross-check is vacuous; main sweep is **VOID** and not read as confirmation). |
| **X3 — certificate inequality (`n > 20`)** | On `100%` (`0` violations) of closed `n > 20` overlaps, `|a_S - a_M| <= eps_S + eps_M + 1e-12`. | `>= 1` violation → **KILLED**; every violating instance is filed as a defect with its full circuit and observable attached. |
| **X4 — common-mode probe (`n <= 20`)** | On `20` instances at $n \in \{12, 14, 16\}$, planted fault **P-SHARED** (a fault in the shared `affine::Gate` translation / circuit front-end seen by both views) is run against both views AND the uncorrupted dense referee; the cross-check detection rate and the referee detection rate are both recorded (threshold `0` — outcome recorded either way, quantifying the common-mode blind spot). | Recorded as **MET** whenever the probe runs to completion on all `20` instances and reports both rates (expected: cross-check misses `100%`, dense referee catches `>= 90%`). |

## 3. Plants (vacuity gate & common-mode probe)

Every plant runs on `n <= 20` circuits from the same brickwork family (where the dense referee
also exists) before the `n > 20` sweep is scored:

- **P-SUM (vacuity, Sum view):** carrier is a `20`-instance `n <= 20` brickwork set with
  $4 \le t_{\text{eff}} \le 8$ and nonzero marginal probability; the Sum view's branch `0`
  amplitude is perturbed by a fixed phase/scale fault (`coeff -> coeff * 2` on branch 0) while
  leaving `branch_bound` unchanged, and MPS runs uncorrupted at `chi = 8` (exact, $\varepsilon_M = 0$).
  The sector acted on (branch-0 contribution to the marginal) is nonzero by construction.
- **P-MPS (vacuity, MPS view):** carrier is a `20`-instance `n <= 20` brickwork set with
  $L_{\text{ent}} \in \{4, 5\}$ and `chi = 2` so that at least one cut has nonzero discarded
  weight ($w > 0$); MPS runs with SVD discarded-weight charging scaled by `0.0` (under-charged
  certificate $\varepsilon_M^{\text{fault}} = 0$), while Sum runs uncorrupted at $\varepsilon_S = 0$.
  The sector acted on (truncated Schmidt tail at `chi = 2`) is nonzero by construction.
- **P-SHARED (common-mode probe):** carrier is the same `20`-instance `n <= 20` brickwork set
  with $t_{\text{eff}} \ge 4$; a shared front-end fault substitutes `Gate::T(q)` with
  `Gate::Tdg(q)` in the parsed `affine::Gate` stream handed to *both* `sum_run` and `mps_run`,
  while the dense referee evaluates the uncorrupted circuit. The sector acted on (non-Clifford
  $T$-phase) is nonzero by construction.

## 4. Outputs & Scoring Rules

- **Harness:** `engine/crates/holon/src/bin/qvm_xcheck1.rs`, emitting per-instance JSONL to
  `conformance/qasm/qvm_xcheck1_raw.jsonl` with fields `(phase, id, n, l_ent, k, t_eff, chi, eps_s_req, a_s, eps_s, a_m, eps_m, diff, margin, margin_raw, closed, verdict, referee)` and circuit metadata.
- **Results file:** `conformance/qasm/QVM_XCHECK1_RESULTS.md`, grading X1–X4 as `MET`,
  `KILLED`, or `VOID` by ACUITY-2 rules.

## 5. Out of scope

Using the cross-check inside QVM dispatch; modifying `sum_run`'s or `mps_run`'s existing
certificate formulas; changing any ACUITY-2 or QVM-BENCH-2 artifacts.

---
witness: `Closed` (Object.lean), `tableau_not_closed_under_rotation` (Stabilizer.lean); X1–X4 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-TRUNCATION-AS-ERRORBAR, M-FLOOR-UNSTAKED, M-VACUOUS-SUCCESS, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY, M-BARE-CHARGE, M-COND-PROBE — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): every plant (P-SUM, P-MPS, P-SHARED) names its carrier (`20`-instance `n <= 20` brickwork circuits) and the sector it acts on (branch-0 marginal contribution, `chi = 2` truncated Schmidt tail, and non-Clifford $T$-phase), each nonzero in its carrier by construction.
