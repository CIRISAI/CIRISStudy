# STABFID-3 Preregistration — Exact Zero-Float `n = 8` Stabilizer Fidelity on RTX 4090

*Frozen 2026-11-28 before writing or running `stabfid3_cuda.cu`. Extends `STABFID-2`
(`n = 6` in `3.0 ms`, `n = 7` in `0.957 s`, zero floats, PR #19) to `n = 8`
(`41,861,703,316,480` stabilizer states — `132,870×` past the published exact `n <= 6`
frontier; `CAMPAIGNS.md` #3, BBCCGH *Quantum* 3, 181 (2019) §5.3).*

- `witness: CIRISHolon.Object.Closed, CIRISHolon.Object.NonFactoring, CIRISHolon.Object.nonfactoring_iff_not_closed`
- `misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-NULL-MISSTAKE, M-DEVICE-CLASS`
- **Carrier-sector statement (`M-PLANT-SECTOR`, `M-PLANT-OBS`):** The sector the plant acts on
  is nonzero in every calibration gate (`P-GPU-FAULT` non-symmetry phase fault at `n = 6` and
  exact `n = 7` regression `|CCZ⟩ ⊗ |K_4^(3)⟩ = 81/256`): both execute the exact same integer
  Gaussian-FWHT CUDA kernel (`stabfid3_cuda.cu`) as the `n = 8` exhaustion so any kernel bug
  is convicted before the `n = 8` result is accepted.

## 1. Exact Target & Hardware (Frozen)
- **Hardware:** Single NVIDIA GeForce RTX 4090 Laptop GPU (`sm_89`, CUDA 12.0).
- **Exact integer arithmetic:** Zero floating-point operations anywhere in the inner product
  or `K <= 8` FWHT (`FlatSigns` = `uint64_t s[4]`, `256` sign bits; exact `int16_t` sums in
  `[-256, +256]`; exact `uint32_t` squared norm `re^2 + im^2`, exact rational `F = max_sq / 2^{n+k}`).
- **Target `n = 8` state:** `|K_4^(3)⟩ ⊗ |K_4^(3)⟩` (two 4-qubit complete-3-hypergraph CCZ
  magic states, each with exact `F_stab(|K_4^(3)⟩) = 9/16`; multiplicative baseline `81/256`).
- **State count verification:** Exact enumeration count must equal
  `|S_8| = 2^8 * prod_{j=1}^8 (2^j + 1) = 41,861,703,316,480`.

## 2. Stakes and Kills
- **S1 (Exact `n = 8` state-count identity):** Enumerated stabilizer count equals
  `41,861,703,316,480` exactly (`0` discrepancy). *Kill:* any count mismatch.
- **S2 (Kernel calibration — `n = 7` exact + `P-GPU-FAULT` at `n = 6`):**
  (a) `n = 7` `|CCZ⟩ ⊗ |K_4^(3)⟩` returns exact `81/256`, AND
  (b) `P-GPU-FAULT` on `|CCZ⟩ ⊗ |CCZ⟩` (`n = 6`) returns a value `!= 81/256` (convicted).
  *Kill:* `n = 7` deviates from `81/256` OR `P-GPU-FAULT` returns `81/256`.
- **S3 (`n = 8` exact exhaustion on `|K_4^(3)⟩ ⊗ |K_4^(3)⟩`):** Exhaust all
  `41,861,703,316,480` 8-qubit stabilizer states on one RTX 4090 within `1200 s` (`20 min`)
  and report exact rational `F_stab = p / q`:
  - **Branch (a) — Counterexample:** `F_stab > 81/256` (explicit finite counterexample to
    stabilizer-fidelity multiplicativity at `n = 8`!).
  - **Branch (b) — Exact certification:** `F_stab == 81/256` (first zero-float exact
    certification of multiplicativity for `|K_4^(3)⟩ ⊗ |K_4^(3)⟩` over all `4.186 × 10¹³` states).
  - *Kill:* `F_stab < 81/256` (impossible by product witness `|φ_4⟩ ⊗ |φ_4⟩`, proves a kernel
    miss bug) OR runtime `> 1200 s`.
