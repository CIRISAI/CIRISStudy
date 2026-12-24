# GENERATIONS1 stake: why three generations, from the doublers of the walk

Written and committed before any code is run. Module: `engine/crates/holon-unify/src/generations.rs`;
tests: `engine/crates/holon-unify/tests/generations.rs`; results: `conformance/unify/GENERATIONS1_RESULTS.md`.
The counting below was done on paper first; the code only confirms or refutes it.

## The walk, exactly

Units: cell = 1, frame = 1. One frame is the palindromic split `U = A B C B A` with `A = exp(-i q_a s_a/2)`,
`B = exp(-i q_b s_b/2)`, `C = exp(-i q_c s_c)` (s the Pauli matrices; axis `a` is stepped first and last, `b`
second and fourth, `c` in the middle). The walk of the record is `(a,b,c) = (1,2,3)`. With `c_j = cos q_j`,
`s_j = sin q_j`, using that `s_a` anticommutes with `s_b` and `s_c`:

    U(q) = s - i v.sigma,   s = c_a c_b c_c,   v_a = s_a c_b c_c,   v_b = s_b c_c,   v_c = s_c,   s^2 + |v|^2 = 1
    cos(omega) = c_1 c_2 c_3                                   (the same for all six orders)

A node is a point where the quasi-energy gap closes: `s^2 = 1`, that is `|c_1 c_2 c_3| = 1`, that is every
`|c_j| = 1`, that is `q in {0, pi}^3`. So the nodes are exactly the 8 zone corners, and there are no others
(this is a proof, not a search). At a corner `s = c_1 c_2 c_3 = +1` (an even number of pi's: quasi-energy
`eps = 0`) or `-1` (odd: `eps = pi`).

**Chirality.** Near a corner `U = s(1 - i s v.sigma)`, so the effective Hamiltonian is `H = eps + s v.sigma` with
`v = J k`, `J` the Jacobian of `v` at the corner, diagonal there: `J = diag(c_1 c_2 c_3, c_2 c_3, c_3)` (in the
order `(a,b,c) = (1,2,3)`). Chirality is `chi = sign det(s J)`. Since `s^3 = s`, `chi = s * sign(c_1 c_2^2 c_3^3)
= (c_1 c_2 c_3)(c_1 c_3) = c_2`. **The chirality of a node is the sign of cos q_b, the axis stepped second.**
(`LOOP.md` lists signs by `det J` for the four `eps = 0` corners only, where `s = +1`; the two definitions agree
there. On the four `eps = pi` corners they differ by `s^3 = -1`; this stake uses the effective-Hamiltonian
definition throughout, because that is the handedness a low-energy Weyl field has.)

## The operator that maps between doublers

Shifting the momentum by pi along axis `j` is multiplication of the field by `(-1)^{x_j}`. Exactly, from the
formula above:

    U(q + pi e_1) = -s_1 U(q) s_1          (a pi-rotation about axis 1, and a quasi-energy shift by pi)
    U(q + pi e_3) = -U(q)                  (a quasi-energy shift by pi, nothing else)
    U(q + pi e_2) = -s_3 U(q)^{-1} s_3     (a pi-rotation, the INVERSE of U, and a shift by pi)

The shift along axis 2 comes with `U -> U^{-1}`: it reverses the order of the frame, which is the time relation
`U(-q) = U(q)^{-1}` of the record. It flips the chirality (`chi = cos q_2`), as it must.

## The exact symmetry group, and the three groups the stakes use

An exact symmetry here is an affine map of the zone `q -> P q + pi n` (`P` one of the 48 signed permutation
matrices, `n in {0,1}^3`) together with a CONSTANT spin rotation `V` (an on-site unitary, not a function of `q`),
a sign `eta = +-1` and a time relation `tau = +-1`, such that `U(Pq + pi n) = eta V U(q)^tau V^{-1}` for all `q`.
Existence is decided by exact rational arithmetic: the scalar parts must agree, and the vectors must satisfy
`v(q') = eta tau R v(q)` with one proper rotation `R` for every `q` (checked on rational points with `cos`, `sin`
rational, so the check is exact, not numerical).

- `G0`, the symmetries that fix the walk (`n = 0`, `eta = +1`, `tau = +-1`). Signed permutations act on a corner
  only through their permutation, because `-pi = pi (mod 2 pi)`.
- `G_uni`, `G0` plus the pi-shifts with `eta = +-1` and `tau = +1` (unitary maps, no time reversal).
- `G_T`, the full group: `tau = +-1` as well.

Paper count of what is exact. `v_b` depends on `q_b, q_c`; `v_c` on `q_c` alone; `v_a` on all three. A rotation
`R` cannot turn the monomial `s_a c_b c_c` into `s_b c_c` or `s_c`, so **no non-trivial permutation of axes is
exact**. What is exact is the 8 sign flips `q_j -> -q_j` (even number of them: a unitary pi-rotation about an
axis; odd number: `U -> U^{-1}`, the time relation), and the 8 pi-shifts above. So the exact group is a **2-group**
(order a power of 2), and every orbit of it on the 8 corners has 1, 2, 4 or 8 members. **An orbit of size 3 cannot
occur under an exact symmetry of the walk.** The cubic symmetry `S_3` is a symmetry of the spectrum
`cos omega = c_1 c_2 c_3` only; the vector `v` carries the split order and breaks it.

## Stakes

**N1 (the count).** The walk has exactly **8 Weyl nodes**: 4 of chirality +1 and 4 of chirality -1, the sum of
chiralities 0 (Nielsen-Ninomiya satisfied). Four sit at `eps = 0` (the corners with an even number of pi's: two +,
two -) and four at `eps = pi` (two +, two -). Chirality equals `sign cos q_2` for the walk of the record and
`sign cos q_b` for every one of the six orders. All 8 have speed 1 in every direction (`|J| = 1`), and the
dispersion is identical at all 8 (it is `cos omega = c_1 c_2 c_3`). 8 Weyl nodes = 4 Dirac species, the doubler
count `2^3` (one factor 2 per axis, one per shift operator above).

**N2 (the orbits).** Candidate counts: 1, 2, 3, 4 (and 8, the trivial answer). Staked: **2 orbits of 4 nodes under
`G_uni`**, and they are the two chiralities: orbit `{chi = +1}` = the corners with `q_2 = 0` (`(0,0,0), (pi,0,0),
(0,0,pi), (pi,0,pi)`, two at `eps = 0`, two at `eps = pi`), orbit `{chi = -1}` = the corners with `q_2 = pi`.
The reasons: `G_uni` contains the shifts along axes 1 and 3 (unitary) but not axis 2 (it needs `tau = -1`). Also
staked: `G_T` has **1 orbit** (all 8: the time relation links the two chiralities, as the shift along axis 2 does);
`G0` has **8 orbits** (it fixes every corner); and no orbit of size 3 is possible under a 2-group (orbit sizes are 1, 2, 4 or 8).
The reading with a verdict on it is `G_uni`: 2.

**N3 (a family of size 3).** Staked: **NO.** Under the exact group no orbit has size 3 (the group is a 2-group,
above), and no orbit of the permutation part has size above 1 (the only exact permutation is the identity).
The structure `1 + 3 + 3 + 1` (corners by the number of pi's: `{000}`, `{pi00, 0pi0, 00pi}`, `{pipi0, pi0pi, 0pipi}`,
`{pipipi}`) exists in the SPECTRUM only (orbits of `S_3` on the corners). In the walk the weight-1 triple has
chiralities `(+,-,+)` (axes 1, 2, 3) and quasi-energy `pi` for all three; the weight-2 triple has `(-,+,-)`
and `eps = 0`. The nodes of a triple are not related by any exact symmetry and are not even alike in chirality.
What the three axes give is a factor `2^3`: three independent doublings, not a multiplet of three. The classes
by `(eps, chi)` are four, each of size 2. If the walk groups its doublers at all, it groups them as 4 + 4 by
chirality, or 2 + 2 + 2 + 2 by `(eps, chi)`.

## Plants (both must come out as predicted, or the instrument is wrong)

1. **The naive fermion.** (a) The 3D Hamiltonian naive Dirac operator `h = (sin q_1, sin q_2, sin q_3)`, with
   zeros at the 8 corners: **8 doublers**, chirality `prod c_j`, 4 + 4. (b) The 4D Euclidean naive operator
   `D = sum_mu i gamma_mu sin p_mu`, zeros at `{0,pi}^4`: **16 doublers**, 8 + 8 by `gamma_5` sign `prod c_mu`.
   Both are found by the same node finder (integer `cos`, `sin` at corners; the zero set of `h` and the sign of
   the Jacobian determinant).
2. **The symmetric order.** The single-exponent step in Cayley form `U_S = (1 - i h.sigma/2)/(1 + i h.sigma/2)`
   (rational, unitary, with `h = (sin q_1, sin q_2, sin q_3)`): the three axes enter on equal footing. The same
   exact-symmetry finder must find the permutations exact (the 3-cycles with a rotation, the transpositions with
   the time relation), so the exact group acts on the 8 corners with orbits of sizes **1, 3, 3, 1**: a family of
   size 3 appears, chirality `prod c_j` is constant on each triple. This is how N3's grouping must change when
   the split order is made symmetric.
3. **All six orders of the split walk.** Each has the same spectrum and 8 nodes; each has chirality `sign cos q_b`
   (b = the order's middle-but-one axis) and only sign-flip symmetries exact: the order selects which axis is
   special, it never creates a triple. (Prediction: 6 of 6 give orbits of sizes `1^8` under `G0` and `4 + 4`
   under `G_uni`.)

## The other routes to three, stated before the counting

- **Anomaly cancellation.** The conditions of `CHARGES1` are linear in the number of copies of a multiplet, and one
  generation (15 Weyl states, `charges::STANDARD_MODEL`) satisfies all six. Therefore `k` generations satisfy all
  six for every `k >= 1`: anomalies do not force three. Test: `k = 1..8` all vanish. (The Witten count is 4 doublets
  per generation, even for every `k`.) Convergent finding with the standard statement; no stake on it beyond
  the test passing.
- **Kobayashi-Maskawa.** The mixing matrix of `n` generations has `n(n-1)/2` angles and `(n-1)(n-2)/2` physical
  phases: 0 phases for `n = 1, 2`; the first phase at `n = 3`. So a CP phase in quark mixing requires `n >= 3`.
  Test: the count by exact integers (phases of a unitary `n x n` with `2n-1` rephasing freedoms removed).
- **The frame's own CP.** The matter excess of the frame comes from the step order (matter does read after travel,
  antimatter the other way; the difference is nonzero only when the reads change from frame to frame:
  `FRAME.md`, `CONST_TAU_WALK.md`). It needs no CP phase in a mixing matrix. Implication for the KM argument: the
  frame removes the cosmological motive for a quark-mixing phase (the Standard Model's `J = 3e-5` phase is far too
  small to make the matter excess in any case) but it does not remove the observed laboratory CP violation (kaons,
  B mesons), which in the three-generation mixing is the one phase. So KM still says `n >= 3` for the SM as
  observed; the frame neither adds to nor weakens it.

## Credits (convergent findings, not our hits)

- Nielsen-Ninomiya: the chiralities of the nodes sum to zero (N1 reproduces it).
- Karsten-Smit: the doubler count of the naive lattice fermion is `2^d` and it cannot be lifted without breaking
  chiral symmetry.
- Kogut-Susskind staggered fermions: 16 doublers in 4D reduce to 4 tastes by spin diagonalisation. The walk's
  analogue is the quotient by the unitary pi-shifts: `G_uni` has order 4 on corners (shifts along axes 1 and 3)
  and quotienting by it leaves 8/4 = 2 nodes (one of each chirality: one Dirac species), against the 4 species
  before; reported, not staked.
- Kobayashi-Maskawa (1973): three generations from the CP phase.

## Verdict rules

N1 is met if the count is 8, 4 + 4, with the `eps` split and the chirality rule as written, and the plants give
8 and 16. N2 is met if `G_uni` has 2 orbits of 4 (and `G_T` 1, `G0` 8); if it is not, the paper count was wrong
and the results say which. N3 is met (as "no family") if no exact orbit has size 3 for the walk, and the symmetric
plant has orbits 1, 3, 3, 1; if the plant does not group in threes the instrument is wrong. The stake is not edited
after its run.

## CORRECTION 2026-11-30, before any code was written or run: the group `G_uni` of N2 is wrong as defined

Working the composition rules on paper after the commit, I found that `G_uni` as defined above (all exact maps with
`tau = +1`) is NOT chirality-preserving and has ONE orbit, not two. Derivation. If `U(Pq + pi n) = eta V U(q)^tau V^{-1}`,
then near a node the effective vector `w(k)` obeys `w'(Pk) = tau R w(k)`, so the Jacobians satisfy `J' P = tau R J` and

    chi' = chi * tau * det(P)                                  (tau^3 = tau, det R = +1)

The shift along axis 2 has `tau = -1`, `P = 1`: it flips chirality (as the formula `chi = cos q_2` requires). But the
product (sign flip of `q_1`: `tau = -1`, `det P = -1`) times (shift along axis 2) has `tau = +1`, `det P = -1`: it is a
unitary exact symmetry (a reflection `x_1 -> -x_1` times `(-1)^{x_2}`, with a spin rotation) and it also flips chirality,
through the reflection. So a group defined by `tau = +1` alone connects all 8 corners. The staked orbit counts for
the reading "unitary" were therefore not the right ones for that group. Nothing has been run; the numbers below
replace the `G_uni` and `G_T` definitions and the N2 numbers, and the paper count is redone.

Groups, all exact by the same test (constant `V`, rational-point check):

- `G0`: the elements with `n = 0`, `eta = +1` (they fix the walk; `tau = +-1` allowed). Orbits on the 8 corners.
- `G_full`: every exact element (any `P`, `n`, `eta`, `tau`).
- `G_chi`: the exact elements with `tau det(P) = +1`: the ones that carry a node to a node of the same chirality
  (a spatial reflection must come with a time reversal, an orientation-preserving map with none).
- `G_{chi,eps}`: `G_chi` with `eta = +1` as well: nodes of the same chirality AND the same quasi-energy.

**N2, redone.** For the walk of the record the exact elements are the 64 maps `(sign flips) x (pi-shifts)` with
`P` a diagonal sign matrix (no permutation), so `G_full` has order 64 and is a 2-group. Orbits on the 8 corners,
by paper count: `G0`: **8**; `G_{chi,eps}`: **4** (four classes of 2: `{000, pi0pi}`, `{pi00, 00pi}`,
`{pipi0, 0pipi}`, `{0pi0, pipipi}`); `G_chi`: **2** (the chirality classes, 4 + 4: `q_2 = 0` and `q_2 = pi`);
`G_full`: **1**. Staked on the reading with the verdict: `G_chi`, **2 orbits of 4**, and all four counts as listed.
The candidate counts 1, 2, 3, 4 are all met by a named group except 3: **no exact group has 3 orbits** on the 8 corners
(the only way to get orbits of size 3 is a symmetry of order divisible by 3, and the exact group is a 2-group).

**Plant 2 and N3 use `G0` orbit sizes.** Walk of the record: `G0` orbits are 8 of size 1 (no permutation is exact). The
symmetric Cayley step: `G0` orbits are `1, 3, 3, 1` by the number of pi's. Under `G_chi` the Cayley plant also has 2
orbits (4 + 4: even and odd weight), so N2 does not separate the two walks; N3 does, through `G0`. This was
already the content of N3; only the group names change.

Everything else in the stake stands.
