# TRIPLET_C1_STAKE: one boundary removes the colour triplet, and what the couplings then fix

DRAFT, written before any code. Module `engine/crates/holon-unify/src/boundary.rs` (not yet written), tests `tests/boundary.rs` (committed before the module), example `examples/triplet_c1.rs`. Rust only, zero dependencies; `running.rs`, `triplet.rs`, `proton.rs`, `spectrum.rs`, `rcharges.rs` reused unchanged. Follows `TRIPLET1_RESULTS.md`, `RCHARGES1_RESULTS.md`, `SPLIT1_RESULTS.md` and the closure rule built in the kernel as S2 (`engine/SCAFFOLD.md` §10, §12; `engine/kernel/S2_RESULTS.md`, branch (a)).

## What is staked

1. **The boundary.** SO(10) in five dimensions on one interval. One wall keeps SO(10); the other wall, the horizon, keeps only Pati-Salam `SU(4) x SU(2)_L x SU(2)_R`. There the 10's colour triplet has boundary value zero and its doublets do not. Matter (the 16) and the Yukawa read sit on the horizon wall. `Z_4^R` (16 at 1, 10 at 0) is unbroken everywhere.
2. **The couplings fix the boundary's two scales.** The tower of states between the compactification scale `M_c` and the cutoff `M_s` must reproduce the two measured combinations of the couplings that TRIPLET1 read as `(M_HC, M_G)`. At the median survivor this needs `ln(M_s/M_c) = 0.239`: one level of the tower below the cutoff, `M_c = 7.8e15` GeV, `M_s = 1.0e16` GeV.
3. **TRIPLET1's `ΔK = 3.06` is not owed.** It is the `K` shift a four-dimensional triplet needs to sit at `1.87e19` GeV and clear Super-Kamiokande through the dimension-five channel. Here that channel has coefficient zero by symmetry and boundary, an exact count. Solved literally, `ΔK(M_s/M_c) = 3.06` has the right sign and gives `ln(M_s/M_c) = 7.56`, `M_s = 1.86e19` GeV, above the Planck mass, and breaks the second coupling combination by a factor `150` in scale. No stake is placed against `3.06`. The tower instead takes the triplet threshold's place in the two unification conditions, (E1) and (E2).
4. **The proton.** `p -> K+ nu-bar` through the triplet is absent (exact count). For `p -> e+ pi0` with matter on the SO(10) wall, the verdict depends on how the tower is cut off, and C4 is staked under both rules. At the median survivor the sharp cutoff gives `1.2e34` to `1.9e34` yr, below Super-Kamiokande's `2.4e34`, and the zeta rule gives `2.9e34` yr, above it. Survivors away from the median fall on both sides of the bound, so C4 stakes the fraction below the bound under each rule. Matter on the horizon wall has zero tree-level gauge amplitude (exact parity count).
5. **A full five-dimensional tower over-supplies.** At `M_s/M_c = 100`, the order the strong-coupling estimate gives, the same running predicts `alpha_s(M_Z) = 0.109`, `9.7 sigma` below the measured `0.1179`.

## 1. The boundary, in the engine's terms and in the published terms

**Published form** (Kawamura 2000-2001; Altarelli and Feruglio 2001; Hall and Nomura 2001-2002; for SO(10) broken to Pati-Salam on one wall, Dermisek and Mafi 2001; all recalled, not opened). Five-dimensional supersymmetry on `S^1/(Z_2 x Z_2')`, the physical interval `y` in `[0, pi R/2]`, `M_c = 1/R`. In four-dimensional N = 1 language a bulk vector multiplet is `(V, Sigma)` and a bulk hypermultiplet is `(H, H^c)`. `P` (at `y = 0`) gives `V` even, `Sigma` odd, `H` even, `H^c` odd. `P'` (at `y = pi R/2`) is an element of SO(10). A component with parities `(P, P')` has the Kaluza-Klein masses `(+,+)`: `2n M_c`, `n >= 0`; `(+,-)` and `(-,+)`: `(2n+1) M_c`; `(-,-)`: `(2n+2) M_c`. Only `(+,+)` has a zero mode. A component is nonzero on a wall only if it is even there.

**The group the engine uses.** `P'` = `diag(-1 x 6, +1 x 4)` on the SO(10) vector, the split `SO(6) x SO(4) = SU(4) x SU(2)_L x SU(2)_R`. Then `10 = (6,1,1) + (1,2,2)`: the 6 of SU(4) is exactly the triplet pair `(3,1,-1/3) + (3bar,1,+1/3)`, and the bidoublet is exactly `H_u + H_d`. `45 = (15,1,1) + (1,3,1) + (1,1,3) + (6,2,2)`; `P'` is `+` on the 21 generators inside a block and `-` on the `6 x 4 = 24` mixed ones.

| component | `(P, P')` | zero mode | levels | on the SO(10) wall `y = 0` | on the horizon wall `y = pi R/2` |
|---|---|---|---|---|---|
| `V` Pati-Salam `(15,1,1)+(1,3,1)+(1,1,3)` | `(+,+)` | yes | `2n` | nonzero | nonzero |
| `V (6,2,2)` | `(+,-)` | no | `2n+1` | nonzero | zero |
| `Sigma` Pati-Salam | `(-,-)` | no | `2n+2` | zero | zero |
| `Sigma (6,2,2)` | `(-,+)` | no | `2n+1` | zero | nonzero |
| `H (1,2,2)`: the doublets | `(+,+)` | yes: `H_u`, `H_d` | `2n` | nonzero | nonzero |
| `H (6,1,1)`: the colour triplets | `(+,-)` | **no** | `2n+1` | nonzero | **zero** |
| `H^c (1,2,2)` | `(-,-)` | no | `2n+2` | zero | zero |
| `H^c (6,1,1)` | `(-,+)` | no | `2n+1` | zero | nonzero |

The parities are computed by the module from `P'` acting on the weights of the 10 and the 45 (`group.rs`), not typed in.

**Pati-Salam to the Standard Model.** On the horizon wall a brane pair `(4bar,1,2) + (4,1,2)` takes a vacuum value along the right-handed neutrino. The stake takes it large against `M_c`. Then the nine generators of Pati-Salam outside the Standard Model obey the odd condition at that wall. All `33` generators of SO(10) outside the Standard Model then sit at the odd levels, and the Standard Model's 12 at the even levels.

**Why SO(10) to Pati-Salam on the wall, and not SU(5).** The engine's group is SO(10) (GROUP1), its matter is one 16 and its reader is one 10 with one coupling (TRIPLET1, TC2), at `tan beta = 48.9`. An inner parity of SO(10) can break it to Pati-Salam or to `SU(5) x U(1)`. Under `SU(5) x U(1)` the 10 is `5 + 5bar`, and a parity there cannot tell the triplet from the doublet. Under Pati-Salam the 10 splits into exactly the triplets and exactly the doublets. One bulk 10 then gives both Higgs doublets as zero modes and keeps the one Yukawa coupling `16 16 10`, which on the horizon wall reads `(4,2,1)(4bar,1,2)(1,2,2)` and still unifies the top, bottom, tau and tau-neutrino couplings. Section 2 shows that the differential running is the same as that of five-dimensional SU(5) with `5 + 5bar` hypermultiplets, exactly, in both combinations that matter. So the SO(10) form is as exact as the SU(5) form for every number staked here. What it leaves open is listed under "Owed".

**The engine's terms: the closure rule at the wall.** S2 built the rule that a transition posts only a closed record (a colour singlet) and refuses otherwise. On the horizon wall the read is the 16 bilinear times the boundary value of the 10. The triplet's boundary value is zero, so a coloured read has no record there: it is refused. The doublet's boundary value is free, so the doublet's read is a closed record. This is TRIPLET1's hypothesis H-C2 ("a read is a colour-singlet record") made exact. TC2's objection, that SO(10) covariance gives the triplet the doublet's strength, does not apply on the horizon wall: SO(10) is broken there, and the two parts of the 10 have independent boundary values.

**Z_4^R in the bulk.** The bulk superpotential `H^c (d_y - Sigma) H` needs `R(H) + R(H^c) = 2` and `R(Sigma) = 0`. With `R(H) = 0` (RCHARGES1) this gives `R(H^c) = 2`. `V` is 0 (gaugino 1); the 16 is 1. Each massive level pairs fermions of R charge `-1` and `+1` in the same representation (the `H`, `H^c` fermions; the gaugino and the `Sigma` fermion), so the levels add nothing to the anomalies. RCHARGES1's anomaly condition is the zero-mode one and is unchanged: its zero modes are the 16s, two Higgsino doublets and the gauginos, which is what this boundary leaves.

## 2. The threshold from the tower

**Coefficients, from the parities.** In the convention of `running.rs` (`d(1/alpha_i)/dt = -b_i/2 pi`, MSSM `b = (33/5, 1, -3)`), a massive level of a vector multiplet in a set of generators adds `-2 T_i` (vector `-3 T`, eaten chiral `+T`); a level of a hypermultiplet adds `T_i(H) + T_i(H^c)`. `T_i` is the Dynkin index under `U(1)_Y` (GUT normalised), `SU(2)`, `SU(3)`; the SO(10) adjoint has `T = 8` under each.

| level | content | `Db = (Db_1, Db_2, Db_3)` |
|---|---|---|
| odd `(2n+1) M_c` | 33 vectors outside the SM: `-2(8 - C(G_i))` | `(-16, -12, -10)` |
| odd | `H (6,1,1) + H^c (6,1,1)`: two triplet pairs, `2 x TRIPLET_PAIR` | `(4/5, 0, 2)` |
| even `(2n+2) M_c` | the SM adjoint: `-2 C(G_i)` | `(0, -4, -6)` |
| even | `H (1,2,2) + H^c (1,2,2)`: two doublet pairs, `2 x DOUBLET_PAIR` | `(6/5, 2, 0)` |

An odd plus an even level is a complete SO(10) level (universal `(-14, -14, -14)`).

**The two combinations.** `K = 3/alpha_2 - 2/alpha_3 - 1/alpha_1` (TRIPLET1; `triplet::k_weight`, weight `3 Db_2 - 2 Db_3 - Db_1`) and `L = 5/alpha_1 - 3/alpha_2 - 2/alpha_3` (weight `5 Db_1 - 3 Db_2 - 2 Db_3`). Both have coefficients summing to zero, so a universal threshold drops out of both.

| | MSSM | triplet pair | doublet pair | odd vectors | even vectors | odd Higgs | even Higgs | light species (MSSM - SM) |
|---|---|---|---|---|---|---|---|---|
| `K` weight | `12/5` | `-12/5` | `+12/5` | `0` | `0` | `-24/5` | `+24/5` | `2` |
| `L` weight | `36` | `0` | `0` | `-24` | `+24` | `0` | `0` | `-8` |

The gauge tower does not enter `K`; the Higgs tower does not enter `L`. For SU(5) in five dimensions (`X, Y`: `Db = -2(5, 3, 2)`, weights `K = 0`, `L = -24`; two `5`-hypermultiplets: the same Higgs rows) the table is identical. This is the exactness claim of section 1.

**The tower sum, and the rule that is staked.** With `x = M_s/M_c`, the sharp rule is `S(x) = sum_{k<x} (-1)^(k+1) ln(x/k)`: every level below `M_s` counts in full and none above it counts. This is the staked rule for C1 to C3 and for C4's first branch. The zeta rule `S = (1/2) ln(pi x/2)` is the sharp rule's smooth envelope. It is reported in C2 and C3 and staked only as C4's second branch. `S` is zero for `x <= 1`, equals `ln x` on `[1, 2]`, is flat on `[2n, 2n+1]` and rises on `[2n+1, 2n+2]`. By Wallis' product, `S -> (1/2) ln(pi x/2)` (Node: `S(1000) = 3.6799` against `3.6797`). `S >= 0` always: the odd levels (triplets, coset vectors) are lighter than the even levels.

**What the couplings require.** TRIPLET1's arm A describes the measured couplings as the MSSM plus one triplet pair at `M_HC`, all three meeting at `M_G`. The orbifold describes the same couplings as the MSSM to `M_s` plus the tower, all three equal at `M_s`. The light species are the same in both and cancel. Matching `K` and `L` at one loop:

`K`: `(12/5) ln(M_s/M_G) - (24/5) S + (12/5) ln(M_G/M_HC) = 0`, so `ln(M_s/M_HC) = 2 S`.  (E1)

`L`: `36 ln(M_s/M_G) - 24 S = 0`, so `ln(M_s/M_G) = (2/3) S`.  (E2)

Subtracting: `S_req = (3/4) ln(M_G/M_HC)`.  (E3)

The tower acts in `K` as one triplet pair at `M_s e^{-2S}`, which for a long tower is `(2/pi) M_c`. So `K` fixes `M_c` near `(pi/2) M_HC`, whatever the length of the tower, and `L` fixes the length.

**At the median survivor** (TRIPLET1's "median tau", `T_SUSY = 714.1`: `M_HC = 6.173e15`, `M_G = 8.487e15`): `S_req = (3/4) ln(1.3749) = 0.2388`. `S_req < ln 2`, so `x` is in `(1, 2)` and `S = ln x`: `ln(M_s/M_c) = 0.2388`, `x = 1.270`. By hand: `ln 1.3749 = 0.3184`, times `0.75` is `0.2388`, `e^0.2388 = 1.270`. Then `M_s = M_HC x^2 = 9.95e15` and `M_c = x M_HC = M_HC^{1/4} M_G^{3/4} = 7.84e15` GeV.

**A second derivation, checked against this one.** A separate hand derivation (one loop, SU(5) on `S^1/(Z_2 x Z_2')`) gave the level coefficients even `(6/5, -2, -6)` and odd `(-46/5, -6, -2)`. Both agree with section 2's table for SU(5) (`K` weights `+24/5`, `-24/5`; `L` weights `+24`, `-24`). Its replacements were `M_HC -> M_c^2/M_s` and `M_G -> M_c^{4/3}/M_s^{1/3}`. The first is exact on a one-level tower (`x` in `(1, 2)`, where `M_s e^{-2S} = M_s/x^2 = M_c^2/M_s`). The second has the tower's `L` term with the wrong sign. The zero modes run to `M_s` and contribute `+36 ln(M_s/M_c)`, and the odd level contributes `-24 ln(M_s/M_c)`, so the total is `36 ln(M_c/m_Z) + 12 L`, not `- 12 L`. The correct replacement is `M_G -> M_c^{2/3} M_s^{1/3}`. Solving `H = M_c^2/M_s`, `G = M_c^{2/3} M_s^{1/3}` gives `M_c = H^{1/4} G^{3/4}` and `M_s = G^{3/2}/H^{1/2}`, which is (E1) to (E3) above.

The pair matters as much as the sign. `G` must be the scale where all three couplings meet with the triplet at `H`, at the same survivor: `M_G(A)`. RUNNING1's `M_U = 1.044e16` (3 TeV, `tan beta = 50`, no species offsets, `D = -0.127`) is a different configuration, and it is not a meeting of all three.

| formula, pair | `M_c` | `M_s` | `M_s/M_c` |
|---|---|---|---|
| corrected, `(6.173e15, 8.487e15)` (same survivor) | `7.84e15` | `9.95e15` | `1.27` |
| corrected, `(6.17e15, 1.044e16)` | `9.15e15` | `1.36e16` | `1.48` |
| as first written, `(6.17e15, 1.044e16)` | `1.36e16` | `2.99e16` | `2.20` |

Only the third row put `M_c` in the frame's epoch. With the corrected formula and the right pair, neither `M_c` nor `M_s` is in the epoch at the median survivor (`M_s` is `0.80` of its lower edge). C3 stakes that, with the epoch as its MISS branch.

At TRIPLET1's other representatives: shortest tau `S_req = 0.835`, `x = 3.46`, three levels, `M_c = 9.25e15`, `M_s = 3.20e16`; lowest `T_SUSY` `0.550`, `x = 1.73`, `M_c = 8.13e15`, `M_s = 1.41e16`; longest tau `-0.119` and highest `T_SUSY` `-0.070`: **no tower solves these two**, because `M_HC > M_G` there and `S` cannot be negative.

**The sign, and TRIPLET1's `ΔK`.** `ΔK` is defined in `examples/triplet1.rs` line 263: `ΔK = (12/5)(1/2 pi) ln(M_need/M_HC(A))`, positive when the triplet must be heavier than arm A puts it. A triplet raised by `ln X` raises the predicted `K(M_Z)` by `(12/5) ln X/2 pi`, so positive `ΔK` means other states must contribute `-ΔK` to the predicted `K(M_Z)`. The tower contributes `-(24/5) S/2 pi`, which is never positive, so its sign is right. Measured against a triplet pair at the cutoff it supplies `ΔK_tower = (12/5) S/pi`. Literal solve of `ΔK_tower = 3.06`: `S = 3.06 x 5 pi/12 = 4.006`. Wallis gives `ln(pi x/2) = 8.01`, `x = 1919`, `ln x = 7.56` (Node: `x = 1919.2`). Then `M_s = M_HC e^{2S} = 1.86e19` GeV, which is above `M_PLANCK_GEV = 1.22e19` and is T4's `1.87e19` again by construction. (E2) would then need `M_G = M_s e^{-2S/3} = 1.29e18` against the engine's `8.49e15`. The literal equation therefore asks the tower to do the dimension-five channel's work, which the symmetry does instead (C5), and it contradicts the second combination. The campaign solves (E1) and (E2) together, and `ΔK` is reported, not used.

**For comparison, the one-loop MSSM-only route.** From `D = 0.2026` and `M_U = 1.6685e16` at `T_SUSY = 721` (no species offsets), (E1) and (E2) give `S = (7 pi/6) D = 0.743` and `x = 3.15`. TRIPLET1 found that the species offsets and the two-loop running move the crossing a long way (T1, T5 both MISS). The stake therefore uses the engine's own `(M_HC, M_G)`, in which both are already included.

## 3. What fixes `M_c`, and the `e+ pi0` lifetime

**`M_c`.** Fixed by the couplings meeting, as `M_U` is fixed now: (E1) and (E2) at the survivor's own species offsets, two loops for the zero modes. At the median survivor, `M_c = 7.84e15` and `M_s = 9.95e15` GeV under the sharp rule. Under the zeta rule, `(1/2) ln(pi x/2) = 0.2388` gives `x = 1.026` and `M_c = 9.70e15`. `M_s = M_HC e^{2 S_req} = 9.95e15` does not depend on the rule, because (E1) and (E3) fix it; the rule only decides how `M_s` divides into `M_c` and `x`. `M_s` is below the frame's epoch `[1.25e16, 1.85e16]` GeV (TIERS §7; OBJECT.md, "The frame's own walk"). At the lowest-`T_SUSY` representative `M_s = 1.41e16`, inside the epoch.

**The gauge-boson channel.** An odd mode has wavefunction `cos((2n+1) y/R)`, normalised `sqrt(2)` times the zero mode's at `y = 0`, and zero at `y = pi R/2`.

- **Matter on the SO(10) wall.** Every odd vector couples with `sqrt(2) g`. Only the 24 vectors of `(6,2,2)` (`X, Y` and `X', Y'`) carry baryon number to leptons. The nine Pati-Salam vectors outside the SM (the `SU(4)` leptoquarks and `W_R`) conserve baryon number; their mass, set by the brane vacuum value, is owed. The `(6,2,2)` exchange sums to `2 g^2 sum 1/((2n+1) M_c)^2`. Taken over the full tower this is `(pi^2/4) g^2/M_c^2`, so `M_eff = (2/pi) M_c`. Taken over the one level below `M_s` it is `2 g^2/M_c^2`, so `M_eff = M_c/sqrt 2`. With RUNNING1's bare formula (`proton::lifetime_years`, `k = 1`), `tau = tau_ref (M_eff/M_ref)^4`. The reference is the nearby T5 row of TRIPLET1 (`T_SUSY = 721`): `tau = 1.043e35` yr at `M_G = 8.509e15`, so `1/alpha = 26.34`. The engine run uses the orbifold's own `1/alpha` at `M_c` in place of `26.34`: the tower moves the unified coupling by about 2 % between the two descriptions, which is 4 % in `tau`. Sharp rule (`M_c = 7.84e15`): **`tau` from `1.23e34` (full tower) to `1.88e34` (one level) yr**, both below `2.4e34` (`proton::SUPER_K_E_PI0_YEARS`; the 2020 Super-Kamiokande limit, recalled). The estimate is a range because the cutoff rule does not decide whether the tree sum includes the levels above `M_s`. Zeta rule (`M_c = 9.70e15`, full tower): `2.9e34` yr, above the bound. The bare formula is one boson's dimensional estimate and does not count `X'` and `Y'` separately from `X` and `Y`. At equal mass they add amplitude, which shortens `tau` by an order-one factor (recalled, not derived; owed). That factor can move the zeta-rule value across the bound but cannot move the sharp-rule value above it.
- **Matter on the horizon wall** (the placement of section 1). Each of the 24 `(6,2,2)` vectors is odd at that wall, so its wavefunction there is zero at every level. The tree-level baryon-violating gauge amplitude is exactly zero.

Scaling for the record: `tau ∝ M_c^4`; the `M_c` band of C3 (`[5.5e15, 1.1e16]` against `7.84e15`) moves the SO(10)-wall lifetime from `0.24` to `3.9` times its central value.

## Stakes, each with its MISS branch

The engine's solve: run the SM to `m_S`, step to the MSSM with the species offsets (`triplet::setup_for`), switch on the tower's levels `k M_c < M_s` as thresholds with the `Db` of section 2 (one loop; the Higgs levels also carry `2 x` the two-loop `bij` of `TRIPLET_PAIR`, `DOUBLET_PAIR`; vector levels one loop only), and find `(M_c, x)` such that `1/alpha_1 = 1/alpha_2 = 1/alpha_3` at `M_s = x M_c`. For each `x`, a bisection on `ln M_c` puts the 1-2 crossing at `x M_c`; then a bisection on `ln x` over `(1, M_PLANCK_GEV/M_c]` sets `D = 0` there, with the sharp rule. The solve refuses with "no tower: `M_HC > M_G`" if `D` has the same sign at both ends because `S_req <= 0`. It refuses with "cutoff above the Planck mass" if a root would need `M_s > M_PLANCK_GEV`. "Median survivor" is TRIPLET1's representative "median tau" (index 2576).

| stake | HIT iff | estimate (section 2, 3) | MISS |
|---|---|---|---|
| **C1** sign and solvability | the solve has a root at the median, shortest-tau and lowest-`T_SUSY` representatives, and refuses ("no tower: `M_HC > M_G`") at the longest-tau and highest-`T_SUSY` ones; over all 3851 survivors the fraction with a root lies in `[0.70, 0.97]` | roots at 3 of 5; the fraction is an estimate from the marginal medians (`M_HC/M_U` 0.37, `M_G/M_U` 0.55), not from a joint count | MISS-reps: any representative on the other side. MISS-fraction: the representatives as staked, the fraction outside the band |
| **C2** the length of the tower | at the median survivor, under the sharp rule, `ln(M_s/M_c)` in `[0.10, 0.45]` and exactly one level (`k = 1`) below `M_s`. Reported only: the zeta rule's `x` | `0.239`, one level; zeta `x = 1.026` | MISS-long: two or more levels. MISS-band: one level, `ln x` outside the band. MISS-none: no level. Each value is reported |
| **C2b** a five-dimensional tower over-supplies | at the median survivor with `x = 100` held fixed and `alpha_s(M_Z)` solved for `D = 0`: `alpha_s` in `[0.105, 0.113]` | `0.1092` (`-9.7 sigma`); `x = 10` gives `0.1135` | MISS-high: `alpha_s > 0.113`, so a long tower is compatible with the measured coupling. MISS-low: `alpha_s < 0.105`, so the tower over-supplies more than estimated |
| **C3** `M_c` | at the median survivor, under the sharp rule, `M_c` in `[5.5e15, 1.1e16]` GeV and `M_s` in `[7e15, 1.25e16)` (below the epoch). Reported only: the zeta rule's `M_c`, and the median over survivors with a root | `7.84e15`, `9.95e15`; zeta `M_c = 9.70e15` | MISS-epoch: `M_s >= 1.25e16`, a reading for the frame. MISS-band: any other value outside its band |
| **C4** `p -> e+ pi0`, two rules | matter on the SO(10) wall, over the survivors with a root. C4-sharp: under the sharp rule (one-level sum) the fraction with `tau < 2.4e34` is in `[0.5, 0.9]`. C4-zeta: under the zeta rule (full-tower sum) the fraction is in `[0.1, 0.5]`. HIT iff both. Reported, not staked: the median survivor's two values. Horizon wall: 0 of the 24 `(6,2,2)` generators is even at `y = pi R/2` at any level `n <= 64` (integer parity bookkeeping) | median: sharp `1.88e34` (one level; `1.23e34` full tower), zeta `2.9e34`. `tau < 2.4e34` needs `M_c < 8.3e15` (sharp, one level) or `M_c < 9.3e15` (zeta, full). The fractions are estimates from the median and the spread of `M_HC` (p10 to p90 `5.0e15` to `9.6e15`). At `(M_HC, M_G) = (8e15, 1e16)` the sharp rule gives `x = 1.18`, `M_c = 9.46e15` and `tau = 4.0e34`, above the bound | MISS-sharp-high or MISS-sharp-low: the sharp fraction is above `0.9` or below `0.5`. MISS-zeta-high or MISS-zeta-low: the same for the zeta fraction outside `[0.1, 0.5]`. Each fraction is read on its own. The horizon-wall clause misses if any generator is even |
| **C5** the kaon channel is zero | (a) Exhaustive count of superpotential monomials of degree 1 to 4 in `Q, u^c, d^c, L, e^c, N^c, H_u, H_d` with `Z_4^R` charge 2 mod 4, SU(3) triality 0, an even number of doublets, `sum 6Y = 0`, and a nonvanishing SU(2) singlet: matter counted by flavour (three generations). A monomial passing these conditions is dropped only if exactly two doublets are the same field and flavour, or exactly three coloured SU(2)-singlet fields include two of the same field and flavour. Exactly 54 flavour monomials of 7 field types (`Q u^c H_u`, `Q d^c H_d`, `L e^c H_d`, `L N^c H_u`, 9 each; `N^c N^c`, `L L H_u H_u`, `N^c N^c H_u H_d`, 6 each). 0 violate baryon number and 0 are `H_u H_d`. (b) Monomials of a 16 bilinear with any component of `H^c`: 0 (charge `1 + 1 + 2 = 0 mod 4`). (c) In the Kaluza-Klein triplet mass matrix truncated at `N` levels, `N = 1..64`, rows `(T_H, T^c)` and columns `(Tbar_H, Tbar^c)`, the `(T_H, Tbar_H)` element of the inverse is exactly 0: the only masses pair `H` with `H^c`, and `H H` is forbidden (`R = 0`). | by hand (`c5.mjs` agrees: 54, 0, 0) | any count different; reported |
| **C6** the Higgsino mass | (a) Under unbroken `Z_4^R` the count of allowed `H_u H_d` terms (superpotential, any wall, any level) is 0. (b) With a constant superpotential `W_0` (charge 2) as the only source of breaking, the Kähler term `H_u H_d` (charge 0) is allowed: count 1, so `mu = c m_3/2` (Giudice-Masiero, recalled). | counts 0 and 1 | either count different; reported |

**On C6's window (owed, not staked).** `c m_3/2` must lie in SPECTRUM1's window, `mu` in `[2.6, 19]` TeV with median `4.4` TeV. The engine has no `m_3/2` to test this against. The brief gave `522` to `1724` GeV. That is the `T_SUSY` window (RUNNING1), not the Higgsino's. Through `T_SUSY = |mu| (M_2/M_3)^(28/19) [...]` it puts `|mu|` at `2.6` to `19` TeV (SPECTRUM1_RESULTS), and at `1` to `2` TeV for SPLIT1's heavy scalars. The same `W_0` that gives `mu` regenerates the dimension-five operator with coefficient about `m_3/2/M_P^2`. Against TRIPLET1's `1/M_HC` that is about `m_3/2 M_HC/M_P^2 = 4.6e-18` (at `m_3/2 = 4.4` TeV, reduced Planck mass), which puts `tau(K+ nu-bar)` above `1e60` yr. This is an estimate; it is not staked. The breaking scale is `(m_3/2 M_P^2)^(1/3) = 3e13` GeV.

## Plants (each a test that must fail for its stated reason)

- **P-zero-mode.** The triplet `(6,1,1)` of `H` given `(+,+)`, the doublets `(+,-)`. A triplet pair now has a zero mode at `m_S`, the doublet pair loses its zero mode, and the Higgs tower's `K` term changes sign. (E1) becomes `ln(M_s/M_HC) = 2 ln(M_s/m_S) - 2S`, and with (E2), `S_req = (3/4) ln(M_G M_HC/m_S^2) = +44.9` at the median. Then `M_s = M_G e^{2 S_req/3}` is far above `M_PLANCK_GEV`. The solve must refuse with "cutoff above the Planck mass", and C5(c) gains a massless `T_H`. If the solve returns a root, the instrument is wrong.
- **P-complete.** Every component of the 10 and the 45 at the same levels (a complete SO(10) or SU(5) multiplet per level, no differential running). `S = 0` for every `x`, so (E3) needs `ln(M_G/M_HC) = 0` against `0.318`. The solve must refuse at the median. If it does not, the tower's `Db` are not entering.
- **P-double.** Arm A's `M_HC = 6.173e15` threshold left in beside the tower. (E1) then reads `-(24/5) S = 0`, so `S = 0`, `x <= 1`, no level, and `M_s = M_G(A)`: the solve collapses onto arm A and C2's band (one level, `ln x >= 0.10`) fails. The test asserts the collapse: `M_s/M_G(A)` within `1e-3` of 1.
- **P-sign.** Every level's `Db` with its sign flipped, vectors and Higgs. (E1) becomes `ln(M_s/M_HC) = -2S`, (E2) becomes `ln(M_s/M_G) = -(2/3) S`, and (E3) gives `S = -(3/4) ln(M_G/M_HC) = -0.239` at the median. There is no root, and the solve must refuse with "no tower".
- **P-R.** A brane mass `epsilon H H` at `y = 0` (it breaks `Z_4^R`): C5(c)'s element becomes nonzero, `epsilon`-proportional. With the R condition removed, C5(a)'s baryon-violating count becomes 103 flavour monomials of 5 types (`Q Q Q L`, `Q Q Q H_d`, `u^c u^c d^c e^c`, `u^c d^c d^c`, `u^c d^c d^c N^c`; `c5.mjs`). With three flavours they do not vanish by antisymmetry.
- **P-reduce.** With `M_c` above `M_s` (no level), the solve's crossing equals `triplet::unify` with no thresholds at the same setup, `M_G` and `1/alpha` to `1e-6` relative.
- **P-weights.** The module's `Db` reproduce section 2's table exactly; the `K` weight of every vector level is 0 and of the Higgs levels `-24/5`, `+24/5`; the `L` weights are `-24`, `+24`, 0, 0; an odd plus an even level is universal; `S(1000.99)` is within `1e-3` of `(1/2) ln(pi 1000.99/2)`.
- **P-parity.** The parities come from `P'` on the weights: 24 generators of the 45 odd, 21 even; 6 components of the 10 odd, 4 even. With `P'` replaced by the order-4 element `J` (`J^2 = -1` on the vector; the complex structure whose commutant is `U(5)`), conjugation by `J` leaves 25 generators of the 45 even and 20 odd. On the 10, `J` has eigenvalue `+i` on the 5 and `-i` on the 5bar, so each class holds a whole 5 or 5bar, triplet and doublet together. No class equals "the triplets", and the test asserts that the doublet/triplet separation is lost.

## Arithmetic before the run, and where every number comes from

| number | value | source |
|---|---|---|
| `M_HC(A)`, `M_G`, `T_SUSY`, `M_U0` at the median survivor | `6.173e15`, `8.487e15`, `714.1`, `1.674e16` | `TRIPLET1_RUN.txt`, representatives table |
| the same at the other four representatives | `(6.018e15, 1.833e16)`, `(1.121e16, 9.570e15)`, `(4.691e15, 9.767e15)`, `(1.490e16, 1.358e16)` | same |
| `D`, `M_U0` at `T_SUSY = 721` | `0.2026`, `1.6685e16` | `TRIPLET1_RUN.txt`, T1 lines |
| `ΔK`, `M_need` | `3.062`, `1.870e19` | `TRIPLET1_RUN.txt` T8; definition `examples/triplet1.rs:263` |
| `tau(e+ pi0)`, `M_G/M_U0` at `T_SUSY = 721` | `1.043e35`, `0.5100` | `TRIPLET1_RUN.txt` T5 |
| triplet and doublet pairs | `(2/5, 0, 1)`, `(3/5, 1, 0)` | `triplet.rs` `TRIPLET_PAIR`, `DOUBLET_PAIR`; weight `k_weight` |
| light species `Db` sum | `(5/2, 25/6, 4)` | `TRIPLET1_STAKE.md`, species thresholds |
| `m_p`, `hbar`, year, Planck mass | `0.93827208816`, `6.582119569e-25`, `3.15576e7`, `1.220890e19` | `units.rs` `M_PROTON_GEV`, `HBAR_GEV_S`, `YEAR_S`, `M_PLANCK_GEV` |
| Super-K `e+ pi0` | `2.4e34` yr | `proton.rs` `SUPER_K_E_PI0_YEARS` |
| `alpha_s`, its `sigma` | `0.1179`, `0.0009` | `running::Inputs::PDG24` |
| epoch | `1.25e16` to `1.85e16` GeV | `TIERS.md` §7; `OBJECT.md` |
| `mu` window, median | `2.6` to `19` TeV, `4.4` TeV | `SPECTRUM1_RESULTS.md` |
| strong-coupling cutoff | `M_s/M_c ~ 24 pi^2/g^2 ~ 500` at `1/alpha = 26` | naive dimensional analysis, an estimate (recalled form) |
| `alpha_s` at fixed `x` | `delta(1/alpha_3) = (4/3)(S(x) - S_req) x 9/(14 pi)` | from (E1), (E2): `d ln M_HC = -(5 pi/3) d(1/alpha_3)`, `d ln M_G = -(pi/9) d(1/alpha_3)` at one loop |

The Node checks are `c1.mjs` (tower sums, weights, the solves at the representatives, the literal `ΔK` solve, `alpha_s` at fixed `x`, the lifetimes) and `c5.mjs` (the C5 count by flavour and P-R's list), in the session scratchpad under `dtc1/`. They are arithmetic aids and are not the campaign's instrument.

**Blind note.** Every band above was written before the engine computed any number of this campaign. The Node checks use only numbers already published in `TRIPLET1_RUN.txt` and `TRIPLET1_RESULTS.md` (the five representatives and the medians) and constants from the source files listed. They do not read the survivors' spectra. C1's survivor fraction is an estimate from published marginal medians, and it is labelled as one.

## Owed (named, not staked)

- **A finite brane vacuum value.** If the Pati-Salam breaking is not large against `M_c`, the nine generators outside the SM have a four-dimensional threshold at that scale instead of odd levels.
- **The brane breaking sector's leftover states.** The `(4bar,1,2) + (4,1,2)` pair leaves `Q`, `d^c`, `L` pairs after the Goldstones are eaten: `K` weight `+24/5`, `L` weight `-12` per set at mass `m_b`. With `l_b = ln(M_s/m_b)`, (E3) becomes `S_req = (3/4) ln(M_G/M_HC) + (7/4) l_b`. The stake sets `l_b = 0`. The brane term `H^c(6,1,1) (4bar,1,2)(4bar,1,2)` (charge 2, allowed) can give the `d^c` pairs their mass.
- **Brane gauge kinetic terms** at the walls, neglected here (they are subleading if the theory is strongly coupled at `M_s`, which C2 says it is not).
- **A bulk 16.** `P'^2 = -1` on the spinor (three rotations by `2 pi`), so a bulk 16 needs a phase convention. Matter is kept on a wall.
- **Brane operators of dimension six** on the horizon wall (`Q Q u^c† e^c†` in Pati-Salam form, allowed by `Z_4^R`), coefficient `c/M_s^2` with `c` not fixed. At `c = 1` the bare formula gives about `2e35` yr.
- **The coefficient `c` in `mu = c m_3/2`** and the mediation that sets `m_3/2`.
- **The kernel test.** A walk with a read half on S2's carrier, in which a coloured read at the wall is offered and refused by gate G6's rule. Here the tie is the parity table; the kernel-level demonstration is a separate rung.
- **The record's wording.** `engine/SCAFFOLD.md` §10 lists `ΔK = 3.06` as what "the couplings ... owe". In TRIPLET1 the couplings meet at arm A's `M_HC`; `3.06` is owed by the dimension-five channel. This stake is not the place to change that line; it is flagged for the lead.

## Credit (recalled, not opened)

Kawamura, Prog. Theor. Phys. 103 (2000) 613 and 105 (2001) 999; Altarelli and Feruglio, Phys. Lett. B 511 (2001) 257; Hall and Nomura, Phys. Rev. D 64 (2001) 055003, D 65 (2002) 125012 (the differential running and `M_s/M_c` near `10^2`), D 66 (2002) 075004; Barbieri, Hall and Nomura for the `S^1/(Z_2 x Z_2')` mode conventions; Dermisek and Mafi, Phys. Rev. D 65 (2002) 055002 (SO(10) to Pati-Salam on the wall); Giudice and Masiero, Phys. Lett. B 206 (1988) 480; Lee, Raby, Ratz, Ross, Schieren, Schmidt-Hoberg and Vaudrevange (the `Z_4^R`, read in RCHARGES1). If C2 and C5 are HIT, the boundary construction and the vanishing of the dimension-five operator are CONVERGENT FINDINGS on Kawamura and Hall-Nomura. Two readings are this engine's own: the one-level tower forced by the survivors' own `(M_HC, M_G)`, and the split of the SO(10)-wall verdict across survivors and cutoff rules. Each reference is checked against the paper before a results line cites it.

**Amendment, before the run (2026-12-01).** C4 as frozen at `923ee8b9` staked the median survivor's two lifetimes. The review's off-median point shows the median does not speak for the survivor set, so C4 now stakes, under each rule, the fraction of rooted survivors whose unified-wall lifetime is below `2.4e34` yr; the median's values are reported. No engine number of this campaign existed when this was written.

**Amendment, before the run (2026-12-01, second).** P-R's brane mass was written as `epsilon H H` and said to make C5(c)'s `(T_H, Tbar_H)` element nonzero. Writing the matrix out shows it does not: the inverse of `[[A, D], [D, 0]]` is `[[0, D^-1], [D^-1, -D^-1 A D^-1]]`, so a mass on `H` leaves the `(T_H, Tbar_H)` block exactly zero and fills the `(T^c, Tbar^c)` block. The entry that fills `(T_H, Tbar_H)` is a mass on the partner, `epsilon H^c H^c` (charge `2 + 2 = 0 mod 4`, so it also breaks `Z_4^R`), on the wall where the partner's triplet is nonzero. P-R now asserts both: with `epsilon H^c H^c` the `(T_H, Tbar_H)` element is nonzero and proportional to `epsilon`; with `epsilon H H` it stays exactly zero and the `(T^c, Tbar^c)` block is the one that moves. No engine number of this campaign existed when this was written.

**Amendment, after the first test run and before the survivor scan (2026-12-01, third).** The tests were run once; two instrument faults showed, and the median survivor's root had been seen when this was written (`M_c = 7.83e15`, `M_s = 9.99e15`, `x = 1.276`, against the hand values `7.84e15`, `9.95e15`, `1.27`). No stake or band is changed.
1. *The inner search.* With `M_c` far below the meeting, the tower drives a coupling to a pole before the couplings meet, and the running refuses. The search on `ln M_c` reads that refusal as "the meeting is not below the cutoff", the same sign as no crossing below `1e19` GeV. Before this the solve refused at every `x`.
2. *P-complete.* The plant is a one-loop statement: complete multiplets have no differential running at one loop. The stake's truncation gives the Higgs levels their two-loop coefficients and the vector levels none, so a "complete" level still splits the couplings at two loops, and 59 such levels reach `D = 0` (`x = 59.4`, `1/alpha = 150`). P-complete is run with one-loop levels (`bij = 0`), where it tests what it says. The two-loop root is recorded here as a fact about the truncation: with a long tower the missing vector two-loop terms matter, which is one more reason the staked solve is the short tower.
