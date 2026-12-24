# COLOUR-1 stake: colour as which frame comes before the read

Frozen 2026-12-02 after one adversarial review (a Sonnet reader; its run was off this stake's point: 8 modes per axis, strength 0.08, three cycles). Its run saw K3's sum hold to half a percent there, and it corrected the argument for it, below. Campaign 100, the second reading.

## The reading

Campaign 90's word gives a charge `Q = b - k/3`, `k` the number of the three steps before the read,
with `C(3, k) = 1, 3, 3, 1` ways. BEAT-CYCLE-1 showed the nodes of a local beat do not give that
three. The other reading: on beat P the three steps are its three frames, `A = F(1,2,3)`,
`B = F(2,3,1)`, `C = F(3,1,2)`, and the three ways of `k = 1` are which ONE frame comes before the read.
In one beat only the first frame can come before the read alone, so this is a reinterpretation
of campaign 90's count and not the same count: the three ways are three beats, the three turns
of the cycle: beat `ABC` read after `A`, beat
`BCA` read after `B`, beat `CAB` read after `C`. Call the turn the colour `c = 1, 2, 3`. For `k = 2` the
ways are the same three turns read after two frames.

## The model

DIAL-1's (`dial1.rs`), with the beat's fifteen sub-steps turned by 0, 5 or 10 places for colour
1, 2, 3. For colour `c`: `F_1^c = D^c(5) / D^c(15)` and `F_2^c = D^c(10) / D^c(15)`, by `2 D_512 - D_256`. Charges
in the word: a down-type quark of colour `c` has `-F_1^c`; an up-type has `1 - F_1^c`; the electron has
`-1`. Drives as DIAL-1's: the swinging drive on axis 1, `eps = 0.05`, four cycles, phases
`0, pi/2, pi, 3 pi/2`; shifts are from the undriven values of the same colour.

## Paper results (before the run)

1. **Undriven, colour does not change the charge.** Turning the beat is turning the names of the
   axes, and the modes, the history and the read do not name an axis. So `D^c(j)` is the same for
   the three colours, exactly: to rounding in the sum, not to a remainder.
2. **Under an uneven drive the colours part.** The drive names an axis, so `F_1^c` shifts by a
   different amount for each colour. To first order the three shifts are the three frames'
   share shifts of DIAL-1, `+d, -2d, +d` in some order.
3. **One of each colour does not shift.** Turning the beat with the drive left on axis 1 is the
   same as leaving the beat and moving the drive to axis 1, 2 or 3. So the three colours' `F_1^c`
   are one beat's first-frame share under a drive on each axis in turn. To first order the
   response adds over the driven axes, and the three together are the even drive, which does not
   move the share (DIAL-1, D1). So `F_1^1 + F_1^2 + F_1^3` stays where it was: it follows from the three
   axes being alike and the response being linear, and it is a check of DIAL-1 on a second
   route, not a finding independent of it. A proton made of two up-type and one down-type
   quark, one of each colour, then keeps charge `2 - (F_1^1 + F_1^2 + F_1^3)` under a drive that moves
   each quark's charge. Three quarks of ONE colour would carry `2 - 3 F_1^c`, which moves.
4. **A quark and its antiquark of the same colour cancel** by construction (`F - F`); not a test.

## Staked

- **K0.** Colour 1 undriven reproduces `0.333129`, `0.666519`.
- **K1, colour-blind when even.** Undriven: `D^c(5)`, `D^c(10)`, `D^c(15)` at `T = 256` and `512` agree across the
  three colours to `1e-9` relative (the per-mode arithmetic is the same and only the order of the
  sum differs; `D` is a difference, so `1e-12` is not reachable). The same under the even swinging
  drive (all axes, `eps = 0.05`, `phi = 0`).
- **K2, the colours part.** Under the axis-1 drive, with `z_c = (A, B)` the fitted two-vector of
  `F_1^c`'s shift over the four phases and `|z|` its length: the largest `|z_c|` exceeds `0.0007`, and the
  largest `|z_c - z_c'|` exceeds `0.0007`. Two of the three colours are expected to coincide.
- **K3, one of each colour holds.** `|z_1 + z_2 + z_3| < 0.15` of the largest `|z_c|`. At each of the
  four phases the proton's charge `2 - sum_c F_1^c` is within `0.0001` of its undriven value, while
  `2 - 3 F_1^c` for the colour with the largest `|z_c|` moves by more than `0.002` at some phase.
- **K4, two frames the same.** The same test as K3's first clause for `F_2^c`.
- **Plants.** (i) Colours made by turning the READ's place and not the beat (colour `c` read at
  `5 c` in beat `ABC`): K1 must fail. (ii) The drive turned with the beat (colour `c` driven on the
  axis that the turn carries axis 1 to): the three colours are then one, and K2 must fail.
- **Branches**, the first that applies. B1: K0 fails, plant (i) passes K1 or plant (ii) passes K2: instrument fault.
  B2: K1 fails: the turn is not a symmetry of the model as built; find why before reading
  anything. B3: K2 fails: the drive does not part the colours; the reading has no content here.
  B4: K3 or K4 fails: one of each colour is not protected, with the sums. B5: all hold: in the
  model, with colour read as the turn of the beat, charge is colour-blind while the axes are
  alike, an uneven drive parts the colours, and a set with one of each colour keeps its whole
  charge under that drive to first order, as the likeness of the three axes and a linear
  response require.

## What it decides, and what it does not

Whether the second reading of campaign 100 is consistent with DIAL-1 and what it protects. On B5
the hydrogen figure in `DIAL1_RESULTS.md` (`-3 d`) is the one-colour case, and the one-of-each case
is zero at first order. It does not derive SU(3), gluons or confinement, it does not say why
only one-of-each sets are seen, and the proton here is a sum of three charges, not a bound state.
