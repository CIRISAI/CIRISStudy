# ODD-PLACE-1 stake: which read wears the other half of the keystone's class vector

Frozen 2026-12-11 after one adversarial review (`odd_place1_prefreeze/REVIEW.md`, answered in
`odd_place1_prefreeze/RESPONSE.md`). Campaigns 129 and 131. It follows BREAK-RANK-ONE-3
(`BREAK_RANK_ONE3_RESULTS.md`), whose gate G-ZERO found half of the heavy copy's class vector on a sector no read
touches, `0.500000` at 1,296 of 1,296 modes. The first draft (`cdfdf36b`) named the read at an odd place as the
read that wears that half. The review showed by arithmetic on the copies that it does not: a half-step moves every
site with the front. This version asks the question that leaves.

Seen before this version: every number of BREAK-RANK-ONE-3; the review; and one run of the first draft's driver
off the staked box, on the box of 9 with 540 modes: every gate green and every plant convicted, the read at place 1
on the front's plane wearing one sector alone at 1,620 of 1,620 mode-strengths, its rate over the start's `1.0362`,
`1.0371` and `1.0376` at strengths `3/4, 1/2, 1/4`, the kept half `0.500000000000` and the worn half `0.2745` to
`0.3382` after 512 beats. Nothing has been run on the box of 12 with the plane off sector 0 or the read off place 0,
and nothing anywhere with two reads a beat on the six copies.

witness: `SixCopies.half_step_keeps_offset` (a half-step moves a site and the front together: the site's sector counted from the front is kept).
witness: `SixCopies.on_front_stays_on_front` and `SixCopies.off_front_stays_off_front` (the two halves of a class keep their place against the front).
witness: `SixCopies.plane_in_one_sector` (a plane sits in one sector).
witness: `SixCopies.class_is_two_sectors` (a class is two sectors, of opposite parity).
witness: `SixCopies.unread_half_untouched` (a read on one sector leaves alone every state that vanishes there).
witness: `ForcedThree.three_copies` (every word has three copies along colour's axis).
The hypothesis of these that the run constructs is `hψ : ψ s0 = 0` of `unread_half_untouched`: the run looks at the
sector a read sits on and at the ones it does not. These files count sums of half-cells and give which sector a
read wears. Gates G-SECTOR and G-KEPT hold the instrument to that count and read nothing new. The line reads what
the count does not give: the size of the read's rate at the odd place.

## 0. The spine and the record, read first

- The keystone's walk is V-C, `U(3k)`: beat P with every sub-step three times as long. A half-step moves three
  half-cells and a whole step six (`KEYSTONE1_STAKE.md`). Along the diagonal a site has a sum `s = n1 + n2 + n3` in
  half-cells, and a beat keeps `s mod 6`: six sectors, three classes by two parities (`SixCopies.six_is_three_and_two`).
- The keystone's read rides the front. It sits once a beat at the beat's start on the plane `2 sigma_b = 54 b mod 24`:
  sector 0. It gives the class rates `(1.194707e-1, 0, 0)` on 1,296 of 1,296 modes; its sector's start decays at
  `Gamma_b = 2.468601e-1, 1.400305e-1, 6.257473e-2` at strengths `3/4, 1/2, 1/4`, and the other five sector starts
  keep their weight to `2.567e-13` (BREAK-RANK-ONE-3, G-ZERO).
- A half-step moves every site three half-cells, forward or back by its spin, and the front three half-cells on. So
  a site's sector counted from the front is the same at every place of the beat (`SixCopies.half_step_keeps_offset`).
  The half of the class vector the read wears is the half on the front. The other half sits a half-step off the
  front, at every place.
- **Labels by the start.** A sector is named by its sum at the beat's start and keeps its name as the walk carries it. A
  block built at place 1 holds the start's sector `s` on its own sites of sum `s + 3`; the host names sectors by
  their start labels throughout.

## 1. The question

Which read wears the half of the keystone's class vector that the read on the front leaves alone, at what rate, and
what does the read on the front cost at an odd place?

## 2. Definitions, fixed before any run

- **Carrier.** V-C on the box `L = 12`, 1,296 modes, six copies, the sector vectors `B_0 .. B_5` and AS1's class
  starts `psi_0, psi_1, psi_2`, as BREAK-RANK-ONE-3 section 2 and its referee stage build them, at the arm's place.
- **The read.** Channel (a), C1, spin axis `(1,1,1)/sqrt 3`, the read first and then the walk, 512 beats.
  Strengths `3/4, 1/2, 1/4` for the sector starts; `h = 2/512` and `1/512` for the class starts.
- **Arm S, the start, a half-step off the front.** Place 0, one read a beat on the plane
  `2 sigma_b = (54 b + 3) mod 24`.
- **Arm O, the odd place, on the front.** Place 1, after the beat's first half-step, one read a beat on the plane
  the front has reached, `2 sigma_b = (54 b + 3) mod 24`.
- **Arm B, both halves.** Place 0, two reads a beat: the front's plane `54 b` and then the plane a half-step off,
  `54 b + 3`, both mod 24. Sector starts at strength `1/2`; class starts at `h = 2/512` and `1/512`.
- **The read sectors** of an arm at a mode and strength: the sectors `s`, in start labels, whose start `B_s` has
  `abs(ln F(512)) > z_W`, with `z_W = 5.457e-12`, BREAK-RANK-ONE-3's bar for a kept weight.
- **`Gamma_X`**: on arm X, `-ln F(1)` of the start on the sector the arm reads, the median over the modes at each
  strength.
- **The ratio** `r = Gamma_O / Gamma_b` at each of the 3 strengths, `Gamma_b` from BREAK-RANK-ONE-3's G-ZERO.

## 3. Instrument and gates (a red gate means no staked read is taken)

**Kernel tier.** Lane R's kernel as BREAK-RANK-ONE-3 bound it (`kernel.wasm` `6e83934a..`), through its runner, which
takes the place and one or two reads a beat; its certified pins hold block calls at places 1, 2 and 7. The referee
stage `br3ref.rs` gains a place, a shift of the plane and a second read for its `zero` and `pin` requests, and the
host a reader for this stake. No new kernel code.

- **G-TOKEN.** Every request of an arm carries that arm's place and tokens for its 512 beats; 0 may differ.
- **G-SECTOR, the count held on the kernel.** In start labels the read sectors are `{3}` on arm S at 3,888 of
  3,888 mode-strengths, `{0}` on arm O at 3,888 of 3,888, and `{0, 3}` on arm B at 1,296 of 1,296.
- **G-SHIFT.** A shift of everything by three half-cells commutes with the walk and carries sector 0 to sector 3, so
  arm S is G-ZERO's read moved over: `Gamma_S` equals `Gamma_b` at each of the 3 strengths within `1.4e-14`. The
  bar: a weight after one beat is good to `n eps = 1.07e-14` with `n = 48`, and `F(1)` is at least `0.78`.
- **G-KEPT.** On arm O at `h = 2/512`, the class start `psi_0` keeps its weight on the start's sector 3 after 512
  beats, `abs(ln(2 w)) <= z_W`, at 1,296 of 1,296 modes, and its weight on the start's sector 0 is worn,
  `abs(ln(2 w)) > z_W`, at 1,296 of 1,296.
- **G-BITS.** The referee in kernel mode answers 96 of arm O's requests (the 6 sector starts at strength `1/2` on
  BREAK-RANK-ONE-1's first 16 drawn modes); 96 of 96 series equal lane R's bit for bit.

## 4. Plants

- **PT (G-TOKEN):** arm O's requests written with the plane left at `54 b`. G-TOKEN must fail on every request; 0
  may pass.
- **PS (G-SECTOR and G-SHIFT):** arm S at strength `1/2` with the plane one half-cell over, `54 b + 1`. G-SECTOR
  must fail, the read sectors `{3}` on 0 of the 1,296 modes, and G-SHIFT must miss `Gamma_b` by more than `1.4e-14`.
- **PK (G-KEPT):** the read with no place, diluted (BREAK-RANK-ONE-1's G-OCT plant, channel 2), on arm O's class
  starts. G-KEPT's kept weight must fail at 1 mode or more.
- **PB (G-BITS):** the referee's 96 requests with the place written as 0 and nothing else changed. 96 of 96 series
  must differ from lane R's.
- **PR (line R):** `Gamma_b` taken at the wrong strength, each one moved one place round the three. Line R must
  leave the branch the unplanted read gives.

Each plant is built for this instrument, names the gate or line it must turn, and is nonzero in the sector the plant
acts on: PT and PS in the tokens the plane is set by, PK in the read's reach, PB in the place the block is built at,
PR in the rate line R divides by. A plant fails when its gate or line stays green with the fault planted; 0 of the 5
may be left green.

## 5. Forecast

R-FASTER: the read on the front costs more at the odd place. On the box of 9 the ratio was `1.036` to `1.038`.

## 6. The line (exactly one branch fires)

**Line R, the front's read at the odd place (arm O, 3 strengths).** The bar is `1e-12`: two medians each good to
`1.4e-14`, over a rate of at least `6.26e-2`, is `4.5e-13`.

| branch | fires when | what it states |
|---|---|---|
| **R-SAME** | `abs(r - 1) <= 1e-12` at each of the 3 strengths | the read on the front costs the same at the odd place as at the beat's start |
| **R-FASTER** | `r > 1 + 1e-12` at each of the 3 strengths | it costs more at the odd place |
| **R-SLOWER** | `r < 1 - 1e-12` at each of the 3 strengths | it costs less at the odd place |
| **R-MIXED** | anything else; the 3 ratios are the record | the order depends on the strength |

**Printed beside, deciding no line:** the 3 values of `Gamma_O` and of `r`, with the range over the modes; on arms O
and B the class rates `a(h) = (4 G(h/2) - G(h)) / h` of `psi_0, psi_1, psi_2`, and arm B's over the keystone's
`1.194707e-1`; on arm B the weights of `psi_0` left on the start's sectors 0 and 3 after 512 beats; on arm B
`-ln F(1)` of the starts `B_0` and `B_3` at strength `1/2`.

## 7. What each outcome states

- **The gates green** state, on the kernel: the half of the keystone's class vector that the read on the front
  leaves alone is the half a half-step off the front; a read that rides the front wears the same half at the odd
  place; the read that wears the other half is one a half-step off the front, at the same rate; and with both read,
  the whole class vector is worn and the other two classes are left alone.
- **Line R** gives the price of the front's read at the odd place against the beat's start, in this regime.
- No outcome moves a row of the fair table by itself. The read goes to the research lead with its numbers. What in
  the record a read a half-step off the front is, is the research lead's to name.

misfits: M-SPINE-UNREAD (section 0: the spine counts which sector a read wears, and the gates hold the instrument
to it; the line reads a rate the count does not give), M-PARITY-PROTECT (contacted: the beat and every read with a
place keep a site's sector counted from the front, so a kept weight is protected; the plants act across it, PS by
moving the plane to another sector and PK by a read with no place), M-PLANT-OBS and M-PLANT-SECTOR (each plant names
its gate or line and its sector, section 4), M-DEVICE-CLASS (contacted: the line is read on the kernel's
WebAssembly, bit for bit with the referee in kernel mode under G-BITS).

The regime of every number read here: the box of 12, V-C, 1,296 modes, 512 beats, the read first and then the walk;
arm S at place 0 on the plane `(54 b + 3) mod 24`, arm O at place 1 on the same plane, arm B at place 0 on both
planes; strengths `3/4, 1/2, 1/4` and `h = 2/512, 1/512`.
