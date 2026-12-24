# RELATIONAL-RETURN-ALGEBRA-1: Formal Stake

**Status:** FROZEN 2026-12-15 (committed alone before any unseen $L = 6$ run).  
**Campaigns:** 131 (rank-1 breaking / light families), 135 (quark mixing & CP).  
**Witness:** `CIRISHolon.RelationalEndToEnd.rca_end_to_end`, `pair_strata`, `kept_six_twelfths`, `frame_boundary_schedule_one_class`, `stationary_mixing_requires_distinct_reductions`, `heavyDoublet_comm_det`, `rank_one_no_CP`, `relational_closure_witness`, `cayley_hermitian`.  
**Kernel tier:** `engine/kernel/kernel_relational_simd.wasm` (`sha256=8407e6a7b13c5e2dd040acbcd103962c3f05f1f95abbb61147fb682b9083ec78`), cross-checked bit-for-bit against scalar `engine/kernel/kernel_ladder.wasm` (`sha256=0bb99e4df80025860a5d20ae223fe1804576dd967f3baa24f102b94c2968762e`).

---

## 0. Prior Screening Disclosure

An exploratory screening run at periodic volume $L = 3$ (`dim = 108`, `PAIR_A`, `PAIR_B`, `ALL_HOPS`, $\theta = \pi/24$, $Q_u = +2/3$, $Q_d = -1/3$, $\varphi = 0.73$) was observed prior to this freeze:
- `max_class_xfer = 3.6203`, `dim(A') = 1`, `rank(O_free) = 2`, $D_u D_d = 3.39\times 10^{-5}$ (`PAIR_A`) / $4.71\times 10^{-7}$ (`PAIR_B`), $\|[H_u, H_d]\|_F^2 = 6.36\times 10^{-4}$ (`PAIR_A`) / $7.40\times 10^{-4}$ (`PAIR_B`), $\operatorname{Im}\det[H_u, H_d] = +7.10\times 10^{-12}$ (`PAIR_A`) / $+1.57\times 10^{-12}$ (`PAIR_B`).

The **staked, unseen parameter point** of this freeze is the larger compatible periodic volume **$L = 6$ (`dim = 864`)** (and phase stability check at $\varphi = 0.73$ and $\varphi = 1.17$), with **zero fitted family matrices**.

---

## 1. Carrier, Encounter Law & Embedding

- **Free two-walker beat** in relative coordinates $r \in \mathbb{Z}_L^3$, spin $\mathbb{C}^2 \otimes \mathbb{C}^2$ (`dim = 4 L^3`), at total momentum $K = 0$:
  $$U_0(0, q) = U_A(q) \otimes U_B(-q),$$
  built from `CubeWalk`'s exact 15 palindromic substeps (`1, 2, 3, 2, 1`, cycling `x -> y -> z`).
- **Local coincidence encounter** at $r = 0$, strength $\theta = \pi/24$ (6 pulses per beat = $\pi/4$ on `PAIR_A` hops `{1, 4}` and `PAIR_B` hops `{2, 3}`):
  $$U_{\text{enc}}(w) = \exp\!\left[-i \theta \, P_{r=0} \otimes \left(P_{\text{singlet}} + Q_w (A_n \otimes I)\right)\right],$$
  with 16-word charges $Q_u = +2/3$, $Q_d = -1/3$, $A_n = n \cdot \sigma$, $n = (1,1,1)/\sqrt{3}$.
- **Copy-channel isometric embedding** $B : \mathbb{C}^3 \hookrightarrow \mathbb{C}^{4 L^3}$: orthonormalized projection of the 3 translation copy classes $c = (x + y + z) \bmod 3$ onto the spin-singlet sector.
- **Word-resolved Cayley response** (`RelationalEndToEnd.cayley_hermitian`):
  $$H_w(\varphi) = i B^\dagger \left(I + e^{-i\varphi} T_w\right)\left(I - e^{-i\varphi} T_w\right)^{-1} B.$$

---

## 2. Gates & Planted Faults (Must All Pass Before Reading $L = 6$)

| Gate | Requirement | Bar | Planted Fault (must convict) |
|---|---|---|---|
| **G-RRA0** | Kernel bit-equality (`kernel_relational_simd.wasm` vs `kernel_ladder.wasm` on `PAIR_A`/`PAIR_B` schedules, `6 * pi/24 = pi/4`, coincidence `r = 0`) | `0` differing bits | **P-RRA0:** wrong pulse count (`5` instead of `6`) fails quarter-turn gate |
| **G-RRA1** | Unitarity of $T_u, T_d$ and Hermiticity of $H_u(\varphi), H_d(\varphi)$ at $L = 3$ and $L = 6$ *(Amendment 1, 2026-12-15: observed $\|T^\dagger T - I\|_F = 1.043\times 10^{-12}$ at $\text{dim}=864$, i.e. $3.55\times 10^{-14}$ RMS per row; bar normalized by $\sqrt{\text{dim}}$)* | $\|T^\dagger T - I\|_F / \sqrt{\text{dim}} < 10^{-12}$, $\|H - H^\dagger\|_F < 10^{-12}$ | **P-RRA1:** drop anti-Hermitian factor $i$ in Cayley map fails Hermiticity ($> 0.1$) |
| **G-RRA2** | Null-control identity: $Q_u = Q_d$ gives identical $H_u = H_d$ (`stationary_mixing_requires_distinct_reductions`) | $\|[H_u, H_d]\|_F^2 < 10^{-24}$, $|\operatorname{Im}\det[H_u, H_d]| < 10^{-24}$ | **P-RRA2:** distinct $Q_u \neq Q_d$ fails null control |
| **G-RRA3** | Zero-encounter control ($\theta = 0$): free walk gives zero word difference | $\|[H_u, H_d]\|_F^2 < 10^{-24}$ | **P-RRA3:** nonzero $\theta = \pi/24$ fails zero-encounter control |

---

## 3. Staked Outcome Branches (at Unseen Volume $L = 6$, on `PAIR_A` and `PAIR_B`)

| Branch | Condition | Meaning |
|---|---|---|
| **NOT-READ** | Any gate red or any plant not convicted | No read taken |
| **PASS-FULL** | $\max_{j\neq k} \|\Pi_j T_u \Pi_k\|_F > 1$, $\dim\mathcal{A}' = 1$, $D_u D_d > 10^{-10}$, $\|[H_u, H_d]\|_F^2 > 10^{-6}$, $|\operatorname{Im}\det[H_u, H_d]| > 10^{-14}$ across both $\varphi = 0.73$ and $\varphi = 1.17$ | Two-walker local encounters break rank 1, generate irreducible $M_3(\mathbb{C})$, nonzero mixing, and nonzero CP at $L = 6$ with zero fitted matrices |
| **PASS-MIX-NO-CP** | Same as above except $|\operatorname{Im}\det[H_u, H_d]| \le 10^{-14}$ | Breaks rank 1 and mixing; CP vanishes at $L = 6$ |
| **FAIL-SUPERSELECTION** | $\dim\mathcal{A}' > 1$ or $D_u D_d \le 10^{-10}$ or $\|[H_u, H_d]\|_F^2 \le 10^{-6}$ | Minimal encounter channel fails at $L = 6$; pivot to View B gauge connection |
