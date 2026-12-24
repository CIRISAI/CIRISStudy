# MOVING-READ-1: points the instrument's author could not settle from the frozen text, for the research lead's ruling

Written 2026-12-06 by the instrument's author while building the instrument.

- **The stake:** `conformance/omega/MOVING_READ1_STAKE.md` (frozen at b0dbf878).
- **The instrument:** `engine/crates/holon-closure/src/moving_read.rs` and `src/bin/moving_read1.rs`. The driver is a bin, not
  an example, so that the crate's dev-dependencies are not built.
- **What each point gives:** the stake text, the reading implemented, the alternative, what changes between them, and a
  recommendation. **The research lead rules.**
- **Status of the run:** the run records report every number under the implemented reading. No branch that depends on a point
  below is final until that point is ruled.

## 1. Channel (a) against "the record's read"

**Stake.**
- A1: "the record's diagonal read is the dephasing ... that multiplies the transverse Bloch vector by `e^-h`".
- C1: Kraus `{P_off + (1 - 2p)^(1/2) P_on, (2p)^(1/2) P_on s_n}` with `2p = 1 - e^-h`.

**The problem.** On the plane, this channel multiplies the transverse Bloch vector by `1 - 4p = 2e^-h - 1`, not by `e^-h`. Its
first-order rate is twice the record's.

**Implemented.** C1 exactly as written. T3' and G1 follow C1, so they are consistent with it. G0's read with no place uses the
record's map (`e^-h`).

**Alternative.** `4p = 1 - e^-h`. Every first-order rate would halve, and T3' would read `(1 - e^-h) f (1 - f cos^2)/2`.

**What changes.** Only the absolute scale. Ratios, the envelope `[1 - f, 1]`, T4, the class pattern and bar X's anisotropy are
unchanged.

**Recommend:** as written (C1 is the frozen definition; the scale is already arbitrary by T5).

## 2. The floor `phi`

**Stake.** "The floor `phi` is the largest residual of G0's reproductions."

**Implemented.** The largest residual of D2's checks (`M n = n`, the trace, the determinant) over every free (mode, place) at
`L = 16` and `32`, floored at machine epsilon if the residual is smaller. The free counts are exact integers and contribute 0.

**Recommend:** as implemented.

## 3. G1 (ii): "the first-order loss per application"

**Implemented.** Computed exactly: minus `<psi| dR/d(2p)|_{p=0} (psi psi^dag) |psi>`, through the instrument's own derivative of
the channel, at the plane where the first application falls. It is compared with `f (1 - f cos^2 theta)`, with `cos theta` taken
independently from the period's quaternion.

**The rate in test (b).** The rate the stake defines (fitted over 64 to 512 beats, Richardson from `h` and `h/2`) is reported in
test (b) against the same formula. It is not held to the zero bar, because Richardson leaves an `O(h^2)` remainder.

**Recommend:** as implemented.

## 4. G2: where the plane sits for each start

**Stake.** `K' = K o shift(+-(1,1,1))`, "with the sign of `d` (identity for `d = 0`)".

**Implemented.** The plane rides the absolute front, and start `s` begins at absolute frame `s`:
`sigma_s = c + (d/3)(3s + S_p)`. The shift is searched over `{-2, 0, +2}` half-cells, and the one that commutes is reported.
`K`'s permutation direction and `V` are found on quaternions from the record's relation `P_{s-1}(rho k) = V P_s(k) V^-1`.

**Alternative.** Each start's front counted from its own beginning. Then every start has the same plane, and `K` alone commutes
(no shift).

**Recommend:** as implemented. It is the only reading under which the stake's `K'` carries a shift.

## 5. G3: the class finder's candidate set

**Stake.** G3 runs "THREE-FAMILIES-1's GA3, re-run through this instrument's class finder". THREE-FAMILIES-1's finder of arm A is
not on main (it is on an unmerged branch).

**Implemented.** A finder over a declared candidate set:
- the six register permutations for `P (x) X` and `P (x) T2`;
- the 27 momentum translations for V-C.

It returns the elements that commute up to sign, have order three up to sign, and have equal-dimension classes.

**Recommend:** accept this finder for G3. Its candidate sets are fixed above.

## 6. Line A1 needs AS2; the smallest decisive run does not run it

**Stake.** A1-ONE requires "AS1 holds in full and AS2 holds". The smallest decisive run, step 4, "decides A1-ONE" with G4 and
AS1 only. AS2 needs the arm-A finder extended to walk plus read, which is not built.

**Implemented.** AS1 only. Line A1 is reported as **"AS1 as expected; A1-ONE pending AS2"**, and no row is fired.

**Options.**
- (a) Build AS2 on THREE-FAMILIES-1's finder once it is merged.
- (b) Rule that A1 is read on AS1, with AS2 reported when it exists.

**Recommend (b):** step 4's text says AS1 decides it.

## 7. G5's metric

**Stake.** "The transverse-momentum blocks reproduce the full box to the floor"; the tilted plant "must differ from the blocks
by more than `0.1`".

**Implemented.** Kraus branch by Kraus branch (read, then one period), on every basis vector of the block, over the first three
applications. The measure is `||block - box|| / ||block||`, taken branch by branch. It is equivalent to the channels agreeing on
the block's subspace and leaving it closed.

**Recommend:** as implemented. An absolute difference of fidelities could never reach `0.1` at `h = 2/512`.

## 8. Test (b): the frozen triple on V-frame

**Stake.** The triple (axis against, rest, 3/6 with) exists only on the frame's classes, and B-RULE is read on it. The smallest
decisive run lists only V-beat.

**Implemented.** V-frame at `L = 32`, place 0, `d = +3`, only for the four classes the triple and the fourth state need (not the
5,400 moving period-4 modes). Every representative of each class is used, and B-RULE counts any representative triple within
0.5 %.

**Recommend:** as implemented.

## 9. B-NOT-G's "at no order"

**Implemented.** Both orders are read from the same Richardson pair, on V-beat at `L = 16`, places 0 and 2.

**Recommend:** as implemented. The second order at `L = 32` and the other places is "everything else".

## 10. R-c3's law

**Implemented.**
- T3' at speed 1 along `p`: the spin axis of the beat at `k = 1e-5 p`, from place `j`.
- `m^2 ~ Gamma^4`.
- Places 0 and 2, `L = 16` and `32`; harmonics up to `j = 8`.
- 2,000 points on the sphere for `m^2(p)`; 20,000 orientations.

**Points to rule.**
- Line C is read at each place. If the two places gave different branches, which governs? **Recommend:** the stricter,
  i.e. C-KILL if either place kills.
- IceCube's weightings: the segment from uniform to vertical (101 points), 400 random shapes on 32 sub-bins of `[-1, 0.04]`
  (draws raised to powers 1, 3 and 10), and each sub-bin alone. **Recommend:** as implemented.

## The session lead's rulings (2026-12-06, committed alone before any read)

Points 1 to 10 are ruled as recommended above: point 6 as option (b), and point 10's two sub-questions as recommended (the stricter branch governs when the two places differ). None of the ten changes a frozen bar, branch or plant. Each reading was fixed in the code before any number it governs was read.
