# Is the cut region forced by the beat's geometry?

Scripts beside this file: u.py (own re-implementation of frame/beat U, nodes, w_B), n.py (nodes), t.py (translation search),
p.py (node-set translations, w_B shifts, point group), sg.py (affine symmetries of w_B), rel.py (beat-from-frame identity, face check),
dual.py (doubly soft), b.py (axis profile, Hessian, critical points), flow_lib.py/flow.py/ray.py/body.py (basin and fold region), hand.py.
Tags: PROVED (by the algebra shown), VERIFIED NUMERICALLY (residual given), CONJECTURE.

## Findings

1. NO translation group, so NO Brillouin-zone folding. The 1/27 is not a 3x3x3 superlattice. VERIFIED NUMERICALLY.
   Search over all shifts t in (pi/12) Z^3, t_a in [-pi, pi), 4 random k: the beat has only t = 0 with s(k+t)^2 = s(k)^2
   (hence none with U(k+t) = +-U(k)). The 36 nodes are invariant under no nonzero translation mod 2 pi (p.py). The FRAME does have
   8 shifts (pi times 0/1 on each axis) with s^2 invariant to 3e-16, but they are conjugations, not U -> +-U (residual 1.1). So the
   frame's photon is 2 pi periodic in l; the beat's photon is not.
2. The beat's photon is periodic only with period 4 pi per axis, so [-pi,pi]^3 is 1/8 of its period cell and is not a fundamental
   domain of any symmetry. VERIFIED NUMERICALLY: w_B(l + 2 pi e_a) - w_B(l) = 0.82 worst (random l), (2 pi/3) e_a: 1.05, (4 pi/3) e_a: 1.57,
   (2pi/3)(1,1,1): 1.9; w_B(l + 4 pi e_a) - w_B(l) = 7.5e-15. The affine symmetry group of w_B on a (pi/3) Z^3 translation grid, R in the 48
   signed permutations (sg.py): 24 elements, all with t = 0. Space group = T_d x (4 pi Z)^3, symmorphic, no other translation.
   The zone [-pi,pi]^3 is thus itself a choice of one of 8 sheets of w_B (the 19 soft points inside it are 19 of 36 on the 4 pi torus).
3. What the beat IS in terms of the frame: an exact Z3 relation, not a translation. PROVED by relabelling axes (sigma_a -> sigma_{a+1}
   is conjugation by R = exp(-i (pi/3) (1,1,1).sigma/sqrt3)); VERIFIED 7e-16:
   F(1,2,0)(k) = R F(0,1,2)(k1,k2,k0) R^-1,  F(2,0,1)(k) = R^-1 F(0,1,2)(k2,k0,k1) R, so U_beat(k) is three frame matrices at the cyclic
   images of k. On an axis the frames commute: U_beat(k e_a) = X_a(3k) exactly (1e-16). Hence on each axis s = cos 3k, w_B(x e_a) is a
   triangle wave of period 2 pi/3 in l (VERIFIED 1e-14), axis nodes k = m pi/3 with U = (-1)^m, and the face centre (pi/3) e_a is a w_B maximum
   (s = 0, gradient 0). The cube's factor 1/3 is this axis tripling, nothing more. Near 0, Hess g = 4.5 I (isotropic), w_B = 3|l|.
4. Point groups. The beat's s(k) (not just s^2) is invariant under exactly 24 signed permutations: all 6 permutations times the even sign
   flips (diag(+,-,-) etc.): T_d. VERIFIED 3e-16. Inversion k -> -k is NOT a symmetry; frame has full O_h (48).
   Soft/node set under T_d (36 = 1+6+6+3+3+1+4+4+4+4): {0}; axis +-pi/3 (6, U=-1); axis +-2pi/3 (6, U=+1); (pi,0,0)-type (3, U=-1);
   (pi,pi,0)-type (3, U=+1); (pi,pi,pi) (1, U=-1); (+-pi/2)^3 even-minus tetrahedron (4, U=+1) and odd-minus (4, U=-1);
   0.2121 pi (+-,+-,+-) odd-minus (4, U=-1); 0.7879 pi odd-minus (4, U=-1). Not a group, not a coset: closed under no addition
   (1/3 e_0 + 1/3 e_1 is no node; translation-invariance group is trivial). The 8 TRIM form Z2^3; each axis carries a Z6 chain with
   character U = (-1)^m. It is a union of T_d orbits (the chiral tetrahedral orbit), a union of O_h-orbits only on the 28 doubly soft points.
   Why odd: the cyclic order. VERIFIED (hand.py): the opposite-handed beat F(1,0,2)F(2,1,0)F(0,2,1) has the same 36 nodes with the four
   0.212 pi points EVEN-minus. The handedness of the axis cycle picks which tetrahedron of the cube is occupied; the point group drops
   from O_h to T_d for the same reason.
5. Duality. l = 2k is a bijection of the torus k mod 2 pi onto l mod 4 pi, so soft set S = 2N, trivially isomorphic to N. Doubly soft
   (S and -S) = n in N with -n in N: 28 of 36 nodes; 8 not (the odd-minus 0.2121 and 0.7879 pi points; their negatives are the
   unoccupied even tetrahedra). VERIFIED (dual.py). In the zone: 19 soft points, 15 doubly soft (0, 6 axis, 8 corners). The doubly soft
   set is exactly the points whose T_d orbit is already an O_h orbit, i.e. where the inversion i (the involution tau: n -> -n, the one
   O_h element missing from the beat's group) maps N to N; the 8 TRIM are the fixed points of tau. The 8 singly soft are the only
   points of N that tau moves out of N (a chirality defect). A statement of structure; it does not choose a region.
6. There IS a region the walk's own dispersion forces, but it is neither the cube nor the cell. Write s(l) = (1/2) Re tr U(l/2). Then
   w_B = 2 acos(s) while s > 0 and w_B = 2 pi - 2 acos(s) after: w_B has a cusp maximum (value pi) on the surface s = 0, where
   the electron's quasi-energy per beat passes pi/2. The region
   Omega_F = connected component of {s > 0} containing l = 0
   is intrinsic (needs no metric, no choice of other soft points), is the sheet on which w_B = 2 acos s is analytic, and contains no soft point
   but l = 0. VERIFIED NUMERICALLY (body.py, 81^3 zone grid): it is nearly the ball |l| < pi/3: boundary radius along (1,0,0) 1.04735
   (pi/3 = 1.04720, exact by item 3), along (1,1,0) 1.0615, (1,1,1) and (-1,-1,-1) 1.0653-1.0662 (lead order w = 3|l| = pi gives pi/3).
   Volume 0.02019 of the zone (cube 0.03704 = 1/27; cell 0.03282 here against the stake's 0.033025, grid error).
   Omega_F lies inside the cell and inside the cube (0 grid points outside either); it fills 0.545 of the cube and touches the cube only
   at the six face centres. The gradient basin of l = 0 under -grad w_B (Euclid metric; same trajectories for g = 1 - s^2) agrees: on
   a 21^3 grid, 0 of the 171 points that flow to 0 have s <= 0, and no point with s > 0 and |l| < 0.9 flows elsewhere. (CONJECTURE that the
   two sets are equal in full; the basin's metric dependence is not examined; unconverged ridge points excluded, 2798 of 9261.)
7. The cube and the cell are choices. Cube = Voronoi cell of l = 0 against the six axis points in the sup-norm, faces at the axis maxima;
   forced along the axes (item 3) only. Cell = Euclidean Voronoi against the four chiral off-axis points. Neither is a fundamental domain of an
   exact symmetry of w_B, neither is the basin or the fold region: the cube has 45% of its volume beyond the fold s <= 0, cell similar.
   On the cube face l_0 = pi/3, |s| runs 0.0004 to 0.82 (2000 random points), so the face is not on the ridge except at its centre.

## Verdict (item 5 of the brief)

Nothing in the walk's translation or point symmetry forces the cube or the cell: no folding group exists (1), the photon has 4 pi period (2),
the only symmetry is T_d (4). The 1/27 is the axis tripling U_beat(k e_a) = X_a(3k) (3), a one-dimensional fact. The cube is forced as a
cut on each axis (its face centres are w_B maxima) and nowhere else. The one region the geometry of w_B itself selects is the first fold sheet
Omega_F (item 6), a near-ball of radius about pi/3, strictly inside the cell and cube; the cube's extra corners lie past the cusp ridge s = 0.
So a cut that is "forced" is Omega_F (with the ridge as boundary), not the cube; the cube and cell are two coarser regions that contain it.
The open choice that remains is the one in item 2: which of the 8 sheets of the 4 pi torus the zone [-pi,pi]^3 is.

## Hypothesis H: the cube is the single frame's zone [-pi,pi]^3 seen at beat scale (l_beat = l_frame/3)  -- REFUTED as a forcing argument

Script hyp.py (random points; frame photon: s_F(l) = prod cos(l_a/2) from sin^2(w/2) = 1 - prod cos^2(l_a/2), the rho = 1 form of
photon_omega; frame photon at 3l is s = prod cos(3 l_a/2)).

(1) Map beat -> frame at 3l.
 - EXACT on the three axes: s_B(x e_a) = cos(3x/2) = s_F(3x e_a), residual 3e-16 (item 3 above). The cube's faces at pi/3 map to the frame's
   zone boundary pi along each axis, and the face centres to the frame's zone-boundary nodes (pi e_a, s = 0 there is the cusp; both are w = pi).
 - Agreement through second order near 0 (both w = 3|l|, same isotropic Hessian); they differ at fourth order: along (x,x,x), s_B - s_F(3l) =
   -1.4e-5 (x = .05), -2.2e-4 (.1), -3.5e-3 (.2), i.e. ~ x^4. So it is a leading-order, not an exact, correspondence.
 - Over 200000 random points of the cube (|l| > 0.05): |w_B(l) - w_F(3l)| max 1.99, rms 0.44; relative to max(w) max 0.64, rms 0.143;
   max |s_B - s_F(3l)| = 0.84. Not close off the axes. (Both reach w = pi.)
 - The frame photon is exactly 2pi periodic in l (frame has the pi-shift symmetry, finding 1), the beat photon is not (finding 2). The frame's
   zone is a fundamental domain of a symmetry; the image of the cube under l -> 3l carries no such symmetry on the beat side. Also the frame's
   soft set in its zone is 8 points {0,pi}^3 (corners); the cube, scaled by 3, has only the face-centre and corner images, but the beat's
   nodes inside the cube are only l = 0 and the face centres: the frame's other soft points ((pi,pi,0), corners) are NOT soft points of the
   beat at the cube's edges/corners (the cube corner (pi/3)(1,1,1) is not a beat node; the frame has a node at its image (pi,pi,pi)).
 - Matrix-level, there is no map: U_beat(k) is three frame matrices at the cyclic images of k with rotations (item 3), a product of three
   noncommuting factors, not F(3k); they agree only where the factors commute (axes).

(2) Are the cube's faces distinguished by the beat?
 - Reflection l_0 -> 2pi/3 - l_0 (through the face plane l_0 = pi/3): w_B is symmetric EXACTLY on the l_0 axis (8e-14); over the whole zone worst
   residual 2.98; for points within 0.3 of the face, worst 1.38, rms 0.65. Not a symmetry. (The T_d group contains no such reflection.)
 - w_B is not stationary across the face: |dw_B/dl_0| on the face has median 2.22, max 3.00, and no sampled face point (0 of 20000) has
   |dw_B/dl_0| < 0.05. Only the face centre is distinguished (cusp maximum s = 0, w = pi, slopes +-3). The s = 0 ridge crosses the
   face in a curve, not along the face (|s| on the face 0.0004 to 0.82).
 - The electron's face nodes l = +-(pi/3) e_a are exactly the six face centres (U = -1): the one genuine distinction, a point set.

(3) Cube versus cell. Neither is selected by an exact property of the beat. The cube = Voronoi cell of 0 against the six axis soft points
under the sup-norm (equivalently the box where each axis stays within its own one-dimensional period half-width); the cell = Euclidean
Voronoi cell against the four chiral off-axis soft points. Both depend on a metric choice (sup-norm, Euclidean). The cube has a one-dimensional
exact justification (axis tripling, faces at axis maxima) and the cell has none beyond Euclid; the cube's higher-dimensional faces are not
special. The only region singled out by an exact property of w_B is Omega_F (item 6): the first-fold sheet, bounded by the cusp ridge.
Plain verdict: the cube is the frame's zone at beat scale on the three axes only; off axis the beat is a different function (rms relative
difference 14%, max 64%), so H does not force the cube. If the measured shifts agree (0.0761 per frame on the cube vs 0.0765 for the frame's
own zone) that is a numerical coincidence to be tested, not a consequence of the geometry: the integrands differ off the axes by 14% rms.
