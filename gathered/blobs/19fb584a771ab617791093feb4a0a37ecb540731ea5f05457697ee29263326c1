# HAND-LADDER-1 (B1b): the ladders on F5 and F3 below the whole bit. DRAFT, not frozen

Task B1b (GANTT B1b; HAND-CARRIER-1 read 4). This is the stake section 9 item 4 of `HAND_CARRIER1_STAKE.md` names: "its
own stake, committed alone before any rung, carries this rule". Parent: `HAND_CARRIER1_STAKE.md`, frozen at
6845c60957016405a0e3ff7605f80d8db3be1cd3, with amendment 1 (`HAND_CARRIER1_AMEND1.md`, 1fff8951). Instrument contract:
`engine/kernel/SPEC_HAND9_MASS.md` (51f688d2) with its amendment 1 (`SPEC_HAND9_MASS_AMEND1.md`, 110e33d2 and f965259e,
ruled by the research lead at f965259e: the codes `12` and `13`, P-IN0 on bit `0x200`, the referee route, and the
vertices with G-M1 and P-IN2): forms `12` (`K_b(lambda, k)`) and `13` (`Gamma(lambda, k)`) with the strength within the
read. This draft goes to one adversarial review, then the research lead freezes it; no rung is read before the freeze.

## 0. The spine and the record, read first

- The masses are `CompoundKeep`'s: `Kb lam k = 1 - prod_s (1 - lam p_s)` and `Gamma lam k = -sum_s ln(1 - lam p_s)`,
  `p_s` hop `s`'s leak (`ReadLeak.colour_leak`). `Kb_zero_iff` and `Gamma_zero_iff` put their zeros at the origin alone
  for `0 < lam <= 1`; `no_closing` keeps `K_b` below `1` (`< pi`), so F3 has no closing; F5's node closes where `Gamma`
  is a nonzero multiple of `pi` (`WilsonRead.gap_iff`, `MirrorCarrier.node_carrier`).
- `d = delta_gamma - delta_f` is continuous on every closing-free interval and runs to `+-infinity` at a closing as
  `(w / (24 pi^2)) ln(1 / |lambda - lambda_c|)` (`HAND6_STAKE.md` section 5); a sign change on a closing-free interval
  gives a zero (`OneSpeed.zero_between`, on `hand1/carrier1-stake`).
- This stake tests none of these theorems. It reads the objects they name, `d` at a strength on F5 and F3, and its rungs
  construct the hypotheses of `zero_between`: a closing-free bracket (section 3's table) and opposite signs at its ends
  (rungs read beyond `b`, or a closing's logarithm whose weight's sign section 2 derives).

## 1. Seen when this was written (each sealed `after`)

- **HAND-8 at `lambda = 1`** (`HAND8_RESULTS.md` lines 33 to 40, on `hand1/hand6-run` at
  5d040e5d8436778204eca50a40b267c9129517d5): F3 `d(1) = -0.0597277900`, F5 `d(1) = -0.1150757298`, LIGHT-FASTER on both;
  replayed on this Mac on the processor path, 51 of 51 read lines equal on each form (`hand_ladder1_runs/REPLAY_MAC.md`,
  copied byte for byte, sha256 `3a385833...`). G-IN0 makes forms `12` and `13` at `lambda = 1` HAND-8's forms 3 and 5 in
  every bit, so these are the two ladders' rungs at `1`.
- **HAND-CARRIER-1 read 1 under amendment 1** (`HAND_CARRIER1_RESULTS.md` at 0727a16633201e908ab9a5157c41113713a37f80):
  line C at `lambda_3 = 0.946455` on the F carriers' reader reads MINUS, `Delta = +1.262097281e-4` (`3f208ae54f123955`)
  against `2 z_G = 6.6528e-12`, three runs byte-equal; the stages `0.90`, `0.95` and `0.9457` beside read MINUS; C1H
  holds at each (`2 z_G1 = 6.2657e-12`); F0 holds at `lambda_3`. One read serves every F carrier at a strength, so line
  C at `0.90` and `0.95` is already MINUS on F5's and F3's reader there. Read 1's stage table (0727a166 lines 70 to 73):
  `Delta = +1.262097281e-4` at `0.946455`, `+1.195218176e-4` at `0.90`, `+1.266067758e-4` at `0.95`,
  `+1.261232248e-4` at `0.9457`, each against `2 z_G` of `6.62e-12` to `6.66e-12`, all MINUS.
- Line C at a `lambda*` in `[0.90, 0.95]` lies between two stages read MINUS (`HAND_CARRIER1_RESULTS.md` lines 71 to 72
  at 0727a166); it is sealed `after`, and a STOPPED on it is reported as such.
- **HAND-8 amendment 2's surveys at `lambda = 1`** (`HAND8_AMEND2.md` line 22): the smallest half-gap off the origin
  `g_f = 0.73792` on F3 and `0.24369` on F5.
- **The research lead's two rulings on HAND-9:** G-Z0's `0.05` dropped; the exterior's checks leave each ball's interior
  to its ball.
- **This draft's weight computation** (section 2; `hand_ladder1_runs/cone_sign.mjs` and its outputs, with sha256 in
  `hand_ladder1_runs/SHA256SUMS`): the four weights, sealed `after`.
- The parent's section 12 in full.

## 2. The sign of `(2 pi/3) e_a`'s weight, derived before the first F5 rung

`(2 pi/3) e_a` closes on F5 at `lambda_c = 2(1 - e^(-pi/5)) = 0.9330238`: its five hops on axis `a` leak `1/2` each, the
other ten `0`, so `Gamma = -5 ln(1 - lambda/2) = pi` there (`n = 1`).

- **The table's weight.** `HAND1_AMEND1.md`'s row: six nodes, `U = +1`, `|det V| = 1/8`, electric `+4.0000`, magnetic
  `+1.3750` each; the orbit's weight `6 (4.0000 - 1.3750) = +15.75`, returned with `(-1)^n` at the closing
  (`HAND6_STAKE.md` section 5): `w = -15.75`.
- **The gradient.** Here the mass has a gradient, along `e_a` alone:
  `|grad Gamma| = lambda_c (sqrt 3 / 3) / (1 - lambda_c/2) = 1.0097`, from the four weight-1 hops (`sin(2 pi/3) / 3`
  each) and the weight-2 hop (`2 sin(4 pi/3) / 3`) at one keep `1 - lambda_c/2`. HAND-6's cone with a gradient (section
  5 there): the velocity matrix is the 4 by 3 `(J; grad m^T) / 3`. With `J` from the beat's `U(k)` at the node, computed
  for this draft (it returns the table's `+4.0000`, `+1.3750` and `|det V| = 1/8` exactly with no gradient), the weight
  is `w = -15.786`. Its sign is that of `6 (E - B)` with `E - B = 2.6250` without the gradient and `2.6310` with it.
- **The sign is negative.** So `mu_4` lies in `(0.8647, 0.9330)`: at `0.8647` the weight `(pi - theta) eps`, `n = 3`, is
  positive and `d` rises to `+infinity`; at `0.9330` it falls to `-infinity`.
- **HAND-6's signs on F5, checked by the same matrix.** `(pi - theta) eps` at its three F5 closings, with its gradient:
  `0.3558` (`|grad Gamma| = 0.205`) `w = +9.68`; `0.6394` (`0.617`) `-7.83`; `0.8647` (`1.300`) `+5.52`. The signs the
  parent's table uses stand; only the signs enter any reading.
- **G-SIGN (before the first F5 rung; the four signs, an exact match).** The referee (`holon_unify::hand6`) recomputes
  the four weights above from the beat's `U(k)` and `Gamma`'s gradient and prints them; the reading is the four signs
  `-`, `+`, `-`, `+` (at `0.9330`, `0.3558`, `0.6394`, `0.8647`). Its plant **P-SIGN**: the node's `U` taken as `-1` at
  `(2 pi/3) e_a`, which flips its sign to `+`; G-SIGN fails when the plant's sign stays `-`. A sign other than section
  2's makes the F5 ladder NOT-READ until an amendment committed alone. **P-SIGN2**: the gradient's row of the velocity
  matrix altered, turned one axis on, `(g_0, g_1, g_2) -> (g_2, g_0, g_1)`, and taken as `3 grad m` in place of
  `grad m / 3`; pre-checked before the freeze, it flips `(2 pi/3) e_a` to `+1.7235` (`cone_sign_psign2.out`); G-SIGN
  fails when the four signs stay. Along the node's own axis no size of the row flips a sign: the sign is that of
  `tr G - e2(G)`, and a row `c h` adds `c^2 (tr G - h.G.h - 1)` to `e2 - tr`, negative at `(2 pi/3) e_a` for `h = e_a`,
  where `tr G - G_aa = 0.5`; so the plant turns the row.
- **The computation**, code and output with sha256, is committed before the freeze (`hand_ladder1_runs/cone_sign.mjs`,
  `cone_sign.out`, `cone_sign_psign.out`, `cone_sign_psign2.out`, `SHA256SUMS`, at 915ffb8d); the four weights are
  sealed `after`.

## 3. The rungs

**A rung** at strength `lambda` (an `f64` literal of at most four decimals) reads, exactly one, in this order:

| order | reading | when |
|---|---|---|
| 1 | NOT-READ | a gate red, a plant not convicted, HAND-6's outcome 2 (RUNS), its replay differing in a byte, or its survey's amendment not committed before its integral |
| 2 | NO SIGN | TWO fires there, `|delta_plus - delta_minus| > b` on light's side |
| 3 | `+` | `d > b` |
| 4 | `0` | `|d| <= b` |
| 5 | `-` | `d < -b` |

`b = 2e-5`. The error budget is HAND-9's gate: `N_gamma` with the balls at most `b/3`, `e_f <= b/3`.

**F5's closings in `(0, 1]`** (the parent's section 5, with section 2's signs): `0.3455` (+), `0.3558` (+), `0.466` (0),
`0.4872` (-), `0.6114` (-), `0.6394` (-), `0.8161` (+), `0.828` (0), `0.8647` (+), `0.9330` (-), `0.9736` (-). A piece
is a closing-free interval whose ends carry opposite infinities; its zero is forced (`zero_between`).

**The F5 rule.** The pieces from the highest down:

| zero | piece | `d` at the left end | at the right end | rungs to a bracket at most `0.01` wide |
|---|---|---|---|---|
| `mu_4` | `(0.8647, 0.9330)` | `+infinity` | `-infinity` | 3 |
| `mu_3` | `(0.6394, 0.8161)` | `-infinity` | `+infinity` | 5 |
| `mu_2` | `(0.3558, 0.4872)`, across `0.466` (weight `0`) | `+infinity` | `-infinity` | 4 |
| `mu_1` | `(0, 0.3455)` | `-infinity` | `+infinity` | 6 |

Each piece is halved from its middle: the rung stands at the bracket's middle rounded to four decimals; its sign
replaces the end of the same sign; the halving ends when the bracket is at most `0.01` wide. A rung reading `0` is the
zero. A middle reading NO SIGN ends that piece's halving; its zero is recorded with its bracket and takes no line C. No
F5 rung stands within `0.02` of `0.466` or `0.828`: a middle there moves to the nearer edge of that band. After the four
zeros are located, one rung at `0.99`: a `+` there brackets two zeros in `(0.9736, 1)`, each halved as above.

**The F3 rule.** No closing, `d(0+) = -infinity`, and `d(1) = -0.0597278` (section 1): a zero needs a rung reading `+`.
Rungs at `0.9`, `0.8`, `0.6`, `0.4`, `0.2`, in that order. At the first `+`, the bracket above it (to the next rung up
reading `-`, or to `1`) is halved to at most `0.01`, then the bracket below it, the ladder reading on down until a rung
reads `-` to close it. A `0` rung is a zero. Every bracket's ends are rungs, so no F3 rung meets a closing.

**Located.** A zero's `lambda*` is the linear interpolate of `d` between its bracket's two rungs, or the bracket's
middle when one end is a closing, printed to six decimals as the `f64` literal line C takes.

**Line C** follows each located `lambda*` on read 1's instrument, as frozen with amendment 1 (the fresh schedule,
`theta_h = (1/2) arccos(1 - lambda*)`, `T = 171`, `c_T = 1.930086`, `z_G = c_T (30 n + 15) eps / F_min`, G-RANGE-F's
`F_min > 0`), at `lambda*` staked and its bracket's ends beside (the parent's section 6). A carrier's locating stops at
its first `lambda*` reading MINUS.

## 4. The lines, exactly one branch each, in order

Every bar is the edge of its table's cells: `<=` on the inner cell, `<` and `>` on the outer ones.

| line | 1 NOT-READ | 2 FOUND | 3 NONE ON THE LADDER |
|---|---|---|---|
| B-F5 | | settled: `mu_1` to `mu_4` derived (the parent's section 5; section 2 here places `mu_4`) | |
| B-F3 | a rung reads NOT-READ | a rung reads `0` or `+` | every rung reads `-` or NO SIGN |

| line | 1 NOT-READ | 2 STOPPED | 3 LOCATED | 4 PART IN REACH |
|---|---|---|---|---|
| L-F5 | a rung reads NOT-READ, or G-SIGN fails | line C read MINUS at an earlier `mu` | `mu_1` to `mu_4` and any zero the `0.99` rung brackets located | a zero below the lowest rung read, within `0.02` of `0.466` or `0.828`, or behind a NO SIGN rung; the rest located |
| L-F3 | a rung reads NOT-READ | line C read MINUS at an earlier `lambda*` of F3 | every zero about a `+` rung located, a `0` rung counting as one | a zero below the lowest rung read, or behind a NO SIGN rung; the rest located |

Line C at each located `lambda*`: the parent's section 6 table (NOT-READ, PLUS, MINUS, TIE), as frozen. C1H fails when
`Delta_1H <= 2 z_G1`; a failing C1H is printed beside and voids none.

## 5. Gates and plants

A plant fails when its gate stays green with the plant in; a gate whose plant is not convicted is red. Each plant is
nonzero in the sector the plant acts on, the quantity its gate reads.

**Once, before the first rung:**

- **G-IN0 (EXACT)**: at `lambda = 1`, forms `12` and `13` equal HAND-8's forms 3 and 5 in every bit at HAND-6's 1,400
  modes and HAND-5's 1,000 loop points. **P-IN0** (bit `0x200`): each hop's leak scaled by `1 + 1e-6` in the kernel
  alone; nonzero in the mass wherever a leak is; G-IN0 fails when the bits stay equal.
- **G-IN1 (within `7.8e-14` on `12`, `9.2e-14 + 1.9e-15 |m|` on `13`)**: at `lambda = 0.5` and `0.8` at HAND-9's 1,000
  LCG modes, the kernel's mass equals the referee's `CompoundKeep` closed forms (`SPEC_HAND9_MASS_AMEND1.md` section 5).
  **P-IN1** (in the driver): the words `3` and `5` in place of `12` and `13`; at `(pi/3) e_a` on `12` at `0.8`,
  `0.6070988` against `0.6614993`; G-IN1 fails by `0.054` there, pre-checked on the 1,000 modes.
- **G-SIGN** with **P-SIGN** (section 2), before the first F5 rung.
- **G-M0 (i) at `lambda = 0.25`** on `12` and `13` with **P-M0** (bit `0x100`): the kernel's mass equals the referee's
  in every bit; with P-M0 in, G-M0 (i) fails when the bits stay equal.

**At every rung, before its integral** (each as its frozen stake states it, at the rung's `lambda`):

- **G-M1 on `12` and `13`** (HAND-8's lattice gate with each hop's keep `((3 - lam) + lam T_s)/3`; its bars as frozen,
  `1e-8` and `5e-8` on F5, `1e-7` and `3e-6` on F3, each times `(1 + |value|)`): with HAND-8's P-M1 to P-M4 and
  **P-IN2** (in the referee, the numerators without `lam`), each pre-checked to fail. **G-M2** at `lambda = 1` alone,
  where G-IN0 makes it HAND-8's.
- **G-M0 (ii)** at the rung's `lambda`: the processor path's light lines equal the WebAssembly kernel's in every bit;
  plant: P-M0 set in the processor path alone; G-M0 (ii) fails when the bits stay equal.
- HAND-9's **G-BALL** with **P-BALL**: a ball at every node whose half-gap at the rung is below `0.1`.
- HAND-6's **G-ZT** and **G-Z0 to G-Z8** with their plants, G-Z0 without the `0.05` (the research lead's ruling on
  HAND-9). The exterior's checks (G-Z0's minima, strips and ridge clause; G-Z8 (i) on the exterior) leave each ball's
  interior to its ball.
- **P-Z0** on F5: the strength moved onto the closing nearest the rung, that node's ball removed so the node is left in
  the exterior (as `HAND9_STAKE.md`:131-134); the exterior's G-Z8 (i) must fail. On F3, HAND-8's P-Z0, word `3` as a
  multiplier at `3.141599`; G-Z8 (i) must fail.
- HAND-5's electron gates **G-W0 to G-W9** with their plants, at the rung's `lambda`.
- The rung's survey amendment, committed alone before its integral: `g_f`, `delta_f`, the grid `N`, the balls and their
  point counts, and the count of calls (HAND-8's section 3 rule, read on the form at the rung).

**After each rung:** its replay in order, byte for byte in every field but the thread count and the seconds.

## 6. The bars, and what is left open

Derived: G-IN1's (`SPEC_HAND9_MASS_AMEND1.md` section 5, the rounding of both sides); G-M1's (HAND-8's floors
`n u max |g| / eps^2`, which stand at `lam <= 1` because every keep is at least its keep at `1`, so `max |g| <= 13.2`);
G-IN0, G-M0 and every replay EXACT; line C's `z_G` (the parent's amendment 1).

Left open for the research lead, each carried from the frozen record without a derivation on it:

| number | where it is used | its source | standing |
|---|---|---|---|
| `b = 2e-5` | every rung's sign; the error gates, written as `b/3` | `HAND6_STAKE.md` line 105, bare | the lead's: the stake cannot run without it |
| `0.1`, the ball cut | G-BALL; its bar moves with it | `HAND9_STAKE.md` lines 109 to 110, bare | the lead's |
| `0.01`, the located bracket's width | the halving's end | the parent's section 5 | the lead's |
| `0.02` from a weight-0 closing | the F5 rung rule | the parent's section 5 | the lead's |
| `0.001`, line C's halving | where line C's stages differ | the parent's section 6 | the lead's |
| the F3 rungs `0.9`, `0.8`, `0.6`, `0.4`, `0.2` | the F3 ladder | the parent's section 5 | the lead's |
| the rung at `0.99` | the F5 ladder after the four zeros | the parent's section 9 item 4 | the lead's |
| `17.5` in `N' = 32 ceil(17.5 / (32 delta))` | each rung's grid | `HAND6_STAKE.md` line 127 | the lead's |
| `0.95`, the ridge bound | G-Z0's ridge clause | `HAND6_STAKE.md` line 155 | the lead's |
| `0.05`, G-Z0's least half-gap | | `HAND6_STAKE.md` line 152 | ruled out by the research lead on HAND-9; not used here |

Each is ruled by the lead before the freeze, or derived in an amendment committed alone before the first rung.

**Left to the research lead:** with G-Z0's `0.05` gone, nothing caps a rung's price near a closing. What stops a rung
whose survey's count of calls is beyond the machine is the lead's; this stake sets no number for it.

## 7. The venue and the runs

The processor path, one long job at a time, under `nice -n 19` with a bounded thread count; light by `hand6_drive.mjs`
on HAND-9's light fork, the electron by `h5egpu_run.mjs` on HAND-9's electron fork, line C by read 1's `hc1.mjs`. Each
rung is two runs, the pass and its replay. Processor seconds from HAND-8's replay on this Mac (Apple M4, 8 threads;
`hand_ladder1_runs/REPLAY_MAC.md`), light's five lines at `lambda = 1`:

| form | one pass, seconds | a rung (pass and replay) |
|---|---|---|
| F3 | `544` to `654` | about `1,300` |
| F5 | `2,418` to `2,472` | about `4,950` |

A rung below `1` scales with its survey's grid, `(N / N_1)^3` against HAND-8's grid at `1`; each survey amendment prints
its `N` and that product before its integral. The electron ran on the card for HAND-8; its processor seconds are
measured at the first rung and printed in that rung's survey amendment. Line C: about one second a run
(`read1/logs_a1/TIMES.txt`). Light alone: F5 at 3 to 19 rungs (more when the `0.99` rung reads `+`), about `1.5e4` to
`9.4e4` seconds; F3 at 5 to 15 rungs, about `6.5e3` to `2.0e4` seconds.

## 8. What each read banks

The parent's section 13, the seven things, for every rung and every line C stage: the freeze commit in full, B1b served,
every line of section 4 in one table, every number in a kept file under `conformance/unify/hand_ladder1_runs/` with a
`SHA256SUMS`, the literal command, and the start and end of every run in ISO 8601.

The regime of every number read: the beat of `beat_list()` from its own start; HAND-5's four-band carrier with F5's or
F3's mass at strength `lambda` within the read (forms `13` and `12`); `d` at zero external momentum as HAND-6 reads it;
`C_O = -1/(40 pi^2)`; light's axis mean (HAND-6 amendment 4); the electron by Route R at the readout `(3, 1.8, 0.8) mu`,
levels 3 and 4 (HAND-5 amendment 3); `b = 2e-5`; line C as the parent's section 13 states it.

misfits: M-SPINE-UNREAD, M-BOUND-HYPOTHESIS-UNMET, M-BAR-FROM-THE-READ, M-RETRODICTION-AS-PREDICTION,
M-EXIT-DISCRIMINATOR, M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-LOOP-BLIND, M-VOLUME-SCALE, M-DEVICE-CLASS,
M-PROVENANCE-OVERREACH, M-STALE-INSTRUMENT, M-REFEREE-FIT-FORM, M-CHEAPER-THAN-ITS-PRICE

- M-SPINE-UNREAD: section 0; the stake reads the closings and `d`, and tests no theorem.
- M-BOUND-HYPOTHESIS-UNMET: the rungs construct `zero_between`'s hypotheses: continuity by a closing-free bracket from
  section 3's table, opposite signs by rungs beyond `b` or by a closing's logarithm with section 2's sign.
- M-BAR-FROM-THE-READ: every bar is derived or listed in section 6 for the lead; none is set from a value of a read.
- M-RETRODICTION-AS-PREDICTION: written with section 1 in view; those comparisons are sealed `after`.
- M-EXIT-DISCRIMINATOR: each ladder records why it stopped: a MINUS, a bracket at width, a NO SIGN rung, the rungs
  spent.
- M-PLANT-OBS, M-PLANT-SECTOR: P-IN0 on the kernel's mass bits, P-IN1 on the strength's place in the mass (`0.054`),
  P-IN2 on the vertices' numerators, P-SIGN on the node's `U`, P-SIGN2 on the gradient's row; the frozen plants as their
  stakes give them.
- M-CONTROL-CANNOT-FAIL: every plant states its failing outcome in section 5; C1H fails when `Delta_1H <= 2 z_G1`.
- M-LOOP-BLIND: "loop" is the one-loop self-energy of light and the electron, and HAND-5's 1,000 loop points.
- M-VOLUME-SCALE: G-M1 keeps HAND-8's lattices, `L = 64` (F5) and `L = 16` (F3); line C one box, `L = 16`.
- M-DEVICE-CLASS: light on the processor path, bit for bit with the WebAssembly kernel (G-M0 (ii)).
- M-PROVENANCE-OVERREACH: the results record the sha256 of every kernel, referee binary and host for every run.
- M-STALE-INSTRUMENT: every instrument is cited by commit; the forms `12` and `13` are new and declared so.
- M-REFEREE-FIT-FORM: G-IN1's referee values are `CompoundKeep`'s closed forms, no extrapolation.
- M-CHEAPER-THAN-ITS-PRICE: each survey amendment prints its grid and the balls' point counts before its integral.

witness: `CIRISHolon.CompoundKeep.Gamma_zero_iff`, `CIRISHolon.CompoundKeep.Kb_zero_iff`,
`CIRISHolon.CompoundKeep.no_closing`, `CIRISHolon.WilsonRead.gap_iff`, `CIRISHolon.MirrorCarrier.node_carrier`,
`CIRISHolon.ReadLeak.colour_leak`
