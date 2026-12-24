# BARRINGTON-5 amendment 1: lines N1 to N3 re-read on kernel tier B5

Frozen 2026-12-09, committed alone, before any tier code. Stake: `BARRINGTON5_STAKE.md` (FROZEN `9d2e5a8b`).
**No stake line, gate, bar, plant or branch of the stake moves.** This amendment adds an instrument and the gates that
tie it to the referee. Section N4 (the barrier audit) is a reading of published theorems and computes nothing; it is not a
line a tier carries, and this amendment does not touch it.

## What was already seen

Every gate, plant and line of BARRINGTON-5 was read on the Rust referee (`95871935`, `BARRINGTON5_RUN.txt`): gates D0 to
D3 GREEN (4/4), plants P-D0a to P-D3 CONVICTED (7/7), and the top branch on every line (`N1-PHYSICAL-UPKEEP-NOT-NP`,
`N2-SINGLE-P-MULTI-BQP-NOT-SHARPP`, `N3-SUB-NC1-AND-PI2-BARRIER`). Every number in this amendment's reads is known in
advance on the referee. This is a re-read on the instrument of record, not a blind read.

## Why

The stake named the Rust referee its instrument of record under the line mandate's cyclotomic rule. The repository's rule
(`CLAUDE.md`, "How a campaign runs", step 3) makes the instrument a kernel tier, hand-written WebAssembly text, bit for bit
with the referee, and Rust the referee. This amendment brings BARRINGTON-5 under that rule.

witness: `CIRISHolon.Periods.phase_period_iff`
witness: `CIRISHolon.Read.read_contracts`
witness: `CIRISHolon.Locks.rate_rank_one`
witness: `CIRISHolon.StraightLine.frame_zero`

The witnesses are the stake's own (its spine paragraph is unchanged): the tier reads the same objects the stake reads.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-PARITY-PROTECT, M-VOLUME-SCALE, M-LOOP-BLIND, M-BOUND-HYPOTHESIS-UNMET, M-CONTROL-CANNOT-FAIL, M-MAINTENANCE-LENS

## The three parties

- **The referee, R.** `engine/crates/holon-closure/src/barrington5_ref.rs`, its driver `examples/barrington5.rs`, and what
  it calls (`barrington4_ref`, `frames_exact`, `walk3::frame_matrix`, `held_reads::period`), as they stand at `13bad2a8`.
  Not edited by this campaign (`git diff 13bad2a8 -- <file>` empty at every read).
- **The twin, T.** `engine/crates/holon-kernel-ref/src/barrington5k.rs`. Every function of R that calls a transcendental,
  directly or through `frame_matrix`, `period` or `hermitian4_eigenvalues`' callers, is written a second time, operation for
  operation in R's order, with no `mul_add`, generic over `Trig { Platform, Kernel }` (SPEC_L2 section 6, SPEC_WC section 6).
  Every function of R without a transcendental is called from R itself. With `Platform`, T is R written a second time; with
  `Kernel`, T is the tier's referee.
- **The tier, K.** `engine/kernel/b5/88_barrington5.wat`, built to `engine/kernel/b5/b5.wasm` with
  `engine/kernel/build.sh` (core `f64`/`i32`/`i64`, no SIMD, bulk memory, threads or reference types), zero imports,
  outside `engine/kernel/src/` (isolated). Host gate `engine/kernel/gate_barrington5.mjs`. Pins written by
  `engine/crates/holon-kernel-ref/examples/pinb5.rs`. `engine/kernel/src/`, `kernel.wasm` and every existing pin are not
  touched.

## Numbers

R's exact parts use `i64` with checked operations (`Cyc<32>`, `Cyc16`, the `3 x 3` integer matrices) and `i128` (the
Chebyshev trace). The tier uses checked `i64` throughout and traps on overflow. Every `i128` value R forms in
`trace_1d_factored_32` for `t <= 16` lies inside `i64` (the largest term, `2 a_{16,10} S_scaled(10)^3`, is under `1.6e18`),
so the tier's checked `i64` reproduces it or traps; it does not trap silently. `(i128 as f64)` and `f64.convert_i64_s`
round the same integer the same way.

## The transcendentals in kernel mode

R calls `cos` and `sin` (RENT-CUT-1's axis and spectrum and every held beat's rotations; the census's cosine table and
`period`; `frame_matrix`), `exp` (`exp(-h)` of every held beat), `acos` (the census) and `log2` (`S_vN`). In kernel mode:
- `sin x`, `cos x`: the two values of L1's `l1_sincos(x)` (`engine/kernel/src/b0_loop1.wat`; mirror
  `holon_kernel_ref::loop1::sincos`), copied unchanged. Where an argument has `|x| >= 64` (only inside `period`, where
  `x = n omega` reaches `128 pi`), the argument is first reduced by L1's `wrap(x) = x - TWO_PI floor((x + PI) INV_TWO_PI)`
  (`$l1_wrap`; mirror `loop1::wrap`), copied unchanged.
- `exp x`: S4's `$a_exp` (`engine/kernel/src/97_atom4.wat`, with its table EXP4; mirror `holon_kernel_ref::atom4::exp_k`),
  copied unchanged.
- `acos x` for `-1 <= x <= 1`: `atan2(sqrt((1 - x) * (1 + x)), x)`, the two factors in that order, `atan2` for `y >= +0`
  exactly as `SPEC_L2.md` section 1 defines it, over S0's `$atan` (`30_coarse.wat`; mirror `coarse::atan`).
- `log2 x` for `x > 0`: new to the kernel. FreeBSD msun `e_log2.c` with `k_log.h`'s `k_log1p` (the fdlibm `Lg1` to `Lg7`,
  `ivln2hi`, `ivln2lo` by their bit patterns), ported line for line to the tier and to T. R calls it only on eigenvalues
  above `1e-15`.

Every value is computed once per argument and reused wherever R computes the same operation on the same operand bits
(SPEC_L2 section 1's rule); RENT-CUT-1's rotation angles, the same `61,440` arguments every beat, are the main case.

## Records and digests

Each gate, each plant and each line is a **record**: 8-byte words in the order of the fields of R's result struct, nested
structs flattened in place (`GateD0Result` carries `RentUpkeepResult` then `BennettVerifierResult`); `f64` as its bits;
integers and booleans as `i64`; `Option<usize>` as `-1` for `None`; a `Vec` or an array as its length, then its elements
(a row struct as its fields); a `BTreeMap` as its length, then its `(key, value)` pairs in key order; `green` or `branch`
as `1` for GREEN or the stake's top branch and `0` otherwise. Line N2 adds, as its last word, the FNV-1a 64 digest of the
`32,768` exact periods of the census in mode order (`n0` outer, `n2` inner, each as `i64`). The digest of a record is
FNV-1a 64 over its bytes, little-endian. That gives 14 digests: D0 to D3, P-D0a, P-D0b, P-D1a, P-D1b, P-D2a, P-D2b, P-D3,
N1 to N3.

## Gates of this amendment (K0 to K3), each with its plant

Every gate GREEN and every plant CONVICTED before any line is read on the tier; a red gate means the tier reads nothing.

- **K0, the tier is a tier.** `b5.wasm` validates in the regime above and imports nothing (`0` imports, EXACT).
  *Plant P-K0:* the same module text with one `(import "env" "cos" ...)` added fails K0 (`1` import); the plant fails if K0
  stays GREEN on it.
- **K1, the twin is the referee.** T in platform mode equals R on all 14 records, bit for bit (EXACT: `0` differing
  digests). *Plant P-K1:* T's N1 record with bit 0 of its first `f64` word flipped; K1 must report that record DIFF, and the
  plant fails if it reports EXACT.
- **K2, the kernel's transcendentals.** (a) Every argument with `|x| <= 20` at which T calls `sin` or `cos` in kernel mode
  is listed with the kernel's value and the platform's: within `4e-16` absolute (L1's own trig bar, `SPEC_L1.md` section 9,
  LG2(a), on `|x| <= 20`). `exp`, `acos` and `log2` at every argument: within `4 ulp` of the platform's value
  (`ulp(v) = 2^(floor(log2 |v|) - 52)`). *Derivation of the `4 ulp`:* S4's `exp` (correctly rounded table, polynomial), fdlibm
  `atan` and msun `log2` are each within `1 ulp` of the true value; the `acos` composition adds three rounded operations
  ahead of `atan` and one division, so it is within `2.2 ulp`; `4 ulp` leaves `1.8 ulp` for the platform's own error.
  (b) The arguments with `|x| > 20` occur only in `period`, whose output is an integer: the census's `32,768` periods in
  kernel mode equal those in platform mode, mode for mode (EXACT: `0` differing). *Plant P-K2:* one listed kernel cosine with
  value in `[0.5, 1)` moved by `8 ulp` (`8.9e-16` absolute) must turn K2 RED; the plant fails if K2 stays GREEN.
- **K3, the tier is the twin.** K equals T in kernel mode on all 14 records, bit for bit (EXACT: `0` differing digests).
  *Plant P-K3a:* bit 0 of byte 8 of the tier's RENT-CUT-1 state buffer flipped after N1's run, before N1's record is
  re-formed from it; K3 must report N1 DIFF. *Plant P-K3b:* the tier's checked `i64` add and multiply must trap on
  `i64::MAX + 1` and on `2^32 * 2^32`; the plant fails if either returns.

Each plant acts on a carrier that is nonzero in the sector the plant acts on: P-K1 and P-K3a flip a bit of a record or a
state that the run filled; P-K2 moves a listed value away from a nonzero cosine; P-K3b feeds the checked operations
operands whose true result is nonzero and out of range.

## The stake's own gates and plants on the tier

The tier computes D0 to D3 and P-D0a to P-D3 itself, and their verdicts are taken from the tier's records against the
stake's unchanged bars (`0` for exact checks, `tol_short = 1e-12`, `tol_trace = 1e-8`, `tol_rho = 1e-10`,
`tol_pct = 1e-6`). The stake's K-GATE applies on the tier: any of D0 to D3 RED, or any plant not CONVICTED, and the lines are
NOT READ on the tier.

## The re-read: one branch per line

For each line N1 to N3, after K0 to K3 GREEN, their plants CONVICTED, and the stake's K-GATE passed on the tier, the
stake's branch is computed from the tier's own record with the stake's unchanged bars. Exactly one of these fires per line,
tested top to bottom:

| line | branch | fires when |
|---|---|---|
| N1 to N3 | **Nk-TIER-SAME** | the line's record digest equals T's (K3 EXACT on it) and the branch from the tier's record is the branch recorded on R at `95871935` |
| N1 to N3 | **Nk-TIER-OTHER-BRANCH** | the digest equals T's and the branch from the tier's record differs from the recorded branch |
| N1 to N3 | **Nk-TIER-DIFF** | the digest differs from T's; no branch is read from the tier for that line |

N3's record carries no transcendental, and K1 and K3 together make the tier's digest equal to R's own. N1's and N2's
records are compared with R's through T: K1 (platform, bit for bit) and K2 (the transcendentals, within the bars above).
The results addendum reports, per line, the tier's digest, T's in each mode, R's, and the difference between each `f64`
field in kernel and platform mode.

`Nk-TIER-OTHER-BRANCH` and `Nk-TIER-DIFF` each end the line as a question for the research lead, written in the log; neither
is resolved by this campaign.

## Theorems cited

The stake cites Landauer, Bennett, Valiant, Bennett, Bernstein, Brassard and Vazirani, Barrington and Thérien, Nisan and
Amitsur and Levitzki. This amendment constructs none of their hypotheses anew: it constructs the same held state, verifier,
census, traces, oracle circuits, groups, programs and identity as the stake, on a second instrument, and compares their bits.
The held state's upkeep (the rent clause of RENT-CUT-1) is read as the stake reads it: a price per held beat, nothing more.

## Outcome file

`BARRINGTON5_KERNEL_RESULTS.md`, beside `BARRINGTON5_RESULTS.md` (which is not rewritten), and the raw run
`BARRINGTON5_KERNEL_RUN.txt`.
