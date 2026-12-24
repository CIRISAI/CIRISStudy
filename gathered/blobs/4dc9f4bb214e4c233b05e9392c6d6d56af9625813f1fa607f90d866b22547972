# ORDER_K261 stake: the order coefficient at washout strength K = 261

Written 2026-12-02, before any number of this campaign is computed by machine. Campaign 39 of `CAMPAIGNS.md`: the walk at `K = 261`, where the closed form says `c_max = 3/8`. Instrument: `engine/crates/holon-baryo/examples/order_k261.rs` (`cargo run --release -p holon-baryo --example order_k261`, argument: `K`, default 261). Run through `grace-sched`.

## The question

The order coefficient is `c(kappa; K, p) = d ln Tr_sym / d ln kappa = lim n D(n)`, with `D = (Tr_RE - Tr_ER) / Tr_sym` on the banked ladder `edges_geo(n)` (`CONST_TAU_WALK.md` S1, `FRAME_COEFF.md`; the two-sector net is `-c/n` times the symmetric yield, `TWO_SECTOR_WALK.md`). Its maximum over the reader's rate `kappa` is `c_max(K, p)`. The banked walk reaches `K = 60` (`TWO_SECTOR_WALK.md`, table 6). The question: what does the walk give at `K = 261`, the strength at which the closed form crosses `3/8`?

## The model

The walk of `engine/crates/holon-baryo/src/walk.rs` unchanged: `source(K)` on the 8000-point grid from `Z0 = 0.01` to `Z1 = 60`, `walk(.., Order::RE | ER | Sym, true, true)`, `defect_coefficient_scan` on `FRAME_LADDER = 16..512`, the 121-point `kappa` grid `kgrid()` (`1e-2` to `1e4`), `peak` for the parabolic refinement in `ln kappa`. This is the method of table 6 of `TWO_SECTOR_WALK.md`, with `K` changed and nothing else. `K` enters only through `source(K)`: the decay parameter in `D = K z K1/K2` and the washout `W = (K/4) z^3 K1 e^-z`. Two-sector assignments: lepton ER, antilepton RE.

## Paper results

The closed form (`conformance/unify/ORDER_LIMIT1_RESULTS.md`, `engine/crates/holon-unify/src/order_limit.rs`):

```
c_max(K) = max_x  x F'(x) / F(x),   F(x) = 1 + r x e^-x [ Lambda - ln x + Ei(x) ],   x = 2 p (1-p) kappa zf
Lambda(K) = (K/2) Int A0 (1 - e^{-Int_z W}) dz - gamma,    r = zbar / zf
c ~ (1 - x) u / (1 + u),  u = L x,  L = Lambda + gamma,   maximal at u = sqrt(L):   c_max = 1 - 2 / sqrt(L) + O(1/L)
```

Deriving `3/8` on paper. Setting `c_max = 3/8` in the leading series gives `2 / sqrt(L) = 5/8`, `sqrt(L) = 16/5`, `L = 256/25 = 10.24`. The flux logarithm is `L = ln zf + (1/3) ln K + C0/2 + O(1)` with `C0 = -1.2399`, and `zf` the mean freeze-out position (`zf = 9.03` at `K = 46`, growing as `ln K`). The record's table puts the crossing of `0.375` at `K = 260.9` by the quadrature form `c_max(K) = c_max_from(plateau(K).flux - gamma, zbar / zf)`, with `c_max(261) = 0.3750` printed. The staked formula value `F` is that function evaluated at `K = 261`, `p = 0.5`: `F = 0.3750` (the instrument prints it from the same code; the stake uses `|F - 0.375| <= 2e-4`). `p` enters the formula only as a rescaling of `kappa` (`x = 2 p (1-p) kappa zf`), so `c_max` does not depend on `p` at this order; the dropped second-order zone term `c2^2 = (2p-1)^2` is zero at `p = 0.5` and carries `p = 0.3`.

How the earlier points approached their predictions (`F` minus measured, from `TWO_SECTOR_WALK.md` tables 6 and `ORDER_LIMIT1_RESULTS.md`):

| K | 8 | 12 | 20 | 30 | 46 | 50 | 55 | 60 |
|---|---|---|---|---|---|---|---|---|
| p = 0.5 | +0.0091 | +0.0044 | +0.0020 | +0.0010 | +0.0005 | +0.0004 | +0.00035 | +0.00035 |
| p = 0.3 | +0.0212 | +0.0118 | +0.0057 | +0.0033 | +0.0018 | +0.0015 | +0.0014 | +0.0012 |

The formula sits above the walk at every `K` from 8 to 60, by an amount that falls with `K` (power-law trend `K^-1.4` to `K^-1.7` from 30 to 60; the last three p = 0.5 rows are flat at about 0.00035 within the 5e-5 rounding of the printed forward values). Extrapolated to `K = 261` the p = 0.5 offset is between 0.00004 (power-law trend) and 0.00035 (flat); the p = 0.3 offset is between 0.00016 and 0.0012. The instrument's own accuracy: the identity `c = d ln Tr_sym / d ln kappa` holds at 12 of 12 cells with worst error `5.3e-5` (`CONST_TAU_WALK.md` S1, bound `5e-4`), the Richardson error `c_err` of the ladder is under `2.1e-5` of the value at every `K` 50 to 60 row, and the order in `1/n` is `1.0000` at every row.

## Staked

Every statement is at `K = 261`; `F` is the formula's `c_max(261, 0.5)`, `c60 = 0.35335` the banked `K = 60`, `p = 0.5` value.

- **H1, the climb to 3/8.** `p = 0.5`: the measured `c_max` lies in `[F - 0.0005, F + 0.0001]`, which is `[0.3745, 0.3751]` at `F = 0.3750`. The lower edge is the `K = 46` offset (the largest of the approach, 0.0005) plus the `5.3e-5` of the instrument; the upper edge allows the walk to sit above the formula by the instrument's accuracy and no more.
- **H2, the second flavour mix.** `p = 0.3`: `F - c_max` lies in `[-0.0001, +0.0015]`. The upper edge is the `K = 50` offset (0.00154) rounded down: the offset falls with `K`.
- **H3, the p gap.** `0 <= c_max(p = 0.5) - c_max(p = 0.3) < 0.0009`, below the `K = 60` gap `0.00088` because the gap falls with `K`.
- **H4, the reader's rate at the maximum.** `p = 0.5`: the measured `kappa@max` is within 6 % of the formula's `kappa_at_max(261, 0.5)` (the record's offsets: 8 % at `K = 8`, 3.5 % at `K = 46`, the walk above the formula), and the maximum is interior to the grid for both `p`.
- **H5, convergence.** At the peak grid point, for both `p`: the order of `D` in `1/n` is `1 +- 0.002`, and `c_err / c <= 1e-4`.
- **H6, the climb from 60.** `c_max(261) - c60` lies in `[0.0210, 0.0220]` (from `[0.3745, 0.3751] - 0.35335`, widened by the `5e-5` of the banked value).
- **H7, the rejected alternative.** The power-in-`K` fit of route F (`ORDER_LIMIT1_RESULTS.md`: `c = 0.3707 - 0.2255 / K^0.607`) gives `c(261) = 0.3630`. The measured `c_max` at `p = 0.5` is farther than `0.008` from `0.3630`: the walk separates the logarithm from the power law.
- **E0, the instrument at a banked point.** The same code at `K = 60` returns `c_max = 0.35335 +- 0.00005` and `kappa@max = 0.0946 +- 0.0005` at `p = 0.5`. At `K = 261` the unread yield of the walk, `Tr0` from `walk(Sym, kappa = 0)` on `edges_geo(128)`, agrees with the quadrature `plateau(261).tr0` within `3e-3` (the `K = 46` agreement is `2.2e-3`, the 8000-point grid's error), so the grid carries `K = 261`.

## Plants

- **P1, delta = 0.** Both sectors in the same order (ER-ER, RE-RE, Sym-Sym) at `K = 261`, `p = 0.3, 0.5`, `kappa = 0.1, 0.3`, every `n` of the ladder: worst `|net| / |total| <= 1e-12`. The record's value at `K = 50` to `60` is exactly 0.
- **P2, the sign of delta reversed.** At the peak `kappa`, `n = 256`: `D' = (Tr_ER - Tr_RE) / Tr_sym` satisfies `D' + D = 0` exactly, and `D > 0` there (the banked `c` is positive at the maximum, so the net lepton-minus-antilepton asymmetry is negative with lepton = ER).
- **P3, the plateau removed.** The formula with the flux restricted to the freeze-out zone (`c_max_without_plateau(261)`) misses the measured `c_max` by more than `0.01`; it is the model without the logarithm.
- **P4, the wrong flavour weight.** The formula with `lambda = 2 kappa` (`c_max_with_weight(261, 2)`) equals `c_max(261)` to `1e-6`: the maximum does not see the weight, only `kappa@max` does.

## Branches (the first that applies)

- **B1: E0, P1 or P2 fails.** Instrument fault (the grid or the ladder does not carry `K = 261`); nothing below is read.
- **B2: H1 fails above (`c_max > F + 0.0001`).** The walk climbs faster than the closed form; the offset changes sign.
- **B3: H1 fails below (`c_max < F - 0.0005`).** The neglected second-order term does not keep falling at `K = 261`; the closed form needs its next order, and the offset is reported at `K = 261`.
- **B4: H1 holds and any of H2 to H7, P3, P4 fails.** The maximum is where the formula puts it, and the structure around it (the `p` dependence, the `kappa` at the maximum, the convergence or the power-law exclusion) is not; the failing statements are reported with their numbers.
- **B5: everything holds.** The order coefficient of the walk passes `3/8` at `K = 261` inside the band, climbing as `1 - 2/sqrt(L)` with `L ~ (1/3) ln K + ln ln K`, not as the power law; the formula's offset has fallen below `0.0005` at `p = 0.5`.

## Cost

Frames: `n` frames per e-fold times `ln(Z1 / Z0) = 8.70` e-folds, so `edges_geo(512)` has about 4460 frames and the three rungs `128, 256, 512` of `defect_coefficient_scan` about 7800. Cells: 121 `kappa` values times 2 values of `p`. Sectors: three walks per rung (RE, ER, Sym) in the scan, two sectors in the plants. The tick table costs `8000` grid compares per frame (about 9 microseconds per frame per walk, calibrated on the 18 s of the `n_M = 128` run); the walks themselves are `121 x 4460 x 3` three-state updates per rung. One core, under 100 MB, about 10 s for the whole instrument including the `K = 60` check and the quadrature of the formula. The existing entry point `two_sector_walk 6` runs table 6 at `K = 50, 55, 60` only; the new example takes `K` as an argument and reuses the same library calls.

## What it decides, and what it does not

The value of the walk's order coefficient at `K = 261` against the closed form's `3/8`. It does not say that `c_inf = 1` (that is the closed form's limit, reached only as `ln K -> infinity`), and it is arithmetic on the two-flavour toy, not a statement about the universe.
