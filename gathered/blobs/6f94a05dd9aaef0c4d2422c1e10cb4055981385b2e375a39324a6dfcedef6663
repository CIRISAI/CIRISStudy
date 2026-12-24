# HELD-CHARGE-1 amendment 1 (2026-12-04, before any staked run)

Committed alone, before the instrument's code and before any number is read at lattice 16 or 32. Found by the code's own
gate run at lattice 8, which is off the staked point.

**What is wrong in the frozen stake.** COR-3 says two things: `C_k(S) = sum_i w_i F_k(p_i)` for the comb of total weight one,
and `N1_k(S) = sum_i F_k(p_i)` for the comb whose every tooth has unit width. The first holds. The second does not: the
factor `J` depends on the total read weight through the accumulated damping, so a comb of total weight `r > 1` is not `r`
copies of a weight-one read. At lattice 8 the weight-one comb equals the weighted mean to 0.006 of the bar on all 108
patterns; the unit-width comb misses the plain sum by up to 1.86.

**The amendment.**
1. COR-3 is restated for `C` only: `C_k(S) = sum_i w_i F_k(p_i)`, total weight one. Gate G-THM gates this, as coded.
2. `N1_k(S)` is the MEASURED unit-width comb response. It is no longer a corollary and it is not gated. Part B still prints
   the exact plain sum `sum_i F_k(p_i)` under the name `S1_k(S)`.
3. A new read, MS-5 (Part C): the ratio `N1_k(S) / S1_k(S)` for every multi-place pattern, at the stake's `T` ladder.
   Branches: N1-TOTAL (the ratio depends on the pattern only through its number of places `r` and `Phi_k`, to the HC
   tolerance of section 7), N1-PLACES (it depends on which places are held), N1-UNLISTED (opens a new stake).
4. Nothing else changes. No tolerance moves. No prediction is dropped: the additivity that the stake tests is the weight-one
   form, which is the one the lead ruled is "the charge of a pattern".
