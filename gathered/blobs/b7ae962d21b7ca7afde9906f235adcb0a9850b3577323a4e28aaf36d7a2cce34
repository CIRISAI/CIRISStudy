# DBETA-1 stake: the effective Majorana mass of the frame's lightest neutrino

Frozen 2026-12-02. The hand values below were worked before the instrument existed. An
adversarial reader reviewed the draft; against its brief it ran the instrument once at the staked
inputs before this freeze, and saw every stake hold and branch B2. That run is recorded here as
seen: the instrument's first run was not blind to the reviewer. The fixes below (items on
monotonicity, the branches, the reaches, the prediction's wording, plant P2) were made after it
and change no number. Campaign 97.

Arithmetic on the frame's lightest neutrino and the measured mixing; no claim about nature beyond
the statements below.

## The question

The frame fixes the lightest neutrino at `m1 = 2.2404` meV (`FRAME_JOIN1_RESULTS.md`), with a range
of `1.63` to `2.81` meV over `tan beta` (`STEELMAN.md`, "The same count sets dark energy"). In
normal ordering the measured splittings and angles then fix the effective mass of neutrinoless
double-beta decay up to the two Majorana phases. What band does the join give for `m_bb`, and
where does it sit against the experiments?

## The model

Normal ordering: `m1` lightest, `m2 = sqrt(m1^2 + Dm21)`, `m3 = sqrt(m1^2 + Dm31)`.
`m_bb = | c12^2 c13^2 m1 + s12^2 c13^2 m2 e^{ia} + s13^2 m3 e^{ib} |`, both phases free
(Dolinski, Poon, Rodejohann, arXiv:1902.04097, Eq. 3). Call the three terms `t1, t2, t3`.
Closed form over the phases: max = `t1 + t2 + t3`; min = `max(0, largest - the other two)`.
`theta_23` and `delta_CP` do not enter. The nuclear matrix elements enter the experiments'
reaches, not the band.
Monotone in every input (the sign of each derivative is fixed), so the corners and the two `m1`
ends are the extremes; the `0.01` step in `m1` is a cross-check.

## Inputs, with sources

- NuFIT 6.1 with the Super-Kamiokande atmospheric data (`SOURCES1.md`), best fit, 1 sigma: `Dm21 = 7.537e-5 eV^2` (+0.094, -0.10);
  `Dm31 = 2.511e-3 eV^2` (+0.021, -0.020); `sin^2 th12 = 0.3088 +-0.0067`;
  `sin^2 th13 = 0.02248` (+0.00055, -0.00059).
- NuFIT 6.0 (`SOURCES1.md`): `Dm21 = 7.49e-5`, `Dm31 = 2.513e-3`, `sin^2 th12 = 0.308`,
  `sin^2 th13 = 0.02215`. Used for the record's paper values (`SOURCES2.md`: `0.065` to `5.32`).
- The lightest mass: `2.2404` meV at the join, `1.63` to `2.81` meV over `tan beta`; the sum
  `60.6`, `61.36`, `62.1` meV at those three values (`STEELMAN.md`).
- Reaches in `m_bb` (`SOURCES2.md`): LEGEND-1000 `9` to `21` meV (discovery); nEXO `4.7` to
  `20.3` meV (exclusion, across matrix elements); CUPID `10` to `17` meV at baseline and `4.4`
  to `7.3` meV for a larger build.

## Paper results (derived by hand before the run)

1. **The masses at the join on 6.1.** `m1^2 = 5.019392e-6 eV^2`. `m2 = sqrt(5.019392e-6 +
   7.537e-5) = sqrt(8.038939e-5) = 8.9660` meV. `m3 = sqrt(5.019392e-6 + 2.511e-3) =
   sqrt(2.516019e-3) = 50.1599` meV.
2. **The sum.** `2.2404 + 8.9660 + 50.1599 = 61.366` meV, `0.006` meV above `61.36`. On 6.0 the
   sum at the join is `61.360`, so the newer splittings move it by `+0.006` meV. At `1.63` meV
   the sum is `60.600`; at `2.81` meV it is `62.124` (`0.024` above `62.1`).
3. **The band at the join, 6.1 central.** `c13^2 = 0.97752`, `c12^2 = 0.6912`.
   `t1 = 1.5138`, `t2 = 2.7065`, `t3 = 1.1276` meV. Max `5.3478`, min `2.7065 - 1.5138 - 1.1276
   = 0.0651` meV. Width `5.2827` meV.
4. **The band on 6.0** at the join: `t1 = 1.5160`, `t2 = 2.6925`, `t3 = 1.1115`; max `5.3200`,
   min `0.0650`. These reproduce the agent's `0.065` to `5.32` of `SOURCES2.md`.
5. **The top over all inputs.** The top rises with `m1`, both splittings, `sin^2 th12` and
   `sin^2 th13`, so its extremes are the all-up and all-down corners. All up (`m1 = 2.81` meV,
   `sin^2 th12 = 0.3155`, `sin^2 th13 = 0.02303`, `Dm21 = 7.631e-5`, `Dm31 = 2.532e-3`):
   `5.87` meV. All down (`m1 = 1.63`, `0.3021`, `0.02189`, `7.437e-5`, `2.491e-3`): `4.80` meV.
   At central angles and splittings the top is `5.78` at `m1 = 2.81` and `4.89` at `1.63`.
   The paper estimate near `5.3` sits inside this range.
6. **The floor.** At the join with central inputs the floor is `0.0651` meV, above zero. The floor
   falls with `m1`: `0.438` meV at `1.63` and `-0.272` (a closed triangle, so zero) at `2.81`.
   At the best fit at the join the floor is `0.065` meV; zero is reached at the join only with
   `sin^2 theta_12` at its low 1 sigma edge, by `0.008` meV (`t2 - t1 - t3 = -0.008` with the
   rest central, `-0.025` with `Dm21` also low), and at central inputs from `m1 = 2.349` meV.
   So the band at the join is `0` to `5.3` meV when the angles run over their 1 sigma range, and
   `0.065` to `5.35` meV at the best fit. The margin `0.008` meV is a hand figure to two
   digits; the instrument decides it.
7. **Against the experiments.** The top, `4.80` to `5.87` meV, is below LEGEND-1000's `9` meV
   discovery edge and `8.5` meV exclusion edge, and below CUPID's baseline `10`. It is above
   nEXO's exclusion sensitivity at its most favourable matrix element, `4.7` meV (by `0.10` at
   the lowest 1 sigma corner; a 2 sigma corner crosses it), and above the larger CUPID's `4.4`.
   At those matrix elements the experiments' sensitivity falls inside the band's upper part; at
   the other matrix elements and at baseline builds it does not. This is a statement about
   their stated reaches, not a forecast that any will see a decay.
8. **The inverted ordering** (plant P1): `m3 = 2.2404`, `m1 = 50.160`, `m2 = 50.906` meV;
   `t1 = 33.891`, `t2 = 15.366`, `t3 = 0.050`; band `18.47` to `49.31` meV.

## Staked statements

Tolerances come from the arithmetic above; the grid rule is stated where no figure is.

- **C1 (instrument check).** On 6.0 at the join the band is `0.065` within `1e-3` to `5.32`
  within `5e-3` meV (paper result 4).
- **D1.** The closed form agrees with the phase scan on a `720 x 720` grid (step `0.5` degrees)
  within `1e-3` meV, at 6.1 central and `m1 = 1.63, 2.2404, 2.81`. The grid holds the phases
  `0` and `pi`, so the max, and the min when it is above zero, are exact on the grid. Where the
  triangle closes (min zero) the grid misses the zero by at most `(t2 + t3) x 0.25 degrees =
  0.017` meV; the bar there is `scan min <= 0.02` meV and `closed min = 0`.
- **D2.** The sum at `m1 = 2.2404` meV on NuFIT 6.1 is `61.366` meV, within `0.05` of `61.36`;
  the shift from 6.0 is `+0.006` meV. The sums at `1.63` and `2.81` meV, `60.600` and `62.124`,
  are within `0.05` of `60.6` and `62.1`.
- D3 and D4 are windows around the hand values, not derived. The top is mostly the oscillation
  data's: `3.75` meV at `m1 = 0`, `5.35` at the join. The join contributes about `1.6` meV to it.
- **D3.** The top of the band, over `m1` from `1.63` to `2.81` meV (step `0.01`) and all
  sixteen 1 sigma corners of `Dm21, Dm31, sin^2 th12, sin^2 th13`, lies above `4` and below
  `6` meV at every input. Hand range `4.80` to `5.87`.
- **D4.** The floor at the join at the best fit is above zero: `0.060 < floor < 0.070` meV
  (hand `0.0651`). Reported, not staked: the floor over the corners and the `m1` range; the
  hand result is that zero is reached (paper result 6), the instrument prints the count of
  corners at the join and the first `m1` at which central inputs reach zero.
- **D5.** The top, `4.80` to `5.87` meV by hand, is below LEGEND-1000's `9` meV discovery edge
  and `8.5` meV exclusion edge, and below CUPID's baseline `10`. It is above nEXO's exclusion
  sensitivity at its most favourable matrix element, `4.7` meV (by `0.10` at the lowest 1 sigma
  corner; a 2 sigma corner crosses it), and above the larger CUPID's `4.4`. At those matrix
  elements the experiments' sensitivity falls inside the band's upper part; at the other matrix
  elements and at baseline builds it does not. This is a statement about their stated reaches,
  not a forecast that any will see a decay. The bars at every input: top below `8.5` (which
  implies below `9`) and above `4.7` (which implies above `4.4`); the instrument prints the
  comparison with each of `9`, `8.5`, `4.7`, `4.4`.
- **W1 (instrument check).** The width `max - min` at the join, 6.1 central, exceeds `5.2` meV
  (hand `5.2827`). A band with its phases fixed has width zero.

## Plants (all must be caught or the run is not read)

- **P1: inverted ordering.** The same code with `m3` the lightest. The band is `18.47` to
  `49.31` meV. The D3 test applied to it must FAIL.
- **P2: phases fixed at zero.** The instrument's own phase scan restricted to a one-point grid
  (both phases zero) gives min and max both `5.3478`, width zero. The W1 test applied to that
  width must FAIL. P2 tests W1's predicate through the scan.

## Branches (first that applies, exhaustive, one per outcome)

- **B0, instrument fault:** C1, D1, D2 or W1 fails, or a plant is not caught. The run is not read.
- **B3, the top is outside 4 to 6 meV:** D3 fails. The join's double-beta statement is not made.
- **B4, D3 holds and D4 or D5 fails:** the band is stated without the claim that fails.
- **B2, all hold:** the floor over `m1` from 1.63 to 2.81 meV and the 16 corners reaches zero.
- **B1, all hold:** it does not (excluded by the hand result, kept so the list is exhaustive).

## What it decides

If D3, D4 and D5 hold, the prediction reads: "The join predicts that the effective Majorana
mass satisfies `m_bb <= <top>` meV (`<top>` is the top over the 1 sigma box and the `tan beta`
range; hand `5.9`), for light-neutrino exchange and normal ordering; the floor is `0`. A decay
whose half-life implies `m_bb > <top>` meV at every matrix element in the quoted range ends the
join's statement of the lightest mass, and so does an inverted ordering. A null result at any
reach, including nEXO's `4.7` and the larger CUPID's `4.4`, ends nothing. A measured `m_bb`
below `<top>` leaves the join standing. It is derived from prediction 1 and is not independent
of it." The band follows from `m1` and the measured oscillation parameters. The nuclear matrix
elements enter the
experiments' reaches, not the band, so which experiment sees the top is a statement about
their reaches (D5), not about the band.

## Order of work

1. This stake, reviewed, alone. 2. `engine/crates/holon-unify/examples/dbeta1.rs`.
3. One run through `grace-sched`. 4. `DBETA1_RESULTS.md`.
