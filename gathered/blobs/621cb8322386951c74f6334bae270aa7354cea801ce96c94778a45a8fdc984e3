/-
CIRISHolon.SO10ForcedDraft: task A12, the SO(10) question. DRAFT, not imported by the root,
written 2026-12-19 by the CIRISHolon forward study (Claude Opus 5.5 on the forward-study step);
unreviewed. Statements are the intended ones; every one below is proved here (no `sorry`), and
what is not stated is listed as OWED at the end.

THE QUESTION. How much of one generation's Spin(10) sixteen does the walk FORCE, and how much is
chosen or inherited? The record (SIXTEEN-FORCED-1; `Forced.lean`) says "nothing in the sixteen is
read off the charges". The five-bit code is Baez and Huerta's, the spinor construction Wilczek
and Zee's, SO(10) Georgi's and Fritzsch and Minkowski's (STEELMAN.md:374-394); paper II says
"the uniqueness statement concerns this encoding" (papers/II.md:41-42).

1. THE INPUT, each with its standing.
   * the sixteen states, 8 corners times 2 beat sectors: DEFINITION (`Forced.State`);
     the product of two records' objects (GENERATIONS1 nodes, FRAME-SIXTEEN-1 sectors).
   * the corner bits: DEFINITION of a corner (`Forced.corner`).
   * the corner parity is the quasi-energy: PROVED from the frame's definition
     (`input_parity_is_quasi_energy`, from `Forced.odd_iff_phase`).
   * the beat bit: DEFINITION (`State`'s fourth bit); its being the first weak bit is an
     IDENTIFICATION (`Forced.wordOf`).
   * the read-moment charge `b + |n|/3 - 1`: written on corner bits; measured by read moment on
     another instrument (FRAME-SIXTEEN-1 S1) and carried to corner bits by assumption
     (study/forward/STEELMAN_EVALUATION.md, row 381/390): an IDENTIFICATION here (`readQ6`).
   * the chirality label on the symmetric step: a RUN only (sixteen_forced1/run.txt); not in Lean.

2. THE COUNT OVER ALTERNATIVES (colour = corner bits and first weak bit = beat held fixed;
   the second weak bit any function of the state; 65,536 functions, walked by `cnt`).
   * one generation's `(4 T3, 12 Y)`: 1 (`count_gen`, the record's `reading_forced`);
   * the four abelian anomaly sums zero: 1,602 (`count_af`);
   * anomaly-free AND chiral: 2, the forced reading and its complement (`count_af_chiral`,
     `af_chiral_iff`), whose tables are the generation and its conjugate (`compare_target`).
   * inside the class of rules reading only (beat, corner parity): 16 rules, 16 distinct tables
     (`be_counts`, `be_tables_distinct`); 6 anomaly-free, 2 anomaly-free and chiral, 1 generation.
   * inside the class reading (beat, |n|): 256 rules, 256 distinct tables (`bn_counts`,
     `bn_tables_distinct`); 18 anomaly-free, 2 anomaly-free and chiral, 1 generation.
   * the 65,536 readings do NOT give 65,536 tables (`tables_not_injective`): the table depends on
     the state only through (beat, |n|) and the count of ones in each such class; by enumeration
     outside Lean, 4,096 distinct tables, 256 of them with one reading (OWED in Lean).
     CHANCE_LEDGER.md:79 says "each assignment gives a different table": that is false.

3. CODE OR GROUP (discrete part only). The Weyl group of D5 (permutations of the five bits with
   an even number of flips, 1,920 elements) maps the sixteen to itself (`weyl_preserves_allowed`).
   Of the 1,920, exactly 6 keep every allowed word's walk labels (beat bit and |n|), and the
   same 6 keep every word's `(4 T3, 12 Y)` and every word's charge: the colour permutations
   (`walk_compatible_six`, `charge_preserving_six`, `ty_preserving_six`). The walk's labels carry
   the Weyl group of the colour SU(3) and nothing more of SO(10)'s. The continuous generators
   (does any element of so(10), su(5), Pati-Salam or the SM algebra commute with the walk's step)
   need the step on the 16 states in Lean: OWED.

4. INDEPENDENCE FROM THE TARGET. `af_chiral_iff` characterises the forced reading (up to the
   complement) by anomaly freedom and chirality alone, with no target table. Only then
   `compare_target` compares with `smGen`. A planted target (`plant`, the positron's
   hypercharge negated) has no reading at all (`plant_no_reading`), and is not the table of
   either anomaly-free chiral reading (`plant_fails`).

THE RELATIONAL MISFITS. One state holds its `(4 T3, 12 Y)` pair and its charge; anomaly freedom
and chirality are properties of the SET: no lone word but the singlet has zero hypercharge
(`lone_word_hypercharge`), while the sixteen's sums vanish together (`charge_sums_vanish`).
The reader: the charge is read at the read place (`charge_is_read_place`, hypothesis
`Phi k ≠ 0`); this file does not add a reader.

WHAT THE ANOMALY SUMS ARE HERE. The four abelian sums of the instrument
(`sixteen_forced.rs`, `anomalies_zero`): sum Y, sum Y^3, sum Y over words with T3 ≠ 0, sum Y
over words with |n| not 0 or 3. They are sums over a code, not traces over a representation;
for an assignment that is not a generation the "doublet" words need not pair.

COMPUTED OUTSIDE LEAN (exact enumerations in the forward study's scratch, unreviewed; Lean
statements OWED): the 65,536 readings give 4,096 distinct tables, 256 with one reading; over the
96 identifications times 65,536, each identification has exactly one generation reading, and
anomaly-free with chiral is 192 = the 96 generation readings and the 96 conjugate ones, 6 of
which meet the walk's charge; with all five bits any affine Boolean function of the four state
bits (2^25 assignments), 322,560 give the generation table, 6 of them with the walk's charge,
and anomaly-free, chiral and one word per state is exactly generation or conjugate (645,120);
over all C(32,16) = 601,080,390 sixteen-word subsets, 2 carry the generation table and
1,592,636 are anomaly-free and chiral.

OWED. (a) The counts just listed, in Lean. (b) The continuous question: the walk's step on the
16 states in Lean and which generators of so(10), su(5), su(4)+su(2)+su(2), su(3)+su(2)+u(1)
commute with it. (c) The chirality label on the symmetric step (run only). (d) That
`b + |n|/3 - 1` is the walk's charge on corner bits (B17a's current). (e) A literature check,
not done here: that the parity-fixed five-bit code is the standard weight code of the Spin(10)
spinor 16, and anomaly cancellation in the 16.
-/
import CIRISHolon.Forced
import Mathlib.GroupTheory.Perm.DomMulAct

namespace CIRISHolon.SO10ForcedDraft

open CIRISHolon.StraightLine CIRISHolon.Forced

/-! ## 1. The input -/

/-- **Sixteen states**: the eight corners times the two beat sectors. A definition. -/
theorem input_states : Fintype.card State = 16 := by decide

/-- **The corner parity is the quasi-energy** (proved from the frame's definition). -/
theorem input_parity_is_quasi_energy (s : State) :
    odd s = true ↔ frameCos (corner (stateCorner s) 0) (corner (stateCorner s) 1)
      (corner (stateCorner s) 2) = -1 :=
  odd_iff_phase s

/-- Six times the read-moment charge `b + |n|/3 - 1`, written on corner bits. An
    identification: measured by read moment on FRAME-SIXTEEN-1 and carried to corner bits. -/
def readQ6 (s : State) : ℤ :=
  6 * (s.2.2.2.toNat : ℤ) + 2 * ((s.1.toNat + s.2.1.toNat + s.2.2.1.toNat : ℕ) : ℤ) - 6

/-- The sixteen states in `Forced.stateAt`'s order. -/
def sts : List State := (List.range 16).map stateAt

/-! ## 2. The count over alternatives -/

/-- What a set of words carries, summed word by word: the census of its `(4 T3, 12 Y)`, the
    census of the negated pairs, and the four abelian anomaly sums. -/
structure Acc where
  cen : ℕ
  neg : ℕ
  y1 : ℤ
  y3 : ℤ
  yd : ℤ
  yc : ℤ
deriving DecidableEq

def Acc.add (a b : Acc) : Acc :=
  ⟨a.cen + b.cen, a.neg + b.neg, a.y1 + b.y1, a.y3 + b.y3, a.yd + b.yd, a.yc + b.yc⟩

def Acc.zero : Acc := ⟨0, 0, 0, 0, 0, 0⟩

theorem Acc.add_assoc (a b c : Acc) : (a.add b).add c = a.add (b.add c) := by
  cases a; cases b; cases c; simp only [Acc.add, Acc.mk.injEq]; omega

theorem Acc.add_zero (a : Acc) : a.add Acc.zero = a := by
  cases a; simp [Acc.add, Acc.zero]

theorem Acc.zero_add (a : Acc) : Acc.zero.add a = a := by
  cases a; simp [Acc.add, Acc.zero]

/-- The code of a pair `(4 T3, 12 Y)`, as `Forced.bin` gives it. -/
def qcode (t y : ℤ) : ℕ := 25 * ((t + 2) / 2).toNat + (y + 12).toNat

/-- One word's contribution. -/
def contrib (w : Word) : Acc :=
  ⟨17 ^ qcode (isospin4 w) (hyper12 w), 17 ^ qcode (-isospin4 w) (-hyper12 w), hyper12 w,
    hyper12 w ^ 3, if isospin4 w ≠ 0 then hyper12 w else 0,
    if stepCount w = 0 ∨ stepCount w = 3 then 0 else hyper12 w⟩

/-- The sum over states, each given its second weak bit from the list. -/
def accOf : List State → List Bool → Acc
  | s :: ss, b :: bs => (contrib (wordOf s b)).add (accOf ss bs)
  | _, _ => Acc.zero

def isGen (a : Acc) : Bool := a.cen == Forced.target
def isAF (a : Acc) : Bool := a.y1 == 0 && a.y3 == 0 && a.yd == 0 && a.yc == 0
def isChiral (a : Acc) : Bool := a.cen != a.neg
def isAFC (a : Acc) : Bool := isAF a && isChiral a

/-- Every assignment of `n` bits, true first. -/
def assigns : ℕ → List (List Bool)
  | 0 => [[]]
  | n + 1 => (assigns n).map (List.cons true) ++ (assigns n).map (List.cons false)

theorem mem_assigns : ∀ (n : ℕ) (bs : List Bool), bs ∈ assigns n ↔ bs.length = n
  | 0, bs => by cases bs <;> simp [assigns]
  | n + 1, bs => by
    cases bs with
    | nil => simp [assigns]
    | cons b bs => cases b <;> simp [assigns, mem_assigns n]

theorem assigns_nodup : ∀ n : ℕ, (assigns n).Nodup
  | 0 => by simp [assigns]
  | n + 1 => by
    simp only [assigns]
    rw [List.nodup_append]
    refine ⟨(assigns_nodup n).map (fun _ _ h => by simpa using h),
      (assigns_nodup n).map (fun _ _ h => by simpa using h), ?_⟩
    intro x hx hy
    simp only [List.mem_map] at hx hy
    obtain ⟨a, -, rfl⟩ := hx
    obtain ⟨b, -, hb⟩ := hy
    simp at hb

theorem length_assigns : ∀ n : ℕ, (assigns n).length = 2 ^ n
  | 0 => rfl
  | n + 1 => by simp [assigns, length_assigns n, pow_succ]; omega

/-- Count the assignments, state by state, whose sum meets `P`. -/
def cnt (P : Acc → Bool) : List State → Acc → ℕ
  | [], acc => if P acc then 1 else 0
  | s :: ss, acc =>
      cnt P ss (acc.add (contrib (wordOf s true))) + cnt P ss (acc.add (contrib (wordOf s false)))

theorem cnt_spec (P : Acc → Bool) : ∀ (ss : List State) (acc : Acc),
    cnt P ss acc = ((assigns ss.length).filter fun bs => P (acc.add (accOf ss bs))).length
  | [], acc => by
    simp only [cnt, List.length_nil, assigns, accOf, Acc.add_zero]
    cases h : P acc <;> simp [h]
  | s :: ss, acc => by
    simp only [cnt, List.length_cons, assigns, List.filter_append, List.length_append,
      List.filter_map, List.length_map]
    rw [cnt_spec P ss, cnt_spec P ss]
    congr 2 <;> apply List.filter_congr <;> intro bs _ <;>
      simp [Function.comp, accOf, Acc.add_assoc]

/-- The number of the `2 ^ 16` assignments meeting `P`. -/
theorem count_eq (P : Acc → Bool) :
    ((assigns 16).filter fun bs => P (accOf sts bs)).length = cnt P sts Acc.zero := by
  rw [cnt_spec]; simp [Acc.zero_add, sts]

theorem assigns_card : (assigns 16).length = 65536 := by rw [length_assigns]; rfl

set_option maxRecDepth 1000000 in
/-- **One generation: 1 of 65,536** (the record's count, walked again here). -/
theorem count_gen : cnt isGen sts Acc.zero = 1 := by decide!

set_option maxRecDepth 1000000 in
/-- **Anomaly-free: 1,602 of 65,536.** -/
theorem count_af : cnt isAF sts Acc.zero = 1602 := by decide!

set_option maxRecDepth 1000000 in
/-- **Anomaly-free and chiral: 2 of 65,536.** -/
theorem count_af_chiral : cnt isAFC sts Acc.zero = 2 := by decide!

/-- The forced assignment and its complement. -/
def fA : List Bool := sts.map forcedBit
def cA : List Bool := sts.map fun s => !forcedBit s

theorem fA_eq : fA = forcedL table := by decide

/-- Walk every assignment: true when every one meeting `P` is the forced one or its
    complement. -/
def search2 (P : Acc → Bool) : List State → Acc → Bool → Bool → Bool
  | [], acc, sf, sc => !P acc || sf || sc
  | s :: ss, acc, sf, sc =>
      search2 P ss (acc.add (contrib (wordOf s true))) (sf && forcedBit s) (sc && !forcedBit s) &&
      search2 P ss (acc.add (contrib (wordOf s false))) (sf && !forcedBit s) (sc && forcedBit s)

theorem search2_spec (P : Acc → Bool) : ∀ (ss : List State) (acc : Acc) (sf sc : Bool),
    search2 P ss acc sf sc = true → ∀ bs : List Bool, bs.length = ss.length →
      P (acc.add (accOf ss bs)) = true →
      (sf = true ∧ bs = ss.map forcedBit) ∨ (sc = true ∧ bs = ss.map fun s => !forcedBit s)
  | [], acc, sf, sc, h, bs, hl, hp => by
    have hb : bs = [] := List.length_eq_zero.mp (by simpa using hl)
    subst hb
    simp only [accOf, Acc.add_zero] at hp
    simp only [search2, hp, Bool.not_true, Bool.false_or, Bool.or_eq_true] at h
    simpa using h
  | s :: ss, acc, sf, sc, h, bs, hl, hp => by
    match bs, hl, hp with
    | [], hl, _ => simp at hl
    | b :: bs', hl, hp =>
      simp only [search2, Bool.and_eq_true] at h
      have hl' : bs'.length = ss.length := by simpa using hl
      cases b with
      | true =>
        have hp' : P ((acc.add (contrib (wordOf s true))).add (accOf ss bs')) = true := by
          simpa [accOf, Acc.add_assoc] using hp
        rcases search2_spec P ss _ _ _ h.1 bs' hl' hp' with ⟨hs, hb⟩ | ⟨hs, hb⟩
        · simp only [Bool.and_eq_true] at hs
          exact Or.inl ⟨hs.1, by rw [hb]; simp [hs.2]⟩
        · simp only [Bool.and_eq_true, Bool.not_eq_true'] at hs
          exact Or.inr ⟨hs.1, by rw [hb]; simp [hs.2]⟩
      | false =>
        have hp' : P ((acc.add (contrib (wordOf s false))).add (accOf ss bs')) = true := by
          simpa [accOf, Acc.add_assoc] using hp
        rcases search2_spec P ss _ _ _ h.2 bs' hl' hp' with ⟨hs, hb⟩ | ⟨hs, hb⟩
        · simp only [Bool.and_eq_true, Bool.not_eq_true'] at hs
          exact Or.inl ⟨hs.1, by rw [hb]; simp [hs.2]⟩
        · simp only [Bool.and_eq_true] at hs
          exact Or.inr ⟨hs.1, by rw [hb]; simp [hs.2]⟩

set_option maxRecDepth 1000000 in
theorem search2_all : search2 isAFC sts Acc.zero true true = true := by decide!

/-- **Anomaly freedom and chirality alone fix the reading, up to the complement.** No target
    table enters: of the 65,536 second weak bits, a set is anomaly-free and chiral exactly when it
    is the forced reading or its complement. -/
theorem af_chiral_iff (bs : List Bool) (hl : bs.length = 16) :
    isAFC (accOf sts bs) = true ↔ bs = fA ∨ bs = cA := by
  constructor
  · intro h
    have := search2_spec isAFC sts Acc.zero true true search2_all bs (by rw [hl]; rfl)
      (by rw [Acc.zero_add]; exact h)
    rcases this with ⟨-, hb⟩ | ⟨-, hb⟩
    · exact Or.inl hb
    · exact Or.inr hb
  · rintro (rfl | rfl) <;> decide

/-- The census of `accOf` is `Forced.censusL`. -/
theorem accOf_cen (is : List ℕ) (bs : List Bool) :
    (accOf (is.map stateAt) bs).cen =
      censusL (is.map fun i => (bin (stateAt i) true, bin (stateAt i) false, forcedBit (stateAt i))) bs := by
  induction is generalizing bs with
  | nil => cases bs <;> rfl
  | cons i is ih =>
    cases bs with
    | nil => rfl
    | cons b bs =>
      simp only [List.map_cons, accOf, censusL, Acc.add, ih]
      cases b <;> rfl

theorem accOf_cen_qn (bs : List Bool) :
    (accOf sts bs).cen = ((qnList bs).map qnCode).sum := by
  rw [← censusL_eq, table_eq]; exact accOf_cen _ bs

/-- The negation of a multiset of pairs. -/
def negM (m : Multiset (ℤ × ℤ)) : Multiset (ℤ × ℤ) := m.map fun p => (-p.1, -p.2)

set_option maxRecDepth 100000 in
/-- **Only then, the comparison.** The forced reading's table is `smGen`, the complement's is
    its conjugate, and they differ: the target picks one of the two, an orientation. -/
theorem compare_target :
    (qnList fA : Multiset (ℤ × ℤ)) = smGen ∧ (qnList cA : Multiset (ℤ × ℤ)) = negM smGen ∧
    smGen ≠ negM smGen := by
  refine ⟨by rw [fA_eq]; exact forced_is_generation, by decide, by decide⟩

/-- **A planted target**: `smGen` with the positron's hypercharge negated. -/
def plant : Multiset (ℤ × ℤ) :=
  ↑([(2, 2), (2, 2), (2, 2), (-2, 2), (-2, 2), (-2, 2),
    (0, -8), (0, -8), (0, -8), (0, 4), (0, 4), (0, 4),
    (2, -6), (-2, -6), (0, -12), (0, 0)] : List (ℤ × ℤ))

def plantCensus : ℕ := ((plant.map qnCode).sum)

theorem plantCensus_eq : plantCensus = ((([(2, 2), (2, 2), (2, 2), (-2, 2), (-2, 2), (-2, 2),
    (0, -8), (0, -8), (0, -8), (0, 4), (0, 4), (0, 4),
    (2, -6), (-2, -6), (0, -12), (0, 0)] : List (ℤ × ℤ)).map qnCode).sum) := rfl

set_option maxRecDepth 1000000 in
theorem count_plant : cnt (fun a => a.cen == plantCensus) sts Acc.zero = 0 := by
  rw [plantCensus_eq]; decide!

/-- **The planted target has no reading**: the record's procedure, run against a different
    table, fails. -/
theorem plant_no_reading (bs : List Bool) (hl : bs.length = 16) :
    (qnList bs : Multiset (ℤ × ℤ)) ≠ plant := by
  intro h
  have hc : (accOf sts bs).cen = plantCensus := by
    rw [accOf_cen_qn, plantCensus]
    have := congrArg (fun m : Multiset (ℤ × ℤ) => (m.map qnCode).sum) h
    simpa using this
  have h0 := count_plant
  rw [← count_eq] at h0
  have hmem : bs ∈ (assigns 16).filter fun bs => (accOf sts bs).cen == plantCensus := by
    rw [List.mem_filter, mem_assigns]; exact ⟨hl, by simp [hc]⟩
  rw [List.length_eq_zero] at h0
  rw [h0] at hmem
  simp at hmem

set_option maxRecDepth 100000 in
/-- The planted target is the table of neither anomaly-free chiral reading. -/
theorem plant_fails (bs : List Bool) (hl : bs.length = 16) (h : isAFC (accOf sts bs) = true) :
    (qnList bs : Multiset (ℤ × ℤ)) ≠ plant := by
  rcases (af_chiral_iff bs hl).mp h with rfl | rfl <;> decide

/-! ### The rule classes -/

/-- A rule reading the beat bit and the corner parity, indexed `0 ≤ r < 16`. -/
def beRule (r : ℕ) (s : State) : Bool := r.testBit (2 * s.2.2.2.toNat + (odd s).toNat)

/-- A rule reading the beat bit and the number of `π`s, indexed `0 ≤ r < 256`. -/
def bnRule (r : ℕ) (s : State) : Bool :=
  r.testBit (4 * s.2.2.2.toNat + (s.1.toNat + s.2.1.toNat + s.2.2.1.toNat))

set_option maxRecDepth 1000000 in
/-- **The rules of (beat, parity)**: 16 rules; 1 generation, 6 anomaly-free, 2 anomaly-free and
    chiral. -/
theorem be_counts :
    ((List.range 16).filter fun r => isGen (accOf sts (sts.map (beRule r)))).length = 1 ∧
    ((List.range 16).filter fun r => isAF (accOf sts (sts.map (beRule r)))).length = 6 ∧
    ((List.range 16).filter fun r => isAFC (accOf sts (sts.map (beRule r)))).length = 2 := by
  decide!

set_option maxRecDepth 1000000 in
theorem be_tables_distinct :
    ((List.range 16).map fun r => (accOf sts (sts.map (beRule r))).cen).Nodup := by decide!

set_option maxRecDepth 1000000 in
/-- **The rules of (beat, |n|)**: 256 rules; 1 generation, 18 anomaly-free, 2 anomaly-free and
    chiral. -/
theorem bn_counts :
    ((List.range 256).filter fun r => isGen (accOf sts (sts.map (bnRule r)))).length = 1 ∧
    ((List.range 256).filter fun r => isAF (accOf sts (sts.map (bnRule r)))).length = 18 ∧
    ((List.range 256).filter fun r => isAFC (accOf sts (sts.map (bnRule r)))).length = 2 := by
  decide!

set_option maxRecDepth 1000000 in
theorem bn_tables_distinct :
    ((List.range 256).map fun r => (accOf sts (sts.map (bnRule r))).cen).Nodup := by decide!

set_option maxRecDepth 100000 in
/-- **Two readings, one table** (against CHANCE_LEDGER.md:79): the forced reading with the
    second state's bit flipped and with the third state's bit flipped differ, and carry the same
    `(4 T3, 12 Y)`. -/
theorem tables_not_injective :
    let b1 := fA.set 1 true
    let b2 := fA.set 2 true
    b1 ≠ b2 ∧ (qnList b1 : Multiset (ℤ × ℤ)) = qnList b2 := by
  decide

/-! ## 3. Code or group: the Weyl group of D5 on the sixteen -/

def toF (w : Word) : Fin 5 → Bool := ![w.1, w.2.1, w.2.2.1, w.2.2.2.1, w.2.2.2.2]
def ofF (f : Fin 5 → Bool) : Word := (f 0, f 1, f 2, f 3, f 4)

/-- A signed permutation of the five bits. -/
def act (p : Equiv.Perm (Fin 5)) (fl : Fin 5 → Bool) (w : Word) : Word :=
  ofF fun i => xor (toF w (p i)) (fl i)

/-- An even number of flips. -/
def evenFlip (fl : Fin 5 → Bool) : Bool :=
  ((fl 0).toNat + (fl 1).toNat + (fl 2).toNat + (fl 3).toNat + (fl 4).toNat) % 2 == 0

abbrev G5 := Equiv.Perm (Fin 5) × (Fin 5 → Bool)

set_option maxRecDepth 1000000 in
set_option maxHeartbeats 0 in
/-- **W(D5) has 1,920 elements and keeps the sixteen.** -/
theorem weyl_count_and_keeps :
    (Finset.univ.filter fun g : G5 => evenFlip g.2).card = 1920 ∧
    ∀ g : G5, evenFlip g.2 = true → ∀ w : Word, Allowed w → Allowed (act g.1 g.2 w) := by
  decide!

set_option maxRecDepth 1000000 in
set_option maxHeartbeats 0 in
/-- **The walk's labels keep 6 of 1,920**: the elements of W(D5) that keep every allowed word's
    beat bit and number of `π`s are the six colour permutations. -/
theorem walk_compatible_six :
    (Finset.univ.filter fun g : G5 => evenFlip g.2 ∧ ∀ w : Word, Allowed w →
      (act g.1 g.2 w).2.2.2.1 = w.2.2.2.1 ∧ stepCount (act g.1 g.2 w) = stepCount w).card = 6 := by
  decide!

set_option maxRecDepth 1000000 in
set_option maxHeartbeats 0 in
/-- The same six keep every word's charge. -/
theorem charge_preserving_six :
    (Finset.univ.filter fun g : G5 => evenFlip g.2 ∧ ∀ w : Word, Allowed w →
      charge6 (act g.1 g.2 w) = charge6 w).card = 6 := by
  decide!

set_option maxRecDepth 1000000 in
set_option maxHeartbeats 0 in
/-- The same six keep every word's `(4 T3, 12 Y)`. -/
theorem ty_preserving_six :
    (Finset.univ.filter fun g : G5 => evenFlip g.2 ∧ ∀ w : Word, Allowed w →
      isospin4 (act g.1 g.2 w) = isospin4 w ∧ hyper12 (act g.1 g.2 w) = hyper12 w).card = 6 := by
  decide!

/-! ## The relational misfits: what one word holds, what only the set holds -/

set_option maxRecDepth 100000 in
/-- **One word alone is anomalous**: of the sixteen, only the singlet has zero hypercharge. The
    sums vanish for the set (`StraightLine.charge_sums_vanish`), not word by word. -/
theorem lone_word_hypercharge :
    (Finset.univ.filter fun w : Word => Allowed w ∧ hyper12 w = 0).card = 1 := by
  decide

-- AXIOMS-BEGIN
#print axioms count_af_chiral
#print axioms af_chiral_iff
#print axioms compare_target
#print axioms plant_no_reading
#print axioms plant_fails
#print axioms bn_counts
#print axioms tables_not_injective
#print axioms walk_compatible_six
#print axioms weyl_count_and_keeps
#print axioms lone_word_hypercharge
-- AXIOMS-END

end CIRISHolon.SO10ForcedDraft

/-
CIRISHolon.SO10ForcedOwed: task A12, the SO(10) question. STAKE DRAFT 3, not imported by the root,
written 2026-12-19 by the CIRISHolon forward study (step 4, mend after a fourth reader); unreviewed.

This file holds what `conformance/unify/SO10_FORCED_STAKE.md` (draft 3) stakes beyond what
`SO10ForcedDraft.lean` (commit 1084b15e) already proves, and nothing else. Statements drafted in
draft 2 that draft 3 defers to a second stake (the tables, the sums table, the 96-way corollary
and the label commutants) were moved, unchanged, to
`conformance/unify/so10_forced_runs/SO10ForcedDeferred.lean`; they are not staked here.

A statement proved here is proved by `decide` or a short term; every `sorry` is a theorem the
stake owes, to be reported after the freeze as PROVED AS STATED, PROVED WITH AN ADDED HYPOTHESIS
(named), REFUTED (with the counterexample proved), or NOT DECIDED. A `sorry` is allowed in this
file and in no file the root imports.

What no statement here assumes: no statement takes `smGen`, `Forced.target`, a target TABLE, or
a symmetry of the sixteen as a hypothesis. The target's charge formulas and multiplet assignment
DO enter, as inherited definitions: `hyper12`, `isospin4`, `charge6` (Baez and Huerta's code,
written from the Standard Model's `Y`, `T3` and `Q`) and the doublet and triplet predicates of
`SO10ForcedDraft.contrib`. No statement contains a reader: the read charge enters as the formula
`readQ6`, which section 2b proves is the code's own `charge6` on the record's labels
(`readQ6_is_code_charge`). That it is what a walk reads is FRAME-SIXTEEN-1's measurement, on one
kept reader, taken as generated.

THE QUESTION THIS FILE ASKS. The sixteen words as a SET are the same under every one-to-one map of
the states to the four-bit prefixes (the parity completion of every prefix is one of them). What a
map decides is which walk state is called which word. The fifth bit is the walk's quasi-energy
only for maps in the PARITY CLASS (`inParityClass`), 2 (8!)^2 of 16!, that is 2 in 12,870
(`parity_class_count`, owed). Section 2b asks which maps the walk's read charges select.
-/

namespace CIRISHolon.SO10ForcedOwed

open CIRISHolon.StraightLine CIRISHolon.Forced CIRISHolon.SO10ForcedDraft

-- Assembled at the run (SO10-FORCED-1). Seen at G1 run 1: in this one file, after the draft's and
-- this namespace's walks, later kernel checks (even of the one-line `plant2`) stop with "(kernel)
-- deterministic timeout" at the default limit, while each passes with this namespace elaborated
-- against the draft's olean. The heartbeat limit is lifted for this namespace only. A resource
-- option: no statement or body depends on it.
set_option maxHeartbeats 0

/-! ## 1. The input: what `forced` means in the spine -/

/-- The forced bit is the five-bit parity rule solved for the fifth bit. -/
theorem forcedBit_is_parity_rule : ∀ s : State, forcedBit s = decide (Allowed (wordOf s true)) := by
  decide

/-- `charge6` does not read the fifth bit, so `forced_charge` holds for either fifth bit. -/
theorem charge_ignores_w2 : ∀ (s : State) (b : Bool), charge6 (wordOf s b) = charge6 (wordOf s (!b)) := by
  decide

/-- The complement of the forced bit is never allowed: it gives the other parity, whose table is
    the negated one (`StraightLine.other_parity`). The choice of the sixteen over its conjugate is
    the leading `!` of `forcedBit`. -/
theorem complement_other_parity : ∀ s : State, ¬ Allowed (wordOf s (!forcedBit s)) := by
  decide

/-- K1, the corner parity, as a label on words. -/
def parityL (w : Word) : ℕ := (xor w.1 (xor w.2.1 w.2.2.1)).toNat

/-- K1 on the frame: the label is the frame's sign at the node. Proved from the spine, at the
    corner momenta (that the sixteen states sit there is GENERATIONS1 N1, taken as generated). -/
theorem parityL_is_quasi_energy (s : State) :
    parityL (wordOf s (forcedBit s)) = 1 ↔
      frameCos (corner (stateCorner s) 0) (corner (stateCorner s) 1) (corner (stateCorner s) 2) = -1 := by
  rw [← odd_iff_phase s]
  rcases s with ⟨a, b, c, d⟩
  cases a <;> cases b <;> cases c <;> cases d <;> decide

/-! ## 2. Prefix maps: the fifth bit is the code's, given a map in the parity class -/

/-- A state's word under a map `e` of the states to four-bit prefixes, the fifth bit free. -/
def wordVia (e : State → Bool × Bool × Bool × Bool) (s : State) (w2 : Bool) : Word :=
  ((e s).1, (e s).2.1, (e s).2.2.1, (e s).2.2.2, w2)

/-- The sum over states under `e`. -/
def accVia (e : State → Bool × Bool × Bool × Bool) : List State → List Bool → Acc
  | s :: ss, b :: bs => (contrib (wordVia e s b)).add (accVia e ss bs)
  | _, _ => Acc.zero

/-- The parity completion of a prefix: the fifth bit that makes the word allowed. -/
def parityBit (p : Bool × Bool × Bool × Bool) : Bool :=
  decide (Allowed (p.1, p.2.1, p.2.2.1, p.2.2.2, true))

/-- `wordOf` is `wordVia` at the identity. -/
theorem wordVia_id : ∀ (s : State) (b : Bool), wordVia id s b = wordOf s b := by decide

/-- The parity completion, read on a prefix, is the walk's forced bit read on the same four bits
    taken as a state. So `parityBit ∘ e = forcedBit` says `e` keeps the walk's quasi-energy. -/
theorem parityBit_eq_forcedBit : ∀ p : State, parityBit p = forcedBit p := by decide

/-! ### Proof helpers for the owed statements (added at the run; no definition, theorems only) -/

theorem owed_sts_nodup : sts.Nodup := by decide

theorem owed_mem_sts : ∀ s : State, s ∈ sts := by decide

theorem owed_sts_length : sts.length = 16 := by decide

theorem owed_sts_get : ∀ s : State,
    sts[s.1.toNat + 2 * s.2.1.toNat + 4 * s.2.2.1.toNat + 8 * s.2.2.2.toNat]? = some s := by
  decide

theorem owed_idx_stateAt : ∀ i : Fin 16,
    (stateAt i.val).1.toNat + 2 * (stateAt i.val).2.1.toNat + 4 * (stateAt i.val).2.2.1.toNat +
      8 * (stateAt i.val).2.2.2.toNat = i.val := by
  decide

/-- Every list of sixteen bits is a function of the states, read in `sts`'s order. -/
theorem owed_list_eq (bs : List Bool) (hl : bs.length = 16) :
    ∃ g : State → Bool, bs = sts.map g := by
  refine ⟨fun s => bs.getD (s.1.toNat + 2 * s.2.1.toNat + 4 * s.2.2.1.toNat + 8 * s.2.2.2.toNat) false, ?_⟩
  apply List.ext_getElem?
  intro n
  rcases Nat.lt_or_ge n 16 with hn | hn
  · rw [List.getElem?_map]
    have hs : sts[n]? = some (stateAt n) := by
      simp [sts, List.getElem?_map, List.getElem?_range hn]
    rw [hs, Option.map_some', owed_idx_stateAt ⟨n, hn⟩, List.getD_eq_getElem?_getD]
    have : n < bs.length := by omega
    simp [List.getElem?_eq_getElem this]
  · rw [List.getElem?_eq_none (by omega), List.getElem?_eq_none (by simp [owed_sts_length]; omega)]

theorem owed_add_left_comm (a b c : Acc) : a.add (b.add c) = b.add (a.add c) := by
  cases a; cases b; cases c; simp only [Acc.add, Acc.mk.injEq]; omega

theorem owed_foldr_perm {l1 l2 : List Word} (p : l1.Perm l2) :
    (l1.map contrib).foldr Acc.add Acc.zero = (l2.map contrib).foldr Acc.add Acc.zero := by
  induction p with
  | nil => rfl
  | cons x _ ih => simp only [List.map_cons, List.foldr_cons, ih]
  | swap x y l => simp only [List.map_cons, List.foldr_cons, owed_add_left_comm]
  | trans _ _ ih1 ih2 => rw [ih1, ih2]

theorem owed_accVia_foldr (f : State → State) (g : State → Bool) : ∀ l : List State,
    accVia f l (l.map g) = ((l.map fun s => wordOf (f s) (g s)).map contrib).foldr Acc.add Acc.zero
  | [] => rfl
  | s :: l => by
    simp only [List.map_cons, accVia, List.foldr_cons, owed_accVia_foldr f g l]
    rfl

theorem owed_accOf_foldr (h : State → Bool) : ∀ l : List State,
    accOf l (l.map h) = ((l.map fun t => wordOf t (h t)).map contrib).foldr Acc.add Acc.zero
  | [] => rfl
  | s :: l => by
    simp only [List.map_cons, accOf, List.foldr_cons, owed_accOf_foldr h l]

/-- The reindexing: the sum over states under a bijection `e` is the sum under the identity with
    the fifth bits carried along `e`. -/
theorem owed_reindex (e : Equiv.Perm State) (g : State → Bool) :
    accVia e sts (sts.map g) = accOf sts (sts.map fun t => g (e.symm t)) := by
  rw [owed_accVia_foldr, owed_accOf_foldr]
  apply owed_foldr_perm
  have h1 : (sts.map fun s => wordOf (e s) (g s)) =
      ((sts.map e).map fun t => wordOf t (g (e.symm t))) := by
    simp [List.map_map, Function.comp_def]
  rw [h1]
  apply List.Perm.map
  exact (List.perm_ext_iff_of_nodup (owed_sts_nodup.map e.injective) owed_sts_nodup).2
    (fun a => by simp only [List.mem_map, owed_mem_sts, true_and, iff_true]; exact ⟨e.symm a, by simp⟩)

theorem owed_filter_one {l : List (List Bool)} (hl : l.Nodup) (p : List Bool → Bool) (y : List Bool)
    (hy : y ∈ l) (hp : p y = true) (hu : ∀ z ∈ l, p z = true → z = y) :
    (l.filter p).length = 1 := by
  have hall : ∀ b ∈ l.filter p, b = y := fun b hb => by
    rw [List.mem_filter] at hb; exact hu b hb.1 hb.2
  have hrep := List.eq_replicate_iff.mpr ⟨rfl, hall⟩
  have hnd : (l.filter p).Nodup := hl.filter p
  rw [hrep, List.nodup_replicate] at hnd
  have hpos : 0 < (l.filter p).length := List.length_pos_of_mem (List.mem_filter.mpr ⟨hy, hp⟩)
  omega


/-- **Prefix independence (anomaly-free chiral).** OWED, by reindexing: `accVia e sts bs` is the
    sum over the words `(p, f p)` with `f = bs ∘ e⁻¹`, and `af_chiral_iff` at `wordOf` decides `f`.
    The two readings are the parity completions of the map. They are the walk's quasi-energy and
    its complement exactly when `e` is in the parity class (`inParityClass`, below). -/
theorem prefix_independent (e : State → Bool × Bool × Bool × Bool) (he : Function.Injective e)
    (bs : List Bool) (hl : bs.length = 16) :
    isAFC (accVia e sts bs) = true ↔
      bs = sts.map (fun s => parityBit (e s)) ∨ bs = sts.map (fun s => !parityBit (e s)) := by
  obtain ⟨g, rfl⟩ := owed_list_eq bs hl
  let E : Equiv.Perm State := Equiv.ofBijective e he.bijective_of_finite
  have hacc : accVia e sts (sts.map g) = accOf sts (sts.map fun t => g (E.symm t)) :=
    owed_reindex E g
  rw [hacc, af_chiral_iff _ (by simp [owed_sts_length])]
  simp only [fA, cA, List.map_inj_left]
  have k1 : (∀ a ∈ sts, g (E.symm a) = forcedBit a) ↔ (∀ a ∈ sts, g a = parityBit (e a)) := by
    constructor
    · intro h a _
      have := h (e a) (owed_mem_sts _)
      rw [parityBit_eq_forcedBit]
      have hE : E.symm (e a) = a := E.symm_apply_apply a
      rwa [hE] at this
    · intro h a _
      have := h (E.symm a) (owed_mem_sts _)
      have hE : e (E.symm a) = a := E.apply_symm_apply a
      rwa [hE, parityBit_eq_forcedBit] at this
  have k2 : (∀ a ∈ sts, g (E.symm a) = !forcedBit a) ↔ (∀ a ∈ sts, g a = !parityBit (e a)) := by
    constructor
    · intro h a _
      have := h (e a) (owed_mem_sts _)
      rw [parityBit_eq_forcedBit]
      have hE : E.symm (e a) = a := E.symm_apply_apply a
      rwa [hE] at this
    · intro h a _
      have := h (E.symm a) (owed_mem_sts _)
      have hE : e (E.symm a) = a := E.apply_symm_apply a
      rwa [hE, parityBit_eq_forcedBit] at this
  rw [k1, k2]

/-- **Prefix independence (generation).** OWED, by the same reindexing and `count_gen`. -/
theorem prefix_generation_one (e : State → Bool × Bool × Bool × Bool) (he : Function.Injective e) :
    ((assigns 16).filter fun bs => isGen (accVia e sts bs)).length = 1 := by
  let E : Equiv.Perm State := Equiv.ofBijective e he.bijective_of_finite
  have hr : ∀ g : State → Bool, accVia e sts (sts.map g) = accOf sts (sts.map fun t => g (E.symm t)) :=
    fun g => owed_reindex E g
  have h1 := count_gen
  rw [← count_eq, List.length_eq_one] at h1
  obtain ⟨x, hx⟩ := h1
  have hxmem : x ∈ (assigns 16).filter fun bs => isGen (accOf sts bs) := by rw [hx]; simp
  rw [List.mem_filter, mem_assigns] at hxmem
  have huniq : ∀ z : List Bool, z.length = 16 → isGen (accOf sts z) = true → z = x := by
    intro z hz hg
    have : z ∈ (assigns 16).filter fun bs => isGen (accOf sts bs) := by
      rw [List.mem_filter, mem_assigns]; exact ⟨hz, hg⟩
    rw [hx] at this; simpa using this
  obtain ⟨gx, rfl⟩ := owed_list_eq x hxmem.1
  apply owed_filter_one (assigns_nodup 16) _ (sts.map fun s => gx (e s))
  · rw [mem_assigns]; simp [owed_sts_length]
  · have : accVia e sts (sts.map fun s => gx (e s)) = accOf sts (sts.map gx) := by
      have hm : (sts.map fun t => gx (e (E.symm t))) = sts.map gx :=
        List.map_congr_left (fun t _ => congrArg gx (E.apply_symm_apply t))
      rw [hr]; exact congrArg (accOf sts) hm
    rw [this]; exact hxmem.2
  · intro z hz hp
    rw [mem_assigns] at hz
    obtain ⟨gz, rfl⟩ := owed_list_eq z hz
    rw [hr] at hp
    have := huniq _ (by simp [owed_sts_length]) hp
    rw [List.map_inj_left] at this
    rw [List.map_inj_left]
    intro s _
    have h2 := this (e s) (owed_mem_sts _)
    have hE : E.symm (e s) = s := E.symm_apply_apply s
    rwa [hE] at h2

/-! ## 2a. The parity class -/

/-- The parity class: maps whose parity completion is the walk's forced bit, or its complement,
    on every state. For these, and only these, the fifth bit the code needs is the walk's
    quasi-energy at the node (or its complement, the conjugate sixteen). -/
def inParityClass (e : State → Bool × Bool × Bool × Bool) : Prop :=
  (∀ s, parityBit (e s) = forcedBit s) ∨ (∀ s, parityBit (e s) = !forcedBit s)

instance (e : State → Bool × Bool × Bool × Bool) : Decidable (inParityClass e) := by
  unfold inParityClass; infer_instance

/-- There are 16! one-to-one prefix maps (a one-to-one map of a 16-set to a 16-set is a bijection,
    so they are the permutations of `State`). -/
theorem card_maps_perm : Fintype.card (Equiv.Perm State) = Nat.factorial (Fintype.card State) :=
  Fintype.card_perm

theorem card_maps : Fintype.card (Equiv.Perm State) = Nat.factorial 16 := by
  rw [card_maps_perm, input_states]

/-- **The parity class holds 2 (8!)^2 of the 16! maps**, 2 in 12,870. OWED, by a counting
    argument (a bijection in the class sends the 8 states of each forced bit onto the 8 prefixes
    of one parity completion; two choices of which, 8! and 8! within), not by a decide over 16!.
    Seen: the argument, and 2 (8!)^2 / 16! = 2 / 12,870 by arithmetic. -/
theorem parity_class_count :
    (Finset.univ.filter fun e : Equiv.Perm State => inParityClass e).card =
      2 * (Nat.factorial 8) ^ 2 := by
  let τ : Equiv.Perm State :=
    ⟨fun s => (s.1, s.2.1, s.2.2.1, !s.2.2.2), fun s => (s.1, s.2.1, s.2.2.1, !s.2.2.2),
      fun s => by simp, fun s => by simp⟩
  have hτ : ∀ s : State, forcedBit (τ s) = !forcedBit s := by
    intro s; show forcedBit (s.1, s.2.1, s.2.2.1, !s.2.2.2) = !forcedBit s; revert s; decide
  have hττ : τ * τ = 1 := by ext s <;> simp [τ]
  have hpb : ∀ p : State, parityBit p = forcedBit p := parityBit_eq_forcedBit
  have hA : (Finset.univ.filter fun e : Equiv.Perm State => ∀ s, parityBit (e s) = forcedBit s).card =
      (Nat.factorial 8) ^ 2 := by
    have : (Finset.univ.filter fun e : Equiv.Perm State => ∀ s, parityBit (e s) = forcedBit s) =
        (Finset.univ.filter fun e : Equiv.Perm State => forcedBit ∘ e = forcedBit) := by
      apply Finset.filter_congr
      intro e _
      simp only [hpb]
      exact ⟨fun h => funext h, fun h s => congrFun h s⟩
    rw [this, ← Fintype.card_subtype, DomMulAct.stabilizer_card]
    decide
  have hB : (Finset.univ.filter fun e : Equiv.Perm State => ∀ s, parityBit (e s) = !forcedBit s).card =
      (Finset.univ.filter fun e : Equiv.Perm State => ∀ s, parityBit (e s) = forcedBit s).card := by
    apply Finset.card_bij' (fun e _ => τ * e) (fun e _ => τ * e)
    · intro e he
      simp only [Finset.mem_filter, Finset.mem_univ, true_and, hpb] at he ⊢
      intro s
      show forcedBit (τ (e s)) = forcedBit s
      rw [hτ, he, Bool.not_not]
    · intro e he
      simp only [Finset.mem_filter, Finset.mem_univ, true_and, hpb] at he ⊢
      intro s
      show forcedBit (τ (e s)) = !forcedBit s
      rw [hτ, he]
    · intro e _; rw [← mul_assoc, hττ, one_mul]
    · intro e _; rw [← mul_assoc, hττ, one_mul]
  have hdisj : Disjoint
      (Finset.univ.filter fun e : Equiv.Perm State => ∀ s, parityBit (e s) = forcedBit s)
      (Finset.univ.filter fun e : Equiv.Perm State => ∀ s, parityBit (e s) = !forcedBit s) := by
    rw [Finset.disjoint_filter]
    intro e _ h1 h2
    have := (h1 (true, true, true, true)).symm.trans (h2 (true, true, true, true))
    cases h : forcedBit (true, true, true, true) <;> simp [h] at this
  have hsplit : (Finset.univ.filter fun e : Equiv.Perm State => inParityClass e) =
      (Finset.univ.filter fun e : Equiv.Perm State => ∀ s, parityBit (e s) = forcedBit s) ∪
      (Finset.univ.filter fun e : Equiv.Perm State => ∀ s, parityBit (e s) = !forcedBit s) := by
    rw [← Finset.filter_or]; rfl
  rw [hsplit, Finset.card_union_of_disjoint hdisj, hB, hA]
  ring

/-- The 96 identifications of `Forced.Ident` (axis order, a complement on each corner bit, a flip
    of the beat bit), as prefix maps. -/
def identPrefix (x : Ident) (s : State) : Bool × Bool × Bool × Bool :=
  let n : Fin 3 → Bool := fun i => match i with | 0 => s.1 | 1 => s.2.1 | 2 => s.2.2.1
  (xor (n (x.1 0)) (x.2.1 0), xor (n (x.1 1)) (x.2.1 1), xor (n (x.1 2)) (x.2.1 2), xor s.2.2.2 x.2.2)

/-- The inverse of an identification: undo the beat flip, the complements and the axis order. -/
def identUnprefix (x : Ident) (p : Bool × Bool × Bool × Bool) : State :=
  let q : Fin 3 → Bool := fun i => match i with | 0 => p.1 | 1 => p.2.1 | 2 => p.2.2.1
  let m : Fin 3 → Bool := fun j => xor (q (x.1.symm j)) (x.2.1 (x.1.symm j))
  (m 0, m 1, m 2, xor p.2.2.2 x.2.2)

set_option maxRecDepth 100000 in
theorem identUnprefix_left : ∀ (x : Ident) (s : State), identUnprefix x (identPrefix x s) = s := by
  decide

/-- Each of the 96 is one to one. -/
theorem identPrefix_injective (x : Ident) : Function.Injective (identPrefix x) := fun a b h => by
  have h' := congrArg (identUnprefix x) h
  rwa [identUnprefix_left, identUnprefix_left] at h'

set_option maxRecDepth 100000 in
/-- **Every one of the 96 lies in the parity class.** This is why the 96 looked uniform: the
    record checked identifications only inside the class. -/
theorem ident_in_parity_class : ∀ x : Ident, inParityClass (identPrefix x) := by
  decide

/-! ## 2b. Does the walk's own data select the map?

The walk objects that could select a map: the corner bits (a definition: `Forced.corner`); the
beat bit (a definition: `State`'s fourth bit); the corner parity, which is the quasi-energy
(`parityL_is_quasi_energy`); and the read-moment charges, written `readQ6` and held only by the
closed colour orbits (`Forced.corner_thirds`, against `Forced.corner_alone_all`). The first two
are the labels themselves: a map is a relabelling of them, so they cannot select it without a
structure on the map. The parity selects the parity class (2a). The charges are the only datum
left, and `readQ6_is_code_charge` shows the reference is the code's `charge6` on the record's own
labels: matching it per state is keeping the code's charge of the record's map. -/

/-- The read charge is the code's charge on the record's labels. -/
theorem readQ6_is_code_charge : ∀ s : State, readQ6 s = charge6 (wordOf s false) := by decide

/-- The charge a map gives a state (the fifth bit does not enter, `charge_ignores_w2`). -/
def chargeVia (e : State → Bool × Bool × Bool × Bool) (s : State) : ℤ := charge6 (wordVia e s false)

/-- The map reproduces the read charge on every state. -/
def matchesPerState (e : State → Bool × Bool × Bool × Bool) : Prop := ∀ s, chargeVia e s = readQ6 s

instance (e : State → Bool × Bool × Bool × Bool) : Decidable (matchesPerState e) := by
  unfold matchesPerState; infer_instance

/-- Six times a charge summed over the states of one beat with `k` corner bits on. These classes
    are the closed orbits of the cyclic axis shift (sizes 1, 3, 3, 1 per beat), the objects
    `Forced.corner_thirds` speaks of; a lone state at a three-member orbit holds no third
    (`Forced.corner_alone_all`). -/
def orbitSum (f : State → ℤ) (b : Bool) (k : ℕ) : ℤ :=
  ((Finset.univ.filter fun s : State =>
    s.2.2.2 = b ∧ s.1.toNat + s.2.1.toNat + s.2.2.1.toNat = k).sum f)

/-- The map reproduces the read charge summed over every closed orbit. -/
def matchesOrbits (e : State → Bool × Bool × Bool × Bool) : Prop :=
  ∀ (b : Bool) (k : Fin 4), orbitSum (chargeVia e) b k = orbitSum readQ6 b k

instance (e : State → Bool × Bool × Bool × Bool) : Decidable (matchesOrbits e) := by
  unfold matchesOrbits; infer_instance

/-- A charge level fixes the parity completion: two prefixes of equal `charge6` have equal
    forced bits. -/
theorem charge_level_parity : ∀ p q : State,
    charge6 (wordVia id p false) = charge6 (wordVia id q false) → parityBit p = forcedBit q := by
  decide

/-- **The read charges force the parity class, with its orientation.** Any map (one to one or not)
    that reproduces `readQ6` on every state has `parityBit ∘ e = forcedBit`: not the complement.
    Proved. Conditional on `readQ6` being the walk's read charge (FRAME-SIXTEEN-1, one kept reader,
    taken as generated; B17a's current owed). -/
theorem per_state_match_in_class (e : State → Bool × Bool × Bool × Bool) (h : matchesPerState e) :
    ∀ s, parityBit (e s) = forcedBit s := by
  intro s
  apply charge_level_parity (e s) s
  have h1 : charge6 (wordVia id (e s) false) = readQ6 s := h s
  rw [h1, readQ6_is_code_charge s, ← wordVia_id s false]

set_option maxRecDepth 100000 in
/-- **Over the 96, the read charges per state select the six axis orders** (no complement, no
    flip): the record's map up to the six colour relabellings. Proved (`decide`); the same count
    as `Forced.colour_bits_six_of_96`, here with the six named. -/
theorem map96_per_state_axis_orders : ∀ x : Ident,
    matchesPerState (identPrefix x) ↔ (x.2.1 = fun _ => false) ∧ x.2.2 = false := by
  decide

set_option maxRecDepth 100000 in
/-- **Six of 96 on the orbits**: the identifications whose charge matches `readQ6` summed over
    every closed orbit are the same six. Proved at the draft-2 mend (`decide`). A label
    aggregation: it uses `readQ6` and the code's `charge6`, and no walk object; it is not the
    discharge of M-LONE-READ-FOR-A-JOINT. -/
theorem orbit_six_of_96 :
    (Finset.univ.filter fun x : Ident =>
      ∀ (b : Bool) (k : Fin 4), orbitSum (identCharge6 x) b k = orbitSum readQ6 b k).card = 6 := by
  decide

set_option maxRecDepth 100000 in
/-- Summed over the whole sixteen, every identification matches: the closed sixteen does not
    select. Proved at the draft-2 mend (`decide`). -/
theorem whole_sum_96 :
    (Finset.univ.filter fun x : Ident =>
      (Finset.univ.sum fun s : State => identCharge6 x s) =
        Finset.univ.sum fun s : State => readQ6 s).card = 96 := by
  decide

/-- **Over all 16! maps, the read charges per state select 2,592** (= 1 · 3! · 3! · 2! · 3! · 3! · 1,
    the permutations within the seven charge levels of sizes 1, 3, 3, 2, 3, 3, 1). OWED, by
    counting. Seen: the argument, and a scratch count by levels at draft 3. -/
theorem all_maps_per_state :
    (Finset.univ.filter fun e : Equiv.Perm State => matchesPerState e).card = 2592 := by
  have : (Finset.univ.filter fun e : Equiv.Perm State => matchesPerState e) =
      (Finset.univ.filter fun e : Equiv.Perm State => readQ6 ∘ e = readQ6) := by
    apply Finset.filter_congr
    intro e _
    have hc : ∀ s, chargeVia e s = readQ6 (e s) := fun s => (readQ6_is_code_charge (e s)).symm
    simp only [matchesPerState, hc]
    exact ⟨fun h => funext h, fun h s => congrFun h s⟩
  rw [this, ← Fintype.card_subtype, DomMulAct.stabilizer_card']
  decide

/-- **In the parity class, the same 2,592**: every per-state match is in the class
    (`per_state_match_in_class`), so the count is the count over all maps. OWED (from
    `all_maps_per_state` and `per_state_match_in_class`). UNDERDETERMINED by 2,592 against 6. -/
theorem parity_class_per_state :
    (Finset.univ.filter fun e : Equiv.Perm State => inParityClass e ∧ matchesPerState e).card = 2592 := by
  have : (Finset.univ.filter fun e : Equiv.Perm State => inParityClass e ∧ matchesPerState e) =
      (Finset.univ.filter fun e : Equiv.Perm State => matchesPerState e) := by
    apply Finset.filter_congr
    intro e _
    exact ⟨fun h => h.2, fun h => ⟨Or.inl (per_state_match_in_class e h), h⟩⟩
  rw [this]; exact all_maps_per_state

/-- Proof helper (added at the run): a sum weighted by the read charge splits over the closed
    orbits, on which the read charge is constant. -/
theorem owed_orbit_weighted (f : State → ℤ) :
    ∑ s, f s * readQ6 s =
      6 * orbitSum f true 3 + 4 * orbitSum f true 2 + 2 * orbitSum f true 1 + 0 * orbitSum f true 0 +
      0 * orbitSum f false 3 - 2 * orbitSum f false 2 - 4 * orbitSum f false 1 -
      6 * orbitSum f false 0 := by
  simp only [orbitSum, Finset.sum_filter, Fintype.sum_prod_type, Fintype.sum_bool,
    readQ6, Bool.toNat_true, Bool.toNat_false]
  norm_num
  ring

/-- **On the closed orbits, a one-to-one map matches the orbit sums exactly when it matches per
    state.** OWED (the extreme orbit sums force each orbit's charges in turn). Seen: a scratch
    count by levels at draft 3 gives 2,592 orbit matches over all maps, all of them per-state
    matches. So the orbit, the object that holds the third, selects no more than the lone state. -/
theorem orbit_iff_per_state (e : Equiv.Perm State) : matchesOrbits e ↔ matchesPerState e := by
  have hc : ∀ s, chargeVia e s = readQ6 (e s) := fun s => (readQ6_is_code_charge (e s)).symm
  constructor
  · intro h
    have h1 : ∑ s, chargeVia e s * readQ6 s = ∑ s, readQ6 s * readQ6 s := by
      rw [owed_orbit_weighted, owed_orbit_weighted]
      have h' : ∀ (b : Bool) (k : ℕ), k < 4 → orbitSum (chargeVia e) b k = orbitSum readQ6 b k :=
        fun b k hk => h b ⟨k, hk⟩
      rw [h' true 3 (by norm_num), h' true 2 (by norm_num), h' true 1 (by norm_num),
        h' true 0 (by norm_num), h' false 3 (by norm_num), h' false 2 (by norm_num),
        h' false 1 (by norm_num), h' false 0 (by norm_num)]
    have h2 : ∑ s, chargeVia e s ^ 2 = ∑ s, readQ6 s ^ 2 := by
      simp only [hc]
      exact Equiv.sum_comp e (fun s => readQ6 s ^ 2)
    have h3 : ∑ s, (chargeVia e s - readQ6 s) ^ 2 = 0 := by
      have : ∀ s, (chargeVia e s - readQ6 s) ^ 2 =
          chargeVia e s ^ 2 - 2 * (chargeVia e s * readQ6 s) + readQ6 s * readQ6 s := fun s => by ring
      simp only [this, Finset.sum_add_distrib, Finset.sum_sub_distrib, ← Finset.mul_sum, h1, h2]
      have h4 : ∑ s, readQ6 s ^ 2 = ∑ s, readQ6 s * readQ6 s := by simp only [sq]
      rw [h4]; ring
    rw [Finset.sum_eq_zero_iff_of_nonneg (fun s _ => sq_nonneg _)] at h3
    intro s
    have := h3 s (Finset.mem_univ s)
    have := pow_eq_zero_iff (n := 2) (by norm_num) |>.mp this
    linarith
  · intro h b k
    unfold orbitSum
    exact Finset.sum_congr rfl (fun s _ => h s)

/-! ## 3. Which of the inherited sums the selection needs -/

/-- The sums kept: `(y1, y3, yd, yc)`. -/
def isAFm (m : Bool × Bool × Bool × Bool) (a : Acc) : Bool :=
  (!m.1 || a.y1 == 0) && (!m.2.1 || a.y3 == 0) && (!m.2.2.1 || a.yd == 0) && (!m.2.2.2 || a.yc == 0)

set_option maxRecDepth 1000000 in
/-- **`Σ Y = 0`, `Σ Y^3 = 0` and chirality alone select the pair**: no multiplet predicate is
    needed. OWED (`decide!`, one 65,536-fold walk). -/
theorem af_two_sums : cnt (fun a => isAFm (true, true, false, false) a && isChiral a) sts Acc.zero = 2 := by
  decide!

/-! ## 4. A plant in the CODE, not the table: another `U(1)` in place of `hyper12` -/

/-- One word's contribution with `Y` in place of `hyper12` (the multiplet predicates kept). -/
def contribY (Y : Word → ℤ) (w : Word) : Acc :=
  ⟨17 ^ qcode (isospin4 w) (Y w), 17 ^ qcode (-isospin4 w) (-Y w), Y w, Y w ^ 3,
    if isospin4 w ≠ 0 then Y w else 0, if stepCount w = 0 ∨ stepCount w = 3 then 0 else Y w⟩

def cntY (Y : Word → ℤ) (P : Acc → Bool) : List State → Acc → ℕ
  | [], acc => if P acc then 1 else 0
  | s :: ss, acc => cntY Y P ss (acc.add (contribY Y (wordOf s true))) +
      cntY Y P ss (acc.add (contribY Y (wordOf s false)))

/-- The `U(1)` with weight `a` on the five Cartan signs. -/
def wY (a : Fin 5 → ℤ) (w : Word) : ℤ :=
  a 0 * sg w.1 + a 1 * sg w.2.1 + a 2 * sg w.2.2.1 + a 3 * sg w.2.2.2.1 + a 4 * sg w.2.2.2.2

/-- `hyper12` is the weight `(2, 2, 2, 3, 3)`. -/
theorem hyper12_is_weight : ∀ w : Word, wY ![2, 2, 2, 3, 3] w = hyper12 w := by decide

set_option maxRecDepth 1000000 in
/-- **Code plant PC1**: the weight `(1, 2, 3, 4, 5)` widens the anomaly-free chiral set to 12.
    OWED (`decide!`). -/
theorem code_plant_generic : cntY (wY ![1, 2, 3, 4, 5]) isAFC sts Acc.zero = 12 := by
  decide!

set_option maxRecDepth 1000000 in
/-- **Code plant PC2**: the weight `(0, 0, 0, 3, 3)` leaves none. OWED (`decide!`). -/
theorem code_plant_weak : cntY (wY ![0, 0, 0, 3, 3]) isAFC sts Acc.zero = 0 := by
  decide!

/-! ## 5. A plant the old search can reach -/

/-- **A reachable wrong target**: the table of the forced reading with state 1's bit set. -/
def plant2 : Multiset (ℤ × ℤ) := qnList (fA.set 1 true)

set_option maxRecDepth 1000000 in
/-- The target search finds it: three readings carry it. OWED (`decide!`). -/
theorem plant2_count : cnt (fun a => a.cen == (accOf sts (fA.set 1 true)).cen) sts Acc.zero = 3 := by
  have h : (accOf sts (fA.set 1 true)).cen =
      16821015962606962206074713159384913289224450811239623916529038030708024527302368 := by
    decide
  rw [h]
  decide!

set_option maxRecDepth 100000 in
/-- **No anomaly-free chiral reading carries it**: characterise first, then compare, misses.
    Proved at the draft-2 mend. -/
theorem plant2_no_afc (bs : List Bool) (hl : bs.length = 16) (h : isAFC (accOf sts bs) = true) :
    (qnList bs : Multiset (ℤ × ℤ)) ≠ plant2 := by
  rcases (af_chiral_iff bs hl).mp h with rfl | rfl <;> decide

/-! ## 6. What one word holds -/

/-- **No lone word is both anomaly-free and chiral.** -/
theorem lone_word_not_afc : ∀ w : Word, Allowed w → isAFC (contrib w) = false := by decide

/-- The singlet meets the four sums alone (its `Y` is 0); it fails only chirality. -/
theorem singlet_sums : isAF (contrib (true, true, true, false, false)) = true ∧
    isChiral (contrib (true, true, true, false, false)) = false := by decide

/-! ## 7. Planted faults (G3)

Draft 2's plants P1 to P8 each stated the negation of a false claim, and each is a one-line
corollary of its own frozen theorem: once G1 is green they cannot fail. Draft 3 replaces them,
where it can, by plants that MUTATE A DEFINITION of the frozen file (as P-G4 does): the frozen
file with one definition changed must elaborate with 1 error or more; the plant fails (convicts
nothing) if it elaborates with 0 errors. The mutations and what each must break are in the
stake's section 7 (PD1 to PD6); the runner `conformance/unify/so10_forced_runs/plants.sh` is not
yet written.
-/

end CIRISHolon.SO10ForcedOwed
