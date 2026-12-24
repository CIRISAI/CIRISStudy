/-
CIRISHolon.DerivedBars: the bar on the hand's difference `d = delta_gamma - delta_f`, derived from the ripples' ask,
and the cell, window and bracket rules that follow from it (`conformance/unify/DERIVED_BARS.md`).

UNCHECKED HERE. Lean is not installed on the machine this file was written on. Owed:
`lake env lean CIRISHolon/DerivedBars.lean`, run from `lean/` on a machine with Lean. No `sorry`, no new axiom.

The record's statements this file stands on, each named on the theorem that uses it:
  * `RipplesEpoch.hand_at_epoch`, `hand_at_epoch_number`, `epoch_window`: a whole last write at frame `t` asks the hand
    `eps <= nu / (2 t)`, `nu = 0.5129` (PLACE-MOVE-1, run), with the last move at `21330 < t < 21480` (the measured
    size of the ripples, `2.099e-9`);
  * `HandEpoch` (header) and `EndToEnd.link_hand`: the hand is light's coupling squared, `3/16` at every scale at and
    above the breaking scale, times the price difference: `(3/16) d`;
  * `EndToEnd.diff_hand_window`, `slopeD_pos`, `lamStar`: on F0, `d` linear on `[0.90, 0.95]` with slope `slopeD`.

PROVED (unchecked here):
  * `barB_num`        The derived bar `B = (16/3) nu / (2 * 21480)` lies in `(6.367e-5, 6.368e-5)`: `3.18` times
                      HAND-6's `b = 2e-5`.
  * `hand_meets`      `|d| <= B` gives the hand `(3/16) |d| <= nu / (2 t)` at every frame `t` up to `21480`: the whole
                      last write at every epoch the ripples allow.
  * `hand_fails_edge` `|d| > B` fails it at the window's edge `t = 21480`: `B` is the largest bar that holds on the
                      whole window.
  * `bar_from_spine` The same, composed from `EndToEnd.light_above` (light's share `3/16`), `RipplesEpoch.epoch_window`
                      (the last move's frame from the ripples' measured `2.099e-9`) and `RipplesEpoch.hand_at_epoch`:
                      `nu` (PLACE-MOVE-1, measured on the kernel) is the one number the spine does not give.
  * `read_factors`, `crossing_lost`  the read's cross-sector factors are below one at every `lam` in `(0, 2)`.
  * `leak_sign_free`, `Kb_sign_free`  the spine's per-hop leak and compounded take are blind to the sign of `k1`.
  * `fix_swap`        a fixed point of `D o G` gives one of `G o D` (section 12.4).
  * `b_inside`        HAND-6's `b = 2e-5` is inside `B`: a ONE-SPEED read under `b` is one under `B`.
  * `one_speed_cell`, `sign_cell`, `apart_cell`
                      A read `r` within `e` of the true `d`: `|r| + e <= B` gives `|d| <= B`; `r > e` gives `d > 0`;
                      `|r| > B + e` gives `|d| > B`.
  * `window_F0`       On F0 the cell `|d| <= B` is the strength window `|l - lambda*| <= B / slopeD`, and that window
                      lies in `(1.931e-4, 1.934e-4)`: line R's `w` and line B's inner cell are one set.
  * `mid_within`      A zero in a bracket of width at most `2 w` lies within `w` of the bracket's middle.
-/
import Mathlib.Tactic
import CIRISHolon.EndToEnd

namespace CIRISHolon.DerivedBars

open CIRISHolon.EndToEnd

noncomputable section

/-- PLACE-MOVE-1's frames per class at unit hand. -/
def nu : ℝ := 0.5129
/-- The upper edge of the last move's frame window (`RipplesEpoch.epoch_window`). -/
def tHi : ℝ := 21480
/-- Light's coupling squared at and above the breaking scale (`EndToEnd.link_hand`). -/
def lightShare : ℝ := 3 / 16
/-- **The derived bar** on `d`: the hand `lightShare * |d|` meets the ripples' `nu / (2 t)` at every `t <= tHi`. -/
def barB : ℝ := nu / (2 * tHi) / lightShare

theorem shareB_pos : 0 < lightShare := by unfold lightShare; norm_num

theorem barB_num : 6.367e-5 < barB ∧ barB < 6.368e-5 := by
  unfold barB nu tHi lightShare; constructor <;> norm_num

theorem share_barB : lightShare * barB = nu / (2 * tHi) := by
  unfold barB lightShare nu tHi; norm_num

/-- `|d| <= B` meets the whole last write at every frame up to the window's edge. -/
theorem hand_meets (d t : ℝ) (ht0 : 0 < t) (ht : t ≤ tHi) (hd : |d| ≤ barB) :
    lightShare * |d| ≤ nu / (2 * t) := by
  have h1 : lightShare * |d| ≤ lightShare * barB := mul_le_mul_of_nonneg_left hd shareB_pos.le
  have h3 : nu / (2 * tHi) ≤ nu / (2 * t) :=
    div_le_div_of_nonneg_left (by unfold nu; norm_num) (by linarith) (by linarith)
  rw [share_barB] at h1
  linarith

/-- `|d| > B` fails it at the window's edge. -/
theorem hand_fails_edge (d : ℝ) (hd : barB < |d|) : nu / (2 * tHi) < lightShare * |d| := by
  have h1 : lightShare * barB < lightShare * |d| := mul_lt_mul_of_pos_left hd shareB_pos
  rw [share_barB] at h1
  exact h1

/-- **The bar from the spine's statements.** With light's coupling at and above the breaking scale
    (`EndToEnd.light_above`, from holonomics at every scale), the ripples' measured size placing the last move
    (`RipplesEpoch.epoch_window`, its hypotheses taken as stated there), and PLACE-MOVE-1's `nu`: a difference within
    `barB` gives a hand whose last write is whole (`RipplesEpoch.hand_at_epoch`), `2 t <= nu / hand`. -/
theorem bar_from_spine (r : Ruled) (v μ : ℝ) (hμ : v ≤ μ) (d t C a2 : ℝ) (ht : 0 < t)
    (ha : a2 = 16 * Real.log 2 / 9) (hC1 : 133.5 < C) (hC2 : C < 134.5)
    (hA : C / (Real.pi * a2 * (6 * t) ^ 2) = 2.099e-9) (hd0 : d ≠ 0) (hd : |d| ≤ barB) :
    2 * t ≤ nu / ((r.lightAt v μ : ℝ) * |d|) := by
  have hw := CIRISHolon.RipplesEpoch.epoch_window t C a2 ht ha hC1 hC2 hA
  have hl : ((r.lightAt v μ : ℚ) : ℝ) = lightShare := by
    rw [(light_above r v μ hμ).1]; unfold lightShare; norm_num
  rw [hl]
  have hpos : 0 < lightShare * |d| := mul_pos shareB_pos (abs_pos.mpr hd0)
  have hm := hand_meets d t ht (by unfold tHi; linarith [hw.2]) hd
  exact (CIRISHolon.RipplesEpoch.hand_at_epoch nu (lightShare * |d|) t hpos ht).2 hm

/-- HAND-6's bar is inside the derived one. -/
theorem b_inside : (2e-5 : ℝ) < barB := by linarith [barB_num.1]

/-- The inner cell, carried with the read's error. -/
theorem one_speed_cell (d r e B : ℝ) (he : |r - d| ≤ e) (hr : |r| + e ≤ B) : |d| ≤ B := by
  have h := abs_sub_abs_le_abs_sub d r
  rw [abs_sub_comm] at he
  linarith

/-- A sign, carried with the read's error. -/
theorem sign_cell (d r e : ℝ) (he : |r - d| ≤ e) (hr : e < r) : 0 < d := by
  have h := (abs_le.mp he).2
  linarith

/-- Apart, carried with the read's error. -/
theorem apart_cell (d r e B : ℝ) (he : |r - d| ≤ e) (hr : B + e < |r|) : B < |d| := by
  have h := abs_sub_abs_le_abs_sub r d
  linarith

/-- **Line B's inner cell is line R's window, on F0.** -/
theorem window_F0 (l : ℝ) :
    (|dLin l| ≤ barB ↔ |l - lamStar| ≤ barB / slopeD) ∧
    (1.931e-4 < barB / slopeD ∧ barB / slopeD < 1.934e-4) := by
  have hk := slopeD_pos
  have hb := barB_num
  have hs : (0 : ℝ) < slopeD := by linarith [hk.1]
  refine ⟨?_, ?_, ?_⟩
  · have h := diff_hand_window 1 barB l one_pos
    simpa using h
  · rw [lt_div_iff₀ hs]; nlinarith [hk.1, hk.2, hb.1, hb.2]
  · rw [div_lt_iff₀ hs]; nlinarith [hk.1, hk.2, hb.1, hb.2]

/-- A zero in a bracket `[a, a + D]`, `D <= 2 w`, lies within `w` of the middle. -/
theorem mid_within (a D w z : ℝ) (hz1 : a ≤ z) (hz2 : z ≤ a + D) (hD : D ≤ 2 * w) :
    |(a + D / 2) - z| ≤ w := by
  rw [abs_le]; constructor <;> linarith

/-! ## Line C on the fresh-reader schedule (`DERIVED_BARS.md` section 12) -/

/-- **The read's factors across sectors are below one at every strength in `(0, 2)`.** A fresh read at `theta_h`,
    `cos 2 theta_h = 1 - lam`, multiplies the coherence between the plane's halves by `1 - lam` and between the plane
    and the rest by `cos theta_h = (1 - lam/2)^(1/2)` (`ReadWidth.record_overlap`, `ReadStack.fresh_two`). -/
theorem read_factors (l : ℝ) (h0 : 0 < l) (h2 : l < 2) :
    |1 - l| < 1 ∧ 0 < Real.sqrt (1 - l / 2) ∧ Real.sqrt (1 - l / 2) < 1 := by
  refine ⟨?_, Real.sqrt_pos.mpr (by linarith), ?_⟩
  · rw [abs_lt]; constructor <;> linarith
  · have h := Real.sqrt_lt_sqrt (by linarith : (0 : ℝ) ≤ 1 - l / 2) (by linarith : 1 - l / 2 < 1)
    rwa [Real.sqrt_one] at h

/-- **A coherence the read crosses keeps its weight only if it is zero.** With `|kappa| < 1`, `kappa^2 a = a` for a
    weight `a >= 0` exactly when `a = 0`. -/
theorem crossing_lost (κ a : ℝ) (hκ : |κ| < 1) (ha : 0 ≤ a) : κ ^ 2 * a = a ↔ a = 0 := by
  constructor
  · intro h
    have hk2 : κ ^ 2 < 1 := by rw [← sq_abs]; nlinarith [abs_nonneg κ]
    by_contra hne
    have hpos : 0 < a := lt_of_le_of_ne ha (Ne.symm hne)
    nlinarith [mul_pos (by linarith : (0 : ℝ) < 1 - κ ^ 2) hpos]
  · intro h; rw [h]; ring

/-- A hop's colour-axis leak does not see the sign of any component of the mode. -/
theorem leak_sign_free (k k' : Fin 3 → ℝ) (h : ∀ a, k' a = k a ∨ k' a = -k a) (t : Fin 3 × ℕ) :
    CIRISHolon.ReadLeak.leak k' t = CIRISHolon.ReadLeak.leak k t := by
  unfold CIRISHolon.ReadLeak.leak
  rcases h t.1 with e | e
  · rw [e]
  · rw [e, show (t.2 : ℝ) * -k t.1 / 2 = -((t.2 : ℝ) * k t.1 / 2) by ring, Real.sin_neg, neg_sq]

/-- **The spine's take is the same on both members.** The compounded leak `Kb` (`CompoundKeep.Kb`) at a mode equals
    its value with any component's sign turned: at `k1 = +pi/4` and `-pi/4` it is one number. -/
theorem Kb_sign_free (lam : ℝ) (k k' : Fin 3 → ℝ) (h : ∀ a, k' a = k a ∨ k' a = -k a) :
    CIRISHolon.CompoundKeep.Kb lam k' = CIRISHolon.CompoundKeep.Kb lam k := by
  have hf : CIRISHolon.CompoundKeep.hopFactor lam k' = CIRISHolon.CompoundKeep.hopFactor lam k := by
    funext t; unfold CIRISHolon.CompoundKeep.hopFactor; rw [leak_sign_free k k' h t]
  unfold CIRISHolon.CompoundKeep.Kb CIRISHolon.CompoundKeep.beatKeep CIRISHolon.CompoundKeep.keepOn
  rw [hf]

/-- **Fixed points pass between `D o G` and `G o D`** (section 12.4): a fixed point `x` of `D o G` gives the fixed point
    `G x` of `G o D`. -/
theorem fix_swap {α : Type*} (D G : α → α) (x : α) (h : D (G x) = x) : G (D (G x)) = G x := by
  rw [h]

end

end CIRISHolon.DerivedBars
