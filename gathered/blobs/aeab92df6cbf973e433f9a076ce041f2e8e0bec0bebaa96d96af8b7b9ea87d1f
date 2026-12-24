# STABFID-45 Preregistration — Banking the `n = 9` and `n = 10` Exact Stabilizer-Fidelity Runs

*Frozen 2026-11-29 before any run of `stabfid4_n9_cuda.cu` or `stabfid5_n10_cuda.cu` (or of a
witness variant) for this campaign. `STABFID-4` (`stabfid4_n9_cuda.cu`, claimed `729/4096`) and
`STABFID-5` (`stabfid5_n10_cuda.cu`, claimed `1/4`) were merged WITHOUT a preregistration, a
fault plant or a results file (`STANCE.md`: "`STABFID-5` lacks a committed prereg/fault-check").
This is a BANKING and VERIFICATION campaign, NOT a blind one: both values were already seen
(§0). What it stakes is whether they survive an independent witness, a count, and plants.*

- `witness: none (finite exact integer computation; no Lean statement is claimed for stabilizer fidelity)`
- `misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-VACUOUS-SUCCESS, M-DEVICE-CLASS, M-STALE-INSTRUMENT, M-INEQUALITY-READ-AS-EQUALITY, M-NULL-MISSTAKE`
- **Carrier-sector statement (`M-PLANT-SECTOR`, `M-PLANT-OBS`):** The plants act on the
  `k = n` sector (full-support stabilizer states, flat = all of `F_2^n`) of each program, and
  the sector the plant acts on is nonzero in every gate: every full-support stabilizer state
  has overlap with the target that includes every amplitude, so a sign flip of one amplitude or
  of the `y = 0` term changes that state's overlap by exactly `±2` in integer units (P1, P2).
  P3 acts on the witness of record, which has `k >= 7` (nonzero: a flip of one amplitude of a
  `k >= 3` flat is a degree-`k` Boolean term and cannot be a stabilizer phase). P4 acts on the
  `k = n - 1` sector of the program, whose orbit-representative list is nonempty (`>= 1`
  representative; its device-side task count is nonzero in the clean run).

## 0. What is already known, and what was SEEN before this freeze (stated at full strength)

**The two targets (each defined from its definition; qubit `j` is bit `j` of the basis index `x`):**
- **T9** `|CCZ>^{⊗3}` on `n = 9`: `psi(x) = (-1)^{x0 x1 x2 + x3 x4 x5 + x6 x7 x8}`.
- **T10** `|K_5^(3)>^{⊗2}` on `n = 10`: `psi(x) = (-1)^{C(w0,3) + C(w1,3)}`, with `w0 = wt(x & 31)`,
  `w1 = wt((x >> 5) & 31)`; `C(w,3)` is the number of triples of ones in a block of five, so each
  block is the 5-qubit complete 3-uniform hypergraph state `|K_5^(3)>` (ten triples).
  All amplitudes `±2^{-n/2}`; the programs store the sign pattern and scale by `2^{n}` in integers.

**Values on record (both SEEN):**
- T9: `729/4096 = (9/16)^3`, from `stabfid4_n9_cuda.cu` (`GANTT3.md`, `STANCE.md`: "1.154 s").
- T10: `1/4`, from `stabfid5_n10_cuda.cu` (`STANCE.md`).
- **The single-copy value is in CONFLICT within the record.** The header of
  `stabfid5_n10_cuda.cu` states `F_stab(|K_5^(3)>) = 25/64`, giving a product bound `625/4096`,
  against which `1/4 = 1024/4096` would be a `1.64×` violation of multiplicativity. But
  `STABFID1_RESULTS.md` (SF-2, SF-3: exhaustive over all `2,423,520` five-qubit stabilizer
  states, bit-identical across `S = 1, 4, 8` shards) and `STABFID2_RESULTS.md` record
  `F_stab(K_5^(3)) = 1/2`, giving a product bound `(1/2)^2 = 1/4` — EQUAL to the T10 value on
  record. `25/64` has no source in the record. This campaign does not assume either: G2 decides it.
  Which one is true decides whether T10 is multiplicative (`1/4` vs `1/4`) or a violation.
- Multiplicativity facts cited (read from the record; the paper itself is NOT re-read here, no
  network): BBCCGH, `arXiv:1808.00128`, cited in this repo as "Theorem 3": if `psi` is
  stabilizer-aligned then `F(psi ⊗ phi) = F(psi) F(phi)` for every `phi`. `STAB_ALIGN_PREREG.md`
  exhausted `|CCZ>` at `n = 3` (`2,466` projectors); `STANCE.md` records all real cubic phase
  states on `5` qubits (both non-zero `GL(5,2)` orbits of `RM(3,5)/RM(2,5)`, `F = 9/16` and `1/2`)
  as aligned by `stab_align_exact.cpp`. `K_5^(3)` is a cubic 5-qubit phase state, so IF it is in
  that class then `F(K_5^(3) ⊗ K_5^(3)) = F(K_5^(3))^2` is a theorem consequence, and so is T9
  (`|CCZ>` aligned, three factors). G6 checks `K_5^(3)` itself instead of trusting the orbit claim.
- Whether non-multiplicativity of stabilizer fidelity for a pair of real 5-qubit states would be
  NEW is NOT established and needs a literature screen before any claim of novelty. This
  campaign makes no novelty claim in any branch.

## 1. The instrument's reductions, each with its proof or its test

All three programs maximise `|<s|psi>|^2` over stabilizer states `s`, written on a `k`-flat
`x0 + span(w_1..w_k)` of `F_2^n` as `s(x0 ⊕ W y) = 2^{-k/2} i^{c·y (as an integer sum)} (-1)^{Q(y) + b·y}`,
`Q` strictly-upper-triangular over `F_2` (`k(k-1)/2` bits), `b, c ∈ F_2^k`. Overlap squared is
`H^2 / 2^{n+k}` with `H = Σ_y psi'(y) (-1)^{...}` in integers.
1. **Count identity (derived here, checked arithmetically in G4):**
   `|S_n| = Σ_k [n,k]_2 · 2^{n-k} · 2^{k(k+3)/2} = 2^n Π_{j=1}^n (2^j+1)`, `[n,k]_2` the Gaussian
   binomial. The REAL states (`c = 0`) number `R_n = Σ_k [n,k]_2 2^{n-k} 2^{k(k+1)/2}`. Exact values:
   `|S_9| = 42,866,709,330,931,200`, `R_9 = 167,121,673,804,800`; `|S_10| = 87,876,754,128,408,960,000`,
   `R_10 = 171,466,837,323,724,800`. (The headers of both `.cu` files print different `|S_n|`
   — `169,289,679,595,212,800` and `87,880,687,546,967,982,080` — which are comment errors; the
   code's own `count_stab_exact` formula agrees with the values above.)
   Per sector, flats `[n,k]_2 2^{n-k}` and real states: `n = 9`: `k=6`: `6,304,280` / `13,221,033,410,560`;
   `k=7`: `173,740` / `46,637,976,125,440`; `k=8`: `1,022` / `70,231,305,224,192`; `k=9`: `1` / `35,184,372,088,832`;
   `k <= 6` together: `15,068,020,366,336`. `n = 10`: `k=8`: `697,004` / `47,897,750,162,898,944`;
   `k=9`: `2,046` / `71,987,225,293,750,272`; `k=10`: `1` / `36,028,797,018,963,968`;
   `k <= 7` together: `15,553,064,848,111,616`.
2. **Real-stabilizer reduction.** `i^w = (-1)^{C(w,2)} i^{w mod 2}` with `C(w,2) = Σ_{a<b in c} y_a y_b`,
   so `Q' = Q ⊕ Q_c` is a bijection on `Q`'s and, `psi` real, `|F_{Q',c}(b)|^2 = (G_{Q'}(b)^2 + G_{Q'}(b⊕c)^2)/2 <= max G^2`
   (cross terms vanish: `Re((1+i)^2/4) = 0`), with equality at `c = 0`. Proof checked here by hand
   (this paragraph); TESTED by G3-real (full complex enumeration vs real-only, in Python).
3. **Half-split.** Splitting off the last flat coordinate: `max_{q,b} |H_K| = max_{Q_lo}(max|H(f0)| + max|H(f1)|)`
   because the last column `q` of `Q` shifts the argument of `H(f1)` (a free translation of `b`) and
   `b_hi` fixes the relative sign. Proof by hand (this paragraph); TESTED by G3-half (a plain kernel
   with the the full enumeration of last columns and full FWHT vs the half-split kernel, on whole sectors at `K = 6, 7, 8`
   and PER TASK on sampled tasks at `K = 9, 10`).
4. **Automorphism quotient.** If `g` is a qubit permutation with `psi∘g = psi` (checked on all `2^n`
   amplitudes by the programs, re-checked in Python) then flats `F` and `gF` have equal best overlap.
   Rigorous iff the representatives' orbits partition ALL flats of the sector: G4 checks
   `Σ_reps (device-executed tasks / tasks per flat) × orbit size = [n,k]_2 2^{n-k}` EXACTLY. The `k = n`
   sector of T10 also quotients the intra-block graphs of the first `K-1 = 9` variables by `S_5 × S_4`
   (`34 × 11 = 374` representatives): rigorous iff `Σ_reps |orbit(g0)|·|orbit(g1)| = 2^10 · 2^6 = 65,536`
   (checked in G4, with the orbit sizes recomputed independently in Python) and the maximum over the
   `2^20` inter-block bits is invariant along an orbit (tested in G3-sym at `n = 10` on sampled labelled pairs).
5. **Cauchy-Schwarz.** `|H| <= 2^k` so `F_k <= 2^{k-n}`: every sector `k <= n-3` has `F <= 1/8`
   `< 625/4096 < 729/4096`, and `< 1/4`; proven (one line). The programs' own guard (`best > 1/8` before pruning) is
   re-run; G3-CS also runs the pruned sectors where feasible.
6. **The programs' "Total states covered" line prints a closed-form constant, not a measured
   count** (`count_stab_exact(n)`): `M-VACUOUS-SUCCESS`. The witness variants therefore tally the
   device's own executed tasks per flat/pair (G4).

## 2. Gates (the frozen bar for each is EXACT equality of exact integers/fractions unless a number is given)

- **G1 (independent witness, `n = 5, 9, 10`):** `stabfid45_verify.py` shares no code with the `.cu`
  files. Each witness (from the programs' argmax, or from G2's brute force at `n = 5`) is expanded
  into an explicit `2^n`-vector over `Z[i]` and certified (a) a genuine normalised stabilizer state:
  `n` independent (`F_2^{2n}` rank `n`) mutually commuting Pauli operators `ε X^a Z^u` are derived and each is
  APPLIED to the vector with exact result `= vector`; amplitudes are `0` or unit modulus on an affine
  support of size `2^k`; (b) the target rebuilt from its definition in §0 (not from the program's tables);
  (c) the exact squared overlap as a `Fraction`, which must EQUAL the program's claimed value.
  *Kill:* any of (a), (b), (c) fails for any of `n = 5, 9, 10`.
- **G2 (single copy `K_5^(3)`, `n = 5`):** two exhaustive methods that share nothing with the `.cu`
  code or each other: (A) all `2,423,520` states via the flat/`(c,Q,b)` form (count asserted =
  `2,423,520`), (B) all `75,735` Lagrangian subspaces × `32` signs through exact Pauli expectations
  (count asserted = `2,423,520`). Both must return the same exact `F_1`. Stated as an outcome, not a
  bar: `F_1 ∈ {1/2, 25/64, other}`. *Kill:* (A) and (B) disagree.
- **G3 (each reduction on/off; identical exact maxima):**
  - **G3-real:** full-complex (with `c`) vs real-only, in Python, on `K_5^(3)`, `|CCZ>^{⊗2}` (`n = 6`),
    `|CCZ>` and `5` seeded random `±1` real targets at `n = 4`: maxima EXACTLY equal.
  - **G3-half:** plain one-thread-per-task kernel (no packing, no shuffle, all last columns enumerated, full FWHT) vs
    the half-split kernel on the same flats: `n = 6` (`|CCZ>^{⊗2}`, `k = 6`), `n = 7` (`|CCZ>⊗|K_4^(3)>`,
    `k = 7` and the orbit flats of `k = 6`), `n = 8` (`|K_4^(3)>^{⊗2}`, `k = 8`, expected `81/256`):
    EXACTLY equal sector maxima. At `K = 9` (T9) and `K = 10` (T10): `64` seeded random tasks each, per-task
    `tot` from the GPU probe equals the Python brute force (max over all `2^{K-1}` last columns and
    `2^K` shifts) EXACTLY, on all `64`.
  - **G3-sym:** quotient on/off (identity group) at `n = 6, 7, 8, 9` (`k = n-1`, `k = n-2`); at `n = 10`
    (too large for the identity group: `2,046 × 2^28` tasks at `k = 9`) on `32` seeded random labelled flats
    per sector `k = 8, 9` and on `32` random labelled `(g0, g1)` pairs, each against its representative:
    EXACTLY equal maxima.
  - **G3-CS:** all `k` run at `n = 6, 7`; at `n = 9` the `k = 6` sector (orbit flats) and at `n = 10` a seeded
    sample of `2,000` `k = 7` flats (the full sector needs a `50,781,720`-flat dedupe, over the `3 GB` host cap):
    each maximum `<= 2^{k-n}`, and `<` the sector-`n` maximum.
- **G4 (instrument run and coverage count):** the full clean runs at `n = 9` and `n = 10` (witness variants
  with the per-flat/per-pair device task counters on) return the stated rationals `V9`, `V10`; device-side
  coverage, summed as `Σ_flat orbit × (executed tasks / tasks per flat) × 2^{K-1} 2^K`, equals the per-sector
  real-state counts of §1.1 EXACTLY (`35,184,372,088,832`, `70,231,305,224,192`, `46,637,976,125,440` at `n = 9`
  for `k = 9, 8, 7`; `36,028,797,018,963,968`, `71,987,225,293,750,272`, `47,897,750,162,898,944` at `n = 10` for
  `k = 10, 9, 8`); enumerated plus CS-pruned sectors `= R_9, R_10`; the Python identity
  `Σ_k [n,k]_2 2^{n-k} 2^{k(k+3)/2} = |S_n|` holds for `n = 1..10`. *Kill:* any count unequal by even 1.
- **G5 (record):** the witnesses are written to `conformance/rank/stabfid45_witnesses.json` (machine-readable:
  `n, k, x0, basis, Q` pairs, `q` column, `b`, generators, exact overlap) and every run's output is captured
  in `conformance/rank/stabfid45_raw.jsonl` / `.log`, each with the instrument commit hash.
- **G6 (alignment of the single copy, new, an upper-bound route independent of the search):**
  `stab_align_exact.cpp`'s `check_state` run on `K_5^(3)` (ten triples, from §0) via a new driver
  `stab_align_k5_driver.cpp`. Outcome, not bar: `ALIGNED` or `MISALIGNED`, with `F` printed and the
  existing SA-NEG mutation plant firing. Its per-rank subgroup counts equal the symplectic Gaussian binomials.
- **G7 (limits):** one RTX 4090 Laptop GPU, `nvidia-smi` shows it idle before each run; any single run over
  `600 s` is stopped and REPORTED (the problem is not cut down); host memory `< 3 GB` (`/usr/bin/time -v`).

## 3. Plants (each with the outcome that counts as it FAILING)

plants:
- **P1 (GPU fault, as `STABFID-3`'s `P-GPU-FAULT`):** `FAULT_SIGN` flips the sign of the `y = 0` term of `f0` in
  the `k = n` sector at `n = 6` (`|CCZ>^{⊗2}`, `81/256`), `n = 9` (T9) and `n = 10` (T10; ported to the `k = 10`
  kernel). Carrier: the full-support sector of each program, nonzero (§ carrier statement).
  *P1 FAILS iff* the faulty sector maximum EQUALS the clean sector maximum at any of the three `n`.
- **P2 (corrupted target):** (a) verifier-side, observable by construction: the target given to the verifier has
  one amplitude's sign flipped at a point within the witness's flat; *P2a FAILS iff* the verifier accepts
  (overlap `= claimed`). (b) instrument-side: the programs run on the target with one sign flipped
  at a seeded point; the `k = n` sector reads out the pair (sector maximum, number of tasks attaining the CLEAN
  sector maximum, from a second counting pass). *P2b FAILS iff* both entries equal the clean run's, at `n = 9` or `n = 10`.
  A flat that misses the flipped point is NOT claimed to change; the full-support sector always includes it.
- **P3 (non-stabilizer witness):** the verifier is given (i) the witness with one amplitude's sign flipped
  (`k >= 7`, so degree-`k` term), (ii) the witness with one amplitude multiplied by `i`, (iii) `|CCZ>` itself,
  (iv) a stabilizer vector with one unit amplitude replaced by `2`. *P3 FAILS iff* the verifier accepts ANY of (i)-(iv).
- **P4 (reduction deliberately broken):** the orbit-representative list of the `k = n-1` sector (T9 and T10) drops
  one representative (the last one, and separately the one of largest orbit). *P4 FAILS iff* the device-side
  coverage still equals the closed form of §1.1 (G4's check does not fire).

## 4. Outcome branches (exactly one per possible result)

Outcome space: **X** (instrument integrity: G2-agreement, G3 (all parts), G4 counts, G7, P1, P2, P3, P4 all pass) `∈ {pass, fail}`;
**W** (G1 at `n = 10`) `∈ {verified, not}`; **M** (`V10` vs `F_1^2`, `F_1` from G2) `∈ {less, equal, greater}`;
**A** (G6) `∈ {ALIGNED, MISALIGNED}`. For `n = 9`: **X**, **W9** (G1 at `n = 9`), **M9** (`V9` vs `729/4096`) `∈ {less, equal, greater}`.

- **B10-0 `[X = fail]`:** T10 NOT ESTABLISHED. Licenses: the failed gate or plant is reported and the value `1/4` stays code-only.
- **B10-1 `[X = pass, W = not]`:** T10 NOT ESTABLISHED; the witness check failing is the result. Licenses: report the failing object; nothing else.
- **B10-2 `[X = pass, W = verified, M = less]`:** impossible (the product witness `phi ⊗ phi` attains `F_1^2`); an instrument bug. Licenses: nothing banked.
- **B10-3 `[X = pass, W = verified, M = equal, A = ALIGNED]`:** T10 is MULTIPLICATIVE, `V10 = F_1^2`, witnessed exactly from below and
  supported from above by BOTH the exhaustive search and, via the cited theorem, the alignment of `K_5^(3)`. Licenses: bank `V10` as exact, `n = 10`.
- **B10-4 `[X = pass, W = verified, M = equal, A = MISALIGNED]`:** named branch "witness verified but the upper bound rests on reductions tested only at small `n`":
  `V10 = F_1^2` witnessed from below; "no better state" rests on the half-split/quotient/CS reductions, tested exactly at `n <= 9` and by sampling at `n = 10`. Licenses: bank the lower bound exactly and the equality at that stated strength.
- **B10-5 `[X = pass, W = verified, M = greater, A = MISALIGNED]`:** an exact, independently verified explicit
  counterexample to multiplicativity for a pair of real 5-qubit states (novelty NOT claimed); "no better state" rests on the reductions as in B10-4. Licenses: bank the witness; the value of `F` is a lower bound exactly and an equality at the strength stated.
- **B10-6 `[X = pass, W = verified, M = greater, A = ALIGNED]`:** CONTRADICTION between the verified witness and the cited theorem plus `stab_align_exact.cpp`; one of them is wrong. Licenses: nothing banked; both reported.

For `n = 9`:
- **B9-0 `[X = fail]`:** T9 NOT ESTABLISHED.
- **B9-1 `[X = pass, W9 = not]`:** T9 NOT ESTABLISHED; report the failing object.
- **B9-2 `[X = pass, W9 = verified, M9 = equal]`:** the proved value `729/4096` confirmed end to end by the instrument at `n = 9`, referee = the multiplicativity theorem (all three `|CCZ>` aligned). Licenses: bank as an instrument check.
- **B9-3 `[X = pass, W9 = verified, M9 = greater]`:** contradicts the cited theorem; nothing banked; both reported.
- **B9-4 `[X = pass, W9 = verified, M9 = less]`:** impossible (product witness); instrument bug; nothing banked.

A gate or stake that fails stays failed; an error in a test or in this file is fixed by an AMENDMENT file committed alone before any re-run.

## 5. Order, files, limits

New files: `stabfid45_verify.py`; `stabfid4_n9_witness_cuda.cu`; `stabfid5_n10_witness_cuda.cu`;
`stab_align_k5_driver.cpp`; `stabfid45_raw.jsonl`; `stabfid45_witnesses.json`; `STABFID45_RESULTS.md`. The
original `.cu` files are left untouched. Compile: `nvcc -O3 -arch=sm_89 -std=c++17`; zero floating point in the
kernels and in the Python expansion (`int`, `Fraction`, Python big integers; `numpy` only where an overflow
is impossible and said so). Device class: results are integers, device-independent (`M-DEVICE-CLASS` does not
bite) but the run records the device name. Each numbered step is its own commit; this file is committed alone.
