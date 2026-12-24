# BREAK-RANK-ONE-1 stake (FROZEN 2026-12-07): the dose law across the read window, and a second read

Campaign 131. **Frozen 2026-12-07, committed alone.** One adversarial review applied (section "Review applied", at the
end); the text as it left review is `break_rank_one1_prefreeze/STAKE_as_reviewed.md`, and the only changes since are
this header and the last bullet of "Later campaigns". No instrument has been built and nothing has been run for this stake at its parameter point.
Numbers marked **[arithmetic]** were done in Node (drafter: `c131/stair.mjs`, `c131/toy.mjs`; reviewer:
`c131rev/stair2.mjs`, `cos.mjs`, `preds.mjs`). The instrument recomputes each.

**Written after KEYSTONE-1 was read** (`KEYSTONE1_READ.md`: K-RANK-ONE, a hit under `KEYSTONE1_AMEND1.md` by the
ruling of 2026-12-07), with every number of that reading in view, and with MOVING-READ-1's printed gates
(`moving_read1_runs/gates.txt`, `g0.txt`, `read-a_L12.txt` at `omega/moving-read1-run` 0c74eddc) and its
instrument (`holon-closure/src/moving_read.rs`, `bin/moving_read1.rs`, same commit) read.

## How this stake is scored

Under the lead's rule (2026-12-07) a hit is a stake met, or a convergence on an established result credited by name.
Each line says which kind of read it is:

- **Prediction fixed before the run:** D7's dose values at `N = 8, 64, 256` (the read window cuts the
  staircase differently in each, and the values below are fixed now to six figures).
- **Check of paper arithmetic:** D7 at `N = 512` (its schedule equals AS1's inside the window, so it reproduces a
  seen run), D8 (its two read rates are AS1's seen `Gamma_1` by T2 and the fine shift), G-B2 (integer counts).
- **Control, not staked:** carrier X (a planted fault, not a frame object; see "Control X").

## The question

KEYSTONE-1 read rank one: on the tripled walk `U(3k)` one plane read gives the three copies the rates
`(Gamma, 0, 0)` (`Gamma_1 = 1.194707e-1` on 1296 of 1296 modes at `L = 12`). Rank one leaves two families
massless and nothing mixed. **What breaks it?** The keystone lists nine candidates (B1 to B9) and four readings of
the ninefold (N-a to N-d), none preferred. This stake closes three by record and count, stakes B7 (a drifting
plane) across the whole range of drift periods the instrument can tell apart, and stakes B8 (a second read).

## What is already fixed on paper

- **T1** (any channel diagonal in position is covariant under every momentum translation) and **T2** (on `U(3k)`
  C3's plane lies in one class at every place and every beat; the other two are never touched, at any order in
  `h`). Both stated and gated in MOVING-READ-1.
- **The walk keeps the classes.** A class is `l = (n1 + n2 + n3) mod 3`, `n` in half-cells. Every sub-step of
  `U(3k)` moves by 3 half-cells, so the walk never moves weight between classes **[arithmetic: a 3-half-cell hop
  moves 0 of 3 classes; a 1- or 2-half-cell hop moves 3 of 3]**. A read diagonal in position does not either. So on
  `U(3k)` every rate matrix built from reads with a place is diagonal in the classes, at every order (K-T,
  restated for rates). Each class sector evolves on its own: a read on another class acts on it as the identity.
- **Every mode at `L = 12` is the same mode.** On V-C at `L = 12` each sub-step's half-angle is
  `3 (2 pi m / 12) size / 2 = pi m size / 4`, so every sub-step is in the binary octahedral group; the period at
  every one of the 1296 modes off the cone is a half-turn about a coordinate axis, so `cos^2 theta_0(k) = 1/3`
  at all of them **[arithmetic: `c131rev/cos.mjs`, 1296 of 1296, rotation angle `pi`]**. Hence one first-order
  class loss per application at every mode:
  `ell = 3f (1 - 3f cos^2 theta_0) = 3f (1 - f) = 1.197917e-1` per unit `h`. AS1's printed `1.194707e-1` is `ell`
  minus the Richardson residual of the instrument's fit (`-2.68e-3` relative; it falls as `h^2`: `-1.85e-4` at
  `h/4`, `-1.19e-5` at `h/16`; reviewer's Node port of `Block`, which reproduces `1.1947071e-1`). This is why AS1's
  range of `Gamma_1` has zero width, and it means the 1296 per-mode reads at this box are one point repeated, and
  point 3's word spread (B9) cannot show at `L = 12` on V-C.
- **The dose law (D-LAW).** On `U(3k)`, an application of channel (a) on a plane of class `l` costs class `l`
  `(1 - e^-h) ell` at first order, and costs every other class exactly zero (T2). So the first-order rate of class
  `l` under any schedule is `ell` times the slope of its hit count. Fitted over beats 64 to 512 as the
  instrument fits, that slope is `sigma_l(N)` below.
- **The fine shift.** Translating by one cell along one axis is an exact symmetry of the walk and the box; it
  moves every class (`l -> l + 2`) and moves a plane at `sigma` to `sigma + 1`. A constant translation by `27 N`
  cells keeps every class (`2 x 27 N = 0 mod 3`).
- **The Zeno crossover** (`OBJECT.md`, "What the frame explains", item 5, credited there to Blanchet, Di Bari and
  Raffelt). Rank one is the frozen side: it needs the three copies degenerate (paper 7's Proposition, rank one).

## The candidates, and which this stake reads

"The existing instrument" is MOVING-READ-1's block (`Block`, `fidelity_series`, `rate_fit`, `rates`,
`read_deriv`) at 0c74eddc, which is the referee, and S1X **lane R** (`sxr_block`, `sxr_walk`, `sxr_read`,
`sxr_fid`, `sxr_deriv`, `sxr_branch`; `SPEC_S1X.md` appendix A at `kernel/spec-s1x` 10ac1d5f), **not yet a
contract**.

| candidate | status here | forced by |
|---|---|---|
| **B3, second-order terms** | closed on paper; its all-orders read is printed in D7 (`N = 256`, class 1; `N = 512`, classes 1 and 2) and D8 (class 2) | T2 (MOVING-READ-1 stake, "at any order in `h`"), and the record line `gates.txt` G4: "class of the plane at places 0..14 (constant over 9 beats each: true): [0, 0, ..., 0]". AS1 printed only the first-order coefficient of the zero classes (`read-a_L12.txt`: "largest abs Gamma_1 of the other two classes 3.248e-13"), so the all-orders read is owed and is taken here |
| **B2, the screw and the reversal** | closed by count, gate G-B2 | the keystone's own row ("nothing from `L`"; "to be gated by counts"). The screw permutes axes and steps one frame of a walk whose hops are 3 half-cells: 0 of 3 classes. The reversal sends `l` to `-l`: 2 of 3, a swap of classes 1 and 2 about 0; it can only equate their rates. The keystone records the count as checked on paper with a gate owed; G-B2 is that gate |
| **B1 under C3** (all fifteen places, plane at the front's speed) | closed by record | `gates.txt` G4 (line above), at `L = 6`. It carries to `L = 12`: on V-C every partial front sum is a multiple of `3/2` cells, so `2 sigma = 0 mod 3` at every place whenever `3` divides `L`. Every place reads class 0; any weighting gives `(Gamma', 0, 0)` |
| **B7, a plane that drifts** | **staked, line D7. Smallest decisive run** | |
| **B8, a second read** | **staked, line D8** | |
| **B6, an inexact tripling, at the cell scale** | **control only** (carrier X is a planted fault; see "Control X") | |
| B1 at the fine step | later: BREAK-RANK-ONE-2 (needs a period split at several places) | |
| B9, channel (b) | later; rank one stays (T1, T2); needs a box where `cos^2 theta_0` varies (not V-C at `L = 12`) | |
| B6 below the read's rate | later: BREAK-RANK-ONE-3, after a frame source for a copy split below `ell h = 4.68e-4` a beat is named | |
| B4 (`0.0205`); B5; N-a to N-d | later, on their own carriers | |

## Definitions fixed before any run

- **Carrier V-C:** `U(3k)`, beat P with every sub-step three times larger, start 0, `L = 12` (`f = 1/24 =
  4.166667e-2`, `3f = 0.125`). Front: 27 cells a beat.
- **Channel (a)**, C1, spin axis `(1,1,1)/sqrt 3`, at `h = 2/512` (the record's read, `held_reads.rs`), and at
  `h/2` and `h/4`.
- **Place 0** for every read. **`c = 0`.** Read first, then walk, as `fidelity_series`.
- **Class vector** `psi_l`: AS1's (`sum_r omega^(-l r) u_+` at copy `q = 4 pi r / 3`, normalised).
- **Modes:** every `k` on the `L = 12` grid off the cone (1296).
- **Rates.** For a state and a schedule: `G(h)` is minus the least-squares slope of `ln F(t)` over beats 64 to 512
  (`rate_fit`), `F` the fidelity with the start. `a(h) = (4 G(h/2) - G(h)) / h` (AS1's first-order coefficient);
  `a(h/2)` the same from `h/2` and `h/4`; the twice-extrapolated rate `A = (4 a(h/2) - a(h)) / 3`; the
  **residual** `r = |a(h) - A|`.
- **Dose slope** `sigma_l(N)`: the least-squares slope over `t` in `[64, 512]` of the number of beats
  `b < t` on which the plane's class is `l`. The plane's class runs `0, 2, 1` one step every `N` beats
  (`c131rev/stair2.mjs`, host arithmetic).
- **Leakage** `lambda_{l l'}`: starting from `psi_l`, `<psi_l'| rho |psi_l'>` after 512 beats at `h`.

**The bars, each derived.**

- **Rounding bar for a rate**, `z_R = 5 n eps / h = 1.3642e-11`, with `n = 4L = 48` the block's dimension (the
  terms summed into one density entry per beat), `eps = 2^-52`. Model: rounding moves `ln F` by at most `n eps` a
  beat, so a fitted slope by at most `n eps`, and `a(h)` by at most `(4 + 1) n eps / h`. `A` carries at most
  `3 z_R`. MOVING-READ-1's `100 phi = 3.543e-13` is printed beside every zero read; it is not used as a bar here
  (AS1's zero classes sat 8 % under it, and the reviewer's port sits 11 % under it at `L = 15`).
- **Rounding bar for a weight**, `z_W = n eps T = 5.457e-12`, `T = 512` beats.
- **Dose bar** for a touched class: `|A - ell sigma_l(N)| <= r + 3 z_R`. The once-extrapolated rate carries
  an `h^2` residual; the dose law holds if removing that residual brings the rate closer to the dose value than
  the residual itself. No number is chosen. At the pin this reads `7.2e-6 <= 3.14e-4`; off the campaign's point
  (`L = 15`, one mode, `N = 1, 8, 64, 512`, both planes) every touched class passed with the left side 100 to 9000
  times under the right.
- **Untouched class** (`sigma_l(N) = 0`): `|a_l(h)| <= z_R`.
- **Equality bar** (D8): `|a_0 - a_1| <= 2 z_R`, two quantities equal in exact arithmetic, each within `z_R`.

**Inputs, by the frame's own definitions.** `h = 2/512` is the record's read. `L` is the box; by T5 it sets the
scale of every rate, so only ratios at fixed `L` are read. **This stake's choices**, each named: the drift
periods `N = 1, 8, 64, 256, 512` (chosen to sit on both sides of every regime boundary below, before any run);
both plane forms in D7; the second read's strength `h' = h` and class `l + 1` in D8.

## Line D7: a plane that drifts (B7)

### The two planes

- **D7a, the keystone's object with one change:** C3's plane plus one cell every `N` beats,
  `sigma_b = c + (d/3) S_b + floor(b / N)`, `d = +3` (27 cells a beat of front, which keeps the class).
- **D7b, the object the keystone cited:** G4's plant 1, which in `bin/moving_read1.rs` is
  `front_partial(subs, 0) + b`, a static plane plus the drift: `sigma_b = c + floor(b / N)`.

The keystone's B7 row cites G4's plant, which is D7b; C3 makes D7a. They have the same class sequence
`0, 2, 1` and the same first-order rates. They differ by a beat-dependent translation (`27 b mod 12` cells), which
is not a symmetry, so they may differ at second order. Both are read; neither is preferred.

### The regime boundary, on paper

Each class sector evolves on its own, and class `l + 2` under the schedule is class `l` under the same schedule
started `N` beats later (the fine shift; for D7a after a constant translation by `27 N` cells). A start offset
does not change a periodic schedule's long-time rate, at any order. So **the long-time masses are equal at every
drift period**. The only boundary is the instrument's read window, beats 64 to 512 **[arithmetic:
`stair2.mjs`]**:

| drift period | what the window sees | dose slopes `sigma_l` (classes 0, 1, 2) |
|---|---|---|
| `N <= 18` | three equal within 1 % | `N = 1`: `0.333330, 0.333330, 0.333340`; `N = 8`: `0.333482, 0.333482, 0.333035` |
| `19 <= N <= 511` | three unequal, set by where the window cuts the staircase | `N = 64`: `0.337843, 0.337843, 0.324314`; `N = 256`: `0.393819, 0, 0.606181` |
| `N >= 512` | the plane has not moved before beat 512: rank one, AS1's run | `1, 0, 0` |

The keystone's sentence ("a drift once per many beats gives a heavy class and two equal light ones") is therefore
not a regime. Read as long-time masses it is false at every `N` (three equal). Read through the window it is rank
one for `N >= 512` (two equal at **zero**, not light), and the heavy-plus-equal-light shape appears only as an
accident of the window, at `N = 192` (`0.198833, 0.198833, 0.602333`, printed beside, deciding nothing). The
staked periods cover all three rows.

### Predictions, fixed now (`ell sigma_l(N)`, per unit `h`, every mode, both planes)

| `N` | class 0 | class 1 | class 2 | kind |
|---|---|---|---|---|
| 1 | `3.993016e-2` | `3.993016e-2` | `3.993135e-2` | prediction |
| 8 | `3.994841e-2` | `3.994841e-2` | `3.989486e-2` | prediction |
| 64 | `4.047076e-2` | `4.047076e-2` | `3.885016e-2` | prediction |
| 256 | `4.717624e-2` | 0 | `7.261542e-2` | prediction |
| 512 | `1.197917e-1` | 0 | 0 | check: D7a's schedule equals AS1's for `b < 512`; its `a(h)` must be AS1's `1.194707e-1` |

**Reads** (every mode, three class vectors, D7a and D7b, five `N`, `h`, `h/2`, `h/4`): `a_l(h)`, `a_l(h/2)`, `A_l`,
`r_l`; the leakage `lambda_{l l'}`; and, beside, the spread `max_l a_l / min_l a_l - 1` and the all-orders `G(h)`
of every untouched class (B3's read).

| branch (first that applies) | condition | what it says |
|---|---|---|
| **D7-DOSE** | on both planes, at all five `N` and every mode: each touched class meets the dose bar, and each untouched class is within `z_R` | the dose law holds across the read window. A drifting read of one strength gives three equal long-time masses at every drift period; inside the window the rates are the staircase's, to six figures. B7 gives no hierarchy |
| **D7-OFF-DOSE** | anything else. The plane, `N`, class and modes that miss are named, and whether the miss is one factor common to the three classes (then `ell` is wrong) or depends on the class (then the dose law is wrong) | the dose law fails on the computer |

### Line D's common branch

**D-MIXES** fires before every D7 and D8 row if any leakage `lambda_{l l'}`, `l != l'`, exceeds `z_W` at any mode.
It contradicts K-T for rates and T1; the reading reruns on the referee to name a fault of the statement or of the
build.

## Line D8: a second read (B8)

**The planes.** Two, at place 0, each channel (a) at `h`: plane A is C3's (`sigma_A = c + (d/3) S`, `d = +3`, class
0); plane B is plane A moved by 2 cells (`sigma_B = sigma_A + 2`, class 1). Read A, read B, then walk.

**Why the two read classes have one rate at every order.** The planes are disjoint, so the reads commute. By T2
read B is the identity on class 0's sector and read A on class 1's, so class 0 under {A, B} is class 0 under A
alone (AS1's run) and class 1 under {A, B} is class 1 under B alone. The fine shift by two cells maps the second
onto the first. (The shift alone does not map the configuration {A, B} to itself: it sends B to a class-2 plane.
The decoupling is what carries the argument.) Class 2 is never touched.

**Reads** (every mode): `a_0, a_1, a_2`, `A_0, A_1`, `r_0, r_1`; for class 2 the all-orders `G(h)`, `b_2` and
`1 - F_2(512)` (B3's read, beside).

| branch (first that applies) | condition | what it says |
|---|---|---|
| **D8-THIRD-MOVES** | `|a_2| > z_R` at any mode | the untouched class takes a rate: T2's "at any order" fails; B3 is open |
| **D8-TWO-UNEQUAL** | `|a_0 - a_1| > 2 z_R` at some mode | the two read classes differ; the decoupling or the shift argument is wrong |
| **D8-TWO-EQUAL** | at every mode, `A_0` and `A_1` meet the dose bar at `ell` | rank two with two equal: a second read of the record's strength gives a second family exactly as heavy as the third |
| **D8-OTHER** | anything else (the two agree but miss `ell`). Named | an amendment decides it |

**Expected: D8-TWO-EQUAL, with `a_0 = a_1 = 1.194707e-1` (AS1's seen value) and class 2 at rounding.** A check
of paper arithmetic. What it closes: a second read at the record's strength cannot make a light second family. A
light one needs a second read weaker by the measured ratio (`3.7e-3`, `1.9e-2`, `5.9e-2` in the three charged
sectors), a strength the record does not hold, and the same for every word.

## Control X: a walk not exactly tripled (printed beside; decides no row)

**Ruling on carrier X.** `OBJECT.md` fixes a step of one cell per frame; `U(3k)` is arm C's tripled walk, and
nothing in `OBJECT.md` or `CLAUDE.md` states a tripling that misses by one sub-step. Carrier X (V-C with sub-step
0 at its original size, `bad[0].1 /= 3.0` in `bin/moving_read1.rs`) is GC2's and G4's planted fault. It is not a
frame object, so it is not staked. Its use here is as **a plant for the rank-one reading**: it shows the reading
can fail when the copies are split. The keystone's pattern (f) (two cell estimates in ratio `1.6` to `1.9`)
counts zero and does not make X a frame object. B6 stays open until a stake names a frame source for a mismatch.

**The observable.** On carrier X the three copies have different periods, so the class vector dephases under the
walk alone and its fidelity is not a decay. Control X reads instead the **sector weight**
`W(t) = sum_r <r, u_r| rho |r, u_r>`, with `u_r` band `+` of carrier X's own period at copy `r` (three `sxr_fid`
calls), started from `psi_l` built on the `u_r`. On V-C `W` from `psi_l` equals AS1's `F_l` up to the leakage
(`<= z_W`), so the observable is pinned. A plane wave on V-C, where rank one holds, reads `a = 4.092e-2`, inside
T3''s envelope (reviewer's check); plane-wave fidelities therefore cannot tell rank one kept from rank one lost,
and the draft's line X, which read them, could not reach its X-KEPT row.

**On paper.** Carrier X splits the copies by order one (`max ||U(k + delta) -+ U(k)|| = 1.000`, printed by G4),
far above the read's `f h = 1.63e-4` a beat: the interfering side of the crossover. Each copy is then read alone;
the first-order loss of `W` for copy `r` is `f - f^2 sum_r' |<u_r'| s_n |u_r>|^2`, between `f (1 - 3f) =
3.645833e-2` and `f = 4.166667e-2`, and each class start decays at the mean over copies.

**Plant condition.** AS1 (iii)'s test (two class rates within `z_R`, one above) applied to `W` on carrier X must
fail on at least one mode; if it holds on every mode, the rank-one reading is unconvicted and **BR-NOT-READ**
fires. Printed beside: the count of modes with all three copies off carrier X's cone, the class `W`-rates, the
fraction inside `[f(1 - 3f), f]` widened by each state's `r + 3 z_R`, and for modes outside, the copies'
eigenphase splits.

## Gates (run before any read; a red gate or an unconvicted plant means no staked read is taken)

- **G-FLOOR.** MOVING-READ-1's G0 reproduced on lane R: `phi = 3.543173e-15`. *Plant:* G0's own (spin axis `e_3`).
- **G-PIN.** Lane R reproduces AS1 at `L = 12`, place 0, `d = +3`: `Gamma_1 = 1.194707e-1` on 1296 of 1296 modes,
  the other two classes at most `z_R` (and their printed values `<= 3.248e-13`), and the fidelity series equal to
  the referee's bit for bit on 32 drawn modes. *Plant:* G2's plane along `e_1` must not give `(Gamma, 0, 0)` on
  any mode.
- **G-OCT.** The histogram of `(cos^2 theta_0, rotation angle)` over the 1296 modes: one bin, `(1/3, pi)`. And
  `sxr_deriv` on each class vector gives `ell = 1.197917e-1` for the read class within `z_R` relative, and 0
  within `z_R` for the others. *Plant:* G1's diluted read must fail the `ell` check.
- **G-SCHED.** The host prints the plane's class at place 0 over beats 0 to 23 and at beats `N - 1, N, 2N - 1, 2N`
  for each staked `N`: D7a and D7b give `0, 2, 1` one step every `N` beats; D8 gives `{0, 1}` every beat; `2 sigma`
  is an integer. *Plant:* the drift term dropped (`floor(b / N)` replaced by 0) must print class 0 throughout and
  turn G-SCHED red.
- **G-ORDER (D8).** Read B then A gives the same fidelity series as A then B within `z_W` at every beat.
  *Plant:* plane B given spin axis `e_1` on plane A's own plane (reads that do not commute) must differ by more
  than `z_W`.
- **G-ARITH.** Host and referee print the same `f`, `ell`, `f (1 - 3f)`, `z_R`, `z_W`, and the fifteen
  `sigma_l(N)` and five-by-three predictions above to seven figures. *Plant:* a host with the class sequence
  `0, 1, 2` in place of `0, 2, 1` must disagree with the referee at `N = 64`.
- **G-COPY (control X).** Carrier X: `max ||U(k + delta) -+ U(k)||` over the `L = 12` grid above `0.1`; V-C:
  within the zero bar.
- **G-B2** (decides whether B2 is closed). Classes moved, as integer counts on the half-cell grid: the screw 0 of
  3, the reversal 2 of 3, the one-cell shift 3 of 3. If the screw moves any class, B2 is reopened and named.
  *Plant:* a one-half-cell hop must move 3 of 3.

**BR-NOT-READ** fires for the whole stake if any gate is red, any plant unconvicted (control X's included), or any
staked read not printed. Named.

## What would end what (kills)

- **D-MIXES** ends K-T as stated for rates (paper 7's Proposition K-T) until its cause is named.
- **D7-OFF-DOSE** ends the dose law as stated; if the miss is common to the three classes, `ell` (the first-order
  class loss) ends instead.
- **D8-THIRD-MOVES** ends T2's "at any order" and reopens B3.
- **D8-TWO-UNEQUAL** ends the decoupling argument above.

## The smallest decisive run

**D7a at `N = 1`**: V-C, `L = 12`, place 0, `c = 0`, 1296 modes, three class vectors, `h`, `h/2`, `h/4`, 512
beats. It is AS1's run with the plane schedule changed and one more strength. If it reads within the dose bar,
`N = 8, 64, 256, 512` and D7b follow, then D8.

## Expected outcome, stated plainly

**D7-DOSE and D8-TWO-EQUAL.** A drifting read of one strength gives three equal masses at every drift period;
the instrument's window shows the staircase's values (to six figures at `N = 1, 8, 64, 256`) and rank one again
once the drift is slower than the window. A second read of the same strength gives two equal masses and one zero.
Neither breaks rank one into a hierarchy. Met, D7 is a hit (a prediction fixed before the run); D8 checks paper
arithmetic. What is left: a copy split below the read's rate with a frame source, a read that depends on the word,
or a mass term from the interacting walk.

## Later campaigns (not staked here)

- **BREAK-RANK-ONE-2: B1 at the fine step.** `U(3k)` with the plane at one third of its front (`d = +1`), read at
  all five places of a frame: doses `1 : 2 : 2` by count, each weighted by `1 - 3f cos^2 theta_j(k)`. Expected on
  paper: two heavier and one lighter. Needs lane R's period split at several places.
- **BREAK-RANK-ONE-3: B6 below the read's rate.** A three-copy toy (`H_eff = diag(E) - i (Gamma/2) v v^dagger`)
  gives light rates `(4/Gamma) |<light|H|heavy>|^2`: for copy energies `(0, D, 2D)`, `(4/3) D^2/Gamma` each; for
  `(0, D, 3D)`, two light rates in the ratio `0.299` **[arithmetic: `toy.mjs`, rerun by the reviewer; a toy, not
  the walk]**. The light rates come out second order in the breaking because the breaking is an energy and the
  read a decay. Fritzsch and Xing's breaking is a mass-matrix term, linear (see prior art), so the toy is not
  their scheme. It needs a copy split below `ell h = 4.68e-4` a beat with a source the record names; the record
  names none.
- **BREAK-RANK-ONE-4: the two uncoupled heavy copies.** Added at the freeze, after review; it stakes nothing here. At
  rank one two of the three heavy copies have no coupling: nothing thermalises them and nothing lets them decay. A
  campaign owes what the first frame puts in them (campaign 117) and what any breaking read here does to their
  lifetime.
- **B9, channel (b)**, on a box where `cos^2 theta_0` varies. **B4** on the band-price lane; **B5** after B6 below
  the rate; **N-a to N-d** each as its own carrier.

## Carrier, instrument and kernel tier

- **Kernel tier: S1X lane R, the block lane** (`SPEC_S1X.md` appendix A (c), at 10ac1d5f), WebAssembly and device,
  GPU-native, f64. **Lane R is not yet a contract.** It is bound by an amendment committed alone before its first
  build step, carrying appendix A's lane-R review findings (B1: `2 sigma` an integer; M3; M6; m8). Beyond the
  drafted rows this stake needs, and the amendment must state:
  1. **a host-supplied `sigma` every application** (the drafted text gives `sigma = (c + (d/3) S) mod L`; the drift
     term is host arithmetic passed to `sxr_read(sigma, h, ch)`);
  2. **two applications in one period** (the drafted text says "one application a period"; D8 needs two, at one
     place, before the walk);
  3. **one carrier row**, carrier X, in `sxr_block`'s list (control only);
  4. the `h/4` series (a parameter, no new row).
- **Referee:** `Block::new`, `read`, `walk`, `fidelity_vec`, `read_deriv`, `rate_fit` of `moving_read.rs` at
  0c74eddc, unchanged, called by one new referee stage (schedule with drift, two reads, `h/4`, sector weight),
  written before any run and bound by digest. Rust is the bit referee only.
- **Host:** Node `.mjs` (the plane schedule, `sigma_l(N)`, the bars, the branch table). No Python.
- Every build and run through the scheduler:
  `~/.local/bin/grace-sched run --owner holon --kind "c131 ..." --peak 1 --priority low --wait 86400 -- <cmd>`.

## What was already seen (disclosure; every item counts as zero if a run lands on it)

- Every number in `KEYSTONE1_READ.md`, paper 7 and lines Q, M, N of the keystone.
- MOVING-READ-1's printed gates and AS1 at `L = 12` (`Gamma_1 = 1.194707e-1`, zero width; zero classes
  `<= 3.248e-13` against `3.543e-13`). The drafter's `z_Q` was chosen with that 8 % margin in view; the reviewer
  replaced it with `z_R`, derived from `eps`, `L` and `h` only, also with that margin in view.
- The drafter's arithmetic (staircase slopes, the envelope, class-move counts, the toy).
- **The reviewer's computations**, all in Node with a port of `Block` that reproduces AS1's `1.1947071e-1`:
  `cos^2 theta_0 = 1/3` on all 1296 modes; AS1's Richardson residual against `h`; a plane wave on V-C at
  `L = 12` (`4.092122e-2`); and **off the campaign's point**, at `L = 15` on one mode, D7a and D7b at
  `N = 1, 8, 64, 512`: every touched class met the dose bar, untouched classes sat at `3.1e-13`. Nothing was run at
  `L = 12` with a drifting plane, a second read, or carrier X.
- `OBJECT.md` item 5 (the Zeno crossover).

## Prior art

- **Credited, as read by KEYSTONE-1:** the democratic matrix (Harari, Haut and Weyers 1978; Fritzsch and Xing
  1996, 2000). CONVERGENT, as there.
- **The Zeno crossover.** S. Blanchet, P. Di Bari and G. G. Raffelt, "Quantum Zeno effect and the impact of flavor
  in leptogenesis", JCAP 0703:012 (2007), arXiv:hep-ph/0611337 (abstract opened). Their statement: flavour-sensitive
  processes "must be fast relative to the N <--> l + Phi reactions lest the flavor amplitudes of l remain frozen."
  Credited by the record (`OBJECT.md` item 5).
- B. Misra and E. C. G. Sudarshan, "The Zeno's paradox in quantum theory", J. Math. Phys. 18, 756 (1977),
  doi:10.1063/1.523304 (record opened).
- **Fritzsch and Xing 2000:** H. Fritzsch and Z.-z. Xing, "Mass and flavor mixing schemes of quarks and leptons",
  Prog. Part. Nucl. Phys. 45, 1 (2000), arXiv:hep-ph/9912358, section 4.5 opened. Their breaking (Eq. 4.47) is
  `(chi_q/3) [[0,0,delta_q],[0,0,delta_q],[delta_q,delta_q,epsilon_q]]` in the flavour basis where the democratic
  matrix has all entries equal. **It is diagonal in that basis only when `delta_q = 0`** (the case of Eq. 4.50);
  in general it is not. The second-family mass (Eq. 4.48) comes out **linear** in the breaking (expanded:
  `m_c ~ (2 chi_u / 9)(epsilon_u - 2 delta_u)`). The toy of BREAK-RANK-ONE-3 is second order, because its breaking
  is an energy on a decay matrix, not a mass term. Not convergent with Eqs. 4.47 to 4.51; recorded so it is not
  claimed later.
- **Adiabatic elimination** of a strongly damped level, an effective rate of order `|coupling|^2 / Gamma`: E. Brion,
  L. H. Pedersen and K. Molmer, "Adiabatic elimination in a lambda system", J. Phys. A 40, 1033 (2007),
  arXiv:quant-ph/0610056 (abstract opened). If BREAK-RANK-ONE-3's law matches its normalisation, CONVERGENT there.
- **Staggered-fermion taste breaking**, `O(a^2)`, vanishing in the continuum: W. Lee and S. Sharpe, Phys. Rev. D
  60, 114503 (1999), arXiv:hep-lat/9905023 (abstract opened). Context for control X only.
- **The seesaw**, for BREAK-RANK-ONE-3's shape `m_light ~ D^2 / m_heavy`: P. Minkowski, Phys. Lett. B 67, 421
  (1977) (INSPIRE record); T. Yanagida, in *Proc. Workshop on the Unified Theory and the Baryon Number in the
  Universe*, KEK report 79-18, p. 95 (1979) (citation found; proceedings text not opened; journal follow-up Prog.
  Theor. Phys. 64, 1103 (1980)); M. Gell-Mann, P. Ramond and R. Slansky, in *Supergravity* (North-Holland, 1979),
  arXiv:1306.4669.

**Open before freeze** (neither touches a branch, bar or prediction of this stake): Yanagida's 1979 proceedings
text; Brion, Pedersen and Molmer's effective-rate normalisation (only for BREAK-RANK-ONE-3's convergence claim).

## What this stake does not claim

- That any candidate here derives a measured mass ratio or mixing angle.
- That control X is a statement about the world's cells.
- That B6 below the read's rate gives the hierarchy.
- Anything about the ninefold.

## Order of work (tasks)

1. Freeze this file; commit alone.
2. Lane R bound by amendment, committed alone, with items 1 to 4 above; the referee stage written and bound by
   digest.
3. Gates G-FLOOR, G-PIN, G-OCT, G-SCHED, G-ARITH, G-B2 with plants.
4. D7a at `N = 1` (the decisive run); then `N = 8, 64, 256, 512`; then D7b.
5. G-ORDER, then D8 with B3's read beside it.
6. G-COPY, then control X.
7. Results file; the branches; `CAMPAIGNS.md` item 131's line; the next stake chosen from the read.

## Review applied (2026-12-07, one adversarial review)

**Must-fix, applied:**

1. **Line X could not reach X-KEPT.** It read plane-wave rates, whose first-order coefficient is
   `f (1 - f cos^2 theta)` on any carrier; on V-C, where rank one holds, a plane wave reads `4.092e-2`, inside the
   envelope, so X-EQUAL would fire whatever the physics. Line X is now control X, reading the sector weight from
   class starts, where rank one shows as two zeros.
2. **Carrier X is not a frame object** (ruling above): moved from a staked line to a plant for the rank-one
   reading.
3. **The bars `b_1 = 1e-4`, `b_8 = 4e-3` were picked** (three times the staircase bias) and ignored the fit's
   Richardson residual (`2.68e-3` relative at the pin, 27 times `b_1`). Replaced by the dose bar, derived from
   the instrument's own `h/4` extrapolation, and by fixed predictions `ell sigma_l(N)`.
4. **`z_Q = 1e-7` and the `1e-9` equality bar were picked** (from line Q's table and from AS1's zero-class noise,
   both seen). Replaced by `z_R` and `2 z_R` from a rounding model.
5. **The 1 % envelope widening and `p_E >= 0.90` were picked**; removed with line X. The widening in control X is
   each state's own residual.
6. **B7 contradiction resolved on paper** with the regime table; D7 now covers both sides (`N = 1, 8` equal;
   `64, 256` crossover; `512` rank one).
7. **D7 was not the keystone's B7 object** (the keystone cites G4's plant: a static plane plus a drift). Both
   planes are now read.
8. **"Not a hit" removed**; each read is labelled a prediction, a check of paper arithmetic, or a control.
9. **D8's reason was incomplete**: the two-cell shift does not map {A, B} to itself; T2's decoupling carries it.
   Rows reordered so every outcome has one branch; D8-OTHER covers "equal but off `ell`".
10. **Plants:** G-SCHED's and G-ORDER's plants did not plant faults their gates catch (the first was a property,
    the second a dose control that a `1e-4` bar would have failed on the residual); replaced. G-ARITH's plant
    referred to a removed bar; replaced.
11. **Lane R:** the drafted text fixes one application a period and gives `sigma` by formula; the amendment must
    state host-supplied `sigma` and two applications. The referee needs one new stage calling the unchanged block
    functions.
12. **AS1's zero-width `Gamma_1`** is explained (every mode a half-turn about a coordinate axis, `cos^2 = 1/3`);
    gate G-OCT added.

**Unresolved:** none that blocks a freeze. Two citations stay on the open-before-freeze list; neither touches this
stake's branches.
