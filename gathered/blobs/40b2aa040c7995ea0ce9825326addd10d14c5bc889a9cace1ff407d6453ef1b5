/-
ReaderWalks: the mixing when the reader is a thing of the walk and its own beat turns its bit between reads (campaign 135;
`conformance/unify/READER_WALKS_NOTE.md`).

THE READ. The reader bit meets the walker through `exp(-i θ A ⊗ B)`, `A = P_on s_n`, `A^2 = P`, `P A = A P = A`, with
`B` the reader's coupling axis, `B^2 = 1`. Then `(A ⊗ B)^2 = P ⊗ 1` and the coupling is
`(1 - P) ⊗ 1 + P ⊗ cos θ - i A ⊗ sin θ B`. Between reads the reader's own beat turns its bit by a unitary `R` on the
reader alone, so the next read's axis is `R† B R` and the branches are not conserved. Whatever the reader's state, its
turn and its axis, the operator the walker meets from one read is `<j| coupling |ψ> = α (1 - P) + β P + γ A`, with
`α = β / cos θ = <j|ψ>` and `γ = -i sin θ <j|B|ψ>` numbers: an element of the span of `1 - P`, `P`, `A`.

PROVED.
* `span_mul`            The span is closed under products: any run of reads, with the reader turned between them by
                        anything, meets the walker as one element of the span.
* `span_comm`           Any two elements of the span commute: the up word's read and the down word's read commute.
* `span_commutes_turn`  If `P` and `A` commute with the copies' turn `T`, every element of the span does: the difference
                        of the two words' reads commutes with the turn.
-/
import Mathlib

set_option linter.unusedSectionVars false

namespace CIRISHolon.ReaderWalks

open Matrix

variable {n : Type*} [Fintype n] [DecidableEq n]

/-- An element of the span of `1 - P`, `P`, `A`: the operator a read meets the walker with. -/
def S (P A : Matrix n n ℂ) (α β γ : ℂ) : Matrix n n ℂ := α • (1 - P) + β • P + γ • A

/-- **The span is closed under products.** -/
theorem span_mul (P A : Matrix n n ℂ) (hPP : P * P = P) (hAA : A * A = P) (hPA : P * A = A) (hAP : A * P = A)
    (α β γ α' β' γ' : ℂ) :
    S P A α β γ * S P A α' β' γ' = S P A (α * α') (β * β' + γ * γ') (β * γ' + γ * β') := by
  simp only [S, sub_mul, mul_sub, add_mul, mul_add, Matrix.one_mul, Matrix.mul_one, Matrix.smul_mul, Matrix.mul_smul,
    hPP, hAA, hPA, hAP, smul_smul]
  module

/-- **Any two reads commute.** -/
theorem span_comm (P A : Matrix n n ℂ) (hPP : P * P = P) (hAA : A * A = P) (hPA : P * A = A) (hAP : A * P = A)
    (α β γ α' β' γ' : ℂ) :
    S P A α β γ * S P A α' β' γ' = S P A α' β' γ' * S P A α β γ := by
  rw [span_mul P A hPP hAA hPA hAP, span_mul P A hPP hAA hPA hAP]
  congr 1 <;> ring

/-- **Every read commutes with the copies' turn when `P` and `A` do.** -/
theorem span_commutes_turn (P A T : Matrix n n ℂ) (hP : P * T = T * P) (hA : A * T = T * A) (α β γ : ℂ) :
    S P A α β γ * T = T * S P A α β γ := by
  simp only [S, sub_mul, mul_sub, add_mul, mul_add, Matrix.one_mul, Matrix.mul_one, Matrix.smul_mul, Matrix.mul_smul,
    hP, hA]

/-- **The difference of the two words' reads commutes with the turn.** -/
theorem difference_commutes_turn (P A T : Matrix n n ℂ) (hP : P * T = T * P) (hA : A * T = T * A)
    (α β γ α' β' γ' : ℂ) :
    (S P A α β γ - S P A α' β' γ') * T = T * (S P A α β γ - S P A α' β' γ') := by
  rw [sub_mul, mul_sub, span_commutes_turn P A T hP hA, span_commutes_turn P A T hP hA]

end CIRISHolon.ReaderWalks
