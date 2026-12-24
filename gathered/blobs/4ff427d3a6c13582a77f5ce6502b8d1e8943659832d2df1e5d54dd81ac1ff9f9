# OFFSET-1 stake: the palindrome with an offset

Written 2026-12-04 and committed alone before the code. Reviewed once by a fresh agent, whose
numerical checks were at 200 random momenta off the grid with random offsets, and at three
directions and step sizes that are not the staked ones; the fixes were applied in one pass and
this text is the frozen one. The review corrected the side of the conjugation in P3 and the
derivation of P5's bar. Asked by the research lead after the
prior-art read of the same day (`PRIOR_ART.md`, "the walk's neighbours"): the frame is a
palindrome; what does a slight offset do to it?

## The question, in one piece

The frame is `U(k) = A B C B A` (`engine/crates/holon-closure/src/walk3.rs`, `frame_matrix`):
`A = exp(-i k1 s1 / 2)`, `B = exp(-i k2 s2 / 2)`, `C = exp(-i k3 s3)`. Each direction's travel is
split into two equal halves around the middle step. An offset makes the halves unequal.

- **Inner offset `d`.** `U_d(k) = A B1 C B2 A` with `B1 = exp(-i (1/2 + d) k2 s2)` and
  `B2 = exp(-i (1/2 - d) k2 s2)`. `d = 0` is the frame.
- **Outer offset `e`.** `U^e(k) = A1 B C B A2` with `A1 = exp(-i (1/2 + e) k1 s1)` and
  `A2 = exp(-i (1/2 - e) k1 s1)`. `e = 0` is the frame.
- **The one-pass walk.** `W(k) = exp(-i k1 s1) exp(-i k2 s2) exp(-i k3 s3)`, the walk of Mlodinow
  and Brun (arXiv:1802.03910) and of D'Ariano and Perinotti in two components.

Write `c_j = cos k_j`, `s_j = sin k_j`, and `cos w = (1/2) tr U`.

## The prediction, and how it was reached

By hand, and not run:

`(1/2) tr U_d(k) = c1 c2 c3 - s1 s3 sin(2 d k2)`.

At `d = 0` this is the frame's `c1 c2 c3`. At `d = 1/2` it is `c1 c2 c3 - s1 s2 s3`, the one-pass
walk's, and `U_{1/2} = A^-1 W A`. At `d = -1/2` it is the reverse-order walk's, `c1 c2 c3 + s1 s2 s3`. The added term is odd in `d` and odd in each momentum, so
turning `d` to `-d` is the same as mirroring one direction. For small `k` it gives
`w = |k| + 2 d k1 k2 k3 / |k|` to leading order: a handed term, odd under the mirror of any one
direction, in proportion to `d`. At `d = 0` it is absent, and the frame's first unevenness is the
even term `- |k|^3 S / 6`, `S = n1^2 n2^2 + n1^2 n3^2 + n2^2 n3^2`, `n = k / |k|`.

The outer offset changes nothing that can be read from the frame alone:
`U^e = V U V^-1` with `V = exp(-i e k1 s1)`.

## What is computed

Exact arithmetic (`holon_closure::frames_exact`): entries in `Z[zeta]` over a power of two,
`zeta = exp(i pi / 128)`, checked integers, each matrix in lowest terms. The grid is the record's
32-grid, `k = 2 pi m / 32`, all 32,768 modes. The offsets are eighths, so every angle is a whole
multiple of `pi / 128`, and `i = zeta^64`.

Floating point (`f64`) is used only for the readings marked so below.

## Gates

- **G1.** Every exact matrix built is unitary exactly.
- **G2.** At `d = 0` and at `e = 0` the offset frame equals the frame of `frames_exact::frame`
  exactly, at every mode.
- **G3.** The frame's return census on the 32-grid equals MASS-PERIOD-1's: the smallest `p` from 1
  to 128 with `U^p = 1` exactly is `1, 2, 3, 4, 6, 8, 16, 32` for `4, 4, 48, 5768, 48, 48, 96, 192`
  modes, and no such `p` exists for the other 26,560. `p` counts `U^p = 1`, not `U^p = -1`.

## Stakes

- **P1 (the formula).** For `d` in `{1/8, 1/4, 3/8, 1/2, -1/4}`, at every mode,
  `(1/2) tr U_d = c1 c2 c3 - s1 s3 sin(2 d k2)` exactly.
- **P2 (the outer offset is a change of where the frame starts).** For `e` in `{1/8, 1/4, 1/2}`, at
  every mode, `U^e = V U V^-1` exactly, with `V = exp(-i e k1 s1)`.
- **P3 (the far end is the one-pass walk).** At every mode `U_{1/2} = A^-1 W A` exactly.
- **P4 (the offset's sign is a mirror).** For `d` in `{1/8, 1/4}`, at every mode,
  `tr U_{-d}(k1, k2, k3) = tr U_d(-k1, k2, k3)` exactly.
- **P5 (the unevenness, `f64`).** At `k = t (0.6, 0.48, 0.64)` (a unit vector) with `t = 0.01`, and
  for `d` in `{0.05, 0.2, 0.5}`, the reading `(w - t) t / (k1 k2 k3)` equals `2 d` to within
  `0.01`. The bar is derived: the staked reading equals `2 d - t (S / (6 P) + 2 d^2 P)
  + O(t^2)`, with `P = k1 k2 k3 / t^3 = 0.184` and `S = 0.325`; the correction is first order in
  `t`, `0.0029` at `d = 0` and at most `0.0039` at `d = 0.5` for `t = 0.01`, and the `O(t^2)`
  remainder is of order `1e-5`. At `d = 0` the reading's size is below `0.01`.

Reported, not staked:

- The return census of `U_{1/2}` on the 32-grid, by the rule of G3, beside the frame's.
- For `d` in `{0, 0.05, 0.2, 0.5}` (`f64`, central difference of step `1e-6`, on the 32-grid's
  modes with `sin w > 1e-3`): the largest speed along each direction and the largest `|v|`.
- The beat with offset frames: `F_d(a,b,c) = R_a(k_a/2) R_b((1/2 + d) k_b) R_c(k_c)
  R_b((1/2 - d) k_b) R_a(k_a/2)`, the `+d` factor on the left; the beat is
  `F_d(3,1,2) F_d(2,3,1) F_d(1,2,3)` (`walk3::beat_p_s`'s order), one `d` for all three, outer
  offset zero. The reading of P5 with `w` the beat's phase over three, for the same `d`. This is a
  reading with no prediction attached.
- What a lattice needs to carry an offset: the frame's steps are half-cells, so at `d = 1/2` the middle
  direction moves a whole cell and then none, and no finer lattice is needed; `d = j / 2^n` with
  `j` odd needs a lattice `2^(n-1)` times finer than the frame's half-cell lattice. This is arithmetic and is stated, not run.

## Plant

Two, both at `d = 1/4`. The formula of P1 with the sign of its second term turned, and the
builder with `B1` and `B2` exchanged. Under each, P1's comparison must fail at every mode where
`s1 s3 sin(k2 / 2)` is not zero, and the count of failing modes must equal the count of such
modes.

## Outcomes

Tested in the order B, E, C, D; the first that applies is the outcome, and A is what is left.

- **A.** G1 to G3 hold, P1 to P5 hold, both plants are convicted: at the staked offsets an inner
  offset `d` adds exactly `- s1 s3 sin(2 d k2)` to the frame's clock, a handed term of size `2 d`
  at leading order; an outer offset at the staked `e` adds nothing; and the one-pass walk is the
  frame at `d = 1/2`, up to conjugation by `A`.
- **B.** A gate fails: the instrument is at fault; nothing is read.
- **C.** The gates hold and one of P1 to P4 fails: the hand algebra is wrong in the place printed.
- **D.** The gates and P1 to P4 hold and P5 fails: the exact formula holds and its small-`k`
  reading is wrong as printed.
- **E.** A plant passes: the instrument cannot see the fault it was built for; nothing is banked.

## What outcome A would and would not say

It would say that the palindrome is the one member of a family, indexed by `d`, that treats the
two hands alike; that the one-pass walk `exp(-i k1 s1) exp(-i k2 s2) exp(-i k3 s3)` is the member
at `d = 1/2`, up to conjugation by `A`, and its reverse-order twin the member at `d = -1/2`; and
that the leading unevenness of `w` in the family is `2 d k1 k2 k3 / |k|`, which is `2 d` times a
fixed handed shape and absent at `d = 0`. Whether the walks of the literature are that one-pass
walk is the prior-art reading of `PRIOR_ART.md` and is not tested here.

It would not say that nature has an offset, or what sets one. Step 5 of the straight line (the
excess of matter over antimatter is proportional to how fast the read changes) and step 10 (the
turn) are not tested here.
