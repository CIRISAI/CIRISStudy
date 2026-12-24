# JOIN-PRODUCT-1: the reader's product `F_y F_susy F_U` at the join, and the one tan beta it gives

**FROZEN 2026-12-14, after one adversarial review.** The draft as reviewed is `1e138130`; the review is
`join_product1_prefreeze/REVIEW.md`; its twelve findings are applied in one pass ("What the review changed", at the
end). No code for this stake exists. Campaign 136, with 130. Records will be `conformance/unify/join_product1_runs/`.

## Seen when this was written

- `ONE_TAN_BETA_NOTE.md` (this branch): at the cell `4 sqrt(ln 2) / 3`, with the reader at JOIN-RATE-1's half and
  `F_coup = 1.53446` and the product at one, the join closes at tan beta `53.04`, top `180.60` GeV; the top's own tan
  beta is `48.93`, where the product is asked for `1.588`; under MASSES-1's rule one tan beta serves both exactly when
  the product lies in `[1.1663, 2.0290]`.
- The drafter's forecasts, scratch scripts outside the repository. Under the draft's rulings: `X = 6.936` (SO(10)),
  `4.269` (SU(5)). Under this frozen text's rulings at `y = y_H`: `F_y = 1.3945`, `F_susy = 3.2230`, `F_U = 1.9728`,
  `X = 8.866`, `w_m = 0.4614`, `w_n(M_HC) = 0.8700`. Forecast: **line P fires P-LOW, line B fires B-ROBUST.** Both
  forecasts reproduce JOIN-RATE-1's `F_coup = 1.53446`.

## 0. The spine and the record, read first

- The spine's step 5 (`StraightLine.lean`, `step5_no_change_no_matter`): the excess is proportional to the rate of
  change of the read. This stake reads the rate of the read at the join through the reader's coefficient; it uses
  step 5 and does not test it.
- The located point: THIRD-JOIN-1 amendment 4, `m_c = 1.17630 +- 2.53e-4` at the cell `4 sqrt(ln 2) / 3`
  (`ClosedGroup.lean`, `cell_of_sixteen`), lane W's certified kernel `488faa8a`; `n' = 3.251362e4` at the final
  bracket's last point (`third_join1_runs/LOCM4.txt` line 33). G-MY there: the loop carries `m` and `y` only as `m y^2`.
- The loop's asymmetry is counted in supermultiplet units: its conversion `d = 8.92e-3` has the heavy neutrino and
  sneutrino both decaying, with the supersymmetric `g*` and sphaleron factor (`conformance/omega/FRAME_JOIN1_STAKE.md`
  line 28).
- JOIN-RATE-1 (frozen `c41d2a36`; `JOIN_RATE1_STAKE.md` section 1, lines 112 to 116, and section 5): `F_half = 1/2`,
  `F_coup = 1.53446`, Eq. (97) of Garbrecht, Glowna and Schwaller (arXiv:1303.5498) at the unified coupling held flat,
  `1/alpha_U = 25.179`; the definitions of `F_y`, `F_susy`, `F_U` this stake reads; G-SM-PIN as `F_susy`'s first
  gate. Its referee `holon_unify::join_rate1` (`gamma97`, `ggs_couplings`) is this stake's Eq. (97) and running.
- The join's factor `sqrt 3` (ruled 2026-12-14) stands in the loop's unit Dirac coupling and is not read here.
- The kernel's part is `m_c`. This read is closed forms and the masses engine, in Rust (`holon-unify`); no walk is read.

## 1. The object

Eq. (97) split into its channel classes, exactly at the Standard Model's point:

```
fe(G) = 3.72e-3 G + 8.31e-4 G ln(1/G)                                   fit (60), one t-channel fermion exchange
V(g1^2) = 4.74e-3 g1^2 + 1.67e-3 g1^2 ln(1/g1^2) - fe(2 g1^2)            the rest of Eq. (97)'s g1^2 terms (vertex, Eq. 80)
Gamma_0 = 1.32e-3 h_t^2 + fe(G_l) + fe(G_R) + V(g1^2) + 1.7e-3 G_l       Eq. (97) term for term
```

`G_l = (3/2) g2^2 + (1/2) g1^2`, `G_R = 2 g1^2`, `g1` in the Standard Model's normalisation, every coupling the unified
one held flat (`g2^2 = g_U^2 = 4 pi / 25.179`, `g1^2 = (3/5) g_U^2`), the third family unified at `y`. `G` in `fe` is
the exchanged fermion's asymptotic mass in units of `T^2 / 16`.

| rate | definition (JOIN-RATE-1 section 1) |
|---|---|
| `Gamma_y` | `Gamma_0` with the tau Yukawa's parts of the exchanged fermions' masses: `fe(G_l + y^2) + fe(G_R + 2 y^2)` (`m_l^2` gains `y^2 T^2 / 16`, `m_R^2` gains `y^2 T^2 / 8`) |
| `Gamma_2` | the MSSM. The tau's Higgs is `H_d`: the top's term out, `3 y_b^2 + y_tau^2` in. The SM channel joined by its mirror through `(H~_d, L, E~)`. Every fermion's asymptotic mass doubles (the gaugino and sfermion loop beside the gauge and scalar loop): `G_l' = 2 (G_l + y^2)`, `G_R' = 2 (G_R + 2 y^2)`. `Gamma_2 = 3 x 1.32e-3 (y^2 + y^2 / 3) + fe(G_l') + fe(G_R') + 2 fe(G_l') + 2 V + 2 x 1.7e-3 G_l` |
| `Gamma_3` | the unified plasma at `T*`: `Gamma_2` with `G_l' + 2 w_m dG_l g_U^2` and `G_R' + 2 w_m dG_R g_U^2` in every `fe`, and the colour-triplet channels `3 x 1.32e-3 w_n(M_HC) (3 y^2)` added to the S term |

```
F_y = Gamma_y / Gamma_0,  F_susy = Gamma_2 / Gamma_y,  F_U = Gamma_3 / Gamma_2
X_B = Gamma_3(y_J) / Gamma_0(y_H) = F_y F_susy F_U at y_J,   m = F_half Gamma_3(y) / 4.83e-3 = F_half F_coup X_B at y_J
```

## 2. The rulings, each named

- **R-MIRROR** (the mirror's `2` fermion lines `L` and `H~_d`, both at `G_l`). `E~` is a scalar; a soft scalar in the
  t-channel does not give the fermion-exchange term, so the mirror's two exchanges are `fe(G_l')` each. The S term has
  the SM channel and two mirrors (`L E~ <-> Q D~` and `L E~ <-> Q~ D`): multiplicity `3`. The mirror's vertex term is
  the SM's `V` and its collinear term the SM's `1.7e-3 G_l`, each at the SM's couplings.
- **R-MSSM-G** (the factor `2` on every asymptotic mass in `fe`). The collinear term keeps the SM's `G_l`.
- **R-CHI** (the supermultiplet's relaxation rate equals the fermion's, `1` in units of the fermion's). The loop counts
  the asymmetry in supermultiplet units (section 0). The slepton's coherence relaxes through the supersymmetric
  counterparts of the fermion's channels, taken at equal rate; the charge-weighted relaxation of the supermultiplet is
  then the fermion's rate, whatever the susceptibilities `T^2/6` and `T^2/3`. This states JOIN-RATE-1's "supermultiplet
  susceptibility" at the equal-rate point. Fong, Gonzalez-Garcia, Nardi and Racker (arXiv:1009.0003) show the fermion
  and slepton asymmetries do not equilibrate; the alternative where the slepton's coherence is not damped divides the
  supermultiplet's rate by `3`.
- **R-HEAVY** (SO(10), 33 heavy vectors at `M_U = 1.4938e16` GeV, `RUNNING1_RESULTS.md` line 17). `dG = 2 (C2(16) -
  C2_SM)`, `C2(16) = 45/8` (index `T(16) = 2`, SU(5)'s fundamental `1/2`), `C2_SM = 9/10` for `L`, `3/5` for `E`:
  `dG_l = 189/20`, `dG_R = 201/20`, each doubled by the heavy vector multiplet's gaugino. They enter `fe` only: a vector
  at `M_U ~ 1.1 T*` is not exchanged softly, and it turns leptons into quarks, so it adds nothing to `V` or the collinear
  term.
- **R-W** (`2^16` Simpson intervals on `[0, 60 T]`). The heavy multiplet enters the asymptotic mass with
  `w_m = int p^2 (n_B(E) + n_F(E)) / E dp / (pi^2 T^2 / 4)`, `E = sqrt(p^2 + M^2)`, the integrand `0` at `p = 0` when
  `M > 0` and `p (n_B + n_F)` there at `M = 0`.
- **R-T** (`n' = 3.251362e4`). `T* = 1.220890e19 / sqrt(1.66 sqrt(228.75) n')` GeV (`third_join1.mjs` line 30).
- **R-HC** (`M_HC = 8.13e15` GeV, the median over the survivors with a solution, `TRIPLET_C1_RESULTS.md` line 30).
  The colour triplets couple the lepton to quarks with the unified `y`; their channels enter the S term with colour
  `3`, multiplicity `3`, and the number-density weight `w_n(M_HC) = int p^2 n_B(E) dp / (2 zeta(3) T^3)`.
- **R-FIT** (`0.01` to `0.6`, the paper's fit range). The forms are carried to every `G` they meet; the band is printed.

## 3. The lines

**The closure.** `f(y) = m(y) y^2 - m_c y_H^2`, bisected on `[0.05, 1.5]` to `1e-12`. If `f(0.05) > 0` the join's
coupling lies below `0.05`; if `f(1.5) < 0`, above `1.5`. The masses engine (`holon-unify` `predict`,
`Point::new(1000, tan beta)`, as `third_top.rs`) gives the tan beta where `y_u = y_J` on `[40, 57]` and the top there.
An `Err` from `predict` at any point read fires P-NOT-READ.

**Line P, the top at the join's tan beta, under MASSES-1's rule** (`third_top.rs` `band`, `overlaps`, 1 TeV alone): the
top meets when `1.03 m_t >= 172.28` and `0.97 m_t <= 172.86`, the cell edges `X_B = 2.0290` and `1.1663`. P governs at
the edges. Tested in order; the first that holds fires.

| branch | condition | what it states |
|---|---|---|
| P-NOT-READ | a gate red, or an `Err` from `predict` | no read |
| P-LOW | `y_J < y_u(40)` (the join's coupling below tan beta 40's), or `1.03 m_t < 172.28` | the join's tan beta puts the top low: one tan beta does not serve both |
| P-HIGH | `y_J > y_u(57)`, or `0.97 m_t > 172.86` | the join's tan beta puts the top high |
| P-MET | otherwise | one tan beta serves the join and the top under MASSES-1's rule |

**Line B, robustness across the rulings.** Line P's conditions evaluated under each printed alternative: (a) the
draft's mirror, `2 Gamma(G_l, G_R)` with no mass doubling; (b) R-MSSM-G off; (c) R-CHI's alternative, `Gamma_2` and
`Gamma_3` over `3`; (d) SU(5)'s 12 vectors, `dG_l = 3`, `dG_R = 6`; (e) `w_n` in place of `w_m`; (f) R-HC off;
(g) `M_HC = 6.33e15` and (h) `1.61e16` GeV.

| branch | condition | what it states |
|---|---|---|
| B-NOT-READ | P-NOT-READ | no read |
| B-ROBUST | every alternative fires line P's branch | line P's outcome holds across the rulings |
| B-SPLIT | otherwise | line P's outcome turns on a ruling; the alternatives that differ are printed |

Exactly one fires in each line: the conditions are tested in order and the last is the complement of the others.

**Printed beside, deciding nothing:** `F_y`, `F_susy`, `F_U`, `X_B` at `y_J` and at `y_H`; `X_B` against `1.588`; `T*`,
`M_U / T*`, `w_m`, `w_n`; `g*` with the 33 vector multiplets added; every alternative's `X_B`, tan beta and top; the
`G`s of `Gamma_3`; the band `X_B sqrt(d58^2 + dNLO^2 + d12^2)` at `Gamma_3`'s `G_l'` (JOIN-RATE-1's forms); the
slepton's coherence rate under R-CHI.

## 4. Gates and plants

A red gate means no read. Each plant is nonzero in the sector the plant acts on; a plant that passes its gate counts as
a failure of that gate, which is then not admitted until an amendment, committed alone, answers it.

| gate | what it reads | green when |
|---|---|---|
| G-SM-PIN | this stake's decomposed `Gamma_0` (`fe`, `V`, S, collinear), at the paper's running (`join_rate1::ggs_couplings`, `mu = 2 pi T`, `17/54`) | within `0.005e-3` of `5.19e-3` at `T = 1e7` GeV and of `4.83e-3` at `1e13` GeV |
| G-COUP | decomposed `Gamma_0 / 4.83e-3` at the join's couplings, `y = y_H` | `1.53446` to six figures, and `join_rate1::gamma97` to `64 x 2^-52` relative |
| G-REDUCE | `Gamma_y` at `y = 0` in the mass terms; `Gamma_3` with `w_m = w_n = 0` | equal to `Gamma_0` and `Gamma_2`, EXACT in `f64` |
| G-CAS | `C2 = T(r) dim(G) / dim(r)`: `T(16) = 2`, `T(5bar) = 1/2`, `T(10) = 3/2`; `dim = 45, 24`; `C2_SM` from the hypercharges | `45/8`, `12/5`, `18/5`, `9/10`, `3/5` EXACT in rationals |
| G-W | `w_m(0)`, `w_n(0)`; the massless integrals; `2^15` against `2^16` intervals at `M_U / T*` | `1` to `1e-12`; `pi^2 / 4` and `2 zeta(3)` to `1e-10`; agreement to `1e-10` |
| G-MONO | `y_u` at `tan beta = 40, 40.5, ..., 57`, 1 TeV | strictly increasing, no `Err` (35 points) |
| G-END | the closure with `Gamma_3 := X_c Gamma_0(y)`, `X_c = 1.53318` | `y_J = y_H` to `1e-9`, and tan beta `49.2588`, top `173.266` GeV, each string equal to `THIRD_JOIN1_RESULTS.md` line T |

| plant | fault | gate | failing number |
|---|---|---|---|
| P-MIRROR | the mirror left on in G-SM-PIN's form (`2 Gamma_0`) | G-SM-PIN | `9.6644e-3` at `1e13` against `4.83e-3 +- 0.005e-3` |
| P-YB | the bottom's term left in G-COUP's form | G-COUP | `1.625557` against `1.53446` |
| P-W1 | `w_m` left at `1` in G-REDUCE | G-REDUCE | `Gamma_3 != Gamma_2` |
| P-CAS | `T(16) = 1` | G-CAS | `45/16` against `45/8` |
| P-FERMI | `+ 1` in place of `- 1` in `w_n`'s massless integral | G-W | `1.5 zeta(3) = 1.8031` against `2 zeta(3) = 2.4041`, off by `0.601` |
| P-MONO | the last point's `y_u` negated | G-MONO | the order falls at `57` |
| P-CLOSE | the closure solving `m y = m_c y_H^2` | G-END | `y_J = 1/3` against `0.57735` |

## 5. Instrument, built only after the freeze

`holon-unify`: module `join_product1` (the rates, the Casimirs, the weights, the closure) and example
`join_product1_ref` (`gates`, `plants`, `read`), calling `join_rate1` for Eq. (97) and the running and
`masses::predict` for the top. Built and run through the scheduler on `/home/emoore/CIRISHolon/.claude/target-third`.
The read is made twice in order and the bytes compared.

## 6. What each outcome states, and what is owed beside it

- **P-MET / P-LOW / P-HIGH:** by Eq. (97)'s forms carried to the join's content under R-MIRROR, R-MSSM-G, R-CHI,
  R-HEAVY, R-W and R-HC, the reader's product puts the join's tan beta where the top meets / reads low / reads high
  under MASSES-1's rule; the difference is printed in tan beta and in the top.
- **B-ROBUST / B-SPLIT** (`8` alternatives): whether that outcome holds across the rulings.
- **Owed beside every outcome (campaign 136):** the rate at the join's `G` beyond the fit and beyond leading order;
  the mirror's and the slepton's own coefficients; the heavy vectors' and triplets' channels from their own diagrams;
  the collinear term's Higgs mass with `H_d`'s Yukawas (Eq. 82).

## 7. Prior art

Garbrecht, Glowna and Schwaller (arXiv:1303.5498) give the Standard Model rate with its "leading linear and logarithmic
dependencies of the flavour relaxation rate on the gauge and top-quark couplings ... such that the results ... can
readily be applied to extensions of the Standard Model"; this stake applies them so. Fong, Gonzalez-Garcia, Nardi and
Racker (arXiv:1009.0003): fermion and slepton asymmetries do not equilibrate in supersymmetric leptogenesis.
Bödeker and Schröder (arXiv:1902.07220): the singlet's equilibration at leading order. A supersymmetric or unified value
of the flavour coefficient was searched for and not found (`ONE_TAN_BETA_NOTE.md`, "Prior art and convergent findings").

misfits: M-SOLVED-THEN-PREDICTED, M-BAR-FROM-THE-READ, M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR, M-LOOP-BLIND, M-BARE-CHARGE

- **M-SOLVED-THEN-PREDICTED.** `m_c` and `[1.1663, 2.0290]` were solved before this stake; it reads a product against
  them. The forecasts are printed at the top.
- **M-BAR-FROM-THE-READ.** The bar is MASSES-1's rule and the measured top, on the record before this stake.
- **M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR.** Each plant states its failing number and acts on its gate's
  own observable. Line B can fire either branch (the draft's band line could not convict on the high side; review 2).
- **M-LOOP-BLIND.** By word only: "loop" is THIRD-JOIN-1's closed loop, read through `m_c`; no loop-class observable.
- **M-BARE-CHARGE.** By word only: "singlet" names the right-handed lepton's line; no charged pair is read.

## What the review changed

| # | finding | change |
|---|---|---|
| 1 | the closure's bracket excluded the forecast; no rule for no root or `Err` | `[0.05, 1.5]`; below or above the bracket named; `Err` fires P-NOT-READ; G-MONO added |
| 2 | line B could not convict on the high side | line B is robustness across eight alternatives; the band printed |
| 3 | `Gamma_1` was not JOIN-RATE-1's `F_y` | `F_y` is the tau Yukawa's parts of the exchanged masses; the bottom and tau S term moved to `F_susy` as JOIN-RATE-1 has it |
| 4 | R-CHI departed from the frozen definition; the loop's unit unread | the loop's supermultiplet unit cited; R-CHI states the supermultiplet's rate at the equal-rate point |
| 5 | the mirror's exchanged fermions, S multiplicity, gaugino channels, mass doubling | the mirror at `G_l` twice; S multiplicity `3`; R-MSSM-G doubles every asymptotic mass, which carries the gaugino channels at this order |
| 6 | the weight's moment; vectors in soft terms; `g*` | `w_m` (asymptotic-mass moment); vectors in `fe` only; `g*` with the vectors printed |
| 7 | the vertex term scaled with `G_R` | `V` held at the SM's couplings |
| 8 | R-HC's citation | the triplet's median mass with a solution, `8.13e15` GeV, below `M_U`: the channels are in `Gamma_3` |
| 9 | `X` unspecified for the interval | `X_B` defined; P governs at the edges |
| 10 | gates on the new code | G-SM-PIN and G-COUP on the decomposed form; G-REDUCE; G-END end to end; the `p = 0` value ruled |
| 11 | plant numbers | exact values written |
| 12 | wording | P-LOW's first clause stated on the coupling |

witness: `CIRISHolon.StraightLine.step5_no_change_no_matter`
