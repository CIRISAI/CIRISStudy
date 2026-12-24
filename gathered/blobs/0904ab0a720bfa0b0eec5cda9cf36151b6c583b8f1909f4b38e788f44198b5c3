# SPEC_WGSL amendment 1: two plants that could not convict, and two expected outcomes corrected

Committed alone, before the certified run of G-W-ARITH and before any run of G-W-UNIT. `SPEC_WGSL.md` is otherwise
unchanged. No bar moves: every bar is still EXACT.

## What was already seen

`gate_arith.mjs` was run on this Mac's M4 (Dawn npm 0.6.2) with 1/64 of the random set sizes (`--scale 64`), to try
the gate before the certified run:

- All 70 operations EXACT, 1,917,306 cases.
- With plants, on the operations each plant names:
  - PA-TIE, PA-FTZ, PA-DIV, PA-SQRT, PA-ZERO, PA-NEAR, PA-FMA, PA-TRUNC, PA-I64 and PA-CMP were convicted.
  - **PA-STICKY:** 0 cases differ on `add` and on `sub`.
  - **PA-SHIFT:** convicted on `i64.shl`, `shr_u` and `shr_s` (468, 379, 370 cases differ), but 0 differ on
    `add`.

## 1. PA-STICKY moves to where the sticky bit decides

As staked, the plant drops the sticky bit when `add` aligns the smaller operand. In this library that cannot change
any result, so it is an equivalent mutant, not a fault. The reason:

- Both operands sit with their leading bit at bit 125 of a 128-bit word, so each carries 73 zero bits below its
  53-bit significand.
- A shift of fewer than 73 places loses nothing.
- A shift of 73 or more leaves an operand below 2^53, while half a unit in the last place of the larger operand is
  at least 2^71.
- So the sum rounds to the same double whether the lost bits are kept as a sticky bit or not.

The sticky bit that decides results is the one formed when `f64e_round_wide` shifts the exact wide result down to
64 bits (`u4_shr_jam`). That jam is what tells a tie from a value just above it. For example, `1 + (2^-53 + 2^-80)`
must round up, and without the jam it rounds to even, giving 1.

**PA-STICKY is now:** `f64e_round_wide`'s normalising shift drops the sticky bit (a plain shift in place of
`u4_shr_jam`). It must convict on `add`, `sub`, `mul` and `fma`. Set (b), short mantissas with exponents apart, and
set (f) put bits below the rounding position.

## 2. PA-SHIFT names the operations it can reach

`add` never calls a 64-bit shift with a count of zero:

- `f64e_unpack` shifts a subnormal significand by at least 1;
- `f64e_round_pack` shifts by 10;
- `u2_shr_jam` returns before shifting when the count is zero;
- the 128-bit shifts are separate functions.

So the plant cannot reach `add`. **PA-SHIFT must convict on `i64.shl`, `i64.shr_u` and `i64.shr_s`.**

## 3. PA-CMP in G-W-UNIT

Section 5 said in parentheses that PA-CMP would show in G-W-UNIT at `$atan(-0)`. It cannot:

- `$atan` reads `neg = f64.lt x 0`;
- for `x = -0` it takes the tiny branch (`|x| < 2^-29`) and returns `x` itself before `neg` is read;
- `$l1_sincos` compares only `|x|`.

That parenthetical is struck. PA-CMP is G-W-ARITH's plant, on `lt`, and is convicted there.

## 4. XP26-W and the source gate

Section 5 expected the source gate to stay green under XP26-W, because a library call is legal. It does not stay
green. The source gate counts `f64e_` calls of each kind against the translator's count of WebAssembly instructions
of that kind, and under XP26-W the one `f64.nearest` is translated as `f64e_nearest_away`, so the `f64e_nearest`
count is 0 against 1.

**XP26-W must now turn both the bits and the source gate red.** This is the stronger outcome. XP26's PTX gate in
CUDA went red too (`S1X_RESULTS.md`: one `add.rz.f64`).
