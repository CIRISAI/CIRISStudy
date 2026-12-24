# The HAND-6 driver, amendment 5: the step's cap `2^-11` on HAND-9's kept forms

2026-12-18. Committed alone, before the code it governs is committed. Amends `SPEC_HAND6_DRIVE.md` section 1 ("The
step"), as amendments 1 to 4 left it, for HAND-9 amendment 2 (`conformance/unify/HAND9_AMEND2.md`, 995854d7,
section 4 item 6).

## What has been seen

HAND-9 amendment 2 and its survey (`conformance/unify/hand9_runs/SURVEY_K9.txt`, 11dc70b8). On `f = 9`,
`max |d_j m|` polished is `2.18200` and its continuum bound `3.2010`; at the cap `2^-10` the series-side stencil bound
`0.5 max |d_j m| h_max` is `1.065e-3`, above `phi1`'s branch at `|z| = 1e-3` (`SPEC_HAND5.md`). No line of the driver
at `f = 9, 10, 11` has been run; G-ZT at those forms (amendment 4) has not been run.

## The amendment

- With `--form f`, `f >= 9`, the step's cap is `2^-11` (`0.00048828125`): `h = r / 64.0` if that is below `2^-11`,
  else `2^-11`. With `--hscale 0.5` (G-Z3's step-halved line) `h = h * 0.5` after that, as before; the plant
  `--plant-hball` (P-Z2a) is unchanged, `h = r / 2.0`.
- The twin (`hand6_drive_ref`) takes the same cap at the same words, so G-ZT compares the two on it.
- `0.5 x 2.18200 x 2^-11 = 5.327e-4` and `0.5 x 3.2010 x 2^-11 = 7.815e-4`, below `1e-3` by `1.88` and `1.28`: every
  stencil point of the exterior's read stays on `phi1`'s series side.
- The node balls' step, `h = min(r_n / 64, g_n / 64, 2^-11)`, belongs to the node-ball specification, committed alone
  before its code; this amendment does not carry it.

Nothing else changes: the words `0, 3, 5, 259, 261` keep the cap `2^-10` and every byte of their lines.
