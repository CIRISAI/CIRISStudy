# BARRINGTON-1 stake: is the commutator of two frames an AND gate?

Written 2026-12-04 and committed alone before the code. Reviewed once by a fresh agent, whose
numerical checks were at a half-turn angle of 0.37 and one random momentum off the grid; the
fixes were applied in one pass and this text is the frozen one. Asked by the research lead: reading
and travelling do not commute; does that bear on P and NP?

## The question, in one piece

Barrington (1989) proved that a program which only multiplies elements of one fixed group
computes every formula of logarithmic depth (the class NC1) when the group is finite and not
solvable. Over a solvable group such programs stay within ACC0 (Barrington and Therien, 1988),
which is modular counting. The step that does the work is a commutator: if one sub-program returns `a`
when `f` is true and another returns `b` when `g` is true, and each returns the identity
otherwise, then `a b a^-1 b^-1` is returned exactly when both are true. For this to repeat at
every level, the commutator must again be a conjugate of `a`. In a solvable group that is
impossible.

So the stake is whether the walk's own frames close that loop.

## What is computed

The frame is `engine/crates/holon-closure/src/walk3.rs`, `frame_matrix`: `U(k) = A B C B A` with
`A = exp(-i k1 s1 / 2)`, `B = exp(-i k2 s2 / 2)`, `C = exp(-i k3 s3)`, a 2 by 2 unitary of
determinant 1. The `n`-grid is the modes `k = 2 pi (m1, m2, m3) / n`, each `m` from `0` to `n - 1`.
The record's lattice is the 32-grid (32,768 modes). `U(-k)` is the inverse of `U(k)`.

All arithmetic is exact: entries are in `Z[zeta]`, `zeta = exp(2 pi i / 64)`, over a power of two,
with checked integers. After each product the common power of two is divided out, so a matrix
has one written form and equality is equality of that form. Programs are evaluated in the
sub-ring `Z[zeta^4]`, into which their frames are carried exactly; a frame that is not in it
fails P2. No floating point enters a staked read.

A **triple** on a grid is three of its frames `(a, x, y)` with `c = a b a^-1 b^-1`,
`b = x a x^-1`, such that `c = y a y^-1` exactly and `c` is neither `1` nor `-1`. Products are written left to
right and `x^-1` is the frame at `-k`.

A **program** is a list of instructions. An instruction is either one frame of the grid, or a
pair of frames of the grid and the index of one input bit, which picks between them. Its value
on an input is the matrix product of the frames picked, written left to right with the first
instruction leftmost. The inverse of a program is the list reversed with every frame inverted; a
pair is inverted frame by frame and keeps its bit.

**What a program assumes.** Something outside the thing sets which mode's frame is applied at
each step, and for some steps sets it from an input bit. The walk left alone at one mode applies
powers of one frame, and those commute. The stake is about the frames as a set of moves, and not
about the walk left alone.

The formulas are the complete binary trees of NAND gates of depth `d` over `2^d` distinct inputs.
The program for depth `d` is built by the rule below and has `N(d) = 6 * 4^d - 5` instructions
(`1, 19, 91, 379, 1531, 6139` for `d = 0` to `5`).

- Leaf `i`: one instruction, `c` if bit `i` is 1 and `1` (the frame at `k = 0`) if not. Bit `i`
  of an input `w` is `(w >> i) & 1`. Leaves are numbered left to right from 0, and the formula is
  evaluated with the same numbering.
- AND of `P` and `Q`: the four blocks `[y^-1 P y] [x y^-1 Q y x^-1] [y^-1 P^-1 y]
  [x y^-1 Q^-1 y x^-1]`, in that order. This adds 12 fixed frames.
- NOT of `P`: `a P c^-1 a^-1`. This adds 3 fixed frames. It needs `a c a^-1 = c^-1`.

Every fixed frame is one frame of the 32-grid: `1` at `(0,0,0)`, `a` at `(8,0,0)`, `a^-1` at
`(24,0,0)`, `x` at `(0,0,2)`, `x^-1` at `(0,0,30)`, `y` at `(0,4,0)`, `y^-1` at `(0,28,0)`, and by
the prediction below `c` at `(0,0,24)` and `c^-1` at `(0,0,8)`. The run finds `c` and `c^-1` among
the grid's frames by search and prints where.

## The prediction, and how it was reached

By hand, and not run: on the 32-grid take `a = U` at `m = (8, 0, 0)`, `x = U` at `m = (0, 0, 2)`,
`y = U` at `m = (0, 4, 0)`. Then `a = -i s1`, `b = -i (s1 + s2) / sqrt 2`, and
`c = (a b)^2 = i s3 = y a y^-1`. Also `c^2 = -1` and `a c a^-1 = -c = c^-1`, which NOT uses. In
words: two half-turns about axes 45 degrees apart commute up
to a half-turn about the third axis, and the walk holds the eighth-turn that carries one axis to
the other.

The same algebra gives a triple on the 16-grid, at `(4,0,0)`, `(0,0,1)`, `(0,2,0)`, so the
16-grid is expected to carry one. Whether the 8-grid does is not known.

## Gates

- **G1.** Every exact frame `M` built satisfies `M M^dagger = 1` exactly.
- **G2.** At every mode of the 32-grid the exact frame, converted to `f64`, equals `frame_matrix`
  to `1e-12` in every entry.
- **G3.** No checked integer operation overflows anywhere in the run.

## Stakes

- **P1 (the loop closes).** `(a, x, y)` above is a triple on the 32-grid, and `a c a^-1 = c^-1`.
- **P2 (the programs).** For `d = 1` to `4`, on every one of the `2^(2^d)` inputs, the program's
  value is exactly `c` where the formula is true and exactly `1` where it is false. For `d = 5`
  the same on the all-zero input, the all-one input and, in addition, `2^16` inputs drawn from
  the standard SplitMix64 (increment `0x9E3779B97F4A7C15`) with `0x4241525231` as its initial
  state: its first `2^16` outputs, the low 32 bits of each.
- **P3 (the control).** The group generated by the 64 frames of the 4-grid is finite, its order
  divides 48, its derived series ends at the trivial group, and an exhaustive search over its
  frames finds no triple. All of this is forced: every 4-grid frame is in the binary octahedral
  group, which is solvable, and a solvable group holds no triple (`a` would lie in every term of
  the derived series). So P3 checks the instrument. Its content is that coarse frames cannot
  close the loop.

Reported, not staked: the order and derived series of the 4-grid group; an exhaustive triple
search on the 8-grid and the 16-grid, with the count of pairs `(a, b)` that close and the first triple found.

## Plant

`x` replaced by `U` at `m = (0, 0, 4)`, the quarter-turn. P1 must fail (the commutator is then
`-1`), and the depth-1 program built from the planted `x` must fail P2: on some
input it returns something other than `c` where the formula is true or `1` where it is false.

## Outcomes

Tested in the order B, C, D, E, F; the first that applies is the outcome, and A is what is left.

- **A.** G1 to G3 hold, P1 to P3 hold, the plant fails P1 and P2: the commutator of two frames is
  an AND gate, and frames of the walk's grid run the complete NAND tree of depth `d` on distinct
  inputs in `6 * 4^d - 5` frames on one two-component thing: checked on every input to depth 4
  and on a sample at depth 5.
- **B.** A gate fails: the instrument is at fault; nothing is read.
- **C.** The gates hold and P1 fails: the hand algebra is wrong; the computed `c` is printed.
- **D.** The gates and P1 hold and P2 fails: the first failing depth and input are printed.
- **E.** The gates, P1 and P2 hold and P3 fails: the instrument is at fault on the control; the
  order, the series and any triple found are printed, and nothing is banked.
- **F.** The plant passes P1 or P2: the instrument cannot see the fault it was built for; nothing
  is banked.

## What outcome A would and would not say

It would say that one two-component thing, moved by frames of the walk chosen from outside,
computes every formula of logarithmic depth, by the standard reduction from such formulas to
trees of NAND gates. That is NC1, which sits inside P. A
product of 2 by 2 matrices is itself computed in polynomial time, so these programs never leave
P. Non-commutation is what lifts them from modular counting to all of NC1, and it does not reach NP.

It would be a convergent finding. Barrington, "Bounded-width polynomial-size branching programs
recognize exactly those languages in NC1" (1989), is the theorem. Ablayev, Moore and Pollett,
"Quantum and stochastic branching programs of bounded width" (2002, arXiv quant-ph/0201139),
showed that polynomial-length programs on a single qubit recognise every NC1 language exactly.
What is ours to check is that the walk's own frames on its own grid do it, with half-turns and
an eighth-turn in place of a group that is not solvable and finite. Nothing in it is special to
the walk beyond holding the triple: any set of such moves that holds one does the same.
