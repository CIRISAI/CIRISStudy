# KEPT-READ-1 stake (FROZEN 2026-12-15): the third pair's take on the beat with one reader kept across it

witness: step 3 (`StraightLine.step3_thirds`, the thirds), step 8 (`StraightLine.step8_speeds`; PERIOD-SPEEDS-1, the speeds
of the returning patterns on the frame and on the beat), `NuOrbits.three_orbits` (the third orbit's pair), `CubeWalk.lean`
(`beat_three_cells`: three frames in a row with the axes turned), `ReadStack.lean` (`turn_step`, `kept_three_thirds`,
`fresh_two`, `fresh_three_thirds`). Campaign 118. The research lead's word on 2026-12-15: reading (A). Reviewed once
(`kept_read1/REVIEW.md`); fixes applied in one pass.

## What this reads, and what it does not

The rows are the frame rows' momenta carried onto the beat (reading (A)). They are not returning patterns of the beat:
the third pair never returns (beat cosine `-(1 + 2 sqrt 2)/4`, `kept_read1/BEAT_ROWS.md`), and the rest row moves at a
third of light's speed there. The dose run (NU-DOSE-1) took more from the third pair's member at `k1 = +pi/4`, at a frame's
third of the bit, on one frame repeated with a fresh reader each frame. This line reads, after two changes of regime at
once (three stacked frames with the axes turned, and one reader kept across the beat), which member of the same pair of
momenta the take favours. On the beat the `k1 = +pi/4` member moves against the read (`-0.119136`), so the take is printed
under both namings. The line does not read the rule on the beat, and a branch here is not a statement that the dose run's
sign survives. Two lines printed beside separate the two changes.

**What was already seen.** NU-DOSE-1 (results and amendments 4, 5, 7, 8): on one frame repeated with a fresh reader each
frame, the window `lambda` from `0.0056998` to `0.6242268`; at `lambda = 0.1339746` (a third of the turn) `Delta_3 =
-1.553700760e-6`, WITH. `BEAT_ROWS.md` (`beat_rows.out`): on the beat the `k1 = +pi/4` member moves at
`(-0.119136, -0.119136, -0.143809)`, the `k1 = -pi/4` member at `(-0.119136, +0.119136, +0.143809)` (band of `arccos` of
the beat's cosine); the fast pair at `(0, +-1, 0)`. The review's symbolic checks (`REVIEW.md`). No read on the beat
carrier and no read with a kept reader.

## The carrier

- **The beat.** Frames `r = 0, 1, 2` (`StraightLine.frame r`, the axes turned one place each); frame `b` of the run is
  frame `b mod 3`, `b = 3 t + r` in beat `t`. Three blocks `B^r_m`, each lane R's density block of frame `r` with the plane
  across the middle axis (`sxr_blockm` at `a = (0, 1, 0)` with frame `r`'s sub-steps), `L = 16`, base `k1 = 0`, `n = 64`.
- **The plane** moves at light's speed along `+x1`: `sigma2_b = 2b mod 2L` at frame `b`, spin axis `n = (1, 0, 1)/2^(1/2)`,
  as NU-DOSE-1.
- **The members**, each the band `e^(-i omega_b)` of the beat matrix `B^2_m B^1_m B^0_m` at its index (the beat's own
  eigenvector at the momentum; beat cosine `-0.957107` at the third pair and `0.382683` at the first, so no band is
  degenerate):

| pair | block `(k0, k2)` | `k1` | `m` | velocity on the beat, along the line |
|---|---|---|---|---|
| third | `(pi/4, 0)` | `+pi/4` (the rule's `12 + 6 sqrt 3` on the record) | `2` | `-0.119136` |
| third | `(pi/4, 0)` | `-pi/4` | `30` | `+0.119136` |
| first (control) | `(0, 0)` | `+pi/8` (`g = 0` on the frame) | `1` | `+1` |
| first | `(0, 0)` | `-pi/8` (the lightest on the frame) | `31` | `-1` |

The pair is matched by `k1 -> -k1` on one block with the same band. On the beat it is not the walk's CPT image (the beat
is not a palindrome: its CPT image is the reversed product transposed, and `k1 -> -k1` also turns `v2`); the distance
between the beat at `-k1` and the CPT image of the beat at `+k1` is printed.

**Naming.** Printed both ways for every line: by the sign of `k1`, and by the direction each member moves on the beat. The
staked branch is stated by `k1`: under reading (A) the rule's masses attach to the momenta, and the dose run's result was
stated by `k1`.

## The reader: one reader kept across the beat

A reader bit starts in `|0>` at the beat's start. At each frame `r` of the beat the read is the record's dilation of
channel A (`ReadWidth`; `NU_DOSE1_STAKE.md`, C1's Kraus operators): `U = exp(-i theta A_r (x) sigma_x)`, `A_r = P_on(r) s_n`
(`P_on(r)` the plane's sites at frame `r`, `A_r^2 = P_on(r)`), `theta = pi/12`; then frame `r`. At the beat's end the reader
is traced and leaves with its record; the next beat starts with a fresh reader in `|0>`. Three turns of `pi/12` make the
quarter turn (`ReadStack.kept_three_thirds`) for amplitude read three times with one sign of `s_n` (`turn_step` holds for
a fixed eigenvalue): that amplitude's record is a whole bit at the beat. Amplitude read once or twice, or with opposite
signs at two frames, holds a partial record; the frames do not commute with the reads, so `W_+-` is not
`e^(-+ 3 i theta S)`.

**Its exact form on the kernel: the even mixture of two walks.** Every coupling is through `sigma_x`, so the reader's
`sigma_x` basis `|+>`, `|->` is kept through the beat, and `|0> = (|+> + |->)/2^(1/2)`. With `A^2 = P_on`,
`exp(-i theta A (x) sigma_x) = P_off (x) 1 + cos theta P_on (x) 1 - i sin theta A (x) sigma_x`, so on `|+->` the frame-`r`
read is the walker's unitary `V^r_+- = P_off + P_on e^(-+ i theta s_n) = K0 -+ i K1`, `K0 = P_off + cos theta P_on`,
`K1 = sin theta P_on s_n` (channel A at `2p = sin^2 theta`). The frames do not act on the reader, so the beat is
`sum_s W_s (x) |s><s|`, `W_+- = F2 V^2_+- F1 V^1_+- F0 V^0_+-`, and tracing the reader gives exactly
`rho -> (1/2)(W_+ rho W_+^dag + W_- rho W_-^dag)`. A fresh reader each frame is instead, frame by frame,
`(1/2)(V_+ rho V_+^dag + V_- rho V_-^dag) = K0 rho K0^dag + K1 rho K1^dag`: channel A (`sxr_read`) at
`h = -ln cos^2 theta = 0.0693365`, `lambda = 1 - cos 2 theta = 0.1339746`, amendment 8's `h_T`.

## Definitions fixed before any run

- `T = 171` beats (513 frames). `F(t)`: the fidelity with the start after `t` beats, at the beat's end after the mixture.
  `G`: minus the least-squares slope of `ln F(t)` over `t = 22 .. 171` beats, a rate per beat; it is defined whether or not
  the member returns (the start is an eigenvector of its beat matrix and `F` ignores the phase).
- `Delta_3K = G(k1 = -pi/4) - G(k1 = +pi/4)`; `Delta_1K = G(m = 31) - G(m = 1)`.
- **Bar, derived.** On each branch a beat is three turns and three frames; each `sxr_turn` (a two-sided product with
  `V`) and each `sxr_walk` is counted at NU-DOSE-1's `n eps`, so `6 n eps` a beat a branch, and the mixture's one addition
  at `eps`. Rounding moves `ln F(t)` by at most `(6 n + 1) eps t / F_min` after `t` beats; the slope over beats 22 to 171
  moves by at most `1.930086` times the per-beat bound (`sum |t - tbar| t / sum (t - tbar)^2` over that window).
  `z_G = 1.930086 (6 n + 1) eps / F_min`, `n = 64`, `eps = 2^-52`, `F_min` the smaller of the pair's two least `F` over
  beats 1 to 171 (G-RANGE refuses below `0.25`). At `F_min = 0.5`, `2 z_G = 6.5999e-13` (corrected from a slip, `6.6343e-13`, in the freeze commit f520bbae, before any code or read).

## The staked line, M3K (exactly one branch fires)

- **NOT-READ:** a gate red, a replay differing, or the two reads of the stage differing in a byte.
- **PLUS:** none of those, and `Delta_3K < -2 z_G`: the walk takes more from the `k1 = +pi/4` member (on the beat, the
  member moving against the read).
- **MINUS:** none of those, and `Delta_3K > 2 z_G`: the walk takes more from the `k1 = -pi/4` member (on the beat, the
  member moving with the read).
- **TIE:** none of those, and `|Delta_3K| <= 2 z_G`.

**Control, C1K.** The first pair on the beat with the kept reader: `Delta_1K > 2 z_G1` (`z_G1` from the first pair's
`F_min`), the member at `k1 = -pi/8` taken more, as C1 at every strength read on the frame. A failing C1K is reported
beside the branch and voids no branch.

**Beside, deciding nothing, each with its bar:** (i) the beat with a fresh reader each frame, through the certified
`sxr_read` (the stacked frames alone); (ii) one frame repeated (frame 0 at each place) with the kept reader (the kept
reader alone); (iii) every `Delta` under both namings and as 64-bit hex; (iv) the CPT distance above.

**Forecast (counts zero).** PLUS.

## The instrument and the tier

A fork of lane R's certified WebAssembly kernel (sha256 `6e83934a...`), on NU-DOSE-1's fork (`kernel/e0_blockm.wat`,
`sxr_blockm`), with two new fragments on pages of their own: `sxr_turn(place, sign, c, s)`, the density update
`rho -> V rho V^dag`, `V = P_off + P_on (c - sign i s s_n)` on the plane at `place`; and `sxr_mixb`, the copy of a density
block and the average of two, written `0.5 * (a + b)`. The host passes `c = Math.cos(Math.PI / 12)` and
`s = Math.sin(Math.PI / 12)` as f64. The certified `sxr_walk`, `sxr_read`, `sxr_fid` are unchanged. The referee is lane R's
Rust `walkr` in kernel mode (`engine/crates/holon-kernel-ref`, BREAK-RANK-ONE-1 amendment 1), extended with the same two
operations, the same arithmetic in the same order; "bit for bit" means equal 64-bit words on every entry. A Node host and
driver on the processor, each stage one scheduler job; the staked stage read twice, its two logs compared byte for byte
(lines starting `grace-sched` removed). The instrument is built after this stake freezes.

## Gates, each with its plant (a red gate stops the run; no staked read is taken)

- **G-FORK.** Every function body of the fork other than the two new fragments is byte-equal to NU-DOSE-1's fork;
  NU-DOSE-1's G-FORK and G-REF rerun green. Plant: a fork with one byte of `sxr_read`'s body changed: convicted.
- **G-BEAT (convicts one frame repeated).** The three blocks `B^r_m` at `a = (0, 1, 0)` are each bit-equal to the certified
  `sxr_block`'s at frame `r`'s sub-steps and shifted momenta; the beat matrix at the third pair has cosine
  `-(1 + 2 sqrt 2)/4` within `40 eps`. Plant: the carrier with frame 0 at all three places: cosine `-1`, against
  `-0.957107`: convicted.
- **G-TURN.** `sxr_turn` and `sxr_mixb` bit-equal to the Rust referee on 32 drawn density blocks, places and signs. Plants:
  the referee with `sign -> -sign` in `sxr_turn`; the referee's mixture with weights `1` and `0`: each convicted.
- **G-SERIES.** One whole series of 6 beats on the third pair, fork against referee, in order, every `F` bit-equal. Plant:
  frames 1 and 2 swapped in the fork's schedule: convicted.
- **G-PLACE.** The plane's place at frame `b = 3 t + r` is `sigma2 = 2b mod 2L`, checked on the fork's stored place at every
  frame of G-SERIES. Plant: the place shifted by one cell: convicted.
- **G-KEPT (convicts a reader reset every frame).** With the frames replaced by the identity and the plane held at one
  place, one beat of the kept reader on the member's start equals the closed form
  `(1/2)(e^(-3 i theta S) rho e^(3 i theta S) + e^(3 i theta S) rho e^(-3 i theta S))`, `S = P_on s_n`, within `10 n eps`.
  Plant: the average taken every frame (a reader reset every frame): weights `sin^2 3 theta = 0.5` against
  `(1 - cos^3 2 theta)/2 = 0.1752`: convicted.
- **G-MIX.** The mixture is taken once a beat, at the beat's end. Plant: the reader kept across two beats (the mixture every
  second beat), against G-KEPT's closed form over two beats with a fresh reader each beat: convicted.
- **G-FRESH.** On one input density, one step of the two-sign average of `sxr_turn` equals one step of `sxr_read` at
  `h = -ln cos^2 theta`, every entry within `10 n eps`. Plant: `theta = pi/6` on the turn side only: convicted.
- **G-REPLAY-A8.** Through the certified `sxr_read` on one frame repeated (`T = 512`, fit 64 to 512, amendment 8's host
  path), `Delta_3` at `h_T` equals amendment 8's `-1.553700760e-6` bit for bit (`beba11180d57c800`). Plant: `h = 2 h_T`:
  convicted.
- **G-MODE.** Each member's start is an eigenvector of its beat matrix within `64 eps`. Plant: the frame's band in place
  of the beat's at the third pair: convicted.
- **G-RANGE.** Every staked series has `F(t) >= 0.25` over beats 1 to 171. Plant: `theta = pi/4`: convicted.
- **G-ZERO.** At `theta = 0` every member's `F(t) = 1` within `(6 n + 1) eps T` over 171 beats. Plant: `theta = pi/12`:
  convicted.

Nothing is run before the freeze.

## Prior art

As NU-DOSE-1. The dilation of a dephasing channel into a coupling with an ancilla, and the mixture of two unitaries it
gives for a kept ancilla, are standard (Nielsen and Chuang, chapter 8, operator-sum and environment representations), a
convergent finding; `PRIOR_ART.md` is read for it before any page calls it new.
