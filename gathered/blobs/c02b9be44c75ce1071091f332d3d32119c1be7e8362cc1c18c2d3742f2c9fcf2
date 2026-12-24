# A9b-1: the lone beat at the engine's cadence, and two walkers under one meeting rule (ENCOUNTER-1). FROZEN 2026-12-19 under the research lead's standing approval (the text is draft 4, mend 2 and N1)

DRAFT 4: draft 3 (the second mend, 44e62ab4) with the one defect its reader found (N1, section 16) fixed. Not frozen. No run has been made. Draft 1 (bdca9cf3) was written 2026-12-19 by the
forward study of GANTT task A9b (`GANTT.md:127`), step 3 (stake). Three readers who had not seen it attacked it
(step 4; their reviews verbatim in `study/forward/found.a9b.encounter/reviews/R1.md`, `R2.md`, `R3.md`); draft 2
(13617baf, a5fd6225) mended every hole they named (section 15). An independent reader of that mend said MEND AGAIN
(ten must-fix items M1-M10, ten should-fix S1-S10); this draft mends each or says why the text stands (section 16).
No one has read mend 2: the freeze waits on an independent read of it that says freeze and on the prereg audit
admitting it, the rest of the process the research lead's standing approval of 2026-12-19 names.

The intended definitions and statements are in `lean/CIRISHolon/EncounterDraft.lean`, namespace
`CIRISHolon.EncounterDraft`. The root `lean/CIRISHolon.lean` does not import it. Its elaboration result for this
draft is in section 3 (run from `lean/` with `lake env lean CIRISHolon/EncounterDraft.lean`, Lean 4.14.0, Mathlib at
the revision `lakefile.toml` pins).

Prereg audit on draft 4, 2026-12-19 10:23 -0600:20 -0600: `python3 -B Audit/prereg_audit.py conformance/unify/A9B_ENCOUNTER1_STAKE.md`
reports ADMITTED, and ADMITTED again with `--survey` (draft 2 was admitted at 09:47 -0600).

## WHY THIS WORK, top down

Study's Meta-Goal (numbered one there), "Promote sustainable adaptive coherence enabling diverse sentient beings to pursue
flourishing". Under it is CIRISHolon's mission: "when two walkers meet and separate, how much of their shared history
do we need to predict what happens next?" Under that is Study's study holon-unify: "Does one rule of the walk give
the particles' masses and the strengths of the forces?" Under that is milestone M2, the interacting theory, whose
paper IV must "derive the sectors, stationary state and observables from one encounter rule and reproduce the
interacting return" (`GANTT.md:15`). On the critical chain to M4 the order is A9a, A9b, A10, A14. A9a is proved
(`conformance/unify/A9A_LOCAL_STATE_RESULTS.md` at 7ae40dc3; `lean/CIRISHolon/LocalState.lean` at 9ed2ee1b, 31
statements).

This stake serves that chain by writing, for the first time on record, a statement about two walkers that meet that
no product of lone statements can hold, on the engine's own beat and reader. That is the mission's question asked
of the smallest case: two walkers, one beat, one rule for what happens when they meet.

## The stake block

```
task: A9b
experiment: found.a9b.encounter
part: A9b-1 (first). A9b-2 follows: the term at occupancy three by exact enumeration on Z_3^3, the occupancy-graded space and the lone restriction derived on it, the word charge, the record's full pair contact, and the finite-density state written down (section 12)
status: FROZEN 2026-12-19 (the text is draft 4, mend 2 and N1); draft 3 read (one defect, N1, fixed in draft 4; the fix checked by the session lead)
frozen_at: the commit that carries this line, committed alone
model: walkers on the box Z_3^3 (periodic), spin one half, one word, labelled; the beat is the fifteen hops of OrderBlind.subs (axis, weight) in time order; the hop on axis a of weight w is the spin-conditioned shift as a unitary (spin +1 along a moves +w cells along a, spin -1 moves -w); after each hop the read exp(-i theta A (x) sigma_x), A the spin along n = (1,1,1)/sqrt 3, on the walker's own reader bit, kept across the beat, started at false, traced at the beat's end (HAND9_STAKE.md:36-44); theta = pi/60 at every hop (the lead's word of 2026-12-15: equal shares); lambda = 1
meeting_rule: MEET-READ, stated before anything is computed: when two walkers are at one site after a hop, each is read by the other, the other's colour spin in the reader's place: exp(-i kappa A (x) A) on the two spins; the identity when they are at different sites; kappa = theta = pi/60 at every hop where they share a site; order within a hop: both hop together, then the meeting, then the reads. "Meet" is: the same site after the same hop, both walkers having hopped. a crossing (two walkers exchanging positions within one hop) is not a meeting, nor is lying on the hop's line after the hop (CROSS's set, which holds every crossing and also pairs that did not cross); two visits to one site at different hops are not a meeting; a meeting between one walker's hop and the other's is not the rule (it is MEET-WHEN's SEQ)
inputs: the seventeen product starts, in staked order (EncounterDraft.pairInputs): indices 0-15 nest k1 in {0, (1,0,0)}, s1 in {+z, -z}, k2 in {0, (1,0,0)}, s2 in {+z, -z}, outermost first; index 16 the generic input, walker 1 at k = (1,1,2) with spin +x, walker 2 at k = (1,2,2) with spin +y; k an integer triple mod 3 meaning the momentum (2 pi/3) k; both readers at false
precedence: per rule exactly one answer fires, the first that holds in the order NOT-READ, CONTROL-BROKEN, INSTRUMENT-COULD-NOT-ANSWER, then the substantive answers. NOT-READ fires for every rule when any gate of section 7 (G1 to G8) is red, a gate NOT RUNNABLE counting red; a gate's failure gives NOT-READ and no other answer. G6 is red only when a count is wrong or a plant is not convicted; a control failing is not a gate failing: it is read by the rule as CONTROL-BROKEN
zero: a quantity is NONZERO when its residue is nonzero at either prime (exact); it is Z2 ("zero at two primes and below its eps") when both residues are 0 and its double is below its eps; an exact zero is claimed only with a Lean proof. A max over starts or inputs takes its class from its members: NONZERO when some member is NONZERO; Z2 when every member is Z2; otherwise (no member NONZERO, some member with both residues 0 and its double at or above its eps) INSTRUMENT-COULD-NOT-ANSWER fires for the rule that reads it
rule.LONE-BEAT.quantity: one walker on the box with its reader, on the 52 staked lone starts with k != 0 (k one of the 26 nonzero box momenta, s in {+z, -z}; EncounterDraft.loneStart): F = max over those starts of HS2(R_kept - R_fresh), R_fresh a new reader after every hop traced after it; K = max over those starts of HS2(R_kept - R_frame), R_frame the read 5 theta after hops 5, 10, 15 only (HAND-9's P-K4 placement); HS2(X) = tr(X X^dagger). Each class by residue (section 6); each size exact in Q(zeta_120), printed with its double. The two k = 0 starts are the spine's case (every hop is the identity on the spin block there, so the beat is the scalar kept-versus-fresh law Paid0 proves) and are printed apart, read by no answer
rule.LONE-BEAT.answers: NOT-READ | CONTROL-BROKEN (C-INERT broken) | INSTRUMENT-COULD-NOT-ANSWER | KEPT-NEEDED-BOTH (F NONZERO and K NONZERO) | KEPT-NEEDED-FRESH-ONLY (F NONZERO, K Z2) | KEPT-NEEDED-FRAME-ONLY (F Z2, K NONZERO) | KEPT-NOT-NEEDED (F Z2 and K Z2)
rule.LONE-BEAT.expected: KEPT-NEEDED-BOTH, from values SEEN before this draft (HAND-9's gates on the momentum carrier: gk4 3.6036e-5 to 8.489e-2 at the per-hop read, pk4 1.6e-32 to 7.6e-32 once a frame, gk5 plant 0.758873 fresh per hop); not a prediction; every comparison of this rule is sealed after
rule.LONE-BEAT.chance: missing: the research lead rules no chances on this lane
rule.PAIR-JOINT.quantity: two walkers with their readers under MEET-READ, one beat, on the seventeen inputs: J1 = max over inputs of HS2(rho_12 - rho_1 (x) rho_2), rho_12 the pure state of both walkers with both readers, rho_1 its partial trace over walker 2 with its reader, rho_2 over walker 1 with its reader; J2 = max over inputs of HS2(rho_readers - rho_reader1 (x) rho_reader2), rho_readers the partial trace over both walkers. Pure global state, so J2 NONZERO forces J1 NONZERO. J1 NONZERO is expected from the rule's form (exp(-i kappa A (x) A) entangles at kappa not a multiple of pi/2 wherever a start has weight at a shared site); the answer that carries information is J2, with the size per input. Each class by residue; each size with its bound (section 6), per input
rule.PAIR-JOINT.answers: NOT-READ | CONTROL-BROKEN (C-FREE, C-PRODUCT-ENCOUNTER or C-COMMUTE broken) | INSTRUMENT-COULD-NOT-ANSWER (also when at some input J2 is NONZERO and J1 is Z2: impossible for a pure state, so a fault) | JOINT-WRITTEN (J2 NONZERO) | JOINT-IN-STATE-ONLY (J1 NONZERO, J2 Z2) | JOINT-NONE (J1 Z2)
rule.PAIR-JOINT.expected: JOINT-WRITTEN, on a paper argument (the meeting's A (x) A term acts on starts that are not colour eigenstates at coincident sites; the spin-turning hop, which does not commute with A, then lets the reads write the spins' correlation into the readers; with a hop that commutes with A, J2 is zero, C-COMMUTE); not computed
rule.PAIR-JOINT.chance: missing: the research lead rules no chances on this lane
rule.MEET-WHEN.quantity: whether the output differs from the output under four alternatives fixed here: D_X = max over the seventeen inputs of HS2(|Phi_RULE><Phi_RULE| - |Phi_X><Phi_X|), Phi the state of both walkers with both readers after the beat, for X = CROSS (EncounterDraft.meetCross: after a hop on axis a, exp(-i kappa A (x) A) where the post-hop sites are equal or differ along a only; on L = 3 that is meeting anywhere on the hop's line; the name is a label: the set holds every crossing and also pairs that did not cross), FRAME (exp(-i 5 kappa A (x) A) where they share a site after hops 5, 10, 15 only, the identity after the other hops), END (exp(-i 15 kappa A (x) A) once, where they share a site after hop 15 only; written in kappa so that kappa = 0 makes it the identity (C-WHEN); at the staked kappa it is exp(-i (pi/4) A (x) A)), SEQ (EncounterDraft.pairStepSeq: within each hop walker 1 hops, the meeting, walker 2 hops, the meeting, then the reads). The turns are not matched branch by branch, and no answer claims anything about the time of meeting. Each D_X's size is the interval [d - eps_P, d + eps_P] (section 6); no D is recomputed exactly. J1_X and J2_X are printed for each X and compared by G5; no answer reads them
rule.MEET-WHEN.answers: NOT-READ | CONTROL-BROKEN (C-FREE or C-WHEN broken) | INSTRUMENT-COULD-NOT-ANSWER | WHEN-SEEN-ALL (all four D_X NONZERO: the output differs from every alternative) | WHEN-SEEN-SOME (one to three D_X NONZERO; the report names which) | WHEN-INVISIBLE (all four D_X Z2 on this box)
rule.MEET-WHEN.expected: none favoured
rule.MEET-WHEN.chance: missing: the research lead rules no chances on this lane
structural.SETTLED: not rules (proved in the draft, section 3): product_keeps_product (any operator on walker 1 with its reader times one on walker 2 with its reader maps a product start to a product: every product description has J1 = J2 = 0); meet_offsite (off-site the meeting is the identity: the off-site restriction); the pair generator by algebra: A (x) A = ((A_1 + A_2)^2 - 2)/2 from A^2 = 1, the charge-axis term of ContactDensity's eightContact at n = 2 with the charge axis on colour's axis, and no exchange term (xx + yy + zz). The lone-walker restriction is NOT settled here: PR has no one-walker sector; it is derived in A9b-2 on the occupancy-graded space
questions_for_the_research_lead: QA whether A9b's read is HAND-9's forced reader (proposed by scratchpad read-class/REPORT.md, unruled); QB whether "a read is a meeting" (Meeting.lean's header) is the record's word for MEET-READ at two walkers; QC which reading of MEET-READ at three occupants A9b-2 stakes (section 12). None blocks A9b-1's runs: its rules are on the box model as written.
runs: 3
varied: run 1 the instrument encounter1.mjs, inputs in staked order, pairwise sums left to right, Node v26.3.0 (the one Node major on this machine); run 2 the same instrument and Node, inputs, alternatives and lone starts in reversed order and every pairwise sum taken right to left; run 3 the second instrument, written by a separate session outside the repository from the sheet of section 8. Lean leg: lake env lean on the frozen Encounter.lean here (G1); CI's Lean job confirming only (needs a push, the lead's word)
rerun: (from lean/) lake env lean CIRISHolon/Encounter.lean; sh ../conformance/unify/a9b_encounter/print_axioms.sh CIRISHolon/Encounter.lean; node ../conformance/unify/a9b_encounter/encounter1.mjs --all; node ../conformance/unify/a9b_encounter/encounter1.mjs --all --reverse; node ../conformance/unify/a9b_encounter/compare.mjs run1 run2 run3
cost: lone leg 54 starts x 4 maps (kept, fresh, frame, inert) on 108 amplitudes, exact in Q(zeta_120) and in doubles; pair leg 17 inputs x 14 maps (RULE, FREE, CROSS, FRAME, END, SEQ, PE, SWAP, BLIND, and C-WHEN's CROSS, FRAME, END, SEQ, PE at kappa = 0) x 5 passes (one double, two primes x two embeddings) on 11,664 amplitudes, at most 90 sparse operators a beat: about 5e9 elementary operations, estimated under twenty-five minutes in Node; two exact recomputations in Q(zeta_120) at the PAIR-JOINT witnesses (section 6), estimated under ten minutes each; no run is expected to pass one hour; a run that passes one hour returns to the research lead
```

## 1. The question

On the smallest box that holds the engine's hop (the box `Z_3^3`), with the engine's fifteen hops and HAND-9's
read kept across the beat at `π/60` a hop:

- (i) LONE-BEAT. Away from zero momentum, does the lone walker's retained state need the kept reader at the
  engine's cadence, against a fresh reader after every hop and against the read once a frame?
- (ii) PAIR-JOINT. Under one meeting rule fixed here, does one beat leave two walkers that started apart (a product)
  holding something together that neither holds alone, and do their two readers record it?
- (ii') MEET-WHEN. Does that output differ from the output when the meeting is counted on the hop's line, once a
  frame, once a beat, or between one walker's hop and the other's?

## 2. The thing studied, and its edges

**The thing.** The box model written in `EncounterDraft.lean`: `Site = Fin 3 → ZMod 3`; `Mode = Site × Fin 2`; the
hop `hop a w`; the read `read θ`; the lone beat `loneBeat θ` (later hops on the left); the kept view `keptR`, the
fresh channel `freshR`, the once-a-frame beat `frameBeat`; the pair `PR = (Mode × Bool) × (Mode × Bool)`; the
meeting `meet κ`; the pair's beat `pairBeat θ κ`; the start `start ψ1 ψ2`; the output `out θ κ ψ1 ψ2`; the staked
starts `pw`, `loneStart`, `pairInputs`; the alternatives `meetCross`, `pairStepSeq`; the control `hopBlind`,
`pairBeatBlind`. The numbers read are on this model and nowhere else.

**Edges.**
- The box is `L = 3` on each axis, the smallest on which the spin's two hop directions differ (`L = 2` makes `±1`
  one shift, so the hop no longer depends on the spin, and the box decides the answer). On `L = 3` a hop of weight 2
  is the shift by `∓1`, and two distinct sites on one line are neighbours both ways: a property of the box, stated
  with every number (M-REGIME, M-VOLUME-SCALE). No other box is read and nothing is extrapolated.
- The reader is per walker, one bit each, kept across one beat. There is no per-site reader: the engine has none
  (read-class REPORT, taken as generated, not re-checked).
- One word, labelled walkers. No statistics sector is selected (A9a's Q1 and Q3 are unruled); the rule and the
  reads commute with relabelling, so both sectors are closed (`sector_closed_of_relabel`, taken as generated, not
  re-checked) and the labelled output is read.
- Two walkers. Occupancy one (the lone restriction on a graded space) and occupancy three are A9b-2's (section 12).
  The finite-density state is not run here.
- This is not the engine. The engine has no tier with a kept reader on two walkers and a meeting (read-class
  REPORT). G4 ties the lone beat to the engine's referee `kept9.rs`; nothing ties the pair to an engine tier, and no
  sentence of the results may call the pair's numbers the engine's (M-INSTRUMENT-NOT-THE-STATEMENT).
- The hop's sign convention (spin `+1` along `a` moves `+w`), the plane wave's phase (`ψ(x, t) = 27^{-1/2}
  exp(+2πi k·x/3) χ(t)`), and the map to `kept9.rs` are fixed here and in G4, derived from the code before any run
  (section 7, G4).

**What the stake constructs, and which theorem hypotheses it meets.** It constructs the box, the hop, the read at
`θ = π/60`, the kept and fresh readers, the meeting, the alternatives, and the 54 lone and seventeen pair starts.
`walker_walk_is_lone` (`LocalState.lean` at 9ed2ee1b, line 2843; line 2845 in this worktree's uncommitted copy) is
stated for the ring beat `walkBeatW` at `π/12` only; its hypotheses are not met here and it is not cited for this
beat (M-BOUND-HYPOTHESIS-UNMET). Its box form for two walkers is the owed `pair_free_is_lone`.
`Paid0.kept_hop_whole` and `fresh_not_whole` are scalar record identities with no modes; on the box they describe
exactly the two `k = 0` starts, which LONE-BEAT therefore prints apart and does not read.

## 3. The intended statements (`lean/CIRISHolon/EncounterDraft.lean`)

**Elaboration of this draft** (draft 3, 2026-12-19, from `lean/`, `lake env lean CIRISHolon/EncounterDraft.lean`,
one Lean process): exit 0, 0 errors, 8 warnings that a declaration uses `sorry` (the 8 owed statements below), no
other message from the file (Lake prints its own line that the manifest's Mathlib revision is out of date; `lake
update` was not run). The three `#guard_msgs` blocks of section 4c pass. `#print axioms` on a scratch copy prints
`propext` alone for `theHops_length`, and `propext`, `Classical.choice`, `Quot.sound` for `product_keeps_product`,
`meet_offsite`, `plant_L1_false`, `plant_L2_false`, `plant_L3_false`. On the same scratch copy, with P-L1's fault
taken out (`readP θ := read θ`), its block reports `Docstring on #guard_msgs does not match generated message`, an
error: the G3 block fails by an error when its plant is not convicted.

Proved in the draft (no `sorry`; axioms printed at G2), six theorems:

- `theHops_length : theHops.length = 15`: the beat has fifteen hops (by `rfl`).

- `product_keeps_product (U V) (u v) : IsProduct ((lift1 U * lift2 V).mulVec (fun p => u p.1 * v p.2))`: every
  product description keeps a product a product, for every `U`, `V`.
- `meet_offsite (κ) (p q) (h : p.1.1.1 ≠ p.2.1.1) : meet κ p q = (1 : Matrix PR PR ℂ) p q`: the off-site restriction.
- `plant_L1_false : ¬ ∀ p, read (π/60) p p = 1`; `plant_L2_false : hop 0 1 ≠ 1`; `plant_L3_false : ¬ ∀ κ p q,
  meet κ p q = 1 p q`: the negations of G3's three plants, proved before the freeze, depending on no rule.

Checked in the draft, not theorems (section 4c): three `#guard_msgs` blocks, each running one negation's proof
script unchanged on the operator with G3's fault put in (`readP`, `hopP`, `meetP`, each the identity), and naming the
error it must fail with (G3).

Not stated in Lean: C-INERT's frame leg (`frame = kept` at `θ = 0`; `box_noread` states kept = fresh only) and
C-WHEN (section 5). Both are the instrument's checks alone, on the algebra stated there.

OWED (each `sorry` in the draft). After the freeze each ends in one of four outcomes: proved as stated; proved with
an added hypothesis; refuted; not decided. A statement proved (as stated or with its hypothesis, written in) goes
into the frozen `Encounter.lean`; a refuted one goes in as its negation, proved; one not decided is left out of
`Encounter.lean`, kept in the draft with its `sorry`, and recorded as not decided. `Encounter.lean` therefore never
holds a `sorry`, and no gate depends on which outcome an owed statement reaches.

| statement | rule | what a refutation looks like |
|---|---|---|
| `box_kept_ne_fresh : ∃ k s, k ≠ 0 ∧ keptR (π/60) (loneStart k s) ≠ freshR (π/60) (loneStart k s)` | LONE-BEAT (F) | a proof that kept and fresh agree at all 52 staked starts with `k ≠ 0` |
| `box_kept_ne_frame : ∃ k s, k ≠ 0 ∧ keptR (π/60) (loneStart k s) ≠ chan (frameBeat (π/60)) (loneStart k s)` | LONE-BEAT (K) | the same for the frame placement |
| `box_noread (ρ) : keptR 0 ρ = freshR 0 ρ` | C-INERT | a state where the inert reader separates them |
| `pair_free_is_lone (θ ψ1 ψ2) : out θ 0 ψ1 ψ2 = fun p => (loneBeat θ).mulVec (withReader ψ1) p.1 * (loneBeat θ).mulVec (withReader ψ2) p.2` | C-FREE | a start where the free pair is not the lone walker carried to each |
| `pair_meet_not_product : ∃ inp ∈ pairInputs, ¬ IsProduct (out (π/60) (π/60) inp.1 inp.2)` | PAIR-JOINT (J1) | a proof that MEET-READ keeps all seventeen staked starts products |
| `pair_readers_see_meeting : ∃ inp ∈ pairInputs, readersOf (out …) ≠ readersApart (out …)` | PAIR-JOINT (J2) | a proof that the readers' record is the product of their own at all seventeen |
| `meet_commutes_read (θ κ)` | structural | a commutator that is not zero |
| `blind_readers_apart (θ κ ψ1 ψ2)` | C-COMMUTE | a start where, with the spin-blind shift, the readers' record is not the product of their own |

Every existence is at the staked starts, so a Lean witness lies in the instrument's set. Added hypotheses that count
as "proved only with an added hypothesis", for the universal statements only (`box_noread`, `pair_free_is_lone`,
`meet_commutes_read`, `blind_readers_apart`): a restriction of the states, of the angle, or of the box. For the
existence statements no added hypothesis is admitted: they are proved as stated, refuted, or not decided.

**The route to each proof, named.** `box_noread`, `pair_free_is_lone`: `read 0 = 1` and `meet 0 = 1` entrywise, then
the factorization of `product_keeps_product` step by step along the beat. `meet_commutes_read`: both operators are
block-diagonal in the sites and act on the spins by functions of `A` (`A` commutes with itself), entrywise.
`blind_readers_apart`: every operator of the blind beat commutes with `A_1` and `A_2`; expand the start in `A`'s
eigenbasis; each `(a1, a2)` sector evolves alone, the readers' state in it depends on `(a1, a2)` only and is a
product, and the walkers' states of different sectors are orthogonal. The four existence statements: reduce to the
plane wave's momentum block (the lone beat acts on a 2 × 2 spin block times the reader at fixed `k`), exhibit one
entry of the difference at a named `k`, and show it nonzero from `cos (π/60)`, `sin (π/60)` bounds. The existence
statements on 11,664-dimensional states are the likely ones to end "not decided"; that outcome is recorded and
gates nothing.

**What no statement may assume.** None takes as a hypothesis that the pair output is entangled, that the readers
are correlated, or any value of `cos (π/60)`. The meeting enters only through `meet`; the reader only through `read`.

**Which leg decides.** The rule's answer is read from the instrument's certificate (section 6): the class of each
quantity by residues, its size exact or bounded. The Lean outcomes are reported beside the answer as one of the four
outcomes and are never gate conditions. Where a Lean statement is proved or refuted it must agree with the
certificate on the staked starts: a proved existence at a staked start where every residue of that start's quantity
is zero at both primes, or a refutation where a residue is nonzero, makes the rule read INSTRUMENT-COULD-NOT-ANSWER.
Where it is not decided, the report says "Lean not decided" and the certificate's answer stands.

**The size each existence carries.** At the witness the record names (the staked start of largest size): for
LONE-BEAT the exact value of `HS2` in `Q(ζ_120)` (the lone leg is computed exactly, section 6); for PAIR-JOINT the
exact value of `J1` and `J2` at the input of largest double, recomputed exactly in `Q(ζ_120)` at that one input,
and at every other input the interval `[d - eps_P, d + eps_P]` that section 6's bar makes rigorous. The Lean
statements themselves carry no size; no size is claimed as proved in Lean.

**Which later tasks take which outcome.** JOINT-WRITTEN: A9b-2 builds occupancy three on MEET-READ, and A10's word
and charge act on a pair that holds a joint record. JOINT-IN-STATE-ONLY: A9b-2 asks why the readers miss the meeting
before it stakes three. JOINT-NONE: MEET-READ is no encounter on this box, A9b-1 returns to the research lead before
A9b-2. LONE-BEAT KEPT-NOT-NEEDED would mean the engine's cadence makes the kept reader idle on the box's 26 nonzero
momenta; A9b-2 then states the reader as fresh, and HAND-9's carrier is questioned at the box momenta.

## 4. The meeting rule, and why it is one rule

The record says "a read is a meeting; under every read is a step that could be run backward, shared by the thing and
whatever met it" (`Meeting.lean`'s header, quoting FRAME.md, taken as generated, not re-checked), and proves the
two-sided step `exp(-i χ z z)` keeps the pair's whole (`Meeting.meet_whole`) and runs backward (`meet_back`). The
engine's read has the walker's side on colour's line (`A = n·σ`) and the reader's side on `σ_x`. MEET-READ puts the
other walker in the reader's place, its colour spin as the line: `exp(-i κ A ⊗ A)`. No new operator and no new
strength: `κ` is the read's own share `π/60`, taken at every hop where the two share a site. It commutes with
relabelling.

Its two-walker generator is settled by algebra, not by a run: `A_1 A_2 = ((A_1 + A_2)^2 - 2)/2` because `A^2 = 1`.
That is the charge-axis term of the record's pair contact (`ContactDensity.eightContact`; `contact_phase`'s
`q (M^2 - n)/2` at `n = 2`) with the charge axis on colour's axis, and it has no exchange term `xx + yy + zz`. So the
pair generator MEET-READ gives is the charge-axis contact alone. That absence is the rule's structure, not a
finding. The record's full contact at `n = 2` (with its exchange term) is not read in A9b-1, not even as an
alternative; it is A9b-2's, with the word charge `q` (section 12, section 14).

Because `meet` and `read` are both functions of `A_1`, `A_2` and the sites, a beat whose hop commutes with `A` leaves
the readers' record a product on every product start (`blind_readers_apart`, owed, route in section 3). So J2 can be
nonzero only through the spin-turning hop, which A9a's ring abstracted; C-COMMUTE shows J2 zero where J1 is not.

What "meet" is, fixed before computing: the same site after the same hop, both having hopped. MEET-WHEN reads four
alternatives against it; they are not the rule.

## 5. The controls, each with the outcome that counts as it failing

- **C-FREE** (control of PAIR-JOINT and MEET-WHEN): at `κ = 0`, J1 = J2 = 0 on all seventeen inputs
  (`product_keeps_product` with `pair_free_is_lone`). Fails if any residue at either prime is nonzero, or any double
  is at or above `eps_P`. Then PAIR-JOINT and MEET-WHEN read CONTROL-BROKEN.
- **C-PRODUCT-ENCOUNTER** (a calibration of the J1 path, and nothing more): at each hop, after the hop, walker `i`
  takes `exp(-i κ A_i)` at every site where walker `j`'s free lone wave (walker `j` alone, `κ = 0`, after the same
  hop) has a nonzero amplitude, and the identity elsewhere: `lift1 (U_h) * lift2 (V_h)`, fixed from the free run,
  entries in `Q(ζ_120)`. On the seventeen plane-wave inputs every site is in the support, so this is `exp(-i κ A)` on
  each walker at every hop, independent of the other walker: the lone beat with an extra turn. It is not a product
  description of an encounter, and nothing about the encounter rests on it. As mathematics it is a tautology
  (`product_keeps_product`); as a control it calibrates the instrument's J1 path on a map that moves the state and must
  give J1 Z2, so it can fail only by a fault in that path. Fails if its J1 is NONZERO at any input or its double is
  at or above `eps_P`; then PAIR-JOINT reads CONTROL-BROKEN. P-SWAP (G6) is the evidence that the J1 path can fail.
  Printed beside: D_PE = HS2(|Φ_RULE⟩⟨Φ_RULE| − |Φ_PE⟩⟨Φ_PE|) on each input.
- **C-COMMUTE** (the joint measure's control, M-CONTROL-CANNOT-FAIL for J2): the pair's beat with the spin-blind
  shift `hopBlind` in place of the hop (`pairBeatBlind`), meeting and reads as in the rule. J2 = 0 on all seventeen
  (`blind_readers_apart`, owed). Fails if J2 is NONZERO at any input or its double is at or above `eps_P`; then
  PAIR-JOINT reads CONTROL-BROKEN. Its J1 is printed per input, read by no answer: where it is NONZERO it shows J2 zero while J1
  is not. Its planted fault is P-RR (G6).
- **C-INERT** (control of LONE-BEAT): at `θ = 0`, kept = fresh = frame on all 54 starts (kept = fresh is
  `box_noread`; frame = kept at `θ = 0` is not stated in Lean: at `θ = 0` every read is the identity, so the three
  maps are the same product of hops). Fails if any residue is nonzero or any double is at or above `eps_L`; then
  LONE-BEAT reads CONTROL-BROKEN. Its planted fault is P-DROP (G6).
- **C-WHEN** (control of MEET-WHEN's D path, M-CONTROL-CANNOT-FAIL for D): at `κ = 0`, `θ = π/60` kept, the five
  maps CROSS, FRAME, END, SEQ, PE against RULE at `κ = 0`: D_X Z2 on all seventeen inputs, 85 values. By algebra:
  every alternative's meeting (CROSS's, FRAME's `exp(-i 5κ A ⊗ A)`, END's `exp(-i 15κ A ⊗ A)`) and PE's turn
  `exp(-i κ A)` is the identity at `κ = 0` (`cos 0 = 1`, `sin 0 = 0`, also in the field), and SEQ's two hops act on
  different walkers and commute, so each map at `κ = 0` is RULE at `κ = 0` and every residue of D is 0. Fails if any
  residue is nonzero or any double is at or above `eps_P`; then MEET-WHEN reads CONTROL-BROKEN. It shows the D path
  can return Z2. Its planted fault is P-WHEN (G6).

## 6. The certificate and the bars (derived here)

**Exact certificate.** Every entry of every operator and start lies in `Q(ζ_120)`: `cos(π/60)`, `sin(π/60)`,
`1/sqrt 3`, `1/sqrt 2`, `1/sqrt 27`, `i`, `1/2` and the box phases `ζ_3` all do. The instrument maps `ζ_120` to
`g = h^((p-1)/120)` in `F_p`, `h` the least primitive root mod `p`, for the two primes `p ≡ 1 (mod 120)` that are the
two smallest above `2^25`, 33,554,641 and 33,554,761 (fixed by this rule, not by any data); 2 and 3 are invertible.
The run header prints both primes, both `h` and both `g`. This is a ring map from `Z[ζ_120, 1/6]` to `F_p`, and
every constant goes through it as its polynomial in `ζ = ζ_120`, never as a root chosen apart in `F_p` (a square
root picked separately mod `p` is a different map, and its residues would mean nothing). With `ζ ↦ g`:
`i = ζ^30`; `ζ_3 = ζ^40`; `sqrt 3 = ζ^10 + ζ^-10` (`2 cos(π/6)`); `sqrt 2 = ζ^15 + ζ^-15` (`2 cos(π/4)`);
`1/sqrt 3 = sqrt 3 / 3`; `1/sqrt 2 = sqrt 2 / 2`; `1/sqrt 27 = sqrt 3 / 9`; `cos(jπ/60) = (ζ^j + ζ^-j)/2` and
`sin(jπ/60) = (ζ^j − ζ^-j)/(2 ζ^30)` for the angles `θ, κ` (`j = 1`), `5θ, 5κ` (`j = 5`) and `15κ` (`j = 15`), and
`j = 0` at `θ = 0` or `κ = 0`; the spinors and projectors use only `1/2`, `i` and `1/sqrt 2`. Complex
conjugation is `ζ ↦ ζ^{-1}`, so `HS2(X) = tr(X X^†)` is computed from one pass at `g` and one at `g^{-1}`. Residues
are held below `p` in doubles and reduced after every multiply-add of at most four terms (`4 p^2 < 2^53`).

**Classes.** One rule, stated once. A quantity whose residue is nonzero at either prime is NONZERO, exactly, whatever
the size of its double; its double is printed beside it. A quantity with both residues 0 and its double below its
eps is Z2. INSTRUMENT-COULD-NOT-ANSWER fires for a rule when a quantity it reads has both residues 0 and its double
at or above its eps. An exact zero is claimed only with a Lean proof. The class of a max over starts or inputs (F,
K, J1, J2, each D_X) is taken from its members: NONZERO when some member is NONZERO, Z2 when every member is Z2,
otherwise INSTRUMENT-COULD-NOT-ANSWER. PAIR-JOINT also reads the classes per input: an input with J2 NONZERO and J1
Z2 is impossible for a pure state (J1 Z2 would make the pair a product, and the readers with it), so it makes
PAIR-JOINT read INSTRUMENT-COULD-NOT-ANSWER, and exactly one answer fires per line.

**Sizes.** The lone leg (108 amplitudes; the fresh path a 54 × 54 matrix) is also computed exactly in `Q(ζ_120)`
with BigInt coefficients: every lone size is printed exactly, with its double. The pair leg's sizes are doubles with
the bar below, so each is the interval `[d − eps_P, d + eps_P]`; at the PAIR-JOINT witnesses (the input of largest
double for J1 and for J2 under RULE) the state and the quantity are recomputed exactly in `Q(ζ_120)` and printed
exactly. Every D_X (MEET-WHEN, and the κ = 0 rows of C-WHEN) is an interval only, `[d − eps_P, d + eps_P]`; none
is recomputed exactly. A NONZERO quantity whose double is below its eps is reported as NONZERO with the interval's
upper end.

**Float bars (derived).** Unit roundoff `u = 2^-53 = 1.1102e-16`. The bars hold for any instrument in IEEE binary64
with round to nearest that keeps the four numerical rules N1-N4. The primary keeps them, and the sheet (section 8)
requires them of the second instrument word for word, so each instrument is within its eps of the true value and
G5's `2 eps` is derived for both.
- N1: every sum of more than four terms is a pairwise sum (recursive halving), never a running sum.
- N2: each operator of a step (a hop, a read, a meeting) is applied as its own sparse map, at most four nonzero
  entries a row; no product of operators is formed in advance.
- N3: marginals are formed from the amplitude matrix `Ψ` (108 × 108; `ρ_1 = Ψ Ψ^†`, `ρ_2 = Ψ^T conj(Ψ)`), never by
  tracing an 11,664-square matrix.
- N4: no trigonometric function of a large argument. A box phase is `ζ_3^m` with `m = (k·x) mod 3` (a hop's phase
  at momentum `k`: `m = k_a w mod 3`), an integer: `ζ_3^0 = 1`, `ζ_3^{±1} = −1/2 ± i sqrt(3)/2`, `sqrt(3)` the
  correctly rounded square root. The only angles given to `cos` and `sin` are `θ, 5θ, κ, 5κ, 15κ` at `π/60` (at
  most `π/4`) and `0`, from a libm within 1 ulp.

The derivation:
- One operator application `y = M x`, at most `r = 4` complex terms a row (N2): the complex multiply-add error is at
  most `sqrt 2 · γ_{r+2} · ‖|M|‖_2 ‖x‖`, `γ_k = k u / (1 − k u)`; with `‖|M|‖_2 ≤ 3` for every operator here (the
  row and column sums of `|M|` are at most `1 + (1/sqrt 3 + sqrt(2/3))^2 < 3`) that is at most `25.5 u ‖x‖`. The
  entries themselves (cos, sin within 1 ulp, products with `1/sqrt 3`, `ζ_3` by N4) carry relative error at most
  `4 u`, adding `4 u · 3 = 12 u`. So one application adds at most `40 u` to the state's 2-norm error (`‖x‖ = 1`).
- Starts: `27^{-1/2} · ζ_3^m · spinor` (N4), at most seven roundings (square root and division for `27^{-1/2}`, the
  square root in `ζ_3`, square root and division for `1/sqrt 2`, two products): relative error at most `8 u`.
- Lone state: 30 applications, `δ_L = 30 · 40 u + 8 u = 1208 u`. Pair state: at most 90 applications (SEQ),
  `δ_P = 90 · 40 u + 8 u = 3608 u = 4.006e-13`.
- Fresh path: 15 channel steps on a trace-one `ρ` (`‖ρ‖_F ≤ 1`), each two Kraus operators applied on both sides
  (`4 · 40 u`) plus the trace's sum (`u`): `15 · 161 u = 2415 u`, plus the start's `16 u`: `δ_F = 2431 u`.
- A reduced state from a vector: `‖Tr_B(ψ φ^†)‖_F ≤ ‖ψ‖ ‖φ‖`, so `ψ̂ψ̂^† − ψψ^†` traced is at most `2 δ + δ^2`,
  plus the rounding of forming it.
- A difference `X` of two trace-one positive matrices has `‖X‖_F ≤ 2`. `HS2(X̂) − HS2(X)` is at most
  `2 ‖X‖_F ‖ΔX‖_F + ‖ΔX‖_F^2`, plus the pairwise sum's `⌈log2 N⌉ u ‖X‖_F^2` (N1), plus `2 u ‖X‖_F^2` for each
  term's square `re^2 + im^2`.
- LONE (F, K): `‖ΔR_kept‖ ≤ 2 δ_L + δ_L^2 + 3 u ≤ 2420 u` (a product and a two-term sum per entry of `R`);
  `‖ΔR_fresh‖ ≤ δ_F`; `‖ΔX‖ ≤ 2420 u + 2431 u + 2 u = 4853 u` (the subtraction); `N = 2916`, `⌈log2 N⌉ = 12`:
  `4 · 4853 u + (12 + 2) · 4 u = 19,468 u`. `eps_L = 20000 u = 2.2204e-12`.
- PAIR (J1): `‖Δρ_12‖ ≤ 2 δ_P + u`; `‖Δρ_1‖, ‖Δρ_2‖ ≤ 2 δ_P + 8 u` (a product and a pairwise sum of 108, N3);
  `‖Δ(ρ_1 ⊗ ρ_2)‖ ≤ 4 δ_P + 17 u`; `‖ΔX‖ ≤ 6 δ_P + 20 u = 21,668 u`; `N ≤ 11,664^2`, `⌈log2 N⌉ = 28`:
  `4 · 21,668 u + (28 + 2) · 4 u = 86,792 u`. J2 (`ρ_R` from pairwise sums of 2,916 products, its marginals
  two-term sums: `‖ΔX‖ ≤ 6 δ_P + 35 u`, `N = 16`: `86,756 u`) and D_X (`‖ΔX‖ ≤ 4 δ_P + 4 u`: `57,864 u`) fall below
  the same bar. `eps_P = 90000 u = 9.992e-12`.
- G4, against the referee (the map in section 7, G4). The referee's argument is not reduced (`kept9.rs:57` forms
  `x = α p_a` with `α ∈ {0.5, 1}` and takes `sin x`, `cos x`; `p_a` is shared by the fifteen factors, and with
  `α = 0.5` the factor has period `4π` in `p_a`, more than any `p_a` here (at most `8π/3`), so there is nothing to
  reduce outside the referee). The example
  passes `p_a = k_a · P`, `P = 4.0 * PI / 3.0` in Rust (`4 · PI` exact, the division rounded; `|PI − π| ≤ 2^-52`),
  so `|P − 4π/3| ≤ (4π/3)(2 u + u^2) ≤ 8.4 u`; `k_a ∈ {0, 1, 2}` and `α ∈ {0.5, 1}` multiply exactly, so the
  argument `x` (at most `8π/3`) carries `|Δx| ≤ 16.8 u`, and each of `cos x`, `sin x` carries `16.8 u + u`
  (libm within 1 ulp): the hop factor `r` is off by at most `sqrt 2 · 17.8 u ≤ 25.2 u` in 2-norm. The read factor
  `eq` (`θ = PI/60`, `sin θ / sqrt 3`): at most `2 u`. A quaternion product of unit quaternions (each component a
  sum of four products, `Σ |p_i| |q_j| ≤ 1`) adds at most `γ_4` a component, `8.01 u` in 2-norm, and passes the
  factors' errors through unchanged in norm. So each `g = qmul(eq, r)` is off by at most `25.2 + 2 + 8.01 = 35.3 u`,
  and `a = qmul(a, g)` adds `8.01 u` a hop: fifteen hops, at most `15 · 43.3 u = 650 u` (second-order terms below
  `10^-25`). The instrument's 2 × 2 lone beat (hop blocks `ζ_3^{∓ k_a w}` on the spin projectors by N4, read
  blocks `exp(∓ i θ A)`), 30 applications: `1200 u`. The quaternion components read from `W`: `2 u`. Sum `1852 u`;
  `eps_G4 = 2000 u = 2.2204e-13` per component.
- G5: both instruments keep N1-N4, so each is within its eps of the true value and they differ by at most `2 eps`
  (eps_L for lone rows, eps_P for the rest). The class clauses follow on derived edges: where the primary's double
  is above `3 eps` the second's is above `eps`; where the primary's class is Z2 (double below `eps`) the second's is
  below `3 eps`.

These are derived in this section (`A9B_ENCOUNTER1_STAKE.md`, section 6) and listed for the research lead to check;
none is taken from a value seen.

## 7. Gates, each with its planted fault

A red gate means no rule is read. A gate whose instrument or plant is not written is NOT RUNNABLE and counts red.
Each plant fails by an error in the thing it breaks, decided by a residue, a fixed numerical offset or a Lean
check; no plant is convicted by a timeout or by rounding; no plant's conviction depends on any rule's answer. Every
plant names the place where it is nonzero, and the outcome that counts as the plant failing (the gate not convicting
it).

- **G1 LEAN-LOCAL.** The frozen `lean/CIRISHolon/Encounter.lean` (the draft's definitions unchanged; the proved
  declarations of section 3; each owed statement that was decided, as stated or as its negation) elaborates with
  `lake env lean`, 0 errors and 0 warnings that a declaration uses `sorry`. It prints the list of its theorems and
  the list of owed statements left out as not decided; the count of theorems is 6 plus the number decided (the six
  proved in the draft: `theHops_length`, `product_keeps_product`, `meet_offsite`, `plant_L1_false`,
  `plant_L2_false`, `plant_L3_false`; then each decided statement, as stated or as its negation), and the list of
  decided statements is committed alone before G1 runs. The three `#guard_msgs` blocks of G3 are in the file and
  are covered by "0 errors". Plant P-G1: a copy of `Encounter.lean` with the
  proof of `plant_L1_false` replaced by `sorry`; G1 must go red on it. The plant fails if G1 passes it.
- **G2 AXIOM.** `print_axioms.sh` prints, for every theorem present in `Encounter.lean`, axioms drawn only from
  `propext`, `Classical.choice`, `Quot.sound` (`theHops_length` prints `propext` alone), count asserted equal to G1's
  (6 plus the number decided). Plant P-G2: the same copy as P-G1; G2 must print `sorryAx` for
  `plant_L1_false` and go red. The plant fails if G2 passes it.
- **G3 LEAN-PLANTS.** Three false forms, each convicted by its proved negation, and three planted faults in the
  operators, each convicted BY AN ERROR. The false forms and their negations, theorems present in `Encounter.lean`
  (proved in the draft before the freeze): P-L1 `∀ p, read (π/60) p p = 1`, negation `plant_L1_false` (nonzero in
  the read's diagonal, `cos (π/60) − 1`); P-L2 `hop 0 1 = 1`, negation `plant_L2_false` (the origin's diagonal entry,
  `0` against `1`); P-L3 `meet_offsite` with its hypothesis dropped, `∀ κ p q, meet κ p q = 1 p q`, negation
  `plant_L3_false` (at `κ = π` on a coincident configuration, `−1` against `1`). A false Prop elaborates; what
  convicts it is the negation's proof. The faults: the read made the identity (`readP`), the hop made the identity
  (`hopP`), the meeting made the identity everywhere, its site condition dropped (`meetP`). For each, a `#guard_msgs`
  block in `Encounter.lean` (the draft's section 4c) runs the negation's own proof script, unchanged but for the
  operator's name, on the faulted operator, and names word for word the error it fails with (P-L1: `mod_cast has type
  True : Prop but is expected to have type Real.cos (Real.pi / 60) = 1 : Prop`; P-L2: `tactic 'rewrite' failed, did
  not find instance of the pattern ...` with `h1 : True`; P-L3: `unsolved goals ... h1 : True ⊢ False`;
  metavariables printed as `?_` under `pp.mvars false`, so no counter enters a message). G3 is green when the three
  negations are among G1's printed theorems and the three blocks pass. A plant fails, and G3 goes red, by an error:
  if a faulted script went through, or failed with another message, `#guard_msgs` reports `Docstring on
  #guard_msgs does not match generated message`, an error, and G1's "0 errors" fails with it (checked on a scratch
  copy, section 3); a negation absent from G1's list is G3 red.
- **G4 HOP-REF.** The map is fixed here, derived from the code: `kept9.rs` builds `w(sg, p)` as the quaternion product
  over `list_from(0)` in list order, entry 0 leftmost (`kept9.rs:49-72`, `w` at `kept9.rs:76-78`); `list_from(0)` is `beat_list()`, which is
  in matrix order (entry 0 the last hop in time, `lorentz3.rs` doc of `beat_list`), and `OrderBlind.subs` is its
  reverse (time order). Each factor is `eq · r`, the read's quaternion `[cos θ, −sg sin θ/sqrt 3 (×3)]` times the
  hop's `[cos(α p_a), sin(α p_a) e_a]`, `α = w/2`. The quaternion `q0 + q1 e_x + q2 e_y + q3 e_z` maps to the 2 × 2
  matrix `q0 − i (q1 σ_x + q2 σ_y + q3 σ_z)`, a homomorphism; so the referee's product is `E_15 R_15 … E_1 R_1` in
  time order, later hops on the left, the hop before the read within each step, which is `loneBeat`'s order.
  Notation: `k` is the integer triple mod 3; the momentum is `(2π/3) k`; the engine's `α` is a half-cell weight,
  `w = 2α`; the referee is called at `p = 2 · (2π/3) k`, so `α p_a = 2π k_a w / 3 =: φ_a`. Under this map the hop's
  quaternion `cos(α p_a) + sin(α p_a) e_a` is `cos φ_a − i sin φ_a σ_a`, the instrument's hop block at momentum
  `(2π/3) k` for the phase `exp(+2πi k·x/3)` (`ζ_3^{−k_a w}` on spin `+1`, `ζ_3^{+k_a w}` on spin `−1`); and the read's quaternion is `cos θ + i sg sin θ A`, the
  instrument's `exp(∓ i θ A)` on the reader's `σ_x` branch `±`, so branch `σ_x = ±` corresponds to `sg = ∓1`. The
  comparison: for each of the 27 box momenta and each branch, the instrument's `W_±(k)` is converted to its quaternion
  (`q0 = Re tr(W)/2`, `q_a = Re(i tr(σ_a W))/2`; the imaginary parts are checked below `eps_G4`) and compared with the
  referee's `w(∓1, p)`: 27 × 2 × 4 = 216 components, each within `eps_G4 = 2.2204e-13`, count asserted. The referee
  is run by a Rust example printing `w` at the 27 momenta, `p_a = k_a · (4.0 * PI / 3.0)` (`RUSTC_WRAPPER= CARGO_TARGET_DIR=<dir> CARGO_BUILD_JOBS=4
  nice cargo run --release -p holon-unify --example a9b_kept9_box`). A failure under this map is G4 red, not a choice
  of convention; there is no amendment path for the sign. Plants: P-DIR (the hop with spin `+1` moving `−w`), P-WT
  (every hop of weight 1), P-ORD (the fifteen hops in reversed time order); each nonzero in `W_±(k)` at some box
  momentum by more than `eps_G4`. A plant fails if G4 passes it. If a plant's difference is not above the bar at any
  box momentum the plant is void and G4 is red.
- **G5 SECOND INSTRUMENT.** `conformance/unify/a9b_encounter/second/`, written by a separate session outside the
  repository from the sheet of section 8 alone, in complex doubles. It reports every row of section 8's formats: 216
  lone rows, 306 pair rows (17 inputs × 9 maps × J1, J2), 85 when rows (17 inputs × CROSS, FRAME, END, SEQ, PE): 607
  comparisons, count asserted. Each value within `2 eps` of the primary's (eps_L for lone rows, eps_P for the rest).
  Class agreement, on derived edges (section 6): the classes are the primary's (by residue); wherever the primary's
  double is above `3 eps` the second instrument's must be above `eps`, and wherever the primary's class is Z2 its
  double must be below `3 eps`. Both follow from the value clause (two instruments each within `eps` of the truth
  differ by at most `2 eps`); each is printed per row so a disagreement is named. Plant P-SI:
  the second instrument's rows offered to the comparison with two named rows offset by a fixed amount: `pair,0,FREE,J1`
  with `20 eps_P` added, and `lone,100,0,IKF` with `20 eps_L` added (both true values 0 by C-FREE and C-INERT). G5
  must report both rows as differences. The plant fails if G5 reports either row as agreeing.
- **G6 CONTROLS.** C-FREE, C-PRODUCT-ENCOUNTER, C-COMMUTE, C-INERT and C-WHEN are evaluated as in section 5, count
  asserted: C-FREE 34 (J1, J2 on 17), C-PRODUCT-ENCOUNTER 17 (J1), C-COMMUTE 17 (J2), C-INERT 108 (IKF, IKM on 54),
  C-WHEN 85 (five D_X on 17): 261. G6 is red only when that count is wrong or one of the four plants below is not
  convicted. Whether each control holds is not G6's condition: the rules read it, a failed control giving
  CONTROL-BROKEN for the rules section 5 names (block line `precedence`). Each control's path has a planted fault that must make that control fail by a nonzero
  residue or a double at or above its eps, decided on a named row, with no rule's answer involved:
  - P-SWAP (the J1 path of C-FREE and C-PRODUCT-ENCOUNTER): the C-FREE branch with the meeting replaced by the swap of
    the two spins at a shared site (label-blind and entangling); its J1 must be NONZERO at some input, nonzero in the
    pair's connected part at the coincident sites. The plant fails if J1 is zero at both primes on all seventeen.
  - P-RR (the J2 path of C-COMMUTE): the BLIND map with the two reader bits turned by `exp(-i (π/4) σ_x ⊗ σ_x)` before
    the first hop. Every operator of the blind beat commutes with `A_1`, `A_2` and with the readers' `σ_x`, so in
    each `(a_1, a_2)` sector the readers are turned by the plant's gate and reader `i` by `exp(-i (π/4) a_i σ_x)`
    (the fifteen reads); tracing the walkers, both
    readers' own states are `1/2`, while in the `σ_x` basis the entries where both readers flip are
    `∓ ⟨A_1⟩⟨A_2⟩ / 4`. At input 0 (both walkers spin `+z`, `⟨A_i⟩ = 1/sqrt 3`) those four entries alone give
    J2 at least `4 (1/12)^2 = 1/36`. The plant fails if C-COMMUTE passes it.
  - P-DROP (C-INERT): the fresh path at `θ = 0` with hop 8 (`(0, 2)`) left out. At `k = (1, 0, 0)` only the axis-0
    hops act on the spin, all functions of `σ_x`, and hop 8 alone is `exp(-i (4π/3) σ_x)`, so on spin `+z`
    (`⟨σ_x⟩ = 0`) the two pure states' overlap is `cos^2(4π/3) = 1/4` and row `lone,100,0,IKF` is `2 (1 − 1/4) =
    3/2`. (At `k_0 = 0` hop 8 is the identity and the plant is zero there; the named row is where it is not.) The
    plant fails if C-INERT passes it.
  - P-WHEN (C-WHEN): END at `κ = 0` taken as the literal `exp(-i (π/4) A ⊗ A)` (draft 2's definition). At `κ = 0`
    each free walker's site distribution stays uniform on a plane wave and the pair is a product, so after hop 15
    the walkers share a site with weight exactly `1/27`; the plant puts the phases `e^{∓iπ/4}` on that weight, and
    since `meet` commutes with the reads, D_END `= 2 (1 − |⟨Φ|Φ'⟩|^2) ≥ 52 (2 − sqrt 2) / 729 > 0.04` on every
    input, far above `eps_P`. The plant fails if C-WHEN passes it.
- **G7 OFFSITE.** The meeting step of the pair (`meet κ` followed by the two reads), on every post-hop basis
  configuration of two walkers at different sites (`p.1.1.1 ≠ p.2.1.1`): 54 × 54 = 2,916 position-spin pairs less the
  108 that share a site (27 sites × 4 spin pairs) = 2,808, times 4 reader states = 11,232 configurations, at each of
  the fifteen hops (the reads' angle is the same at every hop; the step is evaluated fifteen times so a hop-indexed
  fault is seen): 168,480 comparisons, count asserted. Each equals the two reads alone, all residues of the
  difference 0 (`meet_offsite`). Plant P-CROSS: `meetCross` used as the meeting; it must give a nonzero residue on a
  post-hop configuration of two walkers at distinct sites on the hop's line (nonzero in the `sin κ` entries there).
  The plant fails if G7 passes it.
- **G8 WORK.** Every gate prints its count of comparisons; a gate with 0 comparisons, or a count other than the one
  named here, is red (M-VACUOUS-SUCCESS). The unitarity check of M-NONBIJECTIVE-STEP prints its count: 20 operators
  (the six lone hops of `OrderBlind.subs`, `read θ`, `read 5θ`, `meet` at `κ`, `5κ`, `15κ`, `meetCross` on three
  axes, the six `hopBlind`), each `U U^† = 1` with every residue of the difference 0 on the full pair space. A
  failure is G8 red, and so NOT-READ for every rule: that is the one answer a non-unitary step gives.

## 8. The second instrument's sheet (what its author receives, and nothing else)

The sheet fixes the box of quantities, the parameters, the definitions, the numerical rules and the output names and
formats. It gives the model the quantities are computed on, the meeting included, and no value, no answer rule, no
bar, no answer and no expectation. The maps' names show the control design (FREE, PE, SWAP, BLIND, the inert
rows): from them its author can infer which rows are meant to be zero. That moves no computed value; it is stated so
the reader knows. Its contents, literally:

- The box `Z_3^3`, periodic; sites `x = (x0, x1, x2)`, each in `{0, 1, 2}`. The spin basis index `0 = +z`, `1 = −z`;
  the Pauli matrices `σ_x = [[0,1],[1,0]]`, `σ_y = [[0,−i],[i,0]]`, `σ_z = [[1,0],[0,−1]]`; `A = (σ_x + σ_y + σ_z)/sqrt 3`.
  A mode is (site, spin); a walker with its reader is (site, spin, reader bit), reader bit `0` or `1`, `σ_x` on the
  bit exchanging them. Two walkers with their readers: (walker 1 with its reader, walker 2 with its reader),
  11,664 amplitudes.
- The fifteen hops, (axis, weight), in time order, hop 1 first: `(0,1) (1,1) (2,2) (1,1) (0,1) (1,1) (2,1) (0,2)
  (2,1) (1,1) (2,1) (0,1) (1,2) (0,1) (2,1)`. The hop on axis `a`, weight `w`: the spin part with spin `+1` along `a`
  (the `+1` eigenvector of `σ_a`) moves `+w` cells along `a`, the part with `−1` moves `−w`, mod 3; the reader bit is
  untouched.
- The read `exp(-i θ A ⊗ σ_x)` on the walker's spin and its own reader bit, `θ = π/60`; the inert case `θ = 0`.
- One walker. KEPT: the bit set to `0` before hop 1; for `t = 1, ..., 15`: hop `t`, then the read; after the read of
  hop 15 the bit is traced. FRESH: for `t = 1, ..., 15`: hop `t`, a new bit `0` attached, the read, the bit traced.
  FRAME: the bit set to `0` before hop 1; for `t = 1, ..., 15`: hop `t`, and after hops 5, 10 and 15 only the read
  `exp(-i 5θ A ⊗ σ_x)`; after hop 15 the bit is traced. `R` is the walker's 54 × 54 density matrix after the trace.
- Two walkers, both bits `0` before hop 1, for `t = 1, ..., 15`: both walkers take hop `t`, then the meeting, then
  each walker's read on its own bit; after hop 15 nothing is traced (the state is kept whole). The meeting: where
  the two walkers are at one site, `exp(-i κ A ⊗ A)` on the two spins; elsewhere the identity; `κ = π/60`. The
  maps: RULE (as stated); FREE (`κ = 0`); CROSS (the meeting also where the two sites differ along hop `t`'s axis
  only); FRAME (no meeting after hops other than 5, 10, 15; after hops 5, 10, 15, `exp(-i 5κ A ⊗ A)` at a shared
  site); END (no meeting after hops 1 to 14; after hop 15, `exp(-i 15κ A ⊗ A)` at a shared site); SEQ (within hop
  `t`: walker 1 hops, the meeting, walker 2 hops, the meeting, then the reads); PE (no meeting; after hop `t`,
  `exp(-i κ A)` on each walker's spin at every site); SWAP (`κ = 0`, and after hop `t` the two spins exchanged where
  the two walkers are at one site); BLIND (both spin parts move `+w` along the hop's axis; the meeting and the reads
  as RULE).
- The starts: the plane wave `ψ(x, s) = 27^{-1/2} ζ_3^{(k·x) mod 3} χ(s)`, `ζ_3 = exp(2πi/3)`, `k` an integer
  triple; the spinors `+z = (1, 0)`, `−z = (0, 1)`, `+x = (1, 1)/sqrt 2`, `+y = (1, i)/sqrt 2`. Lone starts: the 27
  `k` with entries in `{0, 1, 2}`, in the order `k0 k1 k2` read as a base-3 number, each with `+z` then `−z`. Pair
  inputs, (walker 1's `k`, spinor; walker 2's `k`, spinor), `e = (1,0,0)`:
  0 `(0,+z; 0,+z)`, 1 `(0,+z; 0,−z)`, 2 `(0,+z; e,+z)`, 3 `(0,+z; e,−z)`, 4 `(0,−z; 0,+z)`, 5 `(0,−z; 0,−z)`,
  6 `(0,−z; e,+z)`, 7 `(0,−z; e,−z)`, 8 `(e,+z; 0,+z)`, 9 `(e,+z; 0,−z)`, 10 `(e,+z; e,+z)`, 11 `(e,+z; e,−z)`,
  12 `(e,−z; 0,+z)`, 13 `(e,−z; 0,−z)`, 14 `(e,−z; e,+z)`, 15 `(e,−z; e,−z)`, 16 `((1,1,2),+x; (1,2,2),+y)`;
  `0` is `(0,0,0)`.
- The quantities: `HS2(X) = Σ |X_ij|^2`. Lone `KF = HS2(R_KEPT − R_FRESH)`, `KM = HS2(R_KEPT − R_FRAME)` at `θ =
  π/60`; `IKF`, `IKM` the same at `θ = 0`. Pair: `ρ_12 = |Φ⟩⟨Φ|`, `ρ_1` the partial trace over walker 2 with its
  reader, `ρ_2` over walker 1 with its reader, `J1 = HS2(ρ_12 − ρ_1 ⊗ ρ_2)`; `ρ_R` the partial trace over both
  walkers (a 4 × 4 matrix on the two reader bits), `ρ_R1`, `ρ_R2` its marginals, `J2 = HS2(ρ_R − ρ_R1 ⊗ ρ_R2)`;
  `D = HS2(|Φ_RULE⟩⟨Φ_RULE| − |Φ_X⟩⟨Φ_X|)`.
- The numerical rules, all four kept: complex binary64, round to nearest; N1 every sum of more than four terms a
  pairwise sum (recursive halving); N2 each hop, read and meeting applied as its own sparse map, at most four
  nonzero entries a row, no product of operators formed in advance; N3 `ρ_1`, `ρ_2` formed from the 108 × 108
  amplitude matrix `Ψ` (`ρ_1 = Ψ Ψ^†`, `ρ_2 = Ψ^T conj(Ψ)`); N4 every phase `ζ_3^m` taken from the integer `m` mod 3
  (`1`, `−1/2 ± i sqrt(3)/2`), and `cos`, `sin` called only at `θ, 5θ, κ, 5κ, 15κ` and `0`.
- The formats, one row per line, values `%.17e`: `lone,<k0k1k2>,<s>,<Q>,<value>` with `s` in `{0, 1}` and `Q` in
  `{KF, KM, IKF, IKM}` (216 rows); `pair,<i>,<map>,<J>,<value>` with `i` in `0..16`, `map` in `{RULE, FREE, CROSS,
  FRAME, END, SEQ, PE, SWAP, BLIND}`, `J` in `{J1, J2}` (306 rows); `when,<i>,<X>,<value>` with `X` in `{CROSS,
  FRAME, END, SEQ, PE}` (85 rows).

Its author is a separate session, outside the repository, with no access to the Lean file or to this stake. What the
two instruments share: this sheet's words, so a fault in the sheet reaches both; the Lean leg shares only the
definitions (M-LEGS-SHARE-A-FOOT). Section 6's bars hold for the second instrument because the sheet imposes N1-N4.

## 9. Runs, surprises, cost

Runs: as in the block. The instrument is deterministic; what is varied is order, summation order and author. Three
runs, because PAIR-JOINT and MEET-WHEN are open and nothing on record computes them.

A surprise large enough to run again, from the start with a fresh instrument author: JOINT-NONE (the meeting leaves
every staked product start a product); LONE-BEAT anything but KEPT-NEEDED-BOTH (it would contradict what HAND-9's
gates showed on the momentum carrier); WHEN-INVISIBLE; any control broken; G4 red.

Cost: in the block. The Lean work on the owed statements is not a run.

## 10. Seen when this was written

- LONE-BEAT: HAND-9's gate logs (`hand9_runs/gk4.txt`, `gk4_plantpk4.txt`, `gk5_plantpk5.txt`): per-hop corner masses
  3.6036e-5 to 8.489e-2, once a frame 1.6e-32 to 7.6e-32, fresh per hop 0.758873. These are on HAND-9's mass on the
  continuum momentum carrier, not on R at the box momenta; they bear on F and K and are why the expectation is not a
  prediction. Paid0's scalar `cos(π/2) = 0` against `cos(π/30)^15` is seen; it is the `k = 0` case, printed apart.
  A9a's READER-W answer is seen: KEPT-NEEDED-PER-WALKER (lone, repeated) at `π/12` once a frame on the three-site
  ring (results at 7ae40dc3, lines 14 and 33); it bears on F. Nothing on the box is computed.
- PAIR-JOINT: nothing computed. Seen: `product_keeps_product` and `meet_offsite` proved in the draft (structural);
  the C-COMMUTE argument of section 4 (on paper, owed in Lean). A9a's JOINT answer is seen (JOINT-TRIPLE-SEES-BOTH,
  results line 15) on the ring's three read classes; at class `spin` per walker the results file says the JOINT
  statements expose correlations already in the input under a product map (line 21); nothing is said here of
  `walkOn` and `walkAll`.
- MEET-WHEN: nothing computed.
- Mend 2 (draft 3) computed nothing on the box: no value of F, K, J1, J2 or D was taken. The plants' sizes in G6
  (P-RR's `1/36`, P-DROP's `3/2`, P-WHEN's `52 (2 − sqrt 2)/729`) are paper bounds on planted faults, written from
  the algebra stated there; none is a staked quantity. Seen in the Lean leg: the three faulted scripts' error
  messages (section 4c of the draft), and the axioms of the six proved theorems.
- Not stood on: A9a's amendment 3 (56e30dee, L-FINE-EXCL per walker at `N = 2`), and the uncommitted edits to
  `LocalState.lean` in this worktree; the stake cites `LocalState.lean` at 9ed2ee1b only.

## 11. LESSONS REGISTERED

misfits: M-LONE-READ-FOR-A-JOINT, M-READER-LEFT-OUT, M-JOINT-NOT-MEASURED, M-SPINE-UNREAD, M-BOUND-HYPOTHESIS-UNMET,
M-INSTRUMENT-NOT-THE-STATEMENT, M-REGIME, M-VOLUME-SCALE, M-NONBIJECTIVE-STEP, M-BARE-CHARGE, M-CONTROL-CANNOT-FAIL,
M-PLANT-OBS, M-PLANT-SECTOR, M-IDLE-CALIBRATED-TIMEOUT, M-LEGS-SHARE-A-FOOT, M-VACUOUS-SUCCESS,
M-RETRODICTION-AS-PREDICTION, M-SCREEN-SCOPE-UNSTATED, M-STALE-STANDING-VIEW, M-ABSENCE-CLAIMED-OF-A-STRUCTURE,
M-FOREIGN-DOMAIN-CORROBORATION, M-VALIDATED-NOT-WIRED, M-EXTRAPOLATED-HOLE, M-VERDICT-DROPS-A-STAKE,
M-BAR-FROM-THE-READ, M-HOMOG, M-PARITY-PROTECT, M-FIRST-VIOLATION-ONLY

The three relational misfits are in `conformance/gravity/MISFITS.md:96-98`.

| id | the lesson | how this plan would have repeated it | what stops it here |
|---|---|---|---|
| M-LONE-READ-FOR-A-JOINT | before a freeze, show one thing alone can hold the quantity, or stake the set | reading (i)'s lone beat and calling the pair its product; every per-walker statement of A9a is a product (`walker_walk_is_lone`) | the SET is staked: both walkers, both readers, one beat (PR). PAIR-JOINT's J1, J2 are quantities no product holds (`product_keeps_product`, proved for every `U`, `V`), and P-SWAP shows the instrument's J1 path convicts a non-product map: the discharge rests on these two. C-PRODUCT-ENCOUNTER is only a calibration of the J1 path (on plane waves it is the lone beat with an extra turn, not a product description of an encounter). No-gos checked: `frame_boundary_schedule_one_class`, `stationary_mixing_requires_distinct_reductions`, `rank_one_no_CP`, `heavyDoublet_comm_det` are about external one-body schedules and three-family CP; this plan searches no one-body or external-schedule space for a joint and reads no CP |
| M-READER-LEFT-OUT | name the reader, kept or fresh, across what, and what is dropped | writing the pair on modes only, or at A9a's `π/12` once a frame (HAND-9's P-K4), or fresh per hop | the reader is a bit per walker in the state (`LR = Mode × Bool`), kept across the fifteen hops, traced at the beat's end; what is dropped is its record at the trace. LONE-BEAT reads kept against fresh per hop (`freshR`) and once a frame (`frameBeat`) at `k ≠ 0`; J2 reads the readers' joint record. `kept_three_thirds` against `fresh_three_thirds` is the scalar law; this stake reads it on modes with the hop between reads |
| M-JOINT-NOT-MEASURED | take three reads, each with its reader, and measure the joint, unless a proof shows fewer suffice | building the pair from pair marginals of lone reads, or never measuring what the readers hold together | the joint object is the pure state of two walkers and two readers, computed whole. PAIR-JOINT reads its joint (J1, J2) at the rule's setting, against `κ = 0` (C-FREE) and the commuting hop (C-COMMUTE). Under the four alternatives of MEET-WHEN, J1_X and J2_X are printed and compared by G5, and no answer reads them. At two walkers the joint of two readers and the pair is all there is. The three-reader joint (three walkers) is not measured here: not claimed, A9b-2's |
| M-SPINE-UNREAD | a stake does not test what the spine proves | re-testing `Paid0.kept_hop_whole` / `fresh_not_whole` (which is LONE-BEAT at `k = 0`), A9a's kept-versus-fresh, or `collective_contact` | LONE-BEAT reads F and K over the 52 starts with `k ≠ 0` only; the two `k = 0` starts, where the beat is Paid0's scalar law, are printed apart and read by no answer. F's interest is its class and size where the spin-turning hop acts; the pair-sum algebra is cited, not re-tested |
| M-BOUND-HYPOTHESIS-UNMET | a theorem is used only where its hypotheses are constructed | citing A9a's `walkBeatW` theorems (`π/12`, ring) for `π/60` a hop | section 2 states that `walker_walk_is_lone`'s hypotheses are not met here; its box form is owed (`pair_free_is_lone`) |
| M-INSTRUMENT-NOT-THE-STATEMENT | the instrument must run the operator named | calling a ring or box result "the engine's encounter" | G4 ties the lone beat to `kept9.rs` under a map fixed before the run; the pair's numbers are called the box model's, never the engine's (section 2) |
| M-REGIME | every number carries its regime | quoting J1 without box, angle, word | every number carries `L = 3`, `θ = κ = π/60`, `λ = 1`, `n = (1,1,1)/sqrt 3`, one word, labelled, the input |
| M-VOLUME-SCALE | a box choice can decide a result | reading `L = 3` as if it were the continuum; weight-2 hops are `∓1` shifts there, and CROSS is the whole line | one box, named, no extrapolation; the weight-2 shift and CROSS's reduction on `L = 3` are stated |
| M-NONBIJECTIVE-STEP | each step must be checked unitary | a non-unitary meeting or alternative | CROSS is defined diagonal in the post-hop sites (unitary by construction, `meetCross`); the instrument checks `U U^† = 1` by residues for the 20 operators G8 names on the full pair space, count printed; a failure is G8 red, so NOT-READ for every rule (one answer owns it) |
| M-BARE-CHARGE | a charged object read bare | reading the charge dependence from one word | the word charge is not read (one word); the pair generator's charge-axis form is stated by algebra (section 4); mixed charges and the full contact are A9b-2's |
| M-CONTROL-CANNOT-FAIL | each control names its failing outcome | a control that holds by construction in the instrument, or a joint measure with no control | section 5: each control fails on a nonzero residue or a double at or above its bar, and each control's path has a plant that must make it fail (G6: P-SWAP for the J1 path, P-RR for C-COMMUTE's J2 path, P-DROP for C-INERT, P-WHEN for C-WHEN); C-PRODUCT-ENCOUNTER is named a calibration; C-COMMUTE is J2's control; C-WHEN shows the D path can return Z2 |
| M-PLANT-OBS, M-PLANT-SECTOR | a plant must be nonzero where its gate reads | a pair plant acting off-site, where it reads zero | each plant names what it is nonzero in (section 7); P-CROSS acts at line configurations G7 reads; P-SWAP at shared sites; P-RR at input 0; P-DROP at row `lone,100,0,IKF` (it is zero where `k_0 = 0`); P-WHEN at every input; P-SI at two named rows |
| M-IDLE-CALIBRATED-TIMEOUT | no plant convicted by a timeout | — | every plant is convicted by a residue, a fixed offset or a Lean check |
| M-LEGS-SHARE-A-FOOT | two legs sharing a foot are one leg | the second instrument built from this stake or the Lean file | section 8: sheet only, separate session outside the repository; what they share is named |
| M-VACUOUS-SUCCESS | a gate that compares nothing passes | — | G8: every count named and asserted |
| M-RETRODICTION-AS-PREDICTION | a forecast from seen values is not a prediction | LONE-BEAT's expectation from HAND-9's gates | section 10 lists what was seen per rule; LONE-BEAT's comparisons are sealed after |
| M-SCREEN-SCOPE-UNSTATED | a search is scoped | citing `credits.2026_12.none_integrable_occ3` as an absence in the world | cited as a search on or before 2026-12-18 only, and not stood on |
| M-STALE-STANDING-VIEW | a tool's standing view can be stale | taking the picture's "A9a not started" | A9a cited from its results file at 7ae40dc3 and `LocalState.lean` at 9ed2ee1b |
| M-ABSENCE-CLAIMED-OF-A-STRUCTURE | an absence that is a choice is said as a choice | saying "MEET-READ has no exchange term" as a finding | section 4 says it is the rule's structure, from `A^2 = 1` |
| M-FOREIGN-DOMAIN-CORROBORATION, M-VALIDATED-NOT-WIRED | a different operator does not corroborate | crediting RCA_N_WALKER (no reader, pair-sum assumed) or HAND-9's single-walker tier for the pair | neither is stood on for PAIR-JOINT or MEET-WHEN |
| M-EXTRAPOLATED-HOLE | no transfer beyond the read region | carrying the box's sizes to density or to larger boxes | no density is read; the finite-density state is A9b-2's, written, not run |
| M-VERDICT-DROPS-A-STAKE | every rule's whole answer is reported | a headline on PAIR-JOINT only | the results report every rule's answer with evidence paths; an independent reader writes the headline |
| M-BAR-FROM-THE-READ | bars are derived before the read | a bar set after seeing a size | section 6 derives every bar before any run; existence statements carry their size (exact for the lone leg and at the pair witnesses, a derived interval elsewhere) |
| M-HOMOG | a local claim and a global one kept apart | — | the meeting is local to one site after one hop (`meet_offsite`); no spatially averaged claim is made |
| M-PARITY-PROTECT | a parity can make a read vanish by symmetry | inputs whose symmetry makes J2 vanish (momenta along x only, spins along z only) | input 16 is generic: all three components of both momenta nonzero, spins `+x` and `+y`; WHEN-INVISIBLE and JOINT-NONE are run again (section 9) |
| M-FIRST-VIOLATION-ONLY | every instance is read, not the first | stopping at the first input with J1 NONZERO | every input's J1 and J2 are printed, every class of every rule |

Judged not to apply: M-GAUGE-LAUNDER (no gauge link); M-LOOP-BLIND (no loop observable); M-DEVICE-CLASS (no GPU);
M-PROVENANCE-OVERREACH (no launch header claims beyond the files' digests); M-COND-PROBE (no conditioning on an
endogenous quantity); M-TRUNCATION-AS-ERRORBAR (no truncation: the box is enumerated whole); M-EMPTY-SECTOR (the
inputs are named, nonzero states).

witness: `CIRISHolon.EncounterDraft.product_keeps_product`, `CIRISHolon.EncounterDraft.meet_offsite`,
witness: `CIRISHolon.LocalStateDraft.walker_walk_is_lone`, `CIRISHolon.ReadStack.kept_three_thirds`,
witness: `CIRISHolon.ReadStack.fresh_three_thirds`, `CIRISHolon.Paid0.kept_hop_whole`, `CIRISHolon.Paid0.fresh_not_whole`,
witness: `CIRISHolon.ContactDensity.collective_contact`, `CIRISHolon.ContactDensity.contact_phase`,
witness: `CIRISHolon.ContactDensity.triple_invisible`, `CIRISHolon.Meeting.meet_whole`, `CIRISHolon.Meeting.meet_back`,
witness: `CIRISHolon.Antiparticle.dilatedRead_eq_kraus`, `CIRISHolon.OrderBlind.subs`,
witness: `CIRISHolon.RelationalEndToEnd.frame_boundary_schedule_one_class`, `CIRISHolon.RelationalEndToEnd.rank_one_no_CP`.

## 12. A9b-2, the second stake (named here, staked after A9b-1's read)

(iii) What MEET-READ gives at occupancy three. Its words at three are open between two readings that agree exactly
at two: C-PAIR, every pair at a site read by the other, `exp(-i κ Σ_{i<j} A_i A_j)` (all terms commute, so it is
pair-additive and its connected three-body term is zero by structure); C-SET, each occupant read by the rest as one
reader, `exp(-i κ A_1 A_2 A_3)` at three (a pure three-body term, invisible to every pair test, the shape
`triple_invisible` leaves open). QC asks the research lead whether the rule's words choose. A9b-2 enumerates both on
`Z_3^3` exactly (three walkers, three readers; the zero-total-momentum sector, 46,656 amplitudes), reads the size of
their difference on the beat, the triple's three-reader joint against its pair marginals with pair-equality checked
exactly first (the closure4.s0 lesson), simultaneous triple meeting against the same meetings one pair at a time, and
the word charge at mixed charges. It defines the occupancy-graded space (zero, one, two, three walkers) and derives
the lone restriction on it (the rule restricted to occupancy one is `loneBeat`), reads the record's full pair
contact at `n = 2` (`eightContact` with its exchange term, at the word charge `q`) as an alternative, and writes the
finite-density state (a sum over occupancies on the box, the beat on it) and its evolution without running it at
density.

## 13. Taken as generated, for the strengthening pass

- `HAND9_STAKE.md:36-44` (the read: equal shares `π/60` a hop, colour's axis, kept, traced at the beat's end): exists
  where named, taken as generated, not re-checked.
- `scratchpad/read-class/REPORT.md` (the engine's read is HAND-9's forced reader; no per-site reader; no pair tier):
  an agent's identification, three citations verified by the session lead; taken as generated, not re-checked; not a
  Study record. Stood on only for section 2's edges; QA asks the lead.
- `Meeting.lean`'s header and FRAME.md's "a read is a meeting": taken as generated, not re-checked.
- `LocalState.lean` at 9ed2ee1b (`walker_walk_is_lone`, the JOINT statements) and `A9A_LOCAL_STATE_RESULTS.md` at
  7ae40dc3: built here 2026-12-19, not on origin/main, unreviewed; taken as generated, not re-checked.
- `ContactDensity` (`collective_contact`, `contact_phase`, `triple_invisible`), `Paid0`, `ReadStack`, `OrderBlind.subs`,
  `Antiparticle.dilatedRead_eq_kraus`: build, on main; content taken as generated, not re-checked.
- `engine/crates/holon-unify/src/kept9.rs:21-78` and `lorentz3.rs` (`beat_list`'s matrix order): read for G4's map,
  not run before G4.
- `sector_closed_of_relabel` (LocalState): taken as generated, not re-checked.

## 14. Not claimed

- That the box model is the engine, or that any number here is a kernel tier's.
- Anything at occupancy one on a graded space (the lone restriction), at occupancy three, any three-body term, any
  statistics sector, any word charge or mixed charges, the record's full pair contact with its exchange term, any
  density, any CP read, anything about `steelman.l83.finite_density_owed` beyond naming A9b-2's written state.
- That MEET-READ is the walk's encounter: it is the rule this stake reads, chosen from the record's "a read is a
  meeting"; QB asks the lead.
- That the pair generator "with its charge dependence" is derived: A9b-1 has the charge-axis term at one word only.
- That the readers' joint record at two walkers settles M-JOINT-NOT-MEASURED for three readers: not measured here.
- Anything about the time of meeting from MEET-WHEN: it reads whether the output differs from each alternative.
- That J1 NONZERO is a finding about the walk: it is expected from the rule's form.
- That WHEN-SEEN-ALL is a finding about the walk: four different unitaries on generic starts give different outputs
  by form; what would carry information is a D_X that is Z2.
- A size proved in Lean: every size is the instrument's (exact in `Q(ζ_120)` or a derived interval).
- An exact zero from residues: a Z2 quantity is "zero at two primes and below its eps".
- That F at the `k = 0` starts is read: it is the spine's case, printed apart.
- Any box but `L = 3`; any angle but `π/60`; any start outside the 54 and the seventeen.
- Not stood on: `found.a9a.local_state_2.read.reader_w`, `.reader_s`, `.joint`, `.occ3`, `.content`, standing changed
  (their results-file digest is of 7ae40dc3; the file changed at 71fc7dde). The stake cites the file at 7ae40dc3 and
  the Lean file at 9ed2ee1b instead.
- Not stood on: `conformance.unify.rca_n_walker.s1_3`'s 3.35e-16 (not found in a kept file); `rca_contact_tier.s0`
  (no plan sealed before); `kept_read1` and `water_observatory` records (lessons only, amendments not frozen before
  their reports); `credits.2026_12.none_integrable_occ3` (a scoped search, background only); A9a's amendment 3.

## 15. The mend (step 4), hole by hole

Readers R1, R2, R3 (2026-12-19) of draft 1. Their reviews, verbatim from the planning workflow's journal:
`study/forward/found.a9b.encounter/reviews/R1.md` (attack:holes), `R2.md` (attack:relational), `R3.md`
(attack:bars); R1-R3 is the order the mend received them in. "Fixed" names where the text changed in draft 2;
"kept" says why with evidence. Numbers in this table are draft 2's (eps_G4 and the G3 form changed in draft 3,
section 16).

| hole | readers | what was done |
|---|---|---|
| G3 plants convicted only by the owed statements; JOINT-NONE and other branches unreachable | R1, R2, R3 | fixed: G3's plants are three false statements whose negations are proved in the draft now (`plant_L1_false`, `plant_L2_false`, `plant_L3_false`) and depend on no rule (section 7); owed outcomes never gate (section 3) |
| "not decided" leaves a `sorry`; G1/G2 red; P-G1 a count check | R1, R2, R3 | fixed: a statement not decided is left out of `Encounter.lean`, refuted ones go in as negations; G1 requires 0 `sorry`, G2 runs over the theorems present with the count asserted; P-G1, P-G2 are a planted `sorry` the gates must convict |
| existence statements over all states, not the staked starts; no size; "restriction of the states" as added hypothesis | R1, R2, R3 | fixed: the four existences are over the staked starts (`loneStart` with `k ≠ 0`, `pairInputs`); a Lean witness is in the instrument's set; sizes exact (lone, pair witnesses) or a derived interval (section 3, 6); no added hypothesis admitted for existences; a Lean/certificate disagreement reads INSTRUMENT-COULD-NOT-ANSWER |
| LONE-BEAT's F at `k = 0` is the spine's law (M-SPINE-UNREAD) | R1, R3 | fixed: F and K over the 52 starts with `k ≠ 0`; `k = 0` printed apart; `box_kept_ne_fresh`, `box_kept_ne_frame` restated with `k ≠ 0` |
| C-PRODUCT-ENCOUNTER's angles outside `Q(ζ_120)`; tautology | R1, R2, R3 | fixed: replaced by `exp(-i κ A_i)` on the support of the other walker's free wave, entries in the field; named a tautology control; P-SWAP is the J1 path's evidence (section 5) |
| G7's count 2,862 wrong; pre-hop configurations undefined for x, y hops | R1, R3 | fixed: post-hop configurations with `p.1.1.1 ≠ p.2.1.1`, 2,808 × 4 = 11,232 a hop, fifteen hops, 168,480 |
| MEET-CROSS undefined, not unitary, equals the line on `L = 3` | R1, R3 | fixed: `meetCross` in the Lean draft, diagonal in post-hop sites, unitary; its reduction to "anywhere on the hop's line" on `L = 3` stated; the same definition in the sheet; in the unitarity check |
| MEET-WHEN's "same total turn" false; means claim timing; no CONTROL-BROKEN | R1, R3 | fixed: clause removed, means are "the output differs from X", no timing claim (section 14); CONTROL-BROKEN added |
| G5 formats lack D_X, D_PE; lone rows undefined; quantities undefined in the sheet | R1, R2, R3 | fixed: `when` rows, four lone differences, definitions and encodings in the sheet; counts 216 + 306 + 85 = 607 |
| P-SI voidable by MEET-WHEN's answer | R1, R2, R3 | fixed: fixed offsets of `20 eps` on two named rows whose true values are 0 by control |
| G4's quaternion map and branch unfixed; sign amendment path | R1, R3 | fixed: derived from `kept9.rs` and `lorentz3.rs` (list entry 0 is the last hop in time; `q ↦ q0 − i q·σ`, a homomorphism; `p = 2k`; `σ_x = ± ↔ sg = ∓1`); 216 components named; amendment path removed. R1's proposed anti-homomorphism (`+i σ`) is not taken: it holds only if the list were in time order, and `list_from(0) = beat_list()` is in matrix order |
| float bars omit complex rounding, entry rounding, summation, `‖X‖ ≤ 2`, partial traces | R1, R3 | fixed: rederived (section 6) with `‖|M|‖_2 ≤ 3`, complex multiply-add, entry rounding, pairwise sums, marginals from `Ψ`, `‖X‖_F ≤ 2`: eps_L = 2.2204e-12, eps_P = 9.992e-12, eps_G4 = 1.6653e-13. Bars are wider than draft 1's; no value was seen |
| section 6 contradicts itself on a nonzero residue with a small double; G5's "above 2 eps" class | R2, R3 | fixed: one rule, residues decide the class; INSTRUMENT-COULD-NOT-ANSWER only for a double above its eps with both residues 0; G5's classes are the primary's |
| zero branches read from residues alone | R1, R3 | fixed: every zero branch is Z2, "zero at two primes and below eps"; an exact zero only with a Lean proof (block line `zero`, section 14) |
| no precedence among answers | R1 | fixed: block line `precedence` |
| J1 > 0 follows from the rule's form | R1 | fixed: stated in PAIR-JOINT's quantity and section 14; J2 and the sizes carry the information |
| inputs share one symmetry (M-PARITY-PROTECT) | R1 | fixed: input 16, generic |
| citation line, uncommitted file, `IsUnit` shadowing | R1, R2, R3 | fixed: cited at 9ed2ee1b line 2843 (2845 in the uncommitted copy); `IsUnitVec` |
| lone-walker restriction claimed settled but PR has no one-walker sector | R2, R3 | fixed: removed from SETTLED; moved to A9b-2 on the occupancy-graded space (section 12, 14) |
| no control separating J2 from J1 | R2 | fixed: C-COMMUTE, `hopBlind`, owed `blind_readers_apart`; section 4 states J2 needs the hop not to commute with `A` |
| M-JOINT-NOT-MEASURED row overstated | R2 | fixed: the row says what is read; J1_X, J2_X printed and compared, read by no answer |
| simultaneous meeting tested only as which hop | R2 | fixed: SEQ added to MEET-WHEN (`pairStepSeq`) |
| MEET-READ drops the record's exchange term; CONTACT not read | R2 | kept, with the omission stated: section 4 and section 14 say the full contact is not read in A9b-1 and is A9b-2's with `q` |
| run 2's "second Node major" not on this machine | R3 | fixed: only v26.3.0 is installed (`/opt/homebrew/opt/node@25/bin/node --version` prints v26.3.0); run 2 varies order and summation order |
| root `g` not fixed | R3 | fixed: `g = h^((p−1)/120)`, `h` least primitive root, printed; four-term reduction stated |
| section 10 omits READER-W; JOINT overstated; amendment 3 | R3 | fixed: READER-W added; JOINT's characterization limited to class `spin` (results line 21); amendment 3 named not stood on |
| no route to the owed proofs | R1 (missing) | fixed: routes named in section 3; "not decided" gates nothing |

## 16. Mend 2 (draft 3), item by item

The reader of draft 2 (`scratchpad/a9b-mend-read/READ.md`, not a Study record; verdict MEND AGAIN). Each item was
checked against this stake, `EncounterDraft.lean`, `kept9.rs` and `lorentz3.rs` before any change. "Fixed" says
where; "stands" says why.

| item | the reader's point | checked | what was done |
|---|---|---|---|
| M1 | six proved theorems, not five (`theHops_length`) | right: `EncounterDraft.lean:66` | fixed: section 3 lists six; G1 counts 6 plus the number decided and names them; G2's count the same; G2 admits `theHops_length`'s `propext` alone |
| M2 | G3's "#guard_msgs in which the false form fails to elaborate" is wrong and absent | right: a false Prop elaborates; no `#guard_msgs` was in the file | fixed: G3 convicts each false form by its proved negation, and each planted fault (`readP`, `hopP`, `meetP`) by a `#guard_msgs` block that runs the negation's script on the faulted operator and names its error; blocks added (draft section 4c), pass; with P-L1's fault removed the block errors (section 3) |
| M3 | G5's class clause not on a derived edge | right: primary `2.1 eps`, truth `1.1 eps`, second `0.1 eps` breaks it | fixed: primary above `3 eps` ⇒ second above `eps`; primary Z2 ⇒ second below `3 eps`; derived from the `2 eps` value clause (section 6, G5) |
| M4 | eps_G4 omits the referee's argument rounding | right: `kept9.rs:57-58` takes `sin`, `cos` of `x = α p_a` up to `8π/3`, unreduced; slack was `58 u` | fixed: the example's `p_a = k_a · (4.0 * PI / 3.0)` fixed; `|Δx| ≤ 16.8 u`; referee rederived at `650 u`, total `1852 u`, `eps_G4 = 2000 u = 2.2204e-13`. The instrument side reduces exactly (N4); the referee cannot be reduced (period `4π` in `p_a` exceeds every `p_a`) |
| M5 | "two instruments each within eps" derived for the primary only | right | fixed: section 6 states the bars for any instrument keeping N1-N4 (pairwise sums, one sparse map per operator, marginals from `Ψ`, no trig of a large argument); the sheet imposes N1-N4 literally. Rederiving also added the start's `ζ_3` and spinor roundings (`8 u`), the forming of `R` and `ρ`, the subtraction and each term's square: eps_L and eps_P stand (`19,468 u ≤ 20000 u`, `86,792 u ≤ 90000 u`) |
| M6 | nothing shows the D path can read Z2 | right | fixed: C-WHEN (section 5) at `κ = 0`, five D_X on 17 inputs, Z2 by algebra; END written as `exp(-i 15κ A ⊗ A)`; plant P-WHEN (END at the literal `π/4` at `κ = 0`, D above `0.04` on every input by paper bound), not the reader's offset plant, so that the plant is an error in the D path itself |
| M7 | sheet lacks the literal hops and inputs, and the lone beat's order | right | fixed: section 8 lists the fifteen (axis, weight) pairs and the seventeen inputs literally, and KEPT, FRESH, FRAME step by step; no value, rule, bar or expectation added |
| M8 | no plants for C-INERT and C-COMMUTE | right | fixed: P-DROP (C-INERT; hop 8 dropped from the fresh path at `θ = 0`, `3/2` at row `lone,100,0,IKF`; the reader's "nonzero at `k ≠ 0`" holds only where `k_0 ≠ 0`, so the row is named) and P-RR (C-COMMUTE; the readers turned by `exp(-i (π/4) σ_x ⊗ σ_x)` before hop 1, J2 at least `1/36` at input 0). The reader's P-RR at `κ = π/60` at shared sites is not taken: with mixed sectors and a small turn its J2 has no bound on paper, and a plant must name where it is nonzero |
| M9 | constants must be their polynomials in `g` | right | fixed: section 6 lists `i`, `ζ_3`, `sqrt 3`, `sqrt 2`, their inverses, `1/sqrt 27`, and `cos`, `sin` at `jπ/60` as polynomials in `ζ_120` |
| M10 | J2 NONZERO with J1 Z2 fires JOINT-WRITTEN | right | fixed: it fires INSTRUMENT-COULD-NOT-ANSWER (block, PAIR-JOINT answers; section 6, classes per input) |
| S1 | class of a max not stated | right | fixed: block line `zero` and section 6 |
| S2 | = M10 | | fixed with M10 |
| S3 | G8's unitarity failure has two answers | right: draft 2 lines 343 and 435 | fixed: G8 red, so NOT-READ; NOT-READ defined once (block line `precedence`) as any gate red; the M-NONBIJECTIVE-STEP row says the same |
| S4 | `k` and `p = 2k` notation | right | fixed: G4 writes `k` integer, momentum `(2π/3) k`, `w = 2α`, `p = 2 (2π/3) k`, `φ_a = 2π k_a w/3` |
| S5 | = M9 | | fixed with M9 |
| S6 | = M7 (lone order) | | fixed with M7 |
| S7 | C-PRODUCT-ENCOUNTER overstated; discharge should rest on the theorem and P-SWAP | right | fixed: section 5 names it a calibration of the J1 path, the lone beat with an extra turn on plane waves; the M-LONE-READ-FOR-A-JOINT row rests the discharge on `product_keeps_product` and P-SWAP |
| S8 | "crossing" mislabelled | right: crossing is an exchange of positions within a hop | fixed: block `meeting_rule` defines a crossing so and says CROSS's set (the hop's line) holds every crossing and pairs that did not cross; CROSS's gloss says the name is a label; identifiers `meetCross`, CROSS kept |
| S9 | WHEN-SEEN-ALL expected by form | right | fixed: one line in section 14 |
| S10 | D_X sizes are intervals | right | fixed: MEET-WHEN's quantity and section 6, sizes |
| l.225 | C-INERT's frame leg is in no Lean statement | right | fixed: section 3 and section 5 say so, with the algebra |
| l.350 | "no rule of this stake" while the sheet gives the meeting | right | fixed: section 8 says it gives the model, the meeting included, and no answer rule, bar or expectation |
| reviews | the three reviews were not on disk | right | fixed: `study/forward/found.a9b.encounter/reviews/R1.md`, `R2.md`, `R3.md`, verbatim; cited in section 15 |

Also changed, beyond the list: the G4 citation `kept9.rs:47-69` corrected to `kept9.rs:49-72` (the product) and
`76-78` (`w`); the cost line counts the five `κ = 0` maps of C-WHEN; "above its eps" made "at or above" wherever a
class or a control fails, so the edge belongs to one side.

Draft 4. The reader of draft 3 (the same file, heading "Draft 3") found every item above closed and one new defect.

| item | the reader's point | checked | what was done |
|---|---|---|---|
| N1 | CONTROL-BROKEN can never fire: `precedence` sends any red gate to NOT-READ, and G6's condition was that the controls hold, so a failed control was G6 red, hence NOT-READ (the S3 fault, mended at G8 but alive at G6) | right: block line `precedence` and draft 3's G6 | fixed as the reader proposed: G6 keeps its count (261) and its four plants and is red only when the count is wrong or a plant is not convicted; whether each control holds is read by the rules as CONTROL-BROKEN; `precedence` says so. The optional note (section 3's `propext` alone for `theHops_length`) is left: G2 admits any subset of the three axioms |
