# REPORT3: identity D derived, the origin's contact constant in closed form, and the fold region F

Marks: PROVED (derivation in the text, and each step checked by a script to the digits given), VERIFIED NUMERICALLY, CONJECTURE.
New scripts: port.py (python port of sigma_total_band for any list; agrees with the referee to 1.3e-15), shift1.py, shift2.py (shift lemma),
derivD.py (D and the pair identity), contact0.py (numerical contact constants), plus the earlier ones.
Result in one line: D is a coboundary, d(l) = T(pi l) with T a difference of cyclic images of wrapped block pairs, so it integrates to zero on any cyclic-invariant region,
not a total derivative and not a commutator; the contact constant is exactly 2/3 + ln[kappa^2/(xi^2 + (3p)^2)] (units 1/(16 pi^2)); and for F the verdict is THEOREM with D no longer an assumption.

## 1. Identity D, derived

Notation. L = [B0, B1, B2] = [F(2,0,1), F(1,2,0), F(0,1,2)], U(k) = B0 B1 B2 (matrix order). k = p - l. Out vertex: prefix at p, suffix at k; in vertex: prefix at k, suffix at p
(sub_terms(l, k) and sub_terms(-l, p)). The loop is Sigma = sum over block pairs (bo, bi) of V^o_bo M_{bi-bo} V^i_bi (V^o, V^i = the scalar and spatial vertices of the block, with the signs of loop_impl_w),
M_d = pu c_u(d) + pl c_l(d); plus the contact. F3(P) := B2(P) = F(0,1,2) at momentum P, W(P) := B0 B1(P) = U(P) F3(P)^{-1}.

Step 1 (relabel, trivial symmetry; PROVED, VERIFIED 2.5e-15 and 3.8e-15 at Z = 1, 0.93). Let pi relabel the axes a -> a+1 in every step and in the momenta, R = (1 - i(sx+sy+sz))/2 (R sigma_a R^+ = sigma_{a+1}).
Then Sigma_{pi L}(pi p; pi l) = R Sigma_L(p; l) R^+ for every list L, every Z. For the beat, pi L = [F(0,1,2), F(2,0,1), F(1,2,0)] = [B2, B0, B1] =: L' (the last frame moved to the front); numerically
|Sigma_{pi L} - Sigma_{L'}| = 0.0.

Step 2 (the wrapped photon propagators; PROVED from c_part/c_hole). With N = 3, a = Z e^{3iw} - lu, for d >= 1:
 c_u(d) = pref e^{-iwd}[1/lu + 1/a] = (Z/lu) c_u(d - 3),  c_l(d) = (Z/ll) c_l(d - 3).
So M_d = Z U(k)^{-1} M_{d-3} for d = 1, 2 (U^{-1} = pu/lu + pl/ll), i.e. M_{d-3} = Z^{-1} U(k) M_d.

Step 3 (the shift lemma; PROVED, VERIFIED to 3e-15, 3.3e-15, 7.5e-15 at random Z, P, l with the untwisted conjugation failing by 2.2, 2.2, 0.11). Move B2 to the front. Writing every vertex
as (prefix)(inner)(suffix), for a step in B0 or B1 the new prefix gains F3(p) on the left and the new suffix loses F3(k) on the right; for a step in B2 the prefix W(p) disappears and W(k) appears after it.
Hence the out vertices of B0, B1 become F3(p) V F3(k)^{-1}, those of B2 become F3(p) U(p)^{-1} V U(k) F3(k)^{-1}; the in vertices become F3(k) V F3(p)^{-1} and F3(k) U(k)^{-1} V U(p) F3(p)^{-1}.
The new bands are those of F3 U F3^{-1}, so M'_{d'} = F3(k) M_{d'} F3(k)^{-1}, and the pair differences change by d' = d - 3 when only bi = B2, d' = d + 3 when only bo = B2 (Step 2 converts them).
The U(k) factors cancel (M commutes with U(k)). Result, exact:

  Sigma_{L'}(Z, P; l) = F3(P) [ Sigma + Delta ] F3(P)^{-1},
  Delta = (Z^{-1} Sigma_{i2} U(P) - Sigma_{i2}) + (Z U(P)^{-1} Sigma_{o2} - Sigma_{o2}) + (U(P)^{-1} Sigma_{22} U(P) - Sigma_{22}),

where Sigma_{i2} = pairs with bi = B2, bo in {B0, B1}; Sigma_{o2} = pairs with bo = B2, bi in {B0, B1}; Sigma_{22} = the (B2, B2) pair PLUS the B2 pair terms of the contact (the seagulls and the other blocks'
contact terms are untouched). At Z = 1, P = 0, Delta = 0.

Step 4 (D). Take p = eps e_j, so P = pi p = eps e_{j+1} =: eps e_a. Then F3(P) = exp(-i eps sigma_a) (only axis-a steps are non-trivial and they commute) and commutes with sigma_a, U(P) = exp(-3 i eps sigma_a). Combine Steps 1 and 3:
 c_{j+1}( Sigma_L(pi p; pi l) ) = c_j( Sigma_L(p; l) ) - c_{j+1}( Delta(pi p; pi l) )   EXACT, any Z, any eps.
Evaluating c_a(Delta) with U = cos 3 eps - i sin 3 eps sigma_a (VERIFIED against the direct matrix to 1e-10, all three axes):
 c_a(Delta) = Z^{-1}[cos 3eps c_a(Sigma_{i2}) - i sin 3eps t(Sigma_{i2})] - c_a(Sigma_{i2}) + Z[cos 3eps c_a(Sigma_{o2}) + i sin 3eps t(Sigma_{o2})] - c_a(Sigma_{o2}),   t = (1/2) tr.
(Sigma_{22} drops out: sigma_a commutes with U.) In the readout i (c(eps) - c(-eps)) 0.5/v, v = sin 3eps -> 3 eps (the same for every axis), at Z = 1, eps -> 0, only the sin-terms and the O(eps) parts survive:

  D:  b_{j+1}(pi l) - b_j(l) = d(l) := T(pi l),   T(l) := (1/2) tr[ Sigma_{o2}(l) - Sigma_{i2}(l) ] at Z = 1, p = 0,

independent of j because Sigma_{o2}, Sigma_{i2} are evaluated at p = 0. VERIFIED NUMERICALLY (derivD.py, four random l): d_j = (-0.0623328, -0.0623328, -0.0623328) with T(pi l) = -0.0623328;
0.0040753 / 0.0040753; 0.0013118 / 0.0013118; 0.1202251 / 0.1202251 (all three j equal to 7 digits).

What d is. Neither a total l-derivative nor a commutator term: the commutator [sigma_a, Sigma_{22}] drops out by trace; d is the trace of the cross terms between the frame that is moved (B2) and the other two,
the bookkeeping for the wrapped pairs (bo, bi) = (2, 0), (2, 1) (T has + sign) and (0, 2), (1, 2) (- sign).

Why it cancels (PROVED). At Z = 1, p = 0 the twist is trivial pair by pair: every pair term satisfies P^{L'}_{n(bo), n(bi)}(Lambda) = P^L_{bo,bi}(Lambda), n(b) = b + 1 mod 3. With Step 1:
  P_{b+1, b'+1}(l) = R^+ P_{b,b'}(pi l) R   (VERIFIED 6.7e-16 ... 1.6e-16 for all eight pairs tried).
Hence P_{0,2}(l) = P_{2,1}(pi l), P_{1,2}(l) = P_{2,0}(pi^2 l) (traces), and
  T(l) = [P_{20}(l) - P_{20}(pi^2 l)] + [P_{21}(l) - P_{21}(pi l)]  (P_{bo,bi} = (1/2) tr of the pair term).
T is a sum of coboundaries f - f o pi^k. Therefore (i) sum_{n=0}^{2} T(pi^n l) = 0 at every l (VERIFIED 0 to 1e-12), and (ii) Int_region d = Int_region T(pi l) = 0 for ANY region invariant under pi,
including the spherical principal-value exclusion at l = 0 (the pieces are individually integrable away from the singular points; the PV is pi-invariant). The cancellation is therefore:
pointwise for the three-copy sum, after integration over a cyclic-invariant region for d itself. Invariance under pi is all that is used (no need for T_d).
Conclusion: X_{j+1} = X_j for any pi-invariant region (K, V, F, ...). D is no longer an assumption.

Finite mu (PROVED statement, numerics): the exact formula for c_a(Delta) above holds at any (Z, eps). Its Z- and eps-dependence is explicit: the a-independent part is the same T; the a-dependence enters through the
O(eps) odd parts of c_a(Sigma_{i2,o2})(eps) and t(...)(eps) times (Z^{-1} - 1), sin 3 eps; VERIFIED NUMERICALLY (cov7, cov8 of REPORT2): the pointwise spread over j scales as mu^2.

## 2. The origin's contact constant, in closed form (PROVED)

Local form (REPORT2, 1a): A: F_A = -1/(4 r (r^2 + a^2)), a = kappa mu/6. B_out j: B(l) = (3/|p|)[g_+(l) - g_-(l)], g_±(l) = rho_± n_{±j}/(2 r (rho_±^2 + xi^2)), rho_± = 3(r + |l ∓ p|), n_{±j} = (±p - l)_j/|l ∓ p|,
mu = 1, xi = Z_B exponent, P = |p|, and F_delta = F_A + B.
I_0 := lim_{Rc -> inf} Int_{|l| < Rc} F_delta d^3 l (the angular averages of the quadrupole vanish shell by shell, so no subtraction is needed).
 A: Int_{|l|<Rc} F_A = -(pi/2) ln((Rc^2 + a^2)/a^2) -> -(pi/2) ln(36 Rc^2/kappa^2).
 B: l -> -l maps g_- to -g_+, so Int B = (6/P) Int g_+. Bipolar coordinates r1 = |l|, r2 = |l - p|: d^3 l = (2 pi r1 r2/P) dr1 dr2, n_j = (P^2 + r2^2 - r1^2)/(2 P r2), and the cutoff |l| < Rc is r1 < Rc. With u = r1 + r2, v = r2 - r1 in [-P, P]:
 Int g_+ = (3 pi/(2 P^2)) Int du dv/2 · u (P^2 + u v)/(9 u^2 + xi^2) = (3pi/(2P^2)) [ P^3 Int_P^{2Rc} u du/(9u^2 + xi^2) + P^3/27 ] + O(1/Rc)
 = (pi P/12) ln(36 Rc^2/(9P^2 + xi^2)) + pi P/18  (the P^3/27 is the strip u in [2Rc - P, 2Rc + P] where the cutoff truncates the v-range and the odd term u v no longer cancels).
 So Int B = (pi/2) ln(36 Rc^2/(9P^2 + xi^2)) + pi/3.
Adding: I_0 (raw) = pi/3 + (pi/2) ln[kappa^2/(xi^2 + 9 P^2)]. In units of 1/(16 pi^2) (factor 2/pi):

  C_0(kappa, xi, p) = 2/3 + ln[ kappa^2/(xi^2 + (3p)^2) ].

On the stake's readout (kappa, xi, p) = (3, 1.8, 0.8): 1.8^2 + 2.4^2 = 9 = kappa^2, so C_0 = 2/3 EXACTLY. The three numbers (Z = e^{-3mu}, Z_B = e^{-1.8mu}, p = 0.8 mu with v_j = 3p) are the Pythagorean triple (3, 4, 5)*0.6: the
B readout's complex 'mass' (xi, 3p) has the same modulus as A's (kappa, 0). Check against the numerical table of REPORT2: (3, 0.4, 0.9): formula 2.05296, numerical 2.052959; (3, 0.8, 3.0): 0.17171, 0.17197 (L = 400); (3, 1.2, 1.8): 0.07888, 0.07888;
the circle points 0.6666664 ... 0.6666666 (all equal 2/3). The general formula depends only on the modulus of (xi, 3p), not its angle; the angle is irrelevant.
The corrected statement of X: X = -[ (2 pi)^{-3} PV Int gd^(0) + (2/3 + ln[kappa^2/(xi^2 + 9 p^2)])/(16 pi^2) ].

## 3. The fold region F = { s > 0, component of 0 }, s(l) = (1/2) Re tr U(l/2)

Facts used (nodes/cell reports and checks here):
- s is invariant under C3, a transposition and the even sign flips: exact polynomial identity (nodes report item 5); VERIFIED 5.6e-16 on 2000 random points x 3 generators. F is the component of {s > 0} containing the fixed point 0, so
 T_d maps it to itself: F is T_d invariant (PROVED). In particular F is invariant under pi, so Section 1 applies.
- F lies inside the ball |l| <= 1.066 (cell report body.py, 81^3 grid, boundary radius 1.04735 on the axes, 1.0615 on (1,1,0), 1.0653-1.0662 on (1,1,1)); VERIFIED NUMERICALLY, not proved. The next nodes are at |l| = 1.154 (the four theta nodes), 2.09, ...
- At a face centre c = (pi/3) e_0: grad s = (-1.5, 0, 0) (VERIFIED, finite difference), and the stabiliser of the axis (diag(1,-1,-1), the (1 2) swap) forces g parallel to e_0 (PROVED), so the fold is tangent to the cube face.
 Locally the fold is delta_0 = -0.4308 |delta_T|^2 (VERIFIED: 0.4307, 0.4317, 0.4356 at |delta_T| = 0.05, 0.1, 0.2) and F lies on the inner side; F touches the cube only at the six centres.

Singular points of the closure of F. Resonance needs (w_B, Om) = (0, 0) or (pi, pi). On the closure w_B = 2 acos s (analytic on F, = pi on the fold).
 - w_B = 0: s = 1 with U(l/2) = +1, l/2 a node of U = +1 type in the ball: only l = 0. The photon is soft nowhere else.
 - w_B = pi: exactly the fold s = 0; the electron must be at Om = pi, i.e. k = p - l an electron node with U = -1 lying on the fold within radius 1.066: the six axis nodes l = +-(pi/3) e_a (U = -1, s = 0 there). The four theta nodes
   (|l| = 1.154, s = -0.124) are outside the closure and off the fold. No other U = -1 node lies within 1.066.
 So the singular set is the origin and six points of the boundary: the origin (degree -3, contact constant C_0 as above, mu ln(1/mu) coefficient as in REPORT2 2d, axis independent) and the six face centres, now on the boundary
 of F cut by the curved fold. The interior electron nodes are not in F, so item (N) of REPORT2 disappears.

Does the curved fold change the domination bound at a boundary resonance? No (PROVED from the local form). Near c the F-side integrand is analytic: w_B = pi - 2 s with s = 1.5|delta_0| + O(delta^2) >= 0 on F (no kink inside F),
so the denominators are x + i Lambda, -x + i Lambda with Lambda = |Je(p - delta)| + 2 s >= 0 and each term non-negative; |x + i Lambda| >= c (|delta| + mu) uniformly; the difference quotient of the direction n_hat is bounded by C/mu inside |delta| < mu.
Hence |gd_j| <= C/(|delta| + mu)^2 on F near c (a measurable subset of a ball, curved or flat, makes no difference to a pointwise bound), degree -2 < 3, and dominated convergence gives the limit with no contact term.
The region's curvature only changes the sliver between the flat half space and F (thickness 0.43 r^2): its contribution to the mu-expansion is int r dr (0.43 r^2) (mu/r^3) ~ mu, no logarithm. The coefficient of mu ln(1/mu) from the face
centre is the half-sphere angular integral of the first Taylor term, as for the cube. For j = 0 the electron node sits at delta_0 = +-0.8 mu: on the outer side of the fold for p_0 > 0, by 0.8 mu; for tangential p the node is outside F by 0.43 p^2 ~ mu^2. No new effect.

Axis equality on F: Section 1 (needs only pi-invariance: PROVED). The origin constants (C_0 and the mu ln mu coefficient) are isotropic. So lim delta_0 = lim delta_1 = lim delta_2 on F.

Verdict for F: THEOREM. For F, delta_j(mu) -> X_F with X_F the same formula as REPORT2 section 5 restricted to F (F in place of the cube or the cell), i.e.
 X_F = -[ (2 pi)^{-3} PV Int_F gd^(0) d^3 l + (2/3)/(16 pi^2) ],  delta_j = X_F + 0.60 mu ln(1/mu) + O(mu),  |delta_j - delta_k| = O(mu^2) up to a logarithm.
What is proved and what is numerical: D, shift lemma, pair identity, contact constant: proved (with scripts). Remaining numerical inputs: the local forms' derivation from the code (checked to 1e-5 against the referee), the 36-node list,
the radius bound |l| <= 1.066 for the fold region (grid), the mu ln mu coefficient 0.60 (numerical, conjecture kappa - 2 xi), and the pointwise mu^2 scaling of the axis spread. There is no gap in the logic for convergence or axis equality.
The integrand is smooth up to the boundary except at the seven points, so a cubature over F needs no kink-aware splitting along the fold (unlike the cube, whose integrand lives on both sides of s = 0).
