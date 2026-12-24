# BEAT-CYCLE-1 stake: a local beat with an exact threefold symmetry

Frozen 2026-12-02 after one adversarial review (a Sonnet reader; findings folded in). The reader checked the corner linearisation and the plants numerically, and also ran a replica of R1 at the staked point: R1 is therefore a check and not a blind stake. The node searches of P and S were not run by anyone before this freeze. Campaign 96.

## The question

KERNEL-READ-2 needs a beat that treats the three axes alike. GENERATIONS1 has one, the Cayley step,
with 8 nodes in orbits `1 + 3 + 3 + 1`; it is not local (it divides by a matrix that reaches every
cell). The kernel's frame `F(a,b,c) = S_a(1) S_b(1) S_c(2) S_b(1) S_a(1)` is local and has no
threefold symmetry. This run prices the local beats built from it by cycling the axes.

## The candidates

In momentum space `F(a,b,c) = A_a B_b C_c B_b A_a`, `A_a = exp(-i k_a sigma_a / 2)`,
`C_c = exp(-i k_c sigma_c)` (`SPEC_S1.md` §1, `k` per cell). Frames are applied right to left.
- **P, the cycled beat:** three frames, `F(3,1,2) F(2,3,1) F(1,2,3)`. Cycling the axes maps it to
  itself moved on by one frame: an exact screw symmetry.
- **S, the six-order beat:** the six orders in the sequence `123, 231, 312, 321, 213, 132`.
- **Plants:** the Cayley step `(1 - i h.sigma/2)/(1 + i h.sigma/2)`, `h = (sin k_1, sin k_2, sin k_3)`;
  and the kernel's single frame `F(1,2,3)`.

## Paper results (derived before the run)

Write `e_a = cos K_a = +-1` at a corner `K` of the zone. At a corner every `C` is `+-1` and every `A`
is `1` or `-i sigma_a`, so `F(a,b,c)(K + p) = eta (1 - i H)`, `eta = e_1 e_2 e_3`,
`H = p_a sigma_a + e_a p_b sigma_b + e_a e_b p_c sigma_c`: handedness `e_b`, speed one cell per frame
along every axis (GENERATIONS1). `eta` is central, so for a product of frames the `H` add.
- **P:** `H = d_1 p_1 sigma_1 + d_2 p_2 sigma_2 + d_3 p_3 sigma_3` with `d_1 = 1 + e_3 + e_2 e_3`,
  `d_2 = 1 + e_1 + e_3 e_1`, `d_3 = 1 + e_2 + e_1 e_2`, per three frames.

  | corner | `d` | handedness | speeds along the axes, cells per frame | gap |
  |---|---|---|---|---|
  | `(0,0,0)` | `(3,3,3)` | `+` | `1, 1, 1` | 0 |
  | `(pi,0,0)` and its two cycles | `(3,-1,1)` cycled | `-` | `1, 1/3, 1/3` | pi |
  | `(pi,pi,0)` and its two cycles | `(1,-1,1)` cycled | `-` | `1/3, 1/3, 1/3` | 0 |
  | `(pi,pi,pi)` | `(1,1,1)` | `+` | `1/3, 1/3, 1/3` | pi |

  The corners sum to handedness `-2` in each gap. A beat is a map from the zone to the unit
  quaternions; when every node is simple the handedness in each gap sums to the map's degree, and
  the degree of a product is the sum of the degrees. Each frame has degree 0 (its corners sum to
  zero in each gap, gate G2), so P has degree 0 and **P has nodes off the corners, carrying `+2`
  in each gap.** (`v = s H` at a node, so `sign(s det dv/dk)` is the sign of `det H`'s matrix.)
- **S:** `d_1 = 2 + e_2 + e_3 + 2 e_2 e_3` and its cycles: `(6,6,6)` at `(0,0,0)`, `(6,0,0)` at
  `(pi,0,0)`, `(0,0,2)` at `(pi,pi,0)`, `(2,2,2)` at `(pi,pi,pi)`. **The six mixed corners are not
  simple nodes** (two of their three speeds vanish).

## The instrument (`engine/crates/holon-closure/examples/beat_cycle1.rs`)

A beat is `U(k) = s - i v.sigma`. Nodes are the zeros of `v`: Newton's method with a central-difference
Jacobian (`1e-6`) from the `24^3` starts `k_a = 2 pi (m_a + 0.37) / 24` and from the 8 corners, kept
when `|v| < 1e-11`, merged within `1e-4` modulo `2 pi`. A second search from the `30^3` starts
`k_a = 2 pi (m_a + 0.11) / 30`, without the corners, must return the same set of nodes. At a node: the gap (`s = +1` is 0, `-1` is pi),
`J = dv/dk`, handedness `sign(s det J)`, speeds the singular values of `J` over the number of frames; a
node with smallest singular value below `1e-6` is listed as not simple.

## Staked

- **G1 (plant, Cayley).** Exactly 8 nodes, the corners, all in gap 0, handedness `e_1 e_2 e_3`, every
  speed `1` within `1e-6`.
- **G2 (plant, the kernel's frame in all six orders).** `F(a,b,c)`: exactly 8 nodes, the corners,
  handedness `e_b`, every speed `1`, handedness summing to zero in each gap. Found by the second
  search as well, which does not start at the corners.
- **G3 (the screw).** At 1,000 fixed pseudo-random `k`, `s_P(k_3, k_1, k_2) = s_P(k)` within `1e-12`;
  the control `F(2,3,1) F(1,2,3) F(1,2,3)` must fail the same test by more than `1e-3`. P's node set
  is carried to itself by the cycle with gap and handedness kept.
- **G4 (two searches).** For P and for S the two searches return the same nodes.
- **P1.** The 8 corners of P are nodes with the handedness, gaps and speeds of the table, within `1e-6`.
- **P2.** P has nodes off the corners; if all of P's nodes are simple their handedness sums to zero
  in each gap. Reported: their number, where
  they are, their orbits under the cycle, their speeds.
- **S1.** S's corners `(0,0,0)` and `(pi,pi,pi)` are simple with speeds `1` and `1/3`; its six mixed
  corners are listed as not simple.
- **R1 (the read).** With flavour as in KERNEL-READ-2 (phase `delta_t g(c k_a)` per sub-step, `g = 1 -
  cos`, `c` the sub-step's size, `Phi = 2`, `T = 128, 256, 512` beats of P), a read placed at P's two
  frame boundaries leaves `1/3` and `2/3` of a read after the whole beat, within 1 %. `Phi = 1.2, 4, 6`
  are printed beside it (the remainder grows with `Phi`). The thirds follow because each frame
  carries the same phase weight once the modes are summed.
- **Branches.** B1: G1, G2, G3 or G4 fails, or P's nodes are all simple and their sum is not zero
  in each gap: instrument fault. B3: the gates hold and P1 fails: the paper results are wrong,
  with the values. B4: the gates and P1 hold and P has a node that is not simple or not isolated:
  P is not a walk of simple Weyl nodes. B2: the gates and P1 hold and every node of P is simple: P
  is a local beat with an exact threefold symmetry and a node table that is not `1 + 3 + 3 + 1`;
  the run reports the table.

## What it decides, and what it does not

Whether a local beat built by cycling the kernel's frame can carry the sixteen's colour triple as
cleanly as the Cayley step does. The paper results, with the degree argument, already say the corners alone cannot: the
triples are there with one handedness each, but the speeds differ between orbits and more nodes
exist. The run counts them. S cannot carry a clean triple at all: its mixed corners are not simple. It does not compute the limiting-speed coefficient of LORENTZ-2 on any
of these beats (campaign 79 stays open), and it does not choose the kernel's beat.
