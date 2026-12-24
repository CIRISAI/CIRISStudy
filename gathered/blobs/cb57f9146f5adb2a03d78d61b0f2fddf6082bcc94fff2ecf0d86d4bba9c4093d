import CIRISHolon.ContactEndToEnd

/-! # B14a: the species set `S`, generation 0

Written for the run of the frozen stake `conformance/unify/B14A_SPECIES_STAKE.md`
(frozen at 19c80c22), from the draft `SpeciesDraft.lean` (34d65b46, one theorem added at
ea2de78a), renamed here as the stake's section 3.1 states. No person has reviewed it.

What it fixes, and what it cannot:

* The TYPE `S` of generation 0 is `Species`, one constructor for each pole row GANTT.md:163
  names: the charged pole (B5) and the transverse pole (B8). It is finite and never empty.
* MEMBERSHIP is by name in the types. Whether a member's pole is identified is evidence
  the types cannot hold; the stake's rule MEMBER reads it from the Study records.
* The READER every member is read by, and the CASE of the pair (B16a stake section 6),
  are recorded as tags (`Species.reader`, `pairCase`): the types cannot check them.
* EXTENSION never edits this file: a later generation is `Species ⊕ P` for the new
  poles `P` (`cone_restrict`, `cone_sum_iff`, `cross_sum_iff`).

This file imports only `CIRISHolon.ContactEndToEnd` and is not edited when ConeQuant
lands. The copies of B16a section 3.1 and the three statements on them live in
`SpeciesCopies.lean`. -/
namespace CIRISHolon.Species

open RelationalEndToEnd FinalThree Matrix ContactEndToEnd
noncomputable section

/-! ## 1. The type `S`, generation 0 -/

/-- B14a, generation 0: the species whose pole rows GANTT.md:163 names. -/
inductive Species where
  /-- B5: the charged pole of `G_w(z, K)` on the common read's state. -/
  | charged
  /-- B8: the gapless pole of the transverse propagator on the same state. -/
  | transverse
  deriving DecidableEq, Fintype

instance : Nonempty Species := ⟨Species.charged⟩

theorem species_card : Fintype.card Species = 2 := rfl

/-- Every `∀ s` binder over `Species` is two conjuncts, one per member. -/
theorem Species.forall_iff (p : Species → Prop) :
    (∀ s, p s) ↔ p Species.charged ∧ p Species.transverse := by
  constructor
  · intro h; exact ⟨h _, h _⟩
  · rintro ⟨h1, h2⟩ s; cases s
    · exact h1
    · exact h2

/-! ## 2. Tags the types cannot check -/

/-- The reader of an instantiation (B16a stake section 2; M-READER-LEFT-OUT). -/
inductive Reader where
  /-- The forced reader: one reader kept across the beat, turned at every hop, started
      at the frame's own start (CLAUDE.md, "The read's reader is forced" and step 12;
      `ReadStack.lean`, `KeptLeak.lean`; taken as generated, not re-checked). -/
  | forcedFixedStart
  deriving DecidableEq

/-- Every member of generation 0 is read by the forced reader from the frame's own start. -/
def Species.reader : Species → Reader := fun _ => Reader.forcedFixedStart

/-- How the shared pair `ZE`, `ZB` is read (B16a stake section 6, cases 2 and 3). -/
inductive PairCase where
  /-- Read apart from the members (GANTT.md:160, B8/B10 "independent of `Z_B/Z_E`"). -/
  | measuredApart
  /-- Fitted to the members. -/
  | free
  deriving DecidableEq

/-- B14a's declared case: the pair is measured apart (B16a section 13, item 3). -/
def pairCase : PairCase := PairCase.measuredApart

/-- Gapless things on record under the one-read-a-frame reader that are NOT members of
    generation 0. B16a section 13 item 1 asks a named reason for each. -/
inductive LeftOut where
  /-- The seven corners that stay massless at a third of light's speed
      (`KeptLeak.kept_fixed`; CLAUDE.md, "The read's reader is forced"). -/
  | slowCorner (i : Fin 7)
  deriving DecidableEq, Fintype

/-- The reason on record each is left out: they are not gapless under `S`'s declared
    reader, on which with the read inside the frame light is the only massless thing
    (CLAUDE.md, "The read's reader is forced"; `KeptLeak.kept_fixed`; taken as generated,
    not re-checked). If the one-read-a-frame reader were adopted, whether any is a member
    is the research lead's ruling. -/
def LeftOut.reason : LeftOut → String
  | .slowCorner _ =>
    "not gapless under S's declared reader (one reader kept across the beat, turned at " ++
    "every hop, from the frame's own start), on which with the read inside the frame " ++
    "light is the only massless thing (CLAUDE.md, 'The read's reader is forced'; " ++
    "KeptLeak.kept_fixed; taken as generated, not re-checked); if the one-read-a-frame " ++
    "reader were adopted, whether any is a member is the research lead's ruling."

/-! ## 3. Why `S` must not be empty, and that generation 0 has content -/

/-- Over an empty species type the cone holds for every positive `c`, with nothing to say. -/
theorem empty_cone_vacuous (D : Empty → Fin 3 → Fin 3 → ℝ) (c : ℝ) (hc : 0 < c) :
    EffectiveCone D c := ⟨hc, fun s => s.elim⟩

/-- Over `Species` the cone can fail: the statement is a test. -/
theorem species_cone_can_fail : ∃ (D : Species → Fin 3 → Fin 3 → ℝ),
    ¬ EffectiveCone D 1 := by
  refine ⟨fun _ _ _ => 0, fun h => ?_⟩
  have := h.common Species.charged 0 0
  simp at this

/-- One member alone does not hold the set's cone (M-LONE-READ-FOR-A-JOINT): the charged
    member's matrix can be exactly `c² I` while the set's cone fails on the transverse
    member. -/
theorem charged_alone_not_cone : ∃ (D : Species → Fin 3 → Fin 3 → ℝ),
    (∀ i j, D Species.charged i j = if i = j then (1:ℝ)^2 else 0) ∧ ¬ EffectiveCone D 1 := by
  refine ⟨fun s i j => match s with
    | .charged => if i = j then (1:ℝ)^2 else 0
    | .transverse => 0, fun i j => rfl, fun h => ?_⟩
  have := h.common Species.transverse 0 0
  simp at this

/-! ## 4. Plugging generation 0 into the exact theorem on main -/

/-- `cone_iff_cross` at `S := Species`: the common cone is exactly the two cross
    equations, one per member, against ONE pair. -/
theorem species_cone_iff_cross (D : Species → Matrix (Fin 3) (Fin 3) ℝ)
    (t x : Species → ℝ) (ZE ZB : ℝ) (he : 0 < ZE) (hb : 0 < ZB)
    (ht : ∀ s, 0 < t s) (axis : ∀ s, D s 0 0 = x s / t s)
    (symm : ∀ s, (D s)ᵀ = D s)
    (cyc : ∀ s i j, D s (i+1) (j+1) = D s i j)
    (refl : ∀ s (k : Fin 3 → ℝ), cyclicQuad (D s 0 0) (D s 0 1) ![-k 0, k 1, k 2] =
      cyclicQuad (D s 0 0) (D s 0 1) k) :
    EffectiveCone D (Real.sqrt (ZB / ZE)) ↔
      (x Species.charged * ZE = ZB * t Species.charged ∧
       x Species.transverse * ZE = ZB * t Species.transverse) := by
  rw [cone_iff_cross D t x ZE ZB he hb ht axis symm cyc refl]
  exact Species.forall_iff (fun s => x s * ZE = ZB * t s)

/-! ## 5. Extension without editing: restriction and the sum -/

/-- A common cone on a set gives it on any part (any map in), against the same `c`. -/
theorem cone_restrict {S T : Type*} (ι : S → T) {D : T → Fin 3 → Fin 3 → ℝ} {c : ℝ}
    (h : EffectiveCone D c) : EffectiveCone (fun s => D (ι s)) c :=
  ⟨h.positive, fun s i j => h.common (ι s) i j⟩

/-- A later generation `S ⊕ P`: its cone is the old set's AND the new poles', against
    ONE `c`. No `Nonempty P` is needed. -/
theorem cone_sum_iff {S P : Type*} (D : S ⊕ P → Fin 3 → Fin 3 → ℝ) (c : ℝ) :
    EffectiveCone D c ↔
      EffectiveCone (fun s => D (Sum.inl s)) c ∧ EffectiveCone (fun p => D (Sum.inr p)) c := by
  constructor
  · intro h; exact ⟨cone_restrict Sum.inl h, cone_restrict Sum.inr h⟩
  · rintro ⟨h1, h2⟩
    refine ⟨h1.positive, ?_⟩
    rintro (s | p) i j
    · exact h1.common s i j
    · exact h2.common p i j

/-- The cross binder over the extension is the old binder AND the new poles' own. -/
theorem cross_sum_iff {S P : Type*} (t x : S ⊕ P → ℝ) (ZE ZB : ℝ) :
    (∀ s, x s * ZE = ZB * t s) ↔
      (∀ s, x (Sum.inl s) * ZE = ZB * t (Sum.inl s)) ∧
      (∀ p, x (Sum.inr p) * ZE = ZB * t (Sum.inr p)) :=
  Sum.forall

/-- Generation 0 with the seven slow corners added, the extension B16a section 13 item 1
    names. Defined, not adopted: adopting it is the read or the ruling `LeftOut.reason` owes. -/
abbrev WithSlowCorners := Species ⊕ LeftOut

/-! ## 6. One tolerance for the set (B16a section 13 item 4) -/

/-- Over a finite `S` some one number bounds every member's bound. This is NOT M4's
    tolerance `F` (underived); it shows only that finiteness adds no content: the set
    statement has content only against an `F` fixed before the read. -/
theorem finite_uniform {S : Type*} [Fintype S] (g : S → ℝ) : ∃ F : ℝ, ∀ s, g s ≤ F :=
  ⟨∑ s, |g s|, fun s => (le_abs_self (g s)).trans
    (Finset.single_le_sum (f := fun s => |g s|) (fun s _ => abs_nonneg (g s))
      (Finset.mem_univ s))⟩

end
end CIRISHolon.Species
