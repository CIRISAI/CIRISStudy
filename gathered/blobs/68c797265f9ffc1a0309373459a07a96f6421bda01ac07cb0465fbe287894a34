# KERNEL-READ-2 stake: the thirds on the walk's own axes

Frozen 2026-12-02 after one adversarial review (a Sonnet reader; its checks were run off this stake's parameter point, at 8 modes per axis and other angles and phases; its findings are folded in). Written before any number below is computed at the staked point. Campaign 98.

## What KERNEL-READ-1 left

A read on the walk's spinor does not commute with a sub-step even at zeroth order, and a walk whose
travel is the same in every frame has no offset effect. The two-sector excess lives elsewhere: the
read acts on FLAVOUR, which the spatial sub-steps do not turn, and the travel changes through the
history. This run puts that on the three-axis walk's modes.

## The claim (a symmetry argument, written before the run)

Let every momentum mode carry a flavour Bloch vector `f`. Let the sub-step along axis `a` advance
the flavour phase by an amount that depends on that axis's momentum only, `delta_t g(k_a)`, and let
the read damp flavour coherence across a fixed flavour axis `n`. Per beat both are of order `1/T`,
so a read moved inside the beat changes the result at first order only: `D(j)` is the sum over the
sub-steps before the read of the mean of `g(k_a) W(k)`, `W` the mode's later response. If the beat
is `S_1 S_2 S_3` with the same `g` on each axis, `W` depends on `k` only through the symmetric total
phase, and the mode set is symmetric under permuting the axes, so the three means are equal and
the placements fall at thirds, for any `g`. With unequal weights `W` is no longer symmetric and the
shares are not the plain shares of the mean phase.

## The instrument (`engine/crates/holon-closure/examples/kernel_read2.rs`)

Modes `k_a = 2 pi (m_a + 1/2) / 16`, `m_a = 0..15`: 4,096 modes. Sub-step `a` of frame `t` rotates `f`
about the flavour axis `z` by `w_a delta_t g(c_a k_a)`, with `g(x) = 1 - cos x`, `delta_t = (Phi / T)
(1 + t / T)`, `Phi = 6` unless said. A read of width `h_t = (2 / T)(1.5 - t / T)` keeps the part of `f` along
`n = (sin 60deg, 0, cos 60deg)` and multiplies the rest by `exp(-h_t)`. Start `f = n` in every mode;
observable `P`, the mean of `f . n` after `T` frames. `T = 128, 256, 512`; `D(j) = P(j) - P(0)` for the
read after `j` sub-steps, the same 4,096 modes for every `j`; the reading is `T x D`, Richardson
`2 f(512) - f(256)`, with the pair `2 f(256) - f(128)` printed beside it as the convergence check;
the fraction is `D(j) / D(last)`.
- **Beat C:** axes 1, 2, 3 with `w = 1`, `c = 1`.
- **Beat K (the kernel's order and sizes):** axes 1, 2, 3, 2, 1 with `c = 1, 1, 2, 1, 1`, `w = 1`.
- **Beat K0:** the same five sub-steps with `g` replaced by the constant `c_a` (phase by step size)
  and `Phi = 2` (its beat advances six units of `g` where beat C's mean is three).

## Staked

- **C1.** Beat C: the fractions at `j = 1, 2` are `1/3` and `2/3` within 1 %, read at the first of
  `Phi = 6, 5, 4` where `|T x D(3)| > 0.05` (`T x D(3)` crosses zero as `Phi` varies, and near a
  crossing the fraction is a ratio of remainders; all three are printed). The later Richardson pair
  is no farther from the thirds than the earlier one.
- **K0.** Beat K0: the fractions at `j = 1, 2, 3, 4` are `1/6, 2/6, 4/6, 5/6` within 1 %, and the
  later pair is closer than the earlier.
- **K (reported).** Beat K's four fractions, with my expectation: not thirds, and `j = 2, 3` differ.
- **Plant (i).** Beat C with `w_3 = 2`: the fractions are off `1/3` and `2/3` by more than 5 %, and
  the `j = 2` fraction is twice the `j = 1` fraction within 1 % (axes 1 and 2 still enter alike).
- **Plant (ii).** Beat C with `delta_t` and `h_t` held at their `t = 0` values: `|T x D(3)| < 1e-9`.
- **Branches.** B1: plant (ii) fails, or plant (i) reads thirds or loses its 1:2: instrument fault.
  B2: C1, K0 and both plants as staked: on a beat symmetric in the three axes a read's placement
  falls at thirds. B3: C1 fails with the plants passing, with the values. B4: C1 and the plants
  pass and K0 fails: the remainder has not converged at these `T`, and K0 is rerun at larger `T`.

## What it decides, and what it does not

B2 shows the placement rule on beat C, and gives the kernel tier its contract: flavour is carried
per mode beside the spinor, each axis sub-step advances its phase, the read acts on flavour, and a
sector's word schedules the read among the sub-steps. The kernel's own beat (sizes 1, 1, 2, 1, 1)
gives the measured fractions of beat K, which no argument here predicts, and campaign 96 decides
whether the beat is made symmetric.
It does not show that nature's charges are these fractions. C1 is forced by the symmetry stated
above; the run checks the argument and the instrument, and measures beat K, which the argument does
not give.
