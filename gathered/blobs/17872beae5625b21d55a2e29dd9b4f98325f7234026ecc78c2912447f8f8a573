# NU-DOSE-1 amendment 8 (2026-12-15): the frame's read at a third of the bit, staked in both measures

Committed alone, before any read below. (The lead's brief calls this amendment 7; amendment 7 is already committed and
read, so this is amendment 8.) Instrument as on this branch (`nu_dose1_run/nudose1.mjs`, kernel fork as amendment 5); a host stage `amend8` and a driver
`run8.sh` are added after this amendment freezes, with `HOST_SHA256` updated in that commit.

**The derivation it reads.**
1. NU-DOSE-1's moving read acts once a frame (`NU_DOSE1_STAKE.md`, line 50: "Once a frame, read").
2. The write rule in thirds, ruled derived 2026-12-14: one frame writes a third of the bit and its beat makes it whole
   (`RipplesWrite.thirds_make_beat`; `StraightLine.step3_thirds`).
3. Amendment 4 gave each frame's read the whole bit, `lambda = 1`. By step 2 a frame's read writes a third of it. The
   read's strength is `lambda = 1 - e`, `e` the overlap of its two records (`ReadWidth.record_overlap`), and twice its
   marked Kraus weight (`NuShareStrength.strength_is_twice_marked`). A third of the bit has two readings on the record, and
   the read does not choose between them (`NuShareStrength.maps_differ`):
   - **the turn** (T): the read turns a third of the quarter turn, `theta = pi/12`; three such turns on one kept bath bit
     make the quarter turn, one bit whole at the beat. `lambda_T = 1 - cos (pi/6) = 1 - sqrt 3 / 2 = 0.1339746`,
     `h_T = -Math.log(0.5 + Math.sqrt(3)/4) = 0.0693365`. This is the measure in which three thirds make the whole.
   - **the overlap and the marked weight** (W): both linear in `lambda`, a third of the whole's change is `lambda_W = 1/3`,
     `h_W = Math.log(6/5) = 0.1823216`. On channel A, which takes a fresh bath bit every frame, overlaps multiply over a
     beat: three frames at `1/3` give `e = 8/27`, `lambda = 19/27` at the beat, not a whole bit.
   Both are staked; the branch needs both.
4. `lambda_T` and `lambda_W` both lie inside the window `0.0056998` to `0.6242268` (amendments 4 and 5), so `s = 1` follows
   in either measure.

**What was seen.** All of `NU_DOSE1_RESULTS.md`, `_A4.md`, `_A5.md` and `_A7.md`. At `lambda = 1/3` amendment 7 read
`Delta_3 = -5.579014276e-6`, WITH, bar `9.6389e-14`, `F_min 0.567406`; `Delta_1 = +4.879303908e-4`. At `3/16`:
`-3.119764315e-6` WITH; at `1/2`: `-3.447455443e-6` WITH. No read at `lambda = 0.1339746`; it lies between rungs read WITH at `0.1211739` and `0.2350062`. Amendment 6 closed
unread. At `lambda_W` this amendment's read is a replay of amendment 7's: only NOT-READ is open there, and the branch's
new content is `lambda_T`. What overturns amendment 7's verdict ("no theorem on the record ties the read's strength to a
share") is the write rule in thirds (`RipplesWrite`, ruled derived 2026-12-14), applied here to the read once a frame; the
measure stays unfixed, so both are staked.

**The staked line, M3-THIRD (exactly one branch fires), at `h_T` and `h_W`.** The bar and classes are amendment 5's point
bar at each: `2 z_G = 2 x 1.9243 n eps / F_min`, `n = 64`, `eps = 2^-52`, `F_min` the smaller of the third orbit's two
members' least `F` over frames 1 to 512.
- **NOT-READ:** a gate red; the replay differing (`Delta_3` at `h = 2/512` and `h/2` within `5e-17` of the record's, and at
  `h_W` equal to amendment 7's `-5.579014276e-6` as printed to ten figures); `F_min < 0.25` at `h_T` or `h_W`; a host digest
  differing from `HOST_SHA256`; or the two reads below differing in a byte.
- **WITH:** none of those, and `Delta_3 < -2 z_G` at both `h_T` and `h_W`: the third pattern with the read; `s = 1`;
  `NuOrder.with_table`.
- **AGAINST:** none of those, and `Delta_3 > 2 z_G` at both.
- **SPLIT:** none of those, and any other pair of classes (a TIE at either, or the two differing); both printed.

**Read twice.** The gates run once, in order. Then stage `amend8` runs as two scheduler jobs, in order; the two logs, with
lines starting `grace-sched` removed, must be equal byte for byte, and every `Delta` is printed also as its 64-bit hex.
C1 beside each point with its own bar. Beside, deciding nothing: `lambda = 3/16` (`Math.log(32/29)`) and `1/2`
(`Math.log(4/3)`); a beside point with `F_min < 0.25` is printed REFUSED-beside.

**Forecast (written before the read; counts zero).** WITH: at `lambda_W` as amendment 7 read; at `lambda_T` between two
rungs read WITH.

**Gates first.** The stake's seven gates rerun in order, each green with its plant convicted.

**Review.** One adversarial review (`nu_dose1_amend8_review.txt`): one blocker (a third of the bit does not fix the
measure; on a fresh bath a third a frame is not whole at the beat), three major, two minor; all fixed here in one pass by
staking both measures.

Nothing else changes.
