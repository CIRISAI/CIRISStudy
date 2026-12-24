# FIRST-HEAT-1 stake: the heavy states from a late start

Campaigns 74 and 80 of `CAMPAIGNS.md`; question 4 of `STEELMAN.md` ("The first heat"). Written
2026-12-06, before any instrument exists and before the walk has computed any number of this
campaign. Reviewed once (`first_heat_prefreeze/REVIEW.md`, verdict "freeze after these fixes"); every
finding is applied below and listed in "What the review changed". To be committed alone, before any
code. Arithmetic on the two-flavour toy's walk (`engine/crates/holon-baryo`); the walk's size is
transferred to the universe no further than FRAME-JOIN-1 already transfers it.

## The question

The frame makes the matter excess from heavy states of mass `M = T*`: `1.88e16` GeV at one Planck
length per cell, `6.43e15` GeV at the measured width `3.53` (tan beta 50, `CELL_WIDTH1_RESULTS.md`).
The hottest bath instant reheating allows is `T_max = 4.8e15` GeV (`r < 0.036`, `g* = 228.75`). The
record's walk starts at `z = M/T = 0.01` with the heavy states already at their equilibrium
abundance, which is a bath at `100 M`. The question has two parts:

1. When the bath starts at `T_max` (`z0 = M/T_max`, `3.91` and `1.34` at the two widths) with **no
   heavy states present**, can the heavy states be made and the measured excess left?
2. If a bath alone cannot do it, how many heavy states must a non-thermal source put in at `T_max`
   for the excess to come out right?

## The model (unchanged) and what is new

The walk is that of `walk.rs` with the two-sector construction of `two_sector.rs`. Both are pinned
(`standard/registry/cosmos.frame.json`, `cosmos.frame_join.json`) and are not edited.

- **State and frames.** Each sector carries `(A, B, X)`. In each frame the lepton sector does EVOLVE
  then READ (ER) and the antilepton sector READ then EVOLVE (RE), on the fixed-duration ladder
  `edges_tau(n_M, z_min, Z1)` with `n_M = 32, 64, 128`.
- **Extrapolation and normalisation.** `A = 2 f(128) - f(64)` (Richardson), and
  `A_phys = SOURCE_SHARE x A`, because one decay feeds one sector.
- **The heavy states.** The model's equation, with `x = N_N - N_eq`:
  - `dx/dz = -D x + (1/2) z^2 K1(z)`, with `D = K z K1/K2`;
  - `N_eq = (1/2) z^2 K2(z)`, in units where `N_eq(z -> 0) = 1`;
  - source `g = D x`;
  - washout `W = (K/4) z^3 K1(z)`, from decays and inverse decays only.

Everything new sits in one example, `examples/first_heat.rs`, built from public functions and the
public fields of `Source` and `Ticks`:

- **The late start.** It uses the record's own grid, `geomspace(Z0, Z1, NZ)` with 8000 points.
  - `i_s` is the first grid point with `z >= z0`, and `z_s = z[i_s]` is the start actually used. It
    is at most `0.11 %` above `z0`, and is reported.
  - Below `i_s`, `g = 0`, `w = 0` and `wc = 0`: no bath, no heavy states, no washout.
  - At `i_s`, `x = N_i - N_eq(z_s)`, where `N_i` is the heavy abundance present when the bath appears.
  - From `i_s` on, the record's exponential integrator runs line for line, and `wc` is the trapezoid
    from `wc[i_s] = 0`.
  - The frames start at the bath: `edges_tau(n_M, z_s, Z1)`. On this aligned ladder `tick_data`
    first evaluates `g` at `z_s` itself, so no source falls before the bath.
- **The unread yield of a late source.** `R_0 = Tr0(late)/Tr0(thermal)`.
  - `Tr0(late)` is computed by the example's own trapezoid of `g exp(-(wc_end - wc))` over grid
    points `i >= i_s` only. `walk::limits` is not used on a late source: it integrates the whole grid
    and so counts a spurious half cell, `0.5 g[i_s](z[i_s] - z[i_s-1])`, before the bath. The
    review's emulation found that half cell biases the zero-start `Tr0` by `-0.6 %` to `-7 %`.
  - `Tr0(thermal)` is `limits(source(K), p).0`, the record's.
  - As a cross-check, `R_0` is also computed as `walk(.., Order::Sym, kappa = 0)` on
    `edges_tau(128, z_s, Z1)`, and both values are reported.
- **Three starts.**
  - Bath only: `N_i = 0`.
  - Thermal at the late start (the reference): `N_i = N_eq(z_s)`.
  - Injected: `N_i > 0`, a stated non-thermal source (arm N).
- **The absolute net.**
  - When heavy states start at zero, the decays summed with the washout off come to zero
    (`Int g dz = N_N(z_s) - N_N(Z1) = 0`). The record's "per decay" normalisation then divides by
    zero.
  - The run therefore uses the absolute net, `(Tr n_L - Tr n_Lbar)`, in units of `N_eq(0)`. This is
    the unit the conversion `d` multiplies (`d = 2 x 1.8207e-3 x (8/23) x 7.04`).
  - For the record's thermal start, the absolute and per-decay values differ by
    `decays = N_eq(0.01) = 0.99997` (gate G1b).
  - It is implemented by building `Ticks { om, sv, h, decays: 1.0 }` from `tick_data`, so
    `net_per_decay` returns the absolute net.
- **Linearity in `N_i`.**
  - The walk is linear in the source, and the source is linear in `x0`, so `A(N_i) = A_0 + N_i A_1`
    exactly. `A_0` is the bath-only value and `A_1 = A(1) - A(0)` is the response to one unit of
    injected heavy states (gate G5).
  - One table of `A_0` and one of `A_1` therefore serve every injected abundance.
- **The fixed point, with the start tied to the mass.**
  - At width `a`, `n'` counts Planck times per Hubble time at `T = M` (`CELL_WIDTH1_STAKE.md`). Then
    `M = M_Pl/sqrt(h n')`, `kappa = c y^2 sqrt(n'/h)`, and now also `z0 = M/T_start`.
  - The excess the walk leaves, over the measured one, is
    `Q(n') = a (d/eta) s A(kappa(n'), z0(n')) / n'`.
  - `s = +1` is the matter sign: the sign of the record's thermal `A_phys` at its root, positive in
    FRAME-JOIN-1 ("lepton = ER gives matter", `FRAME_JOIN1_RESULTS.md`).
  - A matter-sign root of FRAME-JOIN-1's equation exists exactly where `Q(n') = 1`.
  - So **the mechanism leaves the measured excess if and only if `Q_max = max over n' of Q(n')`
    reaches the measured value.** `Q_max` is one number per row: the most matter excess a late start
    can leave, at any heavy mass, as a fraction of the measured one. It is negative if every late
    start leaves antimatter.
  - With `s = -1` the same maximum, `Q_anti`, is reported on its own line.
- **Tables and interpolation.**
  - `A_0` and `A_1` are tabulated on 43 `z0` columns: `0.01, 0.05, 0.1`, then `0.25` to `10` in steps
    of `0.25`. Each column has 61 log-spaced `kappa` from `1e-3` to `10`.
  - Interpolation is `interp_cubic` in `ln kappa` and linear in `z0`.
  - Below `z0 = 0.01` the `0.01` column is used; it is the record's own start point, with the zero
    abundance. Above `z0 = 10`, the `10` column is used.
  - The run reports `Q` at both edge columns. A row whose edge-column `|Q|` (either sign) exceeds
    `10 %` of `|Q_max|` is NOT READ.
  - Every reported root and every reported `Q_max` is re-run directly at its own `z_s` and `kappa`. A
    direct value more than `1 %` from the interpolated one marks the row NOT READ (FRAME-JOIN-1's
    rule).

## Inputs, each with its source (nothing scanned that is not listed)

| input | value | source |
|---|---|---|
| `T_max` | `4.8e15` GeV. Arithmetic here gives `4.78e15`, from `V^{1/4} = (3 pi^2 A_s r/2)^{1/4} M_P,red` with `ln(1e10 A_s) = 3.044` and `r = 0.036`, and `rho = (pi^2/30) g* T^4` | `r < 0.036` at 95 %, BICEP/Keck, arXiv:2110.00483 (`CAMPAIGNS.md` 55); `A_s` from Planck 2018 from memory, not in `SOURCES1.md` |
| `T_start` | `T_max`, the hottest allowed start and the most favourable. A cooler start, `T_max/2`, is reported, not staked | |
| `g*`, `h` | `228.75`, `25.1067` | FRAME-JOIN-1 R1 |
| `K` | `2.864` (primary, `m~ = m1`); `11.43` (`m2`); `55.2422` (the blind crossing of `TWO_SECTOR_WALK.md` at `p = 0.5`, this stake's `p`; `55.2538` is the `p = 0.3` crossing); `64.2` (`m3`, never run on this ladder) | FRAME-JOIN-1 R2, `TWO_SECTOR_WALK.md` line 344 |
| `p` | `0.5` | FRAME-JOIN-1 |
| `c`, `y_tau` | `4.83e-3`; `0.535` (tan beta 50, primary) | FRAME-JOIN-1 R3 |
| `d` | `8.92e-3`. That stake took `8/23` from memory; the MSSM factor `(24 + 4 n_H)/(66 + 13 n_H)` at `n_H = 2` is `8/23` (Giudice et al., hep-ph/0310123 Eq. 37, read here) | FRAME-JOIN-1 R1 |
| `eta_obs` | `6.1e-10`. Band `6.086e-10` to `6.168e-10`, from Planck 2018 `Omega_b h^2 = 0.02237 +- 0.00015` (`SOURCES1.md`) at `eta = 273.9e-10 Omega_b h^2` (the conversion from memory); central `6.127e-10` | FRAME-JOIN-1; `SOURCES1.md` |
| `a` | `1`, `3.53` (verdict rows); `3.25`, `3.71` reported | `CELL_WIDTH1_STAKE.md` |
| `M_Pl`, joining constant | `1.220890e19` GeV, `3.336e65` | FRAME-JOIN-1 |

**The band is the record's** (`FRAME_JOIN1_STAKE.md`, "The band"). It is `y_tau` +-15 %, which is
`y^2` +-30 %, and `d` +-15 %. The supersymmetric `c` lies outside the band ("one-sided, 1 to 3
times"). The corners at which "inside the band" is read, at each width and `K`:

- `y_tau` in `{0.465, 0.535, 0.615}`;
- `d` in `{8.92e-3/1.15, 8.92e-3, 8.92e-3 x 1.15}`;
- `c` fixed.

That is nine corners.

**Labelled readings outside the band.** These are read and named, and only branch B2c uses them:

- tan beta 45 (`y = 0.421`) and tan beta 55 (`y = 0.732`), the record's reader range;
- `c` in `{2c, 3c}`. `2c` is the record's secondary row; `3c` is the top of the stated
  one-sided range. Each is read at the nine `(y, d)` corners.

`Q_max` is linear in `d`. `y_tau` and `c` enter only through `kappa(n')`, so every corner and every
reading is a read of the same two tables.

**Where the measured excess is reached.** The measured excess counts as reached when
`Q_max x 6.1e-10 >= 6.086e-10`, that is `Q_max >= 0.9977`. This is the lower 1-sigma edge of `eta`
from `Omega_b h^2`. A `Q_max` in `[0.9977, 1.0044)` reaches the measured excess within 1 sigma
but not its central value, `6.127e-10`; the run prints which.

## What the literature leads us to expect (computed before any walk number; working in the notes)

**Credited known physics.** The model uses the decays-and-inverse-decays picture of Buchmuller,
Di Bari and Plumacher (hep-ph/0401240; Eqs. 1, 2, 8, 33, 59, 62 and 63; Sections 1 to 2.3.3 and 3.4
read in full). Three results carry over:

1. With zero initial abundance, inverse decays first make heavy states and a NEGATIVE asymmetry.
   Later decays cancel it exactly when there is no washout; washout breaks the cancellation
   (BDP Eq. 41 ff.; Giudice et al., hep-ph/0310123, Section 4.1, "exactly cancelled").
2. In strong washout the final asymmetry is made in a window of about `z_B +- 2`, and it does not
   depend on the initial abundance.
3. A start below `M` costs little while `z0 < z_i^max = z_B - 2 e^{-3/K}` (BDP Eq. 127). At strong
   washout, "T_i can be about one order of magnitude smaller than M1". Beyond `z_i^max` the
   efficiency falls fast, much like a Boltzmann suppression. In weak washout `z_i^max ~ 1`.

Non-thermal production replaces thermal production entirely. The asymmetry is then set by the
injected number and by the washout after injection. The works read:

| work | read | what it gives |
|---|---|---|
| Lazarides and Shafi 1991 | abstract only | |
| Asaka, Hamaguchi, Kawasaki and Yanagida, hep-ph/9906366 | in full | `n_L/s = (3/2) eps B_r T_R/m_phi`, needing `m_phi > 2 M` |
| Giudice, Peloso, Riotto and Tkachev, hep-ph/9905242 | in part | preheating makes fermions up to `1e17` to `1e18` GeV, with `rho_X/rho ~ g^2/(3 pi^2)` |
| Hahn-Woernle and Plumacher, arXiv:0801.3972 | in part | an inflaton decaying only into N1; for `T_RH < M1` the efficiency is "almost independent of K" |

**The numbers this leads to.** They are computed in the model's own equations, unread (`kappa = 0`)
and for one sector. They come from `expect.log`, `z90.log`, `proxy.log` and `proxy_nt.log`: Python
quadrature of the literature's equations in the scratch folder, grid-converged to `5e-5`. They are
not the walk and not two sectors.

| K | `z_B` (Eq. 59 / Eq. 62) | `z_i^max` (Eq. 127 with 59 / with 62) | zero start at `z0`, as a fraction of the record's thermal start |
|---|---|---|---|
| 2.864 | 3.96 / 2.86 | 3.26 / 2.15 | `0.721` at `z0 = 0.01`; `0.653` at 1.339; `0.453` at 2.5; `0.181` at 3.91; `0.020` at 5.94 |
| 11.43 | 6.34 / 5.46 | 4.80 / 3.92 | `0.9997` at 1.339; `0.904` at 3.91; falls to 0.9 at `z0 = 3.93` |
| 55.25 | 8.59 / 7.95 | 6.70 / 6.05 | `1.0000` up to 4.5; `0.983` at 5.94; falls to 0.99 at 5.79 and to 0.9 at 6.57 |

The `55.25` row was computed before the `p = 0.5` value `55.2422` was adopted. The difference
(`2e-4` relative in `K`) is far below the table's precision.

So, **for the literature's efficiency**:

- At the strong washouts (`K = 55.24`, `64.2`) a start at `T_max` costs nothing while
  `M < 5.8 T_max = 2.8e16` GeV.
- At `K = 11.43` it costs 10 % at the record's `z0 = 3.91`.
- At the record's own primary washout, `K = 2.864`, the excess is fixed near `z_B ~ 4`. The late
  start costs a factor `5.5` at one Planck length and `1.5` at the measured width.

**The sign is not assumed.** The proxy below takes `A_late = R(z0) A_th` with `R > 0`, which assumes
the late start keeps the thermal sign. The walk may flip it. The order defect weights early frames
more, through `-Int rho z^-2` (`CONST_TAU_WALK.md` S3b), because there are fewer frames per e-fold
early on. That favours the early inverse-decay phase, where the source is negative. The review's
crude two-sector emulation (off-point: `K = 5`, `kappa = 0.05`, `p = 0.5`; midpoint frame tables,
not `tick_data`) found a zero-start `A` of the opposite sign to the thermal start (`+3.06e-3`). The
zero-start value over the thermal one was `-1.97` at `z0 = 0.5`, `-0.86` at `1.0`, `-0.12` at
`2.2` and `-0.031` at `3.3`. Its late `|A|` (`6.0e-3` at `z0 = 0.5`) exceeded the thermal
maximum. The branches below therefore cover a late start that leaves no matter-sign excess, and the
`z0` columns reach down to `0.01`.

**The expected fixed point (a proxy, stated as such).** The proxy rests on two assumptions:

- the walk's late-start net scales like the unread efficiency, with its sign kept;
- the record's local law `A_th ~ kappa^0.85` holds (FRAME-JOIN-1 band).

Under them the late start moves the best heavy mass to `M ~ 2.5 T_max = 1.2e16` GeV in every row,
because that mass maximises `R(z) z^1.15`. At `K = 2.864` (`review_fix_arith.log`; scaling
`Q ~ d (c y^2)^0.85`):

| row | thermal root `z0` | `R(z0)` | proxy `Q_max`, primary | most favourable record-band corner (`y x 1.15`, `d x 1.15`) | labelled `3c`, `y x 1.15`, `d x 1.15` | labelled `3c`, tan beta 55, `d x 1.15` |
|---|---|---|---|---|---|---|
| `a = 1`, tan beta 50 | 3.910 | 0.181 | `0.27` | `0.395` | `1.006` | `1.35` |
| `a = 3.53`, tan beta 50 | 1.339 | 0.653 | `0.93` | `1.355` | `3.45` | `4.63` |

If the sign holds, the expectation is:

- at the record's primary washout, a bath alone falls short at one Planck length (B3, by about a
  factor `2.5` at the best band corner);
- it reaches the measured excess only inside the band at the measured width (B2);
- at one Planck length it reaches the measured excess only with `c` near the top of its stated range
  (B2c, at the edge).

If the sign flips, B3 with `Q_max <= 0` is live. The proxy does not decide either case; the walk does.

**The non-thermal requirement (proxy).** It is taken at the record's own root, with the heavy mass
held, and targets FH1's edge `Q = 0.9977`. The injected abundance that closes the gap is
`N_req = (0.9977 - R)/U`, where `U` is the unread yield per injected unit.

| width | `z0` | `U` | `N_req` | `f` at injection |
|---|---|---|---|---|
| `a = 1` | 3.91 | 1.91 | `0.428` | `8.1e-3` |
| `a = 3.53` | 1.339 | 0.36 | `0.95` | `6.2e-3` |

- `f = rho_N/rho_R = 4.855e-3 N_i z`. One unit is one heavy neutrino and one sneutrino at the
  relativistic equilibrium number, `Y = 135 zeta(3)/(4 pi^4 g*) = 1.8207e-3` each. That
  equal-number convention is the record's `d`.
- Counted at boson number, the sneutrino gives `5.664e-3` per unit, `17 %` more.
- Preheating's `g^2/(3 pi^2)` reaches `f ~ 8e-3` at `g ~ 0.5`.

## Staked statements

Everything below is computed by the walk, from the gates up, in one run.

- `R_A = A_0(late)/A_th`, with both values at the same `kappa`. `A_th` is the record's thermal start
  at `Z0 = 0.01` on `edges_tau(n_M, Z0, Z1)`.
- `R_0` is defined above.
- `e(.)` is a measured relative error. For an `A` it is the Richardson error `|R(128) - R(64)|/|A|`.
  For `R_0` it is G4's measured disagreement with the independent quadrature.

**What "runs" means here.** "Runs" in every branch below means **runs in the decays-and-inverse-
decays model**, with these omissions named:

- `Delta L = 2` washout is omitted. In the standard treatment it multiplies the efficiency by
  `exp(-79)` to `exp(-229)` at the record's masses (BDP Eq. 136, `omega = 0.186`;
  `m_bar^2 = 2.603e-3 eV^2`; `M = 6.43e15` to `1.88e16` GeV).
- `Delta L = 1` scatterings are omitted. Their direction for the frame's net is unknown: more early
  production also enlarges the negative early phase. For the literature's efficiency at `K ~ 3` they
  push upward.
- Yukawa perturbativity is not imposed. With `y = sqrt(m~ M)/v_u` and `v_u = 174` GeV, at
  `M = 1.88e16` GeV, `y` is about `1.2` at `K = 2.864`, `5.2` at `K = 55.24` and `5.6` at `K = 64.2`.

**FH1, the bath alone (arm B): does a late start leave the measured excess?**

The verdict rows:

- `K = 2.864` at `a = 1` and at `a = 3.53`, tan beta 50: the record's primary;
- then `K = 11.43`, `55.2422` and `64.2`, at both widths.

Every row uses `T_start = T_max` and `N_i = 0`. Exactly one branch fires per row, the first that
applies:

| branch | condition |
|---|---|
| **NOT READ** | a gate cell under the row fails G6, G7 or the edge-column rule. The failing cell is named. FH4 is not read on this row |
| **B1, runs** (decays and inverse decays only; `Delta L = 2` washout omitted) | `Q_max >= 0.9977` at the primary inputs: the matter excess is reached within 1 sigma of the measured value. The run prints whether `Q_max >= 1.0044`, the central value |
| **B2, runs only inside the band** | `Q_max < 0.9977` at the primary inputs, and `>= 0.9977` at one or more of the nine record-band corners. The corners that reach it are listed |
| **B2c, runs only with an input outside the record's band** | `Q_max < 0.9977` at all nine corners, and `>= 0.9977` at one or more labelled readings (tan beta 45 or 55; `c` in `{2c, 3c}`). The readings that reach it are named; the supersymmetric `c` is unretrieved |
| **B3, does not run from a bath alone** | `Q_max < 0.9977` at all nine corners and at every labelled reading. If `Q_max > 0` at the most favourable corner, the shortfall `1/Q_max` there is reported. If `Q_max <= 0` at every corner, the finding reads: **the late start leaves no matter-sign excess at any mass** |

At each row the run also reports the following.

- The `n'`, `M`, `z0`, `kappa` and horizon ratio `r = J/(n' N_meas)`, taken at the largest
  matter-sign root (B1, B2, B2c) or at the maximum (B3).
- On its own line, `Q_anti`: the same maximum for the antimatter sign. If `Q_anti >= 0.9977`, the
  heavy mass at which the late start leaves the measured excess as antimatter is named.
- `Q` at the two edge columns.

**FH2, does the frame's net follow the efficiency under a late start?**

- **Where.** At the record's thermal roots, heavy mass held, `K = 2.864`:
  - `a = 1`: `n' = 1.68561e4`, `kappa = 0.03582`, `z0 = 3.910`;
  - `a = 3.53`: `n' = 1.43741e5`, `kappa = 0.10460`, `z0 = 1.339`.
- **Tolerance.** `tol = e(A_late) + e(A_th) + e(R_0)`, each measured at the cell and reported. This
  is a linear sum, because the Richardson errors of two `A` on similar ladders are correlated. A
  cell where `tol > 2.3 %` is NOT READ; `2.3 %` is the linear sum of the ceilings, `1 %` + `1 %` from
  G6 and `0.3 %` from G4.
- **Branches.**
  - **HOLDS:** `|R_A/R_0 - 1| <= tol`.
  - **DEPARTS:** `|R_A/R_0 - 1| > tol`, reported with the sign of the departure. A `R_A` of the
    opposite sign to `R_0` is a DEPARTS reading and is named as a sign flip.
- **Expected.** From the literature quadrature, `R_0 = 0.181` and `0.653`. The walk's own `R_0`
  will differ from these by the 8000-point grid's error.
- **What DEPARTS means.** The order defect's weighting, `-Int rho z^-2`, shifts the late-start
  ratio off the efficiency's. That is a finding about the mechanism, reported with its number.

**FH3, the strong washout forgets its start (the meaning of "fixed near one-eighth of the heavy
mass").**

- **Where.** At `K = 55.2422` and `64.2`, at the `kappa` of each row's thermal root on this ladder
  (solved in the same run), for every table column with `z0 <= 5.5`.
- **The test.** It is the frame's net against its own efficiency, `|R_A/R_0 - 1| <= tol`, with
  `tol` as in FH2. Branches: HOLDS, or FAILS with the first failing column reported. `R_A` is also
  reported.
- **Margin.** At `z0 = 5.5` and `K = 55.25` the literature's `R` is already about `0.995`, between
  the 99 % point `z0 = 5.79` and complete forgetting. So a test of `|R_A - 1|` would keep a margin
  of only about `0.5 %`. The test on the ratio carries none of that literature drift.
- **`z90`.** The run reports `z90`, the largest `z0` with `R_A >= 0.9`, at each `K`. Expected
  values: `6.57` at `55.25`; `3.93` at `11.43`; none at `2.864`, where even a start at `0.01` gives
  `0.72`.

**FH4, what a non-thermal source must supply (arm N).** It is read only where FH1 is B2, B2c or B3,
and never on a NOT READ row.

- **The requirement.** At the record's thermal root of each such row (heavy mass held,
  `z0 = M/T_max`), it targets FH1's edge:
  `N_req = (0.9977 s A_th - s A_0)/(s A_1)`. This is the heavy abundance that must be present at
  `T_max`, in units of `N_eq(0)`, heavy neutrino plus sneutrino.
- **Its energy.** `f_peak = max over z >= z_s of 4.855e-3 z N_N(z)`. This counts the injected and the
  bath-made heavy states together, not only those at injection. The value at injection is reported
  beside it.
- **Also reported.** `N_min` and its `M`, minimised over `n'` along the fixed-point curve; this
  minimum may sit at a table edge.
- **The cap comes from the walk's own regime.** The fixed-duration ladder assumes radiation
  domination, `n(z) = n_M z^2`. Heavy states with energy fraction `f` raise `H` by
  `sqrt(1 + f) - 1`, and with it the frame count and `kappa`, both of which scale as `1/H`; their
  decays also release entropy. A source is inside the model while that shift stays within the
  instrument's `1.5 %`: `sqrt(1 + f_peak) - 1 <= 0.015`, which is `f_peak <= 0.030`.

| branch | condition |
|---|---|
| **N1, runs with a stated source** (decays and inverse decays only; `Delta L = 2` washout omitted) | `s A_1 > 0` and `f_peak <= 0.030`. The number `N_req` (and `f_peak`) is the requirement on the source |
| **N2, needs a source outside the model's regime** | `s A_1 > 0` and `f_peak > 0.030` |
| **N3, cannot be rescued by injected heavy states** | `s A_1 <= 0`: injected heavy states push the excess toward antimatter or nowhere |

- **Expected.** N1, with `N_req ~ 0.43` (`f ~ 8e-3`) at `a = 1` and `~0.95` (`f ~ 6e-3`) at
  `a = 3.53`, if the sign holds.
- **What could supply it** (named, not computed):
  - Perturbative decay of the reheating field needs `m_phi > 2 M` (Asaka et al., Eq. 9). That is
    `3.75e16` GeV at `a = 1`, above the inflation scale `V^{1/4} = 1.41e16` GeV of the same `r`
    bound.
  - Preheating (Giudice et al. 1999) has no such floor.

## Gates (all before any read; each with its plant; a red gate means nothing below is read)

- **G1, the record reproduced.**
  - (a) The late-start builder with `i_s = 0` and the thermal start (`x0 = 0.0` literally) returns
    `g`, `w` and `wc` equal to `walk::source(K)` element for element, bit for bit, at all four `K`.
    *Plant:* the builder with the midpoint `zm = (z_i + z_{i+1})/2` in place of
    `sqrt(z_i z_{i+1})` must fail.
  - (b) On `edges_tau(n_M, Z0, Z1)`, the example's `Ticks` built from `tick_data` equal
    `Ticks::new`'s `om`, `sv` and `h` bit for bit. Its per-decay Richardson value (with `decays`
    from `decays_with`) equals `TauLadder::a_phys` bit for bit at `K = 2.864`, `kappa = 0.03582`.
    The absolute value over the per-decay value equals `decays` to `1e-12` relative. *Plant:*
    `decays` taken from the washout-on `sv` sum must fail the per-decay bitwise check.
  - (c) The fixed point at `a = 1` and `a = 2` returns CELL-WIDTH-1's plants. These are
    `n' = 1.68561e4`, `r = 1.9286` within `1e-3` relative (the record's P-1 tolerance), and
    `n' = 5.69518e4`, `r = 0.5708` within `2e-3` (the record's P-2 tolerance). *Plant:* the joining
    constant at the Standard Model `g*` (`4.883e65`) gives `r = 2.823` at `a = 1` and must fail.
- **G2, no heavy states before the bath.**
  - (a) On `edges_tau(n_M, Z0, Z1)` with the late source, every frame that ends at or before
    `z[i_s-1]` leaves both sectors at `(1/2, 1/2, 0)` bit for bit.
  - (b) On a phase-shifted aligned ladder, `A_0` agrees with the aligned value within their
    Richardson errors summed, because the frame phase is a second-order effect. The ladder's edges
    are `z_s`, then `sqrt(z_s^2 + (2k+1)/n_M)` for `k = 0, 1, ...`, then `Z1`.
  - *Plant:* the builder with `g` below `i_s` filled from `walk::source(K)` (heavy states decaying
    before the bath exists) must fail (a).
- **G3, nothing in, nothing out.**
  - With `g = 0` everywhere, `A = 0` exactly at every `kappa`.
  - With both sectors in one order (ER-ER, RE-RE, Sym-Sym) at a late start,
    `|net| <= 1e-12 |total|`.
  - Swapping the assignments gives `A(ER,RE) + A(RE,ER) = 0` exactly.
  - *Plant:* the LAST frame's `sv` raised by `1e-9` in one sector only must give `A != 0`. An early
    frame would be washed out below the bar at `K = 55` and `64`.
- **G4, the zero start is the zero start.**
  - The example's `Tr0` (its trapezoid from `i_s`) for the bath-only start must agree with an
    independent quadrature in the example within `3e-3` relative. The quadrature is fourth-order
    Runge-Kutta on `N_N` and the asymmetry from `z_s`, with `1e5` steps, halved once to show its own
    error. The check points are `z0 = 1.339` and `3.910` at `K = 2.864`, and `5.94` at `K = 55.2422`.
  - The bar is the 8000-point grid's recorded `2.2e-3` at `K = 46`, rounded up to the bar
    `ORDER_K261_STAKE.md` used. The review's emulation puts the trapezoid-from-`i_s` error at
    `5.6e-4` or less.
  - At `K = 55.2422`, the zero start at `Z0` gives the thermal `Tr0` within `3e-3` (the literature
    value is `1.0000`).
  - *Plants:*
    - `x0 = +N_eq(z_s)` (twice the equilibrium in place of none) must miss the quadrature by more
      than `3e-3`.
    - `Tr0` taken from the full-grid `walk::limits()` on the late source must fail at
      `z0 = 3.910`, `K = 2.864`. Its spurious half cell before the bath costs several per cent there.
- **G5, linear in what is injected.**
  - The check is `|A(2) - 2 A(1) + A(0)|/|A(1)| <= b` at the FH4 points.
  - `b` is the rounding bound computed per cell by the instrument:
    `b = m u (|Tr_ER| + |Tr_RE|)/|net|`. Here `m` is the frame count of the top rung, `u = 1.1e-16`,
    and the traces and net are those of `A(1)`. The derivation: each frame's update rounds each
    sector's trace at relative `u`, those errors accumulate over `m` frames, and the net is the
    difference of the two traces.
  - The bound is at most about `1e-5`. The review's emulation measured `8.8e-11` to `2.4e-8` against
    a worst case of `4e-6`.
  - *Plant:* `sv` scaled by `(1 + 1e-3 N_i)` gives a second difference of `2e-3` and must fail.
- **G6, convergence.**
  - At every cell that enters a staked number, the order of `|net|` in `1/n_M` lies in
    `[0.98, 1.05]`, and `|R(128) - R(64)|/|A| <= 0.01`.
  - The order range is the record's thermal range (`1.003` to `1.024`, `CONST_TAU_WALK.md`) padded by
    hand. It is not derived.
  - A cell that fails is NOT READ and named; a staked number resting on it is not read.
  - *Plant:* a ladder labelled `32, 64, 128` but built at `32, 64, 256` must fail the Richardson
    bound.
- **G7, interpolation.** The rule is the `1 %` direct re-run above, plus the edge-column rule.
  *Plant:* the `z0` axis shifted by one column must fail the `1 %` rule at the `K = 2.864`, `a = 1`
  maximum.

## What was already seen (disclosure)

- `CELL_WIDTH1_RESULTS.md`, every row.
- `FRAME_JOIN1_RESULTS.md`: the primary `n* = 1.686e4`, `kappa = 0.0358`, and the walk's maximum
  `|A_phys| = 5.49e-3` at `kappa* = 0.555`, at `K = 2.864`. Also `JOIN_INPUTS1_RESULTS.md`.
- `TWO_SECTOR_WALK.md`, tables 0 to 6. These include the blind `K = 50` to `60` rows and the
  crossing `K = 55.24` / `55.25` on the banked (`edges_geo`) ladder, in the full-source
  normalisation, with `kappa` maximised.
- `CONST_TAU_WALK.md`:
  - the tau-ladder `A_max` at `K = 10` (`3.53e-3`) and `K = 46` (`1.62e-3`);
  - the S3b formula `-Int rho z^-2`;
  - caveat (ii), "the frame count at the washout freeze-out (z about 8)".
- Also opened:
  - `FRAME_COEFF.md`, heads only;
  - `FRAMES_256_RESULTS.md`;
  - `ORDER_K261_STAKE.md`, which gives `zf = 9.03` at `K = 46`;
  - `unify/ORDER_LIMIT1_RESULTS.md`, which gives `zf = z_B + gamma`;
  - `BARYO_REPRO0_RESULTS.md`, heads only.
- The drafter's Python expectation numbers above (`expect.log`, `proxy.log`, `proxy_nt.log`,
  `z90.log`, `review_fix_arith.log`). They are the literature's equations at the staked `K` and
  `z0`, unread and single-sector: the expectation the run is tested against, not the walk.
- The review's numbers (`review/r1` to `r5`, listed under "Reviewer's off-point values"):
  - literature arithmetic off-point;
  - an emulation of the 8000-point grid's half-cell artifact;
  - a crude two-sector emulation at `K = 5`, `kappa = 0.05`. It shows a sign flip of the zero-start
    net (zero-start over thermal `-1.97` at `z0 = 0.5` to `-0.031` at `3.3`).
- The walk itself (`walk.rs`, `two_sector.rs`, `tick_data`) has not been run at a late start, at
  `K = 64.2`, or at `K = 55.24` on the tau ladder by anyone. The only late-start two-sector number
  anyone holds is the review's off-point emulation, which used midpoint frame tables.

## Where "fixed near one-eighth of the heavy mass" comes from

- **The source.** The sentence traces to `archive/2026-12-02/OBJECT.md` line 898: "The excess is
  fixed late, near one-eighth of the heavy mass, which is below that limit". It also traces to
  `CONST_TAU_WALK.md` caveat (ii): "the washout freeze-out (z about 8)".
- **The measured value.** The record's measured freeze-out is `zf = 9.03` at `K = 46`
  (`ORDER_K261_STAKE.md`). The literature's `z_B` is `8.6` at `K = 55.25`.
- **What it describes.** It is a statement about strong washout (`K` about 46 to 55), where the
  excess is fixed at `T ~ M/8`. FH3 tests that the start then does not matter.
- **What it does not describe.** It does not describe the row that sets `T* = 1.88e16` GeV. That row
  has `K = 2.864` and `z_B` about `4`, so the excess is fixed near `M/4`, about `4.7e15` GeV, at the
  bound itself.
- **The wrong condition.** "Fixed below the limit" is not the condition that matters. The start must
  be below `z_i^max = z_B - 2 e^{-3/K}`, about two units of `z` before `z_B` (BDP Eq. 127). At
  `K = 2.864` that is `3.26` with Eq. 59, or `2.15` with Eq. 62.

## Outside this campaign, named

- **`Delta L = 1` scatterings** are not in the model. BDP find them negligible for `K >> 1`. For the
  literature's efficiency at `K ~ 3` they raise production from zero abundance, and Giudice et al.
  find that thermal masses and top scatterings move `eta` by up to a factor 2 near `m~ ~ 1e-3` eV.
  For the frame's net the direction is unknown: more early production also enlarges the negative
  early phase.
- **`Delta L = 2` washout** is not in the model.
  - In the standard treatment it multiplies the efficiency by
    `exp(-(omega/z_B)(M/1e10 GeV)(m_bar/eV)^2)` (BDP Eq. 136, `omega = 0.186` for the Standard Model).
  - With the frame's spectrum (`m_bar^2 = 2.603e-3 eV^2`) the exponent is `229` at `M = 1.88e16` GeV
    and `79` at `6.43e15` GeV.
  - This is `PRIOR_ART.md`'s owed search ("before any statement of viability at 1e16 GeV"). It bears
    on the mechanism with or without a late start, and is its own campaign.
- **Yukawa perturbativity** is not imposed. `y = sqrt(m~ M)/v_u` is about `1.2` (`K = 2.864`), `5.2`
  (`55.24`) and `5.6` (`64.2`) at `M = 1.88e16` GeV.
- **Other campaigns.** Non-instant reheating (`T_max > T_RH`) is campaign 56's question. The
  gravitino bound at the first heat is campaign 73.

## Instrument (described, not written)

- **Where.** `engine/crates/holon-baryo/examples/first_heat.rs`, std only, single-threaded.
- **Library calls.**
  - `walk::{geomspace, Z0, Z1, NZ, Source, tick_data, source, limits, walk, Order}`. `limits` is
    used only on the record's thermal source, and as G4's plant.
  - `two_sector::{Ticks, two_sector_ticks, edges_tau, TauLadder, SOURCE_SHARE, decays_with,
    kappa_of_n, interp_cubic, fixed_points}`.
  - `holon_baryo::bessel_k_scaled`, and the joining constant as in `cell_width.rs`.
- **Its own functions.**
  - the late-start builder;
  - the trapezoid `Tr0` from `i_s`;
  - the absolute Richardson value;
  - the two tables;
  - the corner and labelled-reading scan;
  - `Q_max` and `Q_anti`, by a 3000-point log scan of `n'` in `[1, 1e9]` refined by golden section;
  - the RK4 quadrature of G4;
  - the per-cell G5 bound;
  - the plants.
- **Arguments.** `gates`, `tables K`, `read`.
- **Cost.**
  - The tick table costs `8000` grid compares per frame, about 9 microseconds per frame. That is
    `ORDER_K261_STAKE.md`'s calibration on the 18 s `n_M = 128` run of `CONST_TAU_WALK.md`.
  - Per `(K, z0, start)` the three rungs hold about 403,000 frames (`n_M (3600 - z0^2)/2` each),
    about 4 s.
  - Two starts times 43 columns times four `K` is 344 tables, about 22 core-minutes. The gates add a
    few tables; G1(b) uses `Ticks::new`, at twice the cost, at one `K`.
  - The walks over 61 `kappa` are under 1 % of that. Memory stays under 100 MB; the top rung's table
    is 5.5 MB.
- **How it runs.** One job at a time, each through
  `grace-sched run ... cargo run --release -p holon-baryo --example first_heat -- <arg>`.

## Order of work

1. This stake, frozen and committed alone.
2. The example with its gates and plants. `walk.rs` and `two_sector.rs` stay untouched.
3. `gates`, then `tables` per `K`, then `read`, each a scheduler job. Then `FIRST_HEAT1_RESULTS.md`,
   with every branch that fired.

## What the review changed

Each item points to the review's finding number.

**1. The spurious half cell before the bath.**

- 1a. `R_0` and G4's walk side are now the example's own trapezoid from `i_s`, with the Sym walk at
  `kappa = 0` on the aligned ladder as a cross-check. `limits()` is not used on a late source.
- 1b. G2(a) now reads "ends at or before `z[i_s-1]`".
- 1c. G2's unaligned-ladder comparison is replaced by a phase-shifted aligned ladder.
- 1d. A G4 plant is added: `Tr0` from the full-grid `limits()` must fail.
- 1e. The model section states that aligned frames evaluate `g` first at `z_s`.

**2. The sign.**

- 2a. The expectation now says the proxy assumes the thermal sign and the walk may flip it, and it
  quotes the review's off-point emulation.
- 2b. B3 now covers "`Q_max <= 0` at every corner: the late start leaves no matter-sign excess at
  any mass". `1/Q_max` is reported only when `Q_max > 0`.
- 2c. `Q_anti` has its own reported line.
- 2d. `z0` columns `0.01`, `0.05` and `0.1` are added (43 columns). The `z0 < 0.25` rule is
  replaced by the `0.01` column.

**3. The band.**

- 3a. The band is now the record's: `y` in `{0.465, 0.535, 0.615}` times `d` in
  `{d/1.15, d, 1.15 d}`, with `c` fixed. That is nine corners.
- 3b. tan beta 45/55 and `c` in `{2c, 3c}` become labelled readings, with their own branch B2c.
- 3c. The proxy table is recomputed on the record's band (`0.395` and `1.355`). The labelled
  readings are added (`1.006` and `1.35` at `a = 1`), and the stated expectation now reads B3 / B2 /
  B2c-at-the-edge.

**4. "Runs" carries its model condition.**

- 4a. B1 and N1 now read "decays and inverse decays only; `Delta L = 2` washout omitted", with
  `exp(-79)` to `exp(-229)`.
- 4b. The direction of `Delta L = 1` is stated: unknown for the frame's net, upward for the
  literature efficiency at `K ~ 3`.
- 4c. Yukawa perturbativity is named, with `y ~ 1.2`, `5.2` and `5.6`.

**5. G5.** The bar is now a per-cell rounding bound, `m u (|Tr_ER| + |Tr_RE|)/|net|` (at most about
`1e-5`), with its derivation. The plant is now `sv x (1 + 1e-3 N_i)`.

**6. The non-thermal cap.**

- 6a. The cap `f <= 1` is replaced by `f_peak <= 0.030`, from `sqrt(1 + f) - 1 <= 0.015`.
- 6b. `f_peak` is the maximum over `z` and counts the bath-made heavy states.
- 6c. The sneutrino's boson-number figure, `5.664e-3` (+17 %), is disclosed beside the record's
  convention.

**7. The FH2 and FH3 tolerance.**

- 7a. The tolerance is now per cell, `e(A_late) + e(A_th) + e(R_0)`, measured and reported. A cell
  with `tol > 2.3 %` (the linear sum of the ceilings) is NOT READ.
- 7b. FH3 now tests `|R_A/R_0 - 1|` and states the literature margin at `z0 = 5.5` (`R ~ 0.995`).

**8. The cell edge and the outcomes.**

- 8a. B1's text now reads "within 1 sigma of the measured value". The run prints whether
  `Q_max >= 1.0044`, the central value.
- 8b. An explicit NOT READ branch is added, on which FH4 is not read.
- 8c. FH4 now targets `0.9977 s A_th`. The proxy `N_req` is recomputed: `0.428` and `0.95`.

**9. The table's edges.**

- 9a. The false claims "`Q < 1e-2` below `z0 = 0.25`" and "below `1e-4` above `z0 = 10`" are removed.
- 9b. In their place, `Q` is reported at both edge columns, and a row whose edge `|Q|` exceeds
  `10 %` of `|Q_max|` is NOT READ.

**10. Minor items.**

- 10a. G2's plant now reads "g below `i_s` filled from `walk::source(K)`".
- 10b. G3's plant is on the LAST frame.
- 10c. G1(b) now has a plant: `decays` from the washout-on `sv` sum.
- 10d. G1(c) now has a plant (the joining constant at the Standard Model `g*`, `r = 2.823`) and uses
  the record's tolerances, `1e-3` and `2e-3`.
- 10e. G6's range is stated as the record's thermal range padded by hand.

**11. Citations and arithmetic.**

- 11a. `z_i^max` from Eq. 127 with Eq. 59 at `K = 2.864` is `3.26`, not `3.06`.
- 11b. `K = 55.2422`, the `p = 0.5` crossing, replaces `55.25` as the run value.
- 11c. FH2's expected `R_0` at `a = 1` is `0.181`.
- 11d. The review's computed numbers are added to the disclosure, and the sentence "computed by
  anyone" is amended.

**Not changed.** Anything the review did not ask for.

## Reviewer's off-point values (copied from the review)

- **Literature equations:** K = 2.0, 5.0, 30.0 and 80.0; z0 = 2.2, 3.3, 4.7 and 4.0 to 11.0;
  r = 0.030; the ΔL=2 exponent at M = 9e15, z_B = 5.
- **8000-point grid emulation:** NZ = 8000 and 16000.
- **Crude two-sector emulation:** K = 5.0, kappa = 0.05, p = 0.5, n_M = 32/64/128; z0 = 0.01
  (thermal), 0.5, 1.0, 2.2, 3.3 and 4.7.
- **Reused at staked values:** only the stake's own Q bound and the eta edge (pure arithmetic, no
  walk). The `z_B` and `z_i^max` formulas were also rechecked at K = 2.864, 11.43 and 55.25, as
  literature arithmetic.

The review's scripts and logs are in `review/`: `r1_formulas`, `r2_grid`, `r3_diag`, `r4_g5` and
`r5_sign`, each as `.py` with its `.log`.
