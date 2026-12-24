# BARRINGTON-3 stake: removing the outside hand in space and time

FROZEN 2026-12-08 (all 7 MUST FIX and 7 SHOULD FIX from `conformance/omega/BARRINGTON3_REVIEW.md` applied in one pass, committed alone before any code, build or run). Sequel to `conformance/omega/BARRINGTON2_STAKE.md` and `BARRINGTON2_RESULTS.md` (`c8f7505d`).

## Spine witnesses and misfit contacts

witness: `CIRISHolon.StraightLine.frame_zero`
witness: `CIRISHolon.StraightLine.frame_moves_one_cell`
witness: `CIRISHolon.StraightLine.cone_frames`
witness: `CIRISHolon.StraightLine.hopPerm`
witness: `CIRISHolon.StraightLine.reach_onsite`
witness: `CIRISHolon.StraightLine.step7_returns`
witness: `CIRISHolon.StraightLine.step8_speeds`
witness: `CIRISHolon.StraightLine.period_four_speed`
witness: `CIRISHolon.Read.read`
witness: `CIRISHolon.Read.read_mixture`
witness: `CIRISHolon.Locks.antiparticle_frame`

misfits: `M-SPINE-UNREAD`, `M-PLANT-OBS`, `M-PLANT-SECTOR`, `M-CONTROL-CANNOT-FAIL`, `M-BOUND-HYPOTHESIS-UNMET`, `M-HOMOG`, `M-VOLUME-SCALE`, `M-COND-PROBE`, `M-NONBIJECTIVE-STEP`, `M-PROBE-EIGENSTATE`, `M-TAG-AS-PROPERTY`, `M-SCREEN-SCOPE-UNSTATED`, `M-SORTS-NOT-SEPARATES`, `M-GAUGE-LAUNDER`

**What the spine proves and what this stake reads.** `StraightLine.lean` proves that one frame `F_0 = S_1(1) S_2(1) S_3(2) S_2(1) S_1(1)` is a translation-invariant bijection with reach `2` half-cells (`1` cell) per axis (`frame_zero`, `hopPerm`, `cone_frames`), that axis waves propagate at speed `1` cell per frame (`step8_speeds`), that period-4 modes exist (`step7_returns`) and have zero velocity along the other two axes whenever one cosine vanishes (`period_four_speed`), and that on-site maps have reach `0` (`reach_onsite`). BARRINGTON-2 (`c8f7505d`) removed input-dependent classical branching using a static gate tape on spin Hilbert space, leaving the time-dependent gate clock and pairwise routing outside. None of those theorems or runs decides whether **time-independent** spatial dynamics built from the walk's own frame `F_0`, its 32-grid spin frames, and local on-site contact execute entangling gates, cluster-generating QCA dynamics with magic, and a fixed 2-input `NAND` program with zero external time-dependent gate clock and zero external time-dependent routing. Those three questions are Lines S1, S2, and S3.

## The question, in one piece

With the external time-dependent gate clock and external time-dependent pairwise router both removed, what can the walk's own spatial dynamics plus local contact compute?

We stake the three smallest decisive autonomous spatial regimes:
- **Line S1 (pure translation-invariant, time-independent `Walk3` multi-particle scattering):** zero external clock, zero spatial defects, zero external routing. Two dual-rail walkers on the `k_1 = k_2 = 0` axis-3 slice of `Walk3` (`F_0 = S_3(2)`) collide under translation-invariant on-site contact `K_occ(2 g)` (`x_A = x_B`). Does parity-selected ballistic scattering execute an exact perfect-entangling `CZ`-class gate with zero dispersion? We also verify the walk's own `(k_1, k_2) = (pi/2, 0)` flat-band cage (`F_cage^2 = -I` in position space along `x_3`, plane wave in `(x_1, x_2)`), calibrated against generic 3D localized wavepacket dispersion in `Walk3` (pre-read gate G6).
- **Line S2 (translation-invariant, time-independent 1D Walk-QCA):** zero external clock, zero spatial defects, zero external routing. On a periodic 1D ring of `L` walk spinors, one fixed uniform step `T_walk = (bigotimes_j y_j) (prod_j K_{j, j+1}(pi/4))` applies the single 32-grid frame `y = U(0, 4, 0)` to every site and the read dilation `K(pi/4)` to every nearest-neighbor bond identically at every step. Does `T_walk` equal the canonical 1D cluster-generating Clifford QCA `T_CQCA = (bigotimes_j H_j) (prod_j CZ_{j, j+1})` up to global phase `e^{-i L pi/4}`, create the 1D cluster state (up to `H^(x L)`) in `2` steps from `|0>^(x L)`, execute 1-step teleported non-Clifford `T * H` (`m_0 = 0`) / `T^dag * H` (`m_0 = 1`) on `L = 4` and 1-step mediated entangling `CZ`-class evolution (`U(0, 0, 4)|+>_1` bridge) on `L = 6` under fixed `Z`-basis readout, stay strictly Clifford under purely unitary evolution (`S_4 = 1` exact), and break the Clifford normalizer in `1` uniform step when `y` is replaced by `y * x` (`S_4 = 81/256`, `M_2 = 4 log_2(4/3) = 1.660150`)?
- **Line S3 (time-independent 3-particle spatial walk on a static multi-track dual-rail pipeline, Childs 2009; Childs, Gosset and Webb 2013):** zero external time-dependent clock, zero time-dependent routing; spatial translation invariance broken by a static spatial geometry of three parallel dual-rail tracks (`A_0, A_1, B`) carrying forward spin `s = 0` under `S_3(2)`, with static 32-grid rail couplers `C_{p, x}` and static pair-selective `r = 1` crossing bridges `V_contact` (`K_occ(pi)`). Repeated application `U_stat^16` of ONE fixed time-independent unitary on the full unrestricted 3-particle spatial Hilbert space (`36^3 = 46,656` basis states, `L = 18` sites x `2` rails per walker) carries the three walkers through the exact 16-layer Clifford+T Toffoli+NOT pipeline (Nielsen and Chuang 2000, Fig. 4.9). Does `U_stat^16` evaluate `NAND(w_0, w_1)` exactly on all `4/4` inputs in `Z[omega][1/2]` with zero spatial leakage outside the output port `x = 16` and exact coherent superposition interference on `|+>|+>|0>`?

## What is inside and what remains outside

- **Inside BARRINGTON-3:**
  - **Zero external time-dependent gate clock** across all three lines S1, S2, S3: evolution is `U^T` for one fixed time-independent spatial unitary `U`.
  - **Zero external time-dependent pairwise routing** across all three lines S1, S2, S3.
  - **Full spatial translation invariance** in S1 and S2: every site has the identical local rule; in S1 two walkers interact strictly at 1D co-location `x_A = x_B`; in S2 nearest neighbors `(j, j+1) mod L` interact identically on every bond and the 1-step gate is encoded in the initial product state at `t = 0`.
  - **Static spatial multi-track geometry** in S3: spatial translation invariance is broken by three static parallel dual-rail waveguide tracks (`p in {A_0, A_1, B}`, `r_p in {0, 1}`), each locked in the forward spin sector `s = 0` of `S_3(2)`, with static spatial rail couplers `C_{p, x}` (whose `2x2` matrices are drawn from the 32-grid frame set) and static crossing bridges `V_contact` bringing only the designated pair's `r = 1` rails into local contact at `x_c` (as in Childs, Gosset and Webb 2013). Time translation invariance is exact.
- **Carrier postulates (carried forward from BARRINGTON-2):**
  - Retaining the read-dilation bath `B` as a persistent, coherent second walker across steps (`K(pi/4)` in S2) is a carrier postulate (`BARRINGTON2_STAKE.md` §Carrier 3).
  - The on-site occupancy phase `K_occ(2 g)` (in S1 and S3) is a postulated local contact phase, not derived from `LORENTZ1–3C`.
  - Deriving the physical coupling angle `g` remains a separate derivation owed; S1 tests both exact `g = pi/4` (Arm E) and the coupling sweep `G_S1 = {0.05, 0.2, 0.5}` (Arm S).
- **Outside BARRINGTON-3:**
  - initial state preparation at `t = 0` (placing walkers at the input ports in S1 and S3; preparing the product initial state in S2);
  - final projective readout at `t = T` (and, to compose arbitrary non-Clifford depth in MBQC / 2D cluster-state lift of S2, mid-circuit adaptive feedback to compensate the `m_0 = 1` Clifford `S^dag` angle flip);
  - **Honest physical boundary on S1:** Pure translation-invariant `S_3(2)` + diagonal `K_occ(2 g)` preserves rail occupation numbers and does not mix rails; single-qubit rail mixing requires either a uniform spin coin (S2) or static spatial rail couplers (S3).
  - **Honest complexity boundary on S2:** 1D time-independent `T_walk = e^{-i L pi/4} T_CQCA` is a 1D Clifford QCA (bond dimension `2` on the 1D cluster state); lifting `T_walk` to **BQP universality** requires either (i) the 2D square-lattice lift generating the 2D cluster state for adaptive MBQC (Raussendorf and Briegel 2001 — where every vertex has degree `4`, so `S^4 = I` and `(bigotimes h_w)(prod K(pi/4)) = (-i)^N e^{-i |E| pi/4} H^(x N) prod CZ`), or (ii) time-dependent global control pulses in 1D (Raussendorf 2005b, *Phys. Rev. A* 72, 052301).

## Carrier

1. **Exact cyclotomic ring (`Cyc<8>` = `Z[omega][1/2]`, `omega = exp(i pi / 8)`, `omega^8 = -1`, `omega^{16} = 1`).** Every 32-grid frame used in BARRINGTON-3 lies inside `Z[omega][1/2]` (`Cyc<8>` in `frames_exact.rs`, obtained via `Mx::narrow::<8>` from `frame::<32>(32, m)`):
   - `id = U(0, 0, 0) = I_2`
   - `a = U(8, 0, 0) = -i s_1 = -i X`
   - `x = U(0, 0, 2) = exp(-i (pi/8) s_3) = e^{-i pi/8} T` (`e^{-i pi/8} = -omega^7`)
   - `xi = U(0, 0, 30) = exp(+i (pi/8) s_3) = e^{+i pi/8} T^dag` (`e^{+i pi/8} = omega`)
   - `u4 = U(0, 0, 4) = exp(-i (pi/4) s_3) = e^{-i pi/4} S` (`e^{-i pi/4} = -omega^6`)
   - `y = U(0, 4, 0) = exp(-i (pi/4) s_2) = H Z`
   - `h_w = U(8, 0, 4) = (-i / sqrt 2) (s_1 + s_3) = -i H` (single 32-grid frame)
   - `c = U(0, 0, 24) = i s_3 = i Z`, `ci = U(0, 0, 8) = -i s_3 = -i Z`
   - `A(pi/2) = turn::<8>(0, 2) = exp(-i (pi/4) s_1) = (I - i s_1) / sqrt 2`
   - `K(pi/4) = diag(e^{-i pi/4}, e^{+i pi/4}, e^{+i pi/4}, e^{-i pi/4})` (`e^{+i pi/4} = omega^2`, `e^{-i pi/4} = -omega^6`)
   - `K_occ(pi/2) = diag(-i, 1, ...)` (`-i = -omega^4`) and `K_occ(pi) = K_occ(pi/2)^2 = diag(-1, 1, ...)`.
   All Arm E operations run in checked `i64` arithmetic (`G3`), reducing common factors of `2` on every state vector and scalar after each step and before taking 4th powers in `S_4` (keeping denominator exponent `e <= 16` so no spurious overflow occurs).

2. **Two-qubit entanglement invariants (Makhlin 2002; Kraus and Cirac 2001).** With Bell basis `Q = (1 / sqrt 2) [[1, 0, 0, i], [0, i, 1, 0], [0, i, -1, 0], [1, 0, 0, -i]]`, `U_B = Q^dag W Q`, and `m(W) = U_B^T U_B`, the local invariants are `G_1 = tr^2(m) / (16 det W)` and `G_2 = (tr^2(m) - tr(m^2)) / (4 det W)`. The maximum concurrence `C_max(W)` equals `1` if `0` lies in the convex hull of the four eigenvalues `{e^{i phi_j}}` of `m(W)`, and `sin(Delta / 2)` otherwise, where `Delta < pi` is their minimal arc span on the unit circle. In Arm S, `C_max` is computed from the eigenvalue phases of `m(W)` directly (avoiding `sqrt(1 - G_1)` derivative amplification at small `g`).

3. **Line S1 carrier (2-walker 1D axis-3 `Walk3` slice + flat-band cage):**
   - **Ballistic pair:** Periodic 1D chain of `L = 16` cells (`x in {0..15}`). Single-walker Hilbert space `C^16 (x) C^2` (`32` states); two-walker space `C^{1024}` (`(x_A, s_A, x_B, s_B)`). Uniform autonomous step `U_S1(g) = K_occ(2 g) (S_3(2) (x) S_3(2))`, where `S_3(2) |x, 0> = |(x + 1) mod 16, 0>`, `S_3(2) |x, 1> = |(x - 1) mod 16, 1>`, and `K_occ(2 g)` multiplies states with `x_A == x_B` by `e^{-i 2 g}` (`1` otherwise).
   - Dual-rail input ports: `x_A^{in}(w_A)` with `s_A = 0` (right-mover) and `x_B^{in}(w_B)` with `s_B = 1` (left-mover). For the staked read: `x_A^{in}(0) = 2, x_A^{in}(1) = 3` and `x_B^{in}(0) = 8, x_B^{in}(1) = 9`. Parametric output ports after `T = 4` steps: `x_A^{out}(w_A) = (x_A^{in}(w_A) + T) mod 16` (`6 + w_A` for the staked rails) and `x_B^{out}(w_B) = (x_B^{in}(w_B) - T) mod 16` (`4 + w_B` for the staked rails).
   - Arm E (`g = pi/4`, exact `Cyc<8>`) and Arm S (`g in G_S1 = {0.05, 0.2, 0.5}`, using BARRINGTON-2's deterministic Horner degree-16/17 trig polynomials in `f64` for bit-for-bit WASM/Rust parity).
   - **Flat-band cage:** Periodic 1D chain `L = 16`, single walker on the `(k_1, k_2) = (pi/2, 0)` slice of `Walk3` (localized along `x_3`, plane wave in `(x_1, x_2)`), `F_cage = A(pi/2) S_3(2) A(pi/2)` in exact `Cyc<8>`, initialized at `|x = 8, s = 0>` and evolved for `t = 1, 2, 4` steps.
   - **3D `Walk3` dispersion control (pre-read calibration gate G6):** `holon_closure::walk3::Walk3::new()` (`64^3` lattice, `u = (1, 0)` at centre `(32, 32, 32)`), evolved for `t = 12` frames (`m2(axis) / (4 * 12^2)` in cells^2/frame^2 against `v_limit = 0.157947`).

4. **Line S2 carrier (1D translation-invariant Walk-QCA on periodic rings `L = 4` and `L = 6`):**
   - `L`-qubit Hilbert space `(C^2)^(x L)` (`16` amplitudes at `L = 4`, `64` at `L = 6`), exact `Cyc<8>`.
   - Uniform translation-invariant step: `T_walk = (bigotimes_{j=0}^{L-1} y_j) * (prod_{j=0}^{L-1} K_{j, (j+1) mod L}(pi/4))`.
   - Non-Clifford translation-invariant step: `T_walk_nc = (bigotimes_{j=0}^{L-1} (y x)_j) * (prod_{j=0}^{L-1} K_{j, (j+1) mod L}(pi/4))`, where `y x = U(0, 4, 0) U(0, 0, 2)` acts identically at every site.
   - Zero external clock, zero spatial defects, zero external routing.

5. **Line S3 carrier (unrestricted 3-particle spatial walk on `L = 18` static parallel dual-rail tracks, `36^3 = 46,656` basis states, exact `Cyc<8>`):**
   - Three dual-rail walkers `p in {0 (A_0), 1 (A_1), 2 (B)}` locked in the forward spin sector `s = 0` of `S_3(2)`, each with longitudinal site `x_p in {0..17}` and rail `r_p in {0, 1}`. Basis index `idx = ((2 x_0 + r_0) * 36 + (2 x_1 + r_1)) * 36 + (2 x_2 + r_2)` (`0 .. 46,655`).
   - One fixed time-independent spatial step `U_stat = S_shift * V_contact * V_rail`, applied identically `T = 16` times (`U_stat^16`):
     1. `V_rail`: at each longitudinal site `x` on track `p`, applies the static 32-grid `2x2` rail coupler `C_{p, x}` (`I_2`, `h_w = U(8, 0, 4)`, `x = U(0, 0, 2)`, `xi = U(0, 0, 30)`, or `a = U(8, 0, 0)`) from the fixed 16-layer Clifford+T Toffoli+NOT table below (Nielsen and Chuang 2000, Fig. 4.9); `I_2` at `x in {16, 17}`.
     2. `V_contact`: static crossing-bridge contact `K_occ(pi)` multiplying by `-1` when the designated pair `(p, q)` at site `x_c` both sit at `x_p = x_q = x_c` on rail `r_p = r_q = 1`:
        - `x_c in {0, 6}`: pair `(A_1, B)`
        - `x_c in {3, 9}`: pair `(A_0, B)`
        - `x_c in {11, 14}`: pair `(A_0, A_1)`.
        (At all other sites and all other `(x_p, x_q)` pairs, `V_contact = I`.)
     3. `S_shift`: uniform `Walk3` forward-sector shift `S_3(2)|_{s=0}` on all 3 tracks (`x_p -> (x_p + 1) mod 18`, leaving `r_p` unchanged).

   **Fixed static 16-layer spatial layout (`x = 0..15`, `I` at `x = 16, 17`):**

   | `x` | `C_{A_0, x}` | `C_{A_1, x}` | `C_{B, x}` | `V_contact` pair (`r = 1` crossing bridge) |
   |---|---|---|---|---|
   | `0` | `I` | `I` | `I` | `(A_1, B)` |
   | `1` | `I` | `I` | `h_w` | — |
   | `2` | `I` | `I` | `xi` | — |
   | `3` | `I` | `I` | `h_w` | `(A_0, B)` |
   | `4` | `I` | `I` | `h_w` | — |
   | `5` | `I` | `I` | `x` | — |
   | `6` | `I` | `I` | `h_w` | `(A_1, B)` |
   | `7` | `I` | `I` | `h_w` | — |
   | `8` | `I` | `I` | `xi` | — |
   | `9` | `I` | `I` | `h_w` | `(A_0, B)` |
   | `10` | `I` | `x` | `h_w` | — |
   | `11` | `I` | `h_w` | `x` | `(A_0, A_1)` |
   | `12` | `x` | `h_w` | `h_w` | — |
   | `13` | `I` | `xi` | `a` | — |
   | `14` | `I` | `h_w` | `I` | `(A_0, A_1)` |
   | `15` | `I` | `h_w` | `I` | — |

## Hand predictions (before any run)

- **S1 (ballistic parity-collision entangler & flat-band cage):**
  - After `T = 4` uniform steps `U_S1(g)^4`, `(w_A, w_B)` arrives at `(x_A^{out}(w_A), s_A = 0; x_B^{out}(w_B), s_B = 1)` = `(6 + w_A, 0; 4 + w_B, 1)` with `0` amplitude at every other site (`100%` localization, `0` dispersion).
  - Rail unitary: `U_rail(g) = diag(e^{-i 2 g}, 1, 1, e^{-i 2 g}) = e^{-i g} K(g)`.
  - At `g = pi/4` (Arm E): `U_rail(pi/4) = diag(-i, 1, 1, -i)`, `det = -1`, Makhlin `(G_1, G_2) = (0, 1)` EXACT, `C_max = 1`.
  - Across `G_S1 = {0.05, 0.2, 0.5}` (Arm S): `0` dispersion (`<= tol_short`), `G_1 = cos^2(2 g) = {0.990033, 0.848353, 0.291927}`, `G_2 = 1 + 2 cos^2(2 g) = {2.980067, 2.696707, 1.583853}`, `C_max = sin(2 g) = {0.099833, 0.389418, 0.841471}`.
  - Flat-band cage `(k_1, k_2) = (pi/2, 0)` from `|x = 8, s = 0>`: at `t = 1`, `F_cage |8, 0> = (1/2)(|9, 0> - i |9, 1> - |7, 0> - i |7, 1>)`, giving exact weights `(0.5, 0, 0.5)` at `x = (7, 8, 9)` (`0` at `x = 8`); at `t = 2`, `-|x = 8, s = 0>` EXACT (`0` weight outside `x = 8`); at `t = 4`, `+|x = 8, s = 0>` EXACT.
- **S2 (translation-invariant 1D Walk-QCA):**
  - Exact identity: `T_walk == -T_CQCA` on `L = 4` (all `16` basis columns exact) and `T_walk == +i T_CQCA` on `L = 6` (all `64` basis columns exact), where `T_CQCA = (bigotimes_j H_j)(prod_j CZ_{j, (j+1) mod L})`.
  - Cluster state: `T_walk^2 |0>^(x 6)` satisfies `(X_{j-1} Z_j X_{j+1}) |psi> = +|psi>` for all `j = 0..5` EXACT.
  - 1-step teleported non-Clifford gate on `L = 4` (`|psi>_0 (x) (x |+>)_1 (x) |+>_2 (x) |0>_3`, 1 step of `T_walk`, `Z`-basis projection on sites `0, 1`): for every basis input `|psi> in {|0>, |1>, |+>, |+i>}` and every outcome `(m_0, m_1) in {0, 1}^2`, each outcome has exact probability `1/4`, site `3` lands unentangled in `|+>_3`, and site `2` lands in `-Z^{m_1} x X^{m_0} H |psi>` EXACT in `Cyc<8>` — equal to `-e^{-i pi/8} Z^{m_1} T H |psi>` for `m_0 = 0` and `-e^{+i pi/8} Z^{m_1} X T^dag H |psi>` (`S^dag` Clifford byproduct / adaptive angle sign flip) for `m_0 = 1`.
  - 1-step mediated `CZ`-class entangling gate on `L = 6` (`|psi_A>_0 (x) (u4 |+>)_1 (x) |psi_B>_2 (x) |0>_3 (x) |0>_4 (x) |0>_5`, where `u4 = U(0, 0, 4) = e^{-i pi/4} S`, 1 step of `T_walk`, `Z`-basis projection on site `1`): sites `(3, 4, 5)` land unentangled in `|+++>_{345}` with `0` amplitude orthogonal to `|+++>_{345}`; for both outcomes `m_1 in {0, 1}`, `P(m_1) = 1/2` EXACT on every computational basis input `|a>_0 |b>_2`, and rescaling by `sqrt 2 = omega^2 - omega^6` yields the exact `4x4` unitary on `(0, 2)`:
    `U_{CZ}^{(m_1)} = e^{+i pi/4} (H_0 (x) H_2) K((-1)^{m_1 + 1} pi/4)`
    (equal to `+i (H_0 S^dag_0 (x) H_2 S^dag_2) CZ_{02}` for `m_1 = 0` and `(H_0 S_0 (x) H_2 S_2) CZ_{02}` for `m_1 = 1`), with exact Makhlin invariants `(G_1, G_2) = (0, 1)` EXACT (`C_max = 1`) for **both** `m_1 = 0` and `m_1 = 1`.
  - Clifford ceiling vs non-Clifford QCA on `L = 4`: `T_walk(y, pi/4)` maps all `8` single-qubit generators `{X_j, Z_j}` (`j = 0..3`) to signed Pauli strings (`is_clifford = true`), and `T_walk^2 |0000>` has exact fourth-moment Pauli sum `S_4 = (1/16) sum_{P in P_4} <psi|P|psi>^4 = 1` EXACT (`M_2 = 0`). Replacing `y` by `y * x` (`T_walk_nc`) fails the Pauli-normalizer check on `X_0` (`is_clifford = false`), and `T_walk_nc^2 |0000>` has exact `S_4 = (3/4)^4 = 81/256` EXACT in `Cyc<8>` and stabilizer Rényi-2 entropy `M_2 = -log_2(81/256) = 4 log_2(4/3) = 1.660150`.
- **S3 (time-independent 3-particle spatial `NAND` walk):**
  - Starting at `|x_0=0, w_0; x_1=0, w_1; x_2=0, 0>` and applying `U_stat` `16` times identically on the full `46,656`-state spatial Hilbert space, all `4/4` inputs `(w_0, w_1) in {00, 01, 10, 11}` land EXACTLY in `-omega^3 |x_0=16, w_0; x_1=16, w_1; x_2=16, NAND(w_0, w_1)>` in `Cyc<8>`, with `0` amplitude on all `46,655` other spatial basis states.
  - Coherent superposition `|+>_{A_0} |+>_{A_1} |0>_B` at `x = 0` evolved by `U_stat^16` matches `(1/2) sum_{w=0}^3 U_stat^16 |w, 0>` EXACT in `Cyc<8>`, and applying `H^(x 2)` to `(A_0, A_1)` at `x = 16` lands in the exact coherent pure target:
    `|psi_target> = (-omega^3 / 4) [ (3|00> + |01> + |10> - |11>) |1>_B + (|00> - |01> - |10> + |11>) |0>_B ]` at `x = 16`,
    with exact density-matrix fidelity `F = <psi_target | rho | psi_target> = 1` in `Cyc<8>` (whereas mid-run projective measurement of `(w_0, w_1)` drops fidelity to `F = 1/4 = 0.25` EXACT).

## Views

- **V1 (S1 spatial scattering & flat-band cage view):** Exact `Cyc<8>` amplitudes at `t = 4` on `C^{1024}` (`L = 16`), extracted `4x4` rail unitary `U_rail`, exact Makhlin `(G_1, G_2)` (Arm E) and `f64` `(G_1, G_2, C_max)` from eigenvalue phases of `m(U_rail)` (Arm S), and flat-band cage amplitudes at `t = 1, 2, 4` on `C^{32}`.
- **V2 (S2 QCA operator, stabilizer, 1-step gate, and magic view):** Exact `Cyc<8>` `T_walk` columns against `e^{-i L pi/4} T_CQCA` (`L = 4, 6`), exact `X_{j-1} Z_j X_{j+1}` eigenvalues on `T_walk^2 |0>^(x 6)`, exact post-projection states for `T * H` / `T^dag * H` (`L = 4`) and mediated `CZ` (`L = 6`, both `m_1 in {0, 1}`, plus orthogonality check on sites `3, 4, 5`), exact Pauli-conjugation check on `{X_j, Z_j}` for `T_walk` vs `T_walk_nc`, and exact `S_4 = (1/16) sum_{P in P_4} <psi|P|psi>^4` in `Cyc<8>` plus `M_2 = -log_2(S_4)` in `f64`.
- **V3 (S3 full `46,656`-state 3-particle spatial view):** Complete `Cyc<8>` state vector on `(L=18, r in {0,1})^3` after `U_stat^16` on all `4` basis inputs, `|+>|+>|0>`, and post-`H^(x 2)` state, plus FNV-1a 64 digests matching Tier B3 WASM bit for bit.

## Kernel tier and referee

- **Kernel tier: Tier B3 (`engine/kernel/b3/86_barrington3.wat`, built to `engine/kernel/b3/b3.wasm` via `engine/kernel/build.sh` with `--features=-simd,-relaxed-simd,-bulk-memory,-threads,-reference-types` and `0` imports; host harness `engine/kernel/gate_barrington3.mjs`).** Hand-written WebAssembly text implementing checked `i64` `Cyc<8>` arithmetic, deterministic degree-16/17 Horner `f64` trig (shared with Tier B2), S1 ballistic scattering (`L = 16`, Arm E and Arm S `G_S1`) and flat-band cage (`t = 1, 2, 4`), S2 `T_walk` (`L = 4, 6`, cluster state, `T*H`, `CZ` for both `m_1 in {0, 1}`) and `T_walk_nc` (`L = 4`, `T_walk_nc^2 |0000>` and exact `S_4`), and S3 full `46,656`-state 3-particle `U_stat^16` (`4` basis inputs, superposition, post-`H^(x 2)`), exporting FNV-1a 64 digests of every staked observable.
- **Bit-for-bit referee: `engine/crates/holon-closure`** (`src/barrington3_ref.rs` and `examples/barrington3.rs`). Every exported FNV-1a 64 digest of Tier B3 WASM is matched bit for bit against this referee before any staked read (G0). The pre-read 3D `Walk3` dispersion calibration gate G6 uses `holon_closure::walk3::Walk3` directly (already bit-for-bit gated with Tier S1 `60_walk3.wat` in `engine/kernel/S1_RESULTS.md`).

## Derived tolerances

All Arm E checks in S1, S2, and S3 are EXACT in `Z[omega][1/2]` (`0` tolerance). All `f64` tolerances are derived from IEEE-754 unit roundoff `u = 2^-53 = 1.1102230246251565e-16`:
1. **Short-circuit `f64` tolerance (`tol_short = 1e-12`):** In S1 Arm S, `T = 4` steps + `4x4` Makhlin multiplies + diagonal `m(U_rail)` eigenvalue phases (`+-2 g`) involve `< 200` complex ops (`200 * 16 * u = 3.55e-13 <= 1e-12`).
2. **Concurrence boundary edge (`tol_Cmax = 1e-6`):** Derived as in BARRINGTON-2 (`C_max = sqrt(1 - G_1)` on the Ising slice, `sqrt(tol_short) = 1e-6`).
3. **Magic positivity tolerance (`tol_magic = 1e-11`):** Exact `S_4` is evaluated in `Cyc<8>` (`S_4 == 1` exact for stabilizer states, `S_4 == 81/256` exact for `T_walk_nc^2 |0000>`). Converting `S_4` to `M_2 = -log_2(S_4)` in `f64` has derivative `|d(-log_2 x)/dx|_{x=1} = 1 / ln 2 < 1.45` and `256` Pauli terms (`256 * 16 * u / ln 2 = 6.56e-13 <= 1e-11`).
4. **G6 3D `Walk3` calibration bars:** Norm bar `1e-10` is inherited directly from Tier S1 gate J2 (`engine/kernel/S1_RESULTS.md`; additionally, through `t = 12` frames, every `Walk3` amplitude is an exact dyadic rational `k / 2^{48}` in `f64` with `0` rounding error). Finite-`t` dispersion window `[0.14, 0.18]` and cross-axis spread `0.02` around `v_limit = 0.157947` are cited from `engine/kernel/S1_RESULTS.md` line 7 (at `t = 13`, `m2 / (4 t^2)` sits `0.5%` to `2.3%` above `v_limit`, i.e., `0.1587` to `0.1616`, well inside `[0.14, 0.18]` with spread `< 0.004 < 0.02`).

## Theorem hypotheses constructed by the instrument

| theorem | hypotheses required | how the instrument constructs and gates each hypothesis |
|---|---|---|
| `StraightLine.hopPerm`, `cone_frames`, `step8_speeds`, `period_four_speed` | bijective axis-3 hop `S_3(2)`, reach `1` cell/frame, zero dispersion on `k_1 = k_2 = 0`, zero velocity along `x_3` at `k_1 = pi/2` | G1 verifies exact unitarity of `F_cage` (`32x32`), local factors of `U_S1` and `U_stat`, and step-by-step `||psi||^2 = 1`; G2 verifies all Carrier §1 32-grid frames in `Cyc<8>` |
| Schlingemann, Vogts and Werner (2008); Gütschow et al. (2010); Raussendorf and Briegel (2001) | translation-invariant 1D Clifford QCA `T_CQCA = H^(x L) prod CZ`, cluster stabilizers `X_{j-1} Z_j X_{j+1}`, 1-step teleported `T*H`/`T^dag*H` and `Y`-basis (`|+i>`) bridge local complementation for `CZ` | S2 constructs `T_walk = (bigotimes_j y_j)(prod_j K_{j,j+1}(pi/4))`, proves `T_walk == e^{-i L pi/4} T_CQCA` exact on `L = 4, 6`, verifies all `6` cluster stabilizers, and checks `T * H` / `T^dag * H` (`L = 4`) and `u4 |+>_1`-mediated `CZ` (`L = 6`) |
| Gottesman–Knill (Gottesman 1998); Leone, Oliviero and Hamma (2022) | Clifford unitary normalizing the `L`-qubit Pauli group (`S_4 = 1`, `M_2 = 0`) vs non-Clifford magic generation (`S_4 < 1`, `M_2 > 0`) | S2 checks conjugation of all `8` Pauli generators `{X_j, Z_j}` on `L = 4` and exact `S_4` in `Cyc<8>` for `T_walk` (`S_4 = 1`) vs `T_walk_nc` (`S_4 = 81/256`) |
| Childs (2009); Childs, Gosset and Webb (2013); Nielsen and Chuang (2000) Fig. 4.9 | time-independent multi-particle walk on static spatial dual-rail tracks with static rail couplers and static pair-selective crossing bridges | G4 verifies zero time-dependence (identical step function runs `16` times with no step index `t` or input `w` passed in); S3 runs `U_stat^16` on all `46,656` spatial states and verifies `4/4` exact `NAND` + coherent superposition interference (G5) |

## Gates

All gates G0 to G6 must pass GREEN and all plants P-G0 to P-G6 and P1 to P3 must be CONVICTED before any staked line S1 to S3 is read.

- **G0 (kernel against referee, bit for bit).** Tier B3 `b3.wasm` passes `wasm-tools validate --features=-simd,-relaxed-simd,-bulk-memory,-threads,-reference-types` with `0` imports, and every exported FNV-1a 64 digest — S1 Arm E (`4` inputs), S1 Arm S (`G_S1` `U_rail` bit patterns), S1 flat-band cage (`t = 1, 2, 4`), S2 `T_walk` (`L = 4, 6`), S2 cluster state (`T_walk^2 |0>^(x 6)`), S2 `T * H` (`L = 4`), S2 `CZ` (`L = 6`, both `m_1 in {0, 1}`), S2 `T_walk_nc^2 |0000>` and exact `S_4`, and S3 (`4` basis inputs, superposition, post-`H^(x 2)`) — matches the Rust referee with `0` differing bits (EXACT).
- **G1 (exact operator unitarity and norm preservation).** Full exact matrix unitarity `U U^dag = I` in `Cyc<8>` for `F_cage` (`32x32`), `T_walk` (`L = 4`: `16x16`; `L = 6`: `64x64`), and `T_walk_nc` (`L = 4`: `16x16`); for `U_S1` and `U_stat`, exact unitarity `C C^dag = I_2` of every local `2x2` factor, unit modulus `|z|^2 = 1` of every contact phase, bijectivity of every spatial shift, AND exact `||psi||^2 = 1` at every step on every run trajectory; in S1 Arm S, `||U_rail(g) U_rail(g)^dag - I_4||_max <= tol_short`.
- **G2 (32-grid frame identities).** Via `frame::<32>(32, m).narrow::<8>()`, verify EXACT in `Cyc<8>`: `a = U(8, 0, 0) = -i X`, `x = U(0, 0, 2) = e^{-i pi/8} T`, `xi = U(0, 0, 30) = e^{+i pi/8} T^dag`, `u4 = U(0, 0, 4) = e^{-i pi/4} S`, `y = U(0, 4, 0) = H Z`, `h_w = U(8, 0, 4) = -i H`, `c = U(0, 0, 24) = i Z`, `ci = U(0, 0, 8) = -i Z`, `A(pi/2) = turn::<8>(0, 2) = (I - i s_1)/sqrt 2`, and `K_occ(pi) == K_occ(pi/2)^2`.
- **G3 (zero checked `i64` overflow).** Every checked `i64` arithmetic operation in Tier B3 WASM and Rust finishes with `0` overflows (EXACT).
- **G4 (translation invariance and structural time-independence).** (a) Exact commutation `[U, T_shift] = 0` in `Cyc<8>`: on S1 `U_S1(pi/4)` for the simultaneous 1-site shift `T_shift |x_A, s_A; x_B, s_B> = |(x_A+1) mod 16, s_A; (x_B+1) mod 16, s_B>` across all `1,024` basis states; on `F_cage` for the 1-site shift `|x, s> -> |(x+1) mod 16, s>` across all `32` basis states; and on S2 `T_walk` (`L = 4, 6`) and `T_walk_nc` (`L = 4`) for the cyclic site shift `|b_0 ... b_{L-1}> -> |b_{L-1} b_0 ... b_{L-2}>` across all `2^L` basis states. (b) Structural API check: the S1, S2, and S3 step functions take NO step index `t` and NO input bit `w`.
- **G5 (S3 coherent superposition and density-matrix interference).** Applying `U_stat^16` to `|+>_{A_0} |+>_{A_1} |0>_B` at `x = 0` equals `(1/2) sum_{w=0}^3 U_stat^16 |w, 0>` EXACT in `Cyc<8>`, and applying `H^(x 2)` to `(A_0, A_1)` at `x = 16` matches `|psi_target>` EXACT in `Cyc<8>` with exact density-matrix fidelity `F = <psi_target | rho | psi_target> = 1` in `Cyc<8>`.
- **G6 (3D `Walk3` dispersion calibration, pre-read gate).** `Walk3::new()` evolved for `12` frames has `|norm - 1| <= 1e-10`, `reach == 24` half-cells (`12` cells), and `m2(axis) / (4 * 144)` sits in `[0.14, 0.18]` on all three axes with cross-axis spread `<= 0.02`.

## Plants

### Gate plants (P-G0 to P-G6)

- **P-G0 (1-bit flip on G0).** Carrier: 1-bit flip in Tier B3 WASM's exported S3 state buffer; active sector: exported digest. On paper: differing digest (`>= 1` bit). Must turn G0 RED. **FAILS** if G0 passes.
- **P-G1 (non-unitary absorption on G1).** Carrier: replacing `K_occ(pi/2)` by a projective absorption (`0` on co-location `x_A == x_B`) in S1; active sector: `(0, 0)` colliding branch. On paper: final `||psi||^2 = 0` instead of `1` (`|1 - ||psi||^2| = 1.0`). Must turn G1 RED. **FAILS** if G1 passes.
- **P-G2 (wrong Hadamard mode `U(8, 0, 2)` on G2).** Carrier: comparing `frame::<32>(32, [8, 0, 2])` against `-i H`; active sector: `C(pi/8)` vs `C(pi/4)`. On paper: `||U(8, 0, 2) - (-i H)||_2 = 2 sin(pi/16) = 0.390181 > 0.3`. Must turn G2 RED. **FAILS** if G2 passes.
- **P-G3 (checked `i64` overflow on G3).** Carrier: `i64::MAX + 1` and `(1i64 << 32) * (1i64 << 32)` in Tier B3 WASM and Rust; active sector: overflow trap path. On paper: both MUST trap. **FAILS** if either returns without trapping.
- **P-G4 (site-dependent defects breaking translation invariance on G4).** Carrier: (a) S1 with `K_occ(pi/2)` disabled at site `x = 5` only; (b) S2 `T_walk` (`L = 4`) with `y_0` replaced by `I_2` at site `0` only; active sector: commutator `[U_defect, T_shift]`. On paper: both `[U_S1_defect, T_shift] != 0` and `[T_walk_defect, T_shift] != 0`. Both must turn G4 RED. **FAILS** if either passes G4.
- **P-G5 (mid-run projective measurement of `(w_0, w_1)` on G5).** Carrier: decohering `|w><w'|` (`w != w'`) on `(A_0, A_1)` before `H^(x 2)` at `x = 16` in S3; active sector: cross-input coherence. On paper: exact density-matrix fidelity `F = <psi_target | rho_meas | psi_target> = 1/4` (`1 - F = 3/4 = 0.75`). Must turn G5 RED. **FAILS** if `F == 1` or `|1 - F| <= tol_short`.
- **P-G6 (frozen 3D walk `t = 0` on G6).** Carrier: `Walk3::new()` at `t = 0` passed to G6; active sector: spatial variance `m2` and `reach`. On paper: `reach = 0 != 24` and `m2 = 0`. Must turn G6 RED. **FAILS** if G6 passes.

### Line plants (P1 to P3)

- **P1 (same-parity rails `x_A^{in} in {2, 4}`, `x_B^{in} in {8, 10}` on S1).** Carrier: S1 ballistic scattering with even-only rails and parametric output ports `(6 + 2 w_A, 4 + 2 w_B)`; active sector: collision parity. On paper: `0` dispersion at parametric output ports, ALL FOUR `(w_A, w_B)` pairs collide once -> `U_rail = -i I_4`, `(G_1, G_2) = (1, 3)` EXACT, `C_max = 0`. Must fire `S1-PRODUCT`. **FAILS** if S1 does not fire `S1-PRODUCT`.
- **P2 (zero coupling `K(0) = I_4` on S2).** Carrier: `T_walk` with `K(0) = I_4` on `L = 4` and `L = 6`; active sector: nearest-neighbor entanglement. On paper: `T_walk(g = 0)^2 |0>^(x 6) = |1>^(x 6)` (since `y^2 = -i s_2` maps `|0> -> |1>`), failing stabilizer `X_{j-1} Z_j X_{j+1}` (`<1^6 | X_{j-1} Z_j X_{j+1} | 1^6> = 0 != 1`), and on `L = 6` with `u4 |+>_1`, `P(m_1 = 0) = P(m_1 = 1) = 1/2` EXACT, sites `(3, 4, 5)` land in `|+++>_{345}`, and the extracted `4x4` unitary on `(0, 2)` is `y_0 (x) y_2` (up to global phase) with `(G_1, G_2) = (1, 3)` EXACT and `C_max = 0` for both `m_1 in {0, 1}`. Must fire `S2-MISS`. **FAILS** if S2 does not fire `S2-MISS`.
- **P3 (dropped `V_contact` crossing bridges on S3).** Carrier: S3 `U_stat^16` with `V_contact = I` (`K_occ(0)`); active sector: two-walker entanglement in Toffoli. On paper: `A_0, A_1` decouple from `B`, `C_{B, x}` telescopes to `a = -i X` on `B` for all `4` inputs (`B` lands in `|1>_B` on all `4` inputs, failing specifically `1/4` wrong on `w = (1, 1)`, plus an input-dependent phase `e^{i (2 w_0 - 1) pi/8}` on `A_0`). Must fire `S3-MISS`. **FAILS** if S3 does not fire `S3-MISS`.

## Kills

- **K-GATE:** Any gate G0–G6 is RED or any plant P-G0–P-G6 or P1–P3 is not CONVICTED -> `NOT READ`.
- **K-S1:** `S1-DISPERSED` or `S1-PRODUCT` fires. Pure translation-invariant `Walk3` ballistic scattering fails to localize or entangle.
- **K-S2:** `S2-MISS` fires. `T_walk` fails to match the 1D cluster-generating Clifford QCA `T_CQCA` or execute `T * H` / `T^dag * H` and mediated `CZ`.
- **K-S3:** `S3-MISS` fires. Time-independent 3-particle spatial walk `U_stat^16` fails to evaluate `NAND(w_0, w_1)` on `4/4` inputs.

## Staked lines and branches

Within each line, branches are tested top-to-bottom; thresholds sit on cell edges, and **exactly one branch fires per line**.

### Line S1 — Autonomous translation-invariant `Walk3` ballistic scattering & flat-band cage

| branch | condition (first that applies) | what it says |
|---|---|---|
| **S1-DISPERSED** | nonzero weight outside parametric output ports `(x_A^{in}(w_A) + T mod 16, x_B^{in}(w_B) - T mod 16)` in Arm E (`> 0` exact) or Arm S (`> tol_short`), OR flat-band cage fails `t = 1` weights `(0.5, 0, 0.5)` at `x = (7, 8, 9)` EXACT, `t = 2` `-|x = 8, 0>` EXACT, or `t = 4` `+|x = 8, 0>` EXACT | spatial dispersion destroys localized rail encoding or flat-band cage fails exact return |
| **S1-ENTANGLING** | fails `S1-DISPERSED`, Arm E `U_rail(pi/4)` has `(G_1, G_2) = (0, 1)` EXACT (`C_max = 1`), and Arm S across `G_S1` has `C_max(g) > tol_Cmax`, `|C_max(g) - sin(2 g)| <= tol_short`, `|G_1(g) - cos^2(2 g)| <= tol_short`, and `|G_2(g) - (1 + 2 cos^2(2 g))| <= tol_short` | translation-invariant `Walk3` ballistic parity scattering executes an exact perfect entangler with zero dispersion, and the flat-band slice traps localized states with exact period 4 |
| **S1-PRODUCT** | fails `S1-DISPERSED`, and Arm E has `(G_1, G_2) = (1, 3)` or `(-1, -3)` EXACT (`C_max = 0`) | dispersionless ballistic transport without entanglement |
| **S1-OPEN** | none of the above | unexpected partial entanglement or anomaly; printed for amendment |

### Line S2 — Translation-invariant 1D Walk-QCA

Let `T_walk_OK` denote the conjunction:
1. `T_walk == -T_CQCA` (`L = 4`) and `T_walk == +i T_CQCA` (`L = 6`) EXACT in `Cyc<8>`;
2. `T_walk^2 |0>^(x 6)` has exact `+1` eigenvalue on all `6` cluster stabilizers `X_{j-1} Z_j X_{j+1}`;
3. `L = 4` `T * H` / `T^dag * H` passes all `4` inputs x `4` outcomes EXACT in `Cyc<8>` with site `3` unentangled in `|+>_3`;
4. `L = 6` `u4 |+>_1`-mediated `CZ` passes `P(m_1) = 1/2`, `|+++>_{345}` unentangled, `U_{CZ}^{(m_1)} == e^{+i pi/4} (H_0 (x) H_2) K((-1)^{m_1+1} pi/4)`, and Makhlin `(G_1, G_2) = (0, 1)` EXACT in `Cyc<8>` for **both** `m_1 = 0` and `m_1 = 1`;
5. `T_walk` on `L = 4` is strictly Clifford (`is_clifford = true` on all `8` generators `{X_j, Z_j}`) and `T_walk^2 |0000>` has `S_4 == 1` EXACT in `Cyc<8>`.

| branch | condition (first that applies) | what it says |
|---|---|---|
| **S2-CQCA-AND-MAGIC** | `T_walk_OK` holds, AND `T_walk_nc(y x, pi/4)` on `L = 4` fails Pauli normalization (`is_clifford = false`), AND `T_walk_nc^2 |0000>` has `S_4 == 81/256` EXACT in `Cyc<8>` (`M_2 = 4 log_2(4/3) = 1.660150 > tol_magic`) | the walk's uniform 32-grid frame `y` plus read dilation `K(pi/4)` equals the 1D cluster-generating Clifford QCA `T_CQCA` up to global phase `e^{-i L pi/4}`, executes 1-step teleported `T * H` / `T^dag * H` and mediated `CZ`, while `y * x` leaves the Clifford group purely unitarily in 1 step with exact `S_4 = 81/256` |
| **S2-CLIFFORD-ONLY** | `T_walk_OK` holds, and fails `S2-CQCA-AND-MAGIC` | `T_walk` matches `T_CQCA` and executes the 1-step gates, while `y * x` QCA fails the staked non-Clifford magic check |
| **S2-MISS** | none of the above (`T_walk_OK` fails) | translation-invariant Walk-QCA fails |

### Line S3 — Time-independent 3-particle spatial walk (`NAND` pipeline, Childs–Gosset–Webb 2013)

| branch | condition (first that applies) | what it says |
|---|---|---|
| **S3-EXACT-NAND** | `U_stat^16` on full `46,656`-state spatial Hilbert space lands in `-omega^3 |x=16, w_0; x=16, w_1; x=16, NAND(w_0, w_1)>` EXACT in `Cyc<8>` on all `4/4` inputs with `0` amplitude on all `46,655` other basis states | time-independent 3-particle spatial walk executes exact coherent `NAND(w_0, w_1)` with zero external time-dependent clock and zero time-dependent routing |
| **S3-PHASE-NAND** | fails `S3-EXACT-NAND`, and there exists one **common** unit phase `e^{i phi} != -omega^3` in `Cyc<8>` such that `U_stat^16` lands in `e^{i phi} |x=16, w_0; x=16, w_1; x=16, NAND(w_0, w_1)>` EXACT on all `4/4` inputs with `0` amplitude on all `46,655` other basis states | exact coherent `NAND` up to one common global phase |
| **S3-MISS** | none of the above | static spatial pipeline fails |

## What each outcome says about complexity

- **S1** (`S1-ENTANGLING`) proves that the completely uniform, translation-invariant, time-independent `Walk3` + local `K_occ` produces dispersionless ballistic transport and an exact perfect entangler (`CZ`-class), while staying diagonal in the rail basis (inside a sub-class of **P** without rail mixing).
- **S2** (`S2-CQCA-AND-MAGIC`) proves that the completely translation-invariant, time-independent 1D Walk-QCA `T_walk = (bigotimes_j y_j)(prod_j K_{j,j+1}(pi/4))` equals the 1D cluster-generating Clifford QCA `T_CQCA = H^(x L) prod CZ` up to global phase `e^{-i L pi/4}`. Purely unitary `T_walk` from stabilizer states stays Clifford (**P** by Gottesman–Knill). Lifting `T_walk` to **BQP universality** requires either the 2D square-lattice lift generating the 2D cluster state with adaptive MBQC readout (Raussendorf and Briegel 2001) or 1D global control pulses (Raussendorf 2005b). Replacing `y` by `y * x` leaves the Clifford group purely unitarily in `1` step with exact stabilizer Rényi-2 magic `M_2 = 4 log_2(4/3)` while preserving full space-time translation invariance.
- **S3** (`S3-EXACT-NAND`) proves that a time-independent multi-particle spatial walk (`U_stat^T`, zero external time-dependent clock, zero time-dependent routing) built from `Walk3`'s forward shift `S_3(2)|_{s=0}`, static 32-grid rail couplers (`H, T, T^dag, X`), and static crossing bridges `K_occ(pi)` executes exact universal classical (`NAND`) and Clifford+T quantum logic (`Toffoli`) in the Childs (2009) / Childs, Gosset and Webb (2013) **BQP** spatial-walk model (and its discrete-time counterpart, Lovett et al. 2010).
- **Honesty about P and NP:** Every regime in BARRINGTON-3 sits in **BQP** (or **P** for the purely Clifford / diagonal sub-regimes). Removing the external clock and time-dependent router moves control into space and initial states; it does not enlarge the complexity class beyond BQP and does not bear on P against NP.

## Credit and prior art

Checked against `PRIOR_ART.md` in this worktree (`M-SCREEN-SCOPE-UNSTATED`: search scope is `PRIOR_ART.md` and `conformance/omega/BARRINGTON2_RESULTS.md`; newly cited QCA/walk papers below are bibliographic records until read in full and entered in `PRIOR_ART.md`).

- **Raussendorf (2005a):** R. Raussendorf, "Quantum cellular automaton for universal quantum computation", *Phys. Rev. A* 72, 022301 (2005), arXiv:quant-ph/0412048. Autonomous 2D Margolus QCA universal for BQP.
- **Raussendorf (2005b):** R. Raussendorf, "Quantum computation via translation-invariant operations on a chain of qubits", *Phys. Rev. A* 72, 052301 (2005), arXiv:quant-ph/0505122. 1D translation-invariant qubit chain with time-dependent global control pulses.
- **Raussendorf and Briegel (2001):** R. Raussendorf and H. J. Briegel, "A one-way quantum computer", *Phys. Rev. Lett.* 86, 5188 (2001). Measurement-based quantum computation on 2D cluster states.
- **Schlingemann, Vogts and Werner (2008):** D.-M. Schlingemann, H. Vogts, and R. F. Werner, "On the structure of Clifford quantum cellular automata", *J. Math. Phys.* 49, 112104 (2008), arXiv:0804.4447. Structure of 1D Clifford QCA `H^(x L) prod CZ`.
- **Gütschow, Uphoff, Werner and Zimborás (2010):** J. Gütschow, S. Uphoff, R. F. Werner, and Z. Zimborás, "Time asymptotics and entanglement generation of Clifford quantum cellular automata", *New J. Phys.* 12, 025013 (2010), arXiv:0911.0970.
- **Shepherd, Franz and Werner (2006):** D. J. Shepherd, T. Franz, and R. F. Werner, "Universally programmable quantum cellular automaton", *Phys. Rev. Lett.* 97, 020502 (2006), arXiv:quant-ph/0512058. 1D autonomous universally programmable QCA (12 states/site).
- **Fitzsimons and Twamley (2006):** J. Fitzsimons and J. Twamley, "Globally controlled quantum wires for perfect qubit transport, mirroring, and computing", *Phys. Rev. Lett.* 97, 090502 (2006), arXiv:quant-ph/0601120.
- **Childs (2009):** A. M. Childs, "Universal computation by quantum walk", *Phys. Rev. Lett.* 102, 180501 (2009), arXiv:0806.1972. Universal computation by continuous-time quantum walk on a static graph.
- **Childs, Gosset and Webb (2013):** A. M. Childs, D. Gosset, and Z. Webb, "Universal computation by multiparticle quantum walk", *Science* 339, 791 (2013), arXiv:1205.3782. Universal BQP computation by continuous-time multi-particle quantum walks with local two-particle interactions.
- **Lovett, Cooper, Everitt, Trevers and Kendon (2010):** N. B. Lovett, S. Cooper, M. Everitt, M. Trevers, and V. Kendon, "Universal quantum computation using the discrete-time quantum walk", *Phys. Rev. A* 81, 042330 (2010), arXiv:0910.1024. Discrete-time counterpart of spatial-walk universality.
- **Leone, Oliviero and Hamma (2022):** L. Leone, S. F. E. Oliviero, and A. Hamma, "Stabilizer Rényi entropy", *Phys. Rev. Lett.* 128, 050402 (2022), arXiv:2106.12587. Stabilizer Rényi-2 magic measure `M_2`.
- **Makhlin (2002)** (*Quantum Inf. Process.* 1, 243, arXiv:quant-ph/0002045) and **Kraus and Cirac (2001)** (*Phys. Rev. A* 63, 062309, arXiv:quant-ph/0011050) for `(G_1, G_2)` and `C_max`.
- **Nielsen and Chuang (2000), Fig. 4.9 (p. 182)** for the 16-layer Clifford+T Toffoli decomposition (`PRIOR_ART.md` row C37).
- **Standing credits in `PRIOR_ART.md`:** Cedzich, Joye, Werner and Werner (2025) and Fillion-Gourdeau, MacLean and Laflamme (2017) (C1, C2); Barrington (1989) and Ablayev, Moore and Pollett (2002) (C13); Giles and Selinger (2013) (C29); Kraus (1983), Stinespring (1955) (C38); Gottesman (1998).

**What is ours to check:** that the walk's own `Walk3` axis-wave slice executes an exact autonomous parity-collision perfect entangler while its flat-band slice traps localized walkers with period 4; that one single 32-grid frame `y = U(0, 4, 0)` plus the read dilation `K(pi/4)` equals the 1D cluster-generating Clifford QCA `H^(x L) prod CZ` up to exact global phase `e^{-i L pi/4}` and executes 1-step teleported `T * H` / `T^dag * H` and `u4 |+>_1`-mediated `CZ`, while `y * x` leaves the Clifford group in 1 uniform step with exact `S_4 = 81/256`; and that one fixed time-independent 3-particle spatial walk on three static parallel dual-rail tracks built from `S_3(2)|_{s=0}`, static 32-grid rail couplers, and static `K_occ(pi)` crossing bridges evaluates `NAND(w_0, w_1)` on the full `46,656`-state spatial Hilbert space bit for bit on Tier B3 WebAssembly and Rust.
