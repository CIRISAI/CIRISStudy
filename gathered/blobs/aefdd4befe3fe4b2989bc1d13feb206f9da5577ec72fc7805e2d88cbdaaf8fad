# WORD-COST-4 stake: the upkeep of a closed set whose words are each held over their corner's part of the zone

Frozen 2026-12-11 after one adversarial review by a fresh agent (`word_cost4_prefreeze/REVIEW.md`, answered item by
item in `word_cost4_prefreeze/RESPONSE.md`), its fixes applied in one pass. Campaign 139. First drafted and
committed alone before any code (`d775b0c6`). It runs on the kernel tier WC (`engine/kernel/SPEC_WC.md`, outcome
(a), certified with the lane, `engine/kernel/WC_RESULTS.md`), carrier 0, with no change to the kernel. The driver
(`engine/kernel/wordcost4.mjs`) and the referee example (`word_cost4_held.rs`) were written after the first draft.
Nothing has been run at the staked point.

**Disclosure.** The drafter knew every number of WORD-COST-1, -2 and -3 (`WORD_COST_RESULTS.md`), RENT-CUT-1
(`conformance/omega/RENT_CUT1_RESULTS.md`) and HELD-READS-1's comb `m = 3`, and worked a first prediction by hand
from them before writing.

**Seen off the staked point, before the freeze.**
- By the drafter, once, at `delta = h = 0.025`, `a = 0.012`, with every rent and ratio hidden by the driver: the
  tier's own gate green on this worktree's binary (5 of 5); the whole carrier under one read a beat,
  `rho_ss = 0.11188`, rent over `rho_ss` `0.09641`, half at beat 32; G3 to G6, G8 and G9 green; plants (ii) to (v)
  and (viii) caught. Plant (ii)'s figure gives one number of the read there: the origin's part is `0.116` of the
  eight parts' sum, `0.93` of the mean part. The kernel refuses an empty read mask, so the first draft's plant
  (vii) was restated.
- By the reviewer, with the referee at `delta = h = 0.03`, `0.04` and `0.015` (the review's table "Off-point values
  seen", in full): at `delta = h = 0.03` the ratio of section 3 falls from `5.3246` at `a = 0.001` to `5.1400` at
  `a = 0.048`, and `x` from `0.9884` to `0.8011`; `16/3 - R4` grows close to `a^(3/4)` and follows `a / delta`
  (`5.2275` at `(0.015, 0.012)` against `5.2270` at `(0.03, 0.024)`); `u_g` is `1e-4` to `4e-4`; the identity of
  section 3 holds to `3.5e-13`.

## 1. The question

WORD-COST-1 and -3 read each word as one sharp mode: the corner itself. Read that way the fourteen words on the
seven corners that turn cost the same to `3.05 %`, the two words on the corner that does not turn
(`Forced.origin_no_turn`, on `origin/main`) cost nothing at any pump, and the sixteen over the proton is `4.6192`.

Campaign 139 asks "what a word on the corner that does not turn costs to hold when its closed set is held". This
stake reads it with each word held over its corner's part of the zone:

- **(a)** held so, how much do the two words of the still corner pay against a quark's word?
- **(b)** does the upkeep of the sixteen over the proton then agree with the measured dark-to-baryon ratio?
- **(c)** is the ratio the count of words, `16/3`, at the tolerance of WORD-COST-1?
- **(d)** how do (a) to (c) move with the pump's strength?

**The object, as chosen here.** The record defines a word as a corner (SIXTEEN-FORCED-1: the 8 nodes times the 2
beat sectors) and holds no statement of a word's width in momentum. This stake's construction: a word is held as
the 512 modes of HALF16 nearer its corner than any other, on each axis, with equal weight. That is a place one cell
of the corners' lattice wide, read as an average over the part; the modes stay uncoupled, as everywhere in the
record. The width is this stake's choice and part of the regime, beside `delta`, `h` and `a`.

The union of the eight parts is RENT-CUT-1's carrier. Under one read a beat its held state is RENT-CUT-1's
(`rho_ss = 0.113704892949`); under run P's read `{0, 5, 10}` it is HELD-READS-1's comb `m = 3`
(`rho_ss = 0.070255828`, rent `13.3674 %`). `Phi(k) = sum over axes of 4 (1 - cos k_a) + (1 - cos 2 k_a)`
(`StraightLine.Phi`) is zero only at `k = 0`, which HALF16 does not hold: every mode of the origin's part turns.

The stake reads the closed sets (the proton, the neutron, the sixteen), never a lone word; per-word figures are
reported beside them.

## 2. The carrier, the parts and the words

**Carrier.** WC carrier 0, HALF16: 4,096 states, `m_a = 0 .. 15`, `k_a = 2 pi (m_a + 1/2) / 16` per half-cell,
index `i = m_1 + 16 (m_2 + 16 m_3)`, `b = 0`. The staked point is `delta = h = 0.02`, `a = 0.01`, stationary:
WORD-COST-1's and RENT-CUT-1's.

**The part of corner `c`** (`c = 0 .. 7`, bit `j` set means `k_j = pi`, WC's `corner_index`): `Z_c` is the states
with, on each axis `j`, `4 <= m_j <= 11` exactly when bit `j` of `c` is set. No mode of HALF16 sits on a boundary.
Each part holds 512 states; the eight parts hold each state once.

**A word's cost** is the mean rent of its part, `r_c = (1/512) sum over i in Z_c of RENT_i` at held beat 4,000,
summed in index order. The mean makes a word's pump `a` in all, as one CORNERS state's is.

**The beat sector.** Carrier 0 holds `b = 0`, and no gate on this carrier runs `b = 1`. Each part counts for its two
words by the tier's own statement: at rest the width a beat ahead is the width now, so the `b = 1` state runs the
same operations on the same bits (SPEC_WC section 0; WCG4 on CORNERS).

**Sets** (WORD-COST-1's, section 3): the proton is `u` on `c = 3` and `c = 5` and `d` on `c = 6`; the neutron is `u`
on `c = 3` and `d` on `c = 5` and `c = 6`; the sixteen is every word.

**Reads.**
- **Run P, the set's shared read:** every state carries `{0, 5, 10}`, as in WORD-COST-1's run S. The staked run.
- **Run PA, each word read at its own place:** a state of `Z_c` reads at WORD-COST-1's own place of corner `c`
  (`0, 0, 5, 10, 10, 5, 0, 0` for `c = 0, 1, 2, 4, 3, 5, 6, 7`). Reported.
- **Runs A and S of WORD-COST-1** on CORNERS, made again by this driver for gate G7.

## 3. The cost, and what it is

- `C_p = r_3 + r_5 + r_6`; `C_n = r_3 + r_5 + r_6`, summed in the neutron's own order; `C_16 = 2 (r_0 + ... + r_7)`.
- `R4 = C_16 / C_p`; `N4 = C_n / C_p`; `x = r_0 / r_ud` with `r_ud = C_p / 3`; the spread
  `s = (max r_c - min r_c) / mean r_c`.
- **The identity.** The pump is `f <- f + a (n - f)` and the rent is what it puts back (SPEC_WC section 2), so in
  the held state `RENT_i = a (1 - rho_i) / (1 - a)` exactly, for every state. With `rho_all` and `rho_ud` the mean
  held shares of the whole carrier and of the two-`pi` parts:
  **`R4 = (16/3) (1 - rho_all) / (1 - rho_ud)`** and **`x = (1 - rho_0) / (1 - rho_ud)`**.
- **What follows from it.** `16/3` enters as the count: each word is one part pumped at `a`. The walk enters
  through the shares the pump keeps. Every mode of HALF16 loses (HELD-READS-1, D3), so as `a -> 0` every share goes
  to `0`, `R4 -> 16/3` and `x -> 1`. A sharp corner at the origin is the one free mode: its share is `1` and its
  cost `0` at every `a`, which is WORD-COST-1's `14/3`. So every number of this stake is a price at one `a`
  against one read, and line D reads how it moves.
- **Forced before the run.** `N4 = 1`: the neutron holds the proton's three parts. The numerator `C_16` is 16
  times the record's comb `m = 3` mean rent, `9.39136e-3`; only `r_ud` is new. No part is free on HALF16.
- **The tolerance** for "the same" is borrowed from WORD-COST-1: the measured ratio's relative error,
  `0.065 / 5.364 = 0.01212`. On `x` it is `1.212 %`; on `R4` it is `0.0646`. It is a tolerance carried over, not a
  bar derived from this instrument. `x` and `s` print in percent to three decimals, `R4` to four.
- **The instrument's error.** `u_k = R4 x max over the eight parts of |r_kernel - r_referee| / r`, the referee
  `held_reads.rs` on `Lattice::Small { l: 16, half: true }` with the same parts.
- **The lattice's resolution.** `u_g = |R4(32) - R4(16)|`, the referee at 32 modes an axis against 16, the parts
  cut by the same rule. `u = sqrt(u_k^2 + u_g^2)`. The width of the part is not in `u`; it is the regime of
  section 1.

## 4. Gates

- **G1 the tier.** `SPEC_WC.md` reads outcome (a), and `gatewc.mjs` is green on the binary used.
- **G2 RENT-CUT-1 on the carrier.** HALF16, mask `{0}`: `rho_ss = 0.113704892949` within `1e-12`;
  `|rent / rho_ss - 0.07873| < 5e-6`; H1, H2, H4 below `1e-12`, H3 below `1e-10`; half at beat 41.
- **G3 the parts are the whole.** Each state lies in exactly one part and each part holds 512 (EXACT). In runs P and
  PA the mean of the eight `r_c` equals `wc_rent(0, 4096) / 4096` within `1e-12` relative (two orders of one sum of
  4,096 terms). It can fail only through the partition or the sum.
- **G4 the parts, from the carried table.** A state's part read from WC's carried `g` table (bit `j` set when
  `g > 1` at a size-1 sub-step of axis `j`) equals the part by `m`, for all 4,096 states. EXACT.
- **G5 the books per part.** In run P, for each part: H1, H2 and H4 below `1e-12`, H3 below `1e-10`.
- **G6 the word map.** WORD-COST-1's G6, in integer ninths from the carried table.
- **G7 the driver is WORD-COST-1's.** This driver's runs A and S on CORNERS give the 32 RENT values of
  `conformance/unify/word_cost/run.json` in every bit. EXACT.
- **G8 the tip.** The eight states with every `m_j` in `{0, 15}` hold the eight smallest rents of run P.
- **G9 the referee.** `u_k / R4 <= 9.1e-13`, twice `4096 x 2^-53`: the two instruments' sums of at most 4,096
  rents each good to the last place. It also holds the axis order between kernel and referee, since the members
  of a colour orbit differ by more than that.
- **G10 the record's comb.** Run P's whole carrier: `|rho_ss - 0.070255828| < 5e-10` and
  `|rent / rho_ss - 0.133674| < 5e-7`, HELD-READS-1's comb `m = 3` to its printed places.
- **G11 the masks as installed.** META's `rmask`, read back for all 4,096 states in runs P and PA, equals the
  staked masks. EXACT.
- **G12 the identity.** In run P, `|RENT_i (1 - a) / (a (1 - rho_i)) - 1| < 1e-10` for every state.

A red gate means no line is read.

## 5. Plants (each must turn its gate red). The staked invocation runs them all.

| plant | the change | caught by |
|---|---|---|
| (i) | the read at place 5 instead of 0 in G2's run | G2 |
| (ii) | the origin's part left out of the sum of parts | G3 |
| (iii) | the parts cut at `5 <= m_j <= 12` | G4 |
| (iv) | the prediction made with `a` 10 % high | G5 (H3) |
| (v) | the complement map `c -> 7 - c` for the sets | G6 |
| (vi) | `delta = 0.021` in the CORNERS runs | G7 |
| (vii) | the tip taken at the all-`pi` corner (every `m_j` in `{7, 8}`) | G8 |
| (viii) | the referee run with `h` 5 % high | G9 |
| (ix) | G10 judged on G2's run (mask `{0}`) | G10 |
| (x) | one state of `Z_3` left at `{0}` | G11 |
| (xi) | the identity judged with `a` 10 % high | G12 |

## 6. Lines and branches (exactly one branch a line)

**Line A, the still corner's two words (run P).**
- **A0:** a gate is red or a plant is not caught.
- **A1, paid alike:** `|x - 1| <= 1.212 %`, the edge to A1.
- **A2, paid, not alike:** `r_0 >= 1e-12` and `|x - 1| > 1.212 %`.
- **A3, free:** `r_0 < 1e-12`. It cannot fire on HALF16 (section 3) and is listed so that the line is whole.

**Line B, the ratio against the measurement (run P),** by the rule of WORD-COST-1 to -3:
`z = (R4 - 5.364) / sqrt(0.065^2 + u^2)`. The neutron's half is forced (`N4 = 1`, `|N4 - 1.0014| = 0.0014 < 1/6`),
so the line is the `z` test.
- **B0:** as A0.
- **B1, consistent:** `|z| <= 2`, the edge to B1.
- **B2, not consistent:** `|z| > 2`.

**Line C, the count of words (run P).**
- **C0:** as A0.
- **C1, the count at the borrowed tolerance:** `|R4 - 16/3| <= 0.0646`, the edge to C1.
- **C2:** otherwise. `R4` is reported as `(16/3) (1 - rho_all) / (1 - rho_ud)` with both shares.

**Line D, the pump's regime.** Run P at `a = 0.0025, 0.005, 0.01, 0.02` with `delta = h = 0.02`.
- **D0:** as A0.
- **D1, one number:** `max R4 - min R4 <= 0.0646` over the four. Lines A to C then read the walk at this tolerance.
- **D2, a price:** otherwise. Lines A to C are prices at `a = 0.01` against `delta = h = 0.02`.
- Reported with it: the four `R4`, `x` and `s`; the exponent of `16/3 - R4` in `a` by a least-squares line through
  the four; and `R4` at the same `a / delta = 0.5` with `delta = h = 0.01, 0.03, 0.04`.

**COMPARE-4.** The shared COMPARE of WORD-COST-1 to -3 is frozen and stands as read, CMP-SPLIT. It is not reopened.
This stake's own outcome is named apart. U4, the upkeep with every word held over its part, is the fourth upkeep
reading of the ratio, drafted after U1, U3 and F3 were read at `z = -11.46`, and it carries a regime (line D) that
the first three do not move in.
- **CMP4-BOTH-ONE-NUMBER:** B1 and D1.
- **CMP4-BOTH-AT-A-PRICE:** B1 and D2. At the record's pump the one observable is consistent on the ratio and the
  neutron; the pump's strength decides it.
- **CMP4-NEUTRON:** B2.
- **CMP4-NOT-READ:** B0.

## 7. Reported, deciding nothing

Run PA's `R`, `x` and `s`; the eight `r_c` and shares in both runs; the spread inside each colour orbit; the
referee's `R4` at 16, 32 and 64 modes an axis; the share of the origin's part with rent below half of `r_ud`.

## 8. Prediction

**First, by hand from the record (before any run).** With each turning part's mean taken as its corner's value, an
assumption the corner (at `k = pi`, off HALF16) does not license: run PA about `16 x 8.9524 / (3 x 9.01) = 5.30`;
run P `16 x 9.39136 / (3 x 9.5087) = 5.2675`, `0.0658` from `16/3`.

**Then, from the off-point values above, by their scaling in `a / delta`** (the staked point is `a / delta = 0.5`):

| line | predicted |
|---|---|
| A | A2, `x` near `0.92` |
| B | B1, `R4` near `5.26`, `z` near `-1.6` |
| C | C2, by a few thousandths |
| D | D2: `R4` runs from about `5.31` to about `5.21` over the ladder; the exponent near `3/4` |
| COMPARE-4 | CMP4-BOTH-AT-A-PRICE |

## 9. What the outcomes say

- **B1 with D2:** at RENT-CUT-1's pump the upkeep of closed sets held over their parts is consistent with the dark
  ratio and puts the neutron at the proton's cost, and the ratio is a price: `(16/3) (1 - rho_all) / (1 - rho_ud)`
  at this `(delta, h, a)` and this width, tending to the count `16/3` as the pump weakens. What in the walk gives
  the strength of the hold and the width of the place is then the derivation campaign 139 owes, stated as a number.
- **B1 with D1:** the same, and the ratio does not move with the pump at the tolerance.
- **B2:** held over its part the still corner pays, and the ratio stays outside the measured band at this pump;
  the number is the gap.

No outcome moves a row of the fair table by itself. The read goes to the research lead with its numbers.

## 10. What the record does not supply here

- **The width of the place.** A part is every mode nearer one corner. A narrower hold keeps fewer modes round each
  corner, and the origin's share of cost falls toward the sharp mode's zero. The width is not read here.
- **The pump's strength.** `a = 0.01` is RENT-CUT-1's. Line D reads three others.
- **A term coupling two words.** None is added. The upkeep is mode by mode, and a set's cost is the sum of its
  words'.

misfits: M-VOLUME-SCALE (contacted: `u_g`, 16 against 32 modes an axis, and 64 reported), M-PLANT-OBS (each plant
names its gate), M-DEVICE-CLASS (contacted: the lines are read on the kernel; the referee is held to it by G9),
M-REGIME (contacted: `delta`, `h`, `a` and the width are named; line D stakes the pump's regime).

witness: `StraightLine.lean` step 3 (`gturn`, `Phi`: a mode's turn, zero only at a whole turn on every axis) and,
on `origin/main`, `Forced.lean` (`origin_no_turn`, `corner_turns`, `Phi_corner`). The stake reads the rent of modes
round those corners; it tests no theorem of either file.
