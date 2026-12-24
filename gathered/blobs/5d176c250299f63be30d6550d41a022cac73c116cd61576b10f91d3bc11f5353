# HELD-CHARGE-1 stake: what charge does a held pattern carry, and what is the map between the words?

FROZEN 2026-12-04, committed alone, before any code for it exists and before any number below is computed at the staked point. One review round (`held_charge_prefreeze/REVIEW_V2.md`: 8 blockers, 9 fixables, all applied). Follows `HELD_READS1_RESULTS.md` and `HELD_READS1B_RESULTS.md`. Nothing here was computed: the author read the records and the code and ran nothing. Numbers quoted are from those records. V3 applies the owner's rulings and `REVIEW_V2.md` (8 blockers, 9 fixables).

**Scope.** This is a model computation on the engine's walk. It says nothing about any sample of material. No pattern in it is claimed to be makeable on a bench.

**How the stake is built.** Part A states a theorem of the flavour carrier and proves it. Part B is an exact computation, from `gvec(k)` and the held sets, that nobody has done; its branches are outcomes of that computation, not tests of the instrument. Part C holds the measurements that the definitions do not decide: the drive response and the check C5. A numerical gate ties the instrument to Part A before any read.

## 1. The question

HELD-READS-1 and 1B found 108 distinct free modes of the diagonal read `(1,1,1)/sqrt3` on the 32-lattice: none at the word places `0, 5, 10`, and 12, 20, 20, 12 at places 1 to 4 of each frame. 36 are held at one place (8, 2, 2 at the second, third, fourth place of a frame), 60 at two places, 12 at three. HELD-READS-1B read the 36 through a sign map with the lattice's `F(p)`. That map is the stake's assumption. Charge is established only at the words, as exact thirds.

1. Does a pattern held at two or three places carry a charge, and what is it?
2. What charge does a pattern held at place `p` respond with, between the words?

Every read is reported per mode and per cyclic 3-orbit.

## 2. Definitions

**Where the code defines charge.** Charge at a word is a share `F(p) = D(p)/D(15)` in the flavour carrier (`held_reads::p_places`, `d_places`, `dtable`, `richardson`, `shares`; ancestors `dial1.rs`, `kernel_read2.rs`).
- `P(p)` is the mean over the 4,096 half-offset modes of `f . n` after `T` beats. `f` starts at `n = chi_axis() = (sin 60 deg, 0, cos 60 deg)`. A beat has 15 sub-steps. Sub-step `s` turns `f` about flavour z by `delta_t g_s(k)`, `g_s(k) = 1 - cos(c_s k_{a_s})` (`gvec`, `SUBS`), `delta_t = 2/T (1 + t/T)`. One read of width `h_t = 2/T (1.5 - t/T)` acts after `p` sub-steps of every beat; it keeps the `n` component and multiplies the rest by `exp(-h_t)`.
- `D(p) = T (P(p) - P(0))` at the `T -> infinity` limit by Richardson on `T = 256, 512, 1024`. `F(p) = D(p)/D(15)`; it is `1/3` at `p = 5` and `2/3` at `p = 10` (HELD-READS-1 G1: `0.333334`, `0.666666` to `2e-6`).
- The lattice mean is exact linear algebra over modes: `F(p) = sum_k w_k F_k(p)`, `F_k(p) = D_k(p)/D_k(15)`, `w_k = D_k(15) / sum_j D_j(15)`; the weights can be negative. The code has no per-mode entry point.

**Def A, the share.** For a mode `k` read at place `p`: `F_k(p) = D_k(p) / D_k(15)`, `D_k(p) = lim T (P_k(p) - P_k(0))`. `F` is the measurement and the only quantity staked. (`Q = b - F` is a relabelling of `F` by the sign map of HELD-READS-1; it is not measured.)

**Charge of a pattern.** A one-place pattern has total read weight 1 and charge `F_k(p)`. A pattern held at `S = {p_1..p_r}` has charge the response with the pattern normalised to unit total weight: reads at the places of `S` with widths `w_i h_t`, `sum w_i = 1`; `C_k(S) = D_{comb,w,k}(S) / D_k(15)`, the comb's reference being the same widths at place 0. The unnormalised comb `N1_k(S)` has width `h_t` at each place (total weight `r`) and is normalised by the same single-width `D_k(15)`. So `C` and `N1` have one normaliser, and Corollary 3 ties them: `N1 = sum_i F_k(p_i)`, `C = sum_i w_i F_k(p_i)`.

**Place weights `w_i`.** `a_i = sqrt(1 - sin_theta_i^2)`, with `sin_theta_i` from `sin_theta(beat_from(k, p_i), n)`, the sine of the angle between the beat's Bloch axis at `p_i` and the read axis. This is `|cos theta_i|`: a held axis is parallel or antiparallel to `n` according to the quaternion's sign, and the weight does not depend on it. `w_i = a_i / sum_{j in S} a_j`. Held means `sin_theta_i < FREE_BAR = 1e-9`, so `a_i >= 1 - 5e-19`. A second column, `u_i = (cum_k(p_{i+1}) - cum_k(p_i))/Phi_k` (cyclic), is reported and used in no branch.

**Def B, the drive susceptibility.** The code's other place-dependent response is DIAL-2's: a swinging drive `1 + eps cos(2 pi 4 t/T + phi)` on the turns of one axis moves the shares by `+z, -2z, +z` over the three frames (`Drive`, `zfit_places`). It is not a second charge: at the words it gives `dF(5) = z_1`, `dF(10) = -z_3`. It is the susceptibility of the charge to a coupling on one axis. Per mode: `chi_k^a(p)` = the fit `((v0 - v2)/2, (v1 - v3)/2)` of `F_k(p; phi_i) - F_k(p)`, four phases `0, pi/2, pi, 3pi/2`; `phi` and `phi + pi` differ in the sign of the drive, so even orders in `eps` cancel.

**Views.** View C (primary, the banked pairing): held-ness in the spinor at integer `k = 2 pi m/32` with the diagonal read; charge in the flavour carrier at the same `k`, read axis `chi_axis()`. It is the pairing that reproduces the thirds at the words (KERNEL-READ-2 contract; `substeps` and `SUBS` agree in axis and place). View D: the same flavour response with the read along `(1,1,1)/sqrt3` in flavour coordinates, `f` starting on the read axis as for `chi_axis`. `p_modes` takes the axis as a parameter (`read_vec` already does); no other choice is made. View D is run inside the gate G-THM (section 8).

## 3. Part A: the theorem of the carrier

**Setting.** Fix a mode `k` and the schedule of `T` beats. Write `Theta_t = delta_t Phi_k`, `Phi_k = sum_{s<15} g_s(k)`, `cum_k(p) = sum_{s<p} g_s(k)` (`held_reads::cum`), `b_t(p) = delta_t cum_k(p)`.

**THEOREM.** For every mode `k` with `J(Phi_k) != 0`, in the limit `T -> infinity` and with no drive,

`D_k(p) = cum_k(p) J(Phi_k)` and `F_k(p) = cum_k(p) / Phi_k`, for every place `p`, real or integer, `0 <= p <= 15`.

`J(Phi) = lim_T T sum_t delta_t K_t` is a function of the single number `Phi_k`, the schedule and the read axis, where `K_t = dP/d(beta_t)` is defined below.

**Proof.**
1. *Every turn is about z.* All fifteen sub-steps rotate `f` about flavour z, so they commute. The map of beat `t` with the read after `p` sub-steps is `M_t(p) = R_z(Theta_t - b_t) E_t R_z(b_t)`, `E_t = e_t I + (1 - e_t) n n^T`, `e_t = exp(-h_t)`. Since `R_z(Theta_t - b_t) = R_z(Theta_t) R_z(-b_t)`: `M_t(p) = R_z(Theta_t) [R_z(-b_t) E_t R_z(b_t)] = R_z(Theta_t) E_t^{(beta_t)}`, the read `E_t` taken along `n` rotated by `beta_t = -b_t` about z.
2. *Place enters only through beta, mode only through (Phi, cum).* The schedule gives `delta_t`, `h_t`; the mode gives `Theta_t = delta_t Phi_k` and `beta_t = -delta_t cum_k(p)`. So `P_k(p) = Pi(Phi_k; c)` with `c = cum_k(p)`, `Pi` a function of two numbers and `T`, the same function for every mode and every place. `P_k(0)` is `Pi(Phi_k; 0)`.
3. *Expansion in the offset.* `Pi(Phi; c) - Pi(Phi; 0)` is an analytic function of `c delta_t` (a finite product of rotations and damping maps). `dP/d(beta_t)` vanishes at `h_t = 0` (a read that does nothing has no axis), so `K_t = O(h_t) = O(1/T)`. The first-order term is `c sum_t delta_t K_t = c T O(T^-1) O(T^-1) = O(c/T)`. The second-order term has a diagonal part `sum_t delta_t^2 O(h_t) = O(T^-2)` and a cross part `sum_{t != t'} delta_t delta_t' O(h_t h_t') = O(T^-2)`. So `T (P(p) - P(0)) = c J_T(Phi) + O(c^2/T)`, with `J_T = T sum_t delta_t K_t`.
4. *Limit.* `D_k(p) = c J(Phi)` as `T -> infinity`. At `p = 15`, `c = Phi_k`. Hence `F_k(p) = cum_k(p)/Phi_k`. The Richardson ladder recovers the limit because the series is in powers of `1/T` (steps 3). QED.

**What would break it** (each is a plant or a named exclusion):
- turns about different axes (the factorisation in step 1 fails): HELD-READS-1's plant (ii), one sub-step turned about an axis tilted 0.3 rad;
- a read width or ramp that depends on the place within the beat (step 2: `p` would enter beyond `beta`);
- a read that depends on the state or on the pump (steps 1 and 3 assume a fixed linear map);
- `J(Phi_k) = 0` (no share; reported as not shareable);
- a drive that treats the axes unevenly (the schedule then gives `Theta` and `beta` through `G_a` as well; Part C);
- finite `T` with `c delta_t` not small (the Richardson ladder removes it; the gate checks it).

**Corollaries** (they follow from the theorem and the schedule; each is verified by the gate G-THM and not staked as a prediction).
- **COR-1, the read axis drops out.** `F_k(p)` does not depend on `n` (it enters `J` only): view D equals view C.
- **COR-2, orbits.** `sigma(k1,k2,k3) = (k3,k1,k2)` gives `g_s(sigma k) = g_{s-5}(k)` (indices mod 15; the three frames use the axis orders `(0,1,2)`, `(1,2,0)`, `(2,0,1)` with sizes `1,1,2,1,1`), so `Phi_{sigma k} = Phi_k` and `J(Phi)` is the same for the three members. The orbit shares are `F_O(p) = sum_j cum_{sigma^j k}(p) / (3 Phi_k)` and `F_O^own = sum_j cum_{sigma^j k}(p_j) / (3 Phi_k)`.
- **COR-3, additivity.** A read of width `w h_t` has `K_t -> w K_t` at first order, and the cross terms of two reads are `O(h^2)`, so `D_comb,w(S) = J sum_i w_i cum_k(p_i)`. So `C_k(S) = sum_i w_i F_k(p_i)` and `N1_k(S) = sum_i F_k(p_i)`. The unit-total-weight response is a weighted mean; the plain sum is `N1`.
- **COR-4, the lattice.** `F(p) = sum_k w_k cum_k(p)/Phi_k` with `w_k = Phi_k J(Phi_k) / sum_j Phi_j J(Phi_j)`. The banked `F(p)` is the `J`-weighted mean of the modes' own geometric shares.

## 4. Part B: the exact computation

The run computes the following from `gvec(k)` and the held sets, with no walk. It has not been done. The branches are outcomes of this computation.

**Arithmetic.** The held modes sit on multiples of `2 pi/8`: `k_a = pi j_a/4`. Then `cos(k_a) in {0, +-1, +-sqrt2/2}` and `cos(2 k_a) in {0, +-1}`, so every `g_s` lies in `(1/2) Z[sqrt2]`, and `cum_k(p)`, `Phi_k` and `x_k(p) = cum_k(p)/Phi_k` lie in `Q(sqrt2)`. The instrument computes in exact `Q(sqrt2)` (pairs of `i64` for `(a + b sqrt2)/2` for `cum`, `Phi`; division by `c + d sqrt2` through `c^2 - 2 d^2`). Equality and "a multiple of `1/3`" are exact. Comparison with the banked six-figure lattice values uses `f64` of the exact number (relative `1e-16`). G-A asserts every held `m32` is a multiple of 4; if one is not, that mode is computed in `f64`, with absolute error at most `15 x 2.2e-16 x 2 = 7e-15` on `cum` and `Phi`, and equality tests use `1e-13`.

**Quantities computed** for each of the 108 modes and each held place `p`: `x_k(p) = cum_k(p)/Phi_k` beside the banked lattice `F(p)` (`0.132209, 0.201126, 0.267230`, `+1/3, +2/3` later; places `1..14` table of `HELD_READS1B_RUN`), `Phi_k`, `a_i`, `w_i`, `u_i`, `C_k(S)`, `N1_k(S)`, and per 3-orbit `F_O(p)` for `p = 1..14` and `F_O^own`, `C_O`.

**Which patterns are not in a 3-orbit.** Fixed modes `k1 = k2 = k3` (orbit of size 1) and any held mode whose images are not all held. They are read per mode only; their orbit read is the mode. Their count and `m32` are printed.

**The outcomes (EX-1 to EX-6).** None is worked out in this stake.
- **EX-1.** Whether `x_k(5) = 1/3` mode by mode, for the modes not fixed by `sigma`.
- **EX-2.** Whether the 36 one-place patterns carry the lattice `F(p)` (branches M-*, section 9).
- **EX-3.** What the 72 multi-place patterns carry (branches C-*).
- **EX-4.** Whether `F_O(5) = 1/3`, `F_O(10) = 2/3` and `F_O(5j + q) = F_O(q) + j/3` for each 3-orbit (branches ORB-*).
- **EX-5.** The place weights `w_i` of every pattern; `w_i = 1/r` to `1e-9` is the value the definition leaves (`a_i >= 1 - 5e-19`); the run prints any departure.
- **EX-6.** For each fixed mode, `x_k(5)` and `x_k(10)`.
- **EX-T, the table recorded whatever the branches say.** All 108 modes: `m32`, place set, `a_i`, `w_i`, `u_i`, `x_k(p)` at each held place (exact form and decimal), the banked `F(p)` beside it, `Phi_k`, orbit id and size, `F_O^own`, `C_k`, `N1_k`, beat period class and `|v|` (as 1B); and a table of `x_k(p)`, `F_O(p)` for places `1..14`.

## 5. Part C: the measurements the definitions do not decide

The theorem and the schedule fix `F`. They do not fix the drive response in closed form, because the expansion in `eps` needs `J_c`, a kernel sum that the run computes. The following are the campaign's measurements.

**MS-1 (Def B follows Def A; derived to first order in `eps`, measured).** For a drive on axis `a` the turn angles are `delta_t g_s (1 + eps c_t)` on the sub-steps of axis `a`, so `Theta` and `beta` pick up `G_a(15)` and `G_a(p)`, `G_a(p) = sum_{s<p, a_s = a} g_s`. To first order in `eps`: `chi_k^a(p) = rho_k^a s_k^a(p)`, `s_k^a(p) = (G_a(p) - x_k(p) G_a(15)) / Phi_k`, `rho = J_c/J`, `J_c = lim T sum_t delta_t c_t K_t`. Test: `rho` is fitted at the fit place `p_fit` = the smallest held place of the pattern (for the 108 modes) and `chi` at `eps = 0.0125`; the profile `chi_k^a(p)` at every place `p = 1..14` is compared with `rho s_k^a(p)`; the bar is `max(2e-6, 10 x ladder disagreement of chi)`. A `(k, a)` is unread if `G_a(15) = 0` or `|s_k^a(p_fit)| < 1e-3`; unread counts are printed. `x_k` is the measured `F_k` (the run's number, not the exact one), so the test does not assume Part A beyond the gate.

**MS-2 (rho depends on the mode only through Phi).** From the same factorisation, `rho_k^a` is a function of `Phi_k` and the drive only. For every two modes with equal `Phi_k` (exact equality in `Q(sqrt2)`) and the same `a`, `|rho_k - rho_k'| <= bar`. Branches: RHO-HOLDS; RHO-FAILS (pairs listed); RHO-NOPAIR (no two held modes share `Phi`).

**MS-3 (linear range).** For each read `(k, a, p)` the deviation `d(eps) = | |chi|(2 eps)/|chi|(eps) - 2 |` at `eps = 0.025` and `0.0125`. Read only where `|chi|(0.0125) > 100 x` its ladder disagreement; the others are counted as unread. The bound at `eps = 0.0125` is `max(1e-3, 10 x` the ladder disagreement of the ratio`)`. The first term is the lattice C5 bar of HELD-READS-1; it is met when the cubic coefficient is `beta_k <= 1.07` (`6 beta (0.0125)^2 <= 1e-3`), against the lattice's worst `beta = 0.712`. The scaling is `d proportional to eps^2` (section 11). Branches: LIN-ALL (every read inside its bound); LIN-SOME (the reads outside listed); LIN-NONE.

**MS-4.** The rerun of HELD-READS-1's check C5 (section 11).

**Ladder for chi.** Per-mode `chi` uses the three-point ladders of section 7. G-D at the words keeps DIAL-2's two-point `E_b` through `zfit_places`, because that is what DIAL-2's `z` is, and the C5 rerun keeps `E_b` as the lattice code has it. A per-mode fit `zfit_modes` takes the per-mode base `F_k`.

## 6. Instrument

Rust only, in engine crates: library functions in `holon-closure/src/held_reads.rs` and one new example `holon-closure/examples/held_charge1.rs`. No Python.

**Reused unchanged.** `survey_free`, `read_axes()[3]`, `sin_theta`, `beat_from`, `mode_k`, `mode_m`, `beat_period`, `group_velocity_beat`, `gvec`, `cum`, `SUBS`, `chi_axis`, `Drive`, `NO_DRIVE`, `richardson`, `dtable`, `shares`, `p_places` (reference), the place-set grouping of `held_reads1b.rs` (copied into the example), `DIAL2_Z`, `zfit_places` (moved from `held_reads1.rs` into the library; `held_reads1`'s gates stay green).

**New library functions.**
- `p_modes(ks, places, t_n, d: Drive, n: [f64;3], threads)`: `P_k(p)` per mode and place; `p_places` with the sum over modes removed, momenta given, the read axis a parameter. `dial_sched`, `rotate_z`, `read_vec` become `pub(crate)`.
- `p_sequential_modes(ks, j, t_n, d, n)`: the step-by-step loop of `p_sequential` for a list of momenta at integer `j` (`p_sequential` is the half-offset lattice mean and has no per-mode form).
- `d_modes`, `dtable_modes`, `share_modes` (`D_k(p)`, Richardson on a ladder, `F_k(p)`, the two ladders' disagreement `rem`), `zfit_modes`.
- `p_comb_modes(ks, combs: &[Vec<(f64, f64)>], ...)`: reads at `(place, width factor)`, applied in place order, the turn split at each place as in `p_places`; `d_comb_modes`: reference the same widths at place 0, normaliser the single-width `D_k(15)`.
- `Qs2` (exact `Q(sqrt2)` type with `cmp`, `is_multiple_of_third`, `to_f64`), `g_exact(k_index, s)`, `cum_exact`, `x_exact`.
- `sigma_cyc` (`(k3,k1,k2)`), `orbits`, `place_weights(k, places)`, `g_sigma_check`.

**New example.** `held_charge1 [LATTICE] [--threads N]`: gates, Part B table, Part C reads, plants (`held_charge1 plant <i|...|all>`).

## 7. Carrier, quantities and precision

**Carrier.** The spinor survey at lattice 32 gives the held sets (108 modes). Lattice 16 is the cross-check: the same 108 momenta as `k` vectors and the same place sets (HELD-READS-1: the counts equal at 16 because the modes sit on multiples of `2 pi/8`). The charge is a function of `k` alone, so both lattices give identical numbers for the same `k`. The words' gate runs on the half-offset flavour lattice of 4,096 modes.

**Flavour ladders.** `D_k(p)`: Richardson of `T(P_k(p) - P_k(0))` on two three-point ladders, ladder 1 `T = 512, 1024, 2048`, ladder 2 `T = 1024, 2048, 4096`. `richardson` removes the `1/T` and `1/T^2` terms, the remainder falls as `T^-3`, so ladder 2's error is about one seventh of the disagreement `rem` of the ladders (a factor 8 per doubling). Reported value: ladder 2.

**Bars.** `bar = max(2e-6, 10 rem)`. The first term is the words' bar: four times the half-unit `5e-7` of the six-figure print, as in G1. The second is ten times the measured ladder disagreement, about seventy times the expected error of ladder 2. Comb, orbit and susceptibility quantities use their own ladder disagreement. A comparison of the exact `x_k(p)` with the banked lattice `F(p)` uses `2e-6` (the print half-unit `5e-7` plus the three-point remainder of the banked values, `6.7e-7` at the words).

**Resolution rule.** A numerical test among candidates is read only where the candidates differ by at least `3 bar`; otherwise `T` moves up by factors of 4 (`4096..16384`, `16384..65536`) until it does, or UNRESOLVED at `65536`; the count is printed in the branch line.

**Shareable mode.** `rem(D_k(15)) < |D_k(15)|/100`. A mode that is not shareable is counted and reported by place set. In Part B its `x_k(p)` is still computed exactly and marked.

**Arithmetic floor.** `f64`, sums over at most 4,096 modes of products of order 1: on `P`, `1e-15`; on `D` at `T = 65536`, `7e-11`.

## 8. Gates (any red: branch B0, nothing is read)

- **G-A held sets.** `survey_free` at lattice 32, diagonal read, places 0 to 14, `FREE_BAR = 1e-9`: counts `0,12,20,20,12` per frame; 108 distinct modes; one-place counts `8,2,2`; 36, 60, 12 by number of places; every held `m32` a multiple of 4 (else the f64 path of section 4 is named in the line).
- **G-X lattice 16.** The same survey at 16: the same 108 momenta and place sets.
- **G-ORB orbits.** `sigma(k1,k2,k3) = (k3,k1,k2)` and `sigma^3 = identity` on every held mode; every held mode lies in an orbit of size 3 or 1; the sizes sum to 108; the number of size-3 orbits is at least 1 (a pass with none is red); `set(sigma k) = set(k) + 5 (mod 15)` for every mode of a size-3 orbit; `g_s(sigma k) = g_{s-5}(k)` for all `s` (`g_sigma_check`). Orbit counts and the size-1 modes are printed.
- **G-W the words, banked.** (a) Over the 4,096 half-offset modes, `share_modes` summed with the weights `w_k` reproduces `shares()`: at `T = 256, 512`, `0.333129`, `0.666519`; at `T = 256, 512, 1024`, `0.333334`, `0.666666`; each to `2e-6`; `p_places` and `p_modes` agree to `1e-12` at every place 0 to 15 and every `T` of the ladder. (b) The half-offset lattice is partitioned into `sigma` orbits; every orbit's members are `k, sigma k, sigma^2 k` exactly (bit for bit) and the sum of orbit sums equals (a) to `1e-12`. (c) The banked `F(p)` at places `1..14` (`HELD_READS1B_RUN`, three-point) is reproduced to `2e-6`. The gate is the banked lattice thirds and the banked table; thirds on single orbits is Part A's COR-2 and Part B's EX-4, not a gate.
- **G-THM the theorem, numerically.** `F_k(p)` from `share_modes` (ladder 2) equals `cum_k(p)/Phi_k` to `bar` at every place `1..14` and in both views (read axis `chi_axis()` and the diagonal), for: (i) the 108 held modes; (ii) off the staked point: the first 64 half-offset modes in index order and the three momenta `(0.7, 1.9, 2.6)`, `(2.2, 0.4, 1.3)`, `(1.1, 1.1, 1.1)`. Derived tolerance: the theorem's error is `O(c^2/T)` in `D` and the ladder removes `1/T` and `1/T^2`, so the numerical error of ladder 2 is about `rem/7` and `bar = 10 rem` is seventy times it. Also: `COR-3` on every pattern, comb versus the one-place numbers, to `bar`. A failure is an instrument fault, not a result.
- **G-REF.** `p_modes` at integer `p` equals `p_sequential_modes` (the step-by-step loop) mode by mode for the 108 held modes and the first 64 half-offset modes, to `1e-12`.
- **G-ID.** For every shareable held mode `F_k(0) = 0` and `F_k(15) = 1` to `1e-12`.
- **G-VIEW.** `p_modes` with `n = chi_axis()`, summed in `p_places`'s order over the half-offset lattice, equals `p_places` bit for bit; with the diagonal as `n`, the origin (no turns, `Phi = 0`) has `P_k(p) = 1` to `1e-15` at every place in both views.
- **G-COMB.** `p_comb_modes` with one read of factor 1 equals `p_modes` to `1e-12`; two reads of factors `a` and `b` at one place equal one read of factor `a + b` to `1e-12`; reads of factors summing to one, all at one place `p`, equal the single read at `p`; a comb of places `1..15` equals a read after every sub-step.
- **G-DEN.** Every held mode is classified shareable or not by the rule in section 7. Red if a mode classed shareable has `|D_k(15)| < 1e-12`.
- **G-WT.** For every held pattern every `a_i` lies in `[1 - 1e-9, 1]` and `sum_j a_j > 0`.
- **G-D the drive at the words.** `zfit` through `p_modes` with the weights over the half-offset lattice, two-point `E_b` (`T = 512, 1024`), reproduces DIAL-2's `z` for axes 1, 2, 3 (`DIAL2_Z`) to `2e-6`; a drive on all three axes alike moves `F(5)`, `F(10)` by under `0.0007`; `|z|(0.05)/|z|(0.025)` at the words is `2` to `1e-3` (DIAL-2 E3).

## 9. Branches

Each line reads exactly one quantity. The line's branch is named for that quantity. Labels with a suffix are separate lines that settle nothing else.

**M line (map between the words).** Read: the exact `x_k(p)` of each of the 36 one-place patterns, view C, per mode. For each pattern: `L`: `|x_k(p) - F(p)| <= 2e-6` with the banked lattice `F(p)`; `Th`: `x_k(p)` is exactly a multiple of `1/3`. In order:
- **M-LATTICE.** `L` for all 36. The place gives the charge.
- **M-THIRDS.** Not M-LATTICE, and `Th` for all 36.
- **M-GEOMETRIC.** Neither, and `L` for none of the 36: each pattern carries its own share `cum_k(p)/Phi_k`, a property of the mode.
- **M-UNLISTED.** `L` for some patterns and not all, and not M-THIRDS. Recorded; opens a new stake (HELD-CHARGE-2); nothing claimed.

Labels **M/O** (the 12 one-place size-3 orbits, same four branches with `F_O^own` against the mean of the banked `F(p_j)` and against multiples of `1/3`) are printed as a separate line.

**C line (multi-place).** Read: the exact `x_k(p_i)` of the 72 patterns (60 at two places, 12 at three; the 12 also alone), per mode. Each pattern is ONE if all its `x_k(p_i)` are equal; FRAME if not ONE and all `x_k(p_i) - j_i/3` (`j_i` the frame index) are equal; NEITHER otherwise. In order:
- **C-ONE.** All 72 are ONE: one charge whichever place reads it.
- **C-FRAME.** All 72 are ONE or FRAME, at least one FRAME: one charge up to `1/3` per frame.
- **C-MEAN.** No pattern is ONE or FRAME: each pattern's charge is its weighted mean `C_k(S) = sum_i w_i x_k(p_i)` (COR-3), and `N1` is the plain sum, both printed.
- **C-UNLISTED.** Some pattern is ONE or FRAME and not all. Recorded; opens a new stake; nothing claimed.

There is no C-SUM outcome: the unit-total-weight response is the weighted mean by COR-3. **C/O** prints `C_O` and `N1_O` per orbit, with no branch.

**ORB line.** Read: the exact `F_O(p)` of every size-3 orbit of the held set. ORB-HOLDS: `F_O(5) = 1/3`, `F_O(10) = 2/3` and `F_O(5j + q) = F_O(q) + j/3` hold exactly on every orbit. ORB-SOME: on some; the others listed. ORB-NONE: on none. (The orbits of the half-offset lattice are printed with `f64` bound `1e-13` and settle nothing.)

**MS-1 line (AB).** AB-LINKED: the profile test holds for every read `(k, a)`. AB-INDEPENDENT: otherwise; failing `(k, a, p)` listed; unread counts printed.

**MS-2 line.** RHO-HOLDS, RHO-FAILS, RHO-NOPAIR (section 5).

**MS-3 line.** LIN-ALL, LIN-SOME, LIN-NONE (section 5).

**MS-4 line.** C5 branches (section 11).

**B0.** Any gate red, or any plant not convicted by its named check: instrument fault. Nothing is read.

**Run order.** (1) The gates. (2) Part B and the table EX-T. (3) Part C. (4) Each plant is its own run after (1) to (3).

## 10. Plants (each deliberate fault must turn the named check red)

| plant | fault in the instrument | check that convicts it | why it is caught |
|---|---|---|---|
| (i) | read placed before sub-step `p + 1` in `p_modes` | G-W | `F(5)` reads the value at place 6, `0.399437`, against `0.333334` |
| (ii) | per-mode share normalised by the lattice `D(15)` | G-ID | `F_k(15) != 1` for every mode with `D_k(15) != D(15)` |
| (iii) | Richardson with the two-point formula labelled three-point | G-W | `0.333129` against `0.333334`, `2.05e-4`, `100` times the bar |
| (iv) | held list taken from `e_1` instead of the diagonal | G-A | `504` modes of periods 4, 8, 16, 32, not `108` |
| (v) | held list built with the product cut to the first `p` sub-steps (`beat_cut`) | G-A | the place counts and the 108 break |
| (vi) | one held mode replaced by a non-held neighbour | G-A | the place counts differ by one at the places of the replaced mode |
| (vii) | lattice-16 list built with `k = 2 pi m32/16` | G-X | the momenta differ from the 32-lattice list |
| (viii) | a comb of two reads at one place applies one read | G-COMB | the width check fails by `O(h)` against `1e-12` |
| (ix) | comb widths not normalised (unit widths used as normalised) | G-COMB | reads of factors summing to one at one place must equal the single read; unit widths give two |
| (x) | drive on all three axes alike | G-D | `z` falls from `0.001764` (axis 1, frame 1) to `9e-6`, a gap of `1.7e-3` against `2e-6` |
| (xi) | one-sided response, `v0` only, not `(v0 - v2)/2` | G-D | the even part enters: DIAL-1's `E_a` ladder (`T = 256, 512`) has `+0.001811` at `phi = 0`, `-0.001702` at `phi = pi` (axis 1, `eps = 0.05`), an even part of `5.45e-5`; against DIAL-2's `E_b` `z_1 = 0.001764` the `v0`-only response differs by `4.7e-5`; both exceed `2e-6` |
| (xii) | second run of the ratio uses `eps = 0.05` while labelled `0.025` | G-D | the ratio reads `1`, not `2` |
| (xiii) | the origin (`Phi = 0`) added to the held list | G-A | `109` distinct modes, and a mode on the cone; G-DEN also reds if the origin is classed shareable |
| (xiv) | `sigma` applied as a swap instead of a cycle | G-ORB | `sigma^3 != identity` and no size-3 orbit exists; the count of size-3 orbits is `0` |
| (xv) | orbit members drawn from two different orbits | G-W (b) | the members are not `k, sigma k, sigma^2 k` |
| (xvi) | diagonal view starts `f` on `chi_axis` but reads along the diagonal | G-VIEW | the origin's `P_k(p) != 1` |
| (xvii) | `p_modes` reference run with the `delta` ramp reversed | G-REF | `p_sequential_modes` keeps the stake's ramp; the difference is `O(1)` |
| (xviii) | one sub-step turned about an axis tilted `0.3` rad (HELD-READS-1 plant ii) | G-THM | the factorisation of step 1 fails; `F_k(p) - cum/Phi` leaves the bar |
| (xix) | read width scaled by `1 + 0.1 p/15` with the place | G-THM | place enters beyond `beta`; the identity fails |
| (xx) | `a_i` taken as the signed cosine, with the quaternion sign flipped at one place of one pattern | G-WT | `sum a_j = 0` or `a_i < 0` |

## 11. The open item from HELD-READS-1: check C5

C5 read `2.670e-3` against a bar of `1e-3`: the largest `| |z|(0.05)/|z|(0.025) - 2 |` over places 1 to 14 and the three axes. DIAL-2 E3 at the words read `2.0000`, `1.9999`.

**Staked rerun (MS-4).** Same code (`zfit_places`, `E_b`, `T = 512, 1024`, 14 places, three axes, four phases) at two further pairs: `(0.025, 0.0125)` and `(0.0125, 0.00625)`. Print the worst deviation per pair with place and axis, and the place and axis of the `2.670e-3`.

**Expected scaling.** An odd response `z(eps) = a eps (1 + beta eps^2)` gives `|z|(2 eps)/|z|(eps) - 2 = 6 beta eps^2` at leading order. The record's value fixes `beta = 2.670e-3 / (6 x 0.025^2) = 0.712` at the worst place.

| pair | lower `eps` | predicted deviation | band |
|---|---|---|---|
| `(0.05, 0.025)` | `0.025` | `2.670e-3` | the record |
| `(0.025, 0.0125)` | `0.0125` | `6.68e-4` | `[6.68e-4 - u_1, 6.68e-4 + u_1]` |
| `(0.0125, 0.00625)` | `0.00625` | `1.67e-4` | `[1.67e-4 - u_2, 1.67e-4 + u_2]` |

Band half-width `u = max(10 % of the prediction, 10 x e)`, with `e` the disagreement of the pair's deviation between the `E_b` ladder (`T = 512, 1024`) and the same ladder one doubling up (`T = 1024, 2048`). The 10 % term stands for the next term in `eps^2`, relative size `beta eps^2 = 1.1e-4` at `eps = 0.0125`, and for model error in the cubic form; the `e` term is the ratio's own ladder error (about one third of `e` for the ladder used, `E_b` removing only `1/T`). With the 10 % term alone the edges are `6.01e-4` and `7.35e-4`, `1.50e-4` and `1.84e-4`.

**Branches (exactly one).**
- **C5-quadratic.** Both new deviations inside their bands. C5 is MET at `(0.025, 0.0125)` (`6.68e-4 < 1e-3`); the `2.67e-3` is the cubic term of an odd response and the linear range ends near `0.03`.
- **C5-first-order.** Deviations fall as `eps` (about `1.34e-3` and `6.7e-4`, bands scaled alike).
- **C5-floor.** The `(0.0125, 0.00625)` deviation is at least `0.9` of the `(0.025, 0.0125)` one: a ladder or arithmetic floor, not the drive.
- **C5-UNLISTED.** Any other; values reported with places; opens a new stake.

## 12. What is NOT claimed

- That a held pattern is matter, a particle, a charge carrier or a state anyone can make. Charge here is a response of a model's flavour carrier.
- That the flavour carrier at integer `k` is the same object as the spinor beyond the shared sub-step schedule.
- The sign of the charge. Only `F` is measured.
- Anything about any sample of material.
- That Part B's outcomes test the instrument. They are an exact computation of the carrier's own consequences; the instrument is tested by the gates and plants.
- The drive's linear range outside the strengths run (`0.00625` to `0.05`).
- A pump's effect on the charge (U6 of HELD-READS-1 stays open).
