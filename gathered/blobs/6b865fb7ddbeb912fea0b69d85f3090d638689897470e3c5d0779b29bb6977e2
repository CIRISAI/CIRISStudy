# A9a: the local state of a cell, the state of the set of occupants with its reader (LOCAL-STATE-2). FROZEN 2026-12-19 under the research lead's standing approval (the text is draft 2, mend 4)

DRAFT 2, MEND 4. Not frozen. No run has been made. Written 2026-12-19 by the forward study of GANTT task A9a
(`GANTT.md:126`). Draft 2 (b07610b1, Lean at 77a0d760) was attacked at step 4 by three readers who had not seen the
plan; all three said "fix first". Mend 1 (3599a31c) mended or answered every hole (section 15). A fourth, independent
reader read mend 1 and said "fix first" again, with six holes; mend 2 (52d52064) answered them (section 16). A fifth,
independent reader typechecked mend 2 and said "fix first", with seven holes; mend 3 (17e627a8) answered them
(section 17). A sixth reader read mend 3 and said "fix first", with three blocking holes and points to carry; this
text is mend 4, and section 18 maps each to its mend. No one has reviewed mend 4. It replaces draft 1 (`conformance/unify/A9A_LOCAL_STATE_STAKE.md` at
658e11b1), which all three readers refused because it repeated the relational misfits in its own types. Draft 1 stays
on file unchanged, as the history.

The intended definitions and statements are in `lean/CIRISHolon/LocalStateDraft.lean`. The root `lean/CIRISHolon.lean`
does not import that file. The mended file was elaborated on this machine with `lake env lean
CIRISHolon/LocalStateDraft.lean`, run from `lean/` (Lean 4.14.0, Mathlib at the revision `lakefile.toml` pins):
exit 0, 0 errors, and 31 warnings that a declaration uses `sorry` (mend 3, 2026-12-19, 209 s and 156 s wall over two runs
under the machine's load; mend 4 changed three docstrings only and was elaborated again, section 18). Each of the 31 is a statement this stake stakes, to be proved or refuted after the freeze (section 3,
OWED). A `sorry` is allowed in that draft file and nowhere else.

The house rule is "do not run `lake build`" (`CLAUDE.md`, "Building and running"). So the file was checked with
`lake env lean`. Because the root does not import the file, neither CI's Lean job nor `Audit/AxiomAudit.lean` sees
it. The axioms are printed instead by `conformance/unify/a9a_local_state/print_axioms.sh`, which copies the file to a
temporary file, appends `#print axioms` for each of its 87 theorems and lemmas, and elaborates the copy. Result on
mend 3: 53 declarations use only `propext`, `Classical.choice` and `Quot.sound` (or a subset); 34 print `sorryAx`: the
31 owed statements, `sector_closed_of_relabel` (proved from the owed `sectorProj_idem`), and
`walker_joint_siteOnly_false`, `site_joint_siteOnly_false` (proved from the owed `joint_siteOnly_blind`).

## WHY THIS WORK, top down

Study's Meta-Goal (numbered one there), "Promote sustainable adaptive coherence enabling diverse sentient beings to pursue flourishing". Under it is
CIRISHolon's mission: "when two walkers meet and separate, how much of their shared history do we need to predict what
happens next?" Under that is Study's study holon-unify: "Does one rule of the walk give the particles' masses and the
strengths of the forces?" Under that is the milestone M2, the interacting theory, on the route to M4. A9a heads the
critical chain there: A9a, then A9b, A10, A14, A11. A9b, A10, B7a and B17a wait on it directly, and 32 tasks wait on
it in all.

This task fixes the space on which "two walkers meet" is written, with the reader that keeps their shared history
inside it, and asks, on one retained view, whether that reader is needed: whether the set's description without its
reader closes frame to frame when the reader is kept. A9b's encounter then has a state to act on, and the stake says
which part of the history that state must carry.

## The stake block

```
task: A9a
experiment: found.a9a.local_state_2
campaign: none yet (GANTT A9a; first of the chain A9a, A9b, A10, A14, A11)
status: FROZEN 2026-12-19 under the research lead's standing approval of that date ("You have the approval to autonomously freeze and run the program from here"); the text is draft 2, mend 4; not reviewed by a person
frozen_at: the commit that carries this line (the freeze commit, committed alone)
supersedes: draft 1, conformance/unify/A9A_LOCAL_STATE_STAKE.md at 658e11b1 (refused: found.a9a.local_state.choice.redraft)
structural.SIGN: not a rule. sector_closed_of_relabel (proved from the owed sectorProj_idem): every operator that commutes with every relabelling closes BOTH sectors; R1..R3 are such commutations, so they select no sign by a theorem. active_exchange_eq_swap (proved): the record's permutation travel imprints no exchange phase. Read as owed theorems, PROVED / REFUTED / NOT DECIDED.
read_operator_classes: the walk statements are staked at named classes of the read operator A on the walk's cell (section 2): spin (the spin sign, diagonal, commutes with the travel; the paper forecast's A), walkOn (the record's A = P_on s_n, s_n the spin along the colour axis, P_on on one fine site of the cell; ReaderWalks, ONE_READ1_STAKE.md:124, floor 4), walkAll (A = s_n at every site, A^2 = 1; ONE_READ1_STAKE.md:92, ReadStack's read every frame). Every walk instance carries its class, and READER-W, READER-S and JOINT are answered once per class. Which class is the walk's is not fixed by the record (section 6, Q3): the research lead's ruling selects the class whose answers count. A site-degenerate read (a function of the site only) is not a class: the fifth reader's counterexample holds there (computed exactly, degenerate_joint.mjs; SEEN), it is kept as owed theorems (siteOnly_kept_fixes_R, joint_siteOnly_blind) and used as controls. The still-regime statements keep "every diagonal +-1 a with both values": with no travel no such a gives every mode one record.
rule.READER-W.quantity: per walker, on ONE retained view R (the set's modes, the reader traced): whether the kept reader leaves R different from the fresh reader's channel on some sector state. Still regime (no travel; any diagonal +-1 a with both values; N = 1, 2, 3; in the minus sector N + 1 <= card M): walker_kept_not_divisible. Walk regime (the walk's cell, walkTravel between the reads; N = 1, 2, 3; per class): walker_kept_not_divisible_walk. Per walker the set's kept beat is the lone walker's carried to each occupant (walker_walk_is_lone, owed and structural), so every instance at N = 2, 3 is the lone walker's result repeated and READER-W says nothing about the set. Controls: walker_noread_divisible (theta = 0), walker_walk_is_lone. Read per instance (N, sign, class). NOT-READ PER CLASS (mend 4): READER-W is NOT-READ at a class if any of its instances at that class lacks a plant that has convicted (section 7, "Which plant covers which instance"); it is read at the other classes. At mend 4 no plant covers walker_kept_not_divisible_walk at walkOn or walkAll.
rule.READER-W.answers: NOT-READ | CONTROL-BROKEN | NOT-DECIDED | KEPT-NEEDED-PER-WALKER (lone, repeated) | KEPT-PARTIAL-PER-WALKER (lone, repeated) | KEPT-NOT-NEEDED-PER-WALKER (lone, repeated); one answer per class; every answer is on one A for every occupant (Q3)
rule.READER-W.expected: class spin: KEPT-NEEDED-PER-WALKER (lone, repeated), forecast from the paper arithmetic at N = 1 (kept: cos(pi/2) = 0; fresh: (sqrt 3/2)^3 = 3 sqrt 3/8, ReadStack's kept_three_thirds and fresh_three_thirds on R), the spin sign commuting with the travel so the walk instances are the still ones moved; classes walkOn, walkAll: not forecast
rule.READER-W.chance: missing: the research lead rules no chances on this lane
rule.READER-S.quantity: per site, on the same R. Still regime, one fine site (all occupants share one reader; any diagonal +-1 a with both values; N = 1, 2, 3; in the minus sector N + 1 <= card M): site_kept_not_divisible. Walk regime (three site readers that occupants meet at and leave; N = 1, 2, 3; per class): site_kept_not_divisible_walk, whose N = 1 instance is the CONTROL at the same A (a lone walker). The sharing (N = 2, 3, per class; mend 4: called "the meeting" before; it tests SHARED readers, not that occupants are at one site at once): site_walk_not_lone, the set's kept per-site beat against the lone walker's carried to each occupant with private readers: what N = 2, 3 show that N = 1 does not. Controls: site_noread_divisible (theta = 0), siteOnly_kept_fixes_R (the site-degenerate read, reader active). Read per instance (N, sign, class). NOT-READ PER CLASS (mend 4): READER-S is NOT-READ at a class if any of its instances at that class lacks a plant that has convicted (section 7); it is read at the other classes. At mend 4 no plant covers site_walk_not_lone at any class.
rule.READER-S.answers: NOT-READ | CONTROL-BROKEN | NOT-DECIDED | KEPT-NEEDED-SET | SET-SEEN-DIVISIBLE | KEPT-NEEDED-LONE-ONLY | KEPT-NOT-NEEDED | KEPT-PARTIAL; one answer per class; every answer is on one A for every occupant (Q3)
rule.READER-S.expected: not forecast for any class. Worked on paper for the class spin at N = 1 only: two branches of one spin at different sites leave each site reader once rotated, kept coherence factor 1 against the fresh cos(pi/12)^6, so the lone walker already separates kept from fresh, which is why the set is read by site_walk_not_lone and not by site_kept_not_divisible_walk
rule.READER-S.chance: missing: the research lead rules no chances on this lane
rule.CONTENT.quantity: what the kept reader holds on states of the SET (sector states), per placement, still regime: walker_sector_record (per walker: R's coherence between two sector states is erased exactly when their eigenvalue multisets differ) and site_sector_record (per site, one fine site, any theta: the factor cos(3 theta (sum a.f - sum a.g))); each read per instance (N, sign)
rule.CONTENT.answers: NOT-READ | CONTROL-BROKEN | NOT-DECIDED | CONTENT-DIFFERS | CONTENT-PARTIAL | CONTENT-REFUTED
rule.CONTENT.expected: CONTENT-DIFFERS (the witness pair (+,+) against (-,-) at N = 2: erased per walker, kept with sign -1 per site at pi/12); forecast on paper
rule.CONTENT.chance: missing: the research lead rules no chances on this lane
rule.JOINT.quantity: on the walk's cell with the walk's travel, N = 3, for each placement and each class: are there two states of the set of three occupants in one sector (positive, trace 1) whose pair marginals (pairMargR: one occupant traced out of the set's own state) are equal for every pair, while the triple's kept reader record (readersW per walker, readersS per site) differs? walker_joint_triple_sees, site_joint_triple_sees (JointSeesW, JointSeesS at classA c); controls joint_noread_blind (theta = 0: no record tells two states apart) and joint_siteOnly_blind (the site-degenerate read at pi/12: no record tells two states apart; SEEN to hold, degenerate_joint.mjs); read per (sign, class). NOT-READ PER CLASS (mend 4): JOINT is NOT-READ at a class if any of its four instances at that class lacks a plant that has convicted (section 7); it is read at the other classes. At mend 4 no plant covers site_joint_triple_sees at any class, nor walker_joint_triple_sees at walkOn or walkAll.
rule.JOINT.answers: NOT-READ | CONTROL-BROKEN | NOT-DECIDED | JOINT-TRIPLE-SEES-BOTH | JOINT-TRIPLE-SEES-WALKER-ONLY | JOINT-TRIPLE-SEES-SITE-ONLY | JOINT-PARTIAL | JOINT-PAIRS-SUFFICE; one answer per class
rule.JOINT.expected: no single answer is forecast. Class spin, per walker, a CONTROL-LIKE reading and not a result about the set (mend 4): TRIPLE-SEES forecast on paper (the even- and odd-parity mixtures of symmetrized spin patterns have equal pair marginals; the kept readers at pi/12 end at orthogonal records and record the pattern; walker_spin_record_patterns says that record reads only rho's diagonal, a classical statistic of the patterns that uses neither the travel nor any coherence). Per site, and for the classes walkOn, walkAll in either placement: no forecast
rule.JOINT.chance: missing: the research lead rules no chances on this lane
rule.OCC3.quantity: the joint table of section 5 at N = 3, one word, at the fine cell and at the walk's cell, for each index rule and each reader, read once under Q1 reading (a) and once under reading (b)
rule.OCC3.answers: NOT-READ | NOT-DECIDED | OCC3-VOID | OCC3-LIVE | OCC3-SPLIT-BOTH | OCC3-SPLIT-BY-READER-ONLY | OCC3-SPLIT-BY-CELL-ONLY | OCC3-SPLIT-BY-RULE-ONLY
rule.OCC3.seen: under (a) OCC3-SPLIT-BOTH; under (b) OCC3-SPLIT-BY-CELL-ONLY. A count already SEEN, not a prediction: the entries are proved in the draft (table_fine, table_walk, table_readingB) and the answer is read off them
rule.OCC3.chance: missing: a count already seen carries no chance
structural.MODES: not a rule. The copy is the site modulo 3 (ForcedThree.classPlace) and is not a field; the word is a field of Mode. Whether an encounter changes a word is A10's.
questions_for_the_research_lead: Q1 the reading of U1; Q2 the quantifier U1 and U2 share; Q3 whether the walk's read uses one A for every occupant, and if so which class (spin, walkOn, walkAll) is the walk's on this cell (section 6). Not decided here. Q3 = no makes READER-W, READER-S, CONTENT and JOINT unreadable: they return to the research lead.
runs: 3
varied: run 1 lake env lean on the frozen LocalState.lean here (G1-local, gates the read); run 2 CI's Lean job on the pushed commit with full=true (G1-CI, confirming only; needs a push, the research lead's word); run 3 the second instrument, three orders (forward, reversed, a second Node major)
rerun: (from lean/) lake env lean CIRISHolon/LocalState.lean; sh ../conformance/unify/a9a_local_state/print_axioms.sh CIRISHolon/LocalState.lean; node ../conformance/unify/a9a_local_state/sigcheck.mjs; node ../conformance/unify/a9a_local_state/enumerate.mjs; node ../conformance/unify/a9a_local_state/pilot_rank.mjs 3 12; node ../conformance/unify/a9a_local_state/degenerate_joint.mjs; node ../conformance/unify/a9a_local_state/plant_values.mjs
cost: lake env lean on mend 1 took 6.24 s to 142.8 s wall here over six runs (machine load); on mend 2, 13.4 s (one run, 2026-12-19); on mend 3, 209 s and 156 s (two runs, 2026-12-19, machine shared); degenerate_joint.mjs, 0.7 s. The enumerator's largest box is 12^3 = 1,728 labelled index points a side, now on sparse matrices (section 8): the pilot (pilot_rank.mjs, sparse, both sector projectors at side 1,728, exact idempotence, trace, and elimination over two primes) took 24 ms in all here on 2026-12-19, Node 26.3.0. A run of G5 that passes one hour is stopped, and G5 is then red.
```

## 0. What draft 1's refusal asked, and where this draft answers it

| # | the refusal asked | where it is answered | standing |
|---|---|---|---|
| 1 | a typed occupant reader that is part of the state and counted in `N`, with a per-site kept reader as a listed choice | `Carried .perWalker M = M × Bool`, `SiteReaders .perSite V = V → Bool`, `CellIdx` holds both fields. `card_carried_perWalker`: `|M| × 2` per occupant, so `2^N` reader values on the labelled index. `card_siteReaders_perSite`: `2^|V|`. Plant P-D convicts a reader of size 1 in either place. | proved in the draft |
| 2 | the reader theorem on the cell's index over a beat of 3 frames at N = 1, 2, 3, with P not the identity | One retained view R for every description. `walker_kept_not_divisible` and `site_kept_not_divisible`: the kept reader leaves R different from the fresh channel on a sector state, N = 1, 2, 3, no travel; `walker_kept_not_divisible_walk` and `site_kept_not_divisible_walk` (mend 2; mend 3: per class of read operator, N = 1, 2, 3): the same on the walk's cell with the walk's travel between the reads; `site_walk_not_lone` (mend 3): the set's per-site kept beat against the lone walker's carried, what N = 2, 3 show that N = 1 does not; `walker_walk_is_lone` (mend 3): per walker the set's beat is the lone walker's carried. Reader-free controls `walker_noread_divisible`, `site_noread_divisible` must come out the other way. `beat_sector_closed` and `siteBeat_sector_closed` are symmetry lemmas and decide nothing (section 3). | OWED, can fail |
| 3 | ONE joint table, statistics x reader x word, with the rules as its projections | `jointCount`, `table_fine`, `table_walk`, `table_readingB`, `table_pair_ports`; types behind the one-word entries: `card_cell_oneWord` (site, walker), `card_cellNone_oneWord` (none), `card_exclMode_oneWord` (Q1 reading (b)). The multi-word rows are the formula only. | proved in the draft; multi-word rows formula-only |
| 4 | a set-level requirement that can fail, or the statistics renamed to what an index decides | The statistics are renamed: `IndexRule` = labelled, multiset, exclusion, what an index decides, with no sign. The sign is shown structurally open (`sector_closed_of_relabel`), not forecast. The requirements that can fail are R2 and R3 (each with a failing labelled variant) and the reader theorem. | renamed; structural lemma proved modulo `sectorProj_idem` |
| 5 | do not use `Ripples.pauli_cap` to force fermi | It is not used. U1 is a question to the research lead (Q1). | answered |
| 6 | the pair theorem on `ContactEndToEnd`'s space; the triple at both cells | `table_walk`, `table_fine`. `table_pair_ports` is six times each N = 2 count: COUNTED, NOT TIED TO `Ports`. R4, the tie to `Ports`, stays owed. | triple proved; pair counted only |
| 7 | cite the walk's `A` where the read's exchange is used | `readOne` is the dilation for `A^3 = A`, covering `ONE_READ1_STAKE.md:92` (`A^2 = 1`) and `:124` (`A^2 = P_on`), and ReaderWalks' `A^2 = P`. Mend 3: the record's `A` written on the walk's cell as two classes, `walkOn` (`P_on s_n`) and `walkAll` (`s_n`), beside the paper forecast's `spin`; every walk statement is staked per class (section 2). One `A` for every occupant, and which class, is a question (Q3). | cited; classes defined in the draft |
| 8 | gates that can fail, a signature check that compares bodies, a second instrument | Section 7. Five `#guard_msgs` blocks pass; the conviction theorems of P-A..D, P-P, and (mend 2) P-H, P-H2, P-HS, P-JT are proved. sigcheck compares bodies; its body list is in G4. The enumerator's author gets the definitions in words (section 8). | plants in the draft; sigcheck and enumerator OWED |

## 1. The question

GANTT A9a, second draft. Fix the local state space of a cell in Lean as the state of the SET of occupants WITH its
reader. Three things are asked:

- What state space does the record force?
- What stays open?
- What does each open choice give A9b?

Two kinds of answer are kept apart on every line, as in draft 1:

- what the WALK's own requirements decide (R1 to R3, which do not mention statistics, and which by
  `sector_closed_of_relabel` cannot decide a sign);
- what a theorem on main USES as a hypothesis (U1, U2). A use is not a derivation.

## 2. The thing studied, and its edges

The thing studied is the index of the state of a cell, its amplitudes, and one retained view of it.

- **Occupants.** `N` occupants, `N` FIXED within the cell (an edge: occupants enter and leave under the travel and
  under A9b's encounter, so the cell's full local space is a sum over occupancies; that sum is handed to A9b,
  section 14). Each has a mode: a fine site `V`, a spin `σ` (2 values) and a word `ω`.
- **The copy** is not carried. It is the site modulo 3 (`ForcedThree.classPlace`, `classPlace_injective`,
  `every_site_in_a_class`). A structural choice, not a rule (draft 2's MODES had no reachable branch).
- **The reader** is IN the state, in one of two places, a listed choice:
  - **perWalker.** Each occupant carries its own kept reader bit across the beat. An exchange of two occupants
    exchanges their readers too (ReadStack's one reader for one walker, `ReadStack.kept_stack`, one for each
    occupant).
  - **perSite.** Each fine site holds one kept reader bit, shared by the occupants there. An exchange leaves it in
    place. Its operator is `siteReadOne` / `siteFrameRead` / `siteLift` / `siteBeatMat` on
    `(Fin N → M) × (V → Bool)`.
- **The fresh reader** is a new bit each frame, traced out after the frame: its own channel on R (`freshBeatW`,
  `freshBeatS`), the Kraus form of `Antiparticle.dilatedRead_eq_kraus` (taken as generated). It is not a placement in
  the state. On R it is divisible frame to frame BY DEFINITION; that is said, not tested.
- **The retained view R.** The state of the set's modes, `Matrix (Fin N → M) (Fin N → M) ℂ`, with every reader traced
  out (`traceW`, `traceS`). The SAME R for the kept reader per walker, per site, the fresh reader and the reader-free
  control.
- **The beat.** Three frames. Each frame is a travel `e_k : M ≃ M` on the modes only (lifted as `e_k × id_Bool`, so
  the travel cannot write the reader) and then the read, at `θ` a frame. In the still regime `A` is diagonal with
  eigenvalues `±1` (any such `A` with both values); on the walk's cell `A` is one of the named classes below. The
  closure lemmas and the controls hold for any travels and any `A`. Two regimes are staked:
  - **still**: no travel (`e_k = refl`). The beat is one rotation by `3θ` per eigenvalue. Reader theorems N = 1, 2, 3;
    content theorems.
  - **walk** (mend 2): the walk's cell, `WalkMode = Fin 3 × Fin 2` (three fine sites, two spins, 6 modes), and the
    walk's travel `walkTravel`, the conditional shift written as a permutation of the modes: spin 0 one site forward,
    spin 1 one site back, cyclically. `walk_meets_and_separates` (proved): every mode changes site every frame, and
    two occupants of opposite spin started at sites 0 and 2 are at one site after one frame and apart after the
    next. `walk_orbit_covers` (proved, mend 3): every mode's orbit visits each of the three sites once a beat and
    returns. Per site, occupants that meet share a site reader for a frame and then leave it. Reader theorems N = 1, 2,
    3 (`*_kept_not_divisible_walk`), the sharing N = 2, 3 (`site_walk_not_lone`) and JOINT (N = 3), each per class.
    The sharing tests SHARED readers, not simultaneous meeting (mend 4): every mode visits every site once a beat
    (`walk_orbit_covers`) and diagonal reads commute, so for a diagonal `A` when two occupants are at a site does not
    enter; no staked statement tests simultaneity.
  - **The read operator on the walk's cell, per class (mend 3).** What the record says `A` is, read from
    `ONE_READ1_STAKE.md` (section 2 and floor 4 of section 3, :92, :124), `ReaderWalks.lean`, `ReadStack.lean` and
    `KeptLeak.lean`: the record's read is `A = P_on s_n`. `s_n = n·σ` is a function of the SPIN, read along a
    direction `n`; on floor 4 colour fixes `n = ±(1,1,1)/sqrt 3` (MOVING-READ-1 G2; KeptLeak reads "along `n`"),
    real (`n_y = 0`, the T-even class `C_T`) with its azimuth free (A2). `P_on` is a function of the SITE: the
    projector on one class of sites (floor 4: the plane `x1 + x2 + x3 = c + (d/3) S(n) mod L`); ReaderWalks writes
    `A^2 = P`, ONE_READ1 :92 writes `A^2 = 1` (no `P_on`) for the flavour floors and ReadStack's read every frame.
    `A` is not a function of the word. On the walk's cell (three sites, one of each copy, one hop axis `z`) this is
    written as three classes, each a matrix in the draft (`classA`):
    - `spin`: `A = σ_z`, the spin sign. Diagonal, commutes with `walkTravel` (a read along the hop axis). The paper
      forecast's `A`. It is the `n` along `z` case, which the colour axis is not.
    - `walkOn`: `A = P_0 ⊗ s_n`, `s_n` with `n·z = 1/sqrt 3` and the rest along `x` (`nAxis`), `P_0` the projector on
      site 0 (one class of three; the three are alike under the cell's translation, which commutes with the travel).
      `A^2 = P`. A lone occupant is on the read site once a beat (`walk_orbit_covers`). `walkOn` reads only site 0,
      so per site the readers at sites 1 and 2 are never turned under it: they are inert there (mend 4). That makes
      `walkOn` a class with one live site reader, not a control: nothing in the stake expects its answer to be blind.
    - `walkAll`: `A = 1 ⊗ s_n`, the same spin axis at every site, `A^2 = 1`.
    What the record does NOT fix on this cell, said exactly: (i) whether the cell's read carries `P_on` (floor 4,
    ReaderWalks) or not (floors 1 to 3, ReadStack's frame read); (ii) with `P_on`, which class is on, and floor 4
    reads once a beat at place `j` where ReadStack reads `π/12` every frame, so an occupant meets one read of `π/12`
    a beat under `walkOn` and three under `walkAll`; (iii) how the colour axis, written on a three-axis walk, meets
    the one hop axis of this cell (`n·z = 1/sqrt 3` is the axis against one hop direction). That is Q3 sharpened
    (section 6). The rules answer once per class, and the research lead's ruling selects the class that counts.
  - **The site-degenerate read (the fifth reader's counterexample, kept).** For `a` diagonal `±1` and a function of
    the site only (for example `+1` at site 0 and `-1` at sites 1 and 2, both spins), every occupant reads every site
    once a beat, so its read sum is `Σ_v a(v)` whatever its mode, and the modes return: `K|f> = |f> ⊗ |r>` with ONE
    reader state `r`, per walker and per site, for every `N`. Then kept R is `ρ` (`siteOnly_kept_fixes_R`) and the
    readers' record is `tr ρ |r><r|`, the same for every trace-one state (`joint_siteOnly_blind`), so mend 2's JOINT
    statements "for every `a`" were false (`walker_joint_siteOnly_false`, `site_joint_siteOnly_false`, proved from
    it). Computed exactly by `conformance/unify/a9a_local_state/degenerate_joint.mjs` (N = 1, 2, 3, both placements,
    rational turns `(4/5, 3/5)` and `(12/13, 5/13)` in exact arithmetic, `π/12` in floating point: holds in all 36
    cases). It was computed before staking and is SEEN (section 10). It is used as a CONTROL with the reader active,
    not as a class: READER-S and JOINT are CONTROL-BROKEN if it is refuted.
  - **What the walk regime cannot change per walker, said plainly, and now staked.** The per-walker beat is a product
    over occupants for every travel and every `A`: `readOne A θ i` acts on occupant `i` alone, and the lifted travel
    moves every occupant by the same `e`. `walker_walk_is_lone` (owed, structural) states it: the set's kept
    per-walker beat on R is the lone walker's carried to each occupant (`loneCarriedW`). So a per-walker reader never
    registers a meeting, and every per-walker READER instance at N = 2, 3 is the lone walker's result repeated: the
    rule READER-W names its answers so ("(lone, repeated)"). What per walker decides about the SET is read in CONTENT
    (the multiset) and JOINT (a three-body record), not in READER-W. Sharing enters through the per-site placement,
    and it is read against the lone walker there too: `site_walk_not_lone` compares the set's per-site kept beat with
    the lone walker's carried to each occupant with private readers (`loneCarriedS`), the N = 1 control at the same
    `A` being `site_kept_not_divisible_walk` at N = 1.
- **The turn.** `θ = π/12` per occupant per frame is ReadStack's one-walker regime, assigned there and not derived
  here (M-REGIME). Per site, `site_sector_record` is stated at every `θ`, so the shared normalisation `π/(12 N)` is
  covered by the same statement.
- **Cells.** The fine cell is one fine site. The walk's cell is 3 fine sites, one of each copy. Every count carries
  its cell. The still-regime per-site reader theorem and the per-site content are stated at one fine site
  (`V = Unit`); the walk-regime reader theorems and JOINT on the walk's cell (`V = Fin 3`, `site = Prod.fst`).
- **What the cells leave out (named limits, mend 2).**
  - L-FINE-EXCL (mend 3: sign-dependent): the still-regime reader theorems carry `ε = minus → N + 1 ≤ card M`. In
    the MINUS sector at the fine cell without a per-walker bit (2 modes) that excludes N = 2, 3, and the exclusion is
    forced: the minus sector has dimension 1 at N = 2 and 0 at N = 3, so R in the sector is one state or none, and
    kept and fresh agree trivially (the theorem would be false, not unproved). The PLUS sector there has dimension 3
    (N = 2) and 4 (N = 3), admits `(+,...,+)` against `(-,...,-)` on two modes, and carries no bound: it is staked.
    A9b may assume: in the minus sector, still-regime reader results at the fine cell only where `N + 1 ≤ card M`; in
    the plus sector, at the fine cell for N = 1, 2, 3; on the walk's cell (6 modes, no bound), the walk-regime results
    for both signs, per class.
  - L-SITE-CONTENT: `site_sector_record` and `site_fresh_record` are at one fine site, no travel. Their content on the
    walk's cell with travel (the record of sums along the occupants' paths through the three site readers) is NOT
    staked. A9b may assume the per-site sum record at one fine site and the per-site READER and JOINT results on the
    walk's cell, per class; nothing about the per-site record's form on the walk's cell.
- **Outside the edges:**
  - the encounter's form and the term at occupancy 3 and above (A9b);
  - the sum over occupancies (A9b);
  - whether an encounter changes a word or a copy (A10);
  - any kernel (A14);
  - every number of the labelled tiers.

## 3. The intended statements (`lean/CIRISHolon/LocalStateDraft.lean`, namespace `CIRISHolon.LocalStateDraft`)

The file is the stake's statement of record. At the freeze it is committed with this stake. Gate G4 then compares every
statement AND every definition body with the frozen file, token for token. No definition is added at the freeze.

**PROVED in the draft (no `sorry`).** 53 declarations; the ones the rules and the gates use:

- Counts. `card_carried_perWalker`, `card_siteReaders_perSite`, `card_labelled`, `card_multiset`, `card_exclusion`;
  `card_cell_oneWord` (site, walker), `card_cellNone_oneWord` (none), `card_exclMode`, `card_exclMode_oneWord`
  (Q1 reading (b)).
- The joint table: `table_fine`, `table_walk`, `table_readingB`, `table_pair_ports` (section 5).
- `comm_sectorProj`: an operator commuting with every relabelling commutes with both sector projectors.
- `active_exchange_eq_swap`: the travel `swap m1 m2` moves the labelled amplitude at `(m1, m2)` exactly as the
  relabelling `swap 0 1` does, with factor `+1`.
- `walk_meets_and_separates` (mend 2): the walk's travel on the walk's cell moves every mode's site every frame, and
  two occupants of opposite spin meet at one site and separate within two frames.
- `walk_orbit_covers` (mend 3): every mode's orbit visits each of the three sites once a beat and returns to its start.
- Definitions of mend 3, elaborated: `AClass`, `classA`, `spinSign`, `aDeg`, `nAxis`, `walkBeatW` and `walkBeatS` at a
  matrix `A`, `loneKW`, `loneCarriedW`, `loneKS`, `loneCarriedS`, `JointSeesW`, `JointSeesS`, `patW`, `bitSign`,
  `recIdx`; lemmas `aDeg_pm`, `aDeg_site`.
- Plants written now (mend 2): `plant_H_convicted` (N = 1, 2, 3), `plant_H_convicted_N2_N3`, `plant_H2_convicted`,
  `plant_HS_convicted`, `plant_JT_convicted`, and the P-JT `#guard_msgs` block (section 7).
- LABELLED CONTROLS ON THE JOINT, no longer the discharge of M-JOINT-NOT-MEASURED (mend 2; the rule is JOINT):
  `site_pairs_blind_triple_sees` (per site, one fine site, two separate lists: under the global flip `(+,+,+)`
  against `(-,-,-)` a pair's own record is the same ray up to `-1` and the triple's records are orthogonal; its
  "pair" is a separate two-occupant walk, not a marginal of the triple's state) and `walker_pairs_see` (the count of
  `+` in ONE symmetrized pattern is fixed by its pair counts; arithmetic on pure patterns, and silent on mixtures,
  where JOINT asks).
- LABELLED CONTROLS, kept and so named: `walker_N1..N3`, `site_N1..N3`, `siteBeat_eq`, `site_overlap`,
  `turnBy_record`, `overlap_record`. They are labelled product eigenstates, not states of the set. `walker_N2/N3`
  are N copies of `walker_N1` through `fresh_two`/`fresh_three` and carry no joint.
- `fresh_beat_N`: ARITHMETIC ONLY, `(3 sqrt 3/8)^N ≠ 0`. Not cell content.
- `closed_of_comm`, `lift_relabel` (R1), plants `plant_A..D_convicted`, `plant_P_convicted`, five `#guard_msgs` blocks.

**PROVED FROM AN OWED LEMMA.** `sector_closed_of_relabel`: every operator commuting with every relabelling leaves both
sectors closed, `P T (1 - P) = 0`. Its proof is `closed_of_comm` with `comm_sectorProj` and `sectorProj_idem`.
`walker_joint_siteOnly_false`, `site_joint_siteOnly_false` (mend 3): mend 2's JOINT statements are false at the fifth
reader's `aDeg`, both signs; proved from the owed `joint_siteOnly_blind`.

**OWED (stated with `sorry`).** Each is read PROVED AS STATED, PROVED WITH AN ADDED HYPOTHESIS (named), REFUTED (with a
counterexample proved in Lean) or NOT DECIDED, and the rules read it PER INSTANCE: a statement with `N` and a sign
`ε` free has one instance for each `N` in its range and each sign, and (mend 3) a walk statement with a class `c` free
has one instance for each class as well. A proof of the statement decides every instance;
a counterexample refutes the instance it is at, and every other instance must then be decided on its own. For a
rule, an instance PROVED WITH AN ADDED HYPOTHESIS counts as NOT DECIDED, and the report names the hypothesis and the
instances it was needed for. Because G1-local requires 0 `sorry` in the frozen file, no statement can be left
undecided there: NOT-DECIDED is reachable only through "proved with an added hypothesis" (mend 4).

| theorem | says | role |
|---|---|---|
| `sectorProj_idem`, `sectorProj_relabel` | the sector projector is a projector and commutes with relabelling | lemmas |
| `sector_rank_plus`, `sector_rank_minus` | plus sector has the multiset index's size; minus that of exclusion | ties `Sign` to `IndexRule`; section 14 is conditional on them |
| `sectorProj_ne_one` | at `N ≥ 2`, `card C ≥ 2`, neither sector projector is the identity | lemma |
| `frameRead_relabel` | R2: the per-walker read with one `A` commutes with relabelling | requirement |
| `labelRead_not_relabel` | R2 fails for an `A` depending on the label (N = 2) | the requirement can fail |
| `beat_sector_closed`, `siteBeat_sector_closed` | each sector is closed over the beat, per walker and per site | STRUCTURAL: holds with the reader deleted; decides no branch |
| `walker_kept_not_divisible` | per walker, kept reader, still, every diagonal `±1` `a` with both values: on some sector state R after the beat differs from the fresh channel (N = 1, 2, 3; minus sector `N + 1 ≤ card M`) | READER-W, still |
| `site_kept_not_divisible` | the same per site, one fine site | READER-S, still |
| `walker_noread_divisible`, `site_noread_divisible` | at `θ = 0` (reader inert) kept and fresh leave R equal, every state, every travel, every `A` | reader-free controls |
| `walker_sector_record` | per walker, on sector states: R's coherence between `f`'s and `g`'s sector states is erased iff their eigenvalue multisets differ | CONTENT on the set |
| `site_sector_record` | per site, one fine site, any `θ`: R's coherence multiplied by `cos (3θ(Σa∘f − Σa∘g))` | CONTENT on the set |
| `walker_coherence_still` | per walker, still, any `θ`: on the witness (all `+1` against all `-1`) the kept beat multiplies R's sector coherence by `cos(6θ)^N`, the fresh by `cos(2θ)^(3N)` | the link from plants P-H, P-H2 to the operator |
| `site_fresh_record` | per site, one fine site, any `θ`: the fresh channel multiplies the sector coherence by `cos(θ(Σa∘f − Σa∘g))^3` | with `site_sector_record`, the link from plant P-HS |
| `walker_walk_is_lone` | per walker, every `A`, every `N`, every state: the set's kept beat on R is the lone walker's carried to each occupant | STRUCTURAL; READER-W's control; the admission that READER-W says nothing about the set |
| `walker_kept_not_divisible_walk` | per walker, the walk's cell, the walk's travel between the reads, class `c`: on some sector state kept and fresh differ on R (N = 1, 2, 3) | READER-W, walk |
| `site_kept_not_divisible_walk` | the same per site, three site readers that occupants meet at and leave; N = 1 is the lone-walker control at the same `A` | READER-S, walk |
| `site_walk_not_lone` | per site, class `c`, N = 2, 3: on some sector state the set's kept beat differs on R from the lone walker's carried with private readers | READER-S, the sharing |
| `siteOnly_kept_fixes_R` | every `N`, both placements, `a` a function of the site only: kept R is `ρ` | the fifth reader's finding, kept; READER-S's control with the reader active |
| `walker_joint_triple_sees` | per walker, walk's cell, N = 3, class `c` (`JointSeesW`): two sector states with equal pair marginals and different triple reader record | JOINT, per walker |
| `site_joint_triple_sees` | per site, the same with the site-reader record (`JointSeesS`) | JOINT, per site |
| `joint_noread_blind` | at `θ = 0`, every `A`, no reader record tells two trace-one states apart, both placements | JOINT's control |
| `joint_siteOnly_blind` | at `π/12`, `a` a function of the site only: no reader record tells two trace-one states apart, both placements | the fifth reader's finding, kept; JOINT's control with the reader active |
| `walker_spin_record_patterns` | class `spin`, per walker: the triple's reader record is `ρ`'s spin-pattern weights (its diagonal) carried by the records at `π/4` | the link from plant P-JT to the operator |
| `pairEnc_relabel`, `pairEncW_relabel` | R3, one-body form (one `s`) and two-body form (one `W` on `M × M`) | requirement |
| `labelCharge_not_relabel`, `labelPair_not_relabel` | R3 fails for a charge on the label (N = 2) and for a `W` depending on the pair's labels (N = 3) | the requirement can fail |

**Which statements hold by construction, said here so no rule is read on them.** `beat_sector_closed`,
`siteBeat_sector_closed`, `sector_closed_of_relabel`, `frameRead_relabel`, `pairEnc_relabel`, `pairEncW_relabel`,
`active_exchange_eq_swap` hold for any label-blind operator: they are symmetry facts. `freshBeatW` is divisible by
definition. `walk_meets_and_separates` is a fact about the travel. The statements that can come out either way are
the reader theorems (both regimes), the sharing (`site_walk_not_lone`), the content theorems, the JOINT theorems, the
coherence links and `walker_spin_record_patterns`, the controls (which fail only if a definition is wrong) and the
failing variants. `walker_walk_is_lone` is structural (a product of one-occupant maps): it fails only if a definition
is wrong.

**What the statements must NOT assume.** The only hypotheses allowed in a staked signature are those written in the
draft: instances, `N`, `2 ≤ N`, `2 ≤ card C`, `1 ≤ N ∧ N ≤ 3`, `2 ≤ N ∧ N ≤ 3`, `ε = minus → N + 1 ≤ card M` (still
regime only; L-FINE-EXCL says why it is forced in the minus sector and absent in the plus), a class `c : AClass` (walk
regime), `∀ m m', m.1 = m'.1 → a m = a m'` (the site-degenerate findings only), `∃ m m', a m ≠ a m'`,
`∀ m, a m = 1 ∨ a m = -1`, the witness's eigenvalues
(`walker_coherence_still`'s `hf`, `hg`), trace one (`joint_noread_blind`, `joint_siteOnly_blind`), and the non-vanishing of a sector state
(`walker_sector_record`'s `hfg`). Positivity, trace one and sector membership appear within the JOINT statements'
existentials, as properties of the witnesses, not as hypotheses. No hypothesis may state an occupation bound, a
symmetry of the state, a closure or a count.

The cited theorems' hypotheses that the file does NOT construct:

- `contact_phase`'s `J` and `M`;
- `three_copies`' `AddsAngles` and `Period32`;
- the joint walk `T` of `rca_end_to_end`;
- `Antiparticle.dilatedRead_eq_kraus` is not invoked: `freshBeatW` is built in the same form, and that it is the
  same channel is taken as generated.

## 4. The requirements: what can fail, and what is used

**Class R: the walk's own requirements, read at the level of the set.** None mentions a sign, and none can select one
(`sector_closed_of_relabel`).

| id | requirement | from | holds by | its failing variant |
|---|---|---|---|---|
| R1 | the lifted free step commutes with relabelling | `StraightLine.Step1`, `Drive.shiftFn` | `lift_relabel` (proved) | none at index level |
| R2 | the beat's read commutes with relabelling | the walk's one `A` (ONE_READ1_STAKE.md:92, :124; Q3) | `frameRead_relabel` (owed) | `labelRead_not_relabel` (owed) |
| R3 | the record's encounter commutes with relabelling | `ContactDensity.pairs`, `collective_contact`; one `s` for every occupant is a CHOICE (the record's `pairs` takes label-dependent `s`), taken as generated | `pairEnc_relabel`, `pairEncW_relabel` (owed) | `labelCharge_not_relabel` (one-body), `labelPair_not_relabel` (two-body, on encounter form) (owed) |
| R4 | the pair's exchange on `ContactEndToEnd.Ports` is the spin swap at coincidence | `ContactEndToEnd.lean:4-6, 33-35` | a READING, not a theorem | not staked; owed to the strengthening pass |

A REFUTED R2 or R3 for the generators as defined means a definition is at fault, not the walk, and stops the read. A
ruling under Q3 that the walk's `A` depends on the occupant's label would make R2 fail (`labelRead_not_relabel`), and
then no sector of this space is closed: that is the branch "the record's read is not one A", and it goes to the
research lead.

**What could select a sign, and where it was searched.** Passive relabelling: no (`sector_closed_of_relabel`). The
record's travel as a permutation, carrying two occupants with their readers into each other's modes: no phase
(`active_exchange_eq_swap`). Not searched in A9a, and owed: R4 on `Ports` at `r ≠ 0`; a phase on the travel
(the record's step carries none); the walk's own `2π` turn read against exchange (spin-statistics). The sentence "no
sign is selected" is scoped to these two searches.

**Class U: what a theorem on main uses.** Not requirements until the research lead rules (section 6).

| id | use | from | on this space |
|---|---|---|---|
| U1 | every mode holds at most 1 | `Ripples.pauli_cap`, `hd0`, `hd1` (Ripples.lean:117) | Holds for exclusion, fails for multiset and labelled. Which "mode" depends on Q1: under (a) the per-walker reader bit is part of the mode (`table_fine` exclusion per walker `[2]` = 6, `[3]` = 4); under (b) it is free (`table_readingB`: 4, 0). |
| U2 | a two-occupant part holds 4 spin-pair amplitudes | `ContactEndToEnd.SpinPair := Fin 4 → ℂ`, `port_count` | 4 appears only where the pair space has no reader. `SpinPair` is a space with the reader left out. |

## 5. The one joint table (proved in the draft; the rules read its axes)

`jointCount rule reader cell words`. Spin has 2 values. A fine cell is 1 site, the walk's cell 3 sites. Reader
column: "none" (no reader in the state), "site" (perSite), "walker (a)" (perWalker, Q1 reading (a), the reader bit
part of the excluded mode), "walker (b)" (perWalker, Q1 reading (b), exclusion on the mode with the bit free; differs
from (a) only under exclusion). Each entry gives labelled / multiset / exclusion. Types stand behind the one-word
entries (`card_cellNone_oneWord`, `card_cell_oneWord`, `card_exclMode_oneWord`); the multi-word rows (`[1,1]`,
`[2,1]`, `[1,1,1]`) are the `jointCount` formula only, with the labels assigned to the words in a fixed order.

| N | words | cell | none | site | walker (a) | walker (b), exclusion |
|---|---|---|---|---|---|---|
| 1 | one | fine | 2 / 2 / 2 | 4 / 4 / 4 | 4 / 4 / 4 | 4 |
| 2 | one | fine | 4 / 3 / 1 | 8 / 6 / 2 | 16 / 10 / 6 | 4 |
| 2 | two | fine | 4 / 4 / 4 | 8 / 8 / 8 | 16 / 16 / 16 | formula only, not staked |
| 3 | one | fine | 8 / 4 / 0 | 16 / 8 / 0 | 64 / 20 / 4 | 0 |
| 3 | 2 + 1 | fine | 8 / 6 / 2 | 16 / 12 / 4 | 64 / 40 / 24 | not staked |
| 3 | three | fine | 8 / 8 / 8 | 16 / 16 / 16 | 64 / 64 / 64 | not staked |
| 3 | one | walk's | 216 / 56 / 20 | 1728 / 448 / 160 | 1728 / 364 / 220 | 160 |

Every entry is a conjunct of `table_fine`, `table_walk` or `table_readingB`, proved by `decide`.

The ports on the six PAIR_B pulses at coincidence (`table_pair_ports`): six times each N = 2 entry. Counted, NOT
tied to `ContactEndToEnd.Ports`; `port_count`'s 24 equals the "labelled, none" entry, and that equality is
arithmetic, not a theorem on `Ports`.

The rules read the owed theorems and this table. Within each rule the answers are read in the order written, and
the first that holds is the answer: NOT-READ first, then CONTROL-BROKEN (so a broken control is read before anything
can hide it), then NOT-DECIDED, then the rest. Exactly one answer a rule (per Q1 reading for OCC3; per class for
READER-W, READER-S and JOINT). "Instance" is as in section 3: one `N`, one sign and, on the walk's cell, one class.
If Q3 is ruled "no" (the walk's read is not one `A` for every occupant), READER-W, READER-S, CONTENT and JOINT are
not readable at all: every statement they read uses one `A`, so none has a meaning to decide, and the four rules
return to the research lead.

- **NOT-READ per class (mend 4), for READER-W, READER-S and JOINT.** A rule is NOT-READ at a class if any of its
  instances at that class lacks a plant that has convicted (section 7, "Which plant covers which instance"); it is
  read at the other classes. So no answer below ever meets an instance without a plant: the later amendment that
  stakes the missing plants only ADDS plants and changes no rule.
- Rule **READER-W** (per walker), read EXACT on proved or refuted instances, once per class `c`, on one `A` for every
  occupant (Q3). Its instances at class `c`: `walker_kept_not_divisible` (still; N = 1, 2, 3; two signs; 6, the same for
  all three classes) and `walker_kept_not_divisible_walk` at `c` (walk; N = 1, 2, 3; two signs; 6). Every answer names
  itself "(lone, repeated)": by `walker_walk_is_lone` an instance at N = 2, 3 is the lone walker's result carried to N
  occupants, and READER-W says nothing about the set.
  - NOT-READ if a gate of section 7 is red or NOT RUNNABLE, or if any instance at `c` lacks a plant that has
    convicted.
  - CONTROL-BROKEN if any instance of `walker_noread_divisible` or `walker_walk_is_lone` is REFUTED: the definitions
    of the channels are at fault, and the read stops.
  - NOT-DECIDED if any reader or control instance is NOT DECIDED or PROVED only WITH AN ADDED HYPOTHESIS (the
    hypothesis named in the report).
  - KEPT-NEEDED-PER-WALKER (lone, repeated) if every instance is PROVED: the lone walker's kept reader is needed on
    R, still and with the walk's travel at class `c`, and N occupants each carry it.
  - KEPT-NOT-NEEDED-PER-WALKER (lone, repeated) if every instance is REFUTED: the lone walker's kept reader can be
    traced frame by frame without loss.
  - KEPT-PARTIAL-PER-WALKER (lone, repeated) otherwise; the report lists every instance each way. This answer goes to
    the research lead before A9b uses the per-walker placement.
- Rule **READER-S** (per site), read EXACT on proved or refuted instances, once per class `c`, on one `A` for every
  occupant (Q3). It is the reader rule that speaks of the set. Its instances at class `c`: `site_kept_not_divisible`
  (still, one fine site; N = 1, 2, 3; two signs; 6, the same for all three classes), `site_kept_not_divisible_walk` at `c`
  (walk; N = 1, 2, 3; two signs; 6; N = 1 is the lone-walker control at the same `A`), and the sharing
  `site_walk_not_lone` at `c` (N = 2, 3; two signs; 4). Call the first two kinds the kept instances and the third the
  sharing instances.
  - NOT-READ if a gate of section 7 is red or NOT RUNNABLE, or if any kept or sharing instance at `c` lacks a plant
    that has convicted.
  - CONTROL-BROKEN if any instance of `site_noread_divisible` or `siteOnly_kept_fixes_R` is REFUTED.
  - NOT-DECIDED if any kept, sharing or control instance is NOT DECIDED or PROVED only WITH AN ADDED HYPOTHESIS
    (named).
  - KEPT-NEEDED-SET if every kept instance and every sharing instance is PROVED: the shared site readers are needed
    on R, and occupants that share them leave R different from N lone walkers with private readers. This is what
    N = 2, 3 show that N = 1 does not.
  - SET-SEEN-DIVISIBLE if every sharing instance is PROVED and every kept instance of the walk at N = 2, 3 is REFUTED:
    the sharing changes R, and R still closes frame to frame on the set.
  - KEPT-NEEDED-LONE-ONLY if every kept instance is PROVED and every sharing instance REFUTED: the per-site reader is
    needed, but on this cell at class `c` the set's shared readers act on R as N lone walkers' private ones; READER-S
    then says of the set only what N = 1 says.
  - KEPT-NOT-NEEDED if every kept instance and every sharing instance is REFUTED.
  - KEPT-PARTIAL otherwise (some instances PROVED and some REFUTED, not in one of the patterns above); the report
    lists every instance each way, and this answer goes to the research lead before A9b uses the per-site placement.
- Rule **CONTENT**, read EXACT on proved or refuted instances of `walker_sector_record` (N = 1, 2, 3, two signs) and
  `site_sector_record` (N = 1, 2, 3, two signs; it is stated at every `θ`, and an instance is read at every `θ`):
  - NOT-READ as above. CONTROL-BROKEN if READER-W's or READER-S's controls are broken (the content uses the same
    operators).
  - NOT-DECIDED if any instance is NOT DECIDED or PROVED only WITH AN ADDED HYPOTHESIS (named).
  - CONTENT-DIFFERS if every instance is PROVED. The pair `(+,+)` against `(-,-)` at N = 2 is then erased per walker
    (multisets differ) and kept with factor `cos π = -1` per site at `π/12`: a phase imprinted between the branches.
  - CONTENT-REFUTED if every instance of at least one of the two statements is REFUTED; the counterexamples are
    reported as the content found.
  - CONTENT-PARTIAL otherwise (some instances of a statement PROVED and some REFUTED); the instances are listed.
- Rule **JOINT**, read EXACT on proved or refuted instances of `walker_joint_triple_sees` and
  `site_joint_triple_sees` (N = 3, two signs each), on the walk's cell with the walk's travel, once per class `c`:
  - NOT-READ if a gate of section 7 is red or NOT RUNNABLE, or if any of the four instances at `c` lacks a plant that
    has convicted.
  - CONTROL-BROKEN if `joint_noread_blind` or `joint_siteOnly_blind` is REFUTED: a record map tells states apart with
    the reader inert, or with a site-only read that leaves every reader in one state, so the record maps or the beat
    are at fault.
  - NOT-DECIDED if any instance or control is NOT DECIDED or PROVED only WITH AN ADDED HYPOTHESIS (named).
  - JOINT-TRIPLE-SEES-BOTH if all four instances at `c` are PROVED: per walker and per site, the kept reader holds a
    record of the set of three that its pair marginals do not fix. The joint is measured, and it is not the pairs.
  - JOINT-TRIPLE-SEES-WALKER-ONLY if both per-walker instances are PROVED and both per-site REFUTED.
  - JOINT-TRIPLE-SEES-SITE-ONLY if both per-site instances are PROVED and both per-walker REFUTED.
  - JOINT-PAIRS-SUFFICE if all four are REFUTED: at class `c` on this cell the pairs of the set fix the triple's
    reader record, in both placements.
  - JOINT-PARTIAL otherwise (one sector only, or one placement proved and the other split); the instances are listed.
  Every JOINT answer names its class. An answer at the class `spin` per walker reads only `ρ`'s diagonal
  (`walker_spin_record_patterns`): it is a statement about the classical record of the spin patterns, and uses
  neither the travel nor any coherence of the set's state. It is a CONTROL-LIKE reading, not a result about the set
  (mend 4). A site-degenerate read is the control, not a class: there
  the answer is already known to be blind, and it is not read as JOINT-PAIRS-SUFFICE.
- Rule **OCC3**, read EXACT on proved statements, on the N = 3 one-word rows, once with the walker (a) column and
  once with the walker (b) column in place of the walker column. Its answer is a count already SEEN (every entry is
  proved in the draft), not a prediction; it is staked so the record holds the reading, and no comparison rests on
  it as a forecast.
  - OCC3-VOID if every entry is 0.
  - OCC3-LIVE if no entry is 0.
  - OCC3-SPLIT-BOTH if, within some cell and rule, the entries differ between 0 and non-zero across readers, AND,
    within some reader and rule, they so differ across the two cells.
  - OCC3-SPLIT-BY-READER-ONLY if the reader split holds and the cell split does not.
  - OCC3-SPLIT-BY-CELL-ONLY if the cell split holds and the reader split does not.
  - OCC3-SPLIT-BY-RULE-ONLY otherwise (zero and non-zero differ only across index rules).

## 6. Questions for the research lead (written as questions, not decided)

- **Q1, the reading of U1.** `Ripples.pauli_cap` takes `0 ≤ d a ≤ 1` for every `a` in its index set (Ripples.lean:117).
  - (a) The `a` are the carried modes of this cell's occupants, with the per-walker reader bit.
  - (b) The `a` are those modes without the reader bit.
  - (c) The `a` are not the occupants' modes at all.

  OCC3 is read under (a) and under (b); its reader split exists under (a) only. Under (c), U1 says nothing here, and
  OCC3 is still read under (a) and (b) as counts: no rule changes under (c) (mend 4).
- **Q2, the quantifier U1 and U2 share.** "Some mode / some pair", or "every mode / every pair"? Read "every pair",
  U2 and reader-in-the-state cannot both stand. Read "some pair", U2 selects nothing. No rule reads Q2: no rule
  changes under either reading (mend 4); the ruling bears on section 14's reading of U2 only.
- **Q3, one A, and which (sharpened in mend 3).** Two parts.
  - (i) Does the walk's read use one `A` for every occupant (a function of the carried mode, not of the label)?
    `ONE_READ1_STAKE.md` and `ReaderWalks.lean` are taken as generated for "yes". If "no", R2 fails and no sector is
    closed (section 4), and READER-W, READER-S, CONTENT and JOINT are not readable: every statement they read uses one
    `A`. They then return to the research lead, with nothing read.
  - (ii) If "yes", which `A` is the walk's on the walk's cell? The record fixes the form `A = P_on s_n`: a function
    of the spin, read along the colour axis `n = ±(1,1,1)/sqrt 3`, times a function of the site, and not of the word
    (section 2). It does not fix, on this cell: whether `P_on` is present (floor 4, ReaderWalks' `A^2 = P`) or not
    (ONE_READ1 :92, ReadStack's read every frame, `A^2 = 1`); with it, which class is on and whether the read is every
    frame or once a beat; and how the colour axis meets the cell's one hop axis. The stake answers READER-W, READER-S
    and JOINT once for each of `spin`, `walkOn`, `walkAll`. The ruling selects the class whose answers count for A9b;
    the others are reported and not used. `spin` is the paper forecast's class; the record's axis is not the hop axis,
    so `spin` counts only by a ruling that says so. A ruling for an `A` outside the three classes leaves the walk's
    answers unread, and the stake is amended before any read.

## 7. Gates, each with its planted fault

A red gate means no rule is read. Each plant names the place where it is nonzero, and the outcome that counts as the
plant failing.

**Runnable or not (mend 3).** A gate whose instrument or plant is not written is NOT RUNNABLE, and a gate that is not
runnable counts as red: every rule it gates reads NOT-READ until the instrument and plant are written and the plant has
convicted. At mend 3 these are not runnable:

- G3, for the plants P-E, P-F, P-F2 and P-G (each pairs with an owed theorem: `labelRead_not_relabel`,
  `labelCharge_not_relabel`, `labelPair_not_relabel`, `sectorProj_ne_one`), and for P-HW and P-HSW (owed to G5);
- G4, whose instrument `sigcheck.mjs` is not written;
- G5, whose instrument `enumerate.mjs` is not written.

**Which plant covers which instance (mend 4).** A rule is NOT-READ at a class if any of its instances at that class
lacks a plant that has convicted; it is read at the other classes (section 5, in each rule's own text). The cover:

| rule | instances | plant | at mend 4 |
|---|---|---|---|
| READER-W | `walker_kept_not_divisible` (still) | P-H, P-H2 | written, convicted on the arithmetic; link owed |
| READER-W | `walker_kept_not_divisible_walk` at `spin` | P-HW | NOT RUNNABLE (G5) |
| READER-W | `walker_kept_not_divisible_walk` at `walkOn`, `walkAll` | none | NO PLANT |
| READER-S | `site_kept_not_divisible` (still) | P-HS | written, convicted on the arithmetic; link owed |
| READER-S | `site_kept_not_divisible_walk`, all three classes | P-HSW (at the control `aDeg`, not at a class) | NOT RUNNABLE (G5) |
| READER-S | `site_walk_not_lone` (the sharing), all three classes | none | NO PLANT |
| JOINT | `walker_joint_triple_sees` at `spin` | P-JT | written, convicted on weights; link owed |
| JOINT | `walker_joint_triple_sees` at `walkOn`, `walkAll` | none | NO PLANT |
| JOINT | `site_joint_triple_sees`, all three classes | none | NO PLANT |

The parts with NO PLANT, NOT RUNNABLE until a plant is staked by amendment and has convicted: READER-W at `walkOn` and
`walkAll`; the per-site sharing (`site_walk_not_lone`) at all three classes; JOINT per site at all three classes; JOINT per walker
at `walkOn` and `walkAll`. So at mend 4, even once G4 and G5 run, READER-S and JOINT are NOT-READ at all three classes,
and READER-W is read at `spin` only. Whether P-HSW, written at the control `aDeg`, covers the per-site kept instances
at a class is not settled here; it changes no answer at mend 4 (READER-S is NOT-READ at all three classes for want of a
sharing plant), and the amendment that stakes the sharing plant settles it. The walk's per-site CONTENT is not staked
(L-SITE-CONTENT), so it has no plant to need. The amendment only ADDS plants and changes no rule.

The order of work after the freeze: (1) prove or refute the owed statements the plants convict on
(`labelRead_not_relabel`, `labelCharge_not_relabel`, `labelPair_not_relabel`, `sectorProj_ne_one`, and the links
`walker_coherence_still`, `site_sector_record`, `site_fresh_record`, `walker_spin_record_patterns`) and write P-E, P-F,
P-F2, P-G; (2) write the instruments, `sigcheck.mjs` and, by a separate author, `enumerate.mjs`; (3) show each plant
convicts (P-G1, P-G2, P-A..P, P-HW, P-HSW, P-K, P-L, P-Q, P-M, P-N), and stake by amendment the plants named above as
missing (READER-W at `walkOn`, `walkAll`; the per-site sharing; JOINT per site; JOINT per walker at `walkOn`,
`walkAll`); (4) prove or refute the remaining owed statements; (5) read the gates; (6) read the rules.

- **G1 BUILD**, split in two:
  - G1-local, which GATES the read: the frozen `lean/CIRISHolon/LocalState.lean` elaborates here with `lake env lean`,
    0 errors and 0 `sorry`. Plant P-G1: the draft file, which carries 31 `sorry`; G1-local must report 31. The plant
    fails if G1-local passes the draft. With 0 `sorry` required, an owed statement cannot stay unproved in the frozen
    file, so a rule's NOT-DECIDED is reachable only through "proved with an added hypothesis" (mend 4).
  - G1-CI, CONFIRMING only: the root imports the file and CI's Lean job passes with `full=true`. It needs a push, the
    research lead's word. If the push is withheld, the read stands on G1-local and says "CI not run".
- **G2 AXIOM.** `print_axioms.sh` on the frozen file prints only `propext`, `Classical.choice`, `Quot.sound` for every
  theorem of section 3; after the root imports it, `Audit/AxiomAudit.lean` pins the same.
  - Plant P-G2: `print_axioms.sh` run on the draft must print `sorryAx` for 34 declarations (seen 2026-12-19 on
    mend 3: 34 of 87). The plant fails if it prints fewer than 34.
- **G3 PLANTS.** One false variant a block, each convicted two ways where both are written: its negation is a theorem
  in the file, and the false statement fails in its own `#guard_msgs` block, which expects the failure text
  exactly. A plant fails if its false form checks, or if its negation does not. P-H, P-H2 and P-HS are convicted on
  the witness's coherence arithmetic; that this arithmetic is what the operator gives is the owed link
  (`walker_coherence_still`, `site_sector_record`, `site_fresh_record`), and if a link is REFUTED its plant is void
  and G3 is red. P-JT is convicted on weights over the eight patterns of three reader bits; its owed link to the
  operator is `walker_spin_record_patterns` (class `spin`, per walker), and if that is REFUTED P-JT is void and G3 is
  red. What P-JT shows, with its link: on the operator's per-walker record at the class `spin`, two states with equal
  pair marginals of their pattern weights can have different triple records, so TRIPLE-SEES is reachable there. What
  it does not show: anything per site, anything at `walkOn` or `walkAll`, and that the even and odd mixtures are
  states in a sector with equal `pairMargR` (that is `walker_joint_triple_sees`'s own content).

  | plant | false claim | nonzero in | draft |
  |---|---|---|---|
  | P-A | exclusion, per walker (a), one-word triple at the fine cell is 0 | 4 against 0 | passing (`plant_A_convicted`, guard block 1) |
  | P-B | the reader axis is inert | 2 against 6 | passing (`plant_B_convicted`, guard block 2) |
  | P-C | the per-site reader writes each bit at N = 2 (labelled) | overlap `-1` against 0 | passing (`plant_C_convicted`) |
  | P-D | the reader has size 1 (draft 1's `PUnit`) | `2^N`, `2^|V|` against 1 | passing (`plant_D_convicted`) |
  | P-J | the triple counted at one cell is quoted for the other | 20 against 0 | passing (guard block 3) |
  | P-P | Q1 reading (b) copied from reading (a) | 0 against 4 | passing (`plant_P_convicted`, guard block 4) |
  | P-E | a label-dependent read commutes with the swap | the commutator at N = 2 | owed, with `labelRead_not_relabel` |
  | P-F | a label charge commutes with the swap | the commutator at N = 2 | owed, with `labelCharge_not_relabel` |
  | P-F2 | a label-dependent pair `W` commutes with the swap | the commutator at N = 3 | owed, with `labelPair_not_relabel` |
  | P-G | a sector projector is the identity at N = 2 | `sectorProj .minus` on a constant labelling | owed, with `sectorProj_ne_one` |
  | P-H | the kept per-walker reader is divisible on R (still) | the witness coherence, all `+1` against all `-1`: kept `cos(π/2)^N = 0` against fresh `(sqrt 3/2)^(3N)`, N = 1, 2, 3 | passing (`plant_H_convicted`, `plant_H_convicted_N2_N3`); link to the operator owed (`walker_coherence_still`) |
  | P-H2 | the reader-free control computed with the reader active (`θ = π/12`) leaves kept and fresh equal | at `θ = 0` both are 1 (the control holds); at `π/12`, 0 against `(sqrt 3/2)^6` and `(sqrt 3/2)^9` (N = 2, 3) | passing (`plant_H2_convicted`); link owed as P-H |
  | P-HS | the kept per-site reader is divisible on R (one fine site, still) | N = 2, `(+,+)` against `(-,-)`: kept `cos π = -1` against fresh `cos(π/3)^3 = 1/8`; N = 3, `(+,+,+)` against `(+,+,-)`: kept 0 against `(sqrt 3/2)^3` | passing (`plant_HS_convicted`); link owed (`site_sector_record`, `site_fresh_record`) |
  | P-JT | the triple's reader record is fixed by its pair marginals | the even- and odd-parity records of three reader bits: equal pair marginals for every pair and pattern, 1 against 0 at the pattern 0 | passing (`plant_JT_convicted`, guard block 5); link to the operator owed (`walker_spin_record_patterns`) |
  | P-HW | the kept per-walker reader is divisible on R in the walk regime at the class `spin` | G5 at rational turns, class `spin`, N = 1: the spin sign commutes with the travel, so the witness `(0,0)` against `(0,1)` has kept coherence `cos(6θ)` against fresh `cos(2θ)^3`, at `(cos θ, sin θ) = (4/5, 3/5)`: kept `cos 6θ = -11753/15625` against fresh `(7/25)^3 = 343/15625` (confirmed exactly, mend 4, `plant_values.mjs`) | NOT RUNNABLE: owed to G5, with `walker_kept_not_divisible_walk` |
  | P-HSW | the kept per-site walk channel is the fresh one (a G5 run with the site readers reset every frame) | the site-degenerate read `aDeg`, N = 1: kept R is `ρ` (`siteOnly_kept_fixes_R`, SEEN), coherence factor 1, while the fresh channel damps the coherence between `(0,0)` and `(1,0)`. After the travels the branches are at sites (1, 2), (2, 0), (0, 1): at DIFFERENT sites every frame, so per site they turn DIFFERENT readers, and a frame's overlap is `<0\|r_1> <r_2\|0> = cos θ · cos θ = cos^2 θ` whatever the two `a` (mend 4, checked exactly against a sixth reader's `cos^2(2θ)`): `(4/5)^6 = 4096/15625 = 0.262` at `(4/5, 3/5)`; kept 1, so the plant convicts. The reader's `cos^2 θ + a b sin^2 θ` a frame (1 when the `a` agree, `cos 2θ` when they differ, frames 2 and 3) is the overlap of ONE reader turned by both branches: the PER-WALKER fresh value, `(7/25)^2 = 49/625`, against kept 1 per walker too. Both computed by `a9a_local_state/plant_values.mjs` from the draft's definitions, with P-HW's two values | NOT RUNNABLE: owed to G5 |

- **G4 SIGNATURE AND BODY.** `conformance/unify/a9a_local_state/sigcheck.mjs` compares the frozen file with the draft
  at the frozen commit, token for token. It covers every theorem statement and the BODIES of `Carried`,
  `SiteReaders`, `SetIdx`, `CellIdx`, `CellIdxNone`, `ExclModeIdx`, `ruleCount`, `localModes`, `siteFactor`,
  `jointCount`, `exclModeCount`, `relabel`, `relabelMat`, `signC`, `sectorProj`, `liftIdx`, `liftMat`, `readOne`,
  `frameRead`, `labelRead`, `frameW`, `beat`, `attach0`, `traceW`, `keptW`, `freshBeatW`, `siteReadOne`,
  `siteFrameRead`, `siteLift`, `siteBeatMat`, `relabelS`, `sectorProjS`, `attach0S`, `traceS`, `keptS`,
  `freshBeatS`, `onOne`, `pairEnc`, `onTwo`, `pairEncW`, `pairEncLab`, `siteFrame`, `siteBeat`, and (mend 2)
  `WalkMode`, `walkTravel`, `walkBeatW`, `walkBeatS`, `keptStateW`, `keptStateS`, `pairMargR`,
  `readersW`, `readersS`, `bit3`, `ones3`, `evenRec`, `oddRec`, `pairMarg8`, and (mend 3; `pairMargW` dropped)
  `spinSign`, `aDeg`, `nAxis`, `AClass`, `classA`, `loneKW`, `loneCarriedW`, `loneKS`, `loneCarriedS`, `JointSeesW`,
  `JointSeesS`, `patW`, `bitSign`, `recIdx`. Gate condition: 0 differences, apart from proofs that replace a `sorry`.
  NOT RUNNABLE until `sigcheck.mjs` is written.
  - Plant P-K: `SiteReaders .perSite` with body `Unit`.
  - Plant P-L: `Carried .perWalker` with body `M`.
  - Plant P-Q: `frameW` with the travel lifted on `M × Bool` instead of `e × id_Bool`.

  sigcheck must report a difference on each. The plant fails if it reports 0 on any.
- **G5 SECOND INSTRUMENT.** `conformance/unify/a9a_local_state/enumerate.mjs`, Node and BigInt with exact rationals,
  written by an agent that has not seen the Lean file and is given section 8 (definitions in words, no counts). It:
  - builds the labelled amplitude space for N = 1, 2, 3 on the box: one word at 1 and 3 sites; 2 and 3 words at 1
    site only; readers none / site / walker; and the symmetrizer and antisymmetrizer, and the reading-(b) index;
  - computes each sector projector's rank with no binomial formula, on SPARSE matrices (mend 2): exact, by checking
    `Q Q = N! Q` entry by entry in integers for `Q = N! P` (so `P` is a projector) and reading rank `P` = trace `Q / N!`;
    and independently, by sparse Gaussian elimination of `Q` over GF(p) for two primes `p > N!`
    (`2^31 − 1`, `10^9 + 7`), which must agree with each other and with the exact rank. The dense BigInt Bareiss
    elimination of mend 1 is dropped: timed at 4.1 s at side 300, 18.9 s at 450, 74.3 s at 600 (about `N^4.3`), it
    extrapolated to about two hours and 5 to 8 GB at side 1,728;
  - builds the per-walker and per-site frame reads at rational turns `(cos, sin) = (4/5, 3/5)` and `(12/13, 5/13)`,
    with `A = σ_z` and `A = σ_x` in the still regime, and on the walk's cell with the three classes of section 8
    (mend 3) and the site-degenerate read; the classes `walkOn`, `walkAll` carry `1/sqrt 3` and `sqrt(2/3)`, so their
    arithmetic is exact in the field `Q(sqrt 2, sqrt 3)` (four rational coordinates over `1, sqrt 2, sqrt 3, sqrt 6`);
  - checks the commutators with every relabelling;
  - computes `P T (1 - P)` for both sector projectors;
  - computes R after the kept beat and after the fresh channel, and at `θ = 0`, on sector states, per placement, in
    the still regime and in the walk regime (the walk's cell, `walkTravel`, N = 1, 2, 3, per class), and per site the
    lone walker's kept beat carried to each occupant with private readers (N = 2, 3, per class);
  - computes, on the walk's cell at N = 3, the pair marginals and the triple's reader record of the parity witnesses
    (section 8) after the kept beat, per placement and per class, and the reader record of the site-degenerate read
    for two different trace-one states (control: equal).

  Every operator is kept sparse: at side 1,728 a frame's read has at most 8 nonzeros a column for diagonal `A`
  (2 per occupant), the travel 1, and `K = U · attach0` at most 8 a column after the beat, so R costs at most
  `1,728 × 8 × nnz(ρ)` exact products a frame. Measured on the projectors with this method by
  `pilot_rank.mjs` (its author has seen the Lean, so it is a timing pilot, not G5): side 1,728, both sectors,
  idempotence, trace and both primes, 24 ms in all; ranks 364 and 220, the table's entries. Box: unchanged, the
  largest side stays 1,728 (walk's cell, one word, per walker, N = 3), and every entry of section 5 and every owed
  theorem's instance in the box is then covered. The R and JOINT computations were not timed; their bound is the
  count above. A run that passes one hour on this machine is stopped, and G5 is then red.

  Controls expected to give zero: (c1) the antisymmetrizer on two occupants in one carried mode; (c2) the commutator
  of the one-`A` read with each swap; (c3) `P T (1 - P)` for the sector projector; (c4) kept minus fresh on R at
  `θ = 0`, both regimes; (c5) the reader records of the two parity witnesses at `θ = 0`; (c6, mend 3) per walker,
  the set's kept R minus the lone walker's carried, all three classes; (c7, mend 3) the site-degenerate read's kept R minus
  `ρ`, and its reader records for two trace-one states, both placements. Expected nonzero: the label-read commutator,
  the label-charge and label-pair commutators, kept minus fresh on R at the rational turns in the still regime and per
  walker in the walk regime at the class `spin` (P-HW), and kept minus fresh per site at the site-degenerate read
  (P-HSW). Not forecast: everything at the classes `walkOn`, `walkAll`; kept minus fresh in the walk regime per site
  at each class; the set's per-site kept R minus the lone walker's carried; the per-site parity witnesses' records.
  The instrument reports them. NOT RUNNABLE until `enumerate.mjs` is written.

  The gate is EXACT agreement with every integer of section 5 and with the truth of every owed theorem on the box.
  The rational turns are not `π/12`; the instrument checks the algebra and Lean's theorems cover the turn.
  - Plant P-M: the instrument with the exchange sign dropped (the minus sector counted as orbits). Nonzero in the
    one-word pair, 3 against 1. The plant fails if G5 passes with it.
- **G6 JOINT.** The report carries the whole table of section 5, both Q1 columns. No entry may be blank, and the
  reader axis must change at least one entry.
  - Plant P-N: a report with the walker (a) column copied from the none column. G6 must refuse it.

## 8. The second instrument, made separately: the definitions in words

Its author receives this section and nothing else of the stake: no count, no Lean.

- Labelled index: functions from N labels to carried modes. A carried mode is (site, spin, word), with a reader bit
  appended per walker. Relabelling by a permutation `π` sends `f` to `f ∘ π⁻¹`. The plus projector is the average of
  the relabelling matrices; the minus projector is the average weighted by the sign of `π`.
- Reading (b) index: a set of N distinct (site, spin, word) modes, each with its own free bit.
- Per-walker read of occupant `i`: on occupant `i`'s mode and bit, `1 − (1 − cos θ) A² ⊗ 1 − i sin θ A ⊗ σ_x`, where
  `σ_x` flips the bit; identity on the other occupants. A frame's read is the product over occupants in label order
  0, 1, ..., N−1 (the factors commute).
- Per-site read of occupant `i`: the same, with the bit being the reader of occupant `i`'s site; site readers do not
  move under relabelling.
- Travel: a permutation of (site, spin, word) applied to every occupant; reader bits untouched. Frame = travel, then
  read. Beat = three frames.
- R: readers start at bit 0, the beat acts, readers are traced out. Fresh channel: one frame with readers at 0, trace,
  repeat three times.
- Multi-word labelled entries: occupants of word 1 take the first labels, word 2 the next, and so on.
- The walk regime: three sites in a ring and two spins (6 modes). The travel moves spin 0 one site forward and spin
  1 one site back, around the ring, every frame, before the read. Per site there are three site readers, one a site;
  an occupant reads the reader of the site it is at after the travel.
- Read operators on the walk's cell (mend 3), one matrix `A` on (site, spin) used for every occupant, spin 0 being
  the forward mover: (spin) `A` = +1 on spin 0, -1 on spin 1, diagonal; (walkOn) `A` acts only between modes at site
  0, where it is the 2 x 2 matrix with rows `(1/sqrt 3, sqrt(2/3))` and `(sqrt(2/3), -1/sqrt 3)` on the spin, and is 0
  elsewhere; (walkAll) the same 2 x 2 matrix on the spin at every site, no coupling between sites; (site-degenerate)
  diagonal, +1 at site 0 and -1 at sites 1 and 2, both spins.
- The lone walker carried (mend 3): run the beat for one occupant alone (per walker with its bit, per site with its
  three site readers), as a map from its start mode to its mode and readers; for N occupants apply that map to each
  occupant separately, each with readers of its own, and trace all readers.
- Pair marginal of a three-occupant state: sum out one occupant's mode of the state before the beat; the other two
  keep their order. Reader record: sum out every mode, keep the readers' bits (per walker the three walkers' bits;
  per site the three sites' bits).
- Parity witnesses (to be built and reported, not compared with a forecast): for a two-valued `A`, the uniform
  mixtures, in a sector, of the symmetrized patterns of three eigenvalues with an even number of `-1`, and of those
  with an odd number.

The largest matrix side is `12^3 = 1,728` (walk's cell, one word, per walker, N = 3). Every matrix is kept sparse;
ranks are read exactly from idempotence and the trace and checked by sparse elimination over two primes. A run that
passes one hour is stopped.

## 9. Runs, surprises, cost

Three runs, as in the block. A proof check is deterministic, so what is varied is the machine, the cache and, for the
enumerator, the order and the Node version. A run that differs from another in any answer is itself a finding and
stops the read.

Surprises large enough to return to the research lead before anything is built on them: CONTROL-BROKEN (any
rule); KEPT-NOT-NEEDED-PER-WALKER and KEPT-PARTIAL-PER-WALKER (lone, repeated); KEPT-NOT-NEEDED, KEPT-NEEDED-LONE-ONLY,
SET-SEEN-DIVISIBLE and KEPT-PARTIAL per site; CONTENT-REFUTED; CONTENT-PARTIAL; JOINT-PAIRS-SUFFICE; JOINT-PARTIAL;
answers that differ between the classes `walkOn` and `walkAll` (Q3 then decides what A9b gets); any of R2, R3
REFUTED; the enumerator differing from Lean on any integer.

Tasks, not durations, in this order (section 7, "Runnable or not"):

- the review of this mend;
- the pilot rank at side 1,728: done in mend 2 (`pilot_rank.mjs`, 24 ms, sparse);
- the site-degenerate check: done in mend 3 (`degenerate_joint.mjs`, 36 of 36 cases, SEEN);
- the plant values P-HW and P-HSW: checked exactly in mend 4 (`plant_values.mjs`, 6 of 6 values as stated);
- the freeze;
- prove or refute the owed statements the plants convict on (`labelRead_not_relabel`, `labelCharge_not_relabel`,
  `labelPair_not_relabel`, `sectorProj_ne_one`, `walker_coherence_still`, `site_sector_record`, `site_fresh_record`,
  `walker_spin_record_patterns`) in `LocalState.lean`, and write P-E, P-F, P-F2, P-G with them;
- write `sigcheck.mjs`;
- have `enumerate.mjs` written separately;
- show every plant convicts, P-HW and P-HSW on G5; stake by amendment the plants section 7 names as missing (the
  READER-W at `walkOn` and `walkAll`, the per-site sharing, JOINT per site on the operator, JOINT per walker at
  `walkOn` and `walkAll`) and show them convict;
- prove or refute the remaining owed statements;
- add the verify.yml steps (sigcheck, enumerator);
- push on the research lead's word;
- read the gates;
- read the rules.

## 10. Seen when this was written

Everything below was in view of the author before any freeze, and every comparison it bears on is sealed `after`.

- The joint table, both Q1 columns, is PROVED in the draft. OCC3's answers are seen, not predicted
  (M-RETRODICTION-AS-PREDICTION).
- The forecast KEPT-NEEDED-PER-WALKER (lone, repeated) at the class `spin` (mend 2's KEPT-NEEDED-BOTH) comes from the paper arithmetic at N = 1 (cos(6θ) = 0 against cos(2θ)^3 at
  `θ = π/12`), which is ReadStack's kept and fresh results on R; at N = 2, 3 the forecast is the same arithmetic
  applied to one coherence of a sector state, done on paper and not proved.
- CONTENT-DIFFERS is forecast from the same paper arithmetic (multisets per walker, `cos(3θΔΣ)` per site).
- `site_pairs_blind_triple_sees` and `walker_pairs_see` were proved before staking; mend 2 moves them to labelled
  controls.
- Mend 2: the JOINT forecast per walker (parity mixtures, equal pair marginals; worked on paper for `A` the spin sign
  only); the plant arithmetic of P-H, P-H2, P-HS, P-JT (proved); `walk_meets_and_separates` (proved); the pilot's
  ranks 364 and 220 at side 1,728 (equal to `table_walk`'s entries, already proved). No reader, content or JOINT
  statement of the walk regime was computed.
- The structural results (`sector_closed_of_relabel`, `active_exchange_eq_swap`) were proved before staking.
- Mend 3: the fifth reader's counterexample, computed before staking by `degenerate_joint.mjs`: for the site-degenerate
  read the beat sends every labelled mode list `f` to `|f> ⊗ |r>` with one reader state `r`, N = 1, 2, 3, both
  placements, exact at `(4/5, 3/5)` and `(12/13, 5/13)` and in floating point at `π/12`, 36 of 36 cases. So
  `siteOnly_kept_fixes_R` and `joint_siteOnly_blind` are SEEN, not predicted, and they are used as controls only. The
  same run prints, for contrast, that at the spin sign the reader state depends on `f`; that is not a staked
  statement and no rule reads it. `walk_orbit_covers` (proved). On paper only: the class `spin` per site at N = 1
  separates kept from fresh (READER-S's expected line), and P-HW's and P-HSW's values. No statement at the classes
  `walkOn`, `walkAll` was computed, and no reader, sharing or JOINT statement at the class `spin` was computed.
- Mend 4: P-HW's and P-HSW's values computed exactly from the draft's definitions by `plant_values.mjs` (N = 1, at
  `(4/5, 3/5)`), and the per-walker contrast for P-HSW's witness (`49/625`). These are plant values, not reads of a
  staked statement at a class.
- From the record, taken as generated: the labelled tiers (RCA-N-WALKER, RCA-CONTACT-TIER, RCA-COLLECTIVE-1,
  RCA-CLUSTER), RRA-1, EFFECTIVE-CONE-1 (a lesson only). None of their numbers enters a rule or a gate.

## 11. LESSONS REGISTERED

misfits: M-LONE-READ-FOR-A-JOINT, M-READER-LEFT-OUT, M-JOINT-NOT-MEASURED, M-SPINE-UNREAD, M-REGIME,
M-ABSENCE-CLAIMED-OF-A-STRUCTURE, M-SCREEN-SCOPE-UNSTATED, M-STALE-STANDING-VIEW, M-PLANT-SECTOR, M-PLANT-OBS,
M-CONTROL-CANNOT-FAIL, M-FOREIGN-DOMAIN-CORROBORATION, M-NONBIJECTIVE-STEP, M-INSTRUMENT-NOT-THE-STATEMENT,
M-VALIDATED-NOT-WIRED, M-BOUND-HYPOTHESIS-UNMET, M-VACUOUS-SUCCESS, M-RETRODICTION-AS-PREDICTION, M-STALE-INSTRUMENT.

The three required rows come first. Each application to A9a is the study's own reading, and no one has reviewed it.

| misfit | the lesson (MISFITS.md) | what went wrong in draft 2 (the readers) | what in THIS mend stops it |
|---|---|---|---|
| M-READER-LEFT-OUT (:97) | name the reader, say kept or fresh, say what is dropped | the reader was in the type but not in the closure statement: `beat_sector_closed` holds with the reader deleted; `freshProj` was not a fresh reader | The reader theorem is on R with the reader traced, kept against fresh as its own channel, and a reader-free control that must come out the other way. What is dropped with the fresh reader is said on R: the coherence the kept reader erases at the beat. |
| M-LONE-READ-FOR-A-JOINT (:96) | show one thing alone cannot hold the quantity | content proved on labelled product eigenstates; per walker N = 2, 3 was N copies of N = 1; (fourth reader) the reader theorems themselves had no travel, so the beat was one rotation by `3θ` | Content on sector states (`walker_sector_record`: the multiset of the set; `site_sector_record`: the sum). The labelled theorems are named controls. Mend 2: the reader theorems are staked again on the walk's cell with the walk's travel between the reads (`*_kept_not_divisible_walk`, N = 2, 3), where occupants meet at a site reader and leave it (`walk_meets_and_separates`). The stake says plainly that the per-walker beat is a product over occupants for every travel, so per walker READER cannot see a meeting, and the set is read per walker in CONTENT and JOINT. Mend 3 (fifth reader): that admission is a staked statement (`walker_walk_is_lone`) and is in the answers (READER-W's answers are "(lone, repeated)"); per site the set is read against the lone walker carried with private readers (`site_walk_not_lone`), with N = 1 an instance at the same `A`. |
| M-JOINT-NOT-MEASURED (:98) | measure the joint, not reads one at a time | the joint of the readers was assumed to factor; (fourth reader) mend 1's joint theorem was already proved, read by no rule, with no failing branch and no plant, and its "pair" was a separate walk, not a marginal | Mend 2: the rule JOINT. On the walk's cell with the walk's travel, N = 3, per walker and per site: two sector states whose pair marginals (of the triple's own state) agree, and whose triple reader record after the kept beat differs (`walker_joint_triple_sees`, `site_joint_triple_sees`). Each answer can come true (TRIPLE-SEES per placement, PAIRS-SUFFICE, PARTIAL), with a control (`joint_noread_blind`) and a plant the gate convicts (P-JT). `site_pairs_blind_triple_sees` and `walker_pairs_see` are labelled controls, no longer the discharge. Mend 3 (fifth reader): a site-degenerate read made both JOINT statements false for a reason that is not the walk, so JOINT is staked per class of read operator, and the site-degenerate read is JOINT's control with the reader active (`joint_siteOnly_blind`); `pairMargW` dropped as implied; P-JT tied to the operator for the class `spin` per walker (`walker_spin_record_patterns`). The analogue is CIRISOntology `Core/Third.lean` `pairwise_blind_to_parity` (:157) and `third_sees_parity` (:164), checked to exist there; not on the witness line because the audit resolves witnesses in this repository only. |
| M-CONTROL-CANNOT-FAIL | a control with no failing outcome cannot fail | SIGN's branches and READER's closure branches could not fire; (fourth reader) NOT-DECIDED was read before CONTROL-BROKEN and could hide it | SIGN is now a structural theorem, not a rule. READER's branches turn on statements that can fail, beside a control (`plant_H2_convicted`, proved: the control's claim fails with the reader active). CONTROL-BROKEN is read before NOT-DECIDED in every rule. |
| M-VACUOUS-SUCCESS | true of nothing reads as true | closure by symmetry read as a reader result | Symmetry lemmas are labelled STRUCTURAL and decide no branch. |
| M-BOUND-HYPOTHESIS-UNMET | citing a theorem is not meeting its hypotheses | `fresh_not_closed` assumed `A² = 1` against `:124`'s `A² = P_on`; (fifth reader) the walk statements took every `A`, and the record's `A` was not constructed; L-FINE-EXCL's bound was called forced for both signs | `readOne` is the dilation for `A³ = A`; the still-regime theorems state `A` diagonal `±1` as their regime; the walk statements are at constructed classes (`classA`: `spin`, `walkOn = P_0 ⊗ s_n`, `walkAll = 1 ⊗ s_n`); the bound is for the minus sector only. |
| M-REGIME | every number carries its regime | the per-site content rested on `π/12` per occupant unsaid | `site_sector_record` at every `θ`; the reader theorems state their regime in the signature. |
| M-SPINE-UNREAD | do not test what the spine proves | — | At N = 1 the reader theorem is ReadStack's kept/fresh on R, said as such (section 10). |
| M-ABSENCE-CLAIMED-OF-A-STRUCTURE | a structural choice described as no input | "not found" asserted of a search that could not find a sign | The sign search is scoped to passive relabelling and the permutation travel (section 4). |
| M-INSTRUMENT-NOT-THE-STATEMENT | the instrument is not the statement | the multi-word rows and the pair ports read as state sizes | Multi-word rows formula-only; ports counted, not tied to `Ports`. |
| M-PLANT-SECTOR, M-PLANT-OBS | a plant must be nonzero where its gate reads | P-G2 on an audit that cannot see the draft | P-G2 runs `print_axioms.sh` on the draft; every plant names what it is nonzero in. |
| M-NONBIJECTIVE-STEP | a step must be a bijection | — | The travel is a permutation `e` of the modes, lifted `e × id`. |
| M-RETRODICTION-AS-PREDICTION | a forecast with the result in view is not a prediction | — | Section 10. |
| M-SCREEN-SCOPE-UNSTATED, M-STALE-STANDING-VIEW, M-FOREIGN-DOMAIN-CORROBORATION, M-VALIDATED-NOT-WIRED, M-STALE-INSTRUMENT | scope every search; no foreign corroboration; no stale instrument | — | Searches are scoped (sections 4, 12). No other field is stood on. No kernel is used. |

Considered and judged not to apply: M-BARE-CHARGE (no charged state read); M-HOMOG, M-VOLUME-SCALE,
M-EXTRAPOLATED-HOLE (no lattice size, no extrapolation); M-BAR-FROM-THE-READ (every comparison EXACT); M-PARITY-PROTECT,
M-LOOP-BLIND, M-GAUGE-LAUNDER, M-BASE-RATE-OMITTED (no parity observable of the walk, no gauge quantity, no rate).

witness: `CIRISHolon.ReadStack.turn_step`, `CIRISHolon.ReadStack.kept_three_thirds`,
`CIRISHolon.ReadStack.fresh_three_thirds`, `CIRISHolon.ReadStack.fresh_two`, `CIRISHolon.ReadWidth.record_overlap`,
`CIRISHolon.RelationalEndToEnd.closure_iff`, `CIRISHolon.RelationalEndToEnd.six_pulse_geometry`,
`CIRISHolon.RelationalEndToEnd.frame_boundary_schedule_one_class`,
`CIRISHolon.RelationalEndToEnd.stationary_mixing_requires_distinct_reductions`,
`CIRISHolon.RelationalEndToEnd.rank_one_no_CP`, `CIRISHolon.ContactDensity.collective_contact`,
`CIRISHolon.ContactDensity.triple_invisible`, `CIRISHolon.ContactEndToEnd.port_count`,
`CIRISHolon.ForcedThree.classPlace_injective`, `CIRISHolon.Ripples.pauli_cap`,
`CIRISHolon.Antiparticle.dilatedRead_eq_kraus`.

## 12. Taken as generated, for the strengthening pass (and what is stood on)

Built here and stood on, with statements taken as generated and not re-checked: ReadStack, ReadWidth,
RelationalEndToEnd, ContactDensity, ContactEndToEnd, ForcedThree, Ripples, Antiparticle. The soundness table
`study/forward/found.a9a.local_state_2/SOUNDNESS.tsv` gives the build, the axioms and what each carries.

Taken as generated, not re-checked, each with its limit:

- `ONE_READ1_STAKE.md:92, :124` (sections 2 to 4, floor 4), `ReaderWalks.lean`, `ReadStack.lean`, `KeptLeak.lean`:
  the walk's `A = P_on s_n`, one for every occupant (Q3), with the colour axis `±(1,1,1)/sqrt 3` (MOVING-READ-1 G2,
  read from ONE_READ1 and not re-checked). `readOne` covers both `A² = 1` and `A² = P`; which the walk's cell uses,
  and how the axis meets the cell's hop axis, is not fixed on record (section 2, Q3 (ii)); the classes `walkOn`,
  `walkAll` are this stake's writing of the two forms on the cell, and `nAxis`'s `n·z = 1/sqrt 3` is its reading.
- `Antiparticle.dilatedRead_eq_kraus`: that `freshBeatW` is the fresh reader's channel.
- `ContactDensity.pairs` with ONE `s` for every occupant: a specialisation the record does not make.
- `ContactEndToEnd.lean:4-6`: "two walkers at fixed total momentum" (R4's reading).
- RCA-COLLECTIVE-1 `s1` (8.338), RCA-N-WALKER, RCA-CONTACT-TIER, RCA-CLUSTER, RRA-1: background only.
- Draft 1's refusal (`found.a9a.local_state.choice.redraft`), the author's summary.
- `MISFITS.md:96-98`, and the rule commit 42f53a55, which is not in this worktree's HEAD.

## 13. Not claimed

- No sign is claimed forced, and none is claimed excluded. On R1..R3 the sign is open by a theorem
  (`sector_closed_of_relabel`, which rests on the owed `sectorProj_idem`). The searches for a sign are scoped:
  passive relabelling and the record's permutation travel. R4 on `Ports`, a phase on the travel and the `2π` turn are
  not searched.
- Not claimed: that the kept reader is needed in the state. That is the READER-W and READER-S rules' owed read; at N = 1 it is
  ReadStack's arithmetic on R, at N = 2, 3 it is forecast on paper only.
- Not claimed: that either placement is the walk's. Both have operators and closure lemmas written; which one the
  walk uses is owed (the walk's beat read with a reader at a site against one carried by the walker).
- Not claimed: that the closure lemmas `beat_sector_closed`, `siteBeat_sector_closed` say anything about the reader.
  They hold with the reader deleted.
- Not claimed: that the multi-word rows of the table are sizes of a typed state space; they are the formula.
- Not claimed: that `table_pair_ports` is a theorem on `ContactEndToEnd.Ports`; it is counted.
- Not claimed: that `fresh_beat_N` is cell content; it is arithmetic.
- Not claimed: that the per-site content holds at the walk's cell; it is stated at one fine site (L-SITE-CONTENT).
- Not claimed: anything at the fine cell in the minus sector at N = 2, 3 from the still-regime reader theorems
  (L-FINE-EXCL: R there is one state or none).
- Not claimed: that the per-walker READER registers a meeting of two occupants; the per-walker beat is a product over
  occupants for every travel (section 2; `walker_walk_is_lone`, owed). READER-W's answers are the lone walker's,
  repeated, and decide nothing about the set. What the per-walker readers hold of the set is CONTENT's and JOINT's.
- Not claimed (mend 3): that any of `spin`, `walkOn`, `walkAll` is the walk's read on this cell (Q3 (ii)); that the
  site-degenerate read is the walk's (it is a control); that `pairMargW` adds anything (it is implied by `pairMargR`
  and dropped); that per walker at the class `spin` JOINT uses the travel or any coherence (it reads `ρ`'s diagonal,
  a classical record of the spin patterns, `walker_spin_record_patterns`); that P-JT covers JOINT per site or at
  `walkOn`, `walkAll` (it does not; those parts read NOT-READ until a plant is staked); that the gates are runnable
  now (G3 in part, G4 and G5 are NOT RUNNABLE, section 7). The fine cell's plus sector at N = 2, 3 IS staked.
- Not claimed (mend 4): that any class of read operator is established as the walk's; the classes are the stake's
  writing of the record's form, and Q3 (ii) selects.
- Not claimed (mend 4): that the walk's occupants meet at once. What `site_walk_not_lone` tests is SHARED readers
  (the sharing); simultaneity of the meeting is not tested by any staked statement, because every mode visits every
  site once a beat and diagonal reads commute. What would test it: a read that does not commute from occupant to
  occupant or frame to frame, or the encounter itself (A9b).
- Not claimed (mend 4): that JOINT per walker at the class `spin` is a result about the set; it reads `ρ`'s diagonal
  and is classical, a control-like reading.
- Not claimed (mend 4): that `walkOn` per site has three live readers; the readers at sites 1 and 2 are inert there.
- Not claimed (mend 4, inferred by this mend's author, of the same kind as the sixth reader's list, whose last lines
  were cut off in transit): that P-HSW, written at the control `aDeg`, covers any class's per-site kept instances;
  and that READER-W, READER-S or JOINT has any answer at mend 4 other than NOT-READ outside READER-W at `spin`
  (section 7, "Which plant covers which instance").
- Not claimed: that the triple holds something no pair holds, per walker or per site; that is JOINT's owed read.
  `walker_pairs_see` (pure patterns) and `site_pairs_blind_triple_sees` (separate walks) are labelled controls and
  decide no branch.
- Not claimed: that the walk's travel is the walk's whole step. `walkTravel` is the conditional shift on three sites
  in a ring, a permutation of modes; the free step's other parts (`StraightLine.Step1`, `Drive.shiftFn`) are taken
  as generated.
- Not claimed: anything about a variable number of occupants in a cell; `N` is fixed.
- Nothing about the encounter's form, its charge dependence, or the term at occupancy 3 and above (A9b's).
- Not claimed: that any kernel runs this space.
- Not claimed: that CI has checked anything. The draft elaborated here, outside CI's target.
- Not stood on: the kernels behind rca_n_walker, rca_cluster and rca_collective1 ("changed").
- Not stood on: `kernel_relational_simd.wasm` as named by the RRA-1 and EFFECTIVE-CONE-1 reports ("unchecked"), nor
  the red leg steelman.l83 (the finite-density reads on that kernel, 44, 131, 135): it lies outside A9a's edges (no
  kernel, no finite density), and nothing here rests on it.
- Not stood on: the three reviewers' reports on draft 1 ("missing").
- Not stood on: brief `fields/nature/holon/brief/M4/A9a.md` and `A9b.md` in CIRISStudy ("missing").
- Not stood on: `conformance.water_observatory.rung2_a2.s3_2` ("disputed").
- Not stood on: `Paid0.kept_reader_only` and siblings on branch lean/pay-owed (6530b775), not merged here.
- Not stood on: HAND-CARRIER-1 read 1 (B4a's), unreviewed.

## 14. What each open choice gives A9b

Every row that ties a sign to an index rule ("minus" = exclusion, "plus" = multiset) is CONDITIONAL on
`sector_rank_minus` and `sector_rank_plus`, which are owed. `N` is fixed here: A9b must write the cell's space as a sum
over occupancies (or show the occupancy conserved by its encounter), and the table gives each summand.

| open choice | A9b's pair generator acts on (fine cell, at coincidence) | lone walker | the occupancy-3 term |
|---|---|---|---|
| minus (exclusion), no reader in the state | 1 amplitude for a pair of one word, 4 for two words | one walker (N = 1 rows agree) | one word: void at the fine cell, 20 states at the walk's cell |
| minus, per walker, Q1 (a) | 6 for one word, 16 for two | 4 states (mode x reader) | one word: 4 at the fine cell, 220 at the walk's cell |
| minus, per walker, Q1 (b) | 4 for one word | 4 | one word: void at the fine cell, 160 at the walk's cell |
| minus, per site | 2 for one word, 8 for two | 4 | one word: void at the fine cell, 160 at the walk's cell; the site record holds the sum (`site_sector_record`) |
| plus (multiset) | 3 / 6 / 10 for one word under none / site / walker | as above | live at every cell: 4 / 8 / 20 (fine), 56 / 448 / 364 (walk's) |
| labelled (no sign) | 4 / 8 / 16 | as above | live: 8 / 16 / 64 (fine), 216 / 1728 / 1728 (walk's); `pauli_cap`'s hypothesis is false of it |
| READER-W answer (at the class Q3 selects) | KEPT-NEEDED-PER-WALKER (lone, repeated): A9b's per-walker state carries each occupant's reader, as the lone walker's does; it is no statement about the set; under the PARTIAL answer, only in the instances proved | | |
| READER-S answer (at the class Q3 selects) | KEPT-NEEDED-SET: A9b's encounter must act on the state with the shared site readers in it, and the set's description is not N lone walkers'; KEPT-NEEDED-LONE-ONLY: the readers are needed, and on this cell A9b may treat them as private to each occupant; SET-SEEN-DIVISIBLE: the sharing changes R and R closes without the readers; under KEPT-PARTIAL, only in the instances proved | | |
| JOINT answer (at the class Q3 selects) | if TRIPLE-SEES for a placement, A9b's occupancy-3 term must act on the triple's state and cannot be written from pair terms alone for that placement; under PAIRS-SUFFICE, A9b may write it from pairs on this cell; a part read NOT-READ for want of a plant gives A9b nothing | | |
| named limits | L-FINE-EXCL: in the minus sector, still-regime reader results at the fine cell only where `N + 1 ≤ card M`; in the plus sector, at the fine cell for N = 1, 2, 3; L-SITE-CONTENT: the per-site sum record only at one fine site, no travel | | |
| the site-degenerate read | a read that depends on the site only leaves R unchanged and the readers blind on the walk's cell (`siteOnly_kept_fixes_R`, `joint_siteOnly_blind`): A9b may not use such a read to carry the set's history | | |
| a ruling for `walkOn` or `walkAll` (mend 4) | until the missing plants are amended in, A9b gets no JOINT result and no sharing result, and no READER-W result either (READER-W at those classes has no plant, section 7); it does get CONTENT (stated without a class, still regime). Once the plants are in, READER-W there gives the lone walker's result, repeated | | |
| Q1, Q2, Q3 unruled | A9b is written for every survivor, or waits on the research lead's ruling; under Q3 = no, A9b gets nothing from READER-W, READER-S, CONTENT or JOINT | | |

A9b's encounter must commute with relabelling (R3, in the two-body form `pairEncW` at least) on whatever space is
chosen. If it does not, no sector is closed, and the space of this stake cannot carry it.

## 15. Step 4: each hole, and its mend

Readers 1, 2 and 3 (step 4, 2026-12-19), holes marked blocking first. "Mended" means the stake and the Lean draft
changed; every new statement elaborated before it was staked.

| hole (reader) | mend |
|---|---|
| READER's closure does not test the reader (1, 2, 3) | Reader theorem restated on one retained view R, kept per walker / per site against the fresh channel, with reader-free controls (`walker_kept_not_divisible`, `site_kept_not_divisible`, `*_noread_divisible`). `beat_sector_closed` labelled structural and removed from the branches. |
| `fresh_not_closed` is not a fresh reader (1, 3) | Removed with `freshProj`. Fresh is its own channel (`freshBeatW`, `freshBeatS`) on the same R. FRESH-CLOSED dropped: on R the fresh channel is divisible by definition. |
| SIGN has one reachable answer (1, 2, 3) | SIGN is no longer a rule: `sector_closed_of_relabel` proves it structural; `active_exchange_eq_swap` covers the active exchange by the record's travel. The search is scoped. "The record's read is not one A" goes to the research lead as Q3, with its consequence. |
| OCC3's reader split is a Q1 confound (1, 3) | `ExclModeIdx`, `card_exclMode`, `table_readingB`; OCC3 read under (a) and (b), expected answers differ and are both stated. |
| OCC3 answers overlap (1, 3) | Branches made exclusive; SPLIT-BOTH read first; SPLIT-BY-RULE-ONLY added. |
| per-site operator and closure not staked (1, 2, 3) | `siteReadOne`, `siteFrameRead`, `siteLift`, `siteBeatMat`, `relabelS`, `sectorProjS`, `siteBeat_sector_closed`, `site_kept_not_divisible`, all elaborated; "both closed on paper" struck. |
| content on labelled states, not states of the set (2, 3) | `walker_sector_record`, `site_sector_record` on sector states; labelled theorems renamed controls. On configurations the minus sector forbids, `hfg` excludes them (a vanishing sector state). |
| joint of per-walker readers assumed to factor (2) | `walker_pairs_see` and `site_pairs_blind_triple_sees`; Third.lean cited (not on the witness line, reason in section 11). |
| content beat and closure beat differ (2) | The content theorems now use the same `beat` / `siteBeatMat` operators, with no travel as their stated regime. |
| `readOne` wrong for `A² = P` (3) | `readOne` is the dilation for `A³ = A`. |
| per-walker N = 2, 3 a lone read repeated (1) | Named as controls; set-level content is `walker_sector_record`. |
| per-site content confounded with the turn (1) | `site_sector_record` at every `θ`; the `-1` reported as a phase. |
| travel can write the reader (1, 2) | Travel typed `e : M ≃ M`, lifted `e × id_Bool`; plant P-Q. |
| `table_pair_ports` is arithmetic (1) | Marked counted, not tied to `Ports`; R4 owed. |
| P-G2 cannot run (1, 2) | `print_axioms.sh` added and run on the draft: 20 `sorryAx` of 63. |
| G5 author gets headers only (1) | Section 8 gives the definitions in words. |
| fixed N (1) | Named as an edge; the sum over occupancies handed to A9b. |
| G1 needs a push (1) | G1-local gates, G1-CI confirms. |
| MODES unreachable (1) | MODES is a stated structural choice, not a rule. |
| cost lines disagree (1, 3) | One measured range, from this mend's logs. |
| `fresh_beat_N` overclaimed (2, 3) | Relabelled arithmetic only. |
| multi-word rows formula-only; none column untyped (2, 3) | Multi-word rows marked formula-only; `CellIdxNone`, `card_cellNone_oneWord`. Row 1's "2^N" reworded. |
| R3's one `s` is a choice; not two-body (3) | Said, and taken as generated; `pairEncW`, `pairEncW_relabel`, `labelPair_not_relabel` added. |
| second instrument's box and cost (3) | Multi-word box restricted to the fine cell; largest side 1,728; pilot timing is a freeze precondition. |
| section 14 sign-to-count unconditional; one travel (3) | Section 14 marked conditional on `sector_rank_*`; the beat has `e1 e2 e3`. |
| red leg steelman.l83 not addressed (3) | Section 13: outside A9a's edges, not stood on. |
| reader 3's check of the numbers | Kept: no number was wrong; the "seen" marks stay. |

## 16. What the fourth reader's holes changed (mend 1 to mend 2)

A fourth reader, independent of the first three, read mend 1 (3599a31c) and said "fix first". Each hole and its mend.
Every new statement elaborated before it was staked: `lake env lean CIRISHolon/LocalStateDraft.lean` exit 0, 0
errors, 26 `sorry` (19 of mend 1 and 7 new owed statements); `print_axioms.sh`: 27 of 77 print `sorryAx`.

| hole (fourth reader) | mend |
|---|---|
| 1. The reader theorems have no travel, so the beat is one rotation by `3θ` and per walker at N = 2, 3 is N copies of N = 1 | Both taken. New owed `walker_kept_not_divisible_walk` and `site_kept_not_divisible_walk`, N = 2, 3, on the walk's cell with the walk's travel `walkTravel` (the conditional shift on three sites, a permutation of modes) between the reads; `walk_meets_and_separates` (proved) shows occupants meet at one site and separate within the beat. READER reads both regimes. The stake also says plainly (section 2) that the per-walker beat is a product over occupants for every travel, so per walker READER cannot see a meeting; what that leaves undecided about the set is named in section 13, and the set is read per walker in CONTENT and JOINT. |
| 2. `N + 1 ≤ card M` excludes the fine cell under exclusion at N = 2, 3; the per-site theorem is at `V = Unit` | The walk-regime theorems are on the walk's cell, 6 modes and three site readers (`V = Fin 3`), with no bound on the modes. The bound stays on the still-regime theorems, with its reason: at the fine cell under exclusion R in the sector is one state (N = 2) or none (N = 3), so the theorem would be false, not unproved. Named limits L-FINE-EXCL and L-SITE-CONTENT (section 2), in section 13 and in section 14 with what A9b may assume. |
| 3. The joint is in name only: proved already, read by no rule, no failing branch, no plant, its pair a separate walk, per site only | The rule JOINT (stake block, section 5): `walker_joint_triple_sees`, `site_joint_triple_sees` (owed), on the walk's cell with travel, N = 3, both signs; the pairs are marginals of the triple's own state (`pairMargR`; per walker also after the kept beat, `pairMargW`), the record is the triple's reader record (`readersW`, `readersS`). Answers TRIPLE-SEES per placement or both, PARTIAL, PAIRS-SUFFICE, each reachable; control `joint_noread_blind`; plant P-JT convicted by `plant_JT_convicted` and guard block 5. The mend-1 theorems are labelled controls and no longer discharge M-JOINT-NOT-MEASURED. |
| 4. Form: no branch for an added hypothesis; none for a result at some N or one sector; NOT-DECIDED before CONTROL-BROKEN; OCC3's line said `expected:`; Q3 not on READER's answer line | Every rule reads per instance (one `N`, one sign); an instance proved only with an added hypothesis counts NOT DECIDED with the hypothesis named; KEPT-NEEDED-PARTIAL, CONTENT-PARTIAL and JOINT-PARTIAL added; CONTROL-BROKEN read before NOT-DECIDED in READER, CONTENT and JOINT; `rule.OCC3.seen:`, and section 5 says OCC3 is a count already seen; READER's answer line carries "on one A for every occupant (Q3)". |
| 5. P-H and P-H2 only owed | Written now as negation theorems: `plant_H_convicted` (N = 1, 2, 3), `plant_H_convicted_N2_N3`, `plant_H2_convicted` (N = 2, 3, holding at `θ = 0` and failing at `π/12`), and the per-site `plant_HS_convicted` (N = 2, 3). They convict on the witness's coherence; the link to the operator is staked as owed statements (`walker_coherence_still`, `site_fresh_record`, with `site_sector_record`), and a refuted link makes G3 red. Not written: a plant on the walk regime in Lean, since no closed form is staked there; P-HW is owed to G5. |
| 6. A dense exact rank at side 1,728 extrapolated to about two hours and 5 to 8 GB | Method changed, box kept: sparse matrices; exact rank from `Q Q = N! Q` and the trace; sparse elimination over GF(2^31 − 1) and GF(10^9 + 7) as a check. Pilot `pilot_rank.mjs`: side 1,728, both sectors, 24 ms, ranks 364 and 220. R and JOINT are bounded by the sparsity count (section 7, G5), not timed. A G5 run past one hour is stopped and G5 is red. |

Kept from mend 1, with the reason: the still-regime theorems (they carry the N = 1 tie to ReadStack and the closed
forms the plants convict on); the content rule's theorems (the fourth reader raised nothing against them); OCC3's
answers (proved counts; only the label changed to `seen:`).

## 17. What the fifth reader's holes changed (mend 2 to mend 3)

A fifth reader, independent of the first four, typechecked mend 2 (52d52064: 0 errors, 26 owed) and said "fix first",
with seven holes. Each hole and its mend. Every new statement elaborated before it was staked: `lake env lean
CIRISHolon/LocalStateDraft.lean` exit 0, 0 errors, 31 `sorry`; `print_axioms.sh`: 34 of 87 print `sorryAx`.

| hole (fifth reader) | mend |
|---|---|
| 1. The walk statements quantify over every diagonal `±1` `a`, and a site-degenerate `a` (`+1` at site 0, `-1` at sites 1, 2, both spins) refutes both JOINT statements; the rules read an instance without its `a` | The counterexample HOLDS. Checked first, exactly: `a9a_local_state/degenerate_joint.mjs` (36 of 36 cases: N = 1, 2, 3, both placements, two rational turns exact and `π/12` in floating point; the beat sends every `f` to `\|f> ⊗ \|r>` with one `r`). Kept as owed theorems, the finding "for a site-degenerate read the joint is not seen": `joint_siteOnly_blind` and `siteOnly_kept_fixes_R`, with mend 2's JOINT shown false from it (`walker_joint_siteOnly_false`, `site_joint_siteOnly_false`, proved). It becomes a control with the reader active for JOINT and READER-S. Then the staking: the record's read operator was read from ONE_READ1 (:92, :124, floor 4), ReaderWalks, ReadStack, KeptLeak: `A = P_on s_n`, a function of the spin read along the colour axis `±(1,1,1)/sqrt 3`, times a function of the site (one class of sites), not of the word. The record does not fix it on the walk's cell (with or without `P_on`; every frame or once a beat; how the axis meets the one hop axis), so Q3 is sharpened (Q3 (ii)) and every walk statement is staked per class: `spin` (the paper's), `walkOn = P_0 ⊗ s_n`, `walkAll = 1 ⊗ s_n` (`AClass`, `classA`, `nAxis` in the draft). Each instance carries its class; READER-W, READER-S and JOINT answer once per class; the research lead's ruling selects the class that counts. The still-regime "every `a`" forms are kept, with the reason (no travel, no degenerate `a`). |
| 2. READER's answers overclaim per walker: the per-walker beat is a tensor power of the lone walker's | READER is split. READER-W's answers are named "(lone, repeated)" (KEPT-NEEDED-PER-WALKER (lone, repeated) and its PARTIAL and NOT-NEEDED forms), and the admission is a staked statement, `walker_walk_is_lone` (the set's kept per-walker beat on R is the lone walker's carried, `loneCarriedW`), a control whose refutation is CONTROL-BROKEN. Only READER-S, CONTENT and JOINT speak of the set. |
| 3. L-FINE-EXCL calls `N + 1 ≤ card M` forced, true for the minus sector only | The hypothesis is now `ε = minus → N + 1 ≤ card M` in `walker_kept_not_divisible` and `site_kept_not_divisible`. The plus sector at the fine cell (dimension 3 at N = 2, 4 at N = 3) is staked; section 2 and section 14 say what A9b may assume in each sector. |
| 4. No N = 1 control on the walk's cell, so the per-site walk theorem does not isolate the meeting | N = 1 is an instance of `site_kept_not_divisible_walk` (and of `walker_kept_not_divisible_walk`) at the same class. The meeting is its own statement, `site_walk_not_lone` (N = 2, 3, per class): the set's per-site kept beat against the lone walker's carried with private readers (`loneCarriedS`). READER-S answers by it: KEPT-NEEDED-SET, SET-SEEN-DIVISIBLE, KEPT-NEEDED-LONE-ONLY. On paper the class `spin` already separates kept from fresh at N = 1 per site, which is why the comparison is with the lone walker carried, not with fresh. |
| 5. `pairMargW` is implied by `pairMargR`; per walker JOINT reads only the diagonal; P-JT is on abstract weights | `pairMargW` dropped, with the reason in its place. JOINT is `JointSeesW`, `JointSeesS` at a class. The tie of P-JT to the operator is an owed statement named in G3, `walker_spin_record_patterns` (class `spin`, per walker: the triple's record is `ρ`'s spin-pattern weights carried by orthogonal records at `π/4`); it also states that there JOINT reads only `ρ`'s diagonal, a classical record that uses neither the travel nor any coherence, and JOINT's answer text says so. What P-JT shows and does not show is in G3. The reduction to the diagonal uses a diagonal `A`; it is not claimed at `walkOn`, `walkAll`. |
| 6. Gates not runnable; parts of the rules have no plant; sigcheck and enumerate not written | Section 7 opens with "Runnable or not": a gate whose instrument or plant is not written is NOT RUNNABLE and counts as red, so its rules read NOT-READ; the not-runnable gates and the three uncovered parts (the per-site meeting, JOINT per site, JOINT at `walkOn`, `walkAll`) are listed, those parts read NOT-READ until a plant is staked by amendment and convicts; P-HW is restaked at the class `spin` with its exact values and P-HSW is added (per-site kept against fresh at the site-degenerate read), both NOT RUNNABLE until G5. The order of work after the freeze is in section 7 and section 9. |
| 7. Q3 "no" leaves READER, CONTENT and JOINT without meaning | Said in the stake block, section 5 and Q3 (i): under Q3 = no, READER-W, READER-S, CONTENT and JOINT are not readable and return to the research lead, with nothing read; section 14 says A9b then gets nothing from them. |

Kept from mend 2, with the reason: the still-regime theorems and their plants (P-H, P-H2, P-HS; no hole was raised
against them, and no travel means no degenerate `a`); the content rule (still regime, one fine site); OCC3 (proved
counts, `seen:`); `walk_meets_and_separates`; the per-instance reading, CONTROL-BROKEN before NOT-DECIDED, the
PARTIAL answers; the joint table; R1 to R4; the second instrument's sparse method and box (largest side 1,728).

## 18. What the sixth reader's holes changed (mend 3 to mend 4)

A sixth reader, independent of the first five, read mend 3 (17e627a8) and said "fix first", with three blocking holes,
"all small text fixes", and points to carry. Each claim was checked before the text changed.

| hole (sixth reader) | checked | mend |
|---|---|---|
| 1. P-HSW's value is wrong: the fresh factor is `cos^2(2θ) = (7/25)^2 = 49/625 = 0.0784`, not `(4/5)^6 = 0.262` | NOT CONFIRMED for P-HSW's placement. `a9a_local_state/plant_values.mjs` computes the draft's `keptS` and `freshBeatS` exactly at `aDeg`, N = 1, `(4/5, 3/5)`: kept 1, fresh `4096/15625 = (4/5)^6`, the stated value. Per site the two branches are at different sites every frame (sites (1, 2), (2, 0), (0, 1)), so they turn different site readers, and a frame's overlap is `cos θ · cos θ = cos^2 θ`, independent of `a`. The reader's `cos^2 θ + a b sin^2 θ` is the overlap of one reader turned by both branches, which is the per-walker placement; the script gives `49/625` there, the reader's number. P-HW's `-11753/15625` and `343/15625` confirmed by the same script | Value kept; P-HSW's derivation written out in the plant table (different readers, overlap `cos^2 θ` a frame), with the per-walker `49/625` as a contrast; script committed |
| 2. A rule cannot answer "part NOT-READ, rest read": READER-S and JOINT need every instance PROVED or REFUTED, and no branch exists for an instance without a plant | Confirmed: the answers had no branch for it, and section 7 said "the rest of each rule is read" | In the stake block (each rule's quantity line) and in section 5 (a lead paragraph and each rule's NOT-READ line): a rule is NOT-READ at a class if any of its instances at that class lacks a plant that has convicted; it is read at the other classes. Section 7 gains the cover table "Which plant covers which instance". The later amendment only adds plants |
| 3. The list of uncovered parts is incomplete: P-HW is at `spin` only, so READER-W at `walkOn`, `walkAll` has no plant | Confirmed | Added to the NO PLANT parts (section 7, section 9, the order of work) |
| carry: `walkOn` reads only site 0 | Confirmed (`classA .walkOn` is 0 off site 0) | Section 2: readers at sites 1 and 2 inert under `walkOn`; not a control; not_claimed |
| carry: JOINT per walker at `spin` reads only the diagonal | Already said | Labelled control-like, not a result about the set (stake block, section 5, not_claimed) |
| carry: section 14 under `walkOn`, `walkAll` | Partly: under hole 3, READER-W there is NOT-READ too until a plant is amended in, so A9b gets CONTENT only, not READER-W (lone) | Section 14 row says so |
| carry: `site_walk_not_lone` tests shared readers, not simultaneity | Confirmed | "Meeting" renamed "sharing" where it named that result (stake block, sections 2, 3, 5, 9, 10, 14; the Lean docstrings of `loneCarriedS` and `site_walk_not_lone` and the file header; theorem name kept); not_claimed names what would test simultaneity |
| carry: G1's 0 `sorry` | Confirmed | Sections 3 and 7: NOT-DECIDED reachable only through "proved with an added hypothesis" |
| carry: Q2 read by no rule; Q1 (c) changes no OCC3 behaviour | Confirmed | Section 6: "no rule changes" for each |
| carry: not_claimed list | The reader's list was cut off in transit | Items added; two inferred by this mend's author are marked so |

Lean after mend 4 (three docstrings changed, no statement or body): `lake env lean CIRISHolon/LocalStateDraft.lean`
exit 0, 0 errors, 31 `sorry` (2026-12-19, 13 min 12 s wall, machine shared). `print_axioms.sh` not rerun: no
statement, body or proof changed, so the 34 of 87 of mend 3 stand.

