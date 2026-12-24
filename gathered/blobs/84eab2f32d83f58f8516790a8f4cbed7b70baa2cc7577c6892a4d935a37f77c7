# HOP-READ-1 stake (FROZEN 2026-12-15): the third pair's take on the beat, the reader turned at every hop

witness: `ReadLeak.hop_keep` (a hop followed by a read), `CompoundKeep` (the beat's fifteen hops, each kept),
`CubeWalk.frame_in_cell` (the frame's path through its cell), `ReadStack.kept_three_thirds`, `NuOrbits.three_orbits`.
Campaign 118. Follows KEPT-READ-1 (`KEPT_READ1_RESULTS.md`, MINUS at the once-a-frame placement). The research lead's word
on 2026-12-15: placement (F) staked, (H) beside.

## What this reads, and what it does not

The rows are the frame rows' momenta carried onto the beat (reading (A), as KEPT-READ-1): not returning patterns of the
beat. The line reads which member of the third pair the walk takes more from when one reader, kept across the beat, is
turned after every one of the beat's fifteen hops, and the read's plane follows the forward piece's middle-axis coordinate
(`CubeWalk.pos`) hop by hop, one cell a frame as the record's line. It does not
read the rule on the beat.

**What was already seen.** NU-DOSE-1 (results and amendments 4, 5, 7, 8); KEPT-READ-1's results: at the once-a-frame
placement (turn before the frame, plane at `2b`), `Delta = +1.594597e-4` (`3f24e6948982e840`), MINUS; beside, the beat with
a fresh reader each frame `-9.03e-5` (PLUS), one frame repeated with the kept reader `+6.48e-4` (MINUS); C1K holds; the CPT
distance `1.7e-15`. `BEAT_ROWS.md`. No read with a turn at every hop.

## Fixed by the record

- **The order: a hop, then the read.** "a hop followed by a read along the spin's own direction keeps
  `1 - (1 - s^2) sin^2 theta`" (`CompoundKeep`, header, on `ReadLeak.hop_keep`). At each hop `h = 0 .. 14` of the beat: the
  hop's block, then the reader's turn. (NU-DOSE-1 and KEPT-READ-1 read first, then the frame, `NU_DOSE1_STAKE.md`, line 50;
  the once-a-frame value beside is replayed in that order.)
- **The plane's place: with the front.** "the keystone's read is a plane keeping the walk's front speed"
  (`TABLE_ROWS1_NOTE.md`, line 40). Read at the hop, the plane follows the forward piece's middle-axis coordinate (`CubeWalk.pos`):
  it advances by the hop's size in half-cells at each middle-axis hop and is still at the others. After hop `h` of beat `t` it is at
  `sigma2 = (6 t + c_h) mod 2L`, `c_h` the middle-axis half-cells of hops `0 .. h`: `c = 0, 1, 1, 2, 2, 3, 3, 3, 3, 4, 4,
  4, 6, 6, 6` (frame 0 `+1` after hops 1 and 3; frame 1 after hops 5 and 9; frame 2 `+2` after hop 12); at each frame's end
  it is at `2b + 2`, one cell a frame, as the record's `2b`. The turn after frame `b`'s last hop sits where the record reads
  before frame `b + 1`; frame 1's first read is at `2b + 1`; the kept reader's beat holds the turn at `6 (t + 1)` and none at
  `6 t` (one hop later than KEPT-READ-1's window). Each start is a single-`m` eigenvector and the hops are diagonal in `m`, so
  a common shift of every place leaves `F` unchanged; the read is carried by the spacing of the places. An odd `sigma2` reads the other half-cell sublattice along the
  middle axis (`NU_DOSE1_STAKE.md`, the read: "at even `sigma2` the plane reads one half-cell sublattice of the two");
  `phi(sigma2)` takes any integer `sigma2` unchanged (`r = (m sigma2) rem_euclid 2L`), and G-TURN draws odd and even places
  and holds the fork bit for bit with the referee there.

## The carrier

- **The hops.** The beat's sub-steps `h = 0 .. 14` (`StraightLine.beat`: frames 0, 1, 2 with the axes turned). Fifteen
  blocks `B^h_m`, each lane R's density block of the one-hop sub-step list `[(axis_h, size_h)]` with the plane across the
  middle axis (`sxr_blockm` at `a = (0, 1, 0)`), `L = 16`, base `k1 = 0`, `n = 64`. On both staked blocks `k2 = 0`, so every
  axis-2 hop is the identity (its turns act with no axis-2 motion); every odd-size middle-axis hop has `B^h_{m+L} = -B^h_m`.
- **The members**, as KEPT-READ-1: the band `e^(-i omega_b)` of the beat matrix (the product of the fifteen hop blocks, the
  newest on the left) at the index; third pair at block `(pi/4, 0)`, `m = 2` (`k1 = +pi/4`, on the beat moving at
  `-0.119136` along the read) and `m = 30` (`k1 = -pi/4`, `+0.119136`); first pair at `(0, 0)`, `m = 1` and `31`.
- **The reader.** A reader bit in `|0>` at the beat's start, turned after each hop by `theta_h = pi/60` (equal shares;
  fifteen turns make the quarter turn, `ReadStack.kept_stack` at `n = 15`, `theta = pi/60`, overlap `cos (pi/2) = 0`, for
  amplitude read at all fifteen places with one sign), traced
  at the beat's end; a fresh reader at the next beat. Exact form (KEPT-READ-1's derivation, per hop):
  `rho -> (1/2)(W_+ rho W_+^dag + W_- rho W_-^dag)`, `W_+- = V^14_+- B^14 ... V^0_+- B^0`, `V^h_+- = P_off + P_on(h) e^(-+ i theta_h s_n)`
  on the plane at hop `h`'s place.

## Definitions fixed before any run

- `T = 171` beats. `F(t)`: the fidelity with the start at beat `t`'s end, after the mixture. `G`: minus the least-squares
  slope of `ln F(t)` over beats 22 to 171. `Delta_3H = G(k1 = -pi/4) - G(k1 = +pi/4)`; `Delta_1H = G(m = 31) - G(m = 1)`.
- **Bar, derived.** On each branch a beat is fifteen hops and fifteen turns, each at NU-DOSE-1's `n eps`: `30 n eps` a beat
  a branch, and the mixture's addition at `eps`. `z_G = 1.930086 (30 n + 1) eps / F_min`, `n = 64`, `eps = 2^-52`, `F_min` the
  smaller of the pair's two least `F` over beats 1 to 171 (G-RANGE refuses below `0.25`); `2 z_G = 3.2931e-12` at
  `F_min = 0.5`.

## The staked line, M3H (exactly one branch fires)

- **NOT-READ:** a gate red, a replay differing, or the two reads of the stage differing in a byte.
- **PLUS:** none of those, and `Delta_3H < -2 z_G`: more taken from the `k1 = +pi/4` member (on the beat, moving against
  the read).
- **MINUS:** none of those, and `Delta_3H > 2 z_G`: more taken from the `k1 = -pi/4` member (on the beat, moving with the
  read).
- **TIE:** none of those, and `|Delta_3H| <= 2 z_G`.

The direction of motion on the beat is printed beside every line.

**Control, C1H.** The first pair: `Delta_1H > 2 z_G1` (`z_G1` from the first pair's `F_min`), the `k1 = -pi/8` member taken more. A failing C1H is reported beside
the branch and voids no branch.

**Beside, deciding nothing, each with its bar:** (i) placement (H), the plane held at `2b` for the frame's five hops;
(ii) shares by hop size, `theta_h = pi size_h / 72` (sizes `1 1 2 1 1` a frame, 18 half-cells a beat, `pi/4` a beat); (iii) the
once-a-frame placement is G-REPLAY-K1's value; (iv) every `Delta` under both namings and as 64-bit hex; (v) the CPT distance,
`max |B(-k1) - (B0 ... B14)^T (+k1)|` from the hop blocks.

**Forecast (counts zero).** MINUS.

## The instrument and the tier

KEPT-READ-1's fork unchanged (`kept_read1/kernel/fork.wasm`, sha256 `3b92a917...`; no new kernel code): the hop blocks are
`sxr_blockm` on one-hop sub-step lists, stored by the host as KEPT-READ-1 stores the frame blocks; the turns are
`sxr_turn` with `c = Math.cos(Math.PI / 60)`, `s = Math.sin(Math.PI / 60)` passed as f64 (and `Math.PI * size / 72` beside);
the mixture `sxr_mixb`. The referee `kr1ref` (branch `kernel/kept-read1`) gains the hop schedule, the same operations in the
same order; the host gains a stage. Both are committed after this stake freezes, before any read. Each stage one
scheduler job; the staked stage read twice, logs compared byte for byte (lines starting `grace-sched` removed).

## Gates, each with its plant (a red gate stops the run; no staked read is taken)

- **G-FORK.** `fork.wasm` equal to KEPT-READ-1's by sha256 (`3b92a917...`); NU-DOSE-1's G-FORK and G-REF rerun green.
  Plant: `plant_read.wasm` (a byte of `sxr_read` changed) offered as the fork: convicted.
- **G-TURN.** KEPT-READ-1's, rerun: `sxr_turn` and `sxr_mixb` bit-equal to the referee on 32 drawn densities, odd and even
  places, both signs. Plants: the sign, the mixture's weights.
- **G-HOP (within `40 eps` a word).** For each frame `r` and every `m` on both blocks, the product of the frame's five hop
  blocks (the newest on the left) equals the frame block `B^r_m` within `40 eps` a word. Plant: hops 0 and 1 of frame 0
  (axes 0 and 1) swapped in the product, read on the third pair's block at `m != 0`: convicted.
- **G-SERIES-H (EXACT, bit-equal).** Two beats of the staked schedule on the third pair, fork against referee, every `F` bit-equal. Plant: the
  five turns of each frame all placed at the frame's start, before its first hop, at the frame's first place: convicted.
- **G-PLACE-H (EXACT).** The host's stored places after hops `h = 0 .. 14` of beats 0 and 1 equal `(6 t + c_h) mod 32`, and
  beside (H)'s equal `2b` for each frame's five hops; the gate reads the stored places, not the series (a common shift of
  every place leaves `F` unchanged). Plant: (H)'s held places offered as (F)'s: convicted.
- **G-RESET (within `10 n eps = 1.42e-13`; convicts a reader reset at every hop).** With the hops replaced by the identity and the plane held at one
  place, one beat of fifteen turns of `pi/60` and the mixture equals one turn of `pi/4` and the mixture within `10 n eps = 1.42e-13`
  a word. Plant: the average taken after every hop: convicted.
- **G-MIX (within `10 n eps = 1.42e-13`).** Over two beats with the hops off, the mixture each beat equals two beats of the closed form within
  `10 n eps = 1.42e-13`. Plant: the reader kept across both beats: convicted.
- **G-REPLAY-K1.** KEPT-READ-1's M3K at the once-a-frame placement replayed: `Delta = +1.594597168e-4` bit for bit
  (`3f24e6948982e840`). Plant: `theta = pi/6`: convicted.
- **G-MODE.** Each member's start an eigenvector of the beat matrix from the hop blocks within `64 eps = 1.42e-14`. Plant:
  the frame's band at the third pair: convicted.
- **G-RANGE.** Every staked series has `F(t) >= 0.25` over beats 1 to 171. Plant: `theta_h = pi/20`, pre-checked to fire on this
  schedule before the gate is judged (M-PLANT-OBS); a plant that fails its pre-check is replaced by an amendment committed
  alone.
- **G-ZERO.** At `theta_h = 0`, every member's `F(t) = 1` within `(30 n + 1) eps T = 7.29e-11`. Plant: `theta_h = pi/120`
  (off the staked point): convicted.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-HOMOG, M-VOLUME-SCALE, M-CONTROL-CANNOT-FAIL, M-PROVENANCE-OVERREACH. The sector the
plant acts on is the quantity its gate reads, and each plant's fault is nonzero in that sector, on the carrier of record
(the hop blocks at `L = 16`, the staked pairs), each pre-checked to fire before its gate is judged (M-PLANT-OBS):
G-FORK reads the fork's bytes; G-TURN the fragments' words; G-HOP the hop product; G-SERIES-H and G-PLACE-H the series; G-RESET
and G-MIX one and two beats' density; G-REPLAY-K1 `Delta`; G-MODE the eigen residual; G-RANGE and G-ZERO `F`. M-HOMOG: the
read is one plane of sites. M-VOLUME-SCALE: one box, `L = 16`. M-CONTROL-CANNOT-FAIL: C1H fails at `Delta_1H <= 2 z_G1`; M3H
has three live branches. M-PROVENANCE-OVERREACH: the results record the sha256 of the fork, the referee binary and the
host for every read.

plants: every plant above names its carrier (the hop blocks at `L = 16`, the staked pairs) and the sector it must be nonzero
in (the quantity its gate reads).

**Review.** One adversarial review (`hop_read1/REVIEW.md`): one blocker (G-HOP's plant could not convict: axis-2 hops are
the identity at `k2 = 0`), one major (a common place shift leaves `F` unchanged; G-PLACE-H reads the stored places), six
minor; all fixed here in one pass. The same fault stands in KEPT-READ-1's G-PLACE plant (convicted there by rounding
only), reported to the research lead.

## Prior art

As KEPT-READ-1.
