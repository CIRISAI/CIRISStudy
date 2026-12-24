# DRIFT-1 stake: under a drive along one direction, does a held pattern's speed change, by how much, and what keeps the books?

FROZEN 2026-12-04 after one review round (`drift1_prefreeze/REVIEW_V2.md`, 11 blockers and 9 fixables applied). Committed alone before any code for it exists and before any number below is computed at the staked point. Follows `HELD_READS1_RESULTS.md`, `PERIOD_SPEEDS1_RESULTS.md`, `HELD_CHARGE1_RESULTS.md`. V3 applies the research lead's rulings 1 to 4 and `REVIEW_V2.md` (11 blockers, 9 fixables, all applied). The author read the records and the code and ran nothing. Every number below is quoted from them or is arithmetic shown in place.

**Scope.** This is a model computation on the engine's walk. It says nothing about any sample of material. No drive in it is claimed to be makeable on a bench.

**How the stake is built.** Part A states theorems of the walk and proves them. Each is gated numerically before any read and none is predicted. Part B is the exact table, recorded whatever the branches say. Part C holds the numbered predictions, the ones the definitions do not decide.

## What the drive is (read this first)

The drive multiplies every turn angle of one axis by `1 + lambda`. In the walk the turn angle of axis `a` is proportional to `k_a`. So the drive replaces `k_a` by `(1 + lambda) k_a` and changes nothing else (T1). A steady uniform drive is **the walk run faster along one direction**. The speed limit on the driven axis becomes `1 + lambda` cells per frame, and the other two axes keep `1` (C3c). Every steady-drive drift in this stake is that rescale read on a pattern. It has two parts: `lambda v_a`, the rescale itself, and `lambda k_a d_a v`, the pattern meeting a different velocity at the same momentum. It is not a force, no momentum moves, and nothing is pushed.

**Which `k_a` is scaled.** A turn angle `(1 + lambda) alpha k_a` depends on the number `k_a`, and `k_a` and `k_a + 2 pi` are the same lattice mode. The drive is defined on the symmetric zone: every momentum component is taken in `(-pi, pi]`. For the 108 held patterns `k_a = pi j_a / 4` with `j_a` in `{-3, ..., 4}`. A component at `j_a = 4` sits on the zone edge (`k_a = pi`), where the response has no single value: the two lifts `+pi` and `-pi` give different drives. Those patterns are read under both lifts and decide no branch.

**What it is in real space.** A turn by `(1 + lambda) alpha k_a` is a hop along axis `a` by `beta = (1 + lambda) alpha` cells. That is not a whole number of cells, so it is not a nearest-cell operation. With the symmetric lift it is the band-limited fractional shift. Its weight on the cell `n` away from the target is, on an infinite row,
`w_n(beta) = sin(pi (beta - n)) / (pi (beta - n))`,
and on a row of `L` cells
`w_n = (1/L) e^{i pi x/L} sin(pi x) / sin(pi x / L)`, `x = beta - n`.
Both sum in square to 1 exactly. For `beta` a whole number `w_n = delta_{n,beta}`. Otherwise every cell of the row is reached, with amplitude `|w_n| = |sin(pi beta)| / (pi |beta - n|)` at distances small against `L`: the amplitude falls as `1/|n|` and the weight (probability) as `1/n^2`. The weight beyond `m` cells from the target is `2 sin^2(pi beta) / (pi^2 m)` on both sides together. This is why the speed limit moves. The driven step is not a one-cell step. A smooth packet moves by exactly `beta` cells per hop, so the limit on group velocity is `1 + lambda`. The signalling front is not bounded by a cell count: every cell of the row has nonzero weight. The state machine of `formal/tla/Frame.tla` (nothing moves more than one cell per frame) does not hold for the driven walk. It holds for `lambda = 0`.
In the walker the driven sub-step is built as the undriven whole-half-cell hop followed by a small extra turn `rot(a, lambda z k_a / 2)` about the same axis (rotations about one axis add their angles, so the product is the driven turn). The extra turn is a fractional hop of `beta' = lambda z / 2` cells, `z` the sub-step's size. At `lambda = 0.05` and `z = 2` its weights are `w_0 = sin(pi 0.05)/(pi 0.05) = 0.9959`, then `|w_n| = 0.1564/(pi |0.05 - n|)` (`0.0498` at `n = 1`, `0.0249` at `n = 2`, falling as `0.05/|n|`). A packet whose momentum stays away from the zone edge sees a smooth multiplier and no tail of its own; the tail belongs to components at the edge.

The flavour drive of HELD-CHARGE-1 is a different object. It turns the flavour vector, moves the charge shares by `+z, -2z, +z`, and moves no velocity (C-F). The two drives share the axis labels and the sub-step schedule and nothing else.

## 1. The question

The 108 held patterns of the diagonal read move at 0.27 to 0.62 of light's speed. None is at rest. The research lead wants values before any bench design:

1. Under a drive along one direction, how much does each pattern's velocity change, first and second order in the strength?
2. Over a drive that swings and returns, does a pattern move on net, and how far per cycle?
3. What is conserved, and where does the energy go?
4. Does a packet of patterns walked on the lattice show the same numbers a reader can believe?

"Weight" in the lead's question is the pattern's centre of weight, its position. The drift is the motion of that centre.

## 2. Definitions

**The walk.** `frame(o, k) = A B C B A` with `A = rot(o0, k[o0]/2)`, `B = rot(o1, k[o1]/2)`, `C = rot(o2, k[o2])` (`held_reads::frame`). Beat P is `q_P(k) = F[2,0,1] F[1,2,0] F[0,1,2]` (`held_reads::beat(true, k)`), three frames, fifteen sub-steps. `omega(k) = arccos Re q_P(k)`, in radians per beat, in `[0, pi]` (the code's `atan2(|v|, u_0)` on a unit quaternion, `held_reads::phase`). The velocity is `v(k) = grad omega / 3`, in cells per frame, light `= 1` (`held_reads::group_velocity_beat`, the central difference of step `1e-6` that `period_speeds1.rs` uses with `div = 3`).

**The band and the sign.** At each held `k` the beat has two eigenvectors, with group velocities `+v(k)` and `-v(k)`. `u_+(k)` is the one whose group velocity is `+v(k)`, that is the one for which an undriven packet's centre moves by `+3 N v(k)` cells in `N` beats in the walker (the sign convention is fixed operationally by G-PKT0, which compares the walker's centre with `+3 N v`). The `-` pattern is the sign mirror (`v, c1, D -> -v, -c1, -D`) and is not read.

**Carrier.** The 108 held patterns of the diagonal read `(1,1,1)/sqrt3` on the 32-lattice (`survey_free`, `FREE_BAR = 1e-9`): 54 of beat period 3 and 54 of period 6; 36 held at one place, 60 at two, 12 at three; 36 cyclic 3-orbits under `sigma(k1,k2,k3) = (k3,k1,k2)`. The 16-lattice is the cross-check: the same 108 momenta. Each pattern carries `k` in the symmetric zone, `v(k)`, its place set and its charge `C_k = sum_i w_i x_k(p_i)`, `x_k(p) = cum_k(p)/Phi_k` (HELD-CHARGE-1, theorem; `w_i = 1/r`). The charge and the undriven speeds are functions of `k` mod `2 pi`. The driven quantities are functions of the symmetric lift of `k`, and `sigma` commutes with the lift. **Edge patterns** are those with some `j_a = 4`; **edge pairs** are the (pattern, axis `a`) with `j_a = 4`; **edge orbits** are the orbits with a member that has any component at `+-pi`. G-A prints these lists before any read.

**The drive, on axis `a`, strength `lambda`.** Every turn angle of axis `a` is multiplied by `1 + lambda`: `k_a -> (1 + lambda) k_a` in every factor of `q_P`, with `k_a` the symmetric lift. Write `S_a(lambda) = I + lambda e_a e_a^T`. The drives:

- **(H) steady.** `lambda_t = eps` on every beat.
- **(S) swing.** `lambda_t = eps c_t`, `c_t = cos(2 pi m t/T + phi)`, `T` beats, `m = 4` cycles (the code's `dial_sched` form), `phi = 0`. One cycle is `N_c = T/m` beats. Ladder `N_c = 64, 128, 256` (`T = 256, 512, 1024`).
- **(R) ratchet.** `c_t = (2/3)(cos th_t + (1/2) cos(2 th_t + psi))`, `th_t = 2 pi m t/T`, `psi = pi/4`. The swing plus one second harmonic with a phase. It is the simplest profile the schedule allows that is not symmetric under reversal: `c(-th) = (2/3)(cos th + (1/2) cos(2 th - psi))` equals `c(th + s)` for no shift `s` unless `psi` is a multiple of `pi`. The factor `2/3` keeps `|c| <= 1`. The time reverse is the same formula with `psi -> -psi`. Moments: `<c> = 0`, `<c^2> = 5/18`, `<c^3> = sqrt2/18`.
- Strengths `eps in {0.0125, 0.025, 0.05}`, both signs where a gate needs them, axes `a in {1, 2, 3}`.

**Two displacements.** For one whole cycle the pattern's centre moves by `D_tot`. The undriven centre moves by `3 N_c v(k)` over the same cycle. Define
`D := D_tot - 3 N_c v(k)`, the drive part, in cells per cycle.
Every gate and prediction below names which it reads. `D` is zero at `eps = 0` and for any drive that returns the pattern to the undriven beat. `D` carries a label `adiabatic` (the sum of T5) or `exact` (the mode-level product, or the walker).

**Units.** `v` is in cells per frame. One beat is three frames, so a pattern moving at `v` goes `3 v` cells per beat. A drive's drift per unit `eps` in cells per frame is also its fraction of light's speed.

**Expansion.** `v(k; lambda) = v(k) + lambda c1 + lambda^2 c2 + ...`, `c1 = dv/dlambda`, `c2 = (1/2) d^2v/dlambda^2`, 3-vectors, written `c1^a, c2^a` for drive axis `a`.

**Preparation (dressed).** The packet is built from `u_+` of the driven beat at the drive's value at `t = 0`. This is the state after a slow turn-on. A sudden turn-on is reported in section 6 and not staked.

**Quasi-energy and work.** `omega_0 := omega(S_a(eps c_0) k)`, the half-width of the band at the cycle's starting drive value. `p_-` is the weight of the final state in the lower band of the beat at the drive value `lambda = eps c_0` (for H's ramp, at `lambda = eps`). The energy of a state in a band basis is `E = omega_0 (p_+ - p_-)`.

## 3. Part A: the theorems

All `k` in Part A is the symmetric lift.

**T1, the steady drive is a rescale of one momentum.** `q_P^{lambda,a}(k) = q_P(S_a(lambda) k)` and `omega_lambda(k) = omega(S_a k)`.
*Proof.* Each sub-step is `rot(axis, c k_axis)` with `c in {1/2, 1}`. Multiplying the angles of axis `a` by `1 + lambda` multiplies `k_a` by `1 + lambda` inside every such factor and leaves the others alone. QED. Gate G-T1 builds the driven beat by scaling the angles and compares with `q_P(S_a k)`. Gates G-WK and G-LIFT tie the walker to it under the lift.

**T2, lattice momentum is conserved exactly.** For H, S and R, `|psi(k, t)|^2` is the same at every beat, for every `k`.
*Proof.* At each `k` the beat is one 2x2 unitary on the spinor at that `k`. The drive depends on the beat number only, not on position, so no factor couples `k` to `k'`. A unitary on each fibre keeps each fibre's norm. QED. A drive that depends on position breaks it: plant 4. Gate G-K.

**T3, the velocity under H, in closed form.** `v(k; lambda) = S_a v(S_a k)`. With `H_ab = d_a d_b omega / 3`:
- `c1_b = delta_ab v_a + k_a H_ab`.
- `c2_b = (k_a^2 / 6) d_a d_a d_b omega + delta_ab k_a H_aa`.
*Proof.* `omega_lambda(k) = omega(S_a k)` (T1). Its gradient is `S_a (grad omega)(S_a k)`. Differentiating in `lambda` at fixed `k`: `d/dlambda [S_a v(S_a k)] = e_a e_a^T v + S_a (k_a d_a v)`, which at `lambda = 0` is `v_a e_a + k_a d_a v`. The second derivative is `2 k_a d_a v_a e_a + k_a^2 d_a^2 v` at `lambda = 0`; half of it is `c2`. QED.
The derivatives of `omega` are exact. With `u0 = Re q_P`, `s = sin omega`: `d_a omega = -u_a/s`, `d_a d_b omega = -u_ab/s - cos(omega) u_a u_b / s^3`, the third derivative by the same rule; `u_a, u_ab, ...` come from the product rule on the 15 factors, since `d/dth rot(a, th) = rot(a, th + pi/2)` exactly. At the held patterns `omega` is `2 pi/3` or `pi/3`, so `s` is not near zero.
*Corollaries.*
- **C3a.** If `k_a = 0` then `c1 = v_a e_a`, `c2 = 0`, and `v(k; lambda) = (1 + lambda) v_a e_a + v_perp` exactly. Such a pattern drifts along the driven axis only.
- **C3b.** `sum_a c1^a = v + (k . grad) v`, the response to an isotropic rescale `k -> (1 + lambda) k`.
- **C3c, the speed limit under the drive.** `|v_b(k; lambda)| <= 1` on the undriven axes and `|v_a(k; lambda)| <= 1 + lambda` on the driven axis, and `1 + lambda` is reached.
*Proof.* `omega(k)` is the geodesic distance on the unit 3-sphere from the identity to the product of the 15 factors `rot(axis_s, theta_s)`. Each factor is a unit-speed great-circle step in its angle `theta_s`. Multiplying by a unit quaternion is an isometry of the sphere. So moving one angle by `delta` moves the product by at most `|delta|`, and by the triangle inequality moves its distance from the identity by at most `|delta|`: `omega` is 1-Lipschitz in each angle. Each axis's angles sum to `3 k_a` over a beat (a frame holds `k_a/2 + k_a/2` or `k_a`, three frames). So `|omega(k + d e_a) - omega(k)| <= 3 |d|`, hence `|d_a omega| <= 3` and `|v_a| <= 1`, at every real `k`. Then `v_b(k; lambda) = v_b(S_a k)` for `b != a` and `v_a(k; lambda) = (1 + lambda) v_a(S_a k)`. At `k = (k_a, 0, 0)` with `3 (1 + lambda) |k_a| < pi` the beat is a turn by `3 (1 + lambda) k_a` and `v_a = 1 + lambda` exactly. QED.

**T4, cyclic covariance.** `omega(sigma k) = omega(k)`, `v(sigma k)_i = v(k)_{i-1}`, `c1^a(sigma k)_i = c1^{a-1}(k)_{i-1}` (indices mod 3), likewise `c2`.
*Proof.* `sigma k` shifts the beat's sub-step list by five places (HELD-CHARGE-1 COR-2), a cyclic rotation of the factors of `q_P` with the axes relabelled, which conjugates `q_P` and leaves its scalar part. The symmetric lift acts on each component and commutes with `sigma`. The chain rule gives the velocity relation. Scaling axis `a` of `sigma k` is scaling axis `a - 1` of `k` before `sigma`. QED. Gate G-ORB.
*Corollary C4.* The orbit's mean response to a drive on axis `a` is `(1/3) sum_j P^j c1^{a-j}(k)`. The scalar `tau(k) = sum_a c1^a_a(k)` is constant on a 3-orbit. The set `{|c1^{a-j}(k)|}_j` does not depend on `a`.

**T5, the cycle displacement in the adiabatic limit.** For S or R with `N_c` beats per cycle, a pattern prepared dressed and followed adiabatically has the drive part
`D_adiabatic = 3 sum_{t in cycle} [v(k; lambda_t) - v(k)] = 3 N_c sum_{n >= 1} eps^n <c^n> c_n`, `c_n = (1/n!) d^n v / dlambda^n`,
with `<c^n>` the cycle mean of `c_t^n`.
*Proof.* The packet centre moves by `d_k` of the accumulated phase, `sum_t d_k omega(k, lambda_t)`, which is `3 sum_t v` per beat in cells, plus the Berry term `integral Omega_{k lambda} d lambda` along the path of `lambda`. `lambda_t` runs on a segment of one real line and returns to its start after a whole cycle. A one-form on a one-dimensional path integrates to zero over a closed path. So the Berry term is zero and the dynamical term is the sum. Subtracting `3 N_c v` leaves `D`. QED.
*Corollaries.*
- **C5a.** The first order vanishes for a whole number of cycles (`<c> = 0`). The leading term is `3 N_c eps^2 <c^2> c2`: `<c^2> = 1/2` for S, `5/18` for R, so `D_R / D_S = 5/9` at second order.
- **C5b.** `D_adiabatic` depends on the profile only through the multiset of values `c_t`. A profile and its time reverse have the same multiset, so `D_adiabatic(R, psi) = D_adiabatic(R, -psi)`: the adiabatic reversal-odd part is zero. Under `eps -> -eps` the odd powers flip: `[D(eps) - D(-eps)]/2 = 3 N_c sum_{n odd} eps^n <c^n> c_n`, zero for S, starting at `eps^3` for R (`<c^3> = sqrt2/18`).
- **C5c.** A reversal-odd displacement needs a finite rate. It is a rate-squared effect, `(r_up^2 - r_down^2) integral h d lambda`, and is read from the exact walker and the exact mode-level product (line NA, line RAT).
- **C5d.** Arithmetic. `3 N_c <c^2> c2` at `N_c = 64` is `96 c2` cells per cycle per `eps^2` for S and `53.3 c2` for R: at `eps = 0.05`, `0.24 c2` and `0.133 c2` cells.

**T6, the books.**
- **Momentum.** `k` is conserved to rounding (T2). The velocity changes at fixed `k`. No momentum is transferred and there is no force: the dispersion at that `k` changed.
- **Energy, steady drive.** For a slow ramp from `0` to `eps` the work done on the pattern is `Delta e = omega(S_a k) - omega(k)` radians per beat (Hellmann-Feynman). To second order `Delta e = eps k_a d_a omega + (eps^2/2) k_a^2 d_a^2 omega`. After a ramp of `tau` beats the work is `W_ramp = Delta e - 2 omega_eps p_-`, with `omega_eps = omega(S_a k)` and `p_-` as defined in section 2.
- **Energy, swing.** The mean quasi-energy shift per beat is `Delta e_bar = (1/N_c) sum_t [omega(S_a(eps c_t) k) - omega(k)] = sum_{n >= 2} (eps^n/n!) <c^n> k_a^n d_a^n omega`. The first order is zero. For S the odd terms vanish and `Delta e_bar = (eps^2/2)(1/2) k_a^2 d_a^2 omega + O(eps^4)`. For R the `n = 3` term `(eps^3/6) <c^3> k_a^3 d_a^3 omega` is present. The work per cycle is `W = -2 omega_0 p_-` (section 2 for `omega_0` and `p_-`). It is zero in the adiabatic limit.
- **Time reversal.** `omega(-k) - omega(k)` is not zero in general: `Re(ABC) - Re(CBA) = -2 Im A . (Im B x Im C)` for unit quaternions, and `q_P` is not a palindrome of its frames. The sum `v(k) + v(-k)` is reported.

**C-F, the flavour drive moves no velocity.** HELD-CHARGE-1's `Drive` scales the flavour turns `delta g_s` of axis `a`, which rotate the flavour vector `f` about flavour z. The spinor beat `q_P(k)` is a product of `rot(axis, c k_axis)` and contains no flavour turn, so `omega`, `v`, `c1` and `c2` do not depend on that `Drive`. The converse holds: the flavour carrier's shares `cum_k(p)/Phi_k` do not contain the spinor drive. The spinor drive moves a pattern's held condition (`sin theta` of the beat axis against the read) at first order; that is reported in section 6. Gate G-FL.

**C-L, the reference pattern at light's speed.** At `k = (0.3, 0, 0)` the beat is a turn about axis 1 by `3 x 0.3` and `n` is constant. Under a drive on axis 1: `v_1 = 1 + lambda`, `c1 = e_1`, `c2 = 0`, `Delta e = 3 eps k_1` per beat, no interband coupling, so `p_- = 0` and `W = 0`; `D = 0` for S and R (`3 sum_t [lambda_t] = 3 eps sum c_t = 0`) and `D_tot = 3 N_c`. Under a drive on axis 2 or 3: no change (`k_b = 0`, C3a). The run prints these as the scale for section 14 and gates them (G-LIM).

## 4. Part B: the exact table

For each of the 108 patterns, each axis `a`, each `eps`: the closed-form `c1`, `c2` (T3), the exact `v(k; eps)` (T1), the reads of section 6. For edge pairs, two columns, one per lift. Recorded whatever the branches say (EX-T).

## 5. Instrument

Rust only, in engine crates. A new library module `holon-closure/src/drift.rs` and one example `holon-closure/examples/drift1.rs` with subcommands `gates`, `modes`, `packet`, `plants`. No Python.

**Reused unchanged.** `held_reads::{beat, frame, rot, mul, omega_of, phase, group_velocity, group_velocity_beat, survey_free, read_axes, mode_k, mode_m, beat_period, SUBS, substeps}`, `held_charge`'s `Qs2`, `x_exact`, `sigma_cyc`, `orbits`, `place_weights`, and `walk3::Walk3` (`cycle = true`) as the referee of the undriven walk.

**New in `drift.rs`.**
- `lift(k)`: each component into `(-pi, pi]`; `lift_minus(k)`: into `[-pi, pi)` (the other lift for edge components).
- `beat_driven(k, a, lambda)`: the walk with the turn angles of axis `a` multiplied literally, `k` the symmetric lift.
- `omega_jets(k)`: `u0`, its partials to third order by the product rule, `omega` and its partials by the `arccos` rule of T3.
- `c1c2(k, a)`, `v_driven(k, a, lambda)`.
- `profile_s`, `profile_r(psi)`, `profile_rev`; `adiabatic_disp(k, a, profile, eps, nc)`.
- `spinor_product(k, a, lambdas)` and its `k` derivative; `exact_disp = <chi0| U^dagger i d_k U |chi0>`; `dressed_eigvec` (`u_+`); `leak`.
- `walker`: the driven lattice walker. The state is two complex components per site on a periodic lattice of `L` cells per axis (`2L` half-cells), held in real space. One sub-step on axis `a` of size `z` (1 or 2 half-cells): the undriven hop by `z` half-cells (an index roll, exactly `Walk3`'s), then at `lambda != 0` the extra turn `rot(a, lambda z k_a / 2)`: a 1-D transform along `a`, multiplication of each `k_a` (the symmetric lift of `2 k_h`) by the 2x2 matrix, inverse transform. A frame is five sub-steps (`z = 1,1,2,1,1`), a beat three frames in the cyclic axis orders, the order of `Walk3` with `cycle = true`. At `lambda = 0` the extra turn is skipped and the walker is `Walk3`'s arithmetic. It takes an optional `FlavourDrive` argument that it must ignore. It reads the centre `sum x |psi|^2`, the norm and the momentum weights from the real-space state.
- `packet_state(k0, sigma_k, L, lambda0)`, `fft3`, `fft1(axis)` (radix 2).
- `lipschitz_check`, `kernel_weights(beta, L)`.

**Mode-level quantities.** `c1`, `c2` by closed form. The check path uses `group_velocity` (step `1e-6`) of the phase of `beat_driven` at `eps = +-0.0125, +-0.025`, with Richardson, and does not use T1's formula.

## 6. Reads, per pattern and per drive

(a) `c1^a`, `c2^a` (vector), the along-axis part `c1_a`, the transverse part `c1_perp`, the speed change `c1 . v/|v|`, the split of `c1_a` into `v_a` and `k_a H_aa`. Linearity and quadratic check: `[v(eps) - v(0)]/eps` at the three `eps` against `c1 + eps c2`.
(b) `D` (section 2) for S and R at each `eps` and `N_c`: adiabatic and exact (mode-level); the `eps`-odd part `[D(eps) - D(-eps)]/2` of each; for R the exact reversal parts `D_rev-even = [D(R, psi) + D(R, -psi)]/2` and `D_rev-odd = [D(R, psi) - D(R, -psi)]/2`. Displacements in cells per cycle and `D / (3 N_c)` in cells per frame.
(c) The books: `k` before and after (T2, from the walker); `Delta e` (steady) and `Delta e_bar` (swing); the leakage `p_-` and the work `W` per cycle for S and R; the ramp's work `W_ramp` at `tau = 64, 256` for H.
(d) Along-axis against transverse parts of `c1`, `c2`, `D`.
(e) Per 3-orbit: the three members' `c1^a`, the axis anisotropy `s_O = (max - min)/mean` of `{|c1^{a-j}(k)|}_j` over one member's three axes (by C4 this is the spread over the orbit's members for one drive axis, and it does not depend on `a`), and the orbit mean (C4).
(f) The scalar `tau(k) = sum_a c1^a_a(k)` against `C_O = (1/3) sum_j C_{sigma^j k}` on the orbits; and against `F_O^own` on the 12 one-place size-3 orbits; per pattern against `C_k`, descriptive.
Reported, not staked: edge pairs under both lifts; the first-order change of the held condition, `d sin(theta_i)/d lambda` at each held place (C-F); the sudden turn-on (undriven eigenvector, driven walk): the lower-band weight `p_- = |<u_-(eps)|u_+(0)>|^2` in closed form, and the packet's mean velocity over a whole window of 6 beats `(1 - 2 p_-) v_+(eps)`; the odd part `v(k) + v(-k)`; `Lambda_1` and `Lambda_2`.

## 7. Packet check

**Packet.** A Gaussian in `k` about a held pattern's `k0`, `u_+` of the driven beat at each `k` (gauge fixed by `<u_+(k0)|u_+(k)> > 0`), support cut where the weight falls below `4e-18`. The packet lives in the sector `k_h in (-pi/2, pi/2]` of the walker's half-cell momentum, which is `k_a in (-pi, pi]`; the walker's `k_h` grid uses the representative the lift names. **Patterns:** the first in `m32` order of each of the period-3, period-6 and three-place classes among the patterns with no component at `+-pi`. The packet is built in `k`, transformed to real space, and **evolved by the walker in real space**, 64 beats = 192 frames, one cycle at `N_c = 64`. The momentum weights are read from the real-space state at the end by a transform. The centre is read in real space, `x_c = sum x |psi(x)|^2`, `x` unwrapped about the start. Runs: axes 1 to 3; H at the three `eps`; S and R at `eps = 0.05`; `eps = 0` as the reference.

**Prediction.** `x_c(N) - x_c(0) = sum_k w(k) <chi0(k)| U^dagger i d_k U |chi0(k)>`, `w = |f|^2` the grid weights (proof: `psi(N) = U f chi0`, product rule; the envelope and gauge terms are `x_c(0)`). The drive part of the packet's displacement is this minus the undriven one. For H dressed the sum equals `3 N_c sum_k w v(k; eps)`.

**Sizing, arithmetic.** `Lambda_1` is the largest, over the 108 patterns, the three axes and `lambda` in `{-0.05, -0.025, 0, 0.025, 0.05}`, of the spectral norm of the driven Jacobian `S_a H(S_a k) S_a` (`H = d_a v_b`); it includes the factor `(1 + eps)^2 <= 1.1025` of the drive. A packet of momentum width `sigma_k` has width `sigma_x = 1/(2 sigma_k)` at the start. After `N = 192` frames the spread of its velocities adds `sigma_k Lambda_1 N`. So
`sigma_tot^2 = (1/(2 sigma_k))^2 + (sigma_k Lambda_1 N)^2`.
The minimum over `sigma_k` is at `sigma_k = 1/sqrt(2 Lambda_1 N)`, where `sigma_x = sigma_spread = sqrt(Lambda_1 N / 2)` and `sigma_tot = sqrt(Lambda_1 N)`. For `Lambda_1 = 0.5`: `sigma_k = 0.0722`, `sigma_tot = 9.8` cells. For `Lambda_1 = 1`: `sigma_k = 0.0510`, `sigma_tot = 13.9`. The run takes `sigma_k` as the multiple of the grid step of the chosen box (`2 pi/128 = 0.0491` at `L = 128`, `2 pi/256 = 0.0245` at `L = 256`) nearest the optimum, recomputes `sigma_tot`, and prints it.
The drift of H at `eps = 0.05` over 192 frames is `9.6 |c1|` cells: `2.9` cells at `|c1| = 0.3`. The spread is `9.8` cells, three times the drift. A narrower spread is not available on a lattice that holds the packet. The read does not need it. Spreading is symmetric about the centre and does not move it. The average of `v` over the packet's momentum width does move it, and the prediction takes that average exactly.

**Finite-width bias, printed.** For a Gaussian, `<v> - v(k0) = (sigma_k^2 / 2) nabla^2 v + O(sigma_k^4)`, `nabla^2 v = sum_a d_a^2 v`. `Lambda_2 := max |nabla^2 v|` over the 108 (a reported number). At `sigma_k = 0.0735` the bias of the free displacement is at most `0.0027 Lambda_2 x 192 = 0.52 Lambda_2` cells. The drive part is biased by `(sigma_k^2/2) nabla^2 (eps c1)` times 192. That is why the point-mode value is not the prediction. The run prints the point-mode value, the packet average and their difference for every run.

**Box and tolerance.** The box is the smallest power of two `L` (cells per axis) with `L/2 >= 6.5 sigma_tot` (with `sigma_tot` from the driven `Lambda_1`): `L = 128` for `sigma_tot <= 19.7`... the rule is evaluated by the run on its printed `sigma_tot`; `L = 256` where it fails at 128. The weight outside `|x - x_c| > L/2` on one face is at most `Q(6.5) = 4.0e-11`; six faces give `2.4e-10`. G-WRAP requires the measured outside weight below `1e-9`. A centre error from that tail is at most (weight) x `L` = `1e-9 x 256 = 2.6e-7` cells. Rounding: `1e-16` per operation, 960 sub-steps with a transform each, a centre sum over `L^3` sites of weight 1: `1e-12` cells. Support cut: `4e-18`. The packet bar is `5e-7` cells (1.9 times the gate-limited tail, `5e5` times the rounding).
Drift to read: at `eps = 0.0125` the drift is `2.4 |c1|` cells. The smallest `|c1|` read may be as small as the slowest along-axis speed of the period-6 class, `0.016510` (PERIOD-SPEEDS-1): `0.4` cells, `8e5` bars.

## 8. Gates (any red: branch B0, nothing is read)

- **G-A held set.** `survey_free`, lattice 32, diagonal read, places 0 to 14: counts `0,12,20,20,12` per frame; 108 distinct modes; one-place counts `8,2,2`; 36, 60, 12 by place count; every `m32` a multiple of 4; 36 orbits of size 3. Prints the edge patterns, edge pairs and edge orbits.
- **G-X.** The same at lattice 16: same 108 momenta, same place sets.
- **G-V reproduce the banked speeds.** Every pattern's `|v|` lies in its class range: period 3 in `[0.324082, 0.511443]`, period 6 in `[0.272666, 0.623391]`, to `1e-6` (banked worst excess `1.951e-7`); `v` from `omega_jets` equals `group_velocity_beat` to `1e-8`. Derivation: PERIOD-SPEEDS-1's G2 read `4.9e-10` for the same difference against its closed form; rounding of the difference is `2e-16/(2e-6 x 3) = 3e-11`.
- **G-W3 the referee.** At `eps = 0` the walker on a lattice of 32 cells (64 half-cells) and `Walk3` (`cycle = true`, 8 beats = 24 frames), both started from the centre delta (which exercises every `k`), agree site by site bit for bit (the walker's undriven arithmetic is `Walk3`'s; the bar is `1e-12` if the library's arithmetic order differs), in centre to `1e-9` cells, norm to `1e-12`. This fixes the unit of `k`. The same walker then runs the 128 or 256 cell box.
- **G-LIFT the lift, real space against momentum space.** (a) The walker's extra turn applied to a single-site delta equals the closed-form weights `w_n` of section "What the drive is" (finite-row form) to `1e-12` for every `n`, for `beta' = lambda z/2` with `z = 1, 2` and the three `eps`. (b) For plane waves at half-cell momentum `k_h` and `k_h + pi` the walker's beat is the same to `1e-12` (the lift in `(-pi, pi]` is a function of `k_a = 2 k_h` mod `2 pi`), and it equals the momentum rule `q_P(S_a lift(k))`. (c) For a plane wave at `k_a = pi` exactly, the walker under the `+pi` lift and under the `-pi` lift give the two mode-level rules `q_P(S_a (+pi e_a ...))` and `q_P(S_a (-pi e_a ...))`; the two differ, and each equals its mode-level rule to `1e-12`.
- **G-T1.** `beat_driven(k, a, lambda)` equals `q_P(S_a k)` to `1e-15` per component, 108 patterns, 3 axes, `lambda in {+-0.0125, +-0.025, +-0.05}`.
- **G-WK the walker's beat equals the momentum rule.** For a single plane wave (three patterns, three axes, `lambda in +-{0.0125, 0.025, 0.05}`), one beat of the walker with its transforms equals the 2x2 product `q_P(S_a k)` applied to the spinor, to `1e-12`. Derivation: 15 sub-steps, each a pair of transforms at `1e-15` per amplitude, `3e-14` linear sum. Convicts plant 18.
- **G-J closed form against finite differences.** The check path is defined in section 5 and does not use T1's formula. `c1` against `[4D(h) - D(2h)]/3` with `D(e) = [v(e) - v(-e)]/(2e)`, `h = 0.0125`: bar `1e-5`. Derivation: `v` has rounding `5e-11` (`3e-16/(2e-6 x 3)`), so `D` has `3e-9` and the Richardson combination `4e-9`; the truncation is `4 h^4 |c5| = 9.8e-8 |c5|`, which is `9.8e-7` at `|c5| = 10`, a tenth of the bar. `c2` against `[4E(h) - E(2h)]/3` with `E(e) = [v(e) + v(-e) - 2 v(0)]/(2 e^2)`: bar `2e-5`. Derivation: the rounding of `E` is `2e-10/(3.1e-4) = 6.4e-7` at `h` and `1.6e-7` at `2h`, `9.2e-7` after the combination; the truncation is `4 h^4 |c6| = 9.8e-7` at `|c6| = 10`; the sum `1.9e-6` is a tenth of the bar. The fifth and sixth order terms are printed after the gate, as a check of the `10` used.
- **G-0.** At `eps = 0`: `v(k; 0)` equals `v(k)` bit for bit; `D = 0` for S and R to `1e-20` (adiabatic, exact); the leakage is below `1e-24`.
- **G-K.** The momentum weights `|psi(k)|^2`, read from the real-space state of the walker after 64 beats, equal the start to `1e-11` for H, S and R at all three `eps`. Derivation: 960 sub-steps, each a pair of transforms at `1e-15` per amplitude, linear sum `9.6e-13` per amplitude and `1.9e-12` per weight; the root-sum figure is `6e-14`; the bar is five times the linear sum.
- **G-S1.** `sum_t c_t = 0` over a cycle to `1e-13` for S and R; the adiabatic `D(S, eps) - D(S, -eps) = 0` to `1e-12`; `D_S/eps^2` at the three `eps` agrees to the printed next term `eps^2 |c4/c2|`.
- **G-RT.** The adiabatic `D(R, psi) = D(R, -psi)` to `1e-13`; under `eps -> -eps` the even part of `D_adiabatic` is unchanged and the odd part changes sign, each to `1e-12`; `D_R / D_S = 5/9` at second order, checked on the `eps^2` coefficient by the three-`eps` fit to `1e-3`.
- **G-ORB.** `v(sigma k) = P v(k)` and `c1^a(sigma k)_i = c1^{a-1}(k)_{i-1}` and the same for `c2`, for every pattern, to `1e-12`; `tau` constant on each orbit to `1e-12`.
- **G-SUM.** `sum_a c1^a = v + (k . grad) v` for every pattern to `1e-12`.
- **G-LIM.** The largest `|v_a(k; eps)|` over the 32-lattice (32,768 modes), computed by `group_velocity` of `beat_driven` (cone modes, with `|Im q| < CONE_BAR = 1e-12`, are skipped), is at most `(1 + eps)(1 + 1e-6)` on the driven axis and `1 + 1e-6` on the others; at `k = (0.3, 0, 0)` the driven-axis speed is `1 + eps` to `1e-12` (C3c, C-L).
- **G-C3a.** Every pattern with `k_a = 0` has `c2^a = 0` and no transverse `c1^a` to `1e-12`, and `v(k; lambda)` linear in `lambda` to `1e-12`.
- **G-FL the flavour drive moves no velocity.** With HELD-CHARGE-1's `Drive` on (axes 1 to 3 in turn, `eps = 0.05`, steady and swing), `p_modes` at the held places moves the shares (`|z| > 1e-4` for at least one pattern and axis; DIAL-2's `z = 0.001764` at the words). The walker run with the spinor drive off and a `FlavourDrive` argument present gives the same bit patterns as with the argument absent.
- **G-DRESS.** The packet's weight in the lower band of the driven beat is below `1e-15` at the start.
- **G-WRAP.** The packet's weight beyond `L/2` of its centre, in real space, is below `1e-9` at every beat read, and the box is the one section 7 names for the printed `sigma_tot`.
- **G-PKT0.** At `eps = 0` the walker's centre displacement equals `+3 N_c sum_k w v(k)` to the packet bar `5e-7`, and the norm is `1 +- 1e-12`. A wrong sign of the band fails here.
- **G-LIPS.** `|omega(k + d e_a) - omega(k)| <= 3 |d| (1 + 1e-12)` on 10^6 random `k` and `d` in `[-1, 1]` (the Lipschitz bound of C3c).

## 9. Predictions and branches

**Predictions, stated blind.** Thresholds come from the structure above and from the banked ranges. None was computed. Pairs that are edge pairs, and orbits that are edge orbits, are left out of every count and ratio below and are listed; they decide no branch.

| | prediction |
|---|---|
| P1 | Over the non-edge (pattern, axis) pairs, the largest `|c1|` is in `[0.5, 3.0]` and the smallest is below `0.05`, cells per frame per unit `eps`. Arithmetic: `|c1| <= |v_a| + |k_a| |d_a v|`, `|v| <= 0.62`, `|k_a| <= pi` (the symmetric lift). |
| P2 | Among the non-edge pairs with `k_a != 0`, at least 90 % have `|c1_perp| > 1e-4`: the drift is not along the driven axis only. |
| P3 | At least half of the non-edge orbits (`n_d >= ceil(N_O'/2)`, `N_O'` their number) have axis anisotropy `s_O > 0.1`: the drift of one pattern depends on which axis is driven. By T4 the same statement is that, for one drive axis, the three members of an orbit drift unequally. |
| P4 | `|rho| < r_crit(N_O')` for `tau` against `C_O` on the non-edge orbits, Pearson and Spearman, `r_crit(n) = t/sqrt(t^2 + n - 2)` with `t` the 5 % two-sided Student quantile at `n - 2` degrees (`0.329` at `n = 36`): the drift does not follow the turn fraction. |
| P4b | The same on the 12 one-place size-3 orbits (those not edge orbits) with `F_O^own`; `r_crit(12) = 0.576`. |
| P5 | For non-edge pairs with `|c1| > 0.05`, at least 90 % have `|c2| / |c1| < 2`: at `eps = 0.05` the second order is under a tenth of the first. |
| P6 | The nonadiabatic residuals fall: `M_res = max over pairs |D_exact - D_adiabatic|` (mode-level) and `M_rt = max over pairs |D_rev-odd|` (R, mode-level exact), each falling by at least a quarter (ratio `<= 0.75`) per doubling of `N_c` (64, 128, 256) at `eps = 0.05` and per halving of `eps` (0.05, 0.025, 0.0125) at `N_c = 64`. Arithmetic: the interband amplitude is `|c_-| <= eps (2 pi m/T) |d_lambda n| / (2 omega_min)`, so it falls as `eps/N_c`; the printed constants replace this estimate in the record. |
| P7 | The swing's leakage `p_-`: `max over pairs` at `eps = 0.05` over `eps = 0.025` is in `[3.2, 4.8]`, and at `N_c = 64` over `N_c = 128` is in `[2.5, 6]`. |
| P8 | The ratchet's reversal-odd part is small against its reversal-even part. At `eps = 0.05`, `N_c = 256`, for non-edge pairs with `|D_rev-even| > 1e-3` cells, at least 90 % have `|D_rev-odd| / |D_rev-even| < 0.1`, both from the exact mode-level product (the adiabatic reversal-odd part is zero by C5b, so it cannot be the quantity read). Arithmetic: at `N_c = 256` the interband bound is `|c_-| <= 0.0055` (a fourth of the `N_c = 64` bound `0.022`), the displacement oscillation `<= 3 x 2 x 0.0055 / (2 x 1.05) = 0.016` cells; `D_rev-even` is `0.53 c2` cells, so the ratio is at most `0.03/c2`, under `0.1` for `c2 > 0.3`. |
| P9 | Every packet run agrees with its prediction to `5e-7` cells. |

**Branches.** Each line reads one quantity; exactly one branch fires per line.

- **Line D (transverse).** Let `f` be the fraction of the non-edge pairs with `k_a != 0` that have `|c1_perp| > 1e-4`. D-ALONG: `f = 0`. D-GENERIC: `f >= 0.9` (P2). D-SPECIAL: `0 < f < 0.9`; the pairs with no transverse drift are listed with `k`; opens DRIFT-2.
- **Line Z (size).** `Mx`, `Mn` the largest and smallest `|c1|` over the non-edge pairs. Z-STAKED: `Mx in [0.5, 3]` and `Mn < 0.05` (P1). Z-LARGER: `Mx > 3`. Z-SMALLER: `Mx < 0.5`. Z-FLOOR: `Mx in [0.5, 3]` and `Mn >= 0.05`.
- **Line O (anisotropy and orbit spread).** `n_d` = number of non-edge orbits with `s_O > 0.1`. O-DIFFER: `n_d >= ceil(N_O'/2)` (P3). O-MIXED: `0 < n_d < ceil(N_O'/2)`. O-ALIKE: `n_d = 0`.
- **Line CH (charge, all orbits).** `rho_P`, `rho_S` between `tau` and `C_O` on the non-edge orbits. CH-NONE: both `|rho| < r_crit(N_O')` (P4). CH-LINKED: both `>= r_crit(N_O')`, same sign; the pair is printed. CH-UNLISTED: any other; opens a stake.
- **Line CH2 (charge, one-place orbits).** The same with `F_O^own` on the non-edge one-place size-3 orbits, `r_crit` of their number (`0.576` if 12). CH2-NONE, CH2-LINKED, CH2-UNLISTED, defined as CH.
- **Line SER (series).** SER-FAST: at least 90 % of the non-edge pairs with `|c1| > 0.05` have `|c2|/|c1| < 2` (P5). SER-SLOW: otherwise.
- **Line NA (nonadiabatic).** Ratios of `M_res` and `M_rt` over each step listed in P6. NA-DECAYS: all ratios `<= 0.75`. NA-FLOOR: any ratio `> 0.95`: a part of the residual does not scale with the rate; it is printed with pattern and axis and opens DRIFT-2. NA-MIXED: all ratios `<= 0.95`, at least one `> 0.75`.
- **Line LK (leakage).** LK-QUAD: both ratios inside their windows (P7). LK-OTHER: otherwise; the ratios are printed.
- **Line RAT (ratchet).** RAT-SMALL: P8 holds. RAT-LARGE: otherwise; the pairs with a large reversal-odd part are listed with `k` and open DRIFT-2.
- **Line PKT (packet).** PKT-AGREE: every run within `5e-7` cells (P9). PKT-DIFF: any run outside; nothing from the packet is banked; opens DRIFT-2.
- **B0.** Any gate red, or any plant not convicted by its named check: instrument fault. Nothing is read.
- **A structure not listed.** Any outcome that fits no line's branch, or a table feature the lines do not name (for example a drift that depends on the pattern's place set at equal `k`-orbit, or a difference between the two lifts at an edge pair that the closed form does not give), is recorded in the table, gets no label, and opens DRIFT-2.

**Run order.** (1) Gates. (2) Part B table (`modes`). (3) Lines D, Z, O, CH, CH2, SER. (4) Lines NA, LK, RAT. (5) Packet (`packet`). (6) Plants, each its own run after (1) to (5).

## 10. Plants (each deliberate fault must turn the named check red)

| plant | fault | check that convicts it | why it is caught |
|---|---|---|---|
| 1 | the drive scales only the half-angle sub-steps (`A`, `B`), not `C` | G-T1 | the driven beat differs from `q_P(S_a k)` by `O(lambda)` against `1e-15` |
| 2 | the drive scales axis `a + 1` while labelled `a` | G-T1 | same, and G-ORB fails |
| 3 | the velocity formula omits the `S_a` factor | G-J | the missing `lambda v_a` exceeds the `1e-5` bar where `v_a > 1e-4`; the check path does not use T1's formula |
| 4 | a drive that depends on position, `1 + eps cos(2 pi x/32)` | G-K | `|psi(k)|^2` changes at first order in `eps`; bar `1e-11` |
| 5 | beat velocity not divided by three | G-V | `|v|` leaves its class range |
| 6 | swing with `m = 4.3` cycles | G-S1 | `sum c_t != 0` |
| 7 | ratchet profile with the mean `0.2` not removed | G-S1 | `sum c_t != 0` |
| 8 | "time reverse" implemented as `eps -> -eps` | G-RT | the adiabatic odd part flips: `D(R, -psi)` differs from `D(R, psi)` by `2 D^odd`, above `1e-12` |
| 9 | orbit map applied as `sigma^{-1}` | G-ORB | `v(sigma k) != P v(k)` |
| 10 | held list taken from the axis read `e_1` | G-A | 504 modes, not 108 |
| 11 | angles scaled by `(1 + lambda)^2` | G-T1 | the beat differs from `q_P(S_a k)` |
| 12 | Richardson step `h = 0.1` in the check path | G-J | the truncation `4 h^4 |c5| = 4e-4 |c5|` exceeds `1e-5` |
| 13 | packet in a box of 32 cells | G-WRAP | the weight beyond `L/2` exceeds `1e-9` (`sigma_tot = 9.8`, `L/2 = 16`) |
| 14 | packet built from the undriven eigenvector and labelled dressed | G-DRESS | `p_- ~ eps^2 |k_a <u_-|d_a u_+>|^2` against `1e-15` |
| 15 | centre read without unwrapping about the start | G-PKT0 | the centre jumps by `L` when the packet crosses the box edge |
| 16 | `Walk3` run with `cycle = false` as the referee | G-W3 | the frame differs from the beat |
| 17 | the walker reads the `FlavourDrive` argument as a spinor drive | G-FL | the bit patterns differ with the argument present |
| 18 | the walker's extra turn rounded to whole half-cells | G-WK | the beat differs from `q_P(S_a k)` by `O(lambda)` against `1e-12` |
| 19 | the walker's transform along the wrong axis for the sub-step | G-W3 | the state differs from `Walk3` at `eps = 0` (the extra turn is skipped at `lambda = 0`, so the plant also acts on the hop; with `lambda = 0` it is caught by G-LIFT (b)) |
| 20 | the lift taken in `[0, 2 pi)` instead of `(-pi, pi]` | G-LIFT (b) | the walker's beat differs between `k_h` and `k_h + pi` and from the momentum rule |
| 21 | the band sign swapped (`u_-` taken for `u_+`) | G-PKT0 | the centre moves by `-3 N_c v` |
| 22 | the Lipschitz constant taken as `1` per axis | G-LIPS | `|omega(k + d e_a) - omega(k)|` exceeds `|d|` by up to a factor 3 |

## 11. What is NOT claimed

- This is a model computation on the engine's walk. It says nothing about any sample of material.
- The flavour drive and the spinor drive are two objects (C-F).
- A drift at conserved lattice momentum is a change of speed in a driven medium, not a force and not thrust.
- What physical action on a sample is a one-direction drive. The drive here multiplies the turn angles of one axis by `1 + lambda`. That is a rescale of one momentum in the walk (T1), and by C3c it moves the group-velocity limit along that axis to `1 + lambda`. A turn angle is a hop length, and `Walk3`'s hops are whole half-cells, so `Walk3` cannot host a driven walk. The walker applies the extra fractional hop as a band-limited shift on a periodic lattice with the symmetric lift (section "What the drive is"). That is the walker's definition of the drive. It is not a claim that a lattice with whole-cell hops can be driven, and it does not keep the one-cell-per-frame front that the undriven walk has.
- The response of a pattern with a component at the zone edge (`k_a = +-pi`): it has no single value, both lifts are reported and no branch is decided by them.
- Any adiabatic or nonadiabatic statement outside the strengths `0.0125` to `0.05` and the cycle lengths `64` to `256` beats.
- A sudden turn-on of the drive (reported in section 6, not staked).
- Anything about a pump's effect (HELD-READS-1 U6 stays open).

## 12. Cost, in tasks

- Mode level: 108 patterns, 3 axes, 3 strengths, both signs of `eps`: 1,944 closed-form reads and as many finite-difference reads; `N_c` of 64, 128, 256 for the swing, the ratchet and the reversed ratchet; the exact spinor products with `k` derivatives; edge pairs under both lifts. Library module `drift.rs` and example `drift1`.
- Walker: one library type (two 3-D arrays of `L^3` complex pairs, `L = 128` or 256, 1-D transforms along one axis). Per run: 64 beats x 15 sub-steps = 960 sub-steps, each a hop and, at `lambda != 0`, a forward and an inverse transform of the whole state. Runs: 3 patterns x 3 axes x (H at 3 strengths, S and R at one) = 45, plus 3 references at `eps = 0`, plus the `Walk3` comparison (8 beats on 32 cells). Packet creation and the two reads: one 3-D transform each.
- Gates 21 checks (G-A, G-X, G-V, G-W3, G-LIFT, G-T1, G-WK, G-J, G-0, G-K, G-S1, G-RT, G-ORB, G-SUM, G-LIM, G-C3a, G-FL, G-DRESS, G-WRAP, G-PKT0, G-LIPS); plants 22 runs. Reviewer: one round on this candidate before freezing.

## 13. Rulings applied (from the research lead)

1. The spinor turn-angle drive is the campaign's drive, stated before any number with its consequence. The flavour drive is a different object that moves no velocity (C-F, G-FL). A driven lattice walker carries the packet check, gated to `Walk3` at `lambda = 0` (G-W3).
2. The gate is the sign flip under `eps -> -eps` (G-RT). A reversal-odd displacement is a measured finite-rate effect: lines NA and RAT.
3. The packet's centre of weight is read against the packet-averaged mode prediction with the tolerance derived from the packet's width and the dispersion's curvature (section 7).
4. "Weight" is centre of weight.
5. The lift is the symmetric zone `(-pi, pi]` (blocker B1). The real-space meaning and the weights' closed form and fall-off stand in the plain-words section. Edge patterns are read under both lifts and decide no branch.
6. `D` is the drive part and `D_tot` the total (B2); P8 reads the exact reversal-odd part (B2); the band and sign are defined from the code's own (B3); `omega_0` is the driven instantaneous value (B4); the speed limit is proved by the Lipschitz argument (B5); `C_O` on all orbits and `F_O^own` on 12 (B6); G-WK, G-J, G-K, the box, G-FL (B7 to B11).

## 14. Values this run will print

Named here, not computed. Each is printed per drive axis and over all axes, with the pattern's `m32` beside it. Edge pairs are printed under both lifts.

| | value | unit |
|---|---|---|
| (i) | `c1_a = dv_a/dlambda` along the driven axis for the fastest and the slowest of the 108 patterns (largest and smallest `|c1_a|`), with the rescale part `v_a` and the dispersion part `k_a H_aa` | cells per frame per unit `lambda`, and the same number as a fraction of light's speed |
| (ii) | the drive part `D` per cycle for S and R at `eps = 0.0125, 0.025, 0.05` and `N_c = 64, 128, 256`: largest, smallest, median over the 108; adiabatic and exact; total and `eps`-odd part | cells per cycle; also `D/(3 N_c)` in cells per frame |
| (iii) | the finite-rate reversal-odd displacement per cycle `D_rev-odd = [D(R, psi) - D(R, -psi)]/2`, largest and median, at each `eps` and `N_c` (exact) | cells per cycle |
| (iv) | the work per cycle `W = -2 omega_0 p_-` for S and R, the ramp work `W_ramp` and the steady shift `Delta e` | radians per beat of quasi-energy; and `W / omega_0`, the fraction of the pattern's own band half-width, per cycle |
| (v) | the same (i) to (iv) for the reference pattern at light's speed, `k = (0.3, 0, 0)`, driven on axis 1 and on axis 2 (C-L): `c1 = e_1`, `v_1 = 1 + lambda` on axis 1 and no change on axis 2; `D = 0`, `D_tot = 3 N_c`, odd part and leakage zero | as above |

The quotable lines are (i), (ii), (iii) and (iv) read beside (v): a held pattern's drift per unit strength, as a share of the drift of a pattern at light's speed (`c1 = 1`).
