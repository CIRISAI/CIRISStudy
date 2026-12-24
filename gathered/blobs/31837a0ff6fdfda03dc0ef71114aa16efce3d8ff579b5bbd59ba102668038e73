# FRAME-DERIVE-1 stake: the sector offset from one rule, and the record's energy as an identity

Written 2026-12-02 before any number below is computed. Committed alone. Answers campaigns 71 and
85 (the offset between sectors is put in by hand; "CPT-consistent" is asserted) and the outside
audits' point that "the written part is dark energy" identifies two quantities without an equation.

## A. The offset between sectors

**The rule.** The antimatter sector's frame is the matter sector's frame read backward: the adjoint
of each step, in the reverse order. (This is the Stueckelberg-Feynman reading of an antiparticle,
taken at the level of one frame. It is the frame's rule; the CPT theorem of local Lorentz-invariant
field theory is not invoked, and the frame does not have its hypotheses.)

**The claim.** In the two-sector walk a frame is travel `E_k` (decay of the washed population and of
the coherence, plus a source) then read `R_k` (a damping of the coherence). On the excess over
equilibrium `(A, B, X)`, with the trace inner product `<y, z> = y_A z_A + y_B z_B + 2 y_X z_X`:
1. the linear part of `E_k` is self-adjoint (it is diagonal);
2. `R_k` is self-adjoint (it is `1 + f v v^T G` with `G = diag(1, 1, 2)` up to the factor in `v`);
3. so the adjoint of the frame `R_k E_k` is `E_k R_k`: travel-then-read read backward IS
   read-then-travel, with the same read width. The offset is not a second choice.
4. Both sectors live in the same history: the sequence of frames, and the read widths `h_k`, are not
   reversed. The excess is then first order in the change of `h_k` from frame to frame, and it is
   exactly zero when `h_k` does not change. The asymmetry of time that makes matter is the
   universe's, not the rule's.

**Staked (code `engine/crates/holon-baryo/examples/frame_derive.rs`, FRAME-JOIN-1's point: `K` from
2.24 meV, `p = 0.5`, `kappa = 0.0358`, ladder 64).**
- A1. For every frame of the ladder, `max |G R - R^T G|` and `max |G E - E^T G|` are below `1e-15`
  (entries are of order 1).
- A2. For every frame, the matrix of the antimatter frame as the engine runs it (`RE`) equals the
  `G`-adjoint of the matter frame (`ER`) to `1e-15`.
- A3. At `p = 0.3` (a mix where `v` is not symmetric) A1 and A2 hold the same.
- A4. With every read width replaced by the ladder's mean width, the net per decay of `ER` against
  `RE` is exactly `0.0`.
- A5. With the read widths reversed in order (`h_k -> h_{m-1-k}`, travel untouched), the net changes
  sign: its ratio to the unreversed net is negative. (No magnitude is staked: the travel is not
  reversed, so the two are not mirror images.)
- Plant: a read that is NOT self-adjoint (the functional's coherence weight halved) must fail A1 and
  A2 by more than `1e-6`.
Outcome A: all hold (the offset follows from the rule) / any fails, with the value.

## B. The record's energy

**The claim, as algebra.** For a de Sitter horizon of radius `l` (units `c = hbar = k = 1`): entropy
`S = pi l^2 / G`, temperature `T = 1 / (2 pi l)` (Gibbons and Hawking), energy density
`rho = 3 / (8 pi G l^2)`. Then the energy inside the horizon is `rho (4 pi l^3 / 3) = l / (2 G)`, and
`T S = l / (2 G)`. So **`E = T S` exactly: the dark energy inside the final horizon is the heat of
its record.** The same algebra at today's Hubble radius `R` in a flat universe gives the total energy
inside as `T_R S_R = R / (2 G)`, and the dark-energy share of it as `(R / l)^2`, the share of the
final horizon's area that the Hubble sphere has reached.

**Staked.** B1: in `f64`, with `l = 1.026028e61` Planck lengths, `E / (T S) = 1` within `1e-12`.
B2: with `R / l = 0.8276` (`FRAME.md`), `(R / l)^2 = 0.685` to three figures.
This is an identity of general relativity with the Gibbons-Hawking temperature, known in the
literature on horizon thermodynamics (Padmanabhan; to open and credit as convergent). What it adds
to the record is an equation where there was an identification.

## What neither part shows

A: that nature uses the rule; that the excess has the observed size. B: why the record's heat
gravitates as a constant density; that follows only if `l` is fixed, which is the frame's `w = -1`.
