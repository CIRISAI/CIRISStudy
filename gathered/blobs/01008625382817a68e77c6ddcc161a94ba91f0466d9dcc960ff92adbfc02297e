# Exact nodes of the lorentz3 walk lists

Scripts beside this file: `u.py` (direct 2x2 evaluation of U(k), independent of the Rust), `sy.py` (symbolic U), `mksing.py` -> `beat.sing`, `control.sing`, `frame.sing` (Singular `primdecGTZ`, outputs `*.out`; Singular from `pip install passagemath-singular` in `../venv`), `p1.sing` (the curve component), `sym_proof.py` (exact symmetry identities), `symm.py` (numerical symmetry search), `verify.py`, `soft.py`.

## Findings

1. PROVED (algebra): each frame is a closed form in the FULL angles only. With C_n = cos k_n, S_n = sin k_n,
   F(a,b,c) = A (B C^2 B) A = C_aC_bC_c - i [ C_bC_c S_a sigma_a + C_c S_b sigma_b + S_c sigma_c ].
   (Use B sigma_c B = sigma_c, A sigma_b A = sigma_b, A sigma_c A = sigma_c, since sigma's of different axes anticommute.) So U is 2 pi periodic and polynomial in (C_n,S_n). Checked against the direct product to 1e-16.
2. PROVED (computer algebra, exact over Q): the beat has exactly 36 nodes in the zone. The ideal {v=0, C^2+S^2=1} decomposes (Singular primdecGTZ, `beat.out`) into 26 zero-dimensional primes plus ONE 1-dimensional prime (degree 24). The curve has NO real point: eliminating gives C_y(C_z+1) = -1, C_z(C_x+1) = -1, C_x(C_y+1) = -1, i.e. C_y = f(C_z), C_z = f(C_x), f(c) = -1/(1+c); real C_y >= -1 forces C_z >= 0, but C_z = f(C_x) < 0. The 26 points primes give 16 + 12 + 8 = 36 real points (below). So the count 36 is exact, not a grid result.
3. The 36 nodes (U = +1 or -1 is the value of U; U = s = CxCyCz-type scalar):
   - origin, U=+1 (1).
   - axes k = (n pi/3) e_a, n=1,2,4,5 (6 + 6 points: n=+-1 U=-1; n=+-2 U=+1): on an axis U = exp(-3 i k sigma_a), so v=0 iff sin 3k = 0. The soft points are 2k = +-(2pi/3) e_a (n=+-1), and +-(4pi/3) e_a = -+(2pi/3) e_a (n=+-2).
   - pi e_a (3), U=-1; (pi,pi,0) permutations (3), U=+1; (pi,pi,pi), U=-1. I.e. all of {0,pi}^3 with U = (-1)^(#pi) (every frame has v=0 there).
   - (+-pi/2)^3 (8): all C=0, each frame is -i S_c sigma_c, U = Sx Sy Sz = product of the signs.
   - OFF-AXIS, 8 points: k = eps*theta (eps in {+-1}^3, eps_x eps_y eps_z = -1) and k = eps*(pi - theta), same eps, with theta = arcsin((sqrt5-1)/2) = arcsin(1/phi) = 0.212071 pi (equivalently sin(theta) = cos^2(theta); sin^2 theta + sin theta - 1 = 0; cos^4 + cos^2 = 1). U = -1 at all eight (exact: s evaluated in Q(sqrt5, sqrt((sqrt5-1)/2)) = -1). The doubled value is 2 theta = 1.332478864985 = 0.424141 pi, cos(2 theta) = sqrt5 - 2 = phi^-3, sin 2 theta = 2 sin theta cos theta. It is the common value of |l_a| in l = 2k = 2 theta eps. Closed form of the soft point: a = 2 arcsin((sqrt5-1)/2) = arccos(sqrt5 - 2). The nodes at pi - theta have 2k = eps(2pi - 2theta) = -eps*2theta mod 2 pi.
   These off-axis points are Q-conjugate to non-unitary solutions (S = (1+sqrt5)/2 > 1).
4. VERIFIED NUMERICALLY: all 36 closed forms satisfy |U(k) - U_sign 1| < 1.4e-15 (direct evaluation `u.py`), are distinct mod 2 pi, and coincide with an independent multistart-Newton search (36/36).
5. PROVED (exact polynomial identity, `sym_proof.py`, reduction mod C^2+S^2=1): the scalar part s(k) of the beat (so |v|^2 = 1 - s^2 and the node signs) is invariant under the 3-cycle of axes, a transposition of two axes, and the even sign flip (k_x,k_y,k_z) -> (-k_x,-k_y,k_z). These generate T_d, order 24 (S_3 x Klein four, signed permutation matrices with an even number of minus signs applied to the sign part): a 3-cycle acts as conjugation of U by the first frame (the product cyclically shifts); an even sign flip is conjugation of U by sigma_c (every v_i is odd in S_i only), valid for ANY list of these frames; a transposition is not a conjugation of U (it is a non-trivial identity). Numerical search over all 384 maps k -> P D k + pi t found exactly these 24 (no translations; `symm.py`). k -> -k is NOT a symmetry (s changes), it maps the beat to the reversed beat: U_rev(k) = U(-k)^{-1} (PROVED, since F(-k) = F(k)^{-1}), so nodes of beat_rev_list = -(nodes of beat), same signs.
6. Orbits of the 36 under T_d (10 orbits): 
   | orbit | size | U | doubly soft |
   |---|---|---|---|
   | origin | 1 | +1 | yes |
   | (+-pi/3) e_a | 6 | -1 | yes |
   | (+-2pi/3) e_a | 6 | +1 | yes |
   | pi e_a | 3 | -1 | yes |
   | (pi,pi,0) | 3 | +1 | yes |
   | (pi,pi,pi) | 1 | -1 | yes |
   | (+-pi/2)^3, prod>0 | 4 | +1 | yes |
   | (+-pi/2)^3, prod<0 | 4 | -1 | yes |
   | theta*eps, prod eps<0 | 4 | -1 | NO |
   | (pi-theta)*eps | 4 | -1 | NO |
7. DOUBLY SOFT (-2k mod 2 pi again a node): 28 of 36, VERIFIED NUMERICALLY (`soft.py`) and PROVED by enumeration: every k with all components in (pi/6)Z. Algebraic reason: these 28 are torsion points of the torus and the node set restricted to them is the union of the finite groups Z_6 e_a (sin 3k = 0 on an axis) and {0,pi}^3 plus the octant (+-pi/2)^3; multiplication by -2 maps Z_6 e_a to itself, {0,pi}^3 to 0, (+-pi/2)^3 to (pi,pi,pi). The 8 off-axis nodes are NOT doubly soft: 2 theta is not a rational multiple of pi (PROVED: 2 cos 2 theta = 2 sqrt5 - 4 is an algebraic integer with conjugate -2 sqrt5 - 4 < -2, so not 2 cos(2 pi r)), hence -2k is not a torsion point, while every node outside the 8 is torsion; so doubly soft <=> k is torsion <=> not off-axis. The same 28 are the nodes with -k also a node (N ∩ -N).
8. CONTROL (control_list): the node set is NOT discrete. PROVED (Singular, `control.out`): zero set = 16 isolated points plus two real CURVES.
   - Isolated (16): the 8 corners {0,pi}^3 and (+-pi/3, pi*j, pi*j), (+-2pi/3, pi*j, pi*j), j=0,1 (8 points; k_x != 0 so they are off the curves).
   - Curves: k_x = 0 and cos k_y cos k_z = +1/2 (U=-1) or -1/2 (U=+1). Reason: at k_x=0 every X_x = 1, so U = W^3 with W = B C^2 B = (Cy Cz) - i(Cz Sy sigma_y + Sz sigma_z); W^3 = +-1 iff s_W = cos(n pi/3) (or v_W = 0, the corners). Verified to 1.2e-15 at 5332 points of the curves. The third (dim 1, degree 16) prime has C_x = -2 (no real point).
   - CONSEQUENCE: the "66 nodes" of `node_list(control_list())` is a grid artifact of local minima of |v| along these curves (my multistart search finds thousands of distinct points on them). The soft set 2k of the control is a curve, not a point set; CG9's control line is then testing the curve's grid samples. This is worth a flag to whoever relies on the control count.
9. FRAME (frame_list): 8 nodes, PROVED (hand argument and `frame.out`): B C^2 B = cos k_c e^{-i k_b sigma_b} - i sin k_c sigma_c has no sigma_a component, so U = +-1 forces S_a = S_c = 0 and then C_c S_b = 0, i.e. S_b = 0; hence: nodes = {0,pi}^3, U = Cx Cy Cz = (-1)^(#pi). Soft points 2k = 0 only (all doubly soft).
10. SOFT SET STRUCTURE (the beat): k -> 2k is a group isomorphism (R/2piZ)^3 -> (R/4piZ)^3, so the soft set {2k_n} (4 pi periodic) is the image of the 36-point node set N and has its structure: a finite set of 36 points of the torus, NOT a subgroup and NOT a coset of a lattice (e.g. (pi/3,0,0)+(0,pi/3,0) is not a node; mod 2 pi the soft points collapse to 16 points and 204 of the 256 pairwise sums leave the set). Structure: N = N_rat (28 torsion points, a union of the subgroups Z_6 e_a, {0,pi}^3 and the coset (pi/2)(odd)^3; these generate the finite group (pi/6 Z / 2 pi Z)^3 but are not closed under addition) plus 8 non-torsion points forming two T_d-orbits, lying on the diagonals eps*(1,1,1) of the four octants with eps product -1. Mod 2 pi the soft set is {0, +-(2pi/3)e_a, pi(1,1,1)} (8 points, the image of N_rat) plus the 8 points 2 theta eps (all eight sign patterns, since 2(pi-theta)eps = -2 theta eps). The doubly soft subset is exactly the first 8 mod 2 pi (28 mod 4 pi).

## Conjectures
- CONJECTURE: the T_d symmetry of s is the full set of (permutation, sign, translation) symmetries of the beat's node set; only checked against |v| on 12 random points over the 384 candidates (numerical).
