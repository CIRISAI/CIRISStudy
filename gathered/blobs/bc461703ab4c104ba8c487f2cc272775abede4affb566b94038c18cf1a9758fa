/-
CIRISHolon.NuMember: the neutrino rule's line and member (campaign 118, the fair table's row
"neutrino mass values").

`NuOrbits` pairs the rule's five rows into three CPT orbits for a read across the middle axis;
`NuOrbitMember` names two hypotheses, H-LINE (the rule's read is a plane across the middle axis)
and H-MEMBER (the third orbit's light mass is its matter-order member, `w = 1`). This file proves
H-LINE from the rule's own lightest row and step 4, and reduces H-MEMBER to one sign.

PROVED.

  The line (H-LINE).
  * `lightest_needs_unit`   The rule gives the lightest mass `1` to a component `-1 <= v <= 1`
                            only at `v = -1`: the lightest pattern moves along the read's line at
                            light's speed, against the read.
  * `diagonal_no_lightest`  A pattern moving at light's speed along an axis has the component
                            `+- 1/sqrt 3` along colour's diagonal, and the rule gives neither
                            component the mass `1` (they give `12 +- 6 sqrt 3`). So the rule's
                            line is not colour's diagonal: it is an axis.
  * `axis_plane_kept_iff`   A read's plane across axis `a` at a frame `t != 0` is carried to
                            itself by the walk's CPT half-turn exactly when `a` is the middle axis.
  * `rule_line_middle`      **H-LINE.** A read across an axis that is its own CPT image (the
                            hypothesis `hU` of `Locks.antiparticle_frame`, step 4) at a frame
                            `t != 0` runs across the middle axis.

  The member (H-MEMBER, reduced to one sign).
  * `fast_with_heavy`       The first orbit's member riding with the read has `g = 1 - v = 0`:
                            the read never leaves it, the heavy state. The first orbit's light
                            member is the one riding against, `v = -1`, mass `1`, whatever sign
                            the third takes.
  * `third_at`, `third_with`, `third_against`  The third orbit's light member at sign `s`
                            (`s = 1` with the read, `s = -1` against) has the mass
                            `ruleMass (s / sqrt 3)`: `12 + 6 sqrt 3` with, `12 - 6 sqrt 3` against.
  * `third_rule_iff`        The rule's third mass is reached exactly at `s = 1`.
  * `against_gap`           At `s = -1` the gap ratio is `((12 - 6 sqrt 3)^2 - 1) / 15`, between
                            `0.10` and `0.11`, against the rule's `33.361`.
  * `member_is_with`        At `s = 1` the third orbit's light member is its matter-order member,
                            `NuOrbitMember.mixMass 1`, weight `w = 1`.

  The numbers, at the lightest `m1 = 2.2404` meV (the dark-energy scale, `NU_GAPS1_STAKE.md`, R2).
  * `masses_at_m1`          `m2 = 4 m1 = 8.9616`; `50.16 < m3 < 50.18`; `61.36 < m1 + m2 + m3 < 61.38`.

The step the record does not give: the sign `s = 1`, that the third neutrino's period-3-or-6
pattern rides with the read while the lightest's fast pattern rides against it
(`conformance/unify/NU_MEMBER_NOTE.md`).
-/
import Mathlib.Data.Real.Sqrt
import Mathlib.Tactic
import CIRISHolon.Locks
import CIRISHolon.NuOrbits
import CIRISHolon.NuOrbitMember

namespace CIRISHolon.NuMember

open CIRISHolon

/-! ## 1. The line -/

/-- **The lightest needs a unit component, against the read.** -/
theorem lightest_needs_unit (v : ℝ) (hlo : -1 ≤ v) (hhi : v ≤ 1) (h : Locks.ruleMass v = 1) :
    v = -1 := by
  unfold Locks.ruleMass at h
  by_cases hv : v = 1
  · subst hv; norm_num at h
  · have hne : (1 - v) ^ 2 ≠ 0 := pow_ne_zero 2 (sub_ne_zero.mpr (Ne.symm hv))
    rw [div_eq_one_iff_eq hne] at h
    have : (v + 1) * (v - 3) = 0 := by nlinarith [h]
    rcases mul_eq_zero.mp this with h1 | h1
    · linarith
    · linarith

/-- The component along colour's unit diagonal of a unit step along axis `a`. -/
noncomputable def diagComponent (a : Fin 3) : ℝ :=
  (∑ i : Fin 3, (if i = a then (1 : ℝ) else 0)) / Real.sqrt 3

theorem diagComponent_eq (a : Fin 3) : diagComponent a = 1 / Real.sqrt 3 := by
  unfold diagComponent
  fin_cases a <;> simp [Fin.sum_univ_three]

/-- `ruleMass (- 1/sqrt 3) = 12 - 6 sqrt 3`. -/
theorem rule_against_third : Locks.ruleMass (-(1 / Real.sqrt 3)) = 12 - 6 * Real.sqrt 3 :=
  NuOrbits.rule_image_third

/-- **On colour's diagonal no row is the lightest.** A pattern moving at light's speed along an
    axis has the component `+- 1/sqrt 3` along the diagonal, and the rule gives neither `1`. -/
theorem diagonal_no_lightest (a : Fin 3) :
    Locks.ruleMass (diagComponent a) ≠ 1 ∧ Locks.ruleMass (-diagComponent a) ≠ 1 := by
  have h3 : (0 : ℝ) < Real.sqrt 3 := Real.sqrt_pos.mpr (by norm_num)
  have hs : Real.sqrt 3 ^ 2 = 3 := Real.sq_sqrt (by norm_num)
  have lo : (1.7 : ℝ) < Real.sqrt 3 := by nlinarith
  have hi : Real.sqrt 3 < (1.8 : ℝ) := by nlinarith
  rw [diagComponent_eq, Locks.rule_third, rule_against_third]
  constructor <;> intro h <;> nlinarith

/-- **A moving axis plane is its own CPT image exactly across the middle axis.** -/
theorem axis_plane_kept_iff (a : Fin 3) (t : ℝ) (ht : t ≠ 0) :
    NuOrbits.halfTurn ⁻¹' NuOrbits.plane a t = NuOrbits.plane a t ↔ a = 1 := by
  constructor
  · intro h
    by_contra ha
    exact NuOrbits.side_plane_not_kept a ha t ht h
  · rintro rfl
    exact NuOrbits.middle_plane_kept t

/-- **H-LINE.** The rule's read runs across an axis (`diagonal_no_lightest`); step 4 takes the
    read to be its own CPT image (`Locks.antiparticle_frame`, hypothesis `hU`); the read moves,
    so after the frame's start `t != 0`. Then the axis is the middle one. -/
theorem rule_line_middle (a : Fin 3) (t : ℝ) (ht : t ≠ 0)
    (hU : NuOrbits.halfTurn ⁻¹' NuOrbits.plane a t = NuOrbits.plane a t) : a = 1 :=
  (axis_plane_kept_iff a t ht).mp hU

/-! ## 2. The member, reduced to one sign -/

/-- **The first orbit's member riding with the read is the heavy state.** -/
theorem fast_with_heavy : 1 - NuOrbits.Row.fastWith.v = 0 := NuOrbits.heavy_g_zero

/-- The first orbit's light member: against the read, mass `1`. -/
theorem fast_against_light : Locks.ruleMass NuOrbits.Row.fastAgainst.v = 1 := by
  rw [NuOrbits.lightest_v]; exact Locks.rule_lightest

/-- The third orbit's light member at sign `s`. -/
noncomputable def third_at (s : ℝ) : ℝ := Locks.ruleMass (s / Real.sqrt 3)

theorem third_with : third_at 1 = 12 + 6 * Real.sqrt 3 := Locks.rule_third

theorem third_against : third_at (-1) = 12 - 6 * Real.sqrt 3 := by
  unfold third_at
  rw [neg_div]; exact rule_against_third

/-- **The rule's third mass is reached exactly at `s = 1`.** -/
theorem third_rule_iff (s : ℝ) (hs : s = 1 ∨ s = -1) :
    third_at s = 12 + 6 * Real.sqrt 3 ↔ s = 1 := by
  have h3 : (0 : ℝ) < Real.sqrt 3 := Real.sqrt_pos.mpr (by norm_num)
  rcases hs with rfl | rfl
  · simp [third_with]
  · rw [third_against]
    constructor
    · intro h; nlinarith
    · intro h; norm_num at h

/-- **Against the read the gap ratio is about `0.106`.** -/
theorem against_gap :
    0.10 < ((12 - 6 * Real.sqrt 3) ^ 2 - 1) / 15 ∧ ((12 - 6 * Real.sqrt 3) ^ 2 - 1) / 15 < 0.11 := by
  have hs : Real.sqrt 3 ^ 2 = 3 := Real.sq_sqrt (by norm_num)
  have h0 : 0 ≤ Real.sqrt 3 := Real.sqrt_nonneg 3
  have lo : (1.73205 : ℝ) < Real.sqrt 3 := by nlinarith
  have hi : Real.sqrt 3 < (1.73206 : ℝ) := by nlinarith
  constructor <;> nlinarith

/-- **With the read, the light member is the matter-order member, weight one.** -/
theorem member_is_with : third_at 1 = NuOrbitMember.mixMass 1 := by
  rw [third_with, NuOrbitMember.mixMass_one]

/-! ## 3. The numbers -/

/-- The lightest, meV: the dark-energy scale (`NU_GAPS1_STAKE.md`, R2), a measured number through
    the horizon. -/
noncomputable def m1 : ℝ := 2.2404

/-- **The three masses and their sum.** -/
theorem masses_at_m1 :
    4 * m1 = 8.9616 ∧
    50.16 < (12 + 6 * Real.sqrt 3) * m1 ∧ (12 + 6 * Real.sqrt 3) * m1 < 50.18 ∧
    61.36 < m1 + 4 * m1 + (12 + 6 * Real.sqrt 3) * m1 ∧
    m1 + 4 * m1 + (12 + 6 * Real.sqrt 3) * m1 < 61.38 := by
  have hs : Real.sqrt 3 ^ 2 = 3 := Real.sq_sqrt (by norm_num)
  have h0 : 0 ≤ Real.sqrt 3 := Real.sqrt_nonneg 3
  have lo : (1.73205 : ℝ) < Real.sqrt 3 := by nlinarith
  have hi : Real.sqrt 3 < (1.73206 : ℝ) := by nlinarith
  unfold m1
  refine ⟨by norm_num, ?_, ?_, ?_, ?_⟩ <;> nlinarith

end CIRISHolon.NuMember
