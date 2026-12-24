# NODES-READ-1 stake: which of beat P's 36 nodes a read keeps

Frozen 2026-12-02, before any number below is computed at the staked point. An adversarial reader
reviewed the draft with runs kept off this point (`T = 800`, `Phi = 1.3`, `|q| = 0.03, 0.06, 0.12`); its
fixes, made before the run, are B5's wording, the first paragraph of the last section, and the
statement of what `Gamma` is the rate of. Campaign 100.

## The question

`BEAT_CYCLE1_RESULTS.md` found 36 simple nodes on beat P, at five different speeds, and left open
where the colour count sits in a local walk. The read model turns a flavour vector about `z` by an
amount that depends on the mode's momentum, and then reads it. A mode that the beat does not turn
cannot be read away. This run asks which of the 36 nodes the beat leaves unturned, and how fast the
read removes flavour at each of the others.

## The model

`absorb1.rs` and `dial1.rs`, unchanged in their rules: a flavour Bloch vector `f` per mode, start
`f = n`, `n = (sin 60 deg, 0, cos 60 deg)`. Each of beat P's fifteen sub-steps `(axis a, size c)`
(the `SUBS` table of `dial1.rs`) turns `f` about `z` by `delta g(c k_a)`, with `g(x) = 1 - cos x`.
One read per beat keeps the part of `f` along `n` and scales the rest by `exp(-h)`. The history is
held still at the means `absorb1.rs` uses: `delta = 1.5 Phi / T = 3 / 512` and `h = 2 / T = 2 / 512`
(`Phi = 2`, `T = 512`), and again with `delta` ten times larger. The nodes are the zeros of beat P's
vector part, `k` in the Brillouin zone (`BEAT_CYCLE1_STAKE.md`); the model's own 4,096 modes sit on
the half-integer grid `k = 2 pi (m + 1/2) / 16` and are not nodes. The run reads the rate as a
function on the zone, evaluated at the nodes.

**Where `g = 1 - cos` is justified in the records.** It is not derived anywhere; it is stated.
`KERNEL_READ2_STAKE.md`, the instrument paragraph: "Sub-step `a` of frame `t` rotates `f` about the
flavour axis `z` by `w_a delta_t g(c_a k_a)`, with `g(x) = 1 - cos x`". Its claim paragraph assumes
only that each sub-step "advance[s] the flavour phase by an amount that depends on that axis's
momentum only" and that the thirds hold "for any `g`". `SPEC_S1R.md` §2 (commit `d9068737`; the file is
not in this tree) fixes it as TABLE1R: "`G[c-1][m] = 1.0 - cos(c k_m)`". `RENT_CUT1_STAKE.md` and
`DIAL1_STAKE.md` repeat it. No record gives a reason for the form. Every result below that names a
node as kept or removed rests on it, and plant P1 shows what another `g` does.

## Paper results (derived before the run)

**1. The turn over a beat.** Every sub-step turns `f` about `z`, so the turns commute and a mode of
momentum `k` is turned by `delta G(k)` over one beat, `G(k) = sum over the 15 sub-steps of g(c k_a)`.
Each axis takes the double step once and, summed over the three frames, four unit steps (frame 1:
axis 1 two unit steps, axis 2 two unit steps, axis 3 the double; the `SUBS` table repeats this cycled).
So `G(k) = sum over a of gamma(k_a)`, `gamma(k) = 4 (1 - cos k) + (1 - cos 2k)`.

**2. The unturned mode.** `G(k) = 0` needs every `gamma(k_a) = 0`, and `gamma` is a sum of two
non-negative terms that vanish together only at `k = 0` mod `2 pi`. So `G = 0` only at `(0,0,0)`.
There `f = n` is carried unchanged, `R n = n` for the read `R`, and nothing is removed at any
strength `h`. Among the 36 nodes that is the origin, with speeds `(1,1,1)`.

**3. Near the origin.** `gamma(k) = 4 k^2 - (5/6) k^4 + ...`, so `G = 4 |k|^2 - (5/6) sum_a k_a^4 + ...`:
isotropic at leading order. For `k = q e`, `|e| = 1`, `G = 4 q^2 - (5/6) s_4 q^4`, with `s_4 = sum_a e_a^4`
equal to `1`, `1/2`, `1/3` for `e = (1,0,0)`, `(1,1,0)/sqrt 2`, `(1,1,1)/sqrt 3`.

**4. `G` at the 36 nodes.** `gamma(pi) = 8`, `gamma(2 pi / 3) = gamma(4 pi / 3) = 7.5`,
`gamma(pi / 3) = gamma(5 pi / 3) = 3.5`, `gamma(pi / 2) = gamma(3 pi / 2) = 6`. By hand, from the table
of `BEAT_CYCLE1_RESULTS.md` (`k` in units of `pi`):

| orbit | nodes | `G` |
|---|---|---|
| `(0,0,0)` | 1 | 0 |
| `(1/3,0,0)`, `(5/3,0,0)` cycled | 6 | 3.5 |
| `(2/3,0,0)`, `(4/3,0,0)` cycled | 6 | 7.5 |
| `(1,0,0)` cycled | 3 | 8 |
| `(1,1,0)` cycled | 3 | 16 |
| `(1,1,1)` | 1 | 24 |
| half corners, entries `1/2` or `3/2` | 8 | 18 |
| `(0.212071, 0.212071, 1.787929)` and its like | 4 | about 4.858 |
| `(0.787929, 0.787929, 1.212071)` and its like | 4 | about 23.73 |

The two off-axis lines are hand arithmetic to three figures (`cos 0.212071 pi = 0.78614`, giving
`gamma = 1.6194` and `G = 4.858`; and `gamma = 7.9085`, `G = 23.73`); the brief's `4.855` differs by
`0.003`. Each off-axis line has four nodes, which is not an orbit of the cycle (orbits have 1 or 3), so
the instrument takes the nodes from the search and the table's other members are not assumed. The
smallest `G` among the other 35 is `3.5`, at the six `(1/3,0,0)`-like nodes.

**5. The loss per beat.** Over one beat the map on `f` is `M = R Rz(phi)`, `phi = delta G`, `R = n n^T +
e^{-h} (1 - n n^T)`. The read's position inside the beat does not matter: the turns commute, moving the
read conjugates `M` by a turn about `z`, and the eigenvalues are unchanged. The record's model has one
read per beat (the placement `j` of `dial1.rs`), and `h = 2 / T` is its mean width; the instrument uses
one read per beat, not three. Write `eps = e^{-h}`, `beta = 1 - eps`, `S = sin^2 60 deg = 3/4`,
`sigma = 1 - cos phi`. The characteristic polynomial is `lambda^3 - e_1 lambda^2 + e_2 lambda - eps^2`,
`e_1 = 1 + 2 eps - sigma (2 eps + beta S)`, `e_2 = eps (2 + eps) - eps sigma (2 - beta S)`. With
`u = 1 - lambda` it reads `u^3 - A u^2 + D u - P = 0`:
`P = beta (1 + eps) S sigma`, `D = beta^2 + sigma (2 eps + (2 + eps) beta S)`, `A = 2 beta + sigma (2 eps + beta S)`.
The rate is `Gamma(phi, h) = - ln (lambda_max^2)`, `lambda_max` the largest modulus of the three roots.

- **`phi = 0` exactly.** `sigma = 0`, `P = 0`, `u = 0`: `lambda = 1`, `Gamma = 0` exactly, at every `h`
  and with `S` whatever it is. The same holds for `S = 0` (a read along `z`) at every `phi`.
- **Weak turn, `phi << h`.** `u = P / D` to leading order, so `Gamma = 2 u = phi^2 S coth(h / 2)`
  (about `2 S phi^2 / h`). The component along `n` leaks at second order in `phi`. The relative
  correction is of order `(phi / h)^2`. This is the formula near the origin.
- **Fast turn, `phi >> h`.** `P / D` goes to `h S`: the real root `lambda = 1 - h S` (decay `2 h S = 1.5 h`)
  and a complex pair of squared modulus `eps^2 / lambda`, decay `h (2 - S) = 1.25 h`. The pair has the
  larger modulus, so `Gamma = 1.25 h`, independent of `phi`. With `y = 2 sigma / h^2` the crossover form is
  `Gamma = h (2 - S y / (1 + y))` when the pair dominates, which holds from `y` of about 8 upward.
- **The two limits are far apart at the standing values.** `phi / h = 1.5 G` (since `delta / h = 1.5`).
  At the origin's neighbourhood `|q| = 0.05`, `G = 0.01`, `phi / h = 0.015`: weak. At every node
  `G >= 3.5`, `phi / h >= 5.25`: fast. The brief's weak-turn estimate `(3.5 / 0.01)^2 = 1.2e5` does not
  apply at the nodes; the weak-turn law there saturates into `Gamma = 1.25 h`.

**6. Paper values at the standing values** (`h = 3.90625e-3`):
- `Gamma` near the origin, `|q| = 0.05`: `phi = 5.859e-5`, `Gamma = phi^2 S coth(h / 2) = 1.32e-6`,
  half-life `5.3e5` beats.
- `Gamma` at the 35 nodes: from `h (2 - S y / (1 + y))`, `4.98e-3` at `G = 3.5` (`y = 27.6`), `4.94e-3` at
  `4.858`, `4.90e-3` at `8`, `4.883e-3` at `G = 24` (`1.2501 h`). All 35 lie between `4.88e-3` and `5.0e-3`,
  half-lives `139` to `142` beats. The smallest `Gamma` is at the largest `G`, the far corner.
  Over the history `T = 512` that is `Gamma T = 2.5` for the nodes and `7e-4` near the origin.
- The ratio of the smallest node rate to the origin-neighbourhood rate is `4.883e-3 / 1.317e-6 = 3.7e3`.
  The uncertainty in the numerator is about 3 % (the fast-limit form drops terms of order `h / phi`).
- At `10 delta`: `phi / h = 0.15` near the origin, `Gamma = 1.3e-4` (weak form `1.32e-4`, times about
  `1 / (1 + y)` and a `+3 %` nonlinear correction); nodes `4.88e-3` (`1.25 h`). The ratio is about `37`.
- `Gamma(2q) / Gamma(q)` for `q = 0.05 -> 0.1`: `Gamma` goes as `G^2` and `G = 4 q^2 (1 - (5/24) s_4 q^2)`,
  so the ratio is `16 (1 - 3.1e-3 s_4)` from the quartic term, times `1 + 1.7e-3` from the order
  `(phi / h)^2` and `u / beta` corrections: `15.95` to `16.0`, depending on the direction.
- The spread across the three directions at `|q| = 0.05`: `Gamma` is a function of `G`, and `G` differs
  between directions by `(5/24) q^2 s_4 = 5.2e-4 s_4` of itself, so `Gamma` by `1.04e-3 s_4`. Between
  `s_4 = 1` and `s_4 = 1/3` that is `6.9e-4` of the mean. The bar is three times it, `2.1e-3`.

## The instrument (`engine/crates/holon-closure/examples/nodes_read1.rs`)

Rust, std only. It copies beat P's quaternion product, the Newton search, the central-difference
Jacobian and the singular values from `beat_cycle1.rs` (`24^3` starts and the 8 corners; a second search
from `30^3` starts must return the same set), keeps nodes with `|v| < 1e-11`, and for each prints `k / pi`,
the gap, the handedness and the three speeds as that file computes them. It then forms `G(k)` by summing
`g(c k_a)` over the fifteen `SUBS` entries (checked against `sum_a gamma(k_a)`), and `Gamma(phi, h)` from the
cubic of paper item 5, by scanning up from `u = 0` for the first sign change of `u^3 - A u^2 + D u - P` and
bisecting, then the other two roots from the quadratic. It prints the nodes by `G`, the ten orbits as
groups of equal `G`, and `Gamma` and the half-life `ln 2 / Gamma` in beats at `delta = 3/512` and at `10 delta`.
Near the origin it prints `Gamma` at `k = q e`, `q = 0.05, 0.1, 0.2`, for the three directions.

**G0, the instrument.** (a) The search returns 36 nodes, the second search the same set, each with
`|v| < 1e-9` and the sums of paper item 1 equal to `1e-12`. (b) The cubic's `e_1`, `e_2` and the
determinant equal the trace, the sum of principal minors and the determinant of the explicit 3 x 3 map
`R Rz` to `1e-13` at four points. (c) The map iterated on `f = n`, with `Gamma` taken from the mean log of
`|f|^2` per beat after a warm-up, agrees with the cubic's `Gamma` within 2 % at three points (the node
`G = 3.5` at the standing values, `|q| = 0.05` at the standing values, the node `G = 24` at `10 delta`).

## Staked

- **N1.** `G` vanishes at the origin node (`G < 1e-12`) and at no other node; the origin has speeds
  `(1,1,1)` within `1e-6`. The smallest `G` among the other 35 is `3.5` within `1e-6`, at exactly six nodes,
  each with two entries `0` and one entry `pi / 3` or `5 pi / 3`. The counts at `G = 7.5, 8, 16, 18, 24`
  are `6, 3, 3, 8, 1` within `1e-6`. The four-node off-axis lines are reported, with their `G`.
- **N2.** `Gamma` at the origin node is below `1e-14` at the standing values and at `10 delta`.
- **N3.** `Gamma > 1e-12` at each of the other 35 nodes at the standing values. The ratio of the smallest of
  them to the mean over the three directions of `Gamma` at `|q| = 0.05` exceeds `700` (paper `3.7e3`; the bar
  is a factor 5 below it).
- **N3b.** The same ratio at `10 delta` exceeds `7` (paper `37`).
- **N4.** `Gamma(0.1 e) / Gamma(0.05 e)` lies in `[15, 17]` for each of the three directions (paper `15.95` to `16.0`).
- **N5.** The spread, `(max - min) / mean`, of `Gamma` over the three directions at `|q| = 0.05` is below
  `2.1e-3` (paper `6.9e-4`).
- **Reported, not staked.** `G` at the eight off-axis nodes; every node's `Gamma` and half-life; `Gamma` at
  `|q| = 0.2` and the ratio `0.1 -> 0.2`; `Gamma T`; `Gamma` near the origin at `10 delta`.

## Plants

- **P1, `g = sin^2` instead of `1 - cos`.** It vanishes at every corner of the zone (`sin^2 k = 0` and
  `sin^2 2k = 0` at `k = 0, pi`). N1's test run with it must fail, leaving more than one unrotated node. The
  instrument lists them; the staked list is exactly the eight corners of the 36 nodes
  (`(0,0,0)`, `(1,0,0)` cycled, `(1,1,0)` cycled, `(1,1,1)`).
- **P2, a read along `z` itself (`n = z`, `S = 0`).** The read then commutes with the turn, `P = 0`, and
  `Gamma = 0` at every node. N3's test run with it must fail, with the smallest `Gamma` among the 35 below `1e-12`.

A plant passes when its test returns false in the stated way.

## Branches

The first that applies.
- **B1.** G0 fails, or P1 or P2 does not convict as stated: instrument or plant fault; nothing below is read.
- **B2.** N1 fails: more than one node is unrotated, or the minimum or the counts differ; the unrotated nodes are listed.
- **B3.** N1 holds and N2, N3 or N3b fails: the other nodes are not read away faster than the origin's
  neighbourhood by the staked margin; with the values.
- **B4.** N4 or N5 fails: the survivor is not isotropic to the staked order; with the ratios and the spread.
- **B5.** All hold: at `k = 0`, the one node of the 36 the beat does not turn, the read leaves the flavour
  vector untouched (`Gamma = 0` at every `h`). At the other 35 nodes the flavour coherence `|f|^2` decays at
  about `1.25 h` per beat; the part along `n` halves in twice the printed half-life. Near the origin
  `Gamma` goes as `G^2`, so as `|q|^4`, and is isotropic. For `g = 1 - cos`; the same holds for any `g >= 0`
  whose only zero is at `0 mod 2 pi`, and fails for `g = sin^2`, which leaves the eight corners.

## What it decides, and what it does not

It decides which momenta the read model's flavour turn leaves alone, and how fast the read depolarises
the flavour of the others. It does not say that any mode is removed, that a node's particle is gone, or
that the excess is carried by the turned modes: a turned mode stays in the model's sum with its flavour
vector decayed. `G` is a function on the whole zone with one zero, at `k = 0`; the 36 nodes are sample
points of it, and the speeds `(1,1,1)` are the beat's own at the origin, not something the read selects.
Near the origin `Gamma T = 108 q^4` at the standing values, so a mode keeps its flavour over the history
for `|q|` below about `0.3`.

It is a statement of the read model, and it rests on the rotation law `g = 1 - cos`. The records give no
reason for that form (see the model). The law has the form of Wilson's term for lattice fermions
(K. Wilson, 1977, named from memory; the source is to be opened and credited as a convergent finding),
and such a term is known to cost chiral symmetry. This run does not examine that cost.
The kept node is the origin because `1 - cos` vanishes only at `k = 0`; with a law that vanishes at the
corners, P1 shows the eight corners kept instead. The run does not say that the model's read is nature's,
or that the origin node is a particle. It evaluates the rate on the zone at the nodes; the model's own modes
sit off the nodes, and a mode near the origin is kept at the `|q|^4` rate of the table, not exactly.
The still history holds `delta` and `h` at their means; the moving history changes the numbers and not the
vanishing at the origin. It does not touch the one-loop slowing of the electron (`kappa = -6.56`), which is a
separate run.
