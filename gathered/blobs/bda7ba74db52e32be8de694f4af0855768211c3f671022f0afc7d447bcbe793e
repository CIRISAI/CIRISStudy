# PLACE-MOVE-1: the frame at which a hop off three moves the read's place one class

Draft 2026-12-14 (c2ec25a4), revised after one adversarial review (`place_move1_prefreeze/REVIEW.md`: FIX THEN FREEZE;
2 blockers, 2 majors, 5 should-fix, 3 notes), every item answered and applied in one pass
(`place_move1_prefreeze/REVIEW_RESPONSE.md`). FROZEN 2026-12-14 at a2b2fa82 on the lead's standing word: the
revision d160bcf2 with the moves each view reads named (`PlaceMove.lean`, #452). No code for this stake exists. Campaigns 117 (the
ripples' size: `c = 0` and the epoch) and 131 (the light families). Records will be `conformance/unify/place_move1_run/`.
`BREAK_RANK_ONE3_STAKE.md` (frozen `d90bde34`) with amendments 1 and 2, its results, and `ONE_READ1_STAKE.md` section 8
with lane R's results are used by reference where named.

## 0. The spine and the record, read first

- `CIRISHolon.Locks.rate_rank_one`, `Locks.rate_class_vector`: on the three copies one read's rates are rank one, the
  whole rate on the class vector of the class the read sits on.
- `CIRISHolon.ThirdShare.class_weight_third`, `copy_holds_third`: the class vector of length one has weight `1/3` on each
  copy; each copy holds `Γ / 3`.
- `CIRISHolon.ForcedThree.step_three_keeps_class`, `tripled_is_driven`, `front_plane_one_class`: a hop of three cells
  keeps a site's class; the keystone's walk `U(3k)` is the walk driven at three; the front's plane stays in one class.
- `CIRISHolon.OneClass.one_class_read`: a read on one class of sites leaves the other classes alone.
- `CIRISHolon.SixCopies.class_is_two_sectors`, `two_sectors_opposite_parity`, `whole_step_keeps_sector`: the six sectors
  are three classes by two parities; a class is the two sectors `s` and `s + 3`.
- `CIRISHolon.PlaceMove.class_vectors_orthogonal`, `moved_read_takes_nothing`: the three class vectors are orthogonal
  (Hermitian), and a read on class `m` takes nothing from class `l ≠ m` (`(Locks.rate Γ m).mulVec v_l = 0`).
  `real_class_axes`: colour's axis and `sqrt (2/3) (1, -1/2, -1/2)` are unit and orthogonal real axes; the class vectors
  of classes 1 and 2 are complex conjugates sharing one real plane. `place_move_share`, `place_move_is_c_zero`: a move of
  the read's place off class 0 is a change of real axis with `c = 0`, RipplesJoin's size at `c = 0`. `drift_excluded`: a
  drifting axis is held to `d >= arccos ((B / 5.7e-5)^(1/4))` by the first frame's record.
- `CIRISHolon.RipplesJoin.join_size`, `old_share_variance`: a change of the read with `c = (n . n')^2` writes a record of
  size `(1 - c) ...`, and an older record keeps the share `c`; `c = 0` is the change the measured ripples' size picks out
  (`RIPPLES_JOIN_NOTE.md`).
- The theorems above carry whole hops. The run constructs the case off them: one direction of the walk at the setting
  `3 (1 + eps)` (BREAK-RANK-ONE-3's T(eps)). What no theorem fixes and this stake reads: the frame at which the weight of
  the read's class passes to another class, and the old class's share there.

**What has been seen:** section 7.

## 1. The question

On the walk at the setting three with one direction turned the fraction `eps` further, a thing that starts on the class
the read sits on: at which frame does its weight pass to another class, and what share of the old class does it keep at
that frame? At the hand's size and at half and twice it.

## 2. Definitions

- **The carrier.** BREAK-RANK-ONE-3's T(eps) on lane R's floor-4 path: V-C (`U(3k)`), `L = 12`, every sub-step along
  direction 1 at its size times `1 + eps`; the read is BREAK-RANK-ONE-3's, on AS1's schedule (`sigma_b = 27 b mod L`):
  channel (a), spin axis `(1, 1, 1) / sqrt 3`, place `0`, `c = 0`, the plane still (`d = 0`), width `h = 2/512` (the
  record's width, which ONE-READ-1 section 8 row (iii) also takes), one read a beat, read first and then the walk. The plane
  is V-C's at every `eps` (BREAK-RANK-ONE-3 section 2). Row (iii) itself was read through lane R's session path, which
  gives other class-0 rates (`0.1143` to `0.1162`) than AS1's schedule (`1.194707e-1`); this stake's instrument is
  BREAK-RANK-ONE-3's.
- **The hand's size.** `X_0 = 0.0213699295`, HAND-5's electron axis mean at `λ = 1` (`HAND5_AMEND3.md`), stated as the
  regime of this read. The record does not derive the turn's size as `X_0`; that is campaigns 44 and 133.
- **The strengths of the turn.** `eps ∈ {X_0 / 2, X_0, 2 X_0}`.
- **Modes.** The 1,296 modes of the `L = 12` grid off V-C's cone (AS1's). On this box the turn along direction 1 leaves
  the 864 modes with `n_2 + n_3` odd unsplit and splits the other 432 by `|D| = 2 π eps` (378) or `6 π eps` (54) a beat
  (BREAK-RANK-ONE-3 amendment 2). The view is read on the 432 split modes; the 864 are the still control.
- **Sectors and classes.** BREAK-RANK-ONE-3's `B_s`, `s = 0 .. 5`, at each mode from T(eps)'s own copies; the read touches
  `B_0`. The class `l ∈ {0, 1, 2}` is the pair `{B_l, B_{l+3}}` (`class_is_two_sectors`); its weight
  `w_l (t) = |<B_l | ψ (t)>|^2 + |<B_{l+3} | ψ (t)>|^2` after `t` beats.
- **The moves, and each one's `c` on the record's object.** A move `0 -> 1` or `0 -> 2` (off colour's class) is a change
  of real axis with `c = 0` (`real_class_axes`, `place_move_is_c_zero`): RipplesJoin's real `c`. A move `1 -> 2` has
  `c = 0` on the Hermitian overlap and on the rate (`class_vectors_orthogonal`, `moved_read_takes_nothing`), not as a real
  axis: classes 1 and 2 share one real plane. A move `2 -> 0` is a move onto colour's class, real `c = 0` as `0 -> 2`
  read backward.
- **The start.** `ψ (0) = B_0`, the read's sector vector. Unread, `w_0` is the same from `B_0` and from AS1's class vector
  `(B_0 + B_3) / sqrt 2` (below); with the read the two differ by about `1e-5` in `c`.
- **Which move is read.** The deciding view starts on class 0, so it reads the move `0 -> 1` (where `D > 0`) or
  `0 -> 2` (where `D < 0`), both off colour's class, real `c = 0` on the record's object; the count of each is reported.
  Beside it, deciding nothing, the same view from `B_1` (the move `1 -> 2` at `D > 0`, `1 -> 0` at `D < 0`) and from `B_2`
  (`2 -> 0` at `D > 0`, `2 -> 1` at `D < 0`), each labelled with its move and its `c` as above. Unread the Fejér form is the
  same from every start; the read touches sector 0 only.
- **The view, mode by mode.** `t_m`: the first beat `t >= 1` at which `w_0` is lower than at the beat before and not higher than at
  the beat after (`w_0 (t) < w_0 (t - 1)`, `w_0 (t) <= w_0 (t + 1)`), with `w_0 (t) < 1/2`; the frame `n_m = 3 t_m`; the old class's share `c_m = w_0 (t_m)`; the
  class `l'_m` of largest weight at `t_m`. A split mode with no such beat to `T = 64` beats has not moved.
- **On paper, before any run.** Unread, with the six levels in a straight line `E_j = E_0 + j D`, the start `B_0` puts
  `F (D t - 2 π s / 6)` on sector `s`, `F (x) = sin^2 (3 x) / (36 sin^2 (x / 2))` (the Fejér kernel of order 6), so
  `w_0 = F (D t) + F (D t - π) = sin^2 (3 D t) / (9 sin^2 (D t))`, zero exactly at `|D| t = π / 3`, where sector `1` (or `5`) holds the whole weight: one
  class move with `c = 0` exactly. At `|D| = 2 π eps` that is `t* = 1 / (6 eps)` beats, `n* = 1 / (2 eps)` frames: at
  `X_0`, `t* = 7.799` beats, `n* = 23.40` frames; at `X_0 / 2`, `46.80`; at `2 X_0`, `11.70`. On the 54 modes at
  `6 π eps`, read at whole beats, the view gives `t_m = 5, 3, 1` (`n = 15, 9, 3` frames) with `c = 2.25e-3, 2.75e-2,
  9.39e-2` at `X_0 / 2, X_0, 2 X_0`; at `2 X_0` the phase steps `0.81` a beat and the minimum is the first beat. A whole beat does not land on `t*`; the share at the nearest beat is the Fejér form's value
  there: `w_0 = 9.39e-4` at the nearest beat at each of the three strengths (`t = 16, 8, 4`), since `|D| t` lands on the
  same `1.0742` there: on the 378 modes `t_m = 16, 8, 4`, `n = 48, 24, 12`. The read at `h = 2/512` takes
  `1.19e-1 h = 4.7e-4` of sector `0` a beat; in the six-level form it leaves `t_m` unchanged and moves `c_m` by `1e-5` to
  `2e-5` (the review's check at `eps = 0.011, 0.03, 0.05`).
- **The law.** `ν`: the least-squares slope of `ln n` against `ln eps` over the three strengths, from the medians of
  `n_m` over the 378 modes at `2 π eps`. On paper `ν = -1` exactly, with no spread: every `|D| t` lands on `1.0742` at
  `t = 16, 8, 4`. At beat resolution the line reads the instrument and the read's correction, not the law.
- **The bar.** Rounding on a weight, `z_W = n u T = 48 x 2^-52 x 64 = 6.8e-13`.

## 3. Instrument, gates and checks

**Kernel tier.** Lane R's BREAK-RANK-ONE-3 kernel (`kernel.wasm` `6e83934a`, `kernel/s1x-br3`), bit for bit with its
referee stage `br3ref.rs`, with the class weights `w_l` read at each beat; its device layout as lane R certifies it. Rust
is the referee. The class weights are added to the referee and to the kernel by a contract committed alone before code.

- **G-ZERO, the record's read reproduced.** At `eps = 0`, through the class-weight path, the class rates
  `(1.194707e-1, <= z_R, <= z_R)` on 1,296 of 1,296 modes, `1.194707e-1` within `5e-8` (BREAK-RANK-ONE-3's G-ZERO (i),
  KEYSTONE-1's value; `z_R = 1.07e-14` a beat).
- **G-STILL, a still place keeps its share.** `w_0^ref (t; 0)`, the referee's own series at `eps = 0` on the same mode, is
  the read alone. (i) At `eps = 0` the kernel's `w_0` equals `w_0^ref (t; 0)` within `z_W` at every beat to `T` on every
  mode; (ii) at `eps ∈ {X_0 / 2, X_0, 2 X_0}`, on the 864 unsplit modes, `|w_0 (t; eps) - w_0^ref (t; 0)| <= z_W` at every
  beat (`c = 1`); (iii) at `eps = 1` (a direction-1 sub-step of six half-cells, `step_three_keeps_class`), the same on
  every mode.
- **G-BITS.** At each `eps`, 96 series `w_l (t)` (32 modes drawn by BREAK-RANK-ONE-3's LCG, three classes) equal the
  referee's bit for bit.
- **G-LINE** (departure under `6 n u = 6.4e-14`). At each `eps`, on every split mode, the referee's six eigenphases, built
  from successive differences each wrapped into `(-π, π]` and summed, lie on one line modulo `2 π`, largest departure under
  `6 n u = 6.4e-14` (six phases, each to `n u = 1.07e-14`; BREAK-RANK-ONE-3 saw `2.5e-15` to `2.11e-14`), and
  `|D| / (2 π eps)` is `1` (378 modes) or `3` (54 modes) within `6 n u / (2 π eps)`.

**Plants.** A plant fails when its gate stays green with the plant in; each is nonzero in the sector the plant acts on.

- **P-THREE** (carrier: T at `eps = 1`, a direction-1 sub-step of six half-cells; nonzero in the class weights): a hop at
  a multiple of three moves nothing: G-STILL (iii) at `eps = 1` is green. The plant `eps = 1 + 1e-3`, phases read modulo
  `2 π`: G-STILL (iii) must fail on the split modes from beat 1 (the drop is about `1e-4` there, far above `z_W`; at
  `t = 64` the Fejér form gives `w_0 = 0.63`).
- **P-HAND** (carrier: the class projector; nonzero in `w_0` at `t = 0`): the read's place moved by hand one class, the
  weights read against `{B_1, B_4}` as class 0. G-STILL (i) must fail at `t = 0` by `1 - z_W` on every mode; the
  hand-moved share at `t = 0`, `0` within `z_W`, is printed beside, deciding nothing.
- **P-BITS** (carrier: the kernel's turn; nonzero in every series): `eps` moved by `1e-9` in the kernel alone. G-BITS must
  fail on 96 of 96 series.
- **P-LINE** (carrier: the referee's eigenphases; nonzero in the split): one copy's eigenphase moved by `1e-6`. G-LINE must
  fail on every split mode.

## 4. Outcomes: exactly one per strength `eps`, taken in this order

1. **NOT-READ.** A gate is red or a plant is not caught.
2. **NO-MOVE.** On at most half of the 432 split modes `t_m` exists to `T = 64` beats.
3. **MOVE-AT-n.** On more than half of the split modes `t_m` exists. `n` is the median of `n_m` over the 378 modes at
   `2 π eps`. Reported beside, deciding nothing: the median over the 54 at `6 π eps`, the range of each, the median and largest `c_m`, the class `l'_m` (counts of
   `1` and `2`), and the count of split modes that did not move. `n` is resolved to the beat: three frames.

**The law, its own line, deciding nothing above.** At the three strengths, `ν` with its fit's spread; beside it the
on-paper `-1`. A strength that is not MOVE-AT-n leaves the law unread.

## 5. Printed beside, deciding nothing: what the measured ripples ask of `n`

Under `RipplesJoin`'s law, the measured size with `c = 0` picks the holder `S = 6.383e10` nats (W-SHARP), a horizon of
`1.2840e5` cells of `1.110` Planck lengths, and the change three of the tier's frames before the record is whole
(`RIPPLES_JOIN_NOTE.md` as corrected for units at `7734ab4f`, whose `c = 0` row is unchanged). With `n` frames reaching
`n` cells (`FIRST_RIPPLES_NOTE.md`, the cone), the age taken as the Hubble time, and the turn starting at the first frame,
the change sits at `1.2840e5 / 3 = 4.280e4` frames: the walk moves the place one class at `n_ask = 4.280e4` frames,
`eps_ask = 1 / (2 n_ask) = 1.168e-5` at `|D| = 2 π eps`. With the radiation era's age `1 / (2 H)` in place of the Hubble
time, `n_ask = 2.14e4` and `eps_ask = 2.34e-5`. Both are printed beside the read `n` at `X_0` (on paper `24` at the beat)
as a comparison; neither is a bar. The read's `c_m` is printed beside the note's bound from the first frame's record,
`c <= 5.96e-3`.

## 6. What each outcome states, and what is owed beside it

- **MOVE-AT-n:** the hop off three moves the read's place one class at frame `n`, with the old class's share `c_m` there;
  the law in the hop's size. Its share is set beside the ripples' bound and its epoch beside `n_ask` (section 5).
- **Beside it, on the record:** a move off class 0 is a change of real axis with `c = 0` (`place_move_is_c_zero`); the read
  `c_m` is the old class's weight at the whole beat nearest the move, set beside that and beside the ripples' bound.
- **NO-MOVE:** the hop off three at that size does not move the place within `T`.
- **NOT-READ:** the gate and its number; the read is made again after an amendment committed alone.
- **Owed, as runs of their own:** the hop's size from the walk (44, 133); the light families' masses from the same move
  (131).
- No outcome moves a row of the fair table.

## 7. Seen when this was written

- BREAK-RANK-ONE-3's results and amendment 2 (the split counts and `|D| = 2 π eps`, `6 π eps`; the sector weights after
  512 beats at rung 0); ONE-READ-1 lane R's row (iii), `[0.1143248876, 0.1162401405]`; RipplesJoin's note and table;
  HAND-5's `X_0`.
- The Fejér form and its numbers above, by hand. No class weight of any run at any `eps` here.

The regime of every number read here: V-C at `L = 12`, the turn along direction 1 at `eps ∈ {X_0/2, X_0, 2 X_0}`,
`X_0 = 0.0213699295`; the read channel (a) on the plane at place 0, `c = 0`, `d = 0`, `h = 2/512`, once a beat; the 1,296
modes, 432 split; `T = 64` beats.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-BAR-FROM-THE-READ, M-SPINE-UNREAD, M-BOUND-HYPOTHESIS-UNMET,
M-PARITY-PROTECT

- M-PLANT-OBS, M-PLANT-SECTOR: each gate carries a plant with its failing number, nonzero in the sector it acts on
  (section 3).
- M-CONTROL-CANNOT-FAIL: G-STILL is a control and P-THREE's off-three line makes it fail; P-HAND makes it fail at `t = 0`.
- M-BAR-FROM-THE-READ: `z_W` is rounding; the halves are cell edges; no value of the read exists.
- M-PARITY-PROTECT: the 864 modes with `n_2 + n_3` odd are left unsplit by the turn on this box and read constants; they
  are the still control (G-STILL) and enter no view; the view is read on the 432 split modes only.
- M-SPINE-UNREAD: section 0; the stake reads the frame and the share, which no theorem fixes.
- M-BOUND-HYPOTHESIS-UNMET: the cited theorems need whole hops, which the run leaves on purpose; G-STILL holds the
  instrument to them at `eps = 0` and `eps = 1`.

witness: `CIRISHolon.Locks.rate_rank_one`, `CIRISHolon.Locks.rate_class_vector`, `CIRISHolon.ThirdShare.class_weight_third`,
`CIRISHolon.ForcedThree.step_three_keeps_class`, `CIRISHolon.ForcedThree.tripled_is_driven`,
`CIRISHolon.OneClass.one_class_read`, `CIRISHolon.SixCopies.class_is_two_sectors`, `CIRISHolon.RipplesJoin.join_size`,
`CIRISHolon.PlaceMove.class_vectors_orthogonal`, `CIRISHolon.PlaceMove.moved_read_takes_nothing`,
`CIRISHolon.PlaceMove.real_class_axes`, `CIRISHolon.PlaceMove.place_move_share`, `CIRISHolon.PlaceMove.place_move_is_c_zero`,
`CIRISHolon.PlaceMove.drift_excluded`
