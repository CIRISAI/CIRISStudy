# MOVING-READ-1, amendment 1: G2's plane on the wrap pair, and the scale of G2's plants

2026-12-07. Committed alone, after the first run of stages `g0` and `gates` and before any read stage (`read-b`,
`read-a`, `barx`) is run. No read quantity (a rate, AS1, bar X) has been computed by anyone. The stake
(`MOVING_READ1_STAKE.md`) and the rulings stand in every line this file does not replace.

## What was seen (disclosure)

Stage `g0` green, floor `phi = 3.543e-15`, zero bar `3.543e-13`. Stage `gates`: G1, G3, G4, G5 green with their plants
convicted. **G2 red**, on the V-beat box `L = 6`:

| case | residual (best over shifts -2, 0, +2 half-cells) |
|---|---|
| `d = +3` | `2.565e-2` at shift 2 |
| `d = 0` | `3.247e-16` at shift 0 |
| `d = -3` | `2.574e-2` at shift 0 |
| plant, plane along `e_1` | `2.454e-2` (bar: more than `0.1`) not convicted |
| plant, spin axis `e_1` | `2.614e-2` (bar: more than `0.1`) not convicted |

A diagnosis was run (a probe of G2 only, `mread_g2_probe.rs`, uncommitted; no read stage): per start, as implemented,
the residual is `2.565e-2` on one start and `3.2e-16` on the other two at shift +-2, and the reverse at shift 0; with
the plane of the wrap pair placed one beat earlier, all three starts read `3.2e-16` at one shift; on a box `L = 9`, as
implemented, all three starts read `3.2e-16`, at shift -2 for `d = +3` and +2 for `d = -3`.

## 1. The plane on the wrap pair (replaces the "Implemented" sentence of ruling 4)

Ruling 4 placed start `s`'s plane at `sigma_s = c + (d/3)(3s + S_p)` and compared `K'` of start `s` with start
`(s + 2) mod 3`. That convention is not closed under colour: three applications of `K'` move the plane by 9 cells, so
unless `L` divides 9, start 0's image is start 2 **one beat earlier** (front `-3`), not start 2 at front `+6`.
**Replaced by:** the image side's plane is at `sigma = c + (d/3)(3(s - 1) + S_p)`, with `s - 1` the signed absolute
frame (so `-1` for `s = 0`), its sub-steps those of start `(s + 2) mod 3`. The box stays `L = 6`. The gate's statement
(the stake's: `K'` commutes with walk plus read within the zero bar for `d = +-3` and `0`) and its zero bar are
unchanged. Since `L = 6` cannot tell a shift of `+3` cells from `-3`, the sign of the shift against the sign of `d` is
also printed on `L = 9` beside the gate; it is reported, and G2 is red if it is not the stake's (the sign of `d`).

## 2. The scale of G2's plants (replaces "must fail by more than 0.1" for both plants)

G2's residual is `||a - b|| / ||v||` for one Kraus operator of a read of strength `h = 2/512` on a plane holding the
fraction `f = 1/12` of the box. Two planes that miss each other entirely read about `sqrt(h) sqrt(2f) = 2.55e-2`, and no
fault of any kind can exceed `sqrt(2h) = 0.088`. The stake's bar of `0.1` cannot be met by any plant; it was mis-scaled
when written. **Replaced by:** a plant's residual is divided by the read's own size, `r' = ||a - b|| / (sqrt(h) ||v||)`,
and **a plant must have `r' > 0.1`**, the stake's number on the scale it was meant for. On that scale a full plane
mismatch reads about `sqrt(2f) = 0.41`. The real cases (`d = +-3, 0`) are still read unnormalised against the zero bar.

Both plants were seen at `2.454e-2` and `2.614e-2` (`r' = 0.39` and `0.42`) before this amendment; they count as seen.
After the instrument fix they are re-run, and they must still be convicted on the fixed instrument: a plant that the
fix turns green is G2 red.

## 3. What does not change

Every other gate, bar, plant, read, branch and outcome. The expected outcome stated before any read stands as stated.
