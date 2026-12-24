# Convergence of delta_j(mu) on the cube K and the cell V: the argument, and what it needs

Marks: PROVED (algebra/analysis from the code's formulas), VERIFIED NUMERICALLY (digits given), CONJECTURE.
Units for G and constants: 1/(16 pi^2). Convention: gd_j = out0 - out_Bj is the code's sphere integrand (out0 = (1/2)tr[S(Z)-S(1)]/(Z-1),
out_Bj = -Re[i(c_j(p)-c_j(-p)) 0.5/v_j]); the stake's delta_j = A - B_j = -(1/(2 pi)^3) Int gd_j d^3 l.
Scripts beside this file: scan.py (resonance scan), contact0/1/2.py (origin contact), exact.py (referee batches), origin_ball.py, origin_series.py,
sub2.py (next order), face.py, facescale.py, chk0.py (origin local form vs referee), cov3..cov8.py (cyclic covariance).

## 0. Verdict

THEOREM, conditional on one identity that is verified numerically but not proved symbolically (D, section 3), and on the node list of geo/nodes.
For K and for V: delta_j(mu) -> X exists for each j, the three limits are equal, and

  X = -[ (1/(2 pi)^3) PV Int_region gd_j^(0)(l) d^3 l  +  1/(24 pi^2) ],     1/(24 pi^2) = (2/3)/(16 pi^2),

with gd_j^(0) the mu = 0 pointwise limit of the integrand and PV a spherical (or any cubic-symmetric) exclusion around l = 0.
The second term is a contact constant at l = 0 that is NOT zero and NOT regulator-free in general: it equals 2/3 only because the stake's regulators
(Z = e^{-3mu}, Z_B = e^{-1.8mu}, p = 0.8 mu) satisfy 1.8^2 + (3*0.8)^2 = 3^2. The correction is delta_j(mu) = X + 0.60 mu ln(1/mu) + O(mu), the same on the three axes;
the axis differences are O(mu^2) up to a logarithm.
The earlier shorthand "G_delta = 0 at l = 0, so nothing is left there" is correct for the logarithm but not for the constant. This changes item 4 of the request: the limit is not a single
regulator-free integral; it is that integral plus the contact constant.

## 1. Every singular point of the closed region (K or V), as mu -> 0

Resonance means a vanishing denominator of c_part/c_hole: Z e^{i w_B} - e^{-i Om} (particle) or e^{i Om} - Z e^{-i w_B} (hole), with Om in [0,pi] the electron quasi-energy of U(k),
k = p - l, and w_B = 2 asin sqrt(1 - s(l/2)^2) in [0,pi]. With |Z| -> 1 this needs w_B + Om = 0 or 2 pi, i.e. (w_B = 0 and Om = 0) or (w_B = pi and Om = pi). (PROVED, w_B <= pi, Om <= pi.)
The pref factor 1/(4 sin(w_B/6)) is singular only at w_B = 0. w_B = 0 needs U(l/2) = +-1, a node in the box |k_a| <= pi/6: only the origin (nodes list: axis nodes at pi/3, off-axis theta eps at 0.2121 pi > pi/6). So:

| point | where | why singular | local degree in (r, mu) | contribution |
|---|---|---|---|---|
| origin | l = 0 (electron node at l = p) | photon soft AND electron U = +1 | A, B integrands: -3 | logarithm in A and in each B_j, equal; cancels in delta_j; leaves constant 2/3 and mu ln mu (section 2) |
| 6 face centres | l = +-(pi/3) e_a + p-shift | photon w_B = pi (s(l/2) = 0, a cusp ridge w_B = pi - 2 abs(g.d)) AND electron at U = -1 node (Om = pi): w_B + Om = 2 pi | A and B integrands: -2 (M has degree -1; A and B each bring one more 1/r) | finite mu-independent constant; corrections at most mu ln mu; never ln mu |
| 4 electron nodes k = theta eps, l = -theta eps (product of signs +1, at (+-1,+-1,+-1)*0.2121 pi) | interior | electron at U = -1 but w_B = 2.892773 not pi, so Z e^{i w_B} + 1 != 0: not resonant | degree 0 in A (direction-dependent projector pu/pl), degree -1 in B (the p-derivative of a direction function) | analytic O(1) + O(mu), nothing singular |
| photon cusp surface s(l/2) = 0 | w_B = pi surface | w_B is Lipschitz with a kink | none | no contribution beyond smooth |
| the four planes s.l = 3 theta (V only) | region boundary | planes pass through the points theta s (s with odd number of minus signs), not through any electron node (nodes are at -theta eps, even sign product), nor through the origin or face centres | none | none |

VERIFIED NUMERICALLY (scan.py, 61^3 grid of the cube, distance of w_B + Om to 2 pi Z): exact zeros only at the origin and at the six face centres (w_B = 3.141592653590 = pi and
Om_e = 3.141592653590 = pi there to 12 digits); at the four nodes w_B = 2.892773 (s(l/2) = -0.124089). All other grid minima are grid artefacts on the face ridge.
The node (2k = a s) photon soft points lie outside both regions (a = 2 theta = 0.4241 pi > pi/3), and are the origin of the tetrahedral planes (a = 2 theta, so 3a/2 = 3 theta).

### 1a. The origin: local form (DERIVED, VERIFIED to 3e-5 against the referee at r/mu from 0.05 to 50)
At l = 0 with p: w = |l| per frame, Om = 3|l - p|, rho = 3(|l| + |l - p|), and (Ward limit) Phi_out = Phi_in = -3i, So_a = Si_a = 3 i sigma_a, so
Sigma_loc = -18 alpha + 18 beta n_hat.sigma, alpha = -x/(2 w (rho^2 + x^2)), beta = -i rho/(2 w (rho^2 + x^2)), x = kappa mu.
A: out0 = -1/(4 r (r^2 + a^2)), a = kappa mu/6 = mu/2. B: out_Bj = -(3/|p|)[ rho_+ n_+j/(2 w (rho_+^2+x^2)) - rho_- n_-j/(2 w(rho_-^2+x^2)) ], n = (p - l)/|p - l|.
Referee ratio local/exact (random directions, mu = 2e-5, r from 1e-6 to 1e-3, all three j): 0.99999 to 1.00014 for out0, 0.9997 to 1.00014 for out_B.

## 2. The origin in detail

(a) PROVED: at mu = 0, gd_j^(0) = out0 - out_Bj = (1/4)(r^2 - 3 l_j^2)/r^5 = -(1/4) d_j^2 (1/r) away from 0, a pure l = 2 harmonic: zero angular average.
Hence G_delta,j = 0 exactly. From the Ward identity: the block-summed vertices at q -> 0 are the derivatives of U (Phi = -i sum_b U = -3i, So_a = -d_a U(0) = 3 i sigma_a) and Jp = Je = 3 I,
which makes T = -(hq/3) Je = 18 I and R = 1; A takes the identity part of d_Z Sigma, B the sigma_j part of d_p Sigma, and with these vertices they are the two traces of one tensor
(-1/(4r^3)) vs (1/(2r^3) - 3 l_j^2/(4 r^5)); their angular averages agree (both -1/(4r^3), G = -2), the difference is the quadrupole.
(b) PROVED: the PV constant depends on the shape of the exclusion by Int dOmega c(Omega) ln r_S(Omega), c = (1/4)(1 - 3 Omega_j^2). For any cubic-symmetric shape (ball, cube, T_d-symmetric cell)
this is (1/3) sum_j of the same, and sum_j (3 Omega_j^2 - 1) = 0, so it vanishes. Equivalently, Gauss: Int_{cube minus ball} d_j^2 (1/r) = -4 pi/3 + 4 pi/3 = 0 (each pair of faces subtends 4 pi/3).
Shape of K, of V or of any ball therefore does not matter for the origin's quadrupole.
(c) VERIFIED NUMERICALLY, contact constant. The scale-mu region contributes what the angular average of the log term does not: I_0 = Int_{R^3}[F_delta(u;1) - theta(|u|>1) F_delta^(0)(u)] d^3u.
 (kappa, |p|, xi) = (3, 0.8, 1.8):  I_0 = 0.6666665599 (L = 1600; raw pi/3 = 1.0471974), i.e. 2/3 to 1e-7.
 Same constant on the whole circle xi^2 + (3|p|)^2 = kappa^2: kappa = 3, phi = 0.2, 0.6435, 1.0, 1.4 -> 0.6666664, 0.6666663, 0.6666662, 0.6666662; kappa = 1.5 -> 0.6666666 (four angles).
 Off the circle it is regulator dependent: (3, 0.4, 0.9) 2.0530; (3, 0.8, 3.0) 0.1720; (3, 1.2, 1.8) 0.0789. The stake's numbers are on the circle. (CONJECTURE: 2/3 exactly, a rotation in the (x, v) plane.)
 Cross-check with the exact integrand over the ball |l| < R = 0.002 (origin_ball.py, quadrature scatter ~2e-4): delta ball = 0.66630, 0.66689, 0.66672, 0.66692, 0.66668, 0.66676, 0.66668 for
 mu = 8e-5 ... 1.25e-6, identical on the three axes to 1e-6: 2/3. (The ball integral is gd, delta_j = -gd.)
(d) Next order (VERIFIED NUMERICALLY, sub2.py: F_{-2}(Omega, m) extracted from the exact integrand at lambda = 1e-4, 2e-4 by Richardson, m = mu/r = 0.004, 0.008; angular integrals over S^2):
 d/dm <F_{-2}^A> = -2.99945, d/dm <F_{-2}^{B,out}> = -3.59994, same for j = 0, 1, 2 to 5 digits. So the ball integral of gd has the term +0.6005 mu ln(R/mu), delta_j has -0.6005 mu ln(R/mu)
 (conjecture: exactly kappa - 2 xi = -0.6 per unit; the A part is the (Z-1) = -x(1 - x/2 + ...) correction times the -2 ln). This is a mu ln mu term, it vanishes as mu -> 0, and it is axis independent.
 It is independent of the region's shape: the coefficient of ln mu comes from the inner cutoff r ~ mu, the region only enters through ln r_max(Omega).
 A cube-shaped (non spherical) region does not create a constant difference between axes: the differences come from the tails and are O(mu^2) (section 3).

## 3. Axis equality

Regions. K is the cube, invariant under all signed permutations. V: the four planes s.l = 3a/2 = 3 theta, s in {s: s_0 s_1 s_2 = -1}. T_d (signed permutations with an even number of minus signs)
preserves the product of signs, and the even sign flips act regularly on the four s, so the four tetrahedra are one T_d orbit; V is T_d invariant. (PROVED.)

Covariance (VERIFIED NUMERICALLY, cov3, cov6): at Z = 1, p = 0, Sigma(1,0; pi l) = R Sigma(1,0; l) R^+ to 3e-15 for R = (1 - i(sx+sy+sz))/2 (pi: cyclic relabel of the axes, (pi l)_{a+1} = l_a) and
Sigma(1,0; F l) = sigma_z Sigma(1,0; l) sigma_z to 0.0 for F = (-,-,+) (even sign flip). The scalar part (1/2)tr Sigma(1,0;l) is identically 0 (1e-15). At Z != 1 the defect is exactly linear in x: 0.144 x
(7.2e-3, 3.6e-3, 1.8e-3, 9.0e-4 for x = 0.05 ... 0.00625). With p != 0 the cyclic image is NOT a conjugation of Sigma by an l-independent unitary (scalar part differs by 1e-4..1e-3 at |p| = 0.03,
and the commutator fit fails): the stake's "p-dependent unitary" holds for the relabelled beat as the cyclically SHIFTED list, not pointwise for the same list. What does hold:

Identity D (VERIFIED NUMERICALLY): let b_j(l) = (i/3) d_{p_j} c_j(Z=1, p=0; l) be the regulator-free B integrand. Then
  b_{j+1}(pi l) - b_j(l) = d(l)  with d independent of j
(relative spread over j: 5.9e-8, worst of 30 random l, limited by the finite difference eps = 1e-5).

Consequence (PROVED from D): applying D at l, pi l, pi^2 l and using pi^3 = 1 gives d(l) + d(pi l) + d(pi^2 l) = 0. Since the regulated region (with the spherical exclusion at 0) is pi invariant,
Int d = (1/3) Int [d(l) + d(pi l) + d(pi^2 l)] = 0. The A part of gd is j-independent. The contact constant (2/3) and the mu ln mu coefficient are isotropic (section 2). The face centres contribute no contact term
(domination below). Therefore X_0 = X_1 = X_2. PROVED given D.

Finite mu (VERIFIED NUMERICALLY, cov7, cov8): the pointwise spread of d_j(l; mu) over j scales as mu^2 at fixed l (0.1736, 0.0441, 0.0111, 0.00277 for mu = 0.04 ... 0.005, each x 1/4); near the origin it is
about (0.1 to 0.4) mu^2 / r^2 with a slow drift (the drift gives the extra |ln mu|). So |delta_j - delta_k| = O(mu^2 |ln mu|): consistent with the measured 0.156 mu^2 |ln mu|. The exponent of the log is not
resolved by this pointwise test, the coefficient 0.156 is the lead's measurement and I did not re-derive it.

## 4. Convergence proof (what each piece needs)

Write delta_j(mu) = -(1/(2 pi)^3) Int gd_j(l; mu). Cut the region into balls around the 11 points of section 1 and the rest.
(R) Away from the 11 points gd_j(l; mu) is real analytic in mu at fixed l (denominators bounded below; Z e^{i w_B} - e^{-i Om} stays away from 0 uniformly on a compact set), and the pointwise limit exists. Dominated: |gd| <= C. PROVED.
 The region boundary and the cusp surface w_B = pi cost nothing (continuous integrand).
(F) Face centre, and its half ball cut by the face: |gd_j(l; mu)| <= C/(|d| + mu)^2 uniformly in the ball. PROVED from the local form: the denominators are x + i Lambda, -x + i Lambda with
 Lambda = |Je(p - d)| + 2|g.d| >= c|d| - C|p|, and x = kappa mu > 0 bounds |x + i Lambda| from below by c(|d| + mu); the n_hat difference quotient is bounded by C/|Je(p - d)| <= C/mu inside |d| < mu.
 Degree -2 is integrable in 3D, so dominated convergence gives lim Int_ball gd_j = Int gd_j^(0) with no extra term. The corrections: expand F = F_{-2} + F_{-1} + ...; Int d^3 d F_{-2} = mu Int d^3 u F_{-2}(u, 1) gives
 a constant, a term mu ln(1/mu) times the angular integral of the next Taylor term over the HALF sphere (inward from the face), and O(mu). A logarithm ln mu without the prefactor mu, or a term that fails to vanish
 as mu -> 0, cannot occur. VERIFIED NUMERICALLY: referee integrand at face + r n: A and B_0 fall by 100 per decade of r (r = 1e-3 .. 1e-5, mu = 1e-9) for inward, random and tangential directions
 (A: 103, 100.3 | 100.0, 100.0 | 100.3, 100.0). Half-ball (delta_0 >= 0 side removed) integrals of the exact integrand at the +x face centre, R = 0.004, mu = 2e-5, 1e-5, 5e-6:
 A = -0.016780, -0.017246, -0.017483; B = (-0.035075, 0.000074, 0.000054), (-0.035813, 0.000075, 0.000054), (-0.036188, 0.000075, 0.000055);
 gd = (0.018295, -0.016854, -0.016834), (0.018567, -0.017321, -0.017300), (0.018705, -0.017558, -0.017538): successive differences halve (ratio 0.51 to 0.50). The peak moves in/out of the region by 0.8 mu for j = 0
 and the data show no jump, as the domination predicts. Each face has different individual values per axis; only the T_d sum is symmetric.
(N) The four U = -1 electron nodes: M is bounded, direction dependent (degree 0); the p-translation of the integral over a ball with the node in the interior is smooth in p (derivative = boundary integral), so
 their contribution is analytic: constant + O(mu). Referee: B_0 grows like 1/r near the node (the d_p of a direction function), A is bounded. PROVED up to the smoothness remark; B integrable.
(O) Origin: gd = F_{-3} + (degree >= -2 terms). The latter are dominated (degree -2) and converge to their pointwise limit. F_{-3}: Int_{|l|<R} F_{-3}(l; mu) = Int_{|u|<R/mu} F_{-3}(u; 1) d^3 u -> I_0
 + PV(spherical) with I_0 the contact constant and error O(mu/R) (section 2a-c). PROVED, given the local form (derived from the code; ratio to the referee 1 +- 3e-5) and the evaluation I_0 = 2/3 (numerical).

## 5. The regulator-free formula

X = lim delta_j = -[ (1/(2 pi)^3) lim_{eps->0} Int_{region, |l| > eps} gd_j^(0)(l) d^3 l + 1/(24 pi^2) ],
 gd_j^(0)(l) = (1/2) tr d_Z Sigma(Z, 0; l)|_{Z=1}  +  Re[(i/3) d_{p_j} c_j(1, p; l)|_{p=0}],
 c_j = (1/2) tr(sigma_j Sigma), Sigma the total (loop + contact) of sigma_total_band at l, and the contact term does not depend on Z (drops from the first), enters the second as its p derivative.
The pieces are analytic differentiations of the closed forms c_part/c_hole (Z-derivative of cu, cl; p-derivative acting on k = p - l, the band projectors and the vertices): no regulator ladder.
Because of identity D one may replace gd_j by (1/3) sum_j gd_j (so the integrand can be taken T_d-symmetric and X is a single number).
Cubature notes (no evaluation done): the integrand has a quadrupole 1/r^3 at the origin (use spherical shells and angular quadrature, the angular average must be taken first), 1/r^2 cusps with a direction-dependent
(g.d, Je d) structure at the six face centres (polar map centred on each, the half ball for the cut), a 1/r direction discontinuity at four interior points, and a Lipschitz kink along the surface s(l/2) = 0.
A tensor-product Gauss rule converges algebraically only, at best 1e-3 relative; an adaptive rule with polar maps at 11 points and kink-aware splitting along s = 0 is what 1e-5 requires. The contact constant 2/3 is exact
only on the regulator circle; with the stake's values it is the number above.

## 6. What remains open
- Identity D is verified (6e-8 relative, 30 points) but not derived. A derivation would write Sigma_beat(p; l) with the cyclic shift in terms of the shifted list and the wrapped block pairs; the observed j independence says
 the p-dependent conjugation acts only on the antisymmetric (vector) part in a j-independent way.
- The 2/3 on the regulator circle and the value 0.6 of the mu ln mu coefficient are numerical, with 1e-7 and 1e-3.
- The statement that nothing else is resonant rests on the node list (36 nodes, Singular) and the 61^3 scan; the scan is a grid, the list is the proof.
- The axis difference 0.156 mu^2 |ln mu| was not reproduced; only the mu^2 scaling of its pointwise source was.
