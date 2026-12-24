# FRAME-THIRDS-1 stake: the read placed among a frame's three axis steps

Written 2026-12-02 before any number below is computed. Committed alone.

## The question

The frame's walk travels one axis at a time: a frame is a travel along each of three axes and a
read (`engine/kernel/SPEC_S1.md`, the three-axis walk). FRAME-WORDS-1 found that the matter excess
between two sectors is one constant times the difference of their read offsets, in frames. A read
can sit after none, one, two or all three of a frame's axis steps. This run asks what excess each
of those four placements leaves.

## The instrument

FRAME-JOIN-1's walk (`K` from 2.24 meV, `p = 0.5`, `kappa = 0.0358`, one decay per sector), with
each frame of the fixed-duration ladder `n` in 32, 64, 128 divided into three sub-steps of equal
duration: the frames of the ladder `3n`, taken three at a time. The code asserts that every third
edge of the `3n` ladder is an edge of the `n` ladder to `1e-12` relative; if it is not, the run
stops and says so. A sector with placement `j` (0, 1, 2 or 3) does, in each frame: `j` sub-steps of
travel, one read of the whole frame's width, then the remaining `3 - j` sub-steps. Placement 3 is
travel-then-read and placement 0 is read-then-travel.
`A(j | i) = (1/2) n (Tr_j - Tr_i) / decays`, Richardson `2 f(128) - f(64)`.

## Staked

- **Plant.** `A(3 | 0)` equals FRAME-CHECKS-1's `1.152116e-3` within 1 % (the travel is now three
  sub-steps, so exact equality is not expected).
- **T1, the thirds.** `A(1 | 0) / A(3 | 0) = 1/3` and `A(2 | 0) / A(3 | 0) = 2/3`, each within 2 %
  of its value (0.3267 to 0.3400, and 0.6533 to 0.6800).
- **T2, additivity.** `A(2 | 1) = A(2 | 0) - A(1 | 0)` and `A(3 | 1) = A(3 | 0) - A(1 | 0)` within
  `1e-6` relative (exact by construction of the difference; a check of the code).
- **T3, the split matters.** The same with each frame divided in TWO sub-steps (ladder `2n`) gives
  one interior placement at `1/2` within 2 %, and no placement at a third.

Outcomes: T1 holds (the four placements leave excesses in the ratio 0 : 1 : 2 : 3) / T1 fails, with
the two values. If T1 fails the excess does not step in thirds and the claim below is not made.

## The claim this run would license, and what it would not

Licensed if T1 holds: in the walk, a read placed among a frame's three axis steps leaves a matter
excess in units of one third of the full matter-antimatter excess, and the unit is one third
because a frame has three axis steps.
Not licensed by this run: that electric charge is this number. That is the frame's wager, stated
beside the result; what it owes is a reason each kind of particle has its placement, and the
hypercharges of one generation from that rule.
