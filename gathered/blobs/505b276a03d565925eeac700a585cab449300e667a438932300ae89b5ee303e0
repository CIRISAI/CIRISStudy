# WORD-STAB-1 stake: the four-bit word states against the 36,720 stabilizer states

Frozen 2026-12-02 after one adversarial review (a Sonnet reader, read-only, blind; its findings are folded in below). Written before any number below is computed. Committed alone.

## 0. Where this stands beside STABFID-6B

`STABFID6B_PREREG.md` (frozen 2026-11-29) asks whether any 4-qubit state has stabilizer fidelity
`F < 1/4`; a yes is a non-aligned state and, with its conjugate, an 8-qubit pair that breaks
multiplicativity (BBCCGH, arXiv:1808.00128, Theorem 5). Its candidate slot is closed and empty
(`STABFID6B_SLOT.md`), so no state can be added to it, and its instrument is not built.

The lead's word, 2026-12-02: open that question with the word construction. This is therefore a
separate campaign with its own family. It asks the same question of one finite family and answers it
exhaustively and exactly. **Consequence for STABFID-6B, recorded here before the run:** after this
run, exact fidelities of 4-qubit states of this family have been computed and read, so 6B's sentence
"no value of F of any 4-qubit state was computed" no longer holds for the programme. None of 6B's
start states is literally in this family except `f = 0` (its phase family is over `Z_8`, this one
over `Z_3`); membership of a 6B start up to Clifford equivalence is not checked. No state found here
may be added to 6B's starts. Further consequences, admitted before the run: (i) outcome B2 below
answers 6B's own question, and 6B's search and branches then need a dated amendment; (ii) outcome B3
puts an exact family minimum and the structure of its minimisers on the record, a seen value that
6B's priors (its §0.3 and §7) were written without; (iii) 6B's §0.4 reading of four papers is done
(`STABFID6B_SLOT.md`: none states a 4-qubit minimum) and applies here unchanged. Whether 6B's freeze
is amended, and how, is the lead's ruling after this run.

## 1. The family

A word is four bits `x = (x0, x1, x2, x3)`: `x0` the beat bit, `x1..x3` the three step bits
(`FRAME_THIRDS1_RESULTS.md`, `CAMPAIGNS.md` 90). The frame's unit is a third, so the phases are
cube roots of one. The family is every state

`psi_f = (1/4) sum_x w^{f(x)} |x>`, `w = exp(2 pi i / 3)`,

`f` a polynomial over `Z_3` in the 15 non-constant multilinear monomials of the four bits: `3^15 =
14,348,907` states, which is every assignment of a cube-root phase to each word up to a global phase.
The charge word state is `f = 2 (x1 + x2 + x3)` (phase `exp(2 pi i Q)`, `Q = x0 - (x1+x2+x3)/3`).
Since the stabilizer set is closed under complex conjugation, `F(psi_f) = F(psi_{-f})`; the run
evaluates one of each pair and `f = 0`: `7,174,454` states. The representative: the monomials are
ordered by their bit mask `1..15` (bit `i` of the mask is `x_i`), and the first non-zero coefficient
in that order is 1.

## 2. The instrument

`engine/crates/holon/examples/wordstab.rs`, std only, sharing no code with `stabfid.rs` or
`stabalign.rs`.
- **The stabilizer set** by breadth-first closure of `|0000>` under `H`, `S` on each qubit and `CNOT`
  on each ordered pair, each vector in `Z[i]^16` divided exactly by its first non-zero entry; the
  code asserts every resulting entry is exactly one of `0, 1, i, -1, -i`.
- **Screen**: `F(psi_f) = max_s |<s|psi_f>|^2` in `f64` for every state of §1.
  The screen's error is below `1e-13` (16 terms of relative error `2e-16`), so a true `F < 1/4`
  cannot screen at or above `0.26`.
- **Exact pass**: for the 64 lowest states of the screen, every state with screened `F < 0.26`, every
  state within `1e-9` of the screen's minimum (so a tie class is never cut), and the charge word
  state, `<s|psi_f>` is computed in `Z[zeta_12]` (`i = zeta^3`, `w = zeta^4`), so
  `32 * 2^k * |<s|psi>|^2 = P + Q sqrt(3)` with integers `P, Q` (`2^k` the support of `s`; `16 * 2^k`
  already clears the denominators, so `P` and `Q` are even). Maxima across different `k` are compared
  by cross-multiplying the powers of two and an integer sign test of `a + b sqrt(3)`. Maxima and
  the comparison `P + Q sqrt(3) < 8 * 2^k` (that is, `F < 1/4`) are decided by integer sign tests.
  A verdict "below 1/4" is only ever the exact one.

## 3. Plants and gates (each fails loudly)

- **G1** the closure has exactly `36,720` states; every entry is exactly `0, 1, i, -1` or `-i`, on a
  support of size `2^k`.
- **G4** the design sums: for each of the 64 members of P4, over the whole set, `sum p_s = 2295`,
  `sum p_s^2 = 270`, `sum p_s^3 = 45` within `1e-9` (the stabilizer states are a 3-design; `36,720
  / 16`, `36,720 * 2 / (16 * 17)`, `36,720 * 6 / (16 * 17 * 18)`). A right-sized wrong set fails.
- **P1** `f = 0` reads `F = 1` exactly.
- **P2** the charge word state reads `F = (26 + 15 sqrt(3)) / 64` exactly (`0.81220`; `|+>` times
  three copies of a one-qubit state at `(2 + sqrt(3))/4`; multiplicative by Corollary 3 and Theorem 5,
  as 6B's G4 cites them).
- **P3** with the state `|+>^4` removed from the set, `f = 0` reads exactly `1/2`.
- **P5 (the certified path can fire).** The charge word state and 8 seeded Clifford images of it
  (qubit permutation and bit flip) are run through the same exact comparison at two thresholds:
  below `13/16` must read yes (`0.81220 < 0.8125`), below `81/100` must read no.
- **P4** for 64 seeded members (one LCG stream, `s <- s * 6364136223846793005 + 1442695040888963407
  mod 2^64` from `s = 0x9E3779B97F4A7C15`, draws `(s >> 33) mod m`), the exact `F` is unchanged
  by a seeded qubit permutation and bit flip of `f` (both Clifford, both keep the family).
- **G2** the proved floor: no state reads below `0.23636` (6B §0.2). A reading below it is a bug.
- **G3** for the 64 lowest states the `f64` screen and the exact value agree to `1e-12`.

## 4. Stakes

- **V (the question).** Outcome `certified`: at least one family state has exact `F < 1/4`; the
  record gives every such `f`, its exact `F`, and the count. Outcome `none`: no family state is below
  `1/4`; the record gives the exact minimum of `F` over the family (a true minimum: the family is
  finite and covered), the count of states attaining it exactly, the count at exactly `1/4`, and the
  histogram of screened `F` in bins of `0.05`. A state at exactly `1/4` is in `none`.
- **My expectation, written before the run (a prior, not a pass criterion):** `none`, with the family minimum between `0.25` and
  `0.45`. A random 4-qubit state sits near `0.4` to `0.5`.
- **Branches.** B1: any of G1 to G4 or a plant fails: instrument fault, no verdict. B2: gates pass, V =
  certified. B3: gates pass, V = none.

## 5. What each outcome licenses

- B2: an explicit non-aligned 4-qubit state built from cube-root phases on four-bit words, with its
  exact fidelity; by Theorem 5 its pair with its conjugate at 8 qubits has fidelity above the square.
  The 8-qubit value itself is a follow-on stake (the banked `n = 8` kernel takes real states), and
  novelty is not claimed before a literature screen.
- B3: every cube-root word state is aligned (at four qubits a state is aligned exactly when
  `F >= 1/4`: Lemma 11 and `F_4 = 1/4`, 6B §0.1); the family minimum is a banked exact number. It is not
  a statement about all 4-qubit states.
- Neither outcome is evidence for or against the frame's reading of charge. It is a fact about the
  magic of these states.
