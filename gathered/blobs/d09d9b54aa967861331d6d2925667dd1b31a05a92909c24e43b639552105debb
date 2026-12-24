# CELL1 stake: the entropy per boundary cell of the walk, and the cell length it gives

Written before any number is computed. Module `engine/crates/holon-unify/src/cell.rs`, tests `engine/crates/holon-unify/tests/cell.rs`. Specification: ENTROPY.md sections 2, 3.1, 3.2, 4 (drafts/math). Labels: FORCED (algebra), KNOWN (credited), PUT IN (a choice).

## 1. The object fixed in advance

**The walk (row 1).** `U(q) = e^{-iX1/2} e^{-iX2/2} e^{-iX3} e^{-iX2/2} e^{-iX1/2}`, `X_j = q_j sigma_j`, the time-symmetric three-axis split walk, built as an SU(2) quaternion product `U = a0 - i a.sigma`, `cos(omega) = a0`, `n = a/|a|`. FORCED (hand algebra: the sigma_1 component of the inner factor cancels in the palindrome): `a0 = cos q1 cos q2 cos q3`, exactly. The test asserts this to 1e-12. U is 2 pi periodic in each q (the half-steps pair up), so the walk lives on Z^3 with one cell per unit of each q. The cones are the points where `a = 0`: omega = 0 at (0,0,0), (pi,pi,0), (pi,0,pi), (0,pi,pi) and omega = pi at the four others: eight cones. The test counts them.
**The naive fermion (row 2).** `H(q) = (sin q1, sin q2, sin q3) . sigma`, `n = d/|d|`, eight cones at `q_j in {0, pi}`.
**The state.** The filled band of negative quasi-energy: `P(q) = (1 - n.sigma)/2` (rank 1 of 2). It depends on `n` only, not on omega. PUT IN (ENTROPY.md 2): a unitary has no ground state; the negative-quasi-energy band is the choice. `P -> 1-P` leaves every entropy unchanged, so the sign of the band is not a free choice for the number.
**The cut.** A plane along a lattice plane, normal to axis `a`, one cell of boundary area per transverse site. Translation along the plane makes `(qy, qz)` good; each transverse momentum is one chain along the axis with the 2x2 block `P(qx; qy, qz)`. `k_a = (1/(2pi)^2) Int d^2 q_perp  S_cut(q_perp)`, S_cut the entropy of one cut of that chain (FORCED, exact for the free walk). `k1` = the mean of the three axis cuts (the frame does not distinguish an axis; the three values are reported and their spread is part of the result).

## 2. The method of record (mapping-free)

For each `q_perp`: the correlation matrix `C_{(x,a),(y,b)} = Int dq/(2pi) e^{iq(x-y)} P_{ab}(q)` (trapezoid on M points, `M` the power of two at or above `16 L`, at least 128), restricted to a block of `L` sites (a segment: two cuts), diagonalised (complex Hermitian `2L x 2L`, through the real symmetric `4L x 4L` embedding, Householder reduction and implicit QL, eigenvalues only; cost about `(4/3)(4L)^3` flops, memory `(4L)^2` doubles, at `L = 192` about 4.7 MB), `S_seg = -Sum [nu ln nu + (1-nu) ln(1-nu)]`, and `S_cut = S_seg/2`. The chain length is `L = min(Lcap, max(24, ceil(Lfac / Delta)))` with `Delta = min over q of |a|` on the chain (the sine of the quasi-energy gap; it is the inverse correlation length), `Lfac = 16`. The transverse integral is the midpoint rule on a `G x G` grid over `[0, 2 pi)^2` (never on a cone: the midpoints avoid `0` and `pi`).
**Independent second route (the corner-transfer-matrix series).** `lam = e^{-2 asinh m}`, `eps = pi K(k')/K(lam)`, `S_TI = Sum_j [ln(1+e^{-x_j}) + x_j/(e^{x_j}+1)]`, `x_j = (2j+1) eps`, `S_1D(m) = 4 S_TI` (ENTROPY.md 3.2; K by the AGM), for the naive chain with `m = sqrt(sin^2 qy + sin^2 qz)` on axis 1. The mapping is PUT IN; the correlation matrix decides it.

## 3. Convergence rule

Successive doublings agree to relative 1e-3: `|k(2h) - k(h)| <= 1e-3 k(2h)` for each of `G` (32, 64, 128, 256 as needed with `Lcap` fixed at 96), then `Lcap` (48, 96, 192 with `G` fixed at the converged grid), and `Lfac` (16 against 32 at one grid). The number reported is the last doubling, to three significant figures; the stated precision is the largest of the three last differences. If a doubling does not converge by the largest size run, the result says "not converged" and gives the trend; it is not rounded into a number.

## 4. Plants (each must pass before any k is read)

- **P1, the critical chain.** The tight-binding chain `H = -cos q` at half filling (c = 1), segment of `L` sites, `S_seg(2L) - S_seg(L) = (1/3) ln 2` to 1e-2 absolute at `L = 32, 64, 128` (a coefficient of 1/6 or of 2/3 misses by far more). The naive chain at `m = 0` (two cones, c = 2) must give `(2/3) ln 2` for the same difference, to 2e-2.
- **P2, the dimer.** The two-orbital chain with `P(q) = (1 - cos q sigma_x - sin q sigma_y)/2` (the singlet across the cell boundary): `S_cut = ln 2` to 1e-10. The same chain with the singlet inside the cell (`P = (1 - sigma_x)/2`): `S_cut = 0` to 1e-10.
- **P3, the routes.** CTM against the correlation matrix on the naive chain at `m = 0.1, 0.5, 1.0`: agreement to 1e-6 absolute in `S_cut`. The two integrated `k` (axis 1, naive, G = 64) agree to 1e-4 absolute. If they do not, the mapping of ENTROPY.md 2 FAILS and the correlation matrix alone is the record.
- **P4, the wrong sign.** The same walk with the phase of ONE outer half-step reversed (`e^{+iX1/2}` on the left, `e^{-iX1/2}` on the right: no longer time-symmetric, `a0 != cos cos cos`) must change `k1` by at least 1% of its value; the test also asserts `a0` no longer equals the product to 1e-3 at a generic point. If `k1` moves by less than 1%, the entropy does not see the sign and the result says so.
- **P5, the symmetries.** On a small grid the full-BZ midpoint sum equals the sum over the folded sector to 1e-12 for the naive row (qy <-> qz and signs), by assertion; no fold is used for the walk.

## 5. The species rule for the total k (fixed now, before computing)

`k_total = N_W w_F + N_S w_S + N_V w_V`. 
- **Fermions.** `N_W = 45` (the Standard Model Weyl fermions of one generation count times three, no right-handed neutrinos; 48 with them). `w_F = k1/8`: the computed walk entropy shared equally among its eight cones, a Weyl field being the single low-energy cone (PUT IN; the doubler reading, `w_F = k1` per Weyl, is reported as a separate alternative and is outside the band).
- **Scalars.** `N_S = 4` real (the Higgs doublet). `w_S = 0.30/(4 pi) = 0.0239` nat per cell per real scalar: Srednicki 1993 (PRL 71, 666), the sphere value for a lattice scalar, from memory, not read; plane versus sphere is not computed. Spread: x [0.75, 1.25].
- **Vectors.** `N_V = 24` (12 gauge bosons, two helicities). `w_V` = `w_S` per helicity (a minimally coupled scalar each: PUT IN, no source); spread `[0.005, 0.03]` (ENTROPY.md 4, PUT IN, no source). Susskind-Uglum contact terms are not included.
The propagated spread is the corner range: `k_lo = 45 w_F + 4 (0.75 w_S) + 24 (0.005)`, `k_hi = 48 w_F + 4 (1.25 w_S) + 24 (0.03)`, with `w_F` at its converged value (its own error 1e-3 relative is negligible against the rest). Only the fermion term is computed; the boson weights are borrowed, and the result states what share of `k_total` is computed.
Cell length: `l = 2 sqrt(k) l_Planck`, reported at `k_lo`, the central `k` (`w_V = w_S`, `N_W = 45`, `w_S` central) and `k_hi`.

## 6. Outcomes, one verdict each

| outcome | branches (exactly one) |
|---|---|
| **O1, k1** | a number to three significant figures with its stated precision, or "not converged" with the trend. No prior band is staked on the walk's value; the hand value of the naive row is 0.0944 (CTM, unverified) and P3 decides it. |
| **O2, the mapping** | P3 passes (CTM and correlation matrix agree: the mapping holds) / P3 fails (the mapping FAILS) |
| **O3, H2 (total k = 1, l = 2 l_P)** | `k_lo <= 1 <= k_hi`: H2 is inside the species spread (alive) / `1 < k_lo`: H2 excluded from below / `1 > k_hi`: H2 excluded from above |
| **O4, H-bit (k = ln 2 = 0.6931, l = 1.665 l_P)** | `k_lo <= ln 2 <= k_hi`: alive / `ln 2 < k_lo`: excluded / `ln 2 > k_hi`: excluded |
| **O5, the plants** | P1, P2, P4, P5 all pass / any fails (then no k is read) |

H2 and H-bit are not exclusive inside one spread; if both are alive, the result says the species rule does not separate them and gives the width of the band. Neither is "derived" by the fermion computation: the computed part decides only `w_F`.
