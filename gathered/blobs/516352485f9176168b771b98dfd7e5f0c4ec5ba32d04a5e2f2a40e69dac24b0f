# ONE-READ-1, amendment 1: G9's N4 bar; which form of the read reads which row, and the operator form's second read; how `beta` is formed

Frozen 2026-12-07, committed alone on main before any tier read of ONE-READ-1. It amends `ONE_READ1_STAKE.md` (frozen
2026-12-07): G9's N4 bar; which form of the shared path reads which row; a second read of each headline number of floors 1,
2, 3 and 5 through the operator form, with derived bars; how `beta` is formed. It adds four plants. Nothing else in the stake
changes: no branch, no other bar, no grid point.

## What was seen when this was written

Every number below was known before this amendment was drafted. The referee's gates ran on the CPU on 2026-12-07, branch
`omega/one-read1-run` (commits `aa65b095` and `8f96b5c4`; records `conformance/omega/one_read1/`). No tier has run.

- **G9's N4 was red as frozen.** The walk's ratio `Gamma(0.1 e)/Gamma(0.05 e)` was off the exact cubic by up to `5.8e-12` relative at
  `chi = 15°` and `30°`, and within `1.3e-12` at `45°` to `90°`, against the frozen `1e-12` (`g9.txt`). G9's 35 nodes read `4.9e-15`.
- **G7's `p` edges through a Bloch round trip read off zero.** The first referee pass applied the read as `bloch(n, e)` on
  `u = (X, 0, (A - B)/2)` and back. At `p = 1` (`K = 17`, off the grid) the net per decay read `-4.4e-16`; over G7's 108 edge cases
  the round trip is nonzero in 94, largest `8.0e-15`.
- **Every other referee gate was green:** G0 (i), (ii), (iii); G6 (a) and (b), EXACT; G8 at `1.1e-14`.
- **The plants' landings:** P1 `0.097` to `0.406`; P2 `0.030459`; P3 `0.01`; P5 `7.1e-3`; P6 `F(6) = 0.399437`; P7 `0.81`
  relative; P8 `-3.3882e-5`; P9 108 of 108 held modes not shareable with `|D_k(15)|` doubling with `T`; P10 `98.857 %`.
- Two faults in the referee's harness were found and fixed before these were read (`g0_first_harness_fault.txt`,
  `g9_first_harness_fault.txt`).
- **The records' headline numbers, at each record's own point, through the carrier form and the operator form**
  (`records_flavour.txt`, `records_sector.txt`; section 2): every carrier-form value equals its instrument's. Every
  operator-form value sits within its derived bound of the carrier form, at most `1.3e-4` of it.
- **The two-sector tier's blind reviewer** measured off the grid that through the Bloch round trip G2's offset-1 identity and A4
  still read `0` and the `p` edges are nonzero at 54 of 60 points; this referee's record shows 94 of 108, largest `8.0e-15`.

Both bars below were set after those values were seen. Each is derived from the rounding of the quantities involved, not from the
values: the derivation is stated with each, and each bar is checked against a plant that must turn it red.

## 1. G9's N4: the bar

**As frozen:** the ratio within `1e-12` relative.

**Amended:** each of the two rates `Gamma_walk(q e)`, `q = 0.05, 0.1`, within `max(1e-12 Gamma_exact, 16 u beta)` of the exact
cubic, with `u = 2^-53` and `beta = 1.0 - e` (section 3), at every `chi`, node-law `h` and direction; and the walk's ratio within
the sum of the two rates' relative bars of the exact ratio. The 35 nodes' bar is unchanged (`1e-12` relative).

**Derivation.** The walk's beat is `I + D`, and its read's part is `D_R = -beta (I - n n^T)`, formed from `beta` and `n`'s bits, so
every entry of `D_R` carries a rounding of a few `u beta`. Near the origin the slowest rate is `-2 ln(1 + mu)` for `mu` the simple
eigenvalue of `D` nearest `0`, which a perturbation `dD` moves by at most `|dD|`; so the rate is fixed only to a few `u beta`, and
`16 u beta` allows eight units of it. Far from the origin `1e-12` relative is the larger and binds.

| `h` | `beta = 1.0 - e` | the floor `16 u beta` |
|---|---|---|
| `1/512` | `0.00195122` | `3.466e-18` |
| `2/512` | `0.00389863` | `6.925e-18` |
| `4/512` | `0.00778206` | `1.382e-17` |

The floor does not depend on `chi`. The axis's own `n . n - 1`, read in double-double from its bits, is `3.7e-17` (`15°`), `5.0e-17`
(`30°`), `-2.0e-17` (`45°`), `2.4e-17` (`60°`), `3.7e-17` (`75°`), `3.7e-33` (`90°`); in f64 arithmetic `n . n` rounds to exactly
`1` at all six. The residual is the rounding of `D_R`'s entries, not the axis's norm: a floor of `2 beta |n . n - 1|` reads
`1.4e-19` at `15°`, `h = 1/512`, where the walk sits `3.0e-19` from the exact cubic, and `1.6e-19` at `45°`, `h = 2/512`, where it
sits `1.5e-18`; so that floor would stay red, and it is not used. The diagnostic (`amend1_g9diag.txt`) prints, at N4's 108
momenta, `|Gamma_walk - Gamma_exact|` from `8.5e-22` to `2.0e-18`, at most `0.23` of `16 u beta`.

## 2. G7's `p` edges, G2's offset-1 identity and G3's A4 through the shared path

**Unchanged: all three stay EXACT `0`.** The shared path meets them through its carrier form.

`holon_closure::one_read` (commit `8f96b5c4`, SHA-256 digest `8e4779e502f855a90faa274451eca0e69ee0fb760f1535e422e37edc80cf1ab9`) applies
the read in each carrier's own operation order:
- `apply_sector(y, s2, c2, e)` adds `(e - 1) c` along the damped direction and never rewrites the kept part. It is `readop`'s
  arithmetic, and it equals `readop` and both trace closures in every bit (0 of 6,000 components differ).
- `apply_flavour(f, n, e)` is `read_vec`'s order, and it equals `read_vec` in every bit (0 of 3,000).
- Each agrees with `bloch` (built from the Kraus form) within `4.4e-16`.

The two-sector tier reads through `apply_sector`.

Through each form, on the referee (`amend1_baryo_exact.txt`):

| EXACT row | `apply_sector` | `bloch` round trip | `bloch_minus_identity` round trip |
|---|---|---|---|
| G2's offset-1 identity, rungs 32, 64, 128 | `0`, `0`, `0` | `0`, `0`, `0` | `0`, `0`, `0` |
| G3's A4 | `0` (the record's instrument `0`) | `0` | `0` |
| G7's `p` edges, 108 cases | `0` in 108 | nonzero in 94, largest `8.0e-15` | `0` in 108 |

**Why the Bloch round trip misses.** `bloch(n, e)` built from the Kraus form is diagonal only to rounding at `n = ±z`, and the
round trip rewrites `A` and `B` from `(A + B)/2 ± u_z`. So read and travel commute only to rounding, and the trace moves by a few
ulp. The carrier form never touches the kept part's bits, so at the edge read and travel commute exactly, as in the record's
instrument. No bar is loosened.

### 2a. What the carrier forms do not show

Reproducing floors 2 and 3's numbers through `apply_sector`, and floors 1 and 5's through `apply_flavour`, holds BY CONSTRUCTION:
each is its instrument's own operation order with `e` passed in. So it is not the evidence for one read. The evidence is G0's
comparison of each with the Kraus form: `bloch`, the Pauli transfer of `kraus(n . sigma, e)`, agrees with `apply_flavour` and
with `apply_sector` within `4.4e-16`, and with `read_matrix` within `5.7e-16`. That comparison, not the appliers' equality with
their own instruments, is what H1 rests on. Exactness to the bit belongs to an operation order, not to an operator.

### 2b. The second read: each headline number through the operator form

So that the stake still tests one operator on the floors whose carrier forms reproduce their records by construction, each
headline number of floors 1, 2, 3 and 5 is also computed through the operator form, and set against the carrier form's value
and against the banked value.
- **Floors 1 and 5:** `bloch(n, e)` applied to the flavour vector.
- **Floors 2 and 3:** `bloch(n, e)` around section 3's map: `(A, B, X) -> u = (X, 0, (A - B)/2)`, `u -> bloch u`, then
  `A, B = (A + B)/2 +- u_z`, `X = u_x`.

**The bar is derived from rounding, not from the differences.**
- **One application.** One application of either form moves each component by at most `E` times the state's largest
  component. On the flavour carrier `E = 32 u`, on the two-sector carrier `E = 64 u`, with `u = 2^-53`. `bloch`'s entries lie
  within `5.1 u` of the exact read (G0 (i)), the product adds three multiplications and two additions, the round trip adds two
  more, and the instrument order's own rounding is of the same size. `32 u` and `64 u` cover each with room.
- **Propagation.** Every other step of each walk is the same bits in both forms, and every step is non-expansive:
  - on the flavour vector: turns are isometries, the read contracts, the pump contracts by `1 - a`;
  - on the two-sector state: the read keeps the trace and contracts `u`; the travel scales `A - eq` and `X` by at most `1`.
    In the norm `|dTr| + 2 |du|`, the travel's two cases (`dTr = 0`; `du = 0`) leave it unchanged.

  So a difference made at one application is not amplified later, and the differences add.

The bounds, with each record's own counts:

| row | bound, operator form against carrier form | with the record's numbers | measured |
|---|---|---|---|
| G1-op, RENT-CUT-1 `rho_ss` | `sqrt 3 E / a` (the pump's contraction sums the beats geometrically) | `6.15e-13` | `1.7e-16` |
| G1-op, RENT-CUT-1 `rent/rho_ss` | `sqrt 3 E (1 + r/a) / rho_ss` | `4.80e-13` | `2.5e-16` |
| G1-op, the half, tenth and hundredth beats | the same integers when the crossing's margin exceeds the `rho` bound | `41`, `153`, `340` | equal |
| G1-op, HELD-READS-1's `F(5)`, `F(10)` | `dD <= 2 sqrt 3 E (T_1^2/3 + 2 T_2^2 + 8 T_3^2/3)` over Richardson on `T = 256, 512, 1024`; `dF <= (dD_p + |F| dD_15) / |D_15|` | `6.2e-7`, `7.8e-7` | `9.4e-12`, `1.7e-13` |
| G5-op, NODES-READ-1's eight node rates | `2 sqrt 3 E` (an eigenvalue moves by at most the map's change) | `1.23e-14` absolute | `2.3e-16` |
| G2-op, FRAME-SIXTEEN-1's seven ratios | per trace `6 E N Y` (`N` reads, `Y` the largest component), carried through `f = n (dTr)/(2 decays)`, `A = 2 f_128 - f_64` and the ratio to the unit | `2.7e-3` to `6.1e-3` | `5.5e-10` to `1.3e-8` |
| G2-op, FRAME-WORDS-1's `A_phys(10|01)` and the ratios | the same | `2.33e-6` on `A` (`2.0e-3` relative) | `1e-12` |
| G3-op, the 18 nets of the three banked points | `6 E N Y / decays` per sector | largest `8.3e-5` relative | at most `1.3e-4` of the bound |
| G3-op, A4, A5 | the same | `8.1e-9` absolute | A4 `0`; A5 `3e-15` |
| G7-op, the `p` edges, 108 cases | the same: `6 E N Y / decays` per sector, about `1.9e-10 / decays` at 512 frames per Hubble time | per case | largest `8.0e-15` |

**What the bounds decide.** They are worst-case sums.
- On floors 1 and 5 they are tight enough to convict a width off by `1e-9`.
- On floor 3 they convict a width off by `1e-3`, not `1e-9`.
- On A5 the bound exceeds the value itself, so A5's operator-form row decides nothing beyond its bound, and is reported.
- Two rows are width-free by the forced results themselves: HELD-READS-1's thirds (HELD-CHARGE-1 Part A, COR-1: the share does not
  depend on the read) and FRAME-SIXTEEN-1's ratios (the read moments' line at first order). No plant on the read's width can
  convict them. Their plants are the place plants already staked: P6 (`F(6) = 0.399437`) and P10 (`98.857 %`).

The p edges' operator-form read carries its derived bar where it is not exactly `0`. Their EXACT row is read through
`apply_sector`.

**The rows these add** (each a gate; red is FAULT): G1-op, G2-op, G3-op, G5-op and G7-op as in the table above. Each is held to
its derived bound, and, against the banked value, to that bound plus half a unit in the banked value's last printed place.

### 2c. Which form reads which row

| row of the stake | the form that reads it |
|---|---|
| G1, G5 (floors 1 and 5's headline numbers, bit for bit with the instrument) | `apply_flavour` (instrument order) |
| G1-op, G5-op | `bloch` on the flavour vector |
| G2, G3, G7's `p` edges, G2's offset-1 identity, G3's A4 (EXACT) | `apply_sector` (instrument order) |
| G2-op, G3-op, G7-op | `bloch` around section 3's map |
| G9 (the nodes and N4) | `bloch_minus_identity` (the read's `R - I`, `beta = 1.0 - e`) |
| G3's CPT identity, G6 (c), the dilated walk | `one_read::dilation` and `reduce` |
| G4, G0 (iii) (channel (a) on the plane) | `kraus(P_on s_n, 2 e^-h - 1)` |
| G0 | all of them against `bloch` and `read_matrix` |

## 3. How `beta` is formed, and three facts of the shared path's arithmetic

- **`beta = 1.0 - e`**, with `e` the same exponential the floor's instrument forms. The instruments form `e - 1.0`, as `readop`'s
  `((-kappa * hh).exp() - 1.0)` does, and `1.0 - e` is its exact negative in IEEE arithmetic. So the shared path and the
  instrument order agree on those bits.
- No tier forms `beta` any other way: there is no `expm1`. A tier takes `e` from the kernel's certified exponential.
- The referee's first G9 runs formed `beta = -expm1(-h)`. The G9 harness now forms `beta = 1.0 - e`. NODES-READ-1's exact cubic,
  `gamma()`, is the reference and keeps its own `-expm1(-h)` as written in `nodes_read1.rs`. Its `beta` differs from `1.0 - e` by
  at most one ulp of `1`, about `1.1e-13` of `beta` at `h = 1/512`, which moves a rate by that fraction: at N4's momenta at most
  `1.6e-18` absolute, within the floor.
- **For the tiers to reproduce, from `one_read.rs` as it stands:**
  - `CMat::mul` skips a left factor equal to `[0, 0]`, and the test `x == [0.0, 0.0]` is true for `+0` and `-0`.
  - `kraus`'s refusal checks use `max_diff`: `powi(2)` of each difference's parts, `sqrt`, a fold with `f64::max`.
  - `dilation` takes `theta` and calls `cos` and `sin`. On the kernel these are the half-angle square roots.

## 4. Four plants

plants: each must turn its amended row red. A plant **fails** if the row stays green, and the run is then FAULT.

| plant | row | the failing outcome it must produce | nonzero in |
|---|---|---|---|
| A1-P1 the read's axis mis-normalised by `1e-9` (`n -> (1 + 1e-9) n`, `D_R = -beta (I - n n^T)` built around `kraus`'s refusal) | G9's N4 | the largest `|Gamma_walk - Gamma_exact|` reads `2.25e6` times the amended bar at `chi = 15°` and `60°`, `h = 2/512` (clean: `0.055` and `0.135` of it); `kraus` refuses the axis outright | every N4 momentum, every direction |
| A1-P2 the read at the edge taken through the Bloch round trip in place of `apply_sector` | G7's `p` edges | the net per decay is nonzero in 94 of 108 cases, largest `8.0e-15`, against EXACT `0` | both sectors, every frame of the 94 cases |
| A1-P3 a width off by `1e-9` in the operator form only (`h -> h (1 + 1e-9)`) | G1-op, G5-op | `rho_ss` moves `5.39e-11` (bound `6.15e-13`), `rent/rho` `4.21e-11` (bound `4.80e-13`); every node rate `4.9e-12` (bound `1.23e-14`) | every HALF16 mode; every turning node |
| A1-P4 a width off by `1e-3` in the operator form only (`kappa h -> kappa h (1 + 1e-3)`) | G3-op | every one of the 18 nets moves by at least `12.2` times its bound; the forward net of A5's setup moves `3.2e-8` (bound `8.1e-9`) | both sectors, every frame |

**Why A1-P2 is not a tilted axis.** A read tilted off the edge by `s2 = 1e-12` (an off-diagonal part of that size) leaves the net
at exactly `0` in all 108 cases. So does `s2 = 1e-8`. `s2 = 1e-6` is nonzero in 68 of 108, largest `7.1e-15`. The edge feels a
tilt only at second order: the tilt makes a coherence from the population difference, and the coherence returns to the
populations only at the next read. So a tilt of `1e-12` moves the trace by about `1e-24`, below one ulp of the populations, and
cannot convict. The Bloch round trip is the failure the EXACT row guards: a read that rewrites the kept part.

misfits: M-PLANT-OBS (each plant's landing value is computed on the referee (`records_flavour.txt`, `records_sector.txt`, `amend1_*.txt`), on the carrier of record, before this amendment's
commit), M-PLANT-SECTOR (each plant's nonzero states named in its row), M-SPINE-UNREAD (contacted: no spine statement is read or
tested here; the rows amended are rounding bars on carrier arithmetic).

witness: read_axis (Read: the kept axis is fixed by every member; G9's near-origin rate is a perturbation of that fixed vector)
witness: read_read (Read: reads on one axis compose; the carrier forms apply one member per read event)
witness: origin_no_turn (Forced: G7's origin row is unchanged by this amendment)
