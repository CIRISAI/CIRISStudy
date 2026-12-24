# B2-BRIDGE stake: BARRINGTON-2 to the certified S0–S4 kernel and the QVM

FROZEN 2026-12-08 (all 6 MUST FIX and 7 SHOULD FIX from `conformance/omega/B2_BRIDGE_REVIEW.md` (`c78f92d4`) applied in one pass, committed alone before any code, build or run). Definition in `CAMPAIGNS.md` (`5998536c`, PR #341, "The walk as a computer, past BARRINGTON-1"). Builds on the certified S0 to S4 kernel (`origin/main` `efc1c46a`, merged into `omega/barrington2` at `d1e26d4d`) and BARRINGTON-2 (`conformance/omega/BARRINGTON2_RESULTS.md`, `c8f7505d`).

## Spine witnesses and misfit contacts

witness: `CIRISHolon.StraightLine.frame_zero`
witness: `CIRISHolon.StraightLine.frame_moves_one_cell`
witness: `CIRISHolon.StraightLine.cone_frames`
witness: `CIRISHolon.StraightLine.hopPerm`
witness: `CIRISHolon.Read.read`
witness: `CIRISHolon.Read.read_axis`
witness: `CIRISHolon.Read.read_across`
witness: `CIRISHolon.Read.read_mixture`
witness: `CIRISHolon.Read.read_order_adj`
witness: `CIRISHolon.Locks.antiparticle_frame`
witness: `CIRISHolon.Stabilizer.tableau_closed_under_hadamard`
witness: `CIRISHolon.Stabilizer.tableau_not_closed_under_rotation`

misfits: `M-SPINE-UNREAD`, `M-PLANT-OBS`, `M-PLANT-SECTOR`, `M-CONTROL-CANNOT-FAIL`, `M-BOUND-HYPOTHESIS-UNMET`, `M-HOMOG`, `M-VOLUME-SCALE`, `M-COND-PROBE`, `M-NONBIJECTIVE-STEP`, `M-PROBE-EIGENSTATE`, `M-TAG-AS-PROPERTY`, `M-SCREEN-SCOPE-UNSTATED`, `M-SORTS-NOT-SEPARATES`, `M-GAUGE-LAUNDER`

**What the spine proves and what this stake reads.** `StraightLine.lean` proves the single frame `F_0 = S_1(1) S_2(1) S_3(2) S_2(1) S_1(1)` is a translation-invariant bijection with reach `1` cell per frame; `Read.lean` proves `read n e v = e v + (1 - e)(n . v) n` equals the mixture `cos^2(g) I + sin^2(g) flip(n)` at `e = cos(2 g)` (`read_mixture`); `Stabilizer.lean` proves the stabilizer tableau view is closed under Clifford gates (`tableau_closed_under_hadamard`) and not closed under non-Clifford rotations (`tableau_not_closed_under_rotation`). BARRINGTON-2 (`c8f7505d`) ran on its own isolated WebAssembly tier (`b2.wasm`) over the dropped-position spin space `(C^2)^(n+1)` with Arm E placed at `g = pi/4` by choice. None of those theorems or runs establishes (1) which B2 generators are realized by the certified S0 to S4 kernel (`engine/kernel/kernel.wasm`) under one stated encoding and which require explicit named extensions, (2) what coupling angle `g` is derived directly from the kernel's own read (S1R) or multi-particle tiers (S2) without assuming `g = pi/4` or `0.0205`, or (3) whether the S0–S4 kernel, isolated B2, and the QVM (`holon-qasm` and `holon::stabrank`) agree on the same encoded states and observables in a three-way differential read. Those questions are Lines L1, L2, and L3.

## Frozen baseline (S0 to S4 and isolated B2)

`origin/main` commit `efc1c46a` was merged into `omega/barrington2` at `d1e26d4d` with zero edits to `engine/kernel/src/` or any S0–S4 baseline artifact. Tier B2 (`engine/kernel/b2/85_barrington2.wat` and `b2.wasm`) stays an isolated module and is NOT copied into `engine/kernel/src/`. Every file below is frozen by SHA-256 and verified before any read (Gate B0):

| artifact | frozen SHA-256 | role |
|---|---|---|
| `engine/kernel/kernel.wasm` | `fcb2b1bea4f9c5ec62f1828787604614dd465051476a621f44d725c1ce3aace0` | certified S0–S4 + S1R + S1P + L1 kernel (`119,108` B, `0` imports, `497` pages) |
| `engine/kernel/pins3.json` | `aafdeaf08abc1c80cadabd3e9d7f9c8a9ade887633ee9035a3e2553e79f6efe9` | S1 baseline pins |
| `engine/kernel/pins1r.json` | `92954f5c2ecc503e19111baec1261ca2fe0a98558d9f09ea55f10318fd66d828` | S1R baseline pins |
| `engine/kernel/pins3p.json` | `18198cdda345f64628eb87403f99de87d0435b5e8bbeb445e77976e3f9b8b8ee` | S1P baseline pins |
| `engine/kernel/pins2.json` | `4946bb746a629b6d33adf2aea231c3c351ba6b16908faa8f1f959fbbfaa9cbd4` | S2 baseline pins |
| `engine/kernel/pins3n.json` | `48f6759fb784d3dd7ab116ac5d1eb86a0027f3c4435b0d3b26814e121e84c468` | S3 baseline pins |
| `engine/kernel/pins4.json` | `39708aa85d1e9f3eb8e5a181b5ead5c62bea5215aa5b7b0c8dc967526c1a7d41` | S4 baseline pins |
| `engine/kernel/pinsl1.json` | `eadca1b7cb871b5f4d977c542140ff1122cd2b0fb01f4e4fc35f7c8fdc458861` | L1 baseline pins |
| `engine/kernel/pins.sha256` | `fd1bb9b67bd11c2429e9f5d686dd77b16d4e6f266435ffa14c1029da386b23a1` | S0 baseline pin digest |
| `engine/kernel/pins3.sha256` | `4768829f494d90da4875466db4a2d00744dfee1d6ae2d32047a58b19748c674f` | S1 baseline pin digest |
| `engine/kernel/pins1r.sha256` | `62f17f631e386f499d70648400720e697a39925b1944160028713ebccc81fd50` | S1R baseline pin digest |
| `engine/kernel/pins3p.sha256` | `e84a333d9d9599ef637bbc73c414e57d2d8c7d8907ca1ef3baf860fea327f875` | S1P baseline pin digest |
| `engine/kernel/pins2.sha256` | `327c915e1281afa9df4f6614b000533aa8b52d486fd133560d931d2654c5a82b` | S2 baseline pin digest |
| `engine/kernel/pins3n.sha256` | `4ac2a86156b9f52acbd7fb46e4678b0c90f3d4a8e5770792be5eca9cc197c02c` | S3 baseline pin digest |
| `engine/kernel/pins4.sha256` | `6a5c1a57ef1175534573fb07f5bb787b815854fe497ab3d0e124f360d501bbe6` | S4 baseline pin digest |
| `engine/kernel/pinsl1.sha256` | `527902d82423c935b9291bd3ef8e6632a044b429e23053b2d16fea28a3768236` | L1 baseline pin digest |
| `engine/kernel/S0_RESULTS.md` | `837c62dd01f3c2893ded12eba3e462e344e337e0862dbf0b51b70199daf4b2af` | S0 baseline record |
| `engine/kernel/S1_RESULTS.md` | `ea8302ad1ad79b0055539c423036896c02df3ce14b8622124707158a3b5240e3` | S1 baseline record |
| `engine/kernel/S1R_RESULTS.md` | `28bb83137d4a1d7956f844d36b497add38c3957a3748742b7c20f2d7c87146da` | S1R baseline record |
| `engine/kernel/S1P_RESULTS.md` | `d629ad8acf7750ed7735537fcf40a87480f28c2fa6dc0ef6241097e7a3df3aff` | S1P baseline record |
| `engine/kernel/S2_RESULTS.md` | `9597c2b52e563366955c71cecb5097082e6680701ba21e89f76b147abe5cdbd7` | S2 baseline record |
| `engine/kernel/S3_RESULTS.md` | `45276c7da2f0be0e0a0c11a53fbe2eab2cd4076fee812800091bfa6d1cadd3d0` | S3 baseline record |
| `engine/kernel/S4_RESULTS.md` | `f2db5aa4ff67c2c1b036e2490f3a663fdd3b0cc56be4d19453ee6a6fc2301502` | S4 baseline record |
| `engine/kernel/b2/b2.wasm` | `53d4cd263c5bb97846b4bdca9cc344bc3f955a67502072425082b25b3f4956b1` | isolated Tier B2 (`15,451` B, `0` imports) |
| `engine/kernel/b2/85_barrington2.wat` | `1fd42bc38d63f53bc8a109e5cafe6e592faf4ba7b24bd3babea525438d1c87a7` | isolated Tier B2 WAT source |

## The question, in one piece

Under one stated encoding, which generators of BARRINGTON-2 (`U(k)`, `U_read(n, g)`, `K(g)`, `W(a)`, `W(x)`, `W(y)`, `W(c)`) are realized by the certified S0 to S4 kernel's own transitions, what coupling `g` is derived from the kernel's own read (S1R) or multi-particle tiers (S2), what exact extensions and coupling gaps are named where the kernel stops, and do the S0–S4 kernel, isolated Tier B2, and the QVM (`holon-qasm`, `holon::stabrank`) agree on the same encoded states and observables?

## One stated encoding and operator correspondence

### Encoding `E` (shared by S0–S4 kernel, B2, and QVM)

1. **Single-thing state `E_1` (S1 `60_walk3.wat` & `80_exact3.wat` <-> B2 <-> QVM):**
   A single-thing spinor `|psi> = (u, d)^T in C^2` at 32-grid momentum mode `m = (m_1, m_2, m_3) in {0..31}^3` (`k_a = 2 pi m_a / 32` per cell, `q_a = k_a / 2 = pi m_a / 32` per half-cell) is encoded on S1's periodic `64^3` half-cell lattice (`CELLS3`, sites `x = (x_1, x_2, x_3) in {0..63}^3`) as the momentum eigenstate:
   `E_1(m; |psi>)(x) = (1 / 64^{3/2}) exp(+i (q_1 x_1 + q_2 x_2 + q_3 x_3)) |psi>`.
   Because S1's frame `F_0 = S_1(1) S_2(1) S_3(2) S_2(1) S_1(1)` is translation-invariant and `S_a(n) psi(x) = P+_a psi(x - n e_a) + P-_a psi(x + n e_a)`, `F_0` acts diagonally in `m`:
   `(F_0 E_1(m; |psi>))(x) = E_1(m; U(m)|psi>)(x)`,
   where `U(m) = A(k_1) B(k_2) C(k_3) B(k_2) A(k_1)` is extracted directly from S1's 1-frame impulse response `psi_1(32 + dx, 32 + dy, 32 + dz) = F_0 |32, 32, 32; s>` (`dx, dy, dz in {-2..+2}`):
   `U(m) |s> = sum_{dx, dy, dz in -2..2} exp(-i (pi/32)(m_1 dx + m_2 dy + m_3 dz)) psi_1(32 + dx, 32 + dy, 32 + dz)`.
   - Column `|0>` (`u = (1, 0), d = (0, 0)`) is obtained from unmodified `kernel.wasm` via `w3_init(); w3_frame(1);` (zero memory writes). On S1's exact integer arm `80_exact3.wat` (`x3_init(); x3_step()`, `XC3` centered at `(16, 16, 16)`), `XC3[16+dx, 16+dy, 16+dz] = 16 * psi_1(32+dx, 32+dy, 32+dz)` in exact `i32`, so `U(m)|0>` is extracted in **exact `Z[zeta_{32}][1/2]` (`Cyc<32>`, `zeta_{32} = exp(i pi / 32)`) with zero floating-point rounding**.
   - Column `|1>` (`u = (0, 0), d = (1, 0)`) is obtained on unmodified `kernel.wasm` by calling `w3_init()`, overwriting the single centre site `CELLS3[32, 32, 32]` in exported `memory` to `(u_re = 0.0, u_im = 0.0, d_re = 1.0, d_im = 0.0)` (since `w3_init` hardcodes `|0>` and exports no `|1>` initializer), and calling `w3_frame(1)`.
   - **Staked 7-generator set `G_1` on the 32-grid:**
     - `a = U(8, 0, 0) = -i X`
     - `x = U(0, 0, 2) = e^{-i pi/8} T`
     - `xi = U(0, 0, 30) = e^{+i pi/8} T^dag`
     - `y = U(0, 4, 0) = H Z`
     - `c = U(0, 0, 24) = i Z`
     - `h_w = U(8, 0, 4) = -i H` (32-grid single-frame Hadamard, also used in BARRINGTON-3)
     - `u4 = U(0, 0, 4) = e^{-i pi/4} S`
   - On the QVM (`holon-qasm`), `|psi> = (u, d)^T` is the standard computational qubit `u|0> + d|1>`, compared on global-phase-invariant observables: Bloch vector `(<X>, <Y>, <Z>)` and computational probabilities `P(0), P(1)`.

2. **Single-thing density-matrix / read encoding `E_read` (S1R `a0_read1r.wat` <-> B2):**
   A single-thing qubit density matrix `rho(f) = (I + f_0 s_1 + f_1 s_2 + f_2 s_3) / 2` maps to S1R's 3-component real Bloch/flavour vector `f = (f_0, f_1, f_2)` in `FLAV1R` (`SPEC_S1R.md` §1–2). S1R applies `Read.read n_S1R e(T, t) f` with axis `n_S1R = (N0, 0, 1/2)` (`N0 = 0x3FEBB67AE8584CAA`, nearest `sqrt(3)/2`, so `n_S1R = R_y(pi/3) e_3` where `R_y(theta) = exp(-i (theta/2) s_2)`) and Cayley keep factor:
   `e(T, t) = (1 - h/2) / (1 + h/2)`, `h(T, t) = (2 / T)(1.5 - t / T)`, `T in {16, 32, 64, 128, 256, 512, 1024, 2048, 4096}`.
   By `CIRISHolon.Read.read_mixture` and Stinespring dilation `U_read(n_S1R, g) = exp(-i g (n_S1R . s_A) (x) s_{1,B}) = (R_y(pi/3) (x) I) U_read(e_3, g) (R_y(-pi/3) (x) I)`, tracing out bath `B` initialized in `|0><0|_B` gives `Read.read n_S1R (cos 2 g)`. Equating `cos(2 g) = (1 - tan^2 g)/(1 + tan^2 g)` to `e = (1 - h/2)/(1 + h/2)` derives the exact kernel read coupling with zero assumption:
   `g_S1R(T, t) = (1/2) arccos(e(T, t)) = arctan(sqrt(h(T, t) / 2))`.
   At beat `t = 0`: `h(T, 0) = 3 / T`, `e(T, 0) = (2 T - 3) / (2 T + 3)`, `g_S1R(T, 0) = arctan(sqrt(3 / (2 T)))`.
   **Empirical estimator `g_S1R_meas(T)` from unmodified `kernel.wasm`:** Run `r1_init(T, 15, 2); r1_frame(1)` (unread -> `f_unread(i)` for `i = 0..4095`) and `r1_init(T, 15, 0); r1_frame(1)` (read at `place = 15` -> `f_read(i)` for `i = 0..4095`). With transverse projection `f_perp = f - (n_S1R . f) n_S1R`, define:
   `e_meas(T) = (sum_{i=0}^{4095} f_read_perp(i) . f_unread_perp(i)) / (sum_{i=0}^{4095} ||f_unread_perp(i)||^2)`,
   `g_S1R_meas(T) = (1/2) arccos(e_meas(T))`.

3. **Two-thing and `NAND_d` encoding `E_2` (B2 <-> QVM, and S0–S4 audit):**
   - For 2-qubit operators (`K(pi/4), U_read(e_3, pi/4), W(a), W(c), W(c^-1), W(y), W(x)`), two spinors `(A, B)` sit in `(C^2) (x) (C^2)` with `Mx4` basis ordering `|00>, |01>, |10>, |11>` (`A` = MSB = QASM `q[0]`, `B` = LSB = QASM `q[1]`). Because `holon-qasm` builds `BTreeMap` keys as `c[n-1]...c[0]`, 2-qubit QASM circuits measure `measure q[0] -> c[1]; measure q[1] -> c[0];`, making every key `"ab"` match `|A=a, B=b>` directly without bit reversal.
   - For `NAND_d` (`n = 2^d + 1` qubits), `StateVecE` places target `B` at bit `0` (LSB) and controls `A_0 .. A_{2^d - 1}` at bits `1 .. 2^d`. QASM assigns `q[0] = B` and `q[i + 1] = A_i` with standard `measure q[k] -> c[k]`, making every `holon-qasm` key `c[2^d]...c[1]c[0]` match `StateVecE`'s index `idx = (w << 1) | b` directly.

### Generator-by-generator correspondence and named extensions

| B2 generator | S0–S4 kernel status under `E` | QVM (`holon-qasm`) realization | named extension / gap if not in S0–S4 |
|---|---|---|---|
| `U(k)` (`G_1` + all `32,768` modes) | **REALIZED by S1 (`60_walk3.wat`, `80_exact3.wat`)** as single-frame Fourier action `F_0 E_1(m; \|psi>) = E_1(m; U(m)\|psi>)` | Exact QASM: `a = -i X`, `c = i Z`, `y = H Z`, `h_w = -i H`, `u4 = e^{-i pi/4} S` (`Tableau`/`Statevector`); `x = e^{-i pi/8} T`, `xi = e^{+i pi/8} T^dag` (`Magic`/`Statevector`) | Sequential multi-mode composition `U(k_2) U(k_1)` (`k_2 != k_1`) requires **E-SHIFT** (on-site momentum shift `M(Delta k): psi(x) -> e^{i Delta k . x} psi(x)` + arbitrary spinor init / full-lattice sweep beyond `$w3_box` and `t3 <= 13`) |
| `U_read(n, g)` | **REDUCED CPTP CHANNEL REALIZED by S1R (`a0_read1r.wat`)** at `n_S1R = R_y(pi/3) e_3` and derived `g_S1R(T, t) = arctan(sqrt(h/2))` | At `g = pi/4`: `U_read(e_3, pi/4) = (I (x) y) K(pi/4) (I (x) y^dag)` (QASM time order applies `y^dag = Z H` first: `h q[1]; z q[1];` then `K(pi/4)` then `y = H Z`: `z q[1]; h q[1];`; `Tableau`/`Statevector`) | Unitary 2-spinor dilation requires **E-BATH** (retaining coherent bath qubit `B` coupled to S1's spinor, plus `R_y(-pi/3)` axis alignment from `n_S1R` to `e_3`). Single-beat `g = pi/4` requires **E-COUP** (`h = 2` vs S1R's `h_max = 3/16`, gap `Delta_g = 0.488269 rad`) |
| `K(g) = exp(-i g s_3 (x) s_3)` | **NOT REALIZED in S0–S4** (S0: 1D 1-walker; S1/S1P: 3D 1-walker; S1R: 1-qubit Bloch vector; S2: 36-state SU(2) colour chain, fixed `U = exp(-i W/8)`; S3: declared nuclear table; S4: classical MD; L1: one-loop integrand) | At `g = pi/4`: `K(pi/4) = e^{-i pi/4} (S (x) S) CZ` (`s q[0]; s q[1]; h q[1]; cx q[0],q[1]; h q[1];`, `Tableau`/`Statevector`) | Requires **E-BATH** (2-spinor tensor carrier + coherent read dilation conjugated by `y_B`) and either **E-COUP** (`g = pi/4`) or `m(g_S1R)` repeated contacts under **E-BATH + E-SHIFT** |
| `W(a) = C(-i X)` | **NOT REALIZED in S0–S4** | Exact, zero global phase: `(S^dag (x) I) CX` (`sdg q[0]; cx q[0],q[1];`, `Tableau`/`Statevector`) | Requires **E-SHIFT + E-BATH** (plus **E-COUP** for exact single-contact `g = pi/4`, or `m(g_S1R)` contacts within `B_1(g) = g/2`) |
| `W(c) = C(i Z)` | **NOT REALIZED in S0–S4** | Exact, zero global phase: `(S (x) I) CZ` (`s q[0]; h q[1]; cx q[0],q[1]; h q[1];`, `Tableau`/`Statevector`) | Same (`E-SHIFT + E-BATH`, plus `E-COUP` or `m(g_S1R)` contacts) |
| `W(c^-1) = C(-i Z)` | **NOT REALIZED in S0–S4** | Exact, zero global phase: `(S^dag (x) I) CZ` (`sdg q[0]; h q[1]; cx q[0],q[1]; h q[1];`, `Tableau`/`Statevector`, used in `NAND_1`/`NAND_2`) | Same (`E-SHIFT + E-BATH`, plus `E-COUP` or `m(g_S1R)` contacts) |
| `W(y) = C(H Z)` | **NOT REALIZED in S0–S4** | Exact, zero global phase, `2` T-gates: `(I (x) S H)(I (x) T) CX (I (x) T^dag) CX (I (x) H S^dag)` (`sdg q[1]; h q[1]; cx q[0],q[1]; tdg q[1]; cx q[0],q[1]; t q[1]; h q[1]; s q[1];`, `Magic` exact `Z[e^{i pi/4}]` + `Statevector`) | Same (`E-SHIFT + E-BATH`, plus `E-COUP` or `m(g_S1R)` contacts) |
| `W(x) = C(e^{-i pi/8} T)` | **NOT REALIZED in S0–S4** | **QVM CLIFFORD+T BOUNDARY:** `W(x) = diag(1, 1, e^{-i pi/8}, e^{+i pi/8})` lies in `Z[e^{i pi/8}][1/2]` (4th Clifford hierarchy), outside `holon-qasm`'s Clifford+T gate set `{X, Z, H, S, Sdg, T, Tdg, CX, CCX}` (`Z[e^{i pi/4}][1/2]`) | S0–S4: `E-SHIFT + E-BATH` (+ `E-COUP` / `m(g_S1R)`). QVM: requires adding `R_z(pi/8)` / `C(T)` outside `holon-qasm`'s exact Clifford+T ring |

## Hand predictions (before any run)

- **Line L1 (S1 <-> B2 <-> QVM on single-thing `U(k)`):**
  - S1 `80_exact3.wat` (`x3_init(); x3_step()`, exact `i32` divided by `16`) Fourier-summed in `Cyc<32>` matches `frame::<32>(32, m)|0>` on all `32,768/32,768` modes EXACT (`0` differing coefficients).
  - S1 `60_walk3.wat` (`w3_init(); w3_frame(1)` for `|0>`, and `|1>` loaded at `(32, 32, 32)`) matches `b2.wasm` / `barrington2_ref` `U(m)` on all `7` generators `G_1 = {a, x, xi, y, c, h_w, u4}` x `4` inputs `{|0>, |1>, |+>, |+i>}` (`28` pairs) to `<= tol_short = 1e-12`, and matches QVM (`holon-qasm`) Bloch vectors `(<X>, <Y>, <Z>)` and `P(0), P(1)` on all `28` pairs to `<= tol_short = 1e-12` (with exact `0` ring mismatch on `Magic` `Z[e^{i pi/4}]` amplitudes via `magic::Affine::amplitude` prior to `to_complex()`).
  - `holon::stabrank` exact stabilizer-ness test classifies `f|+>` as stabilizer (`true`) for `f in {a, y, c, h_w, u4}` and non-stabilizer (`false`) for `f in {x, xi}`.
- **Line L2 (S1R coupling derivation & channel correspondence):**
  - Across `T in {16, 128, 512, 4096}`, beat `t = 0`, S1R (`kernel.wasm` `r1_init(T, 15, 2)` unread vs `r1_init(T, 15, 0)` read) gives:
    - `T = 16`: `e = 29/35 = 0.828571`, `g_S1R = 0.297129 rad`, `C_max(K(g_S1R)) = 0.559883`, `m(g) = 3`.
    - `T = 128`: `e = 253/259 = 0.976834`, `g_S1R = 0.107835 rad`, `C_max(K(g_S1R)) = 0.213998`, `m(g) = 7`.
    - `T = 512`: `e = 1021/1027 = 0.994158`, `g_S1R = 0.054116 rad`, `C_max(K(g_S1R)) = 0.107936`, `m(g) = 15`.
    - `T = 4096`: `e = 8189/8195 = 0.999268`, `g_S1R = 0.019145 rad`, `C_max(K(g_S1R)) = 0.038258`, `m(g) = 41`.
  - Across all `4,096` modes per `T`, `max_i ||f_read(i) - Bloch(Tr_B[U_read(n_S1R, g_S1R(T)) (rho(f_unread(i)) (x) |0><0|_B) U_read^dag])||_2 <= tol_short = 1e-12`, and `|g_S1R_meas(T) - arctan(sqrt(3 / (2 T)))| <= tol_coup = 1e-11`.
  - Coupling gap (Kill K-COUP): `max_{T in {16..4096}, t in {0..T-1}} g_S1R(T, t) = 0.297129 rad < pi/4 - tol_coup`, single-beat gap `Delta_g = pi/4 - arctan(sqrt(3/32)) = 0.488269 rad`; `r1_init(2, 15, 0) == 0` (refused; even `T = 2` gives `h = 1.5 < 2`).
  - Under Extension E-BATH at the derived couplings `g_S1R(T)`: `C_max(K(g_S1R(T))) = sin(2 g_S1R(T)) > tol_Cmax = 1e-6` for all four `T`, and `max_{f in {a, x, y, c}} ||W_S(f) - C(f)||_2 <= B_1(g) = g_S1R(T) / 2` for all four `T`.
- **Line L3 (S0–S4 audit + B2 <-> QVM two-thing generators & `NAND_1`/`NAND_2`):**
  - S0–S4 audit confirms no S0–S4 tier carries `(C^2) (x) (C^2)` coupling two S1 spinors; names `{E-SHIFT, E-BATH, E-COUP}`.
  - B2 (`b2.wasm` + `barrington2_ref`) matches QVM (`holon-qasm`) on all `6` Clifford+T two-thing generators `{K(pi/4), U_read(e_3, pi/4), W(a), W(c), W(c^-1), W(y)}` across `6` probe inputs `{|00>, |01>, |10>, |11>, |++>, |+0>}` x `3` measurement bases `{Z, X, Y}` (`108` 4-outcome distributions, `<= tol_short = 1e-12`; exact `Tableau` for `{K(pi/4), U_read(e_3, pi/4), W(a), W(c), W(c^-1)}` and exact `Magic` `Z[e^{i pi/4}]` via `Affine::amplitude` for `W(y)`).
  - `holon::stabrank` accepts `K(pi/4)|++>`, `U_read(e_3, pi/4)|++>`, `U_read(e_3, pi/4)|+0>` (entangled), `W(a)|++>`, `W(c)|++>`, `W(c^-1)|++>` as exact stabilizer states (`true`) and rejects `W(y)|+0>` (`false`).
  - `holon_qasm::parse` refuses `crz(pi/4)` / `u1(pi/8)` (confirming `W(x)` sits outside `holon-qasm`'s exact Clifford+T ring `Z[e^{i pi/4}][1/2]`).
  - Static-tape `NAND_1` (`21` ops, `4` T-gates, `n = 3`) matches across B2, QVM `Magic` (exact `Z[e^{i pi/4}]` probabilities via `Affine::amplitude` and `run` `<= tol_short`), and QVM `Statevector` on all `4/4` basis inputs + `|+>|+>|0>` + post-`H^(x 2)` (`<= tol_short = 1e-12`).
  - Static-tape `NAND_2` (`93` ops, `n = 5`) matches across B2 (`b2.wasm` + `barrington2_ref`) and QVM `Statevector` on all `16/16` basis inputs + `|+>^(x 4)|0>` + post-`H^(x 4)` (`32` probabilities, `<= tol_nand2 = 1e-11`).

## Views and instrument

- **Kernel binaries (both UNMODIFIED, `0` imports):**
  - Certified S0–S4 kernel: `engine/kernel/kernel.wasm` (`sha256: fcb2b1be...`).
  - Isolated Tier B2: `engine/kernel/b2/b2.wasm` (`sha256: 53d4cd26...`).
- **Host differential harness:** `engine/kernel/gate_b2_bridge.mjs` (Node `.mjs`), verifying baseline SHA-256 hashes, driving unmodified `kernel.wasm` and `b2.wasm`, and comparing bit-for-bit / within derived bounds against the Rust referee and QVM pins.
- **Rust correspondence referee & QVM driver:** `engine/crates/holon-closure/src/b2_bridge_ref.rs` (zero runtime dependencies, std-only) and `engine/crates/holon-closure/examples/b2_bridge.rs` (dev-dependencies `holon` and `holon-qasm` only — zero change to `holon-closure`'s `[dependencies]`).
- **Correspondence document:** `conformance/omega/B2_BRIDGE_CORRESPONDENCE.md` (written alongside the Rust referee so the mathematical map and code stay 1-to-1).

## Derived tolerances

Exact checks (`Cyc<32>` / `Cyc<8>` in B2 & S1 `80_exact3.wat`, `Cyc` via `magic::Affine::amplitude` in `holon-qasm::magic`, `Gi`/`Cyc` in `holon::stabrank`, FNV-1a 64 digests, SHA-256 hashes) use **`0` tolerance**. All `f64` tolerances are derived from IEEE-754 unit roundoff `u = 2^-53 = 1.1102230246251565e-16`:
1. **`tol_short = 1e-12`:** S1 Fourier sum (`125` nonzero terms in `[-2..+2]^3` -> `125 * 16 * u = 2.22e-13`), 1- and 2-qubit Bloch/probability comparisons (`< 100` complex ops -> `< 2e-13`), and `NAND_1` (`21` ops on `8` amplitudes -> `< 2e-13`).
2. **`tol_nand2 = 1e-11`:** `NAND_2` (`93` ops on `32` amplitudes -> `93 * 32 * 8 * u = 2.64e-12 <= 1e-11`).
3. **`tol_coup = 1e-11`:** Inverting `g = (1/2) arccos(e)` at `T = 4096` (`e = 8189/8195`, `sin(2 g) = 0.038258`) has derivative `|dg/de| = 1 / (2 sin(2 g)) = 13.07`; with `4,096` mode projections (`sqrt(4096) * 16 * u * 13.07 = 1.49e-12`), `tol_coup = 1e-11` bounds the derived coupling error.
4. **`tol_Cmax = 1e-6`:** Inherited from `BARRINGTON2_STAKE.md` (`sqrt(tol_short) = 1e-6`).
5. **Contact-quantization bar `B_1(g) = g / 2`:** Inherited from `BARRINGTON2_STAKE.md` (`|m(g) g - pi/4| <= g/2` gives spectral-norm error `<= 2 sin(g/4) <= g/2`).

## Gates (B0 to B6)

All gates B0 to B6 must pass GREEN and all plants P-B0 to P-B6 and PL1 to PL3 must be CONVICTED before Lines L1 to L3 are read.

- **B0 (baseline & isolation integrity):** Exact SHA-256 match of all `25` frozen baseline files in the table above; confirm `85_barrington2.wat` is NOT present in `engine/kernel/src/`; confirm existing kernel gates pass GREEN on `kernel.wasm`: S1 (`gate3.mjs` 9/9), S1R (`gate1r.mjs` 6/6), S1P (`gate3p.mjs` Q1–Q4, Q6–Q7 per `S1P_RESULTS.md`), S2 (`gate2.mjs` 8/8), S3 (`gate3n.mjs` 7/7), S4 (`gate4.mjs` 8/8), and L1 (`gatel1.mjs`), noting that S0's `pins.json` is an uncommitted artifact pinned via `pins.sha256` (`S0_RESULTS.md`).
- **B1 (S1 `kernel.wasm` vs `Walk3` exact dyadic tie):** `w3_init(); w3_frame(1)` (`60_walk3.wat`) `125`-site `[-2..+2]^3` box matches `Walk3` bit for bit (`0` differing bits) AND equals `x3_init(); x3_step()` (`80_exact3.wat`) divided by `16` EXACT.
- **B2 (S1R `kernel.wasm` vs Rust S1R referee exact bit tie):** `r1_init(T, 15, 2); r1_frame(1)` and `r1_init(T, 15, 0); r1_frame(1)` across `T in {16, 128, 512, 4096}` match the Rust S1R referee's `FLAV1R` FNV-1a 64 digests with `0` differing bits.
- **B3 (B2 `b2.wasm` vs `barrington2_ref` exact bit tie):** All `19/19` exported FNV-1a 64 digests of `b2.wasm` match `barrington2_ref` with `0` differing bits.
- **B4 (QVM `holon-qasm` self-consistency & `holon::stabrank` exactness):** `Tableau` == `Statevector` (`<= tol_short`) on `{K(pi/4), U_read(e_3, pi/4), W(a), W(c), W(c^-1)}`; `Magic` == `Statevector` (`<= tol_short`, plus exact `Cyc` `Affine::amplitude` agreement) on `{x, W(y), NAND_1}`; `holon::stabrank` accepts `W(a)|++>`, `W(c)|++>`, `K(pi/4)|++>`, `U_read(e_3, pi/4)|+0>` and rejects `x|+>` and `W(y)|+0>`.
- **B5 (Fourier sign & unitarity calibration on S1 -> `U(k)`):** `U(m) U(m)^dag = I_2` exact in `Cyc<32>` for all `7` generators in `G_1`, and S1 impulse-response Fourier transform matches `U(0, 0, 0)|0> = |0>` and `U(8, 0, 0)|0> = -i|1>` EXACT.
- **B6 (S1R axis alignment & Kraus dilation sanity):** `|n_S1R . n_S1R - 1| <= 1e-15`, `||R_y(pi/3) s_3 R_y(-pi/3) - (n_S1R . s)||_max <= 1e-15`, and at `g = g_S1R(16, 0) = arctan(sqrt(3/32))`, `Tr_B[U_read(n_S1R, g)(rho (x) |0><0|) U_read^dag]` matches `Read.read n_S1R (cos 2g)` on `{|0>, |1>, |+>, |+i>}` to `<= tol_short`.

## Plants (P-B0 to P-B6, PL1 to PL3)

### Gate plants
- **P-B0 (corrupted `kernel.wasm` hash on B0):** Flip 1 bit in an in-memory copy of `kernel.wasm` and hash it -> SHA-256 mismatch. Must turn B0 RED. **FAILS** if B0 passes.
- **P-B1 (1-bit flip in S1 `CELLS3` box on B1):** Flip 1 LSB of `CELLS3[32, 32, 34].u_re` -> bit mismatch against `Walk3` and `XC3 / 16`. Must turn B1 RED. **FAILS** if B1 passes.
- **P-B2 (wrong read placement `place = 0` on B2):** Run `r1_init(16, 0, 0); r1_frame(1)` instead of `place = 15` -> `FLAV1R` digest differs from `place = 15` pin. Must turn B2 RED. **FAILS** if B2 passes.
- **P-B3 (1-bit flip in `b2.wasm` exported `W(a)` buffer on B3):** Flip 1 bit in `W(a)` digest buffer -> digest mismatch. Must turn B3 RED. **FAILS** if B3 passes.
- **P-B4 (active QVM mutations on B4):**
  1. `holon_qasm::Mutation::TableauCxPhase` on entangled-input `K(pi/4)` (`h q[0]; cx q[0],q[1];` followed by `K(pi/4)` and `h q[0]; h q[1];` X-basis readout, where `x[i][0] & z[i][1]` is active) AND `Mutation::TableauSPhase` on `K(pi/4)|++>` in X-basis;
  2. `holon_qasm::Mutation::MagicSCross` on the active 2-column Clifford+T circuit `h q[0]; h q[1]; cx q[0],q[1]; t q[0]; s q[1]; h q[1];` (where `a_set.len() == 2` at `s q[1]`) AND `Mutation::MagicGauss` on `W(y)|+0>` in X-basis;
  3. asserting `x|+>` is accepted as a stabilizer state by `holon::stabrank`.
  All five active faults must be detected and turn B4 RED. **FAILS** if any passes.
- **P-B5 (reversed Fourier sign `+i` on B5):** Sum S1 `psi_1` with `exp(+i q . dx)` instead of `exp(-i q . dx)` on `x = U(0, 0, 2)` -> produces `x^dag` instead of `x`, error `2 sin(pi/8) = 0.765367`. Must turn B5 RED. **FAILS** if B5 passes.
- **P-B6 (unrotated axis `n = e_3` on B6):** Replace `n_S1R` by `n = e_3` inside B6's own Kraus-vs-`Read.read n_S1R (cos 2g)` check at `g = g_S1R(16, 0)` -> on `|0>` (`f = (0, 0, 1)`), `U_read(e_3, g)` fixes `|0>` while `Read.read n_S1R (29/35)` moves it by `(1 - 29/35) * sqrt(3)/2 = 0.148461 > 0.01`. Must turn B6 RED. **FAILS** if B6 passes.

### Line plants
- **PL1 (wrong QVM gate `S` for `x = e^{-i pi/8} T` on L1):** Replace `t q[0]` by `s q[0]` in L1 QVM leg -> Bloch-vector error `2 sin(pi/8) = 0.765367` on `|+>` and `stabrank` flips `false -> true`. Must fire `L1-MISMATCH`. **FAILS** if L1 does not fire `L1-MISMATCH`.
- **PL2 (zero coupling `g = 0` on L2):** Substitute `g = 0` (`e = 1`) into `U_read(n_S1R, g)` -> fails S1R `T = 16` channel match (`max err > 0.01`) and gives `C_max(K(0)) = 0`. Must fire `L2-MISMATCH`. **FAILS** if L2 does not fire `L2-MISMATCH`.
- **PL3 (dropped `S` phase on QVM `W(c)` on L3):** Replace `s q[0]; CZ` by bare `CZ` in L3 QVM leg -> matches Z-basis computational inputs, FAILS on `|+0>` in X-basis (`(0.25, 0.25, 0.25, 0.25)` vs `(0.5, 0.5, 0, 0)`, max per-outcome error `0.25`, TVD `0.5`) and on `|++>` in Y-basis (`(0.25, 0.25, 0.25, 0.25)` vs `(0.5, 0, 0, 0.5)`, max per-outcome error `0.25`, TVD `0.5`). Must fire `L3-QVM-MISMATCH`. **FAILS** if L3 does not fire `L3-QVM-MISMATCH`.

## Kills

- **K-GATE:** Any gate B0–B6 is RED or any plant P-B0–P-B6 or PL1–PL3 is not CONVICTED -> `NOT READ`.
- **K-GEN (constructive kill, Line L3):** Any B2 generator with no realization in S0–S4 under encoding `E` MUST name the smallest explicit extension needed (`E-SHIFT`, `E-BATH`, `E-COUP`) rather than claiming S0–S4 realizes it.
- **K-COUP (constructive kill, Line L2):** Any coupling (`g = pi/4`) the S0–S4 kernel cannot reach in one beat MUST name the exact quantitative gap (`Delta_g = pi/4 - g_S1R(16, 0) = 0.488269 rad`) and verify refusal (`r1_init(2, 15, 0) == 0`).
- **K-THREEWAY:** Any disagreement beyond derived tolerances between S0–S4 kernel, isolated B2, and QVM on a shared encoded observable fires `L1-MISMATCH`, `L2-MISMATCH`, or `L3-QVM-MISMATCH`.

## Staked lines and branches

Within each line, branches are tested top-to-bottom; thresholds sit on cell edges, and **exactly one branch fires per line**.

### Line L1 — Single-thing frame `U(k)`: three-way S1 kernel vs B2 vs QVM

| branch | condition (first that applies) | what it says |
|---|---|---|
| **L1-THREEWAY-EXACT** | S1 `80_exact3.wat` `Cyc<32>` Fourier transform equals `frame::<32>(32, m)\|0>` on all `32,768/32,768` modes EXACT, S1 `60_walk3.wat` matches B2 and QVM (`holon-qasm`) on all `28/28` `(generator, input)` pairs to `<= tol_short` (with exact `0` ring mismatch on `Magic` `Affine::amplitude` in `Z[e^{i pi/4}]`), and `holon::stabrank` matches `5/5` stabilizer and `2/2` magic classifications (`E-SHIFT` named for sequential `k_2 != k_1`) | S1 natively realizes every single-thing 32-grid frame `U(k)` under Fourier encoding `E_1`, bit-verified across S1, B2, and QVM; sequential multi-mode composition names `E-SHIFT` |
| **L1-MISMATCH** | fails `L1-THREEWAY-EXACT` | S1, B2, and QVM disagree on single-thing `U(k)` |

### Line L2 — S1R derived coupling `g_S1R` and read channel correspondence

| branch | condition (first that applies) | what it says |
|---|---|---|
| **L2-DERIVED-AND-GAP** | across all `T in {16, 128, 512, 4096}`: `|g_S1R_meas(T) - arctan(sqrt(3 / (2 T)))| <= tol_coup`, all `4,096` modes match `Tr_B[U_read(n_S1R, g_S1R(T)) (rho (x) \|0><0\|) U_read^dag]` to `<= tol_short`, `g_max = max_{T,t} g_S1R(T, t) = g_S1R(16, 0) < pi/4 - tol_coup` with `r1_init(2, 15, 0) == 0` (`Delta_g = 0.488269 rad` gap named), AND under E-BATH `C_max(K(g_S1R(T))) > tol_Cmax` and `max_{f in {a, x, y, c}} \|\|W_S(f) - C(f)\|\|_2 <= g_S1R(T) / 2` for all four `T` | S1R derives `g_S1R(T, t) = arctan(sqrt(h/2))` directly from the kernel's read, matches the reduced Kraus channel of `U_read` across all `4,096` modes, names the exact single-beat gap `Delta_g = 0.488269 rad` to `pi/4` (K-COUP), and yields strictly entangling `K(g_S1R)` under E-BATH |
| **L2-DERIVED-REACHES-PI4** | channel match holds across all four `T` and S1R reaches `g = pi/4` inside its admitted domain (`|g_max - pi/4| <= tol_coup`) | S1R derives `g = pi/4` directly in one beat with zero gap |
| **L2-MISMATCH** | none of the above | S1R channel or coupling derivation fails |

### Line L3 — Two-thing generators (`K(g)`, `W(a)`, `W(c)`, `W(c^-1)`, `W(y)`, `W(x)`), `NAND_1`/`NAND_2`, and S0–S4 extension audit

| branch | condition (first that applies) | what it says |
|---|---|---|
| **L3-EXTENSION-NAMED-AND-QVM-MATCH** | S0–S4 carrier audit confirms no S0–S4 tier carries `(C^2) (x) (C^2)` coupling S1 spinors (naming `{E-SHIFT, E-BATH, E-COUP}`, Kill K-GEN); B2 matches QVM (`holon-qasm`) on all `6` Clifford+T two-thing generators `{K(pi/4), U_read(e_3, pi/4), W(a), W(c), W(c^-1), W(y)}` across all `108` probe distributions (`<= tol_short`, with exact `Cyc` `Affine::amplitude` match on `W(y)`), `holon::stabrank` matches `6/6` stabilizer (`K(pi/4)\|++>`, `U_read(e_3,pi/4)\|++>`, `U_read(e_3,pi/4)\|+0>`, `W(a)\|++>`, `W(c)\|++>`, `W(c^-1)\|++>`) + `1/1` non-stabilizer (`W(y)\|+0>`), `holon_qasm::parse` refuses `W(x)`'s `pi/8` rotation (ring boundary recorded), `NAND_1` matches across B2, QVM `Magic` (exact `Cyc` + `<= tol_short`), and QVM `Statevector` (`<= tol_short`), and `NAND_2` matches across B2 and QVM `Statevector` (`16/16` + superposition + post-`H^(x 4)`, `<= tol_nand2`) | S0–S4 requires explicit extension `{E-SHIFT, E-BATH, E-COUP}` for two-thing B2 generators, while B2's interaction algebra and `NAND` tapes agree bit-tight with the independent QVM (`holon-qasm` + `holon::stabrank`) |
| **L3-NATIVE-AND-QVM-MATCH** | S0–S4 natively realizes all of `K(g), W(a), W(c), W(c^-1), W(y), W(x)` without extension AND QVM matches as above | S0–S4 already realizes full B2 without extension |
| **L3-QVM-MISMATCH** | none of the above | B2 and QVM disagree on encoded two-thing generators or `NAND` tapes |

## Honesty about complexity

B2-BRIDGE is an architectural and algebraic correspondence campaign between three implementations of the walk's quantum gate algebra (the certified S0–S4 kernel, isolated Tier B2, and the QVM). It does not enlarge the complexity class beyond **BQP** (or **P** for the Clifford / single-particle sub-regimes) and does not bear on P against NP.

## Credit and prior art

Checked against `PRIOR_ART.md` (`M-SCREEN-SCOPE-UNSTATED`: scope is `PRIOR_ART.md`, `conformance/qasm/QASM_SUITE.md`, `conformance/rank/QVM_RANK1_RESULTS.md`, and `conformance/omega/BARRINGTON2_RESULTS.md`).
- **Aaronson and Gottesman (2004):** CHP stabilizer tableau simulator implemented in `holon-qasm` `Tableau` tier.
- **Dehaene and De Moor (2003); Van den Nest (2010):** Affine quadratic-phase stabilizer representation in `holon-qasm::magic` and `holon::stabrank`.
- **Giles and Selinger (2013):** Exact cyclotomic ring arithmetic over `Z[e^{i pi/4}][1/2]` (`PRIOR_ART.md` row C29).
- **Barrington (1989); Ablayev, Moore and Pollett (2002):** Single-qubit `NC1` branching programs behind `NAND_1`/`NAND_2` (`PRIOR_ART.md` row C13).
- **Nielsen and Chuang (2000), Kraus (1983), Stinespring (1955):** Phase-damping channel and reversible dilation `U_read` (`PRIOR_ART.md` rows C37, C38).
- **Cedzich, Joye, Werner and Werner (2025); Fillion-Gourdeau, MacLean and Laflamme (2017):** Palindromic 3D walk `F_0` (`PRIOR_ART.md` rows C1, C2).
- **Makhlin (2002); Kraus and Cirac (2001); Brylinski and Brylinski (2002):** Two-qubit invariants `(G_1, G_2)`, `C_max`, and two-qubit universality.
