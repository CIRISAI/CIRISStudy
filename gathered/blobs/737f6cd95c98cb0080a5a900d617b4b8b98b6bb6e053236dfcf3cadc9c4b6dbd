# END-TO-END audit for M4: F10a, F10b and B14a

2026-12-18, on `docs/f10-audit` from `origin/main` at `fd430a56`; task IDs from the draft GANTT on
`docs/gantt-m4-review`. This page classifies every hypothesis of the chain's entry points against the record as it
stands: the Lean sources, `END_TO_END.md` and the conformance records. Method: reading; every class cites a file and
line, a Lean theorem or a run record. Root documents (`CLAUDE.md`, `STEELMAN.md`, `CAMPAIGNS.md`)
and `papers/` are cited by name; any other record named without a folder is in `conformance/unify/`, `omega/` is
`conformance/omega/`, and Lean files are in `lean/CIRISHolon/`. It moves no row. The research lead rules.

## The count

| ledger | hypotheses | carried | owed | run | ruled | outside the chain |
|---|---|---|---|---|---|---|
| `END_TO_END.md`, rows 1 to 104 | 104 | 82 | 7 | 1 | 10 | 4 |
| `EngineRead`, R1 to R12 | 12 | 0 | 1 | 11 | 0 | 0 |
| `end_to_end`'s binders the ledger leaves out (`Measured.rhoQ_pos`, `Owed.share_range`) | 2 | 1 | 1 | 0 | 0 | 0 |
| `short_chain`: `NuThirdRead.Rows`, N1 to N4 | 4 | 0 | 0 | 4 | 0 | 0 |
| `rca_end_to_end` and `contact_end_to_end`: the return algebra, RA1 to RA8 | 8 | 4 | 1 | 0 | 0 | 3 |
| `rca_end_to_end`: `EffectiveCone`, EC1 and EC2 | 2 | 0 | 2 | 0 | 0 | 0 |
| `contact_end_to_end`: the cone's binders, CC1 to CC8 | 8 | 7 | 1 | 0 | 0 | 0 |
| `end_to_end_forced`, `link_gauge_group` | 0 | | | | | |
| **all** | **140** | **94** | **13** | **16** | **10** | **7** |

- **Run:** 14 with their gates met; row 92 and R10 with no gate on the record.
- **Owed:** 13 hypotheses on seven runs owed: E6 → E7 (rows 14, 15, 55, R9); C19 and C20 (row 47); C21 (row 93); B4
  with E1 (rows 59, 63); B25 → B26 → B27 (`share_range`); C11 → C12 (RA8); A14 with B16 and B13 → B14 (EC1, EC2, CC8).
- **Ruled:** 10 rows on seven fields of `Ruled`. F10b counts them apart, with row 24, whose discharge passes through a
  ruled field, and the definition `RipplesTilt.wholeOnLadder`, a ruling that enters with no binder.
- `short_chain`'s `ruled` binder is the same `Ruled` and adds no row.

## The classes

- **carried**: met by a proof or an observation. Discharged in Lean from a definition or an earlier link; stated for
  every value, the theorem keeping the value quantified; a measured observable with its source; or a derivation on the
  record whose regime matches the use. F10b's verdict: derived with hypotheses matching.
- **owed**: the chain takes the hypothesis at a physical object or value that the record neither derives nor reads.
  Each is named once with the run owed and its GANTT ID. F10b's verdict: a derivation owed.
- **run**: met by numbers a host or an instrument wrote, each with its record's gate: met, or no gate.
- **ruled**: a field of `Ruled`, a principle the research lead ruled; counted apart in F10b.
- **outside the chain**: a hypothesis of a theorem no chain theorem cites, or a binder no proof uses.

## F10a

A bare `:N` is a line of the file named last before it in the same cell or paragraph, or of `EndToEnd.lean` when none
is named.

### The binders of each entry point

Read from the sources. `Ruled`, `Measured`, `EngineRead`, `Owed` and `Rows` are counted by their `Prop` fields.

| entry point | `Prop` binders | in `END_TO_END.md` | not in it |
|---|---|---|---|
| `end_to_end_forced` (`EndToEnd.lean:2069`) | 0 | | |
| `end_to_end_ruled` (`:2198`) | `Ruled`: 7 | rows 11, 12, 23, 32, 40, 41, 49, 61, 62, 68 | |
| `end_to_end` (`:2243`) | `Ruled` 7, `Measured` 10, `EngineRead` 12, `Owed` 4 | the above; rows 14 to 16, 42, 55, 56, 66; R1 to R12; rows 47, 59, 93 | `Measured.rhoQ_pos` (`:330`), `Owed.share_range` (`:478`) |
| `EndToEndShort.short_chain` (`EndToEndShort.lean:65`) | `Rows` 4, `Ruled` 7 | the `Ruled` rows | `Rows`' four fields |
| `RelationalEndToEnd.rca_end_to_end` (`RelationalEndToEnd.lean:588`) | 10 | | all ten |
| `ContactEndToEnd.contact_end_to_end` (`ContactEndToEnd.lean:142`) | 16, eight shared with `rca_end_to_end` | | all sixteen |
| `EndToEndGroup.link_gauge_group` (`EndToEndGroup.lean:20`) | 0 | | |

Distinct `Prop` binders: 55. `END_TO_END.md` holds 31 of them (the seven `Ruled` fields as ten rows, nine `Measured`
fields as seven rows, twelve `EngineRead` fields, three `Owed` fields) and leaves out 24. The three newer entry points
were committed after the ledger's last change, `98d0bb9e`: `short_chain` at `fa154072`, `rca_end_to_end` at
`2cac980f`, `contact_end_to_end` at `6b8f0123` and `3fbaf1b9`.

Eighteen theorems of `EndToEnd.lean` are cited by no theorem, so no entry point reaches them: `link_ground`,
`link_whole_counts`, `link_write_where`, `link_place_move`, `link_nu_member`, `expansion_at_cell`, `link_x0_share`,
`link_light_families`, `link_nu_rows`, `link_seesaw`, `link_proton`, `link_walk_cpt`, `three_changes`,
`steady_no_excess`, `hand_two_rows`, `frame_nine_and_shift`, `massive_writes_thirds`, `diff_hand_window`. Each is
named only at its declaration and in comments. The rows below keep the ledger's own reach, the file's links.

### `END_TO_END.md`, rows 1 to 104

| # | hypothesis | class | evidence |
|---|---|---|---|
| 1 | `driven_frame_scaled_mode`, `h` | carried | `Drive.walk_adds` (`DriveProgram.lean:293`) in `link_drive` (`EndToEnd.lean:1051`) |
| 2 | `tripled_is_driven`, `h` | carried | the same, `link_drive` |
| 3 | `kick_proportional_is_turn`, `h` | carried | the same, `link_drive` |
| 4 | `three_copies`, `h` | carried | `Drive.walk_adds` in `link_matter` (`:960`) |
| 5 | `three_copies`, `p` | carried | `Drive.walk_period32` (`DriveProgram.lean:303`) in `link_matter` |
| 6 | `group_gives_whole`, `hn` | carried | `keystone` (`:614`) in `ladder_whole_on_colour` (`:809`) |
| 7 | `group_gives_whole`, `hoff` | carried | `colour_off_z` (`:799`) in `ladder_whole_on_colour` |
| 8 | `step3_thirds`, `Phi k ≠ 0` | carried | `Forced.corner_turns` (`Forced.lean:103`) in `write_rule_at_corners` (`EndToEnd.lean:522`) |
| 9 | `squared_charge_group_read`, `hk` | carried | `Forced.corner_turns` in `whole_sixteen_light_at_corners` (`:729`) |
| 10 | `light_whole`, `hform` | carried | its definition, `rfl`, in `light_coupling` (`:1024`) |
| 11 | `chain_first_order`, `hfill` | ruled | `Ruled.act_fills` (`:282`); F10b |
| 12 | `light_whole`, `hone` | ruled | `Ruled.light_whole` (`:287`); F10b |
| 13 | `kept_frame_one_cell`, `hkept` | carried | stated for every state in `kept_one_cell` (`:942`); `end_to_end` keeps the quantifier (`:2250` to `:2253`). The electron's instance is B5's charged pole |
| 14 | `ns_window`, `h1`, `h2` | owed | `Measured.lnK1_window` (`:325`) holds `ln K1 = 62.411`, which `omega/FIRST_RIPPLES_NOTE.md:26-31` computes from today's temperature and the pivot through H0, the radiation era from the first frame at `g* = g*s = 228.75` (`omega/FIRST_HEAT3_STAKE.md:26-36`). Owed: E6 → E7, the walk's `a(t)`, `H(t)` and `T(t)` from the first frame, which turn today's `T` and `k*` into the count |
| 15 | `running_window`, `h1`, `h2` | owed | as row 14 |
| 16 | `group_gives_whole`, `hx : 0 < x` | carried | true of every count of scales above one; in `ripples_tilt` (`:818`) it comes from row 14's window (`:824`) |
| 17 | `rate_rank_one`, `hΓ` | carried | stated for every `Γ ≠ 0` in `link_matter` |
| 18 | `antiparticle_frame`, `hF`, `hU` | carried | stated for every group and CPT map in `link_matter`; the walk's own map meets both (rows 97, 98) |
| 19 | `StrongCP` (`StrongCP.lean:129`), `hu`, `hd` | carried | stated for every pair of Hermitian non-negative forms in `link_matter` |
| 20 | `reading_forced_sm`, `hl`, `h` | carried | stated for every reading in `link_matter` |
| 21 | `Whole.shares`, `hg`, `he`, `hy` | carried | stated for every coupling in `link_whole_counts` (`:1036`) |
| 22 | `no_run_on`, `hm` | carried | `GaugeCarryPaid.one_multiplet_above` (`GaugeCarryPaid.lean:66`) through `carry_paid_above` (`EndToEnd.lean:1153`) in `link_gauge_carry` (`:1176`); `act` is one multiplet at and above the breaking by its definition, the breaking at `M*` (`GaugeCarryPaid.lean:15-18`, `GAUGE_CARRY_PAID.md`) |
| 23 | `no_run_on`, `hone` | ruled | `Ruled.force_whole_every_scale` (`:299`); F10b |
| 24 | `b_zero`, `hrun` | carried | the definition `oneLoopCoeff` (`GaugeCarryPaid.lean:93`), zero by `carry_paid` (`GaugeCarryPaid.lean:99`) in `link_gauge_carry` and `end_to_end`; the zero comes through row 23's field (F10b) |
| 25 | `window_ns`, `hy`, `hv` | outside | no chain theorem cites `window_ns` (`RipplesTilt.lean:155`); W-SHARP's centroid `1.6255`, a closed form with the referee test `w_sharp_centroid_in_ln_x` (`omega/FIRST_RIPPLES_NOTE.md:80-81`), enters the chain inside row 55 |
| 26 | `bit_shift_at_cell`, `ha` | carried | `cell_from_one_word` in `frame_nine_and_shift` (`:857`, `:864`) |
| 27 | `size_window`, `hy1`, `hy2` | outside | no chain theorem cites it; the size is E11's (campaign 117) |
| 28 | `sixteen_over_three`, `hS`, `hP` | outside | no chain theorem cites it; the next order is F4's (campaign 139) |
| 29 | `shift_at_nine`, `ha` | carried | `cell_from_one_word` in `frame_nine_and_shift` |
| 30 | `step3_thirds`, `Phi k ≠ 0` | carried | `massive_iff_turns` (`:894`) in `massive_writes_thirds` (`:899`) |
| 31 | `CompoundKeep`, `hl0`, `hl1` | carried | stated for every strength in `(0, 1]` in `link_carrier_mass` (`:928`) |
| 32 | `held_iff`, `hdiam` | ruled | `Ruled.holder_span` (`:291`); F10b |
| 33 | `size_at_nine_window`, `hy1`, `hy2` | outside | no chain theorem cites it; E11's (campaign 117) |
| 34 | `still_read_writes_nothing`, `hn`, `h0` | carried | stated for every unit axis and state in `link_write_where` (`:1069`) |
| 35 | `record_at_the_change` | carried | stated for every such change in `link_write_where` |
| 36 | `place_move_is_c_zero`, `hS`, `hy1`, `hy2`, `hm` | carried | stated for every holder, window and count in `link_place_move` (`:1093`) |
| 37 | `ripples_angle`, `hR` | carried | `OwedPay.rate_commutes` (`OwedPay.lean:83`) at `Locks.rate Γ l` in `link_place_move` (`EndToEnd.lean:1106`) |
| 38 | `ripples_angle`, `hv`, `hv0`, `hrank` | carried | stated for every axis in `link_place_move` |
| 39 | `carry_paid`, `hle` | carried | `meeting_scale` (`GaugeCarryPaid.lean:147`) and `cellA_bounds` (`EndToEnd.lean:1122`) in `meeting_window` (`:1139`), from row 42's values and row 93's `m1` (`:1142`) |
| 40 | `carry_paid_above`, `hol` | ruled | `Ruled.force_whole_every_scale`; F10b |
| 41 | `light_whole` above `v`, `hone` | ruled | `Ruled.light_whole_every_scale` (`:305`) in `light_above` (`:1187`); F10b |
| 42 | `meeting_scale`'s values | carried | measured: `v_u = 174.10` GeV, `rho_Lambda^(1/4) = 2.2404` meV, `E_Pl = 1.22089e19` GeV (`:331`, `:334`, `:337`; `TABLE_ROWS1_NOTE.md:9-14`) |
| 43 | `three_sixteens_off`, `hL` | carried | met at `L = 6.71` in `counts_at_meeting` (`:1198`); the clause used, `|25.2511 - 8 pi| < 0.12`, holds at every `L`. `25.2511` is the DR-bar `1/alpha_U` that gives `1/alpha_em(M_Z) = 127.951` in TABLE-ROWS-2's two-loop run, pinned by HALF-1's stake (`table_rows2/one_coupling.txt:4`; `HALF1_STAKE.md:11`), a literal (`GaugeCarryPaid.lean:162`) |
| 44 | `lightest_needs_unit` | carried | stated for every component in `link_nu_member` (`:1219`) |
| 45 | `rule_line_middle`, `ht`, `hU` | carried | stated for every axis, frame and read in `link_nu_member` and `end_to_end_forced` |
| 46 | `third_rule_iff`, `hs` | carried | stated for both signs |
| 47 | `Owed.weakRead`, `weak_light` | owed | `:466-469`. The walk's own weak read has this form: `NuWeakRead.weakRead_table` derives it from the beat's parity read against moving with the read, which is the record's weak bit at every corner (`NuWeakRead.lean:480`), and the one added term, the direction, is read on the kernel: the walk takes the member that moves with the read (NU-DOSE-1 under amendment 8, `short_chain`'s N1 to N4 through `NuThirdRead.sign_with`; KEPT-READ-1; HOP-READ-1). No entry point cites `weakRead_table`; `end_to_end` takes the read as a binder. Owed: C19, the rule's rows on the beat (`kept_read1/BEAT_ROWS.md`), with C20, the rest row's edge, where `rest`'s beat cosine is `0` exactly (`NuWeakRead.lean:61`; `CAMPAIGNS.md:1513`; campaign 118) |
| 48 | `walkDeficit` | carried | `write_rule` in `link_first_fill` (`:1237`) |
| 49 | `FirstFillRate` (a) | ruled | `Ruled.fill_is_record` (`:312`); F10b |
| 50 | `expansion_per_frame`, `ha` | carried | `cellA_bounds` in `expansion_at_cell` (`:1263`) |
| 51 | `move_kills`, `hc` | carried | `PlaceMove.real_class_axes` (`PlaceMove.lean:202`) in `link_ripples_epoch` (`EndToEnd.lean:1303`) |
| 52 | `kept_is_last_c`, `hc` | carried | the same |
| 53 | `epoch_window`, `ha` | carried | `cellA_sq` (`:1120`) |
| 54 | `epoch_window`, `hC1`, `hC2` | carried | `RipplesJoin.join_coeff_window` (`RipplesJoin.lean:83`) at `Measured.pivotY` (`EndToEnd.lean:1314`), so on row 55 |
| 55 | `join_coeff_window`, `hy1`, `hy2` | owed | `Measured.pivotY_window` (`:340`) is `ln K1` plus W-SHARP's centroid `1.6255` (`omega/FIRST_RIPPLES_NOTE.md:80-81`): the centroid is a closed form; `ln K1` is row 14's, owed with it |
| 56 | `epoch_window`, `ht`, `hA` | carried | `A_s = 2.099e-9`, measured (Planck 2018; `:343`); the epoch is the frame that size fixes under RipplesJoin's law (`epoch_size`, `:349`), its window taking `C` from row 54 |
| 57 | `steady_never_whole`, `hg` | carried | stated for every gap |
| 58 | `hand_at_epoch_number`, `ht` | carried | `epoch_window` through `link_ripples_epoch` in `hand_at_last_move` (`:1488`) |
| 59 | `hand_at_epoch_number`, `hwhole` | owed | `Owed.last_write_whole` (`:481`). Owed: B4, the strength B4a finds and the mechanism, F3's contact, that holds the read there from the last move on, with E1's bound after the last move (campaigns 44, 117, 133) |
| 60 | `hand_is_light_share`, `hg` | carried | `Whole.isospin_sq` at `g2 = 1/2` in `link_x0_share` (`:1343`); the ledger's `link_hand_epoch` names no Lean theorem |
| 61 | `hand_is_light_share`, `he` | ruled | `Ruled.light_whole_every_scale` in `link_x0_share` (`:1344-1347`); F10b |
| 62 | `hand_steady`, `he` | ruled | the same field, through `light_above` (`:1352`); F10b |
| 63 | `hand_steady`, `hX` | owed | met at one value: the constant function `fun _ => 0.0213699295377` with `fun _ _ => rfl` (`:1351-1352`). The price the same on the span is the strength held: row 59's B4 and E1 |
| 64 | `fails_at_join_epoch`, `ht` | carried | `epoch_window` in `hand_at_last_move` (`:1496`) |
| 65 | `fails_below_meeting`, `ht` | carried | the same (`:1499`) |
| 66 | `fails_below_meeting`, `he` | carried | stated for every `e2` above the floor; the floor `1/127.95`, measured (`:353`) |
| 67 | `level_scale`, `level_ratio_scale`, `hε` | carried | stated for every turn in `link_light_families` (`:1359`) |
| 68 | `PartnerScale`, `h : NoRun` | ruled | `Ruled.soft_hold` (`:318`); F10b |
| 69 | `order_of_events`, `hh` | carried | stated for every `h ≥ 25` (`:1406`); `end_to_end` takes R9's `25.1067` (`:2295`) |
| 70 | `PartnerScale`, `hc`, `hp` | carried | `legC_pos` (`:261`): SO(10)'s `C(16) = 45/8`, `C(10) = 9/2` at `g^2 = 1/2` |
| 71 | `step5`, second clause, `Rs` | carried | the definition `delay` in `excess_is_delay` (`:1980`) |
| 72 | `step5`, `htr` | carried | stated for every schedule in `excess_is_delay` and `end_to_end_forced` |
| 73 | `step5`, first clause | carried | stated for every steady schedule in `steady_no_excess` (`:1991`) |
| 74 | `axis_change_changes` | carried | stated for every change (`:2005`) |
| 75 | `width_change_changes` | carried | stated for every pair (`:2036`) |
| 76 | `rows_off_corners`, `hs` | carried | stated for both signs in `link_nu_rows` (`:1586`) |
| 77 | `rows_parity`, `hs` | carried | the same |
| 78 | `diff_hand_window`, `hs` | carried | stated for every share (`:426`); no theorem cites `diff_hand_window`: the windows at `1` and `3/16` are `diff_hand_numbers`'s, by `norm_num` (`:437`) |
| 79 | `partner_frame_cos` | carried | at `K_b = CompoundKeep.Kb lam k` in `link_partner_carrier` (`:1709`) |
| 80 | `CompoundKeep`, `hl0`, `hl1` | carried | stated for every strength in `link_partner_carrier` and `link_nu_carrier` |
| 81 | `partner_loop_zero`, `h` | carried | stated for every phase |
| 82 | `slope_positive` | carried | stated for every phase and weight |
| 83 | `pencil_zero`, `hs` | carried | stated for both branches |
| 84 | `vacuum_cancels`, `h0`, `hπ` | carried | stated for every phase in `[0, pi]` |
| 85 | `photino_Z_unique` | carried | stated for every phase |
| 86 | `boundary_unbroken`, `hA`, `hσ`, `hM` | carried | stated for every boundary in `wall_symmetry` (`:1769`, `:1782`); the partners' boundary `A = -M`, `σ = M^2` is row 68's ruling |
| 87 | `z4r_terms` | carried | stated for both charges |
| 88 | `family_coupling`, `hc`, `hw` | carried | `colour_third_from_turn` (`:636`) in `link_third_family` (`:1793`) |
| 89 | `one_coupling`, `h` | carried | stated for every Pati-Salam-invariant tensor |
| 90 | `neutrinos_massive` | carried | `hy`'s `1/sqrt 3` from `link_third_family`; the rest stated for every value in `link_seesaw` (`:1812`) |
| 91 | `step3_thirds` at the rule's rows | carried | `NuStep9.fast_turn`, `third_turn` (`NuStep9.lean:31`, `:44`) in `link_nu_carrier` (`EndToEnd.lean:1844`) |
| 92 | `node_sum_by_sector`, `corner_hand_vs_parity` | run | the list `NuLoop.nodes` (`NuLoop.lean:102`) is the host's `nu_loop/nodes.mjs` output, by central differences; its record is "a derivation and an arithmetic record: no stake, no review" (`NU_LOOP_NOTE.md:3-7`): no gate |
| 93 | `Owed.m1_link` | owed | `:473`; `NU_MEMBER_NOTE.md:70-73`: the walk's own value `1.61` meV differs from `2.2404` by `1.929^(1/2)`, and the link is owed with the sign; `NuWeakRead.link_scaling` (`NuWeakRead.lean:579`) derives that factor as the lightest mass's scaling with the horizon, `1/sqrt r` for a horizon `r` times larger. Owed: C21, `m1^4 = 3/(8 pi N^2)` established on its own (campaign 118) |
| 94 | `hand_at_epoch_number`, `heps` | carried | `epochHand_pos` (`:1469`), from `Owed.share_range`, `last_write_whole` and `Measured.epoch_pos` |
| 95 | `expansion_per_frame`, `hh`, `hn`, `hM` | carried | stated for every value in `expansion_at_cell` |
| 96 | `antiparticle_walk`, `hn`, `hny` | carried | stated for every such axis (`:1900`) |
| 97 | `antiparticle_frame`, `hF` | carried | `WalkCPT.cpt_travel` (`WalkCPT.lean:164`) in `link_walk_cpt` (`EndToEnd.lean:1929`) and, through `WalkCPT.antiparticle_frame_walk`, in `end_to_end_forced` (`:2192`) |
| 98 | `antiparticle_frame`, `hU` | carried | `WalkCPT.cpt_read` (`WalkCPT.lean:181`), the same |
| 99 | `window_every_share`, `h1`, `h2`, `hh` | carried | stated for every share and strength (`:1649`); `link_hand` takes it at `Owed`'s share and strength (`:1671`) |
| 100 | `carry_to_beat`, `hom`, `hd` | carried | stated for every value (`PartnerYukawa.lean:20`) in `link_partner_carrier` (`EndToEnd.lean:1745`) |
| 101 | `carry_to_beat`'s `3` | carried | `beat_three_is_ladder_three` (`:599`), `ladder_ratio` (`:588`) |
| 102 | `forced`'s target `27` | carried | a record whose regime matches the use: the target is the logarithm's coefficient, LORENTZ2's continuum equality in Feynman gauge for the single frame with the vertex after the frame, which G-IR(i) reads on the walk at `0.01274` against `1/(8 pi^2) = 0.01267` (`PARTNER_YUKAWA_FORMS.md:26-30`); the second target, the single frame carried to three frames (`:31-33`), is `PartnerYukawa.carry_to_beat` in Lean. The target takes no finite part; LORENTZ2's finite Yukawa part is `1.141` times the gauge part (`LORENTZ2_RESULTS.md:20`) |
| 103 | `spin_only_obstruction` | carried | stated for every sign matrix of determinant one (`WalkCPT.lean:43`) |
| 104 | `cpt_read`, `hn` | carried | stated for every unit axis (`WalkCPT.lean:181`) |

### `EngineRead`, R1 to R12

| R | field | class | evidence |
|---|---|---|---|
| R1 | `x0 = 0.0213699295377` | run, gate met | HAND-5 under amendment 3: G-W5's electron clause green against `b/3 = 6.67e-6`, level step `1.07e-14` (`HAND5_AMEND3.md:13-14`, `:26`); read in `end_to_end` (`EndToEnd.lean:2272`, `:2296`) |
| R2 to R5 | `dGamma90`, `dF90`, `dGamma95`, `dF95` | run, gates met | HAND-6's ladder under amendment 5 (committed alone at `40ffdb9d` on `hand1/hand6-run` before any ladder line), every gate of the read's layout green (`HAND6_RESULTS.md:75-86`). No theorem reads these four fields; their values enter as the literals of `dLo` and `dHi` (`EndToEnd.lean:407-408`), and through `lamStar` reach `Owed.last_write_whole` and `end_to_end` (`:2276`) |
| R6, R7 | `dGamma1`, `dF1` | run, gates met | `HAND6_RESULTS.md:3-6`, gate table `:56-70`. G-Z6 reports light's three axes `64 %` of its mean apart, with no bar (`:47`, `:66`); the read is the axis mean (amendment 4) on the first-order carrier, which B4a tests as a hypothesis. Read at `EndToEnd.lean:2276` and `:2296`, and as the literal `dOne` (`:409`), which `end_to_end_ruled` also states (`:2214`) |
| R8 | `nu = 0.5129` | run, gates met | PLACE-MOVE-1: G-ZERO, G-LINE, G-BITS, G-STILL and G-COPIES green, plants convicted (`PLACE_MOVE1_RESULTS.md:21`, `:51-56`); read in `Owed.last_write_whole` (`EndToEnd.lean:481`) and `last_write_gap` (`:1479`) |
| R9 | `hH0 = 25.1067` | owed | no instrument wrote it: `omega/FIRST_HEAT3_STAKE.md:168-172` lists `h = 1.66 sqrt(g*) = 25.1067` at `g* = 228.75` under "Definitional facts, not reads", and `:207` calls H0's numbers closed-form arithmetic. It is H0's coefficient, row 14's E6 → E7 |
| R10 | `ctTurn = 1.88e-4` | run, no gate | `LIGHT_FAMILIES_NOTE.md:25-28`: the turn the measured `c/t` asks of TURN-SPREAD-1's levels on the box of 21 at strength `1/2`; the note stakes no gate on the number. No theorem reads the field |
| R11 | `partnerScale = 796.62` GeV | run, gates met | HALF-1: stake frozen at `8ef7044b`, gates and plants at `1092d664` (`HALF1_RESULTS.md:3-4`). Its line M fired ME-BELOW, `36.17` GeV under the frame's window (`:16`), and the record names the scheme of the half as what decides line M (`:38-41`): B21's conversion (F10b) |
| R12 | `wallScale = 7.83e15` GeV | run, gates met | TRIPLET-C1: stake committed before any run, four amendments, plant tests 18 of 18 (`TRIPLET_C1_RESULTS.md:3`, `:9`). The value is the boundary scale `M_c` at the median survivor of SPECTRUM-1's 3,851; the spectrum the walk gives is B23 → B24's (F10b) |

### Run numbers that enter as literals

A ledger generated from binders alone misses these: each is a number a run wrote, written into a definition or a
statement.

| number | record | where it enters |
|---|---|---|
| HAND-6's `d` at `0.90` and `0.95` | R2 to R5 | `dLo`, `dHi` (`EndToEnd.lean:407-408`) → `slopeD`, `lamStar`, `dLin` → `Owed.last_write_whole` (`:481`), `end_to_end` (`:2276`) |
| HAND-6's `d` at `1` | R6, R7 | `dOne` (`:409`) → `diff_hand_numbers` (`:437`), `end_to_end_ruled` (`:2214`) |
| HAND-5's `0.0213699295377` | R1 | `x0LightShare` (`:1324`), `link_x0_share` (`:1334-1352`), `hand_at_last_move` (`:1488-1490`) |
| PLACE-MOVE-1's `0.5129` | R8 | `diff_hand_numbers` (`:443-444`), `link_x0_share` (`:1338-1340`), `hand_two_rows` (`:1433-1442`), `hand_at_last_move` (`:1493-1494`), `link_hand` (`:1679-1685`) |
| charm over top's `1.88e-4` | R10 | `diff_hand_numbers` (`:439-445`), `hand_two_rows` (`:1432-1436`) |
| the DR-bar `1/alpha_U = 25.2511` | TABLE-ROWS-2 (`table_rows2/one_coupling.txt:4`), pinned by `HALF1_STAKE.md:11` | `GaugeCarryPaid.three_sixteens_off` (`GaugeCarryPaid.lean:162`), `counts_at_meeting` (`EndToEnd.lean:1206`) |
| TRIPLET-1's `6.6e26` yr | `TRIPLET1_RESULTS.md:7` | `proton_suppression` (`:1950`) |
| the 36 nodes' handedness | row 92 | `NuLoop.nodes` (`NuLoop.lean:102`) |

### The binders `END_TO_END.md` leaves out

**`end_to_end`'s two.**

| binder | class | evidence |
|---|---|---|
| `Measured.rhoQ_pos` | carried | measured: the dark energy is positive (`:330`); read in `neutrino_gaps` (`:995`) |
| `Owed.share_range` | owed | `:478`; read by `share_pos` (`:1462`) and `link_hand` (`:1671`). The binder puts light's coupling at the last move's scale, `1.118e16` GeV (`omega/RIPPLES_EPOCH_NOTE.md:13`), between its measured floor and `3/16`. Owed: B25 → B26 → B27, the thresholds and running that carry light's coupling from `M_Z` to `M*` |

**`short_chain`'s `Rows`.** NU-DOSE-1 under amendment 8: seven gates green, each plant convicted, the stage read twice
and the two logs equal byte for byte (`NU_DOSE1_RESULTS_A8.md:6-7`).

| row | field | class | evidence |
|---|---|---|---|
| N1 | `deltaT_value = -1.553700760e-6` | run, gate met | `NU_DOSE1_RESULTS_A8.md:11` |
| N2 | `barT_value = 8.9978e-14` | run, gate met | `NU_DOSE1_RESULTS_A8.md:11` |
| N3 | `deltaW_value = -5.579014276e-6` | run, gate met | `NU_DOSE1_RESULTS_A8.md:12`; equal to amendment 7's value on replay (`:7`) |
| N4 | `barW_value = 9.6389e-14` | run, gate met | `NU_DOSE1_RESULTS_A8.md:12` |

`short_chain`'s `ruled` is the same `Ruled`. Its proof uses `act_fills`, `light_whole` and `fill_is_record`
(`EndToEndShort.lean:108`, `:115-116`); `holder_span`, `force_whole_every_scale`, `light_whole_every_scale` and
`soft_hold` stand in its binder and its proof does not use them.

**`rca_end_to_end` and `contact_end_to_end`.** Both are stated for every value of their data: any finite-dimensional
space, any operators `P`, `Q`, `T`, any `3 x 3` matrices, any species type and any coefficients
(`RelationalEndToEnd.lean:588-607`, `ContactEndToEnd.lean:142-156`). The files say so: the matrices and maps are to be
constructed from the joint walk before the return-algebra predicate is discharged (`RelationalEndToEnd.lean:514-516`);
computing the cone's coefficients is a separate obligation (`:534-536`); `rca_end_to_end` is not a derivation of the
named physical gates (`:580-586`). The walk's instance of every binder below is owed once: A14 fixes `U_RCA` by kernel
digest and proves every read's operator a restriction or sector of it; B16 instantiates `cone_iff_cross` at the walk's
`S`, `D`, `t`, `x`, `ZE`, `ZB` and discharges `he`, `hb`, `ht`, `axis`, `symm`, `cyc`, `refl` and `cross` through B16a;
the return-algebra binders at the walk are C11's, C12's and F11's (B16's row). Here a binder is carried
when the theorem derives from it, at every value, something the binder does not state; it is owed when the conclusion
states it again, or states an equivalent of it, so that the theorem says nothing at the walk beyond the binder.

| row | binder | in | class | evidence |
|---|---|---|---|---|
| RA1 | `hPQ : P ∘ Q = 0` | both | carried | with `hreturn` it gives the closure witness at every value (`relational_closure_witness`, `RelationalEndToEnd.lean:631`) |
| RA2 | `hreturn : P ∘ T ∘ Q ≠ 0` | both | carried | the same |
| RA3 | `hinj` | both | carried | it gives the reversible cyclic hull at every value (`cyclic_reversible`, `RelationalEndToEnd.lean:633`) |
| RA4 | `returns.accessible` | both | outside | neither proof uses it (`RelationalEndToEnd.lean:626-637`; `ContactEndToEnd.lean:160-163`) |
| RA5 | `returns.classTransfer` | both | outside | the same; RRA-1 reads `max_class_xfer = 9.7422` on PAIR_A (`RELATIONAL_RETURN_ALGEBRA1_RESULTS.md:22-23`) |
| RA6 | `returns.scalarCommutant` | both | outside | the same; RRA-1 reads `dim(A') = 1` (`RELATIONAL_RETURN_ALGEBRA1_RESULTS.md:22-23`) |
| RA7 | `returns.noncommuting` | both | carried | it gives `Hu ≠ Hd` for every pair (`stationary_mixing_requires_distinct_reductions`, `RelationalEndToEnd.lean:634-635`); RRA-1 reads `‖[H_u, H_d]‖² = 1.281e-5` and `3.272e-6` on PAIR_A at `L = 6` (`RELATIONAL_RETURN_ALGEBRA1_RESULTS.md:22-23`) |
| RA8 | `returns.cp` | both | owed | both conclusions state it again (`RelationalEndToEnd.lean:621`, `:636`; `ContactEndToEnd.lean:159`). RRA-1 at `L = 6` reads `Im det[H_u, H_d] = 6.594e-15` and `4.486e-16` on PAIR_A, under its `1e-14` bar: PASS-MIX-NO-CP (`RELATIONAL_RETURN_ALGEBRA1_RESULTS.md:22-23`, `:30-31`). Owed: C11 → C12, the physical CP magnitude from the commutator and the mixing quartet |
| EC1 | `cone.positive` | `rca_end_to_end` | owed | stated again in the conclusion (`RelationalEndToEnd.lean:622`, `:637`); the B16 item above |
| EC2 | `cone.common` | `rca_end_to_end` | owed | the same |
| CC1 | `he : 0 < ZE` | `contact_end_to_end` | carried | `cone_iff_cross` (`ContactEndToEnd.lean:101`) uses it at every value |
| CC2 | `hb : 0 < ZB` | `contact_end_to_end` | carried | the same; the record's `Z_B` on `y` at `L = 18` is negative, `-6542` and `-5982`, G-GC2 RED (`RCA_GAUGE_CONE1_RESULTS.md:22`) |
| CC3 | `ht` | `contact_end_to_end` | carried | the same |
| CC4 | `axis` | `contact_end_to_end` | carried | the same |
| CC5 | `symm` | `contact_end_to_end` | carried | the same |
| CC6 | `cyc` | `contact_end_to_end` | carried | with `refl` it forces isotropy (`FinalThree.cyclic_reflection_forces_isotropy`); RCA-GAUGE-CONE-1's operator breaks the turn of the three directions (`RCA_GAUGE_CONE1_RESULTS.md:40`) |
| CC7 | `refl` | `contact_end_to_end` | carried | the same |
| CC8 | `cross` | `contact_end_to_end` | owed | given CC1 to CC7, `cross` is equivalent to the conclusion's `EffectiveCone` (`cone_iff_cross`, an iff); over an empty species type it holds with nothing to say, which B14a closes. Owed: B13 → B14, each species' `R_s(L)` and its limit within B16a's `ε` |

## F10b: rows that rest on a ruling

Counted apart: ten rows on seven fields of `Ruled`, row 24 through its discharge, and one ruling that enters as a
definition with no binder. Each with the run or derivation that would test it.

| ruling | rows | ruled | what the chain takes from it | the test | GANTT |
|---|---|---|---|---|---|
| holonomics at the cell, the force's act (`act_fills`) | 11 | 2026-12-13 (`FORCE_WHOLE.md:208-215`) | `g^2 = 1/2` and `1/alpha_U = 8 pi` at the cell (`force_coupling`, `EndToEnd.lean:1015`; `end_to_end_ruled`, `end_to_end` and `short_chain`) | the walk's own gauge coupling at the cell: positive transverse stiffness, then the normalized kinetic coupling, its trace normalization fixed so that `sin^2 theta_W = 3/8` at the embedding, against `8 pi` | B17b, B18 → B19 |
| holonomics at the cell, light's act (`light_whole`) | 12 | the same | light's `3/16` at the cell (`light_coupling`, `:1024`) | the same read: `3/16` is `3/8` of `1/2` | B17b, B19 |
| holonomics at every scale, the force (`force_whole_every_scale`) | 23, 40, and 24 through its discharge | 2026-12-13, "at every scale" | `8 pi` on `[M*, cell]` with `b = 0` (`carry_paid_above`, `:1153`; `link_gauge_carry`, `:1176`) | B19's coupling read at the cell and at `M*`; the conversion from `8 pi` at the cell, which resolves SPLIT-SPECTRUM-2's matching; the thresholds and running that recover the three couplings jointly | B19, B21 → B22, B25 → B26 → B27 |
| holonomics at every scale, light (`light_whole_every_scale`) | 41, 61, 62 | the same | light's `3/16` at every scale at and above `M*` (`light_above`, `:1187`; `end_to_end`'s 12 (vi)) | the same | B19, B25 → B26 → B27 |
| the write rule's holder (`holder_span`) | 32 | 2026-12-14 (`omega/RIPPLES_WRITE_NOTE.md:12-19`); H0's Hubble radius of `2n` cells (`omega/FIRST_HEAT3_STAKE.md:36`) | the bit whole at frame 9 at every tier, and the flat tilt ladder (`tilt_write_frame`, `:785`; `end_to_end_ruled`, `:2224`) | the walk's `a(t)` from the first frame gives the holder at frame 1; the scalar and tensor spectra then test the frame-9 write against the sky | E6 → E7; E9, E10 → E11 |
| holonomics on a state's occupation (`fill_is_record`) | 49 | 2026-12-14, "Yes holonomics covers it" (`FORCE_WHOLE.md:217-219`; `omega/FIRST_FILL_RATE_NOTE.md:89`) | the fill's deficit `1, 2/3, 1/3` (`fill_ruled`, `:1249`; `end_to_end_ruled`, `short_chain`) | the heaviest state's occupation from the walk's own departure from equilibrium, then the three-flavour densities with the heavy states' washout, against the record's write. FILL-WRITE-1 (W-INSIDE, `R_W = 0.998316`, A-AGREES) reads the write's fill on the kernel from the ruling's start (`omega/FILL_WRITE1_RESULTS.md:1`, `:12-13`) | D7, E8; D8 → D9 |
| the soft terms held (`soft_hold`) | 68, and row 86's boundary | 2026-12-14, "Dont hold, rule and proceed, split spectrum is owed" (`PARTNER_SCALE_NOTE.md:152`, `:163`) | `A = -M` and the sum rule from `M*` to the cell (`link_partner_scale`, `:1377`; `end_to_end_ruled`) | the breaking of `Z_4^R`, its scale and the split spectrum, then the running and one Higgs mass. SPLIT-SPECTRUM-1 (ROOT-IN, W-MET, S-MISS, H-BELOW, C-FAIL) and SPLIT-SPECTRUM-2 (ROOT-IN, H-MET, C-PASS; the three couplings and the top miss) were read with the boundary held (`SPLIT1_SPECTRUM_RESULTS.md:1`, `SPLIT2_SPECTRUM_RESULTS.md:1`) | B23 → B24, B25 → B26 → B27, C16 → C17 |
| the whole on the ladder, the definition `RipplesTilt.wholeOnLadder` | none: no binder | 2026-12-14 (`RipplesTilt.lean:5-9`; `EndToEnd.lean:265-266`) | a tier-`j` block's shift `j u` (`ladder_whole_on_colour`, `:809`; `end_to_end_ruled`, `:2206`) | the gauge-invariant scalar and tensor spectra, then amplitude, tilt, running and tensor content jointly | E9, E10 → E11 |

## B14a: the species list `S`

**The definition.** `S` is the species whose poles are identified. The GANTT row names its members: the charged pole of
B5 and the transverse pole of B8. In Lean it is a type with one constructor for each, so it is never empty:

```lean
/-- B14a: the species whose poles are identified, one constructor for each pole's row. -/
inductive Species where
  | charged     -- B5: the charged pole of `G_w(z, K)` on the common read's state
  | transverse  -- B8: the gapless pole of the transverse propagator on the same state
  deriving DecidableEq, Fintype
```

At `S := Species`, `cone_iff_cross` has content: `cross` is two equations, `x charged * ZE = ZB * t charged` and
`x transverse * ZE = ZB * t transverse`, and `EffectiveCone D c` puts both poles' `D` at one `c^2 I`: the charged
pole's cone and light's cone are one cone. Over a species type with no member every `∀ s` binder of
`contact_end_to_end` holds with nothing to say, and the cone with them; the two constructors close that, and F10c
audits `cross` and `EffectiveCone` on this `S`.

**What fills `S` today.** Both members are named, and the record identifies neither pole.

- *charged, B5.* The nearest read is the two-walker contact singlet, `Q = -1/3` on PAIR_B at `L = 6`:
  `w0 = -0.07440289`, `c_eff = 0.7605`, with a sibling pole at `-0.07401613` (`EFFECTIVE_CONE2_RESULTS.md:28-29`;
  `EFFECTIVE_CONE1_RESULTS.md:55`). At `L = 9` and `12` it is NOT-READ, step stability RED at `3.07e-2` and `1.73e-1`
  (`EFFECTIVE_CONE2_RESULTS.md:8`, `:30-31`), the single contact diluting as `1/L^3` (`:39`). RCA-GAUGE-CONE-1's field
  is NOT-READ, and its origin is not a massive rest point (`RCA_GAUGE_CONE1_RESULTS.md:6`, `:8`). No record reads the
  pole's isolation, residue and projector overlap on `L = 6` to `24`, or its spin and statistics.
- *transverse, B8.* The record's channel gives finite-time returns, not pole energies (`RCA_CAUSAL_RESULTS.md:64`), and
  infers no transverse pole from them (`RCA_COLLECTIVE1_RESULTS.md:157-158`); `Z_B` on `y` is negative at `L = 18`
  (`RCA_GAUGE_CONE1_RESULTS.md:22`).

So `S` holds its two members by definition; identifying their poles is B5's and B8's work, and each member's `cross`
waits on B9, B10, B12b and B13 → B14.

**How a later pole joins.** A pole joins `S` when it meets B5's criteria on its own channel: found by a full-zone search
on the common read's state, isolated, with nonzero residue and a stable projector overlap on `L = 6` to `24`, its spin
and statistics read. It joins as a new constructor and brings its own lines: its `D_s` on three axes, three face
diagonals, the body diagonal and reflected momenta (B12b); its `R_s(L)` on even `L = 6` to `24` (B13); its limit within B16a's
`ε` (B14); and its own `cross` conjunct in B16. A new constructor makes every proof by cases over `Species` ask for the
new case, so no pole enters the cone without its lines. The C lane's poles join this way, C22 → C23 → C24's three
neutral poles among them, each with its own B13 and B14 line.

## Mislabels on the record

Each for the research lead's ruling; this page relabels nothing.

1. **The ledger's reach.** `CLAUDE.md:69` ("every hypothesis is counted in `conformance/unify/END_TO_END.md`"),
   `END_TO_END_SHORT.md:5` ("The ledger is `END_TO_END.md`") and `STEELMAN.md:794-801` (104 hypotheses): the three
   newer entry points postdate the ledger, and their 22 binders, with `Owed.share_range` and `Measured.rhoQ_pos`, are
   not in it.
2. **"Each is a number an instrument returned."** `EndToEnd.lean:355-356`, with `END_TO_END.md:52` and
   `STEELMAN.md:800-801` ("The engine's numbers enter through `EngineRead`, twelve fields"): R9 is closed-form
   arithmetic that its own record lists as not a read (`omega/FIRST_HEAT3_STAKE.md:168-172`, `:207`); five fields (R2 to R5,
   R10) are read by no theorem; and numbers runs wrote enter the chain as literals at the eight places tabled above.
3. **Rows 14, 15 and 55, "carried as `Measured`".** `ln K1` is a count computed under H0
   (`omega/FIRST_RIPPLES_NOTE.md:26-31`), and `pivotY` adds W-SHARP's centroid `1.6255`, a closed form, to it; neither
   is an observable. Row 25 says of that centroid "not used by the chain"; it enters through `Measured.pivotY_window`
   (`EndToEnd.lean:338-340`) into rows 54, 56, 58, 64 and 65.
4. **Row 63, counted "stated for every value"** (`END_TO_END.md:224`). Its own text says "stated at one value", and the
   Lean meets it with a constant function (`EndToEnd.lean:1351-1352`).
5. **Row 60's `link_hand_epoch`** names no theorem in `lean/CIRISHolon`. Rows 60 to 63 are discharged in
   `link_x0_share` (`EndToEnd.lean:1333`), which no entry point cites.
6. **Row 78, "the chain reads it at `1` and at light's `3/16`".** No theorem cites `diff_hand_window`
   (`EndToEnd.lean:426`); those windows are `diff_hand_numbers`'s literals (`:437-447`).
7. **EFFECTIVE-CONE-2's G-EC2-0, labelled GREEN** at `diff = 1.49e-9` (`EFFECTIVE_CONE2_RESULTS.md:14`) against its
   staked bar `< 1e-9` (`EFFECTIVE_CONE2_STAKE.md:16`); `papers/V.md:56` cites the same run's `0.056%`.
8. **RELATIONAL-RETURN-ALGEBRA-1's G-RRA2 and G-RRA3, labelled GREEN** with `0.00` printed
   (`RELATIONAL_RETURN_ALGEBRA1_RESULTS.md:13-14`) against bars of `1e-24` (`RELATIONAL_RETURN_ALGEBRA1_STAKE.md:39-40`):
   a figure printed to two places cannot show a value under `1e-24`.
