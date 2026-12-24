# NU-DOSE-1 stake (FROZEN 2026-12-14): which member of the third orbit the moving read takes more from, and the dose law

Campaign 118 (with 136's run (d)). **Frozen 2026-12-14, committed alone.** One adversarial review applied
(`nu_dose1_prefreeze/REVIEW.md`, verdict "do not freeze", ten findings, every one applied here in one pass; the draft as
reviewed is `nu_dose1_prefreeze/STAKE_DRAFT_before_review.md`). Written after `NU_MEMBER_NOTE.md` (branch
`unify/nu-member-paid`) with every number of that note in view. **What was already seen:** the reviewer's density-matrix
model off the staked point (other `L`, `h` and momenta; numbers in the review) gave, for the third orbit, a difference of
rates of one sign growing as about `h^2.8`, and for the first orbit the comoving result below. No instrument exists for
this stake and nothing has been run at its parameter point.

witness: `Locks.antiparticle_frame` (step 4: the read is its own CPT image), `TravelCPT.travel_transpose` (the walk's CPT is
the half-turn about the middle axis), `StraightLine.step8_speeds` (the speeds of the returning patterns), `NuOrbits.three_orbits`
(the rule's five rows in three orbits for a read across the middle axis). The object read is the pair of members of an orbit
under one read, never a lone pattern; the read is across the middle axis because `NuMember.rule_line_middle` puts it there.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-HOMOG, M-VOLUME-SCALE, M-CONTROL-CANNOT-FAIL, M-PROVENANCE-OVERREACH. The sector the
plant acts on is the quantity its gate reads, and each plant's fault is nonzero in that sector: G-FORK reads the matrices
`B_m` at `a = (1,1,1)` and its plant flips one stored entry; G-REPLAY reads the fidelity series and its plant moves one
plane; G-REF reads `B_m` at `a = (0,1,0)` and its plant adds `q` on axis 0 as well; G-CPT reads the transpose relation and
its plant drops the transpose; G-MODE reads the return at the period and its plant moves the momentum; G-RANGE reads `F(512)`
and its plant raises `h`; G-ZERO reads `F` and its plant turns the read on. M-HOMOG: the read is local, one plane of sites,
and the carrier is uniform across it. M-VOLUME-SCALE: one box, `L = 16`; nothing is extrapolated in `L`.
M-CONTROL-CANNOT-FAIL: lines C1 and D are controls and are named so; the one staked line, M3, has three live branches.
M-PROVENANCE-OVERREACH: the results record the sha256 of the kernel, the driver and the host for every read, and claim
nothing about a file not hashed.

## The question

The rule `4 / (1 - v)^2` writes the third orbit's light mass from the member moving with the read (`22.392`), the member
with the larger dose `1 / g`. `NU_MEMBER_NOTE.md`: no statement on the record sets which member that is. This stake reads
the walk: under one read moving at light's speed, which member of the third orbit does the read take more from?

**The reading, fixed before the run.** The record's dose law (`TABLE_ROWS1_NOTE.md`, section 2): the dose a pattern takes
from the read sets its coupling to the heavy state, and the seesaw makes the light mass the coupling squared over the heavy
mass. So the member the read takes more from is the member whose mass the orbit carries. The take is read as the rate `G`
of the fidelity with the start.

## The carrier

- **The walk:** the frame `[(0,1), (1,1), (2,2), (1,1), (0,1)]` (axis, half-cells), start 0, paper 2's `U(k) = ABCBA`,
  `cos omega = c1 c2 c3`. Axis 1 is the middle axis (spin matrix `sigma_y`).
- **The block:** lane R's density block with the plane **across the middle axis**: `B_m` is the frame at
  `(k0, k1 + q_m, k2)`, `q_m = 2 pi m / L`, `m = 0 .. 2L - 1`, `L = 16`, base `k1 = 0`, dimension `n = 4L = 64`. The block spans
  `4 pi` in `k1` and `B_{m+L} = B_m` (the four plane waves of a class, paper 2).
- **The read:** channel A (C1: `K0 = P_off + (1 - 2p)^(1/2) P_on`, `K1 = (2p)^(1/2) P_on s_n`, `2p = 1 - e^-h`) on the
  plane `x1 = sigma`, `f = 1/(2L)`, `phi(q_m) = f^(1/2) e^(-i q_m sigma)`. At even `sigma2` the plane reads one half-cell
  sublattice of the two along axis 1. Spin axis `n = (1, 0, 1) / 2^(1/2)`: step 4 needs `s_n` kept by CPT, which is complex
  conjugation in lane R's basis (`s_n = [[n2, n0 - i n1], [n0 + i n1, -n2]]`), so `n_y = 0`; the in-plane direction is the
  record's read axis `(1,1,1)/3^(1/2)` (`held_reads.rs`) with its `y` part removed. **This stake's choice**, named.
- **The plane moves at light's speed along `+x1`:** `sigma2_b = 2b mod 2L` (half-cells) at frame `b`. Once a frame, read
  first, then the frame. `T = 512` frames.
- **The members**, each the band `e^(-i omega)` of its block's own `B_m`, velocity by paper 2's
  `v_a = sin k_a c_b c_c / sin omega`; each against member is its with member's CPT image, same band:

| orbit | block `(k0, k2)` | with (`v1 > 0`) | against (`v1 < 0`) | period | `g` with, against |
|---|---|---|---|---|---|
| first | `(0, 0)` | `m = 1`, `k1 = pi/8`, `v1 = +1` | `m = 31` (`= -pi/8 + 4 pi`), `v1 = -1` | 16 | `0`, `2` |
| third | `(pi/4, 0)` | `m = 2`, `k1 = pi/4`, `v1 = +3^(-1/2)` | `m = 30` (`= -pi/4 + 4 pi`), `v1 = -3^(-1/2)` | 6 | `1 - 3^(-1/2) = 0.4226`, `1 + 3^(-1/2) = 1.5774` |
| rest | `(pi/2, pi/2)` | `m = 1`, `v1 = 0` | | 4 | `1` |

## Definitions fixed before any run

- `F(t)`: the fidelity with the start after `t` frames. `G(h)`: minus the least-squares slope of `ln F(t)`, `t = 64 .. 512`.
- `Delta_3(h) = G_against(h) - G_with(h)` on the third orbit; its order `p = log2 (Delta_3(h) / Delta_3(h/2))` and
  `p' = log2 (Delta_3(h/2) / Delta_3(h/4))`, `h = 2/512`.
- `a(h) = (4 G(h/2) - G(h)) / h`; `A = (4 a(h/2) - a(h)) / 3`; `r = |a(h) - A|`.
- D-LAW value `D = f (1 - f c^2)`, `c = n . nhat`, `nhat = u^dag sigma u`: one frame of read then walk costs a plane wave
  `2p f (1 - f c^2)`, later returns are `O(p^2)`. It has no `v` in it, and `D_with = D_against` (CPT flips only `nhat_y`).

**Bars, derived.** Rounding moves `ln F(t)` by at most `n eps t / F_min` after `t` frames (`n eps` a frame,
BREAK-RANK-ONE-1's model, over `F >= F_min`); a least-squares slope over `t = 64 .. 512` moves by at most
`1.9243` times the per-frame bound (`sum |t - tbar| t / sum (t - tbar)^2 = 1.9243`). With `F_min = 0.5` (gate G-RANGE),
`z_G = 1.9243 n eps / 0.5 = 5.4691e-14` (`n = 64`, `eps = 2^-52`), and a difference of two rates `2 z_G = 1.0938e-13`.
`z_R = 5 z_G / h = 7.0005e-11`; `A` within `3 z_R`. `z_W = n eps T = 7.276e-12`.

## The staked line (exactly one branch fires)

- **M3, the third orbit, at `h = 2/512`.** DOSE-WITH: `Delta_3 < -2 z_G` (the read takes more from the member moving with
  it: the rule's assignment, `w = 1`, read by the walk). DOSE-AGAINST: `Delta_3 > 2 z_G` (the walk takes more from the member
  against it: the third at `12 - 6 sqrt 3`). TIE: `|Delta_3| <= 2 z_G`. Printed beside: `p`, `p'`, and `Delta_3` at `h/2`, `h/4`.

## Controls (printed, not staked)

- **C1, the first orbit.** The with member's dispersion is exactly linear at the plane's speed (`B = exp(-i k1 sigma_y)`):
  the plane reads the same comoving site every frame and empties it, so `F_with` levels off and
  `G_with < G_against`. Forecast WITH-STANDS. On a periodic block the comoving member's take saturates; the heavy state's
  "read never leaves it" is a single-pass statement, which this block does not hold. C1 fails if `Delta_1 <= 2 z_G`
  (`G_with >= G_against - 1.0938e-13`).
- **D, the dose law and the extrapolation.** Forecast FLAT: `|A_i - D_i| <= r_i + 3 z_R` for the third orbit's two members,
  so the first-order take has no `1 / g` on a periodic block (MOVING-READ-1's B-NOT-G); the ratio `2 + 3^(1/2)` is printed
  beside. D fails if `|A_i - D_i| > r_i + 3 z_R` for either member; a failing D is a fault of the extrapolation, reported
  as such.
- `F` at every multiple of each member's period; `G` and `A` of the rest row.

**Forecast (counts zero).** M3: DOSE-WITH. C1: WITH-STANDS. D: FLAT.

## The instrument

A fork of lane R's certified WebAssembly kernel (sha256 `6e83934a...`, as BREAK-RANK-ONE-1 amendment 1 binds it), on its
own fragment: `sxr_blockm(L, k, place, n, a0, a1, a2)`, lane R's `sxr_block` with `q_m` multiplied by `a_i` on axis `i`
(`a = (1,1,1)`: the certified block; `a = (0,1,0)`: the plane across the middle axis); `q 1.0 = q` and `k + q 0.0 = k`
exactly. Walk, read and fidelity: lane R's certified `sxr_walk`, `sxr_read`, `sxr_fid`, unchanged. A Node driver and host on
the processor, through the scheduler, one job at a time. The host computes `q_m` as the kernel does:
`(SX_TWO_PI m) / L` (multiply, then divide), then `k1 + q_m`; at `m = 0`, `q = +0.0`.

## Gates, each with its plant (a red gate stops the run; no staked read is taken)

- **G-FORK.** The fork's `sxr_blockm` at `a = (1,1,1)` returns `B_m` bit-equal to the certified `sxr_block` on 6 blocks
  (V-C at `L = 12`, 3 drawn `k`; the frame at `L = 16`, 3 drawn `k`), and every function body of the fork other than the new
  fragment's is byte-equal to the certified kernel's. Plant: a fork whose new block stores one entry of `B_0` with its sign
  flipped: convicted (differs at `m = 0`).
- **G-REPLAY.** One fidelity series of 64 frames (lane R's `S` request) at `a = (1,1,1)` is byte-equal on the fork and on the
  certified kernel, at V-C `L = 12` (one drawn `k`) and at the frame `L = 16` (one drawn `k`). Plant: the fork's series with
  the plane at frame 0 moved by one cell: convicted.
- **G-REF.** At `a = (0,1,0)`, every `B_m` of the three staked blocks is bit-equal to the certified `sxr_block`'s `B_0` at base
  `(k0, k1 + q_m, k2)`. Plant: a fork at `a = (1,1,0)` read against the same values: convicted (differs at some `m != 0`).
- **G-CPT.** For each staked member, the certified `sxr_block`'s `B_0` at base `(k0, -k1, k2)` (exact negation) equals the
  transpose of its `B_0` at `(k0, k1, k2)` within `80 eps` per entry (two products of five turns, each turn's sine and cosine
  within one ulp and each of the four quaternion products within `7 eps`: `5 + 35 = 40 eps` each). Plant: the same check
  without the transpose: convicted.
- **G-MODE.** Each member's `B_m^P = 1` within `64 eps` at its period `P` and not at any smaller divisor of `P`; its start
  vector's `v1` from paper 2's formula has the table's sign and size within `1e-12`. Plant: the third orbit's with member at
  `m = 3`: convicted (no return at 6).
- **G-RANGE.** Every staked series has `F(512) >= 0.5` (the bar's `F_min`). Plant: the same series at `h = 1`: convicted.
- **G-ZERO.** At `h = 0` every member's `F(t) = 1` within `z_W` for 512 frames. Plant: the same at `h = 2/512`: convicted.

## Prior art

Discrete-time walks with antiparticles: D'Ariano, Mosco, Perinotti and Tosini, arXiv:1603.06442; Mlodinow and Brun,
arXiv:1802.03910 (search summaries, `NU_MEMBER_NOTE.md`). The walk is Cedzich, Joye, Werner and Werner's (paper 2). The
seesaw: Minkowski; Gell-Mann, Ramond and Slansky; Yanagida; Mohapatra and Senjanovic. The comoving depletion of C1 is
checked against `PRIOR_ART.md` in the results.
