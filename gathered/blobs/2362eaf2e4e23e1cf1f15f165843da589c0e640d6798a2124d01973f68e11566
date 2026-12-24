# MIRROR-1 stake: the laws a turn gives the light copies, on the branch centred on the middle copy and on BREAK-RANK-ONE-3's

Frozen 2026-12-11 after one adversarial review (`mirror1_prefreeze/REVIEW.md`, answered item by item in
`mirror1_prefreeze/RESPONSE.md`; the draft as reviewed is `mirror1_prefreeze/STAKE_as_reviewed.md`, `e408c5d4`).
Campaign 131. It follows BREAK-RANK-ONE-3 (`BREAK_RANK_ONE3_RESULTS.md`): one turn gave one light scale. The draft
named a mirror of the walk. The review showed that the mirror belongs to the branch the turned step is built on,
that one of the six copies has no partner under it, and that it does not fix the read's class. This version reads
both branches and asks what each gives.

Seen before this version: every number of BREAK-RANK-ONE-3 and of ODD-PLACE-1; the review and its arithmetic on the
boxes of 15 and 27; scratch arithmetic on the beat alone (`mirror1_prefreeze/mirror.mjs`, `tilt.mjs`); and the
referee stage's mirror command (`kernel/s1x-br3`, `23069f86` and the commit after it) run on the kernel on the box
of 15, 72 modes, at turns `0.0015`, `0.003`, `0.006` and strengths `3/4, 1/2, 1/4`
(`mirror1_prefreeze/off_point/`): on the centred branch the odd pair's order in the turn `2.007` (`1.969` to
`2.010` over the modes) and in the read `1.089` (`0.959` to `1.108`), every fit one rate; the even three's orders
in the turn `3.94`, `3.93`, `3.80` (medians; `2.28` the least) and in the read `-0.52`, `-0.99`, `-0.32`; on
BREAK-RANK-ONE-3's branch the five light starts' orders in the turn `3.13` to `3.71` and in the read `-0.26` to
`-0.81` (medians). Nothing has been run on the box of 21, and nothing at the turns `1/1024`, `1/512`, `1/256`.

witness: `MirrorKeeps.beats_keep_odd` (a mirror that commutes with the beat and fixes the read's class leaves every mirror-odd vector unworn).
witness: `MirrorKeeps.reach_splits` (the even part of a split reaches the read only from mirror-even vectors, the odd part only from mirror-odd ones).
witness: `ForcedThree.three_copies` (every word has three copies along colour's axis).
witness: `SixCopies.six_is_three_and_two` (six sectors are three classes by two parities).
The run constructs none of `beats_keep_odd`'s hypotheses whole, and reads the case where each fails: `hc`, because
one copy of the six has no partner under the mirror; `hφ : φ ∘ₗ R = φ`, because the mirror turns the spin and the
read's plane holds both spin states; and the read's form, because the read's own spin axis `(1,1,1)` is turned by
the mirror to `(-1,-1,1)`. The theorem says what an exact mirror keeps. The lines read what the walk's inexact one
gives. Gate G-EVEN holds the instrument to the part of the mirror that is exact, the levels of the two pairs.

## 0. The spine and the record, read first

- The keystone's walk is V-C, `U(3k)`. Its block holds six exact copies of every word along the diagonal, at
  `q = 2 pi j / 3`, and one read on the front's plane wears one sector of them, `b = B_0`
  (`BREAK_RANK_ONE3_STAKE.md`, section 2; `SixCopies.lean`).
- A turn of one direction by the fraction `eps` is a step that reaches across cells (step 10). It is built for
  each momentum on the representative of `k` the block is given, so at `eps != 0` the carrier depends on that
  branch. BREAK-RANK-ONE-3 built it on `j = 0 .. 5` from the base, read a straight line of levels at its modes,
  and a straight line is the same on every branch up to a shift.
- At a base mode with `k_1 = 0` and 1 more of `3 k_2`, `3 k_3` a whole turn, the levels are second order in the
  turn. On the branch centred on the middle copy, `j = -3 .. 2`, the beat of copy `-j` is the beat of copy `j`
  turned half way round the beat's own axis, for `j = 1, 2`: the levels are `4, 1, 0, 1, 4` on `j = -2 .. 2` and
  `9` on `j = -3`, which has no partner. On BREAK-RANK-ONE-3's branch they are `0, 1, 4, 9, 16, 25` and no two
  are the same. (The review's arithmetic and `mirror.mjs`.)
- The spin vectors of copies `j` and `-j` stand apart at first order in the turn, so a vector odd under the
  mirror has weight of second order in the turn on the read's plane, in the spin state the heavy start does not
  hold.

## 1. The question

At the modes where the turn's levels are second order, what law does one read give each light copy: on the branch
centred on the middle copy, is the mirror's odd pair reached directly, at second order in the turn and first in the
read, and the rest at fourth order in the turn; and is there such a pair on BREAK-RANK-ONE-3's branch?

## 2. Definitions, fixed before any run

- **Carrier.** V-C with every sub-step along direction 1 at its size times `1 + eps`, on the box `L = 21`
  (`f = 1/42`), on 2 branches. **Branch C**, centred: the block built on the base mode moved back 3 copies,
  `k - 2 pi (1,1,1)`, so its copies are `j = -3 .. 2` from the base. **Branch Z**, BREAK-RANK-ONE-3's: the block
  built on the base, `j = 0 .. 5`. At `eps = 0` the 2 are one block.
- **Mirror modes.** The base modes `(0, n_2, n_3)` of the box of 21 with exactly 1 of `n_2`, `n_3` a multiple of 7:
  108 modes, 54 with the beat's axis along each of 2 directions, every one off V-C's cone. The boxes of 9 and 18
  have 0.
- **The read.** Channel (a), C1, spin axis `(1,1,1)/sqrt 3`, place 0, the read first and then the walk, 1 read a
  beat on V-C's plane (tokens `54 b mod 42`), 512 beats. Strengths `3/4`, `1/2`, `1/4`.
- **Runs.** 5 on each branch: the turns `1/1024`, `1/512`, `1/256` at strength `1/2`, and the turn `1/512` at
  strengths `3/4` and `1/4`.
- **The spin vector of copy j.** `u_j` is band `+` of the carrier's own period at copy `j`, by the frozen two-chart
  `moving_read::up_along`.
- **Starts, branch C.** `b = B_0`. The odd pair `o_1 = 2^(-1/2) (|1, u_1> - |-1, u_-1>)`,
  `o_2 = 2^(-1/2) (|2, u_2> - |-2, u_-2>)`. The even three `e_1, e_2, e_3`: with the levels of each pair set to
  their mean, the eigenvectors of `P diag(E_j) P` off `b` that are even under `j -> -j`, the largest eigenvalue
  first. They carry the copy with no partner, `j = -3`.
- **Starts, branch Z.** `b`, and the walk's own 5 light vectors as BREAK-RANK-ONE-3 built them, the largest
  eigenvalue first.
- **Rates.** `G` of a start: minus the least-squares slope of `ln F(t)` over beats 64 to 512 (`rate_fit`).
- **One rate.** A fit is one rate when its rates over beats 64 to 288 and 288 to 512 differ by at most `0.125` of
  the larger and `G` is over the rounding bar for a rate, `n eps = 1.87e-14` with `n = 84`.
- **Read.** A start is read at a mode when its fit is one rate in all 5 runs of its branch.
- **`Gamma_b(s)`**: the median over the mirror modes of `-ln F(1)` of `b` at `eps = 0`, from G-ZERO. It labels
  the read's strength as BREAK-RANK-ONE-3's line Q did.
- **Orders, mode by mode.** At a mode where a start is read: `p`, the least-squares slope of `ln G` against
  `ln eps` over the 3 turns at strength `1/2`; `q`, the slope of `ln G` against `ln Gamma_b(s)` over the 3
  strengths at the turn `1/512`. Each fit is good to `0.125`, so a slope over a factor 4 is good to
  `0.25 / ln 4 = 0.18`; the cells below are 1 wide and centred on whole numbers.
- **Direct-second.** A start is direct-second at a mode when `1.5 < p < 2.5` and `0.5 < q < 1.5`. It is a
  direct-second start when it is direct-second at more than half of the modes where it is read.
- **Fourth.** A start is fourth at a mode when `3.5 < p < 4.5`, and a fourth start when it is fourth at more than
  half of the modes where it is read.

## 3. Instrument and gates (a red gate means no staked read is taken)

**Kernel tier.** Lane R's kernel as BREAK-RANK-ONE-3 bound it (`kernel.wasm` `6e83934a..`), through its runner. The
referee stage `br3ref.rs` has a `mirror` command for the 2 branches and their starts; the host has a reader for
this stake. No new kernel code.

- **G-ZERO.** At `eps = 0`, at each of the 3 strengths, the 5 sector starts `B_1 .. B_5` keep their weight,
  `abs(ln F(512)) <= z_W`, with `z_W = n eps T = 9.55e-12` for `n = 84`, at 108 of 108 mirror modes. `Gamma_b(s)`
  is printed with its spread.
- **G-EVEN.** From the referee's levels on branch C at 108 of 108 modes and each of the 3 turns:
  `abs(E_1 - E_-1)` and `abs(E_2 - E_-2)` are at most `4 n eps = 7.5e-14`, and `abs(E_1 - E_0)` is over 100
  times that bar, `7.5e-12`.
- **G-TURN.** EXACT: every request's carrier is its run's turn to the bit, its base is its branch's and its plane
  is V-C's; 0 of the requests may differ.
- **G-BITS.** The referee in kernel mode answers 96 requests (the 6 starts on branch C at the turn `1/512`,
  strength `1/2`, on the first 16 mirror modes); 96 of 96 series equal lane R's bit for bit.
- **G-ONE.** Each of the 10 light starts, 5 on each branch, is read at more than half of the 108 modes.

## 4. Plants

- **P1 (G-ZERO):** the read diluted (BREAK-RANK-ONE-1's G-OCT plant, channel 2) at strength `1/2`. G-ZERO must
  fail at 1 mode or more. (BREAK-RANK-ONE-3 asked every mode; the diluted read's reach at these 108 modes is not
  on the record, so the plant asks for 1.)
- **P2 (G-EVEN):** branch Z's levels given as branch C's. G-EVEN must fail at 108 of 108 modes.
- **P3 (G-TURN):** the turn applied to all 3 directions. G-TURN must fail on every request; 0 may pass.
- **P4 (G-BITS):** the turn in the referee's copy moved by `1e-9`. Its 96 series must differ from lane R's.
- **P5 (G-ONE):** the heavy start `b`'s series read in place of each light start's. G-ONE must fail: 0 of the 10
  starts read at more than half of the modes.
- **P6 (line O):** every rate of branch C multiplied by `Gamma_b(s)^-2` before the fits, which moves each `q` by
  2. Line O must leave the branch the unplanted read gives, or, if that branch is O-NONE, the count of modes at
  which `o_1` has `-1.5 < q < -0.5` must change.
- **P7 (line V):** the turns' labels squared in the fit, which halves each `p`. Line V must leave the branch the
  unplanted read gives, or, if that branch is V-NONE, the median `p` of `e_1` must halve.
- **P8 (line B):** branch C's table given to line B's reader. Line B must give the count line O's set holds.

Each plant is built for this instrument, names the gate or line it must turn, and is nonzero in the sector the plant
acts on: P1 in the read's reach, P2 in the branch, P3 and P4 in the turn, P5 in the start the fit reads, P6 in the
order in the read, P7 in the order in the turn, P8 in the branch line B reads. A plant fails when its gate or line
stays as it was with the fault planted; 0 of the 8 may be left so.

## 5. Forecast

O-PAIR, V-FOURTH, B-NONE. On the box of 15 the odd pair was direct-second at every mode, the even three's median
orders in the turn were `3.94`, `3.93`, `3.80`, and on BREAK-RANK-ONE-3's branch no start's median orders fell in
the direct-second cell.

## 6. The lines (exactly one branch fires on each)

**Line O, branch C: which light starts are direct-second.** `S` is the set of direct-second starts among
`o_1, o_2, e_1, e_2, e_3`.

| branch | fires when | what it states |
|---|---|---|
| **O-PAIR** | `S` is `o_1` and `o_2`, the 2 alone | on the centred branch the mirror's odd pair, and nothing else, is reached directly: its mass goes as the read's rate times the square of the turn |
| **O-NONE** | `S` holds 0 starts | no light copy is reached directly at second order |
| **O-OTHER** | `S` is any other set; `S` is the record | another set of copies is reached directly |

**Line V, branch C: the even three's order in the turn.** `n_4` is the count of fourth starts among `e_1, e_2, e_3`.

| branch | fires when | what it states |
|---|---|---|
| **V-FOURTH** | `n_4 = 3` | the even three take their mass at fourth order in the turn |
| **V-PART** | `n_4` is 1 or 2 | part of the even three do |
| **V-NONE** | `n_4 = 0` | none does |

**Line B, branch Z: is there such a pair.** `n_B` is the count of direct-second starts among branch Z's 5 light
starts.

| branch | fires when | what it states |
|---|---|---|
| **B-NONE** | `n_B = 0` | on BREAK-RANK-ONE-3's branch no light copy is reached directly at second order |
| **B-ONE** | `n_B = 1` | 1 is |
| **B-PAIR** | `n_B` is 2 or more | the pair does not depend on the branch |

**Printed beside, deciding no line:** `Gamma_b(s)`; for each of the 10 starts the count of modes read, the median
and range of `p` and of `q`, and the median rate at each run; the median angle between `u_1` and `u_-1`; the
six-level form's rates; on branch C the median of the odd pair's summed rate over the even three's at each turn.

## 7. What each outcome states

- **The forecast's 3 branches together** state: what a turn gives the light copies depends on the branch its step
  across cells is built on. Centred on the middle copy, 2 of the 5 light copies are reached directly, at second
  order in the turn and first in the read, and the other 3 at fourth order in the turn: two laws from 1 turn and
  1 read. On BREAK-RANK-ONE-3's branch there is no such pair. The branch is the hand's: the process within the walk, at one
  place, that turns it (campaigns 44 and 133) decides which law the light copies take.
- **A pair on both branches** (the 2 lines O and B each giving a pair) states: the pair is the walk's, whatever the branch.
- **Any other outcome of line O** (0 starts, or another set) states: the mirror's odd pair is not what the read reaches directly, and `S` is the record.
- No outcome moves a row of the fair table by itself. The read goes to the research lead with its numbers; the
  sizes of the two laws against the measured mass ratios are campaign 131's next line, with the mixing (135).

misfits: M-SPINE-UNREAD (section 0 and the witness lines: the spine proves what an exact mirror keeps, and the run
reads the walk's inexact one, hypothesis by hypothesis), M-PARITY-PROTECT (contacted: the mirror `j -> -j` protects
the odd pair in the theorem and not on the walk; the lines read the law it leaves, and the plants act across it, P2
and P8 by the branch), M-PLANT-OBS and M-PLANT-SECTOR (each plant names its gate or line and its sector, section
4), M-DEVICE-CLASS (contacted: the lines are read on the kernel's WebAssembly, bit for bit with the referee in
kernel mode under G-BITS).

The regime of every number read here: the box of 21, V-C turned along direction 1 by `1/1024`, `1/512` and `1/256`,
the 108 mirror modes, branch C (copies `-3 .. 2`) and branch Z (copies `0 .. 5`), 512 beats, the read first and
then the walk at place 0, strengths `3/4, 1/2, 1/4`.
