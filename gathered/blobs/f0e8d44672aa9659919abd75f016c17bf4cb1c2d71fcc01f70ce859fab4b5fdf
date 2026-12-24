# FRAME-CHECKS-1 stake: three short runs on FRAME-JOIN-1's instrument

Campaigns 61, 76 and 59. Written 2026-12-02 before any number below is computed. Committed alone.
All inputs not named are FRAME-JOIN-1's primary row (`g* = 228.75`, `d = 8.92e-3`, `c = 4.83e-3`,
`eta = 6.1e-10`, `v = 174` GeV, `sin^2 beta = 0.9996`, ladder 32, 64, 128, largest root, `p = 0.5`).
A row whose direct re-run differs from the interpolated root by more than 1 % is not read.

## A. The horizon without the measured horizon (campaign 61)

FRAME-JOIN-1 set the washout strength `K` from the lightest neutrino at the MEASURED horizon
(`2.24` meV). Here the loop is closed: start at `2.24` meV; compute `K`, the walk, `n*`, `N_pred`;
set the lightest mass to `lightest_mass_mev(N_pred)`; repeat until `r = N_pred / N_meas` changes by
less than `1e-4` relative, at most 30 passes. `N_meas` then enters only as the unit `r` is quoted in.
Read at tan beta 50 (`y = 0.535`).
Expected, typed now: from the two banked rows (`K = 2.864`, `r = 1.929`; `K = 11.43`, `r = 2.879`) the
fixed point is `r` between `1.6` and `1.9`.
Outcome A1: converges with `r` inside `[1/2, 2]` (the horizon result does not depend on the measured
horizon as an input) / converges outside / does not converge in 30 passes.

## B. The step orders, all pairs (campaign 76)

`A_phys` at `K` from 2.24 meV, `kappa = 0.0358`, for (lepton, antilepton) orders (ER, RE), (ER, Sym),
(Sym, RE), (Sym, Sym), (RE, ER).
Expected: (Sym, Sym) is 0 exactly; (ER, Sym) and (Sym, RE) are each half of (ER, RE) within 1 %;
(RE, ER) is minus (ER, RE).
Outcome B1: all four hold (the excess is the first-order term of the split, and a symmetric split in
both sectors gives none) / any fails, with the values.

## C. One reader for the join and the spectrum (campaign 59)

The spectrum's survivors sit at tan beta `48.9`. Two readers there: `y = 0.5673`, the engine's own tau
Yukawa at the unification scale at tan beta 48.93 (`conformance/unify/MASSES1_RUN.txt`), and
`y = 0.508`, the join's typed table interpolated to 48.9 (log-linear between 0.421 at 45 and 0.535 at 50).
Also the engine's values at 45, 50, 55: `0.467`, `0.601`, `0.811`.
Expected: `r` near `1.6` at `0.5673` and above `2` at `0.508`.
Outcome C1, read at `y = 0.5673`: `r` inside `[1/2, 2]` / outside. The `0.508` row and the three
engine rows are reported beside it. C2: the range of `r` over the engine's 45 to 55 contains 1 / does not.

## Plant

P: (ER, RE) at `y = 0.535`, `K` from 2.24 meV reproduces `n* = 1.686e4`, `r = 1.929` within `1e-3`.
