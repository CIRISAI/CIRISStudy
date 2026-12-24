# JOIN-RATE-1: the join's reader rate, its half and its couplings

**FROZEN 2026-12-13 by the lead, after one adversarial review.** The draft as reviewed is `1d88086d` and the revision
frozen here is `8c45c94a`. The review is `join_rate1_prefreeze/REVIEW.md` and the lead's ruling on its 18 findings is
`join_rate1_prefreeze/REVIEW_RESPONSE.md`. Every finding is accepted and applied in one pass ("What the review changed",
at the end). No code for this stake exists, and no value of `F_half`, `F_coup` or `X` has been computed for it beyond
what "Seen when this was written" quotes. Campaign 136, with 130 and 38. Records will be `conformance/unify/join_rate1_runs/`.

## Seen when this was written

**Two items the lead's brief asks to be stated word for word.**

- The survey `conformance/kernel_spike/SURVEY_SUSY_COEFFICIENT.md` (branch `kernel/final-spike`, `c1909170`).
- The pilot, in the brief's words (its "the thresholds above" refers to the thresholds of the brief, which are section
  3's here): "the lead's pilot arithmetic of this hour, off the record: Eq. (97) at `g2 = 0.734`, `g1^2 = (3/5) 0.734^2`
  and `h_t^2 = 0.30` gives about `7.8e-3`, about `1.6` times `4.83e-3`, so that with a half the content factor a cell
  of one needs is about `1.65`, and without it about `0.83`. The thresholds above are the record's (`1`, `3`, the
  located `m_a`); none was placed from the pilot."

**The drafter's arithmetic, done in drafting.** It uses the paper's printed coefficients and the pilot's couplings, and
every item counts zero.

- **The survey's reading of Eq. (21).** With the not-tau Yukawa at zero, the off-diagonal element of `q_l` relaxes at
  `(gamma / 2) h_tau^2` and the `q_R` term does not reach it. That reading makes H-HALF the forecast of line H.
- **Eq. (97)'s `g1^2` coefficients.** `4.74e-3` is the sum of the paper's components: fit (60) at `G = 2 g1^2` for the
  exchange of `R` gives `7.44e-3` and `-1.662e-3 ln 2`, and the vertex (80) gives `-1.544e-3`. The sum is `4.744e-3`.
- **The logarithmic coefficient.** The same sum gives `1.662e-3` for the coefficient Eq. (97) prints as `1.67e-3`.
- **The join's `G` at the pilot's couplings.** For the exchange of `l`, `G = (3/2) g2^2 + (1/2) g1^2` is about `0.97`;
  for the exchange of `R`, `G = 2 g1^2` is about `0.65`. Both lie above the fit's upper edge `0.6`.
- **G-ENG-N's relative window** (section 2): with the start `x0 = 0.1`, `M = 0.3` and `kappa = 7.765403e-2`, the
  largest `n` at which the true off-diagonal is at least `2^10` times the absolute bound is `270` (arith). The
  instrument prints the exact `n`.

The pilot's couplings are not the couplings this stake rules (section 3). The pilot used `1/alpha = 23.297`, the record's
meeting with the partners at `M_Z`, and `h_t^2 = 0.30`. The stake rules the join's own staked point, and the lead kept it.

**What the review saw, word for word from the lead's response.** "Its arithmetic was at the paper's own points only:
Eq. (104) and Eq. (105) as printed (with `17/54`, read as an equation for `h_t^2`), from Appendix A's inputs.
`gamma^fl / T = 5.1933e-3` at `T = 1e7` GeV and `4.8322e-3` at `T = 1e13` GeV at `mu = 2 pi T`; with `17/90` the value at
`1e7` is `5.2081e-3`; with `mu = T` it is `5.2793e-3`; `h_t(1e9) = 0.6005797` and `h_t(1e12) = 0.5265134` against
Table 1's `0.600` and `0.526`; `g1, g2, g3 = 0.3939, 0.5769, 0.6886` and `0.41355, 0.5520, 0.6062`. Nothing was
evaluated at the join's couplings."

**What the review found right.** Line H's identification and algebra: `c` is the paper's reduced rate with no `1/2`
absorbed; the off-diagonal equation, its `+ h.c.`, its sign and its doubling; no other factor of two; so H-HALF is the
reading the paper's text gives (`REVIEW.md`, "Checked and right"). Also the transcription of Eq. (97), the components of
its `g1^2` coefficients, and the record's numbers at the lines cited.

## 0. The spine and the record, read first

- **The spine.** `CIRISHolon.StraightLine.step5_no_change_no_matter` (`lean/CIRISHolon/StraightLine.lean`, step 5)
  proves two things. A read that keeps the count and does not change from frame to frame leaves the matter and
  antimatter sectors with the same count at every frame. With changing reads, the two sectors are the same walk with
  the reads one frame apart.
  - The theorem's hypotheses are about the read: it keeps the count, it keeps the empty state, and the two sectors'
    reads are shifted by one frame.
  - This stake constructs none of these hypotheses. It reads the strength of the read that the theorem's second clause
    takes as given: the reader's rate `kappa`, the damping of the tau's flavour coherence.
- **The reader, as the record has it.** `conformance/omega/FRAME_JOIN1_STAKE.md` R1 (line 22): every quantity that
  depends on the particle content is taken at its supersymmetric value. R3 (line 44): `kappa(M) = Gamma_tau / (H z) =
  c y_tau^2 M_Pl / (h M)`, with `c = 4.83e-3`, "the Standard Model coefficient; the supersymmetric coefficient is not
  retrieved and is expected to be larger by 1 to 3". So `Gamma_tau = c y^2 T`.
- **Where the reader's convention comes from.** The operator is older than R3's coefficient.
  - `conformance/baryo/t5/lepto.py` (lines 3 to 13), the vendored model that `holon-baryo/src/two_sector.rs` cites, writes
    `dN/dz = ... - kappa [I_tau, [I_tau, N]]` with "`kappa = Im(Lambda_tau)/(H z)`, constant in z (`Im Lambda_tau ~ 8e-3
    f_tau^2 T`); `[I,[I,N]] = offdiag(N)`".
  - It takes the term from Blanchet, Di Bari and Raffelt (hep-ph/0611337) and from Blanchet, Di Bari, Jones and Marzola
    (arXiv:1112.4528, Eqs. 52 to 55). In that convention the off-diagonal damps at `Im Lambda_tau`.
  - FRAME-JOIN-1 R3 kept the operator and put the paper's reduced rate `gamma^fl` in the place of `Im Lambda_tau`,
    calling it `Gamma_tau`. Line H therefore reads that substitution.
  - The reader is the second literature's object: the operator of Blanchet, Di Bari and Raffelt, carrying the
    coefficient of Garbrecht, Glowna and Schwaller.
  - Printed beside, deciding nothing: the two literatures' off-diagonal coefficients in units of the record's `c`. They
    are `8e-3 / 4.83e-3` (the convention of `lepto.py`) and `(4.83e-3 / 2) / 4.83e-3` (the off-diagonal of Eq. 21 at
    `h_o = 0`), the review's figures `8e-3` and `(4.83e-3)/2`.
- **What the reader does in the walk.** `conformance/omega/READ1_STAKE.md` row R5 (line 74): "the off-diagonal of the
  flavour density matrix times `exp(-kappa h_tick)`, trace kept (Lindblad `-kappa [I_tau, [I_tau, N]]`)".
  - The engine implements it in `holon-baryo/src/two_sector.rs` (lines 12, 21, 31, 123), in `walk.rs` (line 230, the
    `rop` closure, pinned by its declaration), and in the sector Jacobian `holon-baryo/src/lib.rs` (lines 579 to 581).
  - Lane W's referee carries the same read as `Ts::read_y`, kind 0 (`holon-kernel-ref/src/two_sector.rs` on
    `unify/third-join1`). Its kernel is `488faa8a` (`kernel/lane-w`, `SPEC_S1X_AMEND8.md`).
  - The read multiplies the tau-basis off-diagonal `c = 0.5 s2 (y0 - y1) + c2 y2` by `e = exp(-kappa w)` along the
    vector `(s2, -s2, c2)`, and keeps the trace and the tau-basis diagonal.
- **The record this stake divides.** `conformance/unify/THIRD_JOIN1_AMEND_RESULTS.md` lines 17 to 21: at tan beta
  `49.26` and the reader's coupling `y_H = 1/sqrt 3`, the closed loop lands on the measured horizon at these points.

  | cell `a` | coefficient `m_a`, in units of `4.83e-3` |
  |---|---|
  | `1.26919 +- 2.41e-4` | `1` |
  | `1.23667` | `1.03155 +- 2.15e-4` |
  | `1.08333` | `1.21224 +- 2.63e-4` |
  | `1` | `1.34026 +- 2.98e-4` |
  | `0.9559` | `1.41992 +- 3.21e-4` |

  The instrument (`engine/kernel/third_join1.mjs` line 54) puts `m` on `c y^2` alone, which its gate G-MY reads. So
  `m_a` is the effective coefficient at `y = y_H`.

This stake proves no part of the spine and reads no spine theorem's conclusion.

## 1. The question

The paper's rate is leading order in the tau's Yukawa: "contributions that are at least of order `h^2`" (page 7), with
propagators resummed by gauge and top loops only. At `y_H = 0.577` the rate is not linear in `y^2`, so the factors
below are ratios defined at `y = y_H`. They are definitions at that point, not a factorisation.

```
m_1 = F_half F_coup F_y F_susy F_U = 1.34026,  at y = y_H, the cell of one, the located T*_1
```

| factor | definition, at `y = y_H` | here |
|---|---|---|
| `F_half` | the paper's off-diagonal damping, Eq. (21), over the record's reader `kappa`, at equal `c y^2` | read (line H) |
| `F_coup` | Eq. (97), the Standard Model's diagrams at leading order in `h`, at the join's couplings held flat, over `4.83e-3` | read (line C) |
| `F_y` | the same diagrams with the tau Yukawa's own terms beyond leading order (the tau loop in the Higgs self-energy, the Yukawa parts of the `l` and `R` widths that regulate the t-channel exchange) over the leading-order rate, at the same couplings | owed |
| `F_susy` | the rate with the join's own Higgs `H_d` and the MSSM's fields over the rate with the Standard Model's diagrams (with `F_y`'s terms), at the join's couplings. Inside it: the top terms taken out (Eq. 43's `1.32e-3 h_t^2`, and the `4 h_t^2` and `8 lambda` of Eq. 82 in the collinear term's Higgs mass), `3 y_b^2 + y_tau^2` put in, the higgsinos, sleptons and gauginos, the F-term quartics, and the supermultiplet susceptibility | owed |
| `F_U` | the rate in the unified theory's plasma at `T*` over the MSSM's rate at the join's couplings held flat. Inside it: the heavy vectors, the multiplets that hold `l` and `R` with quarks, and the colour-triplet Higgs states, whose flavour-blind gauge channels add t-channel exchanges | owed |

The stake reads `F_half` and `F_coup`, and states the product the three owed factors are asked for:

```
X_1 = 1.34026 / (F_half F_coup) = F_y F_susy F_U  (asked)
```

**The primary row is a regime:** the Standard Model's diagrams at the unified coupling held flat. It is not the join's
plasma.

The source is B. Garbrecht, F. Glowna and P. Schwaller, "Scattering Rates For Leptogenesis: Damping of Lepton Flavour
Coherence and Production of Singlet Neutrinos", arXiv:1303.5498, Nucl. Phys. B 877 (2013) 1. Equation and page numbers
are the arXiv PDF's (v1, 43 pages). Every equation is opened again at the PDF before the instrument transcribes it.

## 2. Line H, the half

**Eq. (21), as the paper prints it.** Section 2.4, "Flavour Equilibration Rate", page 10:

```
  - d q_l / dt = Gamma^fl_l = (gamma^{fl delta l} / 2) (h^dagger h q_l + h.c.) + (gamma^{fl delta R} / 2) (h^dagger q_R h + h.c.)   (21)
```

The same equation, rearranged: `dq_l/dt = -(gamma^{fl delta l}/2)(h^dagger h q_l + h.c.) - (gamma^{fl delta R}/2)(h^dagger q_R h
+ h.c.)`.

The text after it reads: "where we have defined the reduced scattering rates `gamma^{fl delta l,R}`. Due to lepton number
conservation of the interactions mediated by `h` in combination with flavour-blind gauge interactions, we expect that
`gamma^{fl delta l} = -gamma^{fl delta R}`, what we explicitly verify in the calculations."

The record's `c` is the paper's `gamma^{fl delta l} / T`. Eq. (97) opens with `gamma^fl = gamma^{fl(phi) delta l} +
gamma^{fl(l) delta l} + gamma^{fl(R) delta l} + gamma^fl_vertex` (page 31), and the abstract's `4.83e-3 T at T = 1e13 GeV`
is that `gamma^fl`.

**The object: the difference of the two sectors.** The comparison is on `N_l - N_lbar` against `q_l`.
- The paper's `q_l` is `delta n^+_l - delta n^-_l`. Eq. (21) holds for it in the paper's regime `delta n^+ = -delta n^-`:
  "Fast gauge interactions ensure that `delta n^+ = -delta n^-` such that `Gamma^fl_lab` can be obtained from the
  collision term according to Eq. (17), otherwise the collision terms for particles and anti-particles would have to be
  evaluated separately" (page 10). The paper gives no rate for one sector alone.
- The walk carries one matrix per sector, `N_s - N^eq` (`two_sector.rs` line 21). The engine's read is the same linear
  map on each sector, so `N_l - N_lbar` has the same off-diagonal damping as each. That difference is the single
  matrix of the vendored model (`two_sector.rs` lines 9 to 21, `lepto.py` line 8).
- The normalisation of `q` (Eq. 19) drops out of a rate. The conversion `kappa = Gamma / (H z)` (R3) is the same on
  both sides and drops out at equal `c y^2`.

**The two-flavour system.**
- Take `h = diag(h_tau, h_o)` in the tau basis, `gamma = gamma^{fl delta l}` and `gamma^{fl delta R} = -gamma`. The
  off-diagonal element `x = (q_l)_{tau o}` obeys

  ```
  dx/dt = -(gamma / 2) (h_tau^2 + h_o^2) x + gamma h_tau h_o (q_R)_{tau o}
  ```

  because `h^dagger q_R h` is hermitian for hermitian `q_R`, so its `+ h.c.` doubles it.
- **`q_R` is held at zero in both rows.** The paper gives `Gamma^fl_R` only as the left side of Eq. (16b),
  `dq_R/dt = -Gamma^fl_R`, with no form for it. The one relation it states between the two rates is Eq. (92), in the
  estimate of the collinear processes: "`gamma^fl = (1/2) gamma^fl_R`, where the factor `1/2` is due to the multiplicity
  of left-handed leptons and Higgs bosons" (page 30). It is quoted here and used nowhere.
- **The primary: `h_o = 0`.** The `q_R` term carries `h_tau h_o` and is zero, so the hold changes nothing. `x` relaxes
  at `r_paper = (gamma / 2) h_tau^2`. A start with only `x` nonzero keeps the diagonal of `q_l` at zero.
- **The printed secondary: `h_o = h_tau (m_mu / m_tau)`.** In the two-flavour walk the not-tau flavour is the
  combination of `e` and `mu` orthogonal to the tau, and `h^dagger h` on it is bounded by `h_mu^2`.
  - The masses are PDG 2024's `105.6583755` MeV and `1776.86` MeV, opened at the PDG lepton listings before the read.
  - The secondary prints `(gamma / 2)(h_tau^2 + h_o^2)` against `(gamma / 2) h_tau^2`.
  - It also prints the coefficient of the held feedback, `gamma h_tau h_o` over `(gamma / 2) h_tau^2`, which is
    `2 m_mu / m_tau`. That is the size, relative to the rate, of the one term the paper's text does not fix.
- **The record's reader** damps the same element at `r_eng = c y^2 T` (in `z`: `kappa`).

**`F_half`** is the ratio of two named closed forms, at `gamma / T = c` and `h_tau = y`:

```
F_half = r_paper / r_eng = ((c / 2)(y^2 + h_o^2)) / (c y^2),   h_o = 0 in the primary
```

**Line H reads a transcription.** `F_half` is set by the transcription of Eq. (21) and of R3. Its identification rests
on the quoted text, which the review checked ("Seen when this was written"). The gates and plants below test the code
that carries the two forms: the integrator that carries Eq. (21), and the engine's read that carries `kappa`.

**Gates of line H.** A red gate means line H takes no read and line C is NOT-READ. Throughout, `u = 2^-53`.

| gate | what it reads | green when |
|---|---|---|
| G-INT | Eq. (21)'s off-diagonal equation integrated by classical fourth-order Runge-Kutta, `q_l` a real symmetric 2 by 2 matrix and `q_R` held at zero, at `gamma h_tau^2 = 1`, `h_o = 0`, from `x(0) = 1` with every other entry zero. `1024` steps of `delta = 1/64` (`r delta <= 1/64`); the rate fitted as `-ln(x(t_end)) / t_end` | the fitted rate equals the closed form `(gamma / 2)(h_tau^2 + h_o^2)` to relative `1e-9`. Derivation: the scheme's growth factor per step differs from `exp(-z)` by `z^5 / 120` relatively, so the rate's relative error is `z^4 / 120 <= (1/64)^4 / 120 = 4.97e-10`; `1e-9` is that bound doubled to hold the rounding of 1024 steps, `1024 x 8 x 2^-53 = 9.1e-13`. The same run at `h_o = h_tau m_mu / m_tau` prints the secondary |
| G-ENG-T | the instrument's transcription `read0(y, s2, c2, e)` of `Ts::read_y` kind 0, in its operation order | bit for bit equal to every `(before, e, after)` record that `Ts.reads` logs over one full walk at `p = 0.5`, `kappa = 7.765403e-2` (the located point's, `LOCM.txt` line 32), on the ladder's `n_M = 32` table at `K = 2.8647238` |
| G-ENG-N | `read0` applied `n` times with `w = 1` at `p = 0.5` (`s2 = 1`, `c2 = 0`), `kappa = 7.765403e-2`, for `n = 1` to `1024`, from `(A, B, X) = (0.3, 0.1, 0.2)`: tau-basis off-diagonal `x0 = 0.5 (A - B) = 0.1`, tau-basis diagonal `(A + B)/2 + X = 0.4`, trace `0.4` | (a) **absolute, every `n`:** `|x_n - x0 exp(-kappa n)| <= A_n = 8 n u M + 3 n u |x0| exp(-kappa n)`, and the tau-basis diagonal and the trace each move by at most `8 n u M`, where `M = 0.3`, the largest `|y_j|` over every stored state of the run (the read moves `A` and `B` toward each other and leaves `X`, so no entry passes its start's largest); (b) **relative, over `n <= n_rel`:** `|x_n / (x0 exp(-kappa n)) - 1| <= 2^-10 + 3 n u`, where `n_rel` is the largest `n` with `x0 exp(-kappa n) >= 2^10 x 8 n u M`. The instrument prints `n_rel` |
| G-ENG-K | lane W's certified kernel `488faa8a`, through the walk G-ENG-T reads | the kernel's `OUT` records equal the kernel-mode referee's bit for bit, as THIRD-JOIN-1's G-KREF reads them |

**Derivation of G-ENG-N's bound.** The off-diagonal is not stored; each read computes it from entries of the start's
size, so its rounding is absolute.
- At `p = 0.5` one read computes `c = 0.5 (y0 - y1)`. The `0.5 x 1` and the `c2 y2 = 0` are exact, and the subtraction
  is one rounding.
- It then computes `f = (e - 1) c`, two roundings plus `e`'s own (one library call, within `2u` of `exp(-kappa)`). It
  stores `y0 + f` and `y1 - f`, two roundings, each within `u M` absolute because the stored values lie within `M`.
- That makes eight rounded operations per read, each adding at most `u M` to `x = 0.5 (y0 - y1)`. Summed over `n`
  reads with no credit for the damping of earlier errors, the absolute error is at most `8 n u M`.
- The comparison's `exp(-kappa n)` against the engine's `n` products of the rounded `e` adds a relative `2 n u`, and the
  reference's own rounding adds `u`. Together these give `3 n u |x0| exp(-kappa n)`.
- The diagonal and the trace change only by the two stores per read: at most `2 u M` per read, within `8 n u M`.
- (b) keeps the relative comparison only where the true off-diagonal stays at least `2^10` times the absolute bound.
  There (a) implies a relative error at most `2^-10 + 3 n u`, so (b) adds no new tolerance; it prints the window in
  which the rate is read as a ratio.

**Plants of line H.** Each is nonzero in the sector the plant acts on, and its gate fails if the plant passes.

| plant | fault | gate | failing number |
|---|---|---|---|
| P-INT-HALF | the integrator's factor `1/2` removed from Eq. (21)'s first term | G-INT | the fitted rate is `2` times the closed form, off by relative `1.0`, against `1e-9` |
| P-ENG-KAP2 | `read0` with `kappa / 2` | G-ENG-N | at `n = 10`, `x_n = x0 exp(-kappa n / 2) = 0.0678` against `x0 exp(-kappa n) = 0.0460`, off by `0.022`, against `A_10 = 2.7e-15` |
| P-ENG-T | the transcription's `c` with `(y0 + y1)` in place of `(y0 - y1)` | G-ENG-T | the first record with `y0 != -y1` differs in its `after` bits |
| P-ENG-K | the kernel's last `OUT` word replaced by its next `f64` in the comparison | G-ENG-K | one word differs |

**Branches of line H.** `F_half` is computed from the two closed forms in at most eight rounded operations, each
within `u` relative, so `tol_H = 8 u = 2^-50`. Exactly one branch fires once the gates are green, because `tol_H` is far
below the gaps between `1`, `1/2` and every other factor printed:

| branch | condition |
|---|---|
| H-NOT-READ | a gate of line H red |
| H-FULL | `|F_half - 1| <= tol_H` |
| H-HALF | `|F_half - 1/2| <= tol_H` |
| H-OTHER | neither, printed with `F_half` to 17 figures and its nearest `p / q`, `q <= 8` |

The forecast is H-HALF, from the survey's reading quoted at the top.

## 3. Line C, the couplings

**The object.** It is Eq. (97) over `T`, unchanged, as a function of `(g1, g2, h_t)` with `g1` in the Standard Model's
normalisation. Section 6.1, page 31, verbatim in form:

```
gamma^fl / T = 1.32e-3 h_t^2 + 3.72e-3 G + 8.31e-4 G log(G^-1) + 4.74e-3 g1^2 + 1.67e-3 g1^2 log(g1^-2) + 1.7e-3 G,
G = (1/2)(3 g2^2 + g1^2)                                                                                           (97)
```

- The paper's text says: "From Section 3.3 we have used the numerical fit (60)".
- The logarithms are natural. The base comes from where they arise: `log(beta k*)` from `integral dk / k` in Eq. (52b),
  and `log(G / G' beta^2 k*^2)` in Eq. (57). Both are natural.
- Line C keeps the order of the paper: leading order in `h`, the Standard Model's diagrams. Its value does not depend
  on `y`.

**The definition.** At `y = y_H`, whose value it does not depend on:

```
F_coup = (gamma^fl / T)(the join's couplings) / 4.83e-3
```

The denominator is the record's string `4.83e-3` (`FRAME_JOIN1_STAKE.md` line 44).

**Ruled, each with the record's file and line.** The join's regime is THIRD-JOIN-1's staked point: partners at `1000`
GeV, the unified coupling `y_H`, and tan beta from the tau.

| quantity | the value used | record |
|---|---|---|
| `1/alpha_U` | `25.179` | `RUNNING1_RESULTS.md` line 17, the row of partners at `1 TeV`. That table is the record's at tan beta `50` (line 21); the stake's regime is tan beta `49.26`, and the row is used as the record has it |
| `M_U` | `1.4938e16` GeV | the same line |
| `g2` | `g_U = sqrt(4 pi / 25.179)` | from `1/alpha_U` |
| `g1` | `sqrt(3/5) g_U`, the Standard Model normalisation Eq. (97) uses (Appendix A: `alpha_1 = (5/3) g1^2 / (4 pi)`; caption of Fig. 11) | from `1/alpha_U` |
| `h_t` at `M_U` | `y_H = 0.5773502691896258` | `THIRD_JOIN1_STAKE.md` line 58 (`y_H`) and line 43 (`[y; 3]` at `M_U`, `solve_yu`); `SPECTRUM1_STAKE.md` line 7 (`y_t = y_b = y_tau = y_U` at `M_U`) |
| `T*_a` at each located point | `M_Pl / sqrt(h n')`, `M_Pl = 1.220890e19`, `h = 1.66 sqrt(228.75)` (`third_join1.mjs` lines 26 and 29), with `n'` the last evaluated point of each point's final bracket | `a = 1`: `n' = 3.251073e4` at `m = 1.340352744` (`LOCM.txt` line 32); `a = 0.9559`: `3.250585e4` at `1.419824787` (line 61); `a = 1.08333`: `3.250433e4` at `1.212158874` (line 90); `a = 1.23667`: `3.251013e4` at `1.031618502` (line 119); `a = 1.26919`, `m = 1`: `3.251087e4` at `a = 1.26928298` (`LOCATE.txt` line 27) |
| the three `T*` of THIRD-JOIN-1's line J | `1.77904e16`, `1.60671e16`, `1.38755e16` GeV, from runs at the coefficient `1`; printed in the secondary row only, each labelled with its coefficient | `THIRD_JOIN1_RESULTS.md` lines 30 to 32 |
| the renormalisation scale | `mu = 2 pi T*`, as the paper has it (caption of Fig. 9: "renormalised at the scale `2 pi T`") | |
| the scale band | `mu = pi T*` and `mu = 4 pi T*`, a factor-two band each side of the paper's `2 pi T` | a ruling (below) |

**The content above `M_U`.** Every `mu` of the band lies above `M_U`. At the lowest `T*` used, about `1.35e16` GeV, the
band's lowest scale `pi T*` is about `4.2e16` GeV, above `1.4938e16`.
- **The primary row** holds the unified coupling flat above `M_U`. In it `g1`, `g2` and `h_t` are the table's values at
  every `mu`, so `F_coup` is the same at every `T*`, and its own scale band is zero by construction.
- **The labelled secondary row** continues the MSSM's one-loop running above `M_U`.
  - It starts at `M_U` from `1/alpha_i = 25.179` for `i = 1, 2, 3` (unified normalisation) and `y_t = y_b = y_tau = y_H`.
  - The gauge couplings run by the record's `running::run_one_loop` with `running::MSSM` (`holon-unify/src/running.rs`
    lines 16 and 25; `b = (33/5, 1, -3)`).
  - The Yukawas run by the one-loop part of `masses::yuk_beta_parts` (`holon-unify/src/masses.rs` line 60; Martin and
    Vaughn, as `RUNNING1_RESULTS.md` line 62 records).
  - The integration is classical fourth-order Runge-Kutta in `ln mu`, 4096 steps from `M_U` to `mu`.
  - The row is printed at each located `T*_a` and at the three `T*` of line J, each at `mu = pi T*`, `2 pi T*` and
    `4 pi T*`.
- Neither row is the plasma at `T*`. The unified theory's states above `M_U` are `F_U`'s (section 1).

**The regime of line C.** It evaluates a leading-order result past the condition under which the paper derives it.
- The paper: "the result should only be valid when `|p| >> sqrt(G) T`" (page 17).
- At the join's `G` (about `1`; printed), `sqrt(G) T` is about `T`, the typical `|p|`. The splits `sqrt(G) T << |k| <<
  |p|` (Eqs. 50 to 57) that define the `G` and `G log G` terms have no separation of scales there.
- Every branch of line C states its outcome "by the paper's leading-order formula carried to the join's couplings".

**The band `e_C`.** Each term is derived from what the paper prints. Each choice of form is a ruling, named.

- **`d58`, (58) against (60).**
  - Eq. (60): `gamma^{fl(R,l) delta l} = 3.72e-3 G T - 8.31e-4 G T log G`, "valid for a range of G between `G = 0.01` and
    `G = 0.6`" (page 20).
  - `G = (3/2) g2^2 + (1/2) g1^2` for the exchange of `l`, and `G = 2 g1^2` for the exchange of `R` (text after Eq. 58).
    The instrument prints both at the join.
  - Eq. (58), the semi-analytic form (page 19): `4.40e-3 G T - 9.33e-4 G T log G`. It is a closed form at every `G`.
    Line C uses it beside the fit:

    ```
    gamma58 / T = gamma^fl / T + sum over G in {G_l, G_R = 2 g1^2} of [ (4.40e-3 - 3.72e-3) G - (9.33e-4 - 8.31e-4) G log G ]
    ```

  - `d58 = |gamma58 - gamma^fl| / gamma^fl` at the row's couplings. The paper names this difference as an indication of
    higher orders, "we would estimate it as 15%" (page 32), at the Standard Model's `G`.
- **`dNLO`, the next order, from the paper's own sentence and scaling.**
  - The paper, pages 19 to 20, after Eq. (59): "The independence of the result (39) on `G` and `k*` is valid up to order
    `G log G`. The next-to leading expressions are of order `G^2 log G`, such that for values of `G ~ 0.3`, one should
    expect to yield an accuracy of about 20%".
  - The next order is one power of `G` beyond the leading terms (`G^2 log G` against `G log G`), so its relative size
    scales as `G`. Carried from the paper's point to the join's `G_l`, the larger of the two exchanges:

    ```
    dNLO = 0.20 x (G_l / 0.3)
    ```

  - It is applied to the whole rate. The paper calls the rate "largely dominated by the terms linear in `G`, which in
    turn receive their dominant contribution from the t-channel fermion exchange" (page 31).
  - The instrument prints `dNLO`.
- **`d12`, the collinear term `1.7e-3 G T` (Eq. 96).**
  - It is Eq. (95), `9.9e-4 T` at Table 1's couplings at `1e9` GeV, expressed as a fit "similar to relation (91)".
  - Relation (91) is fitted over Fig. 7, whose horizontal axis is `(g~1^2 + 3 g~2^2) / (g1^2 + 3 g2^2)`, ticked `0.5` to
    `4.0`. The instrument prints the join's value of that ratio against Table 1's at `1e9` GeV.
  - The paper prints `15 %` for the approximation (93) behind the term: "we can estimate the relative uncertainty due
    to inaccurately neglecting the U(1) weak hypercharge interactions by 15%" (page 30).
  - So `d12 = 0.15 x (1.7e-3 G) / (gamma^fl / T)`.
- **`dmu`, the scale term.** `dmu = max(|gamma(pi T*) / gamma(2 pi T*) - 1|, |gamma(4 pi T*) / gamma(2 pi T*) - 1|)` in
  the secondary row at `T*_1`. The primary's own scale band is zero by its ruling, so the content above `M_U` enters
  the primary's band through the continued running.
- **The combination, a ruling:** `e_C = sqrt(d58^2 + dNLO^2 + d12^2 + dmu^2)`. The quadrature sum treats the four terms
  as independent; they come from four separate sources in the paper and the record. The band on `X` carries the
  located error of `m_1`:

  ```
  e = X_1 sqrt(e_C^2 + (2.98e-4 / 1.34026)^2)
  ```

  `F_half` is exact on line H's branches and adds nothing.
- **Named rulings:**
  - the factor-two scale band `pi T*` to `4 pi T*` around the paper's `2 pi T`;
  - the 15 % of (93), applied to the collinear term alone;
  - the scaling of the paper's 20 % with `G_l`, applied to the whole rate;
  - the quadrature sum.
- **Left out, named:** the approximation (94), `tr[p Sigma^{1<->2}_l] ~ (1/4) tr[p Sigma^{1<->2}_N]`, and the gauge
  radiation from external lines (Figs. 5 A, B, D, E). The paper calls these small and does not bound them (page 30).

**Gates of line C.** A red gate means line C takes no read.

| gate | what it reads | green when |
|---|---|---|
| G-SM-PIN | Eq. (97) at the paper's own Standard Model running at `mu = 2 pi T`. Eq. (104) is the one-loop gauge running, `b = (41/10, -19/6, -7)`. Eq. (105) is read as an equation for `h_t^2`: `mu d(h_t^2)/d mu = (9/2)(h_t^2 / 8 pi^2)(h_t^2 - 4 pi (17/54 alpha_1 + alpha_2/2 + 16/9 alpha_3))`, with the printed `17/54`. Appendix A's inputs `alpha_1(M_Z) = 0.0169`, `alpha_2(M_Z) = 0.0338`, `alpha_3(M_Z) = 0.1184`, `h_t(M_Z) = 0.998`, and `M_Z = 91.1876` GeV | `gamma^fl / T` is within `0.005e-3` of `5.19e-3` at `T = 1e7` GeV and of `4.83e-3` at `T = 1e13` GeV (abstract; page 32), half a unit in the third figure |
| G-TABLE | the same running at `mu = 1e9` and `1e12` GeV | `g1, g2, g3` within `0.0005` of Table 1's `0.394, 0.577, 0.689` and `0.414, 0.552, 0.606`, half a unit in the printed third decimal. `h_t` at the two points is printed beside, against Table 1's `0.600` and `0.526`, with its difference, and gates nothing: the form of Eq. (105) is decided by G-SM-PIN, which convicts `17/90`. `lambda` enters Eq. (97) at no place and is not read |
| G-ARITH | the host's closed forms against the Rust referee: Eq. (97), `gamma58`, `dNLO`, `d12`, `G`, `T*`, the running of the two rows, line H's closed forms and `X` | each value agrees to relative `64 x 2^-52` for a closed form, and to `64 x 2^-52` times its step count for an integrated value. Derivation: under 40 rounded operations and two library calls per closed form, each within one unit, with the same operation order in both |
| G-REC | each record number this stake uses, read by the host from its file and line | each equals the stake's string: `4.83e-3`, `25.179`, `1.4938e16`, `0.5773502691896258`, `3.251073e4`, `3.250585e4`, `3.250433e4`, `3.251013e4`, `3.251087e4`, `1.77904e16`, `1.60671e16`, `1.38755e16`, `1.03155`, `1.21224`, `1.34026`, `1.41992`, `1.26919`, `2.15e-4`, `2.63e-4`, `2.98e-4`, `3.21e-4`, `2.41e-4`, `26.025`, `23.297`, `0.610`, `7.765403e-2`, `2.8647238` |

**Plants of line C.** One or more per gate, each nonzero in the sector the plant acts on. Its gate fails if the plant
passes.

| plant | fault | gate | failing number |
|---|---|---|---|
| P-G1 | `g1` in the unified normalisation | G-TABLE | `g1` at `1e9` prints near `0.509` against `0.394` |
| P-MU | `mu = T` in place of `2 pi T` | G-SM-PIN | `5.2793e-3` at `1e7` against `5.19e-3 +- 0.005e-3` (the review's arithmetic) |
| P-1790 | `17/90` in place of `17/54` in Eq. (105) | G-SM-PIN | `5.2081e-3` at `1e7` against `5.19e-3 +- 0.005e-3` (the review's arithmetic) |
| P-LOG10 | `log10` in place of the natural logarithm in the host's Eq. (97) | G-ARITH | the host differs from the referee by the logarithmic terms' factor `ln 10`, far above `64 x 2^-52` |
| P-REC | `25.178` in place of `25.179` | G-REC | the strings differ |

If a plant passes its gate, the gate is not admitted, and the amendment that answers it is committed alone before any
read.

**Branches of line C.** They read `X_1 = 1.34026 / (F_half F_coup)` in the primary row, with `F_half` the value of line
H's fired branch (`1` or `1/2`), `e` the band above, `lo = X_1 - e` and `hi = X_1 + e`. They are tested in this order,
and the first that holds fires.

| branch | condition | what it states, by the paper's leading-order formula carried to the join's couplings |
|---|---|---|
| C-NOT-READ | H-NOT-READ, H-OTHER, or a gate of line C red | no read |
| C-UNDER | `hi < 1` | the product `F_y F_susy F_U` a cell of one asks for lies below `1`: the remainder has to lower the rate |
| C-OVER | `lo > 3` | the product asked for lies above R3's range "1 to 3" |
| C-SPAN | `hi > 3` | the band of the product asked for reaches above R3's range |
| C-RANGE | `lo > 1` | the product asked for lies within R3's "1 to 3", above `1` |
| C-NONE | `lo <= 1 <= hi` | the product asked for is `1` within the band |

**Exactly one fires for every finite pair:** if none of C-UNDER, C-OVER, C-SPAN and C-RANGE holds, then `hi >= 1` and
`lo <= 1`, which is C-NONE, and the order makes the first that holds the only one that fires.

The thresholds `1` and `3` are the record's: no remainder, and the top of R3's range. `1.34026` is the located `m_1`.
None was placed from the pilot.

**Printed beside, deciding no branch:**
- `X_a = m_a / (F_half F_coup(T*_a))` at the record's other points, each at the `T*` of its own located point and with
  its located error carried into its band in the same way: `a = 1.08333` (`m = 1.21224`), `1.23667` (`1.03155`),
  `1.26919` (`1`), `0.9559` (`1.41992`). In the flat primary they share `F_coup`; in the secondary each has its own.
- `X_1`, its band, and the branch it would fire in the secondary row, and in three further rows:
  - `1/alpha_U = 26.025` (`RUNNING1_RESULTS.md` line 18, partners at 3 TeV);
  - `23.297` (line 27, partners at `M_Z`, the pilot's);
  - `h_t = 0.610` (line 21, the engine's top at `M_U` at 3 TeV).
- The Standard Model's content carried to `T*`: Eq. (97) at G-SM-PIN's running at `mu = 2 pi T*` for each `T*`. This
  separates the factor of the couplings from that of the content above `M_U`.
- `G_l`, `G_R`, the collinear ratio of Fig. 7, `d58`, `dNLO`, `d12`, `dmu`, `e_C` and `e`, each to 17 figures.
- Line H's secondary: `(h_tau^2 + h_o^2) / h_tau^2` and the feedback coefficient `2 m_mu / m_tau`.
- The two literatures' off-diagonal coefficients in units of `c` (section 0).
- `h_t` at Table 1's points against `0.600` and `0.526` (G-TABLE).

## 4. Instrument, named here and built only after the freeze

- **The host** is a Node host, `engine/kernel/join_rate1.mjs`. It carries the closed forms, the two integrations (G-INT
  and the secondary row's running), G-REC's reads of the record's files, and the branches.
- **The referee** is a Rust module, `engine/crates/holon-unify/src/join_rate1.rs`, with the example
  `examples/join_rate1_ref.rs`. G-ARITH compares the host against it.
  - It calls `running::run_one_loop`, `running::MSSM` and `masses::yuk_beta_parts` where the secondary row needs them.
  - It carries `read0`, transcribed from `Ts::read_y` kind 0.
- **The kernel tier** is lane W's certified kernel `488faa8a`, for the engine's damping step, called as `third_join1.mjs`
  calls it. Its referee is `holon-kernel-ref`'s `Ts` in kernel mode. The instrument is built on a branch that carries
  lane W (`kernel/lane-w`), as THIRD-JOIN-1's is.
- No Python enters the repository.

**The run.** Every build and run goes through the machine's job scheduler, `grace-sched`, with owner `holon`, low
priority, `nice -n 19`, and its measured peak declared, as the lead's brief gives the command. There are at most two
build jobs, and nothing heavy runs on the processor. The read is made twice, in order, on the certified kernel, and the
bytes are compared.

## 5. What each outcome states, and what is owed beside it

- **H-HALF.** The record's reader damps the tau's flavour coherence at twice the rate the paper's Eq. (21) gives for the
  same `c y^2`. The physical reader is `F_half = 1/2` of the record's at fixed coefficient. That is a statement about
  R3's substitution of `gamma^fl` into the operator of `lepto.py` (section 0).
- **H-FULL.** The record's reader is the paper's off-diagonal damping.
- **H-OTHER.** The factor is printed, and line C is not read until an amendment states the object.
- **C-UNDER, C-OVER, C-SPAN, C-RANGE, C-NONE.** Each states the product `F_y F_susy F_U` a cell of one Planck length asks
  for, `X_1` with its band, as the branch table says. Each is "by the paper's leading-order formula carried to the
  join's couplings", in the regime "the Standard Model's diagrams at the unified coupling held flat".
- **Owed beside every outcome (campaign 136).** The three factors of section 1, each a ratio at `y = y_H`, each one
  number against this stake's `X_1`:
  - `F_y`: the tau Yukawa's own terms beyond leading order in the Standard Model's diagrams.
  - `F_susy`: the MSSM's rate with the join's own Higgs `H_d` over the Standard Model's diagrams. The top terms come
    out and `3 y_b^2 + y_tau^2` goes in. It adds the higgsino, slepton and gaugino exchanges and the F-term quartics,
    and needs the supermultiplet susceptibility, by the Kubo form of Bödeker and Schröder (arXiv:1902.07220, Eqs. 2.7
    and 2.21). Its first gate is this stake's G-SM-PIN, made by the same code with the superpartners removed.
  - `F_U`: the unified theory's plasma at `T*` over the MSSM's at the join's couplings held flat.
  - The rate at the join's `G` past the paper's validity condition, at next order (the regime of line C).
- **Owed beside H-HALF.** The reader's convention, carried to the records built on it, each by an amendment of its own
  and never by a quiet change of `c`:
  - the vendored model `conformance/baryo/t5/lepto.py` and its records (`t5/RESULTS.md`, `t5/PROVENANCE.md`);
  - the engine that transcribes it (`holon-baryo` `two_sector.rs`, `walk.rs`, `lib.rs`, `tests/eq0.rs`);
  - BARYO-REPRO-0 (`BARYO_REPRO0_PREREG.md`, its amendment 1) and OVERSHOOT-1 (`OVERSHOOT1_PREREG.md`,
    `OVERSHOOT1_NOTE.md`, `overshoot1/`);
  - FRAME-JOIN-1, CELL-WIDTH-1, RANK-JOIN-1 and THIRD-JOIN-1, which use `c`.

## 6. Prior art

- The reader's rate and every coefficient of line C are Garbrecht, Glowna and Schwaller (arXiv:1303.5498). Reproducing
  their two numbers is a convergent finding, credited to them.
- The operator is Blanchet, Di Bari and Raffelt (hep-ph/0611337) and Blanchet, Di Bari, Jones and Marzola
  (arXiv:1112.4528), as `lepto.py` carries it.
- The scaling of the tau's Yukawa rate with `(1 + tan^2 beta)` in supersymmetric leptogenesis is in Antusch, King and
  Riotto (hep-ph/0609038, Sec. 2.1) and in Fong, Gonzalez-Garcia, Nardi and Racker (arXiv:1009.0003, Eq. 2.10).
- A supersymmetric value of the coefficient was searched for in thirteen searches and in the sources of the survey, and
  was not found. `PRIOR_ART.md` and the citations of arXiv:1303.5498 and arXiv:1902.07220 are searched again before any
  page calls a value new.

misfits: M-SOLVED-THEN-PREDICTED, M-BAR-FROM-THE-READ, M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR,
M-OPTIMUM-AS-VALUE, M-LOOP-BLIND, M-COND-PROBE, M-JOINT-PASS-REGION, M-BARE-CHARGE

- **M-SOLVED-THEN-PREDICTED.** `m_1 = 1.34026` was solved on the record before this stake. This stake predicts nothing
  from it. It divides it by two factors read from a paper and the engine, and states the product `X_1` that the three
  owed factors are asked for.
  - The pilot, the drafter's arithmetic and the review's arithmetic are listed at the top, word for word.
  - The forecast H-HALF is stated, with its source.
- **M-BAR-FROM-THE-READ.** Line C's thresholds are `1`, `3` and the located `m_a`, all on the record before this stake
  (`FRAME_JOIN1_STAKE.md` R3, `THIRD_JOIN1_AMEND_RESULTS.md`).
  - The band `e` is built from the paper's printed forms, figures and sentences and from the record's located error,
    with each choice of form named as a ruling. No term of it is taken from the read.
  - Line H's tolerance is derived from the count of rounded operations.
- **M-CONTROL-CANNOT-FAIL, M-PLANT-OBS.** Every gate has a plant with its failing number (sections 2 and 3).
  - Each line can fail. Line H fires H-FULL or H-OTHER if the transcription says so. Line C fires any of its five read
    branches on its printed `lo` and `hi`.
- **M-PLANT-SECTOR.** Each plant acts in the sector its gate reads, and each is nonzero there by its failing number:
  - P-INT-HALF in the integrator's rate;
  - P-ENG-KAP2 and P-ENG-T in the engine's read step;
  - P-ENG-K in the kernel's records;
  - P-G1, P-MU and P-1790 in the running;
  - P-LOG10 in the host's closed form;
  - P-REC in the record's strings.
- **M-OPTIMUM-AS-VALUE.** No maximum is read. The coefficient divided is a located root of the closed loop (`LOCM.txt`
  line 36), not an extremum over `kappa`.
- **M-LOOP-BLIND.** "One loop" and "two loops" name the order of the running and of the paper's diagrams, and "the tau
  loop" names a diagram of `F_y`. "The closed loop" is the record's name for the join's iteration. No loop marginal of
  a circuit is read.
- **M-COND-PROBE.** Line C is read only when line H fires H-FULL or H-HALF, and it takes `F_half` from that branch.
  That conditioning is staked here, and no other read is conditioned. "Inside the" in this text names an interval or a
  factor's contents, not an operator.
- **M-JOINT-PASS-REGION.** The two lines read different objects, and line C takes one number from line H. Every pair of
  a green line H and a finite `(lo, hi)` falls in exactly one of C's branches (the one-line argument above), so there
  is no joint pass region to exhibit.
- **M-BARE-CHARGE.** The word "singlet" stands only in the paper's title, quoted verbatim. No charge of a state, bare or
  with its cloud, is read.
- **The regime, stated with every number.** Tan beta `49.26` from the tau at partners of `1000` GeV. The reader at `y_H =
  1/sqrt 3`. The unified coupling `1/alpha_U = 25.179` at `M_U = 1.4938e16` GeV, RUNNING1's row at tan beta `50`, held
  flat above it (the primary) or run at one loop in the MSSM (the secondary). The paper's Standard Model diagrams at
  leading order in `h`, at `mu = 2 pi T*`, carried past their validity condition. The join's `T*` from the located
  root at each cell.

## What the review changed

One review, `join_rate1_prefreeze/REVIEW.md`, and the lead's ruling, `join_rate1_prefreeze/REVIEW_RESPONSE.md`. Each
item, and what was done.

| # | the review's point | what changed |
|---|---|---|
| 1 | G-ENG-N's relative tolerance fails for a correct read | G-ENG-N's bound is absolute, `8 n u M` with `M = 0.3`, derived from the eight rounded operations of one read; the relative comparison is kept over `n <= n_rel`, printed; `tol_H` rederived as `2^-50` (with 10) |
| 2 | G-TABLE fails on `h_t` | G-TABLE gates `g1, g2, g3` only; `h_t` printed beside with its difference; Eq. (105) stated for `h_t^2`; plant P-1790 against G-SM-PIN with `5.2081e-3`; the review's arithmetic disclosed at the top; no tolerance widened |
| 3 | the band leaves out the next order and the validity condition | `dNLO = 0.20 (G_l / 0.3)` from the paper's sentence (pages 19 to 20) added to `e_C`; the regime of line C states the condition `|p| >> sqrt(G) T` (page 17) and every branch says "by the paper's leading-order formula carried to the join's couplings" |
| 4 | C's branches overlap when `e > 2` | `lo`, `hi`, and the ordered branches C-UNDER, C-OVER, C-SPAN, C-RANGE, C-NONE, with the one-line proof that exactly one fires |
| 5 | the rate is not linear in `y^2` | every factor a ratio at `y = y_H`; the order in `h` line C keeps is stated; `F_y` named and owed |
| 6 | the content above `M_U` is left out | `F_U` named and owed; the primary row stated as a regime |
| 7 | `q_R` has no equation | `q_R` held at zero in both rows; Eq. (92) quoted beside |
| 8 | the object sentence of line H | the comparison is on `N_l - N_lbar` against `q_l`, under the paper's `delta n^+ = -delta n^-` |
| 9 | the reader's `kappa` started as another object | section 0 states the origin in `lepto.py` and its two sources; the two coefficients printed beside; `lepto.py` and its records named in what is owed beside H-HALF |
| 10 | how `F_half` is computed | `F_half` the ratio of two named closed forms; line H stated to read a transcription |
| 11 | the not-tau Yukawa is the muon's | `h_o = h_tau m_mu / m_tau`, PDG 2024 |
| 12 | the three `T*` belong to coefficient-one runs | each `X_a` at the `T*` of its own located point, from `LOCM.txt` lines 32, 61, 90, 119 and `LOCATE.txt` line 27; the three `T*` labelled and kept in the secondary only |
| 13 | `e_C`'s form is a choice | the quadrature sum, the factor-two band, the 15 % and the scaling of the 20 % named as rulings; (94) and the external-line radiation named as left out; "nothing set by hand" removed |
| 14 | C-NONE overstates | each branch states the product asked for |
| 15 | `F_coup` keeps a diagram the theory does not have | `F_susy` defined as the rate with `H_d` over the Standard Model's diagrams, with the top terms' removal and `3 y_b^2 + y_tau^2` inside it |
| 16 | `25.179` is the row at tan beta 50 | stated in the table of section 3 and in the regime |
| 17 | Eq. (21) not verbatim; page of Eq. (60); "above" | Eq. (21) printed as the paper prints it, the rearranged form beside; Eq. (60) on page 20; the pilot quote marked as the brief's words |
| 18 | the natural logarithm's argument | the base fixed by Eqs. (52b) and (57) |

witness: `CIRISHolon.StraightLine.step5_no_change_no_matter`
