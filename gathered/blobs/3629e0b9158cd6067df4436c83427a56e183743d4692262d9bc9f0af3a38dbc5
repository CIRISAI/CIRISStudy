# HAND-CARRIER-1: the hand's carrier, five carriers read as hypotheses

Frozen at the research lead's word, 2026-12-18: the one review's fixes (a0b324ec), the chances removed and the working
assumption's wording, with nothing else changed.

GANTT task **B4a**, campaign **44**: the first owed edge of `STEELMAN.md` ("the hand", line 805; "one top speed", line
643). B4a is row 151 of the draft `GANTT.md` on `docs/gantt-m4-review` at 782a971424d44deb9f259f661e47504edd104d5d, at
which every `GANTT.md` line cited here is read; main's `GANTT.md` holds B1 to B4 only. The lead's direction: read the
candidate carriers as hypotheses, and do not rule which one is the hand's. The record's working assumption, which
HAND-9 tests: "the read is one reader kept across the beat and turned at every hop, a third of the quarter turn a frame;
banked as forced until a read proves otherwise" (`KEPT_HAND_NOTE.md` lines 12 to 13, of 2026-12-15; `HAND9_STAKE.md`
lines 6 to 7). This stake reads it as one hypothesis of five, H-K15, and rules no carrier the hand's.
No code for this stake exists. Used by reference where named, every clause not changed here standing: `HAND9_STAKE.md`
(frozen at a8826ed86fe3f46301ff7d5cf1da62f46d0b1b86), `HAND8_STAKE.md` (frozen at
1f8173c6aa2b5dc3d86a72448ca8ebe1d0a73aff, amendments 1 and 2), `HAND6_STAKE.md` (amendments 1 to 6; amendment 6 is
`HAND6_AMEND6.md` on `hand1/hand6-run`, committed alone at 43a20a695eefd97d06f2c4f7d8157c0962b7bee0, its host gates
green at 36a180d5f25e0ee66529bbf1e752f50e0a60494f, `hand6_runs/A6_HOST_GATES.txt`), `HAND5_STAKE.md`
(amendments 1 to 3), `HOP_READ1_STAKE.md` (frozen at 44a2e34932a7d27b902248d2c07f031fc5e2270e),
`PARTNER_SPEED1_STAKE.md` (frozen on 2026-12-15). Records will be `conformance/unify/hand_carrier1_runs/` (new).

## 0. The spine and the record, read first

- `CIRISHolon.StraightLine` step 1 (`step1_one_cell_per_frame`) and step 2 (`step2_three_frames_one_beat`,
  `beat_axes_alike`): the beat every carrier here is built on, alike on its three directions.
- `ReadStack.turn_step`, `kept_stack`, `kept_three_thirds`: on one reader kept across the beat the reads add their
  turns, and three turns of `pi/12` make the bit whole. `fresh_three_thirds`: on fresh readers they do not
  (`cos(pi/6)^3 = 3 sqrt 3 / 8`). `thirds_in_window`.
- `ReadLeak.hop_keep`, `colour_leak`, `beat_leak`: a whole read along the colour axis after a hop keeps
  `1 - (1 - s^2) sin^2 theta` with `s^2 = 1/3`, so hop `s` leaks `p_s = (1 - cos(w_s k_a))/3`, and the beat's first-order
  leak is `G/3`.
  `CompoundKeep` (`Kb`, `Gamma`, `Kb_zero_iff`, `Gamma_zero_iff`, `Kb_lt_one`, `no_closing`, `frame_read_count_log`):
  with a fresh reader after every hop the compounded leak and its rate vanish at the origin alone at every `lambda` in
  `(0, 1]`, `K_b < 1` closes no band, and a carrier massless at the zone's corners carries light's logarithm.
- `KeptLeak.leak_drops_P`, `leak_zero_iff`: one kept reader's leak per beat is the part of the turned hops across the
  read's axis, zero exactly when they lie along it. `end_form`: read once a frame, the leak's form at the origin is
  `(4 + 2 sqrt 3)(1 - n n^T)`, zero along colour. `kept_sums`, `kept_W_one`: with the seven corners massless,
  `W(1) = -32/9`. `cone_weight_zero_iff`: a cone of speed `v` weighs `s (c/v - v/c)` in light's running, zero exactly at
  light's speed.
- `MirrorCarrier.node_carrier`, `WilsonRead.gap_iff`: at a node the carrier is `s mix(m)`, gapped exactly when
  `sin m != 0`. `NoLogAtOne.orbitM_eq`, `closing_cases`, `closings`: F0's closings in `(0, 1]`, orbit by orbit.
  `GappedNoLog.gapped_no_log`; `ConeCount.origin_cancels`.
- `OneSpeed.zero_between`: a difference continuous on `[a, b]`, negative at `a` and positive at `b`, vanishes between.
  `log_not_identity`; `cone_share` and `closing_weight`: the partners keep every closing's sign, its weight times `3/2`.
- `NuThirdRead.third_read_table`, `NuWeakRead.weakRead_table`: the weak read gives the rule's table up to one term, which
  the kernel reads as the member the walk takes (NU-DOSE-1, KEPT-READ-1, HOP-READ-1). Line C reads that term.
- `EndToEnd.diff_hand_numbers`, `diff_hand_window`, `hand_at_last_move_diff`: `lambda* = 0.946455` on F0, and the window
  the ripples' `1.21e-5` sets about it. `ForcedThree.kick_proportional_is_turn`: the contact that B4 owes.
- What no theorem fixes, and this stake reads: `d` below full strength on each carrier, and, on each carrier's own
  reader, the member the walk takes at the strength where `d` vanishes.

## 1. The question

Of five carriers, which give light and the electron one one-loop price at a strength of the read in `(0, 1]` where light
is the only massless thing, while at that same strength, on the same reader, the walk takes the neutrino member that
moves with the read?

## 2. The five carriers, and the strength

Every carrier is HAND-5's four-band carrier `W = E diag(U, U^dagger) E`, `E = mix(m/2)`, `cos Phi = cos omega cos m`, on
the beat of `beat_list()` from its own start. They differ in the mass `m(lambda, k)` and in the reader behind it
(`p_s(k)` is hop `s`'s leak, `ReadLeak.colour_leak`).

| hypothesis | reader | mass | on the record |
|---|---|---|---|
| **H-F0** | a fresh reader after every hop | `lambda G(k)/3`, the first order | HAND-6 |
| **H-F3** | the same | `K_b = 1 - prod_s (1 - lambda p_s)` | HAND-8, form F3 |
| **H-F5** | the same | `Gamma = -sum_s ln(1 - lambda p_s)` | HAND-8, form F5 |
| **H-K3** | one reader kept across the beat, turned `lambda pi/12` once a frame | the kept leak per beat | KEPT-READ-1's reader |
| **H-K15** | one reader kept across the beat, turned `lambda pi/60` after every hop | `L_lambda = (1/2) sum_+- |n x v_+-|^2` | HAND-9's form 9, the record's working assumption |

**The strength is the read's, within the read, on all five.** `lambda` multiplies each read's own leak, as `CompoundKeep`
defines `Kb lam k` and `Gamma lam k`, and sits in each turn, as HAND-9 places it (`theta_t = lambda pi/60`).
`lambda = 1` is a whole bit at every read on a fresh reader, and a whole bit a beat on a kept reader
(`kept_three_thirds`). A fresh read turned `theta` has the strength `lambda = 1 - cos 2 theta`, the coherence it takes:
one frame's `pi/12` gives `0.1339746`, "one frame's fresh-read strength" (`KEPT_HAND_NOTE.md` section 3), and `pi/4` the
whole bit (`ReadWidth.one_bit_iff`). NU-DOSE-1 writes the same strength as `2 (1 - e^(-h))` and puts HAND-6's `lambda*`
at `h = 0.640986` (`NU_DOSE1_RESULTS_A4.md` lines 10 to 13). So on the F carriers the turn after every hop is
`theta_h = (1/2) arccos(1 - lambda)`.
On F0 the strength within the read and a multiplier are one, since `lambda G/3` is linear. HAND-8's instrument applies a
multiplier, `m = lambda F(k)` (`HAND8_STAKE.md` section 3), and read only at `lambda = 1`, where the two agree, so no
frozen read changes. Below full strength they differ on F3 and F5: F5's node `(pi, pi, pi)` closes at
`j pi / (12 ln 3)` as a multiplier (`0.9532` at `j = 4`, HAND-8's P-Z0) and at `(3/2)(1 - e^(-j pi/12))` within the
read (`0.9736` at `j = 4`). This stake stakes the strength within the read, and B1b's instrument takes it there.

## 3. When a carrier holds

A carrier holds at a strength `lambda*` in `(0, 1]` when three lines hold there together.

- **Line A.** Light is the carrier's only massless thing at `lambda*`.
- **Line B.** `|d(lambda*)| <= b`: `d = delta_gamma - delta_f`, light's axis mean minus the electron's, each as HAND-9
  section 4 reads it; `b = 2e-5`, HAND-6's bar, which HAND-8 and HAND-9 take.
- **Line C.** At `lambda*`, on the carrier's own reader, the walk takes the third pair's member that moves with the
  read. On the beat that is the `k1 = -pi/4` member, HOP-READ-1's MINUS. NU-DOSE-1's WITH names the member that moves
  with the read on its one frame, where it is `k1 = +pi/4` (`KEPT_READ1_STAKE.md`, "What this reads").

A carrier holds when some `lambda*` passes all three lines. Line B holds at the zero of `d` within its bracket
(`zero_between`, section 5); line A holds there by section 4; line C is read at the bracket's `lambda*`, with the
bracket's ends beside (section 6).
Exactly one branch fires on each line, and every bar is the edge of its table's cells: `<=` on the inner cell, `<` and
`>` on the outer ones.

## 4. Line A: light the only massless thing, derived on the F carriers, run on H-K15

| line | branch | by |
|---|---|---|
| A-F0 | **holds** at every `lambda` in `(0, 1]` off the six closings `pi/8`, `0.397241`, `pi/6`, `3 pi/16`, `pi/4`, `0.794481` | `NoLogAtOne.closings`, `gap_iff` |
| A-F3 | **holds** at every `lambda` in `(0, 1]` | `Kb_zero_iff`, `Kb_lt_one`, `no_closing` |
| A-F5 | **holds** at every `lambda` in `(0, 1]` off the closings of section 5's table | `Gamma_zero_iff`; a node closes where `Gamma` is a nonzero multiple of `pi` (`gap_iff`) |
| A-K3 | **fails** at every strength: the eight corners `{0, pi}^3` are massless | at a corner each frame's hops compose to `+-1` (`FRAME_CADENCE_NOTE.md` section 2, item 1), so the beat is its reads alone, along `n`, and the leak is zero (`leak_zero_iff`; `1e-31` at `0.3`, `0.6`, `0.946455`, `1`, `KEPT_HAND_NOTE.md` section 3); the seven corner cones are slower than light (`pi e_a` at `1` along its own axis and `1/3` across, the others at `1/3`; `KEPT_HAND_NOTE.md` section 6, `kept_sums`), so their weight is nonzero (`cone_weight_zero_iff`) and light's logarithm returns (`frame_read_count_log`) |
| A-K15 | **holds** at every rung read, or **FAILS** at a rung where G-Z0 or G-K4 finds a zero of the leak off the origin | run at every rung by G-Z0 and G-K4. The leak lies in `[0, 1)`, so `sin m != 0` wherever `m != 0` (`gap_iff`), and it is zero exactly where both branches' turned hops lie along `n` (`leak_zero_iff`): at the origin alone on the `48^3` grid at `0.3`, `0.6`, `1` (`KEPT_HAND_NOTE.md` sections 1 and 3); every node of the 36 but the origin is gapped, the least `3.604e-5` at `lambda = 1`, and the masses close only as `lambda -> 0`, `(pi, pi, pi)` as `lambda^4` and the other corners as `lambda^2` (`kept_hand/KEPT_NODES.txt`; `HAND9_STAKE.md` section 2: no closing in `(0, 4]`) |

At every strength read, the survey's gap minimum (G-Z0) and, on H-K15, G-K4 check line A again; a strength on a closing
is not read. H-K3 fails line B at every strength as well: with its corners massless,
`d(q) = d_fin - 0.0150107 ln(1/q)` with the words (`KEPT_HAND_NOTE.md` section 3), one price at no strength. H-K3 leaves
the decision here; KEPT-READ-1's MINUS on its reader at `lambda = 1` is printed beside.

## 5. Line B: one price

**A rung** at strength `lambda` reads `+` when `d > b`, `0` when `|d| <= b`, `-` when `d < -b`, and counts toward no
sign when TWO fires there (`|delta_plus - delta_minus| > b` on light's side). The error budget is a gate, as HAND-9's
(`N_gamma` with the balls at most `b/3`, `e_f <= b/3`), so no sign is read within its own error. A rung reads NOT-READ
when a gate is red, a plant is not caught, HAND-6's outcome 2 (RUNS) fires, its replay differs, or its survey's amendment
is not committed before its integral. A rung whose survey finds the exterior's least half-gap below G-Z0's `0.05` is not
read at that strength: G-Z0 reads NOT READ there; this stake counts that rung out of reach: it is recorded, counts
toward no sign, and does not make its line NOT-READ.

**A located zero** lies within a closing-free bracket at most `0.01` wide whose ends are a rung reading `-` and either a
rung reading `+` or a closing whose weight is positive (or the same with the signs reversed), or it is a rung reading
`0`. Its `lambda*` is the linear interpolate between two rungs, or the bracket's middle when one end is a closing. The
bracket builds the hypotheses of `OneSpeed.zero_between`: continuity on a closing-free interval, from the closings'
table, and opposite signs at its ends, from the rungs and the closings' logarithms.

**Forced zeros.** Near a closing `lambda_c` light's price goes as `(w / (24 pi^2)) ln(1 / |lambda - lambda_c|)` on both
sides, `w` the node's `ConeCount` share times `(-1)^n`, since `W = s (-1)^n` at the node (`HAND6_STAKE.md` section 5).
At `(pi, pi, pi)`, `(pi, pi, 0)` and `pi e_a` the mass has no gradient and `w` is exact. As `lambda -> 0` every node
closes and `D0 ~ -1.845477 ln(1/lambda)`, so `d -> -infinity` on every carrier whose mass is `lambda G/3` at first order
(F0, F3, F5). On H-K15 all 36 cones close as `lambda -> 0` and `d_tot` rises from `-infinity` (`KEPT_HAND_NOTE.md`
section 3); the words carry the same cones at `2/3` of the weight with the partners (`OneSpeed.cone_share`), so `d`
rises from `-infinity` too. On an interval free of closings `d` is continuous, and where it runs from `-infinity` to
`+infinity` it vanishes (`zero_between`).

**H-F0: FOUND, settled.** Zeros in `(0, pi/8)` and `(0.397241, 0.589049)` are derived (`HAND6_STAKE.md` section 5; the
same two with the partners, `ONE_SPEED_NOTE.md` line 18). HAND-6 read the third, `lambda* = 0.946455`, by linear
interpolation between `0.90` (`d = -1.5309e-2`) and `0.95` (`+1.1683e-3`) in `(0.794481, 1]` (`HAND6_RESULTS.md`;
sealed `after`). Call them `lambda_1`, `lambda_2`, `lambda_3`. Owed: `lambda_1` and `lambda_2` located (read 6 of
section 9). `lambda_3` is located by HAND-6 amendment 6 when its lines change sign within `0.9400` to `0.95` (a bracket
at most `0.01` wide), its light lines on the processor path by an amendment (`GANTT.md` line 253).

**H-F5: FOUND, settled here.** At a node each hop's leak `p_s` is `0`, `1/6`, `1/3`, `1/2` or `2/3`, or on the two
`theta` orbits `(1 -+ cos theta)/3` and `2 sin^2 theta / 3` (`sin theta = (sqrt 5 - 1)/2`), so `Gamma` at each node is a
sum of logarithms in closed form. Its closings within the read in `(0, 1]` (`n` the multiple of `pi`):

| `lambda` | node | `n` | weight `w`, words |
|---|---|---|---|
| `0.3455 = (3/2)(1 - e^(-pi/12))` | `(pi, pi, pi)` | 1 | `+2.6667`, exact |
| `0.356` | `(pi - theta) eps` | 1 | `+10.04`, the sign HAND-6 uses |
| `0.466` | `(pi/2)^3`, both orbits | 1 | `0` (`corners_cancel`) |
| `0.4872 = (3/2)(1 - e^(-pi/8))` | `(pi, pi, 0)` | 1 | `-8.0001`, exact |
| `0.6114 = (3/2)(1 - e^(-pi/6))` | `(pi, pi, pi)` | 2 | `-2.6667`, exact |
| `0.639` | `(pi - theta) eps` | 2 | `-10.04`, the sign HAND-6 uses |
| `0.8161 = (3/2)(1 - e^(-pi/4))` | `pi e_a`, `(pi, pi, 0)`, `(pi, pi, pi)` | 1, 2, 3 | `+8.8890 + 8.0001 + 2.6667 = +19.5558`, exact |
| `0.828` | `(pi/2)^3` | 2 | `0` |
| `0.865` | `(pi - theta) eps` | 3 | `+10.04`, the sign HAND-6 uses |
| `0.9330 = 2(1 - e^(-pi/5))` | `(2 pi/3) e_a` | 1 | derived in B1b's stake |
| `0.9736 = (3/2)(1 - e^(-pi/3))` | `(pi, pi, pi)` | 4 | `-2.6667`, exact |

`(pi/3) e_a` (`Gamma(1) = 1.4224`) and `theta eps` (`1.769`) never reach `pi`, so the electron's band `F` (the origin and
`+-(pi/3) e_a`) closes nowhere and `delta_f` is continuous on `(0, 1]`. On the exact weights alone four zeros of `d` are
forced: `mu_1` in `(0, 0.3455)`, `mu_2` in `(0.3455, 0.4872)`, `mu_3` in `(0.6114, 0.8161)`, `mu_4` in
`(0.8161, 0.9736)`. Each interval runs from one infinity to the other, and every closing inside it brings the same
infinity on both its sides, or none at weight `0`, so one closing-free piece of it changes sign whatever the inner
weights are. With the signs HAND-6 uses at `(pi - theta) eps`, the pieces are `(0.356, 0.4872)` across the weight-0
closing `0.466`, `(0.639, 0.8161)`, and `(0.865, 0.9330)` if `(2 pi/3) e_a`'s weight is negative or `(0.9330, 0.9736)`
if positive; B1b's stake derives that sign before its first F5 rung. The locating starts there. HAND-8's
`d(1) = -0.1150757` (sealed `after`) forces none in `(0.9736, 1]`.

**H-F3: owed (B1b).** No closing (`no_closing`), `d(0+) = -infinity`, and HAND-8's `d(1) = -0.0597278` (sealed `after`):
no zero is forced; a zero needs a rung reading `+`. The ladder: rungs at `0.9`, `0.8`, `0.6`, `0.4`, `0.2`; a rung reading
`+` brackets a zero on each side, each located by halving.

**H-K15: HAND-9, then the ladder.** No closing in `(0, 4]` and `d(0+) = -infinity`. ONE-SPEED at `lambda = 1` gives
`lambda* = 1`. LIGHT-SLOWER forces a zero in `(0, 1)` (`zero_between`). LIGHT-FASTER forces none, and a zero needs a rung
reading `+`. After TWO, a rung counts only where TWO does not fire. Once HAND-9 is read, and unless it reads ONE-SPEED,
the ladder reads rungs at `0.9`, `0.8`, `0.6`, `0.4`, `0.2`; after LIGHT-SLOWER it stops at the first rung reading `-`
and locates the zero by halving.

**The record's ending condition.** `STEELMAN.md` lines 915 to 916, its item "The forced reader": it "ends if HAND-9
reads the two prices apart at full strength on its carrier beyond the bar". This stake keeps it. A `lambda*` below 1 on
H-K15 holds the hypothesis H-K15, the kept reader turned at every hop, at less than the whole bit a beat; section 8
states each case.

**Line B's branches, exactly one per line, in this order:**

| line | 1 NOT-READ | 2 FOUND | 3 NONE ON THE LADDER |
|---|---|---|---|
| B-F0 | | settled: `lambda_1`, `lambda_2` derived, `lambda_3` read | |
| B-F5 | | settled: `mu_1` to `mu_4` derived | |
| B-F3 | a rung reads NOT-READ | a rung reads `0` or `+` (`d(0+) = -infinity` and HAND-8's `d(1) < 0` force a zero on each side of a `+`) | every rung in reach reads `-` or counts toward no sign |
| B-K15 | HAND-9 reads NOT-READ, or after LIGHT-FASTER or TWO a rung reads NOT-READ | HAND-9 reads ONE-SPEED or LIGHT-SLOWER (`zero_between`), or a rung reads `0` or `+` | HAND-9 reads LIGHT-FASTER or TWO, and every rung in reach reads `-` or counts toward no sign |

**The locating lines**, for each carrier with a zero derived or bracketed by a rung, exactly one branch in this order:

| line | 1 NOT-READ | 2 STOPPED | 3 LOCATED | 4 PART IN REACH |
|---|---|---|---|---|
| L-F0 | a rung reads NOT-READ | line C read MINUS at an earlier `lambda*` of F0 | `lambda_1` and `lambda_2` located | a zero below the lowest rung in reach or within `0.02` of a weight-0 closing (`pi/6`; `0.466`, `0.828`), the rest located |
| L-F5 | a rung reads NOT-READ | line C read MINUS at an earlier `mu` | `mu_1` to `mu_4` and any zero the `0.99` rung brackets located | as on L-F0 |
| L-F3 | a rung reads NOT-READ | line C read MINUS at an earlier `lambda*` of F3 | every zero about a `+` rung located, a `0` rung counting as one | a zero below the lowest rung in reach, the rest located |
| L-K15, after LIGHT-SLOWER | a rung reads NOT-READ | (none) | the zero located | the zero below the lowest rung in reach |
| L-K15, after a rung reads `+` or `0` | a rung reads NOT-READ | line C read MINUS at an earlier `lambda*` of H-K15 | every zero about a `+` rung located, a `0` rung counting as one | a zero below the lowest rung in reach, the rest located |

A zero out of reach takes no line C, is recorded with its bracket, and gives its carrier no hold.

## 6. Line C: the neutrino member on the carrier's own reader

**The read.** HOP-READ-1's line M3H as frozen (`HOP_READ1_STAKE.md`): the beat's fifteen hops on the hop blocks at
`L = 16`, the plane across the middle axis, a turn of the reader after every hop at placement (F), the third pair's
members at `k1 = +-pi/4`, `G` the slope of `-ln F`, `Delta = G(k1 = -pi/4) - G(k1 = +pi/4)`, the bar `z_G` by reader,
the control C1H, each stage read twice and compared byte for byte. By reader:

- **The F carriers** (H-F0, H-F3, H-F5): a fresh reader at every hop, its average taken after every hop (the schedule
  G-RESET's plant builds), the turn `theta_h = (1/2) arccos(1 - lambda*)` after every hop. One read serves every F
  carrier at a strength. The schedule mixes after every hop, fifteen times a beat:
  `z_G = c_T (30 n + 15) eps / F_min`, `c_T` over `ceil(T/8)..T` printed at the `T` G-RANGE-F sets
  (`c_T = sum_t |t - t_m| t / sum_t (t - t_m)^2`, `t_m` the window's mean beat; `1.930086` over beats 22 to 171).
- **H-K15:** HOP-READ-1 as frozen with `theta_h = lambda* pi/60`, its bar `z_G = 1.930086 (30 n + 1) eps / F_min`, one
  mixture a beat, over beats 22 to 171. At `lambda* = 1` it is HOP-READ-1's M3H, read MINUS (sealed `after`).

| order | name | reading |
|---|---|---|
| 1 | **NOT-READ** | a gate red, a replay differing, or the two reads of the stage differing in a byte |
| 2 | **PLUS** | `Delta < -2 z_G`: the walk takes more from the `k1 = +pi/4` member, on the beat the member moving against the read |
| 3 | **MINUS** | `Delta > 2 z_G`: the walk takes more from the `k1 = -pi/4` member, on the beat the member moving with the read; **line C holds** |
| 4 | **TIE** | `|Delta| <= 2 z_G` |

C1H fails when `Delta_1H <= 2 z_G1`; a failing C1H is printed beside the branch and voids none (HOP-READ-1).

Line C is read at each located `lambda*` and at its bracket's two ends, three stages on one line, the branch at
`lambda*` staked and the ends printed beside. Where the three branches differ, the bracket is halved to at most `0.001`
wide and line C read again at its new `lambda*`, which is staked. A carrier's locating stops at its first `lambda*` that
reads MINUS, which settles the carrier; under MANY with NOT BY THE WHOLE BIT its other `lambda*` are located and read
before line W's stake.

## 7. Line D of PARTNER-SPEED-1: beside, not in `d`

**Decided: line D does not enter `d`.**

- `d` is the words' difference on every frozen line this stake uses: HAND-6, HAND-8 and HAND-9 stake it so, with `d_tot`
  beside, and one bar `b` reads it on all five carriers.
- Line D is staked on F3 at `lambda = 1` only (`PARTNER_SPEED1_STAKE.md`, "The carrier (B1)"). Taking it into `d` there
  would read F3 on another quantity than the other four carriers.
- The partners multiply every closing's weight by `3/2` and keep its sign (`OneSpeed.cone_share`, `closing_weight`), so
  every zero section 5 forces is forced with the partners too (F0's two, `ONE_SPEED_NOTE.md` line 18; F5's four,
  `closing_weight`). They move where it lies: on
  F0 the window's zero to about `0.994` (`ONE_SPEED_NOTE.md` section 5c).

**How.** Line D's branch, when B3 reads it, is printed beside B-F3 at `lambda = 1`, and HAND-9's `d_tot` beside B-K15 at
`lambda = 1`. Neither decides. The draft GANTT lists B3 as a prerequisite of B4a; this decision does not wait on it.

## 8. The decision: outcomes, exactly one, in this order

| order | name | reading |
|---|---|---|
| 1 | **WAITING** | a line of sections 5 and 6 that the decision rests on reads NOT-READ |
| 2 | **ONE** | exactly one carrier holds |
| 3 | **NONE** | no carrier holds |
| 4 | **MANY** | two or more carriers hold |

What each states:

- **WAITING:** the gate and its number. The fault is fixed by an amendment committed alone, saying what was already
  seen; the read is made again; the decision is taken when no line it rests on reads NOT-READ.
- **ONE, H-K15 at `lambda* = 1`:** the record's working assumption gives the hand at the whole bit and stands as read.
- **ONE, H-K15 at `lambda*` below 1:** HAND-9 read the two prices apart at full strength, which ends the record's
  working assumption as banked (`STEELMAN.md` lines 915 to 916); the kept reader turned at every hop gives the hand
  below the whole bit. Owed: what holds the read at `lambda*` from the last move on (B4).
- **ONE, an F carrier:** a fresh reader after every hop holds at `lambda*`, a read against the record's working
  assumption; the carrier that holds and its `lambda*` go to the research lead; this stake rules no carrier the hand's.
  Owed: what holds the read at `lambda*` (B4).
- **NONE:** the five carriers give no hand; the record's working assumption and this record go to the research lead.
  The run that opens is HAND-CARRIER-2: the kept reader's other forms and placements the record holds, each on lines A
  to C: the share by size (form 10), the rate `-ln(1 - L)` (form 11), and the relational closure's interior placements
  PAIR_A and PAIR_B (`RelationalEndToEnd.rca_end_to_end`; `ASTRA_SCREEN1_RESULTS_2026-12-15.md`: the `(pi, pi, pi)`
  gap `5.08e-3`, 141 times HAND-9's `3.6e-5`, and no zero off the origin on `48^3`). The kept reader read MINUS at
  every placement and share read (HOP-READ-1), and the interior placements lift the sign `-1` cone whose
  near-logarithm carries HAND-9's forecast.
- **MANY:** line R, then line W.
- No outcome moves a row of the fair table by itself; a row moves with a derivation and its record.
- In every outcome HAND-9's branch states the working assumption's standing: ONE-SPEED, it stands as read;
  LIGHT-FASTER or LIGHT-SLOWER, it ends as banked (`STEELMAN.md` lines 915 to 916); TWO, a read against it
  (`HAND9_STAKE.md` section 5); each goes to the research lead with this record.

**Line R, the whole bit** (from the record of sections 5 and 6; no new run). The ripples ask the hand under `1.21e-5` at
the last move. At light's share `3/16` that holds the strength within `w = 1.21e-5 / ((3/16) |d'(lambda*)|)` of
`lambda*` (`EndToEnd.diff_hand_window`, `hand_at_last_move_diff`; `w = 1.96e-4` on F0), `d'` from the two rungs about
`lambda*`. The whole bit, `lambda = 1`, is the strength the record derives (`ReadWidth.one_bit_iff`;
`NU_DOSE1_RESULTS_A5.md` line 51) and needs no hold.

| order | name | reading |
|---|---|---|
| 1 | **THE WHOLE BIT** | exactly one carrier holds at a `lambda*` with `|1 - lambda*| <= w` |
| 2 | **NOT BY THE WHOLE BIT** | none does, or more than one |

THE WHOLE BIT: the carrier that holds and its `lambda*` go to the research lead; this stake rules no carrier the hand's.
NOT BY THE WHOLE BIT passes to line W.

**Line W, the next order of a closed set's mass.** The contact that turns the hand also sizes the next order of a closed
set's mass, `0.072` under the count at a contact rate of half the read's turn (`STEELMAN.md` line 805; WORD-COST-4,
`CLOSED_SET_MASS.md`). W's own stake, committed alone before its read, maps each surviving `lambda*` to its contact rate.
The bar is the measurement's: the ratio of the sixteen to the proton within `0.065` of `5.364` (`CLOSED_SET_MASS.md`
line 65).

| order | name | reading |
|---|---|---|
| 1 | **NOT-READ** | a gate of W red, or W's stake not frozen before its read |
| 2 | **ONE PASSES** | exactly one surviving carrier with `|ratio - 5.364| <= 0.065` |
| 3 | **NONE PASSES** | none |
| 4 | **MORE THAN ONE** | two or more |

ONE PASSES: the carrier that holds and its `lambda*` go to the research lead; this stake rules no carrier the hand's.
NONE PASSES and MORE THAN ONE go to the research lead with the survivors and their
`lambda*`; where the survivors share one reader (F0 and F5), what decides between them is which map from leak to mass is
the walk's, campaign 100b's question (`HAND9_STAKE.md` section 2).

## 9. The owed reads, in order

Each read is staked by this stake's rules. What its instrument adds (a survey, a bar restated for its strength) is an
amendment to this stake, committed alone before that read. A gate fails if its plant is not convicted. A red gate means
no staked read is taken: the line reads NOT-READ, the fault or an underived bar is fixed by an amendment committed alone
that says what was already seen, and the read is made again. Kernel tiers: line C on KEPT-READ-1's hand-written
WebAssembly fork (`fork.wasm`) with its Rust referee `kr1ref`; light and the electron on HAND-9's forks of HAND-8's
certified WebAssembly kernels (light `kernel_h8.wasm` 91e5f2a6; the electron `kernel_h8e2` 2e0149ed alone,
`SPEC_HAND9_MASS.md` line 15, its F5 rows equal to `kernel_h8e`'s 46db2f11 by 1b2a7f68 on `hand1/h5-electron`;
`HAND8_RESULTS.md` on `hand1/hand6-run`), bit for bit with their Rust referees. Light runs on the processor path, which
gives the card's bits (GANTT B1, the cross-machine replay); the electron and line C on the processor; one job at a time
under `nice -n 19`, through the machine's scheduler where it has one.

1. **Line C at `lambda_3 = 0.946455`, the F carriers' reader** (B4a). Its staked stage waits on nothing; where its
   three stages differ, the halving starts from amendment 6's lines. Instrument: HOP-READ-1's fork unchanged
   (KEPT-READ-1's `kept_read1/kernel/fork.wasm`, sha256 `3b92a917...`; host `hop_read1/hr1.mjs`, sha256 `46f51229...`;
   referee `kr1ref`, branch `kernel/kept-read1` at 4c08d0fe) on the fresh schedule, its f64s stated: `lambda_3` the
   literal `0.946455`, `c = sqrt(1 - lambda/2)`, `s = sqrt(lambda/2)` (`theta_h = 0.758613`); the bracket's ends `0.90`
   and `0.95` and `0.9457` (`LAMBDA_STAR_PREDICTIONS.md`'s interpolants) printed beside. The referee and the host's stage
   gain the fresh schedule, the same operations in the same order, committed together after this stake freezes and
   before any read, as HOP-READ-1's referee gained the hop schedule. Gates and plants: HOP-READ-1's G-FORK, G-TURN,
   G-HOP, G-SERIES-H (on the fresh schedule), G-PLACE-H, G-REPLAY-K1, G-MODE and G-ZERO (its bar `(30 n + 15) eps T` at
   the `T` G-RANGE-F sets) with their plants, and in place of G-RESET, G-MIX and G-RANGE:
   - **G-RESET-F (within `(30 n + 30) eps = 4.33e-13`).** With the hops replaced by the identity, two beats of thirty
     fresh reads at `theta_h` equal the closed form within `(30 n + 30) eps = 4.33e-13` a word: the diagonal kept, the
     coherence times `(1 - lambda)^30`. Plant: the reader kept across the beat: convicted.
   - **G-RANGE-F (`F >= 0.25`, `T >= 2`).** Before the third pair is read, `T` is set from C1's series at the same
     `theta_h`: the last beat, at most 171, with `F >= 0.25` on both C1 members, and `T >= 2`; the slope's window runs
     from beat `ceil(T/8)` to `T` (HOP-READ-1's 22 to 171 at `T = 171`). It reads `F >= 0.25` on every staked series
     over beats 1 to `T`; `T < 2` or a failed pre-check makes line C NOT-READ until an amendment. Plant: `T` doubled,
     pre-checked to fire.
   - **G-REPLAY-H1 (EXACT).** HOP-READ-1's M3H replayed bit for bit, `+1.124974e-3` (`3f526e7b485532ea`). Plant:
     `theta_h = pi/30`: convicted.
2. **HAND-9 at `lambda = 1`** (B2), as frozen. Instrument: forks of HAND-8's light and electron kernels with forms 9, 10
   and 11 (`engine/kernel/SPEC_HAND9_MASS.md`, committed alone at 51f688d2f7dab4a14caa0503ab35b66c2c85eb73); referees
   `holon_kernel_ref::kept9` (64909753f19b0bcef6d7917a2880bb4cd0f22d22), `hand5`, `h5e`, `holon_unify::hand6`. Built on
   `hand1/hand9` to 705f9852ac2d6a975f8ef4b1d8d530fa138edb5d: the referee and its gates G-K2 to G-K5; its tip is now
   753a9637 (G-K1's example committed, unrun). Gates and plants: `HAND9_STAKE.md` section 3. First owed, each committed
   alone before the rerun: HAND-9's amendment moving light's lines from the card to the processor path (GANTT B2);
   G-K2's twelve-digit clause, red (`3.7e-14` against `1e-14` at starts 1 and 2, where the record prints twelve
   decimals, half a unit `5e-14` at values in `[0.1, 1)`), an underived bar, fixed by an amendment. Then the kernel
   forks, G-K0, G-K1, the survey's amendment, the read.
3. **B1 lands** (B1; no new read): the landing alone. HAND-8's replay is done: all ten of light's lines equal pass 1
   (`HAND8_RESULTS.md` lines 87 to 88 at fd4c442e, `hand8_runs/REPLAY.txt`), and the cross-machine replay on the
   processor path gives F3 equal (`GANTT.md` line 146). The landing: the electron gates' record merged
   (`unify/hand8-electron-gates` at fcbb2098871bee142aac426af47d1f1066874048), and the stake, amendments, results and
   runs landed on main with the freeze commit cited in full. B-F3 and B-F5 are judged only after it.
4. **B1b, ladders on F5 and F3** (B1b; its own stake, committed alone before any rung, carries this rule). Instrument:
   HAND-9's forks, which carry HAND-8's forms 0, 3 and 5 bit for bit (G-K0) and the node balls, with forms 3 and 5
   gaining the strength within the read (`K_b(lambda, k)`, `Gamma(lambda, k)`: the hop's keep
   `r_t = ((3.0 - lam) + lam * cs_t)/3.0`, each `(2.0 + cs_t)` of HAND-8's functions written
   `((3.0 - lam) + lam * cs_t)`; form codes and vertices in an amendment of `SPEC_HAND9_MASS.md`, committed alone before
   code, which derives G-IN1's bar). The new codes refuse `lambda > 1`, since `ln_k` holds on `[1/3, 3]`
   (`SPEC_HAND8_MASS.md` section 3). A ball at every node whose half-gap at the rung is below `0.1`. Gates at every rung:
   HAND-8's G-M0 to G-M2 with P-M0 to P-M4, G-M0 (i) at `lam = 0.25` restated on the new codes and G-M0 (ii) restated on
   the processor path; HAND-9's G-BALL with P-BALL; HAND-6's G-ZT and G-Z0 to G-Z8, P-Z0 restated at the closing nearest
   the rung on F5, and on F3, HAND-8's P-Z0, form 3 as a multiplier at `3.141599`; HAND-5's G-W0 to G-W9; the survey's
   amendment before the rung's integral. New:
   - **G-IN0 (EXACT).** At `lambda = 1` the forms within the read equal HAND-8's forms 3 and 5 in every bit at HAND-6's
     1,400 modes and HAND-5's 1,000 loop points. Plant P-IN0: each hop's leak scaled by `1 + 1e-6` in the kernel alone:
     bits differ.
   - **G-IN1 (within the bar the `SPEC_HAND9_MASS.md` amendment derives).** At `lambda = 0.5` and `0.8`, at 1,000 LCG
     modes, the mass equals the referee's
     `CompoundKeep` forms. Plant P-IN1: the strength applied as a multiplier, `0.6070988` against `0.6614993` at
     `(pi/3) e_a` on form 3 at `lambda = 0.8`: G-IN1 fails by `0.054`.

   Rungs: F5 first, its forced zeros from the highest down (`mu_4`, `mu_3`, `mu_2`, `mu_1`), each piece of section 5
   halved from its middle until located, every F5 rung at least `0.02` from `0.466` and `0.828`, then one rung at
   `0.99`; then F3 at `0.9`, `0.8`, `0.6`, `0.4`, `0.2`, and
   halving about any `+`. Line C follows each located `lambda*` on read 1's instrument.
5. **The ladder on H-K15** (B4a; once HAND-9 is read, unless it reads ONE-SPEED). Instrument: HAND-9's forks at form 9
   with `theta_t = lambda pi/60`. Gates and plants: HAND-9's at every rung, with G-K4's bar restated as `1e-6 lambda^4`
   (P-K4, the read once a frame, gave `1.6e-32` at `lambda = 1`, `hand9_runs/gk4_plantpk4.txt`), G-K5's as
   `0.658871 K_b(lambda, (pi/3) e_a)` (P-K5, form 3, gives `K_b` itself; G-K5 read `0.150508` at `lambda = 1`), P-Z0
   restated at the rung's least node, and the survey's amendment per rung. Rungs as section 5. Line C at each located
   `lambda*` on HOP-READ-1's fork with `theta_h = lambda* pi/60`.
6. **The F0 locating reads** (B4a; only while line C has read no MINUS on F0). Instrument: HAND-9's forks at form 0, bit
   for bit HAND-8's and HAND-6's (G-K0), with the balls; gates as read 4. `lambda_2` in `(0.397241, 0.589049)` with every
   rung at least `0.02` from `pi/6`; `lambda_1` in `(0, pi/8)`, with rungs down to `0.05`, where every node's half-gap
   is at least `0.0583` (`lambda G/3`, `G` at least `3.5`, at `(pi/3) e_a`) and the ridges' at least `0.0595` (`G` from
   `3.57`; `HAND6_STAKE.md` section 5), above G-Z0's `0.05`. Line C at each located `lambda*`.
7. **Line W's stake** (B4a; only under MANY with NOT BY THE WHOLE BIT).

## 10. Runs

**Runs.** Each staked read is two runs, the pass and its replay in order, compared byte for byte in every field but the
thread count and the seconds. A line C read is three stages: `lambda*`, staked, and its bracket's two ends, one run each.
Its staked stage takes three runs on the F carriers, the third from a fresh build of the frozen commit with another
thread count: it is the open question here, with no read on its own reader. A third run that differs from the first two
in a byte makes the line NOT-READ until an amendment.

| read (section 9) | reads, fewest to most | runs, fewest to most |
|---|---|---|
| 1, line C at `lambda_3`, with `0.9457` and the ends; up to 6 F0 rungs and one more line C when the ends differ | 1 to 8 | 6 to 23 |
| 2, HAND-9 | 1 | 2 to 3 |
| 3, B1 lands: the landing alone | 0 | 0 |
| 4, B1b on F5: 5 to 20 rungs, line C at 1 to 4 zeros | 6 to 24 | 15 to 60 |
| 4, B1b on F3: 5 to 15 rungs, line C at 0 to 2 zeros | 5 to 17 | 10 to 40 |
| 5, the H-K15 ladder: 0 to 15 rungs, line C at 0 to 2 zeros | 0 to 17 | 0 to 38 |
| 6, F0 located: 0 to 11 rungs, line C at 0 to 2 zeros | 0 to 13 | 0 to 32 |
| all | 13 to 80 | 33 to 196 |

## 11. The record's working assumption, and forecasts written with a result in view

- **The record's working assumption favours ONE: H-K15 at `lambda* = 1`.** It banks the reader as forced (2026-12-15):
  one reader kept and turned at every hop, a whole bit a beat. On it line A holds at every strength, line C reads MINUS
  at full strength (HOP-READ-1, `1.12e-3` a beat), and kept readers take that member at every placement and share read;
  fresh readers took the other member on the beat (KEPT-READ-1 beside (i), `-9.03e-5`, PLUS).
- **What else the record holds.** F0 and F5 have their `lambda*` by derivation, so each falls to line C alone. HAND-9's
  own forecast, LIGHT-FASTER, leaves H-K15 no forced `lambda*` (no closing, `d(0+) = -infinity`). And NU-DOSE-1's
  AGAINST at `0.946455` and 1, on one frame with a fresh reader each frame, took the `k1 = -pi/4` member, the member
  that moves with the read on the beat; the F carriers' own reader has no read.
- **Written with a result in view.** HAND-9's forecast, LIGHT-FASTER, was written after HAND-8's first pass read light
  faster on F3 and F5 (`HAND9_STAKE.md` section 6 cites it); it counts zero. This stake was written with section 12 in
  view: line C on the F carriers after NU-DOSE-1's amendments 4 to 8 and KEPT-READ-1's beside lines, B-F3 and B-F5
  after HAND-8's `d(1)`, B-K15 after HAND-9's forecast. Each comparison of a seen line is sealed `after` and counted
  apart (CIRISStudy `format/FORMAT.md` lines 103 to 127).

## 12. Seen when this was written (each sealed `after`)

- **HAND-6, F0** (`HAND6_RESULTS.md`): `d(1) = +0.0127773` (`delta_gamma = 0.034147230`, `delta_f = 0.0213699295377`);
  the ladder `0.82: -8.0331e-2`, `0.86: -3.6086e-2`, `0.90: -1.5309e-2`, `0.95: +1.1683e-3`, `1: +1.27773e-2`;
  IN THE WINDOW (1), `lambda* = 0.946455` by linear interpolation in `(0.79448, 1]`. `LAMBDA_STAR_PREDICTIONS.md`
  (a214afbe1c2c73bccb5b2a9f3880a60e167f5d13): the interpolants give `0.9457 +- 6e-4`.
- **HAND-8 at `lambda = 1`**, on `hand1/hand6-run` at 5d040e5d8436778204eca50a40b267c9129517d5 (`HAND8_RESULTS.md`
  lines 33 to 40): F3 `d = -0.0597277900`, F5 `d = -0.1150757298`, LIGHT-FASTER on both. All ten of light's lines
  replayed equal to pass 1 (`HAND8_RESULTS.md` lines 87 to 88 at fd4c442e, `hand8_runs/REPLAY.txt`), and the
  cross-machine replay on the processor path gives F3 equal (`GANTT.md` line 146). HAND-5's electron gates G-W0, G-W3,
  G-W8 and G-W9 ran after both reads (`unify/hand8-electron-gates` at fcbb2098871bee142aac426af47d1f1066874048), green
  with every plant convicted.
- **HOP-READ-1** (`HOP_READ1_RESULTS.md`): M3H MINUS, `Delta = +1.124974e-3` a beat (`3f526e7b485532ea`), bar
  `2.888e-12`; beside, placement (H) `+4.47e-5`, by size `+8.31e-4`, once a frame `+1.594597e-4`, all MINUS; C1H holds.
- **KEPT-READ-1** (`KEPT_READ1_RESULTS.md`): M3K MINUS, `Delta = +1.594597168e-4` (`3f24e6948982e840`) at `pi/12` a
  frame (`lambda = 1` on H-K3; `0.1339746` a read); its forecast PLUS not met; beside (i), the beat with a fresh reader
  each frame, `-9.03e-5`, PLUS; beside (ii), one frame with the kept reader, `+6.48e-4`, MINUS.
- **NU-DOSE-1**, one frame repeated with a fresh reader each frame: WITH for `lambda` from `0.0056998`
  (`NU_DOSE1_RESULTS_A4.md` line 40; amendment 4, 313760458615a3e79e12d1712d05d4b3a9148e63) to `0.6242268`
  (`NU_DOSE1_RESULTS_A5.md` lines 15 and 20 to 21; amendment 5, 6f4a8607d74d9fbee0df89a8cfb6902b8a92b706, frozen at
  82aaf7233e84aa40d6e15fad2aa671f9f6d2359d); AGAINST at `lambda* = 0.946455` (`Delta_3 = +1.027813e-5`) and at 1
  (`+1.178176e-5`) (A4 lines 15 to 16 and 37 to 38); WITH at `3/16`, `1/3`, `1/2` (`NU_DOSE1_RESULTS_A7.md` lines 13 to
  15) and at `0.1339746` (`-1.553700760e-6`) and `1/3` (`-5.579014276e-6`) (`NU_DOSE1_RESULTS_A8.md` lines 11 to 12);
  A5 line 57 is superseded: `thirds_in_window` puts `1 - sqrt 3 / 2` and `1/3` in the window, and A8 reads both WITH.
- **HAND-9:** frozen, unread, forecast LIGHT-FASTER. Its instrument on `hand1/hand9` to
  705f9852ac2d6a975f8ef4b1d8d530fa138edb5d: `SPEC_HAND9_MASS.md`, the referee `kept9`, the referee gates G-K3, G-K4
  (the least corner `3.6036e-5`) and G-K5 (the largest `0.150508`) green with plants caught, and G-K2 red on its
  twelve-digit clause alone (`3.705e-14` against `1e-14`, `hand9_runs/gk2.txt`; read 2).
- `KEPT_HAND_NOTE.md` (the record's working assumption, the zero sets, the once-a-frame prices);
  `kept_hand/KEPT_NODES.txt`; `FRAME_CADENCE_NOTE.md`;
  `COMPOUND_KEEP_NOTE.md` (F3's least half-gaps `0.530`, `0.645`, `0.714`, `0.738` at `0.6`, `0.8`, `0.9457`, 1);
  `ONE_SPEED_NOTE.md` (section 5c: with the partners, `c* = 0.0207506`, `c(1) = 0.0226886`, the zero at about `0.994`);
  `PARTNER_SPEED1_STAKE.md` (forecast `delta_f^Y` near `+0.023`, `delta_gamma^phi` near `+0.017`);
  `ASTRA_SCREEN1_RESULTS_2026-12-15.md` (screening: the interior placements' gaps).

## 13. The seven things each read banks

For every read of section 9 the results bank the seven things CIRISStudy's `harness/bank.py` looks for:

1. **Sealed:** the plan frozen before the result. This stake and the read's amendment are frozen and committed before
   its first integral, and the results cite the freeze commit in full, forty hex digits.
2. **Serves:** the GANTT task in the plan. B4a here; B2 in HAND-9; B1b in B1b's stake; B1 in HAND-8's landing.
3. **Rules:** every outcome, sections 4 to 8, and its count of runs, section 10.
4. **Answer:** each rule's whole result in one place. The results open with one table, a row for every line of sections
   4 to 8 (A, HAND-9, B, L, C, R, W and the decision), each with the branch that fired in this stake's word.
5. **Numbers:** every number in a kept file. The runs go under `conformance/unify/hand_carrier1_runs/` with a
   `SHA256SUMS`, and the results name each file by its digest.
6. **Rerun:** the full commit of the stake and of the instrument, and the literal command as run, with the machine's
   scheduler call where it has one.
7. **Times:** the start and the end of every run, as date, time of day and zone (ISO 8601).

The regime of every number read: the beat of `beat_list()` from its own start; HAND-5's four-band carrier with each
form's mass at strength `lambda` within the read (section 2); `d` at zero external momentum as HAND-6 reads it, taken
before the least node scale at the strength read; `C_O = -1/(40 pi^2)`; light's axis mean (HAND-6 amendment 4); the
electron by Route R at the readout `(3, 1.8, 0.8) mu`, levels 3 and 4 (HAND-5 amendment 3); `b = 2e-5`; line C on the hop
blocks at `L = 16`, the plane across the middle axis, placement (F), the third pair at `k1 = +-pi/4`, `G` the slope of
`-ln F` over beats `ceil(T/8)` to `T` (`T = 171` on the kept reader).

misfits: M-SPINE-UNREAD, M-BOUND-HYPOTHESIS-UNMET, M-BAR-FROM-THE-READ, M-RETRODICTION-AS-PREDICTION, M-UNTESTED-GAP,
M-VERDICT-DROPS-A-STAKE, M-EXIT-DISCRIMINATOR, M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-LOOP-BLIND,
M-VOLUME-SCALE, M-DEVICE-CLASS, M-PROVENANCE-OVERREACH, M-STALE-INSTRUMENT, M-REFEREE-FIT-FORM,
M-CHEAPER-THAN-ITS-PRICE

- M-SPINE-UNREAD: section 0. The stake reads the objects the spine names (the beat, the fresh and kept readers' leaks,
  the closings) and tests none of its theorems.
- M-BOUND-HYPOTHESIS-UNMET: the reads construct the hypotheses of the theorems they lean on. `zero_between`: continuity
  by a closing-free bracket (section 5's table and `NoLogAtOne.closings`), opposite signs by rungs read beyond `b` or a
  closing's logarithm. `Kb_zero_iff`, `Gamma_zero_iff`, `no_closing`: `0 < lambda <= 1` by every rung in `(0, 1]`.
  `leak_zero_iff`: the unit axis `n = (1, 1, 1)/sqrt 3` by the read's axis, which P-K2 moves.
- M-BAR-FROM-THE-READ: `b = 2e-5` is HAND-6's; the rungs and the brackets' `0.01` and `0.001` are set here before any
  read; line W's `0.065` is the measurement's error.
- M-RETRODICTION-AS-PREDICTION: HAND-9's forecast and this stake were written with section 12 in view; those
  comparisons are sealed `after` and counted apart.
- M-UNTESTED-GAP: line C on the F carriers has no read on its own reader; the record's reads are of other readers
  (NU-DOSE-1 on one frame, KEPT-READ-1 beside (i)), stated as such, and it takes three runs.
- M-VERDICT-DROPS-A-STAKE: the results give every line's branch in one table (section 13, item 4), the lines that decide
  and those printed beside alike.
- M-EXIT-DISCRIMINATOR: a carrier's locating stops at its first `lambda*` that reads MINUS, and every ladder records why
  it stopped: a MINUS, a bracket at width, a rung out of reach, or the rungs spent.
- M-PLANT-OBS, M-PLANT-SECTOR: each new plant is nonzero in the sector the plant acts on, the quantity its gate reads:
  P-IN0 the kernel's mass bits; P-IN1 the strength's place in the mass (`0.054` at `(pi/3) e_a`); G-RESET-F's plant the
  reader's density over a beat; G-RANGE-F's the series' `F`; G-REPLAY-H1's the take `Delta`. Every plant of HAND-9,
  HAND-8, HAND-6, HAND-5 and HOP-READ-1 stands at each rung, as restated in section 9.
- M-CONTROL-CANNOT-FAIL: C1H fails when `Delta_1H <= 2 z_G1`; every line read has at least three live branches, but
  A-K15, which has two, holds and FAILS, each live.
- M-LOOP-BLIND: "loop" is the one-loop self-energy of light and of the electron, a sum over the zone, as HAND-6 states it.
- M-VOLUME-SCALE, M-DEVICE-CLASS: as HAND-6, HAND-8 and HOP-READ-1 state them: one box, `L = 16`, for line C; light on the
  processor path, bit for bit with the card's files and its referee.
- M-PROVENANCE-OVERREACH: the results record the sha256 of every kernel, referee binary and host for every read.
- M-STALE-INSTRUMENT: every instrument named is cited by its commit or digest; the files this stake creates are declared
  new.
- M-REFEREE-FIT-FORM: G-IN1's referee values are `CompoundKeep`'s closed forms, with no extrapolation; the rest as HAND-6
  and HAND-8 state it.
- M-CHEAPER-THAN-ITS-PRICE: every rung's survey amendment prints the exterior grid's and the balls' point counts before
  its integral, as HAND-9's does.

witness: `CIRISHolon.StraightLine.step2_three_frames_one_beat`, `CIRISHolon.ReadStack.kept_three_thirds`,
`CIRISHolon.ReadStack.fresh_three_thirds`, `CIRISHolon.ReadLeak.hop_keep`, `CIRISHolon.CompoundKeep.Kb_zero_iff`,
`CIRISHolon.CompoundKeep.Gamma_zero_iff`, `CIRISHolon.CompoundKeep.no_closing`,
`CIRISHolon.CompoundKeep.frame_read_count_log`, `CIRISHolon.KeptLeak.leak_zero_iff`, `CIRISHolon.KeptLeak.end_form`,
`CIRISHolon.KeptLeak.kept_sums`, `CIRISHolon.KeptLeak.cone_weight_zero_iff`, `CIRISHolon.MirrorCarrier.node_carrier`,
`CIRISHolon.WilsonRead.gap_iff`, `CIRISHolon.NoLogAtOne.closings`, `CIRISHolon.OneSpeed.zero_between`,
`CIRISHolon.OneSpeed.log_not_identity`, `CIRISHolon.OneSpeed.cone_share`, `CIRISHolon.NuThirdRead.third_read_table`,
`CIRISHolon.EndToEnd.diff_hand_window`, `CIRISHolon.EndToEnd.hand_at_last_move_diff`
