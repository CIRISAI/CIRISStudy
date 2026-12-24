# Residue of the logarithm: the six-point coefficients derived in closed form

Marks: DERIVED (algebra from the code's formulas), VERIFIED NUMERICALLY (digits given), CONJECTURE.
Scripts beside this file (python3, no cargo/GPU): lib.py (walk, vertices), jac.py (node Jacobians), local.py (limiting form + referee
ratio), ang.py (sphere integrals of the limiting form), radial.py / closed.py (1-D integrals, numeric and sympy), corner.py,
others.py, scale.py (referee scaling), jsym.py (Jacobian vs kappa), final.py (closed forms), tq.py (prints T, vertex sums).

## 1. Findings

1. DERIVED + VERIFIED. At l* = +(2pi/3)e_0 (and by symmetry the other five) the log coefficient is the angular integral over S^2 of a
   closed elementary form, and the numbers are, with L = ln 3 and unit 1/(16 pi^2):

   | quantity | closed form | value | measured (sphere, mu=1e-7) |
   |---|---|---|---|
   | G_A | (4 sqrt3 - 9)(9L - 4)/8 | -1.5247156798 | -1.52471 |
   | G_B,0 | (4 sqrt3 - 5)(4 - 9L)/8 | -1.4190396192 | (not listed) |
   | G_B,1 | -(8 sqrt3 - 11)(4 - L)/32 | -0.2589857064 | (not listed) |
   | G_B,2 | (5 - 2 sqrt3)(4 - L)/16 | +0.2785147937 | (not listed) |
   | G_delta,0 (own axis) | (4 sqrt3 - 7)(9L - 4)/4 | -0.1056760607 | -0.10568 |
   | G_delta,1 | -(313 L + 32 sqrt3 - 100 - 136 sqrt3 L)/32 | -1.2657299735 | -1.26572 |
   | G_delta,2 | -(157 L + 24 sqrt3 - 52 - 70 sqrt3 L)/16 | -1.8032304736 | -1.80322 |

   (G_delta,j = G_A - G_B,j, the code's sign convention: G_A = integral of +(1/2)tr[S(Z)-S(1)]/(Z-1), G_B,j = integral of
   -Re[i(c_j(p)-c_j(-p)) 0.5/v_j].) At the e_2 point the same closed forms cyclically shifted give (-1.26573, -1.80323, -0.105676) against the
   measured -(1.26558, 1.80302, 0.10572): differences 1.5e-4, 2.1e-4, 4e-5, which is the size of the s = 1e-3..4e-3 extrapolation (the e_0 point,
   measured the same way, differs by 4e-6, 1e-5, 1e-5). I do not round these away: the derived values are exact, the measured ones carry the
   extrapolation error of the sphere method. Direct numerical sphere integral of the limiting form at mu/s = 1e-4 (not the analytic eps -> 0)
   gives G_A = -1.52484 and G_B = (-1.41892, -0.25899, 0.27848), i.e. the same to 1.3e-4, as expected for eps = 1e-4.

2. The three delta numbers: sum over j = -3.1746365077 = 107/8 - 13 sqrt3/2 + L(141 sqrt3/8 - 1131/32) (DERIVED). Twice it, the
   six-point sum per axis, = -6.3492730154 (stake: 6.349). So 0.10568 + 1.26572 + 1.80322 = 3.17462 vs derived 3.17464.

3. What they are. Everything is fixed by four local objects at the point (all DERIVED, exact):
   - photon cone: w_B = |Jp r n| (norm, not linear), w = w_B/3 per frame, Jp = dv/dk of the beat walk at k = l*/2 = (pi/3)e_0.
   - electron cone: Omega = |Je (p - r n)|, Je = dv/dk at k = -l* = (-2pi/3)e_0, electron U = +1 there (band energy 0).
   - one constant 2x2 vertex tensor Q (block-summed vertices at l*, p=0), entering only as hq = (1/2)tr Q(1) and T_ja = (1/2)tr[sigma_j Q(sigma_a)].
   - nothing else: the propagator's direction n_hat = Je(p - rn)/|.| and the cone ratio.
   G_A depends on Q only through hq, on the cones only through |det Jp| and R = Je Jp^{-1}; G_B,j on T, the j-th COLUMN of Jp, and R.
   The anisotropy matrix M = Jp^T Jp enters only through det Jp and Jp's columns; its two eigen-anisotropies do not appear separately in G_A.
   sqrt3 comes from Jp, Je transverse entries (sqrt3/4) and from T; ln 3 comes from R = diag(-1, 3, 3) (electron transverse cone is exactly
   3 times the photon's), through E = sqrt(9 - 8c^2).

4. Zero at the other points: see section 4 (the corners are zero because the electron sits at U = -1, not +1; not because of a cancellation).

5. Vanishing/isotropy of the six-point sum: section 5.

## 2. The limiting form (DERIVED)

Setup: l = l* + r n, Z = exp(-x), x = kappa mu (kappa = 3 for A, 1.8 for B), p = O(mu). Block pairs (b_o, b_i), delta = b_i - b_o.
Beat band eigenvalues lu = e^{-i Om}, ll = e^{+i Om}, projectors pu/pl = (1 +- n_hat.sigma)/2, n_hat = v/|v|, v = v(k), k = p - l.

Scaling. The closed forms c_part/c_hole of `loop_impl_w` (the CORRECTION block) have
 particle cu = pref[(d>=1) e^{-iwd}/lu + e^{-iwd}/(Z e^{3iw} - lu)], hole cl = -pref e^{iwd}[(d<=0)+bn/(ll-bn)]/ll, pref = 1/(4 sin(w/2)).
Near the point w ~ r, Om ~ r, x ~ mu, lu -> 1 (electron U = +1). The (d>=1) first term and the vertices are O(1)/r at most;
the pole terms are O(1/r^2): Z e^{3iw} - lu -> -x + i(3w + Om), ll - bn -> x + i(3w + Om), and e^{+-iwd} -> 1, bn/ll -> 1. So M_delta is independent of delta
at leading order:

  M0 = (1/2w) [ pu/(i rho - x) - pl/(i rho + x) ],   rho = 3w + Om = |Jp r n| + |Je (p - r n)|,

and the block double sum collapses to products of block-SUMMED vertices:

  Sigma_loc = -Phi_out M0 Phi_in + sum_a So_a M0 Si_a,

with Phi_{out,in} = sum_blocks (-i W), So_a, Si_a = -sum_blocks sum_{s on a} T_s, all at l = l*, p = 0 (constants).
The contact term is 1/r at most (no pole) and drops out of A (Z-independent) and is degree -1 in B.
At l*: Phi_out = Phi_in = 0 exactly (the three block phases are cube roots of unity: sum = 0), and (c = 1 - sqrt3/2)
 So_0 = Si_0 = -i c sigma_x,  So_1 = Si_1 = (i/2) sigma_y,  So_2 = Si_2 = (i/4) sigma_z - (sqrt3/4) i sigma_y.
So Q(M) = sum_a So_a M Si_a, hq = (1/2)tr Q(1) = -c^2 - 1/4 - 1/4 = sqrt3 - 9/4 = -0.5179491924 (matches code to 1e-15),
T = [[sqrt3-5/4, 0, 0], [0, -(sqrt3-11/8), sqrt3/8], [0, sqrt3/8, 17/8 - sqrt3]] (row j, column a; matches code).
Homogeneity: the Z-derivative and the p-difference/(v_j) each bring one more 1/r, so (1/2)tr[S(Z)-S(1)]/(Z-1) and the B integrand are exactly
homogeneous of degree -3 in (r, mu) and the log coefficient is the angular integral of the mu -> 0 limit.

Jacobians (exact, jsym.py gives them for all kappa: J_00 = 3 cos 3 kappa, J_11 = J_22-diag = 1.5 cos k + cos 2k + 0.5 cos 3k, ...):
 Jp = dv/dk at (pi/3,0,0) = [[-3,0,0],[0,-1/2,-sqrt3/4],[0,0,-1/4]],   Je at (-2pi/3,0,0) = [[3,0,0],[0,-3/2,-3 sqrt3/4],[0,0,-3/4]].
So the transverse block of Je is exactly 3 x that of Jp (VERIFIED, 1e-15; an accident of 3 kappa = pi) and the longitudinal entries are -3 vs +3.
Photon metric M = Jp^T Jp = diag(9, B), B = [[1/4, sqrt3/8],[sqrt3/8, 1/4]], eigenvalues (2 +- sqrt3)/8 = ((sqrt3 +- 1)/4)^2 along (0,1,+-1)/sqrt2.
Electron metric: diag(9, 9B).
Note w_B = 2 asin|v(l/2)| = |Jp r n| exactly to leading order because s = -1 + O(r^2).

Referee check of the limiting form (pointwise `pt beat W sigma`, all four components (1/2)tr(sigma_i Sigma), random n, p = mu(0.3,-0.2,0.5), mu = 0.7 r):
 ratio local/true, all four components, at r = 1e-5: (0.99990, 0.99988, 0.99996, 0.99996) at l* = +(2pi/3)e_0, (0.99988, 0.99997, 1.00015, 0.99993) at +(2pi/3)e_1,
 (1.00008, 1.00010, 1.00001, 1.00022) at -(2pi/3)e_2; at r = 1e-3 the worst is 1.026 and at 1e-4 the worst is 0.973 (one component near a small value);
 the deviation falls like r (about 10x per decade). A-integrand ((1/2)tr[S(Z)-S(1)]/(Z-1), `diff` mode, mu = 1e-8 r): local/true = 0.999858 at r = 1e-3,
 0.999986 at 1e-4 (VERIFIED NUMERICALLY). At l = 0 the same machinery gives G_A = -2.0000000 and G_B = (-2,-2,-2).

## 3. The angular integrals (DERIVED, closed form; VERIFIED against full-sphere quadrature to 1e-6)

Change variable y = Jp n. A degree -3 form integrates over S^2 as (1/|det Jp|) times the same form over y in S^2; |det Jp| = 3/8,
|y| = w_B/r, electron cone |Ry| with R = Je Jp^{-1} = diag(-1, 3, 3), E = |Ry| = sqrt(1 + 8 sin^2 theta) = sqrt(9 - 8c^2), c = cos theta (angle to the
longitudinal axis e_0), rho = 1 + E.  Then

  G_A   = (3/(pi |det Jp|)) hq  Int_{S^2} dOmega / (1+E)^2 = 16 hq K,  K = Int_{-1}^{1} dc/(1+sqrt(9-8c^2))^2 = 9 ln3/32 - 1/8 = 0.18398470619.
  G_B,j = -(1/(pi |det Jp|)) sum_{a,c} T_ja (Jp)_cj  Kcal_ac,
  Kcal_ac = Int dOmega [ R_ac/(E rho) - (Ry)_a (R^2 y)_c ( 1/(E^3 rho) + 1/(E^2 rho^2) ) ]  = diag(Kcal_0, Kcal_1, Kcal_1)  (axial symmetry),
  Kcal_0 = 2 pi (1/8 - 9 ln3/32) = -1.1560100027,   Kcal_1 = 2 pi (3/8 - 3 ln3/32) = (3 pi/16)(4 - ln 3) = 1.7090584348.

(The p-derivative is exact because at mu -> 0 only the beta (n_hat.sigma) part of M0 survives: c_j(p) - c_j(-p) = 2 p.d_p c; dn_hat = (Je e_j - n_hat (n_hat.Je e_j))/Om, d rho = n_hat.Je e_j.
The alpha (identity) part of M0 is O(x) and even in p.) Insert hq, T, Jp: the table in section 1. sympy found the antiderivatives (closed.py).
The log carries ln 3 because the electron's cone is the photon's with the transverse speed tripled.

## 4. Geometry: why the other points are zero and why l = 0 gives G_A = -2, G_delta = 0

- Origin (DERIVED): Jp = Je = 3 I (R = 1, |det| = 27), vertex sums are the Ward limit q -> 0: Phi = -3i, So_a = Si_a = 3 i sigma_a (single sub-step weights sum to 3 per axis),
  Q(1) = 9 - 27 = -18 so hq = -18, T = 18 I.  G_A = (2/pi)(-18)(1/72)(4 pi) = -2 exactly; Kcal_ac = pi delta_ac so G_B,j = -(1/(pi 27))(18)(3)(pi) = -2.
  G_delta = 0 because the vertex IS the momentum derivative of the inverse propagator (Ward identity at q -> 0), so d/dZ and d/dp_j of the same Sigma coincide:
  T = -(hq/3) Je and R = 1. VERIFIED NUMERICALLY: referee A-integrand * r^3 gives -0.25 at r = 1e-3..1e-5 (times 8 pi^2 normalisation = -2).
- Off-axis soft points a(s0,s1,s2): the photon is soft (|v(l/2)| = 0) but the electron k = -l has |v| = 0.43-0.47 (U not +-1): Z e^{3iw} - lu stays O(1), so the integrand is
  pref ~ 1/r only: degree -1, s^3 * integrand -> 0 (no log; zero exactly, not by cancellation). VERIFIED: referee A-integrand stays bounded (1.4e3, 2.7e3, 3.0e3 at r = 1e-3,1e-4,1e-5), not r^-3.
- Corners (+-pi,+-pi,+-pi): photon soft and electron at a node of its walk, so "doubly soft" in the |v| = 0 sense; but U(-l) = -1 at all eight corners (s = -1, band energy Omega = pi),
  and the resonance needs lu = e^{-i Om} -> 1 (U = +1): Z e^{3iw} - lu -> 1 - (-1) = 2, ll - bn -> -2. Non-resonant, degree -1, zero by scaling. VERIFIED NUMERICALLY: referee A-integrand
  = -1.875e3, -1.875e4, -1.875e5 at r = 1e-3, 1e-4, 1e-5 (ratio 10 per decade: r^-1) at (pi,pi,pi) and (pi,-pi,pi). For the record, treating the corner as if lu = 1 and using the
  octant of the sphere inside the zone gives nonzero numbers (G_A = 1.875), which is exactly what is not realised; the right criterion for a log is
  photon |v(l/2)| = 0 AND electron U(-l) = +1 (equivalently Om_e = 0 mod 2 pi, not mod pi).
- Axis points: U(l*/2) = -1 (photon fine at either sign) and U(-l*) = +1: both conditions hold. Orbits: only l = 0 and the six axis points satisfy them in the zone.

## 5. When would the six-point sum vanish, or be isotropic

- Isotropic: automatic. The beat is cyclic in the axes, so the six points map into one another with the axes cycled; each axis gets (own, next, next-next) from each pair
  of points: per-axis total = 2 sum_j G_delta,j(e_0 point) = -6.3493, equal on the three axes (DERIVED; the three axes of x_j agreeing to 1e-6 at small mu is this).
- Zero: per point need 3 G_A = sum_j G_B,j, i.e. 3 hq * 3 Int dOmega (1+E)^-2 = - tr(Kcal Jp T)... in the notation above:
  9 hq Int_{S^2} (1+E)^-2 dOmega = - sum_{a,c} Kcal_ac (Jp T)_{ca}.
  This is one scalar condition on (hq, T, Jp, R). It holds at the origin (R = 1, T = -(hq/3) Je, Je = Jp).
  At l* it fails by exactly the quantity 3 G_A - sum_j G_B,j = -4.57415 - (-1.39952) = -3.17463 = sum_j G_delta,j.
  CONJECTURE (not tested at a second resonant point): the condition is met when the block-summed vertex obeys T_ja = -(hq/3)(Je)_ja with equal cones Je = Jp, which is
  the q -> 0 Ward form. At l* it does not: T_00/Je_00 = 0.161, T_11/Je_11 = 0.238, T_21 = sqrt3/8 while (Je)_21 = 0, and the cones differ (R = diag(-1,3,3)).
  The finite-q Ward identity sum_s qhat_s V_s = U(k+q) - U(k) = U(0) - U(-l*) = 0 at l*, so it puts no constraint on the transverse vertices.
- Sign: all three G_delta,j at e_0 are negative (G_A < 0 and G_B,j > G_A for every j), so no cancellation among axes or among the six points is possible at this beat.

## 6. Not done / limits
- G_B limit is the eps -> 0 value; at finite p/mu = 0.8, Z_B = exp(-1.8 mu) the constants 0.8 and 1.8 enter only at relative order mu/s (VERIFIED: eps = 1e-4 sphere differs 1.3e-4).
- The result for the single-frame LORENTZ-1R law (2(1-K_j)) was not re-derived here.
- No mu = 0.00625... box integrals were run; all numbers come from local forms, spheres of the limiting form, 1-D quadrature and 1-D symbolic integrals.
