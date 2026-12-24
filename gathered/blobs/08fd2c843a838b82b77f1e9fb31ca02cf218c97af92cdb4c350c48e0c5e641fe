# PARTNER-READ-1 stake: the mass the read gives the walk's partner through its loop

**FROZEN 2026-12-14, committed alone.** Reviewed once by a fresh agent (`partner_read1_prefreeze/REVIEW.md`, verdict
REDRAFT, model opus); the redraft below is the one pass of fixes ("What the review changed", at the end). The draft as
reviewed is `dac8e16b`. No code for this stake exists. **Not run: it needs a kernel tier that does not exist
(section "Kernel tier").**

witness: `CIRISHolon.PartnerTrace.partner_degenerate` (`lean/CIRISHolon/PartnerTrace.lean`): at tree level the
walk's partner on the four-band carrier has its word's beat, `K_W = 2 cos omega cos K_b = 2 cos Phi`, at every mode
and every strength of the read, so the read splits nothing there. This stake reads the case the theorem leaves open:
the partner's mass at one loop, where the read enters the loop through the word's line. Spine also
`CompoundKeep.no_closing` (the carrier's mass `K_b`, zero at the origin alone) and LORENTZ2's T2 (`LORENTZ2_STAKE.md`
section 4: at `(z, p) = (1, 0)` loop and contact cancel pointwise on the free walk). Campaigns 88 and 136.

misfits: M-LOOP-BLIND, M-PLANT-OBS, M-PLANT-SECTOR. M-LOOP-BLIND: "loop" is the one-loop self-energy of the scalar
partner, a sum over the zone; no holonomy is read, and the loop's value is the observable, reported with its
resolution ladder. M-PLANT-OBS and M-PLANT-SECTOR: each plant is nonzero in the sector its gate reads: P-CONTACT in
the scalar's pole at `lambda = 0` (the contact's cancellation), P-READ in the carrier's mass on the internal line,
P-BIT in the referee's raw bits.

## The object

- The partner: LORENTZ2's selectron of the electron, the scalar with frame `K = 2 cos omega(k)` (the free split walk),
  normalised by LORENTZ2's identity; by `partner_degenerate` the same scalar is the partner of the carrier's word.
- The vertex: LORENTZ2's after-frame Yukawa vertex `sqrt 2 e (phi* lambda^T eps psi + h.c.)`, the first-order term of
  the on-site step `exp(-i H_Y)`, with its contact `-(1/2) H_Y^2`; photino `W(l) = U(l/2)^2` with `Z(l) = cos(w/2)`.
- The read: the loop's electron line is the four-band carrier `W(k) = E(k) diag(U(k), U(k)^dagger) E(k)`,
  `E = mix(K_b / 2)`, `K_b = 1 - prod_s (1 - lambda p_s(k))` (`COMPOUND_KEEP_NOTE.md`, "The regime"), the compounded
  form once a beat.
- The observable: the scalar's one-loop pole shift at the origin, `delta(lambda) = Sigma_phi^loop(1, 0) +
  Sigma_phi^contact(1, 0)`, per `e^2`, in cell units (phase per frame squared), integrated over the zone. `delta` is
  the partner's mass squared at one loop in cell units; the word's own is `K_b(0) = 0` at the origin.

## Kernel tier

No certified tier computes this. LORENTZ2's instrument (`holon-unify/src/lorentz2.rs`) is the electron's self-energy
on the free walk (photino and selectron inside); LANDSCAPE (`engine/kernel/kernel_landscape.wasm`) computes the
four-band gap in closed form; the HAND-1 lanes kernel computes the hand's integrand. What must be built, a new tier
forked from the latest certified lanes kernel onto pages of its own: (1) the scalar's self-energy integrand at
`(z, p) = (1, 0)` with the electron line on the four-band carrier at strength `lambda` and the photino line of
LORENTZ2, the after-frame vertices and the contact; (2) adaptive Gauss-Legendre quadrature over the zone, LORENTZ2's
rule, at four tolerances `1e-4, 2e-5, 5e-6, 1e-6` per `e^2`; (3) a Rust referee extending `lorentz2.rs` with the same
integrand, bit for bit on raw f64 dumps; (4) the read at `lambda = 0` and `lambda = 1`. CPU only.

## Gates (each with its plant)

| gate | reads | plant |
|---|---|---|
| G-NODE | at `lambda = 0` the scalar's `(1/2) tr(Sigma^loop + Sigma^contact)(1, 0; l)` is zero pointwise within `1e-13 max(1, 1/sin omega)` at 1000 random `l`, `|l| > 0.05` (LORENTZ2's T2 bar), and integrated within the finest tolerance | P-CONTACT: the contact dropped (nonzero pointwise, as LORENTZ2's P6) |
| G-CARRIER | the carrier's `K_b` on the internal line reproduces `COMPOUND_KEEP_CHECK.txt`'s smallest node half-gap at `lambda = 0.9457`, `0.7346`, and at `lambda = 1`, `0.7589`, within `1e-4` | P-READ: `K_b` replaced by `lambda G / 3` (HAND-5's first order; the node half-gap moves) |
| G-BIT | kernel and referee bit-equal on raw f64 hex dumps of the integrand at every quadrature node of the coarsest tolerance | P-BIT: one ulp flipped in the referee's `K_b` |
| G-CONV | the four tolerances' integrated `delta(1)` change monotonically and the last step is under `1e-6` | P-CONV: depth capped at 4 |

## Line D, exactly one branch

The bar `b` is three times the change of `delta(1)` between the two finest tolerances (derived from the quadrature,
no hand value), and at least `1e-6`.

| branch | `delta(1)` | what it states |
|---|---|---|
| D-ZERO | `abs(delta(1)) <= b` | the read gives the partner no mass at one loop; with `partner_degenerate`, none at tree level or one loop |
| D-UP | `delta(1) > b` | the read gives the partner a mass squared `delta(1) e^2` in cell units above its word's |
| D-DOWN | `delta(1) < -b` | the read pushes the partner's mass squared below its word's by `abs(delta(1)) e^2` |

Printed beside: `delta(0.9457)` and `delta(0.6)`; the loop and contact parts apart.

## From cell units to GeV (a ruling asked before the read)

A mass squared `delta e^2` in cell units is `delta e^2 E_cell^2` with `E_cell = E_Planck / 1.110 = 1.0999e19` GeV
(`ClosedGroup.lean`, the cell). Ruling asked of the research lead, one sentence: *the partner's mass at one loop is
`sqrt(delta(1) e^2) E_cell` with `e^2 = 4 pi / 127.951` at the cell.* It is set beside HALF-1's band (`833` to `1017`
GeV) and `796.62` GeV. Without the ruling the read is reported in cell units.

## Forecast (arithmetic, counts zero)

D-UP, with `delta(1)` of order `10^-2` per `e^2`: the read's `K_b` is of order one at the zone's scale and breaks the
pairing that T2 rests on. Under the ruling that is a partner near `10^17` to `10^18` GeV, sixteen orders above HALF-1's
band.

## What the review changed

1(a), 1(b): the tree-level identity is landed as a derivation (`PartnerTrace.lean`: `spinTrace_carrier`,
`partner_frame`, `partner_degenerate`, zero errors, plant refused), and the read moves to the one-loop pole shift the
review named, which algebra does not fix. 2: the carrier is the compounded once-a-beat form, named; the partner is
LORENTZ2's scalar, defined by rule. 3: the observable is a pole shift at the origin, a mass squared, not a dispersion
ratio; the bar is derived from the quadrature. 4: G-CARRIER cites the recorded node values at recorded strengths;
P-BIT reads hex dumps. 5: the tier is named as not existing, with what must be built. 6: the ruling maps a cell-unit
mass to GeV through the cell, not through the top.
