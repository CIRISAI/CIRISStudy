# HAND-CARRIER-1 results, read 1: line C at `lambda_3 = 0.946455` on the F carriers' reader reads NOT-READ, G-RANGE-F red

Stake `HAND_CARRIER1_STAKE.md`, frozen at 6845c60957016405a0e3ff7605f80d8db3be1cd3 (GANTT B4a, campaign 44), read 1 of
section 9. Instrument: 5cfc2160f1bc8efcb7a87297328b489a212aa412 (the referee `kr1ref` brought over byte for byte from
`kernel/kept-read1` at 4c08d0fe83b25fe3b2804aa2b83ba189baccbfca, with the modules it calls) and
262655ca7e208e2b6e7209a06fc72d6cdf8cf7a2 (the fresh schedule in the host and in its referee twin, committed together after
the freeze and before any read). Records `hand_carrier1_runs/read1/`, digests in `hand_carrier1_runs/SHA256SUMS`.

**The finding.** G-RANGE-F reads red at `lambda* = 0.946455` (`theta_h = 0.758613`). C1's two members hold at
`F = 0.938534` and `0.264706`, the same at beats 171 and 172, so `T = 171`. Over beats 1 to 171 the third pair's
`k1 = +pi/4` member falls to `F = 0.249302`, below the floor `0.25`. Line C at `lambda_3` reads **NOT-READ**, no staked read
was taken, and the decision reads **WAITING** (section 8) on G-RANGE-F and its number, `0.249302 < 0.25` at `T = 171`. The
eleven gate jobs before it are green, each with its plant convicted.

## The answer: every line of sections 4 to 8

| line | branch | by |
|---|---|---|
| A-F0 | holds at `0.946455` | section 4: off the six closings (`NoLogAtOne.closings`, `gap_iff`) |
| A-F3 | holds | section 4 (`Kb_zero_iff`, `Kb_lt_one`, `no_closing`) |
| A-F5 | holds off section 5's closings | section 4 (`Gamma_zero_iff`, `gap_iff`) |
| A-K3 | FAILS | section 4 |
| A-K15 | owed: read 2 at `lambda = 1`, read 5 at every rung | |
| HAND-9 | owed: read 2 | |
| B-F0 | FOUND, settled | section 5: `lambda_1`, `lambda_2` derived, `lambda_3` read by HAND-6; its location by HAND-6 amendment 6 owed |
| B-F5 | FOUND, settled | section 5: `mu_1` to `mu_4` derived |
| B-F3 | owed: read 4 (B1b) | |
| B-K15 | owed: read 2, then read 5 | |
| L-F0 | owed: read 6 | |
| L-F5 | owed: read 4 | |
| L-F3 | owed: read 4, after a rung reads `+` or `0` | |
| L-K15 | owed: read 5 | |
| **C at `lambda_3 = 0.946455`, the F carriers' reader** | **NOT-READ** | G-RANGE-F red (below) |
| C at the ends `0.90` and `0.95`, and at `0.9457`, beside | not run | a red gate stops the run |
| R | owed: after the decision | |
| W | owed: only under MANY with NOT BY THE WHOLE BIT | |
| **the decision** | **WAITING** | line C at `lambda_3` NOT-READ: G-RANGE-F, `0.249302 < 0.25` at `T = 171` |

Runs (section 10): twelve gate jobs, and none of read 1's 6 to 23 read runs.

## The gates, in the order run

Regime: the beat's fifteen hop blocks at `L = 16`, `n = 64`, the plane across the middle axis, placement (F)
(`(6 t + c_h) mod 32`), the third pair at `k1 = +-pi/4` (`m = 2`, `30`) and C1 at `k1 = +-pi/8` (`m = 1`, `31`), each start
the band of the hop-beat matrix. The fresh schedule: at each hop, the hop's block, then a fresh reader (the turn at the hop's
place with sign `+1` on a copy and `-1` on the density, and their average), `c = sqrt(1 - lambda/2)`
(`3fe739adf019c0f6`), `s = sqrt(lambda/2)` (`3fe60367021bc685`) at the literal `lambda = 0.946455`.

| gate | number | bar | plant, and its number |
|---|---|---|---|
| NU-DOSE-1 G-FORK | 6 blocks bit-equal; the certified kernel's 363 function bodies byte-equal in the fork's 366 | EXACT | an entry of `B_0` with its sign flipped: differs on all 6 |
| NU-DOSE-1 G-REF | 32 of 32 `B_m` bit-equal, on each of three blocks | EXACT | `a = (1, 1, 0)`: differs at 31 of 32 |
| G-FORK | `fork.wasm` `3b92a917...`, KEPT-READ-1's | EXACT | `plant_read.wasm` `410c2a81...`: differs |
| G-TURN | `sxr_turn` and `sxr_mixb` bit-equal to `kr1ref` on 32 drawn densities | EXACT | the sign, the mixture's weights: convicted |
| G-HOP | `0` | `40 eps = 8.882e-15` | hops 0 and 1 swapped: `0.25` |
| G-SERIES-H, fresh schedule | 2 beats, `F = 0.871367564336714`, `0.772522125699566`, bit-equal to `kr1ref` | EXACT | each frame's five reads at its start: `0.886724171514674`, `0.794721518333642` |
| G-PLACE-H | stored places (F) `0 1 1 2 2 3 3 3 3 4 4 4 6 6 6 6 7 7 8 8 9 9 9 9 10 10 10 12 12 12`, (H) `0 0 0 0 0 2 ...` | EXACT | (H)'s places offered as (F)'s: convicted |
| G-RESET-F | `5.551e-16` | `(30 n + 30) eps = 4.330e-13` | the reader kept across the beat: `4.348e-3` |
| G-REPLAY-K1 | `+1.594597168e-4` (`3f24e6948982e840`), bit for bit | EXACT | `theta = pi/6`: `-2.150872850e-3` |
| G-REPLAY-H1 | `+1.124973672e-3` (`3f526e7b485532ea`), bit for bit | EXACT | `theta_h = pi/30`: `-8.700719424e-4` |
| G-MODE | `1.388e-16` | `64 eps = 1.421e-14` | the frame's band: `0.2041` |
| **G-RANGE-F at `0.946455`** | **RED.** `T = 171`; least `F` over beats 1 to 171: `k1 = +pi/4` **`0.249302`**, `k1 = -pi/4` `0.257419`, C1 `0.938477` and `0.264702` | `F >= 0.25`, `T >= 2` | `T` doubled (342), pre-checked: fires |
| G-ZERO, and G-RANGE-F and G-ZERO at `0.90`, `0.95`, `0.9457` | not run | | |

G-RESET-F's closed form is the record's fresh read (`KEPT_READ1_STAKE.md`: `K0 = P_off + c P_on`, `K1 = s P_on s_n`)
composed thirty times at one place: on the plane, in `s_n`'s eigenbasis, the diagonal kept and the coherence times
`(1 - lambda)^30 = 7.27e-39`, as the stake states; the off-plane block kept; and the coherence between the plane and the rest
times `c^30 = (1 - lambda/2)^15 = 6.673e-5`, which the same channel fixes and the stake's clause leaves unstated.

## What the red gate shows

- On the fresh schedule C1's members level off: `F = 0.938534` (`k1 = +pi/8`) and `0.264706` (`k1 = -pi/8`) at beats 171
  and 172 alike, to six figures, their least values over beats 1 to 171 `0.938477` and `0.264702`. Neither crosses 0.25, so
  the rule "the last beat, at most 171, with `F >= 0.25` on both C1 members" sets `T` at its cap, 171, and the window at
  HOP-READ-1's 22 to 171 (`c_T = 1.930086`).
- The third pair's `k1 = +pi/4` member falls below 0.25 within beats 1 to 171; its least `F` is `0.249302` over beats 1 to 171
  and over 1 to 342 alike.
- The plant fires at `2T = 342` because that member is already below the floor at `T`. With `T` held at the cap by C1, the
  doubling fires only where a staked series falls below 0.25 within 342 beats.

## Seen before the instrument commit

Development runs on the host before 262655ca (its code, one printed line apart), none recorded as a gate:
`fseries` and `freset` at `lambda*`, `bit` and `replayh1`, with the numbers above; `frange` at `lambda = 0.5`, off the staked
points: `T = 171`, least `F` over beats 1 to 171 and 1 to 342 alike `0.257479` (`k1 = +pi/4`), `0.257707` (`k1 = -pi/4`),
`0.938481` and `0.264706` (C1), the plant not firing; `fread` at `lambda = 0` through a scratch copy that admits `0`:
`T = 171`, window 22 to 171, `c_T = 1.930086`, `Delta = -1.83e-16`, TIE, a check of the code path at zero strength. No line C
read at a strength in `(0, 1]` was taken.

## What section 9 makes next

A red gate means no staked read is taken: line C at `lambda_3` reads NOT-READ until an amendment, committed alone and
saying what was already seen, fixes G-RANGE-F (section 6: "`T < 2` or a failed pre-check makes line C NOT-READ until an
amendment"; section 9). The amendment is the research lead's. After it, the gates run again, then the staked stage at
`0.946455` three times (the third from a fresh build with another thread count) and the stages at `0.90`, `0.95` and `0.9457`
beside, each read twice and compared byte for byte.

## Rerun

On this machine (Mac mini, arm64, macOS 26.5.1, Node v26.3.0, rustc 1.96.0), which has no job scheduler; each job ran as
`nice -n 19 node --v8-pool-size=3 ...`, its literal command and its start and end in `hand_carrier1_runs/read1/logs/TIMES.txt`.

```
cd engine
RUSTC_WRAPPER= CARGO_TARGET_DIR=<target> CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 nice -n 19 \
  cargo build --release -p holon-kernel-ref --example kr1ref
cd ../conformance/unify/hand_carrier1_runs/read1
POOL=3 bash ./run_read1.sh gates <this directory>/logs <target>/release/examples/kr1ref <scratch directory>
```

Times: the gate run from 2026-12-18T16:22:01-0600 to 2026-12-18T16:22:16-0600; G-RANGE-F from 16:22:09 to 16:22:16.

Digests: fork `3b92a91706097a91c65cc8f420a1e41bc9292c12060e24dea2ccbc50b6bfdcdd`, its plant `410c2a81...`, host `hc1.mjs`
`77130890a2b0939ade8e6cd510c29993e98860010adbe0fed526910fc4d99c66` (HOP-READ-1's `hr1.mjs` `46f51229...` unchanged), referee
binary `kr1ref` `5366db066bb9a693f9c518434819e5fac0e583043be276f9bb9d6327aa15a375`; every log in `SHA256SUMS`.

## Notes on the record

- `kr1ref` does not compile against main as it stands: main's `holon-kernel-ref` holds no `walkr` or `walkx`, and main's
  `holon-closure` holds no `one_read`. 5cfc2160 brings the three over unchanged from 4c08d0fe and registers them; the files
  they read on main are byte-equal to 4c08d0fe's.
- Section 10 counts a line C read's three stages as "one run each", where section 6 takes HOP-READ-1's "each stage read twice";
  `run_read1.sh` reads each stage twice and the staked stage a third time.
