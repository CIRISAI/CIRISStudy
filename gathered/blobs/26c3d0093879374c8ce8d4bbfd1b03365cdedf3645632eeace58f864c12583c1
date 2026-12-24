# RANK-JOIN-1 stake (FROZEN 2026-12-07): rank one against the join, one coupling, one crossing

Campaign 130 (with 117, 118 and 129). **FROZEN, committed alone.** Reviewed once by a fresh agent; every finding
applied in one pass ("What the review changed"). The text as reviewed is
`rank_join1_prefreeze/STAKE_DRAFT_as_reviewed.md`. No instrument has been built and no walk has been run for this
stake. Numbers marked **[arithmetic]** were done in Node before the freeze; the instrument recomputes each.

**Owed after the freeze, by the order of work:** each prior-art item marked "from memory" opened at its source (an
amendment if any number moves); the amendment binding the walk root to the kernel's walk lane, committed alone
before any build; the engine calculations R6 and R7 name.

**Written after KEYSTONE-1 was read** (`KEYSTONE1_READ.md`: K-RANK-ONE, under `KEYSTONE1_AMEND1.md`), with every
number below in view: `104.6`, `0.745`, `205.1`, `2.864`, `172.4`, `243.8`, `1.35e16`, `1.8767e16`, `0.667`,
`14.78`, and the drafter's own scaling estimate of the run's outcome (stated under "Predictions"). Every
comparison with a number already on the record is arithmetic and counts zero.

## The question

KEYSTONE-1 and FRAME-JOIN-1 each give the Dirac coupling of the heavy state that makes the matter excess. They
disagree by a factor `1.961`. Which statement moves, by how much, and what run reads it?

## The two statements, with their sources

**S-K, rank one** (`KEYSTONE1_STAKE.md` line N, "K's one rate also contradicts the join's own state", stake lines
362 to 365; `KEYSTONE1_READ.md` "Printed beside"). The read's one rate is the record's unified Yukawa,
`y_U = 0.601` at `M_U = 1.494e16` GeV (`MASSES1_RESULTS.md` line 24: fixed by the measured `m_tau` at tan beta 50).
Under K point 3 every word of the heavy family, the neutral ones included, takes that rate up to `1/(1 - 3f)`.
So the excess-maker's Dirac mass is

```
m_D(K) = 0.601 x 174 = 104.574 GeV                                   [arithmetic]
m~_1 = m_D^2 sin^2(beta) / M_1 = 104.574^2 x 0.9996 / 1.87674e16 = 0.58247 meV
K_1 = m~_1 / m* = 0.58247 / 0.782187 = 0.74466                       [arithmetic]
```

**One `m*` throughout: the engine's, `m* = 0.7825 sin^2 beta = 0.782187` meV** (`FRAME_JOIN1_STAKE.md` R1).
**`sin^2 beta = 0.9996` enters**, as in the engine (`frame_join.rs`, `lam2 = m~ T* / (v^2 sin^2 beta)`): `m~ = m_D^2
sin^2 beta / M` with `m_D = y x 174`. Then `m1/m* = 2.24036/0.782187 = 2.86423`, the engine's `2.8642`.

**S-J, the join** (`FRAME_JOIN1_STAKE.md` R2, line 42: `m~ = m1`, `K = 2.864`, line 38; the walk's root
`FRAME_JOIN1_RUN.txt` line 11: `n* = 1.68561e4`, `T* = M = 1.8767e16` GeV, `r = 1.92861`;
`JOIN_INPUTS1_RESULTS.md` line 13 and `JOIN_INPUTS1_STAKE.md` line 35: the band;
`FIRST_HEAT2_STAKE.md` line 223: `m_D = (m1 M1)^(1/2) = 205.1` GeV; `first_heat2/RUN.txt` line 49:
`205.050206`). The joining relation is `N n* = 0.34549 (M_Pl/m_D)^4 / h`, and `r` goes as `m_D^-4` at fixed
`n*`:

```
r = 1:            m_D = 174 x 1.92861^(1/4)       = 205.050 GeV  = (m1 M_1)^(1/2), the same number   [arithmetic]
band r in [1/2,2]: m_D = 174 x (1.92861/2)^(1/4) = 172.426 GeV
                   m_D = 174 x (2 x 1.92861)^(1/4) = 243.847 GeV
m~_1 = m1 = 2.2404 meV,  K_1 = 2.864
```

**The one quantity they disagree on: the excess-maker's Dirac coupling at the epoch, `y_1 = m_D/v`.** S-K says
`0.601`; S-J says `1.1785` (band `0.991` to `1.401`). Factor `1.961` in coupling, `3.845` in `m~_1` and in
`K_1`. Everything else in the tension (the two `K` values, the two light masses `0.582` and `2.2404` meV) is
this one number squared.

**KEYSTONE-1's "factor 3.4".** `MASSES1_RESULTS.md` line 36 defines it as `2.2404/0.667 = 3.359`, taken at
`M* = 1.35e16` GeV with `R_kappa = 0.824`. Like for like against the `205.1` GeV join it is `3.845`; against the
band's lower edge, `(172.426/104.574)^2 = 2.72`.

**A fact the record already holds, made explicit.** The walk's root depends on `K`, the reader (`y_tau`, `c`) and
the width, and not on `m_D` (`FRAME_JOIN1_RESULTS.md`, rows). With one heavy state at `M_1 = T*`,
`K = m_D^2 sin^2(beta) / (T* m*)`, and the joining relation gives `r = T*^2 m1^2 / m_D^4` exactly, because its
coefficient `0.34549` is `sqrt(3/(8 pi))`, the same factor as `m1 = M_Pl (3/8 pi)^(1/4) / sqrt(N)`. So

```
r = sin^4(beta) (m1 / (K m*))^2 = sin^4(beta) (m1 / m~)^2              [algebra]
```

This is JOIN-INPUTS-1's paper result 6 (`JOIN_INPUTS1_STAKE.md` line 37; checked as Y5, `JOIN_INPUTS1_RUN.txt`
line 24), credited: **`r_x` is `K_x` restated, and the new measurement of this stake is `K_x`.**

FRAME-JOIN-1 held `K = 2.864` by rule while its unit Yukawa gives `174^2 / 1.8767e16 = 1.613` meV, not `2.2404`
(its "lightest the run implies"). The two are one heavy state's numbers only at `r = 1`, that is at `205.05`
GeV. This is not a change to FRAME-JOIN-1's frozen `r`; it is why this stake reads a new quantity beside it.

## Definitions fixed before any run

- **The crossing.** For a given `m_D`, `g(K) = K T*(K) - m_D^2 sin^2(beta) / m*`, with `T*(K)` the walk's self-consistent root
  at the record's reader (tan beta 50, `y_tau = 0.535`, `c = 4.83e-3`, supersymmetric content, `a = 1`, `d =
  8.92e-3`: `FRAME_JOIN1_STAKE.md` R1 to R3, unchanged). **`T*(K)` is the largest root**, as FRAME-JOIN-1 R3 and its run rule ("root 0 (primary: largest)"). `K_x` is
  the root of `g`; `r_x = sin^4(beta) (2.86423 / K_x)^2`.
- **The coupling read:** `m_D = 104.574` GeV (S-K, as printed). `m_D^2 sin^2(beta) / m* = 1.39754e16` GeV **[arithmetic]**.
- **The bar:** FRAME-JOIN-1's own J1 band, `r_x in [1/2, 2]`, that is `K_x in [2.02450, 4.04901]`
  (`2.86423 x 0.9996 / sqrt 2` and `x sqrt 2`). Taken from the frozen stake; not chosen here. (Without `sin^2 beta`
  and with the rounded `2.864` the lower edge would be `2.0252`; the review's `2.0243` is `2.864 x 0.9996 / sqrt 2`.)
- **The reader is tan beta 50 only.** `R2`'s read holds at that reader and no other; `K_x` at tan beta `48.93`
  is printed beside it (below).
- **Premise P-ONE:** one coupled heavy state makes the excess (the sibling draft's P-CM, its point 2). Under
  P-PAIR (a degenerate coupled pair, `K_+- = 0.373`) this run does not apply; that case is owed with P-PAIR's test.
- **Inputs, by the frame's own definitions** (`OBJECT.md` item 8: three inputs, a frame, a step, an action):
  `m1 = 2.2404` meV is counted from the measured horizon (`rho_Lambda^(1/4)`); `m_tau`, `v = 174` GeV and
  `eta` are observed; `y_U = 0.601` follows from `m_tau` by the engine's running. The unit Yukawa is the joining
  relation's own statement (`DERIVE_N_NOTE.md` chain 2, `m = v^2/M*`). None is a setting of this stake.

## The ways the tension can resolve, each with its number and its reader

| | resolution | predicted number | read by | status |
|---|---|---|---|---|
| **R1** | The join's coupling moves to S-K's, `K` held at `2.864` (FRAME-JOIN-1's rule) | `r = 1.92861 (174/104.574)^4 = 14.78` at the record's root; to reach `r = 1` the walk would need `n* = 2.492e5`; its own upper bound at `K = 2.864` is `8.03e4` (`FRAME_JOIN1_RUN.txt`, line 10), so at most `0.32` of the observed excess | arithmetic on banked lines | closed on paper: misses |
| **R2** | The same, solved self-consistently (`K` moves with `m_D`) | `K_x`, `r_x`; MET needs `n*(2.02450) >= 1.24587e5`, `T*(2.02450) <= 6.90311e15` GeV | **this stake's run** | open |
| **R3** | The words' rates split (K point 3): the neutral word's rate exceeds the tau's | at most `x 1/(1 - 3f)`: `139.4` GeV at `L = 6`, `119.5` at `L = 12`, `104.6` as `f -> 0` | arithmetic on K's own bound | closed: below `172.4` |
| **R4** | Rank one is broken at the size line Q allows | `eps^2 <= 0.0129` (K's convention): `<= 105.9` GeV; first order with no convention, `eps <= 0.1134`: `<= 116.4`. `172.4` needs a factor `1.649` | arithmetic; KEYSTONE-2 / campaign 131 for the actual breaking | closed at line Q's sizes |
| **R5** | The heavy mass differs (`1.35e16` against `1.8767e16`) | at `1.35e16` exactly the join's `m_D = (m1 M)^(1/2)` is `173.91` and K's is `104.57`: factor `1.663`, not closed; `K_1(K)` becomes `1.0352` | arithmetic | does not close; see "The heavy mass" |
| **R6** | Different scales, running connects them (`y_U` at `M_U = 1.494e16`; the join at `M_1`) | `ln(1.8767/1.494) = 0.228` e-folds; one-loop `|beta_y/y| <~ 0.05` per e-fold gives `<~ 1 %`. The Weinberg-operator running (`R_kappa = 0.824`, `MASSES1_RESULTS.md` line 36) applied to the join's identification raises its need to `225.9` GeV: wrong direction | `masses.rs` running between `M_U` and `M_1`, printed by amendment | **owed**: the `1 %` is the drafter's estimate and closes nothing |
| **R7** | The reader moves: tan beta moves both `y_U` and the join's own band | at tan beta 55 the join's `r` is `0.80162` (`FRAME_JOIN1_RESULTS.md`), so its band is `[138.45, 195.79]` GeV; the drafter's scaling `0.601 x 0.732/0.535 = 0.822` gives `m_D ~ 143`, inside it. At tan beta 45 the band is `[212.5, 300.5]`. At MASSES1's own tan beta `48.93`, `y_U = 0.5673` (`MASSES1_RUN.txt` line 83), `m_D = 98.71` | `masses.rs` `y_U(tan beta)` at 45, 48.93, 50, 55, and the walk's root at each reader | **owed; live** |
| **R8** | The partner differs: the excess-maker's light state is K's `0.582` meV (`0.480` today), not `m1` | the frame's lightest identification moves by `3.845`; the joining relation, derived from `rho_Lambda = m^4`, then has no seesaw link | campaign 118's light spectrum | owed; not this run |
| **R9** | P-PAIR: the excess-maker is a degenerate pair | light mass from the read `0`, `K_+- = 0.373`; S-J's `m~ = m1` fails at leading order | sibling E2 draft's G-O4 and P-PAIR's test | owed; not this run |

**Where each bar comes from.** `[1/2, 2]` and its edges: FRAME-JOIN-1 J1 (frozen). `172.426`, `243.847`:
JOIN-INPUTS-1. `1/(1 - 3f)`: KEYSTONE-1 point 3. `0.0129`, `0.1134`: KEYSTONE-1's line Q convention and bar.
`R_kappa = 0.824`: MASSES1. `8.03e4`: FRAME-JOIN-1's printed upper bound. The `0.05` per e-fold in R6 and the
scaling in R7 are the drafter's, and decide no branch.

## The smallest decisive computation

On paper, R1, R3, R4 and R5 leave `m_D` below `172.4`. Two routes are live: R2 (this run, at tan beta 50) and R7
(the reader moved, owed to the engine's running and the walk at each reader); R6 is owed. MET needs `g(K) <= 0`
somewhere on `[2.02450, 4.04901]`. `g(2.8642) = 2.8642 x 1.87674e16 - 1.39754e16 = 3.98e16 > 0` is known. If `T*(K)` does not fall as `K` rises on that interval (gate G-MONO), `K T*` is increasing and the
minimum is at the lower edge. **So one walk root decides: at `K = 2.02450`, is `n* >= 1.24587e5`?** Beside it, at no
extra cost, the walk's upper bound `n_max(2.02450)` (its maximum over kappa, as FRAME-JOIN-1 prints at `2.8642`):
if `n_max < 1.24587e5`, MISS-HIGH holds at that point without the root. The grid that locates `K_x` follows.

## Carrier, instrument and kernel tier

- **The walk's roots: S1X lane W**, the baryo lane FIRST-HEAT-3 names (a fifth lane of S1X, added by an
  amendment committed alone before its build), GPU-native, `holon-baryo` `walk.rs` and `two_sector.rs`
  (`TauLadder`, `fixed_points`) as the bit referee. No kernel tier carries it today; whichever of FIRST-HEAT-3 and
  this stake binds lane W first, the other uses it unchanged.
- **The closed forms** (every **[arithmetic]** line, `g`, the bisection): the lane's host and the referee; both
  agree to every printed figure.
- Every build and run through the scheduler:
  `grace-sched run ... cargo run --release -p <crate> --example <name> -- <arg>`.

## Gates (run before any read)

- **G-PIN.** Lane W reproduces FRAME-JOIN-1's primary root at `K = 2.864` (`n* = 1.68561e4`,
  `kappa = 3.58211e-2`, `T* = 1.87674e16`) and FIRST-HEAT-3's G-A cell bit for bit against the referee.
  *Plant:* `K = 64.2` where `2.864` is asked must miss (FIRST-HEAT-2's `e1-k64`).
- **G-READER.** The tan beta 45 and 55 rows and the `2c` row reproduce `T* = 2.8506e16`, `1.2099e16`, `1.17e16`
  (`FRAME_JOIN1_RESULTS.md`; `CELL_WIDTH1_RESULTS.md`). *Plant:* `c` halved must move `T*` up.
- **G-IDENT.** At `m_D = 205.050 / 0.9998` (so that `m~ = m1`) the crossing is `K_x = 2.8642` within the
  bisection error and `r_x = 0.9992 = sin^4 beta`; and `r_x = sin^4(beta)(m1/m~)^2` holds at every grid point to
  `1e-9` (Y5's bar). *Plant:* `m_D = 174` must give `K_x != 2.8642` and `r_x != 1.92861`.
- **G-MONO.** `T*(K)` printed at `K = 2.02450, 2.4, 2.8642, 3.4, 4.04901`; non-decreasing in `K`. Five points do
  not prove monotonicity; they check it. The one-root decision is taken only if G-MONO is green **and** the grid
  (step 5) shows no crossing inside the band; otherwise the grid decides. `n_max(2.02450)` printed.
- **G-ARITH.** Host and referee print `104.574`, `0.74466`, `205.050`, `172.426`, `243.847`, `14.78`, `1.35139e16`,
  `1.87674e16`, `1.92861`, `2.02450`, `1.39754e16`, `1.24587e5` to the figures shown. *Plant:* the Standard Model `h = 17.1511` in place of `25.1067`
  must move `T(n* = 4.76e4)` to `1.3512e16` and `T(1.68561e4)` off `1.8767e16`.

## Branches (exactly one, the first that applies)

| branch | condition | which statement moves, and by how much |
|---|---|---|
| **RJ-NOT-READ** | any gate red or plant unconvicted; or `T*(2.02450)` not printed. Named | nothing is read |
| **RJ-NO-ROOT** | the walk has no root at `K = 2.02450` | S-K's coupling cannot make the excess at the band's edge at tan beta 50 |
| **RJ-JOIN-HOLDS** | a crossing with `K_x in [2.02450, 4.04901]` (it fires before NO-ROW even if other crossings fall outside the band: intended, since one self-consistent closing is what the join needs; every crossing is printed) | **the join's `205.1` moves to `104.6`** with the join intact; `r_x` printed; FRAME-JOIN-1's R2 identification `m~ = m1` is the statement that moves (to `m~ = m_D^2/T*`) |
| **RJ-MISS-HIGH** | every crossing has `K_x < 2.02450` (or none on `[0.25, 4.04901]` with `g > 0` throughout) | at S-K's coupling the horizon comes out `r_x` times the measured one; keeping the join instead needs the coupling raised by the printed factor `(2.02450 m* T*(2.02450) / sin^2 beta)^(1/2) / 104.574`, which R3 to R5 cannot supply (R6, R7 owed) |
| **RJ-MISS-LOW** | every crossing has `K_x > 4.04901` | the horizon comes out `r_x < 1/2` of the measured one |
| **RJ-NO-ROW** | anything else (for example crossings on both sides of the band). Named | an amendment decides it |

## Predictions, blind, with the expected outcome

- **Expected: RJ-MISS-HIGH, `r_x` near `3.8` or above.** Drafter's scaling, not a banked number: with
  FRAME-JOIN-1's `A ~ kappa^0.85`, `kappa ~ n^(1/2)` and a strong-washout efficiency `~ K^-1.16`,
  `T* ~ K`, so `K_x = 1.4601` and `r_x = 3.845`. The efficiency
  saturates toward `K ~ 1`, which pushes `r_x` up. At the decisive point the same scaling gives
  `n*(2.02450) ~ 3.4e4`, short of `1.24587e5` by `3.7`.
- **Not a hit.** RJ-MISS-HIGH is the expected negative and follows from arithmetic already in view; only its `r_x`
  is new. If RJ-JOIN-HOLDS fires, this stake's prediction has missed, and the keystone's coupling keeps the join at
  tan beta 50, solved self-consistently. KEYSTONE-1 staked nothing here; that outcome is a miss of this forecast,
  recorded as such, not a hit for K.
- **Printed beside, deciding nothing:** `K_x` at tan beta `48.93` (MASSES1's mode B, quoted in `OBJECT.md`),
  with `m_D = 0.5673 x 174 = 98.71` GeV and the reader at that tan beta.

## The heavy mass: `1.35e16` against `1.8767e16`, resolved by definition

- **`1.35e16`**: `DERIVE_N_NOTE.md` line 28 (2026-11-29, commit 467cd9f1): "Exact at `n* = 4.76e4`
  (`T* = 1.35e16` GeV)". It is the epoch the joining relation needs at `r = 1` with unit Yukawa:
  `n* = 4.883e65 / N_meas = 4.759e4`, `T = M_Pl / sqrt(17.1511 x 4.759e4) = 1.3512e16`. It does not depend on the
  content (`h n*` is fixed): with `3.336e65` and `h = 25.1067`, `n* = 3.251e4` and `T = 1.3513e16`, which is
  `T_need(174) = 174^2 / m1 = 1.35139e16` **[arithmetic]**. Used by `MASSES1_RESULTS.md` lines 17 and 36
  (2026-11-30 19:25, commit 04934ca5), with the epoch range `[1.25e16, 1.85e16]` of the first run
  (`UNCERT_TABLE1_RUN.txt` line 73), and quoted in `OBJECT.md`, `README.md` line 109, `TIERS.md` line 260.
- **`1.8767e16`**: `FRAME_JOIN1_RUN.txt` line 11 (2026-11-30 01:44, commit d37bc2cd): the walk's own root at the
  record's reader. Used by `FIRST_HEAT2_STAKE.md` lines 18 and 223 (2026-12-06), `CELL_WIDTH1_RESULTS.md` line
  19, `UNCERT_TABLE1_RUN.txt` line 71.
- **Neither supersedes the other.** No CORRECTION on `origin/main` touches either. MASSES1 is the later file and
  chose `1.35e16` with FRAME-JOIN-1 already banked; FIRST-HEAT-2 is the newest and uses `1.8767e16`. They are two
  quantities: `(1.8767/1.3514)^2 = 1.9286 = r`. The identity is exact: `r = (T*/T_need)^2` because `0.34549 = sqrt(3/(8 pi))`; unrounded,
  `T* = 1.87674e16` and `T_need(174) = 174^2 / 2.24036 meV = 1.35139e16` give `(1.87674/1.35139)^2 = 1.92861`
  **[arithmetic]**. They coincide only where the join closes.
- **This stake uses neither as an input.** In R2 the heavy mass is the walk's `T*(K_x)`, printed. Both are
  printed beside it.

## Prior art (credited; depth stated)

- **`r = sin^4(beta)(m1/m~)^2`.** JOIN-INPUTS-1, paper result 6 (the record's own; the read quantity is `K_x`).

- **The democratic, rank-one mass matrix.** CONVERGENT FINDING: Harari, Haut and Weyers, Phys. Lett. B 78, 459
  (1978) (as read and credited in KEYSTONE-1).
- **The seesaw.** Minkowski (1977); Yanagida (1979); Gell-Mann, Ramond and Slansky (1979). From memory.
- **The washout `K = m~/m*`.** Buchmüller, Di Bari and Plümacher, hep-ph/0401240. From memory; opened after the freeze (see the header).
- **SO(10)'s up-type Dirac coupling too small for a heavy state near `1e16` GeV to make the excess.**
  CONVERGENT FINDING if R2 misses: Branco, Gonzalez Felipe, Joaquim and Rebelo, hep-ph/0202030; Akhmedov,
  Frigerio and Smirnov, hep-ph/0305322. Cited from memory, to be read.

## What this stake does not claim

- That FRAME-JOIN-1's `r = 1.929` is wrong. Its frozen reading stands; `r_x` is a different quantity.
- That P-ONE is derived, or anything under P-PAIR.
- Any light-neutrino mass, or that R7 and R8 are closed.

## Order of work (tasks, not durations)

1. One adversarial review by a fresh agent, numerical checks off the staked point; fixes in one pass; freeze;
   commit alone.
2. Open the four prior-art items; amend if a number moves.
3. Lane W bound (FIRST-HEAT-3's amendment, or this stake's, committed alone).
4. Gates G-PIN, G-READER, G-IDENT, G-ARITH with plants; G-MONO.
5. The decisive root at `K = 2.02450`; then the grid on `[0.25, 4.04901]` and the bisection for `K_x`.
6. Results file; the branch; FIRST-HEAT-2's one-line amendment on E and the E2 draft's column, from the read.

## What the review changed

One adversarial review; every finding applied in one pass. The text as reviewed is
`rank_join1_prefreeze/STAKE_DRAFT_as_reviewed.md`.

1. NO-ROOT and MISS-HIGH: the `1.649` (which holds `T*` at `1.8767e16`) is replaced in MISS-HIGH by the printed
   factor `(2.02450 m* T*(2.02450) / sin^2 beta)^(1/2) / 104.574` and dropped from NO-ROOT. The `sin^2 beta` is in
   the factor because this stake's `m~` carries it (point 4).
2. R7 compared across tan beta. At 55 the join's band is `[138.45, 195.79]` GeV and `143` is inside: R7 is live,
   owed; R2's read is at tan beta 50 only; "the one live route" is corrected.
3. R6 is owed, not closed; MISS-HIGH cites R3 to R5.
4. `T*(K)` is the largest root. One `m*`, the engine's `0.782187` meV. `sin^2 beta` enters `m~`, as in the
   engine. Edges now `[2.02450, 4.04901]`; threshold `n* >= 1.24587e5`, `T* <= 6.90311e15`; `K_1(K) = 0.74466`.
   JOIN-INPUTS-1 paper result 6 credited; the measurement is `K_x`. **Differs from the review:** its `2.0243` uses
   the rounded `2.864`; with the engine's `m1/m* = 2.86423` the edge is `2.02450`.
5. JOIN-HOLDS is worded as a miss of this forecast, not a hit for K.
6. Should-fix: the factor 3.4 line; the exact identity with `1.87674` and `1.35139`; R5's `173.91`; G-MONO's limit
   and `n_max(2.02450)`; JOIN-HOLDS before NO-ROW stated as intended; `K_x` at tan beta `48.93` printed beside.
