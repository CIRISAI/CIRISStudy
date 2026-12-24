# NU-PASS-2 stake (FROZEN 2026-12-14): one pass of the moving read on an open line, at the derived width and the record's strength, and the dose law

Campaign 118. **Frozen 2026-12-14, committed alone.** One adversarial review applied (`nu_pass2_prefreeze/REVIEW.md`, verdict
"do not freeze", ten findings, every one applied here in one pass; the draft as reviewed is
`nu_pass2_prefreeze/STAKE_DRAFT_before_review.md`, committed alone before any host code at b1b6eac5). Written after NU-DOSE-1 (`NU_DOSE1_RESULTS.md`,
`NU_DOSE1_RESULTS_A4.md`) and NU-PASS-1 (`NU_PASS1_RESULTS.md`) with every number in view, and after lane L was built and
certified (`engine/kernel/SPEC_OPENL.md`, `engine/kernel/OPENL_RESULTS.md`).

**What was already seen** (all at `h = 0`, no read, platform arithmetic on a 320- and a 512-cell ring, the sizing of lane L):
the plane's free weight over each pass window and its sum. On the packets below, `sum_t w_t` is `1.174641` (third, with),
`0.325359` (third, against), `0.500000` (rest), `0.250000` (first, against); the dwell law `D` below gives the same six
figures for each; the third orbit's with packet has one maximum of `w_t` (`4.79e-2` at `t = 39`); the weight left ahead of
the plane at the end of each window is at most `1.0e-17`, behind it at the start at most `8.3e-15`, within 8 cells of
either end at most `6e-27`. So the first-order take of one pass (the dose law, line DL) is known before the run: DL is a
check of the instrument, and its forecast is that sum. **Seen in the review** (the reviewer's hand computation, review
finding 3): the first orbit's with member rides the plane rigidly, so its take is `Q_with = w_0 (1 - (1 - 2p)^T)` with
`w_0 = 0.1108` the packet's weight at the plane's site; the against member's `K1` output turns to `sigma_y = +1` (`s_n`
anticommutes with `sigma_y`), moves at `+1` and rides the plane, about doubling its pass; at this stake's point that gives
P1-W about `0.111` against about `0.25` and P1-R about `0.0477` against about `9.8e-4`. P1 is therefore a line whose
outcome was computed before the run, and P3-R's sign is fixed by the disclosed free sums within DL's scale (review finding
4): both are checks of the instrument beside DL. The live lines are P3-W, P3W-W, P3W-R, P3N-W and P3N-R. Nothing has been
run with the read on.

witness: `ReadWidth.one_bit_iff` (the read writes one bit whole: width zero, `lambda = 1`, `h = ln 2`), `Locks.antiparticle_frame`
(step 4: the read is its own CPT image), `TravelCPT.travel_transpose` (the walk's CPT, which takes each orbit's with member
to its against member), `StraightLine.step8_speeds`, `NuOrbits.three_orbits`. The object read is the pair of members of an
orbit under one read, never a lone pattern.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-HOMOG, M-VOLUME-SCALE, M-CONTROL-CANNOT-FAIL, M-PROVENANCE-OVERREACH,
M-FORMAT-FLOOR (G-RING compares with a printed value: its last printed digit, `5e-18`, sits within the bar), M-IDLE-CALIBRATED-TIMEOUT (the scheduler's timeout is a ceiling on a job of minutes, not a reading of idle time). Each
plant's fault is nonzero in the quantity its gate reads (listed with each gate). M-HOMOG: one site of the line read a frame,
the carrier uniform across the other two axes (fixed `k0`, `k2`). M-VOLUME-SCALE: one line, 320 cells; nothing is
extrapolated in its length. M-CONTROL-CANNOT-FAIL: DL fails as NOT-G-LAW; P1 and P3-R are checks with their outcomes disclosed; each live line has three
live branches.
M-PROVENANCE-OVERREACH: the results record the sha256 of the module, the host and the driver and claim nothing of a file
not hashed.

## The question

The record's dose law (`TABLE_ROWS1_NOTE.md`, section 2) is one pass: a read plane at light's speed spends `1 / (1 - v)`
frames on a pattern moving at `v` along its line, so the dose goes as `1 / g`, `g = 1 - v`. On a periodic block a plane wave
is read at its share every frame whatever its speed (NU-DOSE-1, line D, FLAT). NU-PASS-1 could not hold one pass on lane
R's 32 cells. Lane L holds it: the line is open, 320 cells long, and the plane meets every part of a packet once. This
stake reads, for the first and the third orbit, which member one pass takes more from, at the read's derived width
(`h = ln 2`) and at the record's strength (`h = 2/512`); the take per frame of contact beside the take per pass; and the dose
law against `1 / g`.

**The reading, fixed before the run** (as NU-DOSE-1 and NU-PASS-1): the member the read takes more from in one pass is the
member whose mass the orbit carries. The take per frame of contact (P3N) is read beside it, because the record's open
question is which of the two the rule's mass follows at the derived width.

## The carrier

- **Module:** lane L, `engine/kernel/openl/out/lanel.wasm`, sha256 `df62b7af84ad037168b6ee6295e9653a2e86ca21d353d38de01e249204a03f92`.
- **Walk:** the frame `[(0,1), (1,1), (2,2), (1,1), (0,1)]`, line axis 1 (the middle axis, `sigma_y`), open line (`ring = 0`),
  `np = 640` half-cells (320 cells), `n = 1280`, base `k1 = 0`, the block's `(k0, k2)` per orbit.
- **Read:** channel A, spin axis `n = (1, 0, 1) / 2^(1/2)` (NU-DOSE-1's), at half-cell `sigma2_t = 272 + 2t` before frame `t`'s
  walk (one cell a frame along `+x1`, light's speed, from cell 136). Strengths `h = ln 2` (`2p = 1/2`) and `h = 2/512`
  (`2p = 3.8986e-3`), and `h = 0` (the free series).
- **Members** (block `(k0, k2)`, centre momentum `q*` a cell, its index `m* = q* 320 / (2 pi)` on the line's momenta
  `q_m = 2 pi m / 320`, `m = 0 .. 639`):

| member | block | `q*`, `m*` | `v1` | centre `X` (cells) | window `T` |
|---|---|---|---|---|---|
| first, with | `(0, 0)` | `pi/8`, 20 | `+1` | 136 (on the plane) | 144 |
| first, against | `(0, 0)` | `-pi/8`, 620 | `-1` | 152 | 32 |
| third, with | `(pi/4, 0)` | `pi/4`, 40 | `+3^(-1/2)` | 152 | 144 |
| third, against | `(pi/4, 0)` | `-pi/4`, 600 | `-3^(-1/2)` | 152 | 144 |
| rest | `(pi/2, pi/2)` | `pi/8`, 20 | `0` | 152 | 144 |

- **The packet** (NU-PASS-1's width over the line's own momenta): `c_j = exp(-dq_j^2 / (2 s^2))`, `dq_j = 2 pi j / 320`,
  `s = pi/8` a cell (NU-PASS-1's `exp(-j^2/8)` at `L = 32`), `j = -148 .. 148` (`c` at the cut `1.3e-12`), phase
  `e^(-i dq_j X)`. `u_j` is the band `e^(-i omega)` of `B(k0, q*, k2)` at `j = 0` (the `+1` vector of `nhat . sigma`, branch
  rule of NU-PASS-1's host), and outward from the centre each `u_j` is the eigenvector of `B(k0, q_(m*+j), k2)` with the larger
  overlap with `u_(j -+ 1)`, its phase set so that overlap is real and positive; where `B` is the identity to rounding
  (`max |B - (tr B / 2) 1| <= 16 eps` over its entries), `u_j = u_(j -+ 1)`. `B` is lane R's certified `sxr_block` in the
  lane L module (`L = 1`, base `(k0, q, k2)`, `B_0`), `q = (SX_TWO_PI m) / 320` with `m = (m* + j) mod 640`. The
  start in position: `psi(x, s) = sum_j e^(i q_(m*+j) x / 2) e^(-i dq_j X) c_j u_j(s)`, normalised; the kernel's VEC.
- **Dwell law** `D = (1/2) sum_j |c_j|^2 / (1 - v(q_(m*+j))) / sum_j |c_j|^2`, `v` paper 2's `v1` of the band at `(k0, q, k2)`
  (the factor `1/2`: the plane reads one of the two half-cell sublattices). Not defined for the first orbit's with member
  (`v = 1`).

## Observables (host arithmetic on RHO read back from the kernel)

- `w_t = Re rho[2 sigma_t][2 sigma_t] + Re rho[2 sigma_t + 1][2 sigma_t + 1]`, before frame `t`'s read; the take
  `Q = 2p sum_(t < T) w_t`, the expected number of `K1` outcomes in the pass.
- The weight taken `W = 1 - Tr(rho_T(h) rho_T(0))`, `rho_T(0)` the same member's free series on the kernel (pure, so this is
  `1 - <psi_T | rho_T(h) | psi_T>`).
- The take per frame of contact `N = Q / D` (`D = sum_t w_t` at `h = 0` to the disclosed six figures, so at first order
  `N = 2p` for every member).
- Printed beside, not staked (review finding 10): each member's `-ln(1 - W) / D` (the weight taken per frame of contact,
  beside NU-DOSE-1 A4's periodic rates), and the plane weight in each `sigma_y` sector, `w_t^+-` = `Re Tr(P+- M_t)`,
  `M_t` the site's block, `P+- = (1 +- sigma_y) / 2` (the flipped sector separates a second reading from a first one).

## Bars, derived

Each entry of RHO within `n eps t` after `t` frames (lane R's per-entry model, generous for lane L, whose entries pass
through at most four products a step). `w_t` is two entries: `2 n eps t`. `z_Q = 2p n eps T (T - 1)`: at `2p = 1/2`,
`T = 144`, `2.926e-9`; at `2p = 3.8986e-3`, `2.282e-11`; a difference `2 z_Q`. `W`: `sum_ij |rho_ij| <= n` for a density
matrix, so `z_W = n^2 eps (2T + 1) = 1.051e-7`, a difference `2.103e-7`. `N`: `z_Q / D` each; a difference
`z_Q (1/D_w + 1/D_a) = z_Q x 3.9248` (third orbit). The TIE branches are rounding floors.

## Lines (exactly one branch each)

- **P3-W, the take of one pass, third orbit, `h = ln 2`.** DOSE-WITH: `Q_with - Q_against > 5.853e-9`. DOSE-AGAINST:
  `< -5.853e-9`. TIE otherwise.
- **P3-R, the same at `h = 2/512`, a check of the instrument (its sign fixed by the disclosed sums within DL's scale).** DOSE-WITH: `> 4.563e-11`. DOSE-AGAINST: `< -4.563e-11`. TIE otherwise.
- **P3W-W, P3W-R, the weight one pass takes, third orbit, at `ln 2` and `2/512`.** WITH: `W_with - W_against > 2.103e-7`.
  AGAINST: `< -2.103e-7`. TIE otherwise.
- **P3N-W, P3N-R, the take per frame of contact, third orbit, at `ln 2` and `2/512`.** WITH: `N_with - N_against >
  3.9248 z_Q` (`1.149e-8`, `8.955e-11`). AGAINST: `< -3.9248 z_Q`. TIE otherwise.
- **P1-W, P1-R, the first orbit, at `ln 2` and `2/512`, checks with their outcome computed in the review.** The with member rides the plane (`v = 1`: one pass never ends);
  its take over 144 frames from the plane against the against member's whole pass (32 frames). WITH: `Q_with - Q_against >
  2 z_Q`. AGAINST: `< -2 z_Q`. TIE otherwise.
- **DL, the dose law, `h = 2/512`, a check of the instrument.** G-LAW: `|N_i / 2p - 1| <= 0.01833` for the third orbit's two
  members and the rest row. `0.01833 = (2c + 2p) 2 D_with`, `c = 1 - (1 - 2p)^(1/2)`: the first-order depletion scale (the
  read's two Kraus changes at their first order, over the with member's `2 D_with = 2.349` frames of contact counted on both
  sublattices); off the staked point the deviation `sum w(h) / sum w(0) - 1` is `0.41` of this scale at `h = 0.01` and at
  `h = 0.003` (review finding 5). NOT-G-LAW otherwise. Kill:
  NOT-G-LAW means lane L does not carry the record's dose law, and every other line is reported as a read of a faulted
  instrument. Printed beside: `Q_with / Q_against` against the packet's `D_with / D_against = 3.610` and the plane-wave
  limit `2 + 3^(1/2) = 3.732`.

Printed, not staked: the rest row's `Q`, `W`, `N`; each member's `D`; `w_t`'s peak and its frame.

**Forecast (counts zero).** P3-W: DOSE-WITH (dwell). P3W-W, P3W-R: WITH. P3N: none. Checks: DL G-LAW; P3-R DOSE-WITH;
P1-W AGAINST and P1-R WITH (the review's computation).

## The instrument

Lane L's module, unchanged. A new host `nu_pass2_run/pass2.mjs` on the processor builds each packet, runs `ol_line`,
`ol_pure`, `ol_read`, `ol_walk`, reads `w_t` (four entries) each frame and RHO whole at `T`, and computes the observables;
the free reference of G-FREE and G-WHOLE is the packet evolved in momentum by the module's own `B(q)` and written in position.
Driver `nu_pass2_run/run.sh`, one log, a marker line. Each stage a scheduler job: `~/.local/bin/grace-sched run --owner
holon --kind "c118 nu-pass2 <stage>" --peak 1 --priority low --wait 86400 --timeout 14400 -- nice -n 19 node pass2.mjs <stage>`.

## Gates, each with its plant (in this order; a red gate stops the run; no staked read is taken)

- **G-TIER.** The module's sha256 is lane L's; lane L's five tier gates (`run_gates.sh`) rerun green with every plant
  convicted. Plants: theirs.
- **G-RING, NU-DOSE-1 on lane L.** On a ring of `np = 32` (`L = 16`), NU-DOSE-1's third orbit members (`m = 2`, `m = 30`,
  start `|m> (x) u` with `u` the band of the fork's `B_m`, written in position), read at `sigma2 = 2b` then walked, 512
  frames, `h = 2/512`, `F(t) = <psi_0|rho_t|psi_0>` after frame `t`, `G` = minus the least-squares slope of `ln F`,
  `t = 64 .. 512`: `|G_L - G_R| <= z_G,L + z_G,R = 3.555e-12` for both members, `G_R` NU-DOSE-1's series run live on the
  fork, `z_G,R = 1.9243 n eps / 0.5 = 5.47e-14` (lane R's `F` reads one momentum's four entries), `z_G,L = 1.9243 n^2 eps /
  0.5 = 3.500e-12` (lane L's `F` sums `n^2` entries of a flat plane wave, `sum |psi_i||psi_j| = n`), `n = 64`; and lane L's
  `Delta_3` against the fork's live value and against NU-DOSE-1 A4's printed `-8.442279e-11` within `2 (z_G,L + z_G,R) =
  7.110e-12` (the printed precision, `5e-18`, within it). Printed beside: lane L's
  `G_with`, `G_against` against the printed `1.149279335e-4`, `1.149278490e-4`. Plant: lane L's series at `h (1 + 1e-6)`:
  convicted.
- **G-BAND.** Every packet's neighbour overlaps `|<u_(j -+ 1)|u_j>| >= 2^(-1/2)` (each choice unambiguous). Plant: the third
  with packet's `u_1` taken from the other eigenvector: its overlap falls under `2^(-1/2)`: convicted.
- **G-WHOLE.** Unread weight `<= 1e-12`: for every member but the first orbit's with member, on the free reference, the
  weight behind the plane at `t = 0` plus the weight ahead of it at `T` (the take this could add in the window is at most
  `2p T 1e-12 = 7.2e-11 < z_Q` at `ln 2`). Plant: the third with member's window at `T = 72`: convicted.
- **G-FREE.** At `h = 0`, every frame of every member's series: the kernel's `w_t` equals the free reference's within
  `n^2 eps max(t, 1)` (`3.638e-10` a frame). Plant: the reference's plane one cell on: convicted.
- **G-EDGE.** Every staked series and every frame: the weight within 8 cells of the right end of the line, and of the left
  end for every member but the first orbit's with member, is at most `1e-24` (so what an end removes moves `w_t` by at most
  `2 T (1e-24)^(1/2) = 2.9e-10 < n^2 eps`, inside G-FREE's bar). The first orbit's with member at `h > 0` sends its `K1`
  share left at exactly `-1` (review finding 2); what reaches the left end (cells 0 to 8) cannot move any read, because the
  walk moves at most one cell a frame and the plane, at cell `136 + t`, moves away from it at one cell a frame. Plant: the
  third with series with its centre at cell 304, 8 frames: convicted.
- **G-TRACE.** `|Tr rho_t - 1| <= n^2 eps max(t, 1)` for every staked series and frame (the first orbit's with member at
  `h = 0` only, by G-EDGE's light-cone argument). Plant: the trace with its largest
  diagonal entry scaled by `1 + 1e-6`: convicted.

## The read, twice

The read stage runs twice, in order, and the two runs' printed lines and the sha256 of every series' `w_t` bytes and final
RHO are compared; the results report both digests.

## Prior art

As in `NU_DOSE1_RESULTS.md`; the results note searches the single-pass dose of a moving detector before calling anything
new.
