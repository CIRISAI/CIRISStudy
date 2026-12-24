/-
CIRISHolon.StraightLine: the straight line, as one checked chain.

The straight line (`CLAUDE.md`) is twelve steps from a stepping lattice, the
walk, to the weave. This file states the twelve in order on ONE model and
proves the exact content of each. Later steps use the definitions of earlier
ones, and the last theorem, `straight_line`, is the conjunction of all twelve
and of the count that five sub-steps is the least.

THE MODEL.

  * Space is cells, held here as half-cells: a site is `Axis → ℤ`, three axes.
  * A sub-step is a hop along one axis by a whole number of half-cells
    (`SubStep`). The part of a thing that rides with the axis moves forward,
    the other part moves back (`Spin`, `hop`).
  * A frame is five sub-steps `a b c b a` of sizes 1, 1, 2, 1, 1 (`frame`).
  * A beat is three frames with the axes turned one place: `[0,1,2]`,
    `[1,2,0]`, `[2,0,1]`. Fifteen sub-steps (`beat`).
  * A walk is the sub-steps run in order (`run`). A read is anything done at
    one site, or any map of the state where a step says so.
  * On a wave of fixed momentum a sub-step is a turn (`rot`, `wave`), and the
    charge carrier turns by `1 - cos` of the hop (`gturn`, `cum`, `Phi`).

WHAT IS PROVED.

  step | theorem                         | the exact content proved here
  -----|---------------------------------|------------------------------------------
   1   | `step1_one_cell_per_frame`      | after one frame a site depends only on
       |                                 | sites within one cell on every axis, after
       |                                 | `n` frames within `n` cells, for every
       |                                 | spin rule; the mover reaches that edge
   2   | `step2_three_frames_one_beat`   | fifteen sub-steps; turning the axes one
       |                                 | place carries each frame to the next and
       |                                 | the beat to itself with its first frame
       |                                 | moved to the end; one frame is not carried
       |                                 | to itself; on the beat every axis gets the
       |                                 | same hops
   3   | `step3_thirds`                  | the three turns of any wave, read together
       |                                 | after one frame and after two, hold
       |                                 | exactly 1/3 and 2/3 of the whole beat; the
       |                                 | three single shares sum to one
   4   | `step4_frame_read_backward`     | the travel of a frame is undone by its own
       |                                 | mirror image; the inverse of
       |                                 | travel-then-read is the mirror image of
       |                                 | read-then-travel; for self-adjoint steps
       |                                 | the adjoint of read after travel is travel
       |                                 | after read
   5   | `step5_no_change_no_matter`     | the two sectors differ by reads shifted
       |                                 | one frame; with a read that does not
       |                                 | change, the excess is exactly zero at
       |                                 | every frame
   6   | `step6_sixteen`                 | five signs, one parity: sixteen words;
       |                                 | 1, 3, 3, 1 by step count for each beat
       |                                 | sign; the charge sums are zero
   7   | `step7_returns`                 | a frame turns a wave by a phase whose
       |                                 | cosine is the product of the three
       |                                 | cosines; each of the eight occurs: each of
       |                                 | 1, 2, 3, 4, 6, 8, 16, 32 is the exact
       |                                 | return time of a named wave
       |                                 | of the 32 lattice; a returning pattern is
       |                                 | its first frames and a counter
   8   | `step8_speeds`                  | the slope of the phase in the momentum;
       |                                 | on the waves of period 3 and 6 the speed
       |                                 | squared is exactly 2/3, at most 1/3 along
       |                                 | one axis; on axis waves it is exactly 1
   9   | `step9_charge_between_reads`    | the shares 1/8, (4 - sqrt 2)/32 and
       |                                 | (4 + sqrt 2)/32 at the second place, for
       |                                 | the record's three waves; none of the
       |                                 | three holds a third at a word; each group
       |                                 | of three holds exact thirds
  10   | `step10_speed_limit_is_a_setting`| a hop is a bijection; a read at one site
       |                                 | has reach zero; reaches add; the front of
       |                                 | any walk is its total hop and the mover
       |                                 | attains it; one more half-cell on an axis
       |                                 | gives 7 against 6, six more give 12
  11   | `step11_cell_and_two_portions`  | a cell of width `2 sqrt k` holds `k`; width
       |                                 | two holds one, and only width two; the
       |                                 | horizon's energy is its heat; a carried
       |                                 | core and a closed portion read together
       |                                 | are closed
  12   | `step12_cuts_one_walk`          | every cut of the quarter grid, the same in
       |                                 | the three frames, gives the same beat map;
       |                                 | a cut has five sub-steps plus its points;
       |                                 | an offset gives a conjugate map through a
       |                                 | bijection; 128 cuts, 2,048 worlds
  12   | `step12_five_is_least`          | five sub-steps on axes `a b c b a`, of any
       |                                 | sizes that are not zero, are not the same
       |                                 | map of waves as any four or fewer
       |                                 | sub-steps of any axes and any real sizes;
       |                                 | every frame and every cut needs five

Which steps are forced by the geometry alone: 1 to 4 and 6 to 10 use nothing
but the frame and the beat. Step 5 adds a read that preserves the count and the
empty state. Step 11 adds the area law for the cell and the horizon's
temperature. The measured numbers stay in the records and are quoted in each
step's comment, never assumed. What each step leaves to a run is named there in
one clause.

The exact counts behind the keystone and the locks of 2026-12-07 (three copies
and one read is rank one; the sixteen's charge sums and `16/3`; `2^5 / 3^2`;
the neutrino rule's `1 : 4 : (3 + sqrt 3)^2`) are in `CIRISHolon/Locks.lean`.

Steps 3, 6, 9 and 11 say one sentence between them: a closed set holds one whole.
Three colours read together hold one whole beat (`colours_make_a_whole`); the
groups of three hold exact thirds (step 9); the sixteen are balanced (step 6) and
their squared charge sums to `16/3` (step 11's dark ratio). That sentence written
once, with what it counts for couplings (a third for three copies, a half and
three sixteenths for the sixteen, the weak angle `3/8` between them), is in
`CIRISHolon/Whole.lean`; one copy's third of the read is in
`CIRISHolon/ThirdShare.lean`.

The read of `CIRISHolon.Read` is a member of what the steps call a read: taken
at every site it has reach zero (`siteRead_reach`) and step 5 holds for it with
the along-axis part as the count (`no_change_no_matter_read`). The step order of
step 4 is `CIRISHolon.Locks.frame_reversed`, of which `Read.read_order` is the
form on vectors.

Reused: `CIRISHolon.Object.Closed` and `CIRISHolon.Object.Held` (steps 11, 12).
-/
import Mathlib.Algebra.Star.Basic
import Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic
import Mathlib.Analysis.SpecialFunctions.Trigonometric.Inverse
import Mathlib.Analysis.SpecialFunctions.Trigonometric.InverseDeriv
import Mathlib.Data.Fintype.BigOperators
import Mathlib.Data.Real.Sqrt
import Mathlib.Dynamics.PeriodicPts
import Mathlib.Tactic
import Mathlib.Data.Matrix.Mul
import Mathlib.Data.Matrix.Notation
import CIRISHolon.Object
import CIRISHolon.Locks
import CIRISHolon.OffsetWalk
import CIRISHolon.Drive
-- import CIRISHolon.Drive  (the full step 10: the faster region)

namespace CIRISHolon.StraightLine

open Real

noncomputable section

/-! ## The model: axes, sub-steps, the frame, the beat -/

/-- The three directions of space. -/
abbrev Axis := Fin 3

/-- A sub-step: a hop along one axis by `size` half-cells. -/
structure SubStep where
  axis : Axis
  size : ℕ
  deriving DecidableEq

/-- The frame, in time order: five sub-steps `a b c b a` of sizes 1, 1, 2, 1, 1
    half-cells. Frame `r` has the axes turned `r` places
    (`engine/crates/holon-closure/src/walk3.rs`, `Walk3::step`). -/
def frame : Fin 3 → List SubStep
  | ⟨0, _⟩ => [⟨0, 1⟩, ⟨1, 1⟩, ⟨2, 2⟩, ⟨1, 1⟩, ⟨0, 1⟩]
  | ⟨1, _⟩ => [⟨1, 1⟩, ⟨2, 1⟩, ⟨0, 2⟩, ⟨2, 1⟩, ⟨1, 1⟩]
  | ⟨2, _⟩ => [⟨2, 1⟩, ⟨0, 1⟩, ⟨1, 2⟩, ⟨0, 1⟩, ⟨2, 1⟩]

/-- The beat: three frames, the axes turned one place each time. -/
def beat : List SubStep := frame 0 ++ frame 1 ++ frame 2

theorem frame_zero :
    frame 0 = ([⟨0, 1⟩, ⟨1, 1⟩, ⟨2, 2⟩, ⟨1, 1⟩, ⟨0, 1⟩] : List SubStep) := rfl

theorem frame_one :
    frame 1 = ([⟨1, 1⟩, ⟨2, 1⟩, ⟨0, 2⟩, ⟨2, 1⟩, ⟨1, 1⟩] : List SubStep) := rfl

theorem frame_two :
    frame 2 = ([⟨2, 1⟩, ⟨0, 1⟩, ⟨1, 2⟩, ⟨0, 1⟩, ⟨2, 1⟩] : List SubStep) := rfl

/-- The frame that frame number `n` of a walk uses. -/
def frameOf (n : ℕ) : Fin 3 := ⟨n % 3, Nat.mod_lt n (by norm_num)⟩

/-- The first `n` frames of the walk, in time order. -/
def frames : ℕ → List SubStep
  | 0 => []
  | n + 1 => frames n ++ frame (frameOf n)

/-! ## Step 1. Light has one speed, and nothing outruns it. -/

/-- A site: three whole numbers of half-cells. -/
abbrev Site := Axis → ℤ

/-- Move a site `n` half-cells along axis `a`. -/
def move (a : Axis) (n : ℤ) (x : Site) : Site := fun b => if b = a then x b + n else x b

theorem move_move (a : Axis) (m n : ℤ) (x : Site) :
    move a m (move a n x) = move a (m + n) x := by
  funext b
  simp only [move]
  split_ifs <;> ring

theorem move_zero (a : Axis) (x : Site) : move a 0 x = x := by
  funext b
  simp [move]

theorem neg_move (a : Axis) (n : ℤ) (x : Site) : -(move a n x) = move a (-n) (-x) := by
  funext b
  simp only [move, Pi.neg_apply]
  split_ifs <;> ring

/-- The spin rule of a walk: on each axis every value splits into the part that
    rides forward (`up`) and the part that rides back (`dn`). In the engine these
    are the two halves of a two-component value along the axis's own direction. -/
structure Spin (V : Type) [AddCommGroup V] where
  up : Axis → V → V
  dn : Axis → V → V
  up_add : ∀ a v w, up a (v + w) = up a v + up a w
  dn_add : ∀ a v w, dn a (v + w) = dn a v + dn a w
  up_up : ∀ a v, up a (up a v) = up a v
  dn_dn : ∀ a v, dn a (dn a v) = dn a v
  up_dn : ∀ a v, up a (dn a v) = 0
  dn_up : ∀ a v, dn a (up a v) = 0
  whole : ∀ a v, up a v + dn a v = v

variable {V : Type} [AddCommGroup V]

/-- One sub-step: the forward part arrives from `n` half-cells behind, the back
    part from `n` half-cells ahead (`Walk3::sub`). -/
def hop (S : Spin V) (a : Axis) (n : ℤ) (ψ : Site → V) : Site → V :=
  fun x => S.up a (ψ (move a (-n) x)) + S.dn a (ψ (move a n x))

/-- Two hops along one axis are one hop of the summed size. -/
theorem hop_hop (S : Spin V) (a : Axis) (m n : ℤ) (ψ : Site → V) :
    hop S a n (hop S a m ψ) = hop S a (m + n) ψ := by
  funext x
  simp only [hop, S.up_add, S.dn_add, S.up_up, S.dn_dn, S.up_dn, S.dn_up, add_zero, zero_add,
    move_move, neg_add]

theorem hop_zero (S : Spin V) (a : Axis) (ψ : Site → V) : hop S a 0 ψ = ψ := by
  funext x
  simp only [hop, neg_zero, move_zero, S.whole]

/-- A hop is a bijection of the states: its inverse is the hop back. -/
def hopPerm (S : Spin V) (a : Axis) (n : ℤ) : Equiv.Perm (Site → V) where
  toFun := hop S a n
  invFun := hop S a (-n)
  left_inv := fun ψ => by simp [hop_hop, hop_zero]
  right_inv := fun ψ => by simp [hop_hop, hop_zero]

/-- A walk: the sub-steps of a list, run in time order. -/
def run (S : Spin V) (l : List SubStep) (ψ : Site → V) : Site → V :=
  l.foldl (fun φ s => hop S s.axis (s.size : ℤ) φ) ψ

theorem run_nil (S : Spin V) (ψ : Site → V) : run S [] ψ = ψ := rfl

theorem run_cons (S : Spin V) (s : SubStep) (l : List SubStep) (ψ : Site → V) :
    run S (s :: l) ψ = run S l (hop S s.axis (s.size : ℤ) ψ) := rfl

theorem run_append (S : Spin V) (l₁ l₂ : List SubStep) (ψ : Site → V) :
    run S (l₁ ++ l₂) ψ = run S l₂ (run S l₁ ψ) := by
  simp only [run, List.foldl_append]

/-- A walk as a bijection of the states. -/
def runPerm (S : Spin V) : List SubStep → Equiv.Perm (Site → V)
  | [] => Equiv.refl _
  | s :: l => (hopPerm S s.axis (s.size : ℤ)).trans (runPerm S l)

theorem runPerm_apply (S : Spin V) :
    ∀ (l : List SubStep) (ψ : Site → V), runPerm S l ψ = run S l ψ
  | [], _ => rfl
  | s :: l, ψ => runPerm_apply S l (hop S s.axis (s.size : ℤ) ψ)

theorem run_bijective (S : Spin V) (l : List SubStep) : Function.Bijective (run S l) := by
  have h : run S l = ⇑(runPerm S l) := funext fun ψ => (runPerm_apply S l ψ).symm
  rw [h]
  exact (runPerm S l).bijective

/-- **The cone.** `T` has reach `R` when the new value at a site depends only on
    the old values within `R a` half-cells of it along each axis `a`. -/
def Reach (T : (Site → V) → (Site → V)) (R : Axis → ℕ) : Prop :=
  ∀ (ψ φ : Site → V) (x : Site),
    (∀ y : Site, (∀ a, |y a - x a| ≤ (R a : ℤ)) → ψ y = φ y) → T ψ x = T φ x

/-- Reaches add when one map follows another. -/
theorem Reach.comp {T T' : (Site → V) → (Site → V)} {R R' : Axis → ℕ}
    (hT : Reach T R) (hT' : Reach T' R') : Reach (T' ∘ T) (fun a => R a + R' a) := by
  intro ψ φ x h
  apply hT' (T ψ) (T φ) x
  intro y hy
  apply hT ψ φ y
  intro z hz
  apply h
  intro a
  have h1 := abs_le.mp (hy a)
  have h2 := abs_le.mp (hz a)
  have h3 : |z a - x a| ≤ (R a : ℤ) + (R' a : ℤ) :=
    abs_le.mpr ⟨by linarith [h1.1, h2.1], by linarith [h1.2, h2.2]⟩
  exact h3.trans (le_of_eq (Nat.cast_add (R a) (R' a)).symm)

/-- A read at one site has reach zero. -/
theorem reach_onsite (f : Site → V → V) :
    Reach (fun (ψ : Site → V) x => f x (ψ x)) (fun _ => 0) := by
  intro ψ φ x h
  have e : ψ x = φ x := h x (fun a => by simp)
  show f x (ψ x) = f x (φ x)
  rw [e]

/-- A hop of `n` half-cells along `a` has reach `n` along `a` and none across. -/
theorem reach_hop (S : Spin V) (a : Axis) (n : ℕ) :
    Reach (hop S a (n : ℤ)) (fun b => if b = a then n else 0) := by
  intro ψ φ x h
  have key : ∀ m : ℤ, |m| ≤ (n : ℤ) → ψ (move a m x) = φ (move a m x) := by
    intro m hm
    apply h
    intro b
    show |move a m x b - x b| ≤ ((if b = a then n else 0 : ℕ) : ℤ)
    by_cases hb : b = a
    · have e : move a m x b - x b = m := by simp [move, hb]
      rw [e, if_pos hb]
      exact hm
    · have e : move a m x b - x b = 0 := by simp [move, hb]
      rw [e, if_neg hb]
      simp
  show S.up a (ψ (move a (-(n : ℤ)) x)) + S.dn a (ψ (move a (n : ℤ) x))
      = S.up a (φ (move a (-(n : ℤ)) x)) + S.dn a (φ (move a (n : ℤ) x))
  rw [key (-(n : ℤ)) (by simp), key (n : ℤ) (by simp)]

/-- The total hop of a walk along each axis, in half-cells. -/
def span : List SubStep → Axis → ℕ
  | [], _ => 0
  | s :: l, a => (if a = s.axis then s.size else 0) + span l a

/-- **Nothing outruns the walk.** The reach of a walk is its total hop. -/
theorem reach_run (S : Spin V) : ∀ l : List SubStep, Reach (run S l) (span l)
  | [] => fun _ _ x h => h x (fun a => by simp [span])
  | s :: l => fun ψ φ x hx =>
      Reach.comp (reach_hop S s.axis s.size) (reach_run S l) ψ φ x hx

theorem span_append (l₁ l₂ : List SubStep) (a : Axis) :
    span (l₁ ++ l₂) a = span l₁ a + span l₂ a := by
  induction l₁ with
  | nil => simp [span]
  | cons s l ih => simp [span, ih, add_assoc]

theorem span_frame : ∀ (r : Fin 3) (a : Axis), span (frame r) a = 2 := by decide

theorem span_beat : ∀ a : Axis, span beat a = 6 := by decide

theorem span_frames (n : ℕ) (a : Axis) : span (frames n) a = 2 * n := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [frames, span_append, ih, span_frame]
    ring

/-- One frame: one cell (two half-cells) on every axis, for every spin rule. -/
theorem cone_frame (S : Spin V) (r : Fin 3) : Reach (run S (frame r)) (fun _ => 2) := by
  have h := reach_run S (frame r)
  have e : span (frame r) = fun _ => 2 := funext (span_frame r)
  rwa [e] at h

/-- `n` frames: `n` cells on every axis. -/
theorem cone_frames (S : Spin V) (n : ℕ) : Reach (run S (frames n)) (fun _ => 2 * n) := by
  have h := reach_run S (frames n)
  have e : span (frames n) = fun _ => 2 * n := funext (span_frames n)
  rwa [e] at h

/-- The mover: the spin rule whose every value rides forward. -/
def mover (V : Type) [AddCommGroup V] : Spin V where
  up := fun _ v => v
  dn := fun _ _ => 0
  up_add := fun _ _ _ => rfl
  dn_add := fun _ _ _ => (add_zero (0 : V)).symm
  up_up := fun _ _ => rfl
  dn_dn := fun _ _ => rfl
  up_dn := fun _ _ => rfl
  dn_up := fun _ _ => rfl
  whole := fun _ v => add_zero v

/-- **The limit is reached.** Under the mover a walk carries every value exactly
    its total hop. -/
theorem run_mover (l : List SubStep) :
    ∀ (ψ : Site → V) (x : Site),
      run (mover V) l ψ x = ψ (fun a => x a - (span l a : ℤ)) := by
  induction l with
  | nil =>
    intro ψ x
    show ψ x = ψ (fun a => x a - ((0 : ℕ) : ℤ))
    congr 1
    funext a
    simp
  | cons s l ih =>
    intro ψ x
    rw [run_cons, ih]
    show ψ (move s.axis (-(s.size : ℤ)) (fun a => x a - (span l a : ℤ))) + 0
        = ψ (fun a => x a - (span (s :: l) a : ℤ))
    rw [add_zero]
    congr 1
    funext b
    simp only [move, span]
    split_ifs <;> push_cast <;> ring

theorem frame_moves_one_cell (r : Fin 3) (ψ : Site → V) (x : Site) :
    run (mover V) (frame r) ψ x = ψ (fun a => x a - 2) := by
  rw [run_mover]
  congr 1
  funext a
  simp [span_frame]

/-- What anyone can observe: light has one speed and nothing outruns it.
What is proved here: after one frame the value at a site depends only on the
values within one cell of it on every axis, after `n` frames within `n` cells,
whatever the spin rule; and the mover is carried exactly one cell per frame.
The number, measured: the largest speed along an axis is `1.000000000` cell per
frame on the frame and on the beat (record:
`conformance/omega/PERIOD_SPEEDS1_RESULTS.md`, check P1). -/
def Step1 : Prop :=
  ∀ (V : Type) [AddCommGroup V] (S : Spin V),
    (∀ r, Reach (run S (frame r)) (fun _ => 2)) ∧
    (∀ n, Reach (run S (frames n)) (fun _ => 2 * n)) ∧
    (∀ (r : Fin 3) (ψ : Site → V) (x : Site),
      run (mover V) (frame r) ψ x = ψ (fun a => x a - 2))

theorem step1_one_cell_per_frame : Step1 := by
  intro V _ S
  exact ⟨cone_frame S, cone_frames S, frame_moves_one_cell⟩

/-! ## Step 2. Space has three directions, and they are alike. -/

/-- Turn the axes one place. -/
def turn (s : SubStep) : SubStep := ⟨s.axis + 1, s.size⟩

/-- The hops a list gives to one axis, in order. -/
def hopsOn (l : List SubStep) (a : Axis) : List ℕ :=
  (l.filter (fun s => s.axis = a)).map SubStep.size

theorem beat_length : beat.length = 15 := by decide

theorem frame_length : ∀ r : Fin 3, (frame r).length = 5 := by decide

/-- Turning the axes one place carries each frame to the next. -/
theorem frame_turn : ∀ r : Fin 3, (frame r).map turn = frame (r + 1) := by decide

/-- **The shift.** Turning the axes one place carries the beat to itself with
    its first frame moved to the end. -/
theorem beat_turn : beat.map turn = frame 1 ++ frame 2 ++ frame 0 := by decide

/-- One frame is not carried to itself. -/
theorem frame_not_turned : (frame 0).map turn ≠ frame 0 := by decide

/-- On one frame the axes differ: two unit hops, two unit hops, one double hop. -/
theorem frame_axes_differ :
    hopsOn (frame 0) 0 = [1, 1] ∧ hopsOn (frame 0) 1 = [1, 1] ∧ hopsOn (frame 0) 2 = [2] := by
  decide

/-- On the beat the axes are alike: each gets four unit hops and one double hop. -/
theorem beat_axes_alike :
    ∀ a : Axis, (hopsOn beat a).length = 5 ∧ (hopsOn beat a).count 1 = 4 ∧
      (hopsOn beat a).count 2 = 1 := by
  decide

/-- What anyone can observe: space has three directions and they are alike.
What is proved here: the beat is fifteen sub-steps; turning the axes one place
carries each frame to the next and the beat to itself with its first frame moved
to the end; a single frame is not carried to itself; on one frame the axes get
different hops and on the beat each gets the same.
The number, computed: an interacting particle on the beat slows by `0.0205139`
per unit of coupling, the same along the three directions to `6e-9`, converged
over six resolutions; the closed form `(16 ln 3 - 3) / (72 π²) = 0.0205144` lies
within the sixth resolution's error and is decided at `1e-6` by PRICE-FORM-2
(record: `conformance/unify/LORENTZ3C_ROUTE_R.md`). -/
def Step2 : Prop :=
  beat.length = 15 ∧ (∀ r : Fin 3, (frame r).length = 5) ∧
  (∀ r : Fin 3, (frame r).map turn = frame (r + 1)) ∧
  beat.map turn = frame 1 ++ frame 2 ++ frame 0 ∧
  (frame 0).map turn ≠ frame 0 ∧
  (hopsOn (frame 0) 0 = [1, 1] ∧ hopsOn (frame 0) 1 = [1, 1] ∧ hopsOn (frame 0) 2 = [2]) ∧
  (∀ a : Axis, (hopsOn beat a).length = 5 ∧ (hopsOn beat a).count 1 = 4 ∧
    (hopsOn beat a).count 2 = 1)

theorem step2_three_frames_one_beat : Step2 :=
  ⟨beat_length, frame_length, frame_turn, beat_turn, frame_not_turned, frame_axes_differ,
    beat_axes_alike⟩

/-! ## Step 3. Charge comes in thirds, and thirds are never seen alone.

What is proved under this heading: the three modes of an orbit read together hold
exact thirds at every momentum that turns. Over free modes, a lone word holds a
third on the surface of `lone_third_iff`, which contains the diagonal the colour
turn fixes and off-diagonal free modes such as `(0, 0, π/2)`
(`lone_third_off_diagonal`). Over the 108 held patterns the diagonal read holds on
the walk's grid, no single held pattern holds `1/3`
(`CIRISHolon.HeldPatterns.held_no_lone_third`), and every group of three holds exact
thirds (`CIRISHolon.HeldPatterns.held_group_thirds`). -/

/-- The turn of the charge carrier at one sub-step, for a wave of momentum `k`
    per half-cell: `1 - cos (size * k_axis)`
    (`conformance/omega/HELD_CHARGE1_STAKE.md`, section 2, `gvec`). -/
def gturn (k : Axis → ℝ) : SubStep → ℝ
  | ⟨a, n⟩ => 1 - Real.cos ((n : ℝ) * k a)

/-- The turn done before a read at place `p` of the beat. -/
def cum (k : Axis → ℝ) (p : ℕ) : ℝ := ((beat.take p).map (gturn k)).sum

/-- The whole turn of one beat. -/
def Phi (k : Axis → ℝ) : ℝ := cum k 15

/-- The share of its own turn a wave has finished at place `p`. -/
def share (k : Axis → ℝ) (p : ℕ) : ℝ := cum k p / Phi k

/-- The same wave with the axes turned one place: the next colour (colour is the
    programme's reading of the three turned copies, not used by any proof). -/
def sigma (k : Axis → ℝ) : Axis → ℝ
  | ⟨0, _⟩ => k 2
  | ⟨1, _⟩ => k 0
  | ⟨2, _⟩ => k 1

theorem sigma_zero (k : Axis → ℝ) : sigma k 0 = k 2 := rfl
theorem sigma_one (k : Axis → ℝ) : sigma k 1 = k 0 := rfl
theorem sigma_two (k : Axis → ℝ) : sigma k 2 = k 1 := rfl

theorem beat_take_zero : beat.take 0 = [] := rfl

theorem beat_take_two : beat.take 2 = ([⟨0, 1⟩, ⟨1, 1⟩] : List SubStep) := rfl

theorem beat_take_five :
    beat.take 5 = ([⟨0, 1⟩, ⟨1, 1⟩, ⟨2, 2⟩, ⟨1, 1⟩, ⟨0, 1⟩] : List SubStep) := rfl

theorem beat_take_ten :
    beat.take 10 = ([⟨0, 1⟩, ⟨1, 1⟩, ⟨2, 2⟩, ⟨1, 1⟩, ⟨0, 1⟩,
      ⟨1, 1⟩, ⟨2, 1⟩, ⟨0, 2⟩, ⟨2, 1⟩, ⟨1, 1⟩] : List SubStep) := rfl

theorem beat_take_fifteen :
    beat.take 15 = ([⟨0, 1⟩, ⟨1, 1⟩, ⟨2, 2⟩, ⟨1, 1⟩, ⟨0, 1⟩,
      ⟨1, 1⟩, ⟨2, 1⟩, ⟨0, 2⟩, ⟨2, 1⟩, ⟨1, 1⟩,
      ⟨2, 1⟩, ⟨0, 1⟩, ⟨1, 2⟩, ⟨0, 1⟩, ⟨2, 1⟩] : List SubStep) := rfl

theorem cum_zero (k : Axis → ℝ) : cum k 0 = 0 := by
  simp only [cum, beat_take_zero, List.map_nil, List.sum_nil]

theorem cum_two (k : Axis → ℝ) :
    cum k 2 = (1 - Real.cos (k 0)) + (1 - Real.cos (k 1)) := by
  simp only [cum, beat_take_two, List.map_cons, List.map_nil, List.sum_cons, List.sum_nil,
    gturn, Nat.cast_one, one_mul, add_zero]

theorem cum_five (k : Axis → ℝ) :
    cum k 5 = (1 - Real.cos (k 0)) + ((1 - Real.cos (k 1)) + ((1 - Real.cos (2 * k 2))
      + ((1 - Real.cos (k 1)) + (1 - Real.cos (k 0))))) := by
  simp only [cum, beat_take_five, List.map_cons, List.map_nil, List.sum_cons, List.sum_nil,
    gturn, Nat.cast_one, Nat.cast_ofNat, one_mul, add_zero]

theorem cum_ten (k : Axis → ℝ) :
    cum k 10 = (1 - Real.cos (k 0)) + ((1 - Real.cos (k 1)) + ((1 - Real.cos (2 * k 2))
      + ((1 - Real.cos (k 1)) + ((1 - Real.cos (k 0))
      + ((1 - Real.cos (k 1)) + ((1 - Real.cos (k 2)) + ((1 - Real.cos (2 * k 0))
      + ((1 - Real.cos (k 2)) + (1 - Real.cos (k 1)))))))))) := by
  simp only [cum, beat_take_ten, List.map_cons, List.map_nil, List.sum_cons, List.sum_nil,
    gturn, Nat.cast_one, Nat.cast_ofNat, one_mul, add_zero]

theorem cum_fifteen (k : Axis → ℝ) :
    cum k 15 = (1 - Real.cos (k 0)) + ((1 - Real.cos (k 1)) + ((1 - Real.cos (2 * k 2))
      + ((1 - Real.cos (k 1)) + ((1 - Real.cos (k 0))
      + ((1 - Real.cos (k 1)) + ((1 - Real.cos (k 2)) + ((1 - Real.cos (2 * k 0))
      + ((1 - Real.cos (k 2)) + ((1 - Real.cos (k 1))
      + ((1 - Real.cos (k 2)) + ((1 - Real.cos (k 0)) + ((1 - Real.cos (2 * k 1))
      + ((1 - Real.cos (k 0)) + (1 - Real.cos (k 2))))))))))))))) := by
  simp only [cum, beat_take_fifteen, List.map_cons, List.map_nil, List.sum_cons,
    List.sum_nil, gturn, Nat.cast_one, Nat.cast_ofNat, one_mul, add_zero]

/-- The whole turn does not depend on the colour. -/
theorem Phi_sigma (k : Axis → ℝ) : Phi (sigma k) = Phi k := by
  simp only [Phi, cum_fifteen, sigma_zero, sigma_one, sigma_two]
  ring

/-- The three colours, read after one frame, have together done one whole turn. -/
theorem orbit_five (k : Axis → ℝ) :
    cum k 5 + cum (sigma k) 5 + cum (sigma (sigma k)) 5 = Phi k := by
  simp only [Phi, cum_fifteen, cum_five, sigma_zero, sigma_one, sigma_two]
  ring

/-- The three colours, read after two frames, have together done two whole turns. -/
theorem orbit_ten (k : Axis → ℝ) :
    cum k 10 + cum (sigma k) 10 + cum (sigma (sigma k)) 10 = 2 * Phi k := by
  simp only [Phi, cum_fifteen, cum_ten, sigma_zero, sigma_one, sigma_two]
  ring

theorem orbit_fifteen (k : Axis → ℝ) :
    cum k 15 + cum (sigma k) 15 + cum (sigma (sigma k)) 15 = 3 * Phi k := by
  have h1 := Phi_sigma k
  have h2 := Phi_sigma (sigma k)
  unfold Phi at h1 h2 ⊢
  linarith

/-- The share a group of three colours holds when read together at place `p`. -/
def orbitShare (k : Axis → ℝ) (p : ℕ) : ℝ :=
  (cum k p + cum (sigma k) p + cum (sigma (sigma k)) p) / (3 * Phi k)

theorem orbitShare_zero (k : Axis → ℝ) : orbitShare k 0 = 0 := by
  simp [orbitShare, cum_zero]

theorem orbitShare_five (k : Axis → ℝ) (hk : Phi k ≠ 0) : orbitShare k 5 = 1 / 3 := by
  have h3 : 3 * Phi k ≠ 0 := mul_ne_zero (by norm_num) hk
  rw [orbitShare, orbit_five, div_eq_iff h3]
  ring

theorem orbitShare_ten (k : Axis → ℝ) (hk : Phi k ≠ 0) : orbitShare k 10 = 2 / 3 := by
  have h3 : 3 * Phi k ≠ 0 := mul_ne_zero (by norm_num) hk
  rw [orbitShare, orbit_ten, div_eq_iff h3]
  ring

theorem orbitShare_fifteen (k : Axis → ℝ) (hk : Phi k ≠ 0) : orbitShare k 15 = 1 := by
  have h3 : 3 * Phi k ≠ 0 := mul_ne_zero (by norm_num) hk
  rw [orbitShare, orbit_fifteen, div_self h3]

/-- The beat as one list of fifteen sub-steps. -/
theorem beat_list : beat = ([⟨0, 1⟩, ⟨1, 1⟩, ⟨2, 2⟩, ⟨1, 1⟩, ⟨0, 1⟩,
      ⟨1, 1⟩, ⟨2, 1⟩, ⟨0, 2⟩, ⟨2, 1⟩, ⟨1, 1⟩,
      ⟨2, 1⟩, ⟨0, 1⟩, ⟨1, 2⟩, ⟨0, 1⟩, ⟨2, 1⟩] : List SubStep) := rfl

/-- The score of a wave read at place `p`, for any per-step score `w` that depends
    only on the step's size and the wave's momentum along the step's axis. -/
def cumW (w : ℕ → ℝ → ℝ) (k : Axis → ℝ) (p : ℕ) : ℝ :=
  ((beat.take p).map fun s => w s.size (k s.axis)).sum

/-- The turn is one such score: `w n x = 1 - cos (n x)`. -/
theorem cum_eq_cumW (k : Axis → ℝ) (p : ℕ) :
    cum k p = cumW (fun n x => 1 - Real.cos ((n : ℝ) * x)) k p := by
  unfold cum cumW
  congr 2

/-- **The thirds at every place, for every score** (paper 3, Thm exact thirds and
    the paragraph after it). For every per-step score that depends only on the
    step's size and the wave's momentum along its axis, every place `q ≤ 5` and every
    `m ≤ 2`, the three colours read together at `5 m + q` hold `m` whole beats more
    than at `q`. The thirds come from the block count alone. -/
theorem thirds_every_place (w : ℕ → ℝ → ℝ) (k : Axis → ℝ) :
    ∀ q ≤ 5, ∀ m ≤ 2,
      cumW w k (5 * m + q) + cumW w (sigma k) (5 * m + q) + cumW w (sigma (sigma k)) (5 * m + q)
        = m * cumW w k 15 + (cumW w k q + cumW w (sigma k) q + cumW w (sigma (sigma k)) q) := by
  intro q hq m hm
  interval_cases q <;> interval_cases m <;>
    simp [cumW, beat_list, sigma_zero, sigma_one, sigma_two] <;> ring

/-- One of each colour keeps a whole charge. -/
theorem colours_make_a_whole (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    share k 5 + share (sigma k) 5 + share (sigma (sigma k)) 5 = 1 := by
  unfold share
  rw [Phi_sigma (sigma k), Phi_sigma k, ← add_div, ← add_div, orbit_five, div_self hk]

/-- What anyone can observe: charge comes in thirds, and thirds are never seen
alone.
What is proved here: for every wave with a turn, the three colours read together
hold exactly `0`, `1/3`, `2/3` and `1` of the whole beat at the start and after
one, two and three frames; and the three single shares after one frame sum to
one whole.
Why thirds: they are forced by the count of three frames alike up to renaming the
axes, for any per-step score that depends only on a step's size and its momentum
component (paper 3, Thm 2 and the paragraph after it); with the score 1 each
single wave already holds a third. The turn decides only how the third is shared
among the three copies. Calling the copies colours is the programme's reading,
which paper 3's Remark says the paper does not rely on.
The number, measured: a read after one and after two of the beat's three frames
holds `0.333334` and `0.666666` of a whole-beat read (record:
`conformance/omega/BEAT_CYCLE1_RESULTS.md`; gate G-W of
`conformance/omega/held_charge1/exact_32.txt`).
The closed group of three holds exact thirds at every momentum that turns
(`orbitShare_five`). Over free modes, a lone word holds a third on the surface of
`lone_third_iff`, which contains the diagonal the colour turn fixes
(`sigma_fixed_lone_third`) and off-diagonal free modes such as `(0, 0, π/2)`
(`lone_third_off_diagonal`), which is not held
(`CIRISHolon.HeldPatterns.kHalf_not_held`). Over the 108 patterns the diagonal read
holds on the walk's grid, 0 of 108 hold `1/3` at a word
(`CIRISHolon.HeldPatterns.held_no_lone_third`;
`conformance/omega/HELD_CHARGE1_RESULTS.md`), and every one of the 36 groups of
three holds exact thirds (`CIRISHolon.HeldPatterns.held_group_thirds`). The
hypothesis `Phi k ≠ 0` leaves out exactly one of the walk's eight corners, the
origin, which does not turn (`CIRISHolon.Forced.origin_no_turn`); at the other
seven the thirds hold (`corner_thirds`). On the kernel
the corner groups read `0.333334` and `0.666667`
(`conformance/unify/WORD_COST_RESULTS.md`, line A). A stake about charge or cost
reads the group. -/
def Step3 : Prop :=
  ∀ k : Axis → ℝ, Phi k ≠ 0 →
    orbitShare k 0 = 0 ∧ orbitShare k 5 = 1 / 3 ∧ orbitShare k 10 = 2 / 3 ∧
    orbitShare k 15 = 1 ∧
    share k 5 + share (sigma k) 5 + share (sigma (sigma k)) 5 = 1

theorem step3_thirds : Step3 := fun k hk =>
  ⟨orbitShare_zero k, orbitShare_five k hk, orbitShare_ten k hk, orbitShare_fifteen k hk,
    colours_make_a_whole k hk⟩

/-! ## Step 4. Every particle has an antiparticle. -/

/-- The mirror image of a state. -/
def mirror (ψ : Site → V) : Site → V := fun x => ψ (-x)

theorem mirror_mirror (ψ : Site → V) : mirror (mirror ψ) = ψ := by
  funext x
  simp [mirror]

/-- In the mirror a hop forward is a hop back. -/
theorem hop_mirror (S : Spin V) (a : Axis) (n : ℤ) (ψ : Site → V) :
    hop S a n (mirror ψ) = mirror (hop S a (-n) ψ) := by
  funext x
  simp only [hop, mirror, neg_move, neg_neg]

/-- A walk with every hop reversed, in the same order. -/
def runBack (S : Spin V) (l : List SubStep) (ψ : Site → V) : Site → V :=
  l.foldl (fun φ s => hop S s.axis (-(s.size : ℤ)) φ) ψ

theorem runBack_append (S : Spin V) (l₁ l₂ : List SubStep) (ψ : Site → V) :
    runBack S (l₁ ++ l₂) ψ = runBack S l₂ (runBack S l₁ ψ) := by
  simp only [runBack, List.foldl_append]

/-- A walk seen in the mirror is the walk with every hop reversed. -/
theorem run_mirror (S : Spin V) :
    ∀ (l : List SubStep) (ψ : Site → V), run S l (mirror ψ) = mirror (runBack S l ψ)
  | [], _ => rfl
  | s :: l, ψ => by
    show run S l (hop S s.axis (s.size : ℤ) (mirror ψ))
        = mirror (runBack S l (hop S s.axis (-(s.size : ℤ)) ψ))
    rw [hop_mirror, run_mirror S l]

/-- The reversed hops in the reversed order undo a walk. -/
theorem runBack_reverse (S : Spin V) :
    ∀ (l : List SubStep) (ψ : Site → V), runBack S l.reverse (run S l ψ) = ψ
  | [], _ => rfl
  | s :: l, ψ => by
    rw [List.reverse_cons, runBack_append]
    show hop S s.axis (-(s.size : ℤ))
        (runBack S l.reverse (run S l (hop S s.axis (s.size : ℤ) ψ))) = ψ
    rw [runBack_reverse S l]
    simp [hop_hop, hop_zero]

/-- The frame reads the same forward and backward. -/
theorem frame_reverse : ∀ r : Fin 3, (frame r).reverse = frame r := by decide

/-- **Travel is undone by its mirror image.** -/
theorem travel_mirror_travel (S : Spin V) (r : Fin 3) (ψ : Site → V) :
    mirror (run S (frame r) (mirror (run S (frame r) ψ))) = ψ := by
  rw [run_mirror, mirror_mirror]
  have h := runBack_reverse S (frame r) ψ
  rwa [frame_reverse] at h

theorem travel_mirror_travel' (S : Spin V) (r : Fin 3) (φ : Site → V) :
    run S (frame r) (mirror (run S (frame r) (mirror φ))) = φ := by
  have h := congrArg mirror (travel_mirror_travel S r (mirror φ))
  rwa [mirror_mirror, mirror_mirror] at h

/-- A map of the states, seen in the mirror. -/
def mirrored (f : (Site → V) → (Site → V)) (ψ : Site → V) : Site → V :=
  mirror (f (mirror ψ))

/-- The frame of matter: travel, then read. -/
def travelThenRead (S : Spin V) (r : Fin 3) (R : (Site → V) → (Site → V))
    (ψ : Site → V) : Site → V :=
  R (run S (frame r) ψ)

/-- The other order: read, then travel. -/
def readThenTravel (S : Spin V) (r : Fin 3) (R : (Site → V) → (Site → V))
    (ψ : Site → V) : Site → V :=
  run S (frame r) (R ψ)

/-- **The frame read backward is the mirror walk.** The inverse of
    travel-then-read is the mirror image of read-then-travel, the read being the
    same read run backward. -/
theorem frame_read_backward (S : Spin V) (r : Fin 3) (R : Equiv.Perm (Site → V)) :
    (∀ ψ, mirrored (readThenTravel S r (mirrored ⇑R.symm)) (travelThenRead S r ⇑R ψ) = ψ) ∧
    (∀ ψ, travelThenRead S r ⇑R (mirrored (readThenTravel S r (mirrored ⇑R.symm)) ψ) = ψ) := by
  constructor
  · intro ψ
    simp only [mirrored, readThenTravel, travelThenRead, mirror_mirror, Equiv.symm_apply_apply]
    exact travel_mirror_travel S r ψ
  · intro ψ
    simp only [mirrored, readThenTravel, travelThenRead, mirror_mirror]
    rw [travel_mirror_travel' S r]
    exact R.apply_symm_apply ψ

/-- The two-sector form: when travel and read are each their own adjoint, the
    adjoint of read-after-travel is travel-after-read
    (`conformance/omega/FRAME_DERIVE1_RESULTS.md`, part A). It is
    `CIRISHolon.Locks.frame_reversed` with the adjoint as the order-reversing map;
    for the class read on vectors it is `CIRISHolon.Read.read_order`. -/
theorem adjoint_of_travel_then_read {A : Type} [Mul A] [StarMul A] (T R : A)
    (hT : star T = T) (hR : star R = R) : star (R * T) = T * R :=
  CIRISHolon.Locks.frame_reversed star (fun a b => star_mul a b) T R hT hR

/-! ### The adjoint form of the two-sector read (paper 6, Prop. p:adj) -/

/-- `σ = 2 √(p (1 - p))`. -/
noncomputable def adjSigma (p : ℝ) : ℝ := 2 * Real.sqrt (p * (1 - p))
/-- `v = (σ, -σ, γ)`, `γ = 2 p - 1`. -/
noncomputable def adjV (p : ℝ) : Fin 3 → ℝ := ![adjSigma p, -adjSigma p, 2 * p - 1]
/-- `u = (σ / 2, -σ / 2, γ)`. -/
noncomputable def adjU (p : ℝ) : Fin 3 → ℝ := ![adjSigma p / 2, -adjSigma p / 2, 2 * p - 1]
/-- The metric `G = diag(1, 1, 2)`. -/
def adjG : Matrix (Fin 3) (Fin 3) ℝ := Matrix.diagonal ![1, 1, 2]
/-- The read `R(λ) = 1 + (e^{-λ} - 1) v uᵀ`. -/
noncomputable def adjR (p l : ℝ) : Matrix (Fin 3) (Fin 3) ℝ :=
  1 + (Real.exp (-l) - 1) • Matrix.vecMulVec (adjV p) (adjU p)

theorem adjSigma_sq (p : ℝ) (h0 : 0 ≤ p) (h1 : p ≤ 1) : adjSigma p ^ 2 = 4 * (p * (1 - p)) := by
  rw [adjSigma, mul_pow, Real.sq_sqrt (mul_nonneg h0 (by linarith))]
  norm_num

/-- (a) `uᵀ v = 1`. -/
theorem adj_uv (p : ℝ) (h0 : 0 ≤ p) (h1 : p ≤ 1) :
    Matrix.dotProduct (adjU p) (adjV p) = 1 := by
  have hs := adjSigma_sq p h0 h1
  simp only [Matrix.dotProduct, Fin.sum_univ_three, adjU, adjV, Matrix.cons_val_zero,
    Matrix.cons_val_one, Matrix.head_cons, Matrix.cons_val_two, Matrix.tail_cons]
  linear_combination hs

/-- `v uᵀ` is idempotent when `uᵀ v = 1`. -/
theorem vecMulVec_mul_self {n : ℕ} (v u : Fin n → ℝ) :
    Matrix.vecMulVec v u * Matrix.vecMulVec v u = Matrix.dotProduct u v • Matrix.vecMulVec v u := by
  ext i j
  simp only [Matrix.mul_apply, Matrix.vecMulVec_apply, Matrix.smul_apply, smul_eq_mul,
    Matrix.dotProduct, Finset.sum_mul]
  exact Finset.sum_congr rfl (fun k _ => by ring)

/-- (a) The reads compose: `R(λ) R(μ) = R(λ + μ)`, and `R(0) = 1`. -/
theorem adjR_mul (p : ℝ) (h0 : 0 ≤ p) (h1 : p ≤ 1) (l m : ℝ) :
    adjR p l * adjR p m = adjR p (l + m) := by
  have hM : Matrix.vecMulVec (adjV p) (adjU p) * Matrix.vecMulVec (adjV p) (adjU p)
      = Matrix.vecMulVec (adjV p) (adjU p) := by
    rw [vecMulVec_mul_self, adj_uv p h0 h1, one_smul]
  simp only [adjR, add_mul, mul_add, one_mul, mul_one, Matrix.smul_mul, Matrix.mul_smul, hM,
    smul_smul]
  rw [neg_add, Real.exp_add, add_assoc, ← add_smul, ← add_smul]
  congr 1
  congr 1
  ring

theorem adjR_zero (p : ℝ) : adjR p 0 = 1 := by
  simp [adjR]

/-- (b) `G v = 2 u`. -/
theorem adj_Gv (p : ℝ) : adjG.mulVec (adjV p) = (2 : ℝ) • adjU p := by
  ext i
  fin_cases i <;> simp [adjG, adjV, adjU, Matrix.mulVec_diagonal] <;> ring

/-- (b) `R(λ)` is `G`-self-adjoint: `Rᵀ G = G R`. -/
theorem adjR_self_adjoint (p l : ℝ) : Matrix.transpose (adjR p l) * adjG = adjG * adjR p l := by
  ext i j
  fin_cases i <;> fin_cases j <;>
    simp [adjR, adjG, adjV, adjU, Matrix.mul_apply, Fin.sum_univ_three, Matrix.diagonal,
      Matrix.one_apply, Matrix.vecMulVec_apply] <;> ring

/-- (d) The count `t(y) = A + B` is kept by every read. -/
theorem adjR_keeps_count (p l : ℝ) (y : Fin 3 → ℝ) :
    (adjR p l).mulVec y 0 + (adjR p l).mulVec y 1 = y 0 + y 1 := by
  simp [adjR, adjV, adjU, Matrix.mulVec, Matrix.dotProduct, Fin.sum_univ_three,
    Matrix.add_apply, Matrix.one_apply, Matrix.vecMulVec_apply]
  ring

/-- (d) The read fixes every `y` with `uᵀ y = 0`, in particular `y = 0`. -/
theorem adjR_fixes (p l : ℝ) (y : Fin 3 → ℝ) (hy : Matrix.dotProduct (adjU p) y = 0) :
    (adjR p l).mulVec y = y := by
  have hM : (Matrix.vecMulVec (adjV p) (adjU p)).mulVec y
      = fun i => adjV p i * Matrix.dotProduct (adjU p) y := by
    ext i
    simp [Matrix.mulVec, Matrix.vecMulVec_apply, Matrix.dotProduct, Finset.mul_sum, mul_assoc]
  rw [adjR, Matrix.add_mulVec, Matrix.one_mulVec, Matrix.smul_mulVec_assoc, hM, hy]
  ext i
  simp

/-- What anyone can observe: every particle has an antiparticle.
What is proved here: the travel of a frame is undone by its own mirror image, so
the inverse of travel-then-read is the mirror image of read-then-travel, on both
sides, for every spin rule and every invertible read; and for self-adjoint steps
the adjoint of read-after-travel is travel-after-read.
The number, measured: the engine's antimatter frame equals the adjoint of its
matter frame to `1.1e-19` (record: `conformance/omega/FRAME_DERIVE1_RESULTS.md`).
Which order antimatter takes is forced by CPT: with each step's generator and
the bath's state CPT-invariant, the antiparticle's frame is the same read taken
before the travel (`CIRISHolon.Locks.antiparticle_frame`), and the two-sector
walk built that way reproduces the record to `1.6e-9`
(`conformance/omega/ANTIPARTICLE_FRAME1_RUN.md`). -/
def Step4 : Prop :=
  (∀ (V : Type) [AddCommGroup V] (S : Spin V) (r : Fin 3) (R : Equiv.Perm (Site → V)),
    (∀ ψ, mirrored (readThenTravel S r (mirrored ⇑R.symm)) (travelThenRead S r ⇑R ψ) = ψ) ∧
    (∀ ψ, travelThenRead S r ⇑R (mirrored (readThenTravel S r (mirrored ⇑R.symm)) ψ) = ψ)) ∧
  (∀ (A : Type) [Mul A] [StarMul A] (T R : A),
    star T = T → star R = R → star (R * T) = T * R)

theorem step4_frame_read_backward : Step4 :=
  ⟨fun _ _ S r R => frame_read_backward S r R,
    fun _ _ _ T R hT hR => adjoint_of_travel_then_read T R hT hR⟩

/-! ## Step 5. There is more matter than antimatter. -/

/-- The matter sector: each frame is a travel and then a read. -/
def matterRun {Y : Type} (E Rd : ℕ → Y → Y) (y0 : Y) : ℕ → Y
  | 0 => y0
  | n + 1 => Rd n (E n (matterRun E Rd y0 n))

/-- The antimatter sector: each frame is a read and then a travel. -/
def antiRun {Y : Type} (E Rd : ℕ → Y → Y) (y0 : Y) : ℕ → Y
  | 0 => y0
  | n + 1 => E n (Rd n (antiRun E Rd y0 n))

/-- **The two sectors sit one frame apart.** Matter with reads `Rd` is
    antimatter with the reads shifted one frame, read once more. -/
theorem one_frame_apart {Y : Type} (E Rd Rs : ℕ → Y → Y) (y0 : Y)
    (h0 : Rs 0 y0 = y0) (hs : ∀ n, Rs (n + 1) = Rd n) :
    ∀ n, Rs n (antiRun E Rs y0 n) = matterRun E Rd y0 n
  | 0 => h0
  | n + 1 => by
    show Rs (n + 1) (E n (Rs n (antiRun E Rs y0 n))) = Rd n (E n (matterRun E Rd y0 n))
    rw [one_frame_apart E Rd Rs y0 h0 hs n, hs n]

/-- The counts of the two sectors agree when the reads are one frame apart. -/
theorem shifted_reads_same_count {Y Z : Type} (E Rd Rs : ℕ → Y → Y) (y0 : Y) (tr : Y → Z)
    (h0 : Rs 0 y0 = y0) (hs : ∀ n, Rs (n + 1) = Rd n) (htr : ∀ n y, tr (Rs n y) = tr y)
    (n : ℕ) : tr (matterRun E Rd y0 n) = tr (antiRun E Rs y0 n) := by
  rw [← one_frame_apart E Rd Rs y0 h0 hs n, htr]

/-- **No change, no matter.** With a read that does not change from frame to
    frame, the two sectors hold the same count at every frame. -/
theorem no_change_no_matter {Y Z : Type} (E : ℕ → Y → Y) (R : Y → Y) (y0 : Y) (tr : Y → Z)
    (h0 : R y0 = y0) (htr : ∀ y, tr (R y) = tr y) (n : ℕ) :
    tr (matterRun E (fun _ => R) y0 n) = tr (antiRun E (fun _ => R) y0 n) :=
  shifted_reads_same_count E (fun _ => R) (fun _ => R) y0 tr h0 (fun _ => rfl)
    (fun _ y => htr y) n

/-! ### The ladder rescaling and the net's linearity (paper 6, Cor. c:geo, Prop. p:lin) -/

/-- Two runs whose reads agree on the first `n` frames agree at frame `n`. -/
theorem matterRun_congr {Y : Type} (E Rd Rd' : ℕ → Y → Y) (y0 : Y) (n : ℕ)
    (h : ∀ k, k < n → Rd k = Rd' k) : matterRun E Rd y0 n = matterRun E Rd' y0 n := by
  induction n with
  | zero => rfl
  | succ n ih =>
    show Rd n (E n (matterRun E Rd y0 n)) = Rd' n (E n (matterRun E Rd' y0 n))
    rw [ih (fun k hk => h k (Nat.lt_succ_of_lt hk)), h n (Nat.lt_succ_self n)]

/-- **The ladder rescaling** (paper 6, Cor. c:geo). Reads `Rf λ` that keep the count `t`,
    widths `h`, rate `κ`, and the first read fixing the start. (a) The read-first run with
    widths `h₀, h₁, …` and the travel-first run with widths `h₁, h₂, …` hold the same count.
    (b) If the widths grow by `q` over the first `N` frames, `h (k + 1) = q h k` for
    `k + 2 ≤ N`, the read-first run at rate `κ` and the travel-first run at rate `q κ` hold
    the same count at frame `N`. (c) Equal widths: the two orders hold the same count. -/
theorem ladder_rescaling {Y Z : Type} (E : ℕ → Y → Y) (Rf : ℝ → Y → Y) (t : Y → Z)
    (κ : ℝ) (h : ℕ → ℝ) (y0 : Y) (hfix : Rf (κ * h 0) y0 = y0)
    (hkeep : ∀ l y, t (Rf l y) = t y) :
    (∀ n, t (antiRun E (fun k => Rf (κ * h k)) y0 n)
        = t (matterRun E (fun k => Rf (κ * h (k + 1))) y0 n)) ∧
    (∀ (q : ℝ) (N : ℕ), (∀ k, k + 2 ≤ N → h (k + 1) = q * h k) →
      t (antiRun E (fun k => Rf (κ * h k)) y0 N)
        = t (matterRun E (fun k => Rf (q * κ * h k)) y0 N)) ∧
    (∀ N, (∀ k, k + 2 ≤ N → h (k + 1) = h k) →
      t (antiRun E (fun k => Rf (κ * h k)) y0 N)
        = t (matterRun E (fun k => Rf (κ * h k)) y0 N)) := by
  have ha : ∀ n, t (antiRun E (fun k => Rf (κ * h k)) y0 n)
      = t (matterRun E (fun k => Rf (κ * h (k + 1))) y0 n) := fun n =>
    (shifted_reads_same_count E (fun k => Rf (κ * h (k + 1))) (fun k => Rf (κ * h k)) y0 t
      hfix (fun _ => rfl) (fun _ y => hkeep _ y) n).symm
  have hb : ∀ (q : ℝ) (N : ℕ), (∀ k, k + 2 ≤ N → h (k + 1) = q * h k) →
      t (antiRun E (fun k => Rf (κ * h k)) y0 N)
        = t (matterRun E (fun k => Rf (q * κ * h k)) y0 N) := by
    intro q N hq
    rw [ha N]
    cases N with
    | zero => rfl
    | succ m =>
      show t (Rf _ (E m (matterRun E _ y0 m))) = t (Rf _ (E m (matterRun E _ y0 m)))
      rw [hkeep, hkeep]
      congr 2
      apply matterRun_congr
      intro k hk
      show Rf (κ * h (k + 1)) = Rf (q * κ * h k)
      rw [hq k (by omega)]
      ring_nf
  refine ⟨ha, hb, fun N hN => ?_⟩
  have := hb 1 N (fun k hk => by rw [hN k hk, one_mul])
  simpa using this

/-- The maps `f k, f (k + 1), …, f (n - 1)` applied in order. -/
def chain {Y : Type} (f : ℕ → Y → Y) (k : ℕ) : ℕ → Y → Y
  | 0, y => y
  | n + 1, y => if k ≤ n then f n (chain f k n y) else y

theorem chain_le {Y : Type} (f : ℕ → Y → Y) (k : ℕ) :
    ∀ n y, n ≤ k → chain f k n y = y
  | 0, _, _ => rfl
  | n + 1, y, hn => by
    show (if k ≤ n then f n (chain f k n y) else y) = y
    rw [if_neg (by omega)]

theorem chain_succ {Y : Type} (f : ℕ → Y → Y) (k n : ℕ) (y : Y) (hk : k ≤ n) :
    chain f k (n + 1) y = f n (chain f k n y) := by
  show (if k ≤ n then f n (chain f k n y) else y) = _
  rw [if_pos hk]

section NetLinear

variable {Y : Type} [AddCommGroup Y] [Module ℝ Y]

/-- The travel-first run with affine travels `E_k y = L_k y + s_k e₁`, linear reads `R_k`,
    from `0`, is `Σ_k s_k R_{n-1} L_{n-1} ⋯ R_{k+1} L_{k+1} R_k e₁`. -/
theorem matterRun_affine (L R : ℕ → Y →ₗ[ℝ] Y) (s : ℕ → ℝ) (e₁ : Y) (n : ℕ) :
    matterRun (fun k y => L k y + s k • e₁) (fun k => R k) 0 n
      = ∑ k ∈ Finset.range n, s k • chain (fun j y => R j (L j y)) (k + 1) n (R k e₁) := by
  induction n with
  | zero => simp [matterRun]
  | succ n ih =>
    show R n (L n (matterRun _ _ 0 n) + s n • e₁) = _
    rw [ih, Finset.sum_range_succ, chain_le _ _ _ _ (le_refl _), map_add, map_sum, map_sum,
      map_smul]
    congr 1
    refine Finset.sum_congr rfl (fun k hk => ?_)
    have hk' : k + 1 ≤ n := Nat.succ_le_of_lt (Finset.mem_range.mp hk)
    rw [map_smul, map_smul, chain_succ _ _ _ _ hk']

/-- The read-first run from `0` is `Σ_k s_k L_{n-1} R_{n-1} ⋯ L_{k+1} R_{k+1} e₁`. -/
theorem antiRun_affine (L R : ℕ → Y →ₗ[ℝ] Y) (s : ℕ → ℝ) (e₁ : Y) (n : ℕ) :
    antiRun (fun k y => L k y + s k • e₁) (fun k => R k) 0 n
      = ∑ k ∈ Finset.range n, s k • chain (fun j y => L j (R j y)) (k + 1) n e₁ := by
  induction n with
  | zero => simp [antiRun]
  | succ n ih =>
    show L n (R n (antiRun _ _ 0 n)) + s n • e₁ = _
    rw [ih, Finset.sum_range_succ, chain_le _ _ _ _ (le_refl _), map_sum, map_sum]
    congr 1
    refine Finset.sum_congr rfl (fun k hk => ?_)
    have hk' : k + 1 ≤ n := Nat.succ_le_of_lt (Finset.mem_range.mp hk)
    rw [map_smul, map_smul, chain_succ _ _ _ _ hk']

/-- **The net is linear in the source history** (paper 6, Prop. p:lin). With affine travels,
    linear reads and a linear count `t`, from `0`, the travel-first minus read-first count
    at frame `N` is `Σ_k s_k ν_k`, with the kernel `ν_k` built from the reads, the linear
    parts and the frames alone; and if `Σ s_k = 0` it is `Σ s_k (ν_k - ν̄)` for any `ν̄`. -/
theorem net_linear (L R : ℕ → Y →ₗ[ℝ] Y) (s : ℕ → ℝ) (e₁ : Y) (t : Y →ₗ[ℝ] ℝ) (N : ℕ) :
    let ν : ℕ → ℝ := fun k => t (chain (fun j y => R j (L j y)) (k + 1) N (R k e₁))
      - t (chain (fun j y => L j (R j y)) (k + 1) N e₁)
    (t (matterRun (fun k y => L k y + s k • e₁) (fun k => R k) 0 N)
        - t (antiRun (fun k y => L k y + s k • e₁) (fun k => R k) 0 N)
      = ∑ k ∈ Finset.range N, s k * ν k) ∧
    (∀ νbar : ℝ, (∑ k ∈ Finset.range N, s k) = 0 →
      t (matterRun (fun k y => L k y + s k • e₁) (fun k => R k) 0 N)
        - t (antiRun (fun k y => L k y + s k • e₁) (fun k => R k) 0 N)
      = ∑ k ∈ Finset.range N, s k * (ν k - νbar)) := by
  intro ν
  have h : t (matterRun (fun k y => L k y + s k • e₁) (fun k => R k) 0 N)
        - t (antiRun (fun k y => L k y + s k • e₁) (fun k => R k) 0 N)
      = ∑ k ∈ Finset.range N, s k * ν k := by
    rw [matterRun_affine, antiRun_affine, map_sum, map_sum, ← Finset.sum_sub_distrib]
    refine Finset.sum_congr rfl (fun k _ => ?_)
    simp only [map_smul, smul_eq_mul, ν]
    ring
  refine ⟨h, fun νbar hs => ?_⟩
  rw [h]
  have : ∑ k ∈ Finset.range N, s k * (ν k - νbar)
      = ∑ k ∈ Finset.range N, s k * ν k - (∑ k ∈ Finset.range N, s k) * νbar := by
    rw [Finset.sum_mul, ← Finset.sum_sub_distrib]
    exact Finset.sum_congr rfl (fun k _ => by ring)
  rw [this, hs, zero_mul, sub_zero]

end NetLinear

/-- The travel of frame number `n` of the walk. -/
def walkFrame (S : Spin V) (n : ℕ) : (Site → V) → (Site → V) := run S (frame (frameOf n))

/-- What anyone can observe: there is more matter than antimatter.
What is proved here: on the walk, with any spin rule, a read that keeps the
count and the empty state, and reads that do not change from frame to frame, the
matter sector and the antimatter sector hold the same count at every frame, so
the excess is exactly zero; and with changing reads the two sectors are the same
walk with the reads one frame apart.
The number, measured: with every read width set to the mean the net per decay is
`0.0`, and with the widths reversed it changes sign, `-4.390388e-9` against
`+3.602721e-5` (record: `conformance/omega/FRAME_DERIVE1_RESULTS.md`, A4 and
A5). The size of the excess for a changing read has been read since: the
fixed-duration law (`conformance/baryo/overshoot1/CONST_TAU_WALK.md`), its
second-order remainder (`FRAMES_256_RESULTS.md` there), and the starting state
(`conformance/omega/FIRST_HEAT1_RESULTS.md`, `FIRST_HEAT1_AMEND1_RESULTS.md`,
`FIRST_HEAT2_RESULTS.md`); paper 6 collects them. -/
def Step5 : Prop :=
  ∀ (V : Type) [AddCommGroup V] (S : Spin V) (Z : Type) (tr : (Site → V) → Z)
    (ψ0 : Site → V),
    (∀ (R : (Site → V) → (Site → V)), R ψ0 = ψ0 → (∀ ψ, tr (R ψ) = tr ψ) →
      ∀ n, tr (matterRun (walkFrame S) (fun _ => R) ψ0 n)
        = tr (antiRun (walkFrame S) (fun _ => R) ψ0 n)) ∧
    (∀ (Rd Rs : ℕ → (Site → V) → (Site → V)), Rs 0 ψ0 = ψ0 → (∀ n, Rs (n + 1) = Rd n) →
      (∀ n ψ, tr (Rs n ψ) = tr ψ) →
      ∀ n, tr (matterRun (walkFrame S) Rd ψ0 n) = tr (antiRun (walkFrame S) Rs ψ0 n))

theorem step5_no_change_no_matter : Step5 := by
  intro V _ S Z tr ψ0
  exact ⟨fun R h0 htr n => no_change_no_matter (walkFrame S) R ψ0 tr h0 htr n,
    fun Rd Rs h0 hs htr n => shifted_reads_same_count (walkFrame S) Rd Rs ψ0 tr h0 hs htr n⟩

/-! ## Step 6. Matter comes in one fixed set of particles, repeated. -/

/-- A word of five bits. The first three say which of the beat's three frames
    come before the read: a start phase and a count, the start phase recorded
    exactly when the count is 1 or 2 (paper 5; colour is the one frame after the
    read, anticolour the one frame before it, and the start phase matches each,
    with a shift of one for the colour). The
    fourth is the beat bit. The fifth is the beat read against the quasi-energy
    of the walk's node (`CIRISHolon.Forced.forced_iff`): the parity is the walk's
    identity between a corner's parity and its quasi-energy, and it carries the
    weak isospin with the fourth. `true` is the sign plus. The record (`FRAME_SIXTEEN1_RESULTS.md`) counts `j = 3 - stepCount`,
    so the record and this file call opposite bits "before the read"; the
    charges agree. -/
abbrev Word := Bool × Bool × Bool × Bool × Bool

/-- A bit as a sign. -/
def sg (b : Bool) : ℤ := if b then 1 else -1

/-- The one parity: an even number of minus signs. -/
abbrev Allowed (w : Word) : Prop :=
  sg w.1 * sg w.2.1 * sg w.2.2.1 * sg w.2.2.2.1 * sg w.2.2.2.2 = 1

/-- How many of the three frames come before the read (paper 5's `m`; the
    record's `j` is `3 - stepCount`). -/
def stepCount (w : Word) : ℕ := w.1.toNat + w.2.1.toNat + w.2.2.1.toNat

/-- The sum of the three step signs. -/
def stepSum (w : Word) : ℤ := sg w.1 + sg w.2.1 + sg w.2.2.1

/-- Six times the electric charge: `Q = w1 + (s1 + s2 + s3)/3` with signs of a
    half (`conformance/omega/FRAME_SIXTEEN1_RESULTS.md`, S2). In bits this is
    `b + m/3 - 1`, the read time minus one beat: the charge of Baez and Huerta's code
    (their Table 4; written as a formula by Hamilton and McMaken, eq. 5) with
    each colour bit complemented, the `-1` a centring (paper 5, Props. 2 and 5).
    The record's S1 writes it `b - j/3` with `j = 3 - stepCount`. -/
def charge6 (w : Word) : ℤ := 3 * sg w.2.2.2.1 + stepSum w

/-- Four times the weak isospin: `T3 = (w1 - w2)/2`. -/
def isospin4 (w : Word) : ℤ := sg w.2.2.2.1 - sg w.2.2.2.2

/-- Twelve times the hypercharge: `Y = Q - T3`. -/
def hyper12 (w : Word) : ℤ := 3 * sg w.2.2.2.1 + 3 * sg w.2.2.2.2 + 2 * stepSum w

set_option maxRecDepth 100000 in
set_option maxHeartbeats 4000000 in
/-- **Sixteen.** Five signs with one parity. -/
theorem sixteen_words : Fintype.card {w : Word // Allowed w} = 16 := by decide

set_option maxRecDepth 100000 in
set_option maxHeartbeats 4000000 in
/-- For each beat sign the allowed words number 1, 3, 3, 1 by step count: the
    leptons are single and the quarks come in three. -/
theorem one_three_three_one :
    ∀ (b : Bool) (j : Fin 4),
      (Finset.univ.filter
        (fun w : Word => Allowed w ∧ w.2.2.2.1 = b ∧ stepCount w = j.val)).card
        = Nat.choose 3 j.val := by
  decide

set_option maxRecDepth 100000 in
set_option maxHeartbeats 4000000 in
/-- The sums of the charge, of the hypercharge, of its cube, of the hypercharge
    over the doublets and over the coloured words are all exactly zero. -/
theorem charge_sums_vanish :
    (∑ w ∈ Finset.univ.filter (fun w : Word => Allowed w), charge6 w) = 0 ∧
    (∑ w ∈ Finset.univ.filter (fun w : Word => Allowed w), hyper12 w) = 0 ∧
    (∑ w ∈ Finset.univ.filter (fun w : Word => Allowed w), hyper12 w ^ 3) = 0 ∧
    (∑ w ∈ Finset.univ.filter (fun w : Word => Allowed w ∧ isospin4 w ≠ 0), hyper12 w) = 0 ∧
    (∑ w ∈ Finset.univ.filter
      (fun w : Word => Allowed w ∧ stepCount w ≠ 0 ∧ stepCount w ≠ 3), hyper12 w) = 0 := by
  decide

set_option maxRecDepth 100000 in
set_option maxHeartbeats 4000000 in
/-- **The two anomaly conditions without the hypercharge** (paper 5, Thm. t:gen (c), (A5) and
    (A6)). (A5): as many allowed words in the colour `3` (step count 2) as in `3̄` (step
    count 1), six each. (A6): the weak doublets are the eight allowed words with isospin,
    four doublets of two, an even number. -/
theorem anomalies_A5_A6 :
    (Finset.univ.filter (fun w : Word => Allowed w ∧ stepCount w = 2)).card = 6 ∧
    (Finset.univ.filter (fun w : Word => Allowed w ∧ stepCount w = 1)).card = 6 ∧
    (Finset.univ.filter (fun w : Word => Allowed w ∧ isospin4 w ≠ 0)).card = 2 * 4 ∧
    Even 4 := by
  refine ⟨by decide, by decide, by decide, ⟨2, rfl⟩⟩

/-- Every bit flipped. -/
def flipWord (w : Word) : Word := (!w.1, !w.2.1, !w.2.2.1, !w.2.2.2.1, !w.2.2.2.2)

set_option maxRecDepth 100000 in
set_option maxHeartbeats 4000000 in
/-- **The other parity carries the conjugate generation** (paper 5, Prop. p:odd). Flipping
    every bit maps the allowed words onto the words of the other parity, negates the charge,
    the weak isospin and the hypercharge, and sends the step count `m` to `3 - m`
    (`3 ↔ 3̄`). -/
theorem other_parity :
    (∀ w : Word, Allowed (flipWord w) ↔ ¬ Allowed w) ∧
    (∀ w : Word, charge6 (flipWord w) = -charge6 w ∧ isospin4 (flipWord w) = -isospin4 w ∧
      hyper12 (flipWord w) = -hyper12 w ∧ stepCount (flipWord w) = 3 - stepCount w) := by
  refine ⟨by decide, by decide⟩

/-- What anyone can observe: matter comes in one fixed set of particles,
repeated.
What is proved here: five signs with one parity are exactly sixteen words; for
each beat sign they number 1, 3, 3, 1 by step count; and the sums of the charge,
the hypercharge, its cube, the hypercharge over the doublets and over the
coloured words are exactly zero.
The number, measured: the walk leaves excesses at `0, 1/3, 2/3, 1, 1, 4/3, 5/3,
2` of the unit, each within `0.02 %` (record:
`conformance/omega/FRAME_SIXTEEN1_RESULTS.md`); of 132 candidate sets searched, 4
are consistent (record: `conformance/unify/GROUP1_RESULTS.md`).
The reading is forced by the walk (`CIRISHolon.Forced`): the three step bits are
the corner bits of its eight nodes, the first weak bit is the beat, and of the
65,536 ways to set the second weak bit exactly one gives a generation
(`reading_forced`; record: `conformance/omega/SIXTEEN_FORCED1_RESULTS.md`). -/
def Step6 : Prop :=
  Fintype.card {w : Word // Allowed w} = 16 ∧
  (∀ (b : Bool) (j : Fin 4),
    (Finset.univ.filter
      (fun w : Word => Allowed w ∧ w.2.2.2.1 = b ∧ stepCount w = j.val)).card
      = Nat.choose 3 j.val) ∧
  ((∑ w ∈ Finset.univ.filter (fun w : Word => Allowed w), charge6 w) = 0 ∧
    (∑ w ∈ Finset.univ.filter (fun w : Word => Allowed w), hyper12 w) = 0 ∧
    (∑ w ∈ Finset.univ.filter (fun w : Word => Allowed w), hyper12 w ^ 3) = 0 ∧
    (∑ w ∈ Finset.univ.filter (fun w : Word => Allowed w ∧ isospin4 w ≠ 0), hyper12 w) = 0 ∧
    (∑ w ∈ Finset.univ.filter
      (fun w : Word => Allowed w ∧ stepCount w ≠ 0 ∧ stepCount w ≠ 3), hyper12 w) = 0)

theorem step6_sixteen : Step6 := ⟨sixteen_words, one_three_three_one, charge_sums_vanish⟩

/-! ## Step 7. Things last. -/

/-- A turn in three directions: a unit of the algebra of turns, four real
    parts. -/
@[ext] structure Turn where
  re : ℝ
  i : ℝ
  j : ℝ
  k : ℝ

/-- One turn after another. -/
def tmul (p q : Turn) : Turn :=
  ⟨p.re * q.re - p.i * q.i - p.j * q.j - p.k * q.k,
   p.re * q.i + p.i * q.re + p.j * q.k - p.k * q.j,
   p.re * q.j - p.i * q.k + p.j * q.re + p.k * q.i,
   p.re * q.k + p.i * q.j - p.j * q.i + p.k * q.re⟩

/-- The turn by angle `θ` about one axis. -/
def rot : Axis → ℝ → Turn
  | ⟨0, _⟩, θ => ⟨Real.cos θ, Real.sin θ, 0, 0⟩
  | ⟨1, _⟩, θ => ⟨Real.cos θ, 0, Real.sin θ, 0⟩
  | ⟨2, _⟩, θ => ⟨Real.cos θ, 0, 0, Real.sin θ⟩

theorem rot_zero (θ : ℝ) : rot 0 θ = ⟨Real.cos θ, Real.sin θ, 0, 0⟩ := rfl
theorem rot_one (θ : ℝ) : rot 1 θ = ⟨Real.cos θ, 0, Real.sin θ, 0⟩ := rfl
theorem rot_two (θ : ℝ) : rot 2 θ = ⟨Real.cos θ, 0, 0, Real.sin θ⟩ := rfl

/-- Turns about one axis add: on a wave, two hops along one axis are one hop of
    the summed size. -/
theorem rot_add : ∀ (a : Axis) (x y : ℝ), tmul (rot a x) (rot a y) = rot a (x + y)
  | ⟨0, _⟩, x, y => by
    ext <;> simp only [rot, tmul, Real.cos_add, Real.sin_add] <;> ring
  | ⟨1, _⟩, x, y => by
    ext <;> simp only [rot, tmul, Real.cos_add, Real.sin_add] <;> ring
  | ⟨2, _⟩, x, y => by
    ext <;> simp only [rot, tmul, Real.cos_add, Real.sin_add] <;> ring

/-- A sub-step on a wave of momentum `h` per half-cell: a turn about its axis by
    its size times the momentum (`held_reads.rs`, `substeps`). -/
def waveSub (h : Axis → ℝ) : SubStep → Turn
  | ⟨a, n⟩ => rot a ((n : ℝ) * h a)

/-- A walk on a wave: the turns of its sub-steps, the newest on the left. -/
def wave (h : Axis → ℝ) : List SubStep → Turn
  | [] => ⟨1, 0, 0, 0⟩
  | s :: l => tmul (wave h l) (waveSub h s)

/-- The cosine of the frame's phase, for momenta per cell. -/
def frameCos (k0 k1 k2 : ℝ) : ℝ := Real.cos k0 * Real.cos k1 * Real.cos k2

theorem wave_frame_zero (h : Axis → ℝ) :
    (wave h (frame 0)).re = frameCos (2 * h 0) (2 * h 1) (2 * h 2) := by
  simp only [frame_zero, wave, waveSub, rot_zero, rot_one, rot_two, tmul, frameCos,
    Nat.cast_one, Nat.cast_ofNat, one_mul, Real.cos_two_mul', Real.sin_two_mul]
  ring

theorem wave_frame_one (h : Axis → ℝ) :
    (wave h (frame 1)).re = frameCos (2 * h 0) (2 * h 1) (2 * h 2) := by
  simp only [frame_one, wave, waveSub, rot_zero, rot_one, rot_two, tmul, frameCos,
    Nat.cast_one, Nat.cast_ofNat, one_mul, Real.cos_two_mul', Real.sin_two_mul]
  ring

theorem wave_frame_two (h : Axis → ℝ) :
    (wave h (frame 2)).re = frameCos (2 * h 0) (2 * h 1) (2 * h 2) := by
  simp only [frame_two, wave, waveSub, rot_zero, rot_one, rot_two, tmul, frameCos,
    Nat.cast_one, Nat.cast_ofNat, one_mul, Real.cos_two_mul', Real.sin_two_mul]
  ring

/-- **The frame's phase.** Each of the three frames turns a wave by a phase whose
    cosine is the product of the three cosines of its momenta. -/
theorem wave_frame_re (h : Axis → ℝ) :
    ∀ r : Fin 3, (wave h (frame r)).re = frameCos (2 * h 0) (2 * h 1) (2 * h 2)
  | ⟨0, _⟩ => wave_frame_zero h
  | ⟨1, _⟩ => wave_frame_one h
  | ⟨2, _⟩ => wave_frame_two h

/-- The phase a frame turns a wave by. -/
def phase (k0 k1 k2 : ℝ) : ℝ := Real.arccos (frameCos k0 k1 k2)

/-- A wave turned by `ω` each frame is back after `n` frames. -/
def Returns (ω : ℝ) (n : ℕ) : Prop := ∃ m : ℤ, (n : ℝ) * ω = (m : ℝ) * (2 * π)

/-- `P` is the first frame at which the wave is back. -/
def HasPeriod (ω : ℝ) (P : ℕ) : Prop :=
  0 < P ∧ Returns ω P ∧ ∀ n : ℕ, 0 < n → Returns ω n → P ≤ n

/-- A phase of one `P`-th of a turn has period exactly `P`. -/
theorem hasPeriod_of_turn (P : ℕ) (hP : 0 < P) (ω : ℝ) (h : ω * (P : ℝ) = 2 * π) :
    HasPeriod ω P := by
  refine ⟨hP, ⟨1, ?_⟩, ?_⟩
  · rw [Int.cast_one, one_mul, mul_comm (P : ℝ) ω]
    exact h
  · rintro n hn ⟨m, hm⟩
    have hpi : (2 * π : ℝ) ≠ 0 := by positivity
    have e : (n : ℝ) * (2 * π) = ((m * (P : ℤ) : ℤ) : ℝ) * (2 * π) := by
      calc (n : ℝ) * (2 * π) = (n : ℝ) * (ω * (P : ℝ)) := by rw [h]
        _ = ((n : ℝ) * ω) * (P : ℝ) := by ring
        _ = ((m : ℝ) * (2 * π)) * (P : ℝ) := by rw [hm]
        _ = ((m * (P : ℤ) : ℤ) : ℝ) * (2 * π) := by push_cast; ring
    have e2 : (n : ℝ) = ((m * (P : ℤ) : ℤ) : ℝ) := mul_right_cancel₀ hpi e
    have e3 : (n : ℤ) = m * (P : ℤ) := by exact_mod_cast e2
    have hd : (P : ℤ) ∣ (n : ℤ) := Dvd.intro m (by rw [e3]; ring)
    exact Nat.le_of_dvd hn (Int.natCast_dvd_natCast.mp hd)

/-- The momentum, per cell, of index `m` on the lattice of 32. -/
def lat (m : ℤ) : ℝ := 2 * π * (m : ℝ) / 32

theorem lat_zero : lat 0 = 0 := by simp [lat]
theorem lat_one : lat 1 = π / 16 := by simp only [lat]; push_cast; ring
theorem lat_two : lat 2 = π / 8 := by simp only [lat]; push_cast; ring
theorem lat_four : lat 4 = π / 4 := by simp only [lat]; push_cast; ring
theorem lat_eight : lat 8 = π / 2 := by simp only [lat]; push_cast; ring
theorem lat_twelve : lat 12 = 3 * π / 4 := by simp only [lat]; push_cast; ring
theorem lat_sixteen : lat 16 = π := by simp only [lat]; push_cast; ring

theorem sqrt_two_sq : Real.sqrt 2 ^ 2 = 2 := Real.sq_sqrt (by norm_num)

theorem sqrt_two_mul_self : Real.sqrt 2 * Real.sqrt 2 = 2 := Real.mul_self_sqrt (by norm_num)

theorem cos_three_quarter : Real.cos (3 * π / 4) = -(Real.sqrt 2 / 2) := by
  have h : 3 * π / 4 = π - π / 4 := by ring
  rw [h, Real.cos_pi_sub, Real.cos_pi_div_four]

theorem arccos_half : Real.arccos (1 / 2) = π / 3 := by
  rw [← Real.cos_pi_div_three]
  exact Real.arccos_cos (by positivity) (by linarith [Real.pi_pos])

theorem period_one : HasPeriod (phase (lat 0) (lat 0) (lat 0)) 1 := by
  have e : phase (lat 0) (lat 0) (lat 0) = 0 := by
    simp only [phase, frameCos, lat_zero, Real.cos_zero, mul_one, Real.arccos_one]
  rw [e]
  exact ⟨Nat.one_pos, ⟨0, by simp⟩, fun n hn _ => Nat.succ_le_of_lt hn⟩

theorem period_two : HasPeriod (phase (lat 16) (lat 0) (lat 0)) 2 := by
  have e : phase (lat 16) (lat 0) (lat 0) = π := by
    simp only [phase, frameCos, lat_sixteen, lat_zero, Real.cos_pi, Real.cos_zero, mul_one,
      Real.arccos_neg_one]
  rw [e]
  exact hasPeriod_of_turn 2 (by norm_num) π (by push_cast; ring)

theorem period_three : HasPeriod (phase (lat 4) (lat 12) (lat 0)) 3 := by
  have c : Real.cos (π / 4) * Real.cos (3 * π / 4) * Real.cos 0 = -(1 / 2) := by
    rw [Real.cos_pi_div_four, cos_three_quarter, Real.cos_zero]
    linear_combination (-1 / 4 : ℝ) * sqrt_two_mul_self
  have e : phase (lat 4) (lat 12) (lat 0) = π - π / 3 := by
    simp only [phase, frameCos, lat_four, lat_twelve, lat_zero]
    rw [c, Real.arccos_neg, arccos_half]
  rw [e]
  exact hasPeriod_of_turn 3 (by norm_num) (π - π / 3) (by push_cast; ring)

theorem period_four : HasPeriod (phase (lat 8) (lat 0) (lat 0)) 4 := by
  have e : phase (lat 8) (lat 0) (lat 0) = π / 2 := by
    simp only [phase, frameCos, lat_eight, lat_zero, Real.cos_pi_div_two, Real.cos_zero,
      mul_one, Real.arccos_zero]
  rw [e]
  exact hasPeriod_of_turn 4 (by norm_num) (π / 2) (by push_cast; ring)

theorem period_six : HasPeriod (phase (lat 4) (lat 4) (lat 0)) 6 := by
  have c : Real.cos (π / 4) * Real.cos (π / 4) * Real.cos 0 = 1 / 2 := by
    rw [Real.cos_pi_div_four, Real.cos_zero]
    linear_combination (1 / 4 : ℝ) * sqrt_two_mul_self
  have e : phase (lat 4) (lat 4) (lat 0) = π / 3 := by
    simp only [phase, frameCos, lat_four, lat_zero]
    rw [c, arccos_half]
  rw [e]
  exact hasPeriod_of_turn 6 (by norm_num) (π / 3) (by push_cast; ring)

theorem period_eight : HasPeriod (phase (lat 4) (lat 0) (lat 0)) 8 := by
  have e : phase (lat 4) (lat 0) (lat 0) = π / 4 := by
    simp only [phase, frameCos, lat_four, lat_zero, Real.cos_zero, mul_one]
    exact Real.arccos_cos (by positivity) (by linarith [Real.pi_pos])
  rw [e]
  exact hasPeriod_of_turn 8 (by norm_num) (π / 4) (by push_cast; ring)

theorem period_sixteen : HasPeriod (phase (lat 2) (lat 0) (lat 0)) 16 := by
  have e : phase (lat 2) (lat 0) (lat 0) = π / 8 := by
    simp only [phase, frameCos, lat_two, lat_zero, Real.cos_zero, mul_one]
    exact Real.arccos_cos (by positivity) (by linarith [Real.pi_pos])
  rw [e]
  exact hasPeriod_of_turn 16 (by norm_num) (π / 8) (by push_cast; ring)

theorem period_thirty_two : HasPeriod (phase (lat 1) (lat 0) (lat 0)) 32 := by
  have e : phase (lat 1) (lat 0) (lat 0) = π / 16 := by
    simp only [phase, frameCos, lat_one, lat_zero, Real.cos_zero, mul_one]
    exact Real.arccos_cos (by positivity) (by linarith [Real.pi_pos])
  rw [e]
  exact hasPeriod_of_turn 32 (by norm_num) (π / 16) (by push_cast; ring)

/-- **A returning pattern is its first frames and a counter.** -/
theorem counter {X : Type} (T : X → X) (P : ℕ) (x : X) (h : T^[P] x = x) (n : ℕ) :
    T^[n] x = T^[n % P] x :=
  (Function.IsPeriodicPt.iterate_mod_apply (f := T) (n := P) (x := x) h n).symm

/-- What anyone can observe: things last.
What is proved here: each of the three frames turns a wave by a phase whose
cosine is the product of the three cosines of its momenta; each of 1, 2, 3, 4,
6, 8, 16 and 32 frames is the exact return time of a named wave of the lattice
of 32; and on the beat of any spin rule a pattern that returns after `P` beats
is its first `P` beats and a counter.
The number, measured: of the lattice's 32,768 waves 6,208 return, with exactly
these eight return times, and 26,560 never do (record:
`conformance/omega/MASS_PERIOD1_RESULTS.md`, which reads that no other return
time occurs); a pattern that is not the walk's own costs `7.873 %` of itself per
beat to hold (record: `conformance/omega/HELD_READS1_RUN.txt`, gate G3). -/
def Step7 : Prop :=
  (∀ (h : Axis → ℝ) (r : Fin 3),
    (wave h (frame r)).re = frameCos (2 * h 0) (2 * h 1) (2 * h 2)) ∧
  HasPeriod (phase (lat 0) (lat 0) (lat 0)) 1 ∧
  HasPeriod (phase (lat 16) (lat 0) (lat 0)) 2 ∧
  HasPeriod (phase (lat 4) (lat 12) (lat 0)) 3 ∧
  HasPeriod (phase (lat 8) (lat 0) (lat 0)) 4 ∧
  HasPeriod (phase (lat 4) (lat 4) (lat 0)) 6 ∧
  HasPeriod (phase (lat 4) (lat 0) (lat 0)) 8 ∧
  HasPeriod (phase (lat 2) (lat 0) (lat 0)) 16 ∧
  HasPeriod (phase (lat 1) (lat 0) (lat 0)) 32 ∧
  (∀ (V : Type) [AddCommGroup V] (S : Spin V) (P : ℕ) (ψ : Site → V),
    (run S beat)^[P] ψ = ψ → ∀ n, (run S beat)^[n] ψ = (run S beat)^[n % P] ψ)

theorem step7_returns : Step7 :=
  ⟨wave_frame_re, period_one, period_two, period_three, period_four, period_six,
    period_eight, period_sixteen, period_thirty_two,
    fun _ _ S P ψ h n => counter (run S beat) P ψ h n⟩

/-! ## Step 8. Heavy things move slower than light. -/

/-- The speed of a wave along one axis, in cells per frame: `x` is its momentum
    on that axis and `c` the product of the cosines of the other two
    (`conformance/omega/PERIOD_SPEEDS1_STAKE.md`, gate G2). -/
def vel (x c : ℝ) : ℝ := Real.sin x * c / Real.sqrt (1 - (Real.cos x * c) ^ 2)

/-- **Speed is the slope of the phase.** `vel` is the derivative of the frame's
    phase in the momentum along the axis. -/
theorem vel_is_slope (x c : ℝ) (h : (Real.cos x * c) ^ 2 ≠ 1) :
    HasDerivAt (fun t => Real.arccos (Real.cos t * c)) (vel x c) x := by
  have h1 : Real.cos x * c ≠ -1 := by
    intro e
    apply h
    simp [e]
  have h2 : Real.cos x * c ≠ 1 := by
    intro e
    apply h
    simp [e]
  have hc : HasDerivAt (fun t => Real.cos t * c) (-Real.sin x * c) x :=
    (Real.hasDerivAt_cos x).mul_const c
  have hcomp : HasDerivAt (Real.arccos ∘ fun t => Real.cos t * c)
      (-(1 / Real.sqrt (1 - (Real.cos x * c) ^ 2)) * (-Real.sin x * c)) x :=
    HasDerivAt.comp x (Real.hasDerivAt_arccos h1 h2) hc
  have hv : vel x c = -(1 / Real.sqrt (1 - (Real.cos x * c) ^ 2)) * (-Real.sin x * c) := by
    unfold vel
    ring
  rw [hv]
  exact hcomp

theorem vel_sq (x c : ℝ) (h : 0 ≤ 1 - (Real.cos x * c) ^ 2) :
    vel x c ^ 2 = (1 - Real.cos x ^ 2) * c ^ 2 / (1 - (Real.cos x * c) ^ 2) := by
  unfold vel
  rw [div_pow, Real.sq_sqrt h, mul_pow, Real.sin_sq]

/-- **The speed of the patterns of period 3 and 6.** A wave with a quarter turn
    of the half-cell momentum on two axes and none or a half turn on the third
    moves at speed squared exactly `2/3`, with `1/3` along each of the two axes
    and nothing along the third. -/
theorem speed_three_six (x y z : ℝ) (hx : Real.cos x ^ 2 = 1 / 2)
    (hy : Real.cos y ^ 2 = 1 / 2) (hz : Real.cos z ^ 2 = 1) :
    vel x (Real.cos y * Real.cos z) ^ 2 = 1 / 3 ∧
    vel y (Real.cos x * Real.cos z) ^ 2 = 1 / 3 ∧
    vel z (Real.cos x * Real.cos y) ^ 2 = 0 ∧
    Real.sqrt (vel x (Real.cos y * Real.cos z) ^ 2 + vel y (Real.cos x * Real.cos z) ^ 2
      + vel z (Real.cos x * Real.cos y) ^ 2) = Real.sqrt (2 / 3) := by
  have e1 : (Real.cos x * (Real.cos y * Real.cos z)) ^ 2 = 1 / 4 := by
    rw [mul_pow, mul_pow, hx, hy, hz]
    norm_num
  have e2 : (Real.cos y * (Real.cos x * Real.cos z)) ^ 2 = 1 / 4 := by
    rw [mul_pow, mul_pow, hx, hy, hz]
    norm_num
  have e3 : (Real.cos z * (Real.cos x * Real.cos y)) ^ 2 = 1 / 4 := by
    rw [mul_pow, mul_pow, hx, hy, hz]
    norm_num
  have c1 : (Real.cos y * Real.cos z) ^ 2 = 1 / 2 := by
    rw [mul_pow, hy, hz]
    norm_num
  have c2 : (Real.cos x * Real.cos z) ^ 2 = 1 / 2 := by
    rw [mul_pow, hx, hz]
    norm_num
  have c3 : (Real.cos x * Real.cos y) ^ 2 = 1 / 4 := by
    rw [mul_pow, hx, hy]
    norm_num
  have v1 : vel x (Real.cos y * Real.cos z) ^ 2 = 1 / 3 := by
    rw [vel_sq x (Real.cos y * Real.cos z) (by rw [e1]; norm_num), e1, c1, hx]
    norm_num
  have v2 : vel y (Real.cos x * Real.cos z) ^ 2 = 1 / 3 := by
    rw [vel_sq y (Real.cos x * Real.cos z) (by rw [e2]; norm_num), e2, c2, hy]
    norm_num
  have v3 : vel z (Real.cos x * Real.cos y) ^ 2 = 0 := by
    rw [vel_sq z (Real.cos x * Real.cos y) (by rw [e3]; norm_num), e3, c3, hz]
    norm_num
  refine ⟨v1, v2, v3, ?_⟩
  rw [v1, v2, v3]
  norm_num

theorem cos_quarter_sq : Real.cos (π / 4) ^ 2 = 1 / 2 := by
  rw [Real.cos_pi_div_four, div_pow, sqrt_two_sq]
  norm_num

theorem cos_three_quarter_sq : Real.cos (3 * π / 4) ^ 2 = 1 / 2 := by
  rw [cos_three_quarter, neg_sq, div_pow, sqrt_two_sq]
  norm_num

theorem cos_zero_sq : Real.cos 0 ^ 2 = 1 := by
  rw [Real.cos_zero, one_pow]

/-- **The speed of an axis wave is light's.** -/
theorem vel_axis_sq (x : ℝ) (hx : Real.cos x ^ 2 ≠ 1) : vel x 1 ^ 2 = 1 := by
  have hle : Real.cos x ^ 2 ≤ 1 := Real.cos_sq_le_one x
  have hne : 1 - Real.cos x ^ 2 ≠ 0 := sub_ne_zero.mpr (Ne.symm hx)
  have h0 : 0 ≤ 1 - (Real.cos x * 1) ^ 2 := by
    rw [mul_one]
    linarith
  rw [vel_sq x 1 h0]
  simp only [mul_one, one_pow]
  exact div_self hne

/-- **An axis wave moves at speed exactly `1` whatever the sign of the other two cosines.**
    With `c = cos y cos z` and `c² = 1`, both `c = 1` (`vel_axis_sq`) and `c = -1`. -/
theorem vel_axis_sq_of_sq (x c : ℝ) (hx : Real.cos x ^ 2 ≠ 1) (hc : c ^ 2 = 1) :
    vel x c ^ 2 = 1 := by
  have hle : Real.cos x ^ 2 ≤ 1 := Real.cos_sq_le_one x
  have hne : 1 - Real.cos x ^ 2 ≠ 0 := sub_ne_zero.mpr (Ne.symm hx)
  have e : (Real.cos x * c) ^ 2 = Real.cos x ^ 2 := by rw [mul_pow, hc, mul_one]
  have h0 : 0 ≤ 1 - (Real.cos x * c) ^ 2 := by rw [e]; linarith
  rw [vel_sq x c h0, e, hc, mul_one]
  exact div_self hne

/-- The case the other two cosines multiply to `-1`. -/
theorem vel_axis_sq_neg (x : ℝ) (hx : Real.cos x ^ 2 ≠ 1) : vel x (-1) ^ 2 = 1 :=
  vel_axis_sq_of_sq x (-1) hx (by norm_num)

/-- What anyone can observe: heavy things move slower than light.
What is proved here: the speed of a wave along an axis is the slope of the
frame's phase in the momentum; the waves of period 3 and 6 of step 7 move at
speed squared exactly `2/3`, with `1/3` along each of two axes; an axis wave
moves at speed exactly `1`.
The number, measured: on the frame every pattern of period 3 or 6 moves at
`0.816497`, the square root of two thirds, and those of period 8, 16 and 32 at
light's speed; on the beat the slowest returning pattern moves at `0.255122`
(record: `conformance/omega/PERIOD_SPEEDS1_RESULTS.md`, which reads the beat). -/
def Step8 : Prop :=
  (∀ x c : ℝ, (Real.cos x * c) ^ 2 ≠ 1 →
    HasDerivAt (fun t => Real.arccos (Real.cos t * c)) (vel x c) x) ∧
  (∀ x y z : ℝ, Real.cos x ^ 2 = 1 / 2 → Real.cos y ^ 2 = 1 / 2 → Real.cos z ^ 2 = 1 →
    vel x (Real.cos y * Real.cos z) ^ 2 = 1 / 3 ∧
    vel y (Real.cos x * Real.cos z) ^ 2 = 1 / 3 ∧
    vel z (Real.cos x * Real.cos y) ^ 2 = 0 ∧
    Real.sqrt (vel x (Real.cos y * Real.cos z) ^ 2 + vel y (Real.cos x * Real.cos z) ^ 2
      + vel z (Real.cos x * Real.cos y) ^ 2) = Real.sqrt (2 / 3)) ∧
  (Real.cos (lat 4) ^ 2 = 1 / 2 ∧ Real.cos (lat 12) ^ 2 = 1 / 2 ∧ Real.cos (lat 0) ^ 2 = 1) ∧
  (∀ x : ℝ, Real.cos x ^ 2 ≠ 1 → vel x 1 ^ 2 = 1)

theorem step8_speeds : Step8 := by
  refine ⟨vel_is_slope, speed_three_six, ⟨?_, ?_, ?_⟩, vel_axis_sq⟩
  · rw [lat_four]
    exact cos_quarter_sq
  · rw [lat_twelve]
    exact cos_three_quarter_sq
  · rw [lat_zero]
    exact cos_zero_sq

/-- **The walk's speed is never more than light's.** The squares of the three
    velocity components, each the slope of the frame's phase along its axis, sum to
    at most one wherever the phase turns (`OffsetWalk.speed_bound`). -/
theorem walk_speed_le_one (k : Axis → ℝ)
    (h : (Real.cos (k 0) * Real.cos (k 1) * Real.cos (k 2)) ^ 2 ≠ 1) :
    vel (k 0) (Real.cos (k 1) * Real.cos (k 2)) ^ 2
      + vel (k 1) (Real.cos (k 0) * Real.cos (k 2)) ^ 2
      + vel (k 2) (Real.cos (k 0) * Real.cos (k 1)) ^ 2 ≤ 1 := by
  set c0 := Real.cos (k 0)
  set c1 := Real.cos (k 1)
  set c2 := Real.cos (k 2)
  have a0 : c0 ^ 2 ≤ 1 := Real.cos_sq_le_one _
  have a1 : c1 ^ 2 ≤ 1 := Real.cos_sq_le_one _
  have a2 : c2 ^ 2 ≤ 1 := Real.cos_sq_le_one _
  have hp : (c0 * c1 * c2) ^ 2 ≤ 1 := by
    have e : (c0 * c1 * c2) ^ 2 = c0 ^ 2 * c1 ^ 2 * c2 ^ 2 := by ring
    have h01 : c0 ^ 2 * c1 ^ 2 ≤ 1 := by
      nlinarith [mul_nonneg (sub_nonneg.2 a0) (sq_nonneg c1), sq_nonneg c0]
    rw [e]
    nlinarith [mul_nonneg (sub_nonneg.2 h01) (sq_nonneg c2), sq_nonneg c2]
  have d0 : (c0 * (c1 * c2)) ^ 2 = (c0 * c1 * c2) ^ 2 := by ring
  have d1 : (c1 * (c0 * c2)) ^ 2 = (c0 * c1 * c2) ^ 2 := by ring
  have d2 : (c2 * (c0 * c1)) ^ 2 = (c0 * c1 * c2) ^ 2 := by ring
  have hnn : 0 ≤ 1 - (c0 * c1 * c2) ^ 2 := by linarith
  rw [vel_sq _ _ (by rw [d0]; exact hnn), vel_sq _ _ (by rw [d1]; exact hnn),
    vel_sq _ _ (by rw [d2]; exact hnn), d0, d1, d2]
  have hb := OffsetWalk.speed_bound (k 0) (k 1) (k 2) h
  have s0 : Real.sin (k 0) ^ 2 = 1 - c0 ^ 2 := Real.sin_sq _
  have s1 : Real.sin (k 1) ^ 2 = 1 - c1 ^ 2 := Real.sin_sq _
  have s2 : Real.sin (k 2) ^ 2 = 1 - c2 ^ 2 := Real.sin_sq _
  have hsame : (Real.sin (k 0) * c1 * c2) ^ 2 + (c0 * Real.sin (k 1) * c2) ^ 2
      + (c0 * c1 * Real.sin (k 2)) ^ 2
      = (1 - c0 ^ 2) * (c1 * c2) ^ 2 + (1 - c1 ^ 2) * (c0 * c2) ^ 2
        + (1 - c2 ^ 2) * (c0 * c1) ^ 2 := by
    rw [← s0, ← s1, ← s2]; ring
  rw [hsame] at hb
  rw [div_add_div_same, div_add_div_same]
  exact hb

/-- **The modes of period 4 (paper 2, Prop. speeds (c) and t:rest).** Where one
    cosine vanishes, the frame's phase is a quarter turn and the velocity lies along
    that axis with square `(c_a c_b)²`; where two vanish, the wave is at rest. -/
theorem period_four_speed (x y z : ℝ) (hz : Real.cos z = 0) :
    vel x (Real.cos y * Real.cos z) = 0 ∧ vel y (Real.cos x * Real.cos z) = 0 ∧
    vel z (Real.cos x * Real.cos y) ^ 2 = (Real.cos x * Real.cos y) ^ 2 ∧
    (Real.cos x = 0 → vel z (Real.cos x * Real.cos y) = 0) := by
  refine ⟨by simp [vel, hz], by simp [vel, hz], ?_, fun hx => by simp [vel, hx]⟩
  rw [vel_sq _ _ (by rw [hz]; norm_num), hz]
  simp

/-- **Charge is where in the beat a word is read** (paper 0, the floor 2 row). For
    every momentum that turns, a word's charge in sixths is six times its beat bit,
    plus the share its group of three colours holds at the word's read place (five
    sub-steps per frame before the read), minus one beat: `Q = b + F_O(5 m) - 1`. -/
theorem charge_is_read_place (k : Axis → ℝ) (hk : Phi k ≠ 0) (w : Word) :
    (charge6 w : ℝ) =
      6 * ((w.2.2.2.1.toNat : ℝ) + orbitShare k (5 * stepCount w) - 1) := by
  rcases w with ⟨s1, s2, s3, b, w2⟩
  cases s1 <;> cases s2 <;> cases s3 <;> cases b <;>
    simp [charge6, stepSum, sg, stepCount, orbitShare_zero, orbitShare_five k hk,
      orbitShare_ten k hk, orbitShare_fifteen k hk] <;> norm_num

/-! ## Step 9. Charge is where in the beat you are read. -/

/-- The whole turn, with the double hops written through the single cosine. -/
theorem Phi_eq (k : Axis → ℝ) :
    Phi k = 4 * ((1 - Real.cos (k 0)) + (1 - Real.cos (k 1)) + (1 - Real.cos (k 2)))
      + 2 * ((1 - Real.cos (k 0) ^ 2) + (1 - Real.cos (k 1) ^ 2) + (1 - Real.cos (k 2) ^ 2)) := by
  simp only [Phi, cum_fifteen, Real.cos_two_mul]
  ring

/-- **The turn is never negative** (paper 3, Prop held): each axis adds
    `4 (1 - cos) + 2 (1 - cos²)`, and both parts are at least zero. -/
theorem Phi_nonneg (k : Axis → ℝ) : 0 ≤ Phi k := by
  rw [Phi_eq]
  have b0 := Real.cos_le_one (k 0)
  have b1 := Real.cos_le_one (k 1)
  have b2 := Real.cos_le_one (k 2)
  have q0 := Real.cos_sq_le_one (k 0)
  have q1 := Real.cos_sq_le_one (k 1)
  have q2 := Real.cos_sq_le_one (k 2)
  linarith

/-- The turn of one beat is at most `30`: each axis adds at most `4 · 2 + 2 · 1`. -/
theorem Phi_le_thirty (k : Axis → ℝ) : Phi k ≤ 30 := by
  rw [Phi_eq]
  have b0 := Real.neg_one_le_cos (k 0)
  have b1 := Real.neg_one_le_cos (k 1)
  have b2 := Real.neg_one_le_cos (k 2)
  have q0 := sq_nonneg (Real.cos (k 0))
  have q1 := sq_nonneg (Real.cos (k 1))
  have q2 := sq_nonneg (Real.cos (k 2))
  linarith

/-- **The turn vanishes exactly where every cosine is one** (paper 8, Thm (b)): at the
    origin of the zone and nowhere else. Each axis adds `4 (1 - cos) + 2 (1 - cos²)`,
    two parts that are never negative and vanish together exactly at `cos = 1`. -/
theorem Phi_eq_zero_iff (k : Axis → ℝ) : Phi k = 0 ↔ ∀ a, Real.cos (k a) = 1 := by
  rw [Phi_eq]
  have b0 := Real.cos_le_one (k 0)
  have b1 := Real.cos_le_one (k 1)
  have b2 := Real.cos_le_one (k 2)
  have q0 := Real.cos_sq_le_one (k 0)
  have q1 := Real.cos_sq_le_one (k 1)
  have q2 := Real.cos_sq_le_one (k 2)
  constructor
  · intro h a
    fin_cases a <;> simp <;> linarith
  · intro h
    rw [h 0, h 1, h 2]
    norm_num


/-- **Where a lone word holds a third** (with `a_i = 1 - cos k_i` and
    `d_i = 1 - cos 2k_i`): after one frame the word has done `2a₀ + 2a₁ + d₂` of a
    beat's `4(a₀ + a₁ + a₂) + (d₀ + d₁ + d₂)`, so it holds exactly a third on the
    surface `2a₀ + 2a₁ - 4a₂ + 2d₂ - d₀ - d₁ = 0`. The closed group of three holds a
    third everywhere (`orbitShare_five`). -/
theorem lone_third_iff (k : Axis → ℝ) (hk : Phi k ≠ 0) :
    share k 5 = 1 / 3 ↔
      2 * (1 - Real.cos (k 0)) + 2 * (1 - Real.cos (k 1)) - 4 * (1 - Real.cos (k 2))
        + 2 * (1 - Real.cos (2 * k 2)) - (1 - Real.cos (2 * k 0))
        - (1 - Real.cos (2 * k 1)) = 0 := by
  have hP : Phi k = 4 * ((1 - Real.cos (k 0)) + (1 - Real.cos (k 1)) + (1 - Real.cos (k 2)))
      + ((1 - Real.cos (2 * k 0)) + (1 - Real.cos (2 * k 1)) + (1 - Real.cos (2 * k 2))) := by
    rw [Phi_eq, Real.cos_two_mul, Real.cos_two_mul, Real.cos_two_mul]
    ring
  rw [share, div_eq_iff hk, cum_five, hP]
  constructor <;> intro h <;> linarith

/-- **A momentum the colour turn fixes is its own closed group, so its lone word is
    the group.** On the diagonal `k₀ = k₁ = k₂`, which `sigma` carries to itself, the
    three colours are one word, and that word holds exactly a third after one frame. -/
theorem sigma_fixed_lone_third (k : Axis → ℝ) (h : sigma k = k) (hk : Phi k ≠ 0) :
    share k 5 = 1 / 3 := by
  rw [lone_third_iff k hk]
  have h0 := congrFun h 0
  have h1 := congrFun h 1
  rw [sigma_zero] at h0
  rw [sigma_one] at h1
  rw [← h1, h0]
  ring

/-- The momentum `(0, 0, π/2)`, on the walk's own `π/4` grid (`32`-lattice
    `m = (0, 0, 8)`). -/
noncomputable def kHalf : Axis → ℝ := fun a => if a = 2 then Real.pi / 2 else 0

/-- **A lone word off the diagonal that holds exactly a third.** At `(0, 0, π/2)`,
    whose colour group has three members, the whole turn is `6` and one word read
    alone holds `2` after one frame and `4` after two: exactly `1/3` and `2/3`. It
    lies on the surface of `lone_third_iff`, and it is not one of the 108 held
    patterns of `conformance/omega/HELD_CHARGE1_RESULTS.md`. -/
theorem lone_third_off_diagonal :
    sigma kHalf ≠ kHalf ∧ Phi kHalf = 6 ∧ share kHalf 5 = 1 / 3 ∧ share kHalf 10 = 2 / 3 := by
  have e0 : kHalf 0 = 0 := by simp [kHalf]
  have e1 : kHalf 1 = 0 := by simp [kHalf]
  have e2 : kHalf 2 = Real.pi / 2 := by simp [kHalf]
  have h2 : Real.cos (2 * (Real.pi / 2)) = -1 := by
    rw [show 2 * (Real.pi / 2) = Real.pi by ring]
    exact Real.cos_pi
  have hP : Phi kHalf = 6 := by
    rw [Phi_eq, e0, e1, e2, Real.cos_zero, Real.cos_pi_div_two]
    norm_num
  refine ⟨?_, hP, ?_, ?_⟩
  · intro h
    have h0 := congrFun h 0
    rw [sigma_zero, e2, e0] at h0
    linarith [Real.pi_pos]
  · rw [share, hP, cum_five, e0, e1, e2, h2, Real.cos_zero]
    norm_num
  · rw [share, hP, cum_ten, e0, e1, e2, h2, mul_zero, Real.cos_zero, Real.cos_pi_div_two]
    norm_num

/-- The wave of lattice indices `[4, 8, 28]`
    (`conformance/omega/held_charge1/exact_32.txt`, mode 5). -/
def modeA : Axis → ℝ
  | ⟨0, _⟩ => π / 4
  | ⟨1, _⟩ => π / 2
  | ⟨2, _⟩ => -(π / 4)

/-- The wave of lattice indices `[8, 4, 12]` (mode 21). -/
def modeB : Axis → ℝ
  | ⟨0, _⟩ => π / 2
  | ⟨1, _⟩ => π / 4
  | ⟨2, _⟩ => 3 * π / 4

/-- The wave of lattice indices `[8, 20, 28]` (mode 30). -/
def modeC : Axis → ℝ
  | ⟨0, _⟩ => π / 2
  | ⟨1, _⟩ => -(3 * π / 4)
  | ⟨2, _⟩ => -(π / 4)

theorem modeA_zero : modeA 0 = π / 4 := rfl
theorem modeA_one : modeA 1 = π / 2 := rfl
theorem modeA_two : modeA 2 = -(π / 4) := rfl
theorem modeB_zero : modeB 0 = π / 2 := rfl
theorem modeB_one : modeB 1 = π / 4 := rfl
theorem modeB_two : modeB 2 = 3 * π / 4 := rfl
theorem modeC_zero : modeC 0 = π / 2 := rfl
theorem modeC_one : modeC 1 = -(3 * π / 4) := rfl
theorem modeC_two : modeC 2 = -(π / 4) := rfl

theorem sqrt_two_lt_two : Real.sqrt 2 < 2 := by
  rw [Real.sqrt_lt' (by norm_num)]
  norm_num

theorem one_lt_sqrt_two : 1 < Real.sqrt 2 := by
  nlinarith [sqrt_two_sq, Real.sqrt_nonneg (2 : ℝ)]

theorem Phi_modeA : Phi modeA = 16 - 4 * Real.sqrt 2 := by
  rw [Phi_eq]
  simp only [modeA_zero, modeA_one, modeA_two, Real.cos_neg, Real.cos_pi_div_two,
    Real.cos_pi_div_four]
  linear_combination (-1 : ℝ) * sqrt_two_sq

theorem Phi_modeB : Phi modeB = 16 := by
  rw [Phi_eq]
  simp only [modeB_zero, modeB_one, modeB_two, Real.cos_pi_div_two, Real.cos_pi_div_four,
    cos_three_quarter]
  linear_combination (-1 : ℝ) * sqrt_two_sq

theorem Phi_modeC : Phi modeC = 16 := by
  rw [Phi_eq]
  simp only [modeC_zero, modeC_one, modeC_two, Real.cos_neg, Real.cos_pi_div_two,
    Real.cos_pi_div_four, cos_three_quarter]
  linear_combination (-1 : ℝ) * sqrt_two_sq

/-- **Step 3's hypothesis is met.** The mode `modeB` turns (`Phi = 16`), and its orbit
    holds a third after one frame and two thirds after two. -/
theorem step3_met : Phi modeB ≠ 0 ∧ orbitShare modeB 5 = 1 / 3 ∧ orbitShare modeB 10 = 2 / 3 := by
  have h : Phi modeB ≠ 0 := by rw [Phi_modeB]; norm_num
  exact ⟨h, orbitShare_five _ h, orbitShare_ten _ h⟩

theorem Phi_modeA_ne : (16 - 4 * Real.sqrt 2 : ℝ) ≠ 0 := by
  have h := sqrt_two_lt_two
  intro e
  linarith

/-- The charge `1/8` at the second place. -/
theorem share_modeA_two : share modeA 2 = 1 / 8 := by
  rw [share, Phi_modeA, cum_two, div_eq_iff Phi_modeA_ne]
  simp only [modeA_zero, modeA_one, Real.cos_pi_div_two, Real.cos_pi_div_four]
  ring

/-- The charge `(4 - sqrt 2)/32` at the second place. -/
theorem share_modeB_two : share modeB 2 = (4 - Real.sqrt 2) / 32 := by
  rw [share, Phi_modeB, cum_two]
  simp only [modeB_zero, modeB_one, Real.cos_pi_div_two, Real.cos_pi_div_four]
  ring

/-- The charge `(4 + sqrt 2)/32` at the second place. -/
theorem share_modeC_two : share modeC 2 = (4 + Real.sqrt 2) / 32 := by
  rw [share, Phi_modeC, cum_two]
  simp only [modeC_zero, modeC_one, Real.cos_neg, Real.cos_pi_div_two, cos_three_quarter]
  ring

theorem share_modeA_five : share modeA 5 = (18 + Real.sqrt 2) / 56 := by
  rw [share, Phi_modeA, cum_five, div_eq_iff Phi_modeA_ne]
  simp only [modeA_zero, modeA_one, modeA_two, Real.cos_two_mul, Real.cos_neg,
    Real.cos_pi_div_two, Real.cos_pi_div_four]
  linear_combination (-3 / 7 : ℝ) * sqrt_two_sq

theorem share_modeB_five : share modeB 5 = (5 - Real.sqrt 2) / 16 := by
  rw [share, Phi_modeB, cum_five]
  simp only [modeB_zero, modeB_one, modeB_two, Real.cos_two_mul, Real.cos_pi_div_two,
    Real.cos_pi_div_four, cos_three_quarter]
  linear_combination (-1 / 32 : ℝ) * sqrt_two_sq

theorem share_modeC_five : share modeC 5 = (5 + Real.sqrt 2) / 16 := by
  rw [share, Phi_modeC, cum_five]
  simp only [modeC_zero, modeC_one, modeC_two, Real.cos_two_mul, Real.cos_neg,
    Real.cos_pi_div_two, Real.cos_pi_div_four, cos_three_quarter]
  linear_combination (-1 / 32 : ℝ) * sqrt_two_sq

/-- **The three modes of the record's orbit do not each hold a third at a word.**
    A single copy can: diagonal momenta, and points of the held curve. (The
    theorem's name is older than this wording; renaming it is owed with a build.) -/
theorem no_single_third :
    share modeA 5 ≠ 1 / 3 ∧ share modeB 5 ≠ 1 / 3 ∧ share modeC 5 ≠ 1 / 3 := by
  have h1 := one_lt_sqrt_two
  have h0 := Real.sqrt_nonneg (2 : ℝ)
  refine ⟨?_, ?_, ?_⟩
  · rw [share_modeA_five]
    intro e
    linarith
  · rw [share_modeB_five]
    intro e
    linarith
  · rw [share_modeC_five]
    intro e
    linarith

/-- What anyone can observe: charge is where in the beat a thing is read.
What is proved here: the share of its own turn a wave has finished is exactly
`1/8`, `(4 - sqrt 2)/32` and `(4 + sqrt 2)/32` at the second place for the
record's three waves; none of the three holds a third at the word after one
frame; and for every wave the group of three colours read together holds exactly
`1/3` and `2/3`.
The number, measured: a held pattern answers with this share on 2,450 reads in
each of two views, worst error `6.1e-6` (record:
`conformance/omega/HELD_CHARGE1_RESULTS.md`, which reads that the answer is the
share). -/
def Step9 : Prop :=
  share modeA 2 = 1 / 8 ∧ share modeB 2 = (4 - Real.sqrt 2) / 32 ∧
  share modeC 2 = (4 + Real.sqrt 2) / 32 ∧
  (share modeA 5 ≠ 1 / 3 ∧ share modeB 5 ≠ 1 / 3 ∧ share modeC 5 ≠ 1 / 3) ∧
  (∀ k : Axis → ℝ, Phi k ≠ 0 → orbitShare k 5 = 1 / 3 ∧ orbitShare k 10 = 2 / 3)

theorem step9_charge_between_reads : Step9 :=
  ⟨share_modeA_two, share_modeB_two, share_modeC_two, no_single_third,
    fun k hk => ⟨orbitShare_five k hk, orbitShare_ten k hk⟩⟩

/-! ## Step 10. The speed limit is a setting of the walk, and settings can be turned. -/

/-- A beat turned `d` half-cells further along axis `a`. -/
def driven (a : Axis) (d : ℕ) : List SubStep := ⟨a, d⟩ :: beat

theorem span_driven (a : Axis) (d : ℕ) (b : Axis) :
    span (driven a d) b = (if b = a then d else 0) + 6 := by
  show (if b = a then d else 0) + span beat b = (if b = a then d else 0) + 6
  rw [span_beat]

theorem span_driven_one : ∀ a b : Axis, span (driven a 1) b = if b = a then 7 else 6 := by
  decide

theorem span_driven_six : ∀ a b : Axis, span (driven a 6) b = if b = a then 12 else 6 := by
  decide

/-- What anyone can observe: the speed limit is the same everywhere it has been
measured.
What is proved here: a hop is a bijection of the states; a read at one site has
reach zero; reaches add; so the front of any walk is its total hop, for every
spin rule, and the mover attains it. A beat turned `d` half-cells further along
one axis has front `6 + d` along it and `6` across: one more gives `7` against
`6`, six more give `12`, twice `6`.
The number, measured: every pattern inside covers `0.09` to `0.67` of light's
speed more per unit of turn, across all 300 cases, with no momentum spent
(stated in `CLAUDE.md`, step 10). The faster region with walls is
`CIRISHolon.Drive`. The local operations that turn it are read on the walk
(DRIFT-2, `conformance/omega/DRIFT2_RESULTS_LINE.md`): whole extra hops move the
front at exactly `7/6`, `5/3`, `2` and `3` cells per frame, and a smooth local
turn of strength `lambda` moves the bulk at `1 + lambda`. -/
def Step10 : Prop :=
  ∀ (V : Type) [AddCommGroup V] (S : Spin V),
    (∀ (a : Axis) (n : ℤ), Function.Bijective (hop S a n)) ∧
    (∀ f : Site → V → V, Reach (fun (ψ : Site → V) x => f x (ψ x)) (fun _ => 0)) ∧
    (∀ (T T' : (Site → V) → (Site → V)) (R R' : Axis → ℕ),
      Reach T R → Reach T' R' → Reach (T' ∘ T) (fun a => R a + R' a)) ∧
    (∀ l : List SubStep, Reach (run S l) (span l)) ∧
    (∀ (l : List SubStep) (ψ : Site → V) (x : Site),
      run (mover V) l ψ x = ψ (fun a => x a - (span l a : ℤ))) ∧
    (∀ (a : Axis) (d : ℕ) (b : Axis), span (driven a d) b = (if b = a then d else 0) + 6) ∧
    (∀ a b : Axis, span (driven a 1) b = if b = a then 7 else 6) ∧
    (∀ a b : Axis, span (driven a 6) b = if b = a then 12 else 6) ∧
    (6 < 7 ∧ 12 = 2 * 6)

theorem step10_speed_limit_is_a_setting : Step10 := by
  intro V _ S
  exact ⟨fun a n => (hopPerm S a n).bijective, reach_onsite,
    fun _ _ _ _ hT hT' => Reach.comp hT hT', reach_run S, run_mover, span_driven,
    span_driven_one, span_driven_six, by norm_num, by norm_num⟩

/-! ## Step 11. The sky has an edge, and empty space has a weight. -/

/-- The width, in Planck lengths, of a cell that holds `k` nats: `l = 2 sqrt k`
    (`conformance/unify/CELL1_RESULTS.md`). -/
def cellWidth (k : ℝ) : ℝ := 2 * Real.sqrt k

/-- A cell of that width holds a quarter of its face area, which is `k`. -/
theorem cell_holds (k : ℝ) (hk : 0 ≤ k) : cellWidth k ^ 2 / 4 = k := by
  unfold cellWidth
  rw [mul_pow, Real.sq_sqrt hk]
  ring

theorem cell_of_one : cellWidth 1 = 2 := by
  unfold cellWidth
  rw [Real.sqrt_one, mul_one]

/-- Width two holds one nat, and no other width does. -/
theorem cell_two_iff (l : ℝ) (hl : 0 < l) : l ^ 2 / 4 = 1 ↔ l = 2 := by
  constructor
  · intro h
    have h2 : (l - 2) * (l + 2) = 0 := by
      have h4 : l ^ 2 = 4 := by linarith
      ring_nf
      linarith
    rcases mul_eq_zero.mp h2 with h3 | h3
    · linarith
    · linarith
  · intro h
    rw [h]
    norm_num

/-- **The horizon's energy is its heat.** For a horizon of radius `l`: the
    energy inside equals temperature times entropy
    (`conformance/omega/FRAME_DERIVE1_RESULTS.md`, part B). -/
theorem horizon_heat (l G : ℝ) (hl : 0 < l) (hG : 0 < G) :
    (3 / (8 * π * G * l ^ 2)) * (4 * π * l ^ 3 / 3) = (1 / (2 * π * l)) * (π * l ^ 2 / G) := by
  have hp : 0 < π := Real.pi_pos
  rw [div_mul_div_comm, div_mul_div_comm, div_eq_div_iff (by positivity) (by positivity)]
  ring

/-- **Two portions.** A carried core and a closed, organised portion, read
    together, are a closed reading. -/
theorem two_portions {X A B : Type} (T : X → X) (s : X → A) (o : X → B)
    (hs : CIRISHolon.Object.Held s T) (ho : CIRISHolon.Object.Closed o T) :
    CIRISHolon.Object.Closed (fun x => (s x, o x)) T := by
  obtain ⟨h, hh⟩ := ho
  refine ⟨fun p => (p.1, h p.2), ?_⟩
  funext x
  exact Prod.ext (congrFun hs x) (congrFun hh x)

/-- **Dark energy as a count of frames, the algebra** (CLAUDE.md step 11). Taking the de Sitter
    relations as the definitions, `Λ = 3 / R∞²` for a final horizon of `N` cells of width `ℓ`
    and the share `Ω_Λ = Λ / (3 H²)` with today's Hubble radius `1 / H` of `n` cells:
    `Λ ℓ² = 3 / N²` and `Ω_Λ = (n / N)²`. -/
theorem lambda_cell_area (ℓ N n : ℝ) (hℓ : ℓ ≠ 0) (hN : N ≠ 0) :
    (3 / (N * ℓ) ^ 2) * ℓ ^ 2 = 3 / N ^ 2 ∧
    (3 / (N * ℓ) ^ 2) / (3 * (1 / (n * ℓ)) ^ 2) = (n / N) ^ 2 := by
  constructor <;> field_simp <;> ring

/-- What anyone can observe: the sky has an edge, and empty space has a weight.
What is proved here: a cell `2 sqrt k` Planck lengths wide holds `k` nats; a
cell two wide holds one, and only that width does; the energy inside a horizon
equals its temperature times its entropy; and on the beat of any spin rule a
carried core and a closed portion read together are closed.
The number, measured: with the wall at the horizon the proton is safe in 3,649
of 3,851 versions (stated in `CLAUDE.md`, step 11); the walk's filled band holds
`0.4343` nat per boundary cell (record: `conformance/unify/CELL1_RESULTS.md`);
the dark energy share today is `0.6849` (record:
`conformance/omega/FRAME_DERIVE1_RESULTS.md`). Which fields count on the wall is
that step's campaign. -/
def Step11 : Prop :=
  (∀ k : ℝ, 0 ≤ k → cellWidth k ^ 2 / 4 = k) ∧ cellWidth 1 = 2 ∧
  (∀ l : ℝ, 0 < l → (l ^ 2 / 4 = 1 ↔ l = 2)) ∧
  (∀ l G : ℝ, 0 < l → 0 < G →
    (3 / (8 * π * G * l ^ 2)) * (4 * π * l ^ 3 / 3) = (1 / (2 * π * l)) * (π * l ^ 2 / G)) ∧
  (∀ (V : Type) [AddCommGroup V] (S : Spin V) (A B : Type) (s : (Site → V) → A)
    (o : (Site → V) → B),
    CIRISHolon.Object.Held s (run S beat) → CIRISHolon.Object.Closed o (run S beat) →
    CIRISHolon.Object.Closed (fun ψ => (s ψ, o ψ)) (run S beat))

theorem step11_cell_and_two_portions : Step11 :=
  ⟨cell_holds, cell_of_one, cell_two_iff, horizon_heat,
    fun _ _ S _ _ s o hs ho => two_portions (run S beat) s o hs ho⟩

/-! ## Step 12. Our world is the special one. -/

/-- A walk as unit hops: every hop of size `n` as `n` hops of size one. -/
def units : List SubStep → List SubStep
  | [] => []
  | s :: l => List.replicate s.size ⟨s.axis, 1⟩ ++ units l

theorem run_replicate (S : Spin V) (a : Axis) :
    ∀ (n : ℕ) (ψ : Site → V), run S (List.replicate n ⟨a, 1⟩) ψ = hop S a (n : ℤ) ψ
  | 0, ψ => by
    show ψ = hop S a ((0 : ℕ) : ℤ) ψ
    rw [Nat.cast_zero, hop_zero]
  | n + 1, ψ => by
    rw [List.replicate_succ, run_cons, run_replicate S a n]
    simp only [hop_hop, Nat.cast_add, Nat.cast_one, add_comm]

theorem run_units (S : Spin V) :
    ∀ (l : List SubStep) (ψ : Site → V), run S (units l) ψ = run S l ψ
  | [], _ => rfl
  | s :: l, ψ => by
    show run S (List.replicate s.size ⟨s.axis, 1⟩ ++ units l) ψ
        = run S l (hop S s.axis (s.size : ℤ) ψ)
    rw [run_append, run_replicate, run_units S l]

/-- **A cut is a regrouping.** Two lists with the same unit hops are the same
    walk, for every spin rule. -/
theorem same_units (S : Spin V) {l l' : List SubStep} (h : units l = units l') :
    run S l = run S l' := by
  funext ψ
  rw [← run_units S l ψ, ← run_units S l' ψ, h]

/-- A list on the lattice of quarter-cells: every size doubled. -/
def fine (l : List SubStep) : List SubStep := l.map (fun s => ⟨s.axis, 2 * s.size⟩)

/-- One hop cut at the chosen inner points: `true` cuts, `false` runs on. -/
def chop (a : Axis) : List Bool → ℕ → List SubStep
  | [], acc => [⟨a, acc + 1⟩]
  | true :: bs, acc => ⟨a, acc + 1⟩ :: chop a bs 0
  | false :: bs, acc => chop a bs (acc + 1)

/-- A list cut hop by hop. -/
def cutList : List SubStep → List (List Bool) → List SubStep
  | s :: l, bs :: bss => chop s.axis bs 0 ++ cutList l bss
  | _, _ => []

/-- A cut of the frame: a choice among the seven inner points of the quarter
    grid, `.25 .75 1.25 1.5 1.75 2.25 2.75` on the weight line
    (`conformance/unify/WORLDS_CENSUS1_STAKE.md`, "A cut of the frame"). -/
abbrev Cut := Bool × Bool × Bool × Bool × Bool × Bool × Bool

/-- The points of a cut, grouped by the frame's five sub-steps. -/
def cutBits (c : Cut) : List (List Bool) :=
  [[c.1], [c.2.1], [c.2.2.1, c.2.2.2.1, c.2.2.2.2.1], [c.2.2.2.2.2.1], [c.2.2.2.2.2.2]]

/-- A frame cut. -/
def cutFrame (c : Cut) (r : Fin 3) : List SubStep := cutList (frame r) (cutBits c)

/-- The beat with the same cut in each of its three frames. -/
def cutBeat (c : Cut) : List SubStep := cutFrame c 0 ++ cutFrame c 1 ++ cutFrame c 2

/-- The number of points a cut uses. -/
def points (c : Cut) : ℕ :=
  c.1.toNat + c.2.1.toNat + c.2.2.1.toNat + c.2.2.2.1.toNat + c.2.2.2.2.1.toNat
    + c.2.2.2.2.2.1.toNat + c.2.2.2.2.2.2.toNat

set_option maxRecDepth 100000 in
set_option maxHeartbeats 4000000 in
theorem cut_units : ∀ c : Cut, units (cutBeat c) = units (fine beat) := by decide

set_option maxRecDepth 100000 in
set_option maxHeartbeats 4000000 in
/-- A cut has five sub-steps per frame plus its points. -/
theorem cut_length : ∀ (c : Cut) (r : Fin 3), (cutFrame c r).length = 5 + points c := by
  decide

/-- The cut with no points is the frame itself. -/
theorem cut_none :
    ∀ r : Fin 3, cutFrame (false, false, false, false, false, false, false) r = fine (frame r) := by
  decide

/-- **Every cut gives the same walk.** -/
theorem cut_same_walk (S : Spin V) (c : Cut) : run S (cutBeat c) = run S (fine beat) :=
  same_units S (cut_units c)

/-- **An offset gives a conjugate walk.** Starting the beat `v` sub-steps later
    is the same walk carried through `v`. -/
theorem offset_conjugate (S : Spin V) (v w : List SubStep) :
    run S v ∘ run S (v ++ w) = run S (w ++ v) ∘ run S v := by
  funext ψ
  simp only [Function.comp_apply, run_append]

/-- The offset walk is a closed reading of the walk. -/
theorem offset_closed (S : Spin V) (v w : List SubStep) :
    CIRISHolon.Object.Closed (run S v) (run S (v ++ w)) :=
  ⟨run S (w ++ v), offset_conjugate S v w⟩

theorem cut_count : Fintype.card Cut = 128 := by simp

set_option maxRecDepth 100000 in
set_option maxHeartbeats 4000000 in
/-- **The shift lemma, for every cut** (paper 4, Lemma shift). For each of the 128
    cuts, turning the axes one place carries each cut frame to the next, and the cut
    beat to itself with its first frame moved to the end. -/
theorem cut_turn :
    ∀ c : Cut, (∀ r : Fin 3, (cutFrame c r).map turn = cutFrame c (r + 1)) ∧
      (cutBeat c).map turn = cutFrame c 1 ++ cutFrame c 2 ++ cutFrame c 0 := by
  decide

set_option maxRecDepth 100000 in
set_option maxHeartbeats 4000000 in
/-- **The worlds on the grid.** A cut with `m` sub-steps per frame has `m`
    offsets that move the clock and `m - 1` more that move only the read. -/
theorem world_count :
    (∑ c : Cut, (5 + points c)) = 1088 ∧ (∑ c : Cut, (5 + points c - 1)) = 960 ∧
    (∑ c : Cut, ((5 + points c) + (5 + points c - 1))) = 2048 := by
  decide

/-- What anyone can observe: one world is seen.
What is proved here: for every spin rule, every one of the 128 cuts of the
quarter grid, taken the same in the three frames, gives the same beat map; a cut
has five sub-steps per frame plus its points; an offset gives the same walk
carried through a bijection; and the cuts and offsets of the grid number
`1,088 + 960 = 2,048`.
The number, measured: the one-frame map is the same across four cuts to
`1.6e-15`, and the band price moves from `0.0204696` to `0.0181753` (record:
`conformance/unify/BEAT_SURVEY2_PART1_RESULTS.md`); 2,048 worlds on the grid
(record: `conformance/unify/WORLDS_CENSUS1_STAKE.md`, which reads which reading
is ours). -/
def Step12 : Prop :=
  (∀ (V : Type) [AddCommGroup V] (S : Spin V),
    (∀ l l' : List SubStep, units l = units l' → run S l = run S l') ∧
    (∀ c : Cut, run S (cutBeat c) = run S (fine beat)) ∧
    (∀ v w : List SubStep, run S v ∘ run S (v ++ w) = run S (w ++ v) ∘ run S v) ∧
    (∀ v w : List SubStep, CIRISHolon.Object.Closed (run S v) (run S (v ++ w))) ∧
    (∀ v : List SubStep, Function.Bijective (run S v))) ∧
  (∀ (c : Cut) (r : Fin 3), (cutFrame c r).length = 5 + points c) ∧
  (∀ r : Fin 3, cutFrame (false, false, false, false, false, false, false) r = fine (frame r)) ∧
  Fintype.card Cut = 128 ∧
  ((∑ c : Cut, (5 + points c)) = 1088 ∧ (∑ c : Cut, (5 + points c - 1)) = 960 ∧
    (∑ c : Cut, ((5 + points c) + (5 + points c - 1))) = 2048)

theorem step12_cuts_one_walk : Step12 :=
  ⟨fun _ _ S => ⟨fun _ _ h => same_units S h, cut_same_walk S, offset_conjugate S,
      offset_closed S, run_bijective S⟩,
    cut_length, cut_none, cut_count, world_count⟩

/-! ### Step 12, continued. Five is the least number of sub-steps -/

/-- The turn that does nothing. -/
def tone : Turn := ⟨1, 0, 0, 0⟩

theorem tone_tmul (q : Turn) : tmul tone q = q := by
  ext <;> simp [tmul, tone]

theorem tmul_tone (q : Turn) : tmul q tone = q := by
  ext <;> simp [tmul, tone]

theorem tmul_assoc (p q r : Turn) : tmul (tmul p q) r = tmul p (tmul q r) := by
  ext <;> simp only [tmul] <;> ring

theorem rot_zero_angle : ∀ a : Axis, rot a 0 = tone
  | ⟨0, _⟩ => by
    show (⟨Real.cos 0, Real.sin 0, 0, 0⟩ : Turn) = ⟨1, 0, 0, 0⟩
    rw [Real.cos_zero, Real.sin_zero]
  | ⟨1, _⟩ => by
    show (⟨Real.cos 0, 0, Real.sin 0, 0⟩ : Turn) = ⟨1, 0, 0, 0⟩
    rw [Real.cos_zero, Real.sin_zero]
  | ⟨2, _⟩ => by
    show (⟨Real.cos 0, 0, 0, Real.sin 0⟩ : Turn) = ⟨1, 0, 0, 0⟩
    rw [Real.cos_zero, Real.sin_zero]

/-- A walk on a wave with sub-steps of any real size, on any axes: the turns of
    its sub-steps, the newest on the left. In matrices a sub-step is
    `cos θ - i sin θ σ_axis` with `θ` its size times the momentum on its axis;
    `Turn` holds the same four real numbers. -/
def rwave (h : Axis → ℝ) : List (Axis × ℝ) → Turn
  | [] => tone
  | s :: l => tmul (rwave h l) (rot s.1 (s.2 * h s.1))

/-- A walk of whole half-cells as a walk of real sizes. -/
def realSteps (l : List SubStep) : List (Axis × ℝ) := l.map (fun s => (s.axis, (s.size : ℝ)))

theorem wave_eq (h : Axis → ℝ) : ∀ l : List SubStep, wave h l = rwave h (realSteps l)
  | [] => rfl
  | ⟨a, n⟩ :: l => by
    show tmul (wave h l) (rot a ((n : ℝ) * h a))
        = tmul (rwave h (realSteps l)) (rot a ((n : ℝ) * h a))
    rw [wave_eq h l]

/-- How many sub-steps of a list are on axis `p`. -/
def cnt (p : Axis) : List (Axis × ℝ) → ℕ
  | [] => 0
  | s :: l => (if s.1 = p then 1 else 0) + cnt p l

theorem one_axis_each :
    ∀ a : Axis, (if a = 0 then 1 else 0) + (if a = 1 then 1 else 0) + (if a = 2 then 1 else 0)
      = 1 := by
  decide

theorem cnt_sum : ∀ l : List (Axis × ℝ), cnt 0 l + cnt 1 l + cnt 2 l = l.length
  | [] => rfl
  | s :: l => by
    have ih := cnt_sum l
    have e := one_axis_each s.1
    simp only [cnt, List.length_cons]
    omega

/-- A list with no sub-step on `p`, on a wave with momentum on `p` and `q` only,
    is one turn about `q`. -/
theorem no_step_on (p q : Axis) :
    ∀ l : List (Axis × ℝ), cnt p l = 0 →
      ∃ σ : ℝ, ∀ h : Axis → ℝ, (∀ a, a ≠ p → a ≠ q → h a = 0) →
        rwave h l = rot q (σ * h q)
  | [], _ => ⟨0, fun h _ => by
      show tone = rot q (0 * h q)
      rw [zero_mul, rot_zero_angle]⟩
  | x :: l, hc => by
    have hc' : (if x.1 = p then 1 else 0) + cnt p l = 0 := hc
    by_cases hxp : x.1 = p
    · rw [if_pos hxp] at hc'
      omega
    · rw [if_neg hxp] at hc'
      obtain ⟨σ, hσ⟩ := no_step_on p q l (by omega)
      by_cases hxq : x.1 = q
      · refine ⟨σ + x.2, fun h hh => ?_⟩
        show tmul (rwave h l) (rot x.1 (x.2 * h x.1)) = rot q ((σ + x.2) * h q)
        rw [hσ h hh, hxq, rot_add, add_mul]
      · refine ⟨σ, fun h hh => ?_⟩
        show tmul (rwave h l) (rot x.1 (x.2 * h x.1)) = rot q (σ * h q)
        rw [hh x.1 hxp hxq, mul_zero, rot_zero_angle, tmul_tone, hσ h hh]

/-- A list with at most one sub-step on `p`, on a wave with momentum on `p` and
    `q` only, is a turn about `q`, one about `p`, and one about `q`. -/
theorem one_step_on (p q : Axis) :
    ∀ l : List (Axis × ℝ), cnt p l ≤ 1 →
      ∃ s t u : ℝ, ∀ h : Axis → ℝ, (∀ a, a ≠ p → a ≠ q → h a = 0) →
        rwave h l = tmul (tmul (rot q (u * h q)) (rot p (t * h p))) (rot q (s * h q))
  | [], _ => ⟨0, 0, 0, fun h _ => by
      show tone = tmul (tmul (rot q (0 * h q)) (rot p (0 * h p))) (rot q (0 * h q))
      rw [zero_mul, zero_mul, rot_zero_angle, rot_zero_angle, tmul_tone, tmul_tone]⟩
  | x :: l, hc => by
    have hc' : (if x.1 = p then 1 else 0) + cnt p l ≤ 1 := hc
    by_cases hxp : x.1 = p
    · rw [if_pos hxp] at hc'
      obtain ⟨σ, hσ⟩ := no_step_on p q l (by omega)
      refine ⟨0, x.2, σ, fun h hh => ?_⟩
      show tmul (rwave h l) (rot x.1 (x.2 * h x.1))
          = tmul (tmul (rot q (σ * h q)) (rot p (x.2 * h p))) (rot q (0 * h q))
      rw [zero_mul, rot_zero_angle, tmul_tone, hσ h hh, hxp]
    · rw [if_neg hxp] at hc'
      obtain ⟨s, t, u, hstu⟩ := one_step_on p q l (by omega)
      by_cases hxq : x.1 = q
      · refine ⟨s + x.2, t, u, fun h hh => ?_⟩
        show tmul (rwave h l) (rot x.1 (x.2 * h x.1))
            = tmul (tmul (rot q (u * h q)) (rot p (t * h p))) (rot q ((s + x.2) * h q))
        rw [hstu h hh, hxq, add_mul, ← rot_add, ← tmul_assoc]
      · refine ⟨s, t, u, fun h hh => ?_⟩
        show tmul (rwave h l) (rot x.1 (x.2 * h x.1))
            = tmul (tmul (rot q (u * h q)) (rot p (t * h p))) (rot q (s * h q))
        rw [hh x.1 hxp hxq, mul_zero, rot_zero_angle, tmul_tone, hstu h hh]

/-- The wave with momenta `x`, `y`, `z` on the three axes. -/
def hv (x y z : ℝ) : Axis → ℝ
  | ⟨0, _⟩ => x
  | ⟨1, _⟩ => y
  | ⟨2, _⟩ => z

theorem hv_off_one (x z : ℝ) : ∀ a : Axis, a ≠ 0 → a ≠ 2 → hv x 0 z a = 0
  | ⟨0, _⟩, h, _ => (h rfl).elim
  | ⟨1, _⟩, _, _ => rfl
  | ⟨2, _⟩, _, h => (h rfl).elim

theorem hv_off_zero (y z : ℝ) : ∀ a : Axis, a ≠ 1 → a ≠ 2 → hv 0 y z a = 0
  | ⟨0, _⟩, _, _ => rfl
  | ⟨1, _⟩, h, _ => (h rfl).elim
  | ⟨2, _⟩, _, h => (h rfl).elim

/-- A small angle that is not zero has neither sine nor cosine zero. -/
theorem small_angle (θ : ℝ) (h0 : θ ≠ 0) (h : |θ| ≤ π / 4) :
    Real.sin θ ≠ 0 ∧ Real.cos θ ≠ 0 := by
  have hp := Real.pi_pos
  obtain ⟨h1, h2⟩ := abs_le.mp h
  constructor
  · intro e
    exact h0 ((Real.sin_eq_zero_iff_of_lt_of_lt (by linarith) (by linarith)).mp e)
  · exact (Real.cos_pos_of_mem_Ioo ⟨by linarith, by linarith⟩).ne'

/-- Two sizes that are not zero share a momentum at which neither turn is a
    whole or a half turn. -/
theorem exists_good (a b : ℝ) (ha : a ≠ 0) (hb : b ≠ 0) :
    ∃ y : ℝ, Real.sin (a * y) ≠ 0 ∧ Real.cos (a * y) ≠ 0 ∧
      Real.sin (b * y) ≠ 0 ∧ Real.cos (b * y) ≠ 0 := by
  have hD : 0 < |a| + |b| := add_pos (abs_pos.mpr ha) (abs_pos.mpr hb)
  have hp := Real.pi_pos
  obtain ⟨y, hy, hDy⟩ : ∃ y : ℝ, 0 < y ∧ (|a| + |b|) * y = π / 4 := by
    refine ⟨π / (4 * (|a| + |b|)), div_pos hp (mul_pos (by norm_num) hD), ?_⟩
    rw [← mul_div_assoc, div_eq_div_iff (mul_ne_zero (by norm_num) hD.ne') (by norm_num)]
    ring
  have ha' : |a * y| ≤ π / 4 := by
    rw [abs_mul, abs_of_pos hy]
    calc |a| * y ≤ (|a| + |b|) * y :=
          mul_le_mul_of_nonneg_right (le_add_of_nonneg_right (abs_nonneg b)) hy.le
      _ = π / 4 := hDy
  have hb' : |b * y| ≤ π / 4 := by
    rw [abs_mul, abs_of_pos hy]
    calc |b| * y ≤ (|a| + |b|) * y :=
          mul_le_mul_of_nonneg_right (le_add_of_nonneg_left (abs_nonneg a)) hy.le
      _ = π / 4 := hDy
  obtain ⟨sa, ca⟩ := small_angle (a * y) (mul_ne_zero ha hy.ne') ha'
  obtain ⟨sb, cb⟩ := small_angle (b * y) (mul_ne_zero hb hy.ne') hb'
  exact ⟨y, sa, ca, sb, cb⟩

theorem half_turn_at (γ : ℝ) (hγ : γ ≠ 0) : γ * (π / (2 * γ)) = π / 2 := by
  rw [← mul_div_assoc, div_eq_div_iff (mul_ne_zero two_ne_zero hγ) two_ne_zero]
  ring

theorem whole_turn_at (γ : ℝ) (hγ : γ ≠ 0) : γ * (π / γ) = π := by
  rw [← mul_div_assoc, mul_comm, mul_div_assoc, div_self hγ, mul_one]

theorem aca_re (a c b : ℝ) :
    (tmul (tmul (rot 0 a) (rot 2 c)) (rot 0 b)).re
      = Real.cos c * (Real.cos a * Real.cos b - Real.sin a * Real.sin b) := by
  simp only [rot_zero, rot_two, tmul]
  ring

theorem aca_k (a c b : ℝ) :
    (tmul (tmul (rot 0 a) (rot 2 c)) (rot 0 b)).k
      = Real.sin c * (Real.cos a * Real.cos b + Real.sin a * Real.sin b) := by
  simp only [rot_zero, rot_two, tmul]
  ring

theorem bcb_re (a c b : ℝ) :
    (tmul (tmul (rot 1 a) (rot 2 c)) (rot 1 b)).re
      = Real.cos c * (Real.cos a * Real.cos b - Real.sin a * Real.sin b) := by
  simp only [rot_one, rot_two, tmul]
  ring

theorem bcb_k (a c b : ℝ) :
    (tmul (tmul (rot 1 a) (rot 2 c)) (rot 1 b)).k
      = Real.sin c * (Real.cos a * Real.cos b + Real.sin a * Real.sin b) := by
  simp only [rot_one, rot_two, tmul]
  ring

/-- With one sub-step on the first axis between turns about the third, the real
    part and the third part together do not depend on the third momentum. -/
theorem cac_fixed (u t s : ℝ) :
    (tmul (tmul (rot 2 u) (rot 0 t)) (rot 2 s)).re ^ 2
      + (tmul (tmul (rot 2 u) (rot 0 t)) (rot 2 s)).k ^ 2 = Real.cos t ^ 2 := by
  simp only [rot_zero, rot_two, tmul]
  linear_combination (Real.cos t ^ 2 * (Real.cos s ^ 2 + Real.sin s ^ 2))
    * Real.sin_sq_add_cos_sq u + Real.cos t ^ 2 * Real.sin_sq_add_cos_sq s

theorem cbc_fixed (u t s : ℝ) :
    (tmul (tmul (rot 2 u) (rot 1 t)) (rot 2 s)).re ^ 2
      + (tmul (tmul (rot 2 u) (rot 1 t)) (rot 2 s)).k ^ 2 = Real.cos t ^ 2 := by
  simp only [rot_one, rot_two, tmul]
  linear_combination (Real.cos t ^ 2 * (Real.cos s ^ 2 + Real.sin s ^ 2))
    * Real.sin_sq_add_cos_sq u + Real.cos t ^ 2 * Real.sin_sq_add_cos_sq s

/-- A list that is `a c a` on every wave with no momentum on the second axis has
    two sub-steps on the first axis. -/
theorem two_on_first (β γ δ : ℝ) (hβ : β ≠ 0) (hγ : γ ≠ 0) (hδ : δ ≠ 0)
    (l : List (Axis × ℝ))
    (hl : ∀ y z : ℝ, rwave (hv y 0 z) l
      = tmul (tmul (rot 0 (δ * y)) (rot 2 (γ * z))) (rot 0 (β * y))) :
    2 ≤ cnt 0 l := by
  by_contra hlt
  obtain ⟨s, t, u, hstu⟩ := one_step_on 0 2 l (by omega)
  obtain ⟨y, hsδ, hcδ, hsβ, hcβ⟩ := exists_good δ β hδ hβ
  have E : ∀ z : ℝ, tmul (tmul (rot 2 (u * z)) (rot 0 (t * y))) (rot 2 (s * z))
      = tmul (tmul (rot 0 (δ * y)) (rot 2 (γ * z))) (rot 0 (β * y)) :=
    fun z => (hstu (hv y 0 z) (hv_off_one y z)).symm.trans (hl y z)
  have I : ∀ z : ℝ,
      (Real.cos (γ * z) * (Real.cos (δ * y) * Real.cos (β * y)
          - Real.sin (δ * y) * Real.sin (β * y))) ^ 2
        + (Real.sin (γ * z) * (Real.cos (δ * y) * Real.cos (β * y)
          + Real.sin (δ * y) * Real.sin (β * y))) ^ 2 = Real.cos (t * y) ^ 2 := by
    intro z
    have h := cac_fixed (u * z) (t * y) (s * z)
    rw [E z, aca_re, aca_k] at h
    exact h
  have h0 := I 0
  have h1 := I (π / (2 * γ))
  rw [mul_zero, Real.cos_zero, Real.sin_zero] at h0
  rw [half_turn_at γ hγ, Real.cos_pi_div_two, Real.sin_pi_div_two] at h1
  have hP : Real.cos (δ * y) * Real.cos (β * y) * Real.sin (δ * y) * Real.sin (β * y) ≠ 0 :=
    mul_ne_zero (mul_ne_zero (mul_ne_zero hcδ hcβ) hsδ) hsβ
  apply hP
  linear_combination (1 / 4 : ℝ) * h1 - (1 / 4 : ℝ) * h0

/-- A list that is `b c b` on every wave with no momentum on the first axis has
    two sub-steps on the second axis. -/
theorem two_on_second (β γ δ : ℝ) (hβ : β ≠ 0) (hγ : γ ≠ 0) (hδ : δ ≠ 0)
    (l : List (Axis × ℝ))
    (hl : ∀ y z : ℝ, rwave (hv 0 y z) l
      = tmul (tmul (rot 1 (δ * y)) (rot 2 (γ * z))) (rot 1 (β * y))) :
    2 ≤ cnt 1 l := by
  by_contra hlt
  obtain ⟨s, t, u, hstu⟩ := one_step_on 1 2 l (by omega)
  obtain ⟨y, hsδ, hcδ, hsβ, hcβ⟩ := exists_good δ β hδ hβ
  have E : ∀ z : ℝ, tmul (tmul (rot 2 (u * z)) (rot 1 (t * y))) (rot 2 (s * z))
      = tmul (tmul (rot 1 (δ * y)) (rot 2 (γ * z))) (rot 1 (β * y)) :=
    fun z => (hstu (hv 0 y z) (hv_off_zero y z)).symm.trans (hl y z)
  have I : ∀ z : ℝ,
      (Real.cos (γ * z) * (Real.cos (δ * y) * Real.cos (β * y)
          - Real.sin (δ * y) * Real.sin (β * y))) ^ 2
        + (Real.sin (γ * z) * (Real.cos (δ * y) * Real.cos (β * y)
          + Real.sin (δ * y) * Real.sin (β * y))) ^ 2 = Real.cos (t * y) ^ 2 := by
    intro z
    have h := cbc_fixed (u * z) (t * y) (s * z)
    rw [E z, bcb_re, bcb_k] at h
    exact h
  have h0 := I 0
  have h1 := I (π / (2 * γ))
  rw [mul_zero, Real.cos_zero, Real.sin_zero] at h0
  rw [half_turn_at γ hγ, Real.cos_pi_div_two, Real.sin_pi_div_two] at h1
  have hP : Real.cos (δ * y) * Real.cos (β * y) * Real.sin (δ * y) * Real.sin (β * y) ≠ 0 :=
    mul_ne_zero (mul_ne_zero (mul_ne_zero hcδ hcβ) hsδ) hsβ
  apply hP
  linear_combination (1 / 4 : ℝ) * h1 - (1 / 4 : ℝ) * h0

/-- A list that is `a c a` on every wave with no momentum on the second axis has
    a sub-step on the third axis. -/
theorem one_on_third (β γ δ : ℝ) (hγ : γ ≠ 0) (l : List (Axis × ℝ))
    (hl : ∀ y z : ℝ, rwave (hv y 0 z) l
      = tmul (tmul (rot 0 (δ * y)) (rot 2 (γ * z))) (rot 0 (β * y))) :
    1 ≤ cnt 2 l := by
  by_contra hlt
  obtain ⟨σ, hσ⟩ := no_step_on 2 0 l (by omega)
  have h : rot 0 (σ * 0)
      = tmul (tmul (rot 0 (δ * 0)) (rot 2 (γ * (π / γ)))) (rot 0 (β * 0)) :=
    (hσ (hv 0 0 (π / γ)) (fun a h2 h0 => hv_off_one 0 (π / γ) a h0 h2)).symm.trans
      (hl 0 (π / γ))
  simp only [mul_zero, rot_zero_angle, tone_tmul, tmul_tone, whole_turn_at γ hγ] at h
  have hre : (1 : ℝ) = Real.cos π := congrArg Turn.re h
  rw [Real.cos_pi] at hre
  norm_num at hre

theorem five_steps_off_one (α1 α2 α3 α4 α5 y z : ℝ) :
    rwave (hv y 0 z) [(0, α1), (1, α2), (2, α3), (1, α4), (0, α5)]
      = tmul (tmul (rot 0 (α5 * y)) (rot 2 (α3 * z))) (rot 0 (α1 * y)) := by
  show tmul (tmul (tmul (tmul (tmul tone (rot 0 (α5 * y))) (rot 1 (α4 * 0)))
      (rot 2 (α3 * z))) (rot 1 (α2 * 0))) (rot 0 (α1 * y)) = _
  simp only [mul_zero, rot_zero_angle, tone_tmul, tmul_tone]

theorem five_steps_off_zero (α1 α2 α3 α4 α5 y z : ℝ) :
    rwave (hv 0 y z) [(0, α1), (1, α2), (2, α3), (1, α4), (0, α5)]
      = tmul (tmul (rot 1 (α4 * y)) (rot 2 (α3 * z))) (rot 1 (α2 * y)) := by
  show tmul (tmul (tmul (tmul (tmul tone (rot 0 (α5 * 0))) (rot 1 (α4 * y)))
      (rot 2 (α3 * z))) (rot 1 (α2 * y))) (rot 0 (α1 * 0)) = _
  simp only [mul_zero, rot_zero_angle, tone_tmul, tmul_tone]

/-- **Five is least.** Five sub-steps on axes `a b c b a` with sizes that are
    not zero are not the same map of waves as any list of fewer than five
    sub-steps, whatever its axes and whatever its real sizes. -/
theorem five_is_least (α1 α2 α3 α4 α5 : ℝ) (h1 : α1 ≠ 0) (h2 : α2 ≠ 0) (h3 : α3 ≠ 0)
    (h4 : α4 ≠ 0) (h5 : α5 ≠ 0) (l : List (Axis × ℝ))
    (hl : ∀ h : Axis → ℝ,
      rwave h l = rwave h [(0, α1), (1, α2), (2, α3), (1, α4), (0, α5)]) :
    5 ≤ l.length := by
  have A := two_on_first α1 α3 α5 h1 h3 h5 l
    (fun y z => (hl (hv y 0 z)).trans (five_steps_off_one α1 α2 α3 α4 α5 y z))
  have B := two_on_second α2 α3 α4 h2 h3 h4 l
    (fun y z => (hl (hv 0 y z)).trans (five_steps_off_zero α1 α2 α3 α4 α5 y z))
  have C := one_on_third α1 α3 α5 h3 l
    (fun y z => (hl (hv y 0 z)).trans (five_steps_off_one α1 α2 α3 α4 α5 y z))
  have e := cnt_sum l
  omega

/-- A real-sized sub-step with the axes turned one place. -/
def turnR (s : Axis × ℝ) : Axis × ℝ := (s.1 + 1, s.2)

/-- A turn with the three directions turned one place. -/
def spin3 (t : Turn) : Turn := ⟨t.re, t.k, t.i, t.j⟩

theorem spin3_tmul (p q : Turn) : spin3 (tmul p q) = tmul (spin3 p) (spin3 q) := by
  ext <;> simp only [spin3, tmul] <;> ring

theorem spin3_rot : ∀ (a : Axis) (θ : ℝ), spin3 (rot a θ) = rot (a + 1) θ
  | ⟨0, _⟩, _ => rfl
  | ⟨1, _⟩, _ => rfl
  | ⟨2, _⟩, _ => rfl

theorem rwave_turn (h : Axis → ℝ) :
    ∀ l : List (Axis × ℝ),
      rwave h (l.map turnR) = spin3 (rwave (fun a => h (a + 1)) l)
  | [] => rfl
  | s :: l => by
    show tmul (rwave h (l.map turnR)) (rot (s.1 + 1) (s.2 * h (s.1 + 1)))
        = spin3 (tmul (rwave (fun a => h (a + 1)) l) (rot s.1 (s.2 * h (s.1 + 1))))
    rw [spin3_tmul, spin3_rot, rwave_turn h l]

/-- Two lists that are the same map of waves stay so with the axes turned. -/
theorem turn_same {l l' : List (Axis × ℝ)} (hl : ∀ h : Axis → ℝ, rwave h l = rwave h l') :
    ∀ h : Axis → ℝ, rwave h (l.map turnR) = rwave h (l'.map turnR) := by
  intro h
  rw [rwave_turn, rwave_turn, hl]

theorem axis_three_turns : ∀ a : Axis, a + 1 + 1 + 1 = a := by decide

theorem turnR_three (s : Axis × ℝ) : turnR (turnR (turnR s)) = s := by
  obtain ⟨a, n⟩ := s
  show (a + 1 + 1 + 1, n) = (a, n)
  rw [axis_three_turns]

theorem map_turnR_three :
    ∀ l : List (Axis × ℝ), ((l.map turnR).map turnR).map turnR = l
  | [] => rfl
  | s :: l => by
    show turnR (turnR (turnR s)) :: ((l.map turnR).map turnR).map turnR = s :: l
    rw [turnR_three, map_turnR_three l]

theorem five_frame_zero (l : List (Axis × ℝ))
    (hl : ∀ h : Axis → ℝ, rwave h l = rwave h (realSteps (frame 0))) : 5 ≤ l.length :=
  five_is_least ((1 : ℕ) : ℝ) ((1 : ℕ) : ℝ) ((2 : ℕ) : ℝ) ((1 : ℕ) : ℝ) ((1 : ℕ) : ℝ)
    (by norm_num) (by norm_num) (by norm_num) (by norm_num) (by norm_num) l hl

theorem frame_one_turned : realSteps (frame 1) = (realSteps (frame 0)).map turnR := rfl

theorem frame_two_turned :
    realSteps (frame 2) = ((realSteps (frame 0)).map turnR).map turnR := rfl

theorem five_frame_one (l : List (Axis × ℝ))
    (hl : ∀ h : Axis → ℝ, rwave h l = rwave h (realSteps (frame 1))) : 5 ≤ l.length := by
  have h2 := turn_same (turn_same hl)
  rw [frame_one_turned, map_turnR_three] at h2
  have h5 := five_frame_zero _ h2
  rw [List.length_map, List.length_map] at h5
  exact h5

theorem five_frame_two (l : List (Axis × ℝ))
    (hl : ∀ h : Axis → ℝ, rwave h l = rwave h (realSteps (frame 2))) : 5 ≤ l.length := by
  have h2 := turn_same hl
  rw [frame_two_turned, map_turnR_three] at h2
  have h5 := five_frame_zero _ h2
  rw [List.length_map] at h5
  exact h5

/-- **The frame cannot be written shorter.** No list of fewer than five
    sub-steps, of any axes and any real sizes, is the same map of waves as a
    frame. -/
theorem frame_five_least :
    ∀ (r : Fin 3) (l : List (Axis × ℝ)),
      (∀ h : Axis → ℝ, rwave h l = wave h (frame r)) → 5 ≤ l.length
  | ⟨0, _⟩, l, hl => five_frame_zero l (fun h => (hl h).trans (wave_eq h (frame 0)))
  | ⟨1, _⟩, l, hl => five_frame_one l (fun h => (hl h).trans (wave_eq h (frame 1)))
  | ⟨2, _⟩, l, hl => five_frame_two l (fun h => (hl h).trans (wave_eq h (frame 2)))

theorem cut_at_least_five (c : Cut) (r : Fin 3) : 5 ≤ (cutFrame c r).length := by
  rw [cut_length]
  exact Nat.le_add_right 5 (points c)

/-- What anyone can observe: one world is seen, and it is the plainest one.
What is proved here: five sub-steps on axes `a b c b a` with sizes that are not
zero are not the same map of waves as any list of four or fewer sub-steps, of
any axes and any real sizes; so each of the three frames needs five, the frame
has five, and every cut of it has five or more.
The number, measured: the cuts of the quarter grid have 5 to 12 sub-steps per
frame, and the frame is the one with 5 (record:
`conformance/unify/WORLDS_CENSUS1_STAKE.md`). -/
def Step12Least : Prop :=
  (∀ α1 α2 α3 α4 α5 : ℝ, α1 ≠ 0 → α2 ≠ 0 → α3 ≠ 0 → α4 ≠ 0 → α5 ≠ 0 →
    ∀ l : List (Axis × ℝ),
      (∀ h : Axis → ℝ, rwave h l = rwave h [(0, α1), (1, α2), (2, α3), (1, α4), (0, α5)]) →
      5 ≤ l.length) ∧
  (∀ (r : Fin 3) (l : List (Axis × ℝ)),
    (∀ h : Axis → ℝ, rwave h l = wave h (frame r)) → 5 ≤ l.length) ∧
  (∀ r : Fin 3, (frame r).length = 5) ∧
  (∀ (c : Cut) (r : Fin 3), 5 ≤ (cutFrame c r).length)

theorem step12_five_is_least : Step12Least :=
  ⟨five_is_least, frame_five_least, frame_length, cut_at_least_five⟩

/-- **The drive's beats are the walk's.** Along each axis the beat's hops are
    `CIRISHolon.Drive.undrivenBeat` (four of one half-cell and one of two), the
    beat turned one half-cell further along that axis has the hops of
    `Drive.extraBeat`, and the beat cut finer has those of `Drive.doubledBeat`, each
    up to order; the front along the axis, `span`, is each list's total: `6`, `7`,
    `12`. So `Drive.whole_hop_front` is the front of the walk's own beat. -/
theorem drive_beats_are_the_walks :
    ∀ a : Axis,
      (hopsOn beat a).Perm CIRISHolon.Drive.undrivenBeat ∧
      (hopsOn (driven a 1) a).Perm CIRISHolon.Drive.extraBeat ∧
      (hopsOn (fine beat) a).Perm CIRISHolon.Drive.doubledBeat ∧
      span beat a = CIRISHolon.Drive.undrivenBeat.sum ∧
      span (driven a 1) a = CIRISHolon.Drive.extraBeat.sum ∧
      span (fine beat) a = CIRISHolon.Drive.doubledBeat.sum := by
  decide

/-! ## The read on the walk

The read of `CIRISHolon.Read`, taken at every site, is one of the reads the
steps allow. It acts at one site, so it moves nothing: reach zero, as in steps 1
and 10. It keeps the part of each value along its axis, so a read that does not
change leaves the two sectors of step 5 with the same along-axis part at every
frame, from any start that lies along the axis. -/

/-- The class read, taken at every site. -/
def siteRead (n : Read.Vec) (e : ℝ) (ψ : Site → Read.Vec) : Site → Read.Vec :=
  fun x => Read.read n e (ψ x)

/-- **The read moves nothing.** It has reach zero. -/
theorem siteRead_reach (n : Read.Vec) (e : ℝ) : Reach (siteRead n e) (fun _ => 0) :=
  reach_onsite (fun _ v => Read.read n e v)

/-- The part of a state along the read's axis, site by site. -/
def alongAxis (n : Read.Vec) (ψ : Site → Read.Vec) : Site → ℝ := fun x => Read.dot n (ψ x)

/-- The read keeps the along-axis part (`Read.dot_read`, site by site). -/
theorem alongAxis_siteRead (n : Read.Vec) (hn : Read.dot n n = 1) (e : ℝ)
    (ψ : Site → Read.Vec) : alongAxis n (siteRead n e ψ) = alongAxis n ψ := by
  funext x
  exact Read.dot_read n hn e (ψ x)

/-- A state whose every value lies along the axis is left alone by the read
    (`Read.read_fixes_iff`, site by site). -/
theorem siteRead_fixes (n : Read.Vec) (e : ℝ) (ψ : Site → Read.Vec)
    (h : ∀ x i, ψ x i = Read.dot n (ψ x) * n i) : siteRead n e ψ = ψ := by
  funext x i
  have hi := h x i
  simp only [siteRead, Read.read]
  linear_combination (e - 1) * hi

/-- **No change, no matter, for the class read.** On the walk with any spin rule,
    a read of the class that does not change from frame to frame leaves the
    matter and antimatter sectors with the same along-axis part at every frame,
    from every start that lies along the axis: step 5 for every member. -/
theorem no_change_no_matter_read (S : Spin Read.Vec) (n : Read.Vec) (hn : Read.dot n n = 1)
    (e : ℝ) (ψ0 : Site → Read.Vec) (h0 : ∀ x i, ψ0 x i = Read.dot n (ψ0 x) * n i) (k : ℕ) :
    alongAxis n (matterRun (walkFrame S) (fun _ => siteRead n e) ψ0 k)
      = alongAxis n (antiRun (walkFrame S) (fun _ => siteRead n e) ψ0 k) :=
  no_change_no_matter (walkFrame S) (siteRead n e) ψ0 (alongAxis n)
    (siteRead_fixes n e ψ0 h0) (alongAxis_siteRead n hn e) k

/-! ## The straight line -/

/-- **The straight line.** The twelve steps, in order, on one model. -/
theorem straight_line :
    Step1 ∧ Step2 ∧ Step3 ∧ Step4 ∧ Step5 ∧ Step6 ∧ Step7 ∧ Step8 ∧ Step9 ∧ Step10 ∧
      Step11 ∧ Step12 ∧ Step12Least :=
  ⟨step1_one_cell_per_frame, step2_three_frames_one_beat, step3_thirds,
    step4_frame_read_backward, step5_no_change_no_matter, step6_sixteen, step7_returns,
    step8_speeds, step9_charge_between_reads, step10_speed_limit_is_a_setting,
    step11_cell_and_two_portions, step12_cuts_one_walk, step12_five_is_least⟩

end

end CIRISHolon.StraightLine
