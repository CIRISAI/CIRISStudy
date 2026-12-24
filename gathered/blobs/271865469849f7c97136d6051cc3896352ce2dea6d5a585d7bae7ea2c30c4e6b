# QVM-XCHECK-2 — Amendment 1 (tighter pruning cap before fresh seed): PREREGISTRATION

*Frozen 2026-11-28, committed alone before running fresh master seed `0x5843_4832_0002`.
On the original freeze (`QVM_XCHECK2_PREREG.md`, commit `7478f07`, seed `0x5843_4832_0001`),
`holon::pauli_prop` achieved `0/20` dense violations (XP-1), `20/20` vacuity (XP-2), `0/30`
3-way violations at `n = 21..30` (XP-3), and `15/15` beyond-dense certified runs at
`n = 36, 40, 48` (XP-4) — but stayed exact with `<= 4` Pauli terms on most instances,
producing only `2/20` nontrivial pruning in XP-1 (vs `>= 10/20`) and `6/30` in XP-3 (vs
`>= 15/30`), rendering XP-1 and XP-3 VOID on the pruning-count bar. Amendment 1 lowers the
pruning cap to `max_terms = 1` (and `trunc_tol = 0.15`) on the pruned subset of XP-1 and XP-3
on fresh seed `0x5843_4832_0002` so nontrivial `L1` pruning (`eps_P > 1e-5`) is exercised
across `>= 10/20` and `>= 15/30` instances. Both reads are reported in `QVM_XCHECK2_RESULTS.md`.*

## 1. Amended Parameters (Fresh Seed `0x5843_4832_0002`)

- **XP-1 (`n <= 16`, `20` instances):** `16` instances run with `max_terms = 1, trunc_tol = 0.15`
  and `4` run exact (`max_terms = 0, trunc_tol = 0.0`).
- **XP-3 (`n = 21..30`, `30` instances):** `24` instances run with `max_terms = 1, trunc_tol = 0.15`
  and `6` run exact (`max_terms = 0, trunc_tol = 0.0`).
- **XP-2 & XP-4:** unchanged criteria on fresh seed `0x5843_4832_0002`.

## 2. Stakes (Unchanged from `QVM_XCHECK2_PREREG.md`)

| stake | criterion | kill |
|---|---|---|
| **XP-1 — Dense referee (`n <= 16`)** | `0/20` violations of `\|a_P - a_dense\| <= eps_P + 1e-12`, AND `>= 10/20` with `eps_P > 1e-5`. | `>= 1` violation → **KILLED**; `< 10/20` pruned → **VOID**. |
| **XP-2 — Vacuity gate (`n <= 16`)** | `>= 19/20` (`>= 95%`) detection of planted `P-PAULI` under-charged `L1` fault. | `< 19/20` → **KILLED**. |
| **XP-3 — Three-way cross-check (`n = 21..30`)** | `>= 25/30` closed, `>= 15/30` with `eps_P > 1e-5`, `0` violations of both `\|a_P - a_S\| <= eps_P + eps_S + 1e-12` and `\|a_P - a_M\| <= eps_P + eps_M + 1e-12`. | `>= 1` violation → **KILLED**; `< 25/30` closed or `< 15/30` pruned → **VOID**. |
| **XP-4 — Beyond-dense sweep (`n = 36, 40, 48`)** | `>= 12/15` closed within `5 s` and `eps_P <= 0.1`. | `< 12/15` → **KILLED**. |

---
witness: `Closed` (Object.lean), `tableau_not_closed_under_rotation` (Stabilizer.lean); XP-1..XP-4 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-TRUNCATION-AS-ERRORBAR, M-FLOOR-UNSTAKED, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY, M-BARE-CHARGE — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): plant P-PAULI names its carrier (`20`-instance `n <= 16` brickwork circuits with nontrivial Pauli pruning `eps_P > 1e-4` and `|a_P - a_M| > 1e-6`) and the sector it acts on (dropped `L1` Pauli tail), nonzero in its carrier by construction.
