// f64e.wgsl -- IEEE-754 binary64 and WebAssembly's i64, emulated in u32 arithmetic (SPEC_WGSL.md section 1).
// Hand-written. A binary64 is vec2<u32>(lo, hi), its bit pattern's words; an i64 likewise, two's complement.
// Every operation is WebAssembly's operation of the same name: round to nearest, ties to even, subnormals kept,
// a NaN from arithmetic is exactly 0x7FF8000000000000. No native float type appears anywhere.
// Rounding goes through f64e_round_pack, Berkeley SoftFloat's softfloat_roundPackToF64 for round-near-even:
// a significand `sig` with its leading bit at bit 62 (or below, for results that are tiny) and the value
// sig * 2^(exp - 1084). Wider exact results go through f64e_round_wide (a 128-bit significand and the exponent of
// its last bit).
// PLANT selects one planted fault (G-W-ARITH's plants); the certified library has PLANT = 0u.

const PLANT: u32 = 0u;
const P_TIE: u32 = 1u;     // ties rounded away from zero in round_pack
const P_FTZ: u32 = 2u;     // results below the normal range flushed to zero
const P_STICKY: u32 = 3u;  // round_wide's normalising shift drops the sticky bit (amendment 1)
const P_DIV: u32 = 4u;     // div's remainder test (the sticky bit) dropped
const P_SQRT: u32 = 5u;    // sqrt's remainder test (the sticky bit) dropped
const P_ZERO: u32 = 6u;    // x + (-x) gives -0
const P_NEAR: u32 = 7u;    // nearest rounds half away from zero
const P_FMA: u32 = 8u;     // fma rounds the product before adding
const P_TRUNC: u32 = 9u;   // i32.trunc_f64_s accepts -2^31 - 1
const P_I64: u32 = 10u;    // i64.mul drops the cross partial products
const P_SHIFT: u32 = 11u;  // 64-bit shifts lose the count-zero branch
const P_CMP: u32 = 12u;    // lt orders -0 before +0

// The invocation's trap flag (WebAssembly's traps). Set by the truncations; the translated code returns on it.
var<private> fl: u32;

alias U2 = vec2<u32>;
alias U4 = vec4<u32>;

const F64_NAN: U2 = U2(0u, 0x7ff80000u);

// ---------------------------------------------------------------- 64-bit words
fn u2_add(a: U2, b: U2) -> U2 { let lo = a.x + b.x; return U2(lo, a.y + b.y + select(0u, 1u, lo < a.x)); }
fn u2_sub(a: U2, b: U2) -> U2 { return U2(a.x - b.x, a.y - b.y - select(0u, 1u, a.x < b.x)); }
fn u2_lt(a: U2, b: U2) -> bool { return a.y < b.y || (a.y == b.y && a.x < b.x); }
fn u2_eq(a: U2, b: U2) -> bool { return a.x == b.x && a.y == b.y; }
fn u2_zero(a: U2) -> bool { return (a.x | a.y) == 0u; }
// shifts by s in [0, 63]; a word is never shifted by 32 or more (WGSL takes such counts mod 32)
fn u2_shl(a: U2, s: u32) -> U2 {
  if (s == 0u && PLANT != P_SHIFT) { return a; }
  if (s < 32u) { return U2(a.x << s, (a.y << s) | (a.x >> (32u - s))); }
  return U2(0u, a.x << (s - 32u));
}
fn u2_shr(a: U2, s: u32) -> U2 {
  if (s == 0u && PLANT != P_SHIFT) { return a; }
  if (s < 32u) { return U2((a.x >> s) | (a.y << (32u - s)), a.y >> s); }
  return U2(a.y >> (s - 32u), 0u);
}
fn clz64(a: U2) -> u32 { if (a.y != 0u) { return countLeadingZeros(a.y); } return 32u + countLeadingZeros(a.x); }
// a shifted right by s (any s), with every bit shifted out ORed into bit 0
fn u2_shr_jam(a: U2, s: u32) -> U2 {
  if (s == 0u) { return a; }
  if (s >= 64u) { return U2(select(0u, 1u, !u2_zero(a)), 0u); }
  var r = u2_shr(a, s);
  if (!u2_eq(u2_shl(r, s), a)) { r.x = r.x | 1u; }
  return r;
}
// the exact 64-bit product of two u32, from 16-bit halves
fn mul32(a: u32, b: u32) -> U2 {
  let a0 = a & 0xffffu; let a1 = a >> 16u; let b0 = b & 0xffffu; let b1 = b >> 16u;
  let p00 = a0 * b0; let p01 = a0 * b1; let p10 = a1 * b0; let p11 = a1 * b1;
  let t = (p00 >> 16u) + (p01 & 0xffffu) + (p10 & 0xffffu);
  return U2((p00 & 0xffffu) | (t << 16u), p11 + (p01 >> 16u) + (p10 >> 16u) + (t >> 16u));
}

// ---------------------------------------------------------------- 128-bit words (x lowest)
fn u4_get(a: U4, i: i32) -> u32 { if (i < 0 || i > 3) { return 0u; } return a[i]; }
fn u4_zero(a: U4) -> bool { return (a.x | a.y | a.z | a.w) == 0u; }
fn u4_eq(a: U4, b: U4) -> bool { return all(a == b); }
fn u4_lt(a: U4, b: U4) -> bool {
  if (a.w != b.w) { return a.w < b.w; }
  if (a.z != b.z) { return a.z < b.z; }
  if (a.y != b.y) { return a.y < b.y; }
  return a.x < b.x;
}
fn u4_add(a: U4, b: U4) -> U4 {
  var r: U4; var c = 0u;
  for (var i = 0; i < 4; i++) { let s = a[i] + b[i]; let c1 = select(0u, 1u, s < a[i]); let s2 = s + c; let c2 = select(0u, 1u, s2 < s); r[i] = s2; c = c1 + c2; }
  return r;
}
fn u4_sub(a: U4, b: U4) -> U4 {
  var r: U4; var bw = 0u;
  for (var i = 0; i < 4; i++) { let d = a[i] - b[i]; let b1 = select(0u, 1u, a[i] < b[i]); let d2 = d - bw; let b2 = select(0u, 1u, d < bw); r[i] = d2; bw = b1 + b2; }
  return r;
}
fn u4_shl(a: U4, s: u32) -> U4 {
  if (s >= 128u) { return U4(0u); }
  let w = i32(s >> 5u); let b = s & 31u;
  var r: U4;
  for (var i = 0; i < 4; i++) {
    let hi = u4_get(a, i - w); let lo = u4_get(a, i - w - 1);
    r[i] = select((hi << b) | (lo >> (32u - b)), hi, b == 0u);
  }
  return r;
}
fn u4_shr_plain(a: U4, s: u32) -> U4 {
  if (s >= 128u) { return U4(0u); }
  let w = i32(s >> 5u); let b = s & 31u;
  var r: U4;
  for (var i = 0; i < 4; i++) {
    let lo = u4_get(a, i + w); let hi = u4_get(a, i + w + 1);
    r[i] = select((lo >> b) | (hi << (32u - b)), lo, b == 0u);
  }
  return r;
}
fn u4_shr_jam(a: U4, s: u32) -> U4 {
  if (s == 0u) { return a; }
  if (s >= 128u) { return U4(select(0u, 1u, !u4_zero(a)), 0u, 0u, 0u); }
  var r = u4_shr_plain(a, s);
  if (!u4_eq(u4_shl(r, s), a)) { r.x = r.x | 1u; }
  return r;
}
fn clz128(a: U4) -> u32 {
  if (a.w != 0u) { return countLeadingZeros(a.w); }
  if (a.z != 0u) { return 32u + countLeadingZeros(a.z); }
  if (a.y != 0u) { return 64u + countLeadingZeros(a.y); }
  return 96u + countLeadingZeros(a.x);
}
fn adc(a: u32, b: u32, c: u32) -> U2 { let s = a + b; let s2 = s + c; return U2(s2, select(0u, 1u, s < a) + select(0u, 1u, s2 < s)); }
// the exact 128-bit product of two 64-bit words
fn mul64(a: U2, b: U2) -> U4 {
  let p00 = mul32(a.x, b.x); let p01 = mul32(a.x, b.y); let p10 = mul32(a.y, b.x); let p11 = mul32(a.y, b.y);
  let m1 = adc(p00.y, p01.x, 0u); let m2 = adc(m1.x, p10.x, 0u);
  let c1 = m1.y + m2.y;
  let h1 = adc(p01.y, p10.y, c1); let h2 = adc(h1.x, p11.x, 0u);
  let c2 = h1.y + h2.y;
  return U4(p00.x, m2.x, h2.x, p11.y + c2);
}

// ---------------------------------------------------------------- classification
fn f64e_is_nan(x: U2) -> bool { return (x.y & 0x7ff00000u) == 0x7ff00000u && ((x.y & 0xfffffu) | x.x) != 0u; }
fn f64e_is_inf(x: U2) -> bool { return (x.y & 0x7fffffffu) == 0x7ff00000u && x.x == 0u; }
fn f64e_is_zero(x: U2) -> bool { return ((x.y & 0x7fffffffu) | x.x) == 0u; }
fn f64e_inf(s: u32) -> U2 { return U2(0u, (s << 31u) | 0x7ff00000u); }
fn f64e_zero(s: u32) -> U2 { return U2(0u, s << 31u); }

struct Unp { m: U2, e: i32 }
// a finite nonzero x as m * 2^e with m's leading bit at bit 52
fn f64e_unpack(x: U2) -> Unp {
  let E = (x.y >> 20u) & 0x7ffu;
  var m = U2(x.x, x.y & 0xfffffu);
  if (E == 0u) { let sh = clz64(m) - 11u; return Unp(u2_shl(m, sh), -1074 - i32(sh)); }
  m.y = m.y | 0x100000u;
  return Unp(m, i32(E) - 1075);
}

// ---------------------------------------------------------------- rounding
fn f64e_round_pack(sign: u32, exp_in: i32, sig_in: U2) -> U2 {
  var e = exp_in; var sig = sig_in;
  var rb = sig.x & 0x3ffu;
  if (e < 0) {
    if (PLANT == P_FTZ) { return f64e_zero(sign); }
    sig = u2_shr_jam(sig, u32(-e));
    e = 0;
    rb = sig.x & 0x3ffu;
  } else if (e > 0x7fd || (e == 0x7fd && !u2_lt(u2_add(sig, U2(0x200u, 0u)), U2(0u, 0x80000000u)))) {
    return f64e_inf(sign);
  }
  sig = u2_shr(u2_add(sig, U2(0x200u, 0u)), 10u);
  if (rb == 0x200u && PLANT != P_TIE) { sig.x = sig.x & 0xfffffffeu; }
  if (u2_zero(sig)) { e = 0; }
  // (sign << 63) + (e << 52) + sig: an addition, so a carry out of the significand moves the exponent
  return U2(sig.x, (sign << 31u) + (u32(e) << 20u) + sig.y);
}
// round S * 2^e (S nonzero, exact or with its sticky bit in bit 0) to binary64
fn f64e_round_wide(sign: u32, S: U4, e: i32) -> U2 {
  let L = 127 - i32(clz128(S));
  var w: U4;
  if (L > 62) {
    if (PLANT == P_STICKY) { w = u4_shr_plain(S, u32(L - 62)); } else { w = u4_shr_jam(S, u32(L - 62)); }
  } else { w = u4_shl(S, u32(62 - L)); }
  return f64e_round_pack(sign, e + L - 62 + 1084, U2(w.x, w.y));
}

// ---------------------------------------------------------------- add, sub, mul, div, sqrt, fma
// X and Y have their leading bits at bit 125; X * 2^ex and Y * 2^ey, signs sx and sy, both nonzero
fn f64e_add_aligned(sx_in: u32, X_in: U4, ex_in: i32, sy_in: u32, Y_in: U4, ey_in: i32) -> U2 {
  var X = X_in; var Y = Y_in; var ex = ex_in; var ey = ey_in; var sx = sx_in; var sy = sy_in;
  if (ey > ex) { let T = X; X = Y; Y = T; let te = ex; ex = ey; ey = te; let ts = sx; sx = sy; sy = ts; }
  let d = u32(ex - ey);
  Y = u4_shr_jam(Y, d);
  var S: U4; var s = sx;
  if (sx == sy) { S = u4_add(X, Y); }
  else {
    if (u4_lt(X, Y)) { S = u4_sub(Y, X); s = sy; } else { S = u4_sub(X, Y); }
    if (u4_zero(S)) { return f64e_zero(select(0u, 1u, PLANT == P_ZERO)); }
  }
  return f64e_round_wide(s, S, ex);
}
fn f64e_add(a: U2, b: U2) -> U2 {
  if (f64e_is_nan(a) || f64e_is_nan(b)) { return F64_NAN; }
  let sa = a.y >> 31u; let sb = b.y >> 31u;
  if (f64e_is_inf(a)) { if (f64e_is_inf(b) && sa != sb) { return F64_NAN; } return a; }
  if (f64e_is_inf(b)) { return b; }
  if (f64e_is_zero(a)) { if (f64e_is_zero(b)) { return f64e_zero(sa & sb); } return b; }
  if (f64e_is_zero(b)) { return a; }
  let ua = f64e_unpack(a); let ub = f64e_unpack(b);
  return f64e_add_aligned(sa, u4_shl(U4(ua.m, 0u, 0u), 73u), ua.e - 73, sb, u4_shl(U4(ub.m, 0u, 0u), 73u), ub.e - 73);
}
fn f64e_sub(a: U2, b: U2) -> U2 {
  if (f64e_is_nan(a) || f64e_is_nan(b)) { return F64_NAN; }
  return f64e_add(a, U2(b.x, b.y ^ 0x80000000u));
}
fn f64e_mul(a: U2, b: U2) -> U2 {
  if (f64e_is_nan(a) || f64e_is_nan(b)) { return F64_NAN; }
  let s = (a.y ^ b.y) >> 31u;
  if (f64e_is_inf(a) || f64e_is_inf(b)) { if (f64e_is_zero(a) || f64e_is_zero(b)) { return F64_NAN; } return f64e_inf(s); }
  if (f64e_is_zero(a) || f64e_is_zero(b)) { return f64e_zero(s); }
  let ua = f64e_unpack(a); let ub = f64e_unpack(b);
  return f64e_round_wide(s, mul64(ua.m, ub.m), ua.e + ub.e);
}
fn f64e_div(a: U2, b: U2) -> U2 {
  if (f64e_is_nan(a) || f64e_is_nan(b)) { return F64_NAN; }
  let s = (a.y ^ b.y) >> 31u;
  if (f64e_is_inf(a)) { if (f64e_is_inf(b)) { return F64_NAN; } return f64e_inf(s); }
  if (f64e_is_inf(b)) { return f64e_zero(s); }
  if (f64e_is_zero(b)) { if (f64e_is_zero(a)) { return F64_NAN; } return f64e_inf(s); }
  if (f64e_is_zero(a)) { return f64e_zero(s); }
  let ua = f64e_unpack(a); let ub = f64e_unpack(b);
  // q = floor(r0 * 2^54 / mb), r0 in [mb, 2 mb): 55 quotient bits, then the remainder test
  var r = ua.m; var k = 54;
  if (u2_lt(ua.m, ub.m)) { r = u2_shl(ua.m, 1u); k = 55; }
  var q = U2(0u, 0u);
  for (var i = 0; i < 55; i++) {
    q = u2_shl(q, 1u);
    if (!u2_lt(r, ub.m)) { r = u2_sub(r, ub.m); q.x = q.x | 1u; }
    r = u2_shl(r, 1u);
  }
  var S = u2_shl(q, 1u);
  if (!u2_zero(r) && PLANT != P_DIV) { S.x = S.x | 1u; }
  return f64e_round_wide(s, U4(S, 0u, 0u), ua.e - ub.e - k - 1);
}
fn f64e_sqrt(a: U2) -> U2 {
  if (f64e_is_nan(a)) { return F64_NAN; }
  if (f64e_is_zero(a)) { return a; }
  if ((a.y >> 31u) != 0u) { return F64_NAN; }
  if (f64e_is_inf(a)) { return a; }
  let u = f64e_unpack(a);
  var m = u.m; var e = u.e;
  if ((e & 1) != 0) { m = u2_shl(m, 1u); e = e - 1; }
  // root of M = m * 2^56 (110 bits), digit by digit: 55 root bits, then the remainder test
  var r = U2(0u, 0u); var q = U2(0u, 0u);
  for (var j = 54; j >= 0; j--) {
    var pair = 0u;
    if (j >= 28) { pair = u2_shr(m, u32(2 * j - 56)).x & 3u; }
    r = u2_shl(r, 2u); r.x = r.x | pair;
    var t = u2_shl(q, 2u); t.x = t.x | 1u;
    if (!u2_lt(r, t)) { r = u2_sub(r, t); q = u2_shl(q, 1u); q.x = q.x | 1u; } else { q = u2_shl(q, 1u); }
  }
  var S = u2_shl(q, 1u);
  if (!u2_zero(r) && PLANT != P_SQRT) { S.x = S.x | 1u; }
  return f64e_round_wide(0u, U4(S, 0u, 0u), (e - 56) / 2 - 1);
}
fn f64e_fma(a: U2, b: U2, c: U2) -> U2 {
  if (f64e_is_nan(a) || f64e_is_nan(b) || f64e_is_nan(c)) { return F64_NAN; }
  let sp = (a.y ^ b.y) >> 31u; let sc = c.y >> 31u;
  if (f64e_is_inf(a) || f64e_is_inf(b)) {
    if (f64e_is_zero(a) || f64e_is_zero(b)) { return F64_NAN; }
    if (f64e_is_inf(c) && sc != sp) { return F64_NAN; }
    return f64e_inf(sp);
  }
  if (f64e_is_inf(c)) { return c; }
  if (f64e_is_zero(a) || f64e_is_zero(b)) { if (f64e_is_zero(c)) { return f64e_zero(sp & sc); } return c; }
  if (PLANT == P_FMA) { return f64e_add(f64e_mul(a, b), c); }
  let ua = f64e_unpack(a); let ub = f64e_unpack(b);
  let P = mul64(ua.m, ub.m); let ep = ua.e + ub.e;
  if (f64e_is_zero(c)) { return f64e_round_wide(sp, P, ep); }
  let sh = 125u - (127u - clz128(P));
  let uc = f64e_unpack(c);
  return f64e_add_aligned(sp, u4_shl(P, sh), ep - i32(sh), sc, u4_shl(U4(uc.m, 0u, 0u), 73u), uc.e - 73);
}

// ---------------------------------------------------------------- rounding to an integer (SoftFloat f64_roundToInt)
// mode 0 nearest (ties to even), 1 floor, 2 ceil, 3 trunc, 4 nearest with ties away (only translator plant XP26-W)
fn f64e_round_int(x: U2, mode: u32) -> U2 {
  let E = (x.y >> 20u) & 0x7ffu; let s = x.y & 0x80000000u;
  let away = mode == 4u || (mode == 0u && PLANT == P_NEAR);
  if (E <= 0x3feu) {
    if (f64e_is_zero(x)) { return x; }
    if (mode == 0u || mode == 4u) {
      if (E == 0x3feu && ((((x.y & 0xfffffu) | x.x) != 0u) || away)) { return U2(0u, s | 0x3ff00000u); }
      return U2(0u, s);
    }
    if (mode == 1u) { if (s != 0u) { return U2(0u, 0xbff00000u); } return U2(0u, 0u); }
    if (mode == 2u) { if (s != 0u) { return U2(0u, 0x80000000u); } return U2(0u, 0x3ff00000u); }
    return U2(0u, s);
  }
  if (E >= 0x433u) { if (f64e_is_nan(x)) { return F64_NAN; } return x; }
  let last = u2_shl(U2(1u, 0u), 0x433u - E);
  let mask = u2_sub(last, U2(1u, 0u));
  var z = x;
  if (mode == 0u || mode == 4u) {
    z = u2_add(z, u2_shr(last, 1u));
    if (((z.x & mask.x) | (z.y & mask.y)) == 0u && !away) { z = z & ~last; }
  } else if ((mode == 1u && s != 0u) || (mode == 2u && s == 0u)) {
    z = u2_add(z, mask);
  }
  return z & ~mask;
}
fn f64e_nearest(x: U2) -> U2 { return f64e_round_int(x, 0u); }
fn f64e_floor(x: U2) -> U2 { return f64e_round_int(x, 1u); }
fn f64e_ceil(x: U2) -> U2 { return f64e_round_int(x, 2u); }
fn f64e_trunc(x: U2) -> U2 { return f64e_round_int(x, 3u); }
fn f64e_nearest_away(x: U2) -> U2 { return f64e_round_int(x, 4u); }

// ---------------------------------------------------------------- bit operations
fn f64e_abs(x: U2) -> U2 { return U2(x.x, x.y & 0x7fffffffu); }
fn f64e_neg(x: U2) -> U2 { return U2(x.x, x.y ^ 0x80000000u); }
fn f64e_copysign(x: U2, y: U2) -> U2 { return U2(x.x, (x.y & 0x7fffffffu) | (y.y & 0x80000000u)); }

// ---------------------------------------------------------------- comparisons (WebAssembly's i32 results)
fn f64e_both_zero(a: U2, b: U2) -> bool { return (((a.y | b.y) & 0x7fffffffu) | a.x | b.x) == 0u; }
fn f64e_eq(a: U2, b: U2) -> u32 {
  if (f64e_is_nan(a) || f64e_is_nan(b)) { return 0u; }
  return select(0u, 1u, u2_eq(a, b) || f64e_both_zero(a, b));
}
fn f64e_ne(a: U2, b: U2) -> u32 { return 1u - f64e_eq(a, b); }
fn f64e_lt(a: U2, b: U2) -> u32 {
  if (f64e_is_nan(a) || f64e_is_nan(b)) { return 0u; }
  let sa = a.y >> 31u; let sb = b.y >> 31u;
  if (sa != sb) {
    if (PLANT == P_CMP) { return sa; }
    return select(0u, 1u, sa != 0u && !f64e_both_zero(a, b));
  }
  if (u2_eq(a, b)) { return 0u; }
  return select(0u, 1u, (sa != 0u) != u2_lt(a, b));
}
fn f64e_le(a: U2, b: U2) -> u32 {
  if (f64e_is_nan(a) || f64e_is_nan(b)) { return 0u; }
  let sa = a.y >> 31u; let sb = b.y >> 31u;
  if (sa != sb) { return select(0u, 1u, sa != 0u || f64e_both_zero(a, b)); }
  return select(0u, 1u, u2_eq(a, b) || ((sa != 0u) != u2_lt(a, b)));
}
fn f64e_gt(a: U2, b: U2) -> u32 { return f64e_lt(b, a); }
fn f64e_ge(a: U2, b: U2) -> u32 { return f64e_le(b, a); }

// ---------------------------------------------------------------- conversions to f64
fn f64e_from_mag(s: u32, m: U2) -> U2 { if (u2_zero(m)) { return U2(0u, 0u); } return f64e_round_wide(s, U4(m, 0u, 0u), 0); }
fn f64e_convert_i32_s(x: u32) -> U2 { let s = x >> 31u; return f64e_from_mag(s, U2(select(x, 0u - x, s != 0u), 0u)); }
fn f64e_convert_i32_u(x: u32) -> U2 { return f64e_from_mag(0u, U2(x, 0u)); }
fn f64e_convert_i64_s(x: U2) -> U2 { let s = x.y >> 31u; var m = x; if (s != 0u) { m = u2_sub(U2(0u, 0u), x); } return f64e_from_mag(s, m); }
fn f64e_convert_i64_u(x: U2) -> U2 { return f64e_from_mag(0u, x); }

// ---------------------------------------------------------------- truncations to integers (they trap)
// |trunc(x)| for finite x with |x| < 2^64
fn f64e_trunc_mag(x: U2) -> U2 {
  let E = (x.y >> 20u) & 0x7ffu;
  if (E < 0x3ffu) { return U2(0u, 0u); }
  let m = U2(x.x, (x.y & 0xfffffu) | 0x100000u);
  let sh = i32(E) - 1075;
  if (sh >= 0) { return u2_shl(m, u32(sh)); }
  return u2_shr(m, u32(-sh));
}
fn f64e_i32_trunc_f64_s(x: U2) -> u32 {
  // in range: -2^31 - 1 < x < 2^31 (the plant takes -2^31 - 1 itself)
  var lo_ok = f64e_gt(x, U2(0x00200000u, 0xc1e00000u));
  if (PLANT == P_TRUNC) { lo_ok = f64e_ge(x, U2(0x00200000u, 0xc1e00000u)); }
  if (lo_ok == 0u || f64e_lt(x, U2(0u, 0x41e00000u)) == 0u) { fl = 1u; return 0u; }
  let m = f64e_trunc_mag(x).x;
  return select(m, 0u - m, (x.y >> 31u) != 0u);
}
fn f64e_i32_trunc_f64_u(x: U2) -> u32 {
  // -1 < x < 2^32
  if (f64e_gt(x, U2(0u, 0xbff00000u)) == 0u || f64e_lt(x, U2(0u, 0x41f00000u)) == 0u) { fl = 1u; return 0u; }
  return f64e_trunc_mag(x).x;
}
fn f64e_i64_trunc_f64_s(x: U2) -> U2 {
  // -2^63 <= x < 2^63
  if (f64e_ge(x, U2(0u, 0xc3e00000u)) == 0u || f64e_lt(x, U2(0u, 0x43e00000u)) == 0u) { fl = 1u; return U2(0u, 0u); }
  let m = f64e_trunc_mag(x);
  if ((x.y >> 31u) != 0u) { return u2_sub(U2(0u, 0u), m); }
  return m;
}
fn f64e_i64_trunc_f64_u(x: U2) -> U2 {
  // -1 < x < 2^64
  if (f64e_gt(x, U2(0u, 0xbff00000u)) == 0u || f64e_lt(x, U2(0u, 0x43f00000u)) == 0u) { fl = 1u; return U2(0u, 0u); }
  return f64e_trunc_mag(x);
}

// ---------------------------------------------------------------- i64 (WebAssembly)
fn i64e_add(a: U2, b: U2) -> U2 { return u2_add(a, b); }
fn i64e_sub(a: U2, b: U2) -> U2 { return u2_sub(a, b); }
fn i64e_mul(a: U2, b: U2) -> U2 {
  let p = mul32(a.x, b.x);
  if (PLANT == P_I64) { return p; }
  return U2(p.x, p.y + a.x * b.y + a.y * b.x);
}
fn i64e_and(a: U2, b: U2) -> U2 { return a & b; }
fn i64e_or(a: U2, b: U2) -> U2 { return a | b; }
fn i64e_xor(a: U2, b: U2) -> U2 { return a ^ b; }
fn i64e_shl(a: U2, b: U2) -> U2 { return u2_shl(a, b.x & 63u); }
fn i64e_shr_u(a: U2, b: U2) -> U2 { return u2_shr(a, b.x & 63u); }
fn i64e_shr_s(a: U2, b: U2) -> U2 {
  let s = b.x & 63u;
  if (s == 0u && PLANT != P_SHIFT) { return a; }
  if (s < 32u) { return U2((a.x >> s) | (a.y << (32u - s)), u32(bitcast<i32>(a.y) >> s)); }
  return U2(u32(bitcast<i32>(a.y) >> (s - 32u)), u32(bitcast<i32>(a.y) >> 31u));
}
fn i64e_eq(a: U2, b: U2) -> u32 { return select(0u, 1u, u2_eq(a, b)); }
fn i64e_ne(a: U2, b: U2) -> u32 { return select(1u, 0u, u2_eq(a, b)); }
fn i64e_lt_u(a: U2, b: U2) -> u32 { return select(0u, 1u, u2_lt(a, b)); }
fn i64e_lt_s(a: U2, b: U2) -> u32 { return select(0u, 1u, u2_lt(U2(a.x, a.y ^ 0x80000000u), U2(b.x, b.y ^ 0x80000000u))); }
fn i64e_gt_u(a: U2, b: U2) -> u32 { return i64e_lt_u(b, a); }
fn i64e_gt_s(a: U2, b: U2) -> u32 { return i64e_lt_s(b, a); }
fn i64e_le_u(a: U2, b: U2) -> u32 { return 1u - i64e_lt_u(b, a); }
fn i64e_le_s(a: U2, b: U2) -> u32 { return 1u - i64e_lt_s(b, a); }
fn i64e_ge_u(a: U2, b: U2) -> u32 { return 1u - i64e_lt_u(a, b); }
fn i64e_ge_s(a: U2, b: U2) -> u32 { return 1u - i64e_lt_s(a, b); }
fn i64e_eqz(a: U2) -> u32 { return select(0u, 1u, u2_zero(a)); }
fn i64e_extend_i32_s(x: u32) -> U2 { return U2(x, u32(bitcast<i32>(x) >> 31u)); }
fn i64e_extend_i32_u(x: u32) -> U2 { return U2(x, 0u); }
fn i64e_wrap(a: U2) -> u32 { return a.x; }

// ---------------------------------------------------------------- i32 (WebAssembly; u32 wraps as i32 does)
fn i32e_add(a: u32, b: u32) -> u32 { return a + b; }
fn i32e_sub(a: u32, b: u32) -> u32 { return a - b; }
fn i32e_mul(a: u32, b: u32) -> u32 { return a * b; }
fn i32e_and(a: u32, b: u32) -> u32 { return a & b; }
fn i32e_or(a: u32, b: u32) -> u32 { return a | b; }
fn i32e_xor(a: u32, b: u32) -> u32 { return a ^ b; }
fn i32e_shl(a: u32, b: u32) -> u32 { return a << (b & 31u); }
fn i32e_shr_u(a: u32, b: u32) -> u32 { return a >> (b & 31u); }
fn i32e_shr_s(a: u32, b: u32) -> u32 { return u32(bitcast<i32>(a) >> (b & 31u)); }
fn i32e_eq(a: u32, b: u32) -> u32 { return select(0u, 1u, a == b); }
fn i32e_ne(a: u32, b: u32) -> u32 { return select(0u, 1u, a != b); }
fn i32e_lt_u(a: u32, b: u32) -> u32 { return select(0u, 1u, a < b); }
fn i32e_lt_s(a: u32, b: u32) -> u32 { return select(0u, 1u, bitcast<i32>(a) < bitcast<i32>(b)); }
fn i32e_gt_u(a: u32, b: u32) -> u32 { return select(0u, 1u, a > b); }
fn i32e_gt_s(a: u32, b: u32) -> u32 { return select(0u, 1u, bitcast<i32>(a) > bitcast<i32>(b)); }
fn i32e_le_u(a: u32, b: u32) -> u32 { return select(0u, 1u, a <= b); }
fn i32e_le_s(a: u32, b: u32) -> u32 { return select(0u, 1u, bitcast<i32>(a) <= bitcast<i32>(b)); }
fn i32e_ge_u(a: u32, b: u32) -> u32 { return select(0u, 1u, a >= b); }
fn i32e_ge_s(a: u32, b: u32) -> u32 { return select(0u, 1u, bitcast<i32>(a) >= bitcast<i32>(b)); }
fn i32e_eqz(a: u32) -> u32 { return select(0u, 1u, a == 0u); }

// GENERATED by engine/kernel/wgsl/translate_wgsl.mjs from kernel_step1.wasm. Do not edit.
// roots: f188, f189, atan, g_sqrt, g_div; plant: none
struct R_f64_f64 { r0: vec2<u32>, r1: vec2<u32> }
fn k_l1_sincos(p_x: vec2<u32>) -> R_f64_f64 {
  var br: u32 = 0u;
  var v_x: vec2<u32> = p_x;
  var v_n: vec2<u32>;
  var v_r: vec2<u32>;
  var v_w: vec2<u32>;
  var v_y0: vec2<u32>;
  var v_y1: vec2<u32>;
  var v_z: vec2<u32>;
  var v_v: vec2<u32>;
  var v_q: vec2<u32>;
  var v_ks: vec2<u32>;
  var v_kc: vec2<u32>;
  var v_ww: vec2<u32>;
  var v_hz: vec2<u32>;
  var v_w1: vec2<u32>;
  var v_m: u32;
  let t0: vec2<u32> = v_x;
  let t1: vec2<u32> = f64e_abs(t0);
  let t2: vec2<u32> = vec2<u32>(0x0u, 0x40500000u);
  let t3: u32 = f64e_lt(t1, t2);
  let t4: u32 = i32e_eqz(t3);
  loop {
    if (t4 != 0u) {
      fl = 1u; return R_f64_f64(vec2<u32>(0u, 0u), vec2<u32>(0u, 0u));
    }
    break;
  }
  if (br == 1u) { br = 0u; }
  let t5: vec2<u32> = v_x;
  let t6: vec2<u32> = vec2<u32>(0x6dc9c883u, 0x3fe45f30u);
  let t7: vec2<u32> = f64e_mul(t5, t6);
  let t8: vec2<u32> = f64e_nearest(t7);
  v_n = t8;
  let t9: vec2<u32> = v_x;
  let t10: vec2<u32> = v_n;
  let t11: vec2<u32> = vec2<u32>(0x54400000u, 0x3ff921fbu);
  let t12: vec2<u32> = f64e_mul(t10, t11);
  let t13: vec2<u32> = f64e_sub(t9, t12);
  v_r = t13;
  let t14: vec2<u32> = v_n;
  let t15: vec2<u32> = vec2<u32>(0x1a626331u, 0x3dd0b461u);
  let t16: vec2<u32> = f64e_mul(t14, t15);
  v_w = t16;
  let t17: vec2<u32> = v_r;
  let t18: vec2<u32> = v_w;
  let t19: vec2<u32> = f64e_sub(t17, t18);
  v_y0 = t19;
  let t20: vec2<u32> = v_r;
  let t21: vec2<u32> = v_y0;
  let t22: vec2<u32> = f64e_sub(t20, t21);
  let t23: vec2<u32> = v_w;
  let t24: vec2<u32> = f64e_sub(t22, t23);
  v_y1 = t24;
  let t25: vec2<u32> = v_y0;
  let t26: vec2<u32> = v_y0;
  let t27: vec2<u32> = f64e_mul(t25, t26);
  v_z = t27;
  let t28: vec2<u32> = v_z;
  let t29: vec2<u32> = v_y0;
  let t30: vec2<u32> = f64e_mul(t28, t29);
  v_v = t30;
  let t31: vec2<u32> = vec2<u32>(0x1110f8a6u, 0x3f811111u);
  let t32: vec2<u32> = v_z;
  let t33: vec2<u32> = vec2<u32>(0x19c161d5u, 0xbf2a01a0u);
  let t34: vec2<u32> = v_z;
  let t35: vec2<u32> = vec2<u32>(0x57b1fe7du, 0x3ec71de3u);
  let t36: vec2<u32> = v_z;
  let t37: vec2<u32> = vec2<u32>(0x8a2b9cebu, 0xbe5ae5e6u);
  let t38: vec2<u32> = v_z;
  let t39: vec2<u32> = vec2<u32>(0x5acfd57cu, 0x3de5d93au);
  let t40: vec2<u32> = f64e_mul(t38, t39);
  let t41: vec2<u32> = f64e_add(t37, t40);
  let t42: vec2<u32> = f64e_mul(t36, t41);
  let t43: vec2<u32> = f64e_add(t35, t42);
  let t44: vec2<u32> = f64e_mul(t34, t43);
  let t45: vec2<u32> = f64e_add(t33, t44);
  let t46: vec2<u32> = f64e_mul(t32, t45);
  let t47: vec2<u32> = f64e_add(t31, t46);
  v_q = t47;
  let t48: vec2<u32> = v_y0;
  let t49: vec2<u32> = v_z;
  let t50: vec2<u32> = vec2<u32>(0x0u, 0x3fe00000u);
  let t51: vec2<u32> = v_y1;
  let t52: vec2<u32> = f64e_mul(t50, t51);
  let t53: vec2<u32> = v_v;
  let t54: vec2<u32> = v_q;
  let t55: vec2<u32> = f64e_mul(t53, t54);
  let t56: vec2<u32> = f64e_sub(t52, t55);
  let t57: vec2<u32> = f64e_mul(t49, t56);
  let t58: vec2<u32> = v_y1;
  let t59: vec2<u32> = f64e_sub(t57, t58);
  let t60: vec2<u32> = v_v;
  let t61: vec2<u32> = vec2<u32>(0x55555549u, 0xbfc55555u);
  let t62: vec2<u32> = f64e_mul(t60, t61);
  let t63: vec2<u32> = f64e_sub(t59, t62);
  let t64: vec2<u32> = f64e_sub(t48, t63);
  v_ks = t64;
  let t65: vec2<u32> = v_z;
  let t66: vec2<u32> = v_z;
  let t67: vec2<u32> = f64e_mul(t65, t66);
  v_ww = t67;
  let t68: vec2<u32> = v_z;
  let t69: vec2<u32> = vec2<u32>(0x5555554cu, 0x3fa55555u);
  let t70: vec2<u32> = v_z;
  let t71: vec2<u32> = vec2<u32>(0x16c15177u, 0xbf56c16cu);
  let t72: vec2<u32> = v_z;
  let t73: vec2<u32> = vec2<u32>(0x19cb1590u, 0x3efa01a0u);
  let t74: vec2<u32> = f64e_mul(t72, t73);
  let t75: vec2<u32> = f64e_add(t71, t74);
  let t76: vec2<u32> = f64e_mul(t70, t75);
  let t77: vec2<u32> = f64e_add(t69, t76);
  let t78: vec2<u32> = f64e_mul(t68, t77);
  let t79: vec2<u32> = v_ww;
  let t80: vec2<u32> = v_ww;
  let t81: vec2<u32> = f64e_mul(t79, t80);
  let t82: vec2<u32> = vec2<u32>(0x809c52adu, 0xbe927e4fu);
  let t83: vec2<u32> = v_z;
  let t84: vec2<u32> = vec2<u32>(0xbdb4b1c4u, 0x3e21ee9eu);
  let t85: vec2<u32> = v_z;
  let t86: vec2<u32> = vec2<u32>(0xbe8838d4u, 0xbda8fae9u);
  let t87: vec2<u32> = f64e_mul(t85, t86);
  let t88: vec2<u32> = f64e_add(t84, t87);
  let t89: vec2<u32> = f64e_mul(t83, t88);
  let t90: vec2<u32> = f64e_add(t82, t89);
  let t91: vec2<u32> = f64e_mul(t81, t90);
  let t92: vec2<u32> = f64e_add(t78, t91);
  v_q = t92;
  let t93: vec2<u32> = vec2<u32>(0x0u, 0x3fe00000u);
  let t94: vec2<u32> = v_z;
  let t95: vec2<u32> = f64e_mul(t93, t94);
  v_hz = t95;
  let t96: vec2<u32> = vec2<u32>(0x0u, 0x3ff00000u);
  let t97: vec2<u32> = v_hz;
  let t98: vec2<u32> = f64e_sub(t96, t97);
  v_w1 = t98;
  let t99: vec2<u32> = v_w1;
  let t100: vec2<u32> = vec2<u32>(0x0u, 0x3ff00000u);
  let t101: vec2<u32> = v_w1;
  let t102: vec2<u32> = f64e_sub(t100, t101);
  let t103: vec2<u32> = v_hz;
  let t104: vec2<u32> = f64e_sub(t102, t103);
  let t105: vec2<u32> = v_z;
  let t106: vec2<u32> = v_q;
  let t107: vec2<u32> = f64e_mul(t105, t106);
  let t108: vec2<u32> = v_y0;
  let t109: vec2<u32> = v_y1;
  let t110: vec2<u32> = f64e_mul(t108, t109);
  let t111: vec2<u32> = f64e_sub(t107, t110);
  let t112: vec2<u32> = f64e_add(t104, t111);
  let t113: vec2<u32> = f64e_add(t99, t112);
  v_kc = t113;
  let t114: vec2<u32> = v_n;
  let t115: vec2<u32> = f64e_i64_trunc_f64_s(t114);
  if (fl != 0u) { return R_f64_f64(vec2<u32>(0u, 0u), vec2<u32>(0u, 0u)); }
  let t116: vec2<u32> = vec2<u32>(0x3u, 0x0u);
  let t117: vec2<u32> = i64e_and(t115, t116);
  let t118: u32 = i64e_wrap(t117);
  v_m = t118;
  loop {
    loop {
      loop {
        loop {
          let t119: u32 = v_m;
          if (t119 == 0u) {
            br = 5u; break;
          } else if (t119 == 1u) {
            br = 4u; break;
          } else if (t119 == 2u) {
            br = 3u; break;
          } else {
            br = 2u; break;
          }
        }
        if (br == 5u) { br = 0u; }
        if (br != 0u) { break; }
        let t120: vec2<u32> = v_ks;
        let t121: vec2<u32> = v_kc;
        return R_f64_f64(t120, t121);
      }
      if (br == 4u) { br = 0u; }
      if (br != 0u) { break; }
      let t122: vec2<u32> = v_kc;
      let t123: vec2<u32> = v_ks;
      let t124: vec2<u32> = f64e_neg(t123);
      return R_f64_f64(t122, t124);
    }
    if (br == 3u) { br = 0u; }
    if (br != 0u) { break; }
    let t125: vec2<u32> = v_ks;
    let t126: vec2<u32> = f64e_neg(t125);
    let t127: vec2<u32> = v_kc;
    let t128: vec2<u32> = f64e_neg(t127);
    return R_f64_f64(t126, t128);
  }
  if (br == 2u) { br = 0u; }
  let t129: vec2<u32> = v_kc;
  let t130: vec2<u32> = f64e_neg(t129);
  let t131: vec2<u32> = v_ks;
  return R_f64_f64(t130, t131);
}
fn k_f188(p_x: vec2<u32>) -> vec2<u32> {
  var br: u32 = 0u;
  var v_x: vec2<u32> = p_x;
  let t0: vec2<u32> = v_x;
  let t1 = k_l1_sincos(t0);
  let t2: vec2<u32> = t1.r0;
  let t3: vec2<u32> = t1.r1;
  if (fl != 0u) { return vec2<u32>(0u, 0u); }
  return t2;
}
fn k_f189(p_x: vec2<u32>) -> vec2<u32> {
  var br: u32 = 0u;
  var v_x: vec2<u32> = p_x;
  var v_s: vec2<u32>;
  let t0: vec2<u32> = v_x;
  let t1 = k_l1_sincos(t0);
  let t2: vec2<u32> = t1.r0;
  let t3: vec2<u32> = t1.r1;
  if (fl != 0u) { return vec2<u32>(0u, 0u); }
  v_s = t3;
  let t4: vec2<u32> = v_s;
  return t4;
}
fn k_atan(p_x: vec2<u32>) -> vec2<u32> {
  var br: u32 = 0u;
  var v_x: vec2<u32> = p_x;
  var v_ax: vec2<u32>;
  var v_xx: vec2<u32>;
  var v_z: vec2<u32>;
  var v_w: vec2<u32>;
  var v_s1: vec2<u32>;
  var v_s2: vec2<u32>;
  var v_hi: vec2<u32>;
  var v_lo: vec2<u32>;
  var v_id: u32;
  var v_neg: u32;
  var v_r: vec2<u32>;
  let t0: vec2<u32> = v_x;
  let t1: vec2<u32> = f64e_abs(t0);
  v_ax = t1;
  let t2: vec2<u32> = v_x;
  let t3: vec2<u32> = vec2<u32>(0x0u, 0x0u);
  let t4: u32 = f64e_lt(t2, t3);
  v_neg = t4;
  let t5: vec2<u32> = v_ax;
  let t6: vec2<u32> = vec2<u32>(0x0u, 0x44100000u);
  let t7: u32 = f64e_ge(t5, t6);
  loop {
    if (t7 != 0u) {
      let t8: vec2<u32> = vec2<u32>(0x54442d18u, 0x3ff921fbu);
      let t9: vec2<u32> = t8;
      let t10: vec2<u32> = vec2<u32>(0x33145c07u, 0x3c91a626u);
      let t11: vec2<u32> = t10;
      let t12: vec2<u32> = f64e_add(t9, t11);
      v_r = t12;
      let t13: u32 = v_neg;
      loop {
        if (t13 != 0u) {
          let t14: vec2<u32> = v_r;
          let t15: vec2<u32> = f64e_neg(t14);
          v_r = t15;
        }
        break;
      }
      if (br == 2u) { br = 0u; }
      if (br != 0u) { break; }
      let t16: vec2<u32> = v_r;
      return t16;
    }
    break;
  }
  if (br == 1u) { br = 0u; }
  let t17: vec2<u32> = v_x;
  v_xx = t17;
  let t18: vec2<u32> = v_ax;
  let t19: vec2<u32> = vec2<u32>(0x0u, 0x3fdc0000u);
  let t20: u32 = f64e_lt(t18, t19);
  loop {
    if (t20 != 0u) {
      let t21: vec2<u32> = v_ax;
      let t22: vec2<u32> = vec2<u32>(0x0u, 0x3e200000u);
      let t23: u32 = f64e_lt(t21, t22);
      loop {
        if (t23 != 0u) {
          let t24: vec2<u32> = v_x;
          return t24;
        }
        break;
      }
      if (br == 4u) { br = 0u; }
      if (br != 0u) { break; }
      let t25: u32 = 4294967295u;
      v_id = t25;
    } else {
      let t26: vec2<u32> = v_ax;
      let t27: vec2<u32> = vec2<u32>(0x0u, 0x3ff30000u);
      let t28: u32 = f64e_lt(t26, t27);
      loop {
        if (t28 != 0u) {
          let t29: vec2<u32> = v_ax;
          let t30: vec2<u32> = vec2<u32>(0x0u, 0x3fe60000u);
          let t31: u32 = f64e_lt(t29, t30);
          loop {
            if (t31 != 0u) {
              let t32: u32 = 0u;
              v_id = t32;
              let t33: vec2<u32> = vec2<u32>(0x0u, 0x40000000u);
              let t34: vec2<u32> = v_ax;
              let t35: vec2<u32> = f64e_mul(t33, t34);
              let t36: vec2<u32> = vec2<u32>(0x0u, 0x3ff00000u);
              let t37: vec2<u32> = f64e_sub(t35, t36);
              let t38: vec2<u32> = vec2<u32>(0x0u, 0x40000000u);
              let t39: vec2<u32> = v_ax;
              let t40: vec2<u32> = f64e_add(t38, t39);
              let t41: vec2<u32> = f64e_div(t37, t40);
              v_xx = t41;
            } else {
              let t42: u32 = 1u;
              v_id = t42;
              let t43: vec2<u32> = v_ax;
              let t44: vec2<u32> = vec2<u32>(0x0u, 0x3ff00000u);
              let t45: vec2<u32> = f64e_sub(t43, t44);
              let t46: vec2<u32> = v_ax;
              let t47: vec2<u32> = vec2<u32>(0x0u, 0x3ff00000u);
              let t48: vec2<u32> = f64e_add(t46, t47);
              let t49: vec2<u32> = f64e_div(t45, t48);
              v_xx = t49;
            }
            break;
          }
          if (br == 6u) { br = 0u; }
          if (br != 0u) { break; }
        } else {
          let t50: vec2<u32> = v_ax;
          let t51: vec2<u32> = vec2<u32>(0x0u, 0x40038000u);
          let t52: u32 = f64e_lt(t50, t51);
          loop {
            if (t52 != 0u) {
              let t53: u32 = 2u;
              v_id = t53;
              let t54: vec2<u32> = v_ax;
              let t55: vec2<u32> = vec2<u32>(0x0u, 0x3ff80000u);
              let t56: vec2<u32> = f64e_sub(t54, t55);
              let t57: vec2<u32> = vec2<u32>(0x0u, 0x3ff00000u);
              let t58: vec2<u32> = vec2<u32>(0x0u, 0x3ff80000u);
              let t59: vec2<u32> = v_ax;
              let t60: vec2<u32> = f64e_mul(t58, t59);
              let t61: vec2<u32> = f64e_add(t57, t60);
              let t62: vec2<u32> = f64e_div(t56, t61);
              v_xx = t62;
            } else {
              let t63: u32 = 3u;
              v_id = t63;
              let t64: vec2<u32> = vec2<u32>(0x0u, 0xbff00000u);
              let t65: vec2<u32> = v_ax;
              let t66: vec2<u32> = f64e_div(t64, t65);
              v_xx = t66;
            }
            break;
          }
          if (br == 7u) { br = 0u; }
          if (br != 0u) { break; }
        }
        break;
      }
      if (br == 5u) { br = 0u; }
      if (br != 0u) { break; }
    }
    break;
  }
  if (br == 3u) { br = 0u; }
  let t67: vec2<u32> = v_xx;
  let t68: vec2<u32> = v_xx;
  let t69: vec2<u32> = f64e_mul(t67, t68);
  v_z = t69;
  let t70: vec2<u32> = v_z;
  let t71: vec2<u32> = v_z;
  let t72: vec2<u32> = f64e_mul(t70, t71);
  v_w = t72;
  let t73: vec2<u32> = v_z;
  let t74: vec2<u32> = vec2<u32>(0x5555550du, 0x3fd55555u);
  let t75: vec2<u32> = t74;
  let t76: vec2<u32> = v_w;
  let t77: vec2<u32> = vec2<u32>(0x920083ffu, 0x3fc24924u);
  let t78: vec2<u32> = t77;
  let t79: vec2<u32> = v_w;
  let t80: vec2<u32> = vec2<u32>(0xc54c206eu, 0x3fb745cdu);
  let t81: vec2<u32> = t80;
  let t82: vec2<u32> = v_w;
  let t83: vec2<u32> = vec2<u32>(0xa0d03d51u, 0x3fb10d66u);
  let t84: vec2<u32> = t83;
  let t85: vec2<u32> = v_w;
  let t86: vec2<u32> = vec2<u32>(0x24760debu, 0x3fa97b4bu);
  let t87: vec2<u32> = t86;
  let t88: vec2<u32> = v_w;
  let t89: vec2<u32> = vec2<u32>(0xe322da11u, 0x3f90ad3au);
  let t90: vec2<u32> = t89;
  let t91: vec2<u32> = f64e_mul(t88, t90);
  let t92: vec2<u32> = f64e_add(t87, t91);
  let t93: vec2<u32> = f64e_mul(t85, t92);
  let t94: vec2<u32> = f64e_add(t84, t93);
  let t95: vec2<u32> = f64e_mul(t82, t94);
  let t96: vec2<u32> = f64e_add(t81, t95);
  let t97: vec2<u32> = f64e_mul(t79, t96);
  let t98: vec2<u32> = f64e_add(t78, t97);
  let t99: vec2<u32> = f64e_mul(t76, t98);
  let t100: vec2<u32> = f64e_add(t75, t99);
  let t101: vec2<u32> = f64e_mul(t73, t100);
  v_s1 = t101;
  let t102: vec2<u32> = v_w;
  let t103: vec2<u32> = vec2<u32>(0x9998ebc4u, 0xbfc99999u);
  let t104: vec2<u32> = t103;
  let t105: vec2<u32> = v_w;
  let t106: vec2<u32> = vec2<u32>(0xfe231671u, 0xbfbc71c6u);
  let t107: vec2<u32> = t106;
  let t108: vec2<u32> = v_w;
  let t109: vec2<u32> = vec2<u32>(0xaf749a6du, 0xbfb3b0f2u);
  let t110: vec2<u32> = t109;
  let t111: vec2<u32> = v_w;
  let t112: vec2<u32> = vec2<u32>(0x52defd9au, 0xbfadde2du);
  let t113: vec2<u32> = t112;
  let t114: vec2<u32> = v_w;
  let t115: vec2<u32> = vec2<u32>(0x2c6a6c2fu, 0xbfa2b444u);
  let t116: vec2<u32> = t115;
  let t117: vec2<u32> = f64e_mul(t114, t116);
  let t118: vec2<u32> = f64e_add(t113, t117);
  let t119: vec2<u32> = f64e_mul(t111, t118);
  let t120: vec2<u32> = f64e_add(t110, t119);
  let t121: vec2<u32> = f64e_mul(t108, t120);
  let t122: vec2<u32> = f64e_add(t107, t121);
  let t123: vec2<u32> = f64e_mul(t105, t122);
  let t124: vec2<u32> = f64e_add(t104, t123);
  let t125: vec2<u32> = f64e_mul(t102, t124);
  v_s2 = t125;
  let t126: u32 = v_id;
  let t127: u32 = 0u;
  let t128: u32 = i32e_lt_s(t126, t127);
  loop {
    if (t128 != 0u) {
      let t129: vec2<u32> = v_xx;
      let t130: vec2<u32> = v_xx;
      let t131: vec2<u32> = v_s1;
      let t132: vec2<u32> = v_s2;
      let t133: vec2<u32> = f64e_add(t131, t132);
      let t134: vec2<u32> = f64e_mul(t130, t133);
      let t135: vec2<u32> = f64e_sub(t129, t134);
      return t135;
    }
    break;
  }
  if (br == 8u) { br = 0u; }
  let t136: u32 = v_id;
  let t137: u32 = 0u;
  let t138: u32 = i32e_eq(t136, t137);
  loop {
    if (t138 != 0u) {
      let t139: vec2<u32> = vec2<u32>(0x561bb4fu, 0x3fddac67u);
      let t140: vec2<u32> = t139;
      v_hi = t140;
      let t141: vec2<u32> = vec2<u32>(0x222f65e2u, 0x3c7a2b7fu);
      let t142: vec2<u32> = t141;
      v_lo = t142;
    }
    break;
  }
  if (br == 9u) { br = 0u; }
  let t143: u32 = v_id;
  let t144: u32 = 1u;
  let t145: u32 = i32e_eq(t143, t144);
  loop {
    if (t145 != 0u) {
      let t146: vec2<u32> = vec2<u32>(0x54442d18u, 0x3fe921fbu);
      let t147: vec2<u32> = t146;
      v_hi = t147;
      let t148: vec2<u32> = vec2<u32>(0x33145c07u, 0x3c81a626u);
      let t149: vec2<u32> = t148;
      v_lo = t149;
    }
    break;
  }
  if (br == 10u) { br = 0u; }
  let t150: u32 = v_id;
  let t151: u32 = 2u;
  let t152: u32 = i32e_eq(t150, t151);
  loop {
    if (t152 != 0u) {
      let t153: vec2<u32> = vec2<u32>(0xd281f69bu, 0x3fef730bu);
      let t154: vec2<u32> = t153;
      v_hi = t154;
      let t155: vec2<u32> = vec2<u32>(0x7af0cbbdu, 0x3c700788u);
      let t156: vec2<u32> = t155;
      v_lo = t156;
    }
    break;
  }
  if (br == 11u) { br = 0u; }
  let t157: u32 = v_id;
  let t158: u32 = 3u;
  let t159: u32 = i32e_eq(t157, t158);
  loop {
    if (t159 != 0u) {
      let t160: vec2<u32> = vec2<u32>(0x54442d18u, 0x3ff921fbu);
      let t161: vec2<u32> = t160;
      v_hi = t161;
      let t162: vec2<u32> = vec2<u32>(0x33145c07u, 0x3c91a626u);
      let t163: vec2<u32> = t162;
      v_lo = t163;
    }
    break;
  }
  if (br == 12u) { br = 0u; }
  let t164: vec2<u32> = v_hi;
  let t165: vec2<u32> = v_xx;
  let t166: vec2<u32> = v_s1;
  let t167: vec2<u32> = v_s2;
  let t168: vec2<u32> = f64e_add(t166, t167);
  let t169: vec2<u32> = f64e_mul(t165, t168);
  let t170: vec2<u32> = v_lo;
  let t171: vec2<u32> = f64e_sub(t169, t170);
  let t172: vec2<u32> = v_xx;
  let t173: vec2<u32> = f64e_sub(t171, t172);
  let t174: vec2<u32> = f64e_sub(t164, t173);
  v_r = t174;
  let t175: u32 = v_neg;
  loop {
    if (t175 != 0u) {
      let t176: vec2<u32> = v_r;
      let t177: vec2<u32> = f64e_neg(t176);
      v_r = t177;
    }
    break;
  }
  if (br == 13u) { br = 0u; }
  let t178: vec2<u32> = v_r;
  return t178;
}
fn k_g_sqrt(p_x: vec2<u32>) -> vec2<u32> {
  var br: u32 = 0u;
  var v_x: vec2<u32> = p_x;
  let t0: vec2<u32> = v_x;
  let t1: vec2<u32> = f64e_sqrt(t0);
  return t1;
}
fn k_g_div(p_x: vec2<u32>, p_y: vec2<u32>) -> vec2<u32> {
  var br: u32 = 0u;
  var v_x: vec2<u32> = p_x;
  var v_y: vec2<u32> = p_y;
  let t0: vec2<u32> = v_x;
  let t1: vec2<u32> = v_y;
  let t2: vec2<u32> = f64e_div(t0, t1);
  return t2;
}
fn export_l1_sin(a0: vec2<u32>) -> vec2<u32> { return k_f188(a0); }
fn export_l1_cos(a0: vec2<u32>) -> vec2<u32> { return k_f189(a0); }
fn export_g_atan(a0: vec2<u32>) -> vec2<u32> { return k_atan(a0); }
fn export_g_sqrt(a0: vec2<u32>) -> vec2<u32> { return k_g_sqrt(a0); }
fn export_g_div(a0: vec2<u32>, a1: vec2<u32>) -> vec2<u32> { return k_g_div(a0, a1); }

// step1_main.wgsl -- S1X step 1 on WebGPU (SPEC_WGSL.md section 4): the record loop and the entry point.
// Hand-written, the analogue of s1x/step1.cu: only the loop over records and the dispatch. The leaves are
// translate_wgsl.mjs's (export_l1_sin, export_l1_cos, export_g_atan, export_g_sqrt, export_g_div), on f64e.wgsl.
// Invocation i handles records start + i, start + i + T, ... below end (T invocations in the dispatch) and writes
// only out[r] and flag[r] of the records r it handles. A record whose flag is set traps; its value is written as 0.
struct Params { fn_id: u32, start: u32, end: u32, pad: u32 }
@group(0) @binding(0) var<storage, read> inp: array<vec4<u32>>;          // record r: x (lo, hi), y (lo, hi)
@group(0) @binding(1) var<storage, read_write> outv: array<vec2<u32>>;
@group(0) @binding(2) var<storage, read_write> flags: array<u32>;
@group(0) @binding(3) var<uniform> pm: Params;
//PD2-BINDING

override WG: u32 = 256u;

@compute @workgroup_size(WG)
fn main(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(num_workgroups) nw: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>) {
  let T = nw.x * WG;
  for (var r = pm.start + gid.x; r < pm.end; r += T) {
    let rec = inp[r];
    fl = 0u;
    var v = vec2<u32>(0u, 0u);
    switch pm.fn_id {
      case 1u: { v = export_l1_sin(rec.xy); }
      case 2u: { v = export_l1_cos(rec.xy); }
      case 3u: { v = export_g_atan(rec.xy); }
      case 4u: { v = export_g_sqrt(rec.xy); }
      case 5u: { v = export_g_div(rec.xy, rec.zw); }
      default: { fl = 2u; }
    }
    if (fl != 0u) { v = vec2<u32>(0u, 0u); }
    //PD1
    //STORE
    outv[r] = v; flags[r] = fl;
  }
}
