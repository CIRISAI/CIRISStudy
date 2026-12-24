# BARRINGTON-4 amendment 1: lines R1 to R6 re-read on kernel tier B4

Frozen 2026-12-09, committed alone, before any tier code. Stake: `BARRINGTON4_STAKE.md` (FROZEN `2b3c24d3`).
**No stake line, gate, bar, plant or branch of the stake moves.** This amendment adds an instrument and the gates that
tie it to the referee.

## What was already seen

Every gate, plant and line of BARRINGTON-4 was read on the Rust referee (`e5547b14`, `BARRINGTON4_RUN.txt`): gates C0
to C5 GREEN (6/6), plants P-C0 to P-C5 CONVICTED (7/7), and the top branch on every line (`R1-NC1-AND-ACC0`,
`R2-BQP-EXACT`, `R3-MEASUREMENT-ONLY-BQP`, `R4-BQP-CONSTANT-CUTS`, `R5-RANK1-TC0-THIRDS-ENCODED-BQP`,
`R6-LIGHTCONE-POLY-BOUND`). Every number in this amendment's reads is therefore known in advance on the referee. This is a
re-read on the instrument of record, not a blind read.

## Why

The stake named the Rust referee its instrument of record under the line mandate's cyclotomic rule. The repository's rule
(`CLAUDE.md`, "How a campaign runs", step 3) makes the instrument a kernel tier, hand-written WebAssembly text, bit for bit
with the referee, and Rust the referee. This amendment brings BARRINGTON-4 under that rule, as BARRINGTON-2 (`b2/`) and
BARRINGTON-3 (`b3/`) already are.

witness: `CIRISHolon.StraightLine.frame_moves_one_cell`
witness: `CIRISHolon.StraightLine.step12_cuts_one_walk`
witness: `CIRISHolon.Read.read_contracts`
witness: `CIRISHolon.Read.read_mixture`
witness: `CIRISHolon.Locks.J_sq`

The witnesses are the stake's own (its spine paragraph is unchanged): the tier reads the same objects the stake reads.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-PARITY-PROTECT, M-VOLUME-SCALE, M-LOOP-BLIND, M-BOUND-HYPOTHESIS-UNMET, M-CONTROL-CANNOT-FAIL

## The three parties

- **The referee, R.** `engine/crates/holon-closure/src/barrington4_ref.rs` and its driver `examples/barrington4.rs`, as they
  stand at `13bad2a8`. Not edited by this campaign (`git diff 13bad2a8 -- <file>` empty at every read).
- **The twin, T.** `engine/crates/holon-kernel-ref/src/barrington4k.rs`. Every function of R that calls a transcendental
  is written a second time, operation for operation in R's order, with no `mul_add`, generic over
  `Trig { Platform, Kernel }`, the form SPEC_L2 section 6 and SPEC_WC section 6 already use. Every function of R without a
  transcendental is called from R itself. With `Platform`, T calls Rust's `f64` methods and is R written a second time;
  with `Kernel`, T is the tier's referee.
- **The tier, K.** `engine/kernel/b4/87_barrington4.wat`, built to `engine/kernel/b4/b4.wasm` with
  `engine/kernel/build.sh` (core `f64`/`i32`/`i64`, no SIMD, bulk memory, threads or reference types), zero imports,
  outside `engine/kernel/src/` (isolated, as `b2/` and `b3/`). Host gate `engine/kernel/gate_barrington4.mjs`. Pins written
  by `engine/crates/holon-kernel-ref/examples/pinb4.rs`. `engine/kernel/src/`, `kernel.wasm` and every existing pin are not
  touched.

## The transcendentals in kernel mode

R calls `cos`, `sin` (directly, through `C64::exp_i`, and through `Mx<32>::to_f64`), `atan` (`g_S1R(16, 0)`) and `acos`
(R2's `g_1`, `g_2`). A tier with zero imports cannot call the platform. In kernel mode:
- `sin x`, `cos x`: the two values of L1's `l1_sincos(x)` (`engine/kernel/src/b0_loop1.wat`; mirror
  `holon_kernel_ref::loop1::sincos`), copied unchanged into the tier. Every argument of R4 satisfies `|x| < 20`, inside
  L1's trig script.
- `atan x`: S0's `$atan` (fdlibm `s_atan.c`, `engine/kernel/src/30_coarse.wat`; mirror `holon_kernel_ref::coarse::atan`),
  copied unchanged.
- `acos x` for `-1 <= x <= 1`: `atan2(sqrt((1 - x) * (1 + x)), x)`, the two factors in that order, `atan2` for `y >= +0`
  exactly as `SPEC_L2.md` section 1 defines it (fdlibm `e_atan2.c` on that half plane, over S0's `$atan`).

`sqrt` is IEEE-754 `f64.sqrt` on both sides and needs nothing. Every value is computed once per argument and reused
wherever R computes the same operation on the same operand bits (SPEC_L2 section 1's rule).

## Records and digests

Each gate, each plant and each line is a **record**: 8-byte words in the order of the fields of R's result struct
(`GateC0Result` ... `LineR6Result`); `f64` as its bits; integers and booleans as `i64`; `Option<usize>` as `-1` for
`None`; a `Vec` as its length, then its elements; an `Sc<32>` as `e`, then its 32 coefficients; the struct's `green` or
`branch` as `1` for GREEN or the stake's top branch and `0` otherwise. Line R6 adds the FNV-1a 64 digest of the
`8,388,608` bytes of the `Walk3` cells after 4 frames (`Walk3::cells_bytes`) as its last word. The digest of a record is
FNV-1a 64 over its bytes, little-endian. That gives 19 digests: C0 to C5, P-C0, P-C1, P-C2a, P-C2b, P-C3, P-C4, P-C5,
R1 to R6.

## Gates of this amendment (K0 to K3), each with its plant

Every gate GREEN and every plant CONVICTED before any line is read on the tier; a red gate means the tier reads nothing.

- **K0, the tier is a tier.** `b4.wasm` validates in the regime above and imports nothing (`0` imports, EXACT).
  *Plant P-K0:* the same module text with one `(import "env" "cos" ...)` added fails K0 (`1` import); the plant fails if K0
  stays GREEN on it.
- **K1, the twin is the referee.** T in platform mode equals R on all 19 records, bit for bit (EXACT: `0` differing
  digests). *Plant P-K1:* T's R2 record with bit 0 of its first `f64` word flipped; K1 must report that record DIFF, and the
  plant fails if it reports EXACT.
- **K2, the kernel's transcendentals.** Every argument at which T calls a transcendental in kernel mode is listed with the
  kernel's value and the platform's: `|sin|`, `|cos|` within `4e-16` absolute (L1's own trig bar, `SPEC_L1.md` section 9,
  LG2(a), on `|x| <= 20`); `atan` and `acos` within `4 ulp` of the platform's value (`ulp(v) = 2^(floor(log2 |v|) - 52)`).
  *Derivation of the `4 ulp`:* fdlibm's `atan` is within `1 ulp` of the true value; the `acos` composition adds three
  rounded operations ahead of it (`(1 + x)`, the product, `sqrt`, each half an ulp, halved again by the square root) and the
  division in `atan2` (half an ulp), so the kernel's `acos` is within `2.2 ulp`; `4 ulp` leaves `1.8 ulp` for the
  platform's own error. *Plant P-K2:* one listed kernel cosine with value in `[0.5, 1)` moved by `8 ulp` (`8.9e-16`
  absolute) must turn K2 RED; the plant fails if K2 stays GREEN.
- **K3, the tier is the twin.** K equals T in kernel mode on all 19 records, bit for bit (EXACT: `0` differing digests).
  *Plant P-K3a:* bit 0 of byte 8 of the tier's R6 cell buffer flipped after the run, before the digest; K3 must report R6
  DIFF. *Plant P-K3b:* the tier's checked `i64` add and multiply (its `Cyc<32>` arithmetic, as R's `checked_*`) must trap on
  `i64::MAX + 1` and on `2^32 * 2^32`; the plant fails if either returns.

Each plant acts on a carrier that is nonzero in the sector the plant acts on: P-K1 and P-K3a flip a bit of a record that the
run filled; P-K2 moves a listed value away from a nonzero cosine; P-K3b feeds the checked operations operands whose true
result is nonzero and out of range.

## The stake's own gates and plants on the tier

The tier computes C0 to C5 and P-C0 to P-C5 itself, and their verdicts are taken from the tier's records against the
stake's unchanged bars (`0` for exact checks, `tol_short = 1e-12` for `f64` checks). The stake's K-GATE applies on the
tier: any of C0 to C5 RED, or any plant not CONVICTED, and the lines are NOT READ on the tier.

## The re-read: one branch per line

For each line R1 to R6, after K0 to K3 GREEN, their plants CONVICTED, and the stake's K-GATE passed on the tier, the
stake's branch is computed from the tier's own record with the stake's unchanged bars. Exactly one of these fires per line,
tested top to bottom:

| line | branch | fires when |
|---|---|---|
| R1 to R6 | **Rk-TIER-SAME** | the line's record digest equals T's (K3 EXACT on it) and the branch from the tier's record is the branch recorded on R at `e5547b14` |
| R1 to R6 | **Rk-TIER-OTHER-BRANCH** | the digest equals T's and the branch from the tier's record differs from the recorded branch |
| R1 to R6 | **Rk-TIER-DIFF** | the digest differs from T's; no branch is read from the tier for that line |

For R1 and R5's exact parts the records carry no transcendental, and K1 and K3 together make the tier's digest equal to R's
own. Each other line's record is compared with R's through T: K1 (platform, bit for bit) and K2 (the transcendentals, within
the bars above). The results addendum reports, per line, the tier's digest, T's in each mode, R's, and the difference
between each `f64` field in kernel and platform mode.

`Rk-TIER-OTHER-BRANCH` and `Rk-TIER-DIFF` each end the line as a question for the research lead, written in the log; neither
is resolved by this campaign.

## Theorems cited

The stake cites Barrington, Barrington and Thérien, Aharonov, Kitaev and Nisan, and Aaronson for the class placements. This
amendment constructs none of their hypotheses anew: it constructs the same finite groups, channels, gadgets, cuts and
light-cone runs as the stake, on a second instrument, and compares their bits.

## Outcome file

`BARRINGTON4_KERNEL_RESULTS.md`, beside `BARRINGTON4_RESULTS.md` (which is not rewritten), and the raw run
`BARRINGTON4_KERNEL_RUN.txt`.
