# BARRINGTON-5 stake: P against NP, using the frame's own structure maximally

FROZEN 2026-12-09 (after blind adversarial review `conformance/omega/BARRINGTON5_REVIEW.md`, commit `b1738e62`; all 5 MUST FIX and 6 SHOULD FIX applied in one pass, committed alone before code, build or run). Final campaign of the BARRINGTON line, sequel to BARRINGTON-1 (`BARRINGTON1_RESULTS.md`), BARRINGTON-2 (`c8f7505d`), B2-BRIDGE (`c82466ad`), BARRINGTON-3 (`eb40d359`), and BARRINGTON-4 (`e5547b14`). Answers thread item 4 of the BARRINGTON line mandate: testing every place where the frame's own facts touch a known complexity statement on P against NP, including an explicit audit against the three complexity barriers (relativization, natural proofs, algebrization).

## Spine witnesses and misfit contacts

witness: `CIRISHolon.StraightLine.frame_zero`
witness: `CIRISHolon.StraightLine.step3_thirds`
witness: `CIRISHolon.StraightLine.step12_cuts_one_walk`
witness: `CIRISHolon.OffsetWalk.speed_bound`
witness: `CIRISHolon.Periods.hasPeriod_iff`
witness: `CIRISHolon.Periods.phase_period_iff`
witness: `CIRISHolon.Periods.Census32`
witness: `CIRISHolon.Read.read_contracts`
witness: `CIRISHolon.Locks.rate_rank_one`
witness: `CIRISHolon.Budget.lipDependsWithin_comp`

misfits: `M-SPINE-UNREAD`, `M-PLANT-OBS`, `M-PLANT-SECTOR`, `M-CONTROL-CANNOT-FAIL`, `M-BOUND-HYPOTHESIS-UNMET`, `M-HOMOG`, `M-VOLUME-SCALE`, `M-COND-PROBE`, `M-NONBIJECTIVE-STEP`, `M-PROBE-EIGENSTATE`, `M-TAG-AS-PROPERTY`, `M-SCREEN-SCOPE-UNSTATED`, `M-SORTS-NOT-SEPARATES`, `M-GAUGE-LAUNDER`

**What the spine and prior BARRINGTON campaigns prove, and what this stake tests.** The Lean spine and prior campaigns establish eight structural facts of the walk:
1. Non-commuting `SU(2)` frames (`BARRINGTON-1`, `BARRINGTON-2`, `BARRINGTON-4` R1);
2. Fixed speed limit `v <= 1` cell/frame (`OffsetWalk.speed_bound`, `BARRINGTON-4` R6);
3. Exact thirds on the beat (`StraightLine.step3_thirds`, `BARRINGTON-4` R5);
4. Three families / three axes per beat (`StraightLine.lean`, `Locks.lean`, `O(1)` local dimension);
5. Finite closure census on the `32`-lattice with exact return periods `{1, 2, 3, 4, 6, 8, 16, 32}` (`Periods.phase_period_iff`, stated `Prop` `Periods.Census32` in `Periods.lean`, exact-arithmetic referee `PERIODS32_CENSUS_RUN.txt`);
6. Rank-one read (`Locks.rate_rank_one`, `Read.read_contracts`, `BARRINGTON-4` R2, R5);
7. `7.873431%` per-beat upkeep for a held pattern that is not the walk's own (`RENT_CUT1_RESULTS.md`, `RENT_CUT1_RUN.txt`);
8. `2,048` cuts of the beat yielding one free walk (`StraightLine.step12_cuts_one_walk`, `BARRINGTON-4` R4).

None of BARRINGTON-1 through BARRINGTON-4 tests the three explicit P-versus-NP candidates named in thread item 4: **(N1)** upkeep per computation as a thermodynamic cost of search (Landauer, Bennett), **(N2)** closure under the walk's return times `{1, 2, 3, 4, 6, 8, 16, 32}` as a counting or `#P` structure, and **(N3)** the commutator AND gate and commutator depth as a circuit lower bound (Barrington–Thérien, Nisan), together with **(N4)** an explicit barrier audit (Baker–Gill–Solovay relativization, Razborov–Rudich natural proofs, Aaronson–Wigderson algebrization).

## The question, in one piece

Does any combination of the walk's eight structural facts yield a separation between P and NP (or a proof of `P = NP`), or does every candidate either place the walk strictly inside/below `BQP` or give a physical dissipation cost rather than a complexity separation, blocked by the three known barriers?

## Instrument of record (Rust exact referee, why no dedicated WASM tier)

BARRINGTON-5 computes `Z[zeta_32]` exact cyclotomic return periods across `32,768` modes (`PERIODS-32`), exact `Cyc<32>` `Q_8` / `2O` commutator-depth collapses and Amitsur–Levitzki `S_4` matrix identities, `16^3` `RENT-CUT-1` steady-state upkeep and linear `Theta(T)` scaling, a `6`-qubit reversible Bennett compute–copy–uncompute 2-CNF SAT verifier, and `n in {4, 6, 8}` `#SAT` phase-oracle return amplitudes (reusing `frames_exact`, `barrington2_ref`, and `barrington4_ref`, already bit-for-bit gated to Tiers S1 and B2). Per the mandate's cyclotomic-arithmetic rule, building a new WebAssembly tier solely to duplicate `PERIODS-32` `Z[zeta_32]`, `RENT-CUT-1`, and `Cyc<32>` commutator enumerations is disproportionate; the zero-dependency Rust exact referee `engine/crates/holon-closure/src/barrington5_ref.rs` and driver `engine/crates/holon-closure/examples/barrington5.rs` are the instrument of record for BARRINGTON-5.

## Staked lines (N1 to N3) and Barrier Audit (N4)

### Line N1 — Upkeep (`7.873431%` per beat) as thermodynamic cost of search vs Landauer–Bennett and NP

- **Question:** Does the `7.873431%` per-beat upkeep for non-returning held patterns impose a super-polynomial lower bound on `NP` search on the walk, or is it a linear-in-time physical dissipation rate avoidable by reversible unitary computation?
- **Theorems & analysis:**
  1. **Landauer (1961)** (*IBM J. Res. Dev.* 5, 183): erasing one bit of information dissipates at least `k_B T ln 2`.
  2. **Bennett (1973, 1982)** (*IBM J. Res. Dev.* 17, 525; *Int. J. Theor. Phys.* 21, 905): any deterministic computation of time `T` and space `S` (both `P` algorithms and `NP` verifiers / searches) can be simulated reversibly via compute–copy–uncompute with **zero** internal bit erasure (`Delta S = 0`, zero logical upkeep) and polynomial time/space overhead.
  3. **On the walk:**
     - **Unitary walk (`h = 0`, `B2`/`B3`):** strictly reversible, `||psi||^2 = 1`, zero entropy production, **zero upkeep (`r = 0`)**.
     - **Dissipative held state (`RENT-CUT-1`, `L = 16, h = 0.02, delta = 0.02, a = 0.01`):** settles after `4,000` held beats at `rho_ss = 0.113704892949`, paying constant fractional upkeep `r = rent / rho_ss = 8.952475828795e-3 / 0.113704892949 = 7.873431%` per beat (`1 - rho(1)/rho_ss == r` on the first cut beat). Over `T` additional held beats starting from that `4,000`-beat steady state, cumulative upkeep is **`U(T) = sum_{t=1}^T rent(4000 + t) = T * rent = Theta(T)`** — a constant factor per step, NOT an exponential separation between `P` and `NP`. If `P = NP`, an `NP` problem runs in `T = poly(n)` beats at upkeep `Theta(r * poly(n))`; if `P != NP`, the exponential cost is `T = 2^{Omega(n)}`, independent of `r`.
- **Witness computed:**
  1. Exact `RENT-CUT-1` steady state (`4,000` held beats on `16^3` modes): verify `|rho_ss - 0.113704892949| <= 1e-10`, `|r - 0.07873431| <= 1e-6`, first-beat loss `|(1 - rho_cut1 / rho_ss) - r| <= tol_short`, and exact linear cumulative upkeep ratios `U(100)/U(10) = 10.0`, `U(1000)/U(100) = 10.0` (`<= tol_short`) where `U(T)` is summed over `T` additional held beats starting from the `4,000`-beat steady state.
  2. `6`-qubit reversible Bennett compute–copy–uncompute verifier for the 3-variable 2-CNF SAT formula `phi(x_0, x_1, x_2) = (x_0 OR x_1) AND (NOT x_0 OR x_2)` (Bennett's theorem applies identically to any deterministic verifier, including 3-SAT; `q_0..q_2` inputs, scratch ancillas `q_3 = x_0 OR x_1`, `q_4 = NOT x_0 OR x_2`, output `q_5 = q_3 AND q_4`, built solely from `X` and `Toffoli`, realizable by `B2`'s universal `{a, y, x, K(pi/4)}`):
     - Verify exact truth table on all `8/8` basis inputs (`4` satisfying `{010, 011, 101, 111}`, `4` falsifying) with exact zero norm loss (`|norm - 1| <= tol_short`);
     - On the uniform superposition `|+>^{x 3} |0, 0, 0>`, verify reduced scratch density matrix `||rho_{3,4} - |00><00|||_max <= tol_short` and von Neumann entropy `S_vN(rho_{3,4}) <= tol_short` (**`0.0` bits** erased), contrasted with omitting uncomputation (`|S_vN(rho_{3,4}) - 1.5| <= tol_short`, exact eigenvalues `{1/2, 1/4, 1/4, 0}`).
- **Verdict staked:** `7.873431%` upkeep is a **physical linear-in-time dissipation cost** for non-unitary held patterns, avoidable by Bennett reversible unitary execution on the walk (`0.0` bits), and **does NOT bound NP search or bear on P vs NP**.

### Line N2 — Closure under return times `{1, 2, 3, 4, 6, 8, 16, 32}` as a counting or `#P` structure

- **Question:** Does the walk's finite closure census (returns at `P in {1, 2, 3, 4, 6, 8, 16, 32}`) create a `#P`-hard counting structure accessible on the walk, or do single-particle return counts sit inside `P`/`GapL` while multi-particle `#P` amplitudes remain inaccessible to `BQP` sampling?
- **Theorems & analysis:**
  1. **Single-particle closure census (`Periods.phase_period_iff`, stated `Prop` `Periods.Census32`, `PERIODS32_CENSUS_RUN.txt`):** On the `32^3 = 32,768` lattice, exactly `6,208` modes return (`4, 4, 48, 5768, 48, 48, 96, 192` at `P = 1, 2, 3, 4, 6, 8, 16, 32`) and `26,560` never return. Every returning mode satisfies `U(m)^P = +I_2` and `U(m)^{96} = +I_2` (`lcm(1, 2, 3, 4, 6, 8, 16, 32) = 96`), so evolution on the `6,208`-mode returning subspace depends only on **`T mod 96`** (`O(1)`-period finite-state: **`ACC^0[3]`** in binary `T` since `3 | 96` and `MOD_3 notin AC^0`, `AC^0` in unary `T`, inside `NC^1`).
  2. **Exact 1D factorization of single-particle return traces (`P` / `GapL`):** Because `Tr(U(m)^T) = 2 cos(T omega(m)) = 2 T_T(cos k_1 cos k_2 cos k_3)` where `T_T(x) = sum_{r=0}^T a_{T,r} x^r` is the Chebyshev polynomial, summing over `Z_L^3` factors identically into a 1D sum cubed:
     `Tr(F_0^T) = 2 sum_{r=0}^T a_{T,r} [S_L(r)]^3`, `S_L(r) = sum_{m=0}^{L-1} cos^r(2 pi m / L)`.
     For `0 <= r < L`, `S_L(r) = 0` for odd `r` and `S_L(r) = L * 2^{-r} * binom(r, r/2)` for even `r`. Thus `Tr(F_0^T)` is computable in `O(T^2)` arithmetic operations (**`P` / `GapL`** for unary `T`, i.e., `T = poly(n)` steps), and vanishes identically for every odd `T < L` (matching `BARRINGTON-4` Line R6 sublattice parity).
  3. **Multi-particle return amplitude vs `#P` (Valiant 1979; Bennett, Bernstein, Brassard & Vazirani 1997; Adleman, DeMarrais & Huang 1997; Fortnow & Rogers 1999; Fenner, Green, Homer & Pruim 1999):** A general `n`-qubit unitary phase-oracle circuit `U_f = H^(x n) O_f H^(x n)` (`O_f |x> = (-1)^{f(x)} |x>`) encodes the `#P` count `s = |{x : f(x) = 1}|` in its return amplitude `<0^n| U_f |0^n> = 1 - 2 s / 2^n`. However, reading `s = 0` vs `s = 1` via Born sampling sees probability `P(0^n) = (1 - 2/2^n)^2 = 1 - 4/2^n + 4/4^n` (distinguishing gap `Theta(2^{-n})`, or `Omega(2^{n/2})` oracle queries by **BBBV 1997**), so the walk's Born readout stays in **`BQP subseteq AWPP subseteq PP subseteq P^{#P}`** (Fortnow & Rogers 1999; Adleman, DeMarrais & Huang 1997; in contrast to exact non-zero amplitude detection `NQP = co-C_=P`, Fenner et al. 1999) and does NOT solve `#P` or `NP` in polynomial time.
- **Witness computed:**
  1. Exact `Z[zeta_32]` census on all `32,768` modes reproduces `4, 4, 48, 5768, 48, 48, 96, 192` (`6,208` returning, `26,560` non-returning, `0` disagreements vs floating point `P <= 128`).
  2. Across all `6,208/6,208` returning modes, verify `||U(m)^P - I_2||_max <= tol_short`, `min_{1 <= q < P} ||U(m)^q - I_2||_max > 0.1` for every `P >= 2` (vacuously satisfied for `P = 1`), and `||U(m)^96 - I_2||_max <= tol_short`.
  3. Across `T in {1, 2, 3, 4, 6, 8, 12, 16}`, verify exact 1D-factored `2 sum_r a_{T,r} [S_{32}(r)]^3` matches the compensated (Kahan) `32,768`-mode sum `sum_m Tr(U(m)^T)` within `tol_trace` (with exact `0.0` from the 1D formula and `|Tr_sum(F_0^T) - 0.0| <= tol_trace` at odd `T in {1, 3}`, and `-49152.0` at `T = 2`).
  4. Across `n in {4, 6, 8}` (`N = 16, 64, 256`) and `s in {0, 1, 3, 7, 8}`, verify `U_f = H^(x n) O_f H^(x n)` matches `<0^n| U_f |0^n> = 1 - 2 s / N` (`<= tol_short`) and `P_Born(0^n | s=0) - P_Born(0^n | s=1) = 4/N - 4/N^2` (`<= tol_short`: `15/64 = 0.234375`, `63/1024 = 0.0615234375`, `255/16384 = 0.01556396484375`).
- **Verdict staked:** Single-particle closure return counting sits in **`P` / `GapL`** (for unary `T`, and `O(1)`-period finite-state `ACC^0[3]` in binary `T` / `AC^0` in unary `T` on the returning subspace); multi-particle `#P` counts sit inside exponentially small return amplitudes inaccessible to `BQP` sampling (`BBBV` `Omega(2^{n/2})`). Does NOT resolve P vs NP.

### Line N3 — Commutator as an AND gate and commutator depth vs circuit lower bounds (Barrington–Thérien 1988; Nisan 1991)

- **Question:** Does the walk's commutator AND gate or commutator depth yield a circuit lower bound reaching `P` vs `NP`, or does it yield only sub-`NC^1` group-solvability bounds (`ACC^0`) and fail Nisan's free non-commutative hypothesis?
- **Theorems & analysis:**
  1. **Unconditional lower bounds BELOW `NC^1` (Barrington & Thérien 1988; Razborov 1987; Smolensky 1987):**
     - On the walk's full 4-grid (`Q_8`, `|G| = 8 = 2^3`, derived length `2`), EVERY depth-`2` nested commutator `[[g_1, g_2], [g_3, g_4]]` equals `I_2` identically (`4,096 / 4,096` quadruples), while depth-`1` commutators are non-trivial (`24 / 64` pairs give `-I_2`). Moreover, `gcd(|Q_8|, 3) = 1` (`0 / 8` elements have order `3`). By Barrington–Thérien (1988) and Razborov–Smolensky (1987), `Q_8` branching programs sit inside `AC^0[2]`, which **provably cannot compute `MOD_3`** (exponential size lower bound!).
     - On the walk's axis-only 8-grid (`2O`, `|G| = 48`, derived length `4`), commutator depth collapses at depth `4` (`48 -> 24 -> 8 -> 2 -> 1`, inside `ACC^0[6]`).
     - On the walk's 32-grid (`<a, y, x>`, non-solvable dense `SU(2)`), commutator depth never collapses: `BARRINGTON-1`'s `nand_tree(d, 0)` realizes depth-`d` `NAND` trees in exact length `6 * 4^d - 5` frames (`19, 91, 379` for `d = 1, 2, 3`), matching **`NC^1`**.
  2. **Why Nisan (1991) (*STOC 1991*) does NOT transfer to Boolean `P` vs `NP` on the walk:**
     - Nisan's exponential ABP lower bound requires the **free non-commutative algebra** (no polynomial identities among variables, and formal non-commutative evaluation).
     - The walk's `2x2` frames satisfy the **Amitsur–Levitzki (1950) standard polynomial identity `S_4(A_1, A_2, A_3, A_4) = sum_{pi in S_4} sgn(pi) A_{pi(1)} A_{pi(2)} A_{pi(3)} A_{pi(4)} == 0`** identically in `M_2(C)` (PI-degree `2`), AND Boolean inputs `x_i in {0, 1}` are evaluated commutatively (where `DET_n in NC^2 subseteq P`, breaking Nisan's rank argument).
- **Witness computed:**
  1. Exhaustive `Q_8` commutator test in exact `Cyc<32>`: `24 / 64` depth-`1` pairs give `-I_2`, `40 / 64` give `+I_2`; **`4,096 / 4,096`** depth-`2` quadruples `[[g_1, g_2], [g_3, g_4]] == I_2`; `0 / 8` elements satisfy `g^3 == I_2, g != I_2`.
  2. Exact `2O` derived-series collapse `[48, 24, 8, 2, 1]` and exhaustive `4 / 4` commutators in `G^(3)` equal `I_2`.
  3. Exact `BARRINGTON-1` `nand_tree(d, 0)` in `Cyc<32>` for `d in {1, 2, 3}`: lengths `19, 91, 379 == 6 * 4^d - 5` and exact `NAND_d` truth tables on `4/4`, `16/16`, `256/256` inputs.
  4. Exact Amitsur–Levitzki identity `S_4(a, y, x, c) == 0` in `Cyc<32>` (`0` matrix across all `24` signed permutations).
- **Verdict staked:** Commutator depth gives exact unconditional lower bounds **only below `NC^1`** (`Q_8` in `AC^0[2]`, `2O` in `ACC^0[6]`, `32`-grid in `NC^1`), and fails Nisan's free non-commutative hypothesis (`S_4 == 0` PI-2 identity + commutative Boolean evaluation). Does NOT bear on `P` vs `NP`.

### Section N4 — Explicit Barrier Audit (Relativization, Natural Proofs, Algebrization)

Every candidate in BARRINGTON-4 and BARRINGTON-5 is checked against the three known barriers to resolving P vs NP:

| Barrier | Citation | Why the walk's eight structural facts do NOT pass it |
|---|---|---|
| **Relativization** | Baker, Gill & Solovay (1975); Bennett, Bernstein, Brassard & Vazirani (1997) | All gate-set closures (`Q_8, 2O, SU(2)`), CPTP dilations (`R_n(e)`), Bennett reversible simulations, and oracle query bounds (`BBBV`) hold relative to every oracle `O`; since oracles `A, B` exist with `P^A = NP^A` and `P^B != NP^B`, no black-box/simulation property of the walk can separate `P` from `NP`. |
| **Natural Proofs** | Razborov & Rudich (1997) | Any lower-bound property separating hard Boolean functions from local walk invariants (finite commutator depth, rank-1 `J_3`, light-cone radius, periodic return mod `96`) is constructive (`2^{O(n)}` from the truth table) and large (holds for almost all random Boolean functions), so assuming subexponentially secure PRFs in `P/poly` (or `NC^1`/`TC^0`) it cannot prove `P/poly` lower bounds (and indeed the walk's invariants apply only to `QNC^0`, `AC^0[2]`, `ACC^0[6]`, `TC^0`, `NC^1`). |
| **Algebrization** | Aaronson & Wigderson (2009) | Every algebraic identity of the walk (`U(k) in SU(2)`, `cos omega = c_1 c_2 c_3`, `J_3^2 = 3 J_3`, `S_4 == 0`, `Tr(F_0^T)` Chebyshev factorization) holds over low-degree algebraic extensions `A~` of any oracle `A`; none supplies a non-algebrizing separation of `P` from `NP` or `NP` from `BQP`. |

## Derived tolerances

Exact integer / cyclotomic checks (`PERIODS-32` `Z[zeta_32]` counts, `Q_8` `4,096/4,096` and `24/64` commutator counts, `Q_8` order-`3` count `0/8`, `2O` `[48,24,8,2,1]`, `BARRINGTON-1` `nand_tree` lengths and `4/4, 16/16, 256/256` truth tables, Amitsur–Levitzki `S_4(a,y,x,c) == 0` in `Cyc<32>`) use **`0` tolerance**. Floating-point checks use **`tol_short = 1e-12`** (derived from IEEE-754 `u = 2^-53 = 1.11e-16` over `<= 200` complex ops: `200 * 16 * u = 3.55e-13 <= 1e-12`). For the `32,768`-mode `Tr(F_0^T)` sum (`sum_m |Tr(U(m)^T)| <= 65,536`), we use compensated (Kahan) summation so the absolute summation + per-mode evaluation error is bounded by `65,536 * 16 * u = 1.16e-10`, giving derived absolute tolerance **`tol_trace = 1e-8`**. For `RENT-CUT-1` steady state (`4,000` beats on `16^3` modes matching the 12-digit printed record `0.113704892949` and 8-digit printed percentage `7.873431%`), we use the printed-record tolerances `tol_rho = 1e-10` and `tol_pct = 1e-6` (matching `HELD_READS1_CODE_NOTES.md` and `RENT_CUT1_RESULTS.md`).

## Gates (D0 to D3) and Plants (P-D0 to P-D3)

Every gate must pass GREEN and every plant must be CONVICTED before Lines N1 to N3 are read:
- **D0 (N1 `RENT-CUT-1` & Bennett 6-qubit verifier calibration):**
  - `RENT-CUT-1` (`L=16, h=0.02, delta=0.02, a=0.01`, `4,000` held beats): `|rho_ss - 0.113704892949| <= 1e-10`, `|rent/rho_ss - 0.07873431| <= 1e-6`, `|(1 - rho_cut1/rho_ss) - rent/rho_ss| <= tol_short`.
  - Bennett 6-qubit verifier: `||U^dag U - I||_max <= tol_short`, `8/8` truth table exact, `S_vN(rho_{3,4}) <= tol_short` on `|+>^{x 3}|000>`.
  - **P-D0a:** Omit uncomputation in the Bennett 2-CNF SAT verifier -> `S_vN(rho_{3,4}) = 1.5` bits (`> 1.0`). Must turn D0 RED.
  - **P-D0b:** Set pump `a = 0.0` in `RENT-CUT-1` -> `rho_ss < 1e-6` (`!= 0.113704892949`). Must turn D0 RED.
- **D1 (N2 `PERIODS-32` exact census & `T = 2` trace calibration):**
  - Exact `Z[zeta_32]` census matches `4, 4, 48, 5768, 48, 48, 96, 192` (`26,560` non-returning) with `0` disagreements against floating point (`P <= 128`), and compensated `|Tr_sum(F_0^2) - (-49152.0)| <= tol_trace`.
  - **P-D1a:** Flip sign of `P = 3` cosine (`-4 -> +4`) -> `96` disagreements (`> 0`). Must turn D1 RED.
  - **P-D1b:** Evaluate `Tr_sum(F_0^1)` instead of `Tr_sum(F_0^2)` -> `0.0 != -49152.0` (`err = 49152.0 > tol_trace`). Must turn D1 RED.
- **D2 (N3 commutator, `BARRINGTON-1` `NAND_2`, and Amitsur–Levitzki `S_4` calibration):**
  - `|Q_8| = 8`, `|2O| = 48`, `nand_tree(2, 0)` has length `91` and `16/16` exact truth table, and `S_4(a, y, x, c) == 0` exact in `Cyc<32>` via a generic `eval_s4` signed-permutation evaluator (parameterized by matrix `zero`, `mul`, `add`, `sub`).
  - **P-D2a:** Call the exact same generic `eval_s4` evaluator on `3x3` integer matrix units `(E_{12}, E_{22}, E_{23}, E_{33})` -> `S_4 = +E_{13} != 0` (`M-PLANT-OBS` shared code path). Must turn D2 RED.
  - **P-D2b:** Replace `a` by `id` in `nand_tree(2, 0)` -> breaks `NAND_2` truth table (`9/16 < 16/16`). Must turn D2 RED.
- **D3 (N2 `#SAT` phase-oracle unitary calibration at `n = 4`):**
  - Verify `U_f = H^(x 4) O_f H^(x 4)` is unitary (`<= tol_short`) and `<0^4| U_f |0^4>` equals `1.0` (`s = 0`) and `0.875` (`s = 1`) within `tol_short`.
  - **P-D3:** Drop the second `H^(x 4)` from `U_f` -> `<0^4| O_f H^(x 4) |0^4> = +-0.25 != 1 - 2 s / 16` (`err >= 0.625`). Must turn D3 RED.

## Kills and Staked Branches (N1 to N3)

- **K-GATE:** Any gate D0–D3 RED or any plant P-D0a, P-D0b, P-D1a, P-D1b, P-D2a, P-D2b, P-D3 not CONVICTED -> `NOT READ`.

Within each line, branches are tested top-to-bottom; **exactly one branch fires per line**:

| line | top branch (honest physical/sub-NP placement confirmed) | fallback branch |
|---|---|---|
| **N1** | **N1-PHYSICAL-UPKEEP-NOT-NP:** `RENT-CUT-1` (`4,000` held beats) matches `rho_ss = 0.113704892949` (`<= 1e-10`), `r = 7.873431%` (`<= 1e-6`), first-beat loss `<= tol_short`, linear ratios `U(100)/U(10) = 10` and `U(1000)/U(100) = 10` (`<= tol_short`, `U(T)` summed over `T` additional held beats from the `4,000`-beat steady state), AND Bennett 6-qubit 2-CNF SAT verifier passes `8/8` with `S_vN(rho_{3,4}) <= tol_short` (`0.0` bits) and `|S_vN_no_uncomp - 1.5| <= tol_short` -> physical linear cost, does not bound NP | **N1-MISMATCH:** fails `N1-PHYSICAL-UPKEEP-NOT-NP` |
| **N2** | **N2-SINGLE-P-MULTI-BQP-NOT-SHARPP:** `PERIODS-32` exact counts (`6,208` returning, `26,560` non-returning, `0` disagreements), `6,208/6,208` modes satisfy `U(m)^P = I_2` and `U(m)^96 = I_2` (`<= tol_short`, and for `P >= 2`, `min_{q<P} > 0.1`), 1D-factored `Tr(F_0^T)` matches compensated `32,768`-mode sum (`<= tol_trace`) across `T in {1, 2, 3, 4, 6, 8, 12, 16}` (1D exact `0.0` and `|Tr_sum - 0.0| <= tol_trace` at odd `T in {1, 3}`), AND across `n in {4, 6, 8}` and `s in {0, 1, 3, 7, 8}` phase-oracle `<0^n| U_f |0^n> = 1 - 2 s / N` with `s = 0` vs `s = 1` Born gap `4/N - 4/N^2` (`<= tol_short`) -> single-particle `P`/`GapL` (unary `T`, `ACC^0[3]` mod `96` in binary `T`), multi-particle `BQP` sampling (`BBBV`), does not resolve P vs NP | **N2-MISMATCH:** fails `N2-SINGLE-P-MULTI-BQP-NOT-SHARPP` |
| **N3** | **N3-SUB-NC1-AND-PI2-BARRIER:** `Q_8` has `24/64` non-trivial depth-1 commutators, `4,096/4,096` trivial depth-2 commutators, `0/8` order-3 elements (`AC^0[2]`, cannot compute `MOD_3`); `2O` collapses `[48,24,8,2,1]` (`4/4` trivial in `G^(3)`, `ACC^0[6]`); 32-grid `nand_tree(d, 0)` for `d in {1, 2, 3}` has lengths `19, 91, 379` and exact `4/4, 16/16, 256/256` (`NC^1`); AND Amitsur–Levitzki `S_4(a, y, x, c) == 0` exact in `Cyc<32>` -> lower bounds strictly below `NC^1`, blocked at `P/poly` by relativization, natural proofs, and algebrization | **N3-MISMATCH:** fails `N3-SUB-NC1-AND-PI2-BARRIER` |

## Honesty about P and NP

This stake makes NO claim that P vs NP is resolved. Every checked candidate either gives a linear-in-time physical dissipation cost (N1), places single-particle closure counts in `P`/`GapL` and multi-particle Born sampling in `BQP` (N2), or proves unconditional lower bounds strictly below `NC^1` (`AC^0[2]`, `ACC^0[6]`) while failing Nisan's free-algebra hypothesis and all three complexity barriers (N3, N4).

## Credit and prior art

Checked against `PRIOR_ART.md` (`M-SCREEN-SCOPE-UNSTATED`: scope is `PRIOR_ART.md` plus cited complexity papers below).
- **Landauer (1961):** *IBM J. Res. Dev.* 5, 183 — thermodynamic lower bound `k_B T ln 2` per erased bit.
- **Bennett (1973, 1982):** *IBM J. Res. Dev.* 17, 525; *Int. J. Theor. Phys.* 21, 905 — logical reversibility via compute–copy–uncompute.
- **Valiant (1979):** *Theor. Comput. Sci.* 8, 189 — `#P`-completeness of counting / permanent.
- **Bennett, Bernstein, Brassard and Vazirani (1997):** *SIAM J. Comput.* 26, 1510 — `Omega(2^{n/2})` quantum query lower bound (`BBBV`) and oracle separating `NP` from `BQP`.
- **Adleman, DeMarrais and Huang (1997); Fortnow and Rogers (1999):** *SIAM J. Comput.* 26, 1524 (`BQP subseteq PP`); *J. Comput. Syst. Sci.* 59, 240 (`BQP subseteq AWPP subseteq PP subseteq P^{#P}`).
- **Fenner, Green, Homer and Pruim (1999):** *Proc. R. Soc. A* 455, 3953 — `NQP = co-C_=P` (exact non-zero amplitude detection, contrasted with Born sampling).
- **Furst, Saxe and Sipser (1984); Håstad (1986):** *Math. Syst. Theory* 17, 13; *STOC 1986*, 6 — `PARITY, MOD_3 notin AC^0`.
- **Barrington (1989); Barrington and Thérien (1988); Razborov (1987); Smolensky (1987):** solvable group branching programs in `ACC^0`, `MOD_3 notin AC^0[2]`, non-solvable `NC^1` (`PRIOR_ART.md` row C13).
- **Nisan (1991):** *STOC 1991*, 410 — exponential lower bounds for free non-commutative algebraic branching programs.
- **Amitsur and Levitzki (1950):** *Proc. AMS* 1, 449 — minimal polynomial identity `S_{2n} = 0` for `M_n`.
- **Baker, Gill and Solovay (1975); Razborov and Rudich (1997); Aaronson and Wigderson (2009):** relativization, natural proofs, and algebrization barriers to `P` vs `NP`.
- **Conway and Jones (1976):** *Acta Arith.* 30, 229 — trigonometric diophantine equations (behind `PERIODS-32` finite return periods).
