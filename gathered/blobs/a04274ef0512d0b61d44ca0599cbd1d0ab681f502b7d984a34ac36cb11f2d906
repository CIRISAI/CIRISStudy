# MOVING-READ-1 stake (FROZEN): a read that moves along colour's axis, and what it does to the families, the neutrino masses and relativity

FROZEN 2026-12-06, before any instrument exists and before any run. To be committed alone, before any
code. Reviewed in three passes (`open2/mread_review/MOVING_READ1_REVIEW.md`):

- first read: "not ready", findings F1 to F14;
- second read: "freeze after fixes", S1 to S7;
- third check: "freeze after one exact fix", T1.

Every finding is applied and listed in "What the review changed".

It serves two keystones that both wait on the same missing object:

- **Neutrino masses.** NU-DERIVE-1 ended in outcome N (`conformance/omega/NU_DERIVE1_RESULTS.md`,
  `nu_derive1/ATTEMPT.md`, `ATTEMPT_2.md`): the record has no read with a position or a speed, and
  the meeting-interval route needs one.
- **Three families.** THREE-FAMILIES-1's arm C (`conformance/unify/THREE_FAMILIES1_STAKE.md`,
  `THREE_FAMILIES1_AMEND1.md`, `three_families_prefreeze/STAKE_PASS3.md`) leaves 27 identical
  cosets on the designed beat `U(3k)`. It names "a read placed at a point (owed by NU-DERIVE-1)" as
  a candidate for coupling them. **This stake does not meet THREE-FAMILIES-1's C-FAMILY row and does
  not change it** (test (a) says why).

The arithmetic so far:

- `open2/mread/`: `kin.py`, `lookelse.py`, `kin.out`, `lookelse.out`. Kinematics only.
- The reviewer's `open2/mread_review/`: `lift.py` (a toy comparing channels) and `dipole.py` (the
  dipole of a direction law), then `barx_sens.py`, `plant_fix.py` and `third.py` (the bar's
  sensitivity, the plants, and the least-excluding weighting), each with its `.out`.

Every number either printed is in "What was already seen" and counts as zero. Both scripts are
seconds of single-threaded Python, off the campaign point.

The instrument is Rust in `engine/crates/holon-closure`, beside `held_reads.rs`, and in
`engine/crates/holon-unify`, beside `generations.rs`, for arm A's finder. It is described here, not
written. Every build and run goes through the machine's scheduler (grace-sched), as `CLAUDE.md`
requires.

## The question, in one piece

1. **Can the moving read be built from the record?** If not, what does it add?
2. **Families.** Along the body diagonal on arm C's `U(3k)`, what does it do to the three diagonal
   cosets and to the diagonal `Z_3`? What relation does it put among them?
3. **Neutrinos.** What rate does it give each returning pattern? Its form, which patterns it spares,
   the fourth state and the ratios are outputs. The ratios are printed before any comparison, and
   every NU-GAPS-1 target counts as zero.
4. **Relativity.** Are the masses invariant under the walk's own boosts? If they depend on motion or
   direction relative to the lattice, how large is that dependence, and what measured bound can see
   it?

## Part 1. Is the moving read in the record? Answer: no (on paper; gated in the run)

**The fact that decides it** (ATTEMPT_2, E1, checked: commutator `3.7e-14`, planted one-site read
`0.518`):

- Every read, drive and dynamics in the record acts on each momentum mode separately.
- Such an operator commutes with every lattice translation, so it has no position.
- Products and schedules of such operators have none either.
- **So no combination of record objects is a read that moves.**

The record's only prototypes of a read with a place are the plants of ATTEMPT_2: E1's one-site read,
and E2's one-site read moving at speed 1.

| candidate | in the record? | what it is | moving read? |
|---|---|---|---|
| a read carried by a light-speed pattern along `(1,1,1)/sqrt 3` | **no such pattern** | On the frame at `L = 32`, the returning modes on the diagonal line `k(1,1,1)` are only `n = 0` (period 1), `n = 16` (period 2) and `n = 8, 24` (period 4, at rest). On the beat that line holds only nodes. Off the nodes the beat's velocity on the line points along the diagonal (perpendicular part `<= 3e-11`), with speed `0.9797` at `n = 1`, falling. Speed 1 along the diagonal is reached only as `k -> 0` | no. Attaching a read to a packet is new (ATTEMPT_2 E3), and there is no exact diagonal packet |
| the read's place in the beat, advanced one sub-step per beat | the place `j` is in the record; nothing in the record advances it | a read **time**, not a site | no (E1). Advancing `j` by five sub-steps per beat cycles the start, which is `T` and colour |
| the held read along the diagonal (HELD-READS-1), with propagation | yes, both | an axis in **spin**, not in space | no (E1). It supplies the spin axis used below |
| **the walk's own front** | **yes** (paper 1; `StraightLine.lean` step 1; `formal/tla/Frame.tla`) | After `n` frames a site depends only on sites within `n` cells along each axis, and the edge is reached. Riding the `+` branch of every sub-step (half, half, whole, half, half) moves a point `(1,1,1)` cells per frame, in any axis order | the path is the record's; a read on it is not |

**What this stake adds.** One assumption, A1, and four choices, C1 to C4. Each choice is named, and
argued or run as a reported variant. Every variant is counted in the look-elsewhere.

> **A1. A read has a place in space.** The record's diagonal read acts on the sites of a set in
> space, through a channel whose Kraus operators are diagonal in position and which is the identity
> off that set. The record's diagonal read is the dephasing along the spin axis `(1,1,1)/sqrt 3`
> that multiplies the transverse Bloch vector by `e^-h` (`held_reads.rs`, `persists`), with
> `h = 2/512`.

- **C1, the channel.** Channel (a), with Kraus operators
  `{P_off + (1 - 2p)^(1/2) P_on, (2p)^(1/2) P_on s_n}`, where `2p = 1 - e^-h`, `s_n` is the spin
  along `(1,1,1)/sqrt 3`, and `P_on`, `P_off` project onto the set and its complement.
  - It is the record's read applied on the set, and nothing off it.
  - Channel (b), `(1 - p) rho + p Z rho Z` with `Z = P_off + P_on s_n`, treats the two spin signs
    differently. It is named and not run. It spares at most the `+n` half (theorem T4).
- **C2, the set is a plane perpendicular to colour's axis.** A plane meets every packet; on a
  3-torus a point almost never does. That is wanted, not implied by A1. The point read on the
  front's corner is reported as variant A1' for test (a) only.
- **C3, the plane's speed is the walk's front.** The plane advances by 3 in `x1 + x2 + x3` per frame
  (forward or reverse).
  - Any half-integer advance per frame also gives planes that contain sites. The static plane
    (`d = 0`) is run as a reported variant.
  - At speed 1 along the diagonal there is no exact plane of sites (`x1 + x2 + x3 = c + 3^(1/2) t`
    is irrational). A smeared plane could be built. It is **not run**. Speed 1 is NU-GAPS-1's own
    convention, so leaving it out is a choice, stated here.
- **C4, the schedule.** Once per beat, at one place `j`, as in the record. Places 0 to 4 are run.

**What is forced, given that the read must commute with colour:** the direction. Of the cube's 8
corners, the only ones fixed by colour's axis turn `rho` are `+-(1,1,1)`. Gate G2 tests this, with a
plant.

**The price.** A1 fails NU-DERIVE-1's criterion 1. It is CAMPAIGNS item 75 ("what a read is")
answered by assumption.

F2 adds a second failure of criterion 1. A plane meets each pattern once per wrap of the torus, so
the box size `L` sets the rate scale (T5). Everything below is read under A1 and C1 to C4, and
NU-DERIVE-1 stays at N.

## Definitions

- **Carriers.**
  - **V-beat.** Beat P, `P_s = F F F` of `held_reads::beat`, on paper 2's box (sites
    `x in (1/2)Z^3 mod L`), at `L = 16` and `L = 32`, with the three starts `s`. This is where the
    record's reads live.
  - **V-frame.** The frame `U = ABCBA` at `L = 32`, where NU-GAPS-1's classes are defined.
  - **V-C.** Arm C's designed beat `U(3k)`, with sub-steps of three half-cells, at `L = 6` and
    `L = 12`. These are multiples of 3, so the translations by `(2 pi/3) n` lie on the grid.
- **The front sum `S(n)`.** The value of `x1 + x2 + x3` on the front after `n` sub-steps from the
  start.
  - In each frame it rises by `0.5, 0.5, 1, 0.5, 0.5`, in any axis order. After places `0..4` of a
    frame its offsets are `0, 0.5, 1, 2, 2.5`, and 3 per whole frame.
  - On V-C every step is three times larger: `0, 1.5, 3, 6, 7.5`, and 9 per frame.
- **The moving read `R`.** At sub-step `n`, if `n` is a read place (C4), apply channel (a) on the
  plane `P(n) = {x : x1 + x2 + x3 = c + (d/3) S(n) mod L}`.
  - `d = +3` (forward), `-3` (reverse) or `0` (static). These are the same values on V-C, because
    there `S` is already three times larger.
  - The offset `c` is a label: a one-cell shift is an exact symmetry of the walk, and it moves `c`.
  - **The fraction of sites on the plane** is `f = 1/(2L)`.
  - This one definition is used in T2, G4 and the run.
- **Rate of a pattern.** For a returning momentum `k` (band `+`), `Gamma(k)` is minus the slope per
  beat of `ln F(t)`, the fidelity of the read state with the freely walked state. It is fitted over
  64 to 512 beats. First and second order in `h` are separated by Richardson extrapolation from `h`
  and `h/2`.
- **The reduction (F11).** The plane is invariant under translations `t` with
  `t1 + t2 + t3 = 0`, so the transverse momentum is conserved. A plane wave `k` couples only to
  `k + q(1,1,1)`. That gives blocks of dimension `2 x 2L`, and density blocks of `(4L)^2`.
  - The full box is used only on V-C at `L = 6` (dimension 3,456), where gate G5 checks it against
    the blocks.
  - The full density matrix at `L = 16` (dimension 65,536, about 69 GB) is not built.
- **The diagonal momentum translation (V-C).** `F_d: psi(k) -> psi(k + (2 pi/3)(1,1,1))`.
  - On sites it is the phase `e^{i (2 pi/3)(x1 + x2 + x3)}`, with `x` in cells, and
    `F_d^3 = +-1`.
  - **Classes:** `l = 2(x1 + x2 + x3) mod 3`. These are three interleaved classes of sites, each
    holding 9 of the 27 sublattices that `U(3k)` leaves uncoupled. `F_d`'s eigenspaces, up to the
    sign, are the classes.
  - **Copies:** the three diagonal cosets `{k, k + delta, k + 2 delta}`. `F_d` permutes them freely.
- **Colour with the read.** `K' = K o shift(+-(1,1,1))`, with the sign of `d` (identity for
  `d = 0`), on the three-start carrier.

## Theorems, stated on paper; each has a gate and a plant

- **T1 (covariance).** Any channel whose Kraus operators are diagonal in position is covariant
  under every momentum translation:
  `R(T rho T^dagger) = T R(rho) T^dagger` for `T = e^{i delta . x}`.
  - On V-C it is covariant under all 27 translations, `F_d` among them.
  - **The read keeps the diagonal `Z_3` exact automatically, and it does not single the diagonal
    out of the 27.** Colour singles it out (CS3).
- **T2 (one class).** On V-C, `2 (d/3) S(n) mod 3 = 0` at every sub-step, so the plane lies in a
  single class `l` at every place and every beat. The other two classes are never touched, at any
  order in `h`.
  - On the record walk the offsets give `2S mod 3 = 0, 1, 2, 1, 2` within a frame, so there the
    class changes with the place.
- **T3' (first-order dose, channel (a)).** For a plane wave with spin angle `theta_j(k)` to
  `(1,1,1)` at place `j`, the first-order loss per application is
  `(1 - e^-h) f (1 - f cos^2 theta_j(k))`.
  - **Its leading part does not depend on the pattern.** It is mostly decoherence over *which
    plane* the particle is on.
  - The pattern enters at relative order `f`. First-order rates of any two patterns differ by at
    most a factor `1/(1 - f)`: `1.0323` at `L = 16`, `1.0159` at `L = 32`.
  - **No speed enters at first order.** This is ATTEMPT 1's A2: the meeting rate `~ g` cancels the
    time spent in the read `~ 1/g`.
  - The meeting factor `g = 1 - (v1 + v2 + v3)/3` can enter only at second order, through the phase
    `2 omega T` the other band gains between meetings, with `T = L / (3 - (v1 + v2 + v3))` frames.
- **T4 (no read with a place spares both spin signs; the reviewer's).** Take a channel whose Kraus
  operators are diagonal in position and which is the identity off a set. Suppose it leaves
  unchanged a plane wave with spin `+n` and one with spin `-n`. Then every Kraus operator is a
  multiple of the identity, and the read does nothing.
  - Proof: each `K_i` maps each such state to a multiple of itself. The plane wave has weight both
    on and off the set, and `K_i` is diagonal in position, so the multiple is the same on and off
    the set. Hence `K_i = alpha_i I` on both spins at every site.
  - **So a read with a place spares none of HELD-READS-1's 108.** The record's sparing exists
    because its read has no place.
- **T5 (the box sets the scale).** Every first-order rate is proportional to `f = 1/(2L)`.
  - On an infinite lattice the read events lie on one spacelike hyperplane (fact 1 below), so each
    pattern meets the read once. Repeated meetings exist only because the torus wraps.
  - **At first order the masses go to zero as `L -> infinity`.** Any absolute mass read from this
    object carries `L` as a constant. Only ratios at fixed `L` are read in test (b).

## What was already seen (disclosure; every item counts as zero if a later run lands on it)

**From the records.**

- **NU-GAPS-1.**
  - The rule's masses: `1 : 4 : 22.3923`.
  - Ratio `33.3610`.
  - Square roots `1 : 2.0005 : 4.7317`.
  - `m1 = 2.2404` meV.
  - The fourth state at `1.6077 m1 = 3.602` meV.
  - Look-elsewhere factor of about 100 to 400.
- **NU-DERIVE-1, attempt 1.**
  - Zeno weak-turn rates `1 : 2.0005 : 4.740`, fourth `1.268`.
  - Fast turn `1 : 0.500 : 0.211`.
  - Largest `m2/m1` `2.495`; largest `m3/m1` `6.23`.
  - Crossover exponent up to `1.319`.
  - A2 dose `1/L` for every `v`.
  - A5 `1 : 0.2507 : 0.0448`.
  - Seesaw constructions S and Z, 2 of 16 hitting.
  - D1: `G` from `0.153` to `24.0`.
  - D2: eigenvalues `{1, e^-h e^(+-2iw)}`; the diagonal read leaves no class free on the frame.
- **NU-DERIVE-1, attempt 2.**
  - E1 `3.7e-14` against plant `0.518`.
  - E2 bursts every `64.0` frames.
  - E3 `g` sets per class.
  - With one 10, `m2/m3 = 5.7e-6`.
  - Yukawa `0.601`.
  - E5, E6.
- **HELD-READS-1, 1B; HELD-CHARGE-1.**
  - 0 held at the words; `12, 20, 20, 12` between them.
  - 108 modes: 54 of period 3 and 54 of period 6, at speeds `0.272666` to `0.623391`.
  - The same at `L = 16` and `L = 32`.
  - An axis read holds 504.
  - Held at one, two and three places: 36, 60, 12.
  - 36 orbits with exact thirds.
- **NODES-READ-1.** The flavour read spares only the origin. Half-lives `141.8` to `142.0` beats.
  The origin is the node with speeds `(1,1,1)`.
- **THREE-FAMILIES-1** (its whole disclosure, by reference), in particular:
  - `U(3k)`: 27 exact translations, 972 nodes, the diagonal `Z_3` colour-blind.
  - The record's beat: 0 such translations.
  - The circulant consequences: Dirac distinct, heavy `(M0, M1, M1)`, light `(m0, m1, m1)`; nothing
    inside an exact `F` splits the pair.
- **Paper 2.** The speeds of each class. The beat's slowest returning mode at `0.255122`.
- **CELL1.** `1 : 2.005 : 3.715`.
- **LORENTZ-1.** `c_e - c_gamma = -1.99e-2`, against bounds from `1.2e-11` to `3e-20`. A different
  observable.

**From this stake's arithmetic** (`open2/mread/`).

- Frame on `k(1,1,1)`: `v.n = 0.9805, 0.9200` at `n = 1, 2`, and `0.4309` at `k = 1`. Returning
  modes on the line: periods 1, 2 and 4 (rest) only.
- Beat on `k(1,1,1)`: velocity along the diagonal, `v.n = 0.9797, 0.8923, 0.2328, -0.7045` at
  `n = 1..4`. Returning modes on the line are nodes only.
- **The front's meeting factor `g`** on the frame census at `L = 32`:
  - 8/16/32: `{2/3, 4/3}`;
  - rest: `{1}`;
  - 3/6: `{0.6151, 1, 1.3849}`;
  - period 4: 72 values in `[2/3, 4/3]`.
  - Every pattern has `g > 0`.
  - Over all modes, `g` lies in `[1 - 3^(-1/2), 1 + 3^(-1/2)]`, ratio `2 + 3^(1/2)`.
  - On the returning census `g` runs from `0.6151` to `1.3849`: ratio `2.2515`, squared `5.0693`.
- **If** a rate went as `1/g`, NU-GAPS-1's triple would give `1 : 1.3333 : 2.1677`, and squared
  `1 : 1.7778 : 4.6988`. Of 67,525 ordered triples, 0 land within 1 % of `1 : 4 : 22.3923` under
  `1/g^2`. A rate `~ g^-1.92` (mass `~ g^-3.83`) would reach `22.39` on the census's widest pair.
- **The coincidence, recorded so that it earns nothing.**
  - Convention: a read at speed 1 along the diagonal, `g = 1 - (v1 + v2 + v3)/sqrt 3`. Choice C3
    does not run it.
  - NU-GAPS-1's triple then gives `1/g`: `1 : 1.5774 : 4.7321`, and `1/g^2`:
    `1 : 2.4880 : 22.3923`.
  - The third ratio is exactly `(3 + 3^(1/2))^2`, because `3(1 + 3^(-1/2)) = 3 + 3^(1/2)`.
  - The middle ratio is not 4, and no triple of that convention lands within 1 %.
  - It comes from the `3^(-1/2)` components seen along the diagonal, and it was found by looking at
    the target's form. **Count zero.**
- The front's offsets give `2S mod 3 = 0, 1, 2, 1, 2` on the record walk, and all 0 on `U(3k)`.

**From the review's arithmetic** (`open2/mread_review/`; ring `N = 10`, plane of 2 sites, `f = 0.2`,
`h = 1e-4`).

- Loss per unit `h` at `theta = 0, pi/2, pi`:
  - channel (a): `0.160, 0.200, 0.160`;
  - channel (b): `0, 0.180, 0.320`;
  - spin projectors site by site: `0.180, 0.190, 0.180`;
  - the diluted read with no place, `(1 - f) id + f (global)`: `0, 0.100, 0`.
- Dipoles of direction laws normalised to `Dm2_31`:
  - even laws: 0;
  - `m^2 ~ g^-2`: `|c_10| = 3.2e-21 GeV^2`;
  - `m^2 ~ g^-4`: `|c_10| = 5.3e-21 GeV^2`, then about `4e-22` (`e mu`) and `3e-21`
    (`tau tau`) after rough flavour factors;
  - a pure dipole: `2.57e-21`.
  - Positivity caps every `|c_1m|` at `sqrt(3 pi) Dm2_31 = 7.7e-21 GeV^2`.

**From bar X's arithmetic** (`open2/mread/barx/`; seconds of Python, no campaign quantity used,
apart from the estimate `A = -8f/3` at `L = 16` and `32`):

- **Factors.**
  - `a_2`: T2K `-0.500`, NOvA `+0.102`, Daya Bay `+0.267` (resolved; the first pass had `+0.139`),
    Super-K `0`, IceCube `-0.019` to `+1`.
  - `a_4`: `+0.375`, `-0.425`, `-0.081`, `0`, and `+0.014` to `+1`.
- **The fit with no anisotropy:** `chi^2 = 2.60` for 4 degrees of freedom.
- **Thresholds** (`Delta chi^2 = 9`): `+0.0852` / `-0.1558` at the uniform corner, and
  `+0.0362` / `-0.0795` at the vertical corner.
- **Plant minima.**
  - S1: `1.60` at the uniform corner, `65.1` at the vertical corner.
  - S1' (amplitude `1.25`): `12.8` at the uniform corner. At amplitude `1.0` it is `8.13`.
  - S1 crosses 9 when IceCube's factors are about `+0.39`.
- **Excluded fractions** at `A = -8f/3`:
  - 22.5 % at `L = 16` at the vertical corner;
  - 0 % at the uniform corner;
  - 0 % at `L = 32`.
- **The first pass's figures:** `+0.0356` / `-0.0805` and 23 %, at Daya Bay `+0.139` and IceCube
  `+1`.
- **The reviewer's second-read figures** (`open2/mread_review/barx_sens.out`, `plant_fix.out`):
  - the two-axis plant hides at `n = (0.340, 0.742, 0.577)`;
  - the one-axis plant's minimum is `63` (draft geometry) and `15` (IceCube's factors halved);
  - the geometry variants run from 0 % to 32 %.

**From the sources** (test (c)): bar X's five values, the Daya Bay coordinates and the IceCube selection, as tabled there; D35's `j = 1` entries, Kostelecky and Mewes's Eqs. 44 and 57, and
Bisio et al.'s Eqs. 5, 6, 9, 11, 19 to 23, all as quoted in test (c).

**Patterns noticed before any run (each counts zero).**

- (a) The `g` range `2 + 3^(1/2)` and NU-GAPS-1's `3 + 3^(1/2)`.
- (b) NODES-READ-1's origin node has speeds `(1,1,1)`.
- (c) A position-local operator that couples a lattice's replicas is how staggered fermions break
  taste.
- (d) The front's equivalent observer moves at `3^(-1/2)` (fact 1). That is the 3/6 patterns'
  component, and the speed in the coincidence.

## Gates (run before any read; a red gate means no staked read is taken)

The floor `phi` is the largest residual of G0's reproductions. Every "zero" bar is `100 phi`. Every
"distinct" bar is `> 100 phi`. If `100 phi > 1e-8`, G0 is red.

- **G0, the read with no place reproduces the record.** On V-beat at `L = 16` and `L = 32`, the
  record's read on every site must give:
  - HELD-READS-1's free counts (0 at places 0, 5 and 10; `12, 20, 20, 12` between; 108 modes, 54
    and 54);
  - D2's eigenvalues.

  *Plant:* the spin axis `e_3` must fail the 108 count (504 appears instead).
- **G1, T1 and T3'.**
  - On V-C, `||R(T rho T^dagger) - T R(rho) T^dagger||` stays below the zero bar for all 27 `T`, on
    random `rho`.
  - On V-beat at `L = 16`, the first-order loss per application of every returning plane wave
    equals `(1 - e^-h) f (1 - f cos^2 theta_j(k))` within the zero bar (relative).

  *Plant:* the diluted read with no place, `(1 - f) id + f (global read)`, must fail T3'. It gives
  0 at `theta = 0`.
- **G2, colour, and only along the diagonal.**
  - On the three-start carrier, `K'` commutes with walk plus read within the zero bar, for `d = +-3`
    and `0`.

  *Plants:*
  - the plane `x1 = c + S(n)/3`, moving along `e_1`, must fail by more than `0.1`;
  - the diagonal plane with spin axis `e_1` must fail.
- **G3, the planted three-state register is seen** (THREE-FAMILIES-1's GA3, through this
  instrument's class finder).
  - On `P (x) X` the finder returns `1 (x) X`, with three classes of equal dimension.
  - On `P (x) T2` it returns no element of order three.
  - On V-C with no read it returns `F_d`.
- **G4, T2 on V-C.** For each place `j` in 0 to 14, every application lies in a single class.

  *Plants:*
  - a diagonal plane that advances `x1 + x2 + x3` by 1 per beat (`2 Delta = 2`) must touch all
    three classes within three beats at a fixed place;
  - GC2's plant (one sub-step left at its original size) must break `F_d`.
- **G5, the reduction.** On V-C at `L = 6`, the transverse-momentum blocks reproduce the full box
  to the floor, for `d = +3, 0, -3` at places 0 and 2.

  *Plant:* a plane tilted to `x1 + x2 + 2 x3` (transverse momentum not conserved) must differ from
  the blocks by more than `0.1`.

## Test (a), families: line A1 on V-C, line A2 on the record's beat

**What is decided on paper (T1, T2).** The plane sits on one of three interleaved classes of sites
of `U(3k)` and touches only that class. The classes are `F_d`'s eigenspaces. So the class rates are
`(Gamma, 0, 0)` at all orders. In plain words: **the three "copies" are three interleaved classes of
sites of the designed beat, and the read picks one by where it sits.**

**Why C-FAMILY is not met.**

- THREE-FAMILIES-1's row asks for an object that "couples the 27 cosets while keeping the diagonal
  `Z_3` exact".
- The plane's Fourier transform lies on the line `q(1,1,1)`. So it couples only the three cosets
  inside each diagonal triple, and leaves the 9 triples uncoupled. A ninefold taste multiplicity
  remains.
- **This stake is not an amendment of THREE-FAMILIES-1, and it names no object for arm C's rows.**
  So C-FAMILY's condition (an object "named in an amendment committed before the run") is not met
  by this stake, and C-TRIVIAL-TASTE's "no such object is named" stays true.
- **This stake does not change that frozen row.** Arm C's outcome stays C-TRIVIAL-TASTE, and this
  stake's line A1 is reported beside it.

**Stakes.**

- **AS1.** On V-C at `L = 6` and `12`, `d = +3, -3, 0`, places 0 to 4:
  - (i) walk plus read is covariant under `F_d` (zero bar);
  - (ii) within each diagonal triple, the read's matrix in the copy basis has off-diagonal entries
    above the distinct bar;
  - (iii) the class rates are `(Gamma, 0, 0)`: one above the distinct bar, two below the zero bar
    and equal within it.
- **AS2.** THREE-FAMILIES-1's F0' and F1 to F5 for `F_d` on walk plus read, read as a test of the
  map, not as C-FAMILY:
  - F0' against the exact group that arm A's finder returns for walk plus read;
  - F1 with `W = 1`;
  - F2 with `F_d^3 = +-1`;
  - F3 against `K'`;
  - F4 on the 36 node words per coset;
  - F5 by the free permutation of the cosets.

  Expected: all hold.
- **AS3.** The 27 translations stay exact (T1). The 9 diagonal triples stay identical under the
  off-diagonal translations. Reported: the taste multiplicity, expected 9.
- **AS4 (line A2).** On V-beat, the finder extended to walk plus read returns 0 order-three
  elements outside `<K'>`. A read diagonal in position cannot create a momentum translation the
  walk lacks (CS2).

**Branches, line A1** (first that applies):

| branch | condition |
|---|---|
| NOT READ | G0 to G5 not all green. Named |
| A1-BROKEN | AS1 (i) fails (contradicting T1; a fault of the statement or the build) |
| A1-THREE | AS1 (i) and (ii) hold, AS2 holds, and the three class rates differ pairwise above the distinct bar |
| A1-PAIR | AS1 (i) and (ii) hold, AS2 holds, and the rates are `(Gamma0, Gamma1, Gamma1)` with `Gamma1` above the zero bar |
| **A1-ONE** | AS1 holds in full and AS2 holds: one class read, two free and identical |
| A1-MAP-FAILS | AS1 (i) and (ii) hold and some part of AS2 fails. Named |
| A1-NONE | none of the above (for example, AS1 (ii) fails, or all three rates are below the zero bar) |

**Line A2:** A2-NONE if AS4 holds; otherwise A2-NEW, with the element named and its F0' to F5
reported. Exactly one fires, and it is printed beside the overall outcome.

**Variant A1' (a point on the front's corner).** Reported; it fires no branch. By T1 and T2 it stays
in one of the 27 sublattices: one read, 26 free.

## Test (b), neutrinos: the rate as a function of the pattern

**Carriers.** V-beat (`L = 16` and `32`; places 0 to 4; `d = +3, -3, 0`) and V-frame (`L = 32`,
place 0).

**Read in this order, every number printed before any comparison.**

1. **First order.**
   - Does T3' hold (G1)?
   - Reported per class: `Gamma_1(k) / ((1 - e^-h) f)`, which should be `1 - f cos^2 theta_j(k)`.
   - Reported: `Gamma_1 L` at `L = 16` and `32`, expected equal within the zero bar (T5).
   - Expected: every pattern within the envelope `[1 - f, 1]`. No dependence on speed.
2. **Which patterns are spared.** Expected: **none** (T4), at every place, on both carriers.
   - HELD-READS-1's 108 are not spared. At the places between the words, where their spin lies
     along the read's axis (`cos^2 theta = 1`), they sit at the bottom of the envelope, at relative
     loss `1 - f`, not at 0.
3. **Second order.** `Gamma_2(k)`, the `h^2` coefficient, against `g(k)`.
   - Reported: whether `Gamma_2` is a function of `g` alone (spread within each `g` value below the
     distinct bar) with a dependence above the distinct bar.
   - If it is, the best power `g^p` and its residual. If not, the variable it does follow
     (`2 omega T mod 2 pi`).
   - Forward against reverse against static, per class.
4. **The fourth state** (NU-GAPS-1's 3/6 pattern against the read, `g = 1.3849` on V-frame): its
   first- and second-order rates. Expected: inside the same first-order envelope as every pattern.
5. **The ratios, on NU-GAPS-1's frozen triple only** (axis against, rest, 3/6 with). Print `Gamma`
   ratios and `Gamma^2` ratios at each order, place, sign, carrier and `L`. Only then set them
   beside `1 : 4 : 22.3923`.
   - Other triples are reported only as a look-elsewhere count, over places 0 to 4, both `L`, all
     three `d`, both orders and both carriers.
   - First-order expectation: every ratio within `[1, 1/(1-f)]`, that is within `1.032` (`L = 16`)
     or `1.016` (`L = 32`). Squared, within `1.066` or `1.032`.

**Branches** (first that applies; read under A1 and C1 to C4):

| branch | condition | NU-DERIVE-1 reading |
|---|---|---|
| NOT READ | a gate is red | none |
| B-RULE | on the frozen triple, at some order, place, sign, carrier and `L`, the `Gamma^2` ratios lie within 0.5 % of `1 : 4 : 22.3923`, and the fourth state's rate there is below the zero bar | D under A1 (criterion 1 unmet) |
| B-FORM-G | at some order, `Gamma` depends on the pattern above the distinct bar and is a function of `g` alone | P under A1: the form is staked on its own |
| **B-NOT-G** | at some order the pattern dependence is above the distinct bar, and at no order is it a function of `g` alone | N stands. The form found is reported |
| B-FLAT | no pattern dependence above the distinct bar at either order | N stands |

**Expected: B-NOT-G.**

- The first order is T3': a dependence of relative size `f` through the spin angle, not through
  speed. At `L = 16` that is `f^2 h = 3.8e-6` absolute per application, far above the floor.
- The second order is in ATTEMPT 1's A5 regime (resonant, `2 omega T`), with no power law.
- Nothing is spared (T4). The fourth state stays.
- At first order the frozen triple cannot come within a factor `1.07` of `1 : 1 : 1`, so it cannot
  reach `1 : 4 : 22.3923`.
- At second order, a rate of `g^-1.92` or steeper would be needed on the census's widest pair.

## Test (c), relativity: are the masses invariant under the walk's own boosts?

**Why it is asked.** A moving read is an observer in motion on the lattice. Its meeting interval,
and every pattern's speed, are measured in the lattice's frame. If the masses carry that frame, the
measured world bounds it.

**The walk's own boosts** (Bisio, D'Ariano and Perinotti, arXiv:1503.01017, Phys. Rev. A 94,
042120; read on ar5iv, Sections I to VI and Appendices A to C, and checked by the reviewer for
Eqs. 1 to 23).

- The step is `A_k = lambda I - i n(k).sigma` (Eq. 6), with the eigenvalue equation in the null
  form `n_mu(k) sigma^mu psi = 0` (Eqs. 2, 3).
- Relativity is Eq. 5: a change of observer maps the null vector by a Lorentz map with spinor
  intertwiners.
- `D^(f)(k) = f(k) n(k)` (Eq. 9). The maps `D^(i)` on each region and the shell are Eq. 19, and
  their composition with a Lorentz map gives the boost (Eqs. 11 and 20). It is nonlinear in
  `(omega, k)`, linear on the spinor, and "of the same kind as those of doubly special relativity".
  Lorentz is recovered at small wave vector.
- They prove that the `D^(i)` are analytic diffeomorphisms of each region onto the cone, for their
  walk, "up to a null-measure set".
- The massive walk (Eqs. 21 to 23): "the covariance under change of reference cannot leave the
  value of m invariant", and a de Sitter norm survives.
- In the massless walk every state is on the null shell (Eqs. 8 and 19), so there is no rest frame.
- **Our walk has the same form**, with `lambda = c1 c2 c3` and their `n(k)` equal to `sin omega`
  times our spin axis. Its dispersion differs from their one-pass walk's.
  - **Applying their construction to our walk is this stake's, not theirs.** GR1 checks it on our
    zone.

**Three facts, on paper.**

1. **The read picks a frame.**
   - The plane moves at `3^(1/2)` cells per frame along the diagonal, against a low-energy light
     speed of 1 in every direction (`v.n -> 1` as `k -> 0`). So its worldvolume is spacelike.
   - In the low-energy Lorentz picture, a plane at speed `V > 1` is an equal-time slice of an
     observer moving at `beta = 1/V = 3^(-1/2)` along colour's axis.
   - On the torus the read repeats on a family of such slices. On an infinite lattice it is one
     slice, met once (T5).
2. **Classes are not boost-invariant.** A pattern returns because its `omega` is a rational
   multiple of `2 pi` in the lattice frame. Boosts move `omega` continuously. So any rule keyed to
   the class, as NU-GAPS-1's is, depends on the frame at order one.
3. **Lab neutrinos are not the patterns.** A lab neutrino sits at `|k| ~ 1e-28` (MeV at a Planck
   cell); the patterns sit near `pi/4`. The record does not say how a pattern's mass reaches a lab
   neutrino.
   - **M1**, an assumption of this comparison only: a mass the read gives a pattern is the mass of
     a light state. Its dependence on direction is the read's first-order law, evaluated at speed 1
     along that direction.

**Read, in this order.**

- **R-c1, invariance along boost orbits, on the first-order law.**
  - Evaluate T3' analytically on the continuum zone, at `k` and at `k' = L_beta(k)` (Eq. 20).
    Boosted modes are off the box's grid, and T3' needs no box.
  - Compare the dimensionless `Gamma_1 / omega` at `k` and `k'`. For a massless state, a rate set
    by a Lorentz-invariant process scales with the Doppler factor, as `omega` does.
  - `beta in {1e-3, 1e-2, 0.1, 0.3}`, along `e_1` and along the diagonal.
  - Reported: the largest relative difference per class, and its slope against `beta`.
  - The read is held fixed while the pattern is boosted. By fact 1 a difference is then expected,
    and R-c1 measures its size.
- **R-c2, classes.** The fraction of returning modes whose boosted image is returning and in the
  same class. Expected 0 (fact 2).
- **R-c3, direction at light speed (M1).**
  - Compute `m^2(p)` on a 2,000-point sphere from the first-order law, and from the second-order
    law if test (b) gives one in closed form.
  - Expand in spherical harmonics, `j = 0, 1, 2`, at each `L`.
  - Normalise the `j = 0` part of the heaviest state to `Dm2_31 = 2.511e-3 eV^2 = 2.511e-21 GeV^2`.
    This is the one number taken from data.
  - The anisotropy's size depends on `L` (it is of order `f`), so R-c3 is reported at each `L`.
- **R-c4, motion at lab speeds.** As R-c3, with the lab moving through the lattice frame at
  `w = 1.2336e-3` (the CMB dipole; this identifies the lattice frame with the cosmic rest frame, a
  stated choice) and at `w = 9.9e-5` (Earth's orbit, which needs no identification). Reported: the
  change of each coefficient.

**What D35 can and cannot see (theorem, printed beside line C).**

- **The normalisation** (Kostelecky and Mewes, arXiv:1112.6395; Eqs. 44 and 57 quoted by the
  reviewer): `delta h = (1/|p|)[a_eff - c_eff]` and
  `c_eff = sum |p|^(d-2) Y_jm(p_hat) (c_eff^(d))_jm`. So a direction law `m^2(p_hat)/2E` maps to
  `c_1m = -(1/2) Int m^2(p_hat) Y*_1m dOmega`.
- **At `d = 2` the SME has `j = 1` only**: 27 components, "entirely as mass-induced violations from
  operators of mass dimension 3" (KM, after Eq. 58; Kostelecky and Russell, Table P72). The `j = 0`
  and `j = 2` parts have no counterpart there.
- **Every first-order law has zero dipole.** The first-order dose does not depend on speed, so
  forward and reverse give the same `m^2(p)`, which is then even in `p`.
- **Positivity caps the dipole of any law** at
  `|c_1m| <= sqrt(3 pi) Dm2_31 = 7.7e-21 GeV^2`. D35's smallest `j = 1` entry is `2.6e-20 GeV^2`.
- **So D35 cannot kill this object, whatever the run gives.**
- D35's `j = 1` entries, as quoted:
  - `e mu`:
    - MiniBooNE: Re `c_10 < 4.1e-20`, Re `c_11 < 3.1e-20`, Im `c_11 < 2.6e-20`;
    - MiniBooNE antineutrino: `4.3e-20`, `4.8e-20`, `5.1e-20`;
    - LSND: Re `c_10 < 1.5e-19`, Re and Im `c_11 < 3.0e-20`.
  - `tau tau`: `c_10 < 4e-20` (astrophysical).
  - Other astrophysical entries: `< 2e-19`.
  - Tritium, one-sided: `~1e-17` to `8e-17`.
  - All in `GeV^2`. A flavour pair or `(j, m)` with no D35 entry has no bar.

**The kill line: bar X, the agreement of `Dm2_32` across beam directions** (sources opened
2026-12-06, read only; geometry and fits in `open2/mread/barx/`: `barx.py`, `orient.py`,
`barx2.py`, `plant2.py` and their `.out` files).

**The sidereal reduction.**
- Fix the lattice in the Sun-centred frame, and average over the sidereal day. A part
  `b_j P_j(p . d)` of `Dm2(p)/Dm2_0` that is axial about `d` then leaves
  `b_j P_j(cos zeta) a_{j,e}`.
  - `a_{j,e} = <P_j(cos chi_e)>` is experiment `e`'s factor, averaged over its beam directions.
    `chi_e` is the angle between the beam and Earth's rotation axis.
  - `zeta` is the angle between `d` and Earth's axis.
- A part that is not axial leaves `c_j(n) a_{j,e}`, where `c_j(n)` is a degree-`j` harmonic of
  Earth's axis `n` in the lattice frame.
- **The orientation is free**, since the record does not fix it. Its measure is uniform in
  `cos zeta` for an axial law, and Haar measure on `SO(3)` in general.

**The opened values and the factors.**

| experiment | source (read) | `Dm2_32`, normal ordering, `1e-3 eV^2` | `a_2` | `a_4` | how the factors are set |
|---|---|---|---|---|---|
| T2K | arXiv:2303.03222, abstract | `2.494 +0.041 -0.058` | `-0.500` | `+0.375` | chord J-PARC to Super-K, `294.8` km (`cos chi = -0.006`) |
| NOvA | arXiv:2108.08219, abstract | `2.41 +- 0.07` | `+0.102` | `-0.425` | chord Fermilab to Ash River, `810.9` km (`cos chi = +0.633`) |
| Daya Bay | arXiv:2211.14988, abstract | `2.466 +- 0.060` | `+0.267` | `-0.081` | **resolved:** the six cores to the far hall EH3, from the coordinates in arXiv:1610.04802 Table 1 ("The XX coordinate is due north"). Weighted by `1/L^2` (equal core powers assumed); `cos chi = cos(22.60 deg) x` the northward component. Only the northward component enters, so the unstated sign of `Y` does not matter. The near halls are taken as normalisation |
| Super-K atmospheric | arXiv:2311.05105, **Table V, read verbatim from the PDF**: "SK, Atmospheric Only", normal ordering, `\|Dm2_32,31\| = 2.40 +0.07 -0.09` | as read | `0` | `0` | full sky: FC and PC bins span `cos theta_z` from `-1` to `1`. Taken as uniform (approximation) |
| IceCube DeepCore | arXiv:2405.02163, abstract; selection read verbatim: "the reconstructed cos(θzenith) is below 0.04", "8 linear-spaced bins of cos(θzenith) between [-1, 0.04]" | `2.40 +0.05 -0.04` | **range** `-0.5` to `+1` | **range** over its attainable region; up to `+1` | at the Pole, zenith is the angle to Earth's axis. The weighting by sensitivity across the 8 bins is **not resolved**: no text gives it, and the figures were not readable. The range covers every zenith weighting on `[-1, 0.04]`, from horizontal (`a_2 = -0.5`) to purely vertical. The uniform weighting `(a_2, a_4) = (-0.019, +0.014)` is kept as the reference |

- **Super-K's fit.** The fit without the reactor constraint is used, so it shares no input with Daya
  Bay. The constrained fit gives the same value, `2.40 +0.07 -0.09`.
- **Errors.** Asymmetric errors are symmetrised to their mean. Daya Bay's `+-0.060` is taken as
  `1 sigma`, as read.

**The fit at the two IceCube corners** (five values, `Dm2_0` free; `chi^2 = 2.60` for 4 degrees of
freedom with no anisotropy):

| IceCube corner | where `Delta chi^2 = 9` falls for a pure axial `A_eff` | plant S1, smallest `Delta chi^2` over `zeta` | excluded orientations at `A = -8f/3`, `L = 16` / `32` |
|---|---|---|---|
| uniform, `a_2 = -0.019` | `+0.0852` / `-0.1558` | **`1.60`** | 0 % / 0 % |
| vertical, `a_2 = +1` | `+0.0362` / `-0.0795` | **`65.1`** | 22.5 % / 0 % |

- Between the corners, plant S1's minimum crosses 9 when IceCube's factors are about `+0.39`
  (`plant2.out`).

**What bar X can see (theorem).**
- For each `j >= 1`, the averaged coefficient `c_j(n)` is a harmonic with zero mean, so it has
  zeros on the sphere of orientations. **Any single `j` can always hide.**
- Parts of two different `j` that are not axial can still hide where their nodal curves cross.
- An axial law cannot hide its `j = 2` and `j = 4` parts at once. `P_2 = 0` at the magic angle,
  where `P_4 = -0.389`.
- **So bar X can kill only when the averaged `j >= 2` parts cannot all vanish at one
  orientation.** That is guaranteed for an axial law with nonzero `j = 2` and `j = 4` parts.
- The law of T3' is axial about `d` to leading order, and its `j >= 4` parts are of order `f^2`.
  A kill would need order `f^2` to beat a threshold of a few percent, and none is expected.
- Factors for `j > 4` are computed with the same approximations if R-c3's law has those parts.

**The kill rule, its weighting, and its plants.**
- **Weighting.** The kill and the excluded fraction are read at the least-excluding IceCube weighting: the minimum over all zenith weightings on `[-1, 0.04]`, computed along the segment from uniform to vertical and checked by a random search over shapes. The fraction is also reported at
  the vertical corner and at the uniform reference.
- **The input.** `m^2(p)` from R-c3 under M1 (light mass `~ Gamma^2`, so `m^2 ~ Gamma^4`), not
  truncated, at each `L`.
- **Kill at one `L`:** at the least-excluding IceCube weighting: the minimum over all zenith weightings on `[-1, 0.04]`, computed along the segment from uniform to vertical and checked by a random search over shapes, the smallest `Delta chi^2` over all orientations is at least 9.
- **Plant S1 (the reviewer's, one axis):** `m^2(p) = Dm2_31 (1 + 0.5 P_2(p . z) + 0.5 P_4(p . z))`.
  - Its minimum is printed above: `1.60` at the uniform corner and `65.1` at the vertical corner.
  - It cannot fire at the least-excluding weighting. **Plant S1 is the plant for the vertical
    corner's reported fraction only.**
- **Plant S1' (the kill's plant, one axis):** `m^2(p) = Dm2_31 (1 + 1.25 P_2(p . z) + 1.25 P_4(p . z))`.
  - It is positive everywhere (smallest value `0.48 Dm2_31`).
  - **Its smallest `Delta chi^2` over the whole IceCube range is `12.77`**, at
    `(a_2, a_4) = (+0.075, -0.067)` (`third.out`). It is `12.8` at the uniform reference. It must
    fire the kill rule.
  - At amplitude `1.0` it reaches only `8.1` at the uniform reference. That marks how coarse bar X
    is at the conservative end.
- **Excluded fraction.** The share of orientations (in the measure above) at which
  `Delta chi^2 >= 9`, at the least-excluding IceCube weighting: the minimum over all zenith weightings on `[-1, 0.04]`, computed along the segment from uniform to vertical and checked by a random search over shapes, reported also at the vertical corner and at each `L`.

**Gates for (c).**

- **GR1, the boost is built on the continuum zone.**
  - `L_beta` maps eigenmodes of `U` to eigenmodes, with Eq. 5's covariance within `phi`, on each
    region the construction covers. The regions and the measure left uncovered are reported.
  - `|L_beta(k) - Lambda_beta k| / |k| -> 0` at `|k| = 2 pi/32, 2 pi/64, 2 pi/128`.

  *Plant:* the plain Lorentz map on `k` must fail covariance at `|k| = pi/4` by more than `0.1`.
- **GR2, the check can see a frame.**
  - *Plant:* a rate set by hand to `omega/g(k)` must show a relative difference above 100 times the
    zero bar at `beta = 0.1`.
  - *Positive control:* `omega(k')` lies on the shell at `k'` within `phi`.

**Branches, line C** (first that applies). Line C is decided by R-c3, bar X and its plants only.
R-c1 and R-c2 are printed beside it and need GR1.

| branch | condition |
|---|---|
| NOT READ | plant S1' does not fire, or test (b) gives no law that R-c3 can evaluate |
| C-KILL | the kill rule fires at every `L` run: **A1 with M1 is killed** |
| C-KILL-SMALL-BOX | the kill rule fires at some `L` and not at others. The smallest `L` that survives is reported. A1 with M1 survives only in boxes at least that large |
| C-FRAME-CONSTRAINED | R-c3's `j >= 1` parts are above the zero bar, and at the least-excluding IceCube weighting: the minimum over all zenith weightings on `[-1, 0.04]`, computed along the segment from uniform to vertical and checked by a random search over shapes, bar X excludes at least 1 % of orientations at some `L`. The fractions are reported at both corners and each `L` |
| C-FRAME | R-c3's `j >= 1` parts are above the zero bar, and at the least-excluding IceCube weighting: the minimum over all zenith weightings on `[-1, 0.04]`, computed along the segment from uniform to vertical and checked by a random search over shapes, bar X excludes less than 1 % of orientations at every `L` |
| C-NO-FRAME-SEEN | R-c3's `j >= 1` parts are below the zero bar |

**Expected: C-FRAME.**

- Near the node a pattern's spin axis lies along its momentum, so under T3'
  `cos^2 theta = (p . d)^2`. With `m^2 ~ Gamma^4` that gives an axial anisotropy
  `A ~ -8f/3`: `-0.083` at `L = 16` and `-0.042` at `L = 32`. This is an estimate; R-c3 computes
  the law.
- At `L = 16`, under `m^2 ~ Gamma^4`, the estimate sits at the edge of bar X:
  - at the vertical corner it would exclude 22.5 % of orientations;
  - at the uniform reference it excludes none, and at the least-excluding weighting, where the
    kill and the row are read, it excludes none (none anywhere from uniform to halfway toward
    vertical; `third.out`).
- C-FRAME-CONSTRAINED is therefore **not** expected. It would need every IceCube factor in the
  range to give it, and the least-excluding weighting does not.
- Under `m^2 ~ Gamma^2` or `~ Gamma`, nothing is excluded at either corner.
- C-KILL is not expected (its `j >= 4` parts are of order `f^2`).
- A smaller box gives a larger anisotropy (T5). So if bar X does exclude orientations, it bounds `L`
  from below.

## The coupling relation it implies for the three generations, stated before any comparison

From test (a), if A1-ONE fires, take the read rate as a Dirac mass, as both attempts did.

- The Dirac masses are `(Gamma, 0, 0)`.
- **The read sets no heavy mass**, so the heavy states are equal by default, `(M, M, M)`.
- The light masses are `(Gamma^2/M, 0, 0)`.
- This is none of THREE-FAMILIES-1's columns. It is the edge of R-DIRAC at which two couplings
  vanish: **R-ONE**.
- R-ONE gives at most one nonzero light mass from the read. Two nonzero gaps would need another
  source for the other two classes.
- `Gamma` carries `L` (T5).

If A1-PAIR fires: the circulant `(Gamma0, Gamma1, Gamma1)`, pair unsplit. If A1-THREE fires: three
distinct Dirac masses (R-DIRAC). Forward against reverse then says whether direction splits the
pair.

## Overall outcome (exactly one fires; first that applies)

| outcome | condition |
|---|---|
| **NOT READ** | a gate of G0 to G5 is red. Named |
| **MR-KILLED** | C-KILL (a kill at every `L`): A1 with M1 is killed, whatever (a) and (b) give, and they are reported beside it |
| **MR-BOTH** | (A1-THREE or A1-PAIR) and (B-RULE or B-FORM-G) |
| **MR-THREE-RATES** | (A1-THREE or A1-PAIR) and (B-NOT-G or B-FLAT) |
| **MR-RATES** | (B-RULE or B-FORM-G), with any other A1 branch |
| **MR-ONE-AND-NO-SPEED-LAW** | A1-ONE and (B-NOT-G or B-FLAT): the read touches one of three interleaved classes of `U(3k)`, and gives no speed law |
| **MR-NEITHER** | none of the above |

**Standing lines printed under the table, whatever fires:**

- **Not buildable from the record** (Part 1). A1 and C1 to C4 are the stated price.
- Line A2 (A2-NONE or A2-NEW).
- Line C's branch.
- Arm C of THREE-FAMILIES-1: C-FAMILY not met by this object (test (a)).

**Expected: MR-ONE-AND-NO-SPEED-LAW**, with A2-NONE and line C at C-FRAME.

The `L = 16` estimate sits at the edge of bar X: 22.5 % of orientations excluded at IceCube's vertical
corner, and none at the least-excluding weighting, where the row is read.

- A1-ONE follows from T1 and T2. B-NOT-G follows from T3' and T4, plus the second order's
  resonance.
- The runs check four theorems. None is a hit.

## The smallest decisive run

1. **G0** on V-beat at `L = 16`: the floor, and the reproduction of the record.
2. **G5** on V-C at `L = 6`: the blocks against the full box.
3. **G1 (T3')** on V-beat at `L = 16`, places 0 and 2, `d = +3`: first-order rates of every
   returning plane wave. **This decides B-NOT-G or B-FLAT against B-FORM-G at first order, and
   tests T4.**
4. **G4 and AS1** on V-C at `L = 6`, place 0, `d = +3`: the three class rates. **This decides
   A1-ONE.**
5. **R-c3** on step 3's law at `L = 16` and `32`, then bar X with plant S1' at the least-excluding IceCube weighting: the minimum over all zenith weightings on `[-1, 0.04]`, computed along the segment from uniform to vertical and checked by a random search over shapes,
   and the fraction of orientations excluded at both corners. **This decides line C.** Line C does
   not wait on GR1. R-c1 and R-c2 are printed beside it once GR1 is green.

Everything else runs only if those come out other than expected: second order, `L = 32`, V-frame,
the reverse and static variants, AS2's finder, R-c1 and R-c2 (which need GR1).

## Prior art (what was read, and at what depth)

- **Moving detectors.**
  - Unruh-DeWitt detectors at constant velocity: arXiv:2502.20328 and arXiv:2508.20993. **Search
    summaries only.**
  - T3' is this stake's own. It is the lattice counterpart of a homogeneous state seen by an
    inertial detector, whose first-order dose does not depend on speed.
- **Zeno with periodic reads.** Facchi and Pascazio, quant-ph/0101044 and quant-ph/0106026.
  **Search summaries only.**
- **Doppler-shifted decoherence:** no source opened.
- **Taste coupling.**
  - Golterman, arXiv:2406.02906, and Kronfeld, arXiv:0711.0699. **Search summaries only.**
  - Credited convergence: an operator local on the fine lattice couples the coarse lattice's
    replicas. Here, by T1, it also keeps every momentum translation exact.
- **Families from shifts on tori.** arXiv:1302.5768; JHEP 01 (2014) 065; a Kobe University thesis.
  **Search summaries only.**
- **Boosts on walks.**
  - Bisio, D'Ariano and Perinotti, arXiv:1503.01017, read as stated in test (c).
  - Doubly special relativity, as they cite it: Amelino-Camelia, Phys. Lett. B 510, 255 (2001) and
    IJMPD 11, 35 (2002); Magueijo and Smolin, PRL 88, 190403 (2002). **Credited; not opened.**
- **Lorentz-invariant discreteness.** Dowker, Henson and Sorkin, gr-qc/0311055, credited in
  `PRIOR_ART.md`. A regular lattice picks a frame, and the moving read is such an object (fact 1).
- **Oscillation data for bar X.**
  - **Read:**
    - T2K, arXiv:2303.03222 (abstract);
    - NOvA, arXiv:2108.08219 (abstract);
    - Daya Bay, arXiv:2211.14988 (abstract and part of the HTML), with the site coordinates from
      arXiv:1610.04802 Table 1 (verbatim HTML);
    - Super-K, arXiv:2311.05105, Table V verbatim from the PDF text;
    - IceCube, arXiv:2405.02163 (abstract, and the selection and binning sentences verbatim) and
      arXiv:2304.12236 (abstract; its binning, ten bins over `[-1, 0.1]`, from verbatim text).
  - **Opened and not used:**
    - RENO, arXiv:1806.00248 (`|Dm2_ee|`, a different quantity);
    - JUNO, arXiv:2511.14593 (solar scale only);
    - T2K+NOvA, arXiv:2510.19888 (not independent; read only through a summary);
    - IceCube arXiv:1707.07081 (the passages that would locate the sensitivity in zenith were seen
      only in summary).
  - **Searched:** Double Chooz has no `Dm2`.
  - **Site coordinates:** from Wikipedia's J-PARC, Super-Kamiokande, Fermilab, NOvA, Daya Bay and
    IceCube pages.
  - **Owed, and recorded as owed.** The frozen stake names exactly the values used. Newer results
    enter only through a later amendment, committed alone.
    - NOvA's ten-year result and a later T2K-only fit.
    - The exact site coordinates (`P_2` moves by less than `1e-3`).
    - Super-K's weighting over the sky (`+-0.2` moves the fraction by about one point).
    - The flux shares of the Daya Bay cores and the role of the near halls.
    - **IceCube's sensitivity weighting in zenith. This could not be resolved from text, so it is
      carried as a range, and line C is read at the corner that excludes least.**
- **SME.**
  - Kostelecky and Russell, arXiv:0801.0287 v19: Tables D35, P72 and S4, from the PDF text.
  - Kostelecky and Mewes, arXiv:1112.6395: Eqs. 44, 57, 58 and 61 and Table II, read by the
    reviewer on ar5iv through a fetch agent.
- THREE-FAMILIES-1's list applies and is not repeated.

## What this stake does not claim

- That A1 is derived. A1 and C1 to C4 are assumed, and their price is stated.
- That the masses survive an infinite lattice. **At first order under A1 they are zero there**
  (T5).
- That a pattern's mass is a lab neutrino's mass. M1 is used only by test (c).
- That the lattice's rest frame is the cosmic rest frame. R-c4 reads it both ways.
- That `U(3k)` is the world's beat, or that its three classes are families in THREE-FAMILIES-1's
  sense. C-FAMILY is not met.
- That D35 tests this object. It cannot (the theorem in test (c)).
- That the lattice's orientation is known. Bar X treats it as free, and reports what it excludes.
- Anything from the measured gaps beyond the statement under R-ONE. NU-GAPS-1 is untouched.

## What the review changed

- **F1.**
  - A1 now carries the channel: choice C1, channel (a). Channel (b) is named and not run.
  - T3 is replaced by T3'. T4 is added (the reviewer's theorem).
  - Expected spared set: none. First-order ratios are at most `1/(1-f)`.
  - G1 tests T3', with the read with no place as its plant.
  - Test (b) items 1 to 4 are rewritten, and so are the overall expectations.
- **F2.** T5 (the box sets the scale; zero at infinite `L`). `Gamma_1 L` is printed, R-c3 is
  reported per `L`, and the point is added to "does not claim".
- **F3.**
  - The D35 theorem (`j = 1` only; zero dipole for even laws; positivity cap `7.7e-21`) is printed
    and decides no branch.
  - The kill line is now bar X (agreement across beam directions), with its plant. Its sources
    were opened in a second pass: T2K, NOvA, Daya Bay, Super-K atmospheric and IceCube DeepCore.
    RENO, Double Chooz and JUNO were opened and not used, with the reason given for each.
  - Bar X cannot kill an axial anisotropy, which can always sit at the magic angle (theorem in
    test (c)). The kill rule is therefore "every orientation excluded", and the fraction of
    orientations excluded is a reported quantity with its own branch, C-FRAME-CONSTRAINED.
- **F4.** "Given A1, nothing else is chosen" is replaced by A1 plus C1 to C4. "The lattice forbids
  it" is replaced by "no exact plane of sites at speed 1; not run". The static plane is a reported
  variant.
- **F5.** C-FAMILY is stated as not met, and the frozen row is unchanged. The three classes are
  named in plain words.
- **F6.** R-c1 is defined on the first-order law on the continuum zone, comparing `Gamma/omega`,
  with no division by `gamma`. GR1 runs on the continuum zone. A NOT READ row covers a law that
  cannot be evaluated. C-INVARIANT is renamed C-NO-FRAME-SEEN.
- **F7.**
  - B-RULE is restricted to the frozen triple, with other triples in the look-elsewhere count.
  - B-FORM-G needs a dependence above the distinct bar. B-NOT-G and B-FLAT complete the table.
  - A1-NONE is added. Line C is completed.
  - "Not buildable" is now a standing line, and A2 is printed beside the outcome.
- **F8.** G4's plant now advances the sum by 1 per beat.
- **F9.** The D35 quotation is corrected and completed. Entries that are missing have no bar.
- **F10.** The normalisation is written in and is no longer a NOT READ condition.
- **F11.** The transverse-momentum reduction is defined, gate G5 is added, and runs go through
  grace-sched.
- **F12.** One definition of the plane (the front sum `S(n)`) is used in T2, G4 and the run.
- **F13.** The Bisio equation numbers are corrected (Eqs. 9, 11, 19, 20; no B14).
- **F14.** Wording:
  - "Could not reach" is now scoped to the law it holds for.
  - MR-KILLED now reads "A1 with M1 is killed".
  - C-FRAME no longer claims what the tables cannot see.
  - Fact 1 says that slices are plural only on the torus.
  - T1 is stated as covariance of the channel.

### Second read (S1 to S7)

- **S1.** Plant S1, the reviewer's one-axis plant, is adopted, and its minimum `Delta chi^2` on the
  frozen geometry is printed: `1.60` at the uniform corner, `65.1` at the vertical corner. It cannot
  fire at the uniform corner, where the kill is read, so plant S1' (amplitude `1.25`, minimum
  `12.8`) is added as the kill's plant.
- **S2.** The theorem is restated: any single `j` can hide, so bar X kills only when the averaged
  `j >= 2` parts cannot all vanish together. The `P_4` factors are added, and the measure on
  orientations is stated.
- **S3.**
  - Daya Bay's geometry is resolved from arXiv:1610.04802 Table 1 (`a_2 = +0.267`).
  - Super-K's value is read verbatim from Table V (atmospheric only, normal ordering).
  - IceCube's selection is read verbatim, but its sensitivity weighting could not be resolved. It
    is carried as a range from `a_2 = -0.019` to `+1`. Line C is read at the corner that excludes
    least.
  - The expected line C is recomputed: C-FRAME, not C-FRAME-CONSTRAINED, because the uniform
    corner excludes nothing.
- **S4.** The expected line C is worded as "at the edge of bar X". The sentence about the larger
  box is replaced by "bounds `L` from below if it excludes".
- **S5.** C-KILL requires a kill at every `L` run. C-KILL-SMALL-BOX is added.
- **S6.** The stake says it is not an amendment of THREE-FAMILIES-1 and names no object for arm C.
- **S7.** Line C depends only on R-c3, bar X and its plants. R-c1 and R-c2 are printed beside it,
  and smallest-run step 5 is changed to match.

### Third check (T1)

- **T1.** "At the uniform corner" is replaced in five places:
  - the kill rule;
  - the excluded-fraction definition;
  - the C-FRAME-CONSTRAINED and C-FRAME rows;
  - step 5 of the smallest run.

  The new reading is the least-excluding IceCube weighting: the minimum over all zenith weightings
  on `[-1, 0.04]`, computed along the segment from uniform to vertical and checked by a random
  search over shapes.
- IceCube's range is restated as `a_2` from `-0.5` to `+1`, with `a_4` over its attainable region,
  and the uniform weighting is kept as the reference.
- S1''s minimum over the range, `12.77`, is printed. S1 stays the plant for the vertical corner
  only.
- The reviewer's `third.py` and `third.out` are listed as touched.
- The expected line C's two sentences that named the uniform corner as the place the row is read now
  name the least-excluding weighting. The expectation itself (C-FRAME) is unchanged.
