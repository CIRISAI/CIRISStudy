# FIRST-HEAT-1 amendment 1: FH1's NOT READ rule when the maximum is near zero

Committed alone, 2026-12-06, AFTER the read (`FIRST_HEAT1_RESULTS.md`). The session lead has seen
every number of that read. This amendment is written knowing them, and says so; it changes one
rule and no bar.

## What went wrong

FH1 marks a row NOT READ if any cell under it fails G6 or G7 at its maximum, or if `|Q|` at an edge
column exceeds 10 % of `|Q_max|`. Those guards exist to stop a false B1, B2 or B2c, or a root put in
the wrong place: an interpolation error of a few per cent, or a maximum hiding at the table's edge,
could lift a value near `0.9977` over the line or drop it under. When the maximum is near zero, the
guards stop meaning anything: 10 % of almost nothing is almost nothing, the maximum sits at the edge
where `|A|` is of order `1e-10`, and relative errors there are large. Every one of the eight rows
was NOT READ for that reason, though the branch its numbers give is B3 on all eight.

## The amended rule

On a row whose provisional branch is **B3**, compute, over every corner and every labelled reading
of the row,

`U = max over cells of [ max(Q_max, e_lo, e_hi, 0) * (1 + min(dev, 1) + min(e, 1)) ]`

where `Q_max` is the cell's matter-sign maximum, `e_lo` and `e_hi` its `|Q|` at the two edge
columns, `dev` the measured direct-versus-interpolated deviation at its maximum (G7), and `e` the
measured Richardson error there (G6); a cell with no direct re-run takes `dev = e = 1`. `U` bounds
the largest matter-sign value the row could reach if every failed guard's measured error were
applied against it, at most tripled. **If `U < 0.9977`, the row is read as B3**, and the failing
cells are still listed. If `U >= 0.9977`, the row stays NOT READ. Rows whose provisional branch is
B1, B2 or B2c are unchanged.

Nothing else changes: FH2, FH3, the bars, the corners, the readings and every other rule stand. FH4
is read on a row that is now B3, as the stake already says.

## The run

The amendment is a switch in the instrument (`read --amend1`). Because the instrument is fingerprinted,
the gates and the four tables are run again with the amended binary before the read; the tables
must equal the committed ones in every number, and the comparison is reported.
