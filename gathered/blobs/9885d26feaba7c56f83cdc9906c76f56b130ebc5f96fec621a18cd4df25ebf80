# ARITH-1 stake: the critics' arithmetic, recomputed in one record

Frozen 2026-12-02, before any number below is computed by machine. An adversarial reader reviewed the draft (compile check and hand arithmetic only, nothing run); its fixes, made before the run, are: the meson figures and the K4 lower end are restated at their hand-recomputed values (the record's differ at the last digit), a compile error and a false tie in J3 are removed, and the instrument checks are labelled. Campaign 68. Instrument: `engine/crates/holon-unify/examples/arith1.rs` (std only; calls `links::nonrelativistic_meson`, `group::groups`, `Algebra::irreps_up_to`, `cell::species_total`, `cell::cell_length`, `units::M_PLANCK_GEV`).

## The question

Each figure the critics recomputed is recomputed here from its stated inputs with plain arithmetic, and compared with the digits the record quotes.

## The rounding rule

Half away from zero at the last printed digit. A figure quoted to `s` significant digits holds when the computed value rounded to `s` significant digits equals it. The example prints the rounded value beside the staked one.

## Inputs and formulas, with the expected value

### M. The lightest meson on the chain (`LINKS1_STAKE.md` S5 and its slip note)

Formula `M/g = 2 m/g + 1.0188 (sigma^2 / (m/g))^(1/3)`, `sigma = C_F / 2` in units of `g`, `m/g = 1.6`; `1.0188` is the first zero of Ai' (`links.rs`, `nonrelativistic_meson`). `C_F = 4/3` for SU(3), `3/4` for SU(2). The paper value for SU(2) is `3.5196` (Banuls et al., as typed in `LINKS1_STAKE.md` S5).

- **M1.** SU(3): the computed value reads `3.8647`, and differs from the record's `3.8648` at the last digit (both printed).
- **M2.** SU(2): `3.6530`, against the record's `3.6529` (both printed).
- **M3.** The ratio `3.5196 / M2` (unrounded `M2`): `0.96349`, against the record's `0.96351` (both printed).
- **M4.** The centre `M1 x M3`: `3.7236`, against the record's `3.7238` (both printed).
- **M5 (instrument check).** The record's own chain with its printed intermediates: `3.2 + 1.0188 x 0.6525 = 3.8648`; `3.5196 / 3.6529 = 0.96351`; `3.8648 x 0.96351 = 3.7238`.
- **M6.** Each of M1 to M4 agrees with the record's quoted figure to a relative `5e-4`.

### G. GROUP-1's count (`GROUP1_RESULTS.md`; `group.rs`)

- **G1.** `groups()` returns `30` listed algebras (A1-A8, B2-B8, C3-C8, D4-D8, E6, E7, F4, G2); E8, also of rank 8, is the thirty-first and is not in `groups()`.
- **G2.** `29` of them have an irreducible representation of dimension `2` to `32`; the one without is E7.
- **G3.** The number of irreducible representations of dimension `2` to `32` over the `30` is `132`.
- **G4.** E7: no nontrivial irreducible representation of dimension at most `55`; the smallest is `56`.
- **G5.** E8, the thirty-first and not in `groups()`: no nontrivial irreducible representation of dimension at most `247`; the smallest is `248`.
- **G6.** The `52` complex, `50` real and `30` pseudoreal representations and the `4` anomaly-free hits are from the record, not recomputed here. The observable universe's radius of about `46` billion light-years (H10) is also from the record.

### C. The cell length (`CELL1_RESULTS.md`; `cell.rs`)

`l = 2 sqrt(k)`, `k` the species-counted total from `species_total(k1)`, `k1 = 0.434303` nat per boundary cell (the walk mean at G = 256).

- **C1.** The mean of the three axis cuts `0.19387, 0.38874, 0.72030` is `0.4343`.
- **C2.** `k_total` reads `2.63`, `3.11`, `3.45` (low, central, high) to three digits.
- **C3.** `l` reads `3.25`, `3.53`, `3.71` to three digits.
- **C4.** `w_F = k1 / 8 = 0.05429`; one Weyl cone alone gives `l = 0.466`.
- The printed `k = 2.63` and `3.45` would give `3.24` and `3.71`; the staked `l` comes from the unrounded `k`.

### K. `kappa alpha / pi` at `alpha = 1/105` (`LORENTZ1_RESULTS.md`, `LORENTZ2_RESULTS.md`, `LORENTZ1_STAKE.md` L1)

- **K1.** `kappa = -6.5584` (with the partners) gives `-1.99e-2`.
- **K2.** `kappa = -3.063` (split walk) gives `-9.3e-3`.
- **K3.** `kappa = -4.690` (Cayley walk) gives `-1.4e-2`.
- **K4.** The staked band `kappa` in `[0.11, 0.30]` gives `3.3e-4` to `9e-4`. The record's printed `3.5e-4` (`LORENTZ1_STAKE.md` L1) is what `alpha = 1/100` gives; the run prints that comparison as a reported line.

### J. The joining constant over `n*` (`FRAME_JOIN1_STAKE.md`, `FRAME_JOIN1_RUN.txt`; `frame.rs`)

`K_join = sqrt(3/8pi) (M_Pl/v)^4 / h`, `h = 1.66 sqrt(g*)`, `M_Pl = 1.220890e19` GeV (`units::M_PLANCK_GEV`), `v = 174` GeV. `n* = 1.68561e4` (primary row). `N_meas` from H. `r = (K_join / n*) / N_meas`.

- **J1.** `K_join` at `g* = 106.75`: `4.883e65`.
- **J2.** `sqrt(3/8pi) / h` at `g* = 106.75`: `0.0201`.
- **J3.** `K_join` at `g* = 228.75`: `3.336e65` (4 digits; the value is `3.3355020e65`).
- **J4.** `N_pred = K_join / n*`: `1.979e61`.
- **J5.** `r`: `1.929`.
- **J6.** `r` with the printed `4.883e65`: `2.823`.
- **J7.** The margin `(2 - r) / 2`: `0.036`, that is `3.6 %`.

### H. The horizon, the Hubble radius, `3 / N^2` (`FRAME_SUMMARY.txt`; `frame.rs` constants: `l_P = 1.616255e-35` m, `t_P = 5.391247e-44` s, `c = 2.99792458e8` m/s, `1 Mpc = 3.0857e22` m, `1 yr = 3.15576e7` s; `H0 = 67.4`, `Omega_Lambda = 0.685`)

- **H1.** `n = c / (H0 l_P) = 8.491895e60` cells.
- **H2.** `N = n / sqrt(Omega_Lambda) = 1.026028e61` cells.
- **H3.** `3 / N^2 = 2.849723e-122` per cell squared.
- **H4.** The same in metres, `3 / (N^2 l_P^2) = 1.090895e-52` per square metre.
- **H5.** The horizon radius `N l_P = 1.658e26` m.
- **H6 (instrument check, with H7).** The horizon in light-years, `N l_P / (c x 1 yr)`: `17.5` billion.
- **H7 (instrument check, the same quantity as H6).** `N t_P` in billions of years: `17.52849` (`FRAME_SUMMARY.txt`, `n_frames_gyr`).
- **H8 (instrument check).** `n / N = 0.8276473`.
- **H9.** The Hubble radius `c / H0` in light-years: `14.5` billion.

## Plants (all must be caught)

- **PM.** `sigma = C_F` in place of `C_F / 2` gives an SU(3) value that does not round to `3.8648`.
- **PG.** E7 searched to dimension `56` finds a nontrivial representation, so G4's statement "none below 56" depends on the bound as stated.
- **PC.** `l = 2 k` in place of `2 sqrt(k)` does not give `3.25` and `3.71`.
- **PK.** `alpha = 1/137.036` in place of `1/105` does not give `-1.99e-2`.
- **PH (instrument check).** `N = n`, with no `1 / sqrt(Omega_Lambda)`, does not give `17.5` billion light-years.

## Hand pre-check (disclosure)

Before the run the meson chain was checked by hand. The cube roots are `(5/18)^(1/3) = 0.652478` and `(45/512)^(1/3) = 0.444612`, which give `3.86474`, `3.65297`, `0.96349`, `3.7236`. The record's figures carry the rounded cube root `0.6525` and the rounded SU(2) value `3.6529`; with those intermediates the chain reproduces them (M5). For K4, `0.11 alpha / pi = 3.333e-4` at `alpha = 1/105`. These are hand arithmetic at six digits and are staked as M1 to M4 and K4; every other statement is staked to hold as the record quotes it.

## Branches (the first that applies)

- **B1.** A plant is not caught: instrument fault; nothing below is read.
- **B2.** Every staked figure holds, including the corrected figures M1 to M4 and K4.
- **B3.** A corrected figure itself fails (M1 to M4 or K4): the values are printed.
- **B4.** Any other staked figure fails: the lines marked `FAILS` are the finding, each with its computed value.

## What it decides, and what it does not

It decides whether each quoted figure follows from its stated inputs and formula to its quoted digits. It does not test the inputs against nature, it does not rerun the lattice, the walk or the group search beyond the entry points named, and it does not recompute the group classes (G6) or the observable universe's radius (H10).

## Figures the record must correct

| record figure | corrected figure | file that prints it |
|---|---|---|
| `3.8648` | `3.8647` | `conformance/unify/LINKS1_STAKE.md` (slip note) |
| `3.6529` | `3.6530` | `conformance/unify/LINKS1_STAKE.md` (slip note) |
| `0.96351` | `0.96349` | `conformance/unify/LINKS1_STAKE.md` (slip note) |
| `3.7238` | `3.7236` | `conformance/unify/LINKS1_STAKE.md`, `PREDICTIONS.md` item 13 |
| `3.5e-4` | `3.3e-4` | `conformance/unify/LORENTZ1_STAKE.md` L1 |
