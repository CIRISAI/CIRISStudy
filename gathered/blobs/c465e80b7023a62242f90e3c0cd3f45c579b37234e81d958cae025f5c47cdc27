import CIRISHolon.Species
import CIRISHolon.ConeQuant

/-! # B14a: the plug of `S := Species` into B16a's cone theorem with residuals

Written for the run of the frozen stake `conformance/unify/B14A_SPECIES_STAKE.md`
(frozen at 19c80c22), sections 3.3 and 4.3, as amended by `B14A_SPECIES_AMENDMENT_4.md`.
ConeQuant (B16a) reached this branch with the merge of main at 3904cb58, between the two
passes of this run; the first pass had PLUG's branch NOT-DECIDED and did not write this
file. No person has reviewed it.

The two statements are section 3.3's signatures at `S := Species`; their proofs are the
fixed terms of section 4.3, written once, not searched for. The same two at `S := Bare`
(a one-constructor type with no instances) are in `b14a_runs/BinderCheck.lean`.
`Species` enters only as the range of `∀ s`: the plug adds no instance on `S`. -/
namespace CIRISHolon.Species.Plug

open RelationalEndToEnd FinalThree Matrix ConeQuant

/-- PLUG: B16a's `cone_within` at `S := Species`. -/
theorem species_cone_within (D : Species → Matrix (Fin 3) (Fin 3) ℝ)
    (t x : Species → ℝ) (ZE ZB : ℝ) (eps da ds dc dr : Species → ℝ)
    (he : 0 < ZE) (hb : 0 < ZB) (ht : ∀ s, 0 < t s)
    (cross : ∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ eps s)
    (axis : ∀ s, |D s 0 0 - x s / t s| ≤ da s)
    (symm : ∀ s i j, |D s i j - D s j i| ≤ ds s)
    (cyc : ∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ dc s)
    (refl : ∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
      dr s * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) :
    EffectiveConeWithin D (Real.sqrt (ZB / ZE))
      (fun s => coneBound (ZB / ZE) (eps s) (da s) (ds s) (dc s) (dr s)) :=
  cone_within D t x ZE ZB eps da ds dc dr he hb ht cross axis symm cyc refl

/-- PLUG-UNIFORM: the set against ONE `F` (B16a section 13 item 4). -/
theorem species_cone_within_uniform (D : Species → Matrix (Fin 3) (Fin 3) ℝ)
    (t x : Species → ℝ) (ZE ZB : ℝ) (eps da ds dc dr : Species → ℝ)
    (he : 0 < ZE) (hb : 0 < ZB) (ht : ∀ s, 0 < t s)
    (cross : ∀ s, |crossResidual (x s) (t s) ZE ZB| ≤ eps s)
    (axis : ∀ s, |D s 0 0 - x s / t s| ≤ da s)
    (symm : ∀ s i j, |D s i j - D s j i| ≤ ds s)
    (cyc : ∀ s i j, |D s (i+1) (j+1) - D s i j| ≤ dc s)
    (refl : ∀ s (k : Fin 3 → ℝ), |quad (D s) ![-k 0, k 1, k 2] - quad (D s) k| ≤
      dr s * (k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2)) (F : ℝ)
    (hF : ∀ s, coneBound (ZB / ZE) (eps s) (da s) (ds s) (dc s) (dr s) ≤ F) :
    EffectiveConeWithin D (Real.sqrt (ZB / ZE)) (fun _ => F) :=
  cone_within_uniform D t x ZE ZB eps da ds dc dr he hb ht cross axis symm cyc refl F hF

end CIRISHolon.Species.Plug
