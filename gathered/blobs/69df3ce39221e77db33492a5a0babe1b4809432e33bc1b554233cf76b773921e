# BREAK-RANK-ONE-1, amendment 3: D8's read order by commutation, G-ORDER on the states, the fidelity's order-blindness, D8's reader

Campaign 131. Committed alone, before any read of D8 and before G-ORDER is read on the lane. Amendment 2's step 1 (G-ORDER's plant
on the fidelity series at `L = 12`) was not convicted; this file gives the reason, rests D8's read order on commutation, moves
G-ORDER onto the states, records what the fidelity can and cannot see as a finding, binds D8's reader and defines `b_2`. It changes
no branch, no prediction, no bar of D7 or D8, and no expected outcome. `BREAK_RANK_ONE1_STAKE.md` (frozen at `13ffec5b`) and
amendments 1 and 2 stand in every line this file does not replace.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-PROVENANCE-OVERREACH, M-FIRST-VIOLATION-ONLY, M-CONTROL-CANNOT-FAIL. G-ORDER's plant is
read on the observable the gate now reads (the state), in the sector it acts on (the read class's plane), at both `L`; the reader's
plants on the branch it prints. Every comparison counts every beat and mode over its bar. The fidelity comparison is retired as
G-ORDER's observable because section 3 shows it cannot convict this plant on AS1's plane at `L = 12` (M-CONTROL-CANNOT-FAIL). The
digests name bytes at named commits.

witness: CIRISHolon.Locks.J_sq (three copies and one read: rank one, the keystone this campaign tries to break)

## 1. D8's read order: not a confound, by commutation

The block is `C^{2L}` (the copy index `m`) times `C^2` (spin). A read on plane `sigma2` acts through `P = |phi><phi| (x) I`,
`phi(m) = e^{-i pi m sigma2 / L} / sqrt(2L)`, with Kraus operators `K0 = I - c P` and `K1 = sqrt(tp) P s_n` (`walkr`'s
`Block::read`, channel A; `P` and `s_n` act on different factors, so `P s_n = s_n P`).

D8's planes differ by `sigma2_B - sigma2_A = 4` (two cells). Then

`<phi_A|phi_B> = (1/2L) sum_{m=0}^{2L-1} e^{-i pi m 4 / L} = 0`, since `4 != 0 mod 2L`, so `P_A P_B = P_B P_A = 0`.

Every Kraus operator of read A commutes with every one of read B:
`(I - c P_A)(I - c P_B) = I - c P_A - c P_B` in either order; `(I - c P_A) P_B s_n = P_B s_n` in either order;
`P_A s_n P_B s_n = P_A P_B s_n^2 = 0` in either order. So the two read channels commute exactly, and read A then B is read B then A
as a channel, in exact arithmetic, at every beat and every mode. D8's read order is not a confound. This needs no fidelity argument.
What is left is the arithmetic's: the two orders of floating-point operations, which G-ORDER bounds (section 2).

## 2. G-ORDER on the states

**The gate.** Read A then B (`X`) and read B then A (`Y`), from one pure start, each beat then the walk; per beat
`||RHO_X - RHO_Y||_F` (the sum of `d.re^2 + d.im^2` over the entries in row-major order, then its square root). Green when no beat
of any mode and class start is over `z_G`.

**The bar, derived.** By the stake's rounding model a density entry moves by at most `n eps` a beat, so after `T` beats each of the
two runs carries at most `z_W = n eps T` an entry, their difference at most `2 z_W`, and the Frobenius norm over the `n x n`
entries at most `z_G = 2 n z_W`: `5.2387e-10` at `L = 12`, `T = 512`; `2.9468e-10` at `L = 9`.

**The order term, which sets the plant's size.** For two reads on one plane with axes `n` and `x`, `K0` does not depend on the
axis and commutes with both `K1`s, so the two orders differ only in the `tp^2` term:
`Delta RHO = tp^2 (A_x A_n RHO A_n A_x - A_n A_x RHO A_x A_n)`, `A = P s`. With `s_x s_n = (x.n) + i S`, `S = (x x n).sigma`,
this is `Delta RHO = 2 i (x.n) tp^2 |phi><phi| (x) [S, R]`, `R = <phi|RHO|phi>`, so a beat moves the state by
`||Delta RHO||_F = 2 |x.n| tp^2 ||[S, R]||_F <= 4 |x.n| |x x n| tp^2 ||R||_F`. At the start `||R||_F` is the class's weight on its
plane, `w = 3/(2L)`; with `x = e_1`, `n = (1,1,1)/sqrt 3` (`|x.n| = 1/sqrt 3`, `|x x n| = sqrt(2/3)`), `tp = 1 - e^{-h}`:
`3.5825e-6` a beat at `L = 12` (`6.8e3 z_G`), `4.7767e-6` at `L = 9` (`1.6e4 z_G`). The plant is convicted when its largest
`||RHO_X - RHO_Y||_F` is at least `10 z_G`.

**The plant.** As amendment 2 builds it: plane B given spin axis `e_1` on plane A's own plane (`br1ref answer kernel`'s `x` read),
on the referee in kernel mode. **The sector it is nonzero in:** the class whose plane both reads act on; the other classes' starts
are left at rounding.

**The lane.** `gorder_lane.mjs` answers `br1ref`'s `O` request on lane R's certified kernel (`6e83934a`): two fresh instances,
the reads and the walk each beat, `RHO` read back from kernel memory (`HR + 0x10000`), the norm formed as the referee forms it. It
refuses an `x` read (the certified kernel has no axis setter). Its answers are checked word for word against the referee's on
G-PIN's 32 drawn modes before the gate is read.

**The landing, off D8** (`logs/a3_states_offd8_landing.txt`; static planes, 512 beats, `h`, every mode and class start, on the
referee in kernel mode):

| `L` | schedule | largest `\|\|RHO_X - RHO_Y\|\|_F` | in `z_G` | first beat's largest, against the order term's bound | over `z_G` |
|---|---|---|---|---|---|
| 9 | control SC: `0,4` against `4,0` | `4.4151e-15` | `1.50e-5` | `3.88e-18` | 0 beats: green |
| 9 | plant SP: `0,0x` against `0x,0` | `1.5186e-4` | `5.15e5` | `3.2851e-6` against `4.7767e-6` | 276,480 beats, 540 of 540 modes, class 0 only: **convicted** |
| 12 | control SC | `2.3966e-16` | `4.57e-7` | `1.32e-19` | 0 beats: green |
| 12 | plant SP | `1.3076e-4` | `2.50e5` | `2.5332e-6` against `3.5825e-6` | 663,552 beats, 1,296 of 1,296 modes, class 0 only: **convicted** |

The lane runner on SC at `L = 12`, G-PIN's 32 drawn modes: 96 of 96 rows equal to the referee's word for word.

## 3. Finding: what the fidelity sees of the read order

Amendment 2's step 1 compared the fidelity series and did not convict the plant at `L = 12` (largest `8.88e-15`). The reason, recorded
here as a finding (the instrument: `holon-kernel-ref/examples/br1_order.rs`; its runs: `logs/a3_order_finding.txt`,
`logs/a3_order_identity.txt`):

- **Proved, at any `L`: the adjoint identity.** Both reads have Hermitian Kraus operators, so each read channel is self-adjoint;
  the class vector `psi` is an eigenvector of the walk `U`. Taking adjoints through the beats gives
  `F_AB(t; s_1 .. s_t, U) = F_BA(t; s_t .. s_1, U^dag)`: the plant read second equals the plant read first with the walk reversed and
  the planes in reverse beat order. Run: largest difference `9.99e-16` at `t = 8, 32, 64`, `L = 9` and `12`, two modes, random plane
  schedules.
- **Computed exhaustively: at `L = 12` every beat is a half-turn or on the cone.** Every one of the 110,592 points `k` of
  `(2 pi / 12) Z^3` (components over `[0, 8 pi)`) has `q0 = 0` or `|q0| = 1`; AS1's 1,296 modes at all 24 copies are half-turns
  (largest `|q0|` `2.2e-14`). So `B^dag = -B` on every block, `U^2 = -1`, `U^dag = -U`, and the walk channel is self-adjoint. The
  same holds at `L = 6` (13,824 points). At `L = 9`, 34,560 of 46,656 points are neither (`q0 = 0.156, 0.715, -0.929, ...`).
- **Proved: order-blindness on static planes at `L = 12`.** With `U^dag = -U` the identity reads `F_AB(s) = F_BA(rev s)`; a static
  schedule is its own reverse. Run: `8.9e-16`; amendment 2's static-plane diagnosis `4.77e-15` over 1,990,656 beats.
- **Proved: plane shifts by `Delta = 0 mod 3` are exact symmetries.** `D(m) = e^{-i pi m Delta / L}` commutes with `U` (block
  diagonal in `m`), maps every plane `sigma2` to `sigma2 + Delta`, and fixes `psi` (its copies sit at `m = r 2L/3`, where
  `e^{-2 pi i r Delta / 3} = 1`).
- **AS1's plane (D8's schedule): proved up to N.** `sigma2_b = 6 b mod 24`, so the reversed schedule is the negated one shifted by
  `6 (t - 1)`; with the identity and the shift symmetry, order-blindness on AS1's plane follows from **N**: `F_BA(s) = F_BA(-s)`.
  N is measured exact at `L = 12` to every printed digit (three modes, random schedules: `9.914564747757426e-1`,
  `9.690401771701955e-1`, `9.408815821238701e-1` both ways at beats 8, 32, 63 on mode 7), and broken at `L = 9`
  (`9.885850252e-1` against `9.885963947e-1` at beat 8). Time reversal `T = i sigma_y K` commutes with every SU(2) block, maps each
  plane to its negative and leaves the reads unchanged (they are quadratic in `s`), so N is the band symmetry
  `F_{psi+}(s) = F_{psi-}(s)` at `L = 12`, `psi-` the same copies carrying the opposite band's spinor. **The band symmetry behind N
  is an owed derivation**, carried with the half-turn fact to the Lean spine as its own item.
- **The fidelity sees order on general schedules at `L = 12`.** On random plane schedules (multiples of 3) the plant shows in the
  fidelity on modes 7 and 901 (`1.03e-10`, above `z_W`), and not on mode 300 (`1.0e-15`). The blindness belongs to static planes and
  AS1's plane, not to `L = 12` as such.

What it means for D8: nothing in D8 rests on it. D8's read order rests on section 1; G-ORDER guards the instrument's order on the
states (section 2), which see the plant at `2.5e5 z_G` where the fidelity saw rounding.

## 4. D8's reader, bound

| file | sha256 | at |
|---|---|---|
| `conformance/unify/break_rank_one1_run/tools/d8read.mjs` | `246d9c43b3f7843cbcaf961dae781addb9d623dcb8f45dd1e1883759bfbb5494` | `cf5b51cc` on `unify/break-rank-one1-run` |
| `conformance/unify/break_rank_one1_run/tools/d8plant.mjs` | `0b71686002ed97ab505e2c44be08c093b29ace9b0b5452b22541e2484297de8e` | `31c30084` (the plant tables) |

`d8read.mjs` copies `br1_host.mjs`'s fit (`slope` over beats 64 to 512, `G = rate_fit`), its bars and its constants (`L = 12`,
`f`, `ell`, `n = 48`, `eps`, `h = 2/512`, `T = 512`, `z_R`, `z_W`) unchanged. It reads, every mode: `a_0, a_1, a_2`; `A_0, A_1`;
`r_0, r_1`; the leakage `lambda_{l l'}`; and for class 2, beside, the all-orders `G(h)`, `b_2` with its bar `z_b`, and
`1 - F_2(512)`. It takes the branches in the stake's order, first that applies: D-MIXES, D8-THIRD-MOVES (`|a_2| > z_R` at any
mode), D8-TWO-UNEQUAL (`|a_0 - a_1| > 2 z_R` at some mode), D8-TWO-EQUAL (at every one of the 1,296 modes, `A_0` and `A_1` meet the
dose bar at `ell`, `|A_l - ell| <= r_l + 3 z_R`), D8-OTHER.

## 5. `b_2`, defined


**The stake's form of `G`.** The stake's first-order coefficient is `a(h) = (4 G(h/2) - G(h)) / h`. With
`G(h) = G_0 + a h + b h^2 + c_3 h^3 + ...` it gives `a - 3 G_0 / h - c_3 h^2 / 2`. So the stake's rates already take `G_0 = 0`,
and they must: at `h = 0` nothing is read, the walk is unitary, and the class vector, three copies of one band `+` state, keeps
its fidelity at 1, so `G(0) = 0` exactly. The computer agrees: every untouched class's all-orders `G(h)` in line D7 is under
`6.1e-16` (`BREAK_RANK_ONE1_RESULTS_D7.md`), with reads running on the other classes. The stake's form is
`G(h) = a h + b h^2 + c_3 h^3 + O(h^4)`, no constant term.

**The definition.** `b = 2 (G(h) - 2 G(h/2)) / h^2` is the second coefficient of the same two-point fit from `h` and `h/2` whose
first coefficient is the stake's `a(h)`. Expanding, `G(h) - 2 G(h/2) = b h^2 / 2 + 3 c_3 h^3 / 4 + O(h^4)`, so

`b_2 = b + (3/2) c_3 h + O(h^2)` (class 2's; truncation first order in `h`, as `a(h)`'s is second order, `a - c_3 h^2 / 2`).

Nothing is chosen. A three-point form (with `h/4`, cancelling the `c_3` term) is not needed, because nothing reads `b_2` against
a value: by T2 class 2 has `G = 0` at every order in D8, so `b = c_3 = 0` there and the truncation term vanishes with them.

**Its rounding bar.** By the stake's rounding model a fitted slope moves by at most `n eps`, so `G(h)` and `G(h/2)` each carry
at most `n eps`, and `b_2` at most `z_b = 2 (1 + 2) n eps / h^2 = 6 n eps / h^2 = 4.191e-9`. The reader prints the largest
`|b_2|` against `z_b`.

**It decides nothing.** `b_2` sits in B3's read, beside the branches, with `G(h)` and `1 - F_2(512)`. No branch reads it.

## 6. The reader's plants

Synthetic tables by `d8plant.mjs`, in the lane's key and answer form: `F_l(t) = exp(-a_l h t)` at `h`, `h/2`, `h/4`, 1,296 modes,
leakage zero; never a D8 table (`logs/a3_reader_plants.txt`).

- **The sector each is nonzero in.** THIRD's plant is nonzero in class 2's rate only; UNEQUAL's in class 1's rate only.

| table | `a_0, a_1, a_2` | must read | read |
|---|---|---|---|
| control | `ell, ell, 0` | D8-TWO-EQUAL | D8-TWO-EQUAL |
| plant THIRD | `ell, ell, 100 z_R` | D8-THIRD-MOVES | D8-THIRD-MOVES: `\|a_2\| = 1.364e-9` over `z_R` at 1,296 of 1,296 modes |
| plant UNEQUAL | `ell, ell + 100 z_R, 0` | D8-TWO-UNEQUAL | D8-TWO-UNEQUAL: `\|a_0 - a_1\| = 1.364e-9` over `2 z_R` at 1,296 of 1,296 modes |

## 7. What is bound, and the order of work

| file | sha256 | at |
|---|---|---|
| `engine/crates/holon-kernel-ref/examples/br1ref.rs` | `8b2382d748a1b66466324f47705ef848e70b50707dd2a3c1244985635a0f608b` | `d1b1b4e9` on `kernel/s1x-build`: the `O` request and `emito`; B, D and R answered unchanged (G-PIN's 192 requests byte-identical, sorted sha256 `5dfa3e8a…`). It replaces amendment 2's `de978231…` |
| `engine/crates/holon-kernel-ref/examples/br1_order.rs` | `40b0682ed2628d5ff651d441c2de1d17132e26330a0408901777f2617b1c4cde` | `d1b1b4e9`: section 3's instrument |
| `conformance/unify/break_rank_one1_run/tools/gorder_state.mjs` | `8f99359308043cb346ef8448bf57bb37d7d7dc94afb0d4b356cdf53aecef3eed` | `53e71267` on `unify/break-rank-one1-run`: the pairs (D8's X checked token for token against `br1_host.mjs sched`'s D8 line), the comparison, the bit check |
| `conformance/unify/break_rank_one1_run/tools/gorder_lane.mjs` | `07ccb8c3534ba1beb1d783c6ea0ebda63a29eceabd19de2c93c158463cd0009c` | `53e71267`: the lane runner, a new host file |

Unchanged, keeping amendment 1's digests: `br1_host.mjs` `668aeb8a…30fc`, `mr1_run.mjs` `ce93adce…a5be`, `kernel.wasm`
`6e83934a…0481`. `gorder.mjs` (amendment 2) is kept and no longer gates. `run.sh` (`53e71267`) checks every digest above before
its `gplant`, `gorder` and `d8` stages.

1. G-ORDER's plant on the states at `L = 12`, AS1's plane (D8P), 512 beats, `h`, on the referee in kernel mode: convicted at
   `10 z_G` or more.
2. G-ORDER on the lane: D8, read A then B against read B then A, every mode and class start; the lane runner's rows on G-PIN's 32
   drawn modes equal to the referee's word for word; green at `z_G`.
3. D8 with B3's read beside it, read by `d8read.mjs` as the stake writes it.

A red step stops the line; the next waits.

## 8. What was seen before this was written

- Everything amendment 2 lists (section 5 there): line D7's ten runs, D7-DOSE fires, 0 misses, leakage at most `4.899e-14`;
  amendment 1's gates; amendment 2's landing at `L = 9`.
- Line D7's B3 read, printed beside on 2026-12-08 (`BREAK_RANK_ONE1_RESULTS_D7.md`): every untouched class's all-orders `G(h)` under
  `6.1e-16`.
- The reader's smoke test (at `5293c87f`, before the `z_b` line was added; every other line is the same) on D7a_N512's lane table
  (`8152cf30…`), the only lane table it has read. It printed: `a_0 = 1.194707e-1` on every mode; `a_1` in `[-4.579e-13, 2.756e-13]`
  and `a_2` in `[-4.576e-13, 2.761e-13]`; `A_0 = 1.1978444e-1`, `r_0 = 3.137e-4`; `|a_0 - a_1|` over `2 z_R` at 1,296 modes; leakage
  at most `4.899e-14`; B3's read `G(h)` in `[-5.981e-16, 3.588e-16]`, `b_2` in `[-4.727e-11, 7.798e-11]` (`0.0186 z_b`, computed from
  the printed range), `1 - F_2(512)` in `[-3.075e-13, 1.845e-13]`; branch D8-TWO-UNEQUAL, as it must on a table where class 1 is
  unread.
- **Amendment 2's step 1, red** (`logs/gplant_step1.txt`, `9c725324`): the plant on the fidelity series at `L = 12` on the referee,
  D8P_AB against D8P_BA, 3,888 pairs, 1,990,656 beats, largest `8.88e-15` (`1.63e-3 z_W`), over `z_W` at none: not convicted.
- The static-plane diagnosis (`logs/gplant_static_plane_diag.txt`): the same plant on `sigma2 = 0` every beat at `L = 12`, largest
  `4.77e-15`, not convicted.
- Section 3's runs (`br1_order`): the grids at `L = 6, 9, 12`; AS1's modes' copies at `L = 9, 12`; modes 7, 300, 901 at `L = 12` and
  mode 7 at `L = 9` on random schedules, their reverses and negations; modes 7 and 300 on a static plane and on AS1's plane at
  `L = 12`, 64 beats, the fidelity and the end state of both orders (`||RHO_AB - RHO_BA||_F` `4.5e-5` to `5.5e-5`).
- Section 2's landing, off D8: SC and SP at `L = 9` and `12` on the referee, and SC on the lane on G-PIN's 32 drawn modes.
- The reader's plants on synthetic tables (section 6).
- **Nothing of D8:** no D8 request at `L = 12` was answered on the lane or on the referee, no G-ORDER comparison was taken on the lane,
  and D8P on the states was not run.
