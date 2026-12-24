# KERNEL-READ-1 stake: a read in the three-axis walk, and where its placements fall

Written 2026-12-02 before any number below is computed. Committed alone. Referee-side only (Rust);
it decides what the kernel tier is built to. No adversarial review was run on this stake; it is a
referee experiment with plants, and the kernel stake that follows it gets one.

## The question

FRAME-THIRDS-1 and FRAME-SIXTEEN-1 found thirds in the two-sector model by dividing a frame into
three equal sub-steps. The kernel's walk (`engine/kernel/SPEC_S1.md`) has real axes: its beat is
`S_1 S_2 S_3 S_2 S_1` with sizes 1, 1, 2, 1, 1 half-cells. Where do read placements fall there, and
does a beat symmetric in the three axes put them at thirds (campaign 96)?

## The instrument

The walk in the mode picture. For a state that is the same in every cell on average, each momentum
`k` carries a two-by-two density matrix, a Bloch vector `r(k)`. A sub-step `S_a(n)` rotates `r`
about axis `a` by `n k_a` (from `exp(-i n k_a sigma_a / 2)`, `k` per cell). A read of width `h`
along a unit axis `n` keeps the part of `r` along `n` and multiplies the rest by `exp(-h)`: a
self-adjoint damping of coherence, the two-sector read's own form. Modes: `k_a = 2 pi (m_a + 1/2) /
32`, `m_a = 0..31`, 32,768 modes. Read widths over `T` frames: `h_t = (4 / T) sin^2(pi (t + 1/2) /
T)` (zero at both ends, total 2). `T = 64, 128, 256`; the reading is `T x` the difference, Richardson
on the last two.

- **Beat K (the kernel's):** `S_1(1) S_2(1) S_3(2) S_2(1) S_1(1)`, read along axis 3, start
  `r = (0, 0, 1)` in every mode, observable the mean of `r_3`. Placements `j = 0..5`: the read after
  `j` of the five sub-steps.
- **Beat C (symmetric):** `S_1(1) S_2(1) S_3(1)`, read along `(1, 1, 1)/sqrt 3`, start `r` along it,
  observable the mean of `r . n`. Placements `j = 0..3`.
`D(j) = P(j) - P(0)`; the fraction is `D(j) / D(last)`.

## Staked

- **K1.** In beat K, placements 2 and 3 give the same value to `1e-12` (the read commutes with the
  axis-3 step).
- **C1 (the thirds on real axes).** In beat C the fractions are `1/3` and `2/3`, each within 2 %,
  and `D(3)` is not zero: `|T D(3)| > 1e-6`.
  Reason written before the run: the cyclic relabelling of the axes maps the periodic sequence, the
  read axis, the start, the observable and the mode set to themselves and moves the read by one
  sub-step.
- **K2 (reported, with my expectation).** Beat K's fractions at `j = 1, 2, 4` are reported. My
  expectation: not thirds; the axis-3 step is silent, so four steps count.
- **Plants.** (i) A read that damps all of `r` alike commutes with every step: every `D(j)` is below
  `1e-12`. (ii) Beat C with the read along axis 3 (not symmetric) must NOT give thirds within 2 %.
- **Branches.** B1: K1 or plant (i) fails: instrument fault. B2: C1 holds and plant (ii) convicts:
  thirds come from a beat and a read symmetric in the three axes. B3: C1 fails: the thirds do not
  sit on the real axes in this model, with the values.

## What it decides

B2: the kernel's read tier is built on a beat symmetric in the axes, with the read along the
diagonal, and campaign 96's other two readings (the node grouping, the limiting speed) are staked
on the same beat. B3: the charge reading has no kernel carrier yet and the tier is not built on it.
