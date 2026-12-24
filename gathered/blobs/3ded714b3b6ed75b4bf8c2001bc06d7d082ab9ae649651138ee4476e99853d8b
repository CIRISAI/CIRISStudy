# HAND-1, amendment 1: the logarithms of light's response on the beat, from its 36 nodes

2026-12-09. Committed alone, before any integral of HAND-1 is taken. `HAND1_STAKE.md` section 5 requires it: "The
coefficient of `ln(1 / q)` in `Z_E` and in `Z_B` is derived by hand from the 36 nodes ... The read is not taken
without it." Nothing else in the stake changes.

**What has been seen:** the referee's pointwise checks (`hand1_runs/referee_pointwise.txt`: the list code against
`lorentz.rs`, G-H1b, G-H2, G-H0, plants P-H3 and P-H8) and the node arithmetic below
(`hand1_runs/logs_from_nodes.txt`, from `engine/crates/holon-unify/examples/hand1_logs.rs`). No integral over the
zone exists; no value of `Z_E`, `Z_B`, `Delta` or `delta_gamma` exists on any list.

## The derivation

Near a node `k0` the beat's matrix is `U = s (1 - i sigma . (J dk))` with `s = +-1`. Per frame the velocity matrix is
`V = J / 3`; write `G = V^T V`. A change of variable `p = V dk` turns the node into one cone of unit speed with
`d^3 k = d^3 p / |det V|`, the scalar field's momentum `q` into `V q`, and the link's current into `V^T` times the
cone's. With the single cone's logarithm `1 / (12 pi^2)` for each of `Z_E` and `Z_B` (`LORENTZ1_STAKE.md`, gate G2):

- in `Z_E^(j)`: `c_E(j) = sum over nodes of s G_jj / (12 pi^2 |det V|)`;
- in `Z_B` for the link `A_a` at `q e_j`: `c_B(j, a) = sum over nodes of s (G_jj G_aa - G_ja^2) / (12 pi^2 |det V|)`.

The sign `s` is the node's: at `U = -1` the filled band `e^{+i Omega}` is the cone's upper half, and the response
changes sign (`LORENTZ1_STAKE.md`, section 4: four cones at `+4` and four at `-4` on the single frame).

## The nodes (`lorentz3c_runs/geometry/NODES.md`), each kind's share in units of `1 / (12 pi^2)`

| nodes | count | `U` | `|det V|` | electric, each | magnetic, each |
|---|---|---|---|---|---|
| origin | 1 | `+1` | `1` | `+1.0000` | `+1.0000` |
| `(+-pi/3) e_a` | 6 | `-1` | `1/72` | `-25.3333` | `-1.3380` |
| `(+-2pi/3) e_a` | 6 | `+1` | `1/8` | `+4.0000` | `+1.3750` |
| `pi e_a` | 3 | `-1` | `1/9` | `-3.6667` | `-0.7037` |
| `(pi, pi, 0)` and `(+-pi/2)^3` with product positive | 7 | `+1` | `1/27` | `+3.0000` | `+0.3333` |
| `(pi, pi, pi)` and `(+-pi/2)^3` with product negative | 5 | `-1` | `1/27` | `-3.0000` | `-0.3333` |
| off the axes at `theta = 0.2121 pi` | 4 | `-1` | `0.008362` | `-19.6505` | `-0.4623` |
| off the axes at `pi - theta` | 4 | `-1` | `0.069840` | `-3.0826` | `-0.5729` |
| **all 36** | | 14 at `+1`, 22 at `-1` | | **`-222.9325`** | **`-4.3630`** |

The same arithmetic on the single frame's 8 nodes gives `0` and `0`, which is theorem T1.

## Staked

- `c_E(j) = -222.9325 / (12 pi^2) = -1.882315` on each of the 3 axes.
- `c_B(j, a) = -4.3630 / (12 pi^2) = -0.036838` for each of the 6 pairs: the two polarisations carry one logarithm.
- **`L = c_E - c_B = -1.845477` for each of the 6 pairs `(j, a)`.** Against the stake's edge, `|L| / 2 = 0.92` where
  outcome 2 begins at `4.56e-6`.
- **Forecast: outcome 2, RUNS.** Light's deficit on the beat falls by `0.92` for each unit of `e^2` and each factor
  of `e` in `1 / q`. Of the 36 cones 35 are slower than light, and the slow ones at `U = -1` carry the sum.
- C-H4's reading of this: the fitted `L` within `5 %` of `-1.845477` on each of the 6 pairs is AS DERIVED; a fitted
  `L` outside it is reported against the table above, node kind by node kind, and is a finding about the nodes'
  weights.

## What the forecast says of the record

The electron's price `X_F` was read with light held to its first band and carries no logarithm
(`LORENTZ3C_ROUTE_R.md`). Light's own response sums over the electron's whole zone, all 36 cones, and nothing in it
is held to a band. That is the footing the two sides do not share. Reading light's response with the electron held
to the origin's cone is the next stake's, and is not taken here.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-BAR-FROM-THE-READ, M-SPINE-UNREAD, M-LOOP-BLIND.

- M-PLANT-OBS, M-PLANT-SECTOR: no plant is added; P-H6 of the stake is nonzero in the sector the plant acts on.
- M-BAR-FROM-THE-READ: the `5 %` band is the bar LORENTZ-1's gate G2 set for this same coefficient, fixed here
  before any integral exists.
- M-SPINE-UNREAD: the stake's section 0 stands.
- M-LOOP-BLIND: as the stake.

witness: `CIRISHolon.StraightLine.step2_three_frames_one_beat`, `CIRISHolon.StraightLine.beat_axes_alike`.
