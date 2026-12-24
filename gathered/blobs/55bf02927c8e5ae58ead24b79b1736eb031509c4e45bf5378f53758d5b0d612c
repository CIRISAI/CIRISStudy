# ONE-READ-1 stake: one class of read on every floor of the tower (campaign 75, "What a read is")

Frozen 2026-12-07

Reviewed once, blind; every finding applied in one pass (section 13). The text as reviewed is kept beside this file
as `one_read1_prefreeze/STAKE_as_reviewed.md`, with the review (`one_read1_prefreeze/review/REVIEW.md`) and every scratch script. No code exists for this stake and no number below was computed by the engine.
The stake freezes before its tiers exist; its reads wait on them (branch NOT-READ).

**What "one read" means here.** One operation: one formula, one class, `R_n(e)`, written on carriers that differ
from floor to floor (a flavour vector, a `(p, perp)` density matrix, a spin with a place). It does not mean one shared
axis and width. Fixing one `(n, e)` for every floor is the first frame's question (campaign 117) and is outside this
stake.

**Disclosure.** Seen before the freeze:
- By the drafter: `StraightLine.lean` (steps 3, 4, 5, 6, 9, 12), `Forced.lean`, `Locks.lean`, `Read.lean` (branch
  `origin/tower/the-read`), `CLAUDE.md`, `STEELMAN.md` ("What no floor says"); `held_reads.rs` (`read_matrix`,
  `read_vec`, `beat_matrix`, `Held::beat`, `persists`, `predict_persists`, `chi_axis`, `rent_run_groups`),
  `held_charge.rs` (`p_one_mode`, `p_comb_one`), `two_sector.rs` (`sector_walk`, `edges_tau`), `walk.rs` (`source`,
  `tick_data`, `edges_geo`), `examples/frame_sixteen.rs`, `frame_words.rs`, `dilated_read.rs`; `moving_read.rs` on
  `origin/omega/moving-read1-run` (`Block::read`, `two_p`); the records `RENT_CUT1_RESULTS.md`,
  `HELD_CHARGE1_STAKE.md` (sections 2 and 3), `HELD_CHARGE1_RESULTS.md`, `held_charge1/plants_32b.txt`,
  `FRAME_SIXTEEN1_RESULTS.md`, `FRAME_DERIVE1_RESULTS.md` (A4, A5), `ANTIPARTICLE_FRAME1_RUN.md`,
  `KERNEL_READ1_RESULTS.md`, `KERNEL_READ2_RESULTS.md`, `NODES_READ1_RESULTS.md` and `_STAKE.md`,
  `WORD_COST_RESULTS.md`, `KEYSTONE1_STAKE.md`, `KEYSTONE1_READ.md`, `MOVING_READ1_STAKE.md` (Part 1, definitions, T1
  to T5), `engine/kernel/SPEC_WC.md`, `WC_RESULTS.md`. Every banked number in the gates was known before drafting;
  reproducing it is a gate and earns nothing.
- By the reviewer: the draft as reviewed and the records it cites. The reviewer's probes (`one_read1_prefreeze/review/j_chi.mjs`,
  `j_scan.mjs`, `lattice_den.mjs`, `node_cross.mjs`) ran off the grid: `chi` in 31 angles none of `15°` to `90°` in
  steps of `15°`, `s` in `{0.6, 1.3, 1.7}`, `h` in `{0.0019, 0.0047, 0.0081}`, `Phi = 3.71` or a scan.
- By the session lead: the review, and the rulings applied in section 13.
- The drafter's own scratch checks, all off the grid: `algebra_checks.mjs` (random parameters),
  `node_rate_check2.mjs` (`chi` in `{0.27, 0.51, 0.80, 1.02, 1.30, 1.55}` rad, `h` in `{0.0037, 0.0113}`),
  `plant_landings.mjs` and `r1_bar_probe.mjs` (a Node port of the two-sector walk at `K = 17`, `p` in
  `{0.1, 0.4, 0.8}`, `kappa` in `{0.013, 0.05, 0.13}` and `0.7`). Their numbers are quoted where used.

## 0. The spine, read first

What the spine already proves, and so what this stake does not test:

| spine | theorem | what it proves | its hypothesis, and how the run constructs it |
|---|---|---|---|
| Step 3 | `orbitShare_five`, `orbitShare_ten` | three colours read together hold `1/3` and `2/3` of the beat's turn | `Phi k ≠ 0`: the run reads turning modes and corners; the origin is read as an edge (G7) |
| Step 3, 9 | `no_single_third` | the record's three modes do not each hold a third | none; the run reads the closed group, never the lone member |
| Step 4 | `frame_read_backward` | the inverse of travel-then-read is the mirror of read-then-travel, for every invertible read | the read is a bijection: true of each member of the class with `e > 0` |
| Step 5 | `no_change_no_matter`, `one_frame_apart` | a constant read gives zero excess; the sectors are one frame apart | constant read: constructed in G3 (A4's equal widths) |
| Step 6 | `step6_sixteen` | sixteen words, `1, 3, 3, 1`, the charge sums zero | none |
| Step 12 | `cut_same_walk`, `offset_conjugate` | every cut is the same walk; an offset is a conjugate walk | none |
| Forced | `corner_phase`, `Phi_corner`, `origin_no_turn`, `corner_thirds`, `corner_alone` | the corners' phase (odd or even count of `pi`s) and turn; the origin does not turn; thirds at the other seven | `pis n ≠ 0` |
| Forced | `forced_iff`, `reading_forced`, `squared_charge` | the second weak bit is forced; one of 65,536; `192 : 36 : 24` | none |
| Locks | `J_even`, `J_zero_sum`, `J_sq` | the all-ones matrix on three copies is rank one | none |
| Locks | `antiparticle_frame` | `theta (U F)^-1 = F U` when `theta F^-1 = F` and `theta U^-1 = U` | `theta U^-1 = U`: constructed by a real symmetric generator (section 2, A4) |
| Read | `read_axis`, `read_fixes_iff`, `read_read`, `read_order`, `read_mixture`, `read_moved` | for every member: the axis is kept and is the only fixed direction; reads on one axis compose; with a self-adjoint travel the adjoint of travel-then-read is read-then-travel with the same read; the read of width `cos 2 theta` is a mixture of nothing and the half-turn; carried through a turn, a read about `n` is the read about the turned axis | `n . n = 1`; for `read_fixes_iff`, `e ≠ 1`; for `read_order`, a self-adjoint travel; for `read_moved`, a linear step that keeps the inner product |

**None of the spine's tower theorems mentions the read's axis or width.** The thirds (Step 3) are sums of `gturn`,
which has no read in it; the sixteen and its charges are words; `J_sq` is a matrix. Rank one for every member is
MOVING-READ-1's T1 and T2 (on paper: any read diagonal in position on one class of sites), not `J_sq`. `Read.lean`
proves its statements for every member. So each of these is a gate here (section 6), not a finding.

What the spine does not prove, and this stake measures:
1. that the engine's reads on the five floors are one operation, run through one function (H1);
2. the class-wide statements that live on a carrier and not in Lean: the two-sector walk's read moments across axes
   and widths (R1), and where the flavour carrier's share theorem has its hypothesis across axes and widths (R2);
3. the sizes, as functions of the read and of the floor's other prices (H3).

## 1. The question

**H1.** Every floor's read is a member of one class: a damping about an axis.
**H2.** Every forced result of the tower holds for every admissible member, so which member it is matters only
for sizes.
**H3.** The sizes (the upkeep, the excess per decay) are functions of `(chi, e, delta, a, K)`. This stake reads their
dependence on `(chi, e)` at the record's `delta`, `a`, `K`, and on `delta`, `a`, `K` at one read beside it; the first
frame owes all five (campaign 117).

**Why H3 carries five prices.** The upkeep `7.873 %` is the work of the **pump** (`Held::beat`: `f += a (n - f)`
after the read), and the pump is not a member of the class: it moves every state toward the point `n` (A6). At one
mode with `chi = 0.77`, `h = 0.031`, scratch check C7 gives `rent/rho = 0.0282, 0.0306, 0.0339, 0.0404` for
`a = 0.003, 0.007, 0.013, 0.029`, at a fixed read. The excess per decay moves with the washout `K` at a fixed read.

## 2. The one operator

**Bloch form.** On a Bloch vector `f`, the read about unit axis `n` with width `e` in `(0, 1)`:

`R_n(e) = e I + (1 - e) n n^T`.

It keeps the `n` component and multiplies the perpendicular part by `e`. It is `held_reads::read_matrix(n, e)` and
`Read.lean`'s `read n e`.

**Kraus form (the shared code path).** For a Hermitian generator `A` with `A^2` a projector,

`K0 = I - (1 - sqrt((1 + e)/2)) A^2`, `K1 = sqrt((1 - e)/2) A`.

With `A = n . sigma` (`A^2 = I`) this is `{sqrt((1+e)/2) I, sqrt((1-e)/2) n . sigma}`, whose Bloch image is `R_n(e)`
(it is `moving_read.rs`'s `Channel::Global`, weights `(1 + e)/2` and `(1 - e)/2`).

**Dilation.** `U = exp(-i theta A x sigma_x)` on the system and a fresh bath in `|0>`, the bath traced, with
`cos 2 theta = e`, gives the same `K0`, `K1` (`ANTIPARTICLE_FRAME1_RUN.md`; `dilated_read.rs`; `read_mixture`).

**The class.** `C = { R_n(e) : n a unit axis, 0 < e < 1 }`, written on any carrier through `A`. Its T-even part
`C_T` has `A` real symmetric in the basis where the carrier's travel is real (`n_y = 0`).

**Algebra facts, checked off the grid before drafting** (scratch `algebra_checks.mjs`):
- **A1 (C5; `read_read`).** `R_n(a) R_n(b) = R_n(ab)` (to `2.2e-16`): reads on one axis compose within the class,
  and a schedule of widths on one axis is one member per read event. Two reads on different axes do not compose into
  a member (their product is not symmetric; smallest asymmetry over 100 random pairs `1.4e-4`).
- **A2 (C4; `read_moved`).** `R_z(phi) R_n(e) R_z(-phi) = R_{R_z(phi) n}(e)` (to `2.2e-16`). On a carrier whose every
  turn is about `z`, the result depends on the axis only through its polar angle `chi`.
- **A3 (C2; `read_mixture`).** The dilation's reduced map is `R_n(cos 2 theta)` on the whole ball, `y` included (to
  `2.2e-16`).
- **A4 (C2).** `Theta U^-1 Theta^-1 = U` with `Theta = K` holds exactly (`0`) when `n_y = 0`, and fails when
  `n_y ≠ 0` (smallest `0.030` at `n_y = 0.3` before normalising). **A T-odd generator is still a member of `C` as a
  reduced map**: its channel is `R_{n'}(e)` with `n' = (s2, t, -c2)/norm`, to `2.2e-16`. It is outside `C_T`, not
  outside `C`.
- **A5 (C9).** `diag(e, e, e_k)` with `e_k < 1` (a damping of the kept axis) is a channel and not a member: at a mode
  that does not turn it sends `f = n` to `e_k n` (`read_fixes_iff` says a member fixes `n`).
- **A6.** The pump `f -> f + a (n - f)` is affine (it sends `0` to `a n`), so it is not a member.

## 3. Each floor's read, in code

| floor | code | carrier | axis `n` | width `e` | place schedule | member? |
|---|---|---|---|---|---|---|
| 1. thirds and charge between reads | `held_reads::read_matrix`, `read_vec` (inline in `Held::beat`), `held_charge::p_one_mode`, `p_comb_one`; WC's `c0_words.wat` | flavour vector, 4,096 or 32,768 modes, every turn about `z` | `chi_axis() = (sin 60°, 0, cos 60°)`: `chi = 60°`, `phi = 0` | `exp(-h)`: `h = 0.02` (`HREAD`, rent); `h_t = 2/T (1.5 - t/T)` (shares); a comb place weight `w` gives `exp(-w h)` | once per beat after `p` of 15 sub-steps (`p` real in `[0, 15]`); combs of `m` places; WC masks `{0}`, `{0, 5, 10}` | **yes**, `C_T` |
| 2. the sixteen's read moments | `frame_sixteen.rs` `trace` (a closure in the example), `frame_words.rs` `trace` (inline) | two-flavour density matrix `(A, B, X)` in the `(p, perp)` basis | `n = (x: s2, z: -c2)` with `p = 0.5`: `n = x` | `exp(-kappa w)`, `kappa = 0.0358`; `w` the sum of three frames' `h` starting `b` frames ahead (sixteen), or the mean of `h[k + j]` over the word's set bits (words) | once per frame, after `j` of 3 sub-steps (`j = 0..3`, `b = 0, 1`) | **yes**, `C_T`, on `y = 0` |
| 3. matter over antimatter | `two_sector::sector_walk` `readop`; `dilated_read.rs` `read_unitary` | as floor 2 | `n = (x: s2, z: -c2)`, `s2 = 2 sqrt(p(1-p))`, `c2 = 2p - 1` | `exp(-kappa h_k)` per frame | once per frame, after the travel (lepton, ER) or before it (antilepton, RE) | **yes**, `C_T`, on `y = 0` |
| 4. three families | `moving_read::Block::read`, `Channel::A`; `two_p(h) = 1 - exp(-h)` | spin `x` position, blocks `2 x 2L` | spin axis `(1,1,1)/sqrt 3` | on the plane `e = 2 exp(-h) - 1`, `h = 2/512`; off it `1`; plane-to-off coherence `x sqrt(exp(-h)) = sqrt((1+e)/2)` | once per beat at place `j` on the plane `x1+x2+x3 = c + (d/3) S(n) mod L` | **yes**, through `A = P_on (n . sigma)` (`A^2 = P_on`) |
| 5. the momentum the read leaves alone | as floor 1 (`nodes_read1.rs`; WC CORNERS state 0, AXIS32) | flavour vector at the 36 nodes of beat P, and the corners | `chi_axis()` | `exp(-h)`, `h = 2/512`, `delta = 3/512` | once per beat | **yes**, `C_T` |

**The algebra behind each row.**
- **Floor 1.** `read_vec` computes `f -> n (f.n) + e (f - n (f.n))`, which is `R_n(e) f` term by term. `read_matrix`
  is `R_n(e)`. `persists` and `predict_persists` carry the same map inline, on the spinor's Bloch vector.
- **Floors 2 and 3.** With Bloch coordinates `u = (X, 0, (A - B)/2)`, `readop` is `u -> u - (1 - e)(m . u) m` with
  `m = (x: c2, z: s2)`, unit since `s2^2 + c2^2 = 1`, and leaves `A + B` alone. On `y = 0` that is `R_n(e)` with
  `n = (x: s2, z: -c2)` (scratch C1, 200 random cases, worst `1.1e-16`; the trace is kept). **In three dimensions
  `readop` is a different map**: it damps the one axis `m` and keeps `y`, which as a qubit map is
  `diag(e, 1, 1)` in the `(m, y, n)` frame and is not completely positive. The identity with `R_n(e)` holds because
  the travel (`evolve`) is real, so `y` stays `0`; the dilation (`dilated_read.rs`) is the completely positive form,
  and it damps `y` as `R_n(e)` does. At `p = 0.5`, `n = x`.
- **Floor 4.** Channel (a)'s Kraus operators `{P_off + sqrt(1 - 2p) P_on, sqrt(2p) P_on s_n}` are `K0`, `K1` of the
  Kraus form with `A = P_on s_n` and `sqrt((1+e)/2) = sqrt(1 - 2p) = sqrt(exp(-h))`, so `e = 2 exp(-h) - 1`. On the
  plane the spin map is `R_n(2 exp(-h) - 1)` (scratch C3: `5.6e-17`; against `R_n(exp(-h))` it differs by
  `6.2e-2` at `h = 0.17`). **So A1's sentence "the record's read applied on the set" holds with width
  `2 exp(-h) - 1`, about twice the record's `1 - exp(-h)` at first order; `Channel::Global` is the record's width.**
  The rank and the directions (`KEYSTONE1_READ.md`) do not depend on it (T1, T2); `Gamma_1` does, linearly at first
  order.
- **Floor 5.** `R_n(e) n = n` for every member (`read_axis`), so a mode that does not turn keeps `f = n` with no
  loss. With `origin_no_turn` this makes the origin's zero rate a theorem for the whole class.

**Scope.** Floors 1 and 5 run on a carrier whose turns all commute (all about `z`). On floors 2 and 3 the travel does
not commute with the read; the order is the measured effect (ER against RE), and the place is not a coordinate of
the class. Floor 4 is in scope through T1 and T2 alone: any read diagonal in position on one class of sites leaves the
other two classes untouched. On the bare spinor walk H2 is already refuted by KERNEL-READ-1's B3, and this stake makes
no claim there.

**KERNEL-READ-1, branch B3, the recorded case outside the scope.** On the bare three-axis walk the sub-steps turn
about different axes. A read about `n` placed after the partial walk `W_p` is the read about `W_p^-1 n` placed at
the start (`read_moved`). Every placement there is a member, so H1 holds, and place and axis are one coordinate. B3
measured that the placement changes the result at zeroth order (`T x D` grows like `T`; beat K's placements read
`0.2173, 0.4347, 0.5663, 0.7832`, not thirds). KERNEL-READ-2 carries the axis with the sub-steps (flavour beside the
spinor, a beat symmetric in the axes) and reads `0.333338`, `0.666683`.

## 4. The admissible class on each floor

Each edge below is fixed by a theorem or by section 2's algebra before the run, and is read as a gate:
- **Floors 1 and 5:** `chi ≠ 0`. At `chi = 0` the read commutes with every turn, nothing is damped, `D_k ≡ 0` and the
  share is `0/0` (NODES-READ-1's plant P2: "a read along `z` damps nothing"). The azimuth `phi` is free (A2). Inside
  `chi ≠ 0`, a mode with `J(Phi_k) = 0` lies outside the share theorem's hypothesis; where those modes fall is R2's
  report.
- **Floors 2 and 3:** `0 < p < 1` and `n_y = 0`. At `p = 0` or `1` the read damps the coherence only, which the travel
  never feeds, so read and travel commute and the net is exactly `0` for every `e` (scratch C8: `|ER - RE| = 5.6e-17`
  over one frame). `n_y ≠ 0` breaks `antiparticle_frame`'s hypothesis (A4); it is plant P1.
- **Floor 4:** colour fixes the axis. Of the axes the colour turn `x1 -> x2 -> x3` leaves fixed, only `±(1,1,1)` are
  axes (MOVING-READ-1 G2). The spin axis is swept for rank one, which does not need colour (T1, T2), and the colour
  commutator is read as an edge.

## 5. The instrument and its tiers

**The one shared code path.** After the freeze, one function is written in the referee crate and every floor's read
goes through it: `holon_closure::one_read::kraus(A, e)` with its Bloch image `one_read::bloch(n, e)`, which must
equal `held_reads::read_matrix(n, e)`. Floors 1 and 5 replace `read_vec`'s inline arithmetic by a call; floors 2 and
3 map `(A, B, X)` to `u` and back around `bloch`; floor 4 builds `K0`, `K1` from `kraus` with `A = P_on s_n`. The
inline copies (`read_vec`, `persists`, `predict_persists`, `readop`, the two `trace` closures, `Channel::A`) stay as
they are and are each compared with the shared path in G0.

**Each run's tier, and whether it exists on 2026-12-07.**

| run | tier | exists today |
|---|---|---|
| G1, G7 (floor 1 and the origin), R2, section 8's upkeep and campaign 139 | WC with an axis setter `wc_axis(chi)` (polar angle only, by A2), certified bit for bit with `Held` on the same axis | WC exists and is certified (`WC_RESULTS.md`, outcome (a)); the axis setter does not exist |
| G5 (NODES-READ-1's lines) | a carrier of beat P's 36 nodes | does not exist (WC holds HALF16, CORNERS and AXIS32) |
| G2, G3, G6 (c), G7's `p` edges, R1, section 8's excess | a tier for the two-sector walk: the frame table `(om, sv, h)`, the state `(A, B, X)`, the read schedules of `frame_sixteen.rs` and `frame_words.rs`, the 4-by-4 complex dilated read | does not exist |
| G4, G6 (d), section 8's campaign 131 | the block lane R: block density matrices `(4L)^2` complex at `L = 12` on V-C, channel (a) through `kraus` | its contract is in review; not certified |
| G0, G8, G9, G6 (a), (b), and the plants' landing checks | the referee (pure arithmetic, no carrier) | the referee crates exist; `one_read` is written after the freeze |

Rust is the referee in every part. The gates run on the referee first, then on each tier. A read counts only on its
certified tier (branch NOT-READ).

## 6. Gates (any red: branch FAULT, nothing is read)

- **G0 the shared path.** (i) `bloch(n, e)` equals `read_matrix(n, e)` within `1e-15` absolute on `10^4` random
  `(n, e)` off the grid; (ii) every inline copy of section 5 equals the shared path within `1e-15` on `10^3` random
  states each (for `readop`, states with `y = 0`); (iii) `Channel::A` on a plane site equals
  `kraus(P_on s_n, 2 exp(-h) - 1)` within `1e-15`.
- **G1 floor 1 through the shared path.** RENT-CUT-1: `rho_ss = 0.113704892949` within `1e-12`,
  `|rent/rho_ss - 0.07873| < 5e-6`, half at beat `41`; the thirds `F(5) = 0.333334`, `F(10) = 0.666666`, each within
  `2e-6`; WC against `Held` bit for bit at `chi = 60°` (WCG2's bars). EXACT for the bits.
- **G2 floor 2 through the shared path.** The eight read moments within `0.2 %` of the offsets
  `0, 1/3, 2/3, 1, 1, 4/3, 5/3, 2`; the two sectors at offset 1 differ by `0`, EXACT; FRAME-WORDS-1's
  `A_phys(10|01) = +1.152116e-3` within `1e-4` relative.
- **G3 floor 3 through the shared path.** `|Theta U^-1 Theta^-1 - U| = 0`, EXACT, on all 18 cases; dilated net per
  decay against `sector_walk`'s within `1.6e-8` relative (ten times the recorded `1.6e-9`); FRAME-DERIVE-1's A4 net
  `0.0`, EXACT, with all widths equal (the constant read of `no_change_no_matter`); A5's `-4.390388e-9` and
  `+3.602721e-5` within `1e-6` relative.
- **G4 floor 4 through the shared path.** AS1 at `L = 12`, place 0, `d = +3`: class rates `(Gamma, 0, 0)` on 1296 of
  1296 modes; `Gamma_1 = 1.194707e-1` within `5e-8` absolute; the other two classes at most `3.543e-13`.
- **G5 floor 5 through the shared path.** NODES-READ-1's N1 to N5 at their staked bars (1 node with `G = 0`; smallest
  other `3.5` at 6 nodes; `Gamma = 0` at the origin; N4 ratios in `[15, 17]`; spread below `2.1e-3`); WC CORNERS
  states 0 and 1: rent below `1e-15`, `|rho_ss - 1| < 1e-14`.
- **G6 the spine, checked once** (theorems; a red row is an instrument fault, not a result). Rows (a), (b) and (d)
  involve no read, so their value is the same at every grid point and each is checked once: (a) the corner orbit
  shares from `cum` in exact `Q(sqrt 2)` arithmetic, `1/3` and `2/3` at the seven turning corners, EXACT; (b) the
  `Forced` table and `forced_charge` from the carried word map, EXACT, and the group squared charge `R_A = 16/3`
  from (a)'s shares, EXACT; (c) the CPT identity at every `C_T` grid point of floor 3, `0`, EXACT; (d) the two
  untouched classes of floor 4 (T1, T2) at the record's read, at most `3.543e-13`; (e) floor 1's share theorem
  (HELD-CHARGE-1 Part A, COR-1) at the banked views, `chi = 60°` and the diagonal, `s = 1`: `F_k(p) = cum_k(p)/Phi_k`
  at the 108 held modes and 13 places to G-THM's derived `bar = 10 rem`. Floor 1's share theorem across the class is
  HELD-CHARGE-1 Part A and COR-1, banked; G6 (e) reproduces it and earns nothing. Thirds across the grid are read per
  orbit (`F_O(p) = sum_j cum_{sigma^j k}(p) / (3 Phi_k)` for each shareable orbit), never through the lattice mean
  `F(p)`, whose denominator `sum Phi J(Phi)` cancels near `chi = 90°` (reviewer's probe: `sum D / sum |D|` from
  `-0.999` at `14°` to `-0.026` at `89.5°`).
- **G7 the edges.** `chi = 0`: `|D_k(15)| < 1e-12` and rent below `1e-15` at every mode; `p = 0` and `p = 1`: net per
  decay `0`, EXACT; the origin at every `(chi, h)`: rent below `1e-15`, `|rho_ss - 1| < 1e-14` (`origin_no_turn`
  with `read_axis`).
- **G8 covariance.** Every floor-1 read-out at `(chi, phi = 1 rad)` equals the one at `(chi, 0)` within `1e-13`
  relative (A2, `read_moved`).
- **G9 the node law.** At the 35 turning nodes, the slowest `|f|^2` rate per beat over `h`, read from the walk,
  equals `-2 ln |lambda_max(R_z(delta G_k) R_n(e^-h))| / h` within `1e-12` relative, at every `chi` and node-law `h`,
  with `G_k` the banked node values: on NODES-READ-1's carrier the modes do not couple, and each node's vector evolves
  under that one 3x3 map. N4's ratio `Gamma(0.1)/Gamma(0.05)` equals the same 3x3 eigenvalue's ratio at those
  momenta within `1e-12` relative, at every `chi`. The first-order form `min(2 sin^2 chi, 2 - sin^2 chi)` is reported
  beside it (at `chi = 60°` it is `1.25`, NODES-READ-1's half-lives `141.8` to `142.0`). The two first-order rates
  cross at `sin^2 chi = 2/3` (`54.74°`); the nearest grid angle, `60°`, is `5.26°` from it.

## 7. The class sweep (H2)

**The grid, fixed here.**
- Floors 1 and 5: `chi` in `{15°, 30°, 45°, 60°, 75°, 90°}`. Rent widths `h` in `{0.005, 0.01, 0.02, 0.04, 0.08}` at
  `delta = 0.02`, `a = 0.01` (HALF16 place 0; CORNERS masks `{0}` and `{0, 5, 10}`). Share width scale `s` in
  `{1/2, 1, 2}` on `h_t = s 2/T (1.5 - t/T)`. Node law: `delta = 1.5 h`, `h` in `{1/512, 2/512, 4/512}`.
- Floors 2 and 3: `p` in `{0.05, 0.15, 0.3, 0.5, 0.7, 0.85}`. Floor 2: `kappa` in `{0.00895, 0.0358, 0.1432}` on
  FRAME-SIXTEEN-1's ladder `(32, 64, 128)` and its `K`. Floor 3: `kappa` in `{0.5, 1, 3}` at `K` in `{10, 30, 100}`
  on the frame ladder 16 to 512.
- Floor 4: V-C, `L = 12`, place 0, `d = +3`; spin axis in `{(1,1,1)/sqrt 3, e_3, (1,1,0)/sqrt 2, (1,2,2)/3}`;
  `h` in `{1/512, 2/512, 4/512, 16/512}`.

**Each forced result: theorem (gate) or measured.**

| forced result | on the whole admissible class | where |
|---|---|---|
| thirds of the closed group (Step 3) | theorem: no read in `gturn` | G6 (a) |
| the share between reads, `cum/Phi` (Step 9) | theorem on paper (HELD-CHARGE-1 Part A, COR-1), banked, for every `chi ≠ 0` and every place-free width schedule with `J(Phi) ≠ 0` | G6 (e); **R2 reports where `J = 0`** |
| the forced sixteen and its charges (`Forced`) | theorem: words | G6 (b) |
| the walk's excesses at the eight read moments equal the offsets | **measured** | **R1** |
| the CPT order (`antiparticle_frame`, `read_order`) | theorem on `C_T`; fails off it (A4) | G6 (c), plant P1 |
| rank one on three copies | theorem on paper (MOVING-READ-1 T1, T2) for every read diagonal in position on one class of sites | G6 (d) |
| zero rate at the origin (`origin_no_turn`, `read_axis`) | theorem | G7 |
| the node law, and `|q|^4` near the origin | theorem (3x3 eigenvalue) | G9 |

**The staked reads.**
- **R1 the read moments across the class.** At every floor-2 grid point, the walk's excess over the unit at each of
  the eight read moments equals its offset within `0.2 %`, and the unit `X = A((0,0)|(0,3))` is nonzero
  (`|X| > 1e-12`). The bar is FRAME-SIXTEEN-1's, chosen there at `kappa = 0.0358`. Off the grid it does not move with
  `kappa`: at `K = 17` the worst departure reads `0.105 %`, `0.105 %`, `0.108 %` and `0.107 %` at
  `(p, kappa) = (0.4, 0.13), (0.1, 0.13), (0.8, 0.013), (0.4, 0.05)` (`r1_bar_probe.mjs`, `plant_landings.mjs`), so
  the remainder is the frame ladder's, not second order in `kappa w`; at the record's `K` it read `0.020 %`.
- **R2 shareability across the class** (a reported count, the edge of the hypothesis). At every `(chi, s)`, the
  held modes are classed shareable or not by HELD-CHARGE-1's rule (`rem(D_k(15)) < |D_k(15)|/100`). The count that are
  not shareable, and their orbits, are reported, and the thirds are read per orbit only. A mode that is not shareable
  with `|D_k(15)|` below `1 %` of the grid point's mean `|D|` lies outside the share theorem's hypothesis
  `J(Phi_k) ≠ 0` (off the grid `J` changes sign in `Phi`: one zero near `Phi = 1.3` to `1.6` below `chi = 46°`, zeros
  about `1.05` apart above it; reviewer's `j_scan.mjs`); it breaks no forced result and does not fire CLASS-BROKEN, and
  the count is reported as the class's shareability edge. CLASS-BROKEN fires on R2 only if (i) a mode classed
  shareable fails G6 (e)'s identity `F_k(p) = cum_k(p)/Phi_k` at `10 rem`, or (ii) a mode is not shareable with
  `|D_k(15)|` at or above `1 %` of the mean `|D|` (a ladder that does not converge, which the theorem's step 3 excludes).

## 8. The read-outs of H3 (reported; no outcome staked)

- **The upkeep** `rent/rho_ss` at every `(chi, h)` on HALF16 place 0, and on CORNERS under `{0}` and `{0, 5, 10}`.
  Beside it, at `chi = 60°`, `h = 0.02`: `a` in `{0.005, 0.02}` at `delta = 0.02`, and `delta` in `{0.01, 0.04}` at
  `a = 0.01`.
- **The excess per decay** (floor 3) at every `(p, kappa, K)`, Richardson over the frame ladder; and floor 2's unit
  `X` at every `(p, kappa)`.
- **Campaign 139, the cost of a closed set:** `C_p`, `C_n`, `C_16`, `R1 = C_16/C_p` and `N1 = C_n/C_p` under the shared
  read `{0, 5, 10}` on CORNERS (WORD-COST-1's U1 at the record's point: `4.6192` and `1`), at every `(chi, h)`. The
  group squared charge `R_A` involves no read and is checked once (G6 (b)).
- **Campaign 131, the rates on three copies when the read drifts:** class rates `(Gamma_1, Gamma_2, Gamma_3)` at
  `L = 12` under (i) a width ramp `h_t = h (1 + eta t/T_b)`, `eta` in `{0.1, 0.5}`; (ii) a spin axis turned off the
  diagonal by `epsilon t` per beat, `epsilon` in `{1e-3, 1e-2}`; (iii) the plane's speed `d` in `{0, +2}`. Hand
  reading, before the run: T1 and T2 need only that the Kraus operators are diagonal in position and lie on one class
  of sites, so (i) and (ii) leave `Gamma_2 = Gamma_3 = 0`; only (iii), a drift of the read's place, can move them.

## 9. Plants

plants: a plant on a gate must turn that gate red; a plant on a staked read must make its plant run's branch
CLASS-BROKEN. A plant **fails** if its gate stays green or its plant run does not read CLASS-BROKEN, and then the
real run is FAULT. Each landing value is from the record or computed off the grid before the freeze.

| plant | target | the failing outcome it must produce | nonzero in |
|---|---|---|---|
| P1 a T-odd generator, `t = 0.3` on `sigma_y` (`dilated_read.rs`'s plant) | G6 (c), G3 | the identity reads `0.10` to `0.41` instead of `0` | every frame of both sectors; the net moves only at `p ≠ 0.5` |
| P2 the kept axis damped, `diag(e, e, 0.97)` | G7, G1 | the origin pays `0.0305` per read instead of below `1e-15` | WC CORNERS states 0 and 1, and every HALF16 mode |
| P3 the pump substituted for the read (`f -> f + a (n - f)`) | G0 (i) | `bloch(n, e) 0 = 0` and the plant gives `a n`: off by `a = 0.01` | every state |
| P4 floor 4's plane read at the record's width (`Channel::Global` weights on the plane) | G4 | `Gamma_1` near half of `1.194707e-1` at first order, off by about `6e-2` | the read's class, all 1296 modes |
| P5 floor 1's axis at `chi = 61°` in the gate path | G1 | `rho_ss` off `0.113704892949` by far more than `1e-12` | every HALF16 mode |
| P6 the read placed one sub-step late (WORD-COST-2's plant (i)) | G1 | `F(5) = 0.3994`, not `0.333334` | every mode |
| P7 the two-sector width doubled in the shared path (`kappa -> 2 kappa`) | G2 | `A_phys(10|01)` off `+1.152116e-3` by more than `1e-4` relative | both sectors, every frame |
| P8 at `p = 1` the read damps the population, not the coherence | G7 | the edge's net per decay reads `-3.388e-5` (off the grid: `K = 17`, `kappa = 0.7`, 64 frames per Hubble time; clean `0`) instead of `0` | both sectors, every frame |
| P9 a width that depends on the place (HELD-CHARGE-1's `WidthByPlace`, `h (1 + 0.1 p/15)`) | G6 (e); R2, landing in CLASS-BROKEN | every held mode not shareable (the record: 175 of 175 in both views, `plants_32b.txt` (xix)), with `|D_k(15)|` growing like `T` from the zeroth-order width difference of `10 %` at place 15, so R2 (ii) fires | every held mode |
| P10 the floor-2 width ramped by read moment (`kappa (1 + 0.2 j/3)`) | R1, landing in CLASS-BROKEN | excesses off the offsets by up to `98.9 %` (off the grid, `K = 17`, `p = 0.4`, `kappa = 0.05`: offset 1 at `b = 1` reads `0.0114`; clean worst `0.107 %`) | both sectors, every frame |

## 10. Branches (exactly one fires; first that applies)

- **NOT-READ.** A tier needed by R1, R2, G9 or section 8 is not certified bit for bit (section 5). The reads are not
  made; the referee's numbers are reported as uncounted.
- **SPLIT** (checked before FAULT). G0 (i) and (iii) green, G0 (ii) red for exactly one floor's inline copy, and that
  floor's headline (G1 to G5) green through its inline code. That floor's read is named as a different object, with
  the operator it uses (campaign 75's deliverable: "or the two named as different objects").
- **FAULT.** Any of G0 to G9 red, or any plant failing as section 9 defines. Nothing is read.
- **CLASS-BROKEN.** All gates green, and R1 fails at a grid point, or R2 (i) or (ii) fires. The report names the
  floor, the read and the grid point, and the forced result that fails there.
- **ONE.** All gates green, R1 holds at every grid point, and R2 (i) and (ii) do not fire. Every floor's read is one
  operation through one function, every forced result holds across the admissible class, R2's count marks where the
  share theorem's hypothesis ends, and the members differ only in the sizes of section 8.

## 11. Prediction

**NOT-READ until the tiers of section 5 are certified, then ONE.** The gates hold by the algebra of sections 2 and 3,
with floor 4's plane width recorded as `2 exp(-h) - 1`. R1 holds: the excess is first order in the read's shift for
any fixed member, so it is linear in the offset at every `(p, kappa)`, and off the grid the departure stays near
`0.1 %` for `kappa` from `0.013` to `0.13`. R2 reports a nonzero count of modes at `J = 0` at the larger `chi` (the
reviewer's probe finds 48 to 96 of 4,096 modes below `1 %` of the mean `|D|` at `79°` to `88°`), and neither (i) nor
(ii) fires. The sizes of section 8 move with `chi`, `e`, `delta`, `a` and `K`; campaign 117 owes the values the first
frame gives, all five.

## 12. What the record cannot supply here

- WC's axis setter, a carrier of the 36 nodes, the two-sector tier and the block lane R (section 5).
- A Lean statement of the flavour carrier's share theorem (HELD-CHARGE-1 Part A is on paper, verified by G-THM).
- Which `(chi, e)`, `delta`, `a`, `K` the first frame gives: campaign 117.

## 13. What the review changed

- M1: SPLIT is reachable: G0 (ii) red for one inline copy while G0 (i), (iii) and that floor's headline through its
  inline code are green, checked before FAULT.
- M2: the node law and the `|q|^4` ratio are gate G9, computed exactly from the 3x3 beat map at each node's banked
  `G`, at `1e-12` relative; the first-order form is reported beside it.
- M3: R2 is a reported count of modes outside the share theorem's hypothesis, read per orbit, with CLASS-BROKEN only
  on (i) or (ii); thirds across the grid are read per orbit, never through the lattice mean.
- M4: plants P9 (on R2 and G6 (e)) and P10 (on R1), each landing in CLASS-BROKEN, with landing values.
- M5: branch NOT-READ, first in order, and each run's tier with whether it exists today.
- S1: the scope sentence restated (floors 2 and 3 do not commute; floor 4 through T1 and T2; the bare walk outside).
- S2: H3 restated with its five prices.
- S3: the distance to the crossing is `5.26°`.
- S4: rows involving no read checked once; G6 (e) banked; P8's landing value; R1's bar stated as chosen, with its
  off-grid behaviour in `kappa`.
- The meaning of "one read" is stated at the top; rank one is cited to T1 and T2, not `J_sq`; `Read.lean` is cited
  where a gate restates one of its theorems.

misfits: M-SPINE-UNREAD (contacted and met: section 0 names every spine theorem for the subject, states that none of
the tower theorems mentions the read, makes each a gate, reads the closed group and never the lone member, and reads
the hypothesis `Phi k ≠ 0` as the edge G7), M-PLANT-OBS (each plant's landing value is from the record or computed
off the grid on a port of the carrier of record), M-PLANT-SECTOR (each plant's nonzero states named in its row),
M-VOLUME-SCALE (contacted: the carriers are lattices of 2, 16 and 32 per axis and V-C at `L = 12`; the modes do not
couple on floors 1 and 5, and floor 4 reads ratios at fixed `L`, T5), M-DEVICE-CLASS (contacted: WC's lane is held to
the kernel's bits, WCG7; the two-sector tier and the block lane R owe the same).

witness: orbitShare_five (Step 3: the group's third; read-free, G6 (a))
witness: orbitShare_ten (Step 3: the group's two thirds; G6 (a))
witness: no_single_third (Step 9: the lone member; the stake reads the group)
witness: frame_read_backward (Step 4: every invertible read)
witness: one_frame_apart (Step 5: the two sectors)
witness: no_change_no_matter (Step 5: G3's A4 constructs its constant read)
witness: step6_sixteen (Step 6)
witness: cut_same_walk (Step 12)
witness: offset_conjugate (Step 12)
witness: corner_phase (Forced)
witness: Phi_corner (Forced)
witness: origin_no_turn (Forced: with `read_axis`, G7)
witness: corner_thirds (Forced: G6 (a))
witness: corner_alone (Forced)
witness: forced_iff (Forced: G6 (b))
witness: reading_forced (Forced: G6 (b))
witness: squared_charge (Forced: G6 (b)'s `R_A`)
witness: J_even (Locks)
witness: J_zero_sum (Locks)
witness: J_sq (Locks: the matrix only; rank one for every member is MOVING-READ-1 T1 and T2, G6 (d))
witness: antiparticle_frame (Locks: its hypothesis `theta U^-1 = U` is constructed by `n_y = 0`, G6 (c))
witness: read_axis (Read: G7, A5)
witness: read_fixes_iff (Read: G7, A5)
witness: read_read (Read: A1)
witness: read_order (Read: G3, G6 (c))
witness: read_mixture (Read: A3, the dilation in G0 (iii))
witness: read_moved (Read: A2, G8, and KERNEL-READ-1's B3)
