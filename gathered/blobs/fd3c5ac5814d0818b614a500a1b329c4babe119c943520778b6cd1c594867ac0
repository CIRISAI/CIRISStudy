# MASSES1_STAKE: the particle masses from the measured unification point

Written and committed ALONE, before `masses.rs` exists and before any mass in this file has been computed. Arithmetic on the SO(10) / SU(5) relations and the running of `engine/crates/holon-unify`. No claim about nature beyond the statements below.

## What the engine has measured, and what is already here

Measured by the engine (inputs, each with its record): superpartner scale `m_S` in `[522, 1724]` GeV and the unification point it implies, `M_U` and `1/alpha_U` from `running.rs::unification_scale(Config::stake(m_S))` (RUNNING1_RESULTS: `1.0437e16` GeV and `26.025` at 3 TeV, `1.494e16` and `25.179` at 1 TeV); the reader's `tan beta` in `[45, 55]` (FRAME_JOIN1: tau Yukawa 0.4 to 0.7 at `1e16` GeV); the heavy neutrino at `M* in [1.25e16, 1.85e16]` GeV (CONST_TAU_WALK); the lightest neutrino `2.2404` meV (FRAME_JOIN1, `v^2/M*` with Dirac Yukawa 1); the charges fit SO(10)'s 16 (CHARGES1). Standard measured quantities: `M_Z`, `v = 246.22` GeV, `alpha_em`, `sin^2 theta_W` (the RUNNING1 set).

Already here and not a generation ratio: the holonomy ladder (PT2T, PUNCTURED_TORUS: mass is a conjugacy class, spectrum `{0, pi}` on D4, 2T the richer ladder) gives class labels, no ratio between generations. The Froggatt-Nielsen ensemble of the predecessor programme (`coherence-ratchet/experiments/sm_escalator_mixing/ckm_ensemble`) is a mixing ensemble; `sm_escalator_map.md` section 1 states that mass ratios and Yukawas are marginal-native and a copula ledger is blind to them. Neither gives a parameter-free ratio, and nothing below uses them.

## The one measured mass per family (the scale-setting inputs)

| family | input | value | source |
|---|---|---|---|
| third | `m_tau` pole | 1.77693 GeV | PDG |
| second | `m_mu` pole | 0.1056583755 GeV | PDG |
| first | `m_e` pole | 0.51099895 MeV | PDG |

Lepton pole masses go to `M_Z` by one-loop QED running (`m(mu) = m_pole [1 - (alpha/pi)(1 + ...)]` integrated with `gamma_m = 3 alpha / 2 pi`). Mode B (labelled, outside the rule) adds `m_t` pole `172.57 +- 0.29` GeV to read `tan beta`; it is reported separately and not scored against PDG.

## Equations, with sources

E1 Gauge: the RUNNING1 system (two loops, Martin-Vaughn Eqs. 4.4, 4.5; Machacek-Vaughn for the Standard Model stage), unchanged.

E2 MSSM Yukawas, third family, two loops. Superpotential `W = y_t Q H_u U + y_b Q H_d D + y_tau L H_d E`. `d y/dt = y (gamma_i + gamma_j + gamma_k)` with the Martin-Vaughn general anomalous dimensions (hep-ph/9311340, Eqs. 2.2, 2.3): `gamma^(1) = (1/2) Y Y - 2 g^2 C`, `gamma^(2) = -(1/2) Y Y Y Y + g^2 Y Y [2 C(p) - C(i)] + 2 g^4 C(i) [b + 2 C(i)]`. Closed forms (Barger-Berger-Ohmann, PRD 47, 1093): the Yukawa-fourth terms `y_t: -22 y_t^4 - 5 y_b^4 - 5 y_t^2 y_b^2 - y_b^2 y_tau^2`; `y_b: -22 y_b^4 - 5 y_t^4 - 5 y_t^2 y_b^2 - 3 y_b^2 y_tau^2 - 3 y_tau^4`; `y_tau: -10 y_tau^4 - 9 y_b^4 - 3 y_t^2 y_b^2 - 9 y_b^2 y_tau^2`, with the gauge parts built from the Casimirs. These closed forms are recalled, not fetched: a test contracts the general formula over the 19 component fields explicitly and the closed forms must agree to `1e-12` relative.

E3 Standard Model stage below `m_S` (one loop, with `y_t` at two loops): `y_b`, `y_tau` and `y_t` one-loop `(1/16 pi^2)` coefficients `y_t: 9/2 y_t^2 + 3/2 y_b^2 + y_tau^2 - 8 g_3^2 - 9/4 g_2^2 - 17/20 g_1^2`, `y_b: 9/2 y_b^2 + 3/2 y_t^2 + y_tau^2 - 8 g_3^2 - 9/4 g_2^2 - 1/4 g_1^2`, `y_tau: 5/2 y_tau^2 + 3 y_t^2 + 3 y_b^2 - 9/4 g_2^2 - 9/4 g_1^2`; the Higgs quartic is dropped (effect on `y_t` under 0.3 %, estimated). Light-quark and bottom masses below `m_t` run by 3-loop QCD (`gamma_m`, `beta` with `n_f` thresholds at `m_b`, `m_c`). The `y_t` two-loop QCD term is Machacek-Vaughn / Buttazzo et al.

E4 Matching at `m_S` (tree level): `y_t^SM = y_t sin beta`, `y_{b,tau}^SM = y_{b,tau} cos beta`; for down-type quarks only, `m_q = y_q v cos beta / sqrt 2 / (1 + Delta_b)` (the SUSY threshold, flavour-blind for b, s, d; leptons and top take none). The primary run has `Delta_b = 0`.

E5 Unification: SU(5) / SO(10) with one 10: `y_t = y_b = y_tau` at `M_U` (Georgi-Glashow; Chanowitz-Ellis-Gaillard; Ananthanarayan-Lazarides-Shafi; Hall-Rattazzi-Sarid). Georgi-Jarlskog: `y_mu = 3 y_s`, `y_d = 3 y_e` at `M_U`.

E6 Strong coupling and proton: top-down gauge run from `(M_U, alpha_U)` with `alpha_1 = alpha_2 = alpha_3 = alpha_U`, DR-bar to MS-bar at `m_S`, to `M_Z`: that is `alpha_s(M_Z)` with no measured `alpha_s`. Then 3-loop `alpha_s` to `Lambda^(5)`, decoupled to `Lambda^(3)` at `m_b`, `m_c`; `m_p = r Lambda^(3)` with the lattice ratio `r = m_p / Lambda^(3) = 0.938272 / 0.338 = 2.776` (FLAG 2024, arXiv:2411.04268, `Lambda^(3) = 338(10)` MeV; value taken from a search summary of that review, not read in the paper).

E7 Seesaw: `m_nu = (y_U v_u)^2 R_kappa / M*` with `v_u = 174 sin beta` GeV, `y_U` the unified Yukawa at `M_U` (SO(10): the Dirac neutrino Yukawa equals the up-type one; no running between `M_U` and `M*`, a factor under 1.8 in scale), `R_kappa` the Weinberg-operator running from `M_U` to `M_Z`, `d ln kappa / dt = (6 y_t^2 - 6 g_2^2 - 6/5 g_1^2)/16 pi^2` (MSSM, Antusch et al.; Standard Model stage `6 y_t^2 - 3 g_2^2`, quartic dropped). Gell-Mann-Ramond-Slansky, Yanagida, Minkowski.

## The bands, by rule, before any prediction

Grid: `m_S in {522, 1000, 1724}` GeV times `tan beta in {45, 50, 55}`; primary point `m_S = 1000`, `tan beta = 50`. A predicted quantity's band is the min and max of its tree-level value over the nine grid points, widened by `3 %` each side (the budget: 3-loop QCD missing terms and electroweak matching under `2 %`, dropped quartic under `0.3 %`, the top-active Standard Model stage inherited from RUNNING1 under `1 %`). A value that does not depend on `tan beta` or `m_S` is banded by the `3 %` alone. **HIT**: the PDG interval (central value plus its quoted uncertainty) overlaps the band. Otherwise MISS, with the signed difference reported. For `m_b`, `m_s`, `m_d` a MISS at tree level carries a second line: the `Delta_b` that would close it (`Delta_req`), and **THRESHOLD-ALLOWED** if `|Delta_req| <= 0.6 (tan beta / 50)`, the bound of `Delta_b = (2 alpha_s / 3 pi) mu M_3 tan beta I + (y_t^2 / 16 pi^2) mu A_t tan beta I'` with `mu = M_3 = m_S`, `|A_t| <= m_S`, `I = 1/2 m_S^2`. THRESHOLD-ALLOWED is weaker than HIT and is never called a HIT; at `tan beta` 50 the allowed range is so wide that the real tests are the next three.

## Statements, each with its band, verdict rule and PDG comparator

S1 `m_t` pole from `m_tau` at `tan beta` in `[45, 55]` (E2 to E5). PDG 172.57 +- 0.29.
S2 `m_b(m_b)` from the same run. PDG 4.183 +- 0.004 (secondary source, see below). Verdict rule above. Note stated now: RUNNING1 already shows `y_b / y_tau = 1.13` at `M_U` (3 TeV, `tan beta` 50) with tree-level matching, so a tree-level miss in `m_b` of order ten percent is the expected shape.
S3 `tan beta` from `m_tau` and `m_t` (mode B). Staked as consistent with the reader if inside `[45, 55]`; this compares the engine with itself, not PDG.
S4 Georgi-Jarlskog: (a) `m_s / m_d` at low energy `= (m_mu / m_e) / 9 = 22.97` (the ratio is scale-independent to `1e-3`, flavour-blind in thresholds); PDG `93.5 / 4.70 = 19.9`; band `22.97 +- 3 %`. Stated now, because the arithmetic is visible before any run: this is a miss of about 15 % if the PDG ratio holds. (b) `m_s(2 GeV)` and `m_d(2 GeV)` at tree level, PDG `93.5 +- 0.5` and `4.70 +- 0.04` MeV. (c) `m_mu m_e / (m_s m_d)` run to `M_U`, band `1 +- 3 %` on the RG-evolved PDG values (an arithmetic check of the running, not of the engine). (d) Threshold universality: `Delta_req(b)`, `Delta_req(s)`, `Delta_req(d)` from S2 and S4b must agree: PASS iff `|Delta_req(b) - Delta_req(s)| <= 0.10`.
S5 `alpha_s(M_Z)` predicted. PDG 0.1179 +- 0.0009; FLAG 0.1183 +- 0.0007 listed beside.
S6 `Lambda^(3)` and `m_p`: the band from carrying the `alpha_s` band edges through the 3-loop chain; comparator `m_p = 0.938272` GeV and FLAG `Lambda^(3)`.
S7 Neutrino: `m_nu` from E7 at `M*` in the epoch range, band by the rule with `M*` added to the grid; comparator the frame's `2.2404` meV (HIT iff inside). Secondary, no band: with a degenerate heavy mass and the up-type hierarchy the second to third light-mass ratio is `(m_c / m_t)^2` times running factors; stated now: it is below `1e-3`, where the measured ratio `8.94 / 50.18` is `0.178`. Normal ordering is the order the up-type hierarchy gives; that is arithmetic, not a test.

## Plants (all must hold or the instrument is not read)

- **P-Y** (Yukawa terms off in the gauge equations; `M_U`, `alpha_U` taken from the same configuration with Yukawa terms off): the predicted `1/alpha_s(M_Z)` moves by `0.115` (RUNNING1: `D` from `-0.127` to `-0.012` at 3 TeV), band `[0.086, 0.144]` (`+- 25 %`), at 3 TeV, `tan beta` 50.
- **P-SM** (Standard Model content alone, run from `M_Z` to `1.35e16` GeV with one Higgs doublet): `y_t / y_tau >= 10` and `y_t / y_b >= 10` there. Standard Model content alone fails `t-b-tau` unification: the three Yukawas are not within a factor 10 of each other.
- **P-lowtb** (MSSM at `tan beta` = 10, `m_S` = 1 TeV): `y_t / y_tau >= 3` at `M_U`; low `tan beta` fails `t-b-tau` unification.
- **P-eq** (equations): E2 closed forms equal the explicit 19-field contraction to `1e-12`; one-loop terms equal `running.rs` to `1e-9`.
- **P-close** (top-down closure): top-down `1/alpha_1`, `1/alpha_2` at `M_Z` within `0.3` of `58.97`, `29.58` (the PDG inputs RUNNING1 used).
- **P-QED/QCD**: `m_tau(M_Z)` within `0.3 %` of `1.7462`; `alpha_s(M_Z) = 0.1179` through the chain gives `Lambda^(5)` in `[200, 225]` MeV (PDG/FLAG region).

## What is not claimed

No claim about `m_u`, `m_c`, `m_t` beyond the third family (E5 gives no up-type relation for the lighter families), no CKM, no flavour structure: the ladder and the FN ensemble give none (above). The tree-level run is the primary; `Delta_b` enters only through THRESHOLD-ALLOWED and S4d.

## Sources not opened (disclosed)

PDG 2024 quark masses `m_b(m_b) = 4.183`, `m_s = 93.5`, `m_d = 4.70` and FLAG 2024 `Lambda^(3) = 338(10)` MeV, `alpha_s = 0.1183(7)` come from search summaries (the PDG PDF was not opened; the figures were confirmed through a 2025 paper, arXiv:2510.01312, quoting them). The Barger-Berger-Ohmann closed forms are from memory and gated by P-eq.
