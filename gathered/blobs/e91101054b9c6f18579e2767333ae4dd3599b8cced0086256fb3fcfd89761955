# CARRY-WALL-1: `8 pi` at the record's own cutoff, and the strong coupling it predicts

**FROZEN 2026-12-14 by the lead, after one adversarial review (the revision is `58d642af`).** The draft as reviewed is `1657d893`. The review is
`carry_wall1_prefreeze/REVIEW.md` (B 3, M 6, S 5, N 4), and every finding is answered item by item in
`carry_wall1_prefreeze/REVIEW_RESPONSE.md`. No code for this stake exists, and the engine has not been run with the
condition it stakes. Campaign 136, the gauge-couplings row. Records will be `conformance/unify/carry_wall1_runs/`.

## Seen when this was written

All on the record, in `CARRY_CONTENT_NOTE.md` (`592cfe93`), or the review's hand arithmetic, which is checked here
(arith). None of it comes from a run with this stake's condition.

- **The note's finding:** no three-family content of the record's pieces is one-loop finite. The carry is not a
  four-dimensional identity with those pieces.
- **TRIPLET-C1's run** (`TRIPLET_C1_RUN.txt`, strong coupling measured at the engine's `0.1179`, `units.rs` line 37):
  - The C1 roots of the representatives: median `x_C1 = 1.2765`, `1/alpha_C1 = 26.774`; lowest `T_SUSY` `1.7553`,
    `27.027`; shortest lifetime `3.5128`, `28.162`.
  - 3,649 of 3,851 survivors are C1-rooted. 202 are refused "no tower: `M_HC > M_G`".
  - C2b at the median: `0.1133` at `x = 10`, `0.1087` at `x = 100`.
  - The median's `e+ pi0` lifetimes with matter on the SO(10) wall: `1.932e34` years (sharp rule) and `2.985e34`
    years (zeta rule).
- **The floor formula** (the review, at one loop, checked here). Each level is a threshold with
  `Db = [-15.2, -12, -8]` (odd) or `[1.2, -2, -6]` (even). Write `O(x)` for the sum over odd `k < x` of `ln(x/k)`,
  `E(x)` for the same over even `k`, and `S_sharp = O - E`.
  - With the 1-2 crossing put at `M_s = x M_c`,
    `1/alpha (M_s) = F + (1/2 pi) [ (80/7) O(x) + (18/7) E(x) ]`.
  - `F` is the survivor's floor, the plain 1-2 crossing with no tower.
  - `alpha_s` does not enter at one loop. The bracket is strictly increasing in `x`, with slope `1.819` per unit of
    `ln x` on the first level.
  - The strong coupling then follows from `1/alpha_s (M_Z) = 1/alpha_s,C1 + (12/7)(1/2 pi)[S_sharp(x) - S_sharp(x_C1)]`.
    Against C2b this gives `0.1137` and `0.1098`, beside the record's `0.1133` and `0.1087`; the difference is the
    two-loop terms.
- **The floors at the representatives,** backed out of their C1 roots by the formula (arith):

  | representative | tower part | `F` | `F - 8 pi` | `alpha_s` at the floor |
  |---|---|---|---|---|
  | median | `0.444` | `26.330` (record `26.34`) | `1.197` | `0.1188` |
  | lowest `T_SUSY` | `1.023` | `26.004` | `0.871` | `0.1201` |
  | shortest lifetime | `2.803` | `25.359` | `0.226` | `0.1212` |

  The narrowest margin is `0.226`. The floor falls as `S_sharp (x_C1)` rises, and by these three it crosses `8 pi` near
  `S ~ 0.95`.
- **A survivor has a wall root exactly when its `F` lies below `8 pi`**, at one loop. The root lies below its own
  `x_C1`, and the strong coupling there is above `0.1179`.
- **The other identification,** `g_5^2 M_s = 1/2`, gives `1/alpha_4 = 4 pi^2 x`, at least `39.48`. The crossing is
  `F + 1.819 ln x` on the first level and grows about `1.11 x` for large `x`, so it lies below `4 pi^2 x` at every `x`:
  no root anywhere (arith).
- **The scheme:** HALF-1 reads the half in MS-bar as `25.2654` (SU(5)) or `25.3449` (SO(10)). The shortest-lifetime
  floor is `0.014` above the latter.

## 0. The spine and the record, read first (each with only what it proves)

- `CIRISHolon.ForceWholeJoin.chain_first_order` with holonomics (ruled 2026-12-13): `g^2 = 1/2`, `1/alpha = 8 pi`,
  for the act on one multiplet.
- `CIRISHolon.ForceWholeCarry.b_zero`: no running where the whole holds on one multiplet across an interval. Above
  `M_s` the record has no field theory, so its hypothesis is not met there. "No running above `M_s`" is this stake's
  identification, not a consequence of the theorem.
- TRIPLET-C1: the solve, the tower by the sharp rule, the representatives.

This stake tests none of these. It reads the solve with one condition changed.

## 1. The identification, and the regime of this read

Four candidates for the coupling the whole fixes in the record's picture:
1. **The four-dimensional zero mode's coupling at `M_s`.** This is the crossing `boundary.rs` computes, bulk and
   whatever the instrument models.
2. **The bulk part alone, without brane kinetic terms.** The bulk volume factor at the median is `pi x / 2 = 2.0`,
   which does not suppress the non-universal brane terms on the Pati-Salam wall. They shift both the crossing and `D`.
   The record does not model them.
3. **The coupling at `M_c`.**
4. **The five-dimensional coupling made dimensionless at the cutoff, `g_5^2 M_s = 1/2`.** It has no root at any `x`
   ("Seen").

**The research lead's ruling (2026-12-13):** the four-dimensional crossing at `M_s` is this read's identification. It
is stated as the regime of the read, and the other identifications are printed as arithmetic. Candidates 2 and 3 are
owed with the brane terms. The sharp rule is used throughout. The zeta rule, which TRIPLET-C1 reported, is not used.

## 2. Definitions

**The solve, for one survivor** (its spectrum, `tan beta = 48.9`, PDG 2024's `alpha_em` and `sin^2 theta_W`, two loops
with Yukawa terms, DR-bar at `m_S = T_SUSY`, its species thresholds, the tower by the sharp rule). Find
`(M_c, x, alpha_s)` with:
1. the 1-2 crossing at `M_s = x M_c`;
2. `D = 0` there;
3. the crossing's `1/alpha` equal to the target `t`.

**The procedure.**
- At each `x`, conditions 1 and 2 by `alpha_s_at_fixed_x(x)` (Illinois on `alpha_s` in `[0.085, 0.140]`,
  `solve_fixed_x` for `M_c`).
- Condition 3 by bisection on `ln x`, 60 halvings, on `g(x) = 1/alpha (M_s; x) - t`, over the bracket:
  - `[X_LO, x_C1]` for a C1-rooted survivor (`X_LO = 1 + 1e-9`). At `x_C1` the value `1/alpha_C1 - t` is on the record.
  - `[X_LO, X_CAP = 3000]` for the 202.

**The floor `F`** of a survivor is `1/alpha (M_s)` at `x = X_LO`, with `alpha_s` freed. It is printed for all 3,851
survivors in `carry_wall1_runs/floors.tsv`, as its own record whatever the branches.

**The refusals on the path.** Each routes as listed; any other `Err` turns G-ERR red.

| refusal | from | routes to |
|---|---|---|
| `x = M_s/M_c must exceed 1` | `solve_fixed_x` | unreachable (`x >= X_LO`); G-ERR if it fires |
| `no crossing above the cutoff at the lowest compactification scale` | `solve_fixed_x` | WALL-REFUSED |
| `ABOVE_PLANCK` (a `None` from `solve_fixed_x`) | `alpha_s_at_fixed_x` | WALL-REFUSED |
| `D does not change sign over alpha_s in [0.085, 0.140]` | `alpha_s_at_fixed_x` | WALL-REFUSED |
| `NotFinite` (a coupling pole) | `crossing_with` | WALL-REFUSED |

**The bar for `alpha_s`.** HALF-1's precedent, MASSES-1's theory budget of `1 %`, borrowed and not derived for
`alpha_s` here. Met when `1.01 v >= c - s` and `0.99 v <= c + s`, with `c +- s = 0.1180 +- 0.0009` (PDG 2024): the
window `[0.11594, 0.12010]`, about `+-2.3` of the measurement's sigma. The C1 roots and G-C2B's strings are at the
engine's `0.1179`.

## 3. Instrument, gates and checks (a red gate means no staked read is taken)

**Kernel tier.** None, as HALF-1 (`HALF1_STAKE.md` line 120). The instrument is a new example `carry_wall1.rs` in
`holon-unify` that calls `boundary.rs` and `triplet.rs` unchanged.

**The root's tolerance, derived.**
- The inner solve stops at `1e-9` in `ln M_c`. That moves `1/alpha` by at most `(b_1 / 2 pi) 1e-9 = 1.05e-9`, with the
  MSSM's `b_1 = 33/5`; the levels' `Db` lower `b`.
- 60 halvings of a bracket of at most `ln 3000 = 8.0` leave `7e-18` in `ln x`. The slope is at most
  `(1/2 pi)(80/7 N_odd + 18/7 N_even) < 5000` per unit of `ln x` with every level below `3000`, so this term is below
  `4e-14`.
- The `alpha_s` loop stops at `abs D <= 1e-10`, which moves the crossing at two loops by `0.05` per `0.01` in
  `alpha_s`: below `1e-11`.
- The sum is below `1.1e-9`. **G-ROOT's tolerance is `1e-8`**, near ten times it.

| gate | what it reads | green when |
|---|---|---|
| G-REPLAY | the five representatives through `triplet_c1.rs`'s own path (strong coupling measured), in `triplet_c1.rs`'s row format, with a gate-only column of `1/alpha` to six places | each row equal as a string to `TRIPLET_C1_RUN.txt` lines 7 to 11 |
| G-C2B | `alpha_s_at_fixed_x` at the median, `x = 10` and `100` | `0.1133` and `0.1087`, the record's strings |
| G-EIGHT | the target | its bits are `0x403921FB54442D18`, HALF-1's G-BITS |
| G-ROOT | the control target `t = 27.0` at the median, bracket `[X_LO, X_CAP]`, whatever line WALL returns; and every wall root | the control has a root near `x = 1.445` (one loop: `ln x = (27.0 - 26.33) / 1.819 = 0.368`); at every root `abs (1/alpha (M_s) - t) <= 1e-8` and `abs D <= 1e-6` |
| G-ERR | every call | no `Err` outside section 2's table, and every printed value finite |

**The check C-MONO**, printed, gating nothing: `1/alpha (M_s)` strictly increasing in `x` on each bracket's 60 points.

## 4. Plants (each must turn its gate red, or its check, and is nonzero in the sector the plant acts on)

| plant | fault | gate | failing number |
|---|---|---|---|
| P-REPLAY | the median survivor's `T_SUSY` moved by `1 %`, `714.1` to `721.2` | G-REPLAY | the median row's `T_SUSY` column prints `721.2` against `714.1`, and its gate-only `1/alpha` differs from the record's `26.774` in the third place or beyond |
| P-C2B | `x = 9` passed for `x = 10` | G-C2B | a string other than `0.1133` (one loop: about `0.1137`) |
| P-EIGHT | the target `25.13` | G-EIGHT | the bits differ |
| P-ROOT | the bisection stopped after 4 halvings | G-ROOT | on the control, the bracket in `ln x` is `0.50` wide and the residual about `0.9` in `1/alpha` |
| P-ERR | one survivor's `m_S` set to `-1` | G-ERR | an `Err` outside the table |
| P-MONO | the control's `1/alpha (M_s)` negated at the bracket's last point | C-MONO | printed not monotone |

## 5. Staked, before the read

No value at the staked target has been computed beyond the arithmetic in "Seen".

- **Forecast for line WALL:**
  - WALL-NO-ROOT at the three representatives (floors `1.197`, `0.871`, `0.226` above `8 pi`), and at most survivors.
  - Where a survivor's floor lies below `8 pi`: WALL-HIGH, with `alpha_s` near `0.121` to `0.122`.
  - WALL-LOW is unreachable at one loop, since a root has a shorter tower than the C1 root.
  - The count of survivors with `F < 8 pi` is not forecast.
- **Line PROTON:** not forecast.

## 6. Outcomes

One line for each of the 3,851 survivors, the three representatives first. Exactly one branch fires on each line. The
count of each branch is printed, and every survivor's branch with its index.

**Line WALL** (prefix `WALL`):

| branch | condition |
|---|---|
| WALL-NOT-READ | a gate red |
| WALL-REFUSED | a refusal of section 2's table on the path |
| WALL-NO-ROOT | `g` has one sign on the bracket (for a C1-rooted survivor, exactly `F >= 8 pi`) |
| WALL-MET | a wall root, and `alpha_s` in `[0.11594, 0.12010]` |
| WALL-HIGH | a wall root, and `alpha_s > 0.12010` |
| WALL-LOW | a wall root, and `alpha_s < 0.11594` |

**Line PROTON** (each wall root):

| branch | condition |
|---|---|
| PROTON-NOT-READ | no wall root |
| PROTON-ABOVE | the sharp-rule lifetime with matter on the SO(10) wall is at least `2.4e34` years |
| PROTON-BELOW | it is below |

The zeta-rule lifetime is printed beside. With matter on the horizon wall the tree-level amplitude is zero (TRIPLET-C1,
C4).

**The campaign's statement,** ordered and exhaustive:
1. **STATEMENT-NONE:** no survivor has a wall root.
2. **STATEMENT-MET:** wall roots exist, and the median of their `alpha_s` lies in `[0.11594, 0.12010]`.
3. **STATEMENT-OFF:** wall roots exist, and the median lies outside.

The fraction of wall roots met is printed with it. No statement rests on one survivor's existence.

**Printed beside, deciding nothing:**
- `F` for every survivor.
- For each wall root: `M_c`, `x`, `M_s`, the levels, and `alpha_s` in sigma from `0.1180`.
- Line WALL at the targets `25.2654` and `25.3449`, the half read in MS-bar.
- At the three representatives, the same solve with `sin^2 theta_W` freed in place of `alpha_s`.
- The other identification, as arithmetic.

## 7. What each statement says, and what is owed beside it

- **STATEMENT-NONE.** With the ruled identification, the record's wall picture carries `8 pi` at its cutoff for no
  survivor. Holonomics and TRIPLET-C1's picture disagree by the floors printed, and the research lead rules what
  moves.
- **STATEMENT-MET.** `8 pi` at the record's own cutoff predicts the measured strong coupling at the median wall root:
  one measured coupling fewer than TRIPLET-C1's solve, in that picture and with the survivors that root.
- **STATEMENT-OFF.** `8 pi` at the cutoff predicts the strong coupling off its measurement, by the printed amount.
- **Owed beside every statement:**
  - The brane kinetic terms (identification 2) and the coupling at `M_c` (identification 3).
  - The content above `M_s` (the note).
  - The partner scale (88, 131).
  - The walk's matching constant to the DR-bar coupling, whose size the MS-bar lines print.

## Prior art

- The orbifold picture is TRIPLET-C1's, with its credits.
- The tower's thresholds as accelerated running: Dienes, Dudas and Gherghetta (1998).
- Brane kinetic terms and strong coupling at the cutoff, by naive dimensional analysis: Hall and Nomura.
- A gauge coupling fixed at the compactification or string scale by a condition (Kaplunovsky; Dienes).

These four are recalled, and each is to be opened before any page cites it. Finite unification and the even family
count: `CARRY_CONTENT_NOTE.md`.

witness: `CIRISHolon.ForceWholeCarry.b_zero`
witness: `CIRISHolon.ForceWholeJoin.chain_first_order`

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-SOLVED-THEN-PREDICTED, M-BAR-FROM-THE-READ, M-COND-PROBE, M-LOOP-BLIND.

- **M-LOOP-BLIND:** "loop" names the order of the running; no holonomy is read.
- **M-SOLVED-THEN-PREDICTED:** the floors and the one-loop conditional formulas were solved before the read, and the
  forecast rests on them. The count of survivors with `F < 8 pi` and every two-loop value were not computed.
- **M-BAR-FROM-THE-READ:** the bar is MASSES-1's `1 %` rule as HALF-1 applies it, and the measurement is PDG 2024's.
  Both were on the record before this stake.
- **M-COND-PROBE:** nothing is conditioned on a probe. The target is fixed in section 1 before the read.
- **M-PLANT-SECTOR:** the carrier is one example of the engine, and each plant acts in the sector its gate reads (the
  replay, C2b, the target's bits, the root's tolerance, the refusals, the monotone check), nonzero there, with its
  failing number in section 4.
