# BREAK-RANK-ONE-3, amendment 2: on the staked box the turn splits 432 of the 1,296 modes, so the rungs are set on those

Campaign 131. Committed alone, before any request is made on `T(eps)` with `eps` other than zero on the staked box
(`L = 12`). It changes no line, no branch, no forecast and no bar. `BREAK_RANK_ONE3_STAKE.md` (frozen at `d90bde34`)
and amendment 1 stand in every sentence this file does not replace.

misfits: M-PLANT-OBS (plant P6 is read as the amended gate is read: the median of `x` over the split modes),
M-PLANT-SECTOR (plant P6 is nonzero in the sector the plant acts on: the six levels' split, which the gate reads),
M-FIRST-VIOLATION-ONLY (every mode the turn leaves unsplit is counted, at every staked rung),
M-CONTROL-CANNOT-FAIL (the amended gate fails under its plant: `eps_*` doubled moves the median by a factor 2
against a bar of `0.125`; 0 of the 4 staked rungs may be left green).

witness: `ForcedThree.step_three_keeps_class` (the whole-hop case; the run reads the case off it, as the stake says).

## 1. What was seen on the staked box

- **G-ZERO green, plant P1 convicted** (`break_rank_one3_run/logs/gzero.txt`). Part (i): AS1's class rates
  `(1.194707e-1, <= z_R, <= z_R)` on 1,296 of 1,296 modes, the other two classes at most `4.579e-13` against
  `z_R = 1.364e-11`. Part (ii): the sector starts `B_1 .. B_5` keep their weight on 3,888 of 3,888 mode-strengths
  (19,440 starts), largest `2.567e-13` against `z_W = 5.457e-12`. `Gamma_b` is `2.468601e-1`, `1.400305e-1`,
  `6.257473e-2` at strengths `3/4`, `1/2`, `1/4`, the same at every mode to seven figures. Printed beside: AS1's
  `psi_0` keeps `0.500000` on sector 3 after 512 beats at every mode. P1 (the diluted read): part (ii) fails on
  1,296 of 1,296 modes, largest `6.924e-1`.
- **G-RUNG red** (`logs/grung.txt`): the median of `x` over the 1,296 modes is at most `5.6e-15` at every fraction
  the bisection tried (`1e-9` to `0.1`) and at every printed rung up to `eps = 25.6`. No rung exists as the stake
  defines it. The run stopped there. No request on `T(eps)` with `eps` other than zero has been made, and no light
  rate has been seen on the staked box.
- **Why, from the referee's own `E_j`** (a print of the six levels at `eps = 1e-5`, no request): with `n_1, n_2, n_3`
  the mode's three whole numbers on the box, the turn along direction 1 leaves the six copies of 864 modes exactly
  where they were (`|D| <= 2.5e-15`): the modes with `n_2 + n_3` odd. It splits the other 432 by exactly
  `|D| = 2 pi eps` (378 modes) or `6 pi eps` (54 modes), six levels in a straight line at every one. On the box of
  12 every sub-step's angle is a whole number of quarter turns. The unsplit modes fill 72 of the 144 lines along
  direction 1, every mode of each, and each of their five levels stays within `2.11e-14` of the first at all 23
  fractions tried, `1e-5` to `25.6`.
- Off the point the same print finds 0 unsplit modes at `L = 15`, `18` and `21`.

## 2. The fault and the fix

The stake's rung is the median of `x` over the modes. On this box two thirds of the modes have `x = 0`, so the
median is zero at every `eps`. The inclusion rule already leaves those modes out (their `x` is outside
`[1/512, 1/16]`); the fault is in the rung's rule alone.

- **The split modes.** A mode is split when `|D| >= eps` at `eps = 1e-5`. The seen values are `|D| <= 2.5e-15` and
  `|D| >= 6.28e-5`; the cut sits between them.
- **Rungs, median `1/256` over the split modes (replaces the stake's sentence).** `eps_*` is the fraction at which
  the median of `x` over the split modes is `1/256`, found by the referee by bisection on `E_j`. Staked rungs `j = 0, 1, 2, 3` and the two beside,
  `j = 6, 8`, as before.
- **G-RUNG, 4 of 4 rungs within `3f = 0.125` (replaces the stake's sentence).** The median of `x` over the split
  modes at staked rung `j` is `2^j / 256` within `3f` of itself. Plant P6 as before: `eps_*` doubled, 4 of 4 must fail.
- **Printed with G-RUNG, deciding no line:** the count of split and unsplit modes, and at each staked rung the
  largest `|D|` over the unsplit modes.

## 3. What does not change

The carrier, the read, the six copies, the strengths, the bars, the inclusion rule (amendment 1's), gates G-ZERO,
G-BITS, G-TURN and G-ONE-EXP, every plant, lines Q, S and F with their branches and the forecast. G-ZERO's answers
on the staked box are kept as they are (`eps = 0`; nothing in them depends on the rungs) and are not taken again.

## 4. What the lines now read

Lines Q, S and F are read over the included modes, which on this box are among the 432 the turn splits. The 864
the turn does not split are reported as a count: one turn along direction 1 leaves their six copies exactly
degenerate, so on them the read's one heavy copy stays alone and no light rate exists to read.

## 5. The drawn modes and the requests (added before any code or request, with nothing more seen)

By the same print, 13 of BREAK-RANK-ONE-1's 32 drawn modes are split on this box, 7 of them among the first 16,
each by `2 pi eps`.

- **Plant P4, 13 modes in place of 16.** The weak read, `h = 2/512`, on every drawn mode included at rung `j = 3`:
  13 by the count above. G-ONE-EXP must fail on every one; the plant fails when any of them stays one rate, 0 of
  the 13 may.
- **G-BITS keeps its 16 drawn modes**, split or not: 96 of 96 answers bit for bit, as frozen.
- **The requests at the staked rungs and strengths** (R0 to R3, Q34, Q14) are made for the 432 split modes; the
  864 others have no light start of the walk's own (their six levels are one level) and are counted, not asked.
- **Rungs 6 and 8, beside:** the 32 drawn modes are asked as before; 13 of them split.
