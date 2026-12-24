# TURN-SPREAD-1, amendment 2: plant P-R2 acts on the line cells

2026-12-14. Committed alone, before any gate or plant of the stake is run and before any staked cell is computed.

## The fault

The frozen P-R2 sets `g_1` to `0.3` times the median of the other four at every cell, and its line must fire BETWEEN.
At every cell includes the 27 cells with `s = 0`. Then `r(s) = r(0) = 0.3` at every mode, so the spread's own move is
`D(s) = 0` at every mode, under its floor `delta_D`, and `D` is read at no mode: the line's NOT-READ fires first
(section 6, "in some group `D` is read at not more than half of the box's mirror modes"). The plant would stay
unconvicted with a correct host. Seen: nothing of any staked cell; this is read off the stake's own definitions while
the host was written.

## The amendment

P-R2: `g_1` set to `0.3` times the median of the other four at every **line cell** (`s > 0`), in the host; the cells
with `s = 0` keep their levels. Then `D = ln(0.3 / r(0))` at every mode, one sign and above its floor, so `D` is read;
`r` is `0.3` at the 243 line cells, in the middle band at all three strengths. It fails when the line fires other than
BETWEEN. Nothing else changes.
