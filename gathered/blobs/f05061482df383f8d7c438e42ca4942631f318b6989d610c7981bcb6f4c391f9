# NU-PASS-1 stake (FROZEN 2026-12-14): one pass of the moving read, at the derived strength, and the dose law

Campaign 118. **Frozen 2026-12-14, committed alone.** One adversarial review applied (`nu_pass1_prefreeze/REVIEW.md`, verdict
"do not freeze", thirteen findings, every one applied here in one pass; the draft as reviewed is
`nu_pass1_prefreeze/STAKE_DRAFT_before_review.md`). Written after NU-DOSE-1 and its amendment 4 were read
(`NU_DOSE1_RESULTS.md`, `NU_DOSE1_RESULTS_A4.md`) with every number in view: on the periodic block the rate per frame of
the third orbit's member against the read is the larger at the derived strength `lambda = 1`, of the member with it at
`lambda = 0.0078`. **What was already seen:** the reviewer's scalar band model off the staked point (other `L` and momenta)
gave first-order takes near `0.59` (with) and `0.16` (against) at `2p = 1/2`, and `Q (1 - v) = 2p` times the read weight to
about 1 %. Nothing has been run at this stake's parameter point.

witness: `ReadWidth.one_bit_iff` (the read writes one bit whole: width zero, `lambda = 1`), `Locks.antiparticle_frame`
(step 4: the read is its own CPT image), `TravelCPT.travel_transpose`, `StraightLine.step8_speeds`, `NuOrbits.three_orbits`.
The object read is the pair of members of an orbit under one read, never a lone pattern.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-HOMOG, M-VOLUME-SCALE, M-CONTROL-CANNOT-FAIL, M-PROVENANCE-OVERREACH,
M-IDLE-CALIBRATED-TIMEOUT (the scheduler's timeout of 14400 s is a ceiling on a job of seconds, not a reading of idle time). The sector
the plant acts on is the quantity its gate reads, and each plant's fault is nonzero in that sector (listed with each gate).
M-HOMOG: one plane of sites, the carrier uniform across it. M-VOLUME-SCALE: one box, `L = 32`; nothing is extrapolated in
`L`. M-CONTROL-CANNOT-FAIL: C1 fails if `Q_with <= Q_against`; PD fails as NOT-G-LAW. M-PROVENANCE-OVERREACH: the results
record the sha256 of the kernel, the driver and the host, and claim nothing about a file not hashed.

## The question

The record's dose law (`TABLE_ROWS1_NOTE.md`, section 2) is one pass: a read plane at light's speed spends `1 / (1 - v)` on a
pattern moving at `v` along its line, so the dose goes as `1 / g`. On a periodic block a plane wave is read at its share
every frame whatever its speed (NU-DOSE-1, line D). A packet meets the moving plane once per relative lap. This stake reads
one pass on the walk. **The take of one pass is forced by dwell at first order**: PD reads the record's dose law back on the
walk and is a check of the instrument, and P3's forecast follows from dwell. P3W and P3N read the walk beyond first order and
beyond dwell.

**The reading, fixed before the run** (as NU-DOSE-1): the member the read takes more from is the member whose mass the
orbit carries. The dose law makes the take of one pass the dose, so P3 is the reading's line.

## The carrier

- **Walk, block, read, plane:** NU-DOSE-1's (frame `[(0,1),(1,1),(2,2),(1,1),(0,1)]`; lane R's block with the plane across
  the middle axis, the fork `sxr_blockm` at `a = (0,1,0)`; channel A, `n = (1,0,1)/2^(1/2)`; the plane at
  `sigma2_b = 2b mod 2L`, read first, then the frame) at `L = 32`, dimension `n = 128`.
- **The members** at `L = 32`, base `k1 = 0`: first orbit block `(0,0)`, with `m* = 2` (`k1 = pi/8`, `v1 = +1`), against
  `m* = 62`; third orbit block `(pi/4, 0)`, with `m* = 4` (`k1 = pi/4`, `v1 = +3^(-1/2)`), against `m* = 60`; rest block
  `(pi/2, pi/2)`, `m* = 2`.
- **The packet:** `psi = sum_j c_j e_(m*+j) (x) u_(m*+j)`, `j = -6 .. 6`, `u_m` the band `e^(-i omega)` of `B_m` with one phase
  rule for all 13 (gate G-BAND), `c_j = exp(-j^2 / 8) e^(-i q_j x0)`, `q_j = 2 pi j / L`, normalised. **This stake's choices**,
  named. `x0 = 16` cells ahead of the plane's start, except the first orbit's with member, `x0 = 0` (it moves at the plane's
  speed and never meets a plane 16 cells away). The centre is measured from `rho_0`'s position-space diagonal and printed.
  Each packet puts `1/2` on each half-cell sublattice and the plane reads one; every take carries that `1/2` for both members.
- **One pass:** frames `t = 0 .. T1 - 1`, `T1 = ceil(L / (1 - v1))`: third with `76`, third against `21`, first against `16`,
  rest `32`. The first orbit's with member: `T = 512` frames (control C1).
- **Strengths:** the derived `h = ln 2` (`lambda = 1`, `2p = 1/2`) for P3, P3W, P3N and C1; `h = 2/512` for PD.

## Observables (host arithmetic on the state read back from the kernel each frame)

- `w_t = Tr(P_on(sigma_t) rho_t)`, `rho_t` before frame `t`'s read, `P_on(sigma) = |phi_sigma><phi_sigma| (x) 1`,
  `phi_sigma(q_m) = f^(1/2) e^(-i q_m sigma)`. The take `Q = sum_t 2p w_t`: the expected number of `K1` outcomes in the pass.
- The weight taken `W = 1 - <psi_t|rho_t|psi_t>` at `t = T1`, `psi_t` the packet evolved freely (`psi_t,m = B_m^t psi_0,m`,
  host arithmetic from the kernel's `B_m`): what the pass leaves of the pattern.
- The dwell-normalised take `N = Q g`, `g = 1 - v1`.

## Bars, derived

Each entry of `rho_t` within `n eps t` (NU-DOSE-1's model). `w_t` sums `n^2 / 2` same-spin products times `f`:
`|dw_t| <= n^3 eps t f / 2`; over `T1` frames `z_Q = 2p n^3 eps T1^2 f / 2 = 1.051e-8` at `2p = 1/2`, `T1 = 76`; a difference
`2 z_Q = 2.101e-8`. `W` within `z_W1 = n^2 eps T1 = 2.765e-10`, a difference `5.53e-10`. `N` within `g z_Q`, a difference
`2 x 1.578 x z_Q = 3.32e-8`. The TIE branches are dead in practice against differences near `0.4`; they stand as the
rounding floor.

## Lines (exactly one branch each)

- **P3, the take of one pass, third orbit, `h = ln 2`.** DOSE-WITH: `Q_with - Q_against > 2.101e-8`. DOSE-AGAINST:
  `< -2.101e-8`. TIE: otherwise. Kill: DOSE-AGAINST would mean the strong read's recounts reverse a dwell ratio near `3.7`.
- **P3W, the weight one pass takes, third orbit, `h = ln 2`.** WITH: `W_with - W_against > 5.53e-10`. AGAINST: `< -5.53e-10`.
  TIE: otherwise.
- **P3N, the take per unit dwell, third orbit, `h = ln 2`.** WITH: `N_with - N_against > 3.32e-8`. AGAINST: `< -3.32e-8`.
  TIE: otherwise.
- **PD, the dose law, one pass, `h = 2/512`, a check of the instrument.** G-LAW: `|N_with / N_against - 1| <= 0.02`
  (inclusive; `0.02` is twice the largest first-order deviation of `Q (1 - v)` from `2p` times the read weight in the review's
  off-point model, 1.2 %). NOT-G-LAW: otherwise. Kill: NOT-G-LAW means the instrument does not carry the record's dose law,
  and P3, P3W and P3N are reported as reads of a faulted instrument.

**Control C1 (printed, not staked).** The first orbit at `h = ln 2`: `Q_with` over 512 frames from `x0 = 0`, `Q_against` over
its pass. C1 fails if `Q_with <= Q_against`. Printed beside: the rest row's `Q`, `W`; every line at the other strength; each
packet's mean band speed `sum |c_j|^2 v1(k_j)` beside `v1`, and its centroid speed over the first 8 frames.

**Forecast (counts zero).** PD: G-LAW. P3: DOSE-WITH (dwell). P3W: WITH (dwell). P3N: no forecast. C1: holds.

## The instrument

Lane R's certified WebAssembly kernel (sha256 `6e83934a...`) and NU-DOSE-1's fork `fork.wasm` (sha256 `3920bcb8...`, its
gates green in NU-DOSE-1), unchanged. A new host `nu_pass1_run/pass1.mjs` on the processor builds each packet, runs
`sxr_read` and `sxr_walk`, reads `rho_t` back from the kernel's RHO area each frame, and computes the observables. Each stage
a scheduler job: `~/.local/bin/grace-sched run --owner holon --kind "c118 nu-pass1 <stage>" --peak 2 --priority low
--timeout 14400 --wait 86400 -- nice -n 19 node pass1.mjs <stage> <kernel dir>`.

## Gates, each with its plant (a red gate stops the run; no staked read is taken)

- **G-CERT.** NU-DOSE-1's seven gates rerun green with their plants convicted, plus its G-REF and G-MODE on the three
  `L = 32` blocks. Plants: theirs.
- **G-FREE.** At `h = 0`, every frame of every series: the kernel's `w_t` equals the host's free `w_t` (from `psi_t`) within
  `n^2 eps t`. Plant: the host's reference with the plane one cell on: convicted.
- **G-ONE-PASS.** On the host's free `w_t` over each pass window (not C1's with member), exactly one interior local maximum
  (`w_(t-1) < w_t >= w_(t+1)`) exceeds one tenth of the window's peak. Plant: the third with member's window at `1.75 T1`
  frames, which holds the second crossing at relative travel `3L/2`: two such maxima: convicted.
- **G-BAND.** All 13 band vectors of each packet come from one branch of the phase rule (`nhat_z > -1/2`: first component real
  and positive). Plant: the packet with its centre vector taken from the other branch: mixed branches: convicted.
- **G-TRACE.** `|Tr rho_t - 1| <= n^2 eps t` for every staked series and frame. Plant: the trace with the largest diagonal entry
  scaled by `1 + 1e-6`: convicted.

## Prior art

As in `NU_DOSE1_RESULTS.md`; the results note searches the single-pass dose of a moving detector before calling it new.
