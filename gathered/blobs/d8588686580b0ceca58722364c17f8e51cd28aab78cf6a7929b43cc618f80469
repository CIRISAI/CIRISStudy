# RCHARGES1_STAKE: which discrete R symmetry closes the proton, and whether four dimensions can hold it

Written and committed ALONE, before `rcharges.rs` or `tests/rcharges.rs` exist and before any search is run. Exact integers, exhaustive. Reviewed adversarially before this commit (anomaly coefficients re-derived independently; arm B rewritten; three plants replaced). What it follows: `TRIPLET1_RESULTS.md` (the charge rules allow the triplet's reads; `p -> K+ nu-bar` at `6.6e26` yr), `CHARGES1_RESULTS.md` (the search this one extends).

## The search

A discrete R symmetry `Z_N^R`, `N` from 3 to 48. The superpotential carries charge `2 mod N` (the superspace coordinate carries 1, so a fermion's charge is its superfield's minus 1 and a gaugino's is 1). The charges commute with SO(10): one charge `q` for the 16 (all three families), in `0..N`.

**Arm A, the minimal model:** fields 16 (`q`) and 10 (`h`). Conditions, each an exact congruence mod `N`:

| | condition | congruence |
|---|---|---|
| A1 | the Yukawa `16 16 10` is allowed | `2q + h = 2` |
| A2 | the neutrino operator `16 16 10 10` (Weinberg) is allowed | `2q + 2h = 2` |
| A3 | the Higgsino mass `10 10` is forbidden | `2h != 2` |
| A5 | the SU(3) and SU(2) mixed anomalies are universal (Green-Schwarz): `A_3 = A_2 mod eta`, `eta = N` for odd `N`, `N/2` for even | `A_3`, `A_2` counted by the module from the fermion content: three families of the 16's states, two Higgsino doublets from the 10, the gauginos; Dynkin index 1/2 for a fundamental, `n` for the adjoint of SU(n). By hand: `A_3 = 6(q-1) + 3`, `A_2 = 6(q-1) + (h-1) + 2` |

A solution is `(N, q, h)` meeting A1, A2, A3, A5. Only these two anomalies are imposed; the hypercharge and gravitational ones can only remove solutions, so "exactly" below is relative to these conditions.

**Arm B, the two-ten model of `TRIPLET1` (Dimopoulos-Wilczek):** fields 16 (`q`), 10 (`h`), 10' (`h'`) and the 45 (`a`) whose vacuum value breaks SO(10). Because the charges commute with SO(10), a 45 with `a != 0` breaks `Z_N^R` when it takes its value, down to the subgroup that leaves the value alone: `Z_g^R` with `g = gcd(N, a)`, every charge read mod `g`. Conditions on the full group, mod `N`:

| | condition | congruence |
|---|---|---|
| B1 | the Yukawa `16 16 10` is allowed | `2q + h = 2` |
| B2 | the triplets are heavy: `10 45 10'` is allowed | `h + a + h' = 2` |
| B5 | the doublets of the 10' are heavy: `10' 10'` is allowed | `2h' = 2` |
| B6 | the doublets of the 10 stay light: the bare mass `10 10'` is forbidden | `h + h' != 2` |

A texture is `(N, q, h, h', a)` meeting B1, B2, B5, B6. Below the unification scale the surviving symmetry is `Z_g^R`. In it the proton operator `16 16 16 16` is forbidden iff `4q != 2 mod g`, and the Higgsino mass `10 10` iff `2h != 2 mod g` (for `g = 1` nothing is forbidden).

## Stakes, with the MISS branch of each

Arithmetic by hand before the run. Arm A: A1 and A2 force `h = 0` and `2q = 2`; A3 reads `0 != 2`, true for `N >= 3`; A5 reads `2 = 0 mod eta`, so `eta` is 1 or 2, so `N = 4`. Arm B: B2 mod `g` is `h + h' = 2`, and with B5 it gives `2h = 2 mod g`; with B1, `4q = 4 - 2h = 2 mod g`.

- **R1 (arm A is unique).** HIT iff the solution set over `N = 3..48` is exactly `{(4, 1, 0), (4, 3, 0)}` (the two differ by the matter parity inside `Z_4^R`). MISS: any other set; reported.
- **R2 (what the solution forbids).** At each arm-A solution: `16 16 16 16` forbidden (`4q != 2`), `10 10` forbidden, and the matter-parity-breaking charge counts `16 10` (`q + h`), `16 16 16` (`3q`) and `16 10 10` (`q + 2h`) all different from 2. HIT iff all hold at every solution. MISS: any allowed; reported. No verdict if arm A has no solution.
- **R3 (four dimensions cannot hold it).** Over all textures with `N = 3..48`: the number whose surviving symmetry forbids the proton operator is 0. HIT iff textures exist (count above 0) and that number is 0. MISS: any texture whose surviving symmetry forbids it; reported. No verdict if no texture exists.
- **R4 (nor the Higgsino mass).** Over the same textures: the number whose surviving symmetry forbids `10 10` is 0. HIT iff textures exist and that number is 0. MISS: any; reported. No verdict if no texture exists.

If R1, R3 and R4 are HIT the reading is: the symmetry that forbids the decay is unique, and in a four-dimensional SO(10) with these fields the vacuum value that splits the triplets from the doublets always breaks it to a subgroup that allows both the decay and the Higgsino mass. The projection has to come from a boundary, which is the stake `TRIPLET-C1` carries (`engine/SCAFFOLD.md` §10).

## Plants (each a test, written before the module)

- **P-naive.** The congruence search agrees, set for set, with a second routine that builds each term's charge by summing field charges from a term list.
- **P-anomaly.** With the gaugino contribution removed from A5, arm A's solution set over `N = 3..48` is empty (`A_3 - A_2` becomes `1 - h = 1`).
- **P-count.** From the fermion content, `(A_3, A_2)` at `(N, q, h) = (4, 1, 0)` is `(3, 1)`; at `(6, 1, 0)` it is `(3, 1)` and A5 fails (`2 != 0 mod 3`).
- **P-texture.** `(N, q, h, h', a) = (6, 2, 4, 1, 3)` is a texture, with `g = 3`. `(4, 1, 0, 1, 0)` is not (B2 fails).
- **P-residual.** At the texture `(9, 2, 7, 1, 3)` the full group forbids the proton operator (`4q = 8 != 2 mod 9`) and the surviving `Z_3^R` allows it (`8 = 2 mod 3`). A search that tests the full group instead of the surviving one reports a count above 0 for R3; the test asserts that it does.

## Credit, to be checked against the papers before any results line cites them

The unique `Z_4^R` of the supersymmetric standard model consistent with SO(10) (Lee, Raby, Ratz, Ross, Schieren, Schmidt-Hoberg, Vaudrevange, 2011), and the statement that R symmetries cannot be realised in four-dimensional grand unified theories (Fallbacher, Ratz, Vaudrevange, 2011). Recalled, not opened. If R1, R3 and R4 are HIT they are CONVERGENT FINDINGS on those results, by exhaustive count, within the conditions imposed here.
