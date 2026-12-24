# MASS-PERIOD-1 stake: the patterns that return, the ones that jump, and the ones a read leaves alone

Frozen 2026-12-02 after one adversarial review (a Sonnet reader; its checks were run at other lattice
sizes, 8, 12, 15 and 16 modes per axis, not this one; findings folded in). Written before any number
below is computed by machine at the staked size. Campaign 102.

## The question

If a pattern comes back to itself after `N` frames, its whole history is its first `N` frames and
a counter. If it comes back moved by `d` cells, the counter also moves it: it jumps. If a read
leaves it as it found it, it stays what it is while being read. This run lists, on the kernel's
lattice, the plane waves that return, the families that jump together, and which of them a read
leaves alone. It is about returning patterns. A rest mass is the special case that does not
travel: group velocity zero and a phase per frame that is not zero.

## The setting

The kernel's lattice is 64 half-cells per axis: 262,144 plane waves, and because the frame
`F = A B C B A` (`SPEC_S1.md` §1) has period `2 pi` in each `k_a`, 32,768 distinct `F(k)`, `k_a = 2 pi
m_a / 32`, `m_a = 0..31` (the corners `0` and `pi` included; KERNEL-READ-1's half-offset modes are a
different set). `F(k) = s - i v.sigma`, `s = cos omega = cos k_1 cos k_2 cos k_3`, `omega` in `[0, pi]`. Beat P
is `F(3,1,2) F(2,3,1) F(1,2,3)`. For `v != 0` a mode has two stationary states, Bloch vector along `+v`
(phase `exp(-i omega)` per frame) and `-v` (`exp(+i omega)`).
- **Returns after `N`:** `N omega` is a multiple of `2 pi`; `N` the least such.
- **Jumps by `d` every `N`** (the `+v` state): `N omega = k.d` modulo `2 pi`, `d` a vector of whole cells.
- **Has a state a read along `n` leaves alone** (the read of KERNEL-READ-1, which keeps the Bloch
  part along `n`): `v` parallel to `n`; when `v = 0` every state is stationary and the two along `+-n`
  are left alone. This is a statement about one plane wave or about waves with the same sign
  along `n`; a mix of the two signs is dephased by the read.
- **At rest:** the group velocity `(sin k_a cos k_b cos k_c) / sin omega` vanishes on all three axes,
  with `sin omega != 0`.

## Paper results (before the run)

Every entry of `F` is a trigonometric polynomial of whole frequency in the `k_a` (the two `A`s and the
two `B`s pair their half-angles), so `2 cos omega` lies in the real part of the field of 32nd roots of
unity, for the frame and for P alike. If `omega / 2 pi` is a fraction with denominator `N`, the real
field of the `N`th roots lies inside that one, which holds only for `N` dividing 32 and for `N = 3, 6`
(where `cos omega = -1/2, +1/2`). So **the only periods, of the frame and of P, are 1, 2, 4, 8, 16, 32, 3
and 6.** Periods 3 and 6 exist: `k = (pi/4, pi/4, 0)` has `cos omega = 1/2`.
On axis `a` with the other two momenta each `0` or `pi`: `F = +-exp(-i k_a sigma_a)`, `v` along `e_a`,
period `32 / gcd(m_a, 32)` when the sign is `+`. With the sign `+` these waves jump one cell along
`e_a` every frame (`N = 1`).
At rest needs two of the three `cos k_a` to vanish: then `omega = pi/2` whatever the third momentum,
period 4.

## The instrument (`engine/crates/holon-closure/examples/mass_period1.rs`)

For each mode: `omega = atan2(|v|, s)`; the least `N <= 128` with `|exp(i N omega) - 1| < 1e-10`, and again
with `1e-13`: the two passes must agree mode for mode. Parallel to a read axis (`e_1`, `e_2`, `e_3`,
`(1,1,1)/sqrt 3`): `|v x n| < 1e-12`, with the smallest `|v x n|` above the threshold printed; `|v| < 1e-12` is
counted apart. At rest: every group-velocity component below `1e-12` in size and `sin omega > 1e-6`.
Jumps: for `N = 1..6` and every `d` with `|d_a| <= N` and `gcd(N, d_1, d_2, d_3) = 1`, the number of modes with
`v != 0` whose `+v` state has `|exp(i (N omega - k.d)) - 1| < 1e-10`; the twelve largest families are
printed.

## Staked

- **M1.** Every period found, for the frame and for P, is in `{1, 2, 4, 8, 16, 32, 3, 6}`.
- **M2.** The frame has modes of period 3 and of period 6. Reported: the count at each period.
- **M3.** The frame's axis modes (the other two momenta each `0` or `pi`) have `v` parallel to `e_a`
  and period `32 / gcd(m_a, 32)` or twice it where the sign is `-` (never more than 32).
- **M4.** Every mode at rest has period 4, for the frame.
- **J1.** For the frame, the family `(N = 1, d = e_a)` contains the 32 modes on axis `a` with the other
  momenta `0`, for each `a`.
- **Reported, with my expectation:** the modes with a read-stable state, by period, for each read
  axis (I expect the axis modes of M3 and little else for the axis reads; I do not know the
  diagonal read or P); the twelve largest jump families (I expect the `N = 1` axis families to be
  small and do not know whether any family is large).
- **Plant (i), frame, 30 half-cells per axis** (`k = 2 pi m / 15`): periods 5 and 15 appear.
- **Plant (ii), frame, 24 half-cells** (`k = 2 pi m / 12`): period 12 appears and 16 does not.
- **Plant (iii).** A mode with `v != 0` counted parallel, with `v` turned by `1e-6` about a
  perpendicular axis, is not counted.
- **Branches.** B1: a plant, M3 or the two-pass agreement fails: instrument fault. B3: the plants
  hold and M1, M2 or M4 fails: the paper results are wrong, with what was found. B2: all hold: the
  tables are the answer.

## What it decides, and what it does not

Which patterns of the bare walk can be carried as a word and a counter, which of those jump, and
which stay themselves under a read. A returning mode's phase is `2 pi / N` per frame, in frame units.
Nothing here reaches a real particle's period (about `1.5e23` frames for the electron) or says why
a particle has the period it has, and nothing traps a wave: these are free patterns.
