# HAND-9 amendment 2, as ruled by the research lead: the survey on `f = 9`, G-Z0 removed, the balls' interiors left to the balls, the stencil's step

2026-12-18. Committed alone, before any integral of the carrier on `f = 9`. It records the survey that
`HAND9_STAKE.md` section 3 ("The survey, before any carrier integral"; "The node balls") requires and the research
lead's rulings on it. It amends the stake (frozen at `a8826ed8`) and amendment 1 (`a823b253`) in section 4 below and
nowhere else. Referee: `holon_unify::hand6` with `Form::K9`, through
`engine/crates/holon-kernel-ref/examples/hand9_survey.rs` at 11dc70b8; records in `conformance/unify/hand9_runs/`:
`SURVEY_K9.txt` (`lam = 1`, the record's start), `SURVEY_K9_ownball.txt` (beside), `SURVEY_K9_lam0082.txt`,
`SURVEY_F0_check.txt`, all at 11dc70b8, and `PZ0_PRECHECK_K9.txt` (8b9cd521).

## 1. Seen when this was written

The stake and amendment 1; G-K0 green on the WebAssembly forks; G-K2 green under amendment 1 (`gk2_amend1.txt`);
G-K3, G-K4, G-K5 green with their plants convicted; G-K1 green at 200 pairs with P-K1a and P-K1b convicted
(`hand9_runs/gk1_200/`, be5dc357); three surveys, below. No integral of the carrier, no value of the point, of `S` or
of the electron's integrand on `f = 9, 10, 11` has been taken.

**Three surveys were seen, and the search changed between them.**
- **The first** (`SURVEY_K9.txt` at dcdd55f3) searched the half-gap's minima over the whole zone with HAND-6's
  procedure and then dropped the minima in a ball's core: `g_f = 0.03849`; strips through the minima `0.05301`, the
  family `0.02703`, the ridge points `0.02488`; `delta = 0.02488`; `N = 736, 704, 672`; the ridge clause on all 20
  points read false (least half-gap `0.0365`).
- **The second** (9bec479f, with dd0bba5d printing the ridge clause on all 20 points) searched the exterior itself,
  the cores' points left out and every step into a core refused: 74 minima, 67 on the cores' spheres; the strips
  through them reach the balled nodes' own complex zeros, `delta = 0.00299`, `N = 5920, 5888, 5856`, `2.07e11`
  exterior points at `N`; the ridge clause RED on all 20 points; G-Z0's `0.05` NOT READ.
- **The third** (11dc70b8) applies the rulings below: each strip's complex zero is placed by its real part, and a zero
  in a ball's core is the ball's. `delta = 0.02888`, `N = 640, 608, 576`.

**Disclosure.** The research lead made rulings 1 and 2 with the first two surveys seen, knowing which way each moves
the grid (`N = 5920` against about `350`). The lead's first ruling set `delta = 0.05301`, the strip through the minima
off the cores' spheres alone; the third survey showed the rule gives `0.02888`, and the lead ruled that the rule
stands with no further change (section 3). No integral on `f = 9` had been taken at any ruling.

**The referee's check on F0** (no node balled): `g = 0.11104`, `delta = 0.06864`, `N = 288, 256, 224`, G-Z3's
forecast `1.98e-6, 2.35e-7, 2.77e-8`, the denominator bound `4.5574`: HAND-8 amendment 2's numbers.

## 2. The node balls

`R_n = min(0.25, half the distance to the nearest other node, |n|_T - 0.9)`; `g_n` the least half-gap in `r_n < R_n`
by descent from the node; `v_max` the largest singular value of the node's velocity matrix (`node_velocity`);
`r_0 = g_n / (32 v_max)`. A node is balled when `g_n < 0.1`: **27 of the 35 nodes off the origin.**

| orbit | nodes | `R_n` | `g_n` | `v_max` | balled |
|---|---|---|---|---|---|
| `(pi/3) e_a` | 6 | `0.14720` | `0.0943` to `0.1391` | `1` | 2 (nodes 1, 3) |
| `(2 pi/3) e_a` | 6 | `0.25` | `0.0717` to `0.2214` | `1` | 2 (nodes 6, 8) |
| `(pi/2)^3` | 8 | `0.25` | `2.799e-3` to `5.878e-2` | `1/3` | 8 |
| `theta eps` | 4 | `0.25` | `1.731e-2` to `3.659e-2` | `0.68447` | 4 |
| `(pi - theta) eps` | 4 | `0.25` | `3.160e-3` to `1.946e-2` | `0.54304` | 4 |
| `pi e_a` | 3 | `0.25` | `7.564e-2` to `8.413e-2` | `1` | 3 |
| `(pi, pi, 0)` | 3 | `0.25` | `9.585e-3` to `9.845e-3` | `1/3` | 3 |
| `(pi, pi, pi)` | 1 | `0.25` | `3.603e-5` | `1/3` | 1 |

At `(pi, pi, pi)`, `r_0 = 3.378e-6` and the ball takes 17 shells (33 step-halved). The 27 balls take `17,805,312`
points under the rule and `91,029,504` under the step-halved rule. G-Z8 (i)'s ball bounds `1 / (2 sin(0.99 g_n))` run
`5.24` to `1.40e4` (`SURVEY_K9.txt`, one line a ball).

## 3. The exterior (`SURVEY_K9.txt`, 11dc70b8)

- **The minima.** The `60^3` grid with the cores' points left out, each grid minimum polished with every step into a
  core refused: 74 minima, 67 on a core's sphere, least `0.03850` (the `theta eps` node 26); the spheres sampled
  `48 x 96` give `0.03849`; the 7 off the spheres are at least `0.16811`. **`g_f = 0.03849`.**
- **The strips, a balled node's own zero left to its ball.** Through the minima `0.03822` (193 zeros in a core left
  out, 3 not converged); the `3 x 48^2` family `0.02888` (174 left out, 353 not converged; 1 % `0.0432`, median
  `0.4767`); through the 18 ridge points outside the cores `0.04789`. **`delta = 0.02888`**, the family's line whose
  zero lies at `(-0.2500, 0.1875, 0.1875) pi`, `r_n / R_n = 0.647` from node 26: in that ball, outside its core.
- **Why `0.05301` is not the rule's value.** `0.05301` is the strip through the 7 minima off the spheres alone. The
  rule leaves out only the zeros in a ball's core; the family's and the minima's other zeros count. Beside, deciding
  nothing (`SURVEY_K9_ownball.txt`): with a zero anywhere in a ball counted as the ball's, the family gives `0.02987`
  at `(0.1042, -0.3131, 0.1042) pi`, `r_n / R_n = 2.300` from node 23, outside every ball; the grid is `N = 640` there
  too.
- **The grid** by the stake's rule, `N' = 32 ceil(17.5 / (32 delta))`, `N = N' + 32`, `N'' = N - 64`:
  **`N = 640, N' = 608, N'' = 576`**, `2.62e8` exterior points at `N`; G-Z3's forecast `9.66e-8` at `N`, `2.37e-7`
  at `N'`, `5.82e-7` at `N''`.
- **G-Z8 (i), the exterior:** `r_c = 0.1`, bar `0.99 g_f = 0.03810`, denominator bound `13.1249`.
- **The ridges, the 18 of HAND-1's 20 points outside the cores** (the 2 in a core are the ball's): least half-gap
  `0.1064`, the half-gap minus the bound at least `1.199e-2`, smallest bound `0.0773`, ridge strip `0.04789`.
- **`max |d_j m|`** (central differences at `1e-5`): the `128^3` grid `2.17229`; the 40 largest polished by a
  pattern search to **`2.18200`** at `(0.0091, -0.7324, 0.0954) pi`; the largest `|grad d_j m|` sampled `12.0998`;
  over the continuum, the grid's value plus `(sqrt 3 / 2)` of the spacing times twice that, **`3.2010`**. F0, the same
  code: polished `1.73205`, bound `1.9584`.
- **The origin's gap law.** At `|k| = 0.1` the half-gap over 4,000 directions is `0.29983` to `0.30793`; the least
  over directions is within `4.12e-3` of `3 |k|` out to `|k| = 0.27`, every direction within `9.703e-2` (F0:
  `1.42e-3` and `5.369e-3`). Owed: the window re-derived with this form's quadratic form (`HAND9_STAKE.md` section 3,
  the survey); this survey prints the numbers.

## 4. The amendment, as ruled

1. **G-Z0 is removed.** The research lead dropped its bar `g_f >= 0.05` as underived (it is bare in HAND-6's draft,
   8d81ba9c, and the integral takes `g_f` through G-Z8 (i)), and P-Z0's G-Z0 clause goes with it. What G-Z0 kept is
   the ridge clause, and with the balls' interiors left to the balls no plant convicts it: P-Z0b, the ridge clause
   read at `lam = 0.082`, reads green on `f = 9` (`SURVEY_K9_lam0082.txt`: 18 points, the half-gap minus the bound
   `4.940e-5`, ridge strip `0.02095 >= delta 0.00450`, half-gap `0.0589 >= g_f 0.01344`). A gate no plant convicts
   is no gate (M-CONTROL-CANNOT-FAIL), so G-Z0 and P-Z0b go.
2. **HAND-5's matrix gates G-W0, G-W3, G-W8 and G-W9** move to G-Z8, each at its own bar and with its own HAND-5
   plant, read before G-Z8's own clauses.
3. **The survey's reproduction** (the referee's `g_f` and `delta` against this record within `1e-4`) is printed
   beside, deciding nothing. It has no plant, so it is no gate.
4. **A node left in the exterior by mistake** is guarded by G-Z8 (i) with **P-Z0** restated: at `lam = 1` with the
   ball at `(pi, pi, pi)` removed, the exterior's G-Z8 (i) must fail; the plant fails if that gate stays green, a
   smallest half-gap at or above `0.99 x 0.03849 = 0.03811`. Pre-checked on `f = 9` (`PZ0_PRECHECK_K9.txt`,
   the exterior grid's points within `R_35 = 0.25` of the node and every step's points): the smallest half-gap is
   `9.109e-3`, `8.619e-3`, `8.178e-3` at `N = 576, 608, 640` against `0.03811`. RED at each grid: the
   plant convicts.
5. **The exterior's checks leave the balls' interiors to the balls.** The strips leave out a zero whose real place
   lies in a ball's core (`r_n < R_n / 2`), and the ridge points in a core are the ball's. The partition gives those
   neighbourhoods to the balls, which have their own rule and gates (G-Z8 (i) and (ii) per ball, G-Z1's spheres,
   P-BALL). Everything else counts. So `delta = 0.02888` and `N = 640, 608, 576`.
6. **The stencil's step.** HAND-6's `1e-3` stands: it is the place of `phi1`'s series branch, `|z| < 1e-3`
   (`SPEC_HAND5.md`), and no stencil may straddle it (`SPEC_HAND8_MASS_AMEND2.md`, "Seen"); `|z| <= 0.5 max |d_j m|
   h_max`. On `f = 9` at `h_max = 2^-10`, the polished maximum gives `0.5 x 2.18200 x 2^-10 = 1.065e-3`, above
   `1e-3`. The instrument changes: on `f = 9, 10, 11`, **`h_max = 2^-11`**, in the exterior
   (`h = min(|k|_T / 64, 2^-11)`) and in the balls (`h = min(r_n / 64, g_n / 64, 2^-11)`). Then
   `0.5 x 2.18200 x 2^-11 = 5.327e-4` and `0.5 x 3.2010 x 2^-11 = 7.815e-4`, margins **`1.88`** against the polished
   maximum and **`1.28`** against the continuum bound. The step-halved line halves it as before. `f = 0, 3, 5` keep
   `2^-10` (F0's polished `1.73205` gives `8.457e-4`, its bound `9.563e-4`). The driver's change is
   `SPEC_HAND6_DRIVE_AMEND5.md`, committed alone before its code.
7. **The `17.5`** in `N'` and **the balls' `0.1`** stand as they are, flagged as underived; no change.

misfits: M-BAR-FROM-THE-READ, M-STALE-INSTRUMENT, M-CHEAPER-THAN-ITS-PRICE, M-CONTROL-CANNOT-FAIL, M-PLANT-OBS,
M-PLANT-SECTOR

- M-BAR-FROM-THE-READ: no value of the read exists. The rulings were made with the surveys seen and the grid's
  direction known; section 1 discloses it. G-Z0's bar is dropped, none is set, and the `1e-3` stands.
- M-STALE-INSTRUMENT: the survey program changed three times after a record was written (9bec479f, dd0bba5d,
  11dc70b8); each record names its commit.
- M-CHEAPER-THAN-ITS-PRICE: the grid's count, `2.62e8` exterior points at `N = 640` and `1.78e7` in the balls, follows
  from `delta` before the read.
- M-CONTROL-CANNOT-FAIL: G-Z0 and the reproduction go because no plant convicts them; P-Z0 is pre-checked RED on the
  gate it keeps.
- M-PLANT-OBS, M-PLANT-SECTOR: P-Z0 stays nonzero in the sector it acts on, the exterior's grid about
  `(pi, pi, pi)`; HAND-5's plants move with their gates.

witness: `CIRISHolon.WilsonRead.gap_iff` (every node but the origin is gapped: the `g_n` of section 2),
`CIRISHolon.MirrorCarrier.node_carrier` (the node's cone, its velocity matrix)
