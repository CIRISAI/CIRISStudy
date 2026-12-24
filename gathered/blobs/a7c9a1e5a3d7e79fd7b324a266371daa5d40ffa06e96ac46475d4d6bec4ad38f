# FRAMES_256 stake: the fixed-duration walk at n_M = 256 (460800 frames)

Frozen 2026-12-02, before any number at `n_M = 256` is computed by machine. An adversarial reader ran the instrument off this point (top `n_M` 32 and 64); its fixes, made before the run, are F1's lower edge, the count of included cells, and P2 moved out of B1. The rung campaign 24 asks for is printed as `x(256)` and `R(256)`; the stake asks the law behind it. Campaign 24 of `CAMPAIGNS.md`: the walk at `n_M = 256`, which was refused under a scheduler limit. Instrument: `engine/crates/holon-baryo/examples/frames_256.rs` (`cargo run --release -p holon-baryo --example frames_256`, argument: top `n_M`, default 256). Run through `grace-sched`.

## The question

On frames of fixed duration in cosmic time (`edges_tau(n_M, Z0, Z1)`, ticks uniform in `z^2`, `n(z) = n_M z^2` frames per Hubble time, `n_M` the rate at `z = 1`) the order defect `D = (Tr_RE - Tr_ER) / Tr_sym` is first order in `1/n_M` with the coefficient `a = lim n_M D` (`CONST_TAU_WALK.md`). The record's ladder stops at `n_M = 128` (230400 frames). What does the rung `n_M = 256` give, and does it keep the record's trend?

## The model

`engine/crates/holon-baryo/examples/const_tau.rs`, mode `tau`, unchanged: `K = 10, 46`, `p = 0.5`, the 12 cells of `CONST_TAU_PRED.md` (`kappa = 0.0889, 0.1581, 0.2812, 0.5, 1, 5`), `x(n_M) = n_M D(n_M)`, Richardson `R(n) = 2 x(n) - x(n/2)`. The committed prediction `a_pred` is the `n_ref = 1024` column of `CONST_TAU_PRED.md` (`a_pred = -sum_k rho_k / z_k^2`, made from the symmetric walk on `edges_geo` and never from `edges_tau`). `n_M` enters only through the frame count: `edges_tau` has `1800 n_M` frames (`(Z1^2 - Z0^2) n_M / 2`).

## Paper results

The excess over the committed prediction is `e(n) = x(n) - a_pred`. The record's rungs (`CONST_TAU_WALK.md`, S3 table), `e(n)` and the ratio of successive excesses:

| K, kappa | e(8) | e(16) | e(32) | e(64) | e(128) | ratios |
|---|---|---|---|---|---|---|
| 10, 0.0889 | -5.45e-3 | -1.72e-3 | -5.01e-4 | -1.39e-4 | -3.68e-5 | 0.316, 0.291, 0.277, 0.265 |
| 10, 0.1581 | -6.28e-3 | -1.99e-3 | -5.79e-4 | -1.61e-4 | -4.24e-5 | 0.316, 0.292, 0.278, 0.264 |
| 46, 0.0889 | -6.83e-2 | -2.80e-2 | -9.0e-3 | -2.63e-3 | -7.3e-4 | 0.41, 0.32, 0.29, 0.277 |

The excess falls by a factor between 3 and 4 per doubling, the factor tending to 4 from above: `e(n)` is second order in `1/n_M`, so `x(n)` has no first-order term in `1/n_M` over `a_pred` and `D = a_pred / n_M + O(1/n_M^3)`. This is the record's own trend, not derived here. The brief's first-order law (`x = a + b / n_M`, ratio `e(256) / e(128) = 1/2`) is refused by every rung of the record, where the ratios are `0.27` to `0.29` at `64 -> 128`. The Richardson value, which assumes the first-order law, is biased by `-2 e(n)` when `e` is second order: `R(128) - a_pred = 2 e(128) - e(64)`, which at `K = 10`, `kappa = 0.1581` is `+7.6e-5`, the record's `-0.0983` (Richardson, `-9.83296e-2`) against `-0.0984` (`a_pred = -9.84055e-2`). With `e(256) = rho e(128)`, `rho` near `0.26`, `R(256) - a_pred = (2 rho - 1) e(128)`, about `+2.0e-5`: `R(256) = -0.09838` rounds to `-0.0984`.

The cells with `|a_pred|` small carry no ratio: an included cell has `|e(128)| > 20 |a_pred(1024) - a_pred(512)|` (the prediction's own convergence). By the record this includes 10 of the 12 cells (K = 10, kappa 5 and K = 46, kappa 5 are excluded).

## Staked

Statements at `n_M = 256` over the included cells.

- **F1, the excess ratio.** `e(256) / e(128)` lies in `[0.22, 0.29]` at every included cell (the lower edge allows `0.017` for the prediction's own error at the smallest cell). The record's `e(128) / e(64)` is `0.264` to `0.278` and falls toward `0.25`: the next ratio sits near `0.26` (`K = 10`) and `0.27` (`K = 46`).
- **F2, the coefficient.** At `K = 10`, `kappa = 0.1581`: `|R(256) - a_pred| <= 0.5 |R(128) - a_pred|`, i.e. at most `3.8e-5` against `7.6e-5`, and `R(256)` rounds to `-0.0984`. At every included cell `|R(256) - a_pred| / |R(128) - a_pred|` lies in `[0.15, 0.45]` (paper value near `0.27`: with `rho = 0.26` and `R(128) - a_pred = 2 e(128) - e(64) = -1.77 e(128)` the ratio is `0.48 / 1.77`).
- **F3, the order.** At every included cell the order `q` (slope of `-ln|D|` on `ln n_M`, last three rungs `64, 128, 256`) is closer to 1 than the record's `q` at `32, 64, 128`.
- **F4, the sign.** At every cell with `|a_pred| >= 0.02` (10 of 12), `x(256)` has the sign of `a_pred`.
- **F5, the count.** At least 8 of the 12 cells are included.

## Plants

- **P1, the banked ladder.** On `edges_geo` (`n = 128, 256`) the same excess `x(n) - a_pred` has ratio near `1` (`x -> c`, and `c` is of the opposite sign to `a_pred` at the K = 10, 46 cells with `kappa <= 0.28`): at no included cell does the ratio fall in `[0.23, 0.29]`.
- **P2, reported with B3, not a plant.** Whether any included cell's `e(256) / e(128)` lies in the first-order law's band `[0.45, 0.55]`.
- **P3, the sign of the order reversed.** `x' = n_M (Tr_ER - Tr_RE) / Tr_sym` equals `-x` exactly (`|x + x'| <= 1e-12 |x|`) at `K = 10`, `kappa = 0.1581`, `n_M = 256`.

## Branches (the first that applies)

- **B1: P1 or P3 fails.** Instrument fault; nothing below is read.
- **B2: F5 fails.** The ratio is undefined on too few cells; the committed prediction is too coarse for `n_M = 256`.
- **B3: F1 fails.** The convergence at `n_M = 256` leaves the record's second-order trend; the ratios are reported, and a ratio in `[0.45, 0.55]` would restore the first-order law the Richardson step assumes.
- **B4: F1 holds and F2, F3 or F4 fails.** The trend holds and the extrapolated coefficient or the order does not follow from it; reported with the numbers.
- **B5: everything holds.** The excess over `a_pred` is second order in `1/n_M` through `n_M = 256`, and `a_tau` of the record (Richardson, first order) is biased by `-2 e(n)`: the committed prediction `a_pred` is the limit to the stated size, and `R(256)` moves toward it by the factor `0.27` of `R(128)`'s distance.

## Cost

Frames: `1800 n_M`, which is `460800` at `n_M = 256` and `921600` summed over the ladder `16, 32, 64, 128, 256` (`n_M = 8` is dropped: the record's ladder is kept from 16). Cells: `6 kappa` for each of `K = 10, 46`, `p = 0.5` (the `kappa` of one `walk` call share one tick table). Sectors: three walks per rung and `K` (RE, ER, Sym), each rebuilding the tick table (`walk` calls `tick_data`), at about 8000 grid compares and one interpolation per frame: calibrated on the record's run (`345600` frames over `n_M = 8..128`, two `K`, three walks, 18 s) at `8.7` microseconds per frame per walk, the run is `8.7e-6 x 921600 x 3 x 2 = 48 s` plus the geo-ladder plants (under 1 s). One core, under 100 MB (three vectors of `460800` doubles per walk). It fits in one scheduler job of under ten minutes; the record's `n_M = 128` job needed `3 GB` requested, and the instrument needs none of it. The existing example `const_tau tau` fixes the ladder at `8..128`; the new example takes the top rung as an argument.

## What it decides, and what it does not

The convergence law of the fixed-duration walk past the rung of the record and the size of the Richardson bias in `a_tau`. It does not change the epoch of `CONST_TAU_WALK.md`, which uses Richardson on `n_M = 32, 64, 128`, and it is arithmetic on the two-flavour toy.
