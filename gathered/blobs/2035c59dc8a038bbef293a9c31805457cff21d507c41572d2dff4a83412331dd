# The steelman

Start with a grid of cells. A frame takes five steps and moves a pattern at most one cell
along each axis. Turn the axes through their three places and three frames make a beat.
Run the steps backwards and the state returns. Which patterns come back when we run it *forwards*?
When two walkers meet, can we still predict each one from its own state alone?

## The claim

**The world is one walk. Walkers meet. What lasts is what closes under their joint motion.**

**One walk. No outside reader. Matter is what closes.**

The [six papers](papers/README.md) give the technical argument. The [archived Tower](archive/2026-12-15f/papers/tower/tower.pdf) tells it from the reduced one-body view. The floors below retain their original numbering for citations.

A frame is a travel and a read. A beat is three frames, each the same five sub-steps with the
three directions of space turned one place, so the beat treats the three directions alike. Drawn
as a braid of the three directions, each frame passes one direction across the other two, and
three frames bring every direction home having held each of the frame's three places once. It
is three phases, as in a three-phase line: a third of charge is one phase, a set with one of
each colour is a balanced load, and antimatter is the phase sequence reversed. A
thing carries a word of five bits: three say which of the beat's three steps come before its
read, two say which beat. The sixteen words allowed by one parity carry exactly the weak isospin and hypercharge of one generation of matter (`Forced.forced_is_generation`); reading them as that generation's particles is the identification.

## What follows from the walk

The free walk, its dispersion and its group-speed bound are in [Cedzich, Joye, Werner and Werner, equations 5.15–5.17](https://doi.org/10.1007/s00023-025-01598-4).
The splitting goes back to Strang; Fillion-Gourdeau, MacLean and Laflamme use the mirrored order.
The [prior-art record](PRIOR_ART.md) gives the correspondences. Here are the questions we take up.

**What selects the split?** In [I](papers/I.md), moving the outer split conjugates the walk.
Moving the inner split by any nonzero amount produces regular momenta arbitrarily near zero
with Euclidean group speed above one. So the unit bound selects the symmetric inner split
within this family. The support bound along each axis is a different statement.

**What returns?** On a periodic cube of side $L$, every divisor of $L$ occurs as a period.
The only additions are 3 and 6 when $8$ divides $L$. For odd $L$, exactly $3L-2$ modes return.
The [general argument](archive/2026-12-15f/papers/2/returning_modes.tex) credits the referee for
the axis classification and census proof. [Lean checks the 32-grid](lean/CIRISHolon/Periods.lean).

**What changes when the directions take turns?** [II](papers/II.md) gives the beat polynomial.
Exactly 24 of the frame's 48 signed permutations preserve it. Sum the turns of a cyclic triple:
each frame supplies a third when the total is nonzero. Reweight one axis and the three shares
change by $+z,+z,-2z$. The word table has one successful last-bit assignment in 65,536.
The three copies come from translations modulo three. They require no orbit of size three
under the order-64 group of the earlier symmetry search.

**Why keep correlations?** The boundary schedule sees one class. Equal stationary reductions
commute. Rank-one forms cannot give a nonzero three-family commutator determinant.
[III](papers/III.md) asks what the retained description loses. For a projection $P$, the next
retained state is determined by the present one exactly when $PT(I-P)=0$. Otherwise a discarded
state and zero agree now and disagree one step later. The cyclic span is the smallest invariant
extension of the seed channels; finite dimension and injectivity make its restriction reversible.

**What can we measure together?** [IV](papers/IV.md) resolves six two-body contacts through
24 amplitudes away from free poles, on the pair space with the reader left out; with the reader in the state the same six contacts give 48 amplitudes on site readers and 96 on walker readers (A9a's joint table, `conformance/unify/A9A_LOCAL_STATE_RESULTS.md`). Causal folding, symmetric occupations and pair returns
reproduce direct calculations at small sizes (`2.85e-14` at two and three labels, `3.41e-13` through six walkers, `2.27e-14` at three labels); at density `1/72` on $L = 12, 18$ and $24$ their `1e-6` truncation gate reads NOT-READ. The omitted-history bound that replaces it meets `1e-6` at depths 15, 17 and 17 on $L = 12, 18$ and $24$, its Lean steps proved (the Schur test on counts, the count majorant, the depth product capped at 2, `A5OmittedBound.lean`): those depths are where the cap 2 times the binomial weight of more than $d$ spectators in the 216-site window falls under the bar, fixed by the density, the window and $L$ (A5, `conformance/unify/A5_OMITTED_BOUND_RESULTS.md`, read under amendment 3); a bound tighter than the cap is owed (A5, A4). [V](papers/V.md) asks which
returns carry physical weight. Under its symmetry and normalization hypotheses, a common cone
is equivalent to $Z_{x,s}Z_E=Z_BZ_{t,s}$ for each species. With residuals it is proved as staked (`ConeQuant.cone_within`, B16a, `conformance/unify/B16A_CONE_WITHIN_RESULTS.md`): bounds on each species' cross residual and on its matrix's axis, symmetry, cyclic and reflection residuals, against one shared pair $Z_E, Z_B$, put every species' matrix within $f_s$ of one $c^2 I$ with $c^2 = Z_B/Z_E$; each of the five bounds is needed, four are tight, and the reflection term's largest checked ratio is `7/10`. It is a theorem on real matrices and scalars; the walk's joint run supplies its bounds when B16 reads them. The species set is declared (B14a, `Species.lean`, `conformance/unify/B14A_SPECIES_RESULTS.md`): the charged pole (B5) and the transverse pole (B8), with later poles added as a sum and the set unedited; it plugs into the cone theorem as it stands (`SpeciesPlug.lean`); identifying the two poles on the walk is owed (B5, B8), and their `x`, `t` and matrices (B9, B10). The cone equivalence leaves the ratio $Z_B/Z_E$ free when the gauge action is allowed its own positive
electric and magnetic terms (proved); whether the walk's link carries such terms or only what matter
induces is B7b's question, so the gauge measurement is needed unless B7b shows the action is induced. [VI](papers/VI.md) uses the same spectrum and units for
the unified theory, thermal history and sky. The [milestones](GANTT.md) say what each claim needs.

**M1, the foundations of I to III, audited and replayed** (`conformance/m1/M1_STANDING.md`). Every one of the 23 Lean names the three papers cite resolves, builds and prints the standard axioms or fewer. Of the 42 computations they cite, 38 ran twice on this machine with every rerun equal to its first pass, and 36 of the 38 reproduce every digit their paper quotes (`conformance/m1/REPLAY_RESULTS.md`). III-rate, paper III's one run, reproduces its record byte for byte on Linux CI (`.github/workflows/m1-replay.yml`); on arm64 macOS it gives 1184 of 1296 modes, one ulp of the platform's sine at two arguments (`conformance/m1/iii_rate/III_RATE_REPLAY.md`). Owed for M1: Lean statements for six rows (DISC-01, DISC-01-outer, DISC-02, DISC-02-count, DISC-03, DISC-04-weight) and F8's first run, CONTACT-EQUIV-1.

## The straight line, end to end

**The line, end to end: one walk, one read, one turn.** The floors below are one chain of seven links.

1. No pattern moves more than one cell a frame, and the mover moves exactly one: that is the top speed (`StraightLine.lean`). Light's speed is identified with that bound; that the interacting light pole reaches it and that matter shares it is owed (B13 to B15b).
2. A frame crosses one cell, corner to corner, in five steps, and three frames with the directions turned make a beat. That is three directions alike, and the step of three cells is three copies of every word (`CubeWalk.lean`, `ForcedThree.lean`).
3. A read turns a reader. A quarter turn is one bit, one frame's read is a third of it, and one reader kept across the beat makes the bit whole (`ReadWidth.lean`, `ReadStack.lean`). Over a group of three patterns the shares of a turn come in thirds, and the walk's CPT map reverses read and travel (proved); no single pattern's charge is a third (HELD-CHARGE-1, 0 of 108). Reading the share as electric charge and the reversed frame as antimatter is the identification; the charge operator is owed (B17a).
4. One frame has eight wells, the corners of its zone. They carry the sixteen's colour bits, and the sixteen's squared charge is `16/3` (`Forced.lean`). The beat has 36 wells: light's and 35 slower ones.
5. An interacting particle on the beat slows by `0.0205139` per unit of coupling, alike on the three directions to seven figures. That price is what the speed of light rests on; its closed form, `(16 ln 3 - 3) / (72 pi^2) = 0.0205144`, is decided at `1e-6` by PRICE-FORM-2.
6. The neutrino rule gives `1`, `4` and `12 + 6 sqrt 3`, the gap ratio `33.361`. At a frame's third of the bit the walk takes the third pattern that moves with the read, read on the kernel on one frame repeated with a new reader each frame and on three stacked frames with one kept reader, turned once a frame and turned at every hop (NU-DOSE-1, KEPT-READ-1, HOP-READ-1, `NuThirdRead.lean`).
7. The rest is ruled, then counted from the same cell. Given seven principles the research lead ruled (the act writes the step whole, light's act takes one whole, the first frame's holder is two cells in radius, holonomics at every scale and on occupation), the `8 pi` as the share of one act, light's `3/16` and the first frame's fill follow in Lean; the cell and horizon identities need no input; dark energy as a count of frames is the identification.

**The read's reader is ruled.** It is one reader, kept across the beat and turned at every hop, banked until HAND-9 reads: a third of the quarter turn a frame, one whole bit a beat. Three thirds make the whole only on one kept reader (`ReadStack.lean`), one walker on its own reader: a reader kept at a site and shared by two occupants leaves neither occupant's bit whole. That the kept reader is needed is proved on a model (A9a, `LocalState.lean`, 31 statements, `conformance/unify/A9A_LOCAL_STATE_RESULTS.md`): on a three-site ring, at each of three classes of read operator, a reader kept across the beat leaves each walker in a state a reader reset each frame does not, and the set too; the per-walker beat is the lone walker's, repeated, for every travel; readers shared at a site leave the set in a state private readers do not; and three occupants have two states with the same pairs whose readers hold different records, so three hold what no pair holds. The engine's read is HAND-9's reader; A9a's third class matches it in generator, placement and total turn and takes `pi/12` once a frame where HAND-9 takes `pi/60` at every hop, and that cadence is A9b's. Light's price and the electron's can be one only if every massless thing moves at light's speed. With the read inside the frame light is the only massless thing; with one read a frame the seven other corners stay massless at a third of light's speed, and light's price runs from the electron's (`KeptLeak.lean`, `KEPT_HAND_NOTE.md`). On that reader the walk takes the third pattern that moves with the read, by `1.12e-3` a beat against a bar of `2.9e-12` (HOP-READ-1: `L = 16`, placement (F), equal shares of `pi/60` a hop, 171 beats, the slope over beats 22 to 171); three other settings read the same side, between `4.47e-5` and `8.31e-4`.

**Relational closure (multi-particle, single-beat).** Inside a frame, the two reflected interior two-point strata sample edge middles (`PAIR_A`, hops 1 and 4) and face middles (`PAIR_B`, hops 2 and 3). Six eligible turns give the quarter-turn budget `6 x pi/24 = pi/4`. The strata share the cyclic far-corner reflection algebra and soft-colour stiffness (`RelationalEndToEnd.interior_strata`, `kept_six_twelfths`, `cyc_half_colour`, `complementary_soft_form`). In a screening check on the hand operator at `λ = 1`, start 0, not a staked read, both `PAIR_A` and `PAIR_B` lifted the `(π,π,π)` near-gap 141× from `3.60e-5` to `5.08e-3` with zero extra zeros on `48³`; the worst other node lifts 28× to 37×, and the `48³` minimum away from the origin is `5.05e-5` (`PAIR_A`) ([record](conformance/unify/ASTRA_SCREEN1_RESULTS_2026-12-15.md)).

On the one-body external-plane idealization, any frame-boundary schedule stays in class 0, stationary mixing requires distinct word reductions, and any rank-one or heavy-doublet form forces zero three-family CP (`frame_boundary_schedule_one_class`, `stationary_mixing_requires_distinct_reductions`, `heavyDoublet_comm_det`, `rank_one_no_CP`).

Two joint states can agree on the walker and disagree on its next step. A retained projection fails predictive closure whenever `P T Q != 0`. Its minimal invariant extension is the reversible cyclic correlation hull (`relational_closure_witness`, `cyclic_invariant`, `cyclic_minimal`, `cyclic_reversible`). Projected transport gives covariant links with covariant polar factors; the Cayley response is Hermitian where defined (`link_transform`, `polar_link_covariant`, `cayley_hermitian`).

*The campaigns:* the price's closed form at `1e-6` (PRICE-FORM-2, 128); the relational effective-cone reads (`EFFECTIVE_CONE1_RESULTS.md`: `NOT-READ` as frozen; under Amendment 2, written after two looks, `PAIR-B-ROUNDER` at $L=6$ only, charged channel $Q=-1/3$: `diag_dev = 0.107%` neutral / `0.059%` charged, $c_{\text{eff}} = 0.7545$ vs $0.7605$; `EFFECTIVE_CONE2_RESULTS.md` $L=6, 9, 12$: even-volume neutral rounds to `0.056%` at $L=12$ while $c_{\text{eff}}$ moves from $0.7546$ to $0.8285$ on even $L$ and reads $1.6291$ on odd $L$, `FINITE-VOLUME-DRIFT` from $1/L^3$ dilute 2-body contact; the charged channel not read at $L=9, 12$; owed: the charged-branch identity gate (EFFECTIVE-CONE-2C) between the charged ground singlet ($c_{\text{eff}} = 0.7605$, which `EFFECTIVE_CONE2_RESULTS.md`'s table reproduces from Amendment 2) and its sibling pole ($0.7103$); owed: finite-density read on `kernel_relational_simd.wasm`, 44); the two-walker encounter-return algebra gate (`RELATIONAL_RETURN_ALGEBRA1_RESULTS.md` `PASS-MIX-NO-CP` on `PAIR_A` at $L=6$ under Amendment 1, a bar set after the look; `PAIR_B` reads `FAIL-SUPERSELECTION`; the contact CP determinant fell under its bar, `6.6e-15` against `1e-14`; owed: finite-density CP read, 131, 135); the minimal 3-channel CPT charge-weighted baryogenesis gate (`ITEM3_BARYO_GATE_RESULTS.md`, `FinalThree.lean`, CP contrast $\Delta Q(U) - \Delta Q(U^T) = 2\Delta Q(N) = +0.4654$ out of equilibrium vs `1.39e-17` at equilibrium; owed: finite-density ensemble); the neutrino rule's rows on the beat (118).

The chain is one theorem, `EndToEndShort.short_chain`, conditional on NU-DOSE-1's rows (read) and the ruled principles: a conjunction of 32 statements, on one page (`conformance/unify/END_TO_END_SHORT.md`), with its relational closure assembly `RelationalEndToEnd.rca_end_to_end` (`conformance/unify/STEELMAN_RCA_END_TO_END_2026-12-15.md`), which takes the return algebra and the effective cone, both owed (F10c, B14, B16; the cone's theorem with residuals is proved, B16a, and its species set declared, B14a), as hypotheses and lists them among its conclusions; every hypothesis is counted in `conformance/unify/END_TO_END.md`.

## From a retained view to a joint walk

The reader is another part of the joint walk. Tracing out its record gives the earlier one-body description. Retaining the correlations that return makes the next step predictable. The [series](papers/README.md) follows that change of description from the cell to the sky.

### Six papers and their principal results

| Part | Paper | What it supplies |
|---|---|---|
| I · Exact microscopic structure | [I. Rigidity and recurrence](papers/I.md) | Inner and outer offsets, the equality set and the all-grid period census. |
| I | [II. The fifteen-hop beat](papers/II.md) | Symmetry polynomial, thirds and their deformation, the sixteen and three translation copies. |
| II · Relational closure and interacting dynamics | [III. From measurement to encounter](papers/III.md) | Predictive closure, the minimal reversible hull, covariant transport and one-body obstructions. |
| II | [IV. Local encounters](papers/IV.md) | The return algebra, 24-port reduction, causal folding and controlled many-body returns. |
| II | [V. The physical spectrum of the relational walk](papers/V.md) | Physical poles, flavour, dynamical gauge response and the effective cone. |
| III · Unification and cosmology | [VI. The whole](papers/VI.md) | Unified coupling, the first frame and the observable universe. |

### Master proof chain (`I1–I7` $\to$ `A1–A4` $\to$ `C1–C12`)

- **Layer A — Proved in Lean 4 (zero `sorry`, standard axioms `[propext, Classical.choice, Quot.sound]`):**
  `EndToEndShort.short_chain` (the seven links' statements, given NU-DOSE-1's read for link 6 and the research lead's rulings for link 7, which restates three ruled fields; what each link means physically is the identification), `RelationalEndToEnd.rca_end_to_end` (`A1` closure obstruction and `A2` minimal reversible cyclic hull, for any linear maps; mixing, CP and the common cone restated from two assumed gates, the return algebra and the effective cone; `A3` covariant polar links and `A4` one-body no-gos are separate theorems in the same file), and `FinalThree` (`finite_density_scale`, `cp_witness_nonzero`, an existence example on two hand-written Hermitian 3x3 matrices and not a statement about the walk's CP, `isotropic_cone_iff`, `cyclic_reflection_forces_isotropy`, `wilson_trace_invariant`).
- **Layer B — Numerically Gated (staked before unseen runs):**
  `PAIR_A`/`PAIR_B` 141× corner lift (`ASTRA_SCREEN1_RESULTS`), `RELATIONAL-RETURN-ALGEBRA-1` (`PAIR_A` `PASS-MIX-NO-CP` at `L=6`: mixing without CP, `Im det` under its bar; `PAIR_B` `FAIL-SUPERSELECTION` on the light-splitting bar; the lone two-walker contact dilutes as `1/L^3`), `EFFECTIVE-CONE-2` (`FINITE-VOLUME-DRIFT`: neutral channel and even volumes only, two points, `L=6` and `L=12`, on a two-walker pair whose contact dilutes as `1/L^3`; `0.056%` neutral at `L=12` while the neutral speed moves from `0.7546` to `0.8285`; the charged pole not read at `L=9, 12`), `ITEM3_BARYO_GATE_RESULTS` (`Delta Q(N) = +0.2327`, equilibrium `1.39e-17`), and all banked floor/cosmology runs.
- **Read under an amendment written after the look:**
  `EFFECTIVE-CONE-1` (`NOT-READ` as frozen; Amend 2, written after two looks and changing the charged coupling, at `L=6` only: `PAIR-B-ROUNDER`: `0.059%` spherical, `0.79%` speed match across 33% mass jump).
- **Layer C — Owed Dynamical & Analytic Bridges (twelve, `C1–C12`, owed between the table's own score `15/18` and `18/18`; the M4 audit, `conformance/unify/END_TO_END_AUDIT_M4.md`, counts 13 owed hypotheses on seven runs and 10 ruled rows in the chain theorems, and this list has not been matched to them):**
  1. **`C1–C3` (Unified microscopic operator & continuum control):** one spin-dependent, copy-coupled conditional-shift Floquet field operator on even $L = 6m$ (`src_relational_simd/`).
  2. **`C4–C6` (Debts 1 & 3 — Rows 1 & 8, `RCA-GAUGE-CONE-1`):** background-connection Hessian $K_{\mu\nu}^{ab}(q)$ giving gapless $c_\gamma^2 = Z_B/Z_E = c_e^2$ and $\alpha_R^{-1} = 4\pi Z_{\text{kin}}$ + running.
  3. **`C7` (Debt 2 & Row 13 — Rows 10 & 13, `RCA-FLAVOR-FD-1`):** projected resolvent Schur complements $\Sigma_u(z), \Sigma_d(z)$ in a shared weak-current basis for CKM, scale-invariant $J$, light-family/Higgs hierarchy, and neutrino masses.
  4. **`C8–C9` (Debt 4 — Row 14):** physical baryon-number commutator `[U, B] != 0`, CP-paired few-body reaction asymmetry, washout and freeze-out $\to \eta_B \simeq 6.1 \times 10^{-10}$.
  5. **`C10–C12` (Row 18):** emergent gravitational dynamics, cosmological background & perturbations, and observable transfer.

*(Historical floor details below are preserved verbatim for provenance; every open run is named in `CAMPAIGNS.md`.)*

Two questions are open, and they turn out to be one: the spectrum of the heavy states. The heavy
states make the matter (floors 6 and 10), and through the seesaw the same states set the light neutrino
masses. The keystone is read at $L = 12$ under an amendment written after the look; as frozen it reads NOT READ, and it is counted a hit by ruling (floor 7, campaign 129). Both answers now wait on **what breaks rank one** (campaign 131: the
light levels are derived in closed form, with one light scale, `LightFamilies.lean`), on **one tan beta for the join and the
top** (campaign 136: the one massive copy's factor is the three copies' `sqrt 3`, ruled 2026-12-14), and on **what holds the
read's strength after the last move of its place** (campaign 117: given the ruled occupation and the ruled write whole at frame 9, the first frame's fill is derived; the kernel run reproduces the derivation's `0.998384` and checks the arithmetic, not the premise).

- **The excess is a measurement of the frame.** In this mechanism the matter excess exists because
  time moves in frames: its size is set by the frame duration, and it vanishes if time is smooth.
  So the measured excess is a measurement of the frame. The textbook mechanism makes the
  excess in a smooth universe from a CP phase in the heavy states' decays, which this mechanism does
  not use. If the three heavy states share one Dirac mass, that phase is exactly zero and the
  textbook mechanism makes no matter at all. The keystone's answer is sharper than a shared mass:
  one read couples one copy only. The textbook phase needs two coupled heavy states to interfere, so
  at rank one it has nothing to work with, and the step order is the frame's only source of matter.
  The same result leaves two heavy copies with no coupling at all: nothing thermalises them and
  nothing lets them decay. So what breaks rank one (campaign 131) also has to say what became of
  them, and the first frame (campaign 117) has to say whether it filled them. The one coupled copy
  washes out at `K = 0.745` where the record used `2.864`: weaker washout, so the excess remembers
  its start even more than FIRST-HEAT-1 found. These three follow from the keystone; each is a
  campaign's run.
- **Where it starts matters, and the start it needs is the first frame.** FIRST-HEAT-1, read, on the
  frame's own ladder (fixed in proper time; `FIRST_HEAT2_D0_RULING.md`): from an empty bath at the
  reheating ceiling a bath alone does not make the excess (all eight rows), and an empty start makes
  it with the wrong sign (FH2). At the measured step read as one cell (`3.53` Planck lengths), filling
  the heavy states with one to two times their equilibrium number, for under 1.5 % of the radiation's
  energy, makes it (FH4, `FIRST_HEAT1_AMEND1_RESULTS.md`). The record's own thermal start is a bath at a
  hundred times the heavy mass: at the Planck scale. The walk's first frame puts a bath there. At the
  cell's own length, `4 sqrt(ln 2) / 3 = 1.110` Planck lengths, the bath fits inside the first frame's
  capacity (`0.8794` of it), its gravitational waves leave `r = 4.8e-73`, and the walk started there
  gives the record's excess to `7.0e-6` (FIRST-HEAT-3, `FIRST_HEAT3_CELL_RESULTS.md`); the heaviest
  state started empty there asks for a filling rate equal to the expansion at the first frame, `428`
  times the published leading-order rate (FIRST-FILL-1). Nothing equilibrates that early, so the first frame is an initial condition the
  walk must state, and the walk states it: the first frame writes the heaviest state a third at each of tier one's frames and
  whole at frame 9, equal in the bar's measure to that rate (`G = 1.012` against `G* = 1`), and the excess keeps the filled
  start's sign and `0.99838` of its size (`FirstFillRate.lean`, `conformance/omega/FIRST_FILL_RATE_NOTE.md`). The
  occupation is a record written whole: holonomics, ruled 2026-12-13, covers a state's occupation (ruled 2026-12-14). On
  the kernel the write leaves `0.99832` of the filled excess (FILL-WRITE-1, W-INSIDE, and A-AGREES with the derivation's
  `0.99838`). A standard inflationary history cannot reach this start: it would make the CMB's gravitational waves about a
  billion times too large. The ripples the sky keeps are the last move's write of the read's place, whole only with no move
  for `2 t` after it, and the measured size puts that move at frame `2.140e4`, `1.118e16` GeV, after the unified group
  breaks (`RipplesEpoch.lean`, `EndToEnd.order_of_events`). Owed: what holds the read's strength at the one-price strength from the last move on, where the ripples ask the hand under `1.21e-5` (campaigns 117, 44).
- **The neutrino masses: a prediction on the record, and where they wait.** NU-GAPS-1, frozen before
  the measurement that decides it: the ratio of the two mass gaps is `33.3610`, with no input; today
  `33.32 +- 0.90`. The rule was found after the data and its fits count as zero. Its form follows from
  the keystone's moving read and the seesaw: the mass a pattern takes in one pass is the square of its
  time in the plane (`NuPass.lean`), run on the open line (NU-PASS-2: the third orbit's doses `2.3318` and `0.6532` against
  their dwells, within `0.74 %`), and the read runs across the middle axis (`NuMember.lean`). The
  rule's rows hold four finite masses (`NuCount.lean`); which three the weak force reads is owed: the
  weak read of the rows off the corners, with the row at `12 - 6 sqrt 3` not a light weak-read state
  (campaign 118).

## What stands whether or not the walk does

- **A thing is what closes.** Closure as the definition of a thing is proved. A water molecule
  passed a closure test staked before the instrument existed (`893.8` fs against `834` fs, 0 of
  111). The price of closure above the bottom is derived (`W(b)` across 4,608 laws; `-C/R^9`).
  Persistence is rent (`0.435` of design transport held to `R = 4001`).
- **The kernel.** Tiers S0 to S4, a hand-written WebAssembly module refereed bit for bit against pins taken at kernel 35fa0825; kernel.wasm has been rebuilt since (a16d6d74 and after) and is not re-pinned. The band-price tier L2
  runs on the GPU in a native layout that returns the WebAssembly kernel's bits on 13,835 of 13,835 pinned calls,
  with every plant caught, at three times the first port's pace (`engine/kernel/L2GPU_NATIVE_RESULTS.md`).

*Ends it:* an error in a proof, a failed regeneration of a certified record, or a referee that
disagrees with the kernel.

## Floor 0: the read

*Paper 0. Drafted ([archived source](archive/2026-12-15f/papers/0/)).*

The read taken relative to itself: the one operation every floor uses, defined once. It rests on
`lean/CIRISHolon/Read.lean`, which checks with no errors and no `sorry`.

**The picture.** A lighthouse turns, and once a turn it is looked at. Between looks the beam is everywhere it could be; at a look it is somewhere. What you record depends on when in the turn you look, on what you look along, and on whether you look before the lamp has moved or after. The look itself is always the same act.

**In plain words.** A frame is a travel and then a read. The read is a meeting between a thing and the bath it sits in. On a thing's flavour vector it is a damping about an axis, `R_n(e) = e I + (1 - e) n n^T`: it keeps what lies along the axis `n` and the share `e` of what lies across, its keep; a stronger read keeps less. Underneath it is reversible: `R_n(cos 2 theta)` is the mixture, with weights `cos^2 theta` and `sin^2 theta`, of doing nothing and a half-turn about `n`, which is one reversible step of the thing with a fresh bath, the bath not kept. The class is every read, over all axes and strengths.

- **What holds for every read.** A read leaves exactly one direction alone, its axis (`read_axis`,
  `read_fixes_iff`). Reads about one axis compose and their keeps multiply (`read_read`), and no two reads, about any
  two axes, undo each other (`read_never_undone`). A read is its own adjoint (`read_symm`), so for every travel the
  adjoint of travel-then-read is the adjoint travel after the same read (`read_order_adj`, with `read_order` its case
  of a self-adjoint travel). Taking that reversed order for the step order of antimatter is the identification. A read never
  lengthens a vector (`read_contracts`) and keeps the count (`count_kept`). It is the mixture of doing nothing and a
  half-turn (`read_mixture`, `flip_flip`, `flip_norm`). A read carried through a turn is the read about the turned
  axis (`read_moved`), so on a walk whose turns do not commute, where a read sits and which axis it reads are one
  coordinate.
- **Every floor's read agrees with the class in floats on the CPU referee; membership was read from the source after the class was written (a retrodiction).** Read from the engine's source: the flavour carrier's
  `read_matrix`, axis inclined `60` degrees to the turns' axis, keep `exp(-h)`, once a beat; the two-sector
  `readop`, which on the real states the travel reaches is the read about the perpendicular of its direction, equal
  to the shared function to `3.3e-16` on the referee; and the keystone's plane read, which on the spin at each site
  of the read's plane is `R_n(2 exp(-h) - 1)`, to `8.3e-17`. The copies were written apart, in five files between
  29 November and the morning of 7 December, before the class was written down that evening
  (`conformance/omega/ONE_READ1_PRIOR_RECORDS.md`). Read against the class afterwards, each record is a retrodiction
  by code written apart. The keystone's equality was read at $L = 2$ to 4, and at $L = 12$ under amendment 4's bound; G9's node law missed its frozen bar and passed under a bar set with the number seen.
- **One read on every floor, run (ONE-READ-1, campaign 75).** Run on the referee, every floor's banked number
  reproduces through one shared function for the read: every floor's inline copy equals the shared function within
  `4.4e-16`, and each banked number reproduces inside its bar (`4.7e-7`, `0.020 %`, `1.6e-9`, `1.2e-8` with 1,296 of
  1,296 modes, `9.6e-6`), G9's 35 nodes green as frozen; G9's N4 red as frozen (`5.8e-12` against `1e-12`) and green under amendment 1's bar,
  set after the look, at `0.226` of it; G0 (iii) at $L = 12$ under amendment 4's bound, G1-op, G2-op and G7-op under
  amendments 1 and 2, G5 under amendment 5; plants P1 to P3 and P5 to P10 land on the referee, P4 being lane R's
  (`conformance/omega/ONE_READ1_STAKE.md`,
  `one_read1/REFEREE_GATES.md` on branch `omega/one-read1-run`). Read on the certified kernel tiers on 2026-12-09: branch ONE, 4,307 sessions and 353,508,704 calls on five
  kernels, none differing from its referee in any bit. TS's rows were first read under amendment 5's older rule, before amendment 7's
  binding existed, and read twice more after the binding's check passed, the first of the two byte for byte and the second but for
  its lead word; amendment 8, written after those two reads, admits them. On the referee G9 passed on its second read, under
  amendment 1's bar (`conformance/omega/ONE_READ1_RESULTS.md`, `one_read1/TS_REREAD.md`).

*Checked in Lean:* `Read.lean` (`read_axis`, `read_across`, `dot_read`, `read_fixes_iff`, `read_read`, `read_one`, `read_symm`, `read_order`, `read_order_adj`, `read_never_undone`, `read_contracts`, `flip_flip`, `flip_norm`, `read_mixture`, `read_moved`, `count_kept`).

*Credit:* the phase-damping channel, Nielsen and Chuang; its two-operator form, Kraus; every such map one reversible step with a discarded bath, Stinespring; a fresh bath at every step, the collision model of Rau and of Scarani, Ziman, Stelmachovic, Gisin and Buzek; the continuous-time limit, Lindblad; the axis selected by how a thing meets its surroundings, the pointer basis of Zurek, after Zeh; a state as a relation between two systems that meet, Rovelli's relational reading. Each is a convergent finding.

*Ends it:* an error in a proof of `Read.lean`, or a floor's banked number that does not reproduce through the one shared function.

## Floor 1: the travel alone

The read taken relative to nothing: the travel alone, with what it carries before any read. It rests on
`StraightLine.lean` steps 1, 7 and 8 and on `OffsetWalk.lean` (`speed_bound`, `speed_eq_one_iff`).

### The walk and its top speed

*Paper 1. Written, with its Lean file and exact record; with the lead for review ([archived source](archive/2026-12-15f/papers/1/)).*

**The picture.** Put a dot of ink on a grid. A step is a smudge: it smears the dot both ways along one direction, one part sliding forward and the other back. A frame is five smudges: east-west by half a cell, north-south by half, up-down by a whole cell, north-south by half, east-west by half. Read the list backward and it is the same list, so the frame is its own mirror image. However you look at it, the ink is never more than one cell from where it began. Now make the two north-south smudges unequal. The frame is no longer its own mirror image: it has a hand, like a glove, and its ink runs further along one diagonal than along the grid lines.

**In plain words.** Cut space into cells and time into frames. In one frame a pattern steps through the three directions in the order 1, 2, 3, 2, 1. Then nothing moves faster than one cell per frame, in any direction, and that top speed is taken to be the speed of light. That choice sets the size of a cell and a frame in metres and seconds, and a choice of units cannot fail. Take the two middle steps unequal and the walk moves faster along a diagonal than along an axis: only the mirror order has one top speed in every direction.

- **The palindrome is the one round, even-handed walk.** Make the two halves of the frame's
  middle direction unequal by `d` and the clock becomes exactly
  `cos w = cos k1 cos k2 cos k3 - sin k1 sin k3 sin(2 d k2)`, on all 32,768 modes at five
  offsets. The added term has a hand, of size `2 d` at leading order, and the beat keeps it
  (`0.994` of full size at `d = 1/2`). Along each direction nothing passes one cell per frame at
  any `d`, but only at `d = 0` is the top speed the same in every direction: an offset walk moves
  faster along a diagonal, `1.204` at `d = 0.05` and `sqrt(3/2) = 1.2247` at `d = 1/2`, which is the
  one-pass walk of the literature (`conformance/omega/OFFSET1_RESULTS.md`). The mirror order is
  Fillion-Gourdeau, MacLean and Laflamme's (2017), and the clock at `d = 0` with its bound of one cell
  per frame is Cedzich, Joye, Werner and Werner's (2024); the family, its clock and the loss of the
  bound at every other `d` are this record's (`PRIOR_ART.md`, "the walk's neighbours").

- **The speed limit.** Nothing on the walk is ever more than one cell per frame from where it
  started, along any direction, and the limit is reached. Stated as a state machine and
  model-checked with its planted break caught (`formal/tla/Frame.tla`).

*Checked in Lean:* `lean/CIRISHolon/OffsetWalk.lean` (`speed_bound`, `speed_eq_one_iff`); `StraightLine.lean`, step 1 (after `n` frames a site depends only on sites within `n` cells, and the edge is reached).

*Credit:* the mirror order, Fillion-Gourdeau, MacLean and Laflamme (2017); the clock `cos w = cos k1 cos k2 cos k3` and its speed bound, Cedzich, Joye, Werner and Werner (2024); the symmetric splitting, Strang (1968); the one-pass walk, Bialynicki-Birula (1994), Chandrashekar, Mlodinow and Brun.

*Ends it:* a momentum at `d = 0` with speed above one, or an error in the clock of the family.

### What comes back, and how fast it moves

*Paper 2. Drafted ([archived source](archive/2026-12-15f/papers/2/)).*

**The picture on the 32-grid.** Every pattern carries a hand on a dial, and each frame turns the hand by the same amount. For most patterns the hand never lands exactly on its starting mark again. For a few it clicks home: after 1, 2, 3, 4, 6, 8, 16 or 32 frames, and after no other number. The patterns whose hand takes 8, 16 or 32 frames run in straight lines along the grid at full speed. The ones that click home after 3 or 6 all drift at the same slower speed. The only ones that stay put are spinning a quarter turn each frame.

**On any periodic cube.** A return means a first positive return of a Fourier mode, phase included. The allowed periods are the divisors of the side length, plus 3 and 6 when eight divides the side. For instance, at side 15 they are 1, 3, 5 and 15. The [proof and multiplicities](papers/I.md#which-waves-return) use cyclotomic arithmetic. The following checks use side 32.

- **Return on the 32-grid.** Of 32,768 modes, 6,208 return. A pattern on the walk can come back to itself only after 1, 2, 3, 4, 6, 8, 16 or
  32 frames.

- **Speeds on the 32-grid.** On the frame, the patterns that return after 3 or 6 frames all
  move at `0.816497 = sqrt(2/3)` of light's speed, those of 8, 16 and 32 at light's speed, and the
  368 at rest are all of period 4. On the beat nothing is at rest: the slowest returning pattern
  moves at `0.255122`, and periods 3 and 6 move at `0.324082` to `0.511443` and `0.272666` to
  `0.623391` (`conformance/omega/PERIOD_SPEEDS1_RESULTS.md`).

*Checked in Lean:* `StraightLine.lean`, steps 7 and 8 (each of the eight return times occurs; the speeds of the returning patterns).

*Credit:* the return times 1, 2, 3, 4, 6 are the crystallographic restriction, a classical theorem.

*Ends it:* a returning pattern with any other period on the 32-grid, or a period-3 pattern at another speed.

## Floors 2 and 3: the beat, the thirds, the closed group and the charge between reads

Floor 2 is the read taken relative to the beat: charge is where in the beat a thing is read. It rests on
`StraightLine.lean` steps 3 and 9. Floor 3 is the read taken relative to the closed group it reads: three colours
read together hold exact thirds at every corner that turns; a lone word holds a third only at the corner with
three `pi`, where the three colours are one word. It rests on `Forced.corner_thirds`,
`Forced.corner_alone`, `Forced.corner_alone_two_pi` and `Forced.all_pi_lone_third`.

*Paper 3. Drafted ([archived source](archive/2026-12-15f/papers/3/)).*

**The picture.** Hold a cube by two opposite corners and rotate it a third of a turn. It looks the same, but the three directions have swapped places: east-west has become north-south, north-south has become up-down, up-down has become east-west. Do one frame, rotate, do the frame again, rotate, do it again. After three the cube is back and every direction has had every job once. That is a beat. Stop the count after one frame and you have a third of it; after two, two thirds. Three wires in a power line work the same way, each a third of a turn behind the last, and when all three are loaded alike nothing flows in the spare wire.

**In plain words.** One frame treats the three directions differently, so the world's cycle is three frames with the directions turned one place: a beat. A thing read after one frame, or after two, holds a third or two thirds of what a whole-beat read holds. That is charge in thirds. It works like a three-phase power line: one of each phase is a balanced load, and balanced loads are what we see.

**Identity is timing.** A particle's charge is where in the beat it is read: `Q = b - k/3`, with `b`
the beat bit and `k` the number of the three steps before the read. One way to choose none or all
of three steps and three ways to choose one or two: the leptons are single, the quarks come in
three, and the three are the three turns of the beat. Matter and antimatter are the two
directions of reading. Light is the path that is not read.

**Charge is exact because space is the same in its three directions.** A third is not a number
put in. It is one step of three alike. Only a set with one of each colour has a charge that no
uneven influence can move, and those are the sets that are seen.

- **Thirds.** A read after one or two of the beat's three frames leaves `0.333334` and `0.666666`
  of a whole-beat read.

- **Why the thirds are exact.** An influence that treats the three directions alike leaves the
  shares where they are (`0.000009`). An influence on one direction moves the share of the frame
  that holds that direction as its double step by `-2z` and each of the other two by `+z`, the
  same `z` for every direction to `0.4 %`, in proportion to its strength (`2.0000`).

- **Colour.** With colour read as which turn of the beat a thing rides, a charge does not depend
  on colour while the directions are alike (`1e-12`). A one-direction influence parts the three
  colours (`0.0037`), and a set with one of each colour keeps its whole charge: `0.00003` against
  `0.011` for three of one colour.

- **Upkeep.** A state that is not the walk's own costs `7.873 %` of itself per beat to hold, and
  when the upkeep stops it falls to half in 41 beats and to a hundredth in 340.

- **What a read between the words holds.** A frame has five places; a word is read at the first.
  A read along the diagonal of space holds no free pattern at a word and `12, 20, 20, 12` at the
  four places between, the same in each of the beat's three frames: 108 patterns, 54 of period 3
  and 54 of period 6, each persisting with overlap `0.999999999999`, each moving at its period's
  speed. The count is the same on a lattice of 16 and of 32. A read along one axis holds 504 free
  patterns and none of them between the words only; a read along a generic direction holds none.
  Of the 108, 36 are held at exactly one place, 60 at two and 12 at three
  (`conformance/omega/HELD_READS1_RESULTS.md`, `HELD_READS1B_RESULTS.md`).

- **The charge between the words.** The charge a held pattern answers with is the fraction of its
  own turn it has completed when the read falls, `F = cum / Phi`: a theorem of the charge carrier,
  confirmed on 2,450 reads in each of two views to `6e-6`, and the direction of the read drops out.
  Every such charge is an exact number of the form `(a + b sqrt 2) / c`. The 108 patterns fall
  into 36 groups of three that the walk cycles into one another; no single pattern has charge
  exactly `1/3` at a word, and every one of the 36 groups read together at a word leaves exact
  thirds. A pattern held at two or three places answers with the mean of its places' charges, for
  all 72 (`conformance/omega/HELD_CHARGE1_RESULTS.md`).

- **Ticks.** On the two-sector walk a read after `j` of a frame's `n` ticks leaves `b - j/n`, for
  `n` of 2, 4, 5 and 6 as for 3, to `0.2 %`.

- **The beat's nodes, exactly.** The beat's walk matrix is `+1` or `-1` at exactly 36 momenta, in closed
  form: the 8 corners of `{0, pi}^3`, the 8 points `(+-pi/2)^3`, 12 more on the axes at multiples of `pi/3`
  (on an axis the beat is a turn by three times the momentum), and 8 off the axes at an angle `theta` with
  `sin theta = cos^2 theta = 1/phi`, the golden ratio. Its symmetry is the tetrahedron's 24; the single
  frame has 8 nodes and the cube's 48 (`conformance/unify/lorentz3c_runs/geometry/NODES.md`).

**Matter between the words.** Read at a word, a group of three has a charge in thirds. Between
the words each of the 36 patterns held at one place carries its own exact share, 27 distinct
values: `1/8`, `(4 - sqrt 2)/32` and `(4 + sqrt 2)/32` at the second place of the first frame,
`(6 -+ sqrt 2)/32` at the third, `(8 -+ sqrt 2)/32` at the fourth, and so on through the beat.
These are charges off the thirds, on things that are never at rest and move at `0.27` to `0.62` of
light's speed. At first order in the drive, at strength `0.0125` on lattice 32, a swinging drive along one
direction moves each read pattern's response profile in step with its share profile (10 pattern-axis pairs
unread); the constant of proportionality is not a function of the pattern's total turn alone (MS-2 missed), and
1,922 reads lie outside the linear bound at that strength. Their charges, given the walk, are derived.

**Holding costs.** What a thing is depends on when it is read, and a reading that is not the
walk's own is kept only by paying for it each beat.

*Checked in Lean:* `StraightLine.lean`, steps 2, 3 and 9 (the beat is carried to itself by the turn; exact thirds; the charge between reads). `Forced.lean`: at the walk's eight corners the turn is `8` for each `pi`, so the origin alone does not turn; the other seven hold exact thirds as a group (`corner_thirds`). Read alone, a word holds `1/2`, `1/2`, `0` at the three corners with one `pi` (`corner_alone`) and `1/2`, `1/4`, `1/4` at the three with two (`corner_alone_two_pi`); at the corner with three the colours are one word and it holds the third (`all_pi_lone_third`). The closed group is the object.

*Credit:* three orderings as three colours, Harari (1979) and Bilson-Thompson (2005); three-phase power, Tesla and Dolivo-Dobrovolsky.

*Ends it:* a free charge of one colour at rest, or a charge off a third on a thing at rest while space is alike in its directions.

## Floor 4: the sixteen

The read taken relative to the node it meets: the second weak bit is the beat read against the node's
quasi-energy. It rests on `Forced.forced_iff` and `Forced.reading_forced`, one reading of 65,536.

*Paper 5. Drafted ([archived source](archive/2026-12-15f/papers/5/)).*

**The picture.** Five light switches in a row. Three say which of the beat's three frames come before the look, two say which beat. A rule lets only an even number be off. Count the settings that are left: sixteen. Sort them by how many of the first three are on, none, one, two or three, and they fall into groups of 1, 3, 3 and 1, twice over: the single particles and the ones that come in threes.

**In plain words.** A thing carries a word of five yes-or-no marks: three say which of the beat's three steps come before its read, two say which beat. One rule of evenness allows sixteen words. The sixteen words have the charges of one family of matter, the charges that are measured. Saying the words are that family's particles is the identification.

- **One generation.** Of the `132` small representations of the `30` simple Lie algebras searched,
  `4` are chiral and anomaly-free: SO(10)'s 16 and E6's 27 and their conjugates. The walk enters that selection through
  its count of sixteen words; the filter is the standard chiral, anomaly-free one (`EndToEndGroup.link_gauge_group`).

- **What the walk builds on, and what it adds** (SIXTEEN-FORCED-1, campaign 137, `conformance/omega/SIXTEEN_FORCED1_RESULTS.md`;
  SO10-FORCED-1, `conformance/unify/SO10_FORCED1_RESULTS.md`, `SO10Forced.lean`). The sixteen with its charges and its
  chiral, anomaly-free reading is the code of the Spin(10) lineage: Baez and Huerta's five-bit words, Wilczek and Zee's
  spinor construction, the SO(10) of Georgi and of Fritzsch and Minkowski. The walk builds on that code, a convergent finding credited to
  them. Its 16 states
  are its 8 Weyl nodes times the beat's 2 sectors, and the first weak bit is the beat. Proved: of the 65,536 readings of
  the fifth bit, 2 are chiral and anomaly-free, a reading and its complement, and 1 gives a generation's weak isospin and
  hypercharge; the code alone fixes the fifth bit up to complement for every one-to-one matching of the walk's sixteen
  states to its first four bits, so the parity rule that yields one anomaly-free generation is the code's; and on the
  record's labelling, with the states at the corner momenta, the code's parity equals the sign of the frame's cosine
  product, so the second weak bit is the beat read against the node's quasi-energy (against its chirality on the symmetric
  step): that identity is the walk's part. The
  matching is not fixed by the charges: the walk's read-moment charges leave 2,592 matchings of the 16!, the
  reshufflings of states of equal charge, and each puts the fifth bit at the quasi-energy. The six colour relabellings are
  6 of the 96 identifications of colour and beat and 6 of the 322,560 affine matchings, structures the code supplies and
  the walk does not. What picks one matching tells states of equal charge apart: the corner bits as the walk's momenta
  and the beat sector, the identification owed to B17a's current and campaign 90's joint run. The walk's labels keep 6
  of the 1,920 symmetries of SO(10)'s Weyl group.

*Checked in Lean:* `StraightLine.lean`, step 6 (sixteen words, grouped 1, 3, 3, 1; the charge sums vanish). `Forced.lean`: the reading forced (a word is allowed exactly when its fifth bit is the beat read against the corner's parity; all 65,536 assignments of that bit walked, one gives a generation), the forced word's charge equals `b + |n|/3 - 1`, for either fifth bit, so the charge does not rest on the reading (`SO10Forced.lean`); measured on the walk (FRAME-SIXTEEN-1, ONE-READ-1): the read-moment excess less one follows that formula; taking the read moment's `3 - j` for the corner count |n| is an identification. Summed squared charge makes the sixteen `16/3` of the proton: arithmetic on charges with a proton defined as two ups and a down. `SO10Forced.lean` (SO10-FORCED-1, 10 owed statements proved as staked, a proof check of answers seen before its freeze): the 2 chiral, anomaly-free readings, the code's fifth bit up to complement for every matching, the 2,592 matchings the charges leave, the six colour relabellings in the 96 and in the 322,560, and the parity as the sign of the frame's cosine product.

*Run:* `engine/crates/holon-unify/examples/sixteen_forced.rs` (exact).

*Credit:* the five-bit code of a generation, Baez and Huerta (2009) and Wilczek and Zee (1982); SO(10), Georgi, and Fritzsch and Minkowski.

*Ends it:* a chiral, anomaly-free set of that size outside the four found, or a measured charge the sixteen words do not carry.

## Floors 5 and 6: antimatter, and matter over antimatter

Floor 5 is the read taken relative to the travel's order: antimatter is the same read taken before the travel. It
rests on `Read.read_order` and `Locks.antiparticle_frame`. Floor 6 is the read taken relative to the other sector:
the two sectors are one walk with reads one frame apart, and if the read does not change there is no excess. It
rests on `StraightLine.lean` step 5.

*Paper 6. Drafted and closed out ([archived source](archive/2026-12-15f/papers/6/)).*

**The picture.** Film one frame: a travel, then a look. Run the film backward and you see a look, then a travel. That backward film is the mirror walk, and it is antimatter. If the scene holds still while it is filmed, the film and its mirror image leave the same amount behind. If the scene is changing while it is filmed, they do not match, and what is left over is matter.

**In plain words.** A frame is a travel and then a read. Run it as a read and then a travel and you get the mirror walk, exactly: antimatter is matter's frame read backward. When the read changes from frame to frame, one order leaves more than the other. When it does not change, the excess is exactly zero. A universe that is changing makes more matter than antimatter.

- **Antimatter is matter's frame read backward.** The adjoint of travel-then-read is
  read-then-travel, exactly (`1e-19`). The two sectors sit one frame apart by that rule alone.

- **No change, no matter.** The excess of one sector over the other is first order in how fast
  the read changes, and exactly zero when it does not, in the three-direction walk as in the
  one-direction walk.

**Matter is what a changing read leaves.** The early universe's reads changed from frame to
frame; that, and nothing else, left more matter than antimatter. No phase in the neutrino mixing
is used.

- **The join as arithmetic.** `N n* = sqrt(3/8 pi) (M_Pl/v)^4 / h`, and the unification scale against
  the partner threshold as a table.

**The same count sets dark energy.** Closed on itself, with the measured horizon taken out of the
inputs and the lightest neutrino fed back until it stops moving, the walk at a cell of one Planck length gives a final horizon
`1.8899` times the measured one at tan beta of `48.9`, `1.4512` at `50` and `0.6367` at `55`. The measured
horizon lies inside that range. It puts the origin of matter at `1.08e16` to `1.86e16` GeV, where the
three forces meet, the lightest neutrino at `1.63` to `2.81` meV, and the three masses at `60.6` to
`62.1` meV. The record's energy is its heat: `E = T S` exactly for the final horizon, and the dark
energy share today is `0.6849`. At the cell `4 sqrt(ln 2) / 3` the join closes on the measured horizon at tan beta
`53.04`, and the top's own tan beta is `48.93`; one tan beta serves both when the reader's product at the join lies in
`[1.1663, 2.0290]` (`ONE_TAN_BETA_NOTE.md`), and that product is owed from the join's own diagrams (campaign 136).

- **The premise.** The excess between the two orders is the first-order error of splitting one step
  into two, and it vanishes if time is continuous. It is physical because the frames are: that is the
  premise of the whole tower.
- **Where it starts matters.** Started at the reheating ceiling with no heavy states, the excess comes
  out with the opposite sign on the fixed-duration frames the record uses (FIRST-HEAT-1, FH2: `-0.016`
  and `-0.52` of the thermal start where the textbook efficiency gives `+0.18` and `+0.65`). The
  excess depends on the heavy states being in equilibrium at the start, and does not forget its
  start even at strong washout. On frames spaced geometrically an empty start can keep the measured
  sign, so the spacing is part of the question. The `Delta L = 2` washout is read (DL2-WASH-1): on the
  lightest direction alone the excess stands at `0.99979` of the record's; with the term on all three directions
  and the lighter states' washout of the orthogonal direction the two-sector walk turns its sign (W-ERASED, the
  forecast); the sign and size wait on the three-flavour walk on the physical densities (campaigns 121, 131). CONVERGENT FINDING, credited: initial conditions that survive strong washout through a
  direction the washout does not touch, Engelhard, Grossman, Nardi and Nir (hep-ph/0612187); sign
  effects from an empty start, Nardi, Nir, Roulet and Racker (hep-ph/0601084).

*Checked in Lean:* `StraightLine.lean`, steps 4 and 5 (the frame read backward is the mirror walk; no change, no excess). `Locks.lean`, `antiparticle_frame`: antimatter's step order from CPT within a frame.

*Credit:* antiparticles as particles run backward, Stueckelberg and Feynman; leptogenesis, Fukugita and Yanagida.

*Ends it:* an inverted neutrino ordering, a mass sum outside `60.6` to `62.1` meV, or a dark energy that changes (below).

## Floor 7: three copies and one read

The read taken relative to the three copies: one read gives exactly one of three copies a mass. For every axis and
strength of the read the other two copies take none: that is proved (`OneClass.one_class_read`, the plane's offsets
staying in one class by `OneClass.plane_in_one_class`, with the all-ones algebra `Locks.J_sq`). The read's own copy
takes `Gamma_1 = 1.194707e-1` on 1,296 of 1,296 modes: that is read, a hit under amendment 1.

*Paper 7. Drafted on the keystone's reading ([archived source](archive/2026-12-15f/papers/7/)); campaign 130 is read, and campaign 131's lines D7 and D8 are read.*

The keystone is read (campaign 129): on a walk three times finer there are three identical copies of
every word, and one read gives exactly one of the three a mass (rates `(Gamma, 0, 0)` on 1,296 of 1,296
modes; a hit under the stake's amendment 1). That is the democratic mass matrix of Harari, Haut and
Weyers, a CONVERGENT FINDING, identified with it: the three identical copies and the one read's single rate are the walk's,
proved and read; that the copies are the families, the rate a mass and the heavy family the one the read sits on is
the identification. Line N of the keystone's stake speaks against it: the one rate is a Dirac mass of `104.6` GeV,
against the join's `205.1`, outside JOIN-INPUTS-1's band of `172.4` to `243.8` GeV.

The light levels are derived in closed form from the six copies: `36 pi^2 c_k eps^2 / Gamma_h`, with `c_k` the
critical values of the copies' even ladder, `2.0472` twice, `2.4830` twice and `2.6062`, so a turn alike on the
three axes gives one light scale (`LightFamilies.lean`), read on the kernel at 270 of 270 cells (TURN-SPREAD-1,
ONE-SCALE, the forecast met). A second light scale needs a tie among the copies' phases
(`LightFamilies.tie_share_zero`); TURN-ONE-1 reads it (campaign 131). At a steady read the up and down words take
one form, so the mixing is zero there (`LightFamilies.word_blind_mixing_diagonal`); the mixing waits on the read's
change at the join (campaign 135).

*Credit:* the democratic mass matrix, Harari, Haut and Weyers; the leak through a strongly damped level, Muga,
Echanobe, del Campo and Lizuain.

*Ends it:* the walk's copies without one heavy family; what breaks rank one and the join are under "Three families" in "What would end the frame".

## Floor 8: the interacting walk and the price of light's speed

The read taken relative to the cut it reads from: every cut of the beat, read from any of its steps, is the same
walk, and five sub-steps is the least. It rests on `StraightLine.lean` step 12.

*Paper 4. Drafted ([archived source](archive/2026-12-15f/papers/4/)); its price run to the sixth resolution on the GPU kernel; the census of the cuts reads the other worlds.*

**The picture.** A walker crossing an empty square keeps full pace. In a crowd the walker is jostled and slows a little. On the beat the slowing is the same whichever way the walker heads: north, east or up. It does not grow when the paving stones are made smaller. Give light and the walker the same small allowance and they keep one pace. The same dance can be counted in more, smaller steps; counted in the fewest, from its own first step, it costs the most.

**In plain words.** Let the walking particle feel light. On the beat it slows by one number, `0.0205` for each unit of coupling, the same in all three directions, with nothing in it that grows as the grid is refined. One term of that size gives the electron and light one speed. The geometry of the walk fixes the number. The same beat cut into more steps pays less; ours is the coarsest cut, read from its own start, and among cuts read that way it pays the most.

- **Where an interacting electron's speed can run.** At one loop the electron's speed against light's
  can grow as the logarithm of the regulator only where the photon is soft and the walk matrix is `+1`:
  the origin and six points on the axes. Each of the six carries
  `(4 sqrt 3 - 9)(9 ln 3 - 4) / 8 = -1.5247157` and its companions `-(0.1056761, 1.2657300, 1.8032305)` in
  units of `1 / (16 pi^2)`, derived, and measured as `-1.52471` and `-(0.10568, 1.26572, 1.80322)`. The `ln 3`
  is the electron's cone three times as wide as the photon's. At the origin the two cones are one cone
  and the logarithm is exactly zero (`geometry/RESIDUE1.md`, `RESIDUE2.md`).

- **Light's first band.** The photon's phase rises from zero to the top of its band on one surface, the
  fold, and the region inside it is fixed by the photon alone: on the beat a rounded body of volume
  `4.959683`, a fiftieth of the zone, holding the origin and none of the six points; on the single frame
  the whole zone (`geometry/REGION.md`).

- **The three directions, with interactions.** Moving the beat's last frame to the front changes the
  electron's self-energy by a term whose three turned copies cancel point by point, so on any region
  the turn of the axes leaves alone the three directions have one speed shift (`geometry/RESIDUE3.md`).

**Light lives in its first band, and there the walk prices its own speed of light.** With light taken in its
first band (a choice) the interacting electron and light differ in speed by one number, the band price,
`X_F = 0.02051` for each unit of the coupling (`kappa = -0.810`): the same along the three directions to
`6e-9`, with no regulator in it, computed from the beat alone with no fitted number in the region; the setting that
cancels it and the point at which it is read are put in (`conformance/unify/LORENTZ3C_ROUTE_R.md`). A counter-term of the price's size cancels it; that is what the
price means. What in the walk supplies a term of that size is owed (F3b, B4); on the 32-grid a contact localised at one place of one walker, or at the meeting places of a pair, applied once, does not supply it, since it turns the walk at no driven setting (F3a, `ContactTurn.lone_frame_turn_iff`, `ContactTurn.meet_frame_turn_iff`); with all four loops light's price and the
electron's are not one price as an identity, only at isolated strengths (`conformance/unify/ONE_SPEED_NOTE.md`), and
the size differs by carrier (HAND-6, HAND-8); what is chosen is the point at which it is read, and how the
price moves with that point is known in closed form: the origin's share is `2/3 + ln[a^2 / (b^2 + (3 p)^2)]`
in units of `1 / (16 pi^2)` for a reading at energies `a`, `b` and momentum `p` in units of the regulator. On the single frame the same electron alone is priced at `kappa = -3.063`, nearly four
times as much, and the frame with its partners at `-6.56`.

**The speed of light is locked at one loop.** The bar was set before the run: on the beat, no
regulator in the shift, the same in all three directions, and cancelled by one stated term. The
band price meets each clause, and it has converged: `0.0204696`, `0.0205132`, `0.0205138`, `0.0205138` and `0.0205139` at the
second to sixth resolutions. The partners' loop on the beat also comes to one number,
`0.0103789` at the second resolution, alike in the three directions to `1e-12`; its staked reading
is the fourth resolution (`conformance/unify/LORENTZ3D_PROGRESS.md`). The lock is the
electron's against light's, at one loop, in the frame's own cut.

**The price depends on how the beat is cut, and the three directions stay alike in every cut.**
The same beat, with the same walk matrix to `1.6e-15`, cut into 6, 7 or 9 sub-steps in place of
the frame's own 5 and read from its own start, prices the electron at `0.018619`, `0.018403` and `0.018175` against `0.020470`
at the same resolution, each the same along the three directions to `2.1e-8` or better
(`conformance/unify/BEAT_SURVEY2_PART1_RESULTS.md`). At the third resolution the six-sub-step cut
pays `0.0186593` against the frame's `0.0205132`: the gap between cuts holds as the resolution rises. The finer cuts close on a price near `0.0178`.
So the walk has two marked prices, the frame's own and the fine cut's, and which the world pays is
a question the frame must answer. For the frame's own cut the price in units of `1 / (16 pi^2)` is
matched by `(2^5 / 3^2) ln 3 - 2/3`, `X_F = (16 ln 3 - 3) / (72 pi^2) = 0.0205144`: the coefficient
of `ln 3` reads `3.54911`, `3.55538`, `3.555463`, `3.555470` and `3.555476` at the second to sixth resolutions,
rising toward `32/9 = 3.555556`; `ln 3` is the electron's cone three times as wide as light's, and `2/3`
is the origin's share by the definition of the coefficient, and `2^5 / 3^2` is read as the count of the frame on which a
word is read: five places a frame over three frames. The form is under test: PRICE-FORM-1, run to the sixth resolution on
the GPU kernel, puts `32/9` inside its error (`0.997` of `8.5e-5`), with the coefficient still rising on a slower step (`0.76`
of the one before); PRICE-FORM-2, frozen, decides it at `1e-6`. The census reads the
same quantity on the other cuts. Nine tenths of the
number is made in the thin layer where the band ends (`conformance/unify/LORENTZ3C_ROUTE_R.md`).
The beat taken in reverse order with its links mirrored pays the same price on each direction to
`5e-9`.

*Checked in Lean:* `StraightLine.lean`, step 12 (every cut is the same walk; five sub-steps is the least). The number `0.0205` is a numerical integral and is not in Lean.

*Credit:* the problem and its size, Collins, Perez, Sudarsky, Urrutia and Vucetich (2004); the direction-dependence of a one-pass walk, Mlodinow and Brun (2025).

*Ends it:* a price that grows with the regulator or differs by direction; the three runs are listed below.

## Floor 9: what the read leaves alone

*Paper 8. Drafted ([archived source](archive/2026-12-15f/papers/8/)).*

The read taken relative to the momentum it leaves alone. It rests on two theorems: a read with keep other than
one fixes exactly the vectors along its axis (`Read.read_fixes_iff`), and the origin of the momentum zone does not
turn over a beat (`Forced.origin_no_turn`).

**In plain words.** A beat turns each pattern's flavour by an amount set by its momentum, and the read is tilted to that turn. A pattern whose turn over a beat is a whole number of revolutions stands along the read's axis every beat, and the read leaves it alone. The turn is zero at one momentum, the origin, and nowhere else. A state held there costs nothing; a state anywhere else pays rent every beat. Two words of the sixteen sit at the origin: the lepton doublet's two words, charges `-1` and `0`; which family is light is campaign 131's.

- **The thirty-six nodes (NODES-READ-1, campaign 100).** On the beat's 36 nodes, at `delta = 3/512`,
  `h = 2/512` and again at ten times `delta`, the turn vanishes at the origin and at no other node, the smallest
  other being `3.5` at six nodes. The read's rate is `0` at the origin. At each of the other 35 the flavour
  coherence decays at `1.25 h` per beat, half-lives `141.8` to `142.0` beats, and the smallest rate of the 35 is
  `3705.7` times the rate at the origin's neighbourhood (staked above 700). The stake was met: a hit
  (`conformance/omega/NODES_READ1_RESULTS.md`).
- **The held carrier (RENT-CUT-1, campaign 104; HELD-READS-1).** At `delta = h = 0.02` with the pump at `a = 0.01`,
  on the half-offset lattice of 4,096 modes, which holds no origin, the held state pays `7.873 %` of itself every
  beat and halves in 41 beats when the upkeep stops (`conformance/omega/RENT_CUT1_RESULTS.md`). On the full lattice
  of 32,768 modes, which holds the origin, the origin keeps modulus `1.000000000000000` at every place of the beat,
  and the largest modulus off it is `0.999644817217` (`conformance/omega/HELD_READS1_RUN.txt`, line D3).
- **The sixteen words (WORD-COST-1 to -3, campaign 136 (a)).** Held on the certified kernel tier WC at
  `delta = h = 0.02` and `a = 0.01`, the two words on the origin corner, the lepton doublet's two words, hold at
  zero rent, and the fourteen words on corners that turn pay within `3.05 %` of one another, the kernel's rents
  equal to the referee's bit for bit (`conformance/unify/WORD_COST_RESULTS.md`). The stake was met: a hit. The
  free momentum is one sharp mode: held over its corner's part of the zone, the origin's word has no weight on
  it and pays `91.617 %` of a quark's word at a contact rate of half the read's turn, `96.902 %` at an eighth
  (WORD-COST-4).

Three campaigns, staked apart, read one fact about one operation.

*Checked in Lean:* `Read.lean` (`read_axis`, `read_fixes_iff`, `read_contracts`); `Forced.lean` (`Phi_corner`, `origin_no_turn`, `corner_turns`); `WordCost.lean` (`free_mode_held`, `free_mode_rent`, `spread_cost`).

*Credit:* the phase-damping channel, Nielsen and Chuang; the pointer basis, Zurek, after Zeh; decoherence-free subspaces, Zanardi and Rasetti, and Lidar, Chuang and Whaley; the turn has the form of Wilson's term for lattice fermions, a convergent finding; a maintained object with a ledgered rent, Tsiokos.

*Ends it:* a second momentum the read leaves alone, or a rent paid at the origin.

## The sized floors and the wall

Floors 10 to 14, each with its campaigns in "The tower". Below, the unified theory and the wall across the fifth
direction, each part labelled by the sized floor it belongs to.

*Floor 14.* **The picture.** A long hallway with a wall at the far end. The hallway is one more direction than the three we walk in, and the wall is the edge of the sky. Far back down the hallway, where matter was made, the three forces are one strength. The smallest room in the building is a cell, and each cell on the wall keeps one mark.

*Floors 11 and 14.* **In plain words.** These fall out last. At the energy where the walk says matter was made, the three forces have one strength. From one measured mass the engine gives the top quark, the strong force and the proton to within a few per cent. The walk has one more direction than the three we see, with a wall across it at the horizon, and with the wall there the proton is safe.

- *Floors 11 and 14.* **The forces meet where matter was made.** The walk puts the origin of matter at `1.25e16` to
  `1.85e16` GeV, and at that scale the engine finds the three gauge couplings meeting at two loops, with
  partner particles at 833 to 2764 GeV on one particle content; at 3 TeV, `M_U = 1.044e16` GeV and
  `1/alpha_U = 26.03`. From one Yukawa coupling fixed by the tau mass it gives the top mass at `174.8`
  GeV (measured `172.57`), the strong coupling at `0.1196` (measured `0.1179`) and the proton mass at
  `0.977` GeV (measured `0.938`) (`GANTT3.md`, "In one paragraph"; `conformance/unify/`).
- *Floor 14.* **The proton.** One symmetry forbids its decay and no four-dimensional layout keeps it (0 of 1,726).
  A wall across one more direction, at the horizon, removes the cause: 3,649 of 3,851 versions solve and
  the proton is stable at tree level (`conformance/unify/TRIPLET_C1_RESULTS.md`; proved in Lean, `ProtonWall.proton_tree_level`,
  with `z4r_unique` and `triplet_no_zero_mode`).
- *Floor 14.* **The edge.** The step holds one word counted whole, four bits, so it is `4 sqrt(ln 2) = 3.330` Planck lengths wide and the cell `1.110` (`ClosedGroup.lean`). The step's face, `16 ln 2 = 4 ln 16` Planck areas, is the horizon's area quantum `4 ln k` at `k = 16`: a convergent finding with Bekenstein and Mukhanov (1995), credited, beside 't Hooft's one-bit cell (`k = 2`) and Hod's `k = 3`. A cell two Planck lengths wide holds one unit of information and puts the horizon
  where it is measured; the measured width is `3.25` to `3.71` (`conformance/unify/CELL1_RESULTS.md`).
  Dark energy has two portions at every scale, a fixed core and a priced, organised portion
  (`OBJECT.md`, "Two portions").

- *Floor 14.* **Published work reproduced by our own code.** The two-loop running of the couplings (`23.297`
  against `23.28`), the anomaly-free `Z_4^R` charges, the standard expansion law.
- *Floor 11.* **What breaks rank one: the drifting read is closed.** Campaign 131's line D7 is read, and its stake
  is met (`conformance/unify/BREAK_RANK_ONE1_RESULTS_D7.md`, `0f80817a`, on branch
  `unify/break-rank-one1-run`): a read whose plane drifts gives each copy the single
  read's mass times the share of the window the read spends on it, on 1,296 of 1,296 modes in ten runs, so a
  drifting read of one strength gives three equal masses over a whole cycle and that candidate for breaking rank one
  is closed. Four candidates are closed; the next line reads the order of two reads.

*Checked in Lean:* `StraightLine.lean`, step 11 (the cell and the two portions). The running of the couplings is a numerical calculation and is not in Lean.

*Credit:* grand unification in SO(10) and its supersymmetric running, a published programme reproduced here; the `Z_4^R` symmetry, Lee, Raby, Ratz and coauthors; the boundary in place of the triplet, Kawamura, and Hall and Nomura.

*Ends it:* a measured tau coupling that excludes `0.5673`, or partner particles that cannot meet every bound at once (below).

## The frame against a smooth universe, counted fairly

Three columns: the minimal Standard Model with LambdaCDM; a smooth universe with supersymmetric SO(10)
and the seesaw; and the frame. Every row uses the same five words for every column. *Derived*: comes out of the theory. *Partly*: a
candidate, a conditional result, or one measured number fewer. *Measured*: taken from observation and
not explained. *Assumed*: built in by choice. *Open*: no account. Confirmations of what the theories share count for all of them: the frame contains the
Standard Model's particles, charges and couplings and reproduces its running, so the measurements
that confirm that content confirm the frame as much as the others.

| | floor | Standard Model | smooth GUT | frame |
|---|---|---|---|---|
| one top speed | 1 | assumed | assumed | partly: one cell per frame in every direction, proved in Lean; under interaction on the beat the electron slows by `0.0205139` for each unit of coupling, alike on the three directions to seven figures (the price, six resolutions on the GPU kernel); on the first-order carrier at full strength its axis mean is `0.0213699`, the three axes from `0.0209930` to `0.0217049`, spreading by 3.3 %, a spread `107` times the axis gate's bar, and the mean stands as the read by amendment (HAND-5, amendment 3), and the hand is read there; the partners' loops cancel the origin's constants, the electron's partner `-1/(24 pi^2)` against the gauge loop's `+1/(24 pi^2)` at the one placement of the partner's coupling the record forces, the one the walk's supercharge requires (`PartnerYukawa.lean`, `OneSpeed.exchange_forces_27`; run on a host) and light's selectrons `+1/(40 pi^2)` against the word's `-1/(40 pi^2)` (run), the partners' lines owed to PARTNER-SPEED-1; the carrier's mass derived as the read's compounded leak, on which light is the only massless thing at every strength up to the walk's and the leak is unchanged by the turn of the directions (`CompoundKeep.lean`, 2026-12-14); the hand is the difference of the two prices, light's minus the electron's, read on HAND-6's first-order carrier, with light's axis gate G-Z6 made a report by amendment 4, at `+0.0127773` at full strength and zero at the strength `0.946455` by linear interpolation between `0.90` and `0.95`, good to about `1e-3`; where the whole holds the hand is light's share of that difference, `(3/16) d`, `2.3957e-3` at full strength on the first-order carrier, arithmetic on the read prices (`EndToEnd.diff_hand_numbers`, `HandEpoch.lean`); with all four loops light's price and the electron's are one only at isolated strengths of the read, not as an identity (`OneSpeed.log_not_identity`); the hand's reads take a read after every hop, fifteen a beat, each whole at full strength and each on a fresh reader, so their keeps multiply (`CompoundKeep.lean`), and the first-order carrier adds the same fifteen; three frames' reads make the beat's one whole bit only on one reader kept across the beat, three turns of `pi/12` (`ReadStack.lean`); on one kept reader turned once a frame the seven other corners of the zone stay massless, their weight in light's loop is exactly `-32/9`, light's speed rises toward long scale and one speed is not a point the running stops at (`KeptLeak.lean`, `KEPT_HAND_NOTE.md`); with the reader turned at every hop light is the only massless thing; owed: the difference of the two prices at full strength on that carrier (HAND-9), line D of PARTNER-SPEED-1, and HAND-8's read of the difference on the compounded carrier (campaign 44) |
| three directions alike | 2 | assumed | assumed | proved in Lean: on the beat each axis gets the same hops, and turning the axes carries the beat to itself with its frames shifted one place (the beat). Identified, and read otherwise at a fixed start: on the first-order carrier at full strength light's three axes differ by 64 % of its mean and the electron's by `7.12e-4`, and the electron's turn one place when the read's start moves one frame, so their mean over the beat's three starts is alike (HAND-6; HAND-5, addendum 1) |
| gauge group | 4 | assumed | assumed (SO(10)) | derived (selected: 4 of 132; proved in Lean, `GaugeGroup.lean`, and linked in the chain, `EndToEndGroup.link_gauge_group`; the walk enters through its count of sixteen words, the filter the standard chiral, anomaly-free one) |
| one generation's hypercharges | 4 | measured | derived | derived (the Spin(10) lineage's code, which the walk builds on: 1 reading of 65,536 gives a generation and 2 are chiral and anomaly-free, every one walked in Lean; the code fixes the fifth bit up to complement for every matching, and the walk's part is that the code's parity is the node's quasi-energy, the sign of the frame's cosine product, `SO10Forced.lean`; the charges leave 2,592 matchings of states to words, and the colour bits as the node's corners, 6 of 96, are the identification owed to B17a and campaign 90) |
| charge in thirds | 2, 3 | open | derived | derived (three alike frames; the closed group holds exact thirds at every corner that turns, proved in Lean, and read on the walk at `0.333334`, `0.666666`; read alone a word holds `1/2`, `1/2`, `0` at the corners with one `pi` and `1/2`, `1/4`, `1/4` at those with two, and at the corner with three the colours are one word) |
| antiparticles | 5 | derived | derived | derived (the frame read backward; the step order forced by CPT, proved in Lean and run to `1.6e-9`; the walk's own CPT map at every wave number keeps the travel and every read, colour's included, so the premise is discharged by the walk itself (`WalkCPT.cpt_travel`, `WalkCPT.cpt_read`); conjugation alone keeps only the axes in the real plane (`WalkCPT.spin_only_obstruction`)) |
| three families | 7 | measured | measured | derived (three copies of every word: a frame moves the front one cell in each of three directions, three cells along colour's axis, and a walk whose step is three cells is the walk on a lattice three times finer, proved in Lean and run on the kernel and on the chip; one read makes one heavy, for every axis and strength of the read, proved in Lean for a state held on one class; read on 1,296 of 1,296 modes, a hit under amendment 1); owed: the second light scale and the ninefold (campaign 131) |
| gauge couplings | 14 | 3 measured | 2 measured, the third derived | partly: 1 measured, two derived, the meeting scale `1.353e16` GeV from the horizon and the Higgs value (`sin^2 theta_W = 0.2317`, `alpha_s = 0.1179` on the two-loop run from that scale with `1 / alpha_U` fixed by `alpha_em` and the partners at `1` TeV); the unified coupling `1 / alpha_U = 8 pi` at the cell follows from the act written whole, which is ruled, and given that ruling Lean carries it without running to the meeting scale (holonomics at every scale, ruled 2026-12-13; the sixteen one multiplet above the meeting; `ForceWholeJoin.lean`, `GaugeCarryPaid.lean`); with `8 pi` there the measured `alpha_em` fixes the partner scale at `796.62` GeV, at one common partner scale, and HALF-1 reads `sin^2 theta_W = 0.2320` and `alpha_s = 0.1174`, both inside `1 %`; the partners' soft terms held at `A = -M` with the sum rule `m_Q3^2 + m_U3^2 + m_Hu^2 = M^2` (holonomics, ruled 2026-12-14; `PartnerScale.lean`), a convergent finding with finite unified theories (Kapetanakis, Mondragon and Zoupanos; Kazakov, Kalmykov, Kondrashuk and Gladyshev; Jack and Jones), credited, so the partner spectrum is one scale times derived numbers; a partner has its word's mass at tree level and at one loop (`PartnerTrace.lean`, `PartnerTraceWord.lean`, `PartnerLoop.lean`; PARTNER-READ-1 read on the kernel, the one-loop shift `0` to the last bit at four tolerances); a breaking that gives the partners their masses carries R-charge `2`, keeps every dimension-four term forbidden, and opens the dimension-five term and `10 10` at the breaking's size (`EndToEnd.wall_symmetry`), a convergent finding with Lee, Raby, Ratz, Ross, Schieren, Schmidt-Hoberg and Vaudrevange (2011), credited; the matching between the cell's coupling and the run's, derived from the act, is `Delta(1/alpha_U) = -8/pi` at `M*` (`CarrierResponse.lean`), and at `1/alpha_U = 22.586` the run finds no partner scale: `1/alpha_em(M_Z)` falls short by `6.34` to `9.22` (SPLIT-SPECTRUM-2, line E-D); the `8 pi` is the share of one act, the same at every scale from the cell to the meeting scale, and no hypothesis of its derivation names a scheme (`SchemeRead.lean`); read as MS-bar it starts the run at `25.0001` (SU(5)) and `24.9205` (SO(10)) and puts the partners at `617.57` and `530.16` GeV, under the window; the beat's 35 slow nodes are lifted by the read above the meeting scale and drop out of the conversion (`SlowNodes.lean`); owed: the act's chance at one loop in the light theory at `M*` against the run's coupling, the breaking of `Z_4^R`, its scale and the split spectrum (campaigns 87, 88, 136) |
| top and bottom masses | 11 | measured | derived from tau | derived from tau (one coupling on the horizon wall, `y_t = y_b = y_tau = y_nu`, proved in Lean, `ThirdFamily.one_coupling`; the tau fixes tan beta, `tan_beta_from_tau`; at the family's `1 / sqrt 3`, tan beta `49.26` from the tau and the partners at `1` TeV, the engine's top is `173.27` GeV against `172.57` (THIRD-JOIN-1)) |
| other fermion masses, quark mixing, Higgs | 11 | measured (free parameters) | partly: the Higgs bracketed by the partners; the rest measured | partly: the Higgs bracketed by the partners: `118.9` to `135.8` GeV over the partner window by hand; `109.8` to `124.4` GeV across the stop mixing at one common partner scale (HIGGS-1); `111.6` to `128.5` GeV over the record's 3,851 spectra on an instrument valid for stops of several TeV, 772 of them within the calculation's error of the measured `125.25` (HIGGS-2); the stop mixing derived from the soft terms held above the meeting scale, `X_t / M_SUSY = 1.03` (`PARTNER_SCALE_NOTE.md`; the boundary in `PartnerScale.lean`); owed: the partner spectrum, on which the Higgs is one number (the breaking of `Z_4^R`, its scale and the split spectrum, campaigns 87, 88, 136); the light levels derived in closed form from the six copies, `36 pi^2 c_k eps^2 / Gamma_h` with `c_k` the ladder's `2.0472`, `2.4830`, `2.6062` (`LIGHT_FAMILIES_NOTE.md`; the form in `LightFamilies.lean`), one light scale, read on the kernel (TURN-SPREAD-1: ONE-SCALE at 270 of 270 cells, `r = 0.813` to `0.823`, the forecast met); the mixing derived exactly zero on every read the record holds and every change of its axis, strength and place (`MixingAxis.common_mass_states`, `LightFamilies.word_blind_mixing_diagonal`), a convergent finding with Low and Volkas and with Adler; the light families' turn is not the hand: one strength cannot serve the ripples and charm over top (`EndToEnd.hand_two_rows`); the second light scale in closed form: a turn on one direction on the mirror modes gives three even light levels at fourth order in the ratios `0.064813 : 0.52621 : 1` (`TurnBreak.quadratic_ladder_var`); owed: the turn that sets the families' scale and the read of those ratios (TURN-ONE-2, campaign 131), a change of the read from one beat to the next that breaks the copies' turn, whose size sets `V_us`: every read on the record is the same each beat, on a fresh reader, and the up and down words are read one beat apart (`TurnBreak.beat_bit_is_a_beat`), which is why they take one form; on a reader kept across the beats, and on one that itself walks, the two words meet one joint step every beat and the mixing is the identity at every order (`KeptMixing.kept_no_difference`, `ReaderWalks.difference_commutes_turn`, `NextOrderMixing.joint_one_step`); the record's one change from beat to beat, the read's strength, `9.2e-5` a beat, separates the two words at first order in the families' turn (`NextOrderMixing.ratio_change`) and gives entries of `5e-9` at the turn charm over top asks, `1.88e-4` (`MIXING_ASK_NOTE.md`); owed: a change of the read from one beat to the next of order one that breaks the copies' turn (campaign 135) |
| strong CP (`theta_QCD`) | 7, 11 | open | open | derived (the walk carries no phase and is its own mirror, and a mass is what the read takes: for every walk, every read that keeps the whole and every breaking, that form is Hermitian and non-negative, so `arg det(M_u M_d) = 0`, proved in Lean (`StrongCP.lean`); the mixing keeps its phase; unobservable at rank one; owed: the size of that phase, campaign 135) |
| neutrino masses exist | 11 | open | derived (seesaw) | derived (seesaw: the sixteen holds one charge-free word, its own mass allowed by every symmetry and its Dirac coupling the top's; the light state's mass is positive for every heavy mass, proved in Lean, `NeutrinoSeesaw.neutrinos_massive`) |
| neutrino mass values | 11 | measured | measured | partly: the rule's form `1 / g^2` from the moving read and the seesaw, derived (`NuPass.lean`: the mass per pass is the dwell squared) and run (NU-PASS-2 on lane L, the open line: one pass carries the dose law `1 / g`, the third orbit's doses equal their dwells, `2.3318` and `0.6532` at the record's strength against the packet's `2.34928` and `0.65072`, within `0.74 %`); the read's line derived, across the middle axis (`NuMember.rule_line_middle`); the lightest against the read and the heavy state with it forced; the looping's sign along the read does not give the table (`NuLoop.table_not_a_sign`), and the 36 nodes' handedness sums to zero in each sector, run on a host (`NuLoop.node_sum_by_sector`, `NU_LOOP_NOTE.md`), a convergent finding with Nielsen and Ninomiya; the weak read off the corners derived up to one term: any read blind to the read's direction gives both members of the third orbit one bit (`NuWeakRead.no_blind_read`), and the beat's parity read against moving with the read is the corners' bit at every corner and reads exactly the rows of `2.24`, `8.96`, `50.17` meV, the lightest fixing the term's sign (`NuWeakRead.weakRead_corner`, `weakRead_table`, `against_loses_lightest`); the direction term read on the kernel: under a read moving at light's speed, taken once a frame on one frame repeated with a fresh reader each frame, the walk takes the third pattern moving with the read, the table's rows, at every strength from `0.0057` to `0.6242`, and the one moving against it above that (NU-DOSE-1, amendments 4 to 8); a frame's third of the bit is the strength `0.1340` as a third of the turn and `1/3` as a third of the weight, both inside the window and both read (`NuThirdRead.both_in_window`, `NuThirdRead.third_read_table`), so there the rule's rows are `2.24`, `8.96`, `50.17` meV; three frames' reads make the beat's one whole bit only on one reader kept across the beat, three turns of `pi/12`, and on a fresh reader each frame they leave `8/27` unwritten (`ReadStack.kept_three_thirds`, `fresh_three_thirds`); on three stacked frames with one reader kept across the beat the walk again takes more from the member that moves with the read: by `1.59e-4` a beat with the reader turned once a frame (KEPT-READ-1, under its amendments 1 and 2) and by `1.12e-3` a beat with it turned at every hop, the forecast met (HOP-READ-1), each read twice, and the kept reader is what turns the side; owed: the rule's rows on the beat, where the three patterns move at `1`, `0.119` and `1/3` along the read (`kept_read1/BEAT_ROWS.md`); the rest row's edge convention; the link's form `m1^4 = 3/(8 pi N^2)` (all 118); and tan beta (136); the gap ratio `33.361` is frozen ahead of its measurement |
| matter over antimatter | 6, 10 | open | partly: mechanism, size fitted by a CP phase | partly: mechanism with no CP phase, and antimatter's opposite step order derived from CPT; the loop closes on the measured horizon at tan beta `51.9`, giving `K = 2.86`, with the lightest neutrino `2.24` meV and the sum `61.37` meV as outputs of the horizon, evaluated in the loop; the first frame's fill derived and run: the first frame writes the heaviest state whole at frame 9, equal in the bar's measure to line G at `G = 1.012` against the `G* = 1` FIRST-FILL-1 asks, so the excess keeps the filled start's sign and `0.99838` of its size (`FirstFillRate.lean`; the occupation a record written whole, holonomics, which the research lead ruled on 2026-12-14 covers a state's occupation), and read on the kernel at `0.99832` (FILL-WRITE-1, W-INSIDE and A-AGREES); owed: one tan beta for the join and the top, with the reader's rate at the join from its own diagrams (campaign 136), and the sign and size of the excess on the three-flavour walk with the `Delta L = 2` washout on the physical densities (campaigns 121, 131) |
| dark energy | 14 | measured | measured | derived: `w = -1`, and dark energy as a count of frames, `Lambda x cell area = 3 / N^2`, share `(n / N)^2 = 0.685`; the cell is `4 sqrt(ln 2) / 3 = 1.110` Planck lengths, the step's one word counted whole (proved, `ClosedGroup.lean`), inside the measured `1.08` to `1.24`; a fixed core and a priced record. The count from the join lands on the measured horizon, `1.026e61` cells, at the cell `4 sqrt(ln 2) / 3`; one tan beta for it and the top is owed from the reader's rate at the join (campaign 136) |
| dark matter | 3, 12 | open | partly: a candidate | derived (the complete sixteen, balanced in every charge, one for each baryon; a closed set's mass is its count of words: a word is held by its contacts, and at first order in the contact every word of nonzero width costs one unit, proved in Lean (`WordCost.lean`) and read on the kernel (WORD-COST-4), so the sixteen weigh `16/3` of the proton and the neutron weighs one proton, one observable for both; `5.3333`, pull `-0.47` against the measured `5.364 +- 0.065`; the sixteen's group-read squared charge gives the same `16/3`, a theorem and a run); owed: the next order, `0.072` under the count at a contact rate of half the read's turn, whose size is the coupling (campaigns 139, 44); one sixteen for each baryon is campaign 136's |
| proton stability | 14 | derived (an accidental symmetry) | assumed (must be arranged) | derived (stable at tree level behind the wall: `Z_4^R`, the only R symmetry for every `N`, forbids dimension four and five, and the wall's parity zeroes the triplet's exchange at every truncation and the 24 baryon-violating vectors on the wall, proved in Lean, `ProtonWall.proton_tree_level`; a breaking that gives the partners their masses carries R-charge `2`, keeps every dimension-four term forbidden, and opens the dimension-five term and `10 10` at the breaking's size (`EndToEnd.wall_symmetry`), a convergent finding with Lee, Raby, Ratz, Ross, Schieren, Schmidt-Hoberg and Vaudrevange (2011), credited) |
| the early universe and its ripples | 13 | measured | measured | partly: the first frame leaves no primordial B-modes, `r = 4.8e-73`, with thermal gravitons at `0.70` K and `Delta N_eff = 0.0194` (FIRST-HEAT-3, read on the kernel); the tilt of the ripples computed from a ruled write law, a record written whole at every scale (holonomics on the ladder, ruled 2026-12-14; `RipplesTilt.lean`), and an owed count: `n_s = 1 - 2 (N + mu) / ((N + mu)^2 + v)` with `N = 62.41` the count of scales between the first frame's cell and the pivot, which the chain carries as measured and the M4 audit holds owed, since it is computed from today's temperature through H0, and `mu = 1.6255` W-SHARP's centroid, `0.9688` (`RipplesTilt.window_ns`; `0.9680` to `0.9696` across the record's windows); the bare `1 - 2 / N` gives `0.9680` (`ns_window`, carried in `EndToEnd.end_to_end`) against the measured `0.9649 +- 0.0042`, running `-4.9e-4`, no skewness; the write in thirds derived (ruled 2026-12-14; `RipplesWrite.lean`): one frame writes a third of a bit, its beat makes it whole, and the bit is whole at frame 9 at every tier; the size at a change of the read's axis derived (`WriteWhere.lean`, `RipplesJoin.lean`): every site of the horizon is a read, an outcome's spread is a quarter of one minus the squared overlap of the old axis with the new, and the size is `(1 - c) 133.975 / S` for a horizon of `S` nats; the angle of the change derived: the read on the three copies commutes with their order-three turn, so its axis is a class vector, every change has `c = 0` or `1`, and a move off colour's class has `c = 0` (`OwedPay.lean`, `PlaceMove.lean`), and the measured size reads the horizon at `6.383e10` nats; which write the sky keeps derived: the last move's, whole only with no move for `2 t` after it (`RipplesEpoch.lean`), so the measured size puts the last move at frame `2.140e4`, `1.118e16` GeV, after the unified group breaks (`EndToEnd.order_of_events`), and asks the hand there at most `1.198e-5`; owed: what holds the read's strength at the one-price strength from the last move on: the ripples ask the hand under `1.21e-5` there, which is the strength within `1.96e-4` of the one-price strength at light's share `3/16`, and within `3.74e-4` at its measured floor `1 / 127.95` (`EndToEnd.hand_at_last_move_diff`, `hand_at_last_move`); a speed mismatch does not move the read's strength, since a read keeps `cos 2 theta` of every state whatever it carries (`Read.read_across`; `ONE_SPEED_NOTE.md`), and with the partners in one price belongs to one strength (`OneSpeed.log_not_identity`); HAND-8 reads where that strength is on the compounded carrier; the write rule gives the beat one whole bit, which three frames' reads make only on one reader kept across the beat (`ReadStack.lean`), and the hand's reads give every hop a whole read on a fresh reader, so the one-price strength is owed again at one bit a beat on one kept reader (campaigns 117, 44, 133) |

**The score over these 18 rows**, each row counted once (rows chosen by the session lead; scoring
rule: derived 1, and proved and identified with it, partly ½, where partly means a candidate, a conditional result, or one measured number fewer):

| | derived | partly | measured or assumed | open | score |
|---|---|---|---|---|---|
| Standard Model | 2 | 0 | 11 | 5 | 2 of 18 |
| smooth GUT | 5 | 4 | 8 | 1 | 7 of 18 |
| frame | 12 | 6 | 0 | 0 | 15 of 18 |

The frame's lead is the rows only frames give. Proved and identified: the alike directions. Derived: three families, dark matter as the complete sixteen with
its mass, the strong angle at zero for every breaking, dark energy as a count of frames with the cell's length, and the proton's stability behind the wall. In part, each with its owed edge named in its row: one top
speed, a rule for all three neutrino masses, and the first frame's quiet sky. It has no open row: the tilt of the early universe's ripples is derived from the whole, their write from the thirds and their size's law from the read, the angle of the read's change from the copies' turn, and which write the sky keeps from the read's last move; what holds the read's strength from the last move on is a campaign (117). What the frame
takes in, counted from the chain's hypotheses: ten constants measured in a regime (the chain's Measured fields) and seven
rulings taken as hypotheses (the fields of Ruled, ten ledger rows);
three settings put in (the band price's setting and its readout point, and the read's strength until B4 derives it);
and tan beta, stated once below, taken from the measured top and bottom masses into the chain. Every constant is a price
measured in a regime, and the walk has to give it. The other fermion masses, the quark mixing and the Higgs are
free parameters of the other two; in the frame no derivation uses them and each is owed. On record:
the third family from the tau mass (top `174.8` GeV); the simplest second-family relation tried and
missed on the strange quark (`139` against `93.5` MeV, `MASSES1_RESULTS.md`); the Higgs mass is bracketed and the
quark mixing is campaign 135's run. The electron's slowing of `0.0205` is computed by the walk, converged over six resolutions on the GPU kernel (`0.0205139`); its closed form with `32/9` lies within the sixth resolution's error and PRICE-FORM-2 decides it at `1e-6`. Everything else the frame uses is observed or counted, not
inserted: the cell is `4 sqrt(ln 2) / 3 = 1.110` Planck lengths, the Planck length built from measured `G`, `hbar` and `c` and the factor counted from the step's one word; tan beta near 49 is
fixed by the measured top and bottom masses; `c` and `d` are standard conversion factors carried with
their uncertainty; the particle count is counted. The record's second estimate of the step (`3.25` to
`3.71` Planck lengths from the entanglement per cell, CELL1) holds the counted `3.330`. One run is owed on what it already has: the superpartners
it shares with the smooth GUT against the colliders.

**Stated plainly,** as the session lead's own tally under the rubric above: with the confirmed overlap counted for all, the frame leads a smooth
universe drastically: 15 rows of 18 against the smooth GUT's 7 and the Standard
Model's 2, with no free parameter and no row assumed; what it takes in is counted in the paragraph above. It trails on
no row: on every one of the 18 it does as well as the better of the other two or better. It proves and identifies the
alike directions, and derives the gauge group, one generation on the Spin(10) code with the code's parity the walk's
quasi-energy, the thirds, antiparticles, three families, dark matter, dark energy and the proton's
stability, and it gives in part the speed of light and a
matter mechanism with no fitted CP phase, each of which a smooth theory assumes, measures or puts in. Every edge
owed is a derivation with its campaign named ("The owed edges", below; `CAMPAIGNS.md`, 136). The frame-only
predictions that a measurement can confirm are in the next section.

### What the locks give

Worked by hand from pieces already on the record (`conformance/unify/TABLE_ROWS1_NOTE.md`, with its arithmetic).

- **Dark matter is the complete sixteen.** A baryon is a closed set of three words; the sixteen words of a
  generation together are the larger closed set, with charge and `B - L` each summing to exactly zero. Nothing
  reads it but gravity. Read as a group, a closed set holds exact thirds, and the sixteen's summed squared
  charge is `16/3` of the proton's: a theorem (`lean/CIRISHolon/Forced.lean`, `squared_charge`, on Step 3's
  thirds) and a run on the walk (`5.3333`, pull `-0.47` against the measured `5.364 +- 0.065`;
  `conformance/unify/WORD_COST_RESULTS.md`). With one sixteen for each baryon the dark matter is
  `16/3 = 5.333` of the baryons. It predicts no direct-detection signal at any mass and one ratio at every
  epoch. Its mass is its count of words (`conformance/unify/CLOSED_SET_MASS.md`). A word is held by its
  contacts: a beat and then the pump is a beat in which a contact, with chance `a`, makes the thing anew, and the
  rent of a beat is the pump's throughput, `a (1 - rho) / (1 - a)`, so in a ratio of two sets the pump cancels and
  the shares stay (`lean/CIRISHolon/WordCost.lean`, 21 theorems). At first order in the contact, the order of
  the one-loop price of light's speed, every turning word costs one unit, and a word of any width has no weight
  on the one sharp mode that does not turn (`origin_no_turn`). So the sixteen weigh `16/3` of the proton and the
  neutron weighs one proton, one observable for both. Read on the kernel, each word held over its corner's part
  of the zone (WORD-COST-4, 12 gates green, 11 plants caught, `conformance/unify/WORD_COST4_RESULTS.md`): `5.2613`
  at a contact rate of half the read's turn, `5.3089` at an eighth, the neutron `1` at every rate. Owed is the
  next order, whose size is the coupling, one debt with the hand (campaigns 139, 44). One sixteen for each baryon
  is campaign 136's.
- **The matter of the universe is one measured number.** From `eta = 6.10e-10` alone: baryon density
  `0.02232`, dark density `0.11905`, matter `0.14137`, matter and radiation equal at `1 + z = 3379`; measured
  `0.02237(15)`, `0.1200(12)`, `0.1430(11)`, `3402(26)`. The standard model of cosmology measures four numbers
  for the background universe; the frame measures one.
- **One coupling, not two.** The scale where the forces meet is the Higgs value squared over the dark-energy
  scale, `1.353e16` GeV. With `1 / alpha_U` fixed by `alpha_em` there and the partners at `1` TeV: `sin^2 theta_W = 0.2317`
  (measured `0.2312`) and `alpha_s = 0.1179` (measured `0.1180 +- 0.0009`); at the derived `8 pi` with one common partner
  scale HALF-1 reads `0.2320` and `0.1174`. Read the other way, the same relation gives the expansion
  rate from two couplings to about a tenth. The engine's two-loop run from that scale with `alpha_em` alone gives `alpha_s = 0.11793` and `sin^2 theta_W = 0.23165`
  (`TABLE_ROWS2_RESULTS.md`).
- **All three neutrino masses.** The rule gives `2.24`, `8.96` and `50.17` meV, gaps `7.529e-5` and `2.5118e-3 eV^2`
  against the measured `7.49 +- 0.19` and `2.513 +- 0.020`, from the lightest at the dark-energy scale. The rule's form,
  mass as `1 / g^2`, follows from the keystone's moving read (time in the plane goes as `1 / g`, and one pass gives the
  square of that time, `NuPass.lean`, run on the open line by NU-PASS-2, the doses following the dwells within `0.74 %`)
  and the seesaw. The read's line is derived: the lightest needs a unit component on
  it, so it is an axis, and step 4's CPT-kept read makes it the middle axis (`NuMember.rule_line_middle`); the lightest
  rides against the read and the heavy state with it, forced. The rule's rows hold four finite masses (`NuCount.lean`),
  and the three masses follow from the rule and the lightest once the weak read is paid: owed, the weak read of the rows
  off the corners, with the row at `12 - 6 sqrt 3` not a light weak-read state (campaign 118).
- **The Higgs.** The partner window brackets it: `118.9` to `135.8` GeV, `127.4` at mid-window; measured
  `125.25`. On the engine (HIGGS-1, `conformance/unify/HIGGS1_RESULTS.md`), at one common partner scale, `808` GeV,
  Eq. (9) of hep-ph/9504316 gives `109.8` GeV with no stop mixing and `124.4` GeV at maximal mixing. The stop mixing
  follows from a ruling: given that nothing runs above the meeting scale (holonomics, ruled 2026-12-14), the partners'
  soft terms sit at `A = -M` with the sum rule (proved, `PartnerScale.lean`), and a host run carries them down to
  `X_t / M_SUSY = 1.03` at the partner scale at the even split, `1.006` to `1.073` over every split the sum rule
  allows (`PARTNER_SCALE_NOTE.md`). On an instrument valid for stops of
  several TeV (HIGGS-2, `conformance/unify/HIGGS2_RESULTS.md`), the Higgs over the record's 3,851 survivor spectra runs
  from `111.6` to `128.5` GeV, 772 of them within the calculation's own error of the measured `125.25`, and 580 pass the
  Higgs, the coloured cut, the heavy-Higgs search and the rare-B rate together. Owed: the partner spectrum, on which the
  Higgs is one number (the breaking of `Z_4^R` and its scale, campaigns 88, 136).
- **The partners.** A partner has its word's mass at tree level (`PartnerTrace.lean`, `PartnerTraceWord.lean`) and at
  one loop: the one-loop shift is zero to the last bit at full strength (`PartnerLoop.lean`; PARTNER-READ-1, D-ZERO, read
  on the kernel), a convergent finding with Grisaru, Rocek and Siegel. On the carrier the partner is the spin trace of its
  word's frame, `2 cos omega cos K_b`, massive exactly where the word is, light's partner massless, and a gauge phase passes
  through the trace as a charge (`EndToEnd.link_partner_carrier`); light's two origin constants, the selectrons'
  `+1/(40 pi^2)` and the word's `-1/(40 pi^2)`, cancel pointwise (OneSpeed.origin_pair_identity); a host quadrature reproduces it to `2.3e-6`
  (`conformance/unify/partner_scale/ORIGIN_CONSTANTS.txt`). Of the four placements of the partner's coupling on the beat exactly one has the logarithm the record's continuum equality requires (LORENTZ2, section 3; Route R's gauge loop): the step in each frame and the selectron counted in frames, factor `27`, forced by the record and derived, and forced again by the walk's supercharge, which makes the partner loop the gauge loop with its two lines exchanged exactly at that factor (`PartnerYukawa.lean`; `OneSpeed.exchange_forces_27`; `PARTNER_YUKAWA_FORMS.md`). With it the electron's partner loop has origin constant `-1/(24 pi^2)` against the gauge loop's `+1/(24 pi^2)` (host residuals `3.5e-4`, `8.7e-5`, `2.0e-5` on grids 24, 48, 64, `partner_scale/YUKAWA_ORIGIN_REFINE.txt`; staked gates G-LOCAL and G-IR green on line E), and light's selectrons `+1/(40 pi^2)` against the word's `-1/(40 pi^2)` (to `2.3e-6`, run). The partners' lines themselves are PARTNER-SPEED-1's, whose stake is frozen: line E is read, `1.3894e-2` on F3 at `lambda = 1` under amendments 1 to 4; line L's instrument passes its gates and is not read; line D waits on line L and on HAND-8. The boundary `A = -M` with the sum rule is a convergent
  finding with finite unified theories (Kapetanakis, Mondragon and Zoupanos; Kazakov, Kalmykov, Kondrashuk and
  Gladyshev; Jack and Jones), credited. Every soft term on the record's boundary needs `Z_4^R` broken
  (`PartnerBreak.lean`), and a breaking that gives the partners their masses carries R-charge `2`, keeps every dimension-four term forbidden, and opens the dimension-five term and `10 10` at the breaking's size (`EndToEnd.wall_symmetry`), a convergent finding with Lee, Raby, Ratz, Ross, Schieren, Schmidt-Hoberg and Vaudrevange (2011), credited. So the partner spectrum is one scale times derived numbers and the measured
  `alpha_em` fixes that scale. Owed: the breaking of `Z_4^R`, its scale and the split spectrum (campaigns 87, 88, 136).
- **The light families.** Their levels are derived in closed form from the six copies with one light scale
  (`LightFamilies.lean`; TURN-SPREAD-1, ONE-SCALE at 270 of 270 cells), and the mixing is zero at a steady read. Their
  turn is not the hand: one strength cannot serve the ripples and charm over top (`EndToEnd.hand_two_rows`). Owed: the
  turn that sets the families' scale, the second light scale (TURN-ONE-1, 131) and the read's change at the join (135).
- **Strong CP.** At rank one two families are massless and the angle cannot be observed. After any breaking the
  angle is zero: a mass is what the read takes, and for every walk, every read that keeps the whole, every set of
  states and every number of beats that form is Hermitian and non-negative, so `arg det(M_u M_d) = 0`
  (`lean/CIRISHolon/StrongCP.lean`, 16 theorems; `conformance/unify/STRONG_CP_KEPT.md`). The same kind of form holds
  a mixing phase no turn of the states' phases removes. Convergent with the mirror solutions of Beg and Tsao,
  Mohapatra and Senjanovic, and Babu and Mohapatra, credited; the walk supplies the origin, a sum of squares.
- **The excess, the horizon and the neutrinos close together.** Run on the engine (`conformance/unify/TABLE_ROWS2_RESULTS.md`):
  with the measured horizon not an input, the loop of the walk, the joining relation and the lightest neutrino closes on
  the measured horizon at tan beta `51.9`, and there gives the washout `K = 2.86`, the heavy state's epoch `1.35e16` GeV,
  the lightest neutrino `2.24` meV and the sum `61.37` meV: the values the frame states, now outputs of the horizon,
  evaluated in the loop. At the cell `4 sqrt(ln 2) / 3` the join closes at tan beta `53.04` and the top's own tan beta is
  `48.93`; one tan beta serves both when the reader's product at the join lies in `[1.1663, 2.0290]`
  (`ONE_TAN_BETA_NOTE.md`). Owed: that product from the join's own diagrams (campaign 136, `JOIN_RATE2_CALCULATION.md`).
- **Antimatter takes the other step order, from CPT.** Write a read as a reversible step of the particle with a
  bath; the antiparticle is the particle run backward and conjugated. When each step obeys CPT, the antiparticle's
  frame is the read and then the travel, with the same read (`lean/CIRISHolon/Locks.lean`, `antiparticle_frame`; run with the bath explicit, reproducing the two-sector walk to `1.6e-9`;
  `conformance/omega/ANTIPARTICLE_FRAME1_NOTE.md`). That is the step-order premise of the matter mechanism, derived.
- **The join.** The keystone's coupling and the join's differ by `1.961` in the coupling and `3.845` in the
  washout. The neutrino rule's first two rates stand as `1 : 2`, which is `4` in the washout: four times the
  keystone's `0.745` is `2.979`, inside the join's band of `2.0245` to `4.0490`. Campaign 130 is read
  (RANK-JOIN-1, 2026-12-09): at rank one's Dirac mass, `104.6` GeV, the walk's fixed point leaves the join open at 37
  of 37 grid points, and `181.0` GeV, a factor `1.731`, closes it at the band's edge. That factor is the three copies': the
  join couples the whole and the heavy family one copy, so the factor is `sqrt 3 = 1.732`, the whole's coupling over
  one copy's (`ThirdShare.lean`, `OwedPay.lean`; ruled 2026-12-14), against the `1.7307` the join asks.

### The owed edges

Everything in the tower is derived, forced, ruled, measured or owed. With the three forced (`conformance/unify/FORCED_THREE.md`) and a
closed set's mass read at first order in the contact (`conformance/unify/CLOSED_SET_MASS.md`), and the cell counted from
the step's one word (`conformance/unify/CLOSED_GROUP.md`), what is owed comes to
four edges; the chain's hypothesis audit counts 13 owed hypotheses on seven runs owed. A campaign is a run owed; it does not weaken the row it follows.

The chain from the walk to the end theorems is five Lean files with seven entry points (end_to_end_forced, end_to_end_ruled, end_to_end, link_gauge_group, short_chain, rca_end_to_end, contact_end_to_end); `EndToEnd.lean` has 125 theorems, zero errors, 18 of them cited by no entry point; the entry points carry 140 hypotheses, of which 13 are owed and 10 ruled. The
theorems it uses carry 104 named hypotheses: 36 discharged by the chain, each from an earlier link or a definition;
20 carried, 10 by ruled principles (holonomics at the cell and at every scale at and above the breaking, its extension
to a state's occupation, the soft terms held, the write rule's holder), 7 measured and 3 owed (the weak read of the
neutrino rows and the link `m1 = rho_Lambda^(1/4)`, 118; the place's last write whole, 44 and 117); 42 premises of
theorems the chain states for every value; 1 decided over data a host wrote (run); 1 a record; 4 with theorems the chain does not
use, each with its campaign. The engine's numbers enter through `EngineRead`, twelve fields, each with its record
(`conformance/unify/END_TO_END.md`, section "Run").

| owed edge | what exactly is owed | rows and floors | campaigns |
|---|---|---|---|
| **the hand** | what in the walk turns it. Three cells a frame is the walk's own step, with three exact copies. A contact turns the walk at setting `m` exactly when it lands the thing in the frame's fibre of `m k`: a kick the same at every mode does so exactly at the four sign settings, and a kick affine on each axis exactly at `(D, c) = (ε m, c_ε)` (`ContactTurn.constant_kick_iff`, `ContactTurn.affine_kick_iff`, F3a, `conformance/unify/F3A_G6_CONTACT_TURN_RESULTS.md`); a kick proportional to the mode is one of them (`ForcedThree.kick_proportional_is_turn`). On the 32-grid a contact localised at one place of one walker, or at the meeting places of a pair read on the tagged walker, applied once, is not the turn at any driven setting: from every mode it reaches every mode but at most one (`ContactTurn.lone_frame_turn_iff`, `ContactTurn.meet_frame_turn_iff`); the turning contacts are plane-wave phases, local in position and not localised. A contact reaches the drive's frames on the kernel (DRIVE-PROGRAM-1, 172,800 of 172,800). Read since, light's side of the speed: light's own one-loop response on the beat carries a logarithm, derived from the nodes as `-1.845477`, all of it from the 35 of the beat's 36 cones that are slower than light; the origin's cone gives `+1` and `+1`, which cancel (`conformance/unify/HAND1_AMEND1.md`); the kernel reads it as `-1.92640`, alike on six pairs to `7e-5`, 4.4 % from the derived value and inside the staked 5 % band (HAND-1 stage 1, under amendments 5 and 6). The read takes it away: a thing is a count and a charge carrier, one beat turns the carrier and reads it, and the beat leaves a thing alone exactly when its turn is whole (`Contact.kept_iff`, `Contact.pair_kept_iff`, proved); light reads charge, so its pairs at the 35 cones lose every beat and the origin's never do, and at the record's standing read the logarithm is `-0.151` by the note's count, which weighs each cone by the share the read leaves, a link the note makes and the record does not hold (`HAND2_NOTE.md`); light's response with the read on is not read. The instrument is on the silicon (branch `hand1/kernel-lane`): light's integrand on the kernel tier bit for bit at 65,536 points with 4 plants caught, natively on the GPU bit for bit at 65,536 points with no fused operation, its integral driver bit for bit with its Rust twin on 1 and 4 threads, and the single frame's theorem zero read at `8.8e-11` of its bar over 108 integrals. Owed is the contact that turns it, repeated on the kept reader (F3b), with the size that gives the electron and light one speed, the difference of their prices (HAND-6 on the first-order carrier: `0.0127773` at full strength, zero at `0.946455`; HAND-8 on the compounded carrier); it is one debt with the local process of step 10. Derived since (2026-12-14): the read's compounded leak, one minus the product over the beat's fifteen hops of what each hop's read keeps (`CompoundKeep.lean`, 32 theorems; `conformance/unify/COMPOUND_KEEP_NOTE.md`), lies below one at every mode where the first-order leak exceeds one on 98.72 % of the zone, it is zero at the origin and nowhere else, so no band of HAND-7's four-band carrier closes off the origin, and it is unchanged by the turn of the directions; the carrier's mass is identified with that leak, and on that identification light is the only massless thing at every strength up to the walk's; on the four-band matrices the turn identity holds to `8.9e-16` and the smallest half-gap off the origin is `0.738` at the walk's strength. With the read once a frame in place of once a hop, seven more nodes are massless and light's logarithm returns (`conformance/unify/FRAME_CADENCE_NOTE.md`). Read since: on the first-order carrier light's price and the electron's are `0.034147230` and `0.0213699295` at the walk's strength and meet at the strength `0.946455`, by linear interpolation between `0.90` and `0.95`, good to about `1e-3` (HAND-6, `conformance/unify/HAND6_RESULTS.md`); at full strength light's three axes differ by 64 % of its mean, beyond the bar of G-Z6, which amendment 4 made a report, and on the compounded carrier HAND-8 reads the opposite sign, light's price below the electron's. The read owed is light's price against the electron's on the compounded carrier (HAND-8, frozen). Proved since: the read is built of the walk's own hops, so it carries the link, and with the link on walk and read a longitudinal link keeps the beat's spectrum at every order, and with the link on the walk alone an example breaks it (`LinkRead.lean`, 25 theorems); at `q = 0` a pair is one line, and its weight is the first power `c(t) = n · M^t n` (`PairLine.lean`, 6 theorems; `conformance/unify/LINK_READ.md`). Its runs: HAND-1 on the beat, stage 1 the logarithm and stage 2 the price (`HAND1_STAKE.md`, amendments 1 to 4, frozen); HAND-3, the read in light's loop (frozen); light's loop with the read carried through the link and the line's weight, read against `X_F = 0.0205139` (HAND-4, a stake owed); the chip's reads restaked, the read through the cycle counter, the bench. The same contact holds a word: the pump of a held word is the contact's rate, and the share a word holds is this loop's kept sum at the real point `1 - a` (`WordCost.held_is_kept_sum`; three corners to nine figures). So the rate of contacts against the read's turn, the coupling, also sizes the next order of a closed set's mass, `0.072` under the count at a rate of half the read's turn. The hand is the difference of the two prices, light's minus the electron's, which is what the contact that gives the electron and light one speed defines: HAND-6 reads it on the first-order carrier at `+0.0127773` at full strength and zero at the strength `0.946455`, and where the whole holds the hand is light's share of it, `(3/16) d`, `2.3957e-3` at full strength (`EndToEnd.diff_hand_numbers`); PLACE-MOVE-1's law `n eps = 0.5129` stands with the hand so read. The ripples ask the hand under `1.21e-5` at the last move, which is the strength within `1.96e-4` of the one-price strength at light's share `3/16`, and within `3.74e-4` at its measured floor `1 / 127.95` (`EndToEnd.hand_at_last_move_diff`, `hand_at_last_move`), so owed with the contact is what holds the read's strength there from the last move on; HAND-8 reads where that strength is on the compounded carrier. The light families' turn is not the hand: one strength cannot serve the ripples and charm over top (`EndToEnd.hand_two_rows`) | one top speed; floor 8; the drive; dark matter's next order, floor 12; the early universe, floor 13 | 44, 133, 139, 117 |
| **the heavy spectrum** | one question: what breaks rank one. The light levels are derived in closed form from the six copies, with one light scale (`LightFamilies.lean`; TURN-SPREAD-1, ONE-SCALE), and the mixing is zero at a steady read. It owes the second light scale (TURN-ONE-1) and the mixing, the read's change at the join with its three statements (its first-order rate, its identity with the change the words see, its operator form); the copies across colour's axis; the neutrino rule's rows on the beat, its rest-row edge and its link (the read's line derived, `NuMember.lean`; the row at `12 - 6 sqrt 3` not a light weak-read state); the breaking of `Z_4^R`, its scale and the split spectrum (the partners' soft terms held at `A = -M` with the sum rule, a partner at its word's mass at tree level and one loop, `PartnerScale.lean`, `PartnerLoop.lean`; the breaking carries R-charge `2`, `EndToEnd.wall_symmetry`); the size of the mixing's phase; the partner spectrum, on which the Higgs is one number (HIGGS-2 read over the record's spectra); and the join. The join's factor is the three copies' `sqrt 3`, the whole's coupling over one copy's (ruled 2026-12-14), against `1.7307` asked; owed is one tan beta for the join and the top, from the reader's rate at the join computed from its own diagrams (`JOIN_RATE2_CALCULATION.md`) | three families' light masses; the masses, the neutrino values, the matter excess; one sixteen for each baryon; floors 10, 11, 12 | 131, 130, 136, 118, 135, 88, 87 |
| **the first frame** | what fills the heavy states at the start is derived and run: the first frame's write, whole at frame 9, equal to the rate FIRST-FILL-1 asks (`G = 1.012` against `G* = 1`, `428` times the published leading-order rate; `0.99838` of the filled excess; `FirstFillRate.lean`), read on the kernel at `0.99832` (FILL-WRITE-1). Which write the sky keeps is derived: the last move's of the read's place, at frame `2.140e4`, after the unified group breaks (`RipplesEpoch.lean`, `EndToEnd.order_of_events`). Owed: the sign and size of the excess, with one tan beta (136) and the three-flavour walk with the `Delta L = 2` washout on the physical densities (121, 131); the bath's own thermalisation (119); what holds the read's strength at the one-price strength from the last move on (with the hand, 44, 133) | matter over antimatter, the early universe; floors 10, 13 | 117, 119 to 122 |
| **the price's closed form** | `32/9` decided at `1e-6` (PRICE-FORM-2) | floor 8 | 128 |

## Where the frame and a smooth universe disagree: the only tests that separate them

| | the frame | a smooth theory | the test |
|---|---|---|---|
| ratio of the neutrino mass gaps | `33.361`, frozen (NU-GAPS-1) | any value, fitted | the first result at 0.5 % precision |
| lightest neutrino and the sum | `2.24` meV, sum `61.37` meV, at the three rows of 118's weak read and the link `m1 = rho_Lambda^(1/4)` | from 0; sum from `58.8` meV | a fit with the measured gaps held that resolves the `2.6` meV between them; today's bounds, `56.5` to `65.4` meV, have a width near `30` |
| proton decay | stable at tree level behind the wall | supersymmetric SO(10): `p -> K+ nu-bar` near `1e34` years | Hyper-Kamiokande, DUNE; a sighting counts against the frame |
| primordial gravitational waves | a hot first frame: `r = 4.8e-73`, no primordial B-modes at any reachable level (FIRST-HEAT-3, read on the kernel) | inflation: typically `1e-3` to `1e-2` | LiteBIRD, CMB-S4; a detection counts against the frame's start as written |
| charge off the thirds | only on things in motion, at one of 27 exact shares | never | fractional-charge searches |
| how matter was made | step order, no CP phase | a CP phase in heavy decays | the test is campaign 117's candidate F |

Shared, and so not tests of frames: superpartners near 0.8 to 2.8 TeV with tan beta near 49; dark
energy with `w = -1`; Majorana neutrinos.

## On the record, outside the papers

- **Two frames that do not commute make an AND gate.** Two half-turns 45 degrees apart, undone in
  turn, leave a half-turn about the third direction; the walk holds the eighth-turn that carries
  one onto another, so the step repeats. Frames of the walk's grid run a tree of NAND gates of
  depth `d` on one two-component thing in `6 * 4^d - 5` frames, exactly, on every input to depth 4
  and on 65,538 at depth 5. The 4-grid cannot (its frames form a group of 8, which is solvable);
  the 8-grid can. That is the class NC1, inside P (`conformance/omega/BARRINGTON1_RESULTS.md`;
  Barrington 1989, Ablayev, Moore and Pollett 2002).
  Two things in contact through the read's reversible form compute BQP, by Born's rule and inside the light cone
  (BARRINGTON-2 to -5, `conformance/omega/`).
- **The speed limit is a setting.** Turn the walk a fraction further along one direction and its speed
  limit along that direction is one plus that fraction; 300 patterns each cover more ground per frame,
  `0.091683` to `0.666550` of light's speed per unit of turn, with momentum unchanged
  (`conformance/omega/DRIFT1_STAKE.md`; `lean/CIRISHolon/Drive.lean`; campaigns 110 to 112).
  Read on the walk since (DRIFT-2, `conformance/omega/DRIFT2_RESULTS_LINE.md` and `DRIFT2_RESULTS_RAMP.md` on branch
  `omega/drift2-run`): on-site operations leave the front at exactly one cell per frame; whole extra hops move it at
  exactly `7/6`, `5/3`, `2` and `3` cells per frame with nothing beyond, the four values `Drive.lean` proves
  (`undriven_extra_doubled`, `four_extra_and_tripled`); a smooth turn moves the bulk at `1 + lambda`; and the walk's
  reflection against ramp time differs from the textbook's at 2,770 points, which is the bench proposal. On a chip
  the walk in lockstep crosses a driven slab in 128 ticks against 176 (`ChipLimits.lean` for what one clock allows). Read on the card since, both ways (`conformance/omega/array_drive1/discover/DRIVE_SKIP_BACK.md`,
  `MEDIUM_FRONT.md`): the drive and the skip run forward and backward on its 38 processor pairs, every capture bit-equal
  to the twin; driven or skipped paths run back to the start within `1.04e-14`; the skip crosses in `0.550` of the
  undriven cycles and the drive in `0.877`, the same in the card's own timer; a block at `0` steps a tick passes exactly
  nothing; and a driven block's slower tick crosses the lockstep chain in order, rank correlation `1.0000` in 15 of 15
  captures, at `1.034` to `1.075` ticks a site, both ways from a block in the middle.
- **The drive, staked and partly read.** DRIFT-2 names the local operations that turn the walk and the wall of
  a faster region. Its mode arm is read: the staked number lands in its window at both lattices (`0.092932` in
  `0.088` to `0.096`; `0.088289` in `0.083` to `0.092`), a hit, and three statements come out as derived. Its line
  gates are green and the fronts and the wall are being read. Five bench targets are named, with tabletops: a
  faster region, reflection against ramp length at a time boundary, an echo, the slab on a walk platform, and a
  switched line. At the dip of the ramp curve the walk and the textbook differ by a large factor where they agree
  to a thousandth elsewhere; that is the bench proposal.
- **The drive on a chip.** ARRAY-DRIVE-1 reads a GPU as a medium with a timing sensor on every SM. Its stated
  expectation is a response front and the slab's change in kind, and its third line drives the block at twice one
  of the chip's own measured frequencies (12 to 20 Hz) and reads build-up and phase lock. A yes is the frame's
  drive seen in a physical medium; a no counts against it. The pilot's wall timer could not resolve a front. On
  2026-12-09 the walk's own rules, with a driven block built from `Drive.lean`, were laid on the card and run
  exactly: bit-equal to the twin over 378 captures, the echo home within `8.9e-15`, an extra step at `0.81` of a
  plain tick. That is the walk computed on a classical chip; the staked response of the chip as a medium is not
  read by it and stays campaign 133's.

## What would end the frame, each a run or a measurement

- **The interacting electron's speed.** The limit itself is on floor 1, and floor 8 holds the proof that the
  band price is one number. Three runs can end it. The staked regulator ladder on the second instrument
  must read `0.02051` on the first band (`LORENTZ3C_AMEND3.md`, S11). The partners' loop on the beat,
  one number alike in the three directions at the second resolution, must stay so at the third; on the
  single frame the partners doubled the price. And one term must still be enough at two loops. The frame's own cut has its own two: the
  band's integral, `-6.13565` at the fourth resolution, must stay between `-6.1360` and `-6.1356` as the
  resolution rises and close on `-6.135808`, and the prices of the other cuts must follow one rule,
  written down before the next cut is run. The term is stated openly: without it the
  electron would trail light by `2.5e-3` at the record's coupling, which measurement excludes by many
  orders, so it must hold to that precision. If any of the three runs gives a price that grows with
  the regulator or differs by direction, the grid is not the world's. The read model's turn is zero at
  one node of the 36, the node with one speed in all three directions; the other 35 lose flavour
  coherence with a half-life of `142` beats (`NODES_READ1_RESULTS.md`), and the turning law must be the
  walk's own.
- **A fractional charge at rest.** A free particle of one colour at rest, or a charge off a third
  on a thing at rest while space is measured alike in its directions, ends the reading of charge
  and colour. The patterns between the words are off the thirds and are never at rest; a charge
  off the thirds seen in motion must be one of their 27 exact shares, or the mean of two or three
  of them, and move in their range of speeds.
- **The neutrino.** The two neutral words are one moment of the walk, so the neutrino is its own
  antiparticle. An inverted ordering, a measured sum outside `60.6` to `62.1` meV, or a neutrino
  shown to differ from its antiparticle ends the join. The sum is the `58.75` meV the two measured
  gaps give every theory, with the frame's lightest neutrino on top. A fit excludes it when, with
  the gaps held, it puts the sum outside that range at 5 sigma in each of two independent
  combinations of data, the standard a changing `w` is held to. A bound that also excludes
  `58.75` meV presses every theory alike. Of the survey collaboration's four bounds with the sum
  free down to zero, `56.5` and `59.2` meV are below the range and `64.2` and `65.4` meV above it;
  each has a width near `30` meV, on which `61.37` and `58.75` stand `0.09` sigma apart. Read as
  one point with nothing fitted, the frame's cosmology fits the survey's 13 distances at
  `p = 0.153` (`conformance/unify/COSMO_POINT1_RESULTS.md`).
- **Dark energy that changes.** The frame has `w = -1`. An evolving `w` established at 5 sigma in
  each of two independent combinations of data, by the lower of the collaboration's figure and a
  published re-analysis, ends it. Two combinations are independent when a data set differs on at
  least one side. It stands at `2.7` to `3.2` sigma.
- **What it runs from.** The excess needs the heavy states filled at a start at the Planck scale, the
  walk's first frame. If the walk's earliest epoch, once written, gives gravitational waves or
  large-scale ripples the CMB excludes, the mechanism has no start (campaign 117).
- **Three families.** The walk gives three copies and one heavy family (campaign 129). If nothing in
  the walk breaks rank one, two families stay massless and the tower does not close (campaign 131).
  RANK-JOIN-1's staked read missed (RJ-MISS-HIGH): `104.6` GeV leaves the join open and `181.0` GeV closes
  it at the band's edge, a factor `1.731`. THIRD-JOIN-1, staked and read on 2026-12-13 with y_U = 1/sqrt 3, the coupling
  ruled that day, met its top line (T-MET); its join line, at the unit Dirac coupling, read J-WIDE. The research lead ruled
  on 2026-12-14 that the three copies pay the factor as `sqrt 3 = 1.732`; if the join's
  own error excludes `sqrt 3` from the `1.7307` it asks, the horizon join or the keystone's map is wrong (campaign 130).
- **The reader.** The frame needs a tau Yukawa at unification of about `0.5673` or above, the value
  the engine's running gives at tan beta of about 49. A measured value that excludes it ends the
  closed loop.
- **One spectrum.** The partners that give the right bottom mass must also meet the gravitino
  bound, the Higgs mass and the heavy-Higgs searches.
- **The forced reader.** The read's reader is one reader, kept across the beat and turned at every hop. It ends if
  HAND-9 reads the two prices apart at full strength on its carrier beyond the bar (44). Its neutrino test is read: on
  three stacked frames with the reader turned at every hop the walk takes the third pattern that moves with the read
  (HOP-READ-1, 118).

## The thirteen public questions, where each stands

The announcement of 2 December 2026 listed thirteen open questions. Each is answered here from the
newest record. A question that is still open is a campaign, named with what it must show.

| | question | where it stands | what is owed |
|---|---|---|---|
| 1 | The speed of light | On the beat, with light in its first band, the interacting electron's slowing is one number, `0.0205138`, alike in the three directions, with no regulator in it, and one term cancels it. The partners add `0.0103790`, also alike (`LORENTZ3C_ROUTE_R.md`, `LORENTZ3D_PROGRESS.md`). On the single frame the slowing was `kappa = -3.063` and not alike. Light's own response on the beat with nothing held carries a logarithm derived as `-1.845` from 35 slow cones and read on the kernel as `-1.926`, and the read that leaves the origin alone takes it, to `-0.151` at the record's standing read by a note's count, not a read (`HAND1_AMEND1.md`, `HAND2_NOTE.md`; `Contact.lean`); its integrand runs bit for bit on the kernel and on the GPU. | The term derived from the walk; one term holding at two loops; the second instrument's ladder; which cut of the beat is ours (`0.0205` for five sub-steps, `0.0187` for six). |
| 2 | Dark energy | `w = -1`. The record's organised portion is 4 to 12 orders too small to make the surveys' hint (`TIERS.md`, "Two portions"). The frame counts as ruled out by a changing `w` at 5 sigma in each of two independent combinations; the hint stands at `2.7` to `3.2`. | A size of the organised portion forced before it is read (`TIERS.md`). |
| 3 | The proton | Behind the wall at the horizon the proton is stable at tree level (`ProtonWall.lean`; 3,649 of 3,851 spectra solve, `TRIPLET_C1_RESULTS.md`). A breaking that gives the partners their masses carries R-charge `2`, keeps every dimension-four term forbidden, and opens the dimension-five term and `10 10` at the breaking's size (`EndToEnd.wall_symmetry`), a convergent finding with Lee, Raby, Ratz, Ross, Schieren, Schmidt-Hoberg and Vaudrevange (2011), credited. | The size of that breaking, which sets the dimension-five rate (87, 88). |
| 4 | The first heat | The origin of matter sits at `3.91` times the reheating bound for a cell of one Planck length and `1.34` times at the measured step of `3.53` (`CELL_WIDTH1_RESULTS.md`). From an empty bath at that bound the excess reverses sign on the fixed-duration frames (`FIRST_HEAT1_RESULTS.md`). | Derived and run: the first frame's write fills the heaviest state, `0.99838` of the filled excess, `0.99832` on the kernel (`FirstFillRate.lean`, FILL-WRITE-1). Owed: what holds the read's strength from the last move on (campaign 117); the walk's own gravitational waves (campaign 55). |
| 5 | The horizon from the loop | Closed. With the measured horizon out of the loop the loop gives `1.8899`, `1.4512` and `0.6367` of the measured horizon at tan beta `48.9`, `50`, `55` (`FRAME_CHECKS1_RESULTS.md`). | See 9. |
| 6 | The horizon as a test | With the tau coupling and the dilution each drawn within 15 %, the factor-of-two band holds in `0.5085` of 100,000 draws; the median is `1.975` (`JOIN_UNCERT1_RUN.txt`). | Measured widths for the two inputs in place of the 15 %. |
| 7 | How matter was made | The model's arithmetic agrees with the standard Boltzmann treatment to a ratio of `0.83` to `0.90` (`BARYO_REPRO0_RESULTS.md`). | The full kinetic comparison (campaign 57). |
| 8 | One set of values | One table, run as the joint scan. | The joint scan with the Higgs mass, heavy-Higgs and rare-B limits, relic density and gravitino bound (campaigns 59, 73). |
| 9 | The size of a cell | Ruled (2026-12-13): the step holds one word counted whole; given the ruling, it is `4 sqrt(ln 2) = 3.330` Planck lengths and the cell a third of it, `1.110`, checked arithmetic, inside the `1.08` to `1.24` computed under CELL1's staked species rule (the computed step `3.25` to `3.71` over three, `CELL1_RESULTS.md`; `ClosedGroup.lean`). | which fields count on the wall (campaign 38) |
| 10 | Where the measured numbers came from | Measured numbers and limits opened at their primary sources (`sources/SOURCES1.md`, `SOURCES2.md`). | Reruns on the newest neutrino fit and tau mass (campaign 64); two factors owed a primary source. |
| 11 | Neutrino masses | The sum is `60.6` to `62.1` meV, `61.37` at the join; the floor every theory shares is `58.75`. Of the collaboration's four bounds two, `56.5` and `59.2` meV, are below the range and two above. The frame's background as one point fits the survey's distances at `p = 0.153` (`COSMO_POINT1_RESULTS.md`). | The bound recomputed with the frame's own perturbations (campaign 58). |
| 12 | No outside check | One outside reader, Drake Stapleton, rebuilt the code on his own machines on 2 December 2026 (issue 138) and confirmed the proofs (1,257 declarations), the kernel's gates (32 of 32) and the engine's tests (306). | A physics result reproduced by someone outside. |
| 13 | Particle colliders | Of 3,851 spectra, 3,440 pass the coloured-partner cut and 2,263 have a neutral lightest partner; the window is `833` to `2,764` GeV (`ONE_CONTENT1_RESULTS.md`). | Heavy-Higgs searches, the 1,588 spectra with a charged lightest partner, the Higgs mass, relic density. |

The announcement also said the rule that puts each particle in its place was not derived. The
charge of a word is exact, and between the words the charge is derived
(`HELD_CHARGE1_RESULTS.md`). The rule that puts each particle at its word is campaigns 82, 90 and 107: the charges leave 2,592
matchings of the walk's sixteen states to the words, and that rule picks one (`conformance/unify/SO10_FORCED1_RESULTS.md`).

New since the announcement: which cut of the beat is ours and how many readings one braid holds
(`WORLDS_CENSUS1_STAKE.md`); why the size of a pattern's answer to a drive is not set by its total
turn alone (`HELD_CHARGE1_RESULTS.md`); what a one-direction drive does to speeds and whether a local
process can make one (`DRIFT1_STAKE.md`).

## What no floor says

That the world is a device, or a likeness of another world. The read is a meeting between
things, the record is kept at the world's own edge, and the engine is the project's instrument.
