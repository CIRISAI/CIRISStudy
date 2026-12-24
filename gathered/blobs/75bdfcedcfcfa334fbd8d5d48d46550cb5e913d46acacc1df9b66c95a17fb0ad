# BARRINGTON-4 stake: exact complexity placement of the walk across six resource regimes

FROZEN 2026-12-08 (all 7 MUST FIX and 6 SHOULD FIX from `conformance/omega/BARRINGTON4_REVIEW.md` (`ff5b4f99`) applied in one pass, committed alone before any code, build or run). Sequel to BARRINGTON-1 (`BARRINGTON1_RESULTS.md`), BARRINGTON-2 (`c8f7505d`), B2-BRIDGE (`c82466ad`), and BARRINGTON-3 (`eb40d359`). Answers thread item 3 of the BARRINGTON line mandate: placing the walk in its exact complexity class under each of six resource regimes, with proved/cited theorems and exact numerical verifications.

## Spine witnesses and misfit contacts

witness: `CIRISHolon.StraightLine.frame_zero`
witness: `CIRISHolon.StraightLine.frame_moves_one_cell`
witness: `CIRISHolon.StraightLine.cone_frames`
witness: `CIRISHolon.StraightLine.hopPerm`
witness: `CIRISHolon.StraightLine.step3_thirds`
witness: `CIRISHolon.StraightLine.step12_cuts_one_walk`
witness: `CIRISHolon.OffsetWalk.speed_bound`
witness: `CIRISHolon.Read.read`
witness: `CIRISHolon.Read.read_axis`
witness: `CIRISHolon.Read.read_across`
witness: `CIRISHolon.Read.read_contracts`
witness: `CIRISHolon.Read.read_mixture`
witness: `CIRISHolon.Read.count_kept`
witness: `CIRISHolon.Locks.J_even`
witness: `CIRISHolon.Locks.J_zero_sum`
witness: `CIRISHolon.Locks.J_sq`
witness: `CIRISHolon.Locks.J_is_read`
witness: `CIRISHolon.Locks.rate_rank_one`

misfits: `M-SPINE-UNREAD`, `M-PLANT-OBS`, `M-PLANT-SECTOR`, `M-CONTROL-CANNOT-FAIL`, `M-BOUND-HYPOTHESIS-UNMET`, `M-HOMOG`, `M-VOLUME-SCALE`, `M-COND-PROBE`, `M-NONBIJECTIVE-STEP`, `M-PROBE-EIGENSTATE`, `M-TAG-AS-PROPERTY`, `M-SCREEN-SCOPE-UNSTATED`, `M-SORTS-NOT-SEPARATES`, `M-GAUGE-LAUNDER`

**What the spine proves and what this stake reads.** `StraightLine.lean` and `OffsetWalk.lean` prove the frame `F_0` is a translation-invariant bijection with reach `1` cell per frame (`cone_frames`, `frame_moves_one_cell`, `speed_bound`), exact thirds on the beat (`step3_thirds`), and that all cuts of the beat yield one walk (`step12_cuts_one_walk`). `Read.lean` proves `R_n(e)` is a linear unital contraction equal to `cos^2(g) I + sin^2(g) flip(n)` at `e = cos(2 g)` (`read_contracts`, `read_mixture`, `count_kept`). `Locks.lean` proves the democratic mass matrix `J` satisfies `J^2 = 3 J`, annihilates zero-sum vectors, and has rank `1` (`J_sq`, `J_zero_sum`, `rate_rank_one`). None of those theorems places the walk across the six computational resource regimes named in the mandate: (R1) single-thing external frames, (R2) walk + read as only nonunitary step, (R3) read outcomes vs postselection (`PostBQP = PP`), (R4) the 2,048 cuts of the weave, (R5) the rank-one read and exact thirds as computational constraints, and (R6) the speed-limit light cone vs `NC` and `AC` depth bounds. Those six placements are Lines R1 through R6.

## The question, in one piece

For each of the six resource regimes of the walk and its read, what exact complexity class does the walk sit in, which theorems force that placement, and do exact computations on the smallest decisive witnesses confirm every hypothesis and obstruction?

## Instrument of record (Rust exact referee, why no dedicated WASM tier)

BARRINGTON-4 computes exact finite-group derived series in `Cyc<32>` (`Q_8` order `8`, `2O` order `48`), exact `4x4` Choi matrix eigenvalues and `4`-qubit Stinespring partial traces, `n in {4, 6, 8}` Aaronson `PostBQP` majority-gadget Born probabilities, `SU(2)` shifted-cut conjugacy, exact integer `3x3` `J_3` rank-one invariants and `Z_3`/additive-`Q_tot` dual-rail Makhlin invariants, and `Walk3` `64^3` light-cone zero-signal horizons (reusing `Walk3`, already bit-for-bit gated to Tier S1 `kernel.wasm` in `S1_RESULTS.md` and `B2_BRIDGE_RESULTS.md`, and `barrington2_ref`, already bit-for-bit gated to Tier B2 `b2.wasm`). Per the mandate rule ("Where exact cyclotomic arithmetic makes a WASM tier disproportionate, the stake says so and why, and the Rust exact referee is the instrument of record for that line"), writing a new WebAssembly tier solely to duplicate S1's `Walk3`, B2's `Cyc<32>` arithmetic, and a `4x4` eigensolver is disproportionate; the zero-dependency Rust exact referee `engine/crates/holon-closure/src/barrington4_ref.rs` and driver `engine/crates/holon-closure/examples/barrington4.rs` are the instrument of record for BARRINGTON-4.

## Six staked resource regimes, theorems, and hand predictions

### Line R1 — Externally chosen frames on one thing (`ACC^0[2]` on 4-grid, `ACC^0[6]` on axis-only 8-grid, `NC^1` on full 8-grid and finer)

- **Complexity placement (exact three-tier hierarchy):**
  1. **Full 4-grid (`m_a in {0, 8, 16, 24}` on the 32-grid, all `64` modes):** generates the quaternion group **`Q_8 = {+-I, +-i s_1, +-i s_2, +-i s_3}`** (`|G| = 8`), exact derived series **`8 -> 2 -> 1`** (solvable of derived length `2`, abelian quotients `4, 2`). By **Barrington and Thérien (1988)** (*J. ACM* 35, 941), branching programs over `Q_8` sit strictly inside **`ACC^0[2]`** (`subseteq NC^1`).
  2. **Axis-only 8-grid (`<a, y, u4>`, where `a = U(8, 0, 0)`, `y = U(0, 4, 0)`, `u4 = U(0, 0, 4)`):** generates the binary octahedral group **`2O`** (`|G| = 48`), exact derived series **`48 -> 24 -> 8 -> 2 -> 1`** (solvable of derived length `4`, abelian quotients `2, 3, 4, 2`). By Barrington and Thérien (1988), branching programs over `2O` sit strictly inside **`ACC^0[6]`** (`subseteq NC^1`).
  3. **Full 8-grid (including off-axis mode `U(4, 4, 4)` with `tr(U(4, 4, 4)) = 2 cos^3(pi/4) = sqrt(2)/2`, `e = 1`) and 32-grid (`<a, y, x>`, `w = y x y^-1 x`, `e(tr(w)) = 1`, `[w, c w c^-1] != I_2`):** infinite non-solvable dense subgroups of `SU(2)`. By **Barrington (1989)** and **Ablayev, Moore and Pollett (2002)** (`PRIOR_ART.md` row C13), polynomial-length externally chosen 1-thing frame sequences compute all of **`NC^1`**. Conversely, over any finite group (constant-size multiplication table per node) a balanced binary product tree evaluates a polynomial-length product in `O(log n)` depth (`NC^1`), and bounded-error 1-qubit branching programs (`1-QBP`, Ablayev, Moore and Pollett 2002) sit in **`NC^1`** (`O(log n)` precision per matrix entry). Exact class: **`NC^1`**.
- **Witness computed:** Exact `Mx<32>` BFS and derived series `G^(k+1) = [G^(k), G^(k)]` on (i) all `64` full 4-grid modes (`8 -> 2 -> 1`), (ii) axis-only 8-grid `<a, y, u4>` (`48 -> 24 -> 8 -> 2 -> 1`), and (iii) exact non-algebraic-integer trace `e >= 1` for full 8-grid `U(4, 4, 4)` (`e = 1`) and 32-grid `w = y x y^-1 x` (`e = 1`, `[w, c w c^-1] != I_2`).

### Line R2 — Walk with the read as its only nonunitary step (`BQP`, Aharonov, Kitaev & Nisan 1998)

- **Reversible read dilation definition (`PRIOR_ART.md` row C38):** For unit axis `n in R^3` and angle `g in [0, pi/2]` (`e = cos(2 g)`),
  `U_read(n, g) = exp(-i g (n . s_A) (x) s_{1,B}) = cos(g) I (x) I - i sin(g) (n . s_A) (x) s_{1,B}`.
  Tracing out bath qubit `B` initialized in `|0>_B` yields the linear unital CPTP read channel:
  `R_n(e)(rho) = Tr_B[ U_read(n, g) (rho (x) |0><0|_B) U_read(n, g)^dag ] = ((1 + e)/2) rho + ((1 - e)/2) (n . s) rho (n . s)`.
- **Complexity placement:** By **Aharonov, Kitaev and Nisan (1998)** (*STOC 1998*, `quant-ph/9806029`), any polynomial-size quantum circuit with mixed states and CPTP channels simulated via Stinespring dilations (`1` fresh ancilla per read) sits **EXACTLY in `BQP`**. Monotonic trace-distance contraction `D(R(rho), R(sigma)) <= D(rho, sigma)` rules out nonlinear-QM `#P`/`NP` amplification (Abrams and Lloyd 1998).
- **Witness computed:**
  1. Normalized Choi matrix `J(R_n(e)) = (I (x) R_n(e))(|Phi+><Phi+|)` (`|Phi+> = (|00> + |11>)/sqrt 2`) at `n = n_S1R = (sqrt(3)/2, 0, 1/2)` and `e in {0.0, 0.5, 29/35, 1.0}`: eigenvalues `{(1 + e)/2, (1 - e)/2, 0, 0}` (`min_eig >= -tol_short`, `Tr(J) = 1`, `Tr_2(J) = I_2 / 2`).
  2. Exact Stinespring simulation: a 2-qubit circuit applying `K(pi/4)` + `R_{n_S1R}(29/35)` on qubit `0` + `(y (x) x)` + `R_{e_3}(1/2)` on qubit `1` produces the identical `4x4` density matrix `rho_mixed` as tracing out `k = 2` fresh ancillas from the `4`-qubit pure unitary circuit `U_read(e_3, g_2) (y (x) x) U_read(n_S1R, g_1) K(pi/4) |++>|00>` (`||rho_mixed - rho_stinespring||_max <= tol_short`).
  3. Trace-distance contraction: across `16` pure-state pairs `(rho, sigma)`, `D(R_n(e)(rho), R_n(e)(sigma)) <= D(rho, sigma) + tol_short` at `e = 29/35` (strictly `<` for transverse pairs).

### Line R3 — Postselection on read outcomes vs Born measurement (`BQP` physical vs `PostBQP = PP`, Aaronson 2005)

- **Complexity placement:**
  - **Aaronson (2005)** (*Proc. R. Soc. A* 461, 3473, `quant-ph/0412187`) proved **`PostBQP = PP`** (containing `NP` and `PH` via Toda's theorem).
  - **What the walk's read gives physically under `U_read(n, g) = cos(g) I (x) I - i sin(g) (n . s_A) (x) s_{1,B}`:**
    1. Unconditionally (bath traced out): linear CPTP channel `R_n(e)` (`BQP`).
    2. Reading bath `B` in the `Z`-basis (`|0>, |1>`): Kraus operators `K_0 = cos(g) I` and `K_1 = -i sin(g)(n . s_A)` yield **state-independent** probabilities `P(0) = cos^2(g)` and `P(1) = sin^2(g)` (zero information about `rho_A`).
    3. Reading bath `B` in the `Y`-basis (`|+-i> = (|0> +- i|1>)/sqrt 2`): Kraus operators `M_{+i} = (cos(g) I - sin(g)(n . s_A))/sqrt 2` and `M_{-i} = (cos(g) I + sin(g)(n . s_A))/sqrt 2` yield POVM effects:
       `E_{+i} = M_{+i}^dag M_{+i} = (1/2)(I - sin(2 g)(n . s_A))`, `E_{-i} = M_{-i}^dag M_{-i} = (1/2)(I + sin(2 g)(n . s_A))`
       (exact projective measurement at `g = pi/4`). Sampling from `P(y) = Tr(E_y rho)` is **ordinary Born measurement (`BQP`)**, NOT free postselection.
  - **Decisive quantitative witness (Aaronson's `PP` majority gadget at `n in {4, 6, 8}`, `N = 2^n`, `k = n - 1`):**
    Start from the oracle state `|psi_0> = (1/sqrt N) sum_{x in {0,1}^n} |x>|f(x)>` with `s = |{x : f(x) = 1}|`, apply `H^(x n)` to the `n` input qubits and `H` to the output qubit, apply the diagonal bath-POVM filter `D_k = diag(2^{-k}, 1)` (`P(flag = 1 | 0) = 2^{-2k}, P(flag = 1 | 1) = 1`) on the output qubit, and evaluate the **joint postselection event `E = (|0^n>, flag = 1)`** comparing `s = N/2` (NO) vs `s = N/2 + 1` (hard YES):
    - Postselected acceptance probability `P_post(1 | 0^n, flag = 1)`: **`0.0`** at `s = N/2` vs **`0.5`** at `s = N/2 + 1` for every `n in {4, 6, 8}` (`<= tol_short`, confirming `PostBQP = PP` if postselection is granted as a non-physical axiom).
    - Physical Born probability `P_Born(0^n, flag = 1)` at `s = N/2 + 1`: **`1/64` (`n=4`), `1/1024` (`n=6`), `1/16384` (`n=8`)** (`= 2^{-(2n-2)} = 4^{-(n-1)}`; and `2^{-(2n-1)}` at `s = N/2`), decaying by exact factor `1/16` per `+2` qubits (`Theta(4^n)` physical trials without a postselection oracle).
  - **Verdict:** The walk's read gives **ONLY Born measurement (`BQP`)**, NOT postselection (`PostBQP = PP`).

### Line R4 — The 2,048 worlds of the census and the coarsest cut (`BQP` for fixed cut; at most `BQP/poly` for per-step choice)

- **Complexity placement:** The census counts `2,048 = 2^11` cuts/starting points of the 15-step beat (`CLAUDE.md` step 12; `StraightLine.step12_cuts_one_walk`).
  - Selecting ONE world from `2,048` is a fixed `11`-bit constant (`O(1)`, independent of input length `n`): `BQP` with `O(1)` advice equals **`BQP`** (zero class enlargement).
  - Selecting a cut per step `t = 1..poly(n)` depending only on `n` is polynomial non-uniform advice: at most **`BQP/poly`** (or **`NC^1/poly`** for 1-thing frames).
  - Every cyclic start `s in {0, 1, 2, 3, 4}` of the 5-step frame `F_0 = S_1(1) S_2(1) S_3(2) S_2(1) S_1(1)` is **unitarily conjugate** to `F_0` (`U_s(k) = V_s(k) U_0(k) V_s(k)^dag`), sharing the exact trace `2 cos k_1 cos k_2 cos k_3`. Every genuine refinement cut (e.g., 6-step `F_6 = S_1(1) S_2(1) S_3(1) S_3(1) S_2(1) S_1(1)` and quarter-grid 7-step `F_7 = S_1(1/2) S_1(1/2) S_2(1) S_3(1) S_3(1) S_2(1) S_1(1)`) has total hop `2` half-cells per axis and equals `F_0` identically (`step12_cuts_one_walk`), staying in the same `SU(2)` local-walk `BQP` class.
- **Witness computed:** On the non-degenerate `4^3` midpoint momentum grid `k_a = 2 pi (j_a + 1/2) / 4` (`j_a in {0, 1, 2, 3}`, `64` momenta where `cos k_1 cos k_2 cos k_3 != 0`), verify exact unitary conjugacy `||U_s(k) - V_s(k) U_0(k) V_s(k)^dag||_max <= tol_short` and trace equality `|tr(U_s(k)) - 2 cos k_1 cos k_2 cos k_3| <= tol_short` across all `5` cyclic starts, and verify `||U_{F_6}(k) - U_0(k)||_max <= tol_short` and `||U_{F_7}(k) - U_0(k)||_max <= tol_short` across all `64` momenta.

### Line R5 — The rank-one read and exact thirds as computational constraints (`TC^0 subseteq NC^1` alone; abelian `U(1)^3` / `ACC^0[3]` 1-particle; `BQP` encoded)

- **Complexity placement:**
  1. **Rank-one read (`J_3` / `M_dem = (1/3) J_3`, `Locks.{J_sq, J_zero_sum, rate_rank_one}`):** Exact integer matrix `J_3` (`3x3` all-ones) satisfies `J_3^2 = 3 J_3`, `tr(J_3) = 3`, `rank(J_3) = 1`, annihilating the 2D zero-sum subspace spanned by `(1, -1, 0)` and `(1, 1, -2)`. Any chain of `k` rank-1 projectors `P_k ... P_1` has `rank <= 1` (`|v_k>(prod <v_j | v_{j-1}>)<v_1|`), a scalar inner-product chain evaluable in **`TC^0 subseteq NC^1 subseteq P`**.
  2. **Single-particle `Q_3 = diag(0, 1/3, 2/3)` conservation:**
     - Arbitrary `Q_3`-conserving 3x3 unitaries (`[U, Q_3] = 0`) form the abelian torus **`U(1)^3`** (`[U_1, U_2] = 0`, no Barrington commutator AND gate; sits inside **`TC^0`** at bounded precision — note `diag(1, -1, 1)` commutes with `Q_3` and computes `MOD_2 notin AC^0[3]` by Smolensky 1987).
     - Restricting further to the finite beat-phase subgroup **`Z_3 = <exp(2 pi i Q_3)>`** sits strictly inside **`ACC^0[3]`**.
  3. **Encoded multi-particle additive `Q_tot` sector (Bacon, Kempe, Lidar & Whaley 2000; Kempe et al. 2001):** Under **additive** charge conservation `Q_tot = Q_A (x) I + I (x) Q_B`, the `Q_tot = 1/3` eigenspace is **2-dimensional** (`{|0_L> = |1/3, 0>, |1_L> = |0, 1/3>}`). Charge-conserving exchange/phase gates `[U, Q_tot] = 0` generate dense `SU(2)_L` (`e(tr(w_L)) = 1`), and diagonal charge-conserving two-logical-qubit contact `K(pi/4)` gives exact Makhlin `(G_1, G_2) = (0, 1)` (`C_max = 1`), preserving **full `BQP` universality** with `O(1)` (`2x`) mode overhead.
- **Witness computed:**
  - Exact integer `i64`: `J_3^2 == 3 J_3`, `tr(J_3) == 3`, `J_3 (1, -1, 0) == 0`, `J_3 (1, 1, -2) == 0`.
  - Exact commutator `[U_1, U_2] == 0` for diagonal `Q_3`-conserving unitaries (`U(1)^3`), and `Z_3` order `3` (`exp(2 pi i Q_3)^3 = I_3`).
  - Additive `Q_tot` `Q_tot = 1/3` eigenspace multiplicity `== 2`, `[U_exch, Q_tot] == 0`, `[U_ph, Q_tot] == 0`, `[U_ent, Q_tot] == 0`, logical `e(tr(w_L)) = 1` in `Cyc<32>`, and exact Makhlin `(G_1, G_2) = (0, 1)` in `Cyc<8>`.

### Line R6 — Speed limit (`v <= 1` cell/frame) as a light cone vs `NC` and `AC` depth bounds (`T >= (n^{1/D} - 1)/2`, `QNC^0` at constant `T`)

- **Complexity placement:** By `StraightLine.cone_frames` and `OffsetWalk.speed_bound`, one frame shifts information by at most `1` cell per axis (`2` half-cells). On a `D`-dimensional lattice (`D = 1, 2, 3`), site `x_0` after `T` frames depends ONLY on the causal cone `||x - x_0||_inf <= T` containing `(2 T + 1)^D` cells.
  - **Unconditional geometric lower bound:** Computing ANY Boolean function depending on all `n` spatially separated input cells (`OR_n` and `PARITY_n` alike) requires `(2 T + 1)^D >= n`, hence **`T >= (n^{1/D} - 1) / 2 = Omega(n^{1/D})`** frames (`Omega(n)` in 1D, `Omega(n^{1/3})` in 3D).
  - **Comparison with `AC^0` / `NC^1`:** Unlike `AC^0` (unbounded fan-in: `OR_n` depth `1`, `PARITY_n` exponential size, Furst–Saxe–Sipser 1984 / Håstad 1986), the walk's light cone enforces bounded fan-in `(2 T + 1)^D` on BOTH `OR_n` and `PARITY_n`. At constant `T = O(1)`, the walk sits in **`QNC^0`** (where Bravyi, Gosset & König 2018 separate `QNC^0` from `NC^0` on relational search). Because `Omega(n^{1/D})` is **polynomial in `n`**, the speed limit **does NOT separate `P` from `NP` or `BQP` from `NC`**.
- **Witness computed:** Direct causal-horizon test on `Walk3::new()` (`64^3` lattice, `cycle = false`, `T = 4` frames, reach `8` half-cells = `4` cells), initializing `u_re = 1.0` at `(32, 32, 32 + 2 d)` for `d in {1, 2, 3, 4, 5, 6}` cells (`2 d` half-cells) and reading `||psi(32, 32, 32)||_2` at `T = 4`:
  - `d in {5, 6}` (`d > T = 4`): **`0.0` EXACT** (outside light cone);
  - `d in {1, 3}` (`d <= T`, odd `d !== T mod 2`): **`0.0` EXACT** (exact sublattice parity `Delta(z/2) === T mod 2` of `S_3(2)`);
  - `d in {2, 4}` (`d <= T`, even `d === T mod 2`, including exact light-cone front `d = T = 4`): strictly nonzero (`> tol_short`) at `(32, 32, 32)`.

## Derived tolerances

Exact integer / cyclotomic checks (R1 `Q_8` and `2O` derived series and `e(tr(w))`, R5 `i64` `J_3^2 = 3 J_3` / `J_3 v = 0`, R5 `Cyc<32>` `e(tr(w_L))` & `Cyc<8>` Makhlin `(0, 1)`, R6 `0.0` exact dyadic `Walk3` amplitudes outside the light cone and at odd parity) use **`0` tolerance**. All `f64` checks (R2 Choi/Stinespring/trace distance, R3 `P_post` / `P_Born` / POVM, R4 conjugacy & trace, R5 `U(1)^3` / `Q_tot` float checks, R6 `Walk3` norm and nonzero signal threshold) use **`tol_short = 1e-12`**, derived from IEEE-754 unit roundoff `u = 2^-53 = 1.11e-16` over `< 200` complex ops (`200 * 16 * u = 3.55e-13 <= 1e-12`; `Walk3` at `T = 4` is exact dyadic `k / 2^{16}` with `0.0` norm error).

## Gates (C0 to C5) and Plants (P-C0 to P-C5)

Every gate must pass GREEN and every plant must be CONVICTED before Lines R1 to R6 are read:
- **C0 (R1 finite-group BFS & unitarity verifier):** Verify `|Q_8| = 8` (full 4-grid) and `|2O| = 48` (axis-only 8-grid `<a, y, u4>`), exact unitarity `U U^dag = I_2` of all elements in `Cyc<32>`, and closure under multiplication and inverse.
  - **P-C0:** Add eighth-turn `x = U(0, 0, 2)` into the cap-`60` BFS -> exceeds cap (`None`, infinite group). Must turn C0 RED.
- **C1 (R2 Choi matrix CP & TP verifier):** Verify `Tr(J(R_n(e))) == 1`, `||Tr_2(J) - I_2 / 2||_max <= tol_short`, `||J - J^dag||_max <= tol_short`, AND complete positivity `min_eig(J) >= -tol_short` at `e = 29/35`.
  - **P-C1:** Feed the non-CP Pauli-diagonal map `diag(e, 1, 1)` (`PRIOR_ART.md` row C41) at `e = 0.5` -> `min_eig(J) = -(1 - e)/4 = -0.125 < -tol_short` (non-CP!). Must turn C1 RED.
- **C2 (R3 bath POVM completeness & Aaronson joint-postselection verifier):** At `g = g_S1R(16, 0) = arctan(sqrt(3/32))`, verify `||K_0^dag K_0 + K_1^dag K_1 - I_2||_max <= tol_short`, `||E_{+i} + E_{-i} - I_2||_max <= tol_short`, `|P_Z(0) - cos^2 g| <= tol_short` on `{|0>, |1>, |+>, |+i>}`, and `|P_post(1 | 0^n, flag=1) - 0.5| <= tol_short` on `n = 4, s = 9` vs `0.0` on `n = 4, s = 8`.
  - **P-C2:** (a) Replace `K_1` by `2 K_1` at `g = g_S1R(16, 0)` -> `||K_0^dag K_0 + 4 K_1^dag K_1 - I_2||_max = 3 sin^2 g = 0.257143 > 0.1`; (b) drop the `|0^n>` projection in the `n = 4` Aaronson gadget -> `P_post(1 | flag=1) = 64/65 = 0.984615` for BOTH `s = 8` and `s = 9` (fails separation!). Both must turn C2 RED.
- **C3 (R4 `SU(2)` unitarity, determinant, and dispersion-trace verifier):** Verify `||U_s(k) U_s(k)^dag - I_2||_max <= tol_short`, `|det(U_s(k)) - 1| <= tol_short`, AND `|tr(U_0(k)) - 2 cos k_1 cos k_2 cos k_3| <= tol_short` across all `64` midpoint momenta `k_a = 2 pi (j_a + 1/2) / 4`.
  - **P-C3:** Drop the second `S_1(1)` from `F_0` -> breaks `tr(U_0(k)) = 2 cos k_1 cos k_2 cos k_3` on the `4^3` midpoint grid (`max err > 0.5`). Must turn C3 RED.
- **C4 (R5 rank-one integer & `Q_tot` symmetry verifier):** Verify exact `i64` `J_3^2 == 3 J_3`, `tr(J_3) == 3`, `J_3 (1, -1, 0) == 0`, `J_3 (1, 1, -2) == 0`, and additive `Q_tot = Q_A (x) I + I (x) Q_B` has exact multiplicity `2` at eigenvalue `1/3`.
  - **P-C4:** Replace `J_3` by `3 I_3` (rank `3`) -> `tr = 9 != 3` and `J_3 (1, -1, 0) = (3, -3, 0) != 0`. Must turn C4 RED.
- **C5 (R6 `Walk3` norm & reach calibration at `T = 4`):** Verify `Walk3::new()` (`cycle = false`) at `T = 4` has `|norm - 1| <= tol_short` and `reach == 8` half-cells (`4` cells).
  - **P-C5:** Freeze `Walk3` at `T = 0` -> `reach = 0 != 8`. Must turn C5 RED.

## Kills and Staked Branches (R1 to R6)

- **K-GATE:** Any gate C0–C5 RED or any plant P-C0–P-C5 not CONVICTED -> `NOT READ`.

Within each line, branches are tested top-to-bottom; **exactly one branch fires per line**:

| line | top branch (exact placement confirmed) | fallback branch |
|---|---|---|
| **R1** | **R1-NC1-AND-ACC0:** full 4-grid derived series `8 -> 2 -> 1` (`Q_8`, `ACC^0[2]`), axis-only 8-grid `<a, y, u4>` derived series `48 -> 24 -> 8 -> 2 -> 1` (`2O`, `ACC^0[6]`), AND full 8-grid `e(tr(U(4,4,4))) = 1` and 32-grid `e(tr(w)) = 1` with `[w, c w c^-1] != I_2` (non-solvable -> `NC^1`) | **R1-MISMATCH:** fails `R1-NC1-AND-ACC0` |
| **R2** | **R2-BQP-EXACT:** Choi `min_eig >= -tol_short` for all `e in {0, 0.5, 29/35, 1}`, Stinespring 4-qubit trace matches mixed 2-qubit circuit `<= tol_short`, and trace distance contracts on `16/16` pairs | **R2-MISMATCH:** fails `R2-BQP-EXACT` |
| **R3** | **R3-MEASUREMENT-ONLY-BQP:** `Z`-basis bath readout is state-independent (`<= tol_short`), `Y`-basis matches `E_{+-i} = (I -+ sin(2 g)(n . s_A))/2` (`<= tol_short`), Aaronson PP gadget under joint `(|0^n>, flag=1)` has `|P_post(s=N/2) - 0| <= tol_short` and `|P_post(s=N/2+1) - 0.5| <= tol_short`, AND physical `|P_Born(s=N/2+1) - 2^{-(2n-2)}| <= tol_short` across `n in {4, 6, 8}` (`1/64, 1/1024, 1/16384`) | **R3-MISMATCH:** fails `R3-MEASUREMENT-ONLY-BQP` |
| **R4** | **R4-BQP-CONSTANT-CUTS:** all `5` cyclic starts are unitarily conjugate to `F_0` (`<= tol_short`) with identical trace `2 cos k_1 cos k_2 cos k_3` on `64/64` midpoint momenta, and genuine cuts `F_6`, `F_7` equal `U_0(k)` (`<= tol_short`, `BQP` for fixed cut, `<= BQP/poly` for per-step choice) | **R4-MISMATCH:** fails `R4-BQP-CONSTANT-CUTS` |
| **R5** | **R5-RANK1-TC0-THIRDS-ENCODED-BQP:** exact `i64` `J_3^2 = 3 J_3` rank-1 annihilates `(1,-1,0)` and `(1,1,-2)`, single-particle `U(1)^3` operators commute (`0` commutator; `Z_3` order `3`), AND additive `Q_tot = 1/3` 2D dual-rail encoded gates commute with `Q_tot` while giving dense `SU(2)_L` (`e(tr(w_L)) = 1`) and exact Makhlin `(0, 1)` (`BQP`) | **R5-MISMATCH:** fails `R5-RANK1-TC0-THIRDS-ENCODED-BQP` |
| **R6** | **R6-LIGHTCONE-POLY-BOUND:** `Walk3::new()` (`cycle = false`) at `T = 4` has `0.0` EXACT causal signal at `(32, 32, 32)` for `d in {5, 6}` (outside light cone) and `d in {1, 3}` (sublattice parity), and strictly nonzero signal (`> tol_short`) for `d in {2, 4}` (including exact light-cone front `d = T = 4`), confirming unconditional `T >= (n^{1/D} - 1)/2 = Omega(n^{1/D})` (`QNC^0` at constant `T`, polynomial, does not separate `P` from `NP`) | **R6-MISMATCH:** fails `R6-LIGHTCONE-POLY-BOUND` |

## Honesty about P and NP

Every physical regime in BARRINGTON-4 sits inside **`BQP`** (or below: `TC^0`, `ACC^0[2]`, `ACC^0[3]`, `ACC^0[6]`, `NC^1`, `QNC^0`), or at most **`BQP/poly`** under non-uniform per-step cut advice. `PostBQP = PP` (which contains `NP`) requires a non-physical postselection axiom that the walk's Born-rule read does NOT provide. None of the six placements resolves P against NP.

## Credit and prior art

Checked against `PRIOR_ART.md` (`M-SCREEN-SCOPE-UNSTATED`: scope is `PRIOR_ART.md` plus cited complexity papers below).
- **Barrington (1989); Barrington and Thérien (1988); Ablayev, Moore and Pollett (2002):** `NC^1` completeness of non-solvable branching programs and `ACC^0` placement of solvable groups (`PRIOR_ART.md` row C13).
- **Smolensky (1987):** *STOC 1987* — `MOD_2 notin AC^0[3]`.
- **Aharonov, Kitaev and Nisan (1998):** *STOC 1998*, `quant-ph/9806029` — mixed-state CPTP circuits equal unitary `BQP`.
- **Abrams and Lloyd (1998):** *Phys. Rev. Lett.* 81, 3992 — nonlinear QM solves `#P`/`NP` (ruled out by linear CPTP contraction).
- **Aaronson (2005):** *Proc. R. Soc. A* 461, 3473, `quant-ph/0412187` — `PostBQP = PP`.
- **Bacon, Kempe, Lidar and Whaley (2000); Kempe, Bacon, Lidar and Whaley (2001); Kitaev, Mayers and Preskill (2004):** Encoded universality under conservation laws / superselection rules.
- **Furst, Saxe and Sipser (1984); Håstad (1986); Bravyi, Gosset and König (2018)** (*Science* 362, 308): `AC^0` lower bounds vs geometric `QNC^0` light-cone bounds.
- **Fujiwara and Algoet (1999); King and Ruskai (2001); Kraus (1983); Stinespring (1955):** Complete positivity of qubit channels (`PRIOR_ART.md` rows C37, C38, C41).
