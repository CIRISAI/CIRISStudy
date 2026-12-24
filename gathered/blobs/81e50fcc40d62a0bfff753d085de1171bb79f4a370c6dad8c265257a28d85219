# FRAME-CHECKS-1 results: the closed loop, the step orders, one reader

Stake `FRAME_CHECKS1_STAKE.md` (e14ed61b), committed alone before the code. Code
`engine/crates/holon-baryo/examples/frame_checks.rs`; full output `FRAME_CHECKS1_RUN.txt`.
Run 2026-12-02. The plant passes (`n* = 1.68561e4`, `r = 1.92861`). Every row's direct re-run
agrees to `1.9e-5` or better.

## The result

**With the loop closed on the lightest neutrino, so that the measured horizon is no longer an
input, and with the engine's own tau Yukawa at the spectrum's tan beta 48.9 (`y = 0.5673`),
the predicted final horizon is `1.8899` times the measured one. At tan beta 50 (`0.601`) it is
`1.4512` and at 55 (`0.811`) it is `0.6367`. The reader's range brackets 1, and each row is a
fixed point of the walk, the joining relation and the neutrino mass together.**

## A. The loop closed (campaign 61), at the typed reader `y = 0.535`

The loop converges in 13 passes to `r = 2.67516`, `K = 1.75151`, `T* = 2.2103e16` GeV, lightest
neutrino `1.3698` meV, normal-ordering sum `60.280` meV. A1: converges OUTSIDE `[1/2, 2]`. The
expectation typed in the stake (`1.6` to `1.9`) was wrong in direction: a lighter neutrino
weakens the washout, which lowers `n*` and raises `r`.

## C. One reader (campaign 59)

| reader | y | n* | T* (GeV) | r, open loop | lightest (meV) | |
|---|---|---|---|---|---|---|
| tan beta 48.9, engine | 0.5673 | 2.03174e4 | 1.7094e16 | 1.6000 | 1.771 | inside |
| tan beta 48.9, typed table | 0.508 | 1.41971e4 | 2.0450e16 | 2.2898 | 1.480 | outside |
| tan beta 45, engine | 0.467 | 1.06166e4 | 2.3648e16 | 3.0621 | 1.280 | outside |
| tan beta 50, engine | 0.601 | 2.41983e4 | 1.5664e16 | 1.3434 | 1.933 | inside |
| tan beta 55, engine | 0.811 | 5.01090e4 | 1.0885e16 | 0.6488 | 2.781 | inside |

C1: inside at the engine's `0.5673`. C2: the engine's range over tan beta 45 to 55 runs from
`3.0621` to `0.6488` and contains 1. The typed table (`0.421`, `0.535`, `0.732`) came from a
note that is not in the repository; the engine's values are `conformance/unify/MASSES1_RUN.txt`.

## D. The loop closed at the engine's readers (added after the first run)

| reader | y | passes | K | n* | T* (GeV) | r, closed loop | lightest (meV) | sum (meV) | |
|---|---|---|---|---|---|---|---|---|---|
| tan beta 48.9 | 0.5673 | 9 | 2.0839 | 1.72015e4 | 1.8578e16 | 1.8899 | 1.6297 | 60.593 | inside |
| tan beta 50 | 0.601 | 7 | 2.3781 | 2.24012e4 | 1.6280e16 | 1.4512 | 1.8597 | 60.876 | inside |
| tan beta 55 | 0.811 | 4 | 3.5900 | 5.10564e4 | 1.0783e16 | 0.6367 | 2.8076 | 62.115 | inside |
| tan beta 45 | 0.467 | 18 | | | | no root | | | |

At tan beta 45 the loop runs away: the washout falls to `K = 0.0186` and the fixed point is lost.
The closed loop exists for readers of `0.5673` and above among those run. The lightest neutrino
it gives is `1.63` to `2.81` meV and the sum `60.59` to `62.12` meV, below `64.2`.

## B. The step orders (campaign 76)

At `K = 2.8642`, `kappa = 0.0358`:

| lepton, antilepton | A_phys | over (ER, RE) |
|---|---|---|
| ER, RE | +1.152116e-3 | +1.000000 |
| ER, Sym | +5.760583e-4 | +0.500000 |
| Sym, RE | +5.760577e-4 | +0.500000 |
| Sym, Sym | 0 | 0 |
| RE, ER | -1.152116e-3 | -1.000000 |

B1: all four hold. The excess is the first-order term of the split step. A symmetric split in both
sectors gives none; one symmetric sector gives half. The frame's statement is therefore that the
frame is finite and that the two sectors are read one frame apart; what fixes which sector is read
first is campaign 71.

## Campaign 60

The engine function gives `S_NO = 61.360` meV and `S_IO = 101.264` meV. The earlier log line is
superseded by `FRAME_CHECKS1_RUN.txt`.
