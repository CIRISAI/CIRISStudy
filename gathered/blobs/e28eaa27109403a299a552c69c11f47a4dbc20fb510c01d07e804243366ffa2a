# BARRINGTON-2 stake: does the walk carry an internal spin controller?

FROZEN 2026-12-08 (all 8 MUST FIX and 5 SHOULD FIX from `conformance/omega/BARRINGTON2_REVIEW.md` applied in one pass, committed alone before any code, build or run). Sequel to `conformance/omega/BARRINGTON1_STAKE.md` and `BARRINGTON1_RESULTS.md`, after the research lead lifted the hold on 2026-12-08.

## Spine witnesses and misfit contacts

witness: `CIRISHolon.StraightLine.frame_zero`
witness: `CIRISHolon.StraightLine.frame_one`
witness: `CIRISHolon.StraightLine.frame_two`
witness: `CIRISHolon.StraightLine.frame_moves_one_cell`
witness: `CIRISHolon.StraightLine.cone_frames`
witness: `CIRISHolon.StraightLine.hopPerm`
witness: `CIRISHolon.StraightLine.reach_onsite`
witness: `CIRISHolon.StraightLine.step4_frame_read_backward`
witness: `CIRISHolon.Locks.antiparticle_frame`
witness: `CIRISHolon.Read.read`
witness: `CIRISHolon.Read.read_mixture`
witness: `CIRISHolon.Read.read_order_adj`

misfits: `M-SPINE-UNREAD`, `M-PLANT-OBS`, `M-PLANT-SECTOR`, `M-CONTROL-CANNOT-FAIL`, `M-BOUND-HYPOTHESIS-UNMET`, `M-HOMOG`, `M-VOLUME-SCALE`, `M-COND-PROBE`, `M-EXTRAPOLATED-HOLE`, `M-LOOP-BLIND`, `M-DEVICE-CLASS`, `M-NONBIJECTIVE-STEP`, `M-PROBE-EIGENSTATE`, `M-TAG-AS-PROPERTY`, `M-SCREEN-SCOPE-UNSTATED`, `M-SORTS-NOT-SEPARATES`, `M-GAUGE-LAUNDER`, `M-MAINTENANCE-LENS`

**What the spine proves and what this stake reads.** `StraightLine.lean` proves that the frame is five sub-steps `a b c b a` (`frame_zero`, `frame_one`, `frame_two`), that every hop is a bijection (`hopPerm`), that one frame moves a pattern at most one cell on every axis (`frame_moves_one_cell`, `cone_frames`), that any on-site operation has reach zero (`reach_onsite`), and that travel-then-read inverts to mirrored read-then-travel (`step4_frame_read_backward`, `Locks.antiparticle_frame`). `Read.lean` proves on 3D real Bloch vectors that the read `R_n(e) v = e v + (1 - e) (n . v) n` is a contraction (`read_contracts`) that equals a mixture of identity and a half-turn (`read_mixture`) and reverses cleanly against any travel (`read_order_adj`). None of these theorems decides whether two things coupled by the read's reversible two-qubit dilation (`PRIOR_ART.md` row C38) implement a controlled 32-grid frame, entangle, generate a dense subgroup of `SU(4)` with the 32-grid single-thing frames, or execute BARRINGTON-1's NAND trees under a fixed, input-independent gate tape. Those four questions are what this campaign reads.

## The question, in one piece

BARRINGTON-1 (`conformance/omega/BARRINGTON1_RESULTS.md`) proved on exact 32-grid arithmetic that one two-component thing, steered by frames chosen from outside the walk, evaluates every complete NAND tree of depth `d` in `6 * 4^d - 5` frames (NC1; credited to Barrington 1989 and Ablayev, Moore and Pollett 2002). Left alone at one mode, one thing repeats powers of one frame, and powers of one frame commute.

BARRINGTON-2 asks whether input-conditioned branching moves inside the walk's spin algebra. Using only the walk's 32-grid single-thing spin frames and the record's reversible two-thing read dilation `U_read(n, g) = exp(-i g (n . s_A) (x) s_{1,B})` (`PRIOR_ART.md` row C38), under a fixed, finite, input-independent gate tape with nothing outside inspecting any input bit during evolution, does one thing's spin state select which frame another thing receives?

## What is inside and what remains outside

- **Inside BARRINGTON-2:** data-dependent branching. Every `Instr::Pick(i, f1, f0)` of BARRINGTON-1 is replaced by a coherent spin-controlled schedule `W_{A_i -> B}` built solely from fixed 32-grid frames and fixed two-spin read dilations `K(g)`. The gate tape is identical for every input `w`; no outside agent reads `w` or branches during evolution.
- **Outside BARRINGTON-2 (and owed to BARRINGTON-3, the spatial-walk campaign):**
  1. the fixed time-dependent gate clock that selects which 32-grid spin frame acts at step `t` (whereas the autonomous translation-invariant lattice walk `Walk3` applies the same frame at every step);
  2. selective pairwise routing that brings pair `(A_i, B)` together at step `t` without other walkers colliding or dispersing;
  3. reconciling localized position-space contact (`delta_{x_A, x_B}`) with momentum-space frame matrices `U(k)` (on `Walk3`, a frame acts on a localized walker by spreading it over `+-2` half-cells rather than acting on site, while `delta_{x_A, x_B}` scatters momentum). BARRINGTON-2's carrier in C1–C4 is the `(n+1)`-thing spin space `(C^2)^(x (n+1))` equipped with the walk's 32-grid spin frames `U(k)` and two-spin contact `K(g)`, with spatial coordinates dropped;
  4. initial preparation of `|w>_{ctrl} (x) |0>_B` and final measurement of `B`.

## Carrier

1. **Single-thing spin space and 32-grid frames.** Each thing carries a two-component complex spinor `(u, d) in C^2` (`engine/crates/holon-closure/src/walk3.rs`, `Walk3`; `StraightLine.lean`, `frame_zero`). In momentum space on the 32-grid (`k = 2 pi m / 32`, `m in {0..31}^3`), one frame is `U(k) = A B C B A in SU(2)` with `A = exp(-i k_1 s_1 / 2)`, `B = exp(-i k_2 s_2 / 2)`, `C = exp(-i k_3 s_3)` (`frames_exact.rs`, `frame::<32>`). BARRINGTON-1's frames and derived operators on the 32-grid are:
   - `a = U(8, 0, 0) = -i s_1` (half-turn about axis 1),
   - `x = U(0, 0, 2) = exp(-i (pi/8) s_3)` (eighth-turn about axis 3),
   - `y = U(0, 4, 0) = exp(-i (pi/4) s_2)` (quarter-turn about axis 2),
   - `b = x a x^-1 = -i (s_1 + s_2) / sqrt 2` (half-turn 45 degrees from axis 1),
   - `c = a b a^-1 b^-1 = y a y^-1 = U(0, 0, 24) = i s_3` (half-turn about axis 3), with `c^-1 = U(0, 0, 8) = -i s_3`,
   - auxiliary 32-grid frames: `U(0, 0, 1) = exp(-i (pi/16) s_3)`, `U(0, 2, 0) = exp(-i (pi/8) s_2)`, `U(0, 0, 28) = exp(+i (pi/4) s_3)`, `U(0, 0, 4) = exp(-i (pi/4) s_3)`.
   All single-thing frames live in the exact cyclotomic ring `Z[zeta][1/2]`, `zeta = exp(2 pi i / 64)` (`Cyc<32>` in `frames_exact.rs`), with every frame reduced to lowest power-of-two denominator `2^e`.

2. **Two-thing and `(n+1)`-thing spin Hilbert space.** Two things A and B occupy `(C^2)_A (x) (C^2)_B = C^4` (basis order `|00>, |01>, |10>, |11>`, where `|0>` is the `+1` eigenstate of `s_3` and `|1>` is the `-1` eigenstate). For a depth-`d` NAND tree with `n = 2^d` inputs, the carrier is the full `2^(n+1)`-dimensional joint spin space `(C^2)^(x n)_{ctrl} (x) (C^2)_B`: `n` control things `A_0 .. A_{n-1}` carrying the input bits and `1` target thing `B`. No classical branch reads any input bit during evolution; the executor consumes a static gate tape (`M-COND-PROBE`, `M-TAG-AS-PROPERTY`).

3. **Two-thing unitary from the read's reversible dilation (`PRIOR_ART.md` row C38).** The bare read `R_n(e)` (`lean/CIRISHolon/Read.lean`, proved on 3D real Bloch vectors in `Read.read_mixture` and `Read.read_contracts`) is a linear contraction, not unitary (`M-NONBIJECTIVE-STEP`). Its reversible two-qubit Stinespring dilation on the record (`PRIOR_ART.md` row C38, `papers/0/the_read.tex` §2, `conformance/omega/ANTIPARTICLE_FRAME1_RUN.md`) is the on-site unitary
   `U_read(n, g) = exp(-i g (n . s_A) (x) s_{1,B})`
   with keep `e = cos(2 g)`: initializing `B` in `|0>_B`, applying `U_read(n, g)`, and tracing out `B` reproduces `R_n(cos 2 g)` on `A`'s Bloch vector. Because the 32-grid quarter-turn `y = U(0, 4, 0) = exp(-i (pi/4) s_2)` satisfies `y^-1 s_1 y = s_3` and `y s_3 y^-1 = s_1`, conjugating `U_read(e_3, g)` on `B` by `y` yields the diagonal Ising contact unitary
   `K(g) = (I_A (x) y^-1) U_read(e_3, g) (I_A (x) y) = exp(-i g s_3 (x) s_3) = diag(e^{-i g}, e^{+i g}, e^{+i g}, e^{-i g})`.
   Equivalently, `U_read(n, g) = (I_A (x) y) exp(-i g (n . s_A) (x) s_{3,B}) (I_A (x) y^-1)`.

   **Carrier postulate.** In `ANTIPARTICLE_FRAME1_RUN.md` and `papers/0/the_read.tex` §2, `B` is a fresh bath qubit reset to `|0>_B` and traced out after each frame. Retaining `B` as a persistent, coherent second walker across steps is BARRINGTON-2's carrier postulate. An independent algebraic bridge to a postulated on-site occupancy phase `K_occ(2 g) |x_A, s_A; x_B, s_B> = exp(-i 2 g delta_{x_A, x_B}) |x_A, s_A; x_B, s_B>` is checked in G4: sandwiched between an isolated spin-conditioned axis-3 hop `S_3(1)` and its inverse `S_3(-1)` (`StraightLine.hopPerm`, an isolated sub-step pair rather than a 5-sub-step frame `a b c b a`), `S_3(-1) K_occ(2 g) S_3(1) = exp(-i g) K(g)` on two co-located walkers. `K_occ` is a postulated on-site phase, not derived from `LORENTZ1–3C` (whose equal-time contact terms are single-walker diamagnetic vertices contracted with a propagating photon).

   **Derivation owed (physical coupling angle `g`).** `Read.lean` proves its laws for all `e in [0, 1]` (`g in [0, pi/4]`) without fixing one `g`, and the single-walker one-loop velocity slowing `X_F = 0.0205139` per unit of `e^2` (`LORENTZ1–3C`) lives in a different regime and is not transplanted into `g`. Deriving the physical two-walker contact angle `g` — either from the first-frame read keep `e = cos(2 g)` (`FIRST-HEAT` / `ONE-READ-1`) or from a two-walker lattice gauge scattering calculation extending `LORENTZ1–3C` — is a separate derivation owed. This campaign therefore tests the entire coupling class `K(g)` across **two arms**:
   - **Arm E (exact ring, `g = pi/4`, zero keep `e = cos(2 g) = 0`).** `K(pi/4) = diag(e^{-i pi/4}, e^{+i pi/4}, e^{+i pi/4}, e^{-i pi/4})` lies in `Z[zeta^8][1/2]`, a sub-ring of BARRINGTON-1's `Z[zeta][1/2]` (`zeta = exp(2 pi i / 64)`). Every step of C1 to C4 runs in exact checked `i64` arithmetic (`Cyc<32>`, with `Mx::narrow::<16>` for C1's `W(x)` and `Mx::narrow::<8>` for C4).
   - **Arm S (coupling-class sweep, `f64`).** Declared grid `G_all = {0.01, 0.02, 0.05, 0.1, 0.2, 0.5}` spanning weak-to-strong coupling (`e = cos(2 g) in [0.5403, 0.9998]`). At each `g in G_all`, each `K(pi/4)` block is replaced by `m(g) = round((pi/4) / g)` consecutive contact steps `K(g)^m(g)`, with residual `delta(g) = pi/4 - m(g) g` satisfying `|delta(g)| <= g / 2`. Line C4 is graded on the non-vacuous subset `G_C4 = {0.01, 0.02, 0.05}` where the derived worst-case bound `B_4(g) = (8 g)^2 < 1/3`. To guarantee bit-for-bit agreement between the Tier B2 WebAssembly kernel and the Rust referee in `f64`, both compute `cos(g)` and `sin(g)` on `[0, pi/4]` by the same fixed Horner degree-16/17 Taylor polynomials (`cos` through `g^16`, `sin` through `g^17`, error `<= 4 u = 4.44e-16` on `[0, pi/4]`).

   **Misfit discharge for the contact term.** `M-EXTRAPOLATED-HOLE` is answered: `K(g)` is a unitary phase operator on `C^4` with spectrum on the unit circle (no attractive potential hole and no fitted tail); `M-HOMOG` is answered: in G4's spatial check, walkers interact exclusively at co-location `x_A = x_B`; `M-VOLUME-SCALE` is answered: G4's `S_3(1)` then `S_3(-1)` stays within `+-1` half-cell of the origin on a lattice of side `L >= 4`, with zero wrap-around.

## Fixed schedules and hand predictions (before any run)

Every schedule below is fixed, finite, and input-independent, using only 32-grid frames and positive-coupling `K(+g)`:

1. **Controlled-`c` (`c = U(0, 0, 24) = i s_3`):**
   `W(c) = (I_A (x) U_B(0, 0, 28)) K(g)` (1 contact block, 1 single-thing frame).
   At `g = pi/4`: `|00> -> 1`, `|01> -> 1`, `|10> -> +i`, `|11> -> -i`, equal to `C(c) = |0><0|_A (x) I_B + |1><1|_A (x) c_B` with zero global phase.
2. **Controlled-`c^-1` (`c^-1 = U(0, 0, 8) = -i s_3`):**
   Since `a_A s_{3,A} a_A^-1 = -s_{3,A}`, `(a_A (x) I_B) K(+g) (a_A^-1 (x) I_B) = K(-g)`. Thus
   `W(c^-1) = (a_A (x) U_B(0, 0, 4)) K(g) (a_A^-1 (x) I_B)` (1 contact block, 3 single-thing frames; only `+g` is used).
   At `g = pi/4`: equals `C(c^-1)` with zero global phase.
3. **Controlled-`a` (`a = U(8, 0, 0) = -i s_1`):**
   Because `a = y^-1 c y`,
   `W(a) = (I_A (x) y^-1) W(c) (I_A (x) y)` (1 contact block, 3 single-thing frames).
   At `g = pi/4`: equals `C(a)` with zero global phase; `W(a)^-1 = (I_A (x) y^-1) W(c^-1) (I_A (x) y)`.
4. **Controlled-`y` (`y = U(0, 4, 0) = exp(-i (pi/4) s_2)`):**
   Set `V_y = U(0, 2, 0) = exp(-i (pi/8) s_2)`, which satisfies `a V_y a^-1 = V_y^-1` and `V_y^2 = y`. Then
   `W(y) = (I_A (x) V_y) W(a) (I_A (x) V_y^-1) W(a)^-1` (2 contact blocks, 8 single-thing frames).
   At `g = pi/4`: on `|0>_A`, `V_y I V_y^-1 I = I`; on `|1>_A`, `V_y a V_y^-1 a^-1 = V_y^2 = y`. Zero global phase.
5. **Controlled-`x` (`x = U(0, 0, 2) = exp(-i (pi/8) s_3)`):**
   Set `V_x = U(0, 0, 1) = exp(-i (pi/16) s_3)` (in `Z[zeta^2][1/2]`), which satisfies `a V_x a^-1 = V_x^-1` and `V_x^2 = x`. Then
   `W(x) = (I_A (x) V_x) W(a) (I_A (x) V_x^-1) W(a)^-1` (2 contact blocks, 8 single-thing frames).
   At `g = pi/4`: on `|0>_A`, `I`; on `|1>_A`, `V_x^2 = x`. Zero global phase.

**Hand predictions for Arm S (`G_all = {0.01, 0.02, 0.05, 0.1, 0.2, 0.5}`):**
For each `g`, `||W_S(a) - C(a)||_2 = ||W_S(c) - C(c)||_2 = 2 |sin(delta(g) / 2)| <= B_1(g) = g / 2`, `||W_S(y) - C(y)||_2 = 2 |sin(delta(g))| sin(pi/8) < B_1(g)`, `||W_S(x) - C(x)||_2 = 2 |sin(delta(g))| sin(pi/16) < B_1(g)`; and on `K(g)`, `G_1 = cos^2(2 g)`, `G_2 = 1 + 2 cos^2(2 g)`, `C_max = sin(2 g)`:

| `g` | `m(g)` | `delta(g)` | `2\|sin(delta/2)\|` | `B_1(g) = g/2` | `G_1(K(g))` | `G_2(K(g))` | `C_max(K(g))` | `B_4(g)` (if in `G_C4`) |
|---|---|---|---|---|---|---|---|---|
| `0.01` | `79` | `-0.004602` | `0.004602` | `0.005` | `0.999600` | `2.999200` | `0.019999` | `0.0064` |
| `0.02` | `39` | `+0.005398` | `0.005398` | `0.010` | `0.998401` | `2.996802` | `0.039989` | `0.0256` |
| `0.05` | `16` | `-0.014602` | `0.014602` | `0.025` | `0.990033` | `2.980067` | `0.099833` | `0.1600` |
| `0.10` | `8` | `-0.014602` | `0.014602` | `0.050` | `0.960530` | `2.921061` | `0.198669` | — |
| `0.20` | `4` | `-0.014602` | `0.014602` | `0.100` | `0.848353` | `2.696707` | `0.389418` | — |
| `0.50` | `2` | `-0.214602` | `0.214190` | `0.250` | `0.291927` | `1.583853` | `0.841471` | — |

**Hand predictions for C2 in Arm E (Makhlin invariants `(G_1, G_2)` and Kraus–Cirac `C_max`):**
With Bell basis `Q = (1 / sqrt 2) [[1, 0, 0, i], [0, i, 1, 0], [0, i, -1, 0], [1, 0, 0, -i]]`, `U_B = Q^dagger W Q`, `m(W) = U_B^T U_B`, `G_1 = tr^2(m) / (16 det W)`, `G_2 = (tr^2(m) - tr(m^2)) / (4 det W)`:
- `W(a)`, `W(c)`, `K(pi/4)` (Arm E): `(G_1, G_2) = (0, 1)` EXACT, `C_max = 1` (perfect entangler; `m(K(pi/4)) = diag(-i, +i, +i, -i)`).
- `W(y)` (Arm E, reported beside): `(G_1, G_2) = (1/2, 2)` EXACT, `C_max = 1 / sqrt 2 = 0.707107`.
- `W(x)` (Arm E, reported beside): `(G_1, G_2) = ((2 + sqrt 2)/4, (4 + sqrt 2)/2)` EXACT, `C_max = sin(pi/8) = 0.382683`.

**Hand prediction and exact gate-order specification for C4 (`M-PROBE-EIGENSTATE`, `M-MAINTENANCE-LENS`):**
Because `c = i s_3` acts on `|0>_B` only by global phase `i`, the fixed C4 schedule brackets BARRINGTON-1's `nand_tree(d, 0)` with `y = U(0, 4, 0)` applied first and `y^-1 = U(0, 28, 0)` applied last on thing `B`. **Instruction execution order:** the instructions of `nand_tree(d, 0)` are applied to the state vector in **reverse list order** (`prog[L-1]` first through `prog[0]` last), bracketed by `y` first and `y^-1` last, so that the net operator on `B` for input `w` is `y^-1 (F_0 F_1 ... F_{L-1}) y`, matching `frames_exact::run` identically. Since `y^-1 I y = I` and `y^-1 c y = a = -i s_1`, starting `B` in `|0>_B` sends `|w>_{ctrl} (x) |0>_B` to `|w>_{ctrl} (x) |0>_B` when `NAND_d(w) = 0` and to `|w>_{ctrl} (x) (-i |1>_B)` when `NAND_d(w) = 1`. The two outcomes are orthogonal (`P(|1>_B) = 0` against `1`). Every `Instr::Fixed(f)` acts as `I_{ctrl} (x) U_B(m_f)`, every `Instr::Pick(i, c, id)` acts as `W_{A_i -> B}(c)`, and every `Instr::Pick(i, c^-1, id)` acts as `W_{A_i -> B}(c^-1)`. At depth `d = 2`: `4` control things + `1` target (`32` amplitudes), `16` inputs, `91` Barrington instructions (`16` controlled blocks, `75` fixed frames) plus `y` and `y^-1`. At depth `d = 3`: `8` control things + `1` target (`512` amplitudes), `256` inputs, `379` Barrington instructions (`64` controlled blocks, `315` fixed frames) plus `y` and `y^-1`. All gates of C4 in Arm E lie in `Z[zeta^4][1/2]` (`Cyc<8>`).

## Views

- **V1 (exact 4x4 operator view, Arm E).** Reduced canonical entries `(e, c[0..N])` of `W(a)`, `W(x)`, `W(y)`, `W(c)` in `Z[zeta][1/2]` (`Cyc<16>` for `W(x)`, `Cyc<8>` for `W(a), W(y), W(c)`), compared entry-for-entry against target `C(f)`.
- **V2 (operator-norm view, Arm S).** Largest singular value `||W_S(f) - C(f)||_2` over `f in {a, x, y, c}` in `f64` for every `g in G_all`.
- **V3 (entanglement invariant view).** Exact `(G_1, G_2)` in `Z[zeta][1/2]` for Arm E, and `f64` `(G_1, G_2)` plus Kraus–Cirac `C_max(W)` for Arm S (`1` if `0` lies in the convex hull of the four eigenvalues `{e^{i phi_j}}` of `m(W)`, else `sin(Delta / 2)` where `Delta < pi` is their minimal arc span on the unit circle; on the Ising slice `K(g)`, `C_max(K(g)) = |sin(2 g)|`).
- **V4 (exact group-theory and Clifford view).** Exact reduced denominator exponent `e` of `tr(w)` for `w = y x y^-1 x` in `Z[zeta][1/2]`, exact commutator `[w, c w c^-1]` in `SU(2)`, exact Pauli-conjugation check on all 15 non-identity two-qubit Paulis, exact `SO(15)` adjoint canonicalization `R_{jk}(U) = (1/4) tr(P_j U P_k U^dagger)` in `Z[zeta][1/2]` for `PSU(4)` Clifford closure (cap `11,520`, exercised on Plant P2), and auxiliary `SU(2)` finite-closure BFS (cap `10,000`, exercised on Plant P2's `2O` of order `48` and on `<x, a, c> = 2D_8` of order `32`).
- **V5 (full `(n+1)`-thing state-vector view, C4).** Complete `2^(n+1)`-amplitude state vector after executing the static gate tape on every computational basis input `w in {0 .. 2^n - 1}`, plus the `B`-spin probability `P(|1>_B)` and the control-register diagonal weight `|<w|rho_{ctrl}|w>|` (a numerical no-leakage diagnostic, since `W(c)` and `W(c^-1)` are diagonal in `s_{3,A_i}` for every `g`).

## Kernel tier and referee

Per `CLAUDE.md` and the mandate, the instrument runs on hand-written WebAssembly text built with `wasm-tools` and `node`, and Rust is the bit-for-bit referee (no GPU is used):

- **Kernel tier: Tier B2 (`engine/kernel/b2/85_barrington2.wat`, built to `engine/kernel/b2/b2.wasm` via `engine/kernel/build.sh` with `--features=-simd,-relaxed-simd,-bulk-memory,-threads,-reference-types` and zero imports; host harness `engine/kernel/gate_barrington2.mjs`).** Hand-written WebAssembly text implementing checked `i64` arithmetic (trapping on overflow), exact `Cyc<N>` (`N in {8, 16, 32}`), `Mx2<N>`, `Mx4<N>`, exact `(G_1, G_2)` in the Bell basis, exact `tr(w)` denominator and `[w, c w c^-1]`, exact `SO(15)` Pauli conjugation, exact `Cyc<8>` state-vector evolution for Arm E (depths 2 and 3), and IEEE-754 `f64` evolution with the shared Horner trig polynomial for Arm S, exporting raw result buffers and FNV-1a 64 digests.
- **Bit-for-bit referee: `engine/crates/holon-closure`** (`src/frames_exact.rs`, `src/barrington2_ref.rs`, and `examples/barrington2.rs`). Every exported integer coefficient, reduced exponent `e`, FNV-1a 64 digest (Arm E), and IEEE-754 `f64` bit pattern (Arm S) of Tier B2 is compared bit for bit against this referee before any staked read is taken (G0).

## Derived tolerances and bars

All `f64` tolerances and approximation bars are derived from IEEE-754 `f64` unit roundoff `u = 2^-53 = 1.1102230246251565e-16` and the exact step count `N_ops`:

1. **Trig polynomial error:** On `[0, pi/4]`, the degree-16 Taylor polynomial for `cos(g)` (`g^0..g^16`, remainder `<= (pi/4)^18 / 18! = 2.03e-18 < u`) and degree-17 Taylor polynomial for `sin(g)` (`g^1..g^17`, remainder `<= (pi/4)^19 / 19! = 8.41e-20 < u`) evaluated by Horner's rule give total error `<= 4 u = 4.44e-16`.
2. **Short-circuit `f64` gate tolerance (`tol_short = 1e-12`):** Every `4x4` matrix multiply or `2x2` spin rotation has `<= 16` complex multiply-adds (rounding error `<= 16 u` per step). In G1, G2, G4, G6, and C1-S (up to `m(0.01) = 79` contacts, so `W_S(y)` / `W_S(x)` have `N_ops <= 2 * 79 + 8 = 166` steps), `16 * 166 * u = 2.95e-13 <= 1e-12`. Thus `tol_short = 1e-12` is derived for G1, G2, G4, G6, C1-S, and `|G_1 - 1|, |G_2 - 3|, |G_1 + 1|, |G_2 + 3|` in C2-S.
3. **Depth-2 C4 `f64` tolerance (`tol_c4 = 1e-11`):** At `g = 0.01`, depth-2 C4 executes `16 * 79 + 77 = 1,341` unitary steps on a 32-amplitude vector: `16 * 1341 * u = 2.38e-12 <= 1e-11`. Thus `tol_c4 = 1e-11` is derived for G5 and `|<w|rho_{ctrl}|w>|` in C4-S.
4. **C2-S concurrence boundary edge (`tol_Cmax = 1e-6`):** On the Ising slice `K(g)`, `1 - G_1 = sin^2(2 g) = C_max^2`. An invariant tolerance `|G_1 - 1| <= tol_short = 1e-12` implies `C_max <= sqrt(1e-12) = 1e-6`.
5. **C1-S contact-quantization bar (`B_1(g) = g / 2`):** Because `m(g) = round((pi/4) / g)`, `|delta(g)| = |pi/4 - m(g) g| <= g / 2`, so `||W_S(f) - C(f)||_2 <= 2 |sin(delta(g) / 2)| <= |delta(g)| <= g / 2 = B_1(g)` for all `f in {a, x, y, c}`.
6. **C4-S probability bar (`B_4(g) = (8 g)^2`):** Depth-2 `nand_tree(2, 0)` has `16` controlled blocks, each with operator-norm error `2 |sin(delta(g) / 2)| <= g / 2`. By unitary telescoping, `||U_S - U_exact||_2 <= 16 * 2 |sin(delta(g) / 2)| <= 8 g`. Since `P_exact in {0, 1}`, the probability of the orthogonal wrong outcome satisfies `|P_S(|1>_B) - P_exact| <= ||(U_S - U_exact) |w, 0>||_2^2 <= (8 g)^2 = B_4(g)`. Restricting C4-S to `G_C4 = {0.01, 0.02, 0.05}` keeps `B_4(g) <= 0.16 < 1/3`.
7. **C4-S majority bar (`1/3`):** Standard BQP bounded-error amplification threshold (`2/3` vs `1/3`; Bernstein and Vazirani 1997).

## Theorem hypotheses constructed by the instrument

To discharge `M-BOUND-HYPOTHESIS-UNMET`, every cited theorem's hypotheses that the instrument constructs and gates are listed here:

| theorem | hypotheses required | how the instrument constructs and gates each hypothesis |
|---|---|---|
| `StraightLine.frame_zero`, `cone_frames`, `hopPerm` | five-step palindrome `a b c b a`, bijective hops `S_a(n)`, reach `<= 2` half-cells per frame | G1 verifies exact unitarity (`M M^dagger = I`, `det = 1`), G2 matches `walk3::frame_matrix`, G4 constructs `S_3(-1) K_occ(2 g) S_3(1)` on the lattice and checks zero leakage outside the initial cell |
| `Read.read_mixture`, `PRIOR_ART.md` row C38, `Locks.antiparticle_frame` | unit axis `n`, keep `e = cos(2 g) in [0, 1]`, reversible two-qubit unitary `U_read(n, g) = exp(-i g (n . s_A) (x) s_{1,B}) = (I_A (x) y) exp(-i g (n . s_A) (x) s_{3,B}) (I_A (x) y^-1)` | G2 constructs `U_read(n, g)` with `m = e_1`, initializes `|0>_B`, traces out `B`, and checks agreement with `Read.read n (cos 2 g) v` to `<= tol_short` on all 9 axis-vector pairs `(n, v)` at `g = pi/4` and every `g in G_all` |
| Brylinski and Brylinski (2002), Theorem 4.1 | (1) dense subgroup of `SU(2)`; (2) one imprimitive (`C_max > 0`) two-qubit gate `V in U(4)` | (1) V4 constructs `w = y x y^-1 x` from 32-grid frames, verifies `tr(w)` has reduced denominator `e >= 1` in `Z[zeta][1/2]` (non-algebraic-integer trace => infinite order, since `Z[zeta]` is the ring of integers of `Q(zeta)`) and `[w, c w c^-1] != I_2` (ruling out 1D closed subgroups `U(1)` and `Pin(2)`, where every infinite-order element lies in the abelian torus and commutes with its conjugates; since `su(2)` has no 2D subalgebra, `\overline{<a, y, x>} = SU(2)`); (2) C2 constructs `V` (`W(a)` / `K(g)`) and verifies `C_max(V) > 0` |
| Solovay–Kitaev (Kitaev 1997; Dawson–Nielsen 2006) | finite gate set `G` closed under inverses generating a dense subgroup of `SU(d)` | Every generator's exact inverse (`a^-1, y^-1, x^-1, W(a)^-1` / `K(g)^-1`) is explicitly constructed from 32-grid frames (`U(-k)`) and `a_A K(g) a_A^-1 = K(-g)`, gated by G1 and G7 |
| Gottesman–Knill (Gottesman 1998) | every generator normalizes the `n`-qubit Pauli group (Clifford group), stabilizer initial states (`|w, 0>`), and Pauli-basis measurements (`s_3` on `B`) | V4 tests conjugation of all 15 non-identity two-qubit Paulis by every generator and verifies exact `SO(15)` BFS closure `<= 11,520` in `PSU(4)` (exercised on Plant P2) |
| Barrington (1989); Ablayev, Moore and Pollett (2002) | commutator `c = a b a^-1 b^-1` conjugate to `a`, `b = x a x^-1`, `c != +-1`, `a c a^-1 = c^-1`, controlled leaf gates acting coherently on target `B` | G7 verifies the triple on the 32-grid; C1 constructs `W(c)` and `W(c^-1)`; G5 verifies coherent superposition evolution and phase-sensitive `H^(x 4)` interference on `|+>^(x 4) (x) |0>_B` plus static-tape execution |

## Gates

All gates G0 to G7 must pass green and all plants P-G0 to P-G7 and P1 to P3 must be convicted before any staked line C1 to C4 is read.

- **G0 (kernel against referee, bit for bit).** Tier B2 `b2.wasm` passes `wasm-tools validate --features=-simd,-relaxed-simd,-bulk-memory,-threads,-reference-types` with `0` imports, and every exported integer coefficient, reduced exponent `e`, FNV-1a 64 digest (Arm E), and IEEE-754 `f64` bit pattern (Arm S) equals the Rust referee with `0` differing bits (EXACT).
- **G1 (unitarity, determinant, and purity).** Every 32-grid frame satisfies `M M^dagger = I_2` and `det(M) = 1` EXACT; every two-thing schedule `W` satisfies `W W^dagger = I_4` and `det(W) = 1` EXACT in Arm E, and `||W W^dagger - I_4||_max <= tol_short` and `|det(W) - 1| <= tol_short` in Arm S; every pure two-thing state retains purity `|1 - tr(rho^2)| <= tol_short`.
- **G2 (frame and read-dilation consistency).** At all `32,768` modes of the 32-grid, `frame::<32>(32, m).to_f64()` matches `walk3::frame_matrix(k)` to `<= tol_short` per entry; tracing `|0>_B` from `U_read(n, g) = exp(-i g (n . s_A) (x) s_{1,B}) = (I_A (x) y) exp(-i g (n . s_A) (x) s_{3,B}) (I_A (x) y^-1)` matches `Read.read n (cos 2 g) v` to `<= tol_short` on all 9 axis-vector pairs `(n, v)` at `g = pi/4` and every `g in G_all`.
- **G3 (zero integer overflow).** Every checked `i64` arithmetic operation in Tier B2 WASM and Rust finishes with `0` overflows (EXACT).
- **G4 (contact from spin-conditioned hop).** On the axis-3 lattice slice (`L = 6`), `S_3(-1) K_occ(2 g) S_3(1)` on co-located A and B matches `exp(-i g) K(g)` EXACT in Arm E and to `<= tol_short` in Arm S for every `g in G_all`, with `0` (EXACT) / `<= tol_short` amplitude outside the initial cell after `S_3(-1)`.
- **G5 (coherent superposition, phase-sensitive interference, and static tape).** (a) Structural check: the C4 executor receives ONLY the compiled static gate tape `(op_code, q0, q1, param)` and has zero access to `w` or `nand_tree_value`. (b) Applying the depth-2 static tape to `|+>^(x 4) (x) |0>_B` matches `2^-2 sum_{w=0}^{15} |w> (x) |psi_B(w)>` with `0` difference (EXACT in Arm E) and `<= tol_c4` in Arm S for all `g in G_C4`. (c) Applying `H^(x 4)` to the control register after C4 on `|+>^(x 4) (x) |0>_B` matches the coherent pure-state target density matrix with fidelity `1` (`0` difference EXACT in Arm E, `|1 - F| <= tol_c4` in Arm S).
- **G6 (Makhlin invariant gauge invariance and SWAP calibration).** Conjugating `K(pi/4)` and `W(x)` (Arm E) and `K(g)` (Arm S) by 10 fixed pairs of 32-grid local frames leaves `(G_1, G_2)` unchanged EXACT in Arm E and to `<= tol_short` in Arm S (`M-GAUGE-LAUNDER`); on `SWAP`, `(G_1, G_2) = (-1, -3)` EXACT and `C_max = 0`.
- **G7 (BARRINGTON-1 triple regression).** On the 32-grid, `(a, x, y) = (U(8,0,0), U(0,0,2), U(0,4,0))` with `b = x a x^-1` satisfies `c = a b a^-1 b^-1 = y a y^-1 = U(0,0,24)`, `a c a^-1 = c^-1`, and `U(-k) U(k) = I_2` for all program frames EXACT. Also records `<x, a, c>` closing at exact order `32` (`2D_8`), proving that `y` is required alongside `x` for density in `SU(2)`.

## Plants

Every gate G0–G7 and every staked line C1–C4 has a planted fault on the carrier of record, with its active sector (`M-PLANT-SECTOR`), hand-computed landing value (`M-PLANT-OBS`), and exact failure criterion (`M-CONTROL-CANNOT-FAIL`).

### Gate plants (P-G0 to P-G7)

- **P-G0 (1-bit fault on G0).** Carrier: test-only 1-bit flip injected in Tier B2 WASM's exported `W(a)` buffer; nonzero in the exported state-digest sector. On paper: `>= 1` differing bit against the Rust referee. Must turn G0 RED. **FAILS** if G0 passes.
- **P-G1 (non-unitary Kraus projector and bare traced read on G1).** Carrier: (a) single Kraus projector `M_0 = |0><0|_A (x) I_B` of `R_{e_3}(0)` passed to G1's `4x4` unitarity/determinant check; (b) bare CPTP channel `R_{e_3}(0) (x) I_B` applied to `|++>` passed to G1's purity check. Active sector: `|1><1|_A` kernel and `|0><1|_A` off-diagonal coherence. On paper: `||M_0 M_0^dagger - I_4||_max = 1.0`, `det(M_0) = 0`, and purity drops from `1` to `1/2` (`1 - tr(rho^2) = 0.5`). Both must turn G1 RED. **FAILS** if either passes G1.
- **P-G2 (wrong bath axis `m = e_3` and 1-mode frame perturbation on G2).** Carrier: (a) `U_read` with `m = e_3` (`s_3`) instead of `m = e_1` (`s_1`) in G2's read-trace check; (b) `frame::<32>(32, [1, 2, 3])` perturbed by `+1` in `c[0]`. Active sector: transverse Bloch plane `v perp n` and mode `(1, 2, 3)`. On paper: at `g = pi/4`, `m = e_3` gives zero damping (`error = 1.0` on `n = e_3, v = e_1`), and the 1-mode perturbation gives entry error `>= 0.0625 >> tol_short`. Both must turn G2 RED. **FAILS** if either passes G2.
- **P-G3 (checked `i64` overflow on G3).** Carrier: test-only overflow probes `i64::MAX + 1` and `(1i64 << 32) * (1i64 << 32)` executed in both Tier B2 WASM and Rust referee; active sector: `i64` overflow trap path. On paper: both MUST trap (`WebAssembly.RuntimeError` in WASM, panic with `"G3"` in Rust). **FAILS** if either returns a wrapped value without trapping.
- **P-G4 (un-recombined hop on G4).** Carrier: two co-located walkers stepped by `S_3(1)` and `K_occ(2 g)` without `S_3(-1)`; active sector: off-origin half-cell `|x_A - x_0| = 1`. On paper: total weight outside `x_0` is `1.0`. Must turn G4 RED. **FAILS** if G4 reports weight `<= tol_short` outside `x_0` or passes.
- **P-G5 (mid-run projective measurement of `w` on G5).** Carrier: depth-2 C4 executed on `|+>^(x 4) (x) |0>_B` with a projective measurement of the control register in the computational basis (decohering off-diagonal `|w><w'|`, `w != w'`) before `H^(x 4)`; active sector: cross-input coherence `|w><w'|` (`w != w'`). On paper: coherent overlap fidelity `F = <psi_ideal| rho_meas |psi_ideal>` drops from `1` to `1/16 = 0.0625` (`1 - F = 15/16 = 0.9375`). Must turn G5 RED. **FAILS** if G5 reports `1 - F <= tol_c4` or passes.
- **P-G6 (dropped `det(W)` in Makhlin invariants on G6).** Carrier: `(G_1, G_2)` computed without dividing by `det(W)` on `SWAP`; active sector: `det(W) = -1` sector. On paper: maps `SWAP` to `(+1, +3)` instead of `(-1, -3)` (error `2` in `G_1`, `6` in `G_2`). Must turn G6 RED. **FAILS** if G6 passes.
- **P-G7 (quarter-turn `x_plant = U(0, 0, 4)` in G7).** Carrier: BARRINGTON-1 triple check with `x` replaced by `U(0, 0, 4)`; active sector: commutator `a b a^-1 b^-1`. On paper: `c = -I_2 != U(0, 0, 24)`. Must turn G7 RED. **FAILS** if G7 passes.

### Line-grading plants (P1 to P3)

- **P1 (zero contact, `g = 0`).** Carrier: two-thing schedule `W(a)` with `K(0) = I_4`, evaluated on `C^4` and on depth-2 C4; active sector: the even- vs odd-parity eigenspaces of `s_3 (x) s_3` (`span{|00>, |11>}` against `span{|01>, |10>}`). On paper: `W(c)|_{g=0} = I_A (x) exp(+i (pi/4) s_3)`, so `W(a)|_{g=0} = (I_A (x) y^-1) W(c)|_{g=0} (I_A (x) y) = I_A (x) exp(-i (pi/4) s_1)`, giving `||W(a)|_{g=0} - C(a)||_2 = ||W(c)|_{g=0} - C(c)||_2 = 2 sin(pi/8) = 0.765367`, `(G_1, G_2) = (1, 3)` EXACT, `C_max = 0`, and C4 returns one input-independent state on all 16 inputs (`NAND_2` takes `0` on 9 inputs and `1` on 7, so `max_w |P(|1>_B) - NAND_2(w)| >= 0.5`). Must fire `C1-MISS` (and `C1-S-MISS`), `C2-PRODUCT` (and `C2-S-PRODUCT`), and `C4-MISS` (and `C4-S-MISS`). **FAILS** if `|norm - 2 sin(pi/8)| > tol_short` or `norm < 0.5`, if C2 fires anything other than `C2-PRODUCT`/`C2-S-PRODUCT`, or if C4 passes.
- **P2 (quarter-turn `x_plant = U(0, 0, 4)` in place of eighth-turn `x = U(0, 0, 2)`).** Carrier: single-thing set `{a, y, x_plant}` on `SU(2)` and two-thing set `{a_A, y_A, x_{plant,A}, a_B, y_B, x_{plant,B}, W(a)}` on `SU(4)`; active sector: the non-Clifford magic sector where the eighth-turn leaves the Pauli normalizer. On paper: `<a, y, x_plant>` closes to the binary octahedral group `2O` of exact order `48` (with `tr(w_plant)` having `e = 0`), every two-thing generator normalizes all 15 non-identity two-qubit Paulis, and exact `SO(15)` BFS closure in `PSU(4)` terminates at exact order `11,520`. Must fire `C3-CLIFFORD`. **FAILS** if `<a, y, x_plant>` does not equal order `48`, if `PSU(4)` closure does not equal `11,520`, or if C3 fires `C3-UNIVERSAL`.
- **P3 (dropped single-thing frame in `W(c)`).** Carrier: `W(c)` with `U_B(0, 0, 28)` replaced by `I_2`; active sector: the `|0>_A` control sector where `B` must stay unchanged. On paper: `W_plant(c) = K(pi/4)`, giving `||W_plant(c) - C(c)||_2 = 2 sin(pi/8) = 0.765367` (and `min_phi ||W_plant(c) - e^{i phi} C(c)||_2 = 0.765367`). Must fire `C1-MISS` and `C1-S-MISS`. **FAILS** if `||W_plant(c) - C(c)||_2 < 0.5` or if C1 fires `C1-EXACT`, `C1-PHASE`, or `C1-S-BAR`.

## Kills

- **K-GATE:** Any gate G0 to G7 is red, or any plant P-G0 to P-G7 or P1 to P3 fails to be convicted -> `NOT READ`. Nothing is banked.
- **K-C1:** Both `C1-MISS` (Arm E) and `C1-S-MISS` (Arm S) fire. The staked `W(f)` synthesis schedules fail to build controlled frames.
- **K-C2:** Both Arm E and Arm S fire `C2-PRODUCT` or `C2-SWAP` (`C2-S-PRODUCT` / `C2-S-SWAP`). Two things coupled by `K(g)` do not entangle.
- **K-C3:** `C3-CLIFFORD`, `C3-FINITE-NONCLIFFORD`, or `C3-DEGENERATE` fires for `{a, y, x}` plus C1's gate. The walk's spin algebra does not reach universality (Clifford and classically simulable by Gottesman–Knill under stabilizer init/Pauli readout, finite non-Clifford, or non-entangling).
- **K-C4:** `C4-MISS` fires in Arm E and `C4-S-MISS` fires in Arm S. The static-tape program does not evaluate BARRINGTON-1's NAND tree.

## Staked lines and branches

Every line is graded only when all gates G0 to G7 are green and all plants P-G0 to P-G7 and P1 to P3 are convicted (otherwise every line is `NOT READ`). Within each line, branches are tested in top-to-bottom order; thresholds sit on cell edges (`M-SORTS-NOT-SEPARATES`), and **exactly one branch fires per line**.

### Line C1 — The controlled frame (`f in {a, x, y, c}`)

**Arm E (`g = pi/4`, exact `Z[zeta][1/2]`):**

| branch | condition (first that applies) | what it says |
|---|---|---|
| **C1-EXACT** | for all `f in {a, x, y, c}`, `W(f) == C(f)` entry-by-entry in canonical `Z[zeta][1/2]` (`0` error) | the fixed walk schedule acts as the exact controlled frame for `a, x, y, c` with zero global phase |
| **C1-PHASE** | fails `C1-EXACT`, and for all `f in {a, x, y, c}`, `W(f) == exp(i phi_f) C(f)` for some unit phase `exp(i phi_f)` in `Z[zeta][1/2]` | controlled frame up to a fixed global phase |
| **C1-MISS** | at least one `f in {a, x, y, c}` differs from `C(f)` beyond global phase | the fixed schedule does not realize the controlled frame |

**Arm S (sweep over `G_all = {0.01, 0.02, 0.05, 0.1, 0.2, 0.5}`, `m(g) = round((pi/4)/g)`, `f64`, derived bar `B_1(g) = g / 2`):**

| branch | condition (first that applies) | what it says |
|---|---|---|
| **C1-S-EXACT** | for all `g in G_all` and `f in {a,x,y,c}`, `||W_S(f) - C(f)||_2 <= tol_short` (`1e-12`) | controlled frame to `f64` precision across the sweep |
| **C1-S-BAR** | fails `C1-S-EXACT`, and for all `g in G_all`, `max_{f in {a,x,y,c}} ||W_S(f) - C(f)||_2 <= B_1(g)` | controlled frame within the derived half-step quantization bar `g / 2` across all 6 couplings |
| **C1-S-MISS** | at least one `g in G_all` has `max_{f in {a,x,y,c}} ||W_S(f) - C(f)||_2 > B_1(g)` | fails the derived contact-step bar on at least one coupling |

### Line C2 — Entangling power

**Arm E (graded on `W(a)` in exact `Z[zeta][1/2]`; `W(c)`, `K(pi/4)`, `W(y)`, `W(x)` reported beside):**

| branch | condition (first that applies) | what it says |
|---|---|---|
| **C2-PERFECT** | `(G_1, G_2) = (0, 1)` EXACT in `Z[zeta][1/2]` (the CNOT/Ising perfect-entangler locus, `C_max = 1`) | perfect entangler |
| **C2-PRODUCT** | `(G_1, G_2) = (1, 3)` EXACT (`C_max = 0`) | product gate (no entanglement) |
| **C2-SWAP** | `(G_1, G_2) = (-1, -3)` EXACT (`C_max = 0`) | SWAP-class gate (no entanglement from product states) |
| **C2-PARTIAL** | none of the above (`0 < C_max <= 1` off the Ising perfect-entangler point) | partly entangling (or non-Ising perfect) gate |

**Arm S (graded on `K(g)` across all `g in G_all` in `f64`, derived edges `tol_Cmax = 1e-6` and `1 - tol_short = 1 - 1e-12`; `W_S(a)` at `m(g)` contacts reported beside):**

| branch | condition (first that applies) | what it says |
|---|---|---|
| **C2-S-PERFECT** | for all `g in G_all`, `C_max(K(g)) >= 1 - 1e-12` | perfect entangler across the sweep |
| **C2-S-PRODUCT** | for all `g in G_all`, `C_max(K(g)) <= 1e-6`, `|G_1 - 1| <= 1e-12`, and `|G_2 - 3| <= 1e-12` | product gate across the sweep |
| **C2-S-SWAP** | for all `g in G_all`, `C_max(K(g)) <= 1e-6`, `|G_1 + 1| <= 1e-12`, and `|G_2 + 3| <= 1e-12` | SWAP-class gate across the sweep |
| **C2-S-ENTANGLING** | for all `g in G_all`, `C_max(K(g)) > 1e-6` (and fails `C2-S-PERFECT`) | strictly entangling across the entire coupling sweep `G_all` |
| **C2-S-BOUNDARY** | at least one `g in G_all` has `C_max(K(g)) <= 1e-6` (and fails `C2-S-PRODUCT` and `C2-S-SWAP`) | near-zero boundary anomaly at one or more couplings; printed for amendment |

### Line C3 — Universality (`G = {a, y, x, a^-1, y^-1, x^-1}` on A and B plus entangling gate `V`)

**Arm E (`V = W(a)`, exact `Z[zeta][1/2]`):**

| branch | condition (first that applies) | what it says |
|---|---|---|
| **C3-DEGENERATE** | C2 fired `C2-PRODUCT` or `C2-SWAP` | no entangling gate; cannot be universal on two things |
| **C3-CLIFFORD** | C2 is entangling, every generator of `G` maps all 15 non-identity two-qubit Paulis to signed Paulis, and exact `SO(15)` BFS closure in `PSU(4)` terminates at order `<= 11,520` | finite Clifford group (classically simulable under stabilizer init and Pauli readout by Gottesman–Knill) |
| **C3-UNIVERSAL** | C2 is entangling, `w = y x y^-1 x` has reduced trace denominator `e >= 1` in `Z[zeta][1/2]` (infinite order), `[w, c w c^-1] != I_2` (ruling out `U(1)` and `Pin(2)` => dense in `SU(2)`), and every generator has its exact inverse constructed | dense subgroup of `SU(4)` by Brylinski–Brylinski Theorem 4.1; universal in the Solovay–Kitaev sense |
| **C3-FINITE-NONCLIFFORD** | C2 is entangling, fails `C3-CLIFFORD` and `C3-UNIVERSAL`, and auxiliary `SU(2)` BFS of `<a, y, x>` closes at order `<= 10,000` | finite non-Clifford single-qubit group; not universal |
| **C3-OPEN** | none of the above | infinite closure not witnessed by `w`; printed for amendment |

**Arm S (`V = K(g)` over all `g in G_all`, paired with exact 32-grid single-thing frames `{a, y, x, a^-1, y^-1, x^-1}` and exact inverse `K(-g) = a_A K(g) a_A^-1`):**

| branch | condition (first that applies) | what it says |
|---|---|---|
| **C3-S-DEGENERATE** | C2-S fired `C2-S-PRODUCT`, `C2-S-SWAP`, or `C2-S-BOUNDARY` | no entangling gate on at least one coupling in `G_all` |
| **C3-S-UNIVERSAL** | C2-S fired `C2-S-PERFECT` or `C2-S-ENTANGLING`, `w = y x y^-1 x` has `e >= 1` in `Z[zeta][1/2]`, `[w, c w c^-1] != I_2`, and `K(-g) = a_A K(g) a_A^-1` holds to `<= tol_short` for all `g in G_all` | dense subgroup of `SU(4)` across the entire coupling sweep `G_all`; universal in the Solovay–Kitaev sense |
| **C3-S-FINITE** | C2-S is entangling, fails `C3-S-UNIVERSAL`, and `<a, y, x>` closes at order `<= 10,000` in `SU(2)` | single-thing frames close to a finite subgroup of `SU(2)` |
| **C3-S-OPEN** | none of the above | open diagnostic; printed for amendment |

### Line C4 — The static-tape program (BARRINGTON-1's NAND trees with control things, all inputs)

**Arm E (exact `Z[zeta^4][1/2]`, depth `d = 2` on all `16` inputs and depth `d = 3` on all `256` inputs):**

| branch | condition (first that applies) | what it says |
|---|---|---|
| **C4-EXACT** | on all `16/16` inputs at `d = 2` and all `256/256` inputs at `d = 3`, the final `(n+1)`-thing state equals `|w>_{ctrl} (x) |0>_B` (`NAND_d = 0`) or `|w>_{ctrl} (x) (-i |1>_B)` (`NAND_d = 1`) in exact `Z[zeta^4][1/2]` (`0` error) | the static-tape schedule evaluates the complete depth-2 and depth-3 NAND trees exactly on every input |
| **C4-PARTIAL-DEPTH** | `d = 2` passes `16/16` exact and `d = 3` fails on at least one of the `256` inputs (first failing input printed) | exact at depth 2, fails at depth 3 |
| **C4-MISS** | at least one of the `16` inputs at `d = 2` fails exact equality (first failing input printed) | the static-tape schedule fails depth 2 |

**Arm S (sweep over `G_C4 = {0.01, 0.02, 0.05}`, `m(g) = round((pi/4)/g)`, `f64`, depth `d = 2` on all `16` inputs; derived bar `B_4(g) = (8 g)^2`; depth `d = 3` on all `256` inputs reported beside):**

| branch | condition (first that applies) | what it says |
|---|---|---|
| **C4-S-BAR** | for all `g in G_C4` and all `16/16` inputs at `d = 2`, `|P(|1>_B) - NAND_2(w)| <= B_4(g)` and `|<w|rho_{ctrl}|w>| >= 1 - tol_c4` | static-tape depth-2 NAND tree meets the derived contact-step bar across `G_C4` |
| **C4-S-MAJORITY** | fails `C4-S-BAR`, and for all `g in G_C4` and all `16/16` inputs at `d = 2`, `|P(|1>_B) - NAND_2(w)| < 1/3` and `|<w|rho_{ctrl}|w>| >= 1 - tol_c4` | correct majority within the BQP `1/3` threshold across `G_C4`, above `B_4(g)` |
| **C4-S-MISS** | at least one `g in G_C4` and input at `d = 2` has `|P(|1>_B) - NAND_2(w)| >= 1/3` or `|<w|rho_{ctrl}|w>| < 1 - tol_c4` | static-tape depth-2 program fails |

## What each outcome says about complexity

BARRINGTON-1 put one two-component thing under externally chosen frames inside NC1, a subclass of P. If BARRINGTON-2 fires `C1-EXACT` (and `C1-S-BAR`), `C2-PERFECT` (and `C2-S-ENTANGLING`), `C3-UNIVERSAL` (and `C3-S-UNIVERSAL`), and `C4-EXACT` (and `C4-S-BAR`), then the walk's 32-grid spin frames and two-thing read dilation `K(g)` generate a dense subgroup of `SU(4)` with fixed, input-independent schedules. Lifting `SU(4)` density to `SU(2^n)` and **BQP** (bounded-error quantum polynomial time) additionally requires pairwise contacts on a connected interaction graph over `n` qubits, a uniform polynomial-time classical generator for the fixed gate tape, and computational-basis initialization with Pauli readout. Under those circuit resources, every uniform polynomial-size quantum circuit compiles into a polynomial-length schedule of the walk's frames and contacts with polylogarithmic gate-approximation overhead by the Solovay–Kitaev theorem (C2 + C3 + Solovay–Kitaev give BQP; C4's Barrington compilation `6 * 4^d - 5` covers NC1). **The frame claims nothing about NP.** BQP is not known to contain NP, and neither the walk's non-commuting frames nor its two-thing read dilation supplies a polynomial-time solver for NP-complete problems or bears on P against NP. If instead `C3-CLIFFORD` fires, the two-thing spin algebra stays inside the finite Clifford group, which with computational-basis initialization and Pauli measurements is classically simulable in polynomial time by the Gottesman–Knill theorem and stays inside P without reaching BQP. If `C2-PRODUCT` / `C2-SWAP` (or `C2-S-PRODUCT` / `C2-S-SWAP`) fires, two things coupled by `K(g)` do not entangle. If `C1-MISS` fires alone while `C2` is entangling, the staked `W(f)` synthesis schedules fail without ruling out entanglement.

## Credit and prior art

Checked against `PRIOR_ART.md` in this worktree (`M-SCREEN-SCOPE-UNSTATED`: search scope is `PRIOR_ART.md` and `conformance/omega/BARRINGTON1_RESULTS.md` in this worktree; none of the newly added papers below was opened as a PDF here, and their status is bibliographic record until read in full and entered in `PRIOR_ART.md` with BARRINGTON-2's results).

**Convergent prior art (credited by name):**

- **Childs (2009):** A. M. Childs, "Universal computation by quantum walk", *Phys. Rev. Lett.* 102, 180501 (2009), arXiv:0806.1972. Proved that single-particle continuous-time quantum walks on sparse graphs are universal for quantum computation. Bibliographic record (owed to `PRIOR_ART.md` with results).
- **Childs, Gosset and Webb (2013):** A. M. Childs, D. Gosset, and Z. Webb, "Universal computation by multiparticle quantum walk", *Science* 339, 791 (2013), arXiv:1205.3782. Proved that multi-particle quantum walks with local two-particle interactions are universal for BQP on a polynomial-size graph without exponential spatial overhead. Bibliographic record (owed to `PRIOR_ART.md` with results).
- **Lloyd (1995):** S. Lloyd, "Almost any quantum logic gate is universal", *Phys. Rev. Lett.* 75, 346 (1995). Established generic universality of almost any two-qubit interaction plus single-qubit control. Bibliographic record (owed to `PRIOR_ART.md` with results).
- **Brylinski and Brylinski (2002):** J.-L. Brylinski and R. Brylinski, "Universal quantum gates", in *Mathematics of Quantum Computation*, CRC Press (2002), arXiv:quant-ph/0108062. Proved that a two-qubit gate is universal with all single-qubit gates if and only if it is imprimitive (entangling). Bibliographic record (owed to `PRIOR_ART.md` with results).
- **Barrington (1989):** D. A. Barrington, "Bounded-width polynomial-size branching programs recognize exactly those languages in NC1", *J. Comput. Syst. Sci.* 38, 150 (1989). Credited in `PRIOR_ART.md` row C13.
- **Ablayev, Moore and Pollett (2002):** F. Ablayev, C. Moore, and C. Pollett, "Quantum and stochastic branching programs of bounded width", arXiv:quant-ph/0201139 (2002). Credited in `PRIOR_ART.md` row C13.

**Methods and standing credits in `PRIOR_ART.md`:**

- **Makhlin (2002)**, *Quantum Inf. Process.* 1, 243 (arXiv:quant-ph/0002045) for the local invariants `(G_1, G_2)`, and **Kraus and Cirac (2001)**, *Phys. Rev. A* 63, 062309 (arXiv:quant-ph/0011050) for maximum concurrence `C_max(U)` (bibliographic records).
- **Kitaev (1997)** and **Dawson and Nielsen (2006)** for Solovay–Kitaev; **Gottesman (1998)** for Gottesman–Knill; **Bernstein and Vazirani (1997)** for BQP (bibliographic records).
- **Giles and Selinger (2013)** (`PRIOR_ART.md` row C29) for exact cyclotomic ring arithmetic over `Z[omega][1/2]`.
- **Cedzich, Joye, Werner and Werner (2025)** and **Fillion-Gourdeau, MacLean and Laflamme (2017)** (`PRIOR_ART.md` rows C1 and C2) for the palindromic three-axis walk.
- **Nielsen and Chuang (2000)**, **Kraus (1983)**, and **Stinespring (1955)** (`PRIOR_ART.md` rows C37 and C38) for the phase-damping read and its reversible two-thing unitary dilation.

**What is ours to check:** that the walk's own 32-grid spin frames (`a, x, y, c`) and the record's reversible read dilation `U_read(e_3, g)` (in exact `Z[zeta][1/2]` at `g = pi/4` and across the declared coupling sweep `G_all` in `f64`) build exact/quantized controlled frames, entangle across the entire coupling class, clear the Clifford boundary through the eighth-turn `x = U(0, 0, 2)` paired with the quarter-turn `y = U(0, 4, 0)`, and execute BARRINGTON-1's depth-2 and depth-3 NAND trees on a static input-independent tape on the Tier B2 WebAssembly kernel, bit for bit with the Rust referee.
