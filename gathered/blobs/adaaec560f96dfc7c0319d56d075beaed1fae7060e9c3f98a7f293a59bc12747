/-
CIRISHolon.F3aDraft: GANTT F3a (G6 of campaign 148, deliverable (b)). DRAFT, not imported by the root,
written 2026-12-19 by the forward study; no person has reviewed it.

F3a asks two things (GANTT.md row "F3a, F3b"; CAMPAIGNS.md 148 (b)):

  (i)  what a contact must do to be the turn of `ForcedThree.kick_proportional_is_turn` at every mode;
  (ii) whether a contact acting only where two things meet can do it.

`kick_proportional_is_turn` proves one direction: a kick `d = (m - 1) k` gives the driven frame at setting
`m`. Its docstring and STEELMAN line 805 say "exactly when". This file states what the other direction is,
under which hypothesis it holds, and that on the walk's own turns the hypothesis fails.

PART A, any group (the converse, under a named hypothesis).
  * `kick_turn_iff_same_frame`   A kick is the turn at mode `k` exactly when it lands the thing in the
                                 frame fibre of `m k`. This is all "exactly" can mean with no more said.
  * `kick_turn_of_congr_32`      With `Period32`, a kick congruent to `(m - 1) k` modulo 32 on each axis is
                                 the turn.
  * `FrameInjMod32`, `kick_turn_iff_of_inj`
                                 IF the frame is one-to-one modulo 32, the kick is the turn at mode `k`
                                 exactly when it is `(m - 1) k` modulo 32 on each axis.

PART B, the walk's own turns (`Drive.walkTurn`): the hypothesis fails.
  * `walk_jKj`                   The turn by 16 on axis 1 conjugates a turn on axis 2 into minus its inverse.
  * `walk_constant_kick_reverses` A kick of `(0, 16, 16)`, THE SAME AT EVERY MODE, gives at every mode the
                                 driven frame at setting `(1, 1, -1)`.
  * `walk_not_inj`               So the walk's frame is not one-to-one modulo 32 (`(0,16,16)` and `(0,0,0)`
                                 give one frame).
  * `walk_kick_not_exactly_proportional`
                                 And "exactly when the kick is proportional to the mode" is false on the
                                 walk: that kick is the turn at every mode and is not `(m - 1) k` at `k = 0`.

PART C, one walker and a contact local in position (a member alone).
  * `circulant_kick_constant`    An operator whose entry from mode `k` to `k'` depends only on `k' - k` (the
                                 matrix, in modes, of any operator diagonal in position) that sends every
                                 mode to exactly one mode sends every mode by the SAME kick.
  * `constant_kick_proportional_iff`
                                 A kick the same at every mode is `(m - 1) k` at every mode exactly when it is
                                 zero and `m = 1`, on `ZMod N` (any `N`) and on `ℤ`.
  * `local_contact_turns_only_undriven`
                                 So at the level of modes a one-walker local contact is the turn at every mode
                                 only for the undriven setting.

PART D, the pair (what only the pair holds).
  * `meeting_contact_kick_iff`   On `n ≥ 3` relative modes, the contact `1 + c J` with `J` the all-equal
                                 matrix (the meeting projector's matrix in relative modes, up to `1/n`) sends
                                 each relative mode to exactly one relative mode exactly when `c = 0`.
  * `partner_pays_the_kick`      If the pair keeps its total mode and the tagged thing goes from `a` to
                                 `m a`, its partner goes by `-(m - 1) a`: the partner's change is set by the
                                 TAGGED thing's mode, which neither holds alone.

SCOPE AND WHAT IS NOT HERE.
  * Part B proves one constant kick and its setting, `(0, 16, 16)` at `(1, 1, -1)`. The other two, and that the
    walk has no others modulo 32, are a scan (`study/forward/contact.f3a.g6/frame_fibres.mjs`, output beside it: 4 solutions `(s, m)` of
    131,072 pairs tried, each over all 32,768 modes: `(0,0,0),(1,1,1)`,
    `(0,16,16),(1,1,-1)`, `(16,0,16),(1,-1,-1)`, `(16,16,0),(1,-1,1)`) and is not proved. The same scan
    finds the frame's fibres on the 32768 modes: 7,200 of size 4, 30 of size 64 and 2 of size 1024
    (`t₃ = 8` and `24`, where the frame is `± e_2` whatever `t₁, t₂`). Floating point, unreviewed.
  * Part D does not prove that the meeting projector's matrix in relative modes is the constant matrix
    (a discrete Fourier fact) and does not reduce a partner in a product state to a local potential on the
    tagged thing; both are owed. The settings `m` are whole numbers; the one-price strength `λ*` of B4 is a
    real number in `(0, 1]`, and nothing here joins them (F3b's "rate in units of the hop's turn").
  * Nothing here uses a read, `λ*`, HAND-6's interpolated zero, `Paid1.contactStep`, or the identification
    of `CompoundKeep.Kb` with mass.
-/
import CIRISHolon.ForcedThree
import Mathlib.Data.ZMod.Basic
import Mathlib.Tactic.NoncommRing

namespace CIRISHolon.F3aDraft

open CIRISHolon Drive

/-! ## Part A: the converse in any group, under a named hypothesis -/

section A

variable {G : Type*} [Group G]

/-- **A kick is the turn exactly when it lands in the fibre of `m k`.** -/
theorem kick_turn_iff_same_frame {turn : Fin 3 → ℤ → G} (h : AddsAngles turn)
    (m₁ m₂ m₃ k₁ k₂ k₃ d₁ d₂ d₃ : ℤ) :
    frame turn (k₁ + d₁) (k₂ + d₂) (k₃ + d₃) = driven turn m₁ m₂ m₃ k₁ k₂ k₃ ↔
      frame turn (k₁ + d₁) (k₂ + d₂) (k₃ + d₃) = frame turn (m₁ * k₁) (m₂ * k₂) (m₃ * k₃) := by
  rw [driven_frame_scaled_mode h]

/-- **A kick congruent to `(m - 1) k` modulo 32 is the turn.** -/
theorem kick_turn_of_congr_32 {turn : Fin 3 → ℤ → G} (h : AddsAngles turn) {z : G}
    (p : Period32 turn z) (m₁ m₂ m₃ k₁ k₂ k₃ d₁ d₂ d₃ : ℤ)
    (h₁ : d₁ ≡ (m₁ - 1) * k₁ [ZMOD 32]) (h₂ : d₂ ≡ (m₂ - 1) * k₂ [ZMOD 32])
    (h₃ : d₃ ≡ (m₃ - 1) * k₃ [ZMOD 32]) :
    frame turn (k₁ + d₁) (k₂ + d₂) (k₃ + d₃) = driven turn m₁ m₂ m₃ k₁ k₂ k₃ := by
  obtain ⟨n₁, e₁⟩ := (Int.modEq_iff_dvd.mp h₁.symm)
  obtain ⟨n₂, e₂⟩ := (Int.modEq_iff_dvd.mp h₂.symm)
  obtain ⟨n₃, e₃⟩ := (Int.modEq_iff_dvd.mp h₃.symm)
  have f₁ : k₁ + d₁ = m₁ * k₁ + n₁ * 32 := by linarith
  have f₂ : k₂ + d₂ = m₂ * k₂ + n₂ * 32 := by linarith
  have f₃ : k₃ + d₃ = m₃ * k₃ + n₃ * 32 := by linarith
  rw [f₁, f₂, f₃, frame_period_32_mul h p, driven_frame_scaled_mode h]

/-- The hypothesis the converse needs: the frame is one-to-one modulo 32 on each axis. -/
def FrameInjMod32 (turn : Fin 3 → ℤ → G) : Prop :=
  ∀ t₁ t₂ t₃ s₁ s₂ s₃ : ℤ, frame turn t₁ t₂ t₃ = frame turn s₁ s₂ s₃ →
    t₁ ≡ s₁ [ZMOD 32] ∧ t₂ ≡ s₂ [ZMOD 32] ∧ t₃ ≡ s₃ [ZMOD 32]

/-- **The converse, IF the frame is one-to-one modulo 32.** -/
theorem kick_turn_iff_of_inj {turn : Fin 3 → ℤ → G} (h : AddsAngles turn) {z : G}
    (p : Period32 turn z) (hinj : FrameInjMod32 turn) (m₁ m₂ m₃ k₁ k₂ k₃ d₁ d₂ d₃ : ℤ) :
    frame turn (k₁ + d₁) (k₂ + d₂) (k₃ + d₃) = driven turn m₁ m₂ m₃ k₁ k₂ k₃ ↔
      (d₁ ≡ (m₁ - 1) * k₁ [ZMOD 32] ∧ d₂ ≡ (m₂ - 1) * k₂ [ZMOD 32] ∧
        d₃ ≡ (m₃ - 1) * k₃ [ZMOD 32]) := by
  constructor
  · intro e
    rw [driven_frame_scaled_mode h] at e
    obtain ⟨c₁, c₂, c₃⟩ := hinj _ _ _ _ _ _ e
    refine ⟨?_, ?_, ?_⟩
    · have := Int.ModEq.sub_right k₁ c₁
      simp only [add_sub_cancel_left] at this
      have e : (m₁ - 1) * k₁ = m₁ * k₁ - k₁ := by ring
      rw [e]; exact this
    · have := Int.ModEq.sub_right k₂ c₂
      simp only [add_sub_cancel_left] at this
      have e : (m₂ - 1) * k₂ = m₂ * k₂ - k₂ := by ring
      rw [e]; exact this
    · have := Int.ModEq.sub_right k₃ c₃
      simp only [add_sub_cancel_left] at this
      have e : (m₃ - 1) * k₃ = m₃ * k₃ - k₃ := by ring
      rw [e]; exact this
  · rintro ⟨h₁, h₂, h₃⟩
    exact kick_turn_of_congr_32 h p _ _ _ _ _ _ _ _ _ h₁ h₂ h₃

end A

/-! ## Part B: on the walk's own turns the hypothesis fails -/

section B

open Quaternion Real

/-- **The turn by 16 on axis 1 turns a turn on axis 2 into minus its inverse.** -/
theorem walk_jKj (x : ℤ) :
    ((walkTurn 1 16 : (ℍ[ℝ])ˣ) : ℍ[ℝ]) * (walkTurn 2 x : ℍ[ℝ]) * (walkTurn 1 16 : ℍ[ℝ])
      = -((walkTurn 2 (-x) : (ℍ[ℝ])ˣ) : ℍ[ℝ]) := by
  rw [walkTurn_val, walkTurn_val, walkTurn_val, qrot_y, qrot_z, qrot_z]
  have e16 : π * ((16 : ℤ) : ℝ) / 32 = π / 2 := by push_cast; ring
  have en : π * ((-x : ℤ) : ℝ) / 32 = -(π * (x : ℝ) / 32) := by push_cast; ring
  rw [e16, en, Real.cos_pi_div_two, Real.sin_pi_div_two, Real.cos_neg, Real.sin_neg]
  ext <;> simp [Quaternion.mul_re, Quaternion.mul_imI, Quaternion.mul_imJ, Quaternion.mul_imK]

/-- The turn by 32 on axis 2 is `-1`. -/
theorem walk_turn2_32 : ((walkTurn 2 32 : (ℍ[ℝ])ˣ) : ℍ[ℝ]) = -1 := by
  rw [walkTurn_val]
  have e : π * ((32 : ℤ) : ℝ) / 32 = π := by push_cast; ring
  rw [e, qrot_pi]

/-- The algebra of the palindrome's flip, in any ring. -/
theorem palindrome_flip {R : Type*} [Ring R] (a b j K K' : R) (hjb : j * b = b * j)
    (hjKj : j * K * j = -K') : a * (b * j) * (K * -1) * (b * j) * a = a * b * K' * b * a := by
  have hmid : (b * j) * (K * -1) * (b * j) = b * K' * b := by
    calc (b * j) * (K * -1) * (b * j) = -(b * (j * K * (b * j))) := by
          simp only [mul_neg, mul_one, neg_mul, mul_assoc]
      _ = -(b * (j * K * (j * b))) := by rw [hjb]
      _ = -(b * ((j * K * j) * b)) := by simp only [mul_assoc]
      _ = b * K' * b := by rw [hjKj]; simp only [neg_mul, mul_neg, neg_neg, mul_assoc]
  calc a * (b * j) * (K * -1) * (b * j) * a = a * ((b * j) * (K * -1) * (b * j)) * a := by
        simp only [mul_assoc]
    _ = a * b * K' * b * a := by rw [hmid]; simp only [mul_assoc]

/-- **A kick the same at every mode reaches setting `(1, 1, -1)` at every mode.** The thing kicked by
`(0, 16, 16)` from any mode `k` feels the frame a thing at mode `k` feels under the drive `(1, 1, -1)`. -/
theorem walk_constant_kick_reverses (k₁ k₂ k₃ : ℤ) :
    frame walkTurn (k₁ + 0) (k₂ + 16) (k₃ + 16) = driven walkTurn 1 1 (-1) k₁ k₂ k₃ := by
  rw [driven_frame_scaled_mode walk_adds]
  unfold frame
  rw [add_zero, one_mul, one_mul, walk_adds 1 k₂ 16]
  have e3 : 2 * (k₃ + 16) = 2 * k₃ + 32 := by ring
  have e3' : 2 * (-1 * k₃) = -(2 * k₃) := by ring
  rw [e3, e3', walk_adds 2 (2 * k₃) 32]
  apply Units.ext
  simp only [Units.val_mul]
  have hjb : ((walkTurn 1 16 : (ℍ[ℝ])ˣ) : ℍ[ℝ]) * (walkTurn 1 k₂ : ℍ[ℝ])
      = (walkTurn 1 k₂ : ℍ[ℝ]) * (walkTurn 1 16 : ℍ[ℝ]) := by
    rw [← Units.val_mul, ← Units.val_mul, ← walk_adds, ← walk_adds, add_comm]
  rw [walk_turn2_32]
  have key := palindrome_flip ((walkTurn 0 k₁ : (ℍ[ℝ])ˣ) : ℍ[ℝ]) ((walkTurn 1 k₂ : (ℍ[ℝ])ˣ) : ℍ[ℝ])
    ((walkTurn 1 16 : (ℍ[ℝ])ˣ) : ℍ[ℝ]) ((walkTurn 2 (2 * k₃) : (ℍ[ℝ])ˣ) : ℍ[ℝ])
    ((walkTurn 2 (-(2 * k₃)) : (ℍ[ℝ])ˣ) : ℍ[ℝ]) hjb (walk_jKj (2 * k₃))
  convert key using 1

/-- **The walk's frame is not one-to-one modulo 32.** -/
theorem walk_not_inj : ¬ FrameInjMod32 walkTurn := by
  intro hinj
  have e : frame walkTurn (0 + 0) (0 + 16) (0 + 16) = frame walkTurn 0 0 0 := by
    rw [walk_constant_kick_reverses, driven_frame_scaled_mode walk_adds]
    simp
  obtain ⟨_, h2, _⟩ := hinj _ _ _ _ _ _ e
  revert h2
  decide

/-- **"Exactly when the kick is proportional to the mode" is false on the walk.** There is a kick, the
same at every mode, that is the turn at setting `(1, 1, -1)` at every mode, and at `k = 0` it is not
`(m - 1) k` modulo 32 on axis 2. -/
theorem walk_kick_not_exactly_proportional :
    ∃ d₁ d₂ d₃ m₁ m₂ m₃ : ℤ,
      (∀ k₁ k₂ k₃ : ℤ,
        frame walkTurn (k₁ + d₁) (k₂ + d₂) (k₃ + d₃) = driven walkTurn m₁ m₂ m₃ k₁ k₂ k₃) ∧
      ¬ (d₃ ≡ (m₃ - 1) * 0 [ZMOD 32]) :=
  ⟨0, 16, 16, 1, 1, -1, walk_constant_kick_reverses, by decide⟩

end B

/-! ## Part C: one walker, a contact local in position -/

section C

variable {M : Type*} [AddCommGroup M] {α : Type*} [Zero α]

/-- **A local contact that kicks every mode to one mode kicks every mode the same.** The entry from
mode `k` to mode `k'` of an operator diagonal in position depends only on `k' - k` (written `g`). If every
mode goes to exactly one mode, the kick `k' - k` is one `s` for every `k`. -/
theorem circulant_kick_constant (g : M → α) (hone : ∀ k : M, ∃! k' : M, g (k' - k) ≠ 0) :
    ∃ s : M, ∀ k k' : M, g (k' - k) ≠ 0 ↔ k' = k + s := by
  obtain ⟨s, hs, huniq⟩ := hone 0
  refine ⟨s, fun k k' => ⟨fun hk => ?_, fun e => ?_⟩⟩
  · have : k' - k = s := by
      have := huniq (k' - k) (by simpa using hk)
      simpa using this
    rw [← this]; abel
  · subst e
    simpa using hs

/-- **A kick the same at every mode is proportional to the mode only when nothing is driven.** -/
theorem constant_kick_proportional_iff {R : Type*} [CommRing R] (s m : R) :
    (∀ k : R, s = (m - 1) * k) ↔ s = 0 ∧ m = 1 := by
  constructor
  · intro h
    have h0 := h 0
    have h1 := h 1
    simp only [mul_zero, mul_one] at h0 h1
    exact ⟨h0, by rw [h0] at h1; exact (sub_eq_zero.mp h1.symm)⟩
  · rintro ⟨rfl, rfl⟩ k
    ring

/-- **So a one-walker local contact is the turn at every mode only for the undriven setting** (modes on
`ZMod N`, a whole setting `m` read modulo `N`; the mode level, not the frame level of Part B). -/
theorem local_contact_turns_only_undriven (N : ℕ) (g : ZMod N → α) (m : ZMod N)
    (hone : ∀ k : ZMod N, ∃! k' : ZMod N, g (k' - k) ≠ 0)
    (hturn : ∀ k : ZMod N, g ((k + (m - 1) * k) - k) ≠ 0) : m = 1 := by
  obtain ⟨s, hs⟩ := circulant_kick_constant g hone
  have hk : ∀ k : ZMod N, s = (m - 1) * k := by
    intro k
    have := (hs k (k + (m - 1) * k)).mp (hturn k)
    exact (add_left_cancel this).symm
  exact ((constant_kick_proportional_iff s m).mp hk).2

end C

/-! ## Part D: the pair -/

section D

variable {ι : Type*} [Fintype ι] [DecidableEq ι]

/-- The meeting contact on relative modes: the identity plus `c` at every entry. -/
def meetingContact (c : ℂ) (p' p : ι) : ℂ := (if p' = p then 1 else 0) + c

/-- **A contact acting only where two things meet sends a relative mode to one mode only if it does
nothing** (three or more relative modes). -/
theorem meeting_contact_kick_iff (h3 : 3 ≤ Fintype.card ι) (c : ℂ) :
    (∀ p : ι, ∃! p' : ι, meetingContact c p' p ≠ 0) ↔ c = 0 := by
  constructor
  · intro h
    by_contra hc
    obtain ⟨p⟩ : Nonempty ι := Fintype.card_pos_iff.mp (by omega)
    -- two relative modes other than `p`
    have hcard : 1 < (Finset.univ.erase p).card := by
      rw [Finset.card_erase_of_mem (Finset.mem_univ p), Finset.card_univ]; omega
    obtain ⟨q₁, hq₁, q₂, hq₂, hq⟩ := Finset.one_lt_card.mp hcard
    have hq₁p : q₁ ≠ p := Finset.ne_of_mem_erase hq₁
    have hq₂p : q₂ ≠ p := Finset.ne_of_mem_erase hq₂
    obtain ⟨r, _, hr⟩ := h p
    have e₁ : meetingContact c q₁ p ≠ 0 := by simp [meetingContact, hq₁p, hc]
    have e₂ : meetingContact c q₂ p ≠ 0 := by simp [meetingContact, hq₂p, hc]
    exact hq ((hr _ e₁).trans (hr _ e₂).symm)
  · rintro rfl p
    refine ⟨p, by simp [meetingContact], fun q hq => ?_⟩
    by_contra hne
    simp [meetingContact, hne] at hq

/-- **The partner pays the kick.** If the pair keeps its total mode and the tagged thing goes from mode
`a` to `m a`, the partner's mode changes by `-(m - 1) a`, a quantity set by the tagged thing's mode. -/
theorem partner_pays_the_kick {R : Type*} [CommRing R] (a b a' b' m : R)
    (hkeep : a' + b' = a + b) (htag : a' = m * a) : b' - b = -((m - 1) * a) := by
  rw [htag] at hkeep
  linear_combination hkeep

end D

end CIRISHolon.F3aDraft
