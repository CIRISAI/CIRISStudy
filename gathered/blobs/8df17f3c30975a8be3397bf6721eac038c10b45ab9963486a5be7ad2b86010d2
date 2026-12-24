# LORENTZ-1P: the single frame's one-loop electron on the zone its integrand repeats on

Frozen 2026-12-02, before any integral of this run. An adversarial reader reviewed the draft (thirteen
findings, none changing what is computed; all applied). The pointwise and off-stake gates were run
before the freeze: PG2 (`1.3e-14`; per axis `0.199, 0.179, 3e-16`; in `p` `2e-16`), PG6 (`6.4e-8`), PG7
(`1.2e-15`), and plants PP1 (`2.8e-2`), PP2 (`0.128`), PP3 (`0.37`) convicted. One diagnostic batch on shifted
zones was started earlier the same day and stopped before it printed a value (the instrument
`examples/lorentz3b.rs` at commit `302dfdca`; nothing of it is stored). Records will be
`conformance/unify/lorentz1p_runs/`.

## 0. The question

LORENTZ1 integrates the photon momentum `l` over `[-pi, pi]^3`. Its photon phase has period `2 pi`.
Its vertices do not: a half-cell hop carries `l` through `X'(alpha (p - l/2))` with `alpha = 1/2`, and a
shift of `l_j` by `2 pi` turns that argument by a quarter. Axes are numbered 0, 1, 2 as in the code; the
frame's half-cell hops are on axes 0 and 1 and its whole-cell hop on axis 2. Measured pointwise before
this stake, off the staked points: on axes 0 and 1 the frame integrand at `l` and at `l + 2 pi e_j`
differs by `0.11` to `0.30`; on axis 2 it agrees to `3e-17`; at `l + 4 pi e_j` it agrees to `3e-15` on
every axis. The frozen LORENTZ3 stake names this as the inherited mismatch
(photon on cells, fermion hops on half-cells).

An integral over a zone the integrand does not repeat on depends on where the zone is cut. LORENTZ1's
cut is the cube centred on `l = 0`. This run takes the same integrand over its true period and asks
whether the single frame's speed shift `D_1 = 0.0775832` (`kappa_f = 3.063`) moves.

## 1. Definition

Everything is LORENTZ1's (`LORENTZ1_STAKE.md`: the frame, the photon `sin^2(w/2) = S1 - S2 + S3`, Feynman
gauge, vertices, contact, filling, closing) except the zone:

`Sigma_P(z, p) = e^2 int_{[-2 pi, 2 pi]^3} d^3l/(4 pi)^3 [Sigma^loop + Sigma^c](l)`.

The photon phase has period `2 pi`, and the integrand `f` as a whole, vertices and contact included, has
period `4 pi` in every `l_j` (PG2). The integral therefore equals the integral over LORENTZ1's cube of
the mean of the integrand over its eight images,

`g(l) = (1/8) sum_{eps in {0,1}^3} f(l + 2 pi eps)`, `Sigma_P = e^2 int_{[-pi,pi]^3} d^3l/(2 pi)^3 g(l)`,

with LORENTZ1's two ball centres `l = 0` and `l = p`: every image is singular there and nowhere else in
the cube (checked pointwise, strengths differing by image). `g` has period `2 pi`. The images
`eps_2 = 0` and `1` are identical, so the eight are four counted twice. The weight is a mean: the
photon is counted once per cell. `Sigma_P` has period `2 pi` in the external `p`; the centred cut does
not. In position space the photon propagator is the whole-cell one, read at the hops' midpoints by
band-limited interpolation on the `4 pi` zone: exact at whole-cell separations, zero at half-cell
separations, a sinc weight at quarter-cell separations. The centred cut of LORENTZ1 is the same
interpolation on the `2 pi` zone, the `eps = 0` term alone.

Readout as LORENTZ1 amendment 4 and `LORENTZ3_STAKE.md` section 2 on the single frame: `z = exp(-mu)`,
`A(mu)`, `B_j(mu)` at `z_B = exp(-0.6 mu)`, `p = +-0.8 mu e_j`, `delta_f,j = A - B_j`, the four-term fit
on `mu in {0.025, 0.05, 0.1, 0.2}` accepted when the three-term fit on the three smallest agrees to
`1e-3` in the intercept. `D_1P = (1/3) sum_j delta_f,j`. Noise floor `N_x`, `N` as `LORENTZ3_STAKE.md`
section 5 (tolerances `1e-5` and `3e-6`).

## 2. Gates

- **PG1 (the code).** With the `eps = 0` image alone the new path reproduces LORENTZ1's sixteen stored
  pieces to `1e-7`.
- **PG2 (the period).** At 20 random `(l, p, z)` off the staked points: `g(l + 2 pi e_j) = g(l)` to
  `1e-12` on every axis; on axes 0 and 1 `f(l + 2 pi e_j) - f(l)` exceeds `1e-3` at one or more points;
  `g(p + 2 pi e_j) = g(p)` in the external momentum to `1e-12`.
- **PG3 (the shell).** `|(1/2) tr [Sigma_P(z,0) - Sigma_P(1,0)]|` at `mu = 0.025` is at most `0.19` of its
  size at `mu = 0.2`. The ratio of `1 - z` is `0.136`; a logarithm alone grows `A` by `1.17` over the
  range (LORENTZ1 measured `1.127`); the bar is that growth times a margin of `1.2`. A `1/mu` term of
  coefficient above `1.5e-3` fails it.
- **PG4 (the fit).** The four-term and three-term intercepts of each `delta_f,j` agree to `1e-3`.
- **PG5 (capped boxes).** Reported at every piece; a piece with more than `48` fails (twice LORENTZ1's
  largest stored count, `24`: the images share their singular points).
- **PG6 (the identity).** At an off-stake point (`z = 0.5`, `p = (0.21, -0.13, 0.34)`) the direct
  cubature of `f` over the shifted period `[-pi, 3 pi]^3` with weight `1/(4 pi)^3`, balls on the eight
  points `l in {0, 2 pi}^3`, agrees with the image form in all four half-traces to `1e-3` at tolerance
  `1e-4` each (ten times the tolerance).
- **PG7 (the gauge vector).** LORENTZ1's pointwise gauge identity (`gauge_identity_residual`, variant 2)
  holds at every image: below `1e-12` at 20 random `(l, p)` and the eight shifts.

## 3. Plants

- **PP1 seven images.** The image `eps = (1,1,1)` left out and the sum divided by seven. Convicts PG2:
  `g` is no longer periodic (difference above `1e-3` at one or more of the 20 points).
- **PP2 contact dropped from the images.** The image form without its contact term. Convicts PG6: one
  or more half-traces differ from the direct cubature by more than `1e-2`.
- **PP3 a wrong image shift.** Images at `l + pi eps` in place of `l + 2 pi eps`. Convicts PG2.

Control, not a plant: the `eps = 0` image alone is LORENTZ1 and is held by PG1; `D_1P = D_1` within `N`
is outcome Z2.

## 4. Staked outcomes: exactly one, taken in this order

- **Z1 no reading.** A gate fails or a plant is not detected.
- **Z4 consistent with zero.** `|D_1P| <= N`.
- **Z2 the cut does not matter.** `|D_1P - D_1| <= N`. `D_1` stands as banked.
- **Z3 re-priced, the electron still slower than light.** `D_1P > N` and `|D_1P - D_1| > N`. The single
  frame's QED slowing is `D_1P`; the sign of `D_1P - D_1` is reported.
- **Z5 faster.** `D_1P < -N`.

The three `delta_f,j` and their spread `(max - min)/mean` are reported against LORENTZ1's
`0.0708, 0.0896, 0.0723` and `0.243`. No value is predicted.

## 5. What it decides, and what it does not

It decides the single frame's one-loop QED electron speed shift on the zone where the integral does
not depend on a cut. Under Z3, Z4 or Z5 the numbers that rest on the centred cut are owed the same
rerun, each staked first: LORENTZ1's scan over the photon family (no zero on `[1, 2]`), its Cayley arm,
its axis-symmetrised reading and the headline `c_e - c_gamma = -9.3e-3`; the integrated gauge check W3;
LORENTZ2's partner loop (`kappa = -6.56`); and the comparator of LORENTZ-3 and LORENTZ-3B. The photon
side does not rest on the cut: the polarisation loop has no photon-momentum zone, its vertex has period
`2 pi` in the fermion momentum (`2e-16` pointwise), and theorem T1 is an algebraic identity. The Ward
identity W1 is pointwise and untouched. Arm F's finding on the beat (a `1/mu` term from the aliased
surface) does not rest on the cut: the surface lies inside any zone. This run does not decide the beat.
