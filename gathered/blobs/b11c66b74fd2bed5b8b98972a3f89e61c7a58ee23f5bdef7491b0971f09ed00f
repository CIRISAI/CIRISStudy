# FRAME-DERIVE-1 results: the sector offset from one rule, and the record's energy as an identity

Stake `FRAME_DERIVE1_STAKE.md` (59867b41), committed alone before the code. Code
`engine/crates/holon-baryo/examples/frame_derive.rs`; output `FRAME_DERIVE1_RUN.txt`. Run 2026-12-02.

## A. The offset between sectors is not a second choice

**One rule gives it: the antimatter frame is the matter frame read backward (each step's adjoint,
in reverse order). In the walk both steps are their own adjoints, so the adjoint of
travel-then-read is read-then-travel, to the last bit.**

| | staked | read |
|---|---|---|
| tie | these matrices reproduce the engine's walk | `6.5e-14` (p = 0.5), `7.9e-14` (p = 0.3) |
| A1 | read and travel self-adjoint, below `1e-15` | `0` and `0` (p = 0.5); `1.1e-19` and `0` (p = 0.3) |
| A2, A3 | the engine's antimatter frame equals the adjoint of the matter frame | `0` (p = 0.5); `1.1e-19` (p = 0.3) |
| A4 | read widths all equal: net exactly 0 | `0.0` |
| A5 | read widths in reverse order: the net changes sign | `-4.390388e-9` against `+3.602721e-5` |
| plant | a read that is not self-adjoint is convicted | off by `1.093e-3` at p = 0.3 |

Outcome A: all hold. The inner product is the trace one, `<y, z> = y_A z_A + y_B z_B + 2 y_X z_X`.
The proof is three lines: travel is diagonal; the read is `1 + 2 f w w^T G` with
`w = (s/2, -s/2, c)`, which is `G`-symmetric; the adjoint of a product is the product of the
adjoints in reverse.

What makes matter is then the history, not the rule: both sectors run the same sequence of frames,
and the excess is the first-order effect of the read width changing from one frame to the next. It
is exactly zero in a history that does not change (A4), and it changes sign when the read widths
run the other way (A5; the size there is `1.2e-4` of the forward one, because the travel was not
reversed with them).

This answers campaigns 71 and 85 in the walk. The rule is the frame's: it is the
Stueckelberg-Feynman reading of an antiparticle taken at the level of one frame. The CPT theorem of
local Lorentz-invariant field theory is not invoked.

## B. The record's energy

**`E = T S` exactly. The dark energy inside the final horizon equals the horizon's temperature times
its entropy.** With `S = pi l^2 / G`, `T = 1/(2 pi l)` and `rho = 3/(8 pi G l^2)`:
`rho (4 pi l^3/3) = l/(2G) = T S`. B1: at `l = 1.026028e61`, `E/(TS) - 1 = 2.2e-16`. At today's
Hubble radius `R` in a flat universe the same algebra gives the total energy inside as `R/(2G)`, and
the dark-energy share as `(R/l)^2`; B2: `0.8276^2 = 0.6849`.

So "the written part is dark energy" is an equation: the share of the final horizon's area that the
Hubble sphere has reached is the dark-energy share of the energy inside it. This is an identity of
general relativity with the Gibbons-Hawking temperature, and horizon thermodynamics has it
(Padmanabhan, to open): a convergent finding.

## What is still owed

A: the same adjoint statement for the kernel's three-axis walk once it has a read (campaign 82), and
the size of the excess. B: why the record's heat gravitates as a constant density, which is the
frame's `w = -1` and is tested by the dark-energy surveys.
