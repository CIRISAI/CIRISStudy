# THIRD-JOIN-1 stake (FROZEN 2026-12-13): the unified coupling as one share of three, read at the top and at the join

Campaigns 130, 136 and 38. **FROZEN, committed alone.** Reviewed once by a fresh agent (`third_join1_prefreeze/REVIEW.md`,
verdict FIX-THEN-FREEZE); every blocker and fault is answered in one pass ("What the review changed", at the end). The text
as reviewed is `third_join1_prefreeze/STAKE_DRAFT_as_reviewed.md` (`4aa8f589`). No code for this stake exists and neither
engine has been run at the staked coupling. Records will be `conformance/unify/third_join1_runs/`.

**Written with these numbers in view** (all on the record, none made for this stake): the tan beta at which the top fits and
the coupling there, `0.56187`, `0.56735`, `0.57334` at partner scales 500, 1000 and 2000 GeV and `0.5816` at 5000
(`table_rows2/top_closure.txt`, `TABLE_ROWS2_RESULTS.md`); the masses engine's scan at `m_S = 1000` (`table_rows2/yu_scan.txt`:
tan beta 49.0, `0.569553`, `172.726`; 49.5, `0.584769`, `173.765`); the closed loop's six rows from tan beta 50 to 53
(`table_rows2/join52.txt`) and FRAME-CHECKS-1's `1.8899` at `y = 0.5673`; CELL-WIDTH-1's fifteen rows
(`conformance/omega/CELL_WIDTH1_RESULTS.md`); RANK-JOIN-1's grid and its factor `1.731`, square `2.996`
(`RANK_JOIN1_RESULTS.md`). **`sqrt 3` was in view as that `1.731` when H was formed.** The drafter's scaling estimates from those
tables, and the reviewer's, are in section 5. Every comparison with a number already on the record is arithmetic and counts
zero. What this stake reads is new: the two engines at one coupling fixed in advance.

**Prior art, credited.** One Yukawa fixed by the tau mass at large tan beta is `PRIOR_ART.md` C25 (Ananthanarayan, Lazarides
and Shafi; Hall, Rattazzi and Sarid). The rank-one, democratic mass matrix and its heavy vector `(1, 1, 1) / sqrt 3` are C28b
(Harari, Haut and Weyers; Fritzsch; Koide). From memory, to be opened at their sources before any page cites them: Foot,
hep-ph/9402242 (Koide's relation as the angle to `(1, 1, 1) / sqrt 3`); Kubo, Mondragon and Zoupanos (a third-family coupling
fixed at unification by a relation among couplings); Pendleton and Ross, and Hill (1981), whose fixed point puts the top's
coupling well above `0.58` at the unification scale. Neither the drafter nor the reviewer knows a prior statement that the
unified third-family coupling is `1 / sqrt 3`; `PRIOR_ART.md` is searched again before any page calls it new.

## 0. The spine and the record, read first (each with only what it proves)

- `CIRISHolon.Locks.J_even`, `J_zero_sum`, `J_sq` (`lean/CIRISHolon/Locks.lean`, on this branch): on three copies the read
  is the all-ones matrix, three times a projector, with values `3, 0, 0`. On `origin/main` at `a0a76a5f` the same file
  carries `rate`, `rate_rank_one`, `rate_class_vector` and `rate_zero`: for the read on the class `l` the rate matrix is
  `(Gamma / 3) w^(l (a - b))`, rank one, with the whole rate `Gamma` on the class vector.
- `CIRISHolon.ThirdShare.copy_holds_third`, `thirds_make_whole`, `third_coupling`, `three_thirds_unit`
  (`lean/CIRISHolon/ThirdShare.lean`, branch `lean/third`): each copy's own rate is `Gamma / 3`, whichever class the read sits on; the
  three add to `Gamma`; a coupling whose square is a third of `y^2` is `y / sqrt 3`; `3 (1 / sqrt 3)^2 = 1`.
- `CIRISHolon.ForcedThree.three_copies`, `step_three_is_the_walk_on_a_class` (`origin/main` at `a0a76a5f`; the file is not
  on this branch, which forks `kernel/lane-w`): three copies of every word, each class an exact copy of the walk.
- `CIRISHolon.StraightLine.step3_thirds`: the closed group's shares are `0, 1/3, 2/3, 1` and the three single shares sum to
  one. `CIRISHolon.Forced.corner_alone`: single members hold `1/2, 1/2, 0`. **This stake reads neither.**
- KEYSTONE-1 (`KEYSTONE1_READ.md`, K-RANK-ONE): class rates `(Gamma, 0, 0)` on 1,296 of 1,296 modes. Its point 3
  (`KEYSTONE1_STAKE.md`): the up-type, down-type and charged-lepton words of the heavy family share one class and one rate up
  to the box.
- `MASSES1_RESULTS.md`: one unified coupling `y_U`, fixed by the measured tau mass at a given tan beta, carried to the top and
  the bottom (`masses.rs`, `solve_yu`, `[y; 3]` at `M_U`).
- `FRAME_JOIN1_STAKE.md`, `DERIVE_N_NOTE.md` chain 2: the joining relation is written with a unit Dirac coupling for the heavy
  neutral state, `m = v^2 / M`; `join52.rs` holds it at `v = 174` GeV in both of its closed forms.
- `RANK_JOIN1_RESULTS.md`: with the heavy neutral state at the charged family's coupling (`104.574` GeV at tan beta 50,
  `y_U = 0.601`) the join does not close (RJ-MISS-HIGH); at the band's edge the coupling would have to be `1.731` times
  larger, `181.0` GeV.

This stake tests none of these. It reads the two engines at the coupling H names.

## 1. The question

**H, the third.** The unified third-family coupling `y_U`, the one coupling the masses engine carries for the top, the bottom
and the tau at `M_U`, is

```
y_H = 1 / sqrt 3 = 0.5773502691896258
```

and the heavy neutral state's Dirac coupling is `1`, the joining relation's own unit coupling, so that `3 y_H^2 = 1`.

H is a statement about two numbers. Its reading in the frame, that the charged heavy family is read as one copy of three
and the heavy neutral state as the whole class (`ThirdShare`), is not part of what this stake reads and is owed as a
derivation (section 7).

H leaves no tan beta to choose: the measured tau mass and `y_U = y_H` fix it. Two reads follow, each on an engine that
exists.

- **T.** At that tan beta, the top's pole mass against the measured one.
- **J.** With the reader at `y_H` and the unit Dirac coupling, the closed loop's horizon at the two edges of campaign 38's
  cell.

## 2. Definitions

**Line T, the masses engine.**

- `holon_unify::masses::predict(&Point::new(m_S, tan_beta))`, as `yu_scan.rs` calls it, gives `y_u` and `m_t_pole`.
- **Its regime, stated with the read** (`MASSES1_RESULTS.md`, line 55): tree-level matching at one common `m_S`, no
  supersymmetric threshold on the top or the tau, `Delta_b = 0` (`Point::new`), no threshold at the unification scale, the
  quartic dropped in `y_t`, the pole mass from the two-loop QCD relation with no electroweak term. The tau's threshold at
  large tan beta moves `tan_beta_H` directly, since H fixes `y_U`. The engine's stated budget for these is `3 %`
  (`masses.rs`, `THEORY = 0.03`; `MASSES1_STAKE.md`, line 39).
- **The window** is `m_S` in `{833, 1000, 2764}` GeV: the staked point `1000` (the record's own) and the two edges of
  ONE-CONTENT-1's partner window with supersymmetric dilution, which that record states at tan beta 50
  (`ONE_CONTENT1_RESULTS.md`, line 20).
- `tan_beta_H(m_S)` is the root of `y_u - y_H` on `[40, 57]` by bisection: 45 halvings, or fewer when the midpoint equals an
  end. An `Err` from `predict` at any point of the bisection or of G-MONO-T is T-NOT-READ. `m_t(m_S)` is `m_t_pole` at the
  root.
- **The top's bar is MASSES-1's own rule, unchanged** (`masses.rs`, `band` and `overlaps`, lines 531 to 536; the rule by which
  `MASSES1_RESULTS.md` line 9 reads HIT): `lo = 0.97 min m_t(m_S)` and `hi = 1.03 max m_t(m_S)` over the window, against the
  measured `172.57 +- 0.29` GeV (`MT_POLE_PDG`): the band meets the measurement when `hi >= 172.28` and `lo <= 172.86`.
- **What is compared**, as MASSES-1 compares it: the engine's pole mass against the average of the direct measurements, which
  measure the generators' mass. The two differ by less than the `3 %` budget; the regime is stated, and no branch below turns
  on it.

**Line J, the closed loop on lane W.**

- **The walk's root** at washout `K`, reader coupling `y` and cell width `a`: lane W's `sxw_solve(c, y, h, d, eta, scale = a,
  1, 1e10, 1400)` on the tables of `K`, the largest root `n'`, with `c = 4.83e-3`, `d = 8.92e-3`, `eta = 6.1e-10`,
  `g* = 228.75`, `h = 1.66 sqrt(g*)`, the ladder `32, 64, 128`, `p = 0.5`, the `kappa` grid 150 points on `[1e-8, 2]`.
  `scale` is the cell width exactly as `cell_width.rs` places it (`rhs = (a d / eta) |A(kappa_of_n(c, y, h, n))|`).
- **The reader's coupling is `join52.rs`'s convention:** the unified coupling `y_U` itself enters `kappa_of_n`.
  FRAME-JOIN-1, CELL-WIDTH-1 and RANK-JOIN-1 read `y = 0.535`, the tau's coupling at tan beta 50; that convention is not
  this stake's, and its figure is printed beside.
- `r = final_horizon_from_epoch(n', g*, 174) / N_meas`, `N_meas` from `H0 = 67.4`, `Omega_Lambda = 0.685`, as `cell_width.rs`
  forms it. `sin^2 beta` is held at `0.9996`, as in `join52.rs`.
- **The closed loop** at `(y, a)`: start `m = 2.24` meV; `K = washout_k(m, g*, 0.9996, 2, 174)`; the root; `r`;
  `m = lightest_mass_mev(r N_meas)`; repeat until `|r / r_prev - 1| < 1e-6`, at most 60 passes. It is `join52.rs`'s loop with
  the cell width placed as `cell_width.rs` places it and a tighter stop. A pass with no root ends the loop as NO-ROOT.
  `r_c(y, a)` is the converged `r`.
- **The unit Dirac coupling is held in both closed forms** (`final_horizon_from_epoch(.., 174)`, `washout_k(.., 174)`), as
  `join52.rs` holds it. So line J reads H's first number, the reader at `y_H`, with H's second number assumed by the loop.
- **The four read points** are `a = 1, 1.08333, 1.23667, 2` at `y = y_H`.
- **The cell's bar.** `[3.25 / 3, 3.71 / 3] = [1.08333, 1.23667]` Planck lengths: CELL-1's measured step, `3.25` to `3.71`
  (`CELL1_RESULTS.md`, line 9), over the forced three, which is campaign 38's own interval (`origin/main` at `a0a76a5f`:
  `STEELMAN.md` lines 574 and 682, `CAMPAIGNS.md` line 840, `CLAUDE.md` "the cell, `1.08` to `1.24` Planck lengths").
- **The loop's contraction** at a read point: `q`, the largest `|r_(k+1) - r_k| / |r_k - r_(k-1)|` over the passes `k >= 2`
  with `|r_k - r_(k-1)| > 1e-5`, and `0` when there is no such pass. **The edge margin** is `e_J = 2e-4 / (1 - q)`: G-RES holds a root to `1e-4`, which moves `r`
  by at most `2e-4` in one pass, and the fixed point carries an error by `1 / (1 - q)`.
- `a_x`, printed beside and deciding nothing: the straight line in `(ln a, ln r_c)` between the two read points that bracket
  `r_c = 1`, or "outside the grid".

## 3. Instrument, gates and checks (a red gate means no staked read is taken on its line)

**Kernel tier.** The walk's roots are lane W of S1X at letter (a) (`kernel/lane-w`, kernel `488faa8a`, `SPEC_S1X_AMEND8.md`),
through `lanew_run.mjs`'s `walkRoot`; the tables are the frozen instrument's (`wframes`). The loop and the closed forms are
host arithmetic in `third_join1.mjs`, forked from `rank_join1.mjs`. The referee is `lanew_ref` (`holon-kernel-ref`), with one
new subcommand named here and built before any gate runs:

```
lanew_ref arith_at <n'> <m_mev> <g*> <s2> <v>
```

printing, at 17 significant figures from `holon_closure::frame`: `washout_k(m, g*, s2, 2, v)`,
`final_horizon_from_epoch(n', g*, v) / N_meas`, `lightest_mass_mev` of that horizon, and `epoch_temperature_gev(n', g*)`.

The masses engine has no kernel tier: it is `holon-unify`'s two-loop running, read as MASSES-1 and TABLE-ROWS-2 read it,
through a new example `third_top.rs` that only calls `predict`.

| gate | line | what it reads | green when |
|---|---|---|---|
| G-PIN-M | T | `predict` at `(1000, 49.0)` and `(1000, 50.0)`; the top-fit root at `m_S = 1000` as `top_closure.rs` finds it | `0.569553`, `172.726` and `0.600649`, `174.787` in `yu_scan.txt`'s own format; tan beta `48.926`, `y_U = 0.56735` in `top_closure.txt`'s own format; each string equal |
| G-MONO-T | T | `y_u` on the grid `40, 40.5, ..., 57` at each of `833, 1000, 2764` | strictly increasing at each; no `Err` |
| G-PIN-J | J | `join52.rs`'s loop (stop `1e-4`, 40 passes, scan `1, 1e9, 1200`) at `a = 1`, `y = 0.600649` and `y = 0.671921` | (i) the loop on `lanew_ref --platform`'s roots prints `K = 2.3752`, `n* = 2.23475e4`, `r = 1.4547` and `K = 2.8870`, `n* = 3.30191e4`, `r = 0.9845`, each string equal to `table_rows2/join52.txt`; (ii) the kernel equals `lanew_ref` in kernel mode bit for bit at each pass's root |
| G-PIN-A | J | the loop opened (`K = washout_k(2.24, ..)` held), `y = 0.535`, `a = 1` and `a = 2`, scan `1, 1e9, 1200` | (i) `lanew_ref --platform`'s roots give `n* = 1.68561e4`, `r = 1.92861` and `n* = 5.69518e4`, `r = 0.57081`, each string equal to `conformance/omega/FRAME_JOIN1_RUN.txt` lines 11 to 12 and 36 to 37; (ii) kernel and kernel-mode referee bit for bit |
| G-KREF | J | every root of the four read loops' last pass | the kernel equals `lanew_ref` in kernel mode bit for bit (the root, `nmax`, `kstar`, `amax`, `imax`, the `A` and `FSCAN` digests); the kernel's difference from platform mode is printed beside |
| G-ARITH | J | the host's four closed forms against `lanew_ref arith_at` at each read loop's last pass | every figure equal to 12 significant figures |
| G-RES | J | each read root against the lane's direct evaluation at it | `|direct / n' - 1| <= 1e-4` |
| G-CONV | J | each read loop, and one further pass after its stop | stopped inside 60 passes, no NO-ROOT pass, and `|r_next / r - 1| < 1e-6` on the further pass, computed apart from the loop's own constant |
| G-MONO-J | J | `r_c(y_H, a)` at `a = 1, 1.08333, 1.23667, 2` | strictly decreasing; `q < 1` at each |
| G-EDGE-J | J | `|r_c - 1|` at `a = 1.08333` and at `a = 1.23667` | each above its `e_J` |

The pins' two halves follow RANK-JOIN-1's G-PIN: the banked rows were made in platform mode, and lane W is certified bit for
bit against the referee in kernel mode, so each pin is read once in each mode. G-ARITH's 12 figures: the host's `Math.pow`
and `Math.sqrt` against Rust's on `(M_Pl / v)^4` differ by a few units in the last place, `1e-15` relative. G-RES's `1e-4`:
CELL-WIDTH-1's rows hold `2.2e-5` or better.

## 4. Plants (each must turn its gate red, and is nonzero in the sector the plant acts on)

| plant | fault | gate | failing number |
|---|---|---|---|
| P-M1 | tan beta `50.5` in G-PIN-M's second row | G-PIN-M | `0.617246`, `175.791` against `0.600649`, `174.787` |
| P-M2 | the measured top at `172.87` in the top-fit root | G-PIN-M | the root leaves `48.926` and passes `49.0` (`yu_scan.txt`: `172.726` at `49.0`) |
| P-T | `y_u` replaced by `-y_u` at the grid's last point | G-MONO-T | the last step falls |
| P-G | `g* = 106.75` in the loop | G-PIN-J | `K`, `n*` and `r` leave the printed strings |
| P-A | `r` formed from `n' / a` in place of `n'` at `a = 2` | G-PIN-A | `r` leaves `0.57081` by a factor near `2` |
| P-K | the kernel's root perturbed in its last bit | G-KREF | one bit differs |
| P-H | the host's joining constant with `v = 246` | G-ARITH | the horizon moves by `(174 / 246)^4` |
| P-R | the root replaced by `1.01 n'` | G-RES | above `1e-4`, printed |
| P-C | the stop at `1e-1` | G-CONV | the further pass moves `r` by more than `1e-6`, printed |
| P-J | the read points' `r_c` at `a = 1` and `a = 2` exchanged | G-MONO-J | the order rises |
| P-E | `r_c` at one edge replaced by `1 + e_J / 2` | G-EDGE-J | inside its margin |

## 5. Staked, before the read

The drafter's scaling and the reviewer's, from the record's tables and nothing else: `tan_beta_H(1000)` near `49.26`;
`m_t(1000)` near `173.26` GeV, `0.69` GeV and `0.40 %` above the measured value; the window's three values `172.65` to
`173.35`, so `lo` near `167.5` and `hi` near `178.6`. `r_c(y_H, 1)` near `1.75`; the open loop's slope in `a`
(CELL-WIDTH-1, `r` as `a^-1.756`) puts `r_c(y_H, 1.23667)` near `1.21`, and the closed loop is steeper (a smaller `r` raises
`m`, so `K`, so `n'`), which the drafter's estimate from RANK-JOIN-1's grid puts near `1.05`.

**Forecast: T-MET and J-WIDE**, with `r_c(y_H, 1.23667)` between `1.05` and `1.21`.

## 6. Outcomes: one branch for each line

**Line T**, over the window:

| branch | condition |
|---|---|
| T-NOT-READ | G-PIN-M or G-MONO-T red, or an `Err` in a bisection |
| T-MET | `hi >= 172.28` and `lo <= 172.86` |
| T-HIGH | `lo > 172.86` |
| T-LOW | `hi < 172.28` |

**Line J**, at the bar's two edges:

| branch | condition |
|---|---|
| J-NOT-READ | any line-J gate red (a NO-ROOT pass and a loop that does not contract are G-CONV's and G-MONO-J's) |
| J-NARROW | `r_c(y_H, 1.08333) < 1` |
| J-WIDE | `r_c(y_H, 1.23667) > 1` |
| J-IN | `r_c(y_H, 1.08333) >= 1 >= r_c(y_H, 1.23667)` |

Under G-MONO-J the last three are exclusive, and with J-NOT-READ they are every case.

Printed beside each line and deciding no branch: `tan_beta_H` and `m_t` at each window point, the bare band, `m_t(1000) -
172.57` in GeV and per cent, and that difference over `0.29`; the record's `174.787` at tan beta 50 and `178.5` at `51.9`
under the same rule; at each read point `K`, `n'`, `T*`, `q`, `e_J`, the lightest neutrino and the sum; `a_x`; RANK-JOIN-1's
`181.0` GeV over `174 y_H`, which is `1.80`; FRAME-JOIN-1's reader figure `0.535`.

## 7. What each outcome states, and what is owed beside it

- **T-MET:** at `y_U = 1 / sqrt 3` the engine's top lies on the measured one inside MASSES-1's bar, over the partner window,
  with no tan beta chosen.
- **T-HIGH or T-LOW:** it does not, inside the window; the printed `m_t(m_S)` say by how much at its three points.
- **J-IN:** with the reader at `y_U = 1 / sqrt 3` and the unit Dirac coupling, the closed loop lands on the measured horizon
  at a cell inside campaign 38's interval.
- **J-NARROW or J-WIDE:** it lands on the measured horizon at a cell outside that interval, on the side the branch names, at
  the printed `a_x`.
- **Owed beside every outcome, as a derivation (campaign 130):** which word is read as one copy. `ThirdShare` proves that one
  copy holds a third of the read and the class the whole. H reads the charged heavy family's squared coupling as the copy's
  share and the heavy neutral state's as the whole. KEYSTONE-1's point 3 puts every word of the heavy family on one class at
  one rate, and `Forced.lean` (lines 46 to 49) puts the electron and the neutrino on the one corner that does not turn; the
  derivation has to say what in the walk separates the neutral word's read from the charged words'. This stake reads H's
  two numbers and proves no part of that.
- **Not read here:** RANK-JOIN-1's factor at H's point. Its `1.731` was read at tan beta 50 with the reader at `0.535`.

misfits: M-SOLVED-THEN-PREDICTED, M-BAR-FROM-THE-READ, M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR,
M-OPTIMUM-AS-VALUE, M-THIRDS, M-LOOP-BLIND, M-BARE-CHARGE, M-COND-PROBE

- M-SOLVED-THEN-PREDICTED: `y_H` is a number fixed here before either engine is run at it; tan beta is solved from the tau,
  and the top and the horizon are read after it. The record's figures in view, `sqrt 3` among them, are listed at the top.
- M-BAR-FROM-THE-READ: line T's bar is MASSES-1's `band` and `overlaps`, in the engine before this stake; line J's bar is
  campaign 38's interval, on the record before this stake. Neither takes a term from this run. `e_J` takes `q` from the run
  and guards an edge only; it moves no bar.
- M-CONTROL-CANNOT-FAIL, M-PLANT-OBS: each gate has a plant with its failing number (section 4). Line T's bar fails for a
  coupling whose top leaves `172.57` by more than `3 %`: the record's own `178.5` GeV at tan beta `51.9` reads T-HIGH under it.
- M-OPTIMUM-AS-VALUE: no fit is made. `a_x` is an interpolation printed beside; the branches read `r_c` at two fixed points.
- The regime: every number is at the reader of section 2, `g* = 228.75`, the supersymmetric content, the partner scale stated
  with it, and the masses engine's regime as section 2 states it.
- M-PLANT-SECTOR: the carrier is two engines, and each plant acts in the sector its gate reads: P-M1, P-M2 and P-T in the
  masses engine's running; P-G, P-A, P-K, P-R, P-C, P-J and P-E in the walk's root and the closed loop; P-H in the host's
  closed forms. Each is nonzero there by the failing number of section 4.
- M-LOOP-BLIND: "the closed loop" is the fixed-point iteration of `join52.rs`; no loop marginal of a circuit or a diagram is
  read.
- M-BARE-CHARGE: "the charged family" names the heavy family's charged words; no bare charge is read.
- M-COND-PROBE: no read is conditioned on another's outcome; lines T and J each take their branch from their own numbers.
- M-THIRDS: the stake reads no third of the spine's closed group and no lone word's charge. The third here is the copy's
  share of the read's rate (`ThirdShare.copy_holds_third`), and that the charged family holds it is H, the hypothesis.

witness: `CIRISHolon.Locks.J_sq` (on this branch); beside it, on `origin/main` at `a0a76a5f`,
`CIRISHolon.Locks.rate_rank_one`, `CIRISHolon.Locks.rate_class_vector` and `CIRISHolon.ForcedThree.three_copies`, and on
branch `lean/third`, `CIRISHolon.ThirdShare.copy_holds_third`

## What the review changed

One review, `third_join1_prefreeze/REVIEW.md`. Each item, and what was done.

| item | the review's point | what changed |
|---|---|---|
| B1 | H put the tau at the whole while both lines read the tau at `y_H` | H is restated as two numbers, the engine's `y_U` and the unit Dirac coupling; the reading by copies and corners is moved whole into section 7 as owed, with the tension named there once |
| B2 | the Lean citations did not say what section 0 said | section 0 lists each theorem with only what it proves; `step3_thirds` and `corner_alone` are named as not read; the third is `Locks.rate` and `ThirdShare`; the witness line names where each file is; `sqrt 3` in view is disclosed in the header |
| B3 | line T's bar decided the branch and was not derived | the bar is MASSES-1's own `band` and `overlaps`, with the engine's `3 %`, cited to its lines; the bare difference and its ratio to `0.29` are printed beside |
| B4 | line J's branches overlapped and left cases unassigned | line J is decided at the bar's two edges; G-MONO-J makes the three branches exclusive; NO-ROOT, a red G-CONV and a loop that does not contract are J-NOT-READ; `a_x` decides nothing |
| B5 | a pin on a rounding edge; pins at fewer figures than the files; no derived tolerance from kernel to platform | pins are the run files' own strings; each is read in platform mode against the banked string and in kernel mode bit for bit against the referee |
| B6 | G-ARITH had no referee at a read point | `lanew_ref arith_at` is named with its arguments and its four outputs, and the 12 figures are derived |
| B7 | section 7 stated what neither line reads | each outcome states its own read; the sentence joining campaigns 130 and 136 is removed; the unit Dirac coupling is stated as held by the loop |
| F1 | P-M's failing number was wrong; the second pin row had no plant | P-M1 carries the file's numbers; P-M2 is added |
| F2 | P-R's number; P-C turned no gate red | P-R reads "above `1e-4`, printed"; G-CONV takes one further pass, which P-C fails |
| F3 | the root's uniqueness; the bisection's length; an `Err` | G-MONO-T with its plant; 45 halvings or the midpoint at an end; an `Err` is T-NOT-READ |
| F4 | the window's regime | stated with the window |
| F5 | the masses engine's regime | stated in section 2 |
| F6 | `sin^2 beta` | held at `0.9996`, stated |
| F7 | the reader's convention; lane W's drawn domain | `join52.rs`'s convention is stated and FRAME-JOIN-1's figure printed beside; G-KREF reads every read point against the kernel-mode referee |
| F8 | citations off the branch | the cell's interval and `ForcedThree` are cited to `origin/main` at `a0a76a5f` |
| F9 | G-RES's margin through the fixed point | `q` and `e_J = 2e-4 / (1 - q)` are defined and gate the edges |
| F10 | G-EDGE on `pull_T` | removed; line T's bar is the engine's rule and its numbers are deterministic |
| F11 | which top mass is compared | stated as MASSES-1 compares it, with the regime |
| N1 | the closed loop is steeper in `a` than the open one | carried into the forecast of section 5 |
| N2 | RANK-JOIN-1's factor at `y_H` would be `1.80` | printed beside |
| N3 | the cost of 40 halvings | the bisection is gone; four closed loops are read |
| N4 | prior art | credited in the header; `PRIOR_ART.md` C28b's "staked, not yet read" is the research lead's to change |
