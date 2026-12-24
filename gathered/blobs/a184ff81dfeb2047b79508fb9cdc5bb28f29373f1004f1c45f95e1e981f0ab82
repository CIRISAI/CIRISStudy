# FIRST-HEAT-2 stake: what the excess runs from

Campaign 117 of `CAMPAIGNS.md` (with 55, 74, 80 and 118); question 4 of `STEELMAN.md` ("The first
heat"). Written 2026-12-06, after `FIRST_HEAT1_RESULTS.md`, `FIRST_HEAT1_AMEND1.md` and
`FIRST_HEAT1_AMEND1_RESULTS.md` (FH4 read). Reviewed once (`open2/review2/FIRST_HEAT2_REVIEW.md`,
verdict "freeze after these fixes"); every finding is applied below and listed in "What the review
changed". To be committed alone, before any code. No walk has been run for this stake. Numbers marked
**[arithmetic]** are seconds of `python3 -P` done while drafting and re-derived by the reviewer; the
instrument recomputes each in Rust before any read. Arithmetic on the two-flavour toy's walk and on
textbook cosmology; the walk's size is transferred to the universe no further than FRAME-JOIN-1
already transfers it.

## The question

The research lead's words: "The question is not 'does not run from a bath alone', it is 'what does
it run from?'"

The mechanism makes the excess from a heavy state at `M = T*`: `1.8767e16` GeV at one Planck length
per cell, `6.4268e15` GeV at the measured width `3.53` (tan beta 50, `CELL_WIDTH1_RESULTS.md`). It
works from the record's thermal start: `z0 = M/T = 0.01` with the heavy states at equilibrium, **a
bath at `100 T*`**. FIRST-HEAT-1 read that from the reheating ceiling a bath alone does not make the
measured excess (FH1, B3 on all eight rows), an empty start reverses its sign (FH2), and at the
measured width an injection of `1.17` to `1.77` equilibrium numbers of heavy states does make it, in
the model (FH4, N1).

**The ceiling.** `T_max = 4.78e15` GeV is the hottest bath that instant reheating after inflation
allows given `r < 0.036` (BICEP/Keck, arXiv:2110.00483, pivot `0.05 Mpc^-1`) and
`ln(1e10 A_s) = 3.044 +- 0.014` (Planck 2018 VI, arXiv:1807.06209, Tables 1 and 2, TT,TE,EE+lowE+
lensing), at `g* = 228.75`. The record rounds it to `4.8e15`; the record's `z0 = 3.910` and `1.339`
use the rounded value and are kept where they name FIRST-HEAT-1's cells. The `A_s` uncertainty moves
`T_max` by `+-0.35 %` (`4.765e15` to `4.799e15`). With `r < 0.032` (Tristram et al.,
arXiv:2112.07961, Eq. 7, pivot `0.05 Mpc^-1`), `T_max = 4.64e15`, carried as a labelled reading.

`T_max` rests on five assumptions, named so each can be tested:

- **(i)** tensor modes obey general relativity's vacuum formula at horizon exit,
  `P_t = 2 H^2 / (pi^2 M_red^2)`;
- **(ii)** they start in the Bunch-Davies vacuum;
- **(iii)** the null energy condition holds, so `H` does not grow between the pivot's exit and the
  bath;
- **(iv)** the pivot's tensors are made before the bath (an epoch of superhorizon growth precedes
  the hot era);
- **(v)** GR's Friedmann equation holds in both epochs.

Under (i) to (v), a bath at temperature `T` implies `r >= r_equiv(T) = 0.036 (T/T_max)^4`, because
`r` is proportional to `V` at exit and `V >= 3 M_red^2 H_bath^2`, proportional to `T^4`.
**[arithmetic]**

| width | bath at `T*` | bath at the record's start, `100 T*` |
|---|---|---|
| `a = 1` | `T*/T_max = 3.925` (`3.910` at `4.8e15`); `r_equiv = 8.54`; `S_req = (T_max/T)^4 = 4.2e-3` | `T = 1.877e18`; `r_equiv = 8.5e8`; `S_req = 4.2e-11`; `rho^{1/4} = 5.5e18` GeV, **above `M_red = 2.44e18` GeV** |
| `a = 3.53` | `1.344`; `r_equiv = 0.117`; `S_req = 0.31` | `T = 6.43e17`; `r_equiv = 1.2e7`; `S_req = 3.1e-9`; `rho^{1/4} = 1.9e18` GeV, `0.78 M_red` |

The `T*` column is the bath at the heavy mass; it is **not** the record's start. FH1 and FH2 show the
frame's excess depends on its start, so the bath the record's mechanism actually needs is the
`100 T*` column. At `a = 1` that bath is denser than the Planck density: the start the mechanism
needs is a bath at the Planck scale.

## The candidates, smallest decisive first

| order | candidate | what decides it | what it costs | state at freeze |
|---|---|---|---|---|
| 1 | **D. The frame spacing** | a ruling from the record's definition of a frame (D0), then one control table (D1) | D0: no compute. D1: one table on `edges_lin` | D0 decidable now from the record's text |
| 2 | **C. A non-thermal source** | FH4's read requirements against the yield of each named source | arithmetic only | FH4 read (`FIRST_HEAT1_AMEND1_RESULTS.md`): N1 at `a = 3.53` for `K = 2.864`, `11.43`; N2 at `a = 1`; NOT READ at `K = 55.24`, `64.2`. C1 to C3 arithmetic can run now |
| 3 | **E. The lightest (and middle) of a hierarchical heavy spectrum** | E1: direct walk cells at `K = 64.2` (lightest) and `K = 11.43` (middle) against the `A` the fixed point needs; E2: the overlap that sets the washout | E1: 15 distinct `kappa` cells (and the middle state's) x 2 starts x 3 rungs (64/128/256); rung 256 has not been run on this ladder before. E2: closed form, once the overlap is stated | E1 runnable; E2 needs a stated Dirac flavour structure |
| 4 | **A and B, one question at the Planck scale.** A: the walk's own first frame as the start. B: the frame's epoch in place of inflation (campaign 55, arm b) | B: the tensor power the frame's early epoch leaves at the pivot. A takes B's branch at the same width | B needs a stated early history and a tensor sector on the walk; neither exists | **B-BLOCKED today**, recorded at freeze; A therefore cannot be A-STANDS today |
| reported | **F. Step order against the CP phase** | whether any measurable quantity separates them for the same spectrum | F0 is an identity with a seconds-long check | reported, not staked as a run; F0 may be staked |

D is first because a ruling with no compute decides whether FIRST-HEAT-1's reversal is read on the
frame's own ladder. C is second because its requirement is already read; what is left is arithmetic.
E is third: runnable, decisive, and expected to fall short by more than two orders of magnitude. A
and B are the crux and are blocked: the record's start is a bath at the Planck scale, which is the
walk's first frame, and whether the CMB allows that bath is a question the record cannot yet compute.

---

## Candidate D: which frame spacing the walk fixes

**Mechanism.** The order excess is `D = sum_k delta_k rho_k`, first order in how fast the frame width
changes in `z` (`CONST_TAU_WALK.md` S1 to S3; `OBJECT.md` item 4). Its sign and size are set by how
the frame's duration maps to `z`, so the ladder is part of the model.

| ladder | frame width | `delta_k` | first-order excess | physical meaning |
|---|---|---|---|---|
| `edges_tau` | fixed in proper time; `n(z) = n_M z^2` in a radiation era | `-1/n(z)` | `-Int rho z^-2`; positive net with lepton = ER | a cell of fixed physical size (`a` Planck lengths), a frame of `a` Planck times |
| `edges_lin` | fixed in `z`; in a radiation era `z ~ a(t) ~ eta` (conformal time) | `0` | exactly zero at first order (S2: `D = 0.0` at every rung, 12 of 12 cells) | a comoving cell, light one comoving cell per frame |
| `edges_geo` | fixed per e-fold | `+1/n` | `c/n`; negative net with lepton = ER | no frame statement on the record; a numerical ladder |

**What the record says.** `OBJECT.md` item 1: "One frame is the Planck time `5.39e-44` s, one cell
the Planck length". `CELL_WIDTH1_STAKE.md` line 14: "A cell is `a` Planck lengths and a frame is `a`
Planck times; light moves one cell per frame." `n'` counts Planck times per Hubble time; the horizon
`N = 1.026e61` is counted in cells of fixed size; `CONST_TAU_WALK.md` is "the Planck-time walk". A
comoving lattice would not count the horizon in fixed cells.

**Why it is ruled and not assumed.** The paper-6 reviewer (`review_paper6/REVIEW.md`, major 3) found
the zero start can keep the thermal sign on `edges_geo` (`+6.69` at `K = 55.24`, `kappa = 0.5`,
`p = 0.3`; `+0.72` at `K = 10`). A comoving reading of "one cell per frame" gives `edges_lin` and no
first-order excess on any start. `n(z) = n_M z^2` holds only in a radiation era.

**D0, the ruling (committed alone, before any run).** Exactly one, the first that applies:

| branch | condition |
|---|---|
| **D-OPEN** | record statements conflict on proper against comoving duration, or are silent. The research lead decides the spacing before any run of this stake; meanwhile every staked number is computed on `edges_tau` and `edges_geo` side by side and neither column is read as the verdict |
| **D-LIN** | a record statement requires comoving cells and none conflicts. The walk's excess is zero at first order on every start, and the mechanism itself owes a second-order account |
| **D-TAU** | the record's definitions are consistent with fixed proper duration and with no other spacing. FIRST-HEAT-1's reversal is then read on the frame's own ladder, under the record's sector assignment (lepton = ER), which `review_paper6/REVIEW.md` major 2 names a convention; the geometric-ladder numbers concern a ladder the frame does not use |

**D1, the zero-start control on `edges_lin`.** At FH2's two cells (`K = 2.864`; `kappa = 0.03582`,
`z0 = 3.910`; `kappa = 0.10460`, `z0 = 1.339`) and at `z0 = 0.01`, thermal and empty starts, the net
on `edges_lin(n_L)`, `n_L = 32, 64, 128`. Branches, exactly one per cell and start: **FLAT** if
`|coef_lin| <= e(A_tau) |A_tau|` at the same cell and start, where `coef_lin` is the Richardson
coefficient of `n_L x net` and `e` is G6's measured Richardson error on `edges_tau`; otherwise
**NOT FLAT**, with its number.

**Gates.**

- **G-D1.** `edges_lin` with the thermal start reproduces S2's `D = 0.0` exactly at the 12 recorded
  cells. *Plant:* one interior `edges_lin` frame (at `z ~ 1`) widened by `1/n_L` must give `D != 0`
  at every S2 cell. (A full frame past `Z1` cannot convict: at `Z1 = 60` the washout is about
  `5e-21`, below one ulp of `0.5`.)
- **G-D2.** `edges_tau` at FH2's cells reproduces FIRST-HEAT-1's `A_late` and `A_th` to the digits
  printed, at rungs 32, 64, 128. *Plant:* `edges_geo` in its place must miss.

**Owed before it runs.** Only the ruling, and a ladder argument in the existing example.

---

## Candidate C: a non-thermal source of heavy states

**Mechanism.** Something other than the bath puts heavy states in at the reheating ceiling, and the
walk washes out what it must. FIRST-HEAT-1 showed `A(N_i) = A_0 + N_i A_1` exactly (G5), so the
requirement is one number per row.

**The requirements C grades against (read, not set here).** FH4 (`FIRST_HEAT1_AMEND1_RESULTS.md`):

| `K` | width | `N_req` (heavy neutrino plus partner, units of `N_eq(0)`) | `f_peak` | FH4 branch |
|---|---|---|---|---|
| `2.864` | `a = 1` | `4.46` | `0.085` | N2 |
| `2.864` | `a = 3.53` | `1.17` | `0.0076` | N1 |
| `11.43` | `a = 1` | `5.02` | `0.117` | N2 |
| `11.43` | `a = 3.53` | `1.77` | `0.014` | N1 |
| `55.24`, `64.2` | both | | | NOT READ (G6) |

These are FIRST-HEAT-1's numbers. This stake adds only whether a named source supplies them, at
`T_RH = T_max` (the only start at which FH4 has `N_req`), with the sign FH4 requires.

**The sources, each with its bar.**

- **C1, perturbative decay of a named field.** Bar: a named field, its mass, its energy density at
  most `V` of the bound, and its decay width, giving at least `N_req` at `T_RH = T_max` with
  `m_phi > 2M` (Asaka, Hamaguchi, Kawasaki and Yanagida, hep-ph/9906366, Eq. 9; yield
  `n_N/s = (3/2) B_r T_RH / m_phi`). **[arithmetic]** At `m_phi = 2M`, `B_r = 1`, the yield is `52`
  (`a = 1`) and `153` (`a = 3.53`) in units of `N_eq(0)`, so the yield is not the obstacle; the field
  is.
  - *The inflaton:* slow roll needs it light against `H_inf <= 4.70e13` GeV; `2M` is `798` (`a = 1`)
    and `273` (`a = 3.53`) times `H_inf`. **CLOSED** for the inflaton.
  - *A field other than the inflaton (a modulus):* bound by neither; **UNPRICED** until a field is
    named. The record names none.
- **C2, gravitational production at the end of the epoch.** **[arithmetic]** `M/H_inf >= 399`
  (`a = 1`) and `137` (`a = 3.53`). Chung, Kolb and Riotto (hep-ph/9802238; abstract and search
  snippets only) give efficient production at `0.04 <~ M/H <~ 2`; the suppression law above that is
  not read. Bar: production at `M/H_inf >= 137` with the suppression law read from the body of
  hep-ph/9802238 reaching `N_req`. Until that body is read, **UNPRICED**.
- **C3, preheating.** Giudice, Peloso, Riotto and Tkachev (hep-ph/9905242, read in part): fermions up
  to `1e17` to `1e18` GeV, `rho_X/rho ~ g^2/(3 pi^2)`. Bar: a coupling `g <= 1` (or the stated
  perturbative limit) gives `f_peak` and `N_req` with the sign FH4 requires. The sign and the
  spectrum of preheating's heavy states are not computed anywhere on the record, so until they are,
  **UNPRICED**.

**Branches, exactly one per row, the first that applies.**

| branch | condition |
|---|---|
| **C-NOT-READ** | FH4 is NOT READ on the row |
| **C-NONE** | FH4 is N3 on the row |
| **C-OUT** | FH4 is N2 on the row: a source outside the walk's radiation-era regime; the walk would have to be rerun with the source's `H(z)` |
| **C-OPEN(source)** | FH4 is N1 and at least one source meets its bar; the source is named with its mass or coupling |
| **C-CLOSED** | FH4 is N1 and every source is CLOSED |
| **C-UNPRICED** | FH4 is N1, no source OPEN, and at least one source has no computed yield; each is named |

As read: **C-OUT at `a = 1`** (both `K`); **C-NOT-READ** at `K = 55.24` and `64.2`. At `a = 3.53` the
expected branch is **C-UNPRICED** (inflaton CLOSED; modulus, C2 and C3 UNPRICED). C-OPEN means "a
stated source can supply the required number in the decays-and-inverse-decays model", not that the
source exists in the frame.

**Gates.** G-C1: each source yield, in `N_eq(0)` units, reproduces its cited paper's number at one
published point. *Plant:* the sneutrino counted at boson number (`5.664e-3`, `+17 %`) in place of the
record's equal-number convention must move the yield by that factor.

**Owed before it runs.** For C1 a named field; for C2 the body of hep-ph/9802238; for C3 the sign and
spectrum. The record names no field whose decay ends a fast epoch, and no fast epoch (see B).

---

## Candidate E: the lightest and middle states of a hierarchical heavy spectrum

**Disclosure first.** Proposed by the session lead after FIRST-HEAT-1's read, with every FH1 and FH2
number seen, and after the proposer had read `first_heat1/RUN_tables_2_and_read.txt`, which prints
the `K = 64.2` FH1 maxima and FH3 ratios. E1's bath-filled value already exists, unread, in
`first_heat1/table_m3.txt`: by G5 it is `A_0 + N_eq(z_s) A_1`, interpolated between the `z0 = 0.1`
and `0.25` columns near `kappa = 0.802`; those cells failed G6 at rungs 32 to 128, so the value is not
a read. The drafter has not opened it. **The bar does not use any `K = 64.2` walk value**: it is
`n' eta / (a d)`, from `n'` and the record's root.

**Mechanism.** With one Dirac mass for all three heavy states, the seesaw `m_i = m_D^2 / M_i` makes
the heavy spectrum the inverse of the light one, so the lightest heavy state pairs with the heaviest
light neutrino. That state, and the middle one, sit below `T_max`, with one added assumption, stated
below.

**Which heavy state the record has used.** The heaviest. FRAME-JOIN-1 R2 (`FRAME_JOIN1_STAKE.md`
line 42): the joining relation is a seesaw mass with unit Dirac Yukawa, `m1 = v^2/M*`, identified with
the lightest light neutrino, so the state that sets `M* = T*` has `m~ = m1`, `K = 2.864`. The `m2` row
(`K = 11.43`) was a labelled secondary; the `m3` row (`K = 64.2`) was not run there. The excess, `T*`,
`n*` and the joining relation are tied to that one state.

**The one-Dirac-mass assumption, a choice.** The record fixes one Dirac mass only for the state the
join reads (JOIN-INPUTS-1: `m_D` from `172.4` to `243.8` GeV for that state). Giving the other two the
same `m_D` is this stake's choice, made to define E; nothing on the record requires it. Hierarchical
Dirac masses (as for the up quarks in SO(10)) give a different spectrum, and E as stated does not
arise. The light-mass ratios are NU-GAPS-1's frozen rule, `1 : 4 : 22.3923` (`NU_GAPS1_STAKE.md` R1;
`4.002` is the value from the measured smaller gap), untested against a measurement.

**The spectrum. [arithmetic]** With `M1 = 1.8767e16` GeV (`a = 1`): `m_D = (m1 M1)^(1/2) = 205.1` GeV,
inside JOIN-INPUTS-1's band.

| state | light partner | `K` (record column) | `M` (GeV) | `M / T_max` | `n'` at `T = M` | `kappa` | `A` the fixed point needs, `n' eta / (a d)` |
|---|---|---|---|---|---|---|---|
| heaviest (the record's) | `m1` | `2.864` | `1.877e16` | `3.925` | `1.686e4` | `0.0358` | `1.153e-3` (the record's root) |
| middle | `m2` | `11.43` | `4.692e15` | `0.981` | `2.697e5` | `0.143` | `1.845e-2` |
| lightest | `m3` | `64.2` | `8.381e14` | `0.175` | `8.452e6` | `0.802` | `0.578` |

At the measured width (`M1 = 6.4268e15`), `m_D = 120.0` GeV, **outside** JOIN-INPUTS-1's band; the
lightest is `2.870e14` GeV, `kappa = 2.34`, and needs `A = 1.40`. E is staked at `a = 1`; `a = 3.53` is
a labelled reading.

**What changes if a lighter state makes the excess.**

1. **The size.** `eta = a d |A| / n'` with `n' = M_Pl^2/(h M^2)`: moving the excess down by a factor
   `22.39` in mass multiplies `n'` by `501`, so the walk must return `A = 0.578` at `kappa = 0.802`.
   Against the strong-washout `edges_tau` maximum (`1.62e-3` at `K = 46`) that is about `360` short;
   the middle state needs about `5` times the `K = 10` maximum (`3.53e-3`). **Expected: E-SHORT on
   both, by more than two orders for the lightest and by about five for the middle.**
2. **The joining relation.** The join reads `M* = v^2/m1`, the heaviest state; if a lighter state makes
   the excess, `n*` in `N n* = sqrt(3/8 pi)(M_Pl/v)^4/h` is taken at a different state from `M*`. E1
   reads the excess only; the join under E is owed and named.
3. **The fixed point moved onto the lightest state (E-a, labelled).** **[arithmetic, a proxy on the
   `K = 46` table of `CONST_TAU_WALK.md` with `A ~ kappa^0.85`, not the walk at `K = 64.2`]** It puts
   that state near `3.4e16` GeV (`7.1 T_max`), `M1 ~ 7.6e17` GeV, `m_D ~ 1.3e3` GeV, outside the band.

**E1, the quantity.** `Q_E = a (d/eta) s A(K, kappa, z0) / n'` at each lower state, two starts:

- **injected at equilibrium:** `N_i = N_eq(z_s)` at `z0 = M/T_max`, FH4's arm. The record's own
  Boltzmann equation does not put the state there from the bath: from an empty start at `z0 = 0.175`
  and `K = 64.2`, the relaxation `Int D dz`, with `D ~ K z^2/2`, reaches 1 only at `z ~ 0.46`. This
  start is the assumption the record already names ("a source that puts heavy states in at
  equilibrium is what the thermal start already assumes", `FIRST_HEAT1_RESULTS.md`, owed item 2);
- **empty:** `N_i = 0`, the dynamical start. It is **not staked again**: FH1's `K = 64.2` and
  `K = 11.43` rows already contain these cells on their `n'` curves (FH1 ties `z0 = M/T_max`) and read
  **B3** under amendment 1. E1 reports the direct value beside FH1's read.

**The bar.** `Q_E >= 0.9977` (FH1's edge), that is `s A >= 0.5767` (lightest) and `1.840e-2`
(middle) at the primary inputs. Band corners and labelled readings as in `FIRST_HEAT1_STAKE.md`: `y`
in `{0.465, 0.535, 0.615}`, `d` in `{d/1.15, d, 1.15 d}`; labelled tan beta 45/55 and `c` in
`{2c, 3c}`. Every corner and reading is a direct cell; there is no interpolation.

**Branches, staked on the injected start, per state; exactly one, the first that applies.** NOT READ
applies if the primary cell fails G-E2. A corner or reading that fails G-E2 is excluded from E-BAND,
E-LABELLED and E-SHORT, and is named.

| branch | condition |
|---|---|
| **NOT READ** | the primary cell fails G-E2 |
| **E-RUNS** (decays and inverse decays only; `Delta L = 2` omitted; E2 not applied) | `Q_E >= 0.9977` at the primary inputs |
| **E-BAND** | below at the primary, `>= 0.9977` at one of the nine band corners |
| **E-LABELLED** | below at all read corners, `>= 0.9977` at a read labelled reading (named) |
| **E-SHORT** | below at every read corner and reading; `1/Q_E` at the most favourable is reported if `Q_E > 0`; if `Q_E <= 0` everywhere, "the state leaves no matter-sign excess at its own mass" |

Reported beside: `a = 3.53`; the empty start; E-a's fixed point from the walk (if FIRST-HEAT-1's FH3
roots at `K = 64.2` are used, they are cited, not recomputed).

**E2, the lightest state's washout of the heaviest state's excess (named; set by an overlap the
record does not fix).** In the one-flavour (aligned) limit the factor is
`exp(-3 pi K/8) = exp(-75.6)` at `K = 64.2` (and `exp(-13.5)` from the middle state). This is the
record's own washout `W = (K/4) z^3 K1(z)` integrated over `z` (`Int_0^inf z^3 K1 dz = 3 pi/2`), and the
form of Blanchet and Di Bari, arXiv:1211.0512, Eq. (23); flavoured, Di Bari and Riotto,
arXiv:0809.2285, Eq. (21). Under the one-Dirac-mass assumption the three states couple to mutually
orthogonal lepton directions, and at `T >~ 1e12` GeV an asymmetry orthogonal to the washing state's
direction is protected (Engelhard, Grossman, Nardi and Nir, hep-ph/0612187, Eq. 13: "since l0 is
orthogonal to l1, y_l0 is protected against N1 washouts"; Eq. 16 for spectators), so the factor is
about 1. E2 is set by the overlap `|<l_heavy | l_light>|^2`, which the record does not fix: JOIN-INPUTS-1
fixes one Dirac mass, not its flavour structure, and the toy's `p` is the flavour content of one
state's decays, not that overlap. **A stated Dirac flavour structure is owed before E2 has a
number**; both limits are closed form from the record's `W`.

**Gates and plants.**

- **G-E1, the cell is the record's cell**, run at the record's rungs 32, 64, 128: the direct cell at
  `K = 2.864`, `kappa = 0.03582`, `z0 = 3.910` reproduces FH2's `A_late = -1.899e-5`, and the thermal
  start at `Z0` gives `A_th = +1.153e-3`, to the digits printed. *Plant:* `K = 64.2` passed where
  `2.864` is asked must miss.
- **G-E2, convergence at strong washout.** The E cells run at `n_M = 64, 128, 256` and must meet G6's
  rule (order in `[0.98, 1.05]`, `|R(256) - R(128)|/|A| <= 0.01`); the order range is the record's,
  padded by hand, as G6 says. *Plant:* a ladder labelled `64, 128, 256` but built at `64, 128, 512`
  must fail.
- **G-E3, the seesaw arithmetic.** The instrument recomputes `m_D`, the three masses, `z0`, `n'` and
  `kappa` from `m1`, the rule and `M1`, and reproduces the table to four figures. *Plant:* the heavy
  states paired directly (`M_i` proportional to `m_i`, so `M3 = 22.39 M1`) must fail.
- **G-E4, linearity at the E cell.** The direct injected-start cell equals `A_0 + N_eq(z_s) A_1` from
  two direct runs at the same rungs within `b` (G5's per-cell rounding bound). *Plant:* `N_eq` taken at
  `Z0 = 0.01` in place of `z_s` must miss.

**Owed before it runs.** Nothing new for E1: the cells are built from `first_heat.rs`'s public pieces
with a `cell` argument at chosen rungs.

**Honest note.** E1 is decisive and expected E-SHORT, because the frame's excess falls as `M^2`. What
E shows without a run: the one-Dirac-mass structure that defines E also makes the textbook CP
asymmetry zero (F0), protects the heaviest state's excess from the lighter states' washout, and, in
the same orthogonal structure, may soften the `Delta L = 2` washout of the record's excess (named
under "Outside this stake").

---

## Candidates A and B: one question at the Planck scale

**What the review made plain.** The record's thermal start is a bath at `100 T*`. **[arithmetic]** In
a radiation era the first frame (`t = a t_Pl`) has `T = M_Pl/sqrt(2 h a)`: `1.723e18` GeV at `a = 1`
(`z = 0.0109`) and `9.17e17` GeV at `a = 3.53` (`z = 0.0070`). This is an identity,
`z_first = sqrt(2a/n')`: the record's start `z0 = 0.01` falls `0.84` frames after `t = 0` at `a = 1`
and `7.2` frames at `a = 3.53`. **The start the mechanism needs is a bath at the Planck scale, which
is the walk's first frame.** So A ("the first frame gives the start") and B ("is that bath allowed")
are one question, and A takes B's branch at the same width.

### A: the walk's own first frame

**Mechanism.** If the walk starts with every mode populated alike, the heavy states (`M << T`) start
at the relativistic equilibrium number `N_eq(0) = 1`, the record's start.

**What it is and is not.** It is an initial condition, not equilibration: nothing equilibrates at
the first frame. Gauge interactions reach `Gamma/H = 1` only below about `8e14` GeV (`alpha = 1/25`);
gravitational `Gamma/H ~ (T/M_Pl)^3` is `2.8e-3` at the first frame, so gravitons never thermalise
dynamically and their thermal start is also an initial condition; the heavy states' own washout is
`W ~ K z^2/4 = 7e-5` at `z = 0.01`, `K = 2.864`. The radiation law and `n(z) = n_M z^2` have no footing
at `rho > M_red^4`, which the `a = 1` start exceeds: this is a price in a regime, stated as such. On a
lattice with a Planck cutoff, equal occupation per mode is an infinite-temperature state; it reduces
to `N_eq(0)` per degree of freedom only in the relativistic limit. The pre-frame rulings allow the
ladder to start at the Planck cell; they do not give the initial state.

**The quantities.**

1. The first-frame `T` and `z` above.
2. The walk from that start: the record's walk with `z_s = 0.0109` (and `0.0070`) and
   `N_i = N_eq(z_s)`, against the record's `Z0 = 0.01`. Bar: `|A(z_s)/A(Z0) - 1| <= e(A(z_s)) + e(A(Z0))`,
   the measured Richardson errors.
3. What a thermal graviton start predicts: `Delta N_eff = (8/7)(11/4)^(4/3)(3.909/g*s)^(4/3)` =
   `0.0194` at `g*s = 228.75`, `0.0182` with three heavy neutrino superfields (`240`), less if the
   unified theory's heavy fields count; `T_grav = 0.70` K. A prediction, read against a measurement
   only when a bound with a stated uncertainty is opened (`g*s today = 3.909` is from memory and is
   opened before the instrument runs).

**Branches, per width, exactly one, the first that applies.**

| branch | condition |
|---|---|
| **A-DIFFERS** | item 2 fails, reported with its number |
| **A-BLOCKED** | item 2 holds and B at the same width is B-BLOCKED or B-BOUND |
| **A-HOT-OWED** | item 2 holds and B is B-HOT: the start is the first frame; the CMB scalars (`A_s`, `n_s`, phase coherence, adiabaticity, isotropy) are owed by the initial state, campaign 58 |
| **A-STANDS** | item 2 holds and B is B-ESCAPE at the same width: the thermal start is the walk's own first frame |

**At freeze B is B-BLOCKED, so A is at most A-BLOCKED today.**

**Gates.** G-A1: the first-frame `T` reproduces the textbook `t(T)` at `g* = 106.75`. *Plant:*
`t = 1/H` in place of `1/(2H)` must move `z` by `sqrt 2`. G-A2: the walk at `z_s = Z0` reproduces the
record's thermal `A_th` bit for bit. *Plant:* `N_i = 0` must not.

### B: the frame's epoch in place of inflation (campaign 55, arm b)

**Mechanism.** If the early universe is the walk's own epoch and not inflation, the `r` bound reaches
the bath only through the tensor amplitude that epoch leaves at `k* = 0.05 Mpc^-1`. The bound is on
the tensor power, not on the temperature.

**The quantity.** `P_t,frame(k*)` against **[arithmetic]** `P_t,max = 0.036 x A_s = 7.56e-11`. Because
the bound is on `r` with the measured `A_s`, the frame's own scalar spectrum is not needed to apply
it.

**What breaking each assumption would take.** `S_req = (T_max/T)^4`.

| assumption | what the frame's epoch must show | `S_req`, bath at `T*` | `S_req`, the record's start (`100 T*`) |
|---|---|---|---|
| (i) GR's tensor vacuum formula | a walk tensor mode whose vacuum power at exit is below GR's by `S_req` (e.g. a tensor speed `c_T`, with `P_t ~ H^2/c_T`) | `4.2e-3` (`a = 1`), `0.31` (`a = 3.53`) | `4.2e-11`, `3.1e-9` |
| (ii) Bunch-Davies vacuum | an excited (squeezed, non-Bunch-Davies) tensor state whose phase lowers the power below the vacuum's: late-time power `P_BD |alpha_k + beta_k e^{i phi}|^2` with `|alpha|^2 - |beta|^2 = 1`, which can be well below 1 (Ashoorioon, Dimopoulos, Sheikh-Jabbari and Shiu, arXiv:1306.4914, abstract: "for M~20H, such initial states always (substantially) suppress the tensor to scalar ratio"; equation number not read). Thermal and other mixed states only raise it. The state's backreaction must be priced | as for (i) | as for (i) |
| (iii) null energy condition | `H` rising from the pivot's exit to the bath (a bounce or genesis phase) | as for (i) | as for (i) |
| (iv) superhorizon epoch before the bath | **no such epoch**: the walk starts hot at its first frame, and the pivot's tensors are whatever the initial state holds. A thermal-graviton start gives a pivot power of order `k T / M_Pl^2` at the first frame, about `1e-28` (**order of magnitude only**). The bound does not bind | | |
| (v) GR's Friedmann equation | a different `H(rho)` in either epoch | as for (i) | as for (i) |

**The lattice correction is not an escape.** At `T*` the Hubble time is `n' = 1.69e4` frames
(`H/M_Pl = 5.9e-5`). Published short-distance corrections to the tensor spectrum run from order `H/M`
(Easther, Greene, Kinney and Shiu, hep-th/0204129) to order `(H/M)^3` (hep-th/0206149); both from
abstracts and snippets, bodies not read. Neither approaches the factor `237` (bath at `T*`, `a = 1`), let
alone `2.4e10` (the record's start, `a = 1`).

**The cost of route (iv), stated plainly.** A hot start with no superhorizon epoch is not excluded
by the data as such, but it moves the entire scalar sector into the initial state. The CMB requires
adiabatic, Gaussian, nearly scale-invariant curvature perturbations (`n_s = 0.9649 +- 0.0042`, about
8 sigma red of 1; Planck 2018 VI, Eq. 19), coherent on scales that were superhorizon at decoupling.
The large-angle TE anticorrelation "is the signature of adiabatic superhorizon fluctuations at the
time of decoupling" (Peiris et al., astro-ph/0302225, abstract); "models in which fluctuations are
causally produced on sub-horizon scales cannot generate correlations on scales larger than" about 2
degrees (Spergel and Zaldarriaga, astro-ph/9705182, abstract); causal seeds "can be cleanly
distinguished from inflation" (Hu, Spergel and White, astro-ph/9605193, abstract). In a decelerating
history from the first frame the pivot mode is never inside the horizon before decoupling; at the
first frame it spans of order `1e27` Planck lengths against a horizon of one. So `A_s`, `n_s`, the phase
coherence, the adiabaticity and the isotropy of the horizon problem are all owed by the initial state
(campaign 58). That is the whole scalar sector, not a footnote.

**Branches, per width (`a = 1`, `a = 3.53`), exactly one.**

| branch | condition |
|---|---|
| **B-BLOCKED** | the record gives no expansion history before the radiation era and no tensor sector on the walk. **The recorded branch at freeze, at both widths** |
| **B-BOUND** | a stated epoch obeys (i) to (v): `P_t,frame(k*) >= P_t,max`, and the bath the mechanism needs is excluded at that width |
| **B-ESCAPE(route)** | a stated epoch gives `P_t,frame(k*) <= P_t,max` through route (i), (ii), (iii) or (v), with its suppression computed on the walk and, for (ii), the state's backreaction priced |
| **B-HOT** | the walk has no superhorizon epoch (route iv): the bound does not bind; the entire scalar sector is owed (campaign 58) |

**The bar.** `P_t,frame(k*) <= 7.56e-11`, with `A_s`'s uncertainty carried (`T_max` `+-0.35 %`,
`S_req` `+-1.4 %`). Reported across the record's rows: at a bath at `T*`, `T*/T_max` runs from `1.007`
(`a = 3.71`, tan beta 55) to `5.96` (`a = 1`, tan beta 45), so `S_req` runs from `0.97` to `7.9e-4`;
at the record's start each `S_req` is `1e-8` of that. The `r < 0.032` reading (`T_max = 4.64e15`)
is reported beside.

**Gates.** G-B1: the instrument's tensor power for a de Sitter epoch reproduces
`2 H^2/(pi^2 M_red^2)` and returns `T_max = 4.78e15` GeV at `r = 0.036`, `g* = 228.75`. *Plant:* `M_Pl`
in place of `M_red` must change `P_t` by `8 pi` at fixed `H`, and `T_max` by `(8 pi)^{1/2} = 5.01`;
both are checked. G-B2: the pivot's horizon exit is placed by the stated history. *Plant:* a history
with the bath before the pivot's exit must be flagged as route (iv), not scored under (i).

**What is missing in the record to compute B.** The walk has no defined expansion history before the
radiation era. The only expansion laws on the record are the radiation era the walk assumes
(`n(z) = n_M z^2`) and `n/N = tanh(3t/2N)` for the late matter-plus-Lambda universe (`OBJECT.md` item
3; a convergent finding with the standard solution, `PRIOR_ART.md` line 102). There is no tensor mode
on the walk and no vacuum state for one. Campaign 55's arm (b) asks for "the frame's fast-growth
epoch, stated so its tensor amplitude can be computed"; the record does not contain that statement,
so B cannot run until it is written, and writing it is theory, its own stake.

---

## Candidate F (reported, not staked as a run): step order against the CP phase

**The two mechanisms.**

- **Step order (the frame).** `epsilon = 0`. The excess is the first-order difference between
  read-then-evolve and evolve-then-read, `eta = a d |A(K, kappa, z0)| / n'`; it needs a changing read
  (a reader rate `kappa` of `0.03` to `0.5` of the expansion rate, from the tau Yukawa at large tan
  beta) and one heavy state is enough.
- **CP phase (Fukugita and Yanagida; the textbook).** `eta ~ d epsilon kappa_f(K)`, with `epsilon`
  from the interference of tree and one-loop decays, which needs at least two heavy states and a
  complex `(Y^dag Y)_ij`, `i != j`. For hierarchical masses `|epsilon_1| <= (3/16 pi) M_1 (m3 - m1)/v_u^2`
  (Davidson and Ibarra, hep-ph/0202239; the bound's form from memory, not opened).

**For the same spectrum.**

| spectrum | step order | CP phase |
|---|---|---|
| E's, one Dirac mass for all three | the heaviest state with a thermal start gives the measured excess (FRAME-JOIN-1); the lower states are expected short (E1); the heaviest's excess is protected from their washout in the orthogonal structure (E2) | **exactly zero**: equal singular values make `Y^dag Y` proportional to the identity, so every one-loop interference term `Im[Y*_ai Y_aj (Y^dag Y)_ij]` and `Im[Y*_ai Y_aj (Y^dag Y)_ji]`, `i != j`, vanishes, flavoured and unflavoured. **[arithmetic]** random unitary times `1.18`: largest term `5.2e-16`; singular values `1, 0.5, 0.1`: `2.5e-2` |
| a generic hierarchical spectrum, the excess made by the lightest (`8.381e14` GeV, `K = 64.2`) | needs `A = 0.578` (E1) | needs `epsilon ~ 1.9e-5` **[arithmetic]** (BDP `kappa_f = 3.6e-3`, the record's `d`), `2.4e-4` of the Davidson-Ibarra maximum `0.079`; a bath down to `M3/z_i^max = 1.25e14` GeV forgets its start (BDP Eq. 127, `z_i^max = 6.70`) |
| the record's single state at `1.877e16` GeV | the measured excess at the thermal start; reversed at the empty start from `T_max` | the Davidson-Ibarra maximum is `1.77` (above 1: no bound); a generic phase overshoots by orders, so the measured excess needs the high-energy phases near zero |

**Is there a measurable quantity that separates them?**

1. **Low-energy CP phases** (`delta` at DUNE and Hyper-Kamiokande; Majorana phases in neutrinoless
   double beta decay): **no.** In general the high-energy phases that set `epsilon` are not fixed by
   the low-energy ones; under one Dirac mass they do not enter `epsilon` at all. The frame predicts no
   `delta` on the record.
2. **The minimum bath temperature, read through `r`:** yes, for the thermal versions and only under
   (i) to (v), so it is B's arithmetic. Step order needs `r >= 8.5e8` (`a = 1`) or `1.2e7` (`a = 3.53`)
   at its own start (`0.037` to `45.5` for a bath at `T*` across the rows); CP phase at the lightest
   state needs `r >= 1.7e-8`. The present `r < 0.036` already lies between them.
3. **The reader:** one-sided. The step-order excess goes to zero with the reader rate
   (`A ~ kappa^0.85`) and the fixed point needs a tau Yukawa near `0.5673` (tan beta about 49). A
   measured tan beta well below the record's range would move `T*` and the horizon join off their band
   (`CELL_WIDTH1_RESULTS.md`: tan beta 45 gives horizon ratio `4.45` at `a = 1`) and say nothing about
   the CP-phase excess.
4. **The heavy spectrum itself:** not measurable at `1e15` to `1e16` GeV. `mu -> e gamma` in the
   supersymmetric seesaw could test the one-Dirac-mass spectrum, not the mechanism; not computed.

**F0, the one clean statement (may be staked as an identity).** "With one Dirac mass for all three
heavy states, the one-loop CP asymmetry is exactly zero, flavoured and unflavoured." Gate: the
flavoured one-loop asymmetry (Covi, Roulet and Vissani, hep-ph/9605319, form from memory, opened
before freeze of F0) on 1,000 random unitary matrices times `m_D` gives `|epsilon_ia| <= 1e-13`
relative. *Plant:* singular values `1, 0.5, 0.1` must give `|epsilon| > 1e-3`. This separates the
mechanisms in the model, not in the sky.

---

## Inputs, each with its source

| input | value | source |
|---|---|---|
| `r` bound | `< 0.036` at 95 %, `k* = 0.05 Mpc^-1`; labelled `< 0.032` | arXiv:2110.00483; arXiv:2112.07961 Eq. 7 |
| `A_s`, `n_s` | `ln(1e10 A_s) = 3.044 +- 0.014`; `n_s = 0.9649 +- 0.0042` | Planck 2018 VI, arXiv:1807.06209, Tables 1 and 2, Eq. 19 |
| `T_max` | `4.78e15` GeV (record rounds to `4.8e15`); `+-0.35 %` | computed; `FIRST_HEAT1_STAKE.md` |
| `T*`, `n'`, `kappa`, `z0` | `CELL_WIDTH1_RESULTS.md`, 15 rows | record |
| `g*`, `h`, `M_Pl` | `228.75`, `25.1067`, `1.220890e19` GeV | FRAME-JOIN-1 |
| `K`, `p`, `c`, `y_tau`, `d`, `eta_obs`, the band | as in `FIRST_HEAT1_STAKE.md` | record |
| `N_req`, `f_peak` | FH4, as read | `FIRST_HEAT1_AMEND1_RESULTS.md` |
| light-mass ratios | `1 : 4 : 22.3923`, `m1 = 2.2404` meV | `NU_GAPS1_STAKE.md` R1 |
| `m_D` band | `172.4` to `243.8` GeV | `JOIN_INPUTS1_RESULTS.md` |
| `g*s` today | `3.909` | from memory; opened before the instrument runs |

## What was already seen (disclosure)

**FH4 was read before freeze** (`FIRST_HEAT1_AMEND1_RESULTS.md`): FH1 B3 on all eight rows (bound `U`
from `8.0e-4` to `0.186`); FH4 as tabled under C. Its `N_req` and `f_peak` are the requirements C
grades against; they are not bars set by this stake. The drafter read them after the review.

**On D.** `CONST_TAU_WALK.md`: S2 `D = 0.0` on `edges_lin`, 12 of 12; S3a order `1.003` to `1.024` on
`edges_tau`, sign opposite to `edges_geo` at every `kappa <= 0.2812` cell; S3b within `0.1` to `1.0 %`;
`A_max` `+3.53e-3` (`K = 10`), `+1.62e-3` (`K = 46`) on `edges_tau` against `-9.89e-3`, `-1.84e-3` on
`edges_geo`; the swap flips exactly. `review_paper6/REVIEW.md` major 3: zero-start over thermal at
`z0 = 0.01`, fixed-duration / geometric: `-2.359` / not run (`K = 2.864`); `-15.58` / `-1.13`
(`K = 55.24`, `kappa = 0.03582`, `p = 0.5`); `-14.6` / `+6.69` (`K = 55.24`, `kappa = 0.5`, `p = 0.3`);
`-4.28` / `+0.72` (`K = 10`, `kappa = 0.5`, `p = 0.3`); major 2, the sign a convention twice.

**On C.** FIRST-HEAT-1's proxy (literature, one sector, sign assumed): `N_req = 0.428` and `0.95`. FH4
as read (above). **[arithmetic]** `H_inf <= 4.70e13` GeV; `2M/H_inf = 798`, `273`; `M/H_inf = 399`,
`137`; perturbative yields `52`, `153`; `V^{1/4} = 1.41e16`.

**On E (proposed after the data).** The proposal came after `FIRST_HEAT1_RESULTS.md`; its proposer
had read `RUN_tables_2_and_read.txt` (the `K = 64.2` FH1 maxima and FH3 ratios). E1's injected-start
value exists in `table_m3.txt` (G6-failed, unread by the drafter). FH1's `K = 64.2` and `11.43` rows
read B3. `FRAME_JOIN1_STAKE.md` R2; `NU_GAPS1_STAKE.md` R1; `JOIN_INPUTS1_RESULTS.md`; the `|A|` scale
(`5.49e-3`, `3.53e-3`, `1.62e-3`; `-15.6` times thermal for the empty start at `K = 55.24`,
`z0 = 0.01`, NOT READ). **[arithmetic]** the E table; `a = 3.53` (`m_D = 120.0`, `A = 1.40`); E-a proxy;
`3 pi 64.2/8 = 75.63`, `3 pi 11.43/8 = 13.47`. No `K = 64.2` table value was opened by the drafter.

**On A and B.** `CAMPAIGNS.md` 55; `CELL_WIDTH1_RESULTS.md` W4 (no width and no reader meets both the
temperature and the horizon); `OBJECT.md` item 3 and `PRIOR_ART.md` line 102. **[arithmetic]** the
`r_equiv` and `S_req` table at `T*` and `100 T*`; `rho^{1/4}`; first-frame `T` and `z`; `Delta N_eff`;
`H(T*) = 7.24e14` GeV at `a = 1`.

**On F.** **[arithmetic]** `kappa_f = 3.62e-3`, `z_B = 8.61`, `z_i^max = 6.70` at `K = 64.2`;
`epsilon = 1.89e-5`; Davidson-Ibarra `0.079`, `0.027`, `1.77`; `1.25e14` GeV, `r_equiv = 1.7e-8`; the
identity check `5.2e-16` against `2.5e-2`.

**The review's own numbers** (`open2/review2/arith.py`): off-point `g* = 106.75` (`T_max = 5.79e15`,
`Delta N_eff = 0.0535`); `a = 2` (`z_first = 0.00838`); `r = 0.032`; `ln(1e10 A_s) = 3.030`, `3.058`; and
the on-point re-derivations of this stake's arithmetic. The reviewer saw FH4's numbers and the
structure (numbers masked) of `table_m3.txt`.

**Across all candidates.** `Delta L = 2` washout multiplies the textbook efficiency by `exp(-79)` to
`exp(-229)` at these masses (BDP Eq. 136, single flavour); `PRIOR_ART.md` line 108 owes a targeted
search "before any statement of viability at `1e16` GeV". **Every "runs" in this stake means runs in
the decays-and-inverse-decays model, `Delta L = 2` omitted.**

## Outside this stake, named

- **`Delta L = 2` in the orthogonal structure (its own stake).** Flagged by the reviewer, not verified
  by any run: under one Dirac mass, the `Delta L = 2` washout of the `m1`-direction excess scales as
  `m1^2/m_bar^2 = 1.9e-3`, turning `exp(-79)` to `exp(-229)` into about `exp(-0.15)` to `exp(-0.44)`
  (Barbieri, Creminelli, Strumia and Tetradis, hep-ph/9911315, Sec. 4, case (a): "the dominant ΔL=2
  interactions cannot wash out the leptonic asymmetry in l1"). It bears on the programme's controlling
  caveat.
- `Delta L = 1` scatterings.
- Non-instant reheating (campaign 56): the peak temperature during reheating can exceed `T_RH`
  (Giudice, Kolb and Riotto, hep-ph/0005123, abstract and citing text), but the bath's energy cannot
  exceed `V`, so under (i) to (v) no reheating history beats the instant `T_max`.
- The thermal-plasma gravitational-wave background as a bound on the maximum temperature
  (arXiv:2011.04731; arXiv:2004.11392, which quotes `T_max <~ 2e17` GeV for `Delta N_eff <= 1e-3`;
  abstracts only). Not the `r` bound; named so A's `Delta N_eff` is not double-counted with it.
- The scalar perturbations (campaign 58), owed by route (iv).
- **A sentence on main.** `FIRST_HEAT1_AMEND1_RESULTS.md` says "the stake of campaign 117 finds the
  decay of a field heavier than the CMB allows". At `a = 3.53`, the only width where FH4 is N1, this
  stake's criterion does not close C1 by `V^{1/4}` (`2M = 1.29e16 < 1.41e16`); it closes the inflaton by
  slow roll and leaves a modulus UNPRICED. That sentence should cite this frozen stake and state no
  closure the stake does not make.

## Instrument (described, not written)

- **D1, E1, A2:** `engine/crates/holon-baryo/examples/first_heat.rs` with a ladder argument (`tau`,
  `lin`, `geo`), a start argument and a `cell` argument at chosen rungs, or a sibling `first_heat2.rs`
  on the same public functions. `walk.rs` and `two_sector.rs` stay untouched.
- **A1, A3, B's arithmetic, C1 and C2 yields, E's seesaw table, F0:** one Rust example
  (`holon-baryo/examples/first_heat2_cosmo.rs`, std only), each quantity with its gate and plant. No
  Python in the repository.
- **B:** no instrument until the epoch is stated.
- Every job through `grace-sched run ... cargo run --release -p holon-baryo --example <name> -- <arg>`.

## Order of work

1. This stake, frozen and committed alone.
2. **D0**, the ruling, committed alone. If D-OPEN, the research lead decides the spacing before step 4.
3. **C**: the source arithmetic against FH4's read requirements; branch per row.
4. **E1** (gates G-E1 to G-E4 first), then **D1** and **A2**, and the cosmology example (A1, A3, B's
   arithmetic, F0).
5. **B-BLOCKED** is recorded at freeze; B and E2 stay owed until the frame's early epoch (with a
   tensor sector) and its Dirac flavour structure are each stated, each in its own stake.

## What the review changed

Each item points to the review's finding.

- **M1.** FH4 is read: C's requirement table, the ranking row, a "requirements, not bars" sentence,
  the disclosure and the order of work updated; "FH4's read lands" deleted.
- **M2.** The record's start is a bath at `100 T*`: `r_equiv = 8.5e8` / `1.2e7` and `S_req = 4.2e-11` /
  `3.1e-9` beside every `T*` value (the question's table, B's suppression table, the lattice paragraph,
  B's bar, F item 2); `rho^{1/4}` above `M_red` at `a = 1`. A and B are now one section: the start the
  mechanism needs is the first frame, and A takes B's branch at the same width.
- **M3.** Assumption (ii) can be broken downward by a squeezed state; the row now gives the formula,
  Ashoorioon et al., and the backreaction price; **B-ESCAPE(ii)** added.
- **M4.** E2: the exponent derived from the record's `W`, cited to Blanchet and Di Bari Eq. 23 and Di
  Bari and Riotto Eq. 21 (not hep-ph/0502082); the orthogonal-structure protection (Engelhard et al.
  Eq. 13) gives about 1 under E's own assumption; E2 now owes the overlap, not a two-source instrument.
  The textbook-sets-the-excess sentence restricted to spectra with mixing.
- **M5.** C's branches ordered, first that applies, with C-NOT-READ, C-CLOSED and C-UNPRICED; C2 and
  C3 given bars or UNPRICED by rule.
- **M6.** E's injected start named as an injection at equilibrium (the bath fills the state only by
  `z ~ 0.46`); the empty start is the dynamical one, and is not restaked because FH1 already read it
  (B3).
- **m1.** Disclosure of E1's unread value in `table_m3.txt` and of the proposer's exposure; **G-E4**
  added.
- **m2.** G-D1's plant replaced by a widened interior frame.
- **m3.** D1's FLAT bar derived from G6's measured error.
- **m4.** E's branch precedence and scope stated.
- **m5.** G-E1 runs at rungs 32, 64, 128.
- **m6.** G-E3's plant is the direct pairing; the ratio written as `1 : 4 : 22.3923` (rule) with
  `4.002` named as the measured-gap value; the middle state recomputed at ratio 4.
- **m7.** A-STANDS under B-HOT renamed **A-HOT-OWED**; A takes B's branch per width; B-BLOCKED
  recorded at freeze.
- **m8.** C1's bar restated (named field, mass, energy at most `V`, width; inflaton against
  `H_inf`), evaluated at `T_RH = T_max`.
- **Minor.** One `T_max` (`4.78e15`) with the record's rounding labelled; `+-0.35 %`; `r < 0.032` as a
  labelled reading; `A_s` cited to 1807.06209; G-B1's plant checks both `8 pi` and `5.01`; graviton
  `Gamma/H` quoted at the first frame (`2.8e-3`) and the thermal start named an initial condition;
  ranking text matches the table; E's cost stated as 15 `kappa` cells x 2 starts x 3 rungs; "the
  record's own inputs" changed to "one added assumption"; the middle state staked; D-TAU's
  consequence restricted to the record's sector assignment; D-OPEN before D-LIN; the main-branch
  sentence in `FIRST_HEAT1_AMEND1_RESULTS.md` named under "Outside".
- **5b, 5e.** The first frame is an initial condition, not equilibrium (gauge, graviton and heavy-state
  rates quoted); route (iv) states that the whole scalar sector is owed.
- **Assumption (v)** (GR's Friedmann equation in both epochs) added and given a B-ESCAPE route.
- **Ranking.** Reordered to the review's smallest decisive first: D0, C, E1, then A and B. This moves
  E from first (the session lead's placement) to third; the session lead may restore it.

**Not changed.** Anything the review did not ask for.
