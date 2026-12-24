# EFFECTIVE-CONE-1: Formal Stake

**Status:** FROZEN 2026-12-15 (committed alone before any unseen $L = 6$ run).  
**Campaign:** 44 (one top speed — relational effective cone).  
**Witness:** `CIRISHolon.RelationalEndToEnd.pair_strata`, `kept_six_twelfths`, `cyc_half_colour`, `complementary_soft_form`, `rca_end_to_end`.  
**Kernel tier:** `engine/kernel/kernel_relational_simd.wasm` (`sha256=8407e6a7b13c5e2dd040acbcd103962c3f05f1f95abbb61147fb682b9083ec78`).

---

## 0. Prior Screening Disclosure

Prior to this freeze:
- `ASTRA_SCREEN1_RESULTS_2026-12-15.md` observed that `PAIR_A` `(1/2,0,0,1/2,0)` and `PAIR_B` `(0,1/2,1/2,0,0)` lift the $(\pi,\pi,\pi)$ far-corner leak 141x (`3.60e-5 -> 5.08e-3`) with zero extra zeros on $48^3$.
- An exploratory $L = 3$ 2-walker dispersion screen at $|K| = 0.05$ observed exact `0.000%` $x/y/z$ axis anisotropy for the interacting singlet pole on both `PAIR_A` (`-1.8509`) and `PAIR_B` (`-1.5821`), with diagonal `(1,1,1)/sqrt(3)` deviation `35%` on `PAIR_A` vs `5%` on `PAIR_B`.

The **staked, unseen parameter points** of this freeze are:
1. Volume **$L = 6$ (`dim = 864`)** at two probe momenta $|K| = 0.02$ and $|K| = 0.05$ along $\hat{x}, \hat{y}, \hat{z}$ and $\hat{n} = (1,1,1)/\sqrt{3}$ for `PAIR_A` and `PAIR_B`.
2. Comparison of the **neutral singlet** ($Q = 0$) vs **charged** ($Q = +2/3, -1/3$) interacting poles' $x/y/z$ isotropy and diagonal roundness.

---

## 1. Gates & Planted Faults

| Gate | Requirement | Bar | Planted Fault (must convict) |
|---|---|---|---|
| **G-EC0** | SIMD kernel `kernel_relational_simd.wasm` bit-exact against scalar `kernel_ladder.wasm` on `PAIR_A`/`PAIR_B` geometry & `pi/4` turn | `0` differing bits | **P-EC0:** `END` schedule `(0,0,0,0,1)` fails far-corner gap check (`< 1e-12`) |
| **G-EC1** | Exact $x/y/z$ axis isotropy of tracked interacting singlet curvature $d^2\omega/dK_a^2$ at $L = 6$ | $\max_{a,b} |c_a - c_b| / |\bar{c}| < 10^{-8}$ | **P-EC1:** drop cyclic frame permutation (repeat Frame 0 three times) produces axis anisotropy $> 10^{-2}$ |
| **G-EC2** | Step-size stability: $|K| = 0.0005$ vs $|K| = 0.001$ quadratic curvature agrees within $O(K^2)$ *(Amendment 2, 2026-12-15: Amendment 1 at $|K| = 0.002, 0.005$ gave `3.6e-2` step stability on neutral `PAIR_A` and exposed $O(|K|)$ linear drift from the $A \leftrightarrow B$-asymmetric $Q_w (A_n \otimes I)$ term; window tightened to $|K| = 0.0005, 0.001$ and charged coupling symmetrized to $Q_w (A_n \otimes A_n)$)* | relative diff $< 2 \times 10^{-2}$ | **P-EC2:** evaluate at non-perturbative $|K| = 0.05$ (continuum crossing) fails quadratic stability |

---

## 2. Staked Outcome Branches (at Unseen Volume $L = 6$)

| Branch | Condition | Meaning |
|---|---|---|
| **NOT-READ** | Any gate red or any plant not convicted | No read taken |
| **PAIR-B-ROUNDER** | Both `PAIR_A` and `PAIR_B` pass `G-EC1` ($< 10^{-8}$ axis anisotropy), and `PAIR_B`'s diagonal-to-axis discrepancy $|\kappa_n - \kappa_x|/|\kappa_x|$ is strictly smaller than `PAIR_A`'s at $L = 6$ | Face-middle interior encounters (`PAIR_B`) produce the rounder emergent long-distance cone |
| **PAIR-A-ROUNDER** | Both pass `G-EC1` and `PAIR_A`'s diagonal-to-axis discrepancy is strictly smaller than `PAIR_B`'s | Edge-middle encounters (`PAIR_A`) produce the rounder cone |
| **ANISOTROPIC-FAIL** | Either `PAIR_A` or `PAIR_B` fails `G-EC1` at $L = 6$ | Cyclic axis isotropy breaks at larger volume |
