# STAB-ALIGN Amendment 2 — the plants that can fire, the Rust instrument of record, and n = 7

*Dated 2026-11-29. Written after the n <= 6 results of the frozen campaign (`fe179e0`, `45177ca`) and
after Amendment 1 (which named the two holes), and BEFORE any staked n = 7 run. Alters no stake, bar,
kill, plant, state or scope of `STAB_ALIGN_PREREG.md`; adds an instrument, plants, a scope item (n = 7)
and a sharding rule. Where something ran before this text was committed, it is listed under "What
ran before this amendment" and is not hidden.*

- `witness: none (the claim is a finite exact-integer enumeration; no theorem in lean/CIRISHolon/ instantiates stabilizer alignment of a Boolean phase state. The cross-checks that exist are evidence and not a Lean witness: the Rust module engine/crates/holon/src/stabalign.rs, whose Pauli table and product signs are tested against explicit operator application through stabfid::apply_pauli and whose pure-state level is tested against stabfid::brute_fidelity; the C++ program stab_align_exact.cpp kept as referee, whose output is the committed fixture conformance/rank/stab_align_referee_cpp.txt; and stab_align_verify_independent.py from Amendment 1)`
- `misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-DEVICE-CLASS`
  - `M-PLANT-OBS`: the frozen plants SA-1 and SA-2 are stabilizer-aligned states and cannot observe a violation. This amendment adds plants that live in the violation sector (below); the one kind it could not obtain, a genuinely non-aligned STATE at n = 4 to 6, was searched for and not found, and that is stated as such.
  - `M-PLANT-SECTOR`: stated in the section "The plants, carrier and sector" below, before the runs.
  - `M-DEVICE-CLASS`: the frozen scope priced n = 7 on a GPU. The n = 7 run of this amendment is the exact integer CPU kernel (i64 tables, u128 verdict arithmetic), one core, so no device-class question arises; no GPU rung is claimed.

## 1. What the two holes were

1. No plant fired the violation detector above three qubits: SA-1 and SA-2 are aligned, and SA-NEG
   (committed after the freeze, `45177ca`) fires at n = 3 only.
2. The frozen scope names n = 4 to 7; the C++ program stops at n = 6 and no n = 7 run existed.

## 2. The criterion and the theorem are Bravyi et al.'s

The stabilizer-alignment criterion and its multiplicativity theorem are those of Bravyi, Browne, Calpin,
Campbell, Gosset and Howard (arXiv:1808.00128, Quantum 3, 181 (2019)): Definition 9, Lemma 11,
Corollaries 3 and 4, and THEOREM 5. The frozen text's "BBCCGH Theorem 3" is a mis-citation (corrected
on main at `8466f97`); the theorem that stabilizer fidelity is multiplicative when the factors are
aligned is Theorem 5. This programme's result is an enumeration over classes of states, and so a
CONVERGENT FINDING on their criterion, not the criterion itself.

By Corollary 4 as cited, a state with stabilizer fidelity `F >= 1/4` is stabilizer-aligned without any
search over projectors. The thirteen states the C++ program runs have (read from the referee fixture):

| state | n | F |
|---|---|---|
| CCZ | 3 | 9/16 |
| SA-1 `+^n` | 4, 5, 6 | 1 |
| SA-2 CCZ x `+^(n-3)` | 4, 5, 6 | 9/16 |
| CCCCZ | 4 | 49/64 |
| C5-2 | 5 | 1/2 |
| CCCCCZ | 5 | 225/256 |
| C6-2 | 6 | 1/2 |
| C6-3 (5-term irreducible) | 6 | 1/4 |
| C6-4 (CCZ x CCZ) | 6 | 81/256 |
| C6-5 (3-term irreducible) | 6 | 9/32 |

Every one has `F >= 1/4` (C6-3 exactly 1/4, on the closed edge). **So, for all thirteen, the
enumeration is a consistency check on the engine, not the evidence that the state is aligned; the
alignment of each follows from Corollary 4.** The same holds at n = 7 for every orbit whose exact `F`
(read from the run, rank `n`) is at least 1/4; for an orbit with `F < 1/4` the enumeration would be the
only evidence, and the results file states which orbits are which.

## 3. The instrument of record

From here on the instrument of record is the Rust module `engine/crates/holon/src/stabalign.rs`
(first committed `a579718`, with the shard hash added `16f28e2` and the `Bound` API `bd15b6d`; its tests are
`engine/crates/holon/tests/stabalign.rs`, committed before the module at `01c0812`), driven by
`engine/crates/holon/src/bin/holon-stabalign.rs` (`7907f4d`). The C++ `stab_align_exact.cpp` is kept as
the referee only: it was compiled and run once (`g++ 13.3.0`, one core, 178 s), its output is the committed
fixture, and it is not extended. The definition of "aligned" is reproduced word for word in the doc
comment of `stabalign.rs`: for every stabilizer projector `Pi_{G,s}` of rank `2^k`,
`<psi|Pi_{G,s}|psi> <= 2^{k/2} F(psi)`, evaluated exactly as `(A_r q)^2 <= 2^{n+r} (N p)^2` with
`F = p/q`. No floating point enters any verdict (floating point appears only in display strings).

The enumeration visits every isotropic subspace once (reduced echelon chains), takes all `2^r` signs of
each by one exact Walsh-Hadamard transform, and prunes by one rule only: a descendant of an
isotropic subspace has overlap at most that of the subspace times a projector, so a node whose best
overlap `u` at dimension `c` satisfies `u 2^{r-c} <= A_r*` (an attained incumbent) for every `r > c`
cannot improve any rank maximum. The exhaustive mode never prunes; its subspace counts equal the
symplectic Gaussian binomial for `n <= 5` and the pruned maxima equal the exhaustive ones (tests).

## 4. The orbits at n = 7

The group is `GL(7,2)` acting on `RM(3,7)/RM(2,7)`; a class modulo degree <= 2 is a trivector in
`wedge^3 F_2^7`, i.e. a subset of the 35 squarefree cubic monomials (packed word, bit order
`(a<b<c)` lexicographic). The affine translations only move lower-degree terms, so `AGL` and `GL` give
the same orbits on classes. The count of orbits is cross-checked three ways: (a) the Rust orbit
enumeration reproduces the frozen sizes at n = 5 (1, 155, 868) and n = 6 (1, 1395, 54684, 166656,
357120, 468720, total 2^20); (b) an independent Burnside count over the classes of
`GL(n,2)` (rational canonical form of each class, class equation checked) gives 3, 6 and 12 orbits at n = 5, 6, 7 on
trivectors, with 27, 60 and 117 classes; (c) for n = 7, an invariant (histogram of the ranks of the
127 alternating forms `T(a,.,.)`, number of zero pairs, span dimension) takes 12 distinct values on
the sums of at most five monomials and on 20000 random trivectors, equal to Burnside's 12, so each
value is exactly one orbit. Of the 12, one is the zero trivector; the **11 non-zero orbits** are the
n = 7 scope. The representative of record of each orbit is the least packed word found by that search
(not proven the least in the orbit; any representative is equivalent by the group action).

Canonical order of the 11 (ascending representative, packed words): 1, 36, 656, 32840, 33424, 36864,
36880, 656576, 656640, 138371997, 34871296.

## 5. The plants, carrier and sector

State plants. Bounded search for a real state that is genuinely NOT aligned, by hill-climbing on the
largest `rho_r^2` over `r < n` among integer vectors with small amplitudes, exact arithmetic:
n = 4: 541,341 evaluations (amplitudes in -2..2, 120 s) and 884,979 (in -6..6, 200 s); n = 5: 52,779
evaluations (-2..2, 480 s); n = 6: 219 evaluations (-2..2, 503 s). No violating state was found; the best
`rho^2` reached was 0.6839 to 0.6859 against the threshold 1. **No violating state found at n = 4, 5, 6;
no state plant exists at those n, and none is faked.** Consequence: the detector has not been shown to
fire on a genuinely non-aligned state at n >= 4. (BBCCGH report non-aligned states only for specially
built examples at larger n; the search here is bounded and says nothing beyond its range.)

Instrument plants, in `tests/stabalign.rs`, each run at n = 4, 5 and 6 (the P-NEG plant also at n = 7 through
`n7merge`): carrier is the exact per-rank maximum table of the state; each plant is nonzero in the violation sector (an overlap above the bound), and the sector it acts on is that one.
- P-NEG: the frozen bound with its `2^{k/2}` factor removed. FAIL: the verdict stays ALIGNED, or rank 0 is not among the flagged ranks.
- P-MOVED: the threshold moved to 999/1000 of the largest true `rho^2` over `r < n`. FAIL: the flagged ranks differ from the exact set of ranks above the moved threshold, or the top rank is not flagged; on the cell edge itself (threshold equal to that margin) nothing at `r < n` may flag.
- P-SKIP: the rank carrying that margin is never evaluated. FAIL: its reported maximum is non-zero, or the moved-threshold verdict still flags it.
- P-PLUS: only the all-plus sign vector is considered. FAIL: at some n no state in the list has any maximum that moves. P-TRUNC: only the first 40 children of every node are considered (n <= 5 only, cost). FAIL: no maximum moves at that n.
- P-CORR: one sign of an orbit representative flipped. FAIL: every per-rank maximum and `F` unchanged (run at n = 4, 5, 6).
Two of these tests were revised after failing, and the revision is recorded here: the P-PLUS test was
first written as "some state at each n has a moved maximum" over the phase states, and failed at
n = 4 (|CCCCZ>, every maximum is carried by the all-plus sign vector) and then at n = 5 (no phase state in
the list has a maximum off the plus sign); the test was changed to add one non-phase real vector at each
n. What was wrong was the test's choice of states; the instrument's behaviour did not change (`06bef17`).

## 6. What ran before this amendment (disclosed)

The test suite, including the Rust reproduction of the C++ per-rank ratios and `F` at every n <= 6 state
(S-B below), was run before this text was committed: it was committed first (`01c0812`) and its last full
run is 20 passed, 0 failed, release mode, 380 s (`06bef17`). The state-plant searches above ran before
it. Three n = 7 timing runs ran, unsharded, to size the shards: `x0x1x2` (packed 1) took 247.5 s
compute and read ALIGNED with `F = 9/16`; the `x0x1x4 + x0x2x3` type (packed 36) took 119.0 s, ALIGNED
with `F = 1/2`; the heaviest orbit (packed 34871296) exceeded 600 s unsharded, and its shard 0 of 16
took 281 s with no verdict read. Those verdicts are not counted: both orbits are re-run in the ledger
under the rule below.

## 7. Stakes

- **S-A.** Every n = 7 cubic orbit that is run reads ALIGNED (every rank `rho_r^2 <= 1`). A VIOLATED
  orbit would be a counterexample to the campaign's expectation and an important result in its own right;
  it would be reported with its witness projector and not explained away, and its `F` and the exact
  `A(G,s)` checked by `explicit_a` (operator application, a different route) before any statement.
- **S-B.** The Rust re-derivation reproduces the frozen results exactly: for the thirteen states, `F` and
  the per-rank ratios to the four decimals the referee prints, and the verdict, with the orbit lists of
  n = 4 (sizes 1, 15, 16), n = 5 (1, 155, 868) and n = 6 (the six sizes above). Read from the test run of
  section 6.
- **S-C.** Every instrument plant of section 5 fires at every n it is run (n = 4, 5, 6, and P-NEG at n = 7).
  The state-plant clause is NOT met and is recorded as "none found" (section 5); S-C is judged on the
  instrument plants only and says so.

## 8. n = 7: sharding, ledger and coverage rule

A shard is `(orbit, i, k)`: the depth-2 nodes `{g1,g2}` with `shard_of(g1,g2,k) = i`, plus the shared
depth-1 evaluation. Shard `i` of `k` is exactly the union of shards `i` and `i+k` of `2k`, so a shard
that would pass 600 s is re-run split, with no other shard changed. Shards are run by
`holon-stabalign n7shard LEDGER PACKED K`, one per scheduler job (`--peak 1`, low priority while the box's
release wave holds, `--wait 86400`), each seeded with the maxima already in the ledger for that orbit and
appending one line `orbit, i, k, compute_secs, A_0..A_7, witnesses`. The command for the next job
is the same command; it picks the lowest unfinished shard. `n7merge LEDGER PACKED K` prints coverage and,
only when all `k` shards are in, the exact verdict and the P-NEG plant.

Shard counts: `k = 4` for packed 1 and 36 (measured 247 s and 119 s whole); `k = 16` for the other nine
(measured 281 s for shard 0 of 16 of the heaviest, unseeded). The full run is 8 + 9 x 16 = 152 shards,
more than the forty this one-core box affords, so the **coverage rule** is fixed now: run shards in
canonical orbit order, orbit by orbit, until 20 shards are done; the coverage reported is "k of 11 orbits"
counting only orbits with every shard in. The remainder is owed, and the resume command is exactly
`holon-stabalign n7shard conformance/rank/stab_align_n7_ledger.tsv PACKED K` repeated.

## 9. What each outcome licenses

- S-A met on the orbits run: the theorem's hypothesis is verified in exact arithmetic for those orbits,
  and multiplicativity (Theorem 5) holds for tensor products of them with any aligned state; for orbits
  with `F >= 1/4` this is a consistency check on Corollary 4, said in those words. It licenses nothing
  for the orbits not run.
- Any VIOLATED orbit: a counterexample to the expectation that every n = 7 cubic phase state is aligned,
  with a machine-checkable witness.
- S-B failing: the Rust instrument is not a faithful re-derivation and no n = 7 verdict is cited.
- S-C failing at any n: the detector is blind at that n and the verdicts at that n are void.

## 10. The stake S-A in the pre-review convention

The quantity is `rho^2`, the largest squared margin over `r < n`; the exact fractions are in the ledger and the
table below shows paper values from the cases already computed (CCZ with the rank factor removed, rank 0, reads `1.7778^2`).

```prereview
[
 {"kind": "stake", "id": "S-A", "quantity": "max rho^2 over r < n",
  "margin": 0.05, "margin_reason": "rho^2 is an exact fraction; the table's cells sit well clear of the edge 1",
  "regions": [{"name": "MET", "hi": 1.0}, {"name": "KILL", "lo": 1.0}],
  "separates": [["aligned", "violated"]],
  "table": [{"hypothesis": "aligned", "label": "CCZ, n = 3, frozen bound", "reads": 0.6173, "expect": "MET"},
            {"hypothesis": "violated", "label": "CCZ with the rank factor removed, rank 0", "reads": 3.1605, "expect": "KILL"}]},
 {"kind": "plant", "id": "P-aligned", "stake": "S-A", "lands": 0.5, "must": "MET"},
 {"kind": "plant", "id": "P-NEG", "stake": "S-A", "lands": 3.1605, "must": "KILL"},
 {"kind": "branches", "outcomes": {"gate": ["pass", "fail"], "S-A": ["MET", "KILL"]},
  "branches": [{"id": "void", "when": {"gate": ["fail"]}},
               {"id": "aligned", "when": {"gate": ["pass"], "S-A": ["MET"]}},
               {"id": "counterexample", "when": {"gate": ["pass"], "S-A": ["KILL"]}}]},
 {"kind": "new_files", "paths": ["conformance/rank/stab_align_n7_ledger.tsv", "conformance/rank/STAB_ALIGN_RESULTS_2.md"]}
]
```
