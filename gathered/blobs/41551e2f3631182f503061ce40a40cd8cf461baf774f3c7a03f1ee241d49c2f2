# RANK-RATIO-1, amendment 1: G-SAME's label half names a level by its content, not by its rate order

2026-12-13. Committed alone, before anything is recomputed. Stake `RANK_RATIO1_STAKE.md`, frozen at `e21d0f4e`. Run
branch `unify/rank-ratio1-run`; the gate records this amendment answers are at `e0f1cf60`
(`rank_ratio1_runs/logs/gcells.txt`). The lead's ruling of 2026-12-13: "way 2. The label half compared names, not
objects: rate order stops naming a level once the odd pair (going as the read's rate) and the even three (going as one
over it) cross, so a red there says nothing about whether a start is the same on every box. That is a fault in the
gate's definition, fixed by amendment."

witness: `CIRISHolon.MirrorFamilies.odd_is_class_difference`
witness: `CIRISHolon.MirrorFamilies.even_is_class_sum`
witness: `CIRISHolon.MirrorKeeps.reach_splits`

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-PARITY-PROTECT, M-BAR-FROM-THE-READ

## Seen when this was written

The gate records sent to the lead, word for word (`logs/gcells.txt`, `e0f1cf60`):

```
G-SAME o_1: law box 15 72 of 72 in the cell (median p 2.001); box 21 108 of 108 in the cell (median p 1.998); box 27 108 of 108 in the cell (median p 1.998); form labels by cell (15/21/27) 2/2/2 2/2/-1 1/2/-1 2/2/2 1/2/-1 -1/-1/-1 1/-1/-1 0/-1/-1 0/0/0: RED
G-SAME o_2: law box 15 72 of 72 in the cell (median p 1.996); box 21 108 of 108 in the cell (median p 1.997); box 27 108 of 108 in the cell (median p 1.998); form labels by cell (15/21/27) 3/4/4 3/3/3 3/3/-1 3/3/3 3/3/-1 2/-1/-1 3/3/-1 2/-1/-1 1/-1/-1: RED
G-SAME e_2: law box 15 72 of 72 in the cell (median p 3.914); box 21 90 of 108 in the cell (median p 3.837); box 27 72 of 108 in the cell (median p 3.864); form labels by cell (15/21/27) 1/1/1 1/1/1 -1/1/-1 1/1/1 -1/1/-1 3/-1/-1 -1/-1/-1 3/3/-1 3/3/3: RED
G-SAME e_3: law box 15 36 of 72 in the cell (median p 3.447); box 21 90 of 108 in the cell (median p 3.906); box 27 36 of 108 in the cell (median p 2.901); form labels by cell (15/21/27) -1/0/-1 -1/0/-1 -1/0/-1 -1/0/-1 -1/0/-1 -1/0/-1 -1/0/-1 -1/0/-1 -1/-1/-1: RED
G-ONE GREEN; G-SAME o_1 RED, o_2 RED, e_2 RED, e_3 RED; G-FORM GREEN
```

The cells run in the order strength `3/4, 1/2, 1/4`, each at turns `j = 0, 1, 2`. Also seen: every other gate record on
the branch (G-COUNT, G-ZERO, G-HEAVY, G-EVEN, G-TURN, G-BITS, G-REPLAY, G-FORM-PIN green; G-ONE and G-FORM green at 27 of
27 cells, G-FORM's medians `0.97198` to `1.03169`), including G-EVEN's median angle between `u_1` and `u_-1` at each box
and turn:

| box | `j = 0` | `j = 1` | `j = 2` |
|---|---|---|---|
| 15 | `1.3304e-2` | `2.6602e-2` | `5.3151e-2` |
| 21 | `2.0637e-2` | `4.1279e-2` | `8.2597e-2` |
| 27 | `1.0689e-2` | `2.1378e-2` | `4.2753e-2` |

No `R`, slope or crossing rate has been computed.

## 1. The new label (replaces the label half of G-SAME; the law half is unchanged)

**The content of a light level.** At a mode and cell, the form (`sixspin_box.mjs form`) gives the six levels `z` of
`H = (1 - c G) diag(z_c)` on the copies `c = -3 .. 2` (index `J = c + 3`). For each level the script computes its
eigenvector `v` of `H(z)` (inverse iteration at the refined root, normalised to `|v| = 1`) and its six **content
weights**, the decomposition `MirrorFamilies` proves for the mirror `c -> -c`:

| class | weight | what it is |
|---|---|---|
| pair 1 even | `|v_+1 + v_-1|^2 / 2` | the sum of the two light classes on copies `±1` |
| pair 1 odd | `|v_+1 - v_-1|^2 / 2` | their difference (`odd_is_class_difference`), MIRROR-1's `o_1` |
| pair 2 even | `|v_+2 + v_-2|^2 / 2` | the sum on copies `±2` |
| pair 2 odd | `|v_+2 - v_-2|^2 / 2` | the difference, MIRROR-1's `o_2` |
| middle | `|v_0|^2` | the copy the mirror fixes |
| edge | `|v_-3|^2` | the copy with no partner (`TurnBranch.edge_own_mirror`) |

The six weights add to one: the classes are orthogonal and span the six copies (`MirrorFamilies.odd_determined_by_two`,
`even_is_class_sum`). The coefficients are those of the copy basis `|c, u_c>` that the form and the kernel's starts share
(MIRROR-1's `o_j = 2^(-1/2) (|j, u_j> - |-j, u_-j>)`).

**The name of a level** is its class of largest weight, `w_1`, when `w_1 - w_2 > m`, with `w_2` the second largest.
Otherwise the level has no name.

**The margin `m`, derived from the turn's size at the cell.** The turn breaks the mirror through the spin: the spin
vectors of copies `c` and `-c` stand apart by the angle `theta` (`MirrorSpin.odd_reach`: the read reaches an odd vector
by `psi (u - v)`, first order in `theta`). A part of first order in `theta` moves weight of order `theta^2` between a
class and its partner. So `m = theta^2`, with `theta` G-EVEN's median angle between `u_1` and `u_-1` at that box and
turn (the table above): from `1.1e-4` (box 27, `j = 0`) to `6.8e-3` (box 21, `j = 2`). It is fixed by the turn alone,
before any label is computed.

**A start's label at a cell.** At each mode where the start is one rate, take the light level of the form nearest the
start's kernel rate (as G-FORM does) and that level's name. The start's label at the cell is the name held at more than
half of those modes; with no such name the cell has no label for the start.

**G-SAME's label half,** as before with the new label: for each start, at each of the 9 cells (strength by turn), the
label exists on every box and is the same on every box. A cell where no name clears the margin fails the label half for
that start, as before.

## 2. Unchanged

The law half of G-SAME, every gate, bar, plant and branch of the stake. `e_3`'s law failure stands (36 of 72 modes on the
box of 15, 36 of 108 on 27): G-SAME stays red for `e_3`, and the lines `E3O2-A`, `E3O1-A`, `E3O2-B`, `E3O1-B` fire
R-NOT-READ with those numbers.

## 3. The plant P-LABEL

At one cell, the box of 21 at turn `j = 1` and strength `1/2` (MIRROR-1's C1), the names of the two light levels nearest
`o_1` and `o_2` swapped at every mode. The plant is nonzero in the sector the plant acts on: the two names differ at that cell (one is pair 1 odd, the other pair 2 odd, when the unplanted label half is green there). It fails when G-SAME's label half stays green for
`o_1` (or for `o_2`) with the swap; it must turn red there.

## 4. A finding the results record in any branch

The light levels cross as the strength and the turn vary: the odd pair's rates rise with the read's rate and the even
three's fall. The results count the crossing cells: for each box, the cells (of 9) whose order of the named levels by
rate, the majority over the modes, differs from the order at the cell `j = 0`, strength `1/2`.

## 5. Instrument

`sixspin_box.mjs form` writes, after each level's rate in `rows=<file>`, its six content weights, the levels kept in rate
order with their weights; nothing it prints otherwise changes, so G-FORM-PIN is unchanged. `ratio_host.mjs gcells` takes
the margins from the G-EVEN records and applies section 1. The 27 form jobs are rerun to write the weights; the kernel's
tables are not rerun.
