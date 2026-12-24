import CIRISHolon.ContactEndToEnd

/-! # The cone theorem with residuals (B16a, CONE-WITHIN)

The exact cone theorem of `ContactEndToEnd.lean` takes four equalities about each
species' matrix `D s` and gives `EffectiveCone` exactly when the cross identity holds.
Here every one of those equalities is relaxed to a bound, and the conclusion is a
bound on every entry of `D s - c² I`, with `c² = ZB / ZE` the READ ratio.

Staked in `conformance/unify/B16A_CONE_THEOREM_STAKE.md` (frozen 2026-12-18). The
definitions and the signature of `cone_within` are that stake's sections 3.1 and 3.2,
character for character; `statement_check.mjs` compares them.

Everything here is about real matrices and real scalars. Nothing here defines `D`,
`t`, `x`, `ZE` or `ZB` from a walk, a pole or a read. -/
namespace CIRISHolon.ConeQuant

open RelationalEndToEnd FinalThree Matrix
noncomputable section

/-! ## 1. Definitions (the stake's section 3.1) -/

/-- The cross residual of one species: GANTT.md:166's R_s. Dimensionless. -/
def crossResidual (x t ZE ZB : ℝ) : ℝ := (x * ZE - ZB * t) / (ZB * t)

/-- The quadratic form of D itself, all nine entries. -/
def quad (C : Matrix (Fin 3) (Fin 3) ℝ) (k : Fin 3 → ℝ) : ℝ := ∑ i, ∑ j, k i * C i j * k j

/-- f. Arguments: c2 = ZB/ZE, the cross residual's bound, and the four residual bounds of the D of one species. -/
def coneBound (c2 eps da ds dc dr : ℝ) : ℝ := max (c2 * eps + da + dc) ((dr + ds) / 2 + dc)

/-- EffectiveCone within a bound, species by species, against ONE c. -/
structure EffectiveConeWithin {S : Type*} (D : S → Fin 3 → Fin 3 → ℝ) (c : ℝ) (f : S → ℝ) : Prop where
  positive : 0 < c
  common : ∀ s i j, |D s i j - (if i = j then c^2 else 0)| ≤ f s

/-! ## 2. Helpers (not staked) -/

/-- `quad` written out. -/
theorem quad_expand (C : Matrix (Fin 3) (Fin 3) ℝ) (k : Fin 3 → ℝ) :
    quad C k = k 0 * C 0 0 * k 0 + k 0 * C 0 1 * k 1 + k 0 * C 0 2 * k 2
      + (k 1 * C 1 0 * k 0 + k 1 * C 1 1 * k 1 + k 1 * C 1 2 * k 2)
      + (k 2 * C 2 0 * k 0 + k 2 * C 2 1 * k 1 + k 2 * C 2 2 * k 2) := by
  simp [quad, Fin.sum_univ_three]

/-- What the reflection of the first axis changes in `quad`: only the two symmetric
    sums that touch that axis. -/
theorem quad_refl_diff (C : Matrix (Fin 3) (Fin 3) ℝ) (a b c : ℝ) :
    quad C ![-(![a, b, c] 0), ![a, b, c] 1, ![a, b, c] 2] - quad C ![a, b, c]
      = -2 * a * ((C 0 1 + C 1 0) * b + (C 0 2 + C 2 0) * c) := by
  rw [quad_expand, quad_expand]
  simp
  ring

/-- The reflection residual read at one vector `(a, b, c)`. -/
theorem refl_at (C : Matrix (Fin 3) (Fin 3) ℝ) (dr : ℝ)
    (refl : ∀ k : Fin 3 → ℝ, |quad C ![-k 0, k 1, k 2] - quad C k| ≤
      dr * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) (a b c : ℝ) :
    |-2 * a * ((C 0 1 + C 1 0) * b + (C 0 2 + C 2 0) * c)| ≤ dr * (a ^ 2 + b ^ 2 + c ^ 2) := by
  have h := refl ![a, b, c]
  rw [quad_refl_diff] at h
  simpa using h

/-- The reflection residual, from a bound on the two symmetric sums: the converse of
    `refl_at`, used by the instances. -/
theorem refl_of_sums (C : Matrix (Fin 3) (Fin 3) ℝ) (dr p q : ℝ)
    (hp : C 0 1 + C 1 0 = p) (hq : C 0 2 + C 2 0 = q)
    (h : ∀ a b c : ℝ, |-2 * a * (p * b + q * c)| ≤ dr * (a ^ 2 + b ^ 2 + c ^ 2))
    (k : Fin 3 → ℝ) :
    |quad C ![-k 0, k 1, k 2] - quad C k| ≤ dr * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2) := by
  have e : k = ![k 0, k 1, k 2] := by
    funext i; fin_cases i <;> rfl
  have h' := h (k 0) (k 1) (k 2)
  rw [← hp, ← hq, ← quad_refl_diff] at h'
  rw [← e] at h'
  simpa using h'

/-- The division step: `x/t - ZB/ZE = (ZB/ZE) R`. -/
theorem ratio_sub (x t ZE ZB : ℝ) (he : 0 < ZE) (hb : 0 < ZB) (ht : 0 < t) :
    x / t - ZB / ZE = ZB / ZE * crossResidual x t ZE ZB := by
  unfold crossResidual
  field_simp
  ring

/-- `1 + R = x ZE / (ZB t)`. -/
theorem one_add_cross (x t ZE ZB : ℝ) (hb : 0 < ZB) (ht : 0 < t) :
    1 + crossResidual x t ZE ZB = x * ZE / (ZB * t) := by
  unfold crossResidual
  field_simp

/-- `|R| (ZB t) = |x ZE - ZB t|`. -/
theorem abs_cross_mul (x t ZE ZB : ℝ) (hb : 0 < ZB) (ht : 0 < t) :
    |crossResidual x t ZE ZB| * (ZB * t) = |x * ZE - ZB * t| := by
  unfold crossResidual
  rw [abs_div, abs_of_pos (mul_pos hb ht), div_mul_cancel₀ _ (mul_pos hb ht).ne']

/-- The nine entry bounds of one matrix, the whole of the pencil derivation. -/
theorem entry_bounds (C : Matrix (Fin 3) (Fin 3) ℝ) (x t ZE ZB eps da ds dc dr : ℝ)
    (he : 0 < ZE) (hb : 0 < ZB) (ht : 0 < t)
    (cross : |crossResidual x t ZE ZB| ≤ eps)
    (axis : |C 0 0 - x / t| ≤ da)
    (symm : ∀ i j, |C i j - C j i| ≤ ds)
    (cyc : ∀ i j, |C (i+1) (j+1) - C i j| ≤ dc)
    (refl : ∀ k : Fin 3 → ℝ, |quad C ![-k 0, k 1, k 2] - quad C k| ≤
      dr * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) :
    (|C 0 0 - ZB / ZE| ≤ coneBound (ZB / ZE) eps da ds dc dr ∧
     |C 1 1 - ZB / ZE| ≤ coneBound (ZB / ZE) eps da ds dc dr ∧
     |C 2 2 - ZB / ZE| ≤ coneBound (ZB / ZE) eps da ds dc dr) ∧
    (|C 0 1| ≤ coneBound (ZB / ZE) eps da ds dc dr ∧
     |C 0 2| ≤ coneBound (ZB / ZE) eps da ds dc dr ∧
     |C 1 0| ≤ coneBound (ZB / ZE) eps da ds dc dr ∧
     |C 1 2| ≤ coneBound (ZB / ZE) eps da ds dc dr ∧
     |C 2 0| ≤ coneBound (ZB / ZE) eps da ds dc dr ∧
     |C 2 1| ≤ coneBound (ZB / ZE) eps da ds dc dr) := by
  have pos : 0 < ZB / ZE := div_pos hb he
  -- the diagonal
  have hx : |x / t - ZB / ZE| ≤ ZB / ZE * eps := by
    rw [ratio_sub x t ZE ZB he hb ht, abs_mul, abs_of_pos pos]
    exact mul_le_mul_of_nonneg_left cross pos.le
  have c11 : |C 1 1 - C 0 0| ≤ dc := cyc 0 0
  have c00 : |C 0 0 - C 2 2| ≤ dc := cyc 2 2
  have c12 : |C 1 2 - C 0 1| ≤ dc := cyc 0 1
  have c21 : |C 2 1 - C 1 0| ≤ dc := cyc 1 0
  have s01 : |C 0 1 - C 1 0| ≤ ds := symm 0 1
  have s02 : |C 0 2 - C 2 0| ≤ ds := symm 0 2
  have r01 := refl_at C dr refl 1 1 0
  have r02 := refl_at C dr refl 1 0 1
  rw [abs_le] at hx axis c11 c00 c12 c21 s01 s02 r01 r02
  have hdc : 0 ≤ dc := by linarith [c11.1, c11.2]
  have hA : ∀ {u : ℝ}, u ≤ ZB / ZE * eps + da + dc → u ≤ coneBound (ZB / ZE) eps da ds dc dr :=
    fun h => h.trans (le_max_left _ _)
  have hB : ∀ {u : ℝ}, u ≤ (dr + ds) / 2 + dc → u ≤ coneBound (ZB / ZE) eps da ds dc dr :=
    fun h => h.trans (le_max_right _ _)
  refine ⟨⟨?_, ?_, ?_⟩, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · exact hA (abs_le.mpr ⟨by linarith [hx.1, axis.1], by linarith [hx.2, axis.2]⟩)
  · exact hA (abs_le.mpr ⟨by linarith [hx.1, axis.1, c11.1], by linarith [hx.2, axis.2, c11.2]⟩)
  · exact hA (abs_le.mpr ⟨by linarith [hx.1, axis.1, c00.2], by linarith [hx.2, axis.2, c00.1]⟩)
  · exact hB (abs_le.mpr ⟨by linarith [r01.1, r01.2, s01.1, s01.2], by linarith [r01.1, r01.2, s01.1, s01.2]⟩)
  · exact hB (abs_le.mpr ⟨by linarith [r02.1, r02.2, s02.1, s02.2], by linarith [r02.1, r02.2, s02.1, s02.2]⟩)
  · exact hB (abs_le.mpr ⟨by linarith [r01.1, r01.2, s01.1, s01.2], by linarith [r01.1, r01.2, s01.1, s01.2]⟩)
  · exact hB (abs_le.mpr ⟨by linarith [r01.1, r01.2, s01.1, s01.2, c12.1],
      by linarith [r01.1, r01.2, s01.1, s01.2, c12.2]⟩)
  · exact hB (abs_le.mpr ⟨by linarith [r02.1, r02.2, s02.1, s02.2], by linarith [r02.1, r02.2, s02.1, s02.2]⟩)
  · exact hB (abs_le.mpr ⟨by linarith [r01.1, r01.2, s01.1, s01.2, c21.1],
      by linarith [r01.1, r01.2, s01.1, s01.2, c21.2]⟩)

/-- Nine entry bounds are the entrywise statement. -/
theorem within_of_entries (C : Matrix (Fin 3) (Fin 3) ℝ) (c2 f : ℝ)
    (h : (|C 0 0 - c2| ≤ f ∧ |C 1 1 - c2| ≤ f ∧ |C 2 2 - c2| ≤ f) ∧
      (|C 0 1| ≤ f ∧ |C 0 2| ≤ f ∧ |C 1 0| ≤ f ∧ |C 1 2| ≤ f ∧ |C 2 0| ≤ f ∧ |C 2 1| ≤ f))
    (i j : Fin 3) : |C i j - (if i = j then c2 else 0)| ≤ f := by
  obtain ⟨⟨h00, h11, h22⟩, h01, h02, h10, h12, h20, h21⟩ := h
  fin_cases i <;> fin_cases j <;> simp <;> assumption

/-! ## 3. The theorem (rule MAIN; the stake's section 3.2) -/

/-- **CONE-WITHIN.** `|R_s| ≤ eps s` and the four residuals of `D s` within their bounds
    put every entry of `D s - c² I` within `coneBound`, with `c² = ZB / ZE`, one `c` for
    every `s`.

    What the types cannot carry, and an instantiation must:
    (a) each `eps s` is a bound on the JOINT quantity `R_s` of one run, with `x s`, `t s`,
        `ZE`, `ZB` from the same state, the same `L`, the same reader and the same units,
        and one read of the pair `ZE`, `ZB` used for every `s`;
    (b) the reader of an instantiation is the forced reader, one reader kept across the
        beat and turned at every hop, at a fixed start;
    (c) no member's `x`, `t` or `D` may be DEFINED from `ZB / ZE` (`own_pair_cross_zero`:
        such a member's cross conjunct is empty);
    (d) `c²` is the read ratio `ZB / ZE`, not a true speed, and its error is common to
        every `R_s` (`cross_pair_shift`);
    (e) no residual is assumed small: for large residuals the theorem holds and says
        nothing useful. -/
theorem cone_within {S : Type*} (D : S → Matrix (Fin 3) (Fin 3) ℝ)
    (t x : S → ℝ) (ZE ZB : ℝ) (eps da ds dc dr : S → ℝ)
    (he : 0 < ZE) (hb : 0 < ZB) (ht : ∀ s, 0 < t s)
    (cross : ∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ eps s)
    (axis : ∀ s, |D s 0 0 - x s / t s| ≤ da s)
    (symm : ∀ s i j, |D s i j - D s j i| ≤ ds s)
    (cyc : ∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ dc s)
    (refl : ∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
      dr s * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) :
    EffectiveConeWithin D (Real.sqrt (ZB / ZE))
      (fun s => coneBound (ZB / ZE) (eps s) (da s) (ds s) (dc s) (dr s)) := by
  have pos : 0 < ZB / ZE := div_pos hb he
  refine ⟨Real.sqrt_pos.2 pos, ?_⟩
  intro s i j
  rw [Real.sq_sqrt pos.le]
  exact within_of_entries (D s) _ _
    (entry_bounds (D s) (x s) (t s) ZE ZB _ _ _ _ _ he hb (ht s) (cross s) (axis s)
      (symm s) (cyc s) (refl s)) i j

/-! ## 4. The zero case (rule ZERO) -/

/-- At bound zero the new predicate is the exact one. -/
theorem within_zero_iff {S : Type*} (D : S → Fin 3 → Fin 3 → ℝ) (c : ℝ) :
    EffectiveConeWithin D c (fun _ => 0) ↔ EffectiveCone D c := by
  constructor
  · intro h
    exact ⟨h.positive, fun s i j => sub_eq_zero.mp (abs_nonpos_iff.mp (h.common s i j))⟩
  · intro h
    refine ⟨h.positive, fun s i j => ?_⟩
    rw [h.common s i j]
    simp

/-- On an exactly symmetric and exactly cyclic matrix, `quad` is the two-number form
    the exact theorem's reflection hypothesis is written on. -/
theorem quad_eq_cyclicQuad (C : Matrix (Fin 3) (Fin 3) ℝ) (hsym : Cᵀ = C)
    (hcyc : ∀ i j : Fin 3, C (i+1) (j+1) = C i j) (k : Fin 3 → ℝ) :
    quad C k = cyclicQuad (C 0 0) (C 0 1) k := by
  obtain ⟨⟨h11, h22⟩, h01, h12, h10, h21, h02⟩ := cyclic_symm_entries C hsym hcyc
  have h20 : C 2 0 = C 0 1 := by rw [← h12, ← h01]
  have h12' : C 1 2 = C 0 1 := h01.symm
  rw [quad_expand, h11, h22, h10, h21, h02, h20, h12']
  unfold cyclicQuad
  ring

/-- The cross-to-cone direction of the exact theorem, back from `cone_within` at all
    residuals zero. The binders are those of the exact end theorem's cone part. -/
theorem cross_gives_cone_again {S : Type*} (D : S → Matrix (Fin 3) (Fin 3) ℝ)
    (t x : S → ℝ) (ZE ZB : ℝ) (he : 0 < ZE) (hb : 0 < ZB)
    (ht : ∀ s, 0 < t s) (axis : ∀ s, D s 0 0 = x s / t s)
    (symm : ∀ s, (D s)ᵀ = D s)
    (cyc : ∀ s i j, D s (i+1) (j+1) = D s i j)
    (refl : ∀ s (k : Fin 3 → ℝ), cyclicQuad (D s 0 0) (D s 0 1) ![-k 0, k 1, k 2] =
      cyclicQuad (D s 0 0) (D s 0 1) k)
    (cross : ∀ s, x s * ZE = ZB * t s) :
    EffectiveCone D (Real.sqrt (ZB / ZE)) := by
  have h := cone_within D t x ZE ZB (fun _ => 0) (fun _ => 0) (fun _ => 0) (fun _ => 0)
    (fun _ => 0) he hb ht
    (fun s => by simp [crossResidual, cross s])
    (fun s => by simp [axis s])
    (fun s i j => by
      have e : D s j i = D s i j := congrFun (congrFun (symm s) i) j
      simp [e])
    (fun s i j => by simp [cyc s i j])
    (fun s k => by
      rw [quad_eq_cyclicQuad (D s) (symm s) (cyc s) k, quad_eq_cyclicQuad (D s) (symm s) (cyc s),
        refl s k]
      simp)
  have h0 : (fun _ : S => coneBound (ZB / ZE) 0 0 0 0 0) = fun _ => 0 := by
    funext _
    simp [coneBound]
  rw [h0] at h
  exact (within_zero_iff D _).mp h

/-! ## 5. The companions -/

/-- The converse: a cone within `g` and the axis within `da` bound the cross residual. -/
theorem within_gives_cross {S : Type*} (D : S → Matrix (Fin 3) (Fin 3) ℝ)
    (t x : S → ℝ) (ZE ZB : ℝ) (g da : S → ℝ)
    (he : 0 < ZE) (hb : 0 < ZB) (ht : ∀ s, 0 < t s)
    (axis : ∀ s, |D s 0 0 - x s / t s| ≤ da s)
    (cone : EffectiveConeWithin D (Real.sqrt (ZB / ZE)) g) :
    ∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ (g s + da s) * ZE / ZB := by
  intro s
  have pos : 0 < ZB / ZE := div_pos hb he
  have pos' : 0 < ZE / ZB := div_pos he hb
  have c := cone.common s 0 0
  rw [if_pos rfl, Real.sq_sqrt pos.le] at c
  have a := axis s
  have e : crossResidual (x s) (t s) ZE ZB = (x s / t s - ZB / ZE) * (ZE / ZB) := by
    rw [ratio_sub (x s) (t s) ZE ZB he hb (ht s)]
    field_simp
  have d : |x s / t s - ZB / ZE| ≤ g s + da s := by
    rw [abs_le] at c a ⊢
    constructor <;> linarith [c.1, c.2, a.1, a.2]
  rw [e, abs_mul, abs_of_pos pos', mul_div_assoc]
  exact mul_le_mul_of_nonneg_right d pos'.le

/-- One term of the quadratic form. -/
theorem term_bound (a b e f : ℝ) (h : |e| ≤ f) : |a * e * b| ≤ f * ((a ^ 2 + b ^ 2) / 2) := by
  have hf : 0 ≤ f := (abs_nonneg e).trans h
  have hab : |a| * |b| ≤ (a ^ 2 + b ^ 2) / 2 := by
    nlinarith [sq_nonneg (|a| - |b|), sq_abs a, sq_abs b]
  rw [abs_mul, abs_mul]
  calc |a| * |e| * |b| = |e| * (|a| * |b|) := by ring
    _ ≤ f * ((a ^ 2 + b ^ 2) / 2) :=
        mul_le_mul h hab (mul_nonneg (abs_nonneg a) (abs_nonneg b)) hf

/-- The form the dispersion reads: `quad (D s)` against `c² |k|²`, with the factor 3. -/
theorem quad_within {S : Type*} (D : S → Matrix (Fin 3) (Fin 3) ℝ)
    (t x : S → ℝ) (ZE ZB : ℝ) (eps da ds dc dr : S → ℝ)
    (he : 0 < ZE) (hb : 0 < ZB) (ht : ∀ s, 0 < t s)
    (cross : ∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ eps s)
    (axis : ∀ s, |D s 0 0 - x s / t s| ≤ da s)
    (symm : ∀ s i j, |D s i j - D s j i| ≤ ds s)
    (cyc : ∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ dc s)
    (refl : ∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
      dr s * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) : ∀ s k,
    |quad (D s) k - (ZB / ZE) * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)| ≤
      3 * coneBound (ZB / ZE) (eps s) (da s) (ds s) (dc s) (dr s) * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2) := by
  intro s k
  obtain ⟨⟨h00, h11, h22⟩, h01, h02, h10, h12, h20, h21⟩ :=
    entry_bounds (D s) (x s) (t s) ZE ZB _ _ _ _ _ he hb (ht s) (cross s) (axis s)
      (symm s) (cyc s) (refl s)
  have e : quad (D s) k - (ZB / ZE) * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)
      = k 0 * (D s 0 0 - ZB / ZE) * k 0 + k 0 * D s 0 1 * k 1 + k 0 * D s 0 2 * k 2
      + (k 1 * D s 1 0 * k 0 + k 1 * (D s 1 1 - ZB / ZE) * k 1 + k 1 * D s 1 2 * k 2)
      + (k 2 * D s 2 0 * k 0 + k 2 * D s 2 1 * k 1 + k 2 * (D s 2 2 - ZB / ZE) * k 2) := by
    rw [quad_expand]; ring
  have b00 := abs_le.mp (term_bound (k 0) (k 0) _ _ h00)
  have b01 := abs_le.mp (term_bound (k 0) (k 1) _ _ h01)
  have b02 := abs_le.mp (term_bound (k 0) (k 2) _ _ h02)
  have b10 := abs_le.mp (term_bound (k 1) (k 0) _ _ h10)
  have b11 := abs_le.mp (term_bound (k 1) (k 1) _ _ h11)
  have b12 := abs_le.mp (term_bound (k 1) (k 2) _ _ h12)
  have b20 := abs_le.mp (term_bound (k 2) (k 0) _ _ h20)
  have b21 := abs_le.mp (term_bound (k 2) (k 1) _ _ h21)
  have b22 := abs_le.mp (term_bound (k 2) (k 2) _ _ h22)
  rw [e, abs_le]
  constructor
  · linarith [b00.1, b01.1, b02.1, b10.1, b11.1, b12.1, b20.1, b21.1, b22.1]
  · linarith [b00.2, b01.2, b02.2, b10.2, b11.2, b12.2, b20.2, b21.2, b22.2]

/-- The read's side: a floor on the denominator and a bound on the JOINT numerator of
    one run bound the residual. It is no licence to build `R_s` from parts gated on
    separate runs. -/
theorem cross_from_parts (x t ZE ZB eta m : ℝ) (hm : 0 < m) (hden : m ≤ ZB * t)
    (hnum : |x * ZE - ZB * t| ≤ eta) : |crossResidual x t ZE ZB| ≤ eta / m := by
  unfold crossResidual
  rw [abs_div, abs_of_pos (hm.trans_le hden)]
  exact div_le_div₀ ((abs_nonneg _).trans hnum) hnum hm hden

/-- One bound `F` for the whole set, with no structure on `S`. -/
theorem cone_within_uniform {S : Type*} (D : S → Matrix (Fin 3) (Fin 3) ℝ)
    (t x : S → ℝ) (ZE ZB : ℝ) (eps da ds dc dr : S → ℝ)
    (he : 0 < ZE) (hb : 0 < ZB) (ht : ∀ s, 0 < t s)
    (cross : ∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ eps s)
    (axis : ∀ s, |D s 0 0 - x s / t s| ≤ da s)
    (symm : ∀ s i j, |D s i j - D s j i| ≤ ds s)
    (cyc : ∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ dc s)
    (refl : ∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
      dr s * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) (F : ℝ)
    (hF : ∀ s, coneBound (ZB / ZE) (eps s) (da s) (ds s) (dc s) (dr s) ≤ F) :
    EffectiveConeWithin D (Real.sqrt (ZB / ZE)) (fun _ => F) := by
  have h := cone_within D t x ZE ZB eps da ds dc dr he hb ht cross axis symm cyc refl
  exact ⟨h.positive, fun s i j => (h.common s i j).trans (hF s)⟩

/-- Two members' matrices are within the sum of their bounds, with no cross-species
    read of `D`. -/
theorem cone_within_spread {S : Type*} (D : S → Matrix (Fin 3) (Fin 3) ℝ)
    (t x : S → ℝ) (ZE ZB : ℝ) (eps da ds dc dr : S → ℝ)
    (he : 0 < ZE) (hb : 0 < ZB) (ht : ∀ s, 0 < t s)
    (cross : ∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ eps s)
    (axis : ∀ s, |D s 0 0 - x s / t s| ≤ da s)
    (symm : ∀ s i j, |D s i j - D s j i| ≤ ds s)
    (cyc : ∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ dc s)
    (refl : ∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
      dr s * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) : ∀ s s' i j,
    |D s i j - D s' i j| ≤ coneBound (ZB / ZE) (eps s) (da s) (ds s) (dc s) (dr s)
                          + coneBound (ZB / ZE) (eps s') (da s') (ds s') (dc s') (dr s') := by
  intro s s' i j
  have h := cone_within D t x ZE ZB eps da ds dc dr he hb ht cross axis symm cyc refl
  have a := abs_le.mp (h.common s i j)
  have b := abs_le.mp (h.common s' i j)
  rw [abs_le]
  constructor <;> linarith [a.1, a.2, b.1, b.2]

/-- Rule TIGHT's upper side for the `dr` term: with exact symmetry and exact turn the
    off-diagonal entry `b` has `|b| ≤ dr / (2 √2)`. -/
theorem dr_term_sharp (C : Matrix (Fin 3) (Fin 3) ℝ) (dr : ℝ) (hsym : Cᵀ = C)
    (hcyc : ∀ i j : Fin 3, C (i+1) (j+1) = C i j)
    (refl : ∀ k : Fin 3 → ℝ, |quad C ![-k 0, k 1, k 2] - quad C k| ≤ dr * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) :
    8 * (C 0 1) ^ 2 ≤ dr ^ 2 := by
  obtain ⟨-, h01, h12, h10, -, h02⟩ := cyclic_symm_entries C hsym hcyc
  have h20 : C 2 0 = C 0 1 := by rw [← h12, ← h01]
  have hr : Real.sqrt 2 ^ 2 = 2 := Real.sq_sqrt (by norm_num)
  have h := refl_at C dr refl (Real.sqrt 2) 1 1
  rw [h10, h02, h20, hr] at h
  obtain ⟨h1, h2⟩ := abs_le.mp h
  have hs : (8 * C 0 1 * Real.sqrt 2) ^ 2 ≤ (4 * dr) ^ 2 := by
    apply sq_le_sq' <;> linarith
  have e : (8 * C 0 1 * Real.sqrt 2) ^ 2 = 128 * (C 0 1) ^ 2 := by
    rw [show (8 * C 0 1 * Real.sqrt 2) ^ 2 = 64 * (C 0 1) ^ 2 * Real.sqrt 2 ^ 2 by ring, hr]
    ring
  rw [e] at hs
  linarith

/-! ## 6. The relational statements J1 to J11 (rule JOINT) -/

/-- J1. A free pair: one member alone holds no common speed. -/
theorem lone_cross_free (x t : ℝ) (hx : 0 < x) (ht : 0 < t) :
    ∃ ZE ZB : ℝ, 0 < ZE ∧ 0 < ZB ∧ x * ZE = ZB * t :=
  ⟨t, x, ht, hx, rfl⟩

/-- J2. Two members share a free pair exactly when their ratios agree. -/
theorem pair_common_iff (x₁ t₁ x₂ t₂ : ℝ) (hx₁ : 0 < x₁) (ht₁ : 0 < t₁) (hx₂ : 0 < x₂)
    (ht₂ : 0 < t₂) :
    (∃ ZE ZB : ℝ, 0 < ZE ∧ 0 < ZB ∧ x₁ * ZE = ZB * t₁ ∧ x₂ * ZE = ZB * t₂) ↔ x₁ * t₂ = x₂ * t₁ := by
  have _ := hx₂
  have _ := ht₂
  constructor
  · rintro ⟨ZE, ZB, he, -, h1, h2⟩
    have h : ZE * (x₁ * t₂ - x₂ * t₁) = 0 := by linear_combination t₂ * h1 - t₁ * h2
    rcases mul_eq_zero.mp h with h | h
    · exact absurd h he.ne'
    · linarith
  · intro h
    exact ⟨t₁, x₁, ht₁, hx₁, rfl, by linarith⟩

/-- J3. A member whose `(x, t)` is the pair's own has an empty cross conjunct. -/
theorem own_pair_cross_zero (ZE ZB : ℝ) : crossResidual ZB ZE ZE ZB = 0 := by
  simp [crossResidual]

/-- J4. A fixed pair: one member alone is already a test that can fail. -/
theorem fixed_pair_constrains (ZE ZB e : ℝ) (he : 0 < ZE) (hb : 0 < ZB) (h : 0 ≤ e) :
    ∃ x t : ℝ, 0 < x ∧ 0 < t ∧ e < |crossResidual x t ZE ZB| := by
  have hpos : 0 < (e + 2) * ZB / ZE := by positivity
  refine ⟨(e + 2) * ZB / ZE, 1, hpos, one_pos, ?_⟩
  have r : crossResidual ((e + 2) * ZB / ZE) 1 ZE ZB = e + 1 := by
    unfold crossResidual
    field_simp
    ring
  rw [r, abs_of_pos (by linarith)]
  linarith

/-- J5. Two members against one shared pair, with residuals. -/
theorem pair_within (x₁ t₁ x₂ t₂ ZE ZB e₁ e₂ : ℝ) (he : 0 < ZE) (hb : 0 < ZB) (h₁ : 0 < t₁) (h₂ : 0 < t₂)
    (c₁ : |crossResidual x₁ t₁ ZE ZB| ≤ e₁) (c₂ : |crossResidual x₂ t₂ ZE ZB| ≤ e₂) :
    |x₁ / t₁ - x₂ / t₂| ≤ ZB / ZE * (e₁ + e₂) := by
  have pos : 0 < ZB / ZE := div_pos hb he
  have e : x₁ / t₁ - x₂ / t₂
      = ZB / ZE * (crossResidual x₁ t₁ ZE ZB - crossResidual x₂ t₂ ZE ZB) := by
    rw [mul_sub, ← ratio_sub x₁ t₁ ZE ZB he hb h₁, ← ratio_sub x₂ t₂ ZE ZB he hb h₂]
    ring
  rw [e, abs_mul, abs_of_pos pos]
  apply mul_le_mul_of_nonneg_left _ pos.le
  rw [abs_le] at c₁ c₂ ⊢
  constructor <;> linarith [c₁.1, c₁.2, c₂.1, c₂.2]

/-- J6. The pair-free quantity: it reads no pair, so two readers hold it and one cannot. -/
theorem pair_within_free (x₁ t₁ x₂ t₂ ZE ZB e₁ e₂ : ℝ) (he : 0 < ZE) (hb : 0 < ZB) (h₁ : 0 < t₁)
    (h₂ : 0 < t₂)
    (c₁ : |crossResidual x₁ t₁ ZE ZB| ≤ e₁) (c₂ : |crossResidual x₂ t₂ ZE ZB| ≤ e₂) (h : e₂ < 1) :
    |x₁ * t₂ / (x₂ * t₁) - 1| ≤ (e₁ + e₂) / (1 - e₂) := by
  have a₁ := abs_le.mp c₁
  have a₂ := abs_le.mp c₂
  have o₁ := one_add_cross x₁ t₁ ZE ZB hb h₁
  have o₂ := one_add_cross x₂ t₂ ZE ZB hb h₂
  have p : 0 < 1 + crossResidual x₂ t₂ ZE ZB := by linarith [a₂.1]
  have hx₂ : 0 < x₂ := by
    rw [o₂] at p
    have q : 0 < x₂ * ZE := by
      have := mul_pos p (mul_pos hb h₂)
      rwa [div_mul_cancel₀ _ (mul_pos hb h₂).ne'] at this
    exact (mul_pos_iff_of_pos_right he).mp q
  have e : x₁ * t₂ / (x₂ * t₁) - 1
      = (crossResidual x₁ t₁ ZE ZB - crossResidual x₂ t₂ ZE ZB) / (1 + crossResidual x₂ t₂ ZE ZB) := by
    have n : crossResidual x₁ t₁ ZE ZB - crossResidual x₂ t₂ ZE ZB
        = x₁ * ZE / (ZB * t₁) - x₂ * ZE / (ZB * t₂) := by rw [← o₁, ← o₂]; ring
    rw [n, o₂]
    field_simp
    ring
  rw [e, abs_div, abs_of_pos p]
  refine div_le_div₀ ?_ ?_ (by linarith) (by linarith [a₂.1])
  · linarith [abs_nonneg (crossResidual x₁ t₁ ZE ZB), abs_nonneg (crossResidual x₂ t₂ ZE ZB)]
  · rw [abs_le]
    constructor <;> linarith [a₁.1, a₁.2, a₂.1, a₂.2]

/-- The arithmetic under J7: two positive numbers each within `M w` of `w` differ by at
    most `M` times their sum. -/
theorem spread_core (p q w M : ℝ) (hp : 0 < p) (hq : 0 < q) (hw : 0 < w)
    (h1 : |p - w| ≤ M * w) (h2 : |q - w| ≤ M * w) : |p - q| ≤ M * (p + q) := by
  have hM : 0 ≤ M := by
    have : 0 ≤ M * w := (abs_nonneg _).trans h1
    exact nonneg_of_mul_nonneg_left this hw
  rw [abs_le] at h1 h2 ⊢
  by_cases hM1 : 1 ≤ M
  · have a := mul_nonneg (sub_nonneg.2 hM1) hq.le
    have b := mul_nonneg (sub_nonneg.2 hM1) hp.le
    have c := mul_nonneg hM hp.le
    have d := mul_nonneg hM hq.le
    constructor <;> nlinarith
  · push_neg at hM1
    have a1 : (1 - M) * q ≤ (1 - M) * ((1 + M) * w) :=
      mul_le_mul_of_nonneg_left (by linarith [h2.2]) (by linarith)
    have a2 : (1 + M) * ((1 - M) * w) ≤ (1 + M) * p :=
      mul_le_mul_of_nonneg_left (by linarith [h1.1]) (by linarith)
    have b1 : (1 - M) * p ≤ (1 - M) * ((1 + M) * w) :=
      mul_le_mul_of_nonneg_left (by linarith [h1.2]) (by linarith)
    have b2 : (1 + M) * ((1 - M) * w) ≤ (1 + M) * q :=
      mul_le_mul_of_nonneg_left (by linarith [h2.1]) (by linarith)
    constructor <;> nlinarith

/-- J7. The least common `eps` of two members over EVERY positive pair is at least
    `g = |x₁t₂ − x₂t₁| / (x₁t₂ + x₂t₁)`. -/
theorem pair_least_eps_lower (x₁ t₁ x₂ t₂ ZE ZB : ℝ) (hx₁ : 0 < x₁) (ht₁ : 0 < t₁) (hx₂ : 0 < x₂)
    (ht₂ : 0 < t₂) (he : 0 < ZE) (hb : 0 < ZB) :
    |x₁ * t₂ - x₂ * t₁| / (x₁ * t₂ + x₂ * t₁) ≤
      max |crossResidual x₁ t₁ ZE ZB| |crossResidual x₂ t₂ ZE ZB| := by
  set M := max |crossResidual x₁ t₁ ZE ZB| |crossResidual x₂ t₂ ZE ZB| with hMdef
  have m1 : |crossResidual x₁ t₁ ZE ZB| ≤ M := le_max_left _ _
  have m2 : |crossResidual x₂ t₂ ZE ZB| ≤ M := le_max_right _ _
  have hs : 0 < x₁ * t₂ + x₂ * t₁ := by positivity
  have hw : 0 < ZB * t₁ * t₂ := by positivity
  have k1 : |x₁ * ZE * t₂ - ZB * t₁ * t₂| ≤ M * (ZB * t₁ * t₂) := by
    have : x₁ * ZE * t₂ - ZB * t₁ * t₂ = (x₁ * ZE - ZB * t₁) * t₂ := by ring
    rw [this, abs_mul, abs_of_pos ht₂, ← abs_cross_mul x₁ t₁ ZE ZB hb ht₁]
    have := mul_le_mul_of_nonneg_right m1 (mul_pos (mul_pos hb ht₁) ht₂).le
    linarith
  have k2 : |x₂ * ZE * t₁ - ZB * t₁ * t₂| ≤ M * (ZB * t₁ * t₂) := by
    have : x₂ * ZE * t₁ - ZB * t₁ * t₂ = (x₂ * ZE - ZB * t₂) * t₁ := by ring
    rw [this, abs_mul, abs_of_pos ht₁, ← abs_cross_mul x₂ t₂ ZE ZB hb ht₂]
    have := mul_le_mul_of_nonneg_right m2 (mul_pos (mul_pos hb ht₂) ht₁).le
    linarith
  have core := spread_core (x₁ * ZE * t₂) (x₂ * ZE * t₁) (ZB * t₁ * t₂) M
    (by positivity) (by positivity) hw k1 k2
  have f : x₁ * ZE * t₂ - x₂ * ZE * t₁ = ZE * (x₁ * t₂ - x₂ * t₁) := by ring
  rw [f, abs_mul, abs_of_pos he] at core
  rw [div_le_iff₀ hs]
  have : ZE * |x₁ * t₂ - x₂ * t₁| ≤ ZE * (M * (x₁ * t₂ + x₂ * t₁)) := by linarith
  exact le_of_mul_le_mul_left this he

/-- J8. The bound of J7 is attained, at `ZE = 2 t₁ t₂`, `ZB = x₁ t₂ + x₂ t₁`. -/
theorem pair_least_eps_attained (x₁ t₁ x₂ t₂ : ℝ) (hx₁ : 0 < x₁) (ht₁ : 0 < t₁) (hx₂ : 0 < x₂)
    (ht₂ : 0 < t₂) :
    ∃ ZE ZB : ℝ, 0 < ZE ∧ 0 < ZB ∧ max |crossResidual x₁ t₁ ZE ZB| |crossResidual x₂ t₂ ZE ZB|
      = |x₁ * t₂ - x₂ * t₁| / (x₁ * t₂ + x₂ * t₁) := by
  have hs : 0 < x₁ * t₂ + x₂ * t₁ := by positivity
  refine ⟨2 * t₁ * t₂, x₁ * t₂ + x₂ * t₁, by positivity, hs, ?_⟩
  have r1 : crossResidual x₁ t₁ (2 * t₁ * t₂) (x₁ * t₂ + x₂ * t₁)
      = (x₁ * t₂ - x₂ * t₁) / (x₁ * t₂ + x₂ * t₁) := by
    unfold crossResidual
    field_simp
    ring
  have r2 : crossResidual x₂ t₂ (2 * t₁ * t₂) (x₁ * t₂ + x₂ * t₁)
      = -((x₁ * t₂ - x₂ * t₁) / (x₁ * t₂ + x₂ * t₁)) := by
    unfold crossResidual
    field_simp
    ring
  rw [r1, r2, abs_neg, max_self, abs_div, abs_of_pos hs]

/-- J9. The pair's own error is common to every member: one `κ` moves every `R_s`
    together. (`κ` itself takes no positivity binder: `0 < 1 + κ` follows from `hκ`.) -/
theorem cross_pair_shift (x t ZE ZB ZE' ZB' κ : ℝ) (hx : 0 < x) (ht : 0 < t) (he : 0 < ZE)
    (hb : 0 < ZB) (he' : 0 < ZE') (hb' : 0 < ZB') (hκ : ZB' / ZE' = (1 + κ) * (ZB / ZE)) :
    1 + crossResidual x t ZE' ZB' = (1 + crossResidual x t ZE ZB) / (1 + κ) := by
  have _ := hx
  have hκ' : ZB' * ZE = (1 + κ) * ZB * ZE' := by
    field_simp at hκ
    linarith
  have hk : 1 + κ ≠ 0 := by
    intro h0
    rw [h0] at hκ'
    have := mul_pos hb' he
    linarith
  rw [one_add_cross x t ZE' ZB' hb' ht, one_add_cross x t ZE ZB hb ht, div_div,
    div_eq_div_iff (mul_pos hb' ht).ne' (mul_ne_zero (mul_pos hb ht).ne' hk)]
  linear_combination (-(x * t)) * hκ'

/-- J10. A member at a ninth of the pair's squared speed (a third of its speed). -/
theorem slow_member (x t ZE ZB : ℝ) (he : 0 < ZE) (hb : 0 < ZB) (ht : 0 < t)
    (h : x / t = ZB / ZE / 9) : crossResidual x t ZE ZB = -(8 / 9) := by
  have hx : x = ZB / ZE / 9 * t := (div_eq_iff ht.ne').mp h
  unfold crossResidual
  rw [hx]
  field_simp
  ring

/-- J11. Two members that each pass alone with their own pair and fail together. -/
theorem lone_pass_joint_fail :
    (∃ ZE ZB : ℝ, 0 < ZE ∧ 0 < ZB ∧ crossResidual 1 1 ZE ZB = 0) ∧
    (∃ ZE ZB : ℝ, 0 < ZE ∧ 0 < ZB ∧ crossResidual 1 9 ZE ZB = 0) ∧
    ∀ ZE ZB : ℝ, 0 < ZE → 0 < ZB → 4 / 5 ≤ max |crossResidual 1 1 ZE ZB| |crossResidual 1 9 ZE ZB| := by
  refine ⟨⟨1, 1, one_pos, one_pos, by simp [crossResidual]⟩,
    ⟨9, 1, by norm_num, one_pos, by norm_num [crossResidual]⟩, ?_⟩
  intro ZE ZB he hb
  have h := pair_least_eps_lower 1 1 1 9 ZE ZB one_pos one_pos one_pos (by norm_num) he hb
  have e : |(1 : ℝ) * 9 - 1 * 1| / (1 * 9 + 1 * 1) = 4 / 5 := by
    rw [show (1 : ℝ) * 9 - 1 * 1 = 8 by norm_num, abs_of_pos (by norm_num)]
    norm_num
  rw [e] at h
  exact h

/-- G7's refutation: with `g` doubled J7 is false, at `x₁/t₁ = 1`, `x₂/t₂ = 1/9`,
    `ZB/ZE = 5/9`, where both residuals are `4/5` in size and `2 g = 8/5`. -/
theorem doubled_g_false :
    ¬ ∀ x₁ t₁ x₂ t₂ ZE ZB : ℝ, 0 < x₁ → 0 < t₁ → 0 < x₂ → 0 < t₂ → 0 < ZE → 0 < ZB →
      2 * (|x₁ * t₂ - x₂ * t₁| / (x₁ * t₂ + x₂ * t₁)) ≤
        max |crossResidual x₁ t₁ ZE ZB| |crossResidual x₂ t₂ ZE ZB| := by
  intro h
  have h' := h 1 1 1 9 9 5 one_pos one_pos one_pos (by norm_num) (by norm_num) (by norm_num)
  have r1 : crossResidual 1 1 9 5 = 4 / 5 := by norm_num [crossResidual]
  have r2 : crossResidual 1 9 9 5 = -(4 / 5) := by norm_num [crossResidual]
  have e : |(1 : ℝ) * 9 - 1 * 1| / (1 * 9 + 1 * 1) = 4 / 5 := by
    rw [show (1 : ℝ) * 9 - 1 * 1 = 8 by norm_num, abs_of_pos (by norm_num)]
    norm_num
  rw [r1, r2, e, abs_neg, max_self, abs_of_pos (by norm_num)] at h'
  norm_num at h'

/-! ## 6b. Instance helpers (not staked): a 3 by 3 matrix and a pair, by their entries -/

/-- A 3 by 3 real matrix from its nine entries, row by row. -/
def mat9 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) : Matrix (Fin 3) (Fin 3) ℝ :=
  !![a00, a01, a02; a10, a11, a12; a20, a21, a22]

@[simp] theorem mat9_00 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) :
    mat9 a00 a01 a02 a10 a11 a12 a20 a21 a22 0 0 = a00 := rfl
@[simp] theorem mat9_01 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) :
    mat9 a00 a01 a02 a10 a11 a12 a20 a21 a22 0 1 = a01 := rfl
@[simp] theorem mat9_02 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) :
    mat9 a00 a01 a02 a10 a11 a12 a20 a21 a22 0 2 = a02 := rfl
@[simp] theorem mat9_10 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) :
    mat9 a00 a01 a02 a10 a11 a12 a20 a21 a22 1 0 = a10 := rfl
@[simp] theorem mat9_11 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) :
    mat9 a00 a01 a02 a10 a11 a12 a20 a21 a22 1 1 = a11 := rfl
@[simp] theorem mat9_12 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) :
    mat9 a00 a01 a02 a10 a11 a12 a20 a21 a22 1 2 = a12 := rfl
@[simp] theorem mat9_20 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) :
    mat9 a00 a01 a02 a10 a11 a12 a20 a21 a22 2 0 = a20 := rfl
@[simp] theorem mat9_21 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) :
    mat9 a00 a01 a02 a10 a11 a12 a20 a21 a22 2 1 = a21 := rfl
@[simp] theorem mat9_22 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : ℝ) :
    mat9 a00 a01 a02 a10 a11 a12 a20 a21 a22 2 2 = a22 := rfl

/-- Two members. -/
def pair2 {α : Type*} (a b : α) : Fin 2 → α := ![a, b]

@[simp] theorem pair2_zero {α : Type*} (a b : α) : pair2 a b 0 = a := rfl
@[simp] theorem pair2_one {α : Type*} (a b : α) : pair2 a b 1 = b := rfl

/-- The symmetry residual of one matrix from its three pairs. -/
theorem symm_of_entries (C : Matrix (Fin 3) (Fin 3) ℝ) (ds : ℝ)
    (h01 : |C 0 1 - C 1 0| ≤ ds) (h02 : |C 0 2 - C 2 0| ≤ ds) (h12 : |C 1 2 - C 2 1| ≤ ds) :
    ∀ i j, |C i j - C j i| ≤ ds := by
  have h0 : 0 ≤ ds := (abs_nonneg _).trans h01
  have h10 : |C 1 0 - C 0 1| ≤ ds := by rw [abs_sub_comm]; exact h01
  have h20 : |C 2 0 - C 0 2| ≤ ds := by rw [abs_sub_comm]; exact h02
  have h21 : |C 2 1 - C 1 2| ≤ ds := by rw [abs_sub_comm]; exact h12
  have d : ∀ i, |C i i - C i i| ≤ ds := fun i => by simpa using h0
  intro i j
  fin_cases i <;> fin_cases j
  · exact d 0
  · exact h01
  · exact h02
  · exact h10
  · exact d 1
  · exact h12
  · exact h20
  · exact h21
  · exact d 2

/-- The turn residual of one matrix from its nine differences. -/
theorem cyc_of_entries (C : Matrix (Fin 3) (Fin 3) ℝ) (dc : ℝ)
    (h00 : |C 1 1 - C 0 0| ≤ dc) (h01 : |C 1 2 - C 0 1| ≤ dc) (h02 : |C 1 0 - C 0 2| ≤ dc)
    (h10 : |C 2 1 - C 1 0| ≤ dc) (h11 : |C 2 2 - C 1 1| ≤ dc) (h12 : |C 2 0 - C 1 2| ≤ dc)
    (h20 : |C 0 1 - C 2 0| ≤ dc) (h21 : |C 0 2 - C 2 1| ≤ dc) (h22 : |C 0 0 - C 2 2| ≤ dc) :
    ∀ i j, |C (i+1) (j+1) - C i j| ≤ dc := by
  intro i j
  fin_cases i <;> fin_cases j
  · exact h00
  · exact h01
  · exact h02
  · exact h10
  · exact h11
  · exact h12
  · exact h20
  · exact h21
  · exact h22

/-! ## 7. The need witnesses N1 to N5 (rule NEED) and the halved bound N6 (gate G3)

Each is one member (`S = Unit`) at `ZE = ZB = 1`, so `c² = 1`, in rationals. In N1 to
N5 the named hypothesis is deleted, every other bound is `0`, and the conclusion of
`cone_within` at all bounds `0` fails. -/

/-- N1, no `cross`: `D = 2 I` with `x/t = 2`. -/
theorem need_cross :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 0) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 0) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 0) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        0 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      ¬ EffectiveConeWithin D (Real.sqrt (ZB / ZE)) (fun _ => coneBound (ZB / ZE) 0 0 0 0 0) := by
  refine ⟨fun _ => mat9 2 0 0 0 2 0 0 0 2, fun _ => 1, fun _ => 2, 1, 1,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · intro h
    have e := h.common () 0 0
    norm_num [coneBound, abs_le] at e

/-- N2, no `axis`: `D = 2 I` with `x/t = 1`. -/
theorem need_axis :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 0) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 0) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 0) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        0 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      ¬ EffectiveConeWithin D (Real.sqrt (ZB / ZE)) (fun _ => coneBound (ZB / ZE) 0 0 0 0 0) := by
  refine ⟨fun _ => mat9 2 0 0 0 2 0 0 0 2, fun _ => 1, fun _ => 1, 1, 1,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · intro h
    have e := h.common () 0 0
    norm_num [coneBound, abs_le] at e

/-- N3, no `symm`: `D = I + A`, `A` the cyclic antisymmetric matrix. `quad` is exactly
    round and `D` is not `I`. -/
theorem need_symm :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 0) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 0) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 0) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        0 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      ¬ EffectiveConeWithin D (Real.sqrt (ZB / ZE)) (fun _ => coneBound (ZB / ZE) 0 0 0 0 0) := by
  refine ⟨fun _ => mat9 1 1 (-1) (-1) 1 1 1 (-1) 1, fun _ => 1, fun _ => 1, 1, 1,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · intro h
    have e := h.common () 0 1
    norm_num [coneBound, abs_le] at e

/-- N4, no `cyc`: `D = diag(1, 2, 1)`. -/
theorem need_cyc :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 0) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 0) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 0) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        0 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      ¬ EffectiveConeWithin D (Real.sqrt (ZB / ZE)) (fun _ => coneBound (ZB / ZE) 0 0 0 0 0) := by
  refine ⟨fun _ => mat9 1 0 0 0 2 0 0 0 1, fun _ => 1, fun _ => 1, 1, 1,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · intro h
    have e := h.common () 1 1
    norm_num [coneBound, abs_le] at e

/-- N5, no `refl`: `D = I + (J − I)`, cyclic and symmetric, not round. -/
theorem need_refl :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 0) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 0) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 0) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 0) ∧
      ¬ EffectiveConeWithin D (Real.sqrt (ZB / ZE)) (fun _ => coneBound (ZB / ZE) 0 0 0 0 0) := by
  refine ⟨fun _ => mat9 1 1 1 1 1 1 1 1 1, fun _ => 1, fun _ => 1, 1, 1,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro h
    have e := h.common () 0 1
    norm_num [coneBound, abs_le] at e

/-- N6 (gate G3): the conclusion with `coneBound / 2` is false, on T-da's witness with
    every hypothesis of `cone_within` kept. -/
theorem halved_bound_false :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ)
      (eps da ds dc dr : Unit → ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ eps s) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ da s) ∧
      (∀ s i j, |D s i j - D s j i| ≤ ds s) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ dc s) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        dr s * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      ¬ EffectiveConeWithin D (Real.sqrt (ZB / ZE))
        (fun s => coneBound (ZB / ZE) (eps s) (da s) (ds s) (dc s) (dr s) / 2) := by
  refine ⟨fun _ => mat9 (11/10) 0 0 0 (11/10) 0 0 0 (11/10), fun _ => 1, fun _ => 1, 1, 1,
    fun _ => 0, fun _ => 1/10, fun _ => 0, fun _ => 0, fun _ => 0,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · intro h
    have e := h.common () 0 0
    norm_num [coneBound, abs_le] at e

/-! ## 8. The tightness instances (rule TIGHT)

Each: one member at `ZE = ZB = 1`, every hypothesis of `cone_within` met with the other
four bounds `0`, and an entry of `D − c² I` equal to the stated ratio times `coneBound`. -/

/-- T-eps: `eps = 1/10`, `x/t = 11/10`, `D = (11/10) I`. Ratio 1. -/
theorem tight_eps :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 1/10) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 0) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 0) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 0) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        0 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      D () 0 0 - ZB / ZE = 1 * coneBound (ZB / ZE) (1/10) 0 0 0 0 := by
  refine ⟨fun _ => mat9 (11/10) 0 0 0 (11/10) 0 0 0 (11/10), fun _ => 1, fun _ => 11/10, 1, 1,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · norm_num [coneBound]

/-- T-da: `da = 1/10`, `x/t = 1`, `D = (11/10) I`. Ratio 1. -/
theorem tight_da :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 0) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 1/10) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 0) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 0) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        0 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      D () 0 0 - ZB / ZE = 1 * coneBound (ZB / ZE) 0 (1/10) 0 0 0 := by
  refine ⟨fun _ => mat9 (11/10) 0 0 0 (11/10) 0 0 0 (11/10), fun _ => 1, fun _ => 1, 1, 1,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · norm_num [coneBound]

/-- T-dc: `dc = 1/10`, `x/t = 1`, `D = diag(1, 11/10, 1)`. Ratio 1. -/
theorem tight_dc :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 0) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 0) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 0) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 1/10) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        0 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      D () 1 1 - ZB / ZE = 1 * coneBound (ZB / ZE) 0 0 0 (1/10) 0 := by
  refine ⟨fun _ => mat9 1 0 0 0 (11/10) 0 0 0 1, fun _ => 1, fun _ => 1, 1, 1,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · norm_num [coneBound]

/-- T-ds: `ds = 1/10`, `D = I + (1/20) A`. `quad` is round, `cyc` exact, the entry is
    `1/20 = ds/2`. Ratio 1. -/
theorem tight_ds :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 0) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 0) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 1/10) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 0) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        0 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      D () 0 1 = 1 * coneBound (ZB / ZE) 0 0 (1/10) 0 0 := by
  refine ⟨fun _ => mat9 1 (1/20) (-(1/20)) (-(1/20)) 1 (1/20) (1/20) (-(1/20)) 1, fun _ => 1, fun _ => 1,
    1, 1, one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · norm_num [coneBound]

/-- T-dr: `dr = 1`, `D = I + (7/20)(J − I)`. The entry is `7/20` against `dr/2 = 1/2`.
    Ratio `7/10`, below `1/√2`. -/
theorem tight_dr :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 0) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 0) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 0) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 0) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        1 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      D () 0 1 = 7/10 * coneBound (ZB / ZE) 0 0 0 0 1 := by
  refine ⟨fun _ => mat9 1 (7/20) (7/20) (7/20) 1 (7/20) (7/20) (7/20) 1, fun _ => 1, fun _ => 1,
    1, 1, one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 1 (7/10) (7/10) (by norm_num) (by norm_num) (fun a b c => ?_) k
    rw [abs_le]
    constructor
    · nlinarith [sq_nonneg (b - 7/10 * a), sq_nonneg (c - 7/10 * a), sq_nonneg a]
    · nlinarith [sq_nonneg (b + 7/10 * a), sq_nonneg (c + 7/10 * a), sq_nonneg a]
  · norm_num [coneBound]

/-- T-mix (a reader's, with `dr = 0`): the off-diagonal branch attained with the bounds
    mixed, `D₁₂ = 1/4 = ds/2 + dc`. Ratio 1. -/
theorem tight_mix :
    ∃ (D : Unit → Matrix (Fin 3) (Fin 3) ℝ) (t x : Unit → ℝ) (ZE ZB : ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ 0) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ 0) ∧
      (∀ s i j, |D s i j - D s j i| ≤ 1/10) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ 1/5) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        0 * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      D () 1 2 = 1 * coneBound (ZB / ZE) 0 0 (1/10) (1/5) 0 := by
  refine ⟨fun _ => mat9 1 (1/20) (-(1/20)) (-(1/20)) 1 (1/4) (1/20) (3/20) 1, fun _ => 1, fun _ => 1,
    1, 1, one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro _; norm_num [crossResidual, abs_le]
  · intro _; norm_num [abs_le]
  · intro _; refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _; refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · intro _ k
    refine refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · norm_num [coneBound]

/-! ## 9. The work instances (gate G5): the hypotheses are met together, on two members -/

/-- W1: `S = Fin 2`, `ZE = ZB = 1`. All five residual hypotheses hold at once with every
    bound positive (`eps = da = ds = dc = 1/10`, `dr = 3/10`), and member 0 reaches
    `coneBound = 3/10` at `D₁₁`. Member 1 is `D = I`, `x/t = 1`. -/
theorem work_all_positive :
    ∃ (D : Fin 2 → Matrix (Fin 3) (Fin 3) ℝ) (t x : Fin 2 → ℝ) (ZE ZB : ℝ)
      (eps da ds dc dr : Fin 2 → ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, 0 < eps s ∧ 0 < da s ∧ 0 < ds s ∧ 0 < dc s ∧ 0 < dr s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ eps s) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ da s) ∧
      (∀ s i j, |D s i j - D s j i| ≤ ds s) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ dc s) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        dr s * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      D 0 1 1 - ZB / ZE = coneBound (ZB / ZE) (eps 0) (da 0) (ds 0) (dc 0) (dr 0) ∧
      coneBound (ZB / ZE) (eps 0) (da 0) (ds 0) (dc 0) (dr 0) = 3/10 := by
  refine ⟨pair2 (mat9 (6/5) (3/20) (1/20) (1/20) (13/10) (3/20) (3/20) (1/20) (6/5)) (mat9 1 0 0 0 1 0 0 0 1),
    fun _ => 1, pair2 (11/10) 1, 1, 1,
    fun _ => 1/10, fun _ => 1/10, fun _ => 1/10, fun _ => 1/10, fun _ => 3/10,
    one_pos, one_pos, fun _ => one_pos, fun _ => by norm_num, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · rw [Fin.forall_fin_two]; constructor <;> norm_num [crossResidual, abs_le]
  · rw [Fin.forall_fin_two]; constructor <;> norm_num [abs_le]
  · rw [Fin.forall_fin_two]; constructor <;> refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · rw [Fin.forall_fin_two]; constructor <;> refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · rw [Fin.forall_fin_two]; constructor <;> intro k
    · refine refl_of_sums _ (3/10) (1/5) (1/5) (by norm_num) (by norm_num) (fun a b c => ?_) k
      rw [abs_le]
      constructor
      · nlinarith [sq_nonneg (b - 2/3 * a), sq_nonneg (c - 2/3 * a), sq_nonneg a]
      · nlinarith [sq_nonneg (b + 2/3 * a), sq_nonneg (c + 2/3 * a), sq_nonneg a]
    · refine refl_of_sums _ (3/10) 0 0 (by norm_num) (by norm_num) (fun a b c => ?_) k
      norm_num
      positivity
  · norm_num [coneBound]
  · norm_num [coneBound]

/-- W2: `S = Fin 2`; member 0 is T-da's, member 1 is T-dc's, each reaching its own bound. -/
theorem work_two_members :
    ∃ (D : Fin 2 → Matrix (Fin 3) (Fin 3) ℝ) (t x : Fin 2 → ℝ) (ZE ZB : ℝ)
      (eps da ds dc dr : Fin 2 → ℝ),
      0 < ZE ∧ 0 < ZB ∧ (∀ s, 0 < t s) ∧
      (∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ eps s) ∧
      (∀ s, |D s 0 0 - x s / t s| ≤ da s) ∧
      (∀ s i j, |D s i j - D s j i| ≤ ds s) ∧
      (∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ dc s) ∧
      (∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
        dr s * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) ∧
      D 0 0 0 - ZB / ZE = coneBound (ZB / ZE) (eps 0) (da 0) (ds 0) (dc 0) (dr 0) ∧
      D 1 1 1 - ZB / ZE = coneBound (ZB / ZE) (eps 1) (da 1) (ds 1) (dc 1) (dr 1) := by
  refine ⟨pair2 (mat9 (11/10) 0 0 0 (11/10) 0 0 0 (11/10)) (mat9 1 0 0 0 (11/10) 0 0 0 1),
    fun _ => 1, fun _ => 1, 1, 1,
    fun _ => 0, pair2 (1/10) 0, fun _ => 0, pair2 0 (1/10), fun _ => 0,
    one_pos, one_pos, fun _ => one_pos, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro s; norm_num [crossResidual, abs_le]
  · rw [Fin.forall_fin_two]; constructor <;> norm_num [abs_le]
  · rw [Fin.forall_fin_two]; constructor <;> refine symm_of_entries _ _ ?_ ?_ ?_ <;> norm_num [abs_le]
  · rw [Fin.forall_fin_two]; constructor <;> refine cyc_of_entries _ _ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ ?_ <;> norm_num [abs_le]
  · rw [Fin.forall_fin_two]; constructor <;> intro k <;>
      exact refl_of_sums _ 0 0 0 (by norm_num) (by norm_num) (fun a b c => by norm_num) k
  · norm_num [coneBound]
  · norm_num [coneBound]

end

end CIRISHolon.ConeQuant
