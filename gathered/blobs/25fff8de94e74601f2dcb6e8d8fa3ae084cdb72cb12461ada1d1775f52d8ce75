# EFFECTIVE-CONE-2: Volume Convergence ($L = 6, 9, 12$) & Gapless Branch Stake

**Status:** FROZEN 2026-12-15 (committed alone before any unseen $L = 9, 12$ run).  
**Campaign:** 44 (one top speed — relational effective cone volume convergence).  
**Witness:** `CIRISHolon.FinalThree.isotropic_cone_iff`, `CIRISHolon.RelationalEndToEnd.pair_strata`, `kept_six_twelfths`.  
**Prior record:** `EFFECTIVE_CONE1_RESULTS.md` (`731422af`, Amendment 2: `PAIR-B-ROUNDER` fired at $L = 6$, `diag_dev = 0.107%` neutral / `0.059%` charged $Q=-1/3$, $c_{\text{eff}} = 0.7545$ vs $0.7605$).

---

## 1. Staked Unseen Points
- Schedule: **`PAIR_B` (face middles, hops 2 & 3, $\theta = \pi/24$, 6 pulses/beat = $\pi/4$)** with symmetric charged coupling $G_{\text{loc}} = P_{\text{singlet}} + Q_w (A_n \otimes A_n)$.
- Unseen periodic volumes: **$L = 9$ (`dim = 2,916`)** and **$L = 12$ (`dim = 6,912`)**, checked beside $L = 6$ (`dim = 864`) using an exact matrix-free 3D FFT `LinearOperator` + Arnoldi (`scipy.sparse.linalg.eigs`).
- Probe momenta: $|K| = 0.0005, 0.001$ along $\hat{x}, \hat{y}, \hat{z}$ and $\hat{n} = (1,1,1)/\sqrt{3}$.

## 2. Gates & Plants
- **G-EC2-0:** Matrix-free 3D FFT operator reproduces the dense $L = 6$ `EFFECTIVE-CONE-1` Amendment 2 poles $w_0$ and $c_{\text{eff}}$ to `< 1e-9` (plant **P-EC2-0:** wrong hop order fails by `> 1e-2`).
- **G-EC2-1:** Exact $x/y/z$ axis isotropy `< 1e-8` at $L = 9$ and $L = 12$.
- **G-EC2-2:** Quadratic step stability (`|K|=0.0005` vs `0.001`) `< 2e-2` at $L = 9$ and $L = 12$.

## 3. Staked Outcome Branches
- **NOT-READ:** Any gate red or plant not convicted.
- **CONVERGED-UNIVERSAL:** Both $L = 9$ and $L = 12$ pass `G-EC2-1` and `G-EC2-2`, `diag_dev < 0.5%`, and neutral ($Q=0$) vs charged ($Q=-1/3$) $c_{\text{eff}}$ agree within `2%` and stabilize with $L$.
- **FINITE-VOLUME-DRIFT:** Gates pass, but $c_{\text{eff}}$ or `diag_dev` drifts systematically with $L$.
