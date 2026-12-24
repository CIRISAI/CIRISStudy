# RUNNING1_STAKE: do the three gauge couplings meet inside the frame's epoch, at two loops?

Written and committed ALONE, before any two-loop code exists and before any two-loop number in this file has been run.
Arithmetic on the Standard Model and minimal supersymmetric running of `engine/crates/holon-unify` (`src/running.rs`); no claim about nature beyond the statements below.

## The statement

The frame measures the origin of matter at `1.25e16` to `1.85e16` GeV (`OBJECT.md`, "The frame's own walk: the measured result"; `holon_unify::units::EPOCH_GEV`). One-loop running (built, `tests/built.rs`) puts the supersymmetric `alpha_1 = alpha_2` crossing at `9.8e15` GeV for superpartners at 1 TeV, below that range. Two-loop terms, thresholds and the Yukawa terms move it. The run measures where `alpha_1 = alpha_2` falls and how far `alpha_3` is from them there.

## What I have seen before writing this (disclosure)

- The built one-loop numbers (`tests/built.rs`): Standard Model `37.72, 46.02, 44.83` at `1.35e16`; with superpartners at 1 TeV `25.69, 25.98, 25.58`; crossings `9.8e15, 1.45e16, 2.5e16` GeV.
- My own one-loop arithmetic, by hand, from the formulas below: with one common superpartner scale `m_S`, `M_U(one loop) = 9.8e15` GeV at 1 TeV and `7.1e15` GeV at 3 TeV (it falls as `m_S` rises); `1/alpha_3 - 1/alpha_1` at `M_U` is `-0.61` (1 TeV), changing by `-0.216` per e-fold of `m_S`.
- PDG review "Grand Unified Theories" (2024), which I fetched for the inputs: for superpartners near `M_Z` and no corrections it quotes `alpha_G^-1 ~ 24.3` and `M_G ~ 2e16` GeV (Eq. 93.6), the one-loop prediction `alpha_3(M_Z) = 0.117` (Eq. 93.9), a two-loop gauge shift `Delta_3^(2) = -0.82` (Eq. 93.10) that takes the prediction to `0.129`, and `alpha_3 ~ 0.126` for a degenerate 1 TeV spectrum with a lighter gluino. So I expect the two-loop `M_U` near `2e16` GeV for light superpartners, ABOVE the top of the range, and the question is how far `m_S = 3 TeV` and the Yukawa terms bring it down. I have not seen a two-loop `M_U` at `m_S = 3 TeV` nor any value of the `alpha_3` mismatch.
- Langacker and Polonsky (hep-ph/9210235) Table 5b: gauge-only two-loop MSSM prediction `alpha_s(M_Z) = 0.125` from `sin^2 theta_W = 0.2324`, `1/alpha = 127.9`, `m_S = M_Z`. Used as a reproduction target (a test), not as an input.

## Inputs fixed by rule, each with its source

**I1. Inputs at `M_Z` (MS-bar), PDG 2024** (review "Grand Unified Theories", Eqs. 93.4, 93.5; the QCD review for `alpha_s`; `M_Z` from `units.rs`):

| input | value | 1 sigma |
|---|---|---|
| `1/alpha_em(M_Z)` | 127.951 | 0.009 |
| `sin^2 theta_W(M_Z)` | 0.23122 | 0.00004 |
| `alpha_s(M_Z)` | 0.1179 | 0.0009 |
| `M_Z` | 91.1876 GeV | |

(`units.rs` carries 127.930 and 0.1180 from an earlier edition; the new constants are appended there with this source and the old ones are untouched.) `1/alpha_1 = (3/5) cos^2 theta_W / alpha_em`, `1/alpha_2 = sin^2 theta_W / alpha_em`, `1/alpha_3 = 1/alpha_s`. Resulting `1/alpha_i(M_Z) = 58.97, 29.58, 8.482` (arithmetic).

**I2. The two-loop gauge system.** `d(1/alpha_i)/d ln mu = -b_i/(2 pi) - (1/(8 pi^2)) sum_j b_ij alpha_j + (1/(32 pi^3)) sum_k c_ik y_k^2`, which is `dg_i/dt = g_i^3/(16 pi^2) [b_i + (1/(16 pi^2))(sum_j b_ij g_j^2 - sum_k c_ik y_k^2)]` rewritten for `1/alpha`. `k` runs over top, bottom, tau; `y_k` are the third-family Yukawa couplings in the normalisation `y_t = sqrt(2) m_t/v`.

| | `b_i` | `b_ij` | `c_ik` (columns t, b, tau) |
|---|---|---|---|
| Standard Model | `(41/10, -19/6, -7)` | `[[199/50, 27/10, 44/5],[9/10, 35/6, 12],[11/10, 9/2, -26]]` | `[[17/10, 1/2, 3/2],[3/2, 3/2, 1/2],[2, 2, 0]]` |
| MSSM | `(33/5, 1, -3)` | `[[199/25, 27/5, 88/5],[9/5, 25, 24],[11/5, 9, 14]]` | `[[26/5, 14/5, 18/5],[6, 6, 2],[4, 4, 0]]` |

Sources: MSSM `b_ij`, `c_ik`: Martin and Vaughn, Phys. Rev. D50, 2282, hep-ph/9311340, Eqs. 4.4 and 4.5 (fetched, read). Standard Model `b_ij`: Langacker and Polonsky Table 3 (decimals `3.98, 2.7, 8.8 / 0.9, 35/6, 12 / 1.1, 4.5, -26`, fetched, read) and the Machacek–Vaughn matrices they take; Standard Model `c_ik`: Buttazzo et al., arXiv:1307.3536 Appendix B Eqs. 96, 97 (fetched; the `g_1` and `g_2` Yukawa terms `17/10, 1/2, 3/2` and `3/2, 3/2, 1/2` read there; the `g_3` row `2, 2, 0` is the standard value, and the `-2 y_t^2` there is not displayed in the lines I read, so it is the one entry taken on trust from Machacek–Vaughn, Nucl. Phys. B236, 221).

**I3. Yukawa terms.** Third family only, one-loop Yukawa running, two-loop gauge terms:
- Standard Model stage (`M_Z` to `m_S`): `y_t` runs by `16 pi^2 dy_t/dt = y_t (9/2 y_t^2 - 8 g_3^2 - 9/4 g_2^2 - 17/20 g_1^2)` (Luo and Xiao, hep-ph/0207271, Eqs. 3–5, same coefficients); bottom and tau Yukawa terms in the gauge equations are dropped (`y_b^2, y_tau^2 <= 3e-4`). Start `y_t(M_Z) = 0.97`: `y_t(M_t) = 0.93587` (Buttazzo et al. Eq. at `M_t = 173.15`) run down one loop to `M_Z` gives `0.967`, rounded.
- At `m_S`: tree-level matching, `y_t = y_t^SM / sin beta`, `y_b = y_b^SM / cos beta`, `y_tau = y_tau^SM / cos beta` with `tan beta = 50`, `y_b^SM = 0.0164` (`m_b(M_Z) = 2.86` GeV), `y_tau^SM = 0.0100` (`m_tau = 1.7462` GeV), held constant over the Standard Model stage. NO `Delta_b` (bottom threshold) correction is applied: the approximation, stated. Reported beside: `tan beta = 45, 55`.
- MSSM stage: `16 pi^2 dy_t/dt = y_t (6 y_t^2 + y_b^2 - 16/3 g_3^2 - 3 g_2^2 - 13/15 g_1^2)`; `16 pi^2 dy_b/dt = y_b (y_t^2 + 6 y_b^2 + y_tau^2 - 16/3 g_3^2 - 3 g_2^2 - 7/15 g_1^2)`; `16 pi^2 dy_tau/dt = y_tau (3 y_b^2 + 4 y_tau^2 - 3 g_2^2 - 9/5 g_1^2)` (Martin–Vaughn Eqs. 4.11, 4.13, 4.15).

**I4. Superpartners.** One common scale `m_S` for every superpartner and the second Higgs doublet, a step at `m_S`: Standard Model coefficients below, MSSM above, couplings continuous in MS-bar before the conversion. Stake at `m_S = 3 TeV`; `1 TeV` and `10 TeV` are reported.

**I5. Scheme.** Standard Model stage in MS-bar; at `m_S` convert to DR-bar, `1/alpha_i^DR = 1/alpha_i^MS - C_i/(12 pi)`, `C = (0, 2, 3)` (adjoint Casimirs of U(1), SU(2), SU(3); Langacker and Polonsky Eqs. 13, 14, which also give the MS-bar value this reverses; PDG footnote 7). The MSSM stage and `M_U` are DR-bar.

**I6. The integrator.** Fourth-order Runge–Kutta in `ln mu`, fixed step `0.02` (the segment `M_Z` to `m_S` is split into equal steps so that `m_S` is a grid point); the step is halved and the result must not move `M_U` by more than 1 part in `1e4` and `1/alpha` by more than `1e-4`, or the run is not read. A non-finite value or a coupling at a pole is refused (`Refuse::NotFinite`).

**I7. Definitions.** `M_U` is the first scale above `M_Z` at which `1/alpha_1 = 1/alpha_2` (bracketed by sign change, refined by bisection on one RK4 step). `1/alpha_U` is their common value there. `D = 1/alpha_3(M_U) - 1/alpha_U` (signed; positive means `alpha_3` is the smaller coupling). If `1/alpha_1 - 1/alpha_2` does not change sign below `1e19` GeV the run reports NO-MEET.

## Deriving the band on `D` (from inputs, not from an answer)

Two sources, stated before the run:
1. The input uncertainty on `alpha_s`: `delta(1/alpha_3) = 0.0009 / 0.1179^2 = 0.0647` per sigma, carried to `M_U` unchanged to the precision needed (the strong coupling enters `D` additively). Three sigma: `0.194`. (The `sin^2 theta_W` and `alpha_em` errors move `1/alpha_1 - 1/alpha_2` by `127.951 x 0.00004 = 0.005` and `0.002`: below `0.01`, dropped.)
2. The threshold spread: across `m_S` the one-loop `D(1/alpha_3 - 1/alpha_1)` at `M_U` moves by `(1/(2 pi)) [ (b_3-b_1)^MSSM (b_1-b_2)^SM/(b_1-b_2)^MSSM - (b_3-b_1)^SM ] = -1.357/(2 pi) = -0.216` per e-fold of `m_S`, independent of the inputs (derivation: hold `1/alpha_1 = 1/alpha_2`, differentiate in `ln m_S`). From 1 to 10 TeV, `0.216 x ln 10 = 0.497`.

Band: `|D| <= 0.194 + 0.497 = 0.69`. In words: `alpha_3` meets the other two if it is within what the measured `alpha_s` and the unknown superpartner scale between 1 and 10 TeV allow. At `1/alpha_U` near 24 this is `2.8 %` of the inverse coupling.

## Statements, regions, one verdict per outcome

`R1` at the primary inputs (`m_S = 3 TeV`, `tan beta = 50`, I1–I7). Exactly one of five:
- **MET:** `M_U` in `[1.25e16, 1.85e16]` GeV (cell edges) AND `|D| <= 0.69`.
- **MISS-SCALE-LOW:** `M_U < 1.25e16` GeV (whatever `D`).
- **MISS-SCALE-HIGH:** `M_U > 1.85e16` GeV (whatever `D`).
- **MISS-MISMATCH:** `M_U` in `[1.25e16, 1.85e16]` and `|D| > 0.69`.
- **NO-MEET:** `alpha_1 = alpha_2` is not reached below `1e19` GeV.

Whatever the verdict, `M_U`, `1/alpha_U`, `D` (and `D` as a fraction of `1/alpha_U`) and the proton lifetime at `M_U` from `holon_unify::proton::lifetime_years(M_U, 1/alpha_U, 1.0)` are reported as numbers, for `m_S = 1, 3, 10 TeV`, and `tan beta = 45, 55` at `3 TeV`.

**R1w (the reader's range).** The same at `tan beta = 45` and `55`, `m_S = 3 TeV`: reported only, each against the same five outcomes. No separate verdict.

## Plants (all must hold or the run is not read)

- **P-SM:** the Standard Model alone, two loops, top Yukawa term, MS-bar, no thresholds. All three: (a) `1/alpha_1 = 1/alpha_2` at a scale below `1.25e16` GeV (one-loop value `1.0e13`); (b) the spread `max - min` of the three `1/alpha_i` at `1.35e16` GeV exceeds `6` (one-loop value `8.3`); (c) `|D| > 0.69` at its own `alpha_1 = alpha_2` scale (one-loop value `5.6`). Plant fails, run not read, otherwise.
- **P-swap:** `b_1` and `b_2` exchanged (one-loop vector only, both stages; `b_ij`, `c_ik` untouched). The one-loop gap `1/alpha_1 - 1/alpha_2 = 29.4` then widens with scale in both stages (`b_1 - b_2 < 0` for the Standard Model, `-7.27`, and the MSSM, `-5.6`), so `alpha_1 = alpha_2` is not reached and the run must report NO-MEET, which is outside the range. If a crossing does appear it must lie outside `[1.25e16, 1.85e16]`, else the plant fails.
- **P-top:** the top-Yukawa term in the gauge equations halved (`c_i,top -> c_i,top / 2`, both stages; the Yukawa running itself and the bottom and tau terms untouched), compared at the fixed scale `1.35e16` GeV, `m_S = 3 TeV`. `1/alpha_3` must fall, by an amount in `[0.02, 0.07]`. Derivation: the term adds `(1/(32 pi^3)) c_3,top y_t^2` per e-fold; `c_3t = 4` over about 28 e-folds of MSSM running and `2` over 3.5 of Standard Model, with `y_t^2` between `0.36` (its value near the high scale) and `1.0` (low scale): the full term is `0.047` to `0.12`, half of it `0.023` to `0.06`; the interval `[0.02, 0.07]` is that with its edges loosened by the one-loop Yukawa approximation. The plant also reports the shift of `M_U` (no stake).

Secondary row, not a plant and not staked: the same run with the DR-bar conversion switched off, reported as numbers (`M_U`, `D`).

## Reproduction of published two-loop numbers (tests)

- Martin–Vaughn Eqs. 4.4–4.5 coefficients and the Langacker–Polonsky Table 3 decimals are checked entry by entry.
- **T-PDG:** gauge-only two-loop MSSM from `M_Z` (`m_S = M_Z`, no Yukawa, no DR conversion), PDG 2024 `alpha_em`, `sin^2 theta_W`: the prediction of `alpha_s(M_Z)` from exact `alpha_1 = alpha_2 = alpha_3` lies in `[0.127, 0.131]` (PDG 2024 Eqs. 93.9, 93.10: `0.117` at one loop, `0.129` with `Delta_3^(2) = -0.82`), and the one-loop-only prediction in `[0.116, 0.118]`.
- **T-LP:** the same gauge-only two-loop, inputs `sin^2 theta_W = 0.2324`, `1/alpha = 127.9`: `alpha_s(M_Z)` in `[0.123, 0.127]` (Langacker and Polonsky Table 5b, `0.125`, two loops; `0.113` one loop, tested in `[0.111, 0.115]`).
- Additivity: the integrator run from `M_Z` to `mu` equals the integrator from `M_Z` to `mu'` then `mu'` to `mu`, to `1e-6`; one-loop-only mode of the new integrator equals `run_one_loop` to `1e-6`.

## Outcomes in plain words

- MET: with the measured inputs, superpartners at 3 TeV and the top, bottom and tau Yukawa terms, the Standard Model's three couplings meet at the frame's origin of matter, within what `alpha_s` and the superpartner scale leave open.
- MISS-SCALE-LOW / HIGH: they meet, but at a scale that many times below / above the frame's epoch; the number is reported.
- MISS-MISMATCH: the electroweak pair meets inside the epoch and the strong coupling is off the meeting point by more than the inputs allow; the mismatch is reported as a number and is what a high-scale threshold would have to supply.
- NO-MEET: no scale at which the pair meets.

## Order of work

1. This stake, alone. 2. Failing tests in `engine/crates/holon-unify/tests/running.rs`. 3. `src/running.rs` (two-loop integrator, thresholds, `unification_scale`, `mismatch_at`, and the example that prints the table through a test); constants appended to `src/units.rs` with sources. 4. Runs through the scheduler only. 5. `conformance/unify/RUNNING1_RESULTS.md`, pushed once.
