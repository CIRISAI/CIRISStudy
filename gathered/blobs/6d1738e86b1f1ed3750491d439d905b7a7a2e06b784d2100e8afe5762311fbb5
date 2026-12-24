# HELD-READS-1 stake: does reading at a point of the cycle, or at a harmonic of it, make a new stable form?

FROZEN 2026-12-03, committed alone with HELD-READS-2, before any code for it exists and before any number below is computed at the staked point. Six adversarial review rounds are banked in `held_reads_prefreeze/` (`REVIEW_1.md` to `REVIEW_6.md`; the sixth is clean). Numbers quoted from a review are the reviewer's, seen on lattices other than the staked one.

**Scope.** This is a model of the protocol on the engine's walk. It says nothing about any sample of material, and no state in it is claimed to be makeable on a bench; the size of a real field's effect on the read's placement is not known.

## 1. The question, and what each result can answer

The owner's hypothesis, verbatim: "we can create new forms of matter by viewing it at specific points in the cycle or rather harmonics of said."

In the model's terms: a form is a state that persists. It persists either because a pump pays for it, or because the read leaves it alone. The hypothesis says a read at a chosen place, or at a harmonic of the cycle, makes a form that exists only there. The campaign separates the two cases with two results.

- **Result A, price.** A state held by a pump costs rent. By the algebra below (D1, D2) the price at every place is one function of the turn done before the read, and it differs between places by about one part in a thousand. Result A reports that table. It answers "what does a held state at this place cost". It cannot show a new form, and its branches are named so.
- **Result B, persisting forms at a place.** A mode the read leaves alone at place `p` needs no pump and persists. Result B reports, per read axis, which modes persist at which places, and two flags. **B-exclusive** says a mode persists at one place alone, and that place is not a word's. **B-off-word-only** says the read has persisting modes and none at the words' places. These two flags answer the owner's question in the model: a form that exists only when read at a chosen off-word place, and persists without upkeep. Everything else in this stake is price, or the frame's own structure.
- The reviewer's off-point lattices (spinor, beat P; the reviewer's numbers, seen before this run, on lattices other than 32) give: for the three axis reads, `B-exclusive` cannot fire (every place has a twin with an identical free set, so `E = 0` everywhere); for the diagonal read `(1,1,1)/sqrt 3`, on lattices divisible by 8 (16, 24, 40, 48) it fires, with no free mode at the words. Lattice 32 is divisible by 8. This stake predicts the 32-lattice blind (section 5, P1 to P7).

**What the flavour carrier says about the sixteen.** In the flavour carrier nothing is free except one mode, the origin, and it is free at every place alike. The sixteen are not free in it. RENT-CUT-1 holds its state at place `0`, which is a word's own point, and pays `7.873 %` per beat there. The root documents' sentence "a state that is not the walk's own costs `7.873 %`" is about the pumped state (the held `f = n`), not about off-word places. So "only the sixteen are the walk's own" cannot be tested by upkeep.

**Stake's assumption (sign map).** The kernel's place `p` maps to the charge by `Q = b - F(p)`, `F(p) = D(p)/D(15)`, `b = 0` in the kernel. It agrees with `Q = b - k/3` at `p = 0, 5, 10, 15`. No record states it. If it is read the other way, column 1 changes sign and nothing else.

**Carried into the results section, each resolved there or carried as open:**
1. "Frame" is three ticks in the baryo records and five sub-steps in the kernel. The results state which rows are which.
2. The sign of the placement: `A(j|0)` rises with `j` in FRAME-THIRDS; the offset `b + (3-j)/3` falls with `j` in FRAME-SIXTEEN; the kernel's `D(15)` is negative. The results check the sign map against the three.
8. No record tests that a state outside the sixteen is not the walk's own. The results say that Result B is read as the nearest test and is not the claim itself.

**Words and places.** The words' places in the spinor are `0, 5, 10`: place `15` is place `0` for the cyclic product. In the flavour carrier `M_15 = R T` and `M_0 = T R` are distinct and conjugate, so its table lists four word places (`0, 5, 10, 15`) with `15` a control.

## 2. The objects, in the code's own terms

| carrier | code | placement is | can hold | cannot hold |
|---|---|---|---|---|
| flavour examples (and the kernel read tier, SPEC_S1R) | `holon-closure/examples/{dial1,dial2,dial3,colour1,kernel_read2,rent_cut1}.rs`; `engine/kernel/SPEC_S1R.md` | `place` = sub-steps of the beat's 15 before the read, `0..15`; word = `5 (s1+s2+s3)` | all 16 integer places (`j in 0..=15`); in the examples (exact turns) a real place, by splitting one sub-step | the beat bit `b`; in the Wasm tier a split sub-step (the Cayley turn is not additive) |
| two-sector walk on ticks | `holon-baryo/examples/frame_sixteen.rs` (`trace(t,j,b)`), `frame_thirds.rs` (`trace(t,parts,j)`) | `j` of `parts` ticks, width from `b` frames ahead | `j/parts`, any whole `parts` (2 and 3 run); `b = 0, 1` | `b < 0`; `parts` with `b` together |
| frame spinor on the 32-lattice | `holon-closure/examples/mass_period1.rs`, `period_speeds1.rs` | none in the code: the beat is taken whole | periods, speeds, and which modes a read leaves alone at the beat's start | a read at another place (no partial products) |

**Read points outside the sixteen**, exactly:
(a) integer places `p in {1,2,3,4, 6,7,8,9, 11,12,13,14}` of beat P;
(b) real places `p = 15 j/m`, not integer, `m in {2,4,6,7,8}` (a single read);
(c) tick placements `j/parts` with `parts != 3`, and `b = 2`;
(d) the odd-parity words are not a placement (no instrument has the second weak bit; `frame_sixteen.rs` takes `(w1, s1, s2, s3)` only). They are the even words' columns by construction. Not run (D5).

**Read axes.** The four reads of MASS-PERIOD-1, each a result row: `n = e_1, e_2, e_3` and `n = (1,1,1)/sqrt 3`. Null rows: `(1,2,3)/sqrt 14` and `(1,2,2)/3`, generic axes with no free mode expected at any place (any occurrence is B0). The diagonal is a result row, not a null.

**Harmonics, both readings, run and compared.**
- *As return periods.* The eight frame periods `1, 2, 3, 4, 6, 8, 16, 32` (beat P's as a second label) are classes of modes of the spinor lattice. Result B is resolved by class.
- *As `m` reads per beat.* A comb of `m` reads at `15 j/m + s` (`j = 0..m-1`, phase `s`). `m = 3, s = 0` is the three words in one beat. Rows H (flavour, price) and result H (spinor, free modes) use it. One read at `15 j/m` (item (b) above) is the other reading and is kept.

**A held state** is RENT-CUT-1's: a flavour vector `f` per mode, pump `f <- f + a (n - f)` after each beat, `a = 0.01`, `rho = mean f.n`, rent `a (1 - rho_before)`. It reads at place `0` as written; the extension below gives any place.

**Period crossing.** The half-offset flavour lattice (`k = 2 pi (2m+1)/32`, `4,096` modes) is the all-odd-`m` subset of the 32-lattice. Frame periods `1, 2, 4` need an even `m` (D6), and an off-point census on the odd sub-lattices of 16, 48 and 64 points per axis found no returning mode at any period. The record gives the census of the full 32-lattice only. So the period rows use **the flavour carrier on the full 32-lattice** (`k_a = 2 pi m/32`, `32,768` modes, corners included), where the record gives these counts before the run:

| | 1 | 2 | 3 | 4 | 6 | 8 | 16 | 32 | never |
|---|---|---|---|---|---|---|---|---|---|
| frame (frames) | 4 | 4 | 48 | 5,768 | 48 | 48 | 96 | 192 | 26,560 |
| beat P (beats) | 8 | 8 | 72 | 720 | 72 | 96 | 192 | 384 | 31,216 |

(MASS-PERIOD-1.) The half-offset lattice stays the carrier of the unmasked rows A, B, H, as RENT-CUT-1 has it.

## 3. The minimal extension (Rust, engine crates; no side scripts)

`holon-closure/src/held.rs` (new):
```rust
pub struct Place(pub f64);                          // sub-steps before the read, 0.0..=15.0
pub struct Comb { pub m: usize, pub phase: f64 }    // m reads at 15 j/m + phase (mod 15)
pub enum Reads { One(Place), Many(Comb) }
pub enum Lattice { HalfOffset16, Full32 }
pub enum Pump { Off, Linear(f64), Curved(f64), Skew(f64), Marked(f64, &'static [usize]) }  // Curved, Skew, Marked: plants
pub struct Held { /* f, g, n, delta, h, drift, t, reads, lattice, mask */ }
impl Held {
    pub fn new(lat: Lattice, delta: f64, h: f64, reads: Reads, mask: Option<&[bool]>) -> Held;
    pub fn beat(&mut self, pump: Pump) -> f64;                 // rent
    pub fn rho(&self) -> f64;
    pub fn pump_momentum(&self, before: &[f64]) -> [f64; 3];   // signed k times the pump's change of f.n
}
pub fn rent_run(lat: Lattice, reads: Reads, mask: Option<&[bool]>, a: f64, a_pred: f64, drift: f64) -> RentRun;
pub fn rho_ss_closed(lat: Lattice, place: Place, a: f64, mask: Option<&[bool]>) -> f64;     // D2
pub fn eig_moduli(reads: Reads, k: [f64; 3]) -> [f64; 3];                                    // D1, D3
pub fn shares(place: Place, drive: Drive, ts: &[usize]) -> (f64, f64);                       // (D(15), F(place))
pub fn frame_period(m32: [usize; 3]) -> usize;
```
`holon-baryo/src/walk.rs`: `pub fn trace_pb(t: &Ticks, parts: usize, j: usize, b: usize) -> f64`, the merge of the two `trace` functions.
`holon-closure/src/spinor.rs` (new): `pub fn beat_from(k: [f64;3], place: f64) -> Q` (the product of the fifteen sub-step quaternions rotated to start at `place`; a real place splits one rotation exactly); `pub fn free_set(k: [f64;3], place: &[f64], axis: usize) -> bool` (Bloch axis parallel to `e_a` to `1e-9` at every listed place); `pub fn persists(k, place, axis, beats: usize) -> f64` (overlap with the start after `beats` beats of read and walk).
Examples `held_reads1.rs`, `held_modes1.rs` are thin callers. The kernel tier gets nothing here.

## 4. The table

Rows: A the 12 off-word integer places plus the 4 word places; B the real single-read places; H combs `m in {2,3,4,5,6,7,8,15}`; C tick rows `(b, parts, j)`; D odd words (not run). A, B, H are crossed with the eight period classes on the full 32-lattice after the census (G7), and are also run unmasked on the half-offset lattice.

| col | quantity | instrument | computable now | new | tie |
|---|---|---|---|---|---|
| 1 | charge `Q = b - F(p)` | A, B: `shares()`; C: `trace_pb` | integer places: `dial1.rs p_of(j)`, `kernel_read2.rs` | real place; `trace_pb` | G1, G2, G6 |
| 2 | upkeep, `rho_ss(p)/rho_ss(0)` | `Held`, `rent_run` | place 0 | any place, comb, mask | G3 |
| 3 | half-life; predicted from the held response | `rent_run` | place 0 | any place, comb, mask | G3 |
| 4 | decays into | A, B, H | | | D3 |
| 5 | one-axis drive reach `eps*` | `shares()` with the swinging drive | places 5, 10, 15 (`dial2.rs`) | other places | G5 |
| 6 | momentum exchanged with the pump | `pump_momentum` | | | D4 |
| 7 | band price (later column) | `lorentz3c_formula.rs`; route R `X_F = 0.0205132` | not here | | |

Column 4 is "nothing" at every place: the decay maps `f` to `M^t f` at the same read, the placement is the schedule's, not the state's (a consequence of D1, not a finding). Column 6 is zero by D4, a theorem of a carrier whose modes do not couple; it carries no information about matter. The momentum question is HELD-READS-2's. Column 7 is not computed: the loop code runs on the beat's 36 nodes and takes no placement.

Charge and the held algebra live on different histories. The exact held algebra (H2, H3) needs a constant history, and a constant history gives no excess at all (KERNEL-READ-1, R3: `|P(15) - P(0)| < 1e-12`). Column 1 is the unpumped excess of the moving history; whether a pump moves it is UNKNOWN (U6).

## 5. Predictions before the run

**DERIVED.**
- **D1, one spectrum for every single-read place.** All flavour turns rotate about one axis, so they commute: `M_p = B R A` and `A M_p A^-1 = M_0`. Eigenvalues of `M_p(k)` equal `M_0(k)`'s for every mode and place. Bar: largest difference of sorted eigenvalue moduli over all modes of the lattice and `p = 0..15`, `< 1e-12`. For a comb of `m >= 2` reads the map is `(T R)^m`-like with `m` read maps in one beat; D1 does not apply, and the spectrum may differ.
- **D2, closed form.** `rho_ss(p) = a (A_p n)^T (I - (1-a) M_0)^-1 (A_p n)`, mean over modes, `A_p` the rotation of the first `p` turns. After the cut `rho_cut(t) = (A_p n)^T M_0^t g_ss`, `g_ss = a (I - (1-a) M_0)^-1 A_p n`. Bars: `|run - closed| < 1e-12` for `rho_ss`; `< 1e-10` for `t = 1..500`; last rate (beats `4000..5000`) `|rate_p/rate_0 - 1| < 1e-3`.
- **D2b.** H2 `< 1e-12`, H3 `< 1e-10` at every place and every comb (linear algebra of a linear beat map with a linear pump).
- **D3, nothing is free but the origin.** `G(k) = 0` only at `k = 0` on the 32-lattice (each axis steps as a unit somewhere in the beat), and `delta G < 2 pi`. So every mode of the full 32-lattice except the origin has all eigenvalues inside the unit circle, at every place; the origin has eigenvalue `1` at every place and every comb. The half-offset lattice has none. Bar: on the half-offset lattice the largest modulus over modes and places is `<= 0.998` (record: slowest `exp(-3.567e-3) = 0.99644`); on the 32-lattice every mode except the origin has modulus `<= 1 - 1e-8` and the origin has `1` to `1e-14`; the smallest gap on the lattice is reported (axis modes `(pi/16, 0, 0)` have a smaller turn than `(pi/16)^3` and so a smaller gap than the record's `3.567e-3`, estimated near `4e-4`), and the origin is in frame period class `1`. The origin is free at the words and between them alike, so it is not a place-specific form. On the full lattice the cut curve tends to `1/32,768 = 3e-5` of the held value, not to zero, so the last-rate row of G3 is the half-offset lattice's only.
- **D4, zero momentum exchange.** `g(k)` is even, all modes start at `n`, the lattice is symmetric. Bar `|pump_momentum| < 1e-13` per component.
- **D5, parity is not a placement.** Reported, not run.
- **D6, the odd-`m` lattice has no frame period 1, 2 or 4 mode** (each needs a cosine equal to `+-1` or `0` on some axis, an even `m`). Reported by G7.
- **D7, periods do not depend on place.** Rotating the beat's product to start at a place is a conjugation: same `omega`, same period for every mode. Bar: at each of 16 places the period table equals place 0's, mode for mode.
- **D8, axis waves are free at every place.** A wave with the other two momenta in `{0, pi}` has every sub-step a rotation about `e_a` or a half turn about another coordinate axis; its Bloch axis stays on the line of `e_a`. Bar: the free set along `e_a` contains every such mode with `v != 0`, at every place.
- **D9, shares at the ends.** `F(0) = 0`, `F(15) = 1`; under the swinging drive on axis `a`, `dF(5) = z_1`, `dF(10) = z_1 + z_2` of DIAL-2's table.

**CONJECTURE** (staked; every bar is ten times the record's last printed digit, or derived as stated):
- **C1, the mirror.** `|F(p) + F(15-p) - 1| < 1e-3`, `p = 1..14` (KERNEL-READ-2: four figures).
- **C2, no backward step.** `F(p+1) >= F(p) - 1e-4`.
- **C3, the tick charges are `b - j/parts`.** Cells: `b = 0`, `parts in {2,4,5,6}` (FRAME-THIRDS had 2 and 3), and `b = 1`, `parts = 3` (FRAME-SIXTEEN): within `0.2 %` of the offset `b + (parts-j)/parts`. Cells `b = 1, parts != 3` and `b = 2` are reported (UNKNOWN), not staked.
- **C4 (derived, not a conjecture), the rent and the words.** `D2(p) = |rho_ss(p-1) - 2 rho_ss(p) + rho_ss(p+1)|` for `p = 1..14` is a function of the fifteen sub-step weights `g_s(k)` alone (D2's closed form). Its order over `p` is fixed by the sub-step list: the middle sub-step of each frame has size `2`, and the axes cycle. Off-point evidence (flavour lattices of 6 and 8 points per axis, four parameter sets): the order is the same in all four; the top five places are `3, 12, 9, 7, 5` (the first three in varying order), `D2(5)` is the fifth largest and `D2(10)` the smallest of the 14, and `D2(p) = D2(15 - p)` for `p = 1..4`. The closed-form `D2` order is computed for the staked lattice before the run and written out; the run must reproduce its values (`< 1e-12` relative to `rho_ss`). The statement staked is only the one the order does not fix: `D2(5)` and `D2(10)` are not both among the three largest. By the evidence it is true. No chance level is claimed. A marking of the words by the pump would move `D2(5)`, `D2(10)` by orders of magnitude, so plant (v) is the live test of C4 and is a plant, not a conjecture.
- **C5, the drive is linear off the words.** `|z|(0.05)/|z|(0.025) = 2` within `1e-3`, at every place and axis (DIAL-2 E3: `2.0000`, `1.9999`).

**Blind predictions for Result B at the 32-lattice** (CONJECTURE, staked; extrapolated from the reviewer's off-point lattices 16, 24, 40, 48, which are the reviewer's numbers and were seen before the run; nothing at 32 has been computed). Free means the beat's Bloch axis is parallel to `n` to `1e-9`, nearest miss reported.
- **P1.** Diagonal read: no free mode at places `0, 5, 10` (MASS-PERIOD-1 gives this at place `0`; the others are the extrapolation).
- **P2.** Diagonal read: free modes at all twelve off-word places, with counts `12, 20, 20, 12` at the first to fourth places of each frame (`1..4`, `6..9`, `11..14`).
- **P3.** Those modes are beat-P modes of periods `3` and `6` only (`omega = 2 pi/3`, `pi/3`).
- **P4.** Exclusive counts `E(u) = 8, 2, 2` at the second, third and fourth places of each frame (`2,3,4`; `7,8,9`; `12,13,14`) and `0` elsewhere: B-exclusive fires.
- **P5.** Axis reads `e_1, e_2, e_3`: `E(u) = 0` at every place (every place has a twin with an identical free set): B-exclusive does not fire. The free-set counts per place are reported.
- **P6.** Null reads `(1,2,3)/sqrt 14`, `(1,2,2)/3`: no free mode at any place.
- **P7.** Persistence and speed. Every free mode of P2 passes G10 (persists for `N` beats at the map's own prediction). Its speed lies in the beat-P range of its period, with both the mode's speed and the range ends recomputed in the run by the `period_speeds1.rs` code path (central difference, step `h = 1e-6`, `group_velocity_beat`) for the same modes of the 32-lattice. The comparison tolerance is `5e-9`, ten times the agreement PERIOD-SPEEDS-1's G2 found between that central difference and the closed form (`4.9e-10`); it is derived from the step, not from a printed table. For orientation, the printed ranges are period `3`: `|v|` `0.324082` to `0.511443`, along one axis `0.175940` to `0.433013`; period `6`: `0.272666` to `0.623391`, along one axis `0.016510` to `0.560841`. Two comparisons, named apart. (a) *Same code path twice*: the mode's speed against the class range recomputed by the same central difference, tolerance `5e-9`; it can fail only through a wrong period label or two code paths that differ, and the tolerance is immaterial between `1e-14` and `5e-9`. (b) *The printed record*: the mode's speed against PERIOD-SPEEDS-1's printed ranges (six digits above), tolerance `1e-6` (two print half-units); this is the independent test, since the free modes are members of the record's classes. A mode outside its class's range in either comparison is a classification fault (B0).
Each of P1 to P6 is one outcome: holds or does not, with the values. Present or absent at 32 is itself the finding for P1 to P4.

**UNKNOWN** (reported): `F(p)` at off-word places; `rho_ss(p)/rho_ss(0)` and rent fractions, half, tenth, hundredth per place, comb and class; the period census of the half-offset lattice; whether the pump moves the charge (U6); the even drive's shift off the frame boundaries; the free-mode counts per place, axis and class; the tick cells outside C3.

## 6. Gates (any red: branch B0, no row is read)

- **G1 thirds at the words.** `shares()` at `p = 5, 10`, `T = 256, 512`: `0.333129`, `0.666519` to `2e-6` (DIAL-1 D0; the bar is twice the print's half-unit, or compare with `dial1.rs` at the same `T`); three-point with `T = 1024`: `0.333334`, `0.666666` to `2e-6`.
- **G2 ticks.** `trace_pb` reproduces FRAME-SIXTEEN-1 S1 (`0.33330, 0.66664, 1.00000, 1.33330, 1.66650, 1.99960`; offset-1 sectors equal to `1e-9` of `X`) and FRAME-THIRDS-1 (`0.33336, 0.66670`, `A(3|0) = 1.152116e-3`, `0.50003` for `parts = 2`).
- **G3 RENT-CUT-1 as a row.** `rent_run(HalfOffset16, One(Place(0.0)), None, 0.01, 0.01, 0.0)`: `rho_ss = 0.113704892949` to `1e-12`; rent over `rho_ss` `7.873 %` to `0.001`; H1 to H4 at their bars; shares at beats `1, 10, 50, 100, 200` equal `0.9213, 0.7056, 0.4296, 0.2082, 0.0507`; half, tenth, hundredth at `41, 153, 340`; last rate `3.567e-3` (the half-offset lattice only; the full lattice's origin gives rate `0` over beats `4000..5000`).
- **G4 the returns.** The spinor code at place `0` reproduces MASS-PERIOD-1: frame `4, 4, 48, 5768, 48, 48, 96, 192`, `26560` never; beat P `8, 8, 72, 720, 72, 96, 192, 384`, `31216`; left-alone counts (beat P, period 4: `16, 144, 128`; 8, 16, 32 twice the frame's); and PERIOD-SPEEDS-1's `368` at rest.
- **G5 DIAL at the words.** At `p = 5, 10`, swinging drive (`0.05`, four cycles, four phases): DIAL-2's `z` for axes 1, 2, 3 to `2e-6`; the same drive on all three axes moves `F(5)`, `F(10)` by under `0.0007`.
- **G6 real places (examples tier only).** (a) the real-place code at `p = i` equals the integer code to `1e-12`, every `i`; (b) for exact turns, a share that is a sum of per-sub-step terms linear in each turn angle gives `F(i + f) = F(i) + f (F(i+1) - F(i))`; the Richardson remainder at finite `T` limits it, so the bar is ten times the measured difference between the two-point (`T = 256, 512`) and three-point (`T = 256, 512, 1024`) estimates of `F` at the nearest integer place (the record's `E_a`, `E_b` differ at `1e-4`), at `f = 0.25, 0.5, 0.75`, every `i`; (c) `m = 5` single reads land on `p = 3, 6, 9, 12` and equal the integer code to `1e-12`.
- **G7 class census (read first).** Counts of flavour-lattice modes by frame period for the half-offset lattice and the full 32-lattice. The full lattice must equal the table in section 2. A class with fewer than `8` modes on the lattice in use is EMPTY and its masked rows are not run; if every class of the half-offset lattice is empty (expected), the unmasked half-offset rows stand and the period rows use the full lattice.
- **G8 tick width rule.** `trace_pb(t, 2, j, 1)` equals a hand-built 12-tick history with `width = k + parts*b` to `1e-12`; `trace_pb(t, 3, j, b)` equals the two old functions for `b = 0, 1`.
- **G9 the place rotation.** For all `32,768` modes and all 15 places, the rotated product has the same `omega` as place 0 to `1e-12` (D7), and place `15` equals place `0` mode for mode.
- **G10 persistence is the map's own.** The spinor read has width `h = 0.02` (as RENT-CUT-1); axes: the four reads of section 2, plus the two null reads. The classification (free or not) is done first, from the geometry, and gives `theta_min`; then `N` is set from it. A mode with Bloch-axis angle `theta` to `n` loses `h sin^2(theta)` of the length along the beat axis per beat, so its overlap with the free evolution falls by about `N h sin^2(theta)/2` after `N` beats. (i) Every mode counted free (`sin theta < 1e-9`) keeps the overlap above `1 - 1e-9` after `4000` beats. (ii) For every mode counted not free the overlap after `N` beats equals the prediction of the 3x3 map (rotation times read damping, built independently of `persists`) to `1e-10`. (iii) `N = max(4000, ceil(2e-6 / (h sin^2 theta_min)))`, where `theta_min` is the smallest nonzero angle in the run, so the predicted loss at the nearest miss exceeds `1e-9` by at least a factor `10^3`; `sin theta_min` and the predicted loss are reported. (MASS-PERIOD-1's place-0 nearest miss is `sin theta = 4.5e-3`, which gives a `4000`-beat loss of `8e-4`; off-point lattices gave `7.7e-4`, which needs `N = 169` for the factor (`168.8` rounded up). A fixed threshold of `1e-3` would turn red on a correct instrument, so none is used.) The free/not-free classification is not touched: the free bar `1e-9` is six orders below the nearest miss.

## 7. Plants (each must turn its named gate red, by the way it changes the compared quantity)

| plant | gate | why it is caught |
|---|---|---|
| (i) the read placed before sub-step `p + 1` | G1 | `F(6) ~ 0.4` against `0.333129` to `2e-6` |
| (ii) one turn about a tilted axis (`0.3` rad) | D1, D2 | turns no longer commute, so `M_p` is not conjugate to `M_0` |
| (iii) the pump applied right after the read | D2 | the closed form was derived with the pump at the beat's end; only the run changes |
| (iv) a pump on `k_1 > 0` only | D4 (positive control) | momentum `> 1e-3`; the symmetric pump `< 1e-13` |
| (v) a pump `1.3 a` at places 5 and 10 | C4 | `rho_ss(5)`, `rho_ss(10)` move `30 %`, the smooth curve `1e-3`: `D2(5)`, `D2(10)` are the two largest |
| (vi) spinor product cut to the first `p` sub-steps, not rotated | G9 | the cut product has a different `omega` unless the first `p` rotations are the identity |
| (vii) 30 half-cells per axis | G4 | the record's own plant: periods 5 and 15 |
| (viii) tick width `k + 3b` when `parts != 3` | G8 | the hand-built history uses `k + parts*b` |
| (ix) a drive on all three axes alike at the words | G5 | no share moves |
| (x) real place rounded down | G6(b) | at `f = 0.5` the interpolation fails |
| (xi) a free set counted by geometry alone, `persists` skipped | G10 (i), (ii) | a mode that does not persist disagrees with the map's prediction |
| (xiii) the null read `(1,2,3)/sqrt 14` with one synthetic free mode injected at place `7` only | Result B | baseline `E = 0` at every place; B-exclusive must fire with place `7` and count `1` (positive control: the flag can fire) |
| (xiv) the null read `(1,2,3)/sqrt 14` with `5` distinct synthetic free modes injected at each of places `2` and `7` (ten modes in all, none shared), and none elsewhere | Result B | B-off-word-only must fire (places `2, 7`, counts `5, 5`, none at the words) and B-exclusive reads `E = 5, 5`; the same plant with one more synthetic mode at place `5` must make B-off-word-only read false, with a word-exclusive count of `1` at place `5` reported |
| (xii) every word given 20 synthetic exclusive modes in the axis reads | Result B | the words' `T(U_0)` rises above the other four triples by construction: B-structural must read false |

## 8. Branches

**B0.** Any gate red or plant not convicted: instrument fault. Nothing is read.

**Run order.** (1) The census and the gates, with the null-read gate reading the true, unplanted free sets (any free mode on `(1,2,3)/sqrt 14` or `(1,2,2)/3` is B0). (2) The result run, Result B and the rest, on the true sets. (3) Each plant is its own separate run, made after (1) and (2): it edits the free sets that Result B reads (synthetic modes injected), with the null-read gate disabled for that run, and is expected to move only the named flag and, for plants (xiii), (xiv), the null-read gate itself, which then reads red by design. A plant run that does not move its named flag is an uncaught plant (B0 for the campaign).

**Result A (price).** By D1 and D2 the price of a held state is a function of the turn done before the read and nothing else. A-free and A-none are instrument checks only (any occurrence is B0). The result is the table of `rho_ss(p)/rho_ss(0)`, the rent fraction and the decay rates per place. It answers what a held state costs, and it cannot show a new stable form.
- **A-flat.** Over the 16 places `max rho_ss(p)/rho_ss(0) - min` is below `1e-2`: one price everywhere, the words included.
- **A-varies.** Otherwise: the price differs by place, with the values; C4 is read for whether the words stand out.
(Exclusive and exhaustive. `1e-2` is a reporting bar, not a claim: the off-point checks gave `1e-3`.)

**Result B (persisting forms at a place).** For each read `n` (the four reads; the two null reads as checks) and place `p = 0..14`: `F(p, n)` = modes whose beat axis at `p` is parallel to `n` (bar `1e-9`, nearest miss reported) and which pass G10. Exclusive count `E(u, n) = |F(u,n) \ union of F(w,n), w != u|` over the other 14 places. For the three axis reads and the five equal-spaced triples `U_j = {j, j+5, j+10}`: `T(U_j) = sum over u in U_j and the three axes of |F(u,a) \ union of F(w,a), w in U_j, w != u|`. Counts are also reported by beat period class (the harmonic-as-periods reading).

*The null, stated before the run.* For the three axis reads the places are not exchangeable: the frame is palindromic and its axis order cycles, so free sets of the frame boundaries overlap. The reviewer's off-point numbers (spinor, beat P, lattices of 20, 24, 28, 36 points per axis, geometry only): `T(U_0..U_4) = 0, 600, 216, 24, 600` at 20; `48, 792, 264, 72, 792` at 24; `0, 888, 312, 24, 888` at 28; `0, 1176, 408, 24, 1176` at 36; `E(u, a) = 0` at every place for every axis read on lattices 16 to 48 (every place has at least one twin with an identical free set, because a sub-step about the read axis leaves the free set unchanged and the palindrome supplies the rest). So for the axes the words' triple being lowest, and no mode being held by one place alone, is what the frame structure alone gives.

- **B-structural** (CONJECTURE staked, axis reads only): `T(U_0) < T(U_3) < T(U_2) < T(U_1) = T(U_4)` at the staked lattice (it holds at all four off-point lattices). If it does not, the order found is reported.
- **B-exclusive** (headline flag, per read): some non-word place `u` has `E(u, n) > 0`. Reported per read with the place, the count, the beat's period class, `sin theta` of the nearest miss, and the persistence over `N` beats (G10). A mode held by one off-word place alone, persisting without upkeep.
- **Reported with the flags:** any `E(u, n) > 0` at a word place `u` (a mode held by one word alone); for the axis reads P5 says there is none.
- **B-off-word-only** (second flag, per read): the read has free modes (some `F(p, n)` nonempty) and `F(0, n) = F(5, n) = F(10, n) = empty`. Reported with the places and counts.
- The flags are per read and independent. The result is the table of flags with their values. Off-point, for the axes neither fires, and for the diagonal both fire on lattices divisible by 8. It says nothing about any mode being one of the sixteen or being matter. (B-none, no free mode at any off-word place for the axis reads, is not a branch: D8 puts axis waves free at every place; its absence would be B0.)

**Result H (m reads per beat), price.** Flavour, combs `m in {2,3,4,5,6,7,8,15}`, phase `0`.
- **H-same.** For every `m`, the spectrum and `rho_ss` equal the single-read row at `p = 0` to `1e-9`: harmonics add nothing.
- **H-costlier.** Otherwise: the table gives, per `m`, the largest eigenvalue modulus, the rent fraction and the ratio to the single read.
(Exclusive and exhaustive; `m = 1` equals the single read and `m = 15` is a read after every sub-step, both gates of the code.)

**Result Hs (m reads per beat), free forms.** Spinor, combs `m in {2,3,4,5,6}`, integer phases `s = 0..14`. The distinct combs number `n_m = 15, 5, 15, 3, 5` (comb spacing `15/m = 7.5, 5, 3.75, 3, 2.5`; `s` and `s'` give one comb when they differ by a multiple of the spacing). `C(m, s)` = number of modes free along a common read axis (one of the three axes) at every place of the comb (and passing G10); ties among the combs not aligned with the frame are expected (the reviewer's off-point values for `m = 3`, `s = 0..4`: `432, 216, 216, 216, 216` at 20; `516, 252, 252, 252, 252` at 24; `624, 312, 312, 312, 312` at 28; `804, 396, 396, 396, 396` at 36). The diagonal's `C` is reported. `C` is reported for every distinct comb. The frame's own alignment singles out `m = 3` with `s = 0 mod 5` (the comb is the words) and `m = 6` (its comb contains them); the other `m` are not aligned with the frame's boundaries. No chance level is stated.
- **Hs-aligned** (CONJECTURE staked): for `m = 3` the comb at `s = 0 mod 5` has the strictly largest `C(3, s)` of the five distinct combs (the words share their free modes; it holds at all four off-point lattices).
- **Hs-not-aligned.** Otherwise; the values are reported.

**The harmonic reading as periods.** Results B, Hs and the rows of A, H are also reported by period class; the class table is reported, not a separate branch.

## 9. What it decides, and what it does not

It decides what the walk gives for a read at each place and at each comb: the price of holding a state, which persisting modes each read has at which places, whether any is held by an off-word place alone or exists only off the words,, and whether harmonic reads change either. It does not decide that a persisting mode is matter. Column 7 is later.
