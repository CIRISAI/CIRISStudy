# RCA-GAUGE-CONE-1: Joint Gauge-Stiffness ($Z_E, Z_B$) and Universal Speed ($c_\gamma$ vs $c_e$) Stake

**Status:** FROZEN 2026-12-15 (committed alone before any unseen calculation).  
**Campaigns:** 44 (Row 1 — One top speed, Debt 1) and Row 8 (Gauge couplings / $Z_{\text{kin}}$, Debt 3); bridges `C4–C6` of `ASTRA_FINITE_DENSITY_END_TO_END_2026-12-15.md`.  
**Witnesses:** `CIRISHolon.FinalThree.isotropic_cone_iff`, `cyclic_reflection_forces_isotropy`, `wilson_trace_invariant`, and unified kernel `engine/kernel/kernel_relational_simd.wasm` (`0fd14532`).

---

## 1. Unified Microscopic Operator

One single 6-component (2 spin $\times$ 3 copy) periodic 3D Floquet operator $U(\mathbf{k})$ on even lattices $L \in \{6, 12, 18, 24\}$:
- **Propagation:** 15-hop cyclic palindromic beat (`X1 Y1 Z2 Y1 X1`, `Y1 Z1 X2 Z1 Y1`, `Z1 X1 Y2 X1 Z1`), each hop applying the exact conditional shift $\exp(-i w k_a \sigma_a) \otimes I_3$.
- **Encounter:** `PAIR_B` (face middles, hops 2 & 3 per frame, 6 pulses/beat), applying the exact 2-layer Givens spin$\times$copy unitary $V_{\text{enc}}(\theta, Q_w, \text{mix})$ of `kernel_relational_simd.wasm` (`theta = pi/24`, `q_word = -1/3`, `copy_mix = 0.25`).
- **Minimal gauge coupling:** Peierls substitution $k_a \to k_a - A_a$ on every spatial hop, and temporal shift $\omega \to \omega - A_0$.

---

## 2. Observables (Extracted on the Same Operator & Even Sequence $L = 6, 12, 18, 24$)

1. **Massive charged excitation dispersion $c_e(L)$:**
   - From the lowest positive-quasienergy band $\omega_e(\mathbf{k}) > 0$ of $U(\mathbf{k})$ near $\mathbf{k} = 0$:
     $$\omega_e(\mathbf{k})^2 = m_e^2 + c_{e,\text{axis}}^2 |\mathbf{k}|^2 + O(|\mathbf{k}|^4), \qquad \text{diag\_dev}_e = \frac{|c_{e,\text{diag}}^2 - c_{e,\text{axis}}^2|}{c_{e,\text{axis}}^2}.$$
2. **Transverse vacuum polarization $K_{\mu\nu}(\Omega, \mathbf{q})$ on the half-filled lower-band Floquet sea ($\omega_n(\mathbf{k}) < 0$):**
   - **Electric stiffness $Z_E(L)$:** from the $\Omega^2$ curvature of the transverse current-current response at $\mathbf{q} = \mathbf{0}$:
     $$K_{xx}(\Omega, \mathbf{0}) = Z_E \Omega^2 + O(\Omega^4).$$
   - **Magnetic stiffness $Z_B(L)$:** from the $q^2$ curvature of the static transverse response at $\Omega = 0$, $\mathbf{q} = q \hat{y}$:
     $$K_{xx}(0, q\hat{y}) = Z_B q^2 + O(q^4).$$
   - **Collective gapless transverse gauge speed & kinetic coupling:**
     $$c_\gamma(L) = \sqrt{\frac{Z_B(L)}{Z_E(L)}}, \qquad \alpha_R^{-1}(L) = 4\pi Z_B(L).$$

---

## 3. Gates & Planted Faults

- **G-GC0 (WASM $\leftrightarrow$ Referee bit-level conformance):** A plane wave stepped 1 beat in `kernel_relational_simd.wasm` (`fd_beat(1)`) matches the exact 6×6 momentum-space Floquet matrix $U(\mathbf{k})$ to `< 1e-13`.
  - **P-GC0:** Switching schedule to `PAIR_A` fails by `> 1e-2`.
- **G-GC1 (Static Ward / Gauge-Invariance Zero):** At $\Omega = 0, \mathbf{q} = \mathbf{0}$, the paramagnetic and diamagnetic current responses cancel to `|K_{xx}(0, 0)| < 1e-11` (and $x/y/z$ axis isotropy `< 1e-10`).
  - **P-GC1:** Dropping the diamagnetic contact term violates `K_{xx}(0, 0) = 0` by `> 1e-1`.
- **G-GC2 (Positive Stiffness & Stability):** $Z_E(L) > 0$, $Z_B(L) > 0$, and step-size stability (`q = 0.001` vs `0.002`, `Omega = 0.001` vs `0.002`) `< 1e-2` at $L = 12, 18, 24$.

---

## 4. Staked Outcome Branches

- **`NOT-READ`:** Any gate (`G-GC0`, `G-GC1`, `G-GC2`) red or any plant (`P-GC0`, `P-GC1`) not convicted.
- **`UNIVERSAL-CONE-PASS`:** All gates green, all plants convicted, $c_\gamma(L)$ and $c_e(L)$ converge as $L = 12 \to 18 \to 24$, and $|c_\gamma - c_e| / c_e < 0.01$ (`1%`) at $L = 24$ with `diag_dev < 1%`.
- **`CONE-SPLIT`:** All gates green and $c_\gamma(L), c_e(L)$ converge with $L$, but $|c_\gamma - c_e| / c_e \ge 0.01$ (quantifying the exact bare/1-loop mismatch $Z_B/Z_E \neq c_e^2$ and recording $Z_E, Z_B, \alpha_R^{-1}$ cleanly for Debt 3).
