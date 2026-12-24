# DL2-WASH-1: the `Delta L = 2` washout in the two-sector walk, with the lighter heavy states on the orthogonal direction

Campaign 121, with 117. **FROZEN 2026-12-13 by the lead, after one adversarial review and a review of the revision's additions (the revision is `3198dc72`).** The
draft as reviewed is `09b6041a`; the review is `dl2_wash1_prefreeze/REVIEW.md` (B 1, M 7, S 9, N 5; verdict "restate the
read"), applied at `553093b2`; the additions review is `dl2_wash1_prefreeze/REVIEW_ADDITIONS.md` (B 0, M 6, S 4, N 7), applied
here with the research lead's ruling on `K = 64.2`. The lead's rulings, every finding of both accepted, are written item by item
in `dl2_wash1_prefreeze/REVIEW_RESPONSE.md` and its addendum. No instrument for this stake exists, and no walk value of it has been computed.
Records will be `conformance/omega/dl2_wash1_runs/`.

## Seen when this was written

- **The survey** `conformance/kernel_spike/SURVEY_FIRST_FRAME.md` (worktree `wt-spike`, read-only), all of it, with its row P4
  and its section 3 row on the `Delta L = 2` washout; `SPIKE_RIPPLES.md` section 6.
- **The record read**: the files `FIRST_FILL1_STAKE.md` lists, and in particular `ERRATA_2026-12-07.md` row 1;
  `first_heat_prefreeze/NOTES.md` line 134 (`(0.186 / z_B)(M / 1e10)(m-bar^2)`, `m-bar^2 = 2.6030e-3 eV^2`);
  `first_heat2_prefreeze/REVIEW.md` item M4 in full: one Dirac mass for the three heavy states means they "couple to mutually
  orthogonal lepton directions", the heaviest state's excess is "in the `m1` direction", the lighter states' washout
  `exp(-3 pi K / 8)`, `exp(-75.6)` at `K = 64.2` and `exp(-13.5)` for the middle state, and the side note on `Delta L = 2`
  (`m1^2 / m-bar^2 = 1.9e-3`, Barbieri, Creminelli, Strumia and Tetradis, hep-ph/9911315, section 4 case (a));
  `FRAME_JOIN1_STAKE.md` lines 29 to 42 (`m~ = m1 = 2.24` meV, `K = 2.864`; `m2 = 8.94` meV, `K = 11.43`; `m3 = 50.18` meV,
  `K = 64.2`; the doubled width); `FIRST_HEAT2_RESULTS.md` E1 (the lighter two states, filled, fall short by `580` and
  `10.8`); `STEELMAN.md` lines 63 to 75 (rank one: "one read couples one copy only"; the one coupled copy washes out at
  `K = 0.745`); `FIRST_HEAT1_STAKE.md` line 174 (`z_B = 3.96 / 2.86` at `K = 2.864`, BDP Eq. 59 / Eq. 62).
- **The reserve.** `FRAME_JOIN1_STAKE.md` line 40 marks the `m3` row at `K = 64.2` "NOT RUN, reserved by the blind rule": the
  rule of `TWO_SECTOR_K60_STAKE.md` (no two-sector number above `K = 46` before its blind crossing was read). The crossing
  was read since, and FIRST-HEAT-1 ran `K = 55.2422` and `64.2` columns. This stake uses `64.2` only as the lightest heavy
  state's own on-shell washout on the orthogonal direction, never as the walk's decay parameter. **The research lead ruled on
  2026-12-13 ("Of course") that this stake may use `K = 64.2` for that**; the blind crossing was read before this use
  (M-RESERVE-BREACHED).
- **FIRST-HEAT-3 at the cell's own length** (amendment 5, `a231b57c` on `omega/first-heat3-run`, `FIRST_HEAT3_CELL_RESULTS.md`
  "The width's row"): `a = 4 sqrt(ln 2) / 3 = 1.1100728148769303`, `n' = 20356.383029616172`, `kappa =
  0.03936503864352331`, `K = 2.8641865924810377`, `M = 1.7078e16` GeV; the thermal cell from `Z0`, `A(Z0) = +1.2540024e-3`
  (`first_heat3_run/a_cell/A2_READ1.txt` line 14, order `1.0011`, `e = 5.2170e-4`).
- **Lane W's G-A**, green: `A_th = +1.1526611e-3` (`a = 1`), `+2.7844839e-3` (`a = 3.53`), kernel = referee bit for bit.
- **The sources, opened at their PDFs.** Buchmüller, Di Bari and Plümacher, hep-ph/0401240 (BDP): page 35, Eqs. (130) to
  (136) and "This term originates from the `Delta L = 2` processes `phi l <-> phi-bar l-bar` and `phi phi <-> l-bar l-bar` with
  the heavy neutrinos `N1`, `N2` and `N3` in s- and t-channel"; "For `z_B >~ 3` we can use the low temperature limit (130)";
  Eq. (59), `(K/4) z_B^3 exp(-z_B)(1 + sqrt(pi z_B / 2)) = z_B - 1`; Eq. (139); `g* = 106.75` (page 3), `g_l = 2`, `v = 174`
  GeV (page 7); Appendix A, Eqs. (202), (203), (215), the RIS subtraction derived for `T < M1` (pages 49 and 50); page 30,
  "For values of `M1 << 1e14` GeV ... neglecting the `Delta L = 2` washout term". Giudice, Notari, Raidal, Riotto and Strumia,
  hep-ph/0310123, section 5 (the MSSM treated with the cross sections of their ref. 33, not recomputed). The review opened BCST
  (section 3, Eq. 3.10, the `Delta L = 2` term on `P3`; section 4, cases (a) and (b)) and Engelhard, Grossman, Nardi and Nir,
  hep-ph/0612187 (Eq. 13). The additions review opened BDP pages 17 and 35 and Eqs. (200) to (203), Plümacher hep-ph/9704231
  (sections 2.3, 2.6, 3.1, Appendix D.1, Eq. 30: `Y_Lf = Y_Ls` with Boltzmann statistics) and hep-ph/9604229 (Eqs. 3, 28, 30,
  43), and the kernel's `$a_exp` (`engine/kernel/b5/00_trig.wat` lines 205 to 235).
- **The additions review's arithmetic** (`REVIEW_ADDITIONS.md`, at `F_susy = 3`): the integral of `Delta W_j` from the three
  switch-on candidates, for `l3` `414` (from `z_B`), `73.2` (from `m_j / m1`), `24.4` (from `3 m_j / m1`), and for `l2` `13.1`,
  `13.0`, `4.35`; `z_Delta = 8.24 > z_B = 3.96` at the cell (BDP Eq. 133 for `p`); `40.9 %` of the third state's on-shell washout
  `75.63` lies at `z < 60`; the root of Eq. (59) `3.96109` at `K = 2.864` and `3.96122` at the cell's `K`; `omega_f = 0.381492`
  at `F_susy = 3`, `c_3 = 1640.53` there.
- **The drafter's arithmetic.** Marked (arith); the instrument recomputes each.
  - (arith) Eq. (131) from its symbols gives `0.1877` at `g* = 106.75` and `0.1860` at `108.75`.
  - (arith) `m_j / m1 = 3.991` (`l2`) and `22.402` (`l3`); `m1^2 / m-bar^2 = 1.928e-3`, `m2^2 / m-bar^2 = 0.0307`,
    `m3^2 / m-bar^2 = 0.967`.
  - (arith) The errata's exponents: `77.8` at `6.4268e15` GeV and `227.2` at `1.8767e16` GeV at `z_B = 4`; `79.5` and `232.0`
    at `3.916`.
  - (arith, at the staked point) `omega_f = 0.186 x sqrt(106.75/228.75) x (2501/2500)^2 x F_susy = 0.254328` at the primary
    `F_susy = 2` (`0.381492` at `3`, `0.127164` at `1`); at the cell and `F_susy = 2`, `c_1 = 2.1793`, `c_2 = 34.714`, `c_3 =
    1093.69` (section 2's `c_j`); `e_rest = c_3 / Z_T = 5.563e-4`.
- **The forecast, stated.** The reader moves the excess between `p` and `perp`, and `perp` is washed by the lighter states'
  inverse decays and their `Delta L = 2` terms; the forecast is below the band in both primary rows (W-REDUCED or W-ERASED).
  Either outcome is the read.

## 0. The spine and the record, read first

- **The spine.** `CIRISHolon.StraightLine.step5_no_change_no_matter` (`lean/CIRISHolon/StraightLine.lean`, step 5): a read that
  keeps the count and does not change leaves the two sectors with the same count at every frame; with changing reads the two
  sectors are the same walk with the reads one frame apart (`one_frame_apart`, line 898, which takes a travel `E` per sector).
  - Its hypotheses are about the read: it keeps the count (`htr`), it keeps the start (`h0`), the reads are shifted by one
    frame (`hs`). This stake constructs none of them and changes no read. The terms it adds are washouts in each sector's
    travel (the EVOLVE step), beside the record's. The case the run looks at is the second clause with more washout in the
    travel.
- **The two directions, embedded in lepton space (REVIEW B1).** The walk carries each sector as `(A, B, X)` in the `(p, perp)`
  basis (`two_sector.rs` lines 26 to 29). Under the record's one-Dirac-mass structure (JOIN-INPUTS-1; `first_heat2_prefreeze/
  REVIEW.md` M4) the three heavy states couple to mutually orthogonal lepton directions `l1, l2, l3`, with light masses
  `m1, m2, m3` and heavy masses `M_j = M m1 / m_j`. The decaying state is the heaviest, `M`, coupled to `l1` with `m~ = m1`:
  **`p = l1`**. The walk's `perp` lies in the span of `l2` and `l3`; the two primary rows take it along each:
  - **S-O2:** `perp = l2` (`m2 = 8.94` meV, `K_2 = 11.43`, `M_2 = M / 3.991`);
  - **S-O3:** `perp = l3` (`m3 = 50.18` meV, `K_3 = 64.2`, `M_3 = M / 22.402`).
  Every lepton direction has `<e| m m^dagger |e> >= m1^2 > 0`: no direction is free of the `Delta L = 2` rate.
- **Which term washes which direction.** The off-shell `Delta L = 2` rate on a direction is the light mass matrix on it (BDP
  Eqs. 190, 202): `m1^2` on `p`, `m_j^2` on `perp`. The lighter heavy states also wash `perp` on shell, by their own inverse
  decays at `K_j`. BCST's case (a) is the protection of `l1` from the dominant term on `l3`; EGNN's Eq. (13) is the protection of
  the direction orthogonal to a washing state from that state's `Delta L = 1` washout. Here the washing states are the lighter
  two, so `p` is the direction they spare, and the reader carries the excess across.
- **Beside: S-R1**, BCST's case-(a) limit on `p` alone (`perp` unwashed, the term `m1^2` on `p`), and **S-1F**, the textbook
  single-flavour form (`Q = I`, `m-bar^2`). Each is labelled as a limit and decides nothing.

## 1. The question

With the `Delta L = 2` washout of all three light masses on the directions they belong to, and the lighter heavy states' own
on-shell washout of the orthogonal direction, added to the two-sector walk, does the record's excess stand?

## 2. The terms

**The per-sector form, derived from the record's construction (REVIEW M1).** `two_sector.rs` lines 13 to 24: each sector's
excess "satisfies exactly the single-matrix equation at unit epsilon", the equation of `lepto.py` for the lepton-minus-
antilepton matrix, and the record's sectors each carry the whole decay rate (modelling choice 1), so they are copies of that
single-matrix equation and not the physical lepton and antilepton densities. BDP (Eq. 132) and BCST (Eq. 3.10) write the
`Delta L = 2` term in that single-matrix equation. So each sector gains it in its own travel:

```
d n_s / dz = ... - (1/2) {Q(z), n_s},      Q(z) = r_p(z) P + r_perp(z) (I - P),      n_s = N_s - N^eq
```

This is the form `one_frame_apart` takes (one travel per sector). On the physical densities the processes convert leptons into
antileptons, and the coupled form washes the net alone and leaves the sum; the two forms give the same equation for the net and
differ only on the common excess of the two sectors. What they differ on is printed: the common excess at `Z1` and at the
tail's end, with the terms on and off. A walk on the physical densities (`g/2` a sector), where the coupled form applies, is
owed.

**The rates.** With `Delta W_j(z) = c_j / z^2`, `c_j = omega_f (M / 1e10 GeV)(m_j / eV)^2` (BDP Eq. 130, `M` the decaying state's
mass, `z = M / T`), and the record's washout form `W(z; K) = (K/4) z^3 K1(z)`:

```
r_p(z)    = W(z; K) + Delta W_1(z) [z >= z_on,1]
r_perp(z) = (m1 / m_j) W(z_j; K_j) + Delta W_j(z) [z >= z_on,j],      z_j = z m1 / m_j
```

- `W(z; K)` is the record's, unchanged. `(m1 / m_j) W(z_j; K_j)` is the `j` state's own inverse-decay washout of its direction
  per unit of the walk's `z` (`dz_j / dz = m1 / m_j`): BDP's `W_ID` (Eq. 21) for state `j`, in its own variable, added on its
  own direction. That is the construction of this stake (EGNN, hep-ph/0612187, for the lighter state's washout on an
  orthogonal direction); BDP's Eq. (132) has the decaying state's own `W0` and the summed `Delta W` only. Over all `z` it is
  `3 pi K_j / 8`, `13.4657` and `75.6338` at the cell's `K`. Added, not left as a window (the lead's ruling).
- **`K_j = K m_j / m1`** (`K = m~ / m*` with `m~ = m_j` for state `j`, `FRAME_JOIN1_STAKE.md` lines 34 to 40): `11.4312` and
  `64.1629` at the cell's `K` (arith), which the walk reads; the record's strings `11.43` and `64.2` are the same to their
  printed figures (G-REC).
- **The regime of Eq. (130) and the switch-on (REVIEW M2; REVIEW_ADDITIONS M3).** BDP derive (130) for `s << M_k^2` of each
  exchanged state, with the decaying state the lightest; here it is the heaviest, and the lighter two lie below it by `3.991` and
  `22.402`.
  - **On `p`, `z_on,1 = z_B`, BDP's own.** Eq. (135) integrates `Delta W` from `z_B`, valid where `z_Delta >~ z_B` ("the values of
    `zB` ... are not affected by `Delta W`"); at the cell `z_Delta = 8.24 > z_B = 3.96`. `z_B` is the root of BDP's Eq. (59) at the
    width's `K` (`3.96` at `K = 2.864`, `FIRST_HEAT1_STAKE.md` line 174).
  - **On `perp`, the switch-on is not derived before the run.** The low-temperature limit needs `s << M_j^2` in the exchanged
    state's variable; with the thermal mean `<s> = 18 T^2` (Boltzmann, massless) that is `z_j >> sqrt(18) = 4.24`, a strong
    inequality with no edge of its own. So the switch-on is not chosen: each of the three candidates is its own line, with its
    own branch, and the read brackets the term:

    | line | `z_on,j` | `l2` | `l3` |
    |---|---|---|---|
    | L-zB | `z_B` | `3.96` | `3.96` |
    | L-1 | `m_j / m1` (`z_j = 1`, `T = M_j`) | `3.991` | `22.402` |
    | L-3 | `3 m_j / m1` (BDP's `3` read in the exchanged state's variable) | `11.973` | `67.205` |

    `z_on,1 = z_B` on every line. Below the switch-on the `Delta L = 2` rate of a relativistic exchanged state, with its RIS
    subtraction, is owed; that is the edge the three lines bracket. A row with `z_on,1 = 1` is printed beside.
- **The coefficient, carried to the record's content.** `omega_f = 0.186 x sqrt(106.75 / g*) x (v / v_u)^4 x F_susy`, with the
  paper's printed `0.186`, its stated `g* = 106.75` (BDP page 3), the record's `g* = 228.75` (FRAME-JOIN-1 R1), `v_u = v sin
  beta` at tan beta `50` (FRAME-JOIN-1's primary; `(v / v_u)^4 = (2501/2500)^2`). The ratio of (131) cancels the paper's own
  rounding; the variant with `108.75` in place of `106.75` (the value (131) reproduces `0.186` at) is printed beside.
- **`F_susy = 2`, counted (REVIEW M3; REVIEW_ADDITIONS M1).** The MSSM's operator is the superpotential `W5 = (lambda/2)(L H_u)(L H_u)`, `lambda =
  m / v_u^2`. Its fermion bilinears `-(1/2) W_ij psi_i psi_j` give three contact vertices with two fermion and two scalar legs:
  `l l h h` (the Standard Model's operator, its coefficient the same), `H~ H~ l~ l~`, and `l H~ l~ h` from `W_LH = 2 lambda L H`;
  each gives every amplitude `2 lambda`. In the supersymmetric limit, with massless states, a
  reaction's density is `|2 lambda|^2` times the fermion pair's `p.p'` averaged (`s/2` when both fermions are on one side, `s/4`
  when one is incoming and one outgoing) times `1/2` for each identical pair. The Standard Model's vertex then counts
  `1/4 + 1/4 + 1/2 = 1` (its `{l, l}` and `{h, h}` pairs are identical and of the first kind, `{l, h}` of the second), the
  `H~ H~ l~ l~` vertex `1`, and the `l H~ l~ h` vertex, all legs distinct, `1 + 1 + 4 x 1/2 = 4`: the rate is `6` times the
  Standard Model's, every reaction changing `L` by `2` (two `L`-carrying legs each). The factor `6` holds for every angular
  weight: the four-point coupling is the fourth derivative `W_ijkl = lambda (eps_ab eps_cd + eps_ad eps_cb)`, totally symmetric,
  so the three vertices carry one coupling tensor (SU(2) sum `12 lambda^2` each), and with `a`, `b` the weights of the two kinds
  of reaction the total is `3a + 6b = 6 (a/2 + b)` (REVIEW_ADDITIONS M1).
  - **The divisor is where the regime enters.** The washout acts on `N_L = n_l + n_l~` in superequilibrium (`mu_l~ = mu_l`). The
    record's `W` and BDP's Eq. (131) are normalised to `N_l^eq = 3/4` (BDP Eq. 20), the Fermi-Dirac value; with quantum
    statistics a boson carries twice a fermion's asymmetry per degree of freedom, the slepton's share is `2`, the divisor `3`,
    and **`F_susy = 6 / 3 = 2`, the primary**. With Boltzmann statistics the divisor is `2` and `F_susy = 3` (Plümacher
    hep-ph/9704231 Eq. 30, `Y_Lf = Y_Ls`); printed beside, with `F_susy = 1`. Spectator asymmetries in `H_u` are left out, as BDP
    leave them.
  - **The record's `K` carries the same doubling.** `FRAME_JOIN1_STAKE.md` line 29: the supersymmetric `m* = 0.7825 meV x
    sin^2 beta`, "width doubles into lepton+Higgs and slepton+Higgsino". That line cites `SUSY.md` row 9 for the derivation,
    which is not in this repository; the slepton share in the record's washout normalisation is owed with it.
  - **Owed:** the cross-check of the `6` against Plümacher's MSSM cross sections (hep-ph/9704231 Eqs. D.7, D.8) reduced to the
    low-energy limit against the Standard Model's (hep-ph/9604229 Eqs. 28, 30).

**In the walk, exactly (S4).** The EVOLVE of a frame, with the frame's table entries `om_p = integral r_p`, `om_perp =
integral r_perp`, `sv` (the record's source, washed by `r_p`):

```
A -> eq + (A - eq) exp(-om_p) + sv,      B -> B + (B - eq)(exp(-om_perp) - 1),      X -> (X exp(-om_p/2)) exp(-om_perp/2)
```

At `om_perp = 0` each line is lane W's walk in every bit: `exp(-0.0)` is exactly `1.0` when the kernel's `$a_exp` table row 0 is
`(1.0, 0.0)` (then `kd = 0`, `r = 0`, `p = 0`, `y = T[0] + (T[0] x 0 + Tlo[0])`; REVIEW_ADDITIONS S2), so `exp(0) - 1 = 0`,
`(B - eq) x 0` is `+-0`, `B + (-0.0) = B`, and the `X` line multiplies by an exact `1.0`. G-GEN reads it and prints the bits. The tables are the record's: `w_p = w + Delta W_1 [z >= z_on,1]`, `w_perp` on the record's grid, each cumulated by the
record's trapezoid, then `tick_data`.

**The tail past `Z1 = 60`, with its order effect (REVIEW M4).** The record's walk ends at `Z1`; `Delta W_1`, `Delta W_j` and,
for `l3`, the third state's own washout (`z_3 = 2.68` at `z = 60`) go on. The walk's frames there would number `n_M z^2` an
e-fold. On `edges_tau` a frame is `delta = 1 / (n_M z)` wide in `z`, and a frame's two orders differ by `delta^2 [L_R, L_E]`
to first order, so the record's order coefficient (`f = n_M net`) obeys, past `Z1`, where the source and the record's `W` are
below `exp(-55)`:

```
n'  = (L_E + L_R) n,       D' = (L_E + L_R) D + (1/z) [L_R, L_E] n,       D(Z1) = n_M (y_ER - y_RE)(Z1)
```

with `n = y - eq` the two sectors' mean excess (the washout is affine, `A -> eq + (A - eq) e^{-om}`, and `L_R eq = 0` since `w .
(eq, eq, 0) = 0`, so the frame's two orders differ by `delta^2 [L_R, L_E](y - eq)`; REVIEW_ADDITIONS M4), `L_E` the washout above, `L_R = -kappa v w^T` the record's read (`v = (s2, -s2, c2)`, `w
= (s2/2, -s2/2, c2)`, `w . v = 1`). The equation is the walk's own step: EVOLVE is the exact exponential, READ is exactly
`exp(-kappa h v w^T)`, ER is evolve then read, so `y_ER - y_RE = (RE - ER) y = delta^2 [L_R, L_E] n + O(delta^3)`, and with
`delta = 1/(n_M z)` and `n_M z` frames a unit of `z`, `n_M` times the sum is `(1/z) [L_R, L_E] n`. The tail's `f` is `Tr D(Z_T)`,
with `D` read as the `2 x 2` matrix `(A, B, X)` (`Tr D = A + B`), for each rung, and Richardson is taken on the carried `f`
as on the walk's. It is integrated by classical fourth-order Runge-Kutta in `z`, step `1/4`, from `Z1` to `Z_T = 60 x 2^15 =
1,966,080`; what is left past `Z_T` is at most `e_rest = max_j c_j / Z_T` (`5.563e-4` for S-O3 at the cell, arith), added to
`tol`. G-ODE checks the equation against the walk's own frames on `[60, 120]`.

**The read.** `A_on` = the Richardson value of the absolute net with the terms on, the tail carried; `A_th` = the record's cell
(the terms off). `R2 = A_on / A_th`. **`tol = e(A_on) + e(A_th) + e_T + e_rest`**, each relative, with `e = |r_top - r_mid| /
|r_top|`, `r_mid = 2 f(64) - f(32)`, `r_top = 2 f(128) - f(64)`, `f = n_M net` (`rich_on`, `first_heat2_a2.rs` lines 176 to
186; REVIEW M7), `e_T` the tail's measured error (G-TAIL).

**The cells.** The record's thermal cell, as lane W's G-A: `p = 0.5`, the start at `Z0 = 0.01` with the heavy states filled,
rungs `32, 64, 128`. **The primary width is the cell's own length**:

| width | `K` | `M` (GeV) | `kappa` | `A_th` |
|---|---|---|---|---|
| **`a = 1.1100728148769303`** | `2.8641865924810377` | `1.7078e16` | `0.03936503864352331` | `+1.2540024e-3` |
| `a = 1` (beside) | `2.864` | `1.8767e16` | `0.03582` | `+1.1526611e-3` |
| `a = 3.53` (beside) | `2.864` | `6.4268e15` | `0.10460` | `+2.7844839e-3` |

## 3. The bar, written first

On each of the three lines (L-zB, L-1, L-3) and each primary row (S-O2, S-O3), at the primary width, the row's branch is the
first that holds:

| branch | condition | what it states |
|---|---|---|
| W-NOT-READ | a gate red, or `tol > 0.02` (the sum of the record's two `1 %` ceilings, `G6_RICH`, `first_heat2_a2.rs` line 39) | no read |
| W-STANDS | `|R2 - 1| <= tol` | the excess stands with the terms on, within the walk's own error |
| W-RAISED | `R2 > 1 + tol` | the terms raise the excess; the end states' `p` and `perp` shares are printed |
| W-BAND | `R2 >= 1/1.15` | the excess is reduced by less than the record's uncertainty on `d` (`+-15 %`, `FRAME_JOIN1_STAKE.md` "The band"), the factor through which it enters the loop's root; the factor is printed and carried into the root, not absorbed |
| W-REDUCED | `R2 > 0` | the excess keeps its sign and is reduced by more than that; the factor is printed, and the loop's root at the reduced excess is the next read |
| W-ERASED | otherwise (`R2 <= 0`) | the terms erase the excess or turn its sign |

**Each line's branch**: the branch both its rows fire, or **W-SPLIT** when they differ, with both printed. Exactly one fires for
each line: each row's tests are ordered with the last the complement of the others (`tol <= 0.02 < 1 - 1/1.15 = 0.130`), and the
line takes the common branch or W-SPLIT. Every row prints `R2`'s distance to its nearest edge in units of `tol`. **Three lines
are read** (six rows), one per switch-on; the read brackets the `Delta L = 2` term on `perp` between them, and states a branch
for the term only where the three lines fire the same one.

## 4. Gates (a red gate means no staked read is taken)

`u = 2^-53`, `NZ = 8000`. Every gate prints every red row (M-FIRST-VIOLATION-ONLY).

| gate | what it reads | green when |
|---|---|---|
| G-OFF | the module's tables and walk with every new term off, at each width | `w_p`, `w_perp = 0`, the cumulated tables and `om`, `sv`, `h` on every rung equal `walk::source(K)` and its `tick_data` in every bit, and the walk's `A` equals `A_th` in every bit. EXACT |
| G-QUAD | each term's trapezoid from its first grid point at or above its switch-on, against `c (1/z[i_on] - 1/Z1)` | within relative `(cosh(rho) - 1)(1 + 2^-20) + 4 NZ u`, `rho` the grid's largest log step. Derivation: on a step of ratio `r` the trapezoid of `c/z^2` over the exact integral is `cosh(ln r)` exactly; the sum adds four roundings a point. The reference `c` is the host's own, from `SOURCE.txt`'s symbols and the staked masses (S3) |
| G-GEN | the new kind at `om_perp = 0` (S-R1's tables), every rung; and `$a_exp(-0.0)`, `$a_exp(0.0)` on the kernel and in both referee modes | its end states and nets equal lane W's certified walk on the same tables in every bit, and the four `exp` values are `0x3ff0000000000000` (exactly `1.0`, the kernel's table row 0 `(1.0, 0.0)`), printed. EXACT |
| G-ONSHELL | the record's cumulated table of `(m1 / m_j) W(z_j; K_j)` on `[Z0, 60]` plus the tail's integral to `Z_T`, for `j = 2, 3` | equal to `3 pi K_j / 8` minus the remainders below `Z0` (at most `(K_j / 4) z_j(Z0)^3 / 3`, since `z K1(z) <= 1`) and above `Z_T` (below `exp(-z_j(Z_T))`), within the trapezoid bound `sum_i (h_i^3 / 12) max |f''|` on each step, `f'' = (m1 / m_j)^3 (K_j / 4)(2 z_j K1 - 5 z_j^2 K0 + z_j^3 K1)(z_j)` (from `(z^3 K1)' = 2 z^2 K1 - z^3 K0`) plus `4 NZ u` (REVIEW_ADDITIONS S3) |
| G-PATH | two code-path identities named for BCST's limits (REVIEW_ADDITIONS S4): (a) the read off, `r_perp > 0`, no term on `p`: the `A` channel; (b) the term on `p` alone at strength `X = m3^2 / m1^2` times `Delta W_1` | (a) `A` equal in every bit at every frame to the run with every new term off (BCST: `l1` untouched by a term on an orthogonal direction); (b) the run equals lane W's walk on the tables `W + X Delta W_1` in every bit. EXACT |
| G-FORM | the factor algebra: one frame from `(A, B, X) = (0.8, 0.6, 0.1)`, `eq = 0.5`, source and `W` zero, the read off, `r_p = r_perp = 1/z^2` over `[3, 6]`: (i) with the closed form `Delta Om = 1/6`; (ii) with the tables' `Delta Om` | (i) `A - eq`, `B - eq` and `X` each equal their start times `exp(-1/6)` within `4u` relative; (ii) within `(cosh(rho) - 1)(1 + 2^-20) + 4 NZ u + 4u` (REVIEW M5) |
| G-ZB | the root of BDP Eq. (59) | `3.96` at `K = 2.864`, to the printed figures (`FIRST_HEAT1_STAKE.md` line 174) |
| G-ODE | the tail equation against the walk's own frames continued on `edges_tau` from `60` to `120`, source zero, per line and row at the primary width: the terms times `2^k` for `k` in the window `[floor(log2(1/I)) - 2, ceil(log2(1/I)) + 2]` and `k = 0`, with `I` the row's `integral of r_perp` over `[60, 120]` at the staked strength (printed). Derivation of the window: the commutator's part goes as `kappa (r_perp - r_p) n`, and `n` is washed by `exp(-2^k I)`, so the part goes as `2^k I exp(-2^k I)`, largest at `2^k = 1/I` (REVIEW_ADDITIONS M5). The commutator's part is printed at every `k`, and the `k = 0` row is printed on the staked structure (M6) | the increment of the Richardson `f` over `[60, 120]` equal to the equation's within `e(walk) + e_T` at the smallest `k` of the window whose commutator's part exceeds `10` times that tolerance; **red if no `k` of the window clears it** |
| G-TAIL | the tail at steps `1/4` and `1/8` on every rung | green when `|t_1/8 - t_1/4|` is below G-TAIL0's bound; above it, the contraction from step `1/2` to `1/4` over `1/4` to `1/8` at least `8` (fourth order's `16`, second order's `4`; REVIEW S9). `e_T = |t_1/8 - t_1/4| / (15 |net|)` |
| G-TAIL0 | the tail with every term off | the net moves by at most `48 N_T u M`, `N_T` the steps, `M = 1` (the read's eight rounded operations in each of four stages, in two sectors, each within `u M`) |
| G-ERRATA | `(omega / z_B)(M / 1e10)(m-bar^2)` at `omega = 0.186`, `m-bar^2 = 2.603e-3` | `78` and `227` at `z_B = 4` (to the nearest integer), `79.5` and `232.0` at `z_B = 3.916` (half a unit of the last figure), the errata's row 1 |
| G-K | the new kind's kernel on every table of the read | its `OUT` records equal the referee's (kernel mode) in every bit |
| G-PLAT | the referee in platform mode | equal in every bit to the module's general path (`dl2_wash1.rs`) on every table |
| G-ARITH | the host's closed forms and the tail against the Rust referee | relative `64 x 2^-52` for a closed form, and that times the step count for the tail |
| G-REC | each string, from its file and line | `FRAME_JOIN1_STAKE.md` line 38 `2.24`, `2.864`; line 39 `8.94`, `11.43`; line 40 `50.18`, `64.2` (each against `K m_j / m1` to its printed figures); `FIRST_HEAT1_STAKE.md` line 174 `3.96`; the errata row 1 `78`, `227`, `79.5`, `232.0`; `NOTES.md` line 134 `2.6030e-3`; `FIRST_HEAT3_CELL_RESULTS.md` at `a231b57c` ("The width's row") `2.8641865924810377`, `1.7078e16`, `0.03936503864352331`; `A2_READ1.txt` line 14 `+1.2540024e-3`; `CELL_WIDTH1_RESULTS.md` lines 19 and 22; `LANE_W_LOG.md` (G-A) `+1.1526611e-3`, `+2.7844839e-3`; the paper's `0.186`, `106.75`, `1e10`, `3` against `dl2_wash1_runs/SOURCE.txt`, written from the PDF before the build |

**Plants.** Each is nonzero in the sector the plant acts on, and its gate fails if the plant passes (M-PLANT-SECTOR,
M-PLANT-OBS).

| plant | fault | gate | failing number |
|---|---|---|---|
| P-OFF-ON | `Delta W_1` left on at `2^-30 c_1` in G-OFF's run | G-OFF | `w_p` differs in bits from `w` at every grid point with `z >= z_B` |
| P-DOUBLE | a term doubled in the module | G-QUAD | the trapezoid is `2` times the host's closed form, off by relative `1.0` |
| P-PROJ | the projector dropped: `om_perp` set equal to `om_p` in G-GEN's run | G-GEN | both sectors start at `(eq, eq, 0)`, so `B - eq = 0` until a read has moved it; from the first frame at which `B != eq` and `om_p > 0`, `B` moves by `(B - eq)(exp(-om_p) - 1)`, where lane W's `B` is untouched (REVIEW_ADDITIONS S1) |
| P-ONSHELL | the factor `m1 / m_j` dropped from the on-shell term | G-ONSHELL | the integral is `m_j / m1` times `3 pi K_j / 8`: off by `2.99` and `21.4` of it |
| P-SWAP | G-PATH (a)'s term put on `p` in place of `perp` | G-PATH | `A` differs in bits from the first frame with `z >= z_on` |
| P-PROJ-INV | `Q = P` where G-FORM asks for `Q = I` | G-FORM | `B - eq` stays `0.1` against `0.1 exp(-1/6) = 0.0846` |
| P-ZB59 | Eq. (62) in place of Eq. (59) | G-ZB | `2.86` against `3.96` |
| P-ODE-SIGN | the commutator's sign flipped in the tail equation | G-ODE | off by twice the commutator's part, at least `20` times the tolerance at the `k` the gate reads |
| P-RK2 | the midpoint method labelled fourth order | G-TAIL | the contraction near `4` against the edge `8` |
| P-TAIL0 | the tail's washout left on in G-TAIL0's run | G-TAIL0 | the net moves by about `c_1 / 60` of the `p` share, far above `48 N_T u` |
| P-ZB | `z_B = 3.96` in place of `4` in G-ERRATA | G-ERRATA | `229` against `227` |
| P-K | the kernel's last `OUT` word replaced by its next `f64` in the comparison | G-K | one word differs |
| P-PLAT | the platform referee reads `om_perp` from the next frame's entry | G-PLAT | from the first frame where `om_perp` changes from one frame to the next (every frame past `z_on,j` on `edges_tau`, where the frames' width falls as `1/z`), `B` moves by `(B - eq)` times the difference of two unequal factors; `B` differs |
| P-ARITH | one closed form's last bit flipped in the host | G-ARITH | `2^-52` relative, against agreement asked to `64 x 2^-52` of the referee's own value, read in bits (S2) |
| P-REC | `2.24` read as `2.25` | G-REC | the strings differ |

If a plant passes its gate, the gate is not admitted, and the amendment that answers it is committed alone before any read.

## 5. Printed beside, deciding no branch

- **S-R1**, BCST's case-(a) limit (`r_perp = 0`, the term `m1^2` on `p`), and **S-1F**, the textbook single-flavour form
  (`Q = I`, `m-bar^2`, `z_on = z_B`), each with its `R2` and the branch it would fire.
- **S-1F with the read off against BDP Eq. (136)**: the ratio of the finals with and without `Delta W` against `exp(-integral from
  z_B of Delta W)`; they agree only where the excess is frozen past `z_B`, so it is a printed comparison, not a gate.
- Every line's rows at `F_susy = 3` and at `F_susy = 1`; with `sqrt(108.75 / g*)`; with `z_on,1 = 1`; at `a = 1` and `a =
  3.53` (at `3.53` "on H0's first frame, which at this width overfills the record's capacity"); each with its branch.
- The two exponents restated from one stated `z_B` (G-ERRATA), and with `m1^2` in place of `m-bar^2`.
- The heavy masses against the condition for neglecting the term, `M << 1e14` GeV (BDP page 30; Giudice et al.): `M / 1e14`
  and `M / 1e15`, and the lighter states' `M_j`.
- Per row: `c_j`, the integrals of `r_p` and `r_perp` over `[z_on, 60]` and `[60, Z_T]`, the end states' `p` and `perp`
  shares and the common excess with the terms off and on (what the coupled form would differ on), `e_T`, `e_rest`.
- **The count (S1).** Three lines read (six rows at one width). Shown, each deciding nothing: 2 limits and the Eq. (136)
  comparison; 6 rows times 4 variants (`F_susy = 3`, `F_susy = 1`, `108.75`, `z_on,1 = 1`); the 6 rows at 2 more widths: 38
  branch rows.

## 6. Instrument, named here and built only after the freeze

- **The module** is a Rust example, `engine/crates/holon-baryo/examples/dl2_wash1.rs`, built from public functions
  (`walk::source`, `geomspace`, `tick_data`, `two_sector::edges_tau`, `TauLadder`, `SOURCE_SHARE`) and the record's trapezoid
  copied verbatim, with the general path's EVOLVE of section 2 and the tail. The pinned files (`walk.rs`, `two_sector.rs`,
  `lib.rs`, `standard/registry/cosmos.frame.json`, `cosmos.frame_join.json`) are not edited.
- **The kernel tier** is a fork of lane W's certified kernel (`488faa8a`, or its certified successor at the build), as the rule
  for a new tier has it: one walk unit with the EVOLVE of section 2 on pages of its own, calling TS's `$ts_read` and the
  kernel's `$a_exp` unchanged, its referee a twin module of `holon-kernel-ref`'s `Ts` in kernel and platform modes. It is
  specified by an amendment to `SPEC_S1X_AMEND8.md`, committed alone before the build, naming crate 4's new file, its
  `wframes` modes for the tables `om_p`, `om_perp`, `sv`, and its DIGESTS rows, as FIRST-HEAT-3's A2 amendment did
  (`48e8e67e`); its gates G-K, G-PLAT and G-GEN, each with its plant.
- **The tail** is host arithmetic with the Rust referee (G-ARITH), as Richardson is: past `Z1` the walk's own frames number
  `n_M z^2` an e-fold (about `2.3e7` a rung at `z = 600`), and the tail runs to `Z_T = 1.97e6`; G-ODE ties its equation to the
  kernel's frames on `[60, 120]` (S7), with its `k = 0` row printed on the staked structure.
- **Which washout lies where (REVIEW_ADDITIONS M6)**, at the cell and `F_susy = 2`, in e-folds (arith):

  | row, line | on the kernel (`z < 60`) | in the host's tail (`z > 60`) |
  |---|---|---|
  | `p`, every row: `Delta W_1` from `z_B` | `0.514` | `0.0363` |
  | S-O2: the second state's on-shell washout (`z_2 = 15.0` at `z = 60`) | `13.47` less about `1.0e-3` | about `1.0e-3` |
  | S-O2: `Delta W_2`, L-zB / L-1 / L-3 | `8.19` / `8.12` / `2.32` | `0.579` each |
  | S-O3: the third state's on-shell washout | `30.9` (`40.9 %` of `75.63`) | `44.7` |
  | S-O3: `Delta W_3`, L-zB / L-1 / L-3 | `257.9` / `30.6` / none (`z_on,3 = 67.2 > 60`) | `18.2` / `18.2` / `16.3` |

  So the primary S-O3 row on L-3 is in the main a host integration of the tail's first-order equation; the kernel carries its
  window `[z_s, 60]`, and G-ODE ties the equation to the kernel's frames.
- **Off the device.** The research lead's brief for this campaign: no graphics card.
- **The host** is `engine/kernel/dl2_wash1.mjs`: the tail, G-ZB, G-ERRATA, G-ARITH, G-REC, the branches.
- **The run.** Every build and run goes through the scheduler:
  `~/.local/bin/grace-sched run --owner holon --kind "<what>" --peak <GB> --priority low --wait 86400 --timeout <s> -- nice
  -n 19 <cmd>`, its measured peak declared, at most two threads, one job at a time. The scheduler's `--timeout` bounds a job
  and is never a sensor (M-IDLE-CALIBRATED-TIMEOUT). The read is made twice, in order, on the certified kernel, and the
  bytes are compared.
- **The processor cost, from the record.** A cell is `806,400` frame-steps (`n_M x 1800` frames a rung, 3 rungs, 2 sectors).
  The read is 6 cells, the beside rows about 36, the gates about 12, and G-ODE's frames on `[60, 120]` about `2.4e6` for each of
  up to 6 strengths at 6 rows: about `1.3e8` frame-steps at `22.78` ns a frame-step on lane W's kernel (XW7). The tail is about `7.9e6` fourth-order steps of a
  six-component state a rung and step size, on the host.

## 7. What each outcome states, and what is owed beside it

- **The read brackets the term.** The three lines take the `Delta L = 2` term on `perp` from its three switch-on candidates; the
  read states a branch for the term only where the three lines fire the same one, and prints the bracket otherwise.
- **W-STANDS, W-RAISED, W-BAND** on all three lines. The excess stands with the `Delta L = 2` washout of the three light masses on
  their own directions and the lighter states' on-shell washout of the orthogonal one, by BDP's form in its low-temperature
  regime, at `F_susy = 2`, in both rows. The washout link of the row moves from owed to run.
- **W-REDUCED, W-ERASED.** The factor is printed; the loop's root at the reduced excess, and the masses against `1e14` GeV, are
  the next read.
- **W-SPLIT.** The direction of `perp` within the span of `l2` and `l3` decides it; both rows printed; the flavour structure
  that fixes it is campaign 131's.
- **Owed beside every outcome (campaigns 121, 131).** The `Delta L = 2` rate below the switch-on, with the relativistic
  exchanged states and their RIS subtraction; the lighter states' own sourced excess on `perp` (FIRST-HEAT-2 E1, short by `580`
  and `10.8` when filled); a walk on the physical densities, where the coupled form applies; the three-flavour walk, of which
  the two rows are the two-flavour cuts; `F_susy` beyond the supersymmetric limit, and its cross-check against Plümacher's
  Eqs. (D.7), (D.8); the slepton share in the record's `K` (`SUSY.md` row 9); campaign 119's
  filling under the terms.

## 8. Prior art

- The form and its coefficient: Buchmüller, Di Bari and Plümacher, hep-ph/0401240, Eqs. (59), (130), (131), (132), (135),
  (136); Giudice, Notari, Raidal, Riotto and Strumia, hep-ph/0310123.
- An excess protected on the direction the decaying state couples to from a `Delta L = 2` term on an orthogonal one: Barbieri,
  Creminelli, Strumia and Tetradis, hep-ph/9911315, section 4, case (a), and Eq. (3.10). Protection from the `Delta L = 1`
  washout of a state on an orthogonal direction: Engelhard, Grossman, Nardi and Nir, hep-ph/0612187, Eq. (13) (`PRIOR_ART.md`
  C16). A row that reads the protection is a convergent finding with them, credited by name.
- `PRIOR_ART.md` line 397 owes a targeted search of heavy-neutrino leptogenesis with `Delta L = 2` washout above `1e14` GeV;
  it is made before any page states the read as new.

misfits: M-SOLVED-THEN-PREDICTED, M-BAR-FROM-THE-READ, M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR, M-REGIME,
M-FIRST-VIOLATION-ONLY, M-IDLE-CALIBRATED-TIMEOUT, M-LOOP-BLIND, M-COND-PROBE, M-HOMOG, M-JOINT-PASS-REGION,
M-HUGE-TIMES-TINY, M-RESERVE-BREACHED

- **M-SOLVED-THEN-PREDICTED.** `A_th` and the errata's exponents were on the record before this stake; it predicts neither. The
  drafter's arithmetic at the staked point and the forecast are stated at the top.
- **M-BAR-FROM-THE-READ.** The edges are `0`, `1`, the record's `1/1.15`, the record's `1 %` ceilings and the measured errors.
  None comes from a value of this stake.
- **M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR.** Every gate has a plant with its failing number (section 4), each in the
  sector its gate reads: the tables (P-OFF-ON, P-DOUBLE, P-ONSHELL), the `perp` channel (P-PROJ, P-SWAP, P-PROJ-INV, P-PLAT), the root
  (P-ZB59), the tail (P-ODE-SIGN, P-RK2, P-TAIL0), the closed forms (P-ZB, P-ARITH), the kernel's records (P-K), the strings
  (P-REC). Each row has five read branches, and each line six.
- **M-REGIME.** Each term carries its regime: the low-temperature form from BDP's own condition, the lighter states' on-shell
  washout in the record's form, the coefficient carried by its own closed form, `F_susy` counted in the supersymmetric limit
  with the record's quantum-statistics normalisation (`3` with Boltzmann statistics, beside); the switch-on on `perp` bracketed
  by three lines, not chosen. The owed remainders are named.
- **M-FIRST-VIOLATION-ONLY.** Every gate prints every red row.
- **M-IDLE-CALIBRATED-TIMEOUT.** The scheduler's `--timeout` bounds a job and senses nothing.
- **M-LOOP-BLIND.** "Loop" names the record's closed iteration of the join and program loops; no holonomy is read.
- **M-COND-PROBE.** "Inside" names an interval; no read is conditioned on another.
- **M-HOMOG.** Contacted only by the scheduler's path (`~/.local/bin`); nothing is placed in space.
- **M-JOINT-PASS-REGION.** The line's two rows read one object at two embeddings, and the line takes their common branch or
  W-SPLIT; every pair of rows falls in exactly one.
- **M-HUGE-TIMES-TINY.** `exp(-om)` underflows to `0` on frames where a washout is complete, which is the exact solution; the
  tail's `c / z^2` and the read's `kappa` are integrated in `z` with steps of `1/4`, where every rate times the step stays below `0.35`
  (`kappa / 4 = 0.0098`, `c_3 / (4 x 60^2) = 0.114`, the third state's own washout at its peak about `0.21`, arith); no product of a huge and a tiny number is formed.
- **M-RESERVE-BREACHED.** `K = 64.2` enters only as the lightest heavy state's own washout of `perp`; the reserve of
  `FRAME_JOIN1_STAKE.md` line 40 is named in "Seen", and the research lead ruled on 2026-12-13 ("Of course") that this stake may
  use `K = 64.2` for that; the blind crossing was read before this use.

witness: `CIRISHolon.StraightLine.step5_no_change_no_matter`
