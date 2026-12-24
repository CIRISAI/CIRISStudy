# HAND-CARRIER-1 results, read 1 under amendment 1: line C at `lambda_3 = 0.946455` on the F carriers' reader reads MINUS; F0 holds

Stake `HAND_CARRIER1_STAKE.md`, frozen at 6845c60957016405a0e3ff7605f80d8db3be1cd3 (GANTT B4a, campaign 44), read 1 of
section 9, under amendment 1 (`HAND_CARRIER1_AMEND1.md`, 1fff8951, merged into `hand1/carrier1-run` at abc4687a).
Instrument: 5cfc2160 (the referee `kr1ref` brought over byte for byte from `kernel/kept-read1` at 4c08d0fe, with the
modules it calls), 262655ca (the fresh schedule in the host and its referee twin, committed together after the freeze and
before any read), and 36de5adb (amendment 1 in the host, committed alone after the amendment and before the rerun).
Records `hand_carrier1_runs/read1/`: the rerun's logs in `logs_a1/`, the first run's in `logs/`; digests in
`hand_carrier1_runs/SHA256SUMS`.

**The finding.** Under amendment 1 every gate of read 1 is green with its plant convicted, at `lambda_3` and at `0.90`,
`0.95` and `0.9457`. Line C at `lambda_3 = 0.946455` reads **MINUS**: `Delta = +1.262097281e-4` (`3f208ae54f123955`)
against `2 z_G = 6.6528e-12`; the walk takes more from the `k1 = -pi/4` member, on the beat the member moving with the
read. Its three runs are byte-equal, the third from a fresh build with one worker thread. The three stages on the line,
`0.90`, `0.946455`, `0.95`, and `0.9457` beside, all read MINUS, so no halving is owed. C1H holds at every strength.
`Delta_L` reads the same sign as `Delta` at every strength, far over `2 z_L`, deciding nothing. With line A (section 4)
and line B (section 5, FOUND) at `lambda_3`, **F0 holds at `lambda_3 = 0.946455`**, and its locating stops there
(section 6).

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
| **C at `lambda_3 = 0.946455`, the F carriers' reader** | **MINUS: line C holds** | `Delta = +1.262097281e-4 > 2 z_G = 6.6528e-12`; three runs byte-equal |
| C at the ends `0.90` and `0.95`, and at `0.9457`, beside | MINUS, MINUS, MINUS | the three stages agree: no halving (section 6) |
| C1H at the four strengths | holds at each | `Delta_1H > 2 z_G1 = 6.2657e-12` |
| **F0** | **holds at `lambda_3 = 0.946455`** | lines A, B and C there together (section 3); its locating stops at this first MINUS (section 6) |
| F5, F3, K15 | owed | F5: line C at each `mu_i` once located (read 4); F3: read 4; K15: reads 2 and 5 |
| R | owed: after the decision | F0's `|1 - lambda_3| = 5.35e-2` against `w = 1.96e-4` (section 8) |
| W | owed: only under MANY with NOT BY THE WHOLE BIT | |
| **the decision** | **ONE or MANY; not NONE, not WAITING** | F0 holds; no line it rests on reads NOT-READ; between ONE and MANY it rests on F5, F3 and K15, owed (reads 2, 4, 5) |

The decision by section 8's order: WAITING needs a line it rests on reading NOT-READ, and none does; NONE needs no
carrier to hold, and F0 holds. ONE and MANY differ only on whether F5, F3 or K15 holds as well, and each of those
carriers has a line owed by reads 2, 4 and 5. The decision is taken when those reads land. Under ONE with F0 alone:
"a fresh reader after every hop holds at `lambda*`, a read against the record's working assumption; the carrier that
holds and its `lambda*` go to the research lead; this stake rules no carrier the hand's" (section 8). Line R by the
record: F0's `lambda_3` lies `5.35e-2` from the whole bit, outside `w = 1.96e-4`.

Runs (section 10): 19 gate jobs, and 9 read runs (the staked stage three times, the three stages beside twice each).

## Line C, every number

Regime: the beat's fifteen hop blocks at `L = 16`, `n = 64`, the plane across the middle axis, placement (F)
(`(6 t + c_h) mod 32`), the third pair at `k1 = +-pi/4` (`m = 2`, `30`) and C1 at `k1 = +-pi/8` (`m = 1`, `31`); the fresh
schedule (at each hop, the hop's block, then a fresh reader: the turn at the hop's place with sign `+1` on a copy and `-1`
on the density, and their average), `c = sqrt(1 - lambda/2)`, `s = sqrt(lambda/2)` at the literal `lambda`. Amendment 1:
`T = 171`, `G` minus the least-squares slope of `ln F` over beats 22 to 171, `c_T = 1.930086`,
`z_G = c_T (30 n + 15) eps / F_min`, `F_min` over beats 1 to 171; beside, `L = -ln F(171)`,
`z_L = (30 n + 15) eps T / F_min`. `Delta = G(k1 = -pi/4) - G(k1 = +pi/4)`, `Delta_L = L(T; -pi/4) - L(T; +pi/4)`.

**The third pair.**

| `lambda` | `theta_h` | `c`, `s` | `G(+pi/4)` | `G(-pi/4)` | `Delta` | `2 z_G` | `F_min` | branch |
|---|---|---|---|---|---|---|---|---|
| **0.946455** (staked) | 0.758613 | `3fe739adf019c0f6`, `3fe60367021bc685` | `-7.352164758e-5` | `+5.268808047e-5` | **`+1.262097281e-4`** (`3f208ae54f123955`) | `6.6528e-12` | 0.249302 | **MINUS** |
| 0.90 | 0.735314 | `3fe7bb598c88b4ad`, `3fe5775c544ff263` | `-5.596906428e-5` | `+6.355275327e-5` | `+1.195218176e-4` (`3f1f54f930b20c81`) | `6.6162e-12` | 0.250679 | MINUS |
| 0.95 | 0.760388 | `3fe72faafc7e3cd7`, `3fe60df2453ab723` | `-7.466311821e-5` | `+5.194365756e-5` | `+1.266067758e-4` (`3f209837ec3d5eb8`) | `6.6551e-12` | 0.249213 | MINUS |
| 0.9457 | 0.758235 | `3fe73bcf3a576888`, `3fe601277a3dbd81` | `-7.327515557e-5` | `+5.284806927e-5` | `+1.261232248e-4` (`3f2087fe407f46a7`) | `6.6522e-12` | 0.249321 | MINUS |

**Beside, deciding nothing: the level take on the third pair.**

| `lambda` | `L(T; +pi/4)` | `L(T; -pi/4)` | `Delta_L` | `2 z_L` |
|---|---|---|---|---|
| 0.946455 | `1.355412769e+0` | `1.355511017e+0` | `+9.824764270e-5` (`3f19c149a6328000`) | `5.8942e-10` |
| 0.90 | `1.355400333e+0` | `1.355509624e+0` | `+1.092906433e-4` (`3f1ca65ef4570000`) | `5.8618e-10` |
| 0.95 | `1.355413685e+0` | `1.355511118e+0` | `+9.743352784e-5` (`3f198aa7432e4000`) | `5.8963e-10` |
| 0.9457 | `1.355412573e+0` | `1.355510995e+0` | `+9.842157421e-5` (`3f19ccf5c516c000`) | `5.8937e-10` |

**C1H, the first pair** (`+` is `k1 = +pi/8`, `g = 0`), with `Delta_1L` beside.

| `lambda` | `G(+pi/8)` | `G(-pi/8)` | `Delta_1H` | `2 z_G1` | `F_min` | C1H | `L(T; m = 1)` | `L(T; m = 31)` | `Delta_1L` | `2 z_L` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0.946455 | `1.790577084e-9` | `6.570739936e-6` | `+6.568949359e-6` (`3edb8d5b0cf63dbe`) | `6.2657e-12` | 0.264702 | holds | `6.343618323e-2` | `1.329135931e+0` | `+1.265699748e+0` (`3ff4404e61036b20`) | `5.5512e-10` |
| 0.90 | `1.745491021e-9` | `9.880528747e-6` | `+9.878783256e-6` (`3ee4b7a1a1e01f45`) | `6.2657e-12` | 0.264702 | holds | `6.343618325e-2` | `1.329135931e+0` | `+1.265699748e+0` (`3ff4404e61088039`) | `5.5512e-10` |
| 0.95 | `1.793924477e-9` | `6.366482838e-6` | `+6.364688913e-6` (`3edab2085de9f957`) | `6.2657e-12` | 0.264702 | holds | `6.343618322e-2` | `1.329135931e+0` | `+1.265699748e+0` (`3ff4404e6102f7c0`) | `5.5512e-10` |
| 0.9457 | `1.789862930e-9` | `6.615024653e-6` | `+6.613234790e-6` (`3edbbce8232723ae`) | `6.2657e-12` | 0.264702 | holds | `6.343618323e-2` | `1.329135931e+0` | `+1.265699748e+0` (`3ff4404e61038316`) | `5.5512e-10` |

**Replays.** Each stage read twice, byte-equal (`cmp`); the staked stage a third time from a fresh detached worktree at
36de5adb, `kr1ref` rebuilt into an empty target with `CARGO_BUILD_JOBS=1` (binary `cda3d293...`, the first build's
`5366db06...`; `fread` calls no referee), run with `node --v8-pool-size=1` against the first two runs'
`--v8-pool-size=3`: byte-equal to runs 1 and 2.

## The gates under amendment 1, in the order run

| gate | number | bar | plant, and its number |
|---|---|---|---|
| NU-DOSE-1 G-FORK | 6 blocks bit-equal; the certified kernel's 363 function bodies byte-equal in the fork's 366 | EXACT | an entry of `B_0` with its sign flipped: convicted |
| NU-DOSE-1 G-REF | 32 of 32 `B_m` bit-equal, on each of three blocks | EXACT | `a = (1, 1, 0)`: convicted |
| G-FORK | `fork.wasm` `3b92a917...`, KEPT-READ-1's | EXACT | `plant_read.wasm` `410c2a81...`: convicted |
| G-TURN | `sxr_turn` and `sxr_mixb` bit-equal to `kr1ref` on 32 drawn densities | EXACT | the sign, the mixture's weights: convicted |
| G-HOP | `0` | `40 eps = 8.882e-15` | hops 0 and 1 swapped: `0.25` |
| G-SERIES-H, fresh schedule | 2 beats, `F = 0.871367564336714`, `0.772522125699566`, bit-equal to `kr1ref` | EXACT | each frame's five reads at its start: `0.886724171514674`, `0.794721518333642` |
| G-PLACE-H | stored places (F) and (H) as staked | EXACT | (H)'s places offered as (F)'s: convicted |
| G-RESET-F | `5.551e-16` | `(30 n + 30) eps = 4.330e-13` | the reader kept across the beat: `4.348e-3` |
| G-REPLAY-K1 | `+1.594597168e-4` (`3f24e6948982e840`), bit for bit | EXACT | `theta = pi/6`: `-2.150872850e-3` |
| G-REPLAY-H1 | `+1.124973672e-3` (`3f526e7b485532ea`), bit for bit | EXACT | `theta_h = pi/30`: `-8.700719424e-4` |
| G-MODE | `1.388e-16` | `64 eps = 1.421e-14` | the frame's band: `0.2041` |
| G-RANGE-F at `0.946455` | `F_min` over beats 1 to 171: third pair `2.493022e-1` (`+pi/4` 0.249302, `-pi/4` 0.257419), C1 `2.647016e-1` (0.938477, 0.264702) | `F_min > 0` | the `k1 = +pi/4` member's start zero: `F = 0` at every beat, the pair's `F_min = 0`, pre-checked: fires |
| G-ZERO at `0.946455` | `3.109e-14` | `(30 n + 15) eps T = 7.347e-11` | `theta_h = pi/120`: `5.213e-2` |
| G-RANGE-F at `0.90` | third pair `2.506791e-1` (0.250679, 0.257477), C1 `2.647024e-1` (0.938477, 0.264702) | `F_min > 0` | as at `lambda_3`: fires |
| G-ZERO at `0.90` | `3.109e-14` | `7.347e-11` | `5.213e-2` |
| G-RANGE-F at `0.95` | third pair `2.492126e-1` (0.249213, 0.257415), C1 `2.647016e-1` (0.938477, 0.264702) | `F_min > 0` | as at `lambda_3`: fires |
| G-ZERO at `0.95` | `3.109e-14` | `7.347e-11` | `5.213e-2` |
| G-RANGE-F at `0.9457` | third pair `2.493215e-1` (0.249321, 0.257419), C1 `2.647016e-1` (0.938477, 0.264702) | `F_min > 0` | as at `lambda_3`: fires |
| G-ZERO at `0.9457` | `3.109e-14` | `7.347e-11` | `5.213e-2` |

Every gate green, every plant convicted (`logs_a1/`, `run_gates_a1.out`). G-ZERO runs at `theta_h = 0` and its plant at
`pi/120` alike at each strength, so its four lines are the same numbers.

## Seen before the rerun

Amendment 1 section 6 lists what was seen before it: the first run below, SPENT. After 36de5adb and before the gates,
two development checks off the staked points, through a scratch copy of the host: `frange` at `lambda = 0.5` (green,
third pair `F_min = 0.257479`, the plant firing) and `fread` at `lambda = 0` through a copy that admits `0` (`Delta =
-1.83e-16`, TIE; third pair `Delta_L = -2.89e-14` against `2 z_L = 1.47e-10`), a check of the code path at zero strength.
No line C read at a strength in `(0, 1]` was taken before the rerun's reads.

## The first run, SPENT (amendment 1, section 8)

On instrument 262655ca, host `hc1.mjs` `77130890a2b0939ade8e6cd510c29993e98860010adbe0fed526910fc4d99c66`, recorded at
e5c77981: G-RANGE-F (then `F >= 0.25`, `T >= 2`, plant `T` doubled) read red at `lambda_3`, the third pair's `k1 = +pi/4`
member's least `F` `0.249302 < 0.25` at `T = 171`; line C NOT-READ, the decision WAITING. Its logs stay in
`read1/logs/` and `read1/run_gates.out`. Its eleven earlier gates read the numbers the rerun reads above, bit for bit.

## Rerun

On this machine (Mac mini, arm64, macOS 26.5.1, Node v26.3.0, rustc 1.96.0), which has no job scheduler; each job ran
under `nice -n 19`, its literal command and its start and end in `read1/logs_a1/TIMES.txt`.

```
cd engine
RUSTC_WRAPPER= CARGO_TARGET_DIR=<target> CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 nice -n 19 \
  cargo build --release -p holon-kernel-ref --example kr1ref
cd ../conformance/unify/hand_carrier1_runs/read1
POOL=3 bash ./run_read1.sh gates <this directory>/logs_a1 <target>/release/examples/kr1ref <scratch directory>
POOL=3 bash ./run_read1.sh reads <this directory>/logs_a1 <target>/release/examples/kr1ref <scratch directory>
# the third run, from a fresh worktree at 36de5adb and an empty target built with CARGO_BUILD_JOBS=1:
POOL=1 bash <fresh worktree>/conformance/unify/hand_carrier1_runs/read1/run_read1.sh third \
  <this directory>/logs_a1 <fresh target>/release/examples/kr1ref <scratch directory>
```

Times (2026-12-18, -0600): gates 18:15:14 to 18:15:21; reads 18:15:27 to 18:15:31; the third run 18:17:26 to 18:17:27.

Digests: fork `3b92a91706097a91c65cc8f420a1e41bc9292c12060e24dea2ccbc50b6bfdcdd`, its plant `410c2a81...`, host `hc1.mjs`
`0a1de8dbd292d7bfaf8a410e142606512a4fa9b38312e7010e3531ec35a14b3d` (HOP-READ-1's `hr1.mjs` `46f51229...` unchanged), referee
binary `kr1ref` `5366db066bb9a693f9c518434819e5fac0e583043be276f9bb9d6327aa15a375` (the third run's fresh build
`cda3d293cee87ef51e8e78a02f164f358179d629114b69f45a5c7fff892dea87`); every log in `SHA256SUMS`.

## Notes on the record

- `kr1ref` does not compile against main as it stands: main's `holon-kernel-ref` holds no `walkr` or `walkx`, and main's
  `holon-closure` holds no `one_read`. 5cfc2160 brings the three over unchanged from 4c08d0fe and registers them; the files
  they read on main are byte-equal to 4c08d0fe's.
- Section 10 counts a line C read's three stages as "one run each", where section 6 takes HOP-READ-1's "each stage read
  twice"; `run_read1.sh` reads each stage twice and the staked stage a third time, as amendment 1 section 5 states.
- The referee `kr1ref` is unchanged by 36de5adb: amendment 1 changes `T`, the range check, its plant and the printed
  level take, all host-side; the fresh schedule's operations it answers stand as at 262655ca.
- The third pair's `F_min` sits below 0.25 at `lambda_3`, `0.95` and `0.9457` (0.249302, 0.249213, 0.249321); under
  amendment 1 the bar rests on `F_min` as frozen, `z_G` and `z_L` divided by it.
- The decision between ONE and MANY rests on lines this read does not touch; section 8 takes it after reads 2, 4 and 5.
