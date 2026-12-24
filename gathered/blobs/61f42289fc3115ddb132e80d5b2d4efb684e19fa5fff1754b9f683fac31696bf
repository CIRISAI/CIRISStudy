# HELD-READS-1B: at which places is each between-the-words pattern held? (stake)

Frozen 2026-12-04, before the code and before any run. Follows `HELD_READS1_RESULTS.md`.

## Question

HELD-READS-1 found 108 distinct free modes of the diagonal read `(1,1,1)/sqrt3` on the
32-lattice, none free at a word place (0, 5, 10), with 12, 20, 20, 12 free at places 1 to 4 of
each frame: 192 (mode, place) pairs in all. By P4, 36 of the 108 are free at exactly one place
(24 at the second place of a frame, 6 at the third, 6 at the fourth).

The stake's sign map reads the charge off the place of the read: `Q = b - F(p)`. A pattern free
at one place has one such number. A pattern free at several places has several. This run lists,
for each of the 108, the set of places at which it is free.

## Instrument

`held_reads::survey_free` on the 32-lattice, the diagonal read, places 0 to 14, the same
`FREE_BAR` as HELD-READS-1. No new arithmetic. Example `held_reads1b`. Output: the number of
modes per place set, and for each set the three-point `F` of its places from
`HELD_READS1_RUN.txt`.

## Gate

G-1B: the per-place counts equal HELD-READS-1's (0, 12, 20, 20, 12 per frame), the distinct
modes number 108, and the modes free at exactly one place number 8, 2, 2 at places 2, 3, 4 of
each frame. Any difference is an instrument fault and nothing is read.

## Predictions (blind)

- **Q1.** Every place set lies inside one frame (places 1 to 4, 6 to 9 or 11 to 14). No pattern
  is free in two frames.
- **Q2.** The 72 patterns free at more than one place are free at two or three places:
  60 at two and 12 at three (the only split of 156 pairs over 72 modes with no set of four).
- **Q3.** Every set of two or three is a run of adjacent places.

## Branches (exactly one is read)

- **One-place only matter**: Q1 holds. Then 36 patterns carry one number `F(p)` each, and 72
  carry two or three numbers inside one frame's span.
- **Across frames**: Q1 fails. Some pattern is free at places whose `F` differ by a third or
  more.

## What is reported either way

The table of place sets with counts, the beat period class of each set's modes, and the `F`
values. The charge reading of a pattern free at more than one place is not settled by this run.
