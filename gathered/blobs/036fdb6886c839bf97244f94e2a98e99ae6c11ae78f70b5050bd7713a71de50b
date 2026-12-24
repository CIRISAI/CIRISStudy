/-
CIRISHolon.EndToEnd: the derivations tied into one chain.

THE MODEL. The walk of `StraightLine`: space is cells (counted in half-cells), time is frames,
a frame is five sub-steps on the axes `a b c b a`, and a beat is three frames with the axes
turned one place. A read is `Read.read n e v = e v + (1 - e) (n . v) n`, done at one site.

THE KEYSTONE (`keystone`). The third is one over the order of the axis turn. Step 2 turns the three
axes one place a frame and comes back after three. That one turn of order three gives the third in
four places, each proved here from the file that states it, and the later links cite `keystone`:

  * in time: a frame is a third of a beat (`frame_third_of_beat`), and the three colours, the
    orbit of a wave under the turn, read together after one frame hold a third of the beat
    (`orbitShare_five`); so one frame writes a third and the beat writes the whole
    (`write_rule`, `beat_writes_whole`);
  * in space: the unit vector the turn leaves fixed has every square a third
    (`turn_fixed_unit_third`), and it is the colour axis, up to sign (`turn_fixed_unit_is_colour`);
    so `ReadLeak.leak`'s `1 - 1/3` is one minus the colour axis's square (`leak_is_colour_third`);
  * on the copies: the read on three copies is three times the read about that same axis
    (`copies_read_on_colour_axis`); one copy holds a third of the rate
    (`ThirdShare.copy_holds_third`), and its weight in each class vector is the colour axis's
    square (`copy_weight_is_colour_square`);
  * on the ladder: a frame spans three cells (`ForcedThree.frame_spans_three_cells`), so one scale
    is three of the one below, and the beat's three frames are that same three
    (`beat_three_is_ladder_three`);
  * on the carrier: the beat's whole turn (`Phi_sigma`) and the carrier's mass
    (`CompoundKeep.Kb_turn`) are the same on the turned axes.

The third in time and the third in space are different objects: one is a share of a turn summed
over an orbit, the other a squared component of a fixed vector. What is one is their source, the
order-three turn, and `keystone` states them with the denominator written as that order,
`Fintype.card (Fin 3)`.

THE CHAIN, in order.

  1. ground       `link_ground`: the twelve steps (`straight_line`), the read moves nothing, the
                  sixteen, rank one (`Tower.tower`).
  2. the beat     `frame_third_of_beat`, `write_rule`, `one_frame_writes_a_third`,
                  `beat_writes_whole`, `write_rule_at_corners`.
  3. space        `turn_fixed_unit_third`, `turn_fixed_unit_is_colour`, `colour_third_from_turn`,
                  `leak_is_colour_third`, `kept_is_colour_third`, `copies_read_on_colour_axis`,
                  `copy_weight_is_colour_square`, `keystone`.
  4. the whole    one predicate, `ForceWhole.MakesWhole`: `whole_colours`, `whole_written`,
                  `whole_colour_axis`, `whole_class_vector`, `whole_sixteen_light`.
  5. the ladder   `ladder_ratio`, `tierBeat_eq`, `beat_three_is_ladder_three`, `whole_below`,
                  `whole_first_at`, `own_frames_three`, `ladder_flat` (the beat's ladder: three own
                  frames at every tier); `tilt_write_frame` (the tilt's ladder: with the holder's span,
                  the bit whole at frame 9 at every scale it spans, the same for every tilt tier);
                  `colour_off_z`, `ladder_whole_on_colour`, `tierBeat_is_beatEnd`,
                  `write_thirds_are_step_three`, `frame_nine_and_shift`.
  6. the carrier  `link_carrier`: one cell a frame, never faster than light, and a state the read
                  keeps walks the bare walk. `Phi_eq_G`, `massive_iff_turns`: the carrier's mass
                  (`CompoundKeep.Kb`) is not zero exactly where the beat turns, so every massive
                  carrier writes in thirds (`massive_writes_thirds`), light is the origin
                  (`light_massless`), every other corner is massive (`corners_massive`), and the
                  hop's keep is the colour axis's (`hop_factor_is_keep`); `link_carrier_mass`.
  7. matter       `charge_is_written`, `link_matter`.
  8. couplings    `colour_coupling_third`, `force_coupling`, `light_coupling`, `dark_is_light_inverse`,
                  `link_whole_counts`.
  9. the drive    `link_drive`.
  9b. the write   `link_write_where`: the record kept whole after a change of the read's axis is the
                  record written at that change; records written before it fade
                  (`WriteWhere.record_at_the_change`).
  9c. the place   `link_place_move`: a move of the read's place by one class is a change with
                  `c = 0`; the class vectors are orthogonal, and the size has no term from the
                  older record (`PlaceMove.place_move_is_c_zero`); the read on the copies, `Locks.rate`,
                  commutes with their turn (`OwedPay.rate_commutes`), so its axis is a class vector and every
                  change of the axis has `c = 0` or `c = 1`: no drift (`OwedPay.ripples_angle`).
 11. the seven links of 2026-12-14:
      11a. the carry  `link_gauge_carry`, `light_above`, `counts_at_meeting`: holonomics at every scale and the
                  group broken at `M*` give `8 pi` on `[M*, cell]` with no running (`GaugeCarryPaid.carry_paid`), its
                  `M* <= cell` from the measured `v_u`, `m1` and the cell from one word (`meeting_window`).
      11b. the rule   `link_nu_member`: the neutrino rule's line across the middle axis, the third member at one sign.
      11c. the fill   `link_first_fill`, `fill_ruled`, `expansion_at_cell`: the fill's deficit `1, 2/3, 1/3` is the
                  write rule's (link 2), weight `9.754` under line G's `10`.
      11d. the move   `move_keeps_fill`: a move of the place leaves an occupation held copy by copy as it was.
      11e. the sky    `link_ripples_epoch`: the place's move has `c = 0` (`PlaceMove.real_class_axes`), so the kept size
                  is the last move's write; the measured size puts the last move at `21330 < t < 21480`.
      11f. X_0's share `link_x0_share`: light's share of the electron's whole deficit, `(3/16) X_0`, a move every `128`;
                  the record's hand, the price difference, is `link_hand` (12 iii').
      11g. families   `link_light_families`.
      11h. partners   `link_partner_scale`: the soft terms held at `A = -M` and `sigma = M^2` (ruled 2026-12-14); the
                  split spectrum owed.
      11i. nu rows    `link_nu_rows`, `neutrino_owed`, `weak_read_not_parity`.
      11j. partner    `link_partner_carrier`: a partner is the spin trace of its word's frame on the carrier, with its
                  word's beat at every strength (the mixing angle at link 6's `K_b`), its one-loop pole shift zero, its
                  slope one-signed, and a charge with its time links.
      11k. the wall   `wall_symmetry`: the one `Z_4^R` keeps the proton and forbids the soft terms; of the breakings that
                  lift them, exactly charge `2` keeps dimension four forbidden, and it opens `16^4` and `10 10`.
      11l. rows       `link_third_family`, `link_seesaw`, `link_proton`.
      11m. nu carrier `link_nu_carrier`: every row of the rule is a massive carrier; the nodes' handedness is run.
      11n. CPT        `link_walk_cpt`: the walk's CPT map (time reversal on the spin, the wave number reversed, the
                  bath's phase flip) keeps every frame and the read on every axis, so `antiparticle_frame` holds at
                  every wave number for the colour read; `antiparticle_walk`, `antiparticle_missing` (no map on the spin
                  alone does); `proton_suppression`: the dimension-five operator at `1.017e-13`.
 12. what the combination gives: `order_of_events` (i), `move_keeps_fill` (ii), `hand_two_rows` and
                  `hand_at_last_move` (iii), `pairs_differ` (iv), `two_reads` (v), `counts_at_meeting` (vi),
                  `three_changes`, `excess_is_delay`, `steady_no_excess`, `steady_words_one_read` (viii),
                  `diff_hand_numbers`, `diff_hand_window`, `hand_at_last_move_diff` (iii', the hand as the record
                  defines it: the difference of light's price and the electron's, HAND-6).
 13. the end      `end_to_end_forced` (no argument), `end_to_end_ruled (r : Ruled)` (the ruled
                  principles only), and `end_to_end (r) (m) (e) (o : Owed m e)` (with the measured numbers, the
                  engine reads and the debts).

THE FAIR TABLE (`STEELMAN.md`), one entry a row: what is a theorem here (Lean), what is computed by an instrument or worked
by hand (computed, by hand), and what is owed, in one wording for each debt, the same as the steelman's.

  * one top speed. Lean: `link_ground` (Step1, one cell per frame), `link_carrier`, `link_carrier_mass`,
    `light_massless`, `link_hand`, `diff_hand_numbers`, `link_partner_carrier`. Computed: `0.0205139` on the beat, alike on
    three axes to seven figures; HAND-6's prices on the first-order carrier. Owed: HAND-8's read of the difference on the
    compounded carrier (44).
  * three directions alike. Lean: Step2 (the beat's lengths, equal hops per axis), `keystone`. Computed: the price alike on
    three axes. Owed: the price's closed form (128).
  * gauge group. Lean: `GaugeGroup.gauge_group_four_of_132` (`GaugeGroup.lean`, not imported here for its check's
    length), linked in `EndToEndGroup.link_gauge_group`. Computed: GROUP-1's search, 4 of 132, the same count.
  * one generation's hypercharges. Lean: `link_matter` (`Forced.reading_forced_sm`). Computed: SIXTEEN-FORCED-1, 1 of 65,536.
  * charge in thirds. Lean: `write_rule`, `write_rule_at_corners`, `whole_colours`, `charge_is_written`. Computed: `0.333334`,
    `0.666666` on the walk.
  * antiparticles. Lean: `link_matter` (`Locks.antiparticle_frame` for every CPT-kept generator), `link_walk_cpt` (its two
    hypotheses discharged by the walk's own CPT map at every wave number and for every read axis, colour's included,
    `WalkCPT.lean`), `antiparticle_walk`. Computed: the two-sector walk to `1.6e-9`. Owed: none.
  * three families. Lean: `link_matter` (`ForcedThree`, `Locks.rate_rank_one`), `link_light_families`. Computed:
    KEYSTONE-1, 1,296 of 1,296. Owed: the masses of the two light families and the ninefold (131).
  * gauge couplings. Lean: `force_coupling`, `light_coupling`, `link_whole_counts`, `link_gauge_carry`, `counts_at_meeting`,
    `link_partner_scale`, `link_partner_carrier`, `wall_symmetry`. Computed: HALF-1, `sin^2 theta_W = 0.2320` and
    `alpha_s = 0.1174` at `8 pi` with one common partner scale; SPLIT-SPECTRUM-1 (ROOT-IN, W-MET, S-MISS, H-BELOW, C-FAIL,
    `SPLIT1_SPECTRUM_RESULTS.md`). Owed: the breaking of `Z_4^R`, its scale and the split spectrum (87, 88, 136).
  * top and bottom masses. Lean: `link_third_family` (`one_coupling`, `family_coupling` at the colour axis). Computed:
    THIRD-JOIN-1, `173.27` GeV at tan beta `49.26` with the partners at `1` TeV. Owed: none.
  * other masses, mixing, Higgs. Lean: `link_light_families` (one light scale; one form, no mixing). Computed: HIGGS-1,
    HIGGS-2. Owed: the breaking of `Z_4^R`, its scale and the split spectrum (87, 88, 136); the second light scale (131); the
    mixing (135).
  * strong CP. Lean: `link_matter` (`StrongCP.two_sectors`). Owed: the mixing's phase (135).
  * neutrino masses exist. Lean: `link_seesaw` (`neutrinos_massive`, `charge_free_unique`). Owed: none.
  * neutrino mass values. Lean: `neutrino_gaps`, `link_nu_member`, `link_nu_rows`, `link_nu_carrier`, `neutrino_owed`.
    Computed: NU-PASS-2. Measured: `Measured.rhoQ`. Owed: the weak read of the rule's rows off the corners, that the row at
    `12 - 6 sqrt 3` is not a light weak-read state, and the link `m1 = rho_Lambda^(1/4)` (118).
  * matter over antimatter. Lean: `link_ground` (Step5), `excess_is_delay`, `link_first_fill`, `fill_ruled`,
    `move_keeps_fill`. Computed: FILL-WRITE-1, `0.99832`; the loop, `K = 2.86`. Owed: one tan beta for the join and the top
    (136); the sign and size of the excess on the three-flavour walk (121, 131).
  * dark energy. Lean: `link_ground` (Step11: the cell's width, the horizon-heat identity, two portions),
    `cell_from_one_word`. By hand: `w = -1`, `3 / N^2`, `0.685`. Owed: one tan beta (136).
  * dark matter. Lean: `dark_is_light_inverse`, `link_whole_counts`, `WordCost`. Computed: WORD-COST-4. Owed: the next
    order (139, 44); one sixteen for each baryon (136).
  * proton stability. Lean: `link_proton`, `wall_symmetry`, `proton_suppression`. Computed: TRIPLET-C1, 3,649 of 3,851;
    TRIPLET-1's four-dimensional rate. Owed: the breaking of `Z_4^R`, its scale and the split spectrum (87, 88, 136).
  * early universe. Lean: `ladder_whole_on_colour`, `ripples_tilt`, `frame_nine_and_shift`, `link_write_where`,
    `link_place_move`, `link_ripples_epoch`, `order_of_events`, `hand_at_last_move`, `hand_at_last_move_diff`. Computed:
    FIRST-HEAT-3, `r = 4.8e-73`. Measured: `lnK1`, `amplitude`, `pivotY`. Owed: the hand at the last move (44, 117).

DISCHARGED HERE (a hypothesis of an existing file proved from an earlier link):

  * `RipplesGroup.group_gives_whole`'s `hn : dot n n = 1` and `hoff : ¬ (n 0 = 0 ∧ n 1 = 0)`, at the
    colour axis, by `keystone` (its fixed unit axis) and `colour_off_z` (from `keystone`), link 3
    into link 5. These two are the keystone's discharges.
  * `StraightLine.step3_thirds`'s `Phi k ≠ 0`, at every corner but the origin, by
    `Forced.corner_turns` (link 2).
  * `Forced.squared_charge_group_read`'s `Phi k ≠ 0` likewise (`whole_sixteen_light_at_corners`).
  * `StraightLine.step3_thirds`'s `Phi k ≠ 0` for every carrier with mass, by `massive_iff_turns`
    (link 6 into link 2).
  * `RipplesSize.bit_shift_at_cell`'s and `RipplesWrite.shift_at_nine`'s `ha : a^2 = 16 ln 2 / 9`,
    by `cell_from_one_word` (`frame_nine_and_shift`).
  * `ForceWholeJoin.chain_first_order`'s `hfill` and `ForceWhole.light_whole`'s `hone`: carried by
    `Ruled`, holonomics, ruled 2026-12-13.
  * `RipplesWrite.held_iff`'s `hdiam`: carried by `Ruled.holder_span`, the write rule, ruled
    2026-12-14.

  * `ForceWholeCarry.no_run_on`'s `hm` on `[M*, cell]`, by `GaugeCarryPaid.one_multiplet_above` in `link_gauge_carry`;
    `carry_paid`'s `hle : M* <= cell` by `meeting_window` (the cell from one word, link 5).
  * `FirstFillRate.walkDeficit`'s profile `1, 2/3, 1/3` by `write_rule` (link 2) in `link_first_fill`; `expansion_per_frame`'s
    `0 < a` at the cell (`cellA_bounds`).
  * `RipplesEpoch.move_kills`'s and `kept_is_last_c`'s `hc` by `PlaceMove.real_class_axes` (link 9c); `epoch_window`'s
    `ha` by `cell_from_one_word` and its `hC1`, `hC2` by `RipplesJoin.join_coeff_window`; `hand_at_epoch_number`'s,
    `fails_at_join_epoch`'s and `fails_below_meeting`'s `21330 < t` by `epoch_window` (`link_ripples_epoch`).
  * `HandEpoch.hand_is_light_share`'s `hg` by `Whole.isospin_sq`, and `hand_steady`'s `he` by `light_above` (link 11a).
  * `Locks.antiparticle_frame`'s `hF` and `hU` at every wave number and for every read axis, colour's included, by the
    walk's own CPT map (`link_walk_cpt`, `WalkCPT.cpt_travel`, `WalkCPT.cpt_read`); on the plane `k_2 = 0` with `n_y = 0`
    also by conjugation alone (`antiparticle_walk`).
  * `ThirdFamily.family_coupling`'s whole by the keystone's third (`link_third_family`); `PartnerTraceWord`'s mixing angle at
    link 6's `K_b` (`link_partner_carrier`); step 3's `Phi k ≠ 0` at the neutrino rule's rows by `NuStep9` (`link_nu_carrier`).

OPEN, carried as fields: `Measured` (`lnK1`, `rhoQ`, `vu`, `planck`, `pivotY`, `amplitude`, `epoch`, `alphaInvMZ`);
`EngineRead` (HAND-5's `x0`; HAND-6's six prices; PLACE-MOVE-1's `nu`; H0's `hH0`; charm over top's `ctTurn`; HALF-1's
`partnerScale`; TRIPLET-C1's `wallScale`); `Owed m e` (`weak_light` and `m1_link`, 118; `last_write_whole`, 44 and 117).
Unbound (44): the electron's term, no Lean object for the price `X_F` or the electron's state on the carrier.
The ruled principles the chain uses are `Ruled` (holonomics, 2026-12-13, at the cell and at every scale at and above the
breaking; its extension to a state's occupation, 2026-12-14; the write rule's holder, 2026-12-14; the soft terms held,
2026-12-14); they are neither owed nor measured.
-/
import Mathlib.Tactic
import CIRISHolon.Tower
import CIRISHolon.ForcedThree
import CIRISHolon.ReadLeak
import CIRISHolon.ThirdShare
import CIRISHolon.Whole
import CIRISHolon.ClosedGroup
import CIRISHolon.RipplesTilt
import CIRISHolon.RipplesGroup
import CIRISHolon.ForceWhole
import CIRISHolon.ForceWholeJoin
import CIRISHolon.StrongCP
import CIRISHolon.WordCost
import CIRISHolon.DriveProgram
import CIRISHolon.CompoundKeep
import CIRISHolon.RipplesWrite
import CIRISHolon.WriteWhere
import CIRISHolon.PlaceMove
import CIRISHolon.OwedPay
import CIRISHolon.RipplesJoin
import CIRISHolon.GaugeCarryPaid
import CIRISHolon.NuMember
import CIRISHolon.FirstFillRate
import CIRISHolon.RipplesEpoch
import CIRISHolon.HandEpoch
import CIRISHolon.LightFamilies
import CIRISHolon.PartnerScale
import CIRISHolon.MirrorFamilies
import CIRISHolon.NuPass
import CIRISHolon.NuOrder
import CIRISHolon.NuCount
import CIRISHolon.NuWords
import CIRISHolon.NuWeak
import CIRISHolon.PartnerTrace
import CIRISHolon.PartnerTraceWord
import CIRISHolon.PartnerLoop
import CIRISHolon.PartnerBreak
import CIRISHolon.PartnerSpeed
import CIRISHolon.PartnerBeat
import CIRISHolon.PartnerGauge
import CIRISHolon.PartnerTime
import CIRISHolon.PartnerYukawa
import CIRISHolon.ProtonWall
import CIRISHolon.ThirdFamily
import CIRISHolon.NeutrinoSeesaw
import CIRISHolon.NuLoop
import CIRISHolon.NuStep9
import CIRISHolon.NuFourth
import CIRISHolon.Antiparticle
import CIRISHolon.TravelCPT
import CIRISHolon.WalkCPT

namespace CIRISHolon.EndToEnd

open CIRISHolon CIRISHolon.StraightLine
open scoped ComplexOrder

noncomputable section

/-! ## The four structures

`Ruled` is the principles the research lead ruled, as the chain uses them. `Measured` is one field for each measured number
a statement uses, with its source. `EngineRead` is one field for each engine read, with its record. `Owed m e` states each
owed statement on Lean's objects: the neutrino rows and the link `m1 = rho_Lambda^(1/4)` (118), and the hand at the place's
last move (44, 117); the electron's term is unbound (44).-/

/-- The gauge part `g^2 C_p` on the three legs of the `16 16 10` vertex: `g^2 = 1/2` (the whole, carried to the meeting
    scale, link 11a) times SO(10)'s quadratic Casimirs `C(16) = 45/8`, `C(10) = 9/2`. The theorems use only that each
    is positive. -/
def legC : Fin 3 → ℝ := ![45 / 16, 45 / 16, 9 / 4]

theorem legC_pos (p : Fin 3) : 0 < legC p := by fin_cases p <;> simp [legC]

/-- The principles the research lead has ruled, as the chain uses them, each with its date and file.
    * Holonomics, ruled 2026-12-13 (`conformance/unify/FORCE_WHOLE.md`): a record is written whole into its
      cell, at every scale. Used twice, on the sixteen (`act_fills`, `light_whole`). Its reading on the tilt's
      ladder (ruled 2026-12-14, `RipplesTilt.lean`) is the definition `RipplesTilt.wholeOnLadder` and needs no field.
    * The write rule, ruled derived 2026-12-14 (`RipplesWrite.lean`, `conformance/omega/RIPPLES_WRITE_NOTE.md`):
      its one statement that is not proved from step 3 and the ladder is H0, the first frame's holder spans four
      cells (`holder_span`, `RipplesWrite.held_iff`'s `hdiam`).
    * Holonomics at every scale (2026-12-13, its words "at every scale"), on the force's act and light's act in the
      forms ruled at the cell (`force_whole_every_scale`, `light_whole_every_scale`; `GaugeCarryPaid`).
    * Holonomics extended to a state's occupation, ruled 2026-12-14 ("Yes holonomics covers it",
      `FIRST_FILL_RATE_NOTE.md`): `fill_is_record`.
    * Holonomics holding the family's coupling and the partners' soft terms from the meeting scale to the cell, ruled
      2026-12-14 ("Dont hold, rule and proceed, split spectrum is owed", `PARTNER_SCALE_NOTE.md`): `soft_hold`. The
      split spectrum is owed; no number of SPLIT-SPECTRUM-1 is in the chain. -/
structure Ruled where
  /-- The angle of the force's act on colour's axis, per unit of charge. -/
  actAngle : ℝ
  /-- The force's act writes the step whole: eight words of charge `1/2`, each taken with the
      first-order chance, fill the step's `log 16` (`ForceWholeJoin.capacity_fill`'s `hfill`). -/
  act_fills : (8 * (ForceWhole.coupling ClosedGroup.colour 0 actAngle / 4)) * Real.log 16
    = Real.log 16
  /-- Light's coupling squared on the sixteen. -/
  lightCoupling : ℚ
  /-- Light's act on the complete sixteen takes one whole (`ForceWhole.light_whole`'s `hone`). -/
  light_whole : Whole.sumOver (fun q _ => lightCoupling * (q * q)) = 1
  /-- The cells across the first frame's holder. -/
  holderAcross : ℕ
  /-- The write rule, 2026-12-14: H0, the first frame's holder is the horizon of radius two cells. -/
  holder_span : holderAcross = 2 * 2
  /-- The force's coupling squared at the scale `μ`, in the world where the unified group breaks at `v`. -/
  forceAt : ℝ → ℝ → ℚ
  /-- The broken act below `v`. -/
  brokenAt : ℝ → ℝ → ℚ → ℚ → ℚ
  /-- Holonomics at every scale (ruled 2026-12-13, "at every scale"), in the form ruled at the cell
      (`GaugeCarryPaid.WritesWhole`, `act_fills`'s form): the act, one multiplet at and above the breaking scale
      (`GaugeCarryPaid.act`), writes the step whole at every scale at and above the breaking. -/
  force_whole_every_scale :
    ∀ v μ, v ≤ μ → GaugeCarryPaid.WritesWhole (GaugeCarryPaid.act v (forceAt v) (brokenAt v) μ)
  /-- Light's coupling squared at `μ`, the group broken at `v`. -/
  lightAt : ℝ → ℝ → ℚ
  /-- Holonomics at every scale on light's act, the form `light_whole` takes at the cell: at and above the breaking
      scale light's act on the complete sixteen takes one whole. -/
  light_whole_every_scale : ∀ v μ, v ≤ μ → Whole.sumOver (fun q _ => lightAt v μ * (q * q)) = 1
  /-- The heaviest state's deficit after `t` of tier one's frames (frames `3 t` to `3 t + 3`). -/
  fillDeficit : ℕ → ℝ
  /-- Holonomics extended to a state's occupation, ruled 2026-12-14 ("Yes holonomics covers it",
      `conformance/omega/FIRST_FILL_RATE_NOTE.md`): the heaviest state, a carrier that turns (it has mass,
      `massive_iff_turns`), has as its occupation the record its write leaves; its deficit is one less what the
      closed group has written. -/
  fill_is_record : ∃ k : Axis → ℝ, Phi k ≠ 0 ∧ ∀ t, fillDeficit t = 1 - orbitShare k (5 * t)
  /-- The Yukawa sums on the three legs of the unified `16 16 10` vertex (`PartnerScale`). -/
  legYukawa : Fin 3 → ℝ
  /-- Ruled 2026-12-14, in the research lead's words "Dont hold, rule and proceed, split spectrum is owed": holonomics at
      every scale holds the family's coupling and the partners' soft terms unchanged from the meeting scale to the cell;
      each leg's one-loop anomalous dimension is zero (`PartnerScale.NoRun`), on the legs' gauge parts `legC`. -/
  soft_hold : PartnerScale.NoRun legYukawa legC

/-- The measured numbers the chain uses, each with its source. -/
structure Measured where
  /-- `ln K1`, the count of scales from the first frame's cell to the pivot of the ripples
      (`conformance/omega/FIRST_RIPPLES_NOTE.md`: `62.411`, from the pivot `0.05` per Mpc). -/
  lnK1 : ℝ
  lnK1_window : 62.40 ≤ lnK1 ∧ lnK1 ≤ 62.42
  /-- The dark-energy scale `rho_Lambda^(1/4) = 2.2404` meV, from the measured dark energy
      (`conformance/unify/TABLE_ROWS1_NOTE.md` line 9; `NU_GAPS1_STAKE.md`, R2). That the lightest neutrino equals it is
      owed (`Owed.m1_link`, 118). -/
  rhoQ : ℝ
  rhoQ_pos : 0 < rhoQ
  rhoQ_value : rhoQ = 2.2404
  /-- The Higgs value on the up sector, `v_u = 174.10` GeV (`TABLE_ROWS1_NOTE.md` section 1). -/
  vu : ℝ
  vu_value : vu = 174.10
  /-- The Planck energy, `1.22089e19` GeV. -/
  planck : ℝ
  planck_value : planck = 1.22089e19
  /-- The pivot's count of scales with W-SHARP's centroid, `64.02` to `64.05` (`RipplesTilt.window_ns`). -/
  pivotY : ℝ
  pivotY_window : 64.02 ≤ pivotY ∧ pivotY ≤ 64.05
  /-- The ripples' measured size, `A_s = 2.099e-9` (Planck 2018; `RIPPLES_EPOCH_NOTE.md`). -/
  amplitude : ℝ
  amplitude_value : amplitude = 2.099e-9
  /-- The frame the measured size reads: the kept write's size `C / (pi a^2 (6 t)^2)`, with RipplesJoin's coefficient
      at the pivot and the cell from one word, equal to the measured size (`RipplesEpoch.epoch_window`). Fixed by the
      measured numbers above. -/
  epoch : ℝ
  epoch_pos : 0 < epoch
  epoch_size : (1 / 4) * Real.log 2 * (pivotY / Real.log 3) ^ 2 / (4 * Real.log 3)
      / (Real.pi * (StraightLine.cellWidth (Real.log 16) / 3) ^ 2 * (6 * epoch) ^ 2) = amplitude
  /-- `1 / alpha_em(M_Z) = 127.95`, the floor of light's running below the meeting scale. -/
  alphaInvMZ : ℝ
  alphaInvMZ_value : alphaInvMZ = 127.95

/-- The engine reads the chain uses, one field each with its record and regime. They are run, not measured and not
    derived: each is a number an instrument returned. -/
structure EngineRead where
  /-- HAND-5: the electron's one-loop price, its axis mean at `lambda = 1` on the first-order carrier
      (`HAND5_AMEND3.md`). -/
  x0 : ℝ
  x0_value : x0 = 0.0213699295377
  /-- HAND-6 (`HAND6_RESULTS.md`, lines 1 to 10 and 82 to 85): light's and the electron's one-loop prices on the
      first-order carrier at the strengths `0.90`, `0.95` and `1`. -/
  dGamma90 : ℝ
  dGamma90_value : dGamma90 = 6.614754691e-3
  dF90 : ℝ
  dF90_value : dF90 = 0.021923451550
  dGamma95 : ℝ
  dGamma95_value : dGamma95 = 2.282753457e-2
  dF95 : ℝ
  dF95_value : dF95 = 0.021659187058
  dGamma1 : ℝ
  dGamma1_value : dGamma1 = 3.414723001e-2
  dF1 : ℝ
  dF1_value : dF1 = 0.0213699295377
  /-- PLACE-MOVE-1 (`PLACE_MOVE1_RESULTS.md`): the place moves one class every `nu / eps` frames, `nu = 0.5129`, on
      BREAK-RANK-ONE-3's carrier at the record's width. -/
  nu : ℝ
  nu_value : nu = 0.5129
  /-- H0 (`FIRST_HEAT3_STAKE.md`): the radiation era's `H = h T^2 / M_Pl` with `h = 1.66 sqrt (g*)` at `g* = 228.75`,
      the partners' count. -/
  hH0 : ℝ
  hH0_value : hH0 = 25.1067
  /-- LIGHT_FAMILIES_NOTE: the turn charm over top asks of the six-spin form, box of 21, strength `1/2`. -/
  ctTurn : ℝ
  ctTurn_value : ctTurn = 1.88e-4
  /-- HALF-1 (`PARTNER_SCALE_NOTE.md` line 93): the partner scale the measured `alpha_em` fixes with `8 pi` at the
      meeting scale and one common partner scale, `796.62` GeV. -/
  partnerScale : ℝ
  partnerScale_value : partnerScale = 796.62
  /-- TRIPLET-C1 (`TRIPLET_C1_RESULTS.md` line 9): the wall's scale at the median survivor, two-loop solve, `7.83e15`
      GeV. -/
  wallScale : ℝ
  wallScale_value : wallScale = 7.83e15

/-! ### 12 (iii'). The hand as the record defines it: the difference of the two prices

The record defines the hand as the contact "that gives the electron and light one speed" (`STEELMAN.md`, the owed edges,
the hand; `CLAUDE.md`, the maximal): it makes up the difference between light's price and the electron's, `c_e - c_gamma =
(delta_gamma - delta_f) e^2`. PLACE-MOVE-1 took the electron's whole deficit `X_0` and says the record does not derive the
turn's size as `X_0` (`PLACE_MOVE1_STAKE.md`, lines 52 to 53); `X_0` is the difference only when light has no deficit of
its own. HAND-6 read light's deficit (`HAND6_RESULTS.md`): on the first-order carrier, `d = delta_gamma - delta_f` at the
ladder's strengths. Regime: the first-order carrier, `d` linear between the ladder's `0.90` and `0.95`, where it crosses
zero; every window below lies inside that segment (`end_to_end_hand/hand_diff.mjs`). -/

/-- HAND-6's `d` at `0.90`, `0.95` and the walk's `1`. -/
def dLo : ℝ := 6.614754691e-3 - 0.021923451550
def dHi : ℝ := 2.282753457e-2 - 0.021659187058
def dOne : ℝ := 3.414723001e-2 - 0.0213699295377
/-- Its slope on the segment, and the strength where light and the electron have one price. -/
def slopeD : ℝ := (dHi - dLo) / (0.95 - 0.90)
def lamStar : ℝ := 0.90 - dLo / slopeD
/-- `d` on the segment. -/
def dLin (l : ℝ) : ℝ := dLo + slopeD * (l - 0.90)

theorem slopeD_pos : 0.3295 < slopeD ∧ slopeD < 0.3296 := by unfold slopeD dHi dLo; constructor <;> norm_num

theorem dLin_root (l : ℝ) : dLin l = slopeD * (l - lamStar) := by
  have hne : slopeD ≠ 0 := (by linarith [slopeD_pos.1] : (0 : ℝ) < slopeD).ne'
  unfold dLin lamStar
  rw [show slopeD * (l - (0.90 - dLo / slopeD)) = slopeD * (l - 0.90) + slopeD * (dLo / slopeD) by ring,
    mul_div_cancel₀ dLo hne]
  ring

/-- **The difference hand within a bound is a window on the strength about `lambda*`.** -/
theorem diff_hand_window (sh a l : ℝ) (hs : 0 < sh) :
    sh * |dLin l| ≤ a ↔ |l - lamStar| ≤ a / (sh * slopeD) := by
  have hk := slopeD_pos.1
  rw [dLin_root, abs_mul, abs_of_pos (by linarith : (0 : ℝ) < slopeD), le_div_iff₀ (by positivity)]
  constructor <;> intro h <;> nlinarith

/-- **The numbers (iii').** `lambda* = 0.946455`; the hand meets charm-over-top's `1.88e-4` at `5.705e-4` from `lambda*`,
    or `3.043e-3` with light's share `3/16`; it is within the ripples' `1.198e-5` inside `3.636e-5` of `lambda*`, or
    `1.939e-4` with the share; at the walk's strength the hand is `d(1) = 0.0127773`, the place moving every `40.1`
    frames, or `214.1` with the share, against `24` for `X_0` and `128` for `(3/16) X_0`; with the share it is `12` to `13`
    times charm-over-top's turn and more than `197` times the ripples' bound. -/
theorem diff_hand_numbers :
    (0.94645 < lamStar ∧ lamStar < 0.94646) ∧
    (5.704e-4 < 1.88e-4 / slopeD ∧ 1.88e-4 / slopeD < 5.706e-4) ∧
    (3.042e-3 < 1.88e-4 / (3 / 16 * slopeD) ∧ 1.88e-4 / (3 / 16 * slopeD) < 3.043e-3) ∧
    (3.635e-5 < 1.198e-5 / slopeD ∧ 1.198e-5 / slopeD < 3.636e-5) ∧
    (1.938e-4 < 1.198e-5 / (3 / 16 * slopeD) ∧ 1.198e-5 / (3 / 16 * slopeD) < 1.939e-4) ∧
    (40.1 < 0.5129 / dOne ∧ 0.5129 / dOne < 40.2) ∧
    (214.0 < 0.5129 / (3 / 16 * dOne) ∧ 0.5129 / (3 / 16 * dOne) < 214.1) ∧
    (12 * 1.88e-4 < 3 / 16 * dOne ∧ 3 / 16 * dOne < 13 * 1.88e-4) ∧
    197 * 1.21e-5 < 3 / 16 * dOne := by
  unfold lamStar slopeD dHi dLo dOne
  norm_num

/-- The owed statements, each stated on Lean's objects.
    * Campaign 118, the neutrino rows: `weakRead` with `weak_light`, on the rule's rows (`NuOrbits.Row`): the rows are the
      neutrinos, read by the weak force off the corners, and `thirdAgainst` (`12 - 6 sqrt 3`) is not a light weak-read
      state. The record's weak bit extended through the parity does not pay it (`weak_read_not_parity`).
    * Campaign 118, the link: `m1` with `m1_link`, the lightest neutrino equal to the dark-energy scale
      (`NU_MEMBER_NOTE.md` lines 71 to 74: "The derivation of that link is owed with the sign"). It enters the neutrino
      masses and the meeting scale `M* = v_u^2 / m1`.
    * Campaigns 44 and 117, the hand at the place's last move: `strength`, `share` and `last_write_whole`, on HAND-6's
      price difference `dLin` and PLACE-MOVE-1's gap: the place stays put for twice the last move's frame, with the hand
      light's share (between its measured floor `4 pi / 127.95` and `3/16`) of the difference at that strength.
    Each field is met by any value with its property: `weak_light` by its own table, `m1_link` by the measured number,
    `last_write_whole` by any strength within `3.74e-4` of `lambda*`; none names the process that gives its value, and
    `end_to_end` gives what a value with that property must satisfy. The electron's term (44) is unbound: Lean has no
    definition of the price `X_F` nor of the electron's state on the carrier. -/
structure Owed (m : Measured) (e : EngineRead) where
  /-- The weak read on the rule's rows, off the corners (118). -/
  weakRead : NuOrbits.Row → Bool
  /-- 118: off the heavy row, the light weak-read rows are exactly the table's three. -/
  weak_light : ∀ r, r ≠ NuOrbits.Row.fastWith →
    (weakRead r = true ↔ r = NuOrbits.Row.fastAgainst ∨ r = NuOrbits.Row.rest ∨ r = NuOrbits.Row.thirdWith)
  /-- The lightest neutrino, meV. -/
  m1 : ℝ
  /-- 118: the lightest is the dark-energy scale. -/
  m1_link : m1 = m.rhoQ
  /-- The read's strength at the place's last move. -/
  strength : ℝ
  /-- Light's coupling share at the last move, between its measured floor and the whole's `3/16`. -/
  share : ℝ
  share_range : 4 * Real.pi / m.alphaInvMZ ≤ share ∧ share ≤ 3 / 16
  /-- 44, 117: the place stays put for twice the last move's frame, at PLACE-MOVE-1's gap, with the hand light's share
      of the price difference at that strength. -/
  last_write_whole : 2 * m.epoch ≤ e.nu / (share * |dLin strength|)

/-! ## 1. Ground: the walk and the read -/

/-- **Link 1.** The twelve steps, the read's reach zero, the sixteen, and rank one. -/
theorem link_ground :
    (Step1 ∧ Step2 ∧ Step3 ∧ Step4 ∧ Step5 ∧ Step6 ∧ Step7 ∧ Step8 ∧ Step9 ∧ Step10 ∧
      Step11 ∧ Step12 ∧ Step12Least) ∧
    (∀ (n : Read.Vec) (e : ℝ), Reach (siteRead n e) (fun _ => 0)) ∧
    Fintype.card {w : Word // Allowed w} = 16 ∧
    Locks.J * Locks.J = (3 : ℚ) • Locks.J :=
  ⟨straight_line, Tower.read_moves_nothing, Tower.tower.2.2.2.2.1,
    Tower.tower.2.2.2.2.2.2.2.1⟩

/-! ## 2. The third in the beat, and the write rule -/

/-- **A frame is a third of a beat** (step 2: five sub-steps of fifteen). -/
theorem frame_third_of_beat : ((frame 0).length : ℚ) / (beat.length : ℚ) = 1 / 3 := by
  rw [step2_three_frames_one_beat.2.1 0, step2_three_frames_one_beat.1]
  norm_num

/-- What a closed group of three colours has written after `t` frames: its read together at
    place `5 t`. -/
def written (k : Axis → ℝ) (t : ℕ) : ℝ := orbitShare k (5 * t)

/-- **The write rule** (step 3). After `0, 1, 2, 3` frames the group has written `0, 1/3, 2/3, 1`
    of the beat. -/
theorem write_rule (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    written k 0 = 0 ∧ written k 1 = 1 / 3 ∧ written k 2 = 2 / 3 ∧ written k 3 = 1 := by
  obtain ⟨h0, h5, h10, h15, _⟩ := step3_thirds k hk
  exact ⟨h0, h5, h10, h15⟩

/-- **One frame writes a third.** Each of the beat's three frames adds `1/3`. -/
theorem one_frame_writes_a_third (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    ∀ t : ℕ, t < 3 → written k (t + 1) - written k t = 1 / 3 := by
  obtain ⟨h0, h1, h2, h3⟩ := write_rule k hk
  intro t ht
  interval_cases t <;> norm_num [h0, h1, h2, h3]

/-- **The write rule at the corners.** At every corner of the zone but the origin the write rule
    holds: `Phi k ≠ 0` there is `Forced.corner_turns`. -/
theorem write_rule_at_corners (n : Axis → Bool) (hn : n ≠ fun _ => false) :
    written (Forced.corner n) 0 = 0 ∧ written (Forced.corner n) 1 = 1 / 3 ∧
      written (Forced.corner n) 2 = 2 / 3 ∧ written (Forced.corner n) 3 = 1 :=
  write_rule _ (Forced.corner_turns n (Forced.pis_ne_zero_of_ne n hn))

/-! ## 3. The third in space: the axis the turn leaves fixed -/

/-- A vector the axis turn leaves fixed is the same on every axis. -/
theorem turn_fixed_const (v : Read.Vec) (hfix : ∀ a, v (a + 1) = v a) (a : Fin 3) :
    v a = v 0 := by
  have h1 : v 1 = v 0 := hfix 0
  have h2 : v 2 = v 0 := by
    have := hfix 1
    rw [show (1 : Fin 3) + 1 = 2 from rfl] at this
    rw [this, h1]
  fin_cases a
  · rfl
  · exact h1
  · exact h2

/-- **The fixed unit vector has a third on each axis.** A unit vector the axis turn of step 2
    leaves fixed has every squared component `1/3`. -/
theorem turn_fixed_unit_third (v : Read.Vec) (hfix : ∀ a, v (a + 1) = v a)
    (hu : Read.dot v v = 1) (a : Fin 3) : v a ^ 2 = 1 / 3 := by
  have h1 := turn_fixed_const v hfix 1
  have h2 := turn_fixed_const v hfix 2
  simp only [Read.dot, h1, h2] at hu
  rw [turn_fixed_const v hfix a]
  nlinarith

/-- The colour axis is left fixed by the axis turn. -/
theorem colour_turn_fixed (a : Fin 3) : ClosedGroup.colour (a + 1) = ClosedGroup.colour a := rfl

/-- The colour axis of `ClosedGroup` and the even axis of `Locks` are the same vector. -/
theorem colour_is_even_axis : ClosedGroup.colour = Locks.evenAxis := rfl

/-- **The colour axis is forced by the turn.** The unit vectors the axis turn leaves fixed are the
    colour axis and its negative, and no others. -/
theorem turn_fixed_unit_is_colour (v : Read.Vec) (hfix : ∀ a, v (a + 1) = v a)
    (hu : Read.dot v v = 1) : v = ClosedGroup.colour ∨ v = -ClosedGroup.colour := by
  have hsq : v 0 ^ 2 = ClosedGroup.colour 0 ^ 2 := by
    rw [turn_fixed_unit_third v hfix hu 0, ClosedGroup.colour_sq]
  rcases sq_eq_sq_iff_eq_or_eq_neg.mp hsq with h | h
  · left
    funext a
    rw [turn_fixed_const v hfix a, h]
    rfl
  · right
    funext a
    rw [turn_fixed_const v hfix a, h]
    rfl

/-- The colour turn has order three. -/
theorem sigma_order_three (k : Axis → ℝ) : sigma (sigma (sigma k)) = k := by
  funext a
  fin_cases a <;> rfl

/-- The colour turn leaves the colour axis fixed. -/
theorem colour_sigma_fixed : sigma ClosedGroup.colour = ClosedGroup.colour := by
  funext a
  fin_cases a <;> rfl

/-- The ladder's ratio: the cells a frame spans (`ForcedThree.frame_spans_three_cells`, in
    half-cells, so halved). -/
def ladderRatio : ℕ := ((frame 0).map SubStep.size).sum / 2

theorem ladder_ratio : ladderRatio = 3 := by
  unfold ladderRatio
  rw [ForcedThree.frame_spans_three_cells 0]

/-- A tier-`j` frame, counted in frames: the ratio to the power `j`. -/
def tierFrame (j : ℕ) : ℕ := ladderRatio ^ j

/-- A tier-`j` beat: the beat's frames (step 2) of tier-`j` frames. -/
def tierBeat (j : ℕ) : ℕ := (beat.length / (frame 0).length) * tierFrame j

/-- **The beat's three is the ladder's three.** -/
theorem beat_three_is_ladder_three : beat.length / (frame 0).length = ladderRatio := by
  rw [ladder_ratio, step2_three_frames_one_beat.1, step2_three_frames_one_beat.2.1 0]

/-- **The keystone: the order-three turn of the axes** (step 2). The turn comes back after three, and the third
    is one over that order, `Fintype.card (Fin 3)`:
    * the turn has order three on every wave;
    * a unit vector the turn leaves fixed has every square a third, and it is the colour axis or its negative;
    * the colour axis is fixed by the turn and has length one;
    * in time: a frame is a third of a beat, and the colours, the turn's orbit of a wave, read after one frame
      hold a third of it;
    * on the copies: one copy holds a third of the read's rate;
    * on the ladder: the beat's three frames are the frame's three cells, the ladder's ratio;
    * the beat's whole turn and the carrier's mass (`CompoundKeep.Kb_turn`) are the same on the turned axes.
    The third in time and the third in space are two objects, a share of a turn summed over the turn's orbit and a
    squared component of the turn's fixed vector, with this one root. -/
theorem keystone :
    (∀ k : Axis → ℝ, sigma (sigma (sigma k)) = k) ∧
    (∀ v : Read.Vec, (∀ a, v (a + 1) = v a) → Read.dot v v = 1 →
      (∀ a, v a ^ 2 = 1 / Fintype.card (Fin 3)) ∧ (v = ClosedGroup.colour ∨ v = -ClosedGroup.colour)) ∧
    ((∀ a, ClosedGroup.colour (a + 1) = ClosedGroup.colour a) ∧
      Read.dot ClosedGroup.colour ClosedGroup.colour = 1) ∧
    ((frame 0).length : ℚ) / (beat.length : ℚ) = 1 / Fintype.card (Fin 3) ∧
    (∀ k : Axis → ℝ, Phi k ≠ 0 → orbitShare k 5 = 1 / Fintype.card (Fin 3)) ∧
    (∀ (Γ : ℂ) (l : ℕ) (a : Fin 3), Locks.rate Γ l a a = Γ / Fintype.card (Fin 3)) ∧
    (beat.length / (frame 0).length = ladderRatio ∧ ladderRatio = Fintype.card (Fin 3)) ∧
    (∀ k : Axis → ℝ, Phi (sigma k) = Phi k) ∧
    (∀ (lam : ℝ) (k : Fin 3 → ℝ),
      CompoundKeep.Kb lam (CompoundKeep.turnK k) = CompoundKeep.Kb lam k) := by
  simp only [Fintype.card_fin]
  refine ⟨sigma_order_three,
    fun v hfix hu => ⟨turn_fixed_unit_third v hfix hu, turn_fixed_unit_is_colour v hfix hu⟩,
    ⟨colour_turn_fixed, ClosedGroup.colour_unit⟩, ?_, fun k hk => orbitShare_five k hk, fun Γ l a => ?_,
    ⟨beat_three_is_ladder_three, ladder_ratio⟩, Phi_sigma, CompoundKeep.Kb_turn⟩
  · rw [frame_third_of_beat]; norm_num
  · rw [ThirdShare.copy_holds_third]; norm_num

/-- The colour axis's third, from the keystone. -/
theorem colour_third_from_turn (a : Fin 3) : ClosedGroup.colour a ^ 2 = 1 / 3 := by
  have h := (keystone.2.1 _ keystone.2.2.1.1 keystone.2.2.1.2).1 a
  simpa using h

/-- **The leak's third is the colour axis's.** `ReadLeak.leak`'s `1 - 1/3` is one minus the
    squared component of the axis the turn leaves fixed. -/
theorem leak_is_colour_third (k : Fin 3 → ℝ) (t : Fin 3 × ℕ) :
    ReadLeak.leak k t
      = (1 - ClosedGroup.colour t.1 ^ 2) * Real.sin ((t.2 : ℝ) * k t.1 / 2) ^ 2 := by
  rw [colour_third_from_turn]
  rfl

/-- **What a hop keeps on the colour axis** (`ReadLeak.hop_keep` at `s` the colour axis's
    component): one less the leak. -/
theorem kept_is_colour_third (k : Fin 3 → ℝ) (t : Fin 3 × ℕ) :
    Real.cos ((t.2 : ℝ) * k t.1 / 2) ^ 2
        + ClosedGroup.colour t.1 ^ 2 * Real.sin ((t.2 : ℝ) * k t.1 / 2) ^ 2
      = 1 - ReadLeak.leak k t := by
  rw [ReadLeak.hop_keep, leak_is_colour_third]

/-- **The copies' read is the read about the colour axis.** The all-ones matrix on three copies
    is three times the width-zero read about the same axis (`Locks.J_is_read`). -/
theorem copies_read_on_colour_axis (v : Fin 3 → ℚ) (i : Fin 3) :
    ((Locks.J.mulVec v i : ℚ) : ℝ) = 3 * Read.read ClosedGroup.colour 0 (fun j => (v j : ℝ)) i := by
  rw [colour_is_even_axis]
  exact Locks.J_is_read v i

/-- **A copy's weight is the colour axis's square.** In every class vector each copy has weight
    `1/3` (`ThirdShare.class_weight_third`), the square of the colour axis's component. -/
theorem copy_weight_is_colour_square (l : ℕ) (a : Fin 3) :
    Complex.normSq (Locks.omega ^ (l * a.val) / ((Real.sqrt 3 : ℝ) : ℂ))
      = ClosedGroup.colour a ^ 2 := by
  rw [ThirdShare.class_weight_third, colour_third_from_turn]

/-! ## 4. The whole: one predicate, `ForceWhole.MakesWhole` -/

/-- **The colours make a whole** (step 3). -/
theorem whole_colours (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    ForceWhole.MakesWhole ![share k 5, share (sigma k) 5, share (sigma (sigma k)) 5] := by
  unfold ForceWhole.MakesWhole
  rw [Fin.sum_univ_three]
  exact colours_make_a_whole k hk

/-- **The beat's three frames make a whole** (the write rule). -/
theorem whole_written (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    ForceWhole.MakesWhole (fun t : Fin 3 => written k (t.val + 1) - written k t.val) := by
  obtain ⟨h0, h1, h2, h3⟩ := write_rule k hk
  unfold ForceWhole.MakesWhole
  rw [Fin.sum_univ_three]
  simp only [Fin.val_zero, Fin.val_one, Fin.val_two]
  norm_num [h0, h1, h2, h3]

/-- **The beat writes the whole.** -/
theorem beat_writes_whole (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    (∀ t : ℕ, t < 3 → written k (t + 1) - written k t = 1 / 3) ∧
      ForceWhole.MakesWhole (fun t : Fin 3 => written k (t.val + 1) - written k t.val) :=
  ⟨one_frame_writes_a_third k hk, whole_written k hk⟩

/-- **The colour axis's squares make a whole.** -/
theorem whole_colour_axis : ForceWhole.MakesWhole (fun a : Fin 3 => ClosedGroup.colour a ^ 2) := by
  unfold ForceWhole.MakesWhole
  rw [Fin.sum_univ_three, colour_third_from_turn, colour_third_from_turn, colour_third_from_turn]
  norm_num

/-- **Each class vector's weights make a whole** (`ThirdShare.class_weight_third`). -/
theorem whole_class_vector (l : ℕ) :
    ForceWhole.MakesWhole
      (fun a : Fin 3 => Complex.normSq (Locks.omega ^ (l * a.val) / ((Real.sqrt 3 : ℝ) : ℂ))) := by
  unfold ForceWhole.MakesWhole
  rw [Fin.sum_univ_three, ThirdShare.class_weight_third, ThirdShare.class_weight_third,
    ThirdShare.class_weight_third]
  norm_num

/-- **The sixteen make a whole of light, with the charge read off the beat.** A word's charge is
    its baryon bit plus what its read place has written less one (`charge_is_read_place`); at
    light's coupling `3/16` the sixteen's squared charges make one whole. -/
theorem whole_sixteen_light (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    ForceWhole.MakesWhole (fun w : {w : Word // Allowed w} =>
      (3 / 16 : ℝ) * ((w.1.2.2.2.1.toNat : ℝ) + written k (stepCount w.1) - 1) ^ 2) := by
  unfold ForceWhole.MakesWhole written
  have h := Forced.squared_charge_group_read k hk
  rw [← Finset.sum_subtype (Finset.univ.filter (fun w : Word => Allowed w))
    (fun w => by simp) (fun w : Word =>
      (3 / 16 : ℝ) * ((w.2.2.2.1.toNat : ℝ) + orbitShare k (5 * stepCount w) - 1) ^ 2)]
  have e : ∀ w : Word,
      (3 / 16 : ℝ) * ((w.2.2.2.1.toNat : ℝ) + orbitShare k (5 * stepCount w) - 1) ^ 2
        = (1 / 192) * (6 * ((w.2.2.2.1.toNat : ℝ) + orbitShare k (5 * stepCount w) - 1)) ^ 2 :=
    fun w => by ring
  simp_rw [e]
  rw [← Finset.mul_sum, h]
  norm_num

/-- The same at every corner of the zone but the origin. -/
theorem whole_sixteen_light_at_corners (n : Axis → Bool) (hn : n ≠ fun _ => false) :
    ForceWhole.MakesWhole (fun w : {w : Word // Allowed w} =>
      (3 / 16 : ℝ) * ((w.1.2.2.2.1.toNat : ℝ) + written (Forced.corner n) (stepCount w.1) - 1) ^ 2) :=
  whole_sixteen_light _ (Forced.corner_turns n (Forced.pis_ne_zero_of_ne n hn))

/-! ## 5. The ladder -/

/-- **A tier-`j` beat is `3^(j+1)` frames.** -/
theorem tierBeat_eq (j : ℕ) : tierBeat j = 3 ^ (j + 1) := by
  unfold tierBeat tierFrame
  rw [beat_three_is_ladder_three, ladder_ratio]
  ring

/-- The bit is whole at tier `j` at frame `n` when tier `j` has run a whole number of beats. -/
def WholeAt (j n : ℕ) : Prop := tierBeat j ∣ n

/-- **Whole at every scale `0..m` at frame `3^(m+1)`**: the tiers run on the same frames at once,
    and a tier-`m` beat holds whole beats of every tier below. -/
theorem whole_below (m : ℕ) : ∀ j ≤ m, WholeAt j (3 ^ (m + 1)) := by
  intro j hj
  unfold WholeAt
  rw [tierBeat_eq]
  exact pow_dvd_pow 3 (by omega)

/-- **And not before.** No frame between `1` and `3^(m+1) - 1` has tier `m` whole. -/
theorem whole_first_at (m n : ℕ) (hn : 0 < n) (h : WholeAt m n) : 3 ^ (m + 1) ≤ n := by
  unfold WholeAt at h
  rw [tierBeat_eq] at h
  exact Nat.le_of_dvd hn h

/-- **Three of its own frames at every tier.** -/
theorem own_frames_three (j : ℕ) : tierBeat j / tierFrame j = 3 := by
  unfold tierBeat
  rw [beat_three_is_ladder_three, ladder_ratio]
  have : 0 < tierFrame j := by unfold tierFrame; rw [ladder_ratio]; positivity
  exact Nat.mul_div_cancel 3 this

/-- What tier `j` has written after `n` frames: the write rule at its own frames. -/
def tierWritten (j : ℕ) (k : Axis → ℝ) (n : ℕ) : ℝ := written k (n / tierFrame j)

/-- **The ladder is flat.** At every tier the write rule is the same: a third at one of its own
    frames, the whole at its beat. -/
theorem ladder_flat (k : Axis → ℝ) (hk : Phi k ≠ 0) (j : ℕ) :
    tierWritten j k (tierFrame j) = 1 / 3 ∧ tierWritten j k (tierBeat j) = 1 := by
  have hpos : 0 < tierFrame j := by unfold tierFrame; rw [ladder_ratio]; positivity
  obtain ⟨_, h1, _, h3⟩ := write_rule k hk
  refine ⟨?_, ?_⟩
  · unfold tierWritten; rw [Nat.div_self hpos]; exact h1
  · unfold tierWritten; rw [own_frames_three]; exact h3

/-- **Two ladders, one rule.** The beat's ladder (`tierBeat`) is the one above: a tier-`j` beat is `3^(j+1)` frames,
    and three of its own frames at every tier. The tilt's ladder is `RipplesTilt`'s: a tier-`j` outcome is written at
    the `j` nested scales of its block. A bit written whole into a holder `d` cells across is whole at every scale
    the holder spans at the frame `tierBeat 1 = 9` and at no earlier frame, given the holder's span `hd : d = 2 * 2`
    (H0, the write rule's, `RipplesWrite.held_iff`); that frame does not depend on the tilt tier
    (`RipplesWrite.write_frame_flat`). So every tilt tier gets the same shift and the tilt's ladder is flat. -/
theorem tilt_write_frame (d : ℕ) (hd : d = 2 * 2) :
    (∀ s, 3 ^ s ≤ d → WholeAt s (tierBeat 1)) ∧
    (∀ n, 0 < n → (∀ s, 3 ^ s ≤ d → WholeAt s n) → tierBeat 1 ≤ n) ∧
    tierBeat 1 = 9 ∧
    (∀ j k : ℕ, RipplesWrite.writeFrame j = RipplesWrite.writeFrame k ∧
      RipplesWrite.writeFrame j = tierBeat 1) := by
  refine ⟨fun s hs => ?_, fun n hn h => ?_, by rw [tierBeat_eq]; norm_num, fun j k => ⟨(RipplesWrite.write_frame_flat j k).1, ?_⟩⟩
  · rw [tierBeat_eq]
    exact whole_below 1 s ((RipplesWrite.held_iff d hd s).mp hs)
  · rw [tierBeat_eq]
    exact whole_first_at 1 n hn (h 1 ((RipplesWrite.held_iff d hd 1).mpr le_rfl))
  · rw [(RipplesWrite.write_frame_flat j k).2, tierBeat_eq]; norm_num

/-- The colour axis is off `z`. -/
theorem colour_off_z : ¬ (ClosedGroup.colour 0 = 0 ∧ ClosedGroup.colour 1 = 0) := by
  intro h
  have := colour_third_from_turn 0
  rw [h.1] at this
  norm_num at this

/-- **The whole on the ladder, on the colour axis.** `RipplesGroup.group_gives_whole` with its
    hypotheses `hn` and `hoff` discharged by the colour axis: the closed group read on colour's
    axis keeps its record at every beat, the block's variance is the whole on the ladder's, and
    the tilt is `-2 / x`. -/
theorem ladder_whole_on_colour (e : ℝ) (j : ℕ) (u q c x : ℝ) (hx : 0 < x) :
    (∀ k : ℕ, Read.dot ClosedGroup.colour
        ((ClosedGroup.groupBeat ClosedGroup.colour e ClosedGroup.third)^[k] ClosedGroup.colour) = 1) ∧
    (∑ _i ∈ Finset.range j, ∑ _k ∈ Finset.range j, (u ^ 2 * q)
      = (RipplesTilt.wholeOnLadder j u) ^ 2 * q) ∧
    HasDerivAt (fun l : ℝ => Real.log c + 2 * Real.log (-l)) (-2 / x) (-x) :=
  RipplesGroup.group_gives_whole ClosedGroup.colour keystone.2.2.1.2 colour_off_z e j u q c x hx

/-- **The ripples' tilt at the measured count of scales.** -/
theorem ripples_tilt (m : Measured) :
    (0.9679 < 1 - 2 / m.lnK1 ∧ 1 - 2 / m.lnK1 < 0.9681) ∧
    (-5.14e-4 < -2 / m.lnK1 ^ 2 ∧ -2 / m.lnK1 ^ 2 < -5.13e-4) ∧
    HasDerivAt (fun l : ℝ => Real.log 1 + 2 * Real.log (-l)) (-2 / m.lnK1) (-m.lnK1) :=
  ⟨RipplesTilt.ns_window m.lnK1 m.lnK1_window.1 m.lnK1_window.2,
    RipplesTilt.running_window m.lnK1 m.lnK1_window.1 m.lnK1_window.2,
    (ladder_whole_on_colour 0 0 0 0 1 m.lnK1 (by linarith [m.lnK1_window.1])).2.2⟩

/-- **The cell from one word** (`ClosedGroup.cell_of_sixteen`): the step that holds the sixteen's
    `log 16` is `4 sqrt (log 2)` wide, a third of it the cell. -/
theorem cell_from_one_word :
    StraightLine.cellWidth (Real.log 16) = 4 * Real.sqrt (Real.log 2) ∧
    (StraightLine.cellWidth (Real.log 16) / 3) ^ 2 = 16 * Real.log 2 / 9 := by
  refine ⟨ClosedGroup.cell_of_sixteen, ?_⟩
  rw [ClosedGroup.cell_of_sixteen, div_pow, mul_pow,
    Real.sq_sqrt (Real.log_nonneg (by norm_num : (1 : ℝ) ≤ 2))]
  ring

/-- **The ladder's beat is `RipplesWrite`'s.** `tierBeat`, built from step 2's three frames and ForcedThree's three
    cells, is `RipplesWrite.beatEnd`. -/
theorem tierBeat_is_beatEnd (j : ℕ) : tierBeat j = RipplesWrite.beatEnd j := by
  rw [tierBeat_eq, RipplesWrite.tier_beat]

/-- **The write rule's thirds are step 3's.** The three frames' increments, each `1/3` by step 3
    (`one_frame_writes_a_third`), are the three thirds of `RipplesWrite.thirds_make_beat`. -/
theorem write_thirds_are_step_three (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    (written k 1 - written k 0) + (written k 2 - written k 1) + (written k 3 - written k 2)
      = (1 : ℝ) / 3 + 1 / 3 + 1 / 3 ∧ (1 : ℝ) / 3 + 1 / 3 + 1 / 3 = 1 := by
  have h := one_frame_writes_a_third k hk
  refine ⟨?_, RipplesWrite.thirds_make_beat⟩
  have a := h 0 (by norm_num)
  have b := h 1 (by norm_num)
  have c := h 2 (by norm_num)
  norm_num at a b c
  linarith

/-- **Frame nine, and the shift at the cell.** Tier `1`'s beat ends at frame `9` (`RipplesWrite.frame_nine`); the
    cell's square from one word (`cell_from_one_word`) discharges `ha` of `RipplesSize.bit_shift_at_cell` and `RipplesWrite.shift_at_nine`:
    one bit shifts the scale by `9 / (128 pi)` at the first frame and by `1 / (1152 pi)` at frame `9`. -/
theorem frame_nine_and_shift :
    RipplesWrite.beatEnd 1 = 9 ∧
    Real.log 2 / (2 * (Real.pi * (2 * (StraightLine.cellWidth (Real.log 16) / 3)) ^ 2))
      = 9 / (128 * Real.pi) ∧
    Real.log 2 / (2 * (Real.pi * (2 * (StraightLine.cellWidth (Real.log 16) / 3) * 9) ^ 2))
      = 1 / (1152 * Real.pi) := by
  refine ⟨RipplesWrite.frame_nine,
    RipplesSize.bit_shift_at_cell _ cell_from_one_word.2, ?_⟩
  obtain ⟨h1, h2⟩ := RipplesWrite.shift_at_nine _ cell_from_one_word.2
  rw [h1, h2]

/-! ## 6. The carrier -/

/-- **Link 6.** One cell a frame (step 1); the bare walk is never faster than light, and reaches
    light's speed only straight along an axis (`Tower`); a state the read keeps walks the bare
    walk. The carrier's mass is `link_carrier_mass`. -/
theorem link_carrier :
    Step1 ∧ Step8 ∧
    (∀ k₁ k₂ k₃ : ℝ, (Real.cos k₁ * Real.cos k₂ * Real.cos k₃) ^ 2 ≠ 1 →
      Tower.speedSquared k₁ k₂ k₃ ≤ 1) ∧
    (∀ (S : Spin Read.Vec) (r : Fin 3) (e : ℝ) (ψ : Site → Read.Vec),
      (∀ x i, run S (frame r) ψ x i
        = Read.dot ClosedGroup.colour (run S (frame r) ψ x) * ClosedGroup.colour i) →
      travelThenRead S r (siteRead ClosedGroup.colour e) ψ = run S (frame r) ψ ∧
        Reach (run S (frame r)) (fun _ => 2)) :=
  ⟨step1_one_cell_per_frame, step8_speeds, Tower.never_faster_than_one,
    fun S r e ψ h => ⟨(ClosedGroup.kept_frame_one_cell S r _ e ψ h).1,
      (ClosedGroup.kept_frame_one_cell S r _ e ψ h).2.1⟩⟩

/-- **The beat's whole turn is the read law's sum**: the same fifteen hops. -/
theorem Phi_eq_G (k : Axis → ℝ) : Phi k = ReadLaw.G k := by
  rw [← ReadLaw.law_is_subs]
  simp only [Phi, cum, beat_take_fifteen, OrderBlind.subs, ReadLaw.hopTurn, gturn, List.map_cons,
    List.map_nil, List.sum_cons, List.sum_nil]

/-- **The carrier has mass exactly where the thirds hold.** At every strength in `(0, 1]` the compounded leak
    (`CompoundKeep.Kb`) is not zero exactly where the beat turns, `Phi k ≠ 0`, the hypothesis of step 3. -/
theorem massive_iff_turns (lam : ℝ) (hl0 : 0 < lam) (hl1 : lam ≤ 1) (k : Axis → ℝ) :
    CompoundKeep.Kb lam k ≠ 0 ↔ Phi k ≠ 0 := by
  rw [Ne, Ne, CompoundKeep.Kb_zero_iff lam hl0 hl1 k, Phi_eq_G, ReadLaw.law_zero_iff]

/-- **Every massive carrier writes in thirds.** Step 3's `Phi k ≠ 0` is discharged by the carrier's mass. -/
theorem massive_writes_thirds (lam : ℝ) (hl0 : 0 < lam) (hl1 : lam ≤ 1) (k : Axis → ℝ)
    (hm : CompoundKeep.Kb lam k ≠ 0) :
    written k 0 = 0 ∧ written k 1 = 1 / 3 ∧ written k 2 = 2 / 3 ∧ written k 3 = 1 :=
  write_rule k ((massive_iff_turns lam hl0 hl1 k).mp hm)

/-- **Light is the origin.** The corner that does not turn carries no mass, at every strength. -/
theorem light_massless (lam : ℝ) (hl0 : 0 < lam) (hl1 : lam ≤ 1) :
    CompoundKeep.Kb lam (Forced.corner fun _ => false) = 0 := by
  rw [CompoundKeep.Kb_zero_iff lam hl0 hl1]
  intro a
  simp [Forced.corner]

/-- **Every other corner is massive.** -/
theorem corners_massive (lam : ℝ) (hl0 : 0 < lam) (hl1 : lam ≤ 1) (n : Axis → Bool)
    (hn : n ≠ fun _ => false) : CompoundKeep.Kb lam (Forced.corner n) ≠ 0 :=
  (massive_iff_turns lam hl0 hl1 _).mpr (Forced.corner_turns n (Forced.pis_ne_zero_of_ne n hn))

/-- **A hop's keep at full strength is the colour axis's keep** (`ReadLeak.hop_keep`, link 3). -/
theorem hop_factor_is_keep (k : Fin 3 → ℝ) (t : Fin 3 × ℕ) :
    CompoundKeep.hopFactor 1 k t
      = Real.cos ((t.2 : ℝ) * k t.1 / 2) ^ 2
        + ClosedGroup.colour t.1 ^ 2 * Real.sin ((t.2 : ℝ) * k t.1 / 2) ^ 2 := by
  rw [kept_is_colour_third]
  unfold CompoundKeep.hopFactor
  ring

/-- **The carrier's mass, from the read.** At every strength in `(0, 1]`: `0 ≤ K_b < 1`; `K_b = 0` exactly at the
    origin; `K_b ≠ 0` exactly where the beat turns; `K_b` the same on the turned axes, as `Phi` is on the turned
    colours; and `K_b` under its first order `λ G / 3`. -/
theorem link_carrier_mass :
    ∀ lam : ℝ, 0 < lam → lam ≤ 1 → ∀ k : Axis → ℝ,
      (0 ≤ CompoundKeep.Kb lam k ∧ CompoundKeep.Kb lam k < 1) ∧
      (CompoundKeep.Kb lam k = 0 ↔ ∀ a, Real.cos (k a) = 1) ∧
      (CompoundKeep.Kb lam k ≠ 0 ↔ Phi k ≠ 0) ∧
      CompoundKeep.Kb lam (CompoundKeep.turnK k) = CompoundKeep.Kb lam k ∧ Phi (sigma k) = Phi k ∧
      CompoundKeep.Kb lam k ≤ lam * ReadLaw.G k / 3 :=
  fun lam hl0 hl1 k =>
    ⟨⟨CompoundKeep.Kb_nonneg lam hl0.le hl1 k, CompoundKeep.Kb_lt_one lam hl0.le hl1 k⟩,
      CompoundKeep.Kb_zero_iff lam hl0 hl1 k, massive_iff_turns lam hl0 hl1 k,
      CompoundKeep.Kb_turn lam k, Phi_sigma k, CompoundKeep.Kb_le_first_order lam hl0.le hl1 k⟩

/-- **A state the read keeps walks the bare walk, one cell a frame**, for every spin rule and every state
    (`ClosedGroup.kept_frame_one_cell`). The electron's state on the carrier is unbound (44). -/
theorem kept_one_cell (S : Spin Read.Vec) (ψ : Site → Read.Vec)
    (hk : ∀ r : Fin 3, ∀ x i, run S (frame r) ψ x i
      = Read.dot ClosedGroup.colour (run S (frame r) ψ x) * ClosedGroup.colour i) (r : Fin 3) (e : ℝ) :
    travelThenRead S r (siteRead ClosedGroup.colour e) ψ = run S (frame r) ψ ∧
      Reach (run S (frame r)) (fun _ => 2) :=
  (link_carrier.2.2.2) S r e ψ (hk r)

/-! ## 7. Matter -/

/-- **A word's charge is what its read place has written.** Six times the charge is six times the
    baryon bit plus the group's written share at the word's step count, less one. -/
theorem charge_is_written (k : Axis → ℝ) (hk : Phi k ≠ 0) (w : Word) :
    (charge6 w : ℝ) = 6 * ((w.2.2.2.1.toNat : ℝ) + written k (stepCount w) - 1) :=
  charge_is_read_place k hk w

/-- **Link 7.** Antimatter (step 4 and CPT), the excess (step 5), the sixteen and their reading
    (step 6, `Forced`), three copies on three classes (`ForcedThree` on the walk's own turns), one
    read of rank one, and strong CP. -/
theorem link_matter :
    Step4 ∧ Step5 ∧ Step6 ∧
    (∀ {G : Type} [Group G] (θ : G →* G) (F U : G),
      θ F⁻¹ = F → θ U⁻¹ = U → θ (U * F)⁻¹ = F * U) ∧
    Fintype.card {w : Word // Allowed w} = 16 ∧
    (∀ bs : List Bool, bs.length = 16 →
      (Forced.qnList bs : Multiset (ℤ × ℤ)) = Forced.smGen → bs = Forced.forcedL Forced.table) ∧
    (∀ (q₁ q₂ q₃ : ℤ) (j : Fin 3),
      Drive.frame Drive.walkTurn (q₁ + (j : ℤ) * 32) (q₂ + (j : ℤ) * 32) (q₃ + (j : ℤ) * 32)
        = Drive.frame Drive.walkTurn q₁ q₂ q₃) ∧
    (∀ (z r : ℤ) (p : Drive.Site),
      Drive.shiftFn (3 * z) (ForcedThree.classPlace r p)
        = ForcedThree.classPlace r (Drive.shiftFn z p)) ∧
    (∀ r : ℤ, Function.Injective (ForcedThree.classPlace r)) ∧
    (∀ (Γ : ℂ), Γ ≠ 0 → ∀ l : ℕ, (Locks.rate Γ l).rank = 1) ∧
    (∀ {k : Type} [Fintype k] [DecidableEq k] (Mu Md : Matrix k k ℂ),
      Mu.PosSemidef → Md.PosSemidef → Complex.arg (Mu * Md).det = 0) :=
  ⟨step4_frame_read_backward, step5_no_change_no_matter, step6_sixteen,
    fun θ F U hF hU => Locks.antiparticle_frame θ F U hF hU, Tower.sixteen,
    fun bs hl h => Forced.reading_forced_sm bs hl h,
    fun q₁ q₂ q₃ j => ForcedThree.three_copies Drive.walk_adds Drive.walk_period32 q₁ q₂ q₃ j,
    ForcedThree.step_three_is_the_walk_on_a_class, ForcedThree.classPlace_injective,
    fun Γ hΓ l => Locks.rate_rank_one Γ hΓ l,
    fun Mu Md hu hd => StrongCP.two_sectors Mu Md hu hd⟩

/-- The neutrino mass of the rule's pattern `v`: the lightest times `Locks.ruleMass v`. -/
def nuMass {m : Measured} {e : EngineRead} (o : Owed m e) (v : ℝ) : ℝ := o.m1 * Locks.ruleMass v

/-- **The neutrino masses and gaps under the rule.** At `v = -1, 0, 1/sqrt 3` the masses are `m1`, `4 m1` and
    `(12 + 6 sqrt 3) m1`, and the ratio of the squared-mass gaps is `((12 + 6 sqrt 3)^2 - 1) / 15`, between `33.36` and
    `33.362`. Which neutrino takes which pattern is owed (118, `Owed.weak_light`). -/
theorem neutrino_gaps (m : Measured) {e : EngineRead} (o : Owed m e) :
    nuMass o (-1) = o.m1 ∧ nuMass o 0 = 4 * o.m1 ∧ nuMass o (1 / Real.sqrt 3) = (12 + 6 * Real.sqrt 3) * o.m1 ∧
    (nuMass o (1 / Real.sqrt 3) ^ 2 - nuMass o (-1) ^ 2) / (nuMass o 0 ^ 2 - nuMass o (-1) ^ 2) = Locks.gapRatio ∧
      33.36 < Locks.gapRatio ∧ Locks.gapRatio < 33.362 := by
  have hc2 : o.m1 ^ 2 ≠ 0 := by have := m.rhoQ_pos; rw [o.m1_link]; positivity
  refine ⟨?_, ?_, ?_, ?_, Locks.gapRatio_bounds⟩
  · rw [nuMass, Locks.rule_lightest]; ring
  · rw [nuMass, Locks.rule_second]; ring
  · rw [nuMass, Locks.rule_third]; ring
  · rw [nuMass, nuMass, nuMass, Locks.rule_lightest, Locks.rule_second, Locks.rule_third, Locks.gapRatio,
      mul_pow, mul_pow, mul_pow, ← mul_sub, ← mul_sub, mul_div_mul_left _ _ hc2]
    norm_num

/-! ## 8. The couplings and the dark ratio, from the whole -/

/-- **The colour coupling carries the third.** On colour's axis the first-order coupling is
    `(1 - 1/3) θ^2 / 4 = θ^2 / 6`: the `1 - 1/3` is the colour axis's square (link 3). -/
theorem colour_coupling_third (a : Fin 3) (θ : ℝ) :
    ForceWhole.coupling ClosedGroup.colour a θ = (1 - ClosedGroup.colour a ^ 2) * θ ^ 2 / 4 ∧
      ForceWhole.coupling ClosedGroup.colour a θ = θ ^ 2 / 6 :=
  ⟨rfl, ForceWhole.colour_coupling a θ⟩

/-- **The unified coupling at the cell, from holonomics.** `g^2 = 1/2`, `1/alpha_U = 8 pi`, and the
    act's angle squared is `3`. -/
theorem force_coupling (r : Ruled) :
    ForceWhole.coupling ClosedGroup.colour 0 r.actAngle = 1 / 2 ∧
      4 * Real.pi / ForceWhole.coupling ClosedGroup.colour 0 r.actAngle = 8 * Real.pi ∧
      r.actAngle ^ 2 = 3 := by
  have h := ForceWholeJoin.chain_first_order 0 1 r.actAngle (by rw [one_mul]; exact r.act_fills)
  rw [one_mul] at h
  exact h

/-- **Light's coupling, from holonomics.** `e^2 = 3/16 = (1/2)(3/8)`. -/
theorem light_coupling (r : Ruled) : r.lightCoupling = 3 / 16 ∧ r.lightCoupling = 1 / 2 * (3 / 8) :=
  ForceWhole.light_whole r.lightCoupling _ (fun _ _ => rfl) r.light_whole

/-- **The dark ratio is one over light's coupling.** `1 / e^2 = 16/3`, the sixteen's squared
    charge over the proton's, and the dark matter per baryon (`Locks.dark_to_baryon`). -/
theorem dark_is_light_inverse (r : Ruled) :
    1 / r.lightCoupling = 16 / 3 ∧ 1 / r.lightCoupling = Whole.sumOver (fun q _ => q * q) := by
  rw [(light_coupling r).1, Whole.charge_sq]
  norm_num

/-- **The counts of the whole.** The weak angle `3/8`, the family's share over the force's `2/3`,
    the sixteen balanced, `16/3` of the baryons, and the baryons' share `3/19`. -/
theorem link_whole_counts :
    Whole.sumOver (fun _ t => t * t) / Whole.sumOver (fun q _ => q * q) = 3 / 8 ∧
    (∀ g2 e2 y2 : ℚ, g2 * Whole.sumOver (fun _ t => t * t) = 1 →
      e2 * Whole.sumOver (fun q _ => q * q) = 1 → 3 * y2 = 1 →
      y2 / g2 = 2 / 3 ∧ 1 / e2 = 16 / 3) ∧
    (Locks.total (fun q _ _ => q) = 0 ∧ Locks.total (fun _ x _ => x) = 0 ∧
      Locks.total (fun q _ _ => q * q) = Locks.total (fun _ _ _ => 1) / 3) ∧
    (1 : ℚ) / (1 + 16 / 3) = 3 / 19 :=
  ⟨Whole.weak_angle, Whole.shares, Locks.sixteen_balanced, Locks.baryon_share⟩

/-! ## 9. The drive -/

/-- **Link 9.** On the walk's own turns: the drive picks the frame, the setting three is the
    lattice three times finer, and a contact turns the walk exactly when its kick is proportional
    to the mode. -/
theorem link_drive :
    (∀ m₁ m₂ m₃ k₁ k₂ k₃ : ℤ, Drive.driven Drive.walkTurn m₁ m₂ m₃ k₁ k₂ k₃
      = Drive.frame Drive.walkTurn (m₁ * k₁) (m₂ * k₂) (m₃ * k₃)) ∧
    (∀ k₁ k₂ k₃ : ℤ, Drive.frame Drive.walkTurn (3 * k₁) (3 * k₂) (3 * k₃)
      = Drive.driven Drive.walkTurn 3 3 3 k₁ k₂ k₃) ∧
    (∀ m₁ m₂ m₃ k₁ k₂ k₃ : ℤ,
      Drive.frame Drive.walkTurn (k₁ + (m₁ - 1) * k₁) (k₂ + (m₂ - 1) * k₂) (k₃ + (m₃ - 1) * k₃)
        = Drive.driven Drive.walkTurn m₁ m₂ m₃ k₁ k₂ k₃) ∧
    Step10 :=
  ⟨Drive.driven_frame_scaled_mode Drive.walk_adds, ForcedThree.tripled_is_driven Drive.walk_adds,
    ForcedThree.kick_proportional_is_turn Drive.walk_adds, step10_speed_limit_is_a_setting⟩

/-! ## 9b. Where a record is written -/

/-- **Link 9b.** A read that does not change writes nothing (step 5); after a change of the read's axis
    from `n` to `n'` with `(n . n')^2 < 1` and width `0 ≤ e < 1`, the record kept whole is the one written
    along `n'` at the change, a record written along `n` keeps `c + e^m (1 - c)` and its part across `n'`
    fades, and the change acts at every site (`WriteWhere.record_at_the_change`). -/
theorem link_write_where :
    (∀ (S : Spin Read.Vec) (n : Read.Vec), Read.dot n n = 1 → ∀ (e : ℝ) (ψ0 : Site → Read.Vec),
      (∀ x, WriteWhere.Along n (ψ0 x)) → siteRead n e ψ0 = ψ0 ∧
        ∀ k, alongAxis n (matterRun (walkFrame S) (fun _ => siteRead n e) ψ0 k)
          = alongAxis n (antiRun (walkFrame S) (fun _ => siteRead n e) ψ0 k)) ∧
    (∀ (n n' : Read.Vec), Read.dot n n = 1 → Read.dot n' n' = 1 → ∀ e : ℝ, 0 ≤ e → e < 1 →
      Read.dot n n' ^ 2 < 1 →
      (∀ (m : ℕ) (b : ℝ), (Read.read n' e)^[m] (b • n') = b • n') ∧
      (∀ m : ℕ, 1 ≤ m → Read.dot n ((Read.read n' e)^[m] n) < 1) ∧
      Filter.Tendsto (fun m : ℕ => Read.dot n ((Read.read n' e)^[m] n) - Read.dot n n' ^ 2)
        Filter.atTop (nhds 0)) :=
  ⟨fun S n hn e ψ0 h0 => ⟨(WriteWhere.still_read_writes_nothing S n hn e ψ0 h0).1,
      (WriteWhere.still_read_writes_nothing S n hn e ψ0 h0).2.2⟩,
    fun n n' hn hn' e he0 he1 hc =>
      ⟨(WriteWhere.record_at_the_change n n' hn hn' e he0 he1 hc).1,
        (WriteWhere.record_at_the_change n n' hn hn' e he0 he1 hc).2.1,
        (WriteWhere.record_at_the_change n n' hn hn' e he0 he1 hc).2.2.2.1⟩⟩

/-! ## 9c. A move of the read's place -/

/-- **Link 9c.** A move of the read's place by one class is a change with `c = 0`: the class vectors `l` and `l + 1`
    are orthogonal, the moved read takes nothing from the old class vector, on the real read the older record keeps
    nothing from the first read on at width zero, and the size is RipplesJoin's `(1 - 0)` times its coefficient over
    `S`, with no term from the older record (`PlaceMove.place_move_is_c_zero`). -/
theorem link_place_move (Γ : ℂ) (l : ℕ) (y S : ℝ) (hS : 0 < S) (hy1 : 64.02 ≤ y) (hy2 : y ≤ 64.05)
    (m : ℕ) (hm : 1 ≤ m) :
    ∑ a : Fin 3, (starRingEnd ℂ) (Locks.omega ^ (l * a.val)) * Locks.omega ^ ((l + 1) * a.val) = 0 ∧
    (Locks.rate Γ (l + 1)).mulVec (fun a => Locks.omega ^ (l * a.val)) = 0 ∧
    Read.dot ClosedGroup.colour ((Read.read PlaceMove.classOneReal 0)^[m] ClosedGroup.colour) = 0 ∧
    -- the ripples' angle: the read commutes with the copies' turn, its axis is a class vector, and a change of the
    -- axis has `c = 0` or `c = 1`
    OwedPay.Commutes (Locks.rate Γ l) ∧
    (∀ u v : Fin 3 → ℂ, v = (Locks.rate Γ l).mulVec u → v ≠ 0 →
      (∀ x, ∃ s : ℂ, (Locks.rate Γ l).mulVec x = s • v) → ∃ l' < 3, v = v 0 • OwedPay.classVec l') ∧
    (∀ l₁ l₂ : ℕ, ∑ a : Fin 3, (starRingEnd ℂ) (OwedPay.classVec l₁ a) * OwedPay.classVec l₂ a = 0 ∨
      ∑ a : Fin 3, (starRingEnd ℂ) (OwedPay.classVec l₁ a) * OwedPay.classVec l₂ a = 3) :=
  let h := PlaceMove.place_move_is_c_zero Γ l y S hS hy1 hy2 m hm
  ⟨h.1, h.2.1, h.2.2.1, OwedPay.rate_commutes Γ l,
    fun u v hv hv0 hrank => (OwedPay.ripples_angle _ (OwedPay.rate_commutes Γ l) u v hv hv0 hrank).1,
    OwedPay.overlap_zero_or_three⟩

/-! ## 11. The seven links of 2026-12-14

Each link chains one file in, with every hypothesis an earlier link proves discharged at the call. -/

/-- The cell, in Planck lengths: a third of the step that holds one word (`cell_from_one_word`). -/
def cellA : ℝ := StraightLine.cellWidth (Real.log 16) / 3

theorem cellA_eq : cellA = 4 * Real.sqrt (Real.log 2) / 3 := by
  unfold cellA; rw [ClosedGroup.cell_of_sixteen]

theorem cellA_sq : cellA ^ 2 = 16 * Real.log 2 / 9 := cell_from_one_word.2

theorem cellA_bounds : 1 < cellA ∧ cellA < 1.2 := by
  rw [cellA_eq]
  have l2a := Real.log_two_gt_d9
  have l2b := Real.log_two_lt_d9
  have h1 : (0.75 : ℝ) < Real.sqrt (Real.log 2) := by
    rw [Real.lt_sqrt (by norm_num)]; linarith
  have h2 : Real.sqrt (Real.log 2) < 0.9 := by
    rw [Real.sqrt_lt' (by norm_num)]; linarith
  constructor <;> linarith

/-- The meeting scale, GeV: `M* = v_u^2 / m1` (`TABLE_ROWS1_NOTE.md` section 1), `m1` in meV. -/
def meeting (m : Measured) {e : EngineRead} (o : Owed m e) : ℝ := m.vu ^ 2 / (o.m1 * 1e-12)

/-- The cell's energy, GeV: the Planck energy over the cell's width. -/
def cellScale (m : Measured) : ℝ := m.planck / cellA

/-- **The meeting scale lies below the cell** (`GaugeCarryPaid.meeting_scale`, with the cell from one word). -/
theorem meeting_window (m : Measured) {e : EngineRead} (o : Owed m e) :
    1.3528e16 < meeting m o ∧ meeting m o < 1.3530e16 ∧ meeting m o ≤ cellScale m := by
  have hM : meeting m o = 174.10 ^ 2 / 2.2404e-12 := by
    unfold meeting; rw [m.vu_value, o.m1_link, m.rhoQ_value]; norm_num
  obtain ⟨h1, h2, _⟩ := GaugeCarryPaid.meeting_scale
  obtain ⟨a1, a2⟩ := cellA_bounds
  rw [hM]
  refine ⟨h1, h2, ?_⟩
  unfold cellScale
  rw [m.planck_value, le_div_iff₀ (by linarith)]
  nlinarith

/-- **The carry with holonomics at and above the breaking only** (`GaugeCarryPaid.carry_paid`, its `hol` taken at
    `Mstar <= mu`, the only scales its proof uses). -/
theorem carry_paid_above (Mstar cell : ℝ) (hle : Mstar ≤ cell) (g : ℝ → ℚ) (s : ℝ → ℚ → ℚ → ℚ)
    (hol : ∀ μ, Mstar ≤ μ → GaugeCarryPaid.WritesWhole (GaugeCarryPaid.act Mstar g s μ)) :
    (∀ μ ∈ Set.Icc Mstar cell, g μ = 1 / 2 ∧ 4 * Real.pi / ((g μ : ℚ) : ℝ) = 8 * Real.pi) ∧
    g Mstar = 1 / 2 ∧ 4 * Real.pi / ((g Mstar : ℚ) : ℝ) = 8 * Real.pi ∧ g Mstar = g cell ∧
    GaugeCarryPaid.oneLoopCoeff g Mstar cell = 0 := by
  have hm : ∀ μ ∈ Set.Icc Mstar cell, ForceWholeCarry.OneMultiplet (GaugeCarryPaid.act Mstar g s μ) (g μ) :=
    fun μ hμ => GaugeCarryPaid.one_multiplet_above Mstar g s μ hμ.1
  have hone : ∀ μ ∈ Set.Icc Mstar cell, Whole.sumOver (GaugeCarryPaid.act Mstar g s μ) = 1 :=
    fun μ hμ => (GaugeCarryPaid.writes_whole_iff _).mp (hol μ hμ.1)
  have hall := ForceWholeCarry.no_run_on (Set.Icc Mstar cell) (GaugeCarryPaid.act Mstar g s) g hm hone
  have h0 := hall Mstar ⟨le_refl _, hle⟩
  have h1 := hall cell ⟨hle, le_refl _⟩
  refine ⟨hall, h0.1, h0.2, by rw [h0.1, h1.1], ?_⟩
  unfold GaugeCarryPaid.oneLoopCoeff
  rw [h0.2, h1.2]
  simp

/-! ### 11a. The gauge carry (`GaugeCarryPaid`) -/

/-- **Link 11a.** With holonomics at every scale (`Ruled.force_whole_every_scale`) and the group broken at the meeting
    scale, `ForceWholeCarry.no_run_on`'s `hm` and `hone` are discharged on `[M*, cell]` (`GaugeCarryPaid.carry_paid`):
    the force's coupling squared is `1/2` and `1 / alpha_U = 8 pi` at every scale of it, the meeting scale's equals the
    cell's, and the one-loop coefficient from `M*` to the cell is zero; `M* <= cell` is `meeting_window`. -/
theorem link_gauge_carry (r : Ruled) (m : Measured) {e : EngineRead} (o : Owed m e) :
    (∀ μ ∈ Set.Icc (meeting m o) (cellScale m), r.forceAt (meeting m o) μ = 1 / 2 ∧
      4 * Real.pi / ((r.forceAt (meeting m o) μ : ℚ) : ℝ) = 8 * Real.pi) ∧
    r.forceAt (meeting m o) (meeting m o) = r.forceAt (meeting m o) (cellScale m) ∧
    GaugeCarryPaid.oneLoopCoeff (r.forceAt (meeting m o)) (meeting m o) (cellScale m) = 0 := by
  obtain ⟨hall, _, _, heq, hb⟩ := carry_paid_above (meeting m o) (cellScale m) (meeting_window m o).2.2
    (r.forceAt (meeting m o)) (r.brokenAt (meeting m o)) (r.force_whole_every_scale (meeting m o))
  exact ⟨hall, heq, hb⟩

/-- **Light's coupling at and above the breaking scale.** `Ruled.light_whole_every_scale` gives `ForceWhole.light_whole`'s
    `hone` at every scale above `v`: light's coupling squared is `3/16 = (1/2)(3/8)` there, and the dark ratio `16/3`. -/
theorem light_above (r : Ruled) (v μ : ℝ) (h : v ≤ μ) :
    r.lightAt v μ = 3 / 16 ∧ r.lightAt v μ = 1 / 2 * (3 / 8) ∧ 1 / r.lightAt v μ = 16 / 3 := by
  obtain ⟨h1, h2⟩ := ForceWhole.light_whole (r.lightAt v μ) (fun q _ => r.lightAt v μ * (q * q))
    (fun _ _ => rfl) (r.light_whole_every_scale v μ h)
  refine ⟨h1, h2, ?_⟩
  rw [h1]; norm_num

/-- **The counts at the meeting scale (vi).** With `8 pi` carried: at `M*` the force's coupling squared is `1/2`
    (`1 / alpha_U = 8 pi`), light's is `3/16`, their ratio the weak angle `3/8`, one over light's the dark ratio `16/3`;
    one copy holds a third of the read's rate at every scale (a count, `ThirdShare.copy_holds_third`); and `8 pi` lies
    within `0.12` of HALF-1's DR-bar `25.2511` (`GaugeCarryPaid.three_sixteens_off`). -/
theorem counts_at_meeting (r : Ruled) (m : Measured) {e : EngineRead} (o : Owed m e) :
    r.forceAt (meeting m o) (meeting m o) = 1 / 2 ∧
    4 * Real.pi / ((r.forceAt (meeting m o) (meeting m o) : ℚ) : ℝ) = 8 * Real.pi ∧
    r.lightAt (meeting m o) (meeting m o) = 3 / 16 ∧
    r.lightAt (meeting m o) (meeting m o) = r.forceAt (meeting m o) (meeting m o) * (3 / 8) ∧
    1 / r.lightAt (meeting m o) (meeting m o) = 16 / 3 ∧
    Whole.sumOver (fun _ t => t * t) / Whole.sumOver (fun q _ => q * q) = 3 / 8 ∧
    (∀ (Γ : ℂ) (l : ℕ) (a : Fin 3), Locks.rate Γ l a a = Γ / 3) ∧
    |(25.2511 : ℝ) - 8 * Real.pi| < 0.12 := by
  have hc := (link_gauge_carry r m o).1 (meeting m o) ⟨le_refl _, (meeting_window m o).2.2⟩
  have hl := light_above r (meeting m o) (meeting m o) (le_refl _)
  refine ⟨hc.1, hc.2, hl.1, by rw [hl.1, hc.1]; norm_num, hl.2.2, Whole.weak_angle,
    ThirdShare.copy_holds_third, (GaugeCarryPaid.three_sixteens_off 6.71 (by norm_num)).2⟩

/-! ### 11b. The neutrino rule's line and member (`NuMember`) -/

/-- **Link 11b.** The rule's lightest needs a unit component against the read; on colour's diagonal no row is the
    lightest, so the rule's line is an axis; a read across an axis that is its own CPT image (step 4's `hU`) at a frame
    `t ≠ 0` runs across the middle axis (H-LINE, `NuMember.rule_line_middle`); the first orbit's member with the read is
    the heavy state; the third orbit's light member reaches the rule's third mass exactly with the read, and against it
    the gap ratio is `0.10` to `0.11`. -/
theorem link_nu_member :
    (∀ v : ℝ, -1 ≤ v → v ≤ 1 → Locks.ruleMass v = 1 → v = -1) ∧
    (∀ a : Fin 3, Locks.ruleMass (NuMember.diagComponent a) ≠ 1 ∧
      Locks.ruleMass (-NuMember.diagComponent a) ≠ 1) ∧
    (∀ (a : Fin 3) (t : ℝ), t ≠ 0 →
      NuOrbits.halfTurn ⁻¹' NuOrbits.plane a t = NuOrbits.plane a t → a = 1) ∧
    1 - NuOrbits.Row.fastWith.v = 0 ∧
    (∀ s : ℝ, s = 1 ∨ s = -1 → (NuMember.third_at s = 12 + 6 * Real.sqrt 3 ↔ s = 1)) ∧
    (0.10 < ((12 - 6 * Real.sqrt 3) ^ 2 - 1) / 15 ∧ ((12 - 6 * Real.sqrt 3) ^ 2 - 1) / 15 < 0.11) :=
  ⟨NuMember.lightest_needs_unit, NuMember.diagonal_no_lightest, NuMember.rule_line_middle,
    NuMember.fast_with_heavy, NuMember.third_rule_iff, NuMember.against_gap⟩

/-! ### 11c. The first frame's fill (`FirstFillRate`) -/

/-- **The fill's deficit is the write rule's.** FirstFillRate's walk deficit `1, 2/3, 1/3` on tier one's three frames is
    one less what a closed group that turns has written after `0, 1, 2` frames (`write_rule`, link 2): the deficit profile,
    a definition in `FirstFillRate.walkDeficit`, is discharged by step 3. Its weight lies in `(9.75, 9.76)`, under line G's
    `10`; the write is whole at frame `9`. -/
theorem link_first_fill (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    (1 - written k 0) * (∫ n in (1 : ℝ)..3, n ^ ((1 : ℝ) / 2))
      + (1 - written k 1) * (∫ n in (3 : ℝ)..6, n ^ ((1 : ℝ) / 2))
      + (1 - written k 2) * (∫ n in (6 : ℝ)..9, n ^ ((1 : ℝ) / 2)) = FirstFillRate.walkDeficit ∧
    (9.75 < FirstFillRate.walkDeficit ∧ FirstFillRate.walkDeficit < 9.76) ∧
    FirstFillRate.walkDeficit < 10 ∧ RipplesWrite.beatEnd 1 = 9 := by
  obtain ⟨h0, h1, h2, _⟩ := write_rule k hk
  refine ⟨?_, FirstFillRate.walk_deficit_window, FirstFillRate.walk_below_lineG_one, RipplesWrite.frame_nine⟩
  rw [h0, h1, h2]; unfold FirstFillRate.walkDeficit; ring

/-- **The fill from the ruled occupation.** With `Ruled.fill_is_record` the heaviest state's deficit on tier one's
    frames is `1, 2/3, 1/3`, and its weight is `FirstFillRate.walkDeficit`, `9.754`. -/
theorem fill_ruled (r : Ruled) :
    r.fillDeficit 0 = 1 ∧ r.fillDeficit 1 = 2 / 3 ∧ r.fillDeficit 2 = 1 / 3 ∧
    r.fillDeficit 0 * (∫ n in (1 : ℝ)..3, n ^ ((1 : ℝ) / 2))
      + r.fillDeficit 1 * (∫ n in (3 : ℝ)..6, n ^ ((1 : ℝ) / 2))
      + r.fillDeficit 2 * (∫ n in (6 : ℝ)..9, n ^ ((1 : ℝ) / 2)) = FirstFillRate.walkDeficit := by
  obtain ⟨k, hk, hf⟩ := r.fill_is_record
  obtain ⟨h0, h1, h2, _⟩ := write_rule k hk
  have e0 : r.fillDeficit 0 = 1 := by rw [hf]; have := h0; unfold written at this; rw [this]; norm_num
  have e1 : r.fillDeficit 1 = 2 / 3 := by rw [hf]; have := h1; unfold written at this; rw [this]; norm_num
  have e2 : r.fillDeficit 2 = 1 / 3 := by rw [hf]; have := h2; unfold written at this; rw [this]; norm_num
  refine ⟨e0, e1, e2, ?_⟩
  rw [e0, e1, e2]; unfold FirstFillRate.walkDeficit; ring

/-- **The expansion per frame at the cell** (`FirstFillRate.expansion_per_frame`, `a` the cell from one word). -/
theorem expansion_at_cell (h n M : ℝ) (hh : 0 < h) (hn : 0 < n) (hM : 0 < M) :
    (h * (M / Real.sqrt (2 * h * cellA * n)) ^ 2 / M) * (cellA / M) = 1 / (2 * n) :=
  FirstFillRate.expansion_per_frame h cellA n M hh (by linarith [cellA_bounds.1]) hn hM

/-! ### 11d. A move of the place and the fill (ii) -/

/-- The occupation the class-`l` state holds when copy `a` holds `occ a`: each copy weighted by its share in the class
    vector (`ThirdShare.class_weight_third`). -/
def classOccupation (l : ℕ) (occ : Fin 3 → ℝ) : ℝ :=
  ∑ a : Fin 3, Complex.normSq (Locks.omega ^ (l * a.val) / ((Real.sqrt 3 : ℝ) : ℂ)) * occ a

/-- Every class state holds the copies' mean. -/
theorem class_occupation_mean (l : ℕ) (occ : Fin 3 → ℝ) :
    classOccupation l occ = (occ 0 + occ 1 + occ 2) / 3 := by
  unfold classOccupation
  rw [Fin.sum_univ_three]
  simp only [ThirdShare.class_weight_third]
  ring

/-- **A move of the place does not touch an occupation held copy by copy (ii).** The class state the read is on holds
    the same occupation at every place: a move `l -> m` changes nothing in it. With the copies alike (the walk's frame is
    the same on the three copies, `ForcedThree.three_copies`, link 7) the class state holds each copy's occupation, so
    at every frame and every place the heaviest state holds the fill's `1 - written k t`, and the fill's weight `9.754`
    does not depend on where the place is. What a move does reach is a record along one class vector, the read's own
    axis: it keeps share `0` (`link_place_move`, `RipplesEpoch.move_kills`). -/
theorem move_keeps_fill :
    (∀ (l m : ℕ) (occ : Fin 3 → ℝ), classOccupation l occ = classOccupation m occ) ∧
    (∀ (l : ℕ) (x : ℝ), classOccupation l (fun _ => x) = x) ∧
    (∀ (k : Axis → ℝ) (place : ℕ → ℕ) (t : ℕ),
      classOccupation (place t) (fun _ => 1 - written k t) = 1 - written k t) := by
  refine ⟨fun l m occ => by rw [class_occupation_mean, class_occupation_mean],
    fun l x => by rw [class_occupation_mean]; ring, fun k place t => by rw [class_occupation_mean]; ring⟩

/-! ### 11e. Which write the sky keeps (`RipplesEpoch`) -/

/-- **Link 11e.** The place's move has `c = 0` on the record's real axes (`PlaceMove.real_class_axes`): it discharges
    `RipplesEpoch.move_kills`'s `hc` and `kept_is_last_c`'s `hc`, so the size standing after a move is that move's write,
    the first frame's record included in what is dropped. The epoch: `RipplesEpoch.epoch_window`'s `ha` is the cell from
    one word and its `hC1`, `hC2` are `RipplesJoin.join_coeff_window` at the measured pivot; with the measured size the
    last move lies at `21330 < t < 21480` frames. A steady place keeps no whole write. -/
theorem link_ripples_epoch (m : Measured) :
    (∀ mm : ℕ, 1 ≤ mm →
      Read.dot ClosedGroup.colour ((Read.read PlaceMove.classOneReal 0)^[mm] ClosedGroup.colour) = 0) ∧
    (∀ (A : ℝ → ℝ) (A0 : ℝ) (t : ℕ → ℝ) (k : ℕ),
      RipplesEpoch.standing A (Read.dot ClosedGroup.colour PlaceMove.classOneReal ^ 2) A0 t (k + 1) = A (t k)) ∧
    (21330 < m.epoch ∧ m.epoch < 21480) ∧
    (∀ (g : ℝ), 0 < g → ∀ k : ℕ, ¬ RipplesEpoch.wholeAt (g + k * g) ≤ g + (k + 1) * g) := by
  have hc0 := PlaceMove.real_class_axes.2.2
  refine ⟨fun mm hmm => RipplesEpoch.move_kills _ _ hc0 mm hmm,
    fun A A0 t k => RipplesEpoch.kept_is_last_c A _ A0 t k (by rw [hc0]; norm_num), ?_,
    RipplesEpoch.steady_never_whole⟩
  obtain ⟨c1, c2⟩ := RipplesJoin.join_coeff_window m.pivotY m.pivotY_window.1 m.pivotY_window.2
  have hs := m.epoch_size
  rw [m.amplitude_value] at hs
  exact RipplesEpoch.epoch_window m.epoch _ _ m.epoch_pos cellA_sq c1 c2 hs

/-! ### 11f. Light's share of the electron's whole deficit against the frame (`HandEpoch`) -/

/-- Light's share of the electron's whole one-loop deficit, `(3/16) X_0`, `X_0 = 0.0213699295377` per unit of `e^2`
    (HAND-5, run). It is not the record's hand: the record's hand is the difference of light's price and the electron's
    (`link_hand`, `diff_hand_numbers`). It is kept because PLACE-MOVE-1 and HandEpoch read the turn at this size. -/
def x0LightShare : ℝ := 3 / 16 * 0.0213699295377

/-- **Link 11f, at the electron's whole deficit.** `HandEpoch.hand_is_light_share`'s `hg` and `he` are discharged at every
    scale above the breaking scale by holonomics there (`light_above`, the force's `1/2` from `Whole.isospin_sq`), and
    `hand_steady`'s `he` likewise: light's share of `X_0` is `(3/16) X_0` at every scale at and above the breaking scale, at
    the walk's strength `1` held at every scale (the price HAND-5's at `lambda = 1`, a constant function: what holds the
    strength is owed, 44 with HAND-8).
    A turn of that size moves the place every `128.00` to `128.01` frames, meets `nu / (2 t)` at frame `64.00` to `64.01`,
    and past `21330` is more than `333` times `nu / (2 t)`. The record's hand is `link_hand`. -/
theorem link_x0_share (r : Ruled) (v : ℝ) :
    (∀ μ, v ≤ μ → (r.lightAt v μ : ℝ) * 0.0213699295377 = x0LightShare) ∧
    (∀ μ ν, v ≤ μ → v ≤ ν →
      ((r.lightAt v μ : ℚ) : ℝ) * 0.0213699295377 = ((r.lightAt v ν : ℚ) : ℝ) * 0.0213699295377) ∧
    ((0.0040068 : ℝ) < x0LightShare ∧ x0LightShare < 0.0040069) ∧
    ((128.00 : ℝ) < 0.5129 / x0LightShare ∧ 0.5129 / x0LightShare < 128.01) ∧
    ((64.00 : ℝ) < 0.5129 / (2 * x0LightShare) ∧ 0.5129 / (2 * x0LightShare) < 64.01) ∧
    (∀ t : ℝ, 21330 < t → 333 * (0.5129 / (2 * t)) < x0LightShare) := by
  have hshare : ∀ μ, v ≤ μ → (r.lightAt v μ : ℝ) * 0.0213699295377 = x0LightShare := by
    intro μ hμ
    have hg : (1 / 2 : ℚ) * Whole.sumOver (fun _ t => t * t) = 1 := by rw [Whole.isospin_sq]; norm_num
    have he : r.lightAt v μ * Whole.sumOver (fun q _ => q * q) = 1 := by
      have e := ForceWhole.sumOver_form (r.lightAt v μ) (fun q _ => q * q)
      beta_reduce at e
      rw [← e]; exact r.light_whole_every_scale v μ hμ
    rw [HandEpoch.hand_is_light_share (1 / 2) (r.lightAt v μ) _ hg he]; rfl
  refine ⟨hshare, fun μ ν hμ hν => ?_, HandEpoch.hand_number, HandEpoch.gap_number, HandEpoch.meets_frame,
    HandEpoch.fails_at_join_epoch⟩
  exact HandEpoch.hand_steady (Set.Ici v) (fun μ => ((r.lightAt v μ : ℚ) : ℝ)) (fun _ => 0.0213699295377)
    (fun t ht => by show ((r.lightAt v t : ℚ) : ℝ) = 3 / 16; rw [(light_above r v t ht).1]; norm_num) 0.0213699295377 (fun _ _ => rfl) μ ν hμ hν

/-! ### 11g. The light families (`LightFamilies`), and 11h, the partners (`PartnerScale`, ruled 2026-12-14) -/

/-- **Link 11g.** Stated for every value: a light level scales as the turn squared and the ratio of two does not move
    (one light scale); a tie of two copies' phases gives a light level no share; the even ladder's variance is `35/12`
    and its levels at `y` and `-y` are one; one Hermitian form for the up and down words gives no mixing between levels. -/
theorem link_light_families :
    (∀ (θ h : Fin 6 → ℝ) (μ Γ ε : ℝ), ε ≠ 0 →
      LightFamilies.level (fun J => ε * θ J) h (ε * μ) Γ = ε ^ 2 * LightFamilies.level θ h μ Γ) ∧
    (∀ (θ h : Fin 6 → ℝ) (μ₁ μ₂ Γ ε : ℝ), ε ≠ 0 →
      LightFamilies.level (fun J => ε * θ J) h (ε * μ₁) Γ / LightFamilies.level (fun J => ε * θ J) h (ε * μ₂) Γ =
        LightFamilies.level θ h μ₁ Γ / LightFamilies.level θ h μ₂ Γ) ∧
    ((∑ J ∈ Finset.range 6, ((J : ℝ) - 5 / 2) ^ 2) / 6 = 35 / 12) ∧
    (∀ y : ℝ, (∑ J ∈ Finset.range 6, 1 / (((J : ℝ) - 5 / 2) - (-y)) ^ 2)
      = ∑ J ∈ Finset.range 6, 1 / (((J : ℝ) - 5 / 2) - y) ^ 2) :=
  ⟨fun θ h μ Γ ε hε => LightFamilies.level_scale θ h μ Γ ε hε,
    fun θ h μ₁ μ₂ Γ ε hε => LightFamilies.level_ratio_scale θ h μ₁ μ₂ Γ ε hε,
    LightFamilies.ladder_var.1, LightFamilies.ladder_pair⟩

/-- **Link 11h, the partners' soft terms (`PartnerScale`), ruled 2026-12-14.** With `Ruled.soft_hold` every leg's
    one-loop anomalous dimension is zero above the meeting scale; the gauge parts are positive (`legC_pos`), which
    discharges `finite_trilinear`'s `hc` and `sum_rule`'s `hp`. The trilinear does not run exactly at `A = -M`; with it, a
    leg's scalar mass does not run exactly on the sum rule `sigma = M^2`; with `b = 0` the gaugino mass holds; and the sum
    rule fixes the sum only, every split of the vertex meets it: the split spectrum is owed (SPLIT-SPECTRUM-1). -/
theorem link_partner_scale (r : Ruled) (A M g2 : ℝ) :
    (PartnerScale.betaTrilinear r.legYukawa legC A M = 0 ↔ A = -M) ∧
    (∀ (p : Fin 3) (sigma : ℝ), PartnerScale.betaScalar r.legYukawa legC p sigma (-M) M = 0 ↔ sigma = M ^ 2) ∧
    (PartnerScale.betaGaugino 0 g2 M = 0 ∧ PartnerScale.betaTrilinear r.legYukawa legC (-M) M = 0 ∧
      ∀ p, PartnerScale.betaScalar r.legYukawa legC p (M ^ 2) (-M) M = 0) ∧
    (∀ s : ℝ, s * M ^ 2 + s * M ^ 2 + (1 - 2 * s) * M ^ 2 = M ^ 2) := by
  have hc : (∑ p, legC p) ≠ 0 := by simp [legC, Fin.sum_univ_three]; norm_num
  exact ⟨PartnerScale.finite_trilinear _ _ r.soft_hold hc A M,
    fun p sigma => PartnerScale.sum_rule _ _ r.soft_hold p (legC_pos p).ne' sigma M,
    PartnerScale.finite_boundary _ _ r.soft_hold g2 M, fun s => PartnerScale.split_free s M⟩

/-! ## 12. What the combination gives -/

/-- H0's temperature at frame `n`: `T(n) = M_Pl / sqrt (2 h a n)`. -/
def T0 (M h a n : ℝ) : ℝ := M / Real.sqrt (2 * h * a * n)

/-- `T` falls with the frame. -/
theorem T0_falls (M h a n n' : ℝ) (hM : 0 < M) (hh : 0 < h) (ha : 0 < a) (hn : 0 < n) (hnn : n < n') :
    T0 M h a n' < T0 M h a n := by
  unfold T0
  have h1 : 0 < Real.sqrt (2 * h * a * n) := Real.sqrt_pos.mpr (by positivity)
  have h2 : Real.sqrt (2 * h * a * n) < Real.sqrt (2 * h * a * n') :=
    Real.sqrt_lt_sqrt (by positivity) (by nlinarith [mul_pos (mul_pos hh ha) (sub_pos.mpr hnn)])
  exact div_lt_div_of_pos_left hM h1 h2

/-- **(i) The order of events.** Under H0 at the cell, with `h >= 25` (the record's `h = 25.1067`), every frame past
    `21330`, so the epoch, the place's last move, and its whole frame `3 t`, is at a temperature below the meeting scale:
    the sky's kept write lies after the unified group breaks. The size standing after the last move is that move's write,
    whatever stood before, the first frame's record included (`link_ripples_epoch`). -/
theorem order_of_events (m : Measured) {e : EngineRead} (o : Owed m e) (h : ℝ) (hh : 25 ≤ h) :
    (∀ t : ℝ, 21330 < t → T0 m.planck h cellA t < meeting m o) ∧
    T0 m.planck h cellA m.epoch < meeting m o ∧ T0 m.planck h cellA (3 * m.epoch) < meeting m o := by
  have key : ∀ t : ℝ, 21330 < t → T0 m.planck h cellA t < meeting m o := by
    intro t ht
    obtain ⟨a1, _⟩ := cellA_bounds
    obtain ⟨hM1, _, _⟩ := meeting_window m o
    unfold T0
    have hx : (1000000 : ℝ) < 2 * h * cellA * t := by
      have e1 : (50 : ℝ) ≤ 2 * h := by linarith
      have e2 : (50 : ℝ) < 2 * h * cellA := by nlinarith
      nlinarith
    have hs : (1000 : ℝ) < Real.sqrt (2 * h * cellA * t) := by
      rw [Real.lt_sqrt (by norm_num)]; linarith
    rw [m.planck_value, div_lt_iff₀ (by linarith)]
    nlinarith
  have he := (link_ripples_epoch m).2.2.1
  exact ⟨key, key _ he.1, key _ (by linarith [he.1])⟩

/-- **(iii) One function read by two rows.** Light's share of the electron's whole deficit, `(3/16) X_0`, is `21` to `22`
    times the turn the measured charm-over-top asks of the six-spin form (`1.88e-4`, box of 21 at strength `1/2`,
    `LIGHT_FAMILIES_NOTE.md`); at every frame past `21330` the ripples allow a hand under `1.21e-5`, more than `15` times
    under that turn, so no frame past `21330` takes both; with that turn the place moves every `2728` frames, under the
    `34640` frames from the last move to the join's frame `56120`; and `36 pi^2 ((3/16) X_0)^2`, the light levels'
    numerator over `c_k / Gamma_h^2`, lies in `(5.70e-3, 5.71e-3)`. -/
theorem hand_two_rows :
    (21 * (1.88e-4 : ℝ) < x0LightShare ∧ x0LightShare < 22 * 1.88e-4) ∧
    (∀ t : ℝ, 21330 < t → 0.5129 / (2 * t) < (1.21e-5 : ℝ)) ∧
    15 * (1.21e-5 : ℝ) < 1.88e-4 ∧
    (∀ t eps : ℝ, 21330 < t → eps ≤ 0.5129 / (2 * t) → eps ≠ 1.88e-4) ∧
    (0.5129 / (1.88e-4 : ℝ) < 2729 ∧ (2729 : ℝ) < 56120 - 21480) ∧
    (5.70e-3 < 36 * Real.pi ^ 2 * x0LightShare ^ 2 ∧ 36 * Real.pi ^ 2 * x0LightShare ^ 2 < 5.71e-3) := by
  have hb : ∀ t : ℝ, 21330 < t → 0.5129 / (2 * t) < (1.21e-5 : ℝ) := by
    intro t ht
    have : 0.5129 / (2 * t) < 0.5129 / (2 * 21330) :=
      div_lt_div_of_pos_left (by norm_num) (by norm_num) (by linarith)
    have h3 : (0.5129 : ℝ) / (2 * 21330) < 1.21e-5 := by norm_num
    linarith
  have p1 := Real.pi_gt_d6
  have p2 := Real.pi_lt_d6
  have hp1 : (3.141592 : ℝ) ^ 2 < Real.pi ^ 2 := by nlinarith
  have hp2 : Real.pi ^ 2 < (3.141593 : ℝ) ^ 2 := by nlinarith
  refine ⟨⟨by unfold x0LightShare; norm_num, by unfold x0LightShare; norm_num⟩, hb, by norm_num, ?_, ?_, ?_⟩
  · intro t eps ht he h
    have := hb t ht
    rw [h] at he
    linarith
  · constructor
    · rw [div_lt_iff₀ (by norm_num)]; norm_num
    · norm_num
  · unfold x0LightShare; constructor <;> nlinarith

/-- The hand at the place's last move: light's share of HAND-6's price difference at the strength there. -/
def epochHand {m : Measured} {e : EngineRead} (o : Owed m e) : ℝ := o.share * |dLin o.strength|

theorem share_pos {m : Measured} {e : EngineRead} (o : Owed m e) : 0.0982 < o.share := by
  have h1 := o.share_range.1
  rw [m.alphaInvMZ_value] at h1
  have hp := Real.pi_gt_d4
  have : (0.0982 : ℝ) < 4 * Real.pi / 127.95 := by rw [lt_div_iff₀ (by norm_num)]; linarith
  linarith

/-- **The hand at the last move is positive**: with no difference the gap would be zero. -/
theorem epochHand_pos {m : Measured} {e : EngineRead} (o : Owed m e) : 0 < epochHand o := by
  have hs0 : 0 < o.share := by linarith [share_pos o]
  rcases (abs_nonneg (dLin o.strength)).lt_or_eq with h | h
  · exact mul_pos hs0 h
  · exfalso
    have hw := o.last_write_whole
    rw [← h, mul_zero, div_zero] at hw
    linarith [m.epoch_pos]

/-- The owed field in PLACE-MOVE-1's numbers. -/
theorem last_write_gap {m : Measured} {e : EngineRead} (o : Owed m e) : 2 * m.epoch ≤ 0.5129 / epochHand o := by
  have hw := o.last_write_whole
  rw [e.nu_value] at hw
  exact hw

/-- **(iii), the hand at the epoch, from `Owed`.** The hand at the place's last move is under `1.21e-5`
    (`RipplesEpoch.hand_at_epoch_number`, its frame from the measured size), more than `333` times under light's share of
    the electron's whole deficit, `(3/16) X_0` (the record's hand is `hand_at_last_move_diff`), and with light's coupling
    anywhere down to the measured `1 / 127.95` and the price at `X_0` it is more than `172` times under that. -/
theorem hand_at_last_move (m : Measured) {e : EngineRead} (o : Owed m e) :
    epochHand o < 1.21e-5 ∧ 333 * epochHand o < x0LightShare ∧
    (∀ e2 : ℝ, 4 * Real.pi / m.alphaInvMZ ≤ e2 → 172 * epochHand o < e2 * 0.0213699295377) := by
  have he := (link_ripples_epoch m).2.2.1
  have hw := RipplesEpoch.hand_at_epoch_number (epochHand o) m.epoch (epochHand_pos o) he.1 (last_write_gap o)
  have hle : epochHand o ≤ 0.5129 / (2 * m.epoch) :=
    (RipplesEpoch.hand_at_epoch 0.5129 (epochHand o) m.epoch (epochHand_pos o) m.epoch_pos).1 (last_write_gap o)
  refine ⟨hw, ?_, fun e2 he2 => ?_⟩
  · have := HandEpoch.fails_at_join_epoch m.epoch he.1
    unfold x0LightShare; linarith
  · rw [m.alphaInvMZ_value] at he2
    have := HandEpoch.fails_below_meeting e2 m.epoch he2 he.1
    linarith

/-- **(iv) The light levels' pairs and the neutrino rows' pairs are different objects.** The rows hold the heavy state
    (`1 - v = 0` at `fastWith`) and four light ones; the six-spin form holds one heavy and five light. The rule's mass is
    not even under CPT (no function of the rows that CPT keeps gives the rule's masses), while the ladder's level is even
    under its reflection (`LightFamilies.ladder_pair`). The ladder's reflection `J -> 5 - J` fixes no copy, the mirror
    `s -> -s` of `MirrorFamilies` fixes two (`mirror_fixes_heavy_class_only`), so no relabelling of the six makes them one
    map. What the two pairings share is the shape alone: a sign flip on five points, two pairs and one fixed point. -/
theorem pairs_differ :
    Fintype.card NuOrbits.Row = 5 ∧ 1 - NuOrbits.Row.fastWith.v = 0 ∧
    (¬ ∃ L : NuOrbits.Row → ℝ, (∀ r, L r.cpt = L r) ∧
      (∀ r, r ≠ NuOrbits.Row.fastWith → Locks.ruleMass r.v = L r)) ∧
    (∀ e : ZMod 6 ≃ Fin 6, ¬ ∀ s : ZMod 6, e (-s) = Fin.rev (e s)) ∧
    (∀ s : ℤ, (-s) % 6 = s % 6 ↔ s % 3 = 0) := by
  refine ⟨by decide, NuOrbits.heavy_g_zero, ?_, ?_, MirrorFamilies.mirror_fixes_heavy_class_only⟩
  · rintro ⟨L, hcpt, hL⟩
    have h1 := hL NuOrbits.Row.thirdWith (by decide)
    have h2 := hL NuOrbits.Row.thirdAgainst (by decide)
    have h3 := hcpt NuOrbits.Row.thirdWith
    rw [NuOrbits.third_v, Locks.rule_third] at h1
    have h4 : Locks.ruleMass NuOrbits.Row.thirdAgainst.v = 12 - 6 * Real.sqrt 3 := NuOrbits.rule_image_third
    have hs : (0 : ℝ) < Real.sqrt 3 := Real.sqrt_pos.mpr (by norm_num)
    have e : (NuOrbits.Row.thirdWith).cpt = NuOrbits.Row.thirdAgainst := rfl
    rw [e] at h3
    linarith
  · intro e h
    have h0 := h 0
    rw [neg_zero] at h0
    have := congrArg Fin.val h0
    rw [Fin.val_rev] at this
    omega

/-- The middle axis, the line the neutrino rule's read runs across (`NuMember.rule_line_middle`). -/
def middleAxis : Read.Vec := fun a => if a = 1 then 1 else 0

/-- **(v) The two reads.** The neutrino rule's read runs across the middle axis, the one axis the CPT half-turn keeps;
    the copies' read lies on colour's axis, the one unit axis the order-three turn keeps (`keystone`). Neither keeps the
    other's axis. The two axes overlap by the keystone's third, `(n . n')^2 = 1/3`: a change between the two reads would
    have `c = 1/3`, neither of the place's `0` or `1`. The overlap itself, `1/sqrt 3`, is the rule's third row: the rule
    at the colour axis's component on the middle axis gives the third mass `12 + 6 sqrt 3`, and `NuMember.diagComponent`
    is the colour axis. -/
theorem two_reads :
    Read.dot ClosedGroup.colour middleAxis ^ 2 = 1 / Fintype.card (Fin 3) ∧
    NuOrbits.halfTurn middleAxis = middleAxis ∧
    NuOrbits.halfTurn ClosedGroup.colour ≠ ClosedGroup.colour ∧
    ¬ (∀ a : Fin 3, middleAxis (a + 1) = middleAxis a) ∧
    (∀ a : Fin 3, ClosedGroup.colour (a + 1) = ClosedGroup.colour a) ∧
    Locks.ruleMass (Read.dot ClosedGroup.colour middleAxis) = 12 + 6 * Real.sqrt 3 ∧
    (∀ a : Fin 3, NuMember.diagComponent a = ClosedGroup.colour a) := by
  have hd : Read.dot ClosedGroup.colour middleAxis = 1 / Real.sqrt 3 := by
    simp [Read.dot, middleAxis, ClosedGroup.colour]
  refine ⟨?_, ?_, ?_, ?_, colour_turn_fixed, ?_, ?_⟩
  · rw [hd, Fintype.card_fin, div_pow, Real.sq_sqrt (by norm_num)]; norm_num
  · funext i; fin_cases i <;> simp [NuOrbits.halfTurn, middleAxis]
  · intro h
    have h0 := congrFun h 0
    have hc : (0 : ℝ) < (Real.sqrt 3)⁻¹ := by positivity
    simp [NuOrbits.halfTurn, ClosedGroup.colour] at h0
    linarith [hc]
  · intro h
    have := h 0
    simp [middleAxis] at this
  · rw [hd]; exact Locks.rule_third
  · intro a; rw [NuMember.diagComponent_eq]; rfl

/-! ### 11i. The neutrino rows (`NuPass`, `NuOrder`, `NuCount`, `NuWords`, `NuWeak`) -/

/-- The frame's cosine at each row's momentum (`NuWords`): the fast rows at `(0, +- pi/8, 0)`, the period-3-or-6 rows
    at `(pi/4, +- pi/4, 0)`, the rest row at `(pi/2, 0, pi/2)`. -/
noncomputable def rowCos : NuOrbits.Row → ℝ
  | .fastWith => frameCos 0 (1 * (Real.pi / 8)) 0
  | .fastAgainst => frameCos 0 (-1 * (Real.pi / 8)) 0
  | .thirdWith => frameCos (Real.pi / 4) (1 * (Real.pi / 4)) 0
  | .thirdAgainst => frameCos (Real.pi / 4) (-1 * (Real.pi / 4)) 0
  | .rest => frameCos (Real.pi / 2) 0 (Real.pi / 2)

/-- **The third orbit's two members share their cosine** (`NuWords.third_cos`): `1/2`. -/
theorem rows_same_cosine : rowCos .thirdWith = rowCos .thirdAgainst := by
  show frameCos (Real.pi / 4) (1 * (Real.pi / 4)) 0 = frameCos (Real.pi / 4) (-1 * (Real.pi / 4)) 0
  rw [NuWords.third_cos 1 (Or.inl rfl), NuWords.third_cos (-1) (Or.inr rfl)]

/-- **Link 11i.** The rule's mass is per pass, `(2 dwell)^2` (`NuPass`); step 4's order does not pick an orbit's member
    (`NuOrder.order_blind`); the rule gives four finite, positive, distinct light masses `1`, `4`, `12 - 6 sqrt 3`,
    `12 + 6 sqrt 3` beside the heavy row (`NuCount.four_light`); no row sits at a corner (`NuWords.rows_off_corners`); weak
    isospin needs only the beat and the parity (`NuWeak.count_weak`), and at the third orbit's rows every reading of the
    parity that agrees at the corners reads them even (`NuWeak.rows_parity`), so both members carry weak isospin. -/
theorem link_nu_rows :
    (∀ v : ℝ, Locks.ruleMass v = (2 * NuPass.dwell v) ^ 2) ∧
    (∀ v : ℝ, ({NuOrder.matterRead v, NuOrder.matterRead (-v)} : Set ℝ)
      = {NuOrder.antiRead v, NuOrder.antiRead (-v)}) ∧
    (Locks.ruleMass (-1) = 1 ∧ Locks.ruleMass 0 = 4 ∧
      Locks.ruleMass (-(1 / Real.sqrt 3)) = 12 - 6 * Real.sqrt 3 ∧
      Locks.ruleMass (1 / Real.sqrt 3) = 12 + 6 * Real.sqrt 3 ∧ 0 < 12 - 6 * Real.sqrt 3) ∧
    (∀ (n : Axis → Bool) (s : ℝ), (s = 1 ∨ s = -1) →
      frameCos (Real.pi / 4) (s * (Real.pi / 4)) 0 ≠ frameCos (Forced.corner n 0) (Forced.corner n 1) (Forced.corner n 2)) ∧
    (∀ c0 c1 c2 beat : Bool, isospin4 (NuWeak.wordP c0 c1 c2 beat false) ≠ 0) ∧
    (∀ s : ℝ, (s = 1 ∨ s = -1) →
      ¬ NuWeak.oddEq (frameCos (Real.pi / 4) (s * (Real.pi / 4)) 0) ∧
      ¬ NuWeak.oddNeg (frameCos (Real.pi / 4) (s * (Real.pi / 4)) 0) ∧
      ¬ NuWeak.oddNonpos (frameCos (Real.pi / 4) (s * (Real.pi / 4)) 0)) := by
  obtain ⟨a1, a2, a3, a4, a5, _⟩ := NuCount.four_light
  exact ⟨NuPass.rule_is_dwell_sq, NuOrder.order_blind, ⟨a1, a2, a3, a4, a5⟩,
    fun n s hs => (NuWords.rows_off_corners n s hs 0).2.1,
    fun c0 c1 c2 beat => (NuWeak.count_weak c0 c1 c2 beat).1,
    fun s hs => (NuWeak.rows_parity s hs 0).2.1⟩

/-- **No reading of the parity gives the table's three.** Any weak read that is a function of the frame's cosine reads
    `thirdAgainst` as it reads `thirdWith`. -/
theorem parity_reads_both (P : ℝ → Bool) : P (rowCos .thirdWith) = P (rowCos .thirdAgainst) := by
  rw [rows_same_cosine]

/-- **What `Owed` gives for the neutrinos.** The light weak-read rows have the masses `m1`, `4 m1`, `(12 + 6 sqrt 3) m1`;
    `thirdAgainst` is not weak-read; and that weak read is no function of the frame's cosine, so it is not the record's
    weak bit extended through the parity (`weak_read_not_parity`). -/
theorem neutrino_owed (m : Measured) {e : EngineRead} (o : Owed m e) :
    (∀ r, r ≠ NuOrbits.Row.fastWith → o.weakRead r = true →
        nuMass o r.v = o.m1 ∨ nuMass o r.v = 4 * o.m1 ∨ nuMass o r.v = (12 + 6 * Real.sqrt 3) * o.m1) ∧
      o.weakRead NuOrbits.Row.thirdAgainst = false ∧
      (¬ ∃ P : ℝ → Bool, ∀ r, o.weakRead r = P (rowCos r)) := by
  have hA : o.weakRead NuOrbits.Row.thirdAgainst = false := by
    have h := o.weak_light NuOrbits.Row.thirdAgainst (by decide)
    cases hw : o.weakRead NuOrbits.Row.thirdAgainst
    · rfl
    · rw [hw] at h
      rcases h.mp rfl with h1 | h1 | h1 <;> exact absurd h1 (by decide)
  have hW : o.weakRead NuOrbits.Row.thirdWith = true :=
    (o.weak_light NuOrbits.Row.thirdWith (by decide)).mpr (Or.inr (Or.inr rfl))
  refine ⟨fun r hr hw => ?_, hA, ?_⟩
  · rcases (o.weak_light r hr).mp hw with rfl | rfl | rfl
    · left; rw [nuMass, NuOrbits.lightest_v, Locks.rule_lightest]; ring
    · right; left; rw [nuMass, NuOrbits.second_v, Locks.rule_second]; ring
    · right; right; rw [nuMass, NuOrbits.third_v, Locks.rule_third]; ring
  · rintro ⟨P, hP⟩
    have := parity_reads_both P
    rw [← hP, ← hP, hW, hA] at this
    exact Bool.noConfusion this

/-- **The weak read the debt asks is not the parity's** (stated with no `Owed`): no function of the frame's cosine
    reads `thirdWith` and not `thirdAgainst`. -/
theorem weak_read_not_parity :
    ¬ ∃ P : ℝ → Bool, P (rowCos .thirdWith) = true ∧ P (rowCos .thirdAgainst) = false := by
  rintro ⟨P, h1, h2⟩
  rw [parity_reads_both P] at h1
  rw [h1] at h2
  exact Bool.noConfusion h2

/-- **The strength window for every share (M9).** If light's share of the price difference at a strength `l` is at
    most `1.21e-5`, with the share between light's measured floor `4 pi / 127.95` and `3/16`, then `l` lies within
    `3.74e-4` of `lambda*`, and within `1.96e-4` at the share `3/16`. -/
theorem window_every_share (sh l : ℝ) (h1 : 0.0982 < sh) (_h2 : sh ≤ 3 / 16) (hh : sh * |dLin l| < 1.21e-5) :
    |l - lamStar| < 3.74e-4 ∧ (sh = 3 / 16 → |l - lamStar| < 1.96e-4) := by
  have hk := slopeD_pos
  rw [dLin_root, abs_mul, abs_of_pos (by linarith [hk.1] : (0 : ℝ) < slopeD)] at hh
  have ha := abs_nonneg (l - lamStar)
  have hlow : 0.0982 * (0.3295 * |l - lamStar|) ≤ sh * (slopeD * |l - lamStar|) :=
    mul_le_mul (le_of_lt h1) (mul_le_mul_of_nonneg_right hk.1.le ha) (by positivity) (by linarith)
  refine ⟨by nlinarith, fun h3 => ?_⟩
  rw [h3] at hh
  have hlow' : 3 / 16 * (0.3295 * |l - lamStar|) ≤ 3 / 16 * (slopeD * |l - lamStar|) :=
    mul_le_mul_of_nonneg_left (mul_le_mul_of_nonneg_right hk.1.le ha) (by norm_num)
  nlinarith

/-- **`hand_at_last_move` for the record's hand.** The hand at the last move, light's share of the price difference,
    is more than `197` times under `(3/16) d(1)` and more than `1055` times under `d(1)`; the strength there lies within
    `3.74e-4` of `lambda*`, and within `1.96e-4` when light's share is `3/16`: the ripples' ask is a window on the
    strength, with no fall of the price. -/
theorem hand_at_last_move_diff (m : Measured) {e : EngineRead} (o : Owed m e) :
    197 * epochHand o < 3 / 16 * dOne ∧ 1055 * epochHand o < dOne ∧
    |o.strength - lamStar| < 3.74e-4 ∧ (o.share = 3 / 16 → |o.strength - lamStar| < 1.96e-4) := by
  have h1 := (hand_at_last_move m o).1
  have hd : (0.01277 : ℝ) < dOne := by unfold dOne; norm_num
  have hw := window_every_share o.share o.strength (share_pos o) o.share_range.2 h1
  refine ⟨by have := diff_hand_numbers.2.2.2.2.2.2.2.2; nlinarith, by nlinarith, hw.1, hw.2⟩

/-- **Link 11f, the record's hand.** At every scale at and above the breaking scale light's coupling is `3/16`
    (`light_above`), so the hand that gives the electron and light one speed is `(3/16) d` there; at the walk's strength
    `(3/16) d(1) = 2.3957e-3`, a move every `214.0` to `214.1` frames, and past `21330` more than `197` times `nu / (2 t)`. -/
theorem link_hand (r : Ruled) (v : ℝ) :
    (∀ μ, v ≤ μ → (r.lightAt v μ : ℝ) * dOne = 3 / 16 * dOne) ∧
    (214.0 < 0.5129 / (3 / 16 * dOne) ∧ 0.5129 / (3 / 16 * dOne) < 214.1) ∧
    (∀ t : ℝ, 21330 < t → 197 * (0.5129 / (2 * t)) < 3 / 16 * dOne) := by
  refine ⟨fun μ hμ => by rw [(light_above r v μ hμ).1]; norm_num, diff_hand_numbers.2.2.2.2.2.2.1, fun t ht => ?_⟩
  have h1 : 0.5129 / (2 * t) < 0.5129 / (2 * 21330) :=
    div_lt_div_of_pos_left (by norm_num) (by norm_num) (by linarith)
  have h2 := diff_hand_numbers.2.2.2.2.2.2.2.2
  have h3 : (197 : ℝ) * (0.5129 / (2 * 21330)) < 197 * 1.21e-5 := by norm_num
  linarith

/-! ### 11j. The partner on the carrier (beside link 6)

A word's partner is the spin trace of its word's frame on the carrier (LORENTZ2, section 1). With the read's mix at the
carrier's mass, `c = cos (K_b / 2)`, `s = sin (K_b / 2)` (`CompoundKeep.Kb`, link 6), the partner's frame is the word's. -/

open Complex Matrix in
/-- **Link 11j.** At every strength in `(0, 1]` and every mode, with the read's mix at the carrier's mass
    `K_b = CompoundKeep.Kb lam k` (link 6, which discharges the mixing angle): the partner's frame is
    `2 cos omega cos K_b`, the word's beat, so the partner is massive exactly where the word is (`massive_iff_turns`) and
    light's partner, at the origin, is massless (`light_massless`); the partner's frame is twice the word's at every
    mode and strength (`partner_eq_word`); its one-loop pole shift at the origin is zero (`partner_loop_zero`); the pair's
    slope there is `w / (1 - cos theta) > 0`, one sign (`slope_positive`); with its time links a uniform potential moves
    its phases to `V + omega` and `V - omega` and leaves the vacuum `omega` (`pencil_zero`, `vacuum_uniform`), the vacuum
    cancels the word's filled pair (`vacuum_cancels`), and a gauge phase passes through the spin trace
    (`spinTrace_phase`): it is a charge. The beat photino's weight is `cos (x / 2)` (`photino_Z_unique`). The partner's
    coupling on the beat (`PartnerYukawa`): a beat is three frames (link 2, which proves it), so LORENTZ2's single-frame loop
    summed over the beat and written in beat quantities takes `27 = 3^3` (`carry_to_beat`); of the four placements of the
    coupling, the step once a beat or in each frame and the selectron counted in beats or in frames, exactly one gives
    `27`, the step in each frame with the selectron counted in frames (`forced`). That `27` is the count the single frame
    requires is LORENTZ2's equality, in its gauge and regime, carried from the record (`PARTNER_YUKAWA_FORMS.md`, a ledger
    row). -/
theorem link_partner_carrier :
    (∀ lam : ℝ, 0 < lam → lam ≤ 1 → ∀ (k : Axis → ℝ) (ω b1 b2 b3 : ℝ),
      PartnerTraceWord.herm2 (PartnerTraceWord.trSpin (PartnerTraceWord.carrier
          (Real.cos (CompoundKeep.Kb lam k / 2)) (Real.sin (CompoundKeep.Kb lam k / 2)) (Real.cos ω) b1 b2 b3))
        = ((2 * Real.cos ω * Real.cos (CompoundKeep.Kb lam k) : ℝ) : ℂ) • (1 : PartnerTraceWord.M2) ∧
      (CompoundKeep.Kb lam k ≠ 0 ↔ Phi k ≠ 0)) ∧
    (∀ lam : ℝ, 0 < lam → lam ≤ 1 → CompoundKeep.Kb lam (Forced.corner fun _ => false) = 0) ∧
    (∀ c s a b1 b2 b3 : ℝ, ∃ h : ℝ,
      PartnerTraceWord.herm4 (PartnerTraceWord.carrier c s a b1 b2 b3) = (h : ℂ) • (1 : PartnerTraceWord.M4) ∧
      PartnerTraceWord.herm2 (PartnerTraceWord.trSpin (PartnerTraceWord.carrier c s a b1 b2 b3))
        = ((2 * h : ℝ) : ℂ) • (1 : PartnerTraceWord.M2)) ∧
    (∀ (θ : ℝ), exp (θ * I) ≠ 1 → ∀ (a m : Fin 3 → ℝ) (c : ℂ),
      c * Matrix.trace (((1 / 2 : ℂ) • (1 + PartnerLoop.sig a)) * ((1 / 2 : ℂ) • (1 - PartnerLoop.sig m)))
          * (exp (θ * I) - 1)⁻¹ +
        c * Matrix.trace (((1 / 2 : ℂ) • (1 - PartnerLoop.sig a)) * ((1 / 2 : ℂ) • (1 + PartnerLoop.sig m)))
          * (exp (-(θ * I)) - 1)⁻¹ +
        c * Matrix.trace (((1 / 2 : ℂ) • (1 + PartnerLoop.sig a)) * ((1 / 2 : ℂ) • (1 - PartnerLoop.sig m))) = 0) ∧
    (∀ (θ : ℝ), exp (θ * I) ≠ 1 → Real.cos θ ≠ 1 → ∀ w : ℝ, 0 < w → 0 < w / (1 - Real.cos θ)) ∧
    (∀ (V ω s : ℝ), (s = 1 ∨ s = -1) →
      exp (-(V * I)) * exp ((V + s * ω) * I) + exp (V * I) * (exp ((V + s * ω) * I))⁻¹ - 2 * (Real.cos ω : ℂ) = 0) ∧
    (∀ V ω : ℝ, (1 / 2 : ℝ) * ((V + ω) - (V - ω)) = ω) ∧
    (∀ Φ : ℝ, 0 ≤ Φ → Φ ≤ Real.pi → 2 * Real.arccos ((2 * Real.cos Φ) / 2) + (-(2 * Φ)) = 0) ∧
    (∀ x Z : ℝ, Real.cos (x / 2) ≠ 0 → Real.sin (x / 2) ≠ 0 →
      Z / (2 * Real.sin x) = 1 / (4 * Real.sin (x / 2)) → Z = Real.cos (x / 2)) ∧
    -- the partner's coupling on the beat (`PartnerYukawa`): a beat is three frames (link 2), the single frame's loop
    -- carried to the beat takes `3^3 = 27`, and of the four placements exactly one gives it
    (beat.length / (frame 0).length = 3 ∧ (beat.length / (frame 0).length) ^ 3 = 27) ∧
    (∀ x om r : ℝ, om ≠ 0 → x ^ 2 + r ^ 2 ≠ 0 →
      3 * (x / (om * (x ^ 2 + r ^ 2))) = 27 * (3 * x) / ((3 * om) * ((3 * x) ^ 2 + (3 * r) ^ 2))) ∧
    (∀ e s : Bool, PartnerYukawa.factor e s = 27 ↔ e = true ∧ s = true) :=
  ⟨fun lam hl0 hl1 k ω b1 b2 b3 => ⟨PartnerTraceWord.partner_frame_cos _ ω b1 b2 b3, massive_iff_turns lam hl0 hl1 k⟩,
    light_massless, PartnerTraceWord.partner_eq_word, PartnerLoop.partner_loop_zero,
    fun θ h hc w hw => (PartnerSpeed.slope_positive θ h hc w hw).2,
    fun V ω s hs => PartnerTime.pencil_zero V ω s hs, PartnerTime.vacuum_uniform,
    PartnerGauge.vacuum_cancels, PartnerBeat.photino_Z_unique,
    ⟨beat_three_is_ladder_three.trans ladder_ratio, by rw [beat_three_is_ladder_three, ladder_ratio]; norm_num⟩,
    PartnerYukawa.carry_to_beat, PartnerYukawa.forced⟩

/-! ### 11k. The wall's symmetry: the one `Z_4^R` that keeps the proton and forbids the soft terms -/

/-- A term of `a` sixteens and `b` tens, the 16 at R-charge `q` and the 10 at `0`, allowed with some power of a breaking
    of R-charge `s` (`k < 4` powers cover `ZMod 4`). At `s = 0` it is `ProtonWall.allowed`. -/
def allowedWith (q s : ZMod 4) (a b : ℕ) : Prop := ∃ k : Fin 4, (a : ZMod 4) * q + (b : ZMod 4) * 0 + (k.val : ZMod 4) * s = 2

instance (q s : ZMod 4) (a b : ℕ) : Decidable (allowedWith q s a b) := by unfold allowedWith; infer_instance

/-- A soft term of R-charge `2` (the gaugino mass, the trilinear: `PartnerBreak`) is lifted by a breaking of charge `s`
    when some power of it cancels the charge. -/
def softLifted (s : ZMod 4) : Prop := ∃ k : Fin 4, 2 + (k.val : ZMod 4) * s = 0

instance (s : ZMod 4) : Decidable (softLifted s) := by unfold softLifted; infer_instance

/-- **Link 11k, the wall's symmetry (2).** The soft terms carry R-charge `2` and vanish while `Z_4^R` holds
    (`PartnerBreak`); `Z_4^R` is the one symmetry the record's conditions allow (`ProtonWall.z4r_unique`) and it forbids
    the proton operator `16^4`, the Higgsino mass `10 10` and the dimension-four breakers `16 10`, `16 16 16`, `16 10 10`
    (`z4r_terms`). A breaking lifts the soft terms exactly when its charge is not zero. **The constraint:** of the
    breakings that lift the soft terms, exactly those of charge `2` keep every dimension-four breaker forbidden; a charge-`2`
    breaking opens `16^4` and `10 10` at one power of itself (so the dimension-five proton operator and the triplet's
    `H H` block, the premise of `ProtonWall.triplet_propagator_zero`, come at the breaking's size); an odd charge opens
    every dimension-four breaker. For the 16 at either charge `1` or `3`. -/
theorem wall_symmetry :
    (PartnerBreak.rGaugino + PartnerBreak.rGaugino = 2 ∧ PartnerBreak.r16 + PartnerBreak.r16 + PartnerBreak.r10 = 2) ∧
    (∀ A M σ : ℝ, A = -M → σ = M ^ 2 → M = 0 → A = 0 ∧ σ = 0) ∧
    (∀ q : ZMod 4, q = 1 ∨ q = 3 →
      ¬ ProtonWall.allowed q 0 4 0 ∧ ¬ ProtonWall.allowed q 0 0 2 ∧ ¬ ProtonWall.allowed q 0 1 1 ∧
      ¬ ProtonWall.allowed q 0 3 0 ∧ ¬ ProtonWall.allowed q 0 1 2) ∧
    (∀ s : ZMod 4, softLifted s ↔ s ≠ 0) ∧
    (∀ q : ZMod 4, q = 1 ∨ q = 3 → ∀ s : ZMod 4, softLifted s →
      ((¬ allowedWith q s 1 1 ∧ ¬ allowedWith q s 3 0 ∧ ¬ allowedWith q s 1 2) ↔ s = 2)) ∧
    (∀ q : ZMod 4, q = 1 ∨ q = 3 →
      allowedWith q 2 4 0 ∧ allowedWith q 2 0 2 ∧ allowedWith q 2 2 1 ∧ allowedWith q 2 2 2) := by
  obtain ⟨g1, _⟩ := PartnerBreak.gaugino_mass_charge
  obtain ⟨t1, _⟩ := PartnerBreak.trilinear_charge
  refine ⟨⟨g1, t1⟩, fun A M σ hA hσ hM => PartnerBreak.boundary_unbroken A M σ hA hσ hM, fun q hq => ?_,
    by decide, by decide, by decide⟩
  obtain ⟨_, _, h4, h02, h11, h30, h12⟩ := ProtonWall.z4r_terms q hq
  exact ⟨h4, h02, h11, h30, h12⟩

/-! ### 11l. The three rows: the third family, the seesaw, the proton -/

/-- **Link 11l, the third family.** One coupling for the third family's four Yukawas under Pati-Salam
    (`ThirdFamily.one_coupling`); the family's coupling `1 / sqrt 3` is the colour axis's component, `family_coupling`'s
    `hw` discharged by the keystone's third (link 3); one copy holds its square; and its square over the force's `1/2` at
    the meeting scale (`counts_at_meeting`) is the whole's `2/3`. -/
theorem link_third_family :
    (∀ T : ThirdFamily.Tensor, ThirdFamily.PatiSalamInvariant T →
      ThirdFamily.yt T = ThirdFamily.yb T ∧ ThirdFamily.yb T = ThirdFamily.ytau T ∧
        ThirdFamily.ytau T = ThirdFamily.ynu T) ∧
    ClosedGroup.colour 0 = 1 / Real.sqrt 3 ∧
    (∀ (l : ℕ) (a : Fin 3), (Locks.rate 1 l a a).re = ClosedGroup.colour 0 ^ 2) ∧
    ClosedGroup.colour 0 ^ 2 / (1 / 2) = 2 / 3 := by
  have hw : ∑ _a : Fin 3, ClosedGroup.colour 0 ^ 2 = 1 := by
    rw [Fin.sum_univ_three, colour_third_from_turn]; norm_num
  have hc : 0 ≤ ClosedGroup.colour 0 := by simp [ClosedGroup.colour]
  obtain ⟨h1, h2⟩ := ThirdFamily.family_coupling _ hc hw
  refine ⟨ThirdFamily.one_coupling, h1, h2, ?_⟩
  rw [colour_third_from_turn]; norm_num

/-- **Link 11l, the seesaw.** The charge-free word is the one word of the sixteen (link 7) with no charge, no weak
    isospin and no hypercharge (`NeutrinoSeesaw.charge_free_unique`), allowed and a colour singlet; with the tau's coupling
    at the family's colour component (`link_third_family`), the neutrino's Dirac mass is the top's and not zero, and every
    heavy mass `M >= 0` on the charge-free word leaves a positive light mass (`neutrinos_massive`), for every Pati-Salam
    coupling tensor and every measured weak scale. -/
theorem link_seesaw :
    Allowed NeutrinoSeesaw.nuc ∧
    (∀ w : Word, Allowed w → ((charge6 w = 0 ∧ isospin4 w = 0 ∧ hyper12 w = 0) ↔ w = NeutrinoSeesaw.nuc)) ∧
    (∀ (T : ThirdFamily.Tensor), ThirdFamily.PatiSalamInvariant T → ThirdFamily.ytau T = ClosedGroup.colour 0 →
      ∀ (mm : NeutrinoSeesaw.Measured) (M : ℝ), 0 ≤ M →
        ThirdFamily.ynu T * (mm.v * mm.sinBeta) ≠ 0 ∧
        0 < NeutrinoSeesaw.mLight (ThirdFamily.ynu T * (mm.v * mm.sinBeta)) M) := by
  refine ⟨NeutrinoSeesaw.nuc_allowed, NeutrinoSeesaw.charge_free_unique, fun T hT hy mm M hM => ?_⟩
  have hy' : ThirdFamily.ytau T = 1 / Real.sqrt 3 := by rw [hy, link_third_family.2.1]
  obtain ⟨_, h2, h3, _, _⟩ := NeutrinoSeesaw.neutrinos_massive T hT hy' mm M hM
  exact ⟨h2, h3⟩

/-- **Link 11l, the proton** (`ProtonWall.proton_tree_level`): dimension four and the direct dimension five forbidden by
    `Z_4^R`, the only R symmetry the record's conditions allow; the triplet has no zero mode; its exchange gives zero at
    every truncation while its `H H` block is forbidden; the 24 vectors that carry baryon number to leptons vanish on the
    wall. -/
theorem link_proton :
    (¬ ProtonWall.allowed 1 0 4 0 ∧ ¬ ProtonWall.allowed 1 0 1 1 ∧ ¬ ProtonWall.allowed 1 0 3 0 ∧
      ¬ ProtonWall.allowed 1 0 1 2) ∧
    (∀ n, 1 ≤ ProtonWall.kkLevel true false n) ∧
    (∀ (f : ℝ → ℝ) (a : ℝ), (∀ y, f (2 * a - y) = - f y) → f a = 0) :=
  ⟨ProtonWall.proton_tree_level.1, ProtonWall.proton_tree_level.2.2.1,
    ProtonWall.proton_tree_level.2.2.2.2.2⟩

/-! ### 11m. The neutrino rows on the carrier (`NuStep9`, `NuLoop`, `NuFourth`) -/

/-- **Link 11m.** Every row of the rule turns (`NuStep9`), so every row is a massive carrier at every strength in `(0, 1]`
    (`massive_iff_turns`, link 6) and its closed group writes in thirds (`write_rule`, link 2): step 3's `Phi k ≠ 0` at the
    rows is discharged by `NuStep9`. The looping's sign along the middle axis or colour's does not select the table's three
    (`NuLoop.table_not_a_sign`, derived). At the neutrino's corner both words carry weak isospin (`NuFourth`). The 36
    nodes' handedness summing to zero by sector (`NuLoop.node_sum_by_sector`, `corner_hand_vs_parity`) is decided over
    a list a host wrote (`nu_loop/nodes.mjs`): run, not derived. -/
theorem link_nu_carrier :
    (∀ lam : ℝ, 0 < lam → lam ≤ 1 → ∀ s : ℝ, (s = 1 ∨ s = -1) →
      CompoundKeep.Kb lam (NuStep9.row 0 (s * (Real.pi / 8)) 0) ≠ 0 ∧
      CompoundKeep.Kb lam (NuStep9.row (Real.pi / 4) (s * (Real.pi / 4)) 0) ≠ 0) ∧
    (∀ s : ℝ, (s = 1 ∨ s = -1) →
      written (NuStep9.row (Real.pi / 4) (s * (Real.pi / 4)) 0) 1 = 1 / 3 ∧
      written (NuStep9.row (Real.pi / 4) (s * (Real.pi / 4)) 0) 3 = 1) ∧
    (NuLoop.dot NuLoop.eMid (NuLoop.vF 0 (-1 * (Real.pi / 8)) 0) < 0 ∧
      0 < NuLoop.dot NuLoop.eMid (NuLoop.vF (Real.pi / 4) (1 * (Real.pi / 4)) 0)) ∧
    (∀ beat : Bool, isospin4 (Forced.wordOf (false, false, false, beat) (Forced.forcedBit (false, false, false, beat))) ≠ 0) ∧
    (((NuLoop.nodes.filter (fun p => p.1 = 1)).map Prod.snd).sum = 0 ∧
      ((NuLoop.nodes.filter (fun p => p.1 = -1)).map Prod.snd).sum = 0) := by
  refine ⟨fun lam hl0 hl1 s hs => ⟨(massive_iff_turns lam hl0 hl1 _).mpr (NuStep9.fast_turn s hs),
      (massive_iff_turns lam hl0 hl1 _).mpr (NuStep9.third_turn s hs)⟩,
    fun s hs => ⟨(write_rule _ (NuStep9.third_turn s hs)).2.1, (write_rule _ (NuStep9.third_turn s hs)).2.2.2⟩,
    ⟨NuLoop.table_not_a_sign.1, NuLoop.table_not_a_sign.2.1⟩,
    fun beat => (NuFourth.fourth_weak_charged beat).1, NuLoop.node_sum_by_sector⟩

/-! ### 11n. Antiparticles on the walk's own travel (the referee's objection) -/

theorem travelA_unit (k : ℝ) : TravelCPT.A k ∈ Matrix.unitaryGroup (Fin 2) ℂ := by
  rw [Matrix.mem_unitaryGroup_iff]
  have h := Real.sin_sq_add_cos_sq k
  ext i j
  fin_cases i <;> fin_cases j <;>
    simp [TravelCPT.A, Matrix.mul_apply, Fin.sum_univ_two, Matrix.star_apply, Complex.ext_iff,
      Complex.cos_ofReal_re, Complex.sin_ofReal_re] <;> nlinarith [h]

theorem travelB_unit (k : ℝ) : TravelCPT.B k ∈ Matrix.unitaryGroup (Fin 2) ℂ := by
  rw [Matrix.mem_unitaryGroup_iff]
  have h := Real.sin_sq_add_cos_sq k
  ext i j
  fin_cases i <;> fin_cases j <;>
    simp [TravelCPT.B, Matrix.mul_apply, Fin.sum_univ_two, Matrix.star_apply, Complex.ext_iff,
      Complex.cos_ofReal_re, Complex.sin_ofReal_re] <;> nlinarith [h]

theorem travelC_unit (k : ℝ) : TravelCPT.C k ∈ Matrix.unitaryGroup (Fin 2) ℂ := by
  rw [Matrix.mem_unitaryGroup_iff]
  ext i j
  fin_cases i <;> fin_cases j <;>
    simp [TravelCPT.C, Matrix.mul_apply, Fin.sum_univ_two, Matrix.star_apply, ← Complex.exp_conj, ← Complex.exp_add]

/-- **The walk's travel is unitary** at every momentum. -/
theorem travel_unit (k₁ k₂ k₃ : ℝ) : TravelCPT.travel k₁ k₂ k₃ ∈ Matrix.unitaryGroup (Fin 2) ℂ := by
  unfold TravelCPT.travel
  exact Submonoid.mul_mem _ (Submonoid.mul_mem _ (Submonoid.mul_mem _ (Submonoid.mul_mem _ (travelA_unit _)
    (travelB_unit _)) (travelC_unit _)) (travelB_unit _)) (travelA_unit _)

/-- The walk's travel on the plane `k_2 = 0`, as a unitary. -/
noncomputable def travelPlane (k₁ k₃ : ℝ) : Matrix.unitaryGroup (Fin 2) ℂ := ⟨TravelCPT.travel k₁ 0 k₃, travel_unit k₁ 0 k₃⟩

/-- **Antiparticles from the walk's own travel (item 11).** `Locks.antiparticle_frame`'s two hypotheses discharged for
    the walk's own sub-steps on the plane `k_2 = 0`: the travel there is symmetric (`TravelCPT.travel_zero_middle_symmetric`),
    so complex conjugation keeps its inverse (`Antiparticle.cpt_iff_symmetric`, `hF`), and the dilated read keeps it for
    every axis with `n_y = 0` (`Antiparticle.readUnitaryGrp_cpt`, `hU`): antimatter's frame is the same read taken before
    the travel. -/
theorem antiparticle_walk (k₁ k₃ : ℝ) (n : Read.Vec) (hn : Read.dot n n = 1) (θ : ℝ) (hny : n 1 = 0) :
    Antiparticle.thetaGrp (Antiparticle.readUnitaryGrp n hn θ * Antiparticle.liftSysUnitary (travelPlane k₁ k₃))⁻¹
      = Antiparticle.liftSysUnitary (travelPlane k₁ k₃) * Antiparticle.readUnitaryGrp n hn θ :=
  Antiparticle.antiparticle_frame_dilated n hn θ hny _
    (Antiparticle.liftSysUnitary_cpt _
      ((Antiparticle.cpt_iff_symmetric _).mpr (TravelCPT.travel_zero_middle_symmetric k₁ k₃)))

/-- **What conjugation alone does not reach.** Off the plane the travel is not kept by conjugation alone: the block at
    `(k_1, -k_2, k_3)` transposed is the block at `k` (`TravelCPT.travel_transpose`), so CPT carries the wave number; and
    the copies' read, on colour's axis, is not kept by conjugation alone at any width with `sin theta ≠ 0`
    (`Antiparticle.cpt_readUnitary_iff`). The map that keeps both at every wave number is `link_walk_cpt`. -/
theorem antiparticle_missing :
    (∀ k₁ k₂ k₃ : ℝ, Matrix.transpose (TravelCPT.travel k₁ (-k₂) k₃) = TravelCPT.travel k₁ k₂ k₃) ∧
    (∀ θ : ℝ, Real.sin θ ≠ 0 →
      Antiparticle.thetaGrp (Antiparticle.readUnitaryGrp ClosedGroup.colour ClosedGroup.colour_unit θ)⁻¹
        ≠ Antiparticle.readUnitaryGrp ClosedGroup.colour ClosedGroup.colour_unit θ) := by
  refine ⟨TravelCPT.travel_transpose, fun θ hθ h => ?_⟩
  have := (Antiparticle.cpt_readUnitary_iff ClosedGroup.colour ClosedGroup.colour_unit θ hθ).mp h
  have hc : (0 : ℝ) < ClosedGroup.colour 1 := by simp [ClosedGroup.colour]
  linarith

/-- **Link 11n, the walk's own CPT (the referee's objection answered).** On the spin alone no product of the cell's point
    inversion, the half-turns about the three axes and conjugation keeps the colour read (`WalkCPT.spin_only_obstruction`:
    each such product turns the frame's axes into themselves in order, a sign matrix of determinant one, and the colour read
    needs one of determinant minus one). The walk's CPT map acts on the whole reversible step, spin and bath:
    `Theta X (k) = W K(X(-k)) W†` with `W = (i sigma_y) ⊗ sigma_z`, time reversal on the spin, the wave number reversed, and
    the bath's phase flip; it is a group homomorphism (`WalkCPT.cpt`). It keeps every frame at every wave number
    (`cpt_travel`, `hF`) and the read on every axis at every width (`cpt_read`, `hU`), so antimatter's frame is the same
    read taken before the travel, at every wave number, for the read on colour's axis (`antiparticle_frame_walk`). -/
theorem link_walk_cpt :
    (∀ (s : Fin 3 → ℝ), (∀ i, s i = 1 ∨ s i = -1) → s 0 * s 1 * s 2 = 1 →
      ¬ (∀ i, s i * ClosedGroup.colour i = -ClosedGroup.colour i) ∧
      ¬ (s 0 * ClosedGroup.colour 0 = ClosedGroup.colour 0 ∧ s 1 * (-ClosedGroup.colour 1) = ClosedGroup.colour 1 ∧
          s 2 * ClosedGroup.colour 2 = ClosedGroup.colour 2)) ∧
    WalkCPT.cpt WalkCPT.travelOp⁻¹ = WalkCPT.travelOp ∧
    (∀ (n : Read.Vec) (hn : Read.dot n n = 1) (θ : ℝ), WalkCPT.cpt (WalkCPT.readOp n hn θ)⁻¹ = WalkCPT.readOp n hn θ) ∧
    (∀ θ : ℝ, WalkCPT.cpt (WalkCPT.readOp ClosedGroup.colour ClosedGroup.colour_unit θ * WalkCPT.travelOp)⁻¹
      = WalkCPT.travelOp * WalkCPT.readOp ClosedGroup.colour ClosedGroup.colour_unit θ) :=
  ⟨WalkCPT.spin_only_obstruction, WalkCPT.cpt_travel, WalkCPT.cpt_read, WalkCPT.antiparticle_frame_walk⟩

/-- **The proton's side as a number (item 12).** A breaking of R-charge `2` opens the proton operator `16^4` at one power
    of itself (`wall_symmetry`). With the breaking at the partner scale over the wall's scale, HALF-1's `796.62` GeV over
    TRIPLET-C1's `7.83e15` GeV (both engine reads, `EngineRead`), the operator's coefficient is `1.017e-13` of its
    unsuppressed value and the rate `1.035e-26` of it. The four-dimensional dimension-five rate is TRIPLET-1's
    (`TRIPLET1_RESULTS.md` line 7: `p -> K+ nu-bar`, median `6.6e26` yr at `M_HC = 6.17e15` GeV); that lifetime over the rate's
    factor is past `6e52` yr, a product across the two regimes. The read owed is the dimension-five rate at the breaking
    (87, 88, 136). -/
theorem proton_suppression (e : EngineRead) :
    (1.017e-13 < e.partnerScale / e.wallScale ∧ e.partnerScale / e.wallScale < 1.018e-13) ∧
    (1.034e-26 < (e.partnerScale / e.wallScale) ^ 2 ∧ (e.partnerScale / e.wallScale) ^ 2 < 1.037e-26) ∧
    6e52 < 6.6e26 / (e.partnerScale / e.wallScale) ^ 2 := by
  rw [e.partnerScale_value, e.wallScale_value]
  norm_num

/-! ### 12 (viii). The read's three changes

Three rows name a change of the read. As Lean objects:
  * the width's change over a frame: a read schedule `R : ℕ → ...` that is not `Steady`; the up and the down word of one
    colour are read at one place with the width taken from frames apart (`R (k + 3 b)`, FRAME-SIXTEEN-1 S1);
  * the axis's change: `Read.read n e` to `Read.read n' e` with `(n . n')^2 < 1` (`WriteWhere.record_at_the_change`);
  * the place's move: the axis's change between class vectors, `c = 0` (`PlaceMove.real_class_axes`). -/

/-- A read schedule is steady when it does not change from frame to frame. -/
def Steady {Y : Type} (R : ℕ → Y → Y) : Prop := ∀ n, R (n + 1) = R n

theorem steady_const {Y : Type} (R : ℕ → Y → Y) (h : Steady R) : ∀ n, R n = R 0 := by
  intro n
  induction n with
  | zero => rfl
  | succ n ih => rw [h n, ih]

/-- A schedule delayed by one frame: nothing at the first frame, then `R n` at frame `n + 1`. -/
def delay {Y : Type} (R : ℕ → Y → Y) : ℕ → Y → Y
  | 0 => id
  | n + 1 => R n

/-- **The excess is the one-frame delay of the read** (Step 5's second clause, `step5_no_change_no_matter`). With reads
    that keep the count, matter's count less antimatter's at frame `n` equals the antimatter run with its reads delayed by
    one frame less the antimatter run with its own: the excess is the antimatter sector's response to a one-frame shift of
    the read, for every schedule. -/
theorem excess_is_delay {V : Type} [AddCommGroup V] (S : Spin V) {Z : Type} [AddCommGroup Z]
    (tr : (Site → V) → Z) (ψ0 : Site → V) (Rd : ℕ → (Site → V) → (Site → V))
    (htr : ∀ n ψ, tr (Rd n ψ) = tr ψ) (n : ℕ) :
    tr (matterRun (walkFrame S) Rd ψ0 n) - tr (antiRun (walkFrame S) Rd ψ0 n)
      = tr (antiRun (walkFrame S) (delay Rd) ψ0 n) - tr (antiRun (walkFrame S) Rd ψ0 n) := by
  rw [(step5_no_change_no_matter V S Z tr ψ0).2 Rd (delay Rd) rfl (fun _ => rfl)
    (fun m ψ => by cases m with
      | zero => rfl
      | succ m => exact htr m ψ) n]

/-- **A steady schedule makes no excess** (Step 5's first clause): the schedule is one read at every frame. -/
theorem steady_no_excess {V : Type} [AddCommGroup V] (S : Spin V) {Z : Type} [AddCommGroup Z]
    (tr : (Site → V) → Z) (ψ0 : Site → V) (Rd : ℕ → (Site → V) → (Site → V)) (hs : Steady Rd)
    (h0 : Rd 0 ψ0 = ψ0) (htr : ∀ ψ, tr (Rd 0 ψ) = tr ψ) (n : ℕ) :
    tr (matterRun (walkFrame S) Rd ψ0 n) - tr (antiRun (walkFrame S) Rd ψ0 n) = 0 := by
  have hR : Rd = fun _ => Rd 0 := funext (steady_const Rd hs)
  rw [hR, (step5_no_change_no_matter V S Z tr ψ0).1 (Rd 0) h0 htr n, sub_self]

/-- **A steady schedule gives the up and the down word one read** (FRAME-SIXTEEN-1 S1: the two read at one place, the
    width from frames `b` apart): `R (k + 3 b) = R k`. One read is one form, and one form gives no mixing between levels
    (`LightFamilies.word_blind_mixing_diagonal`). -/
theorem steady_words_one_read {Y : Type} (R : ℕ → Y → Y) (hs : Steady R) (k b : ℕ) : R (k + 3 * b) = R k := by
  rw [steady_const R hs, steady_const R hs k]

/-- **An axis's change is a change of the read.** With `(n . n')^2 < 1` and width `e < 1`, the reads differ. -/
theorem axis_change_changes (n n' : Read.Vec) (hn : Read.dot n n = 1) (hn' : Read.dot n' n' = 1) (e : ℝ)
    (he : e < 1) (hc : Read.dot n n' ^ 2 < 1) : Read.read n e ≠ Read.read n' e := by
  intro H
  have hi : ∀ i, n i = Read.dot n' n * n' i := by
    intro i
    have h := congrFun (congrFun H n) i
    simp only [Read.read, hn] at h
    have h1 : (1 - e) * (n i - Read.dot n' n * n' i) = 0 := by linarith
    rcases mul_eq_zero.mp h1 with h2 | h2
    · linarith
    · linarith
  generalize hcd : Read.dot n' n = c at hi
  have h1 : Read.dot n n = c ^ 2 * Read.dot n' n' := by simp only [Read.dot]; rw [hi 0, hi 1, hi 2]; ring
  have h2 : Read.dot n n' = c * Read.dot n' n' := by simp only [Read.dot]; rw [hi 0, hi 1, hi 2]; ring
  rw [hn, hn'] at h1
  rw [hn'] at h2
  rw [h2] at hc
  nlinarith

/-- **A width's change keeps every record along the axis.** At every width the read leaves a state along its axis as it
    was: a change of width alone writes no record along the axis, so it is not the ripples' change. -/
theorem width_keeps_axis (n : Read.Vec) (hn : Read.dot n n = 1) (e b : ℝ) : Read.read n e (b • n) = b • n := by
  have hd : Read.dot n (b • n) = b := by
    have : Read.dot n (b • n) = b * Read.dot n n := by
      simp only [Read.dot, Pi.smul_apply, smul_eq_mul]; ring
    rw [this, hn, mul_one]
  funext i
  simp only [Read.read, hd, Pi.smul_apply, smul_eq_mul]
  ring

/-- **A width's change is a change of the read** (on colour's axis): different widths give different reads. -/
theorem width_change_changes (e e' : ℝ) (h : e ≠ e') :
    Read.read ClosedGroup.colour e ≠ Read.read ClosedGroup.colour e' := by
  intro H
  have h0 := congrFun (congrFun H PlaceMove.classOneReal) 0
  have hc0 := PlaceMove.real_class_axes.2.2
  simp only [Read.read, hc0, mul_zero, zero_mul, add_zero] at h0
  have hv : PlaceMove.classOneReal 0 ≠ 0 := by
    simp only [PlaceMove.classOneReal, if_true, mul_one]
    exact (Real.sqrt_pos.mpr (by norm_num)).ne'
  exact h (mul_right_cancel₀ hv h0)

/-- **The three changes, related (viii).** The place's move is an axis's change at `c = 0`; every axis's change is a
    change of the read; a width's change is a change of the read that keeps every record along the axis, so it writes no
    ripples' record, and it is not an axis's change (one axis, `c = 1`); a steady schedule makes no excess and reads the
    up and the down word alike. So the excess (Step 5) needs any change; the ripples need an axis's change; the mixing, at
    one place, needs a width's change. -/
theorem three_changes :
    (Read.dot ClosedGroup.colour PlaceMove.classOneReal ^ 2 = 0 ∧
      Read.read ClosedGroup.colour 0 ≠ Read.read PlaceMove.classOneReal 0) ∧
    (∀ (n n' : Read.Vec), Read.dot n n = 1 → Read.dot n' n' = 1 → ∀ e : ℝ, e < 1 →
      Read.dot n n' ^ 2 < 1 → Read.read n e ≠ Read.read n' e) ∧
    (∀ e e' : ℝ, e ≠ e' → Read.read ClosedGroup.colour e ≠ Read.read ClosedGroup.colour e') ∧
    (∀ (n : Read.Vec), Read.dot n n = 1 → ∀ e b : ℝ, Read.read n e (b • n) = b • n) ∧
    Read.dot ClosedGroup.colour ClosedGroup.colour ^ 2 = 1 ∧
    (∀ {Y : Type} (R : ℕ → Y → Y), Steady R → ∀ k b : ℕ, R (k + 3 * b) = R k) := by
  obtain ⟨hc1, hc2, hc0⟩ := PlaceMove.real_class_axes
  refine ⟨⟨by rw [hc0]; norm_num, axis_change_changes _ _ hc1 hc2 0 (by norm_num) (by rw [hc0]; norm_num)⟩,
    axis_change_changes, width_change_changes, width_keeps_axis, by rw [hc1]; norm_num,
    fun R hs k b => steady_words_one_read R hs k b⟩

/-! ## 10. The end -/

/-- **Everything forced, with no argument.** -/
theorem end_to_end_forced :
    -- 1. ground
    (Step1 ∧ Step2 ∧ Step3 ∧ Step4 ∧ Step5 ∧ Step6 ∧ Step7 ∧ Step8 ∧ Step9 ∧ Step10 ∧
      Step11 ∧ Step12 ∧ Step12Least) ∧
    -- 2. the beat writes a third a frame, at every corner that turns
    (∀ n : Axis → Bool, n ≠ (fun _ => false) →
      written (Forced.corner n) 1 = 1 / 3 ∧ written (Forced.corner n) 3 = 1) ∧
    -- 3. the third is one over the turn's order, in time, space and the copies
    (∀ v : Read.Vec, (∀ a, v (a + 1) = v a) → Read.dot v v = 1 →
      v = ClosedGroup.colour ∨ v = -ClosedGroup.colour) ∧
    (∀ (k : Fin 3 → ℝ) (t : Fin 3 × ℕ), ReadLeak.leak k t
      = (1 - ClosedGroup.colour t.1 ^ 2) * Real.sin ((t.2 : ℝ) * k t.1 / 2) ^ 2) ∧
    -- 4. the whole: the colour axis, every class vector, the sixteen in light at every corner
    ForceWhole.MakesWhole (fun a : Fin 3 => ClosedGroup.colour a ^ 2) ∧
    (∀ n : Axis → Bool, n ≠ (fun _ => false) →
      ForceWhole.MakesWhole (fun w : {w : Word // Allowed w} =>
        (3 / 16 : ℝ) * ((w.1.2.2.2.1.toNat : ℝ) + written (Forced.corner n) (stepCount w.1) - 1) ^ 2)) ∧
    -- 5. the ladder: whole at scales 0..m at frame 3^(m+1), the cell and the step at frame 9
    (∀ m j : ℕ, j ≤ m → WholeAt j (3 ^ (m + 1))) ∧
    (∀ j : ℕ, tierBeat j / tierFrame j = 3) ∧
    (∀ m n : ℕ, 0 < n → WholeAt m n → 3 ^ (m + 1) ≤ n) ∧
    (∀ (e : ℝ) (k : ℕ), Read.dot ClosedGroup.colour
        ((ClosedGroup.groupBeat ClosedGroup.colour e ClosedGroup.third)^[k] ClosedGroup.colour) = 1) ∧
    -- 6. the carrier: never faster than light; light alone massless; mass where the thirds hold
    (∀ k₁ k₂ k₃ : ℝ, (Real.cos k₁ * Real.cos k₂ * Real.cos k₃) ^ 2 ≠ 1 →
      Tower.speedSquared k₁ k₂ k₃ ≤ 1) ∧
    (∀ lam : ℝ, 0 < lam → lam ≤ 1 → ∀ k : Axis → ℝ,
      (CompoundKeep.Kb lam k = 0 ↔ ∀ a, Real.cos (k a) = 1) ∧
      (CompoundKeep.Kb lam k ≠ 0 ↔ Phi k ≠ 0)) ∧
    -- 7. matter: the sixteen, three copies, rank one
    Fintype.card {w : Word // Allowed w} = 16 ∧
    (∀ (Γ : ℂ), Γ ≠ 0 → ∀ l : ℕ, (Locks.rate Γ l).rank = 1) ∧
    -- 8. the counts of the whole
    Whole.sumOver (fun _ t => t * t) / Whole.sumOver (fun q _ => q * q) = 3 / 8 ∧
    -- 9. the drive
    (∀ m₁ m₂ m₃ k₁ k₂ k₃ : ℤ, Drive.driven Drive.walkTurn m₁ m₂ m₃ k₁ k₂ k₃
      = Drive.frame Drive.walkTurn (m₁ * k₁) (m₂ * k₂) (m₃ * k₃)) ∧
    -- 11d. a move of the place leaves an occupation held copy by copy, and leaves a record on the read's axis share 0
    (∀ (l m : ℕ) (occ : Fin 3 → ℝ), classOccupation l occ = classOccupation m occ) ∧
    (∀ mm : ℕ, 1 ≤ mm →
      Read.dot ClosedGroup.colour ((Read.read PlaceMove.classOneReal 0)^[mm] ClosedGroup.colour) = 0) ∧
    -- 11c. the fill's deficit is the write rule's at every corner that turns; its weight under line G's 10
    (∀ n : Axis → Bool, n ≠ (fun _ => false) →
      (1 - written (Forced.corner n) 0) * (∫ x in (1 : ℝ)..3, x ^ ((1 : ℝ) / 2))
        + (1 - written (Forced.corner n) 1) * (∫ x in (3 : ℝ)..6, x ^ ((1 : ℝ) / 2))
        + (1 - written (Forced.corner n) 2) * (∫ x in (6 : ℝ)..9, x ^ ((1 : ℝ) / 2)) = FirstFillRate.walkDeficit) ∧
    (9.75 < FirstFillRate.walkDeficit ∧ FirstFillRate.walkDeficit < 9.76) ∧
    -- 11e. a steady place keeps no whole write
    (∀ g : ℝ, 0 < g → ∀ k : ℕ, ¬ RipplesEpoch.wholeAt (g + k * g) ≤ g + (k + 1) * g) ∧
    -- 11b. the neutrino rule's line across the middle axis (step 4's hU), and the third member reached at one sign
    (∀ (a : Fin 3) (t : ℝ), t ≠ 0 →
      NuOrbits.halfTurn ⁻¹' NuOrbits.plane a t = NuOrbits.plane a t → a = 1) ∧
    (∀ s : ℝ, s = 1 ∨ s = -1 → (NuMember.third_at s = 12 + 6 * Real.sqrt 3 ↔ s = 1)) ∧
    -- 12 (v). the two reads overlap by the third, and the overlap is the rule's third row
    (Read.dot ClosedGroup.colour middleAxis ^ 2 = 1 / Fintype.card (Fin 3) ∧
      Locks.ruleMass (Read.dot ClosedGroup.colour middleAxis) = 12 + 6 * Real.sqrt 3) ∧
    -- 12 (iv). no function the rows' CPT keeps gives the rule's masses
    (¬ ∃ L : NuOrbits.Row → ℝ, (∀ r, L r.cpt = L r) ∧
      (∀ r, r ≠ NuOrbits.Row.fastWith → Locks.ruleMass r.v = L r)) ∧
    -- 12 (viii). the read's three changes: an axis's change is a change; a width's change is a change that writes no
    -- record along the axis; a steady schedule makes no excess and reads the up and down word alike
    (∀ (n n' : Read.Vec), Read.dot n n = 1 → Read.dot n' n' = 1 → ∀ e : ℝ, e < 1 →
      Read.dot n n' ^ 2 < 1 → Read.read n e ≠ Read.read n' e) ∧
    (∀ e e' : ℝ, e ≠ e' → Read.read ClosedGroup.colour e ≠ Read.read ClosedGroup.colour e') ∧
    (∀ (n : Read.Vec), Read.dot n n = 1 → ∀ e b : ℝ, Read.read n e (b • n) = b • n) ∧
    (∀ {V : Type} [AddCommGroup V] (S : Spin V) {Z : Type} [AddCommGroup Z] (tr : (Site → V) → Z)
      (ψ0 : Site → V) (Rd : ℕ → (Site → V) → (Site → V)), (∀ n ψ, tr (Rd n ψ) = tr ψ) → ∀ n,
      tr (matterRun (walkFrame S) Rd ψ0 n) - tr (antiRun (walkFrame S) Rd ψ0 n)
        = tr (antiRun (walkFrame S) (delay Rd) ψ0 n) - tr (antiRun (walkFrame S) Rd ψ0 n)) ∧
    -- 11i. no reading of the frame's cosine reads `thirdWith` and not `thirdAgainst`
    (¬ ∃ P : ℝ → Bool, P (rowCos .thirdWith) = true ∧ P (rowCos .thirdAgainst) = false) ∧
    -- 11j. the partner has its word's beat on the carrier, at every strength and mode, and is massive where the word is
    (∀ lam : ℝ, 0 < lam → lam ≤ 1 → ∀ (k : Axis → ℝ) (ω b1 b2 b3 : ℝ),
      PartnerTraceWord.herm2 (PartnerTraceWord.trSpin (PartnerTraceWord.carrier
          (Real.cos (CompoundKeep.Kb lam k / 2)) (Real.sin (CompoundKeep.Kb lam k / 2)) (Real.cos ω) b1 b2 b3))
        = ((2 * Real.cos ω * Real.cos (CompoundKeep.Kb lam k) : ℝ) : ℂ) • (1 : PartnerTraceWord.M2) ∧
      (CompoundKeep.Kb lam k ≠ 0 ↔ Phi k ≠ 0)) ∧
    -- 11k. the wall's symmetry: of the breakings that lift the soft terms, exactly charge 2 keeps dimension four
    -- forbidden, and it opens the proton operator `16^4`
    (∀ q : ZMod 4, q = 1 ∨ q = 3 → ∀ s : ZMod 4, softLifted s →
      ((¬ allowedWith q s 1 1 ∧ ¬ allowedWith q s 3 0 ∧ ¬ allowedWith q s 1 2) ↔ s = 2)) ∧
    (∀ q : ZMod 4, q = 1 ∨ q = 3 → allowedWith q 2 4 0) ∧
    -- 11l. the family's coupling is the colour axis's component; the charge-free word is the sixteen's one
    ClosedGroup.colour 0 = 1 / Real.sqrt 3 ∧
    (∀ w : Word, Allowed w → ((charge6 w = 0 ∧ isospin4 w = 0 ∧ hyper12 w = 0) ↔ w = NeutrinoSeesaw.nuc)) ∧
    -- 11m. the rule's period-3-or-6 rows are massive carriers at every strength
    (∀ lam : ℝ, 0 < lam → lam ≤ 1 → ∀ s : ℝ, (s = 1 ∨ s = -1) →
      CompoundKeep.Kb lam (NuStep9.row (Real.pi / 4) (s * (Real.pi / 4)) 0) ≠ 0) ∧
    -- 11n. antiparticles from the walk's own travel on the plane `k_2 = 0`, for every read axis with `n_y = 0`
    (∀ (k₁ k₃ : ℝ) (n : Read.Vec) (hn : Read.dot n n = 1) (θ : ℝ), n 1 = 0 →
      Antiparticle.thetaGrp (Antiparticle.readUnitaryGrp n hn θ * Antiparticle.liftSysUnitary (travelPlane k₁ k₃))⁻¹
        = Antiparticle.liftSysUnitary (travelPlane k₁ k₃) * Antiparticle.readUnitaryGrp n hn θ) ∧
    -- 11n. antiparticles from the walk's own CPT map, at every wave number, for the read on colour's axis
    (∀ θ : ℝ, WalkCPT.cpt (WalkCPT.readOp ClosedGroup.colour ClosedGroup.colour_unit θ * WalkCPT.travelOp)⁻¹
      = WalkCPT.travelOp * WalkCPT.readOp ClosedGroup.colour ClosedGroup.colour_unit θ) ∧
    -- 11j. of the four placements of the partner's coupling on the beat, exactly one gives the beat's `27`
    (∀ e s : Bool, PartnerYukawa.factor e s = 27 ↔ e = true ∧ s = true) :=
  ⟨straight_line,
    fun n hn => ⟨(write_rule_at_corners n hn).2.1, (write_rule_at_corners n hn).2.2.2⟩,
    turn_fixed_unit_is_colour, leak_is_colour_third,
    whole_colour_axis, whole_sixteen_light_at_corners,
    fun m j hj => whole_below m j hj, own_frames_three, whole_first_at,
    fun e k => (ladder_whole_on_colour e 0 0 0 0 1 one_pos).1 k,
    Tower.never_faster_than_one,
    fun lam hl0 hl1 k => ⟨(link_carrier_mass lam hl0 hl1 k).2.1, (link_carrier_mass lam hl0 hl1 k).2.2.1⟩,
    Tower.sixteen, (link_matter.2.2.2.2.2.2.2.2.2.1),
    Whole.weak_angle,
    link_drive.1,
    move_keeps_fill.1,
    fun mm hmm => RipplesEpoch.move_kills _ _ PlaceMove.real_class_axes.2.2 mm hmm,
    fun n hn => (link_first_fill _ (Forced.corner_turns n (Forced.pis_ne_zero_of_ne n hn))).1,
    FirstFillRate.walk_deficit_window,
    RipplesEpoch.steady_never_whole,
    NuMember.rule_line_middle, NuMember.third_rule_iff,
    ⟨two_reads.1, two_reads.2.2.2.2.2.1⟩,
    pairs_differ.2.2.1,
    axis_change_changes, width_change_changes, width_keeps_axis,
    fun S _ _ tr ψ0 Rd htr n => excess_is_delay S tr ψ0 Rd htr n,
    weak_read_not_parity,
    link_partner_carrier.1,
    wall_symmetry.2.2.2.2.1, fun q hq => (wall_symmetry.2.2.2.2.2 q hq).1,
    link_third_family.2.1, NeutrinoSeesaw.charge_free_unique,
    fun lam hl0 hl1 s hs => (link_nu_carrier.1 lam hl0 hl1 s hs).2,
    fun k₁ k₃ n hn θ hny => antiparticle_walk k₁ k₃ n hn θ hny, WalkCPT.antiparticle_frame_walk, PartnerYukawa.forced⟩

/-- **End to end with the ruled principles.** What is forced, and with holonomics and the write rule: the unified
    coupling `8 pi` at the cell, light's `3/16` and the dark ratio `16/3`; and on the tilt's ladder the bit whole at
    frame `9` at every scale the first frame's holder spans and not before, the same frame for every tilt tier, so
    every tier's variance is `j^2` times one shift's: the ladder flat. -/
theorem end_to_end_ruled (r : Ruled) :
    (Step1 ∧ Step2 ∧ Step3 ∧ Step4 ∧ Step5 ∧ Step6 ∧ Step7 ∧ Step8 ∧ Step9 ∧ Step10 ∧
      Step11 ∧ Step12 ∧ Step12Least) ∧
    (4 * Real.pi / ForceWhole.coupling ClosedGroup.colour 0 r.actAngle = 8 * Real.pi ∧
      r.lightCoupling = 3 / 16 ∧ 1 / r.lightCoupling = 16 / 3) ∧
    ((∀ s, 3 ^ s ≤ r.holderAcross → WholeAt s 9) ∧
      (∀ n, 0 < n → (∀ s, 3 ^ s ≤ r.holderAcross → WholeAt s n) → 9 ≤ n) ∧
      (∀ j k : ℕ, RipplesWrite.writeFrame j = RipplesWrite.writeFrame k ∧ RipplesWrite.writeFrame j = 9)) ∧
    (∀ (j : ℕ) (q : ℝ), (RipplesTilt.wholeOnLadder j (1 / (1152 * Real.pi))) ^ 2 * q
      = (j : ℝ) ^ 2 * ((1 / (1152 * Real.pi)) ^ 2 * q)) ∧
    -- holonomics at every scale: from any breaking scale `v` up to any `c`, `8 pi` with no running
    (∀ v c : ℝ, v ≤ c →
      (∀ μ ∈ Set.Icc v c, r.forceAt v μ = 1 / 2 ∧ 4 * Real.pi / ((r.forceAt v μ : ℚ) : ℝ) = 8 * Real.pi) ∧
      GaugeCarryPaid.oneLoopCoeff (r.forceAt v) v c = 0) ∧
    -- light's `3/16` at every scale above the breaking, and the record's hand there, light's share of the price
    -- difference at the walk's strength (HAND-6)
    (∀ v μ : ℝ, v ≤ μ → r.lightAt v μ = 3 / 16 ∧ (r.lightAt v μ : ℝ) * dOne = 3 / 16 * dOne) ∧
    -- the occupation's fill, the write's deficit, weight `9.754`
    (r.fillDeficit 0 = 1 ∧ r.fillDeficit 1 = 2 / 3 ∧ r.fillDeficit 2 = 1 / 3 ∧
      r.fillDeficit 0 * (∫ x in (1 : ℝ)..3, x ^ ((1 : ℝ) / 2))
        + r.fillDeficit 1 * (∫ x in (3 : ℝ)..6, x ^ ((1 : ℝ) / 2))
        + r.fillDeficit 2 * (∫ x in (6 : ℝ)..9, x ^ ((1 : ℝ) / 2)) = FirstFillRate.walkDeficit) ∧
    -- the partners' soft terms held (ruled 2026-12-14): `A = -M` and the sum rule `sigma = M^2`, the split owed
    (∀ A M : ℝ, PartnerScale.betaTrilinear r.legYukawa legC A M = 0 ↔ A = -M) ∧
    (∀ (M : ℝ) (p : Fin 3) (sigma : ℝ),
      PartnerScale.betaScalar r.legYukawa legC p sigma (-M) M = 0 ↔ sigma = M ^ 2) := by
  obtain ⟨hw, hl, h9, hf⟩ := tilt_write_frame r.holderAcross r.holder_span
  rw [h9] at hw hl hf
  refine ⟨end_to_end_forced.1,
    ⟨(force_coupling r).2.1, (light_coupling r).1, (dark_is_light_inverse r).1⟩,
    ⟨hw, hl, hf⟩,
    fun j q => (RipplesWrite.flat_keeps_tilt j q 1 1 one_pos).1, fun v c hvc => ?_,
    fun v μ h => ⟨(light_above r v μ h).1, (link_hand r v).1 μ h⟩, fill_ruled r,
    fun A M => (link_partner_scale r A M 0).1, fun M p sigma => (link_partner_scale r 0 M 0).2.1 p sigma⟩
  obtain ⟨hall, _, _, _, hb⟩ :=
    carry_paid_above v c hvc (r.forceAt v) (r.brokenAt v) (r.force_whole_every_scale v)
  exact ⟨hall, hb⟩

/-- **End to end.** The ruled chain, and with the measured numbers and the debts: a kept state walking one cell a
    frame; the neutrino masses and their gaps' ratio `33.361` from the lightest; the ripples' tilt `0.968`; the meeting
    scale `M*` below the cell and `8 pi` carried from it to the cell with no running; light's `3/16` and the dark ratio
    `16/3` at `M*`; the last move at `21330 < t < 21480` frames, its whole frame after the group breaks; with `Owed` the
    hand at the last move under `1.21e-5` and more than `333` times under the steady hand, and the light weak-read rows'
    masses `m1`, `4 m1`, `(12 + 6 sqrt 3) m1`, with that weak read no reading of the frame's cosine; the masses `8.9616` meV and the sum `61.36` to `61.38` meV. The electron's term (44) has no
    Lean object and is named in `Owed`'s docstring. -/
theorem end_to_end (r : Ruled) (m : Measured) (e : EngineRead) (o : Owed m e) :
    (Step1 ∧ Step2 ∧ Step3 ∧ Step4 ∧ Step5 ∧ Step6 ∧ Step7 ∧ Step8 ∧ Step9 ∧ Step10 ∧
      Step11 ∧ Step12 ∧ Step12Least) ∧
    (4 * Real.pi / ForceWhole.coupling ClosedGroup.colour 0 r.actAngle = 8 * Real.pi ∧
      r.lightCoupling = 3 / 16 ∧ 1 / r.lightCoupling = 16 / 3) ∧
    (∀ j k : ℕ, RipplesWrite.writeFrame j = RipplesWrite.writeFrame k ∧ RipplesWrite.writeFrame j = 9) ∧
    -- one top speed: a state the read keeps walks the bare walk (the electron's state is 44's)
    (∀ (S : Spin Read.Vec) (ψ : Site → Read.Vec),
      (∀ r : Fin 3, ∀ x i, run S (frame r) ψ x i
        = Read.dot ClosedGroup.colour (run S (frame r) ψ x) * ClosedGroup.colour i) →
      ∀ (rr : Fin 3) (e : ℝ), travelThenRead S rr (siteRead ClosedGroup.colour e) ψ = run S (frame rr) ψ) ∧
    -- the neutrino masses and gaps from the lightest (Measured)
    (nuMass o (-1) = o.m1 ∧ nuMass o 0 = 4 * o.m1 ∧ nuMass o (1 / Real.sqrt 3) = (12 + 6 * Real.sqrt 3) * o.m1 ∧
      (nuMass o (1 / Real.sqrt 3) ^ 2 - nuMass o (-1) ^ 2) / (nuMass o 0 ^ 2 - nuMass o (-1) ^ 2) = Locks.gapRatio ∧
      33.36 < Locks.gapRatio ∧ Locks.gapRatio < 33.362) ∧
    -- the ripples' tilt (Measured)
    (0.9679 < 1 - 2 / m.lnK1 ∧ 1 - 2 / m.lnK1 < 0.9681) ∧
    -- 11a. the meeting scale below the cell, and 8 pi carried from it to the cell with no running
    (1.3528e16 < meeting m o ∧ meeting m o < 1.3530e16 ∧ meeting m o ≤ cellScale m) ∧
    (∀ μ ∈ Set.Icc (meeting m o) (cellScale m), r.forceAt (meeting m o) μ = 1 / 2 ∧
      4 * Real.pi / ((r.forceAt (meeting m o) μ : ℚ) : ℝ) = 8 * Real.pi) ∧
    GaugeCarryPaid.oneLoopCoeff (r.forceAt (meeting m o)) (meeting m o) (cellScale m) = 0 ∧
    -- 12 (vi). light's 3/16 and the dark ratio 16/3 at the meeting scale
    (r.lightAt (meeting m o) (meeting m o) = 3 / 16 ∧ 1 / r.lightAt (meeting m o) (meeting m o) = 16 / 3) ∧
    -- 11e and 12 (i). the epoch, and its whole frame after the group breaks
    (21330 < m.epoch ∧ m.epoch < 21480) ∧
    T0 m.planck e.hH0 cellA (3 * m.epoch) < meeting m o ∧
    -- 12 (iii). the hand at the last move (Owed, 44 and 117)
    -- (with `x0LightShare` light's share of the electron's whole deficit, not the record's hand)
    (epochHand o < 1.21e-5 ∧ 333 * epochHand o < 3 / 16 * e.x0) ∧
    -- 11k and item 12: the proton operator's suppression at the partner scale over the wall's (EngineRead)
    (1.017e-13 < e.partnerScale / e.wallScale ∧ e.partnerScale / e.wallScale < 1.018e-13) ∧
    -- 12 (iii'). the same with the hand as the record defines it, the difference of the two prices (HAND-6)
    (197 * epochHand o < 3 / 16 * (e.dGamma1 - e.dF1) ∧ |o.strength - lamStar| < 3.74e-4) ∧
    -- 11b. the third neutrino's mass (Owed, 118), and the masses at the measured lightest
    ((∀ r, r ≠ NuOrbits.Row.fastWith → o.weakRead r = true →
        nuMass o r.v = o.m1 ∨ nuMass o r.v = 4 * o.m1 ∨ nuMass o r.v = (12 + 6 * Real.sqrt 3) * o.m1) ∧
      o.weakRead NuOrbits.Row.thirdAgainst = false ∧
      (¬ ∃ P : ℝ → Bool, ∀ r, o.weakRead r = P (rowCos r)) ∧ 4 * o.m1 = 8.9616 ∧
      61.36 < o.m1 + 4 * o.m1 + (12 + 6 * Real.sqrt 3) * o.m1 ∧
      o.m1 + 4 * o.m1 + (12 + 6 * Real.sqrt 3) * o.m1 < 61.38) := by
  have hm := NuMember.masses_at_m1
  unfold NuMember.m1 at hm
  have hcm := counts_at_meeting r m o
  have hlm := hand_at_last_move m o
  refine ⟨(end_to_end_ruled r).1, (end_to_end_ruled r).2.1, (end_to_end_ruled r).2.2.1.2.2,
    fun S ψ hk rr e => (kept_one_cell S ψ hk rr e).1,
    neutrino_gaps m o,
    (ripples_tilt m).1,
    meeting_window m o, (link_gauge_carry r m o).1, (link_gauge_carry r m o).2.2,
    ⟨hcm.2.2.1, hcm.2.2.2.2.1⟩,
    (link_ripples_epoch m).2.2.1,
    by rw [e.hH0_value]; exact (order_of_events m o 25.1067 (by norm_num)).2.2,
    ⟨hlm.1, by rw [e.x0_value]; exact hlm.2.1⟩, (proton_suppression e).1, ⟨by rw [e.dGamma1_value, e.dF1_value]; exact (hand_at_last_move_diff m o).1, (hand_at_last_move_diff m o).2.2.1⟩,
    ⟨?_, ?_, ?_, ?_, ?_, ?_⟩⟩
  · exact (neutrino_owed m o).1
  · exact (neutrino_owed m o).2.1
  · exact (neutrino_owed m o).2.2
  · rw [o.m1_link, m.rhoQ_value]; exact hm.1
  · rw [o.m1_link, m.rhoQ_value]; exact hm.2.2.2.1
  · rw [o.m1_link, m.rhoQ_value]; exact hm.2.2.2.2

end

end CIRISHolon.EndToEnd
