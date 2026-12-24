# DRIVE-PROGRAM-1 stake: the drive as the hand that picks the walk's frames

Frozen 2026-12-09. The draft (`8cc59ec6`) was committed alone before any code; one blind review by a fresh agent
(`DRIVE_PROGRAM1_REVIEW.md`, `af391aed`: 4 MUST FIX, 8 SHOULD FIX, its checks off the staked points) was applied in one
pass, and this text is the frozen one. Asked by the research lead on 2026-12-09: "On Barrington, how does drive apply?
Can we now test drive in silicon without the bench setup? We should be able to."

witness: `CIRISHolon.StraightLine.step10_speed_limit_is_a_setting`
witness: `CIRISHolon.StraightLine.span_driven`
witness: `CIRISHolon.Drive.whole_hop_front`
witness: `CIRISHolon.Drive.front_le_reach`
witness: `CIRISHolon.Drive.onsite_front_zero`
witness: `CIRISHolon.Drive.m_tick_slab_perm`
witness: `CIRISHolon.Drive.m_tick_slab_bulk`
witness: `CIRISHolon.OffsetWalk.speed_bound`
witness: `CIRISHolon.StraightLine.cone_frames`
witness: `CIRISHolon.StraightLine.reach_onsite`

misfits: M-SPINE-UNREAD, M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-VACUOUS-SUCCESS, M-LEGS-SHARE-A-FOOT,
M-HOMOG, M-VOLUME-SCALE, M-PARITY-PROTECT, M-DEVICE-CLASS, M-RETRODICTION-AS-PREDICTION, M-SCREEN-SCOPE-UNSTATED,
M-INSTRUMENT-NOT-THE-STATEMENT, M-EMPTY-SECTOR (each answered in section 10).

## 0. The question, in one piece

Step 10 of the straight line: turn the walk further along one direction and its speed limit along that direction
grows, with momentum unchanged. The whole-hop drive is the cleanest such turn: every hop along an axis is `m` times as
long. BARRINGTON-1 showed that one two-component thing computes every formula of logarithmic depth (NC1) when
something outside it picks, frame by frame, which grid mode's frame is applied. It named that outside hand and left it
unbuilt.

This campaign asks whether the drive is that hand. A thing sits at one momentum mode `k`. The drive sets, each frame,
how long the hops are on each axis. The thing's momentum never changes. If the frame the thing then feels is the frame
of another mode, picked by the setting, then a schedule of settings is a program, and BARRINGTON-1's NAND trees run
with the drive's setting as the only input per frame. It is tested here on a kernel tier, in exact arithmetic, with no
bench hardware.

## 1. What the definitions and the spine already force

**The frame.** `engine/crates/holon-closure/src/frames_exact.rs` builds the frame at mode `t = (t1, t2, t3)` of the
32-grid as `U(t) = turn(0, t1) turn(1, t2) turn(2, 2 t3) turn(1, t2) turn(0, t1)`, with
`turn(a, j) = exp(-i (pi j / 32) s_a)`, where `s_0, s_1, s_2` are the Pauli matrices `sigma_x, sigma_y, sigma_z` (the
test `turns_build_the_frame_and_the_sines_square_with_the_cosines`). Each turn is one sub-step: a hop conditioned on the
spin along `s_a`, written in momentum. The turn on axes 0 and 1 is a hop of one half-cell (angle `k_a / 2`), the turn on
axis 2 a hop of one cell (angle `k_3`).

**The drive.** A drive setting is `m = (m1, m2, m3)`, whole numbers. Under it every hop on axis `a` is `m_a` times as
long: `m_a = 2, 3` are DRIFT-2's `D_2`, `D_3`; `m_a = 1` is the undriven walk; `m_a = 0` holds the hops on that axis;
`m_a = -1` runs them backward. In momentum a hop `m_a` times as long is the turn applied `m_a` times, since
`turn(a, j)` is `exp` of a fixed generator: `turn(a, j)^(m) = turn(a, m j)` for every whole `m` (with
`turn^(-1) = turn^dagger`). So the frame the thing at mode `k` feels under setting `m` is

`D(m; k) = turn(0, k1)^(m1) turn(1, k2)^(m2) turn(2, 2 k3)^(m3) turn(1, k2)^(m2) turn(0, k1)^(m1)`.

**D1 (the drive picks a mode; forced).** `D(m; k) = U(m1 k1 mod 32, m2 k2 mod 32, m3 k3 mod 32)` for every mode `k`
and every whole setting `m`.
*Proof.* `turn(a, j)^m = turn(a, m j)` makes `D(m; k)` the frame at the real mode `(m1 k1, m2 k2, m3 k3)`. The frame
has period 32 in each mode: shifting `t1` or `t2` by 32 negates both copies of that axis's turn, and the two signs
cancel; shifting `t3` by 32 turns `turn(2, 2 t3)` by `exp(-2 pi i s_2) = 1`. QED. This is DRIFT-2's A8
(`omega_lambda(k) = omega(S_a k)` for whole `lambda`) written for the frame operator and for all three axes at once.

D1 is forced by the definitions. **L1 is therefore a gate on the instrument (G4), not a read.** The Lean lemma is
owed: `CIRISHolon.Drive.driven_frame_scaled_mode`, stated over any group with three one-parameter families
`turn a : ℤ → G` that add angles (`turn a (i + j) = turn a i * turn a j`): the driven palindrome at `k` with setting
`m` equals the palindrome at `m * k`; with the period lemma `frame_period_32` for the sign argument above.

**D2 (momentum is unchanged; forced).** Every hop is a conditional shift and commutes with translation, so `D(m; k)`
acts on the mode-`k` spinor and leaves the label `k` where it is. The kick of X2's E-SHIFT
(`SPEC_B2X.md`, section "E-SHIFT") moves the label to `k + Delta k`; the drive moves nothing but the hop length.

**D3 (what a start mode can reach; forced by D1).** From mode `k` the drive reaches exactly the frames at the modes of
the lattice `Lambda(k) = g1 Z_32 x g2 Z_32 x g3 Z_32`, `g_a = gcd(k_a, 32)` (`gcd(0, 32) = 32`). The setting that
reaches a target mode `t` in `Lambda(k)` solves `m_a k_a = t_a (mod 32)` on each axis; its solutions form one class
modulo `P_a = 32 / g_a`, and the setting used is the representative in `(-P_a / 2, P_a / 2]`. Reach is stated by mode.
The map from modes to frames is not one to one: the 32,768 modes carry 7,232 distinct frames (BARRINGTON-1), with
`U(t1 + 16, t2, t3) = U(t1, -t2, 16 - t3)` and `U(t1, t2 + 16, t3) = U(t1, t2, 16 - t3)`, so a frame can also be reached
through another mode of its class; that count by matrix is reported (section 6), not staked. So:
- A thing at rest (`k = 0`) feels the identity under every setting: the drive cannot program it.
- From a start whose components are all odd, the drive reaches the frames of all 32,768 modes (7,232 distinct): the
  same set the kick reaches.
- From a start with `g = (8, 8, 8)` (the 4-grid's modes) it reaches the 4-grid's frames only. BARRINGTON-4 R1 read that
  they generate the quaternion group `Q_8` (order 8), which is solvable, so it holds no triple (BARRINGTON-1, P3's
  argument) and no NAND tree of BARRINGTON-1's form runs there.
- From a start with `g = (4, 4, 4)`, with one axis driven at a time, it reaches the axis-only 8-grid: the group of
  BARRINGTON-4 R1's `<a, y, u4>`, the binary octahedral group `2O` (order 48), solvable.
- From a start with `g = (4, 4, 4)` and every setting it reaches the full 8-grid, which BARRINGTON-1 found holds triples
  (its first: `(0,2,1), (3,1,1), (0,0,2)` in 8-grid modes) and BARRINGTON-4 R1 found dense in `SU(2)`.
- From `k* = (8, 4, 2)` it reaches BARRINGTON-1's staked frames with settings of size at most 4:

| frame | mode (BARRINGTON-1) | setting from `k* = (8,4,2)` |
|---|---|---|
| `1` | `(0,0,0)` | `(0,0,0)` |
| `a`, `a^-1` | `(8,0,0)`, `(24,0,0)` | `(1,0,0)`, `(-1,0,0)` |
| `x`, `x^-1` | `(0,0,2)`, `(0,0,30)` | `(0,0,1)`, `(0,0,-1)` |
| `y`, `y^-1` | `(0,4,0)`, `(0,28,0)` | `(0,1,0)`, `(0,-1,0)` |
| `c`, `c^-1` | `(0,0,24)`, `(0,0,8)` | `(0,0,-4)`, `(0,0,4)` |

The frames are the same; what the drive adds is the mechanism: the setting is the program's instruction, and the
thing's mode is fixed for the whole run. **Where the drive falls short of the kick** is D3 itself: a start with an even
component reaches only the frames of a sublattice of modes, and the start mode fixes what a program can compute. Over
`Q_8` and `2O` programs compute within `ACC^0[2]` and `ACC^0[6]` (BARRINGTON-4 R1; over a nilpotent group such as `Q_8`
an AND of `n` bits needs a program of exponential length, Barrington, Straubing and Therien 1990); over the dense set,
all of NC1.

**D4 (the front of a driven frame; forced by the spine).** A setting `m` moves the front `|m_a|` cells per frame along
axis `a`: the axis's hops in one frame total `|m_a|` cells (`whole_hop_front` for `m_a >= 0`; for `m_a < 0` the hop runs
backward, the two spin sectors exchange directions and the reach is `|m_a|`, as `m_tick_slab_bulk` states for every
whole `m` in the bulk; the turns on the other axes are on-site along `a`, `onsite_front_zero`), and reaches add
(`front_le_reach`). After a schedule `m(1), ..., m(T)` the reach along `a` is at most `sum_t |m_a(t)|` cells.
BARRINGTON-4 R6's bound for a function of `n` input cells in `D` dimensions, `T >= (n^(1/D) - 1)/2`, becomes in a region
driven at most `M = max_t max_a |m_a(t)|`:

`T >= (n^(1/D) - 1) / (2 M)`.

**D5 (a constant drive dilates the walk; forced by D1).** Under a constant setting `M` on axis 0 the walk along that
axis is the undriven walk on the lattice dilated by `M`: the amplitude at `M y` after `T` frames equals the undriven
amplitude at `y`, and the amplitude off `M Z` is exactly zero. A constant drive `M >= 2` therefore never connects two
cells whose distance is not a multiple of `M`. For `n` inputs it can read (spaced `M` apart) the frame count is
BARRINGTON-4 R6's unchanged, `T >= (n^(1/D) - 1)/2`, while the inputs span `M (n^(1/D) - 1) + 1` cells per axis. The
drive buys distance per frame, `M` cells, and not inputs per frame. A schedule that mixes `M` with `1` connects every
cell and is bounded by D4.

**D6 (the line walk's front is attained, in closed form; forced).** On the line walk of section 2 write
`W = turn(1, t2) turn(2, 2 t3) turn(1, t2) = cos(phi) cos(2 theta) - i cos(phi) sin(2 theta) s_1 - i sin(phi) s_2`, with
`theta = pi t2 / 32`, `phi = pi t3 / 16`. The only path to `+-2 M T` half-cells hops the same way at every sub-step, so
`G(+-2 M T) = (<+-| W |+->)^T P+-` with `<+-| W |+-> = cos(pi t3 / 16) cos(pi t2 / 16)` in the `s_0` basis. The front is
attained exactly when `t2` and `t3` are both outside `{8, 24}`; at the staked `(5, 3)` the factor is
`cos(3 pi / 16) cos(5 pi / 16)`, not zero. Attainment is therefore gated (G7), not read. What is read is the fill: which
cells within the cone the undriven walk reaches.

**The hypotheses the run constructs.** `m_tick_slab_bulk` holds for a site at least `|m| z + 2 z` from both walls of the
driven slab. Lines L2 and L3 construct that hypothesis by driving the whole periodic grid: the thing is a plane wave, the
region has no wall, and every site is in the bulk. The wall and its reflection are DRIFT-2's reads and are not read
here. `whole_hop_front` and `front_le_reach` take hop lists of whole numbers; line L4 constructs them with hops of
`M = 1, 2, 3, 4` half-cells per half-cell sub-step and on-site transverse turns.

## 2. Definitions

- **Ring and grid.** `Z[zeta]`, `zeta = exp(i pi / 32)`, `zeta^32 = -1`, entries over a power of two in lowest terms
  (`frames_exact::Mx<32>`); equality is equality of that form. Modes are `Z_32^3`.
- **Turn, frame, driven frame.** As section 1. `turn(a, j)^m` for `m < 0` is `(turn(a, j)^dagger)^|m|`; `m = 0` is the
  identity. The instrument builds `D(m; k)` by repeated multiplication of the turn, which is the sub-step's hop applied
  `|m_a|` times: the definition of a hop `m_a` times as long, and not the closed form `turn(a, m j)`. Within one run the
  tier builds each distinct setting's driven frame once, on its first use, and reuses it for every later instruction
  with the same setting (at most 9 distinct settings per program).
- **Program.** BARRINGTON-1's: leaf `i` picks `c` if bit `i` is 1 and `1` if not; AND of `P, Q` is
  `[y^-1 P y] [x y^-1 Q y x^-1] [y^-1 P^-1 y] [x y^-1 Q^-1 y x^-1]`; NOT of `P` is `a P c^-1 a^-1`; the complete NAND tree
  of depth `d` has `6 * 4^d - 5` instructions (`frames_exact::Parts::nand_tree`). Value: the product of the frames
  picked, first instruction leftmost.
- **Drive program.** The same list with each frame replaced by its setting from the start `k` (D3's representative). An
  instruction is a setting, or an input bit with two settings. The tier holds the thing's mode `k`, written once at the
  start; each driven frame is `D(setting; k)`, narrowed to `Z[zeta^4]` as BARRINGTON-1 evaluated its programs (a frame
  not in that ring traps). No other input reaches the tier per frame.
- **Line walk (L4).** Axis 0, positions `y` in half-cells, `y` in `[-72, 72]` (145 sites; the largest front, `2 M T` at
  `M = 4`, `T = 8`, is 64), a two-by-two matrix field `G(y)` (the two columns are the two start spinors), `G(0) = 1` and
  `G(y) = 0` elsewhere at `T = 0`. One frame: the hop of axis 0 by `M` half-cells,
  `G <- P+ G(y - M) + P- G(y + M)` with `P+- = (1 +- s_0)/2` (`s_0 = sigma_x`, axis 0's Pauli); then `turn(1, t2)`,
  `turn(2, 2 t3)`, `turn(1, t2)` on every site; then the hop again. `(t2, t3)` is the transverse mode, held fixed. `M = 1`
  is the undriven walk. The field carries one exponent, and after each sub-step it is reduced as a whole.
- **Front, hole, `T*(n)`.** The front after `T` frames is the largest `|y|` with `G(y) != 0`. A hole is a `y` with
  `|y| <= 2 M T` on the walk's own lattice (`y` a multiple of `2 M`) and `G(y) = 0`. `T*(n)` for `n` odd and spacing `s`
  cells is the least `T <= 8` with `G(2 s j) != 0` for every `j` in `[-(n - 1)/2, (n - 1)/2]`: the first frame at which
  the centre depends on all `n` inputs. If no `T <= 8` qualifies, `T*(n)` is "none".

## 3. The instrument

- **Tier DP1.** Hand-written WebAssembly text, `engine/kernel/dp1/86_drive_program1.wat`, built with `wasm-tools` to
  `engine/kernel/dp1/dp1.wasm`, zero imports, core `i32`/`i64` only (no SIMD, threads, bulk memory or reference types),
  checked `i64` arithmetic that traps on overflow. Isolated: nothing in `engine/kernel/src/` or `engine/kernel/kernel.wasm`
  changes. CPU only, by the research lead's brief for this campaign (2026-12-09: "Nothing on the GPU: this campaign is CPU
  only"), as BARRINGTON-2's exact tier `b2.wasm` was; nothing runs on the GPU.
- **Referee.** `engine/crates/holon-closure/examples/drive_program1.rs`, built on `frames_exact` (`turn`, `powu`,
  `dagger`, `frame`, `Parts`, `run`, `nand_tree_value`, `SplitMix64`), unchanged.
- **Harness.** `engine/kernel/gate_drive_program1.mjs` (Node): builds the tapes, runs the tier, compares FNV-1a 64
  digests with the referee's, prints every count. Up to 4 worker processes split inputs; each input's result is digested
  alone and the run digest is FNV-1a over the per-input digests in input order, so the split does not change it.
- **Digest of a matrix.** FNV-1a 64 over: the exponent `e` as `i32` little-endian, four zero bytes, then the four entries
  in row order, each as its `N` coefficients as `i64` little-endian (`N = 32`, or `N = 8` after narrowing to
  `Z[zeta^4]` for the programs). A field digest is the same over every site of `[-72, 72]` in order of `y`, zeros
  included, under the field's one exponent. A list digest is FNV-1a over the members' digests in order.
- **Machine.** Every build and run as
  `~/.local/bin/grace-sched run --owner holon --kind "DRIVE-PROGRAM-1 <step>" --peak <GB> --priority low --wait 86400 -- nice -n 19 <cmd>`,
  resubmitted on exit 75, at most 4 threads (at most 2 while the GPU lock is held by another job). Builds with
  `RUSTC_WRAPPER= CARGO_TARGET_DIR=<the brief's target directory> CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0`.

## 4. Gates

Each gate states its work count; a count short of it is RED. A red gate means no line is read.

- **G0 regime.** `dp1.wasm` has 0 imports and validates with SIMD, relaxed SIMD, bulk memory, threads and reference
  types off; `engine/kernel/src/` and `engine/kernel/kernel.wasm` are byte-identical to `origin/main` at the freeze
  (`git diff --quiet`). EXACT. RED if any import is present or either path differs.
  *Plant:* a copy of the tier with one added import `(import "env" "f" (func))`. G0 fails on it with imports = 1; the plant
  is convicted if G0 turns RED, and the plant fails if G0 stays GREEN.
- **G1 bits.** The tier's digests equal the referee's on 18 list digests: the 192 turns `turn(a, j)`, `a = 0, 1, 2`,
  `j = 0..63` (1); the closed form `U(t)` on all 32,768 modes (1); the driven frames `D(m; k)` on all 32,768 modes for
  each of the 16 settings of G4 (16). EXACT, 18 of 18. RED if any pair differs.
  *Plant:* a copy of the tier with the sine of `turn(1, j)` negated (`zeta^(j+48) - zeta^(-j+48)` read as
  `zeta^(-j+48) - zeta^(j+48)`). The carrier is nonzero in the sector of the turns `turn(1, j)` with `j` not in `{0, 32}`,
  62 of the 64 axis-1 turns, all in the turn digest. G1 fails if that digest differs; the plant is convicted if G1 turns
  RED and fails if G1 stays GREEN.
- **G2 unitarity.** In the tier, `X X^dagger = 1` exactly for every turn (192) and every closed-form frame (32,768). EXACT,
  32,960 of 32,960. RED on any failure.
  *Plant:* a copy with `turn(0, j)`'s off-diagonal entries set equal to its diagonal ones. The carrier is nonzero in every
  turn on axis 0, `j = 0` included (`[[2, 2], [2, 2]] / 2` is not unitary). Convicted if G2 turns RED; the plant fails if
  G2 stays GREEN.
- **G3 overflow.** No checked operation traps in any gate or line; the referee's `G3` panics do not fire. EXACT.
  *Plant:* a copy of the tier whose two-by-two reduction (division by the common power of two) is a no-op, run on G4's
  setting `(16, 16, 16)` at `k = (0, 0, 0)`. The carrier: the unreduced `turn(0, 0)` and `turn(1, 0)` are
  `[[2, 0], [0, 2]] / 2`, the 64 factors on axes 0 and 1 double the coefficients each time (the axis-2 turns are `zeta`
  powers with exponent 0 and do not), and the product passes `2^63` at the 63rd multiplication; the sector is that run.
  Convicted if the tier traps; the plant fails if the run completes.
- **G4 the drive picks a mode (L1).** `D(m; k) = U(m1 k1, m2 k2, m3 k3 mod 32)` on all 32,768 modes `k` for each setting
  `m` in `S = {(0,0,0), (1,1,1), (-1,-1,-1), (2,1,1), (1,2,1), (1,1,2), (2,2,2), (3,3,3), (4,4,4), (-4,-4,-4), (1,0,0),
  (0,1,0), (0,0,1), (2,-3,5), (5,7,-3), (16,16,16)}`, in the tier and in the referee: 524,288 equalities on each side,
  EXACT. RED on any inequality.
  *Plant:* a copy of the tier whose driven axis-2 turn uses `turn(2, k3)` in place of `turn(2, 2 k3)` (the full-cell hop
  taken as a half-cell hop). The carrier is nonzero in the sector `m3 k3 != 0 (mod 64)`, which every setting of `S` with
  `m3 != 0` meets at `k3 = 1`. G4 fails on it; convicted if G4 turns RED, and the plant fails if G4 stays GREEN.
- **G5 the drive program is BARRINGTON-1's program.** (a) The tape for depth `d` has `6 * 4^d - 5` instructions for
  `d = 0..5`. (b) Each setting on the tape solves `m_a k_a = t_a (mod 32)` for its frame's BARRINGTON-1 mode and is the
  representative in `(-P_a / 2, P_a / 2]`, on every start of L2; the largest setting is 4 at `k*`, 8 at `(1,1,1)`, 5 at
  `(24,12,6)` and 4 at `(8,28,30)`. (c) In the referee, at `k*`, the drive program's value equals `frames_exact::run` on
  BARRINGTON-1's frame table for every input at `d = 1` and `d = 2` (4 + 16 inputs). EXACT. RED on any failure.
  *Plant:* the harness writes the setting of `c` as `(0, 0, -3)` (mode `(0, 0, 26)`). The carrier is nonzero in the sector
  of inputs with a leaf bit set, 3 of the 4 inputs at `d = 1`. G5 fails on it; convicted if G5 turns RED, and the plant
  fails if G5 stays GREEN.
- **G6 the line walk is unitary.** For `M = 1, 2, 3, 4`, transverse mode `(5, 3)` and `T = 1..8`, the field's squared norm
  `sum_y sum_entries |G|^2` equals 2 exactly in `Z[zeta]` (32 fields). EXACT. RED on any other value.
  *Plant:* a copy whose left hop uses `P+` in place of `P-`. The carrier is nonzero in the sector of fields with an
  `s_0 = -1` component, which both start columns have. G6 fails on it; convicted if G6 turns RED, and the plant fails if
  G6 stays GREEN.
- **G7 front, attainment and dilation (D4, D5, D6).** For `M = 1..4`, `(t2, t3) = (5, 3)`, `T = 1..8`: `G(y) = 0` for every
  `|y| > 2 M T` half-cells; `G(+-2 M T) != 0`; `G(y) = 0` for every `y` not a multiple of `2 M`; and `G_M(M y) = G_1(y)`
  coefficient for coefficient, exponent for exponent, at every `y`. In the tier and the referee: 32 fields, EXACT. RED
  on any failure.
  *Plant (a):* a copy whose second hop of each frame moves `M + 1` half-cells; the carrier is nonzero in the sector of
  the right-moving `s_0 = +1` component at the front, which the start columns have. *Plant (b):* a copy that drives the
  transverse turns too (`turn(1, M t2)`, `turn(2, 2 M t3)`); the carrier is nonzero in the sector `M t2 != t2 (mod 64)`,
  which `M = 2` at `t2 = 5` is in. G7 fails on each; each is convicted if G7 turns RED and fails if G7 stays GREEN.
- **G8 the line walk is the frame.** For every transverse mode `(t2, t3)` (1,024) and every `t1 = 0..31`, after one
  undriven frame `sum_y G(y) zeta^(-t1 y) = U(t1, t2, t3)` (`frames_exact::frame`), in the tier and the referee: 32,768
  equalities, EXACT. RED on any inequality.
  *Plant:* a copy whose projectors are `(1 +- s_1)/2` (axis 1's Pauli in place of axis 0's). The carrier is nonzero in the
  sector `t1 != 0`, where the plant's hop is `exp(-i pi t1/32 s_1)` and the frame's is `exp(-i pi t1/32 s_0)`. G8 fails on
  it; convicted if G8 turns RED, and the plant fails if G8 stays GREEN.

## 5. Lines

In each line the branches are tested in the order written; the first that applies fires, and exactly one fires. Every
line compares the tier's digests with the referee's; a difference fires that line's INSTRUMENT branch, and no read of
that line is taken.

### L1, the identity

Forced by D1 and read as G4; its tier-against-referee comparison is G1. **L1-OFF**: G4 or G1 red; the first mode and
setting where it fails are recorded and no other line is read. **L1-GATE**: G4 and G1 green.

### L2, the program

**L2a, the NAND trees with the drive as the only input.** One thing at start `k`; the tape is the drive program; the
value is the product of the driven frames.
- Staked runs: `k* = (8, 4, 2)` at `d = 1, 2, 3, 4` on every input (4, 16, 256, 65,536) and at `d = 5` on 4,098 inputs
  (all zero, all one, and the first 4,096 outputs of SplitMix64 with increment `0x9E3779B97F4A7C15` and initial state
  `0x4241525231`, low 32 bits of each: BARRINGTON-1's generator and seed); and `k = (1, 1, 1)`, `(24, 12, 6)`,
  `(8, 28, 30)` at `d = 1, 2, 3` on every input.
- Work count: at `k*`, `76 + 1,456 + 97,024 + 100,335,616 + 25,157,622 = 125,591,794` driven frames; at the other three
  starts `3 x 98,556 = 295,668`; in all 125,887,462 driven frames.
- After each run the harness reads back the tier's mode and its count of driven frames applied.
- **L2-INSTRUMENT**: a run digest differs from the referee's. **L2-OFF**: the digests agree, and some value is not `c`
  where the formula is true or not `1` where it is false, or a read-back mode differs from its start, or a frame count
  differs from `6 * 4^d - 5` per input; the first failure is printed. **L2-RUNS**: every value is exactly `c` or `1` as the
  formula says, in `6 * 4^d - 5` driven frames per input (125,887,462 in all), the mode unchanged after every run.

**L2b, what each start reaches (D3).** For each class, the reachable frames are built as driven frames and the group
they generate is closed by breadth-first search over products, capped at 128 elements. The trace tested is the full
trace `m_00 + m_11` in lowest terms (not the half trace).
- Q: start `(8, 8, 8)`, every setting in `(-2, 2]^3`: (1) order 8, (2) largest element order 4.
- O: start `(4, 4, 4)`, settings with at most one nonzero component, each in `(-4, 4]`: (3) order 48, (4) largest element
  order 8.
- Dense: start `(4, 4, 4)`, every setting in `(-4, 4]^3`: (5) the closure passes 128 elements; (6) at least one reachable
  frame has a full trace outside `Z[zeta]` (exponent above 0 in lowest terms; `Z[zeta]` is the whole ring of integers of
  its field, so that frame has infinite order); (7) BARRINGTON-1's 8-grid triple, as driven frames
  `a = D((0,2,1); (4,4,4))`, `x = D((3,1,1); (4,4,4))`, `y = D((0,0,2); (4,4,4))`, is a triple: `c = a b a^-1 b^-1` with
  `b = x a x^-1` satisfies `c = y a y^-1` and `c != +-1`.
- **L2B-INSTRUMENT**: digests differ. **L2B-OFF**: any of the seven numbered conditions fails; printed.
  **L2B-AS-DERIVED**: all seven hold.

### L3, the drive against the kick

The 15 frames X2 reaches by E-SHIFT's kick (`SPEC_B2X.md`, section 8: `id, a, ai, x, xi, y, yi, c, ci, vy, vyi, vx, vxi,
u28, u4` at their modes) are `frames_exact::frame` at those modes; X2's gate XG2 (branch `kernel/b2x`, `B2X_RESULTS.md`)
read X2's frame symbol equal to `frames_exact::frame` on all 32,768 modes, 0 differing coefficients.
- (a) From every start in the class `U8 = {k : 16 does not divide k1, 4 does not divide k2, k3 odd}` (11,520 starts),
  each of the 15 frames is reached by the drive with D3's setting, the mode unchanged: 172,800 driven frames, each
  equal to `frames_exact::frame` at the X2 mode. EXACT.
- (b) By mode: on all 32,768 starts, the number of the 15 X2 modes in `Lambda(k)`, found by searching the 32 settings of
  each axis for one with `m_a k_a = t_a (mod 32)`, equals D3's count; it is 15 exactly on the 11,520 starts of `U8`.
  EXACT, arithmetic.
- (c) From `(1, 1, 1)`, the settings `m` in `(-16, 16]^3` give the frames of all 32,768 modes:
  `D(m; (1,1,1)) = U(m mod 32)`, 32,768 equalities. EXACT.
- **L3-INSTRUMENT**: digests differ. **L3-DIFFERS**: the digests agree and (a), (b) or (c) fails; the first failure is
  printed. **L3-SAME**: all three hold: with the mode unchanged, the drive gives the kick's frames exactly, from every
  start in `U8`, and by mode from no start outside it.

### L4, the cone

On the line walk of section 2, `M = 1, 2, 3, 4`, `T = 1..8`, staked transverse mode `(t2, t3) = (5, 3)`. The front, its
attainment and the dilation are gated (G7); by the dilation `M = 2, 3, 4` are copies of `M = 1`, so the read is the fill
of the undriven cone.
- **L4-INSTRUMENT**: a field digest differs from the referee's.
- **L4-HOLES**: the undriven cone (`M = 1`) has a hole at some `T <= 8`; every hole and `T*(n)` for `n = 3, 5, ..., 17`
  at spacing 1 are printed.
- **L4-FILLED**: the undriven cone has no hole at any `T <= 8`. Then by G7's dilation `T*(n) = (n - 1)/2` for
  `n = 3, 5, ..., 17` at spacing `M` for every `M`, and `T*(n)` is "none" at spacing 1 for every `M >= 2`; the run prints
  both tables.

## 6. Reported, not staked

- The number of distinct driven frames in each class of L2b.
- Reach by matrix: for each of the 216 gcd profiles of a start, how many of the 15 X2 frames equal the frame of some mode
  in `Lambda(k)` (from the table of the 32,768 frames); and the number of starts that reach all 15 by matrix, against
  the 11,520 by mode.
- Whether BARRINGTON-1's 8-grid triple also satisfies `a c a^-1 = c^-1`, the condition its NOT gate uses; and if it does,
  the NAND trees at `d = 1, 2, 3` from start `(4, 4, 4)` on every input.
- The cone census at `M = 1`, `T <= 8`, over all 1,024 transverse modes: the modes that are short (D6: `t2` or `t3` in
  `{8, 24}`, 124 modes, forced), and among the other 900 the count with no hole. The transverse mode `(0, 0)` has `W = 1`:
  its frame is two pure hops, its field after `T` frames is `P+` at `T` cells and `P-` at `-T` cells, and every interior
  cell is a hole (forced); it is printed beside the staked mode.
- The three-dimensional point source along axis 0: the exact sum over all 1,024 transverse modes of `G(y)` at each `T`,
  and its holes. (The union of the transverse cones does not decide it: amplitudes of different modes can cancel.)
- Wall-clock times and the largest coefficient seen.

## 7. What silicon can and cannot show

The kernel run reads what the walk's rules give when driven: which frame a driven thing feels, the program that a
schedule of settings computes, and where the driven walk's amplitude can be. Whether a physical wave follows the turned
walk is the bench's question (campaign 110's switched line) and is not read here. The chip medium of campaign 133 is a
later line, not this campaign's: it would run a schedule of drive settings on the lockstep walk medium on the GPU and read
the program's output there, bit for bit with its twin.

## 8. What was already seen

This campaign is not blind. Seen before the draft: D1, D3, D4, D5 and D6 follow from the definitions; BARRINGTON-1's
programs, triple, 8-grid triple and its count of 7,232 distinct frames; BARRINGTON-4 R1's groups `Q_8` (order 8) and `2O`
(order 48) and its dense test on `U(4, 4, 4)`; R6's bound; DRIFT-2's A8 and its whole-hop fronts `2` and `3`; X2's XG2.
The review's off-point numbers (`DRIVE_PROGRAM1_REVIEW.md`: transverse modes `(3,7), (1,1), (7,5), (2,6)` filled,
`(8,0), (0,8)` short, `(0,0)` and `(16,16)` holes at every interior cell) were seen before the freeze. Nothing was run
on this instrument for this stake. What the run adds is the instrument: the programs and the frames read through the
drive on a kernel tier, bit for bit with a referee, with the setting as the only per-frame input. The fill of the cone at
`(5, 3)`, the census and the NOT condition on the 8-grid triple are not derived.

## 9. Credits

Barrington, J. Comput. Syst. Sci. 38, 150 (1989), the theorem the programs use; Ablayev, Moore and Pollett,
arXiv:quant-ph/0201139, its one-qubit form; Barrington and Therien (1988) for the solvable classes; Barrington, Straubing
and Therien (1990) for programs over nilpotent groups. The walk's frame and its speed bound are Cedzich, Joye, Werner and
Werner (arXiv:2408.02108) with the palindromic order of Fillion-Gourdeau, MacLean and Laflamme (Phys. Rev. A 95, 042343,
2017), as `OffsetWalk.lean` credits. The light-cone placement is Bravyi, Gosset and Konig (Science 362, 308, 2018),
`PRIOR_ART.md` C46. D5 is the scaling property of the Fourier transform: a walk whose hops are all `M` times as long is
the same walk on a lattice `M` times as coarse. `PRIOR_ART.md` rows C12, C13 and C44 to C47 and the drive rows of its
section "Written on 2026-12-04" were read for this stake; a search of the quantum-walk literature for walks whose step
length is set per step as a control is owed before any claim of novelty, and none is made.

## 10. Misfits answered

- M-SPINE-UNREAD: section 1 reads step 10 and `Drive.lean` first; D1, D2, D4, D5 and D6 are forced and are gates, not
  reads.
- M-PLANT-OBS, M-PLANT-SECTOR: every plant names its carrier and the sector it is nonzero in, on this instrument.
- M-CONTROL-CANNOT-FAIL: every gate and plant states the outcome that counts as it failing.
- M-VACUOUS-SUCCESS: every gate and line states its work count; a short count is RED.
- M-LEGS-SHARE-A-FOOT: the tier and the referee implement one definition twice; they are one leg for the mathematics and
  two for the code. G4's two sides are independent where it matters: repeated multiplication of the turn against the
  closed form at the scaled mode. G8 ties the line walk to the frame through a Fourier sum, an independent route.
- M-HOMOG: the drive is applied on the whole periodic grid; nothing local to a region is read.
- M-VOLUME-SCALE: the 32-grid is BARRINGTON-1's and X2's lattice; no read depends on a lattice size, and L4's line
  (`[-72, 72]` half-cells) is wider than its largest front (64) at every `T`.
- M-PARITY-PROTECT: the transverse mode `(0, 0)` has holes at every interior cell, a derived constant, reported and not
  staked; the staked mode `(5, 3)` mixes the spin (`W` has a nonzero `s_1` and `s_2` part).
- M-DEVICE-CLASS: CPU only; nothing here composes with a GPU artifact.
- M-RETRODICTION-AS-PREDICTION: section 8 lists what was seen; no seen number is counted as predicted.
- M-SCREEN-SCOPE-UNSTATED: section 9 states what was searched.
- M-INSTRUMENT-NOT-THE-STATEMENT: the instrument builds the driven frame as the hop repeated, the object D1 names, and the
  line walk with axis 0's own Pauli, tied to the frame by G8.
- M-EMPTY-SECTOR: an exact zero in L4 is read as a hole of the cone and printed, never fed to a rule.

## 11. Owed, each a run

The Lean lemma `CIRISHolon.Drive.driven_frame_scaled_mode` with `frame_period_32` (D1). The two-thing line: X2 with a
drive call in place of E-SHIFT, reading BARRINGTON-2's controlled frames `W(a), W(x), W(y), W(c)` with each side's mode
fixed. The chip line of section 7.
