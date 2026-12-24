// cap_check.mjs: checks amendment 3's statement on the fixed profile's table (A5/A4a, DSTAR read under amendment 3).
// Statement (A5_OMITTED_BOUND_AMEND3.md section 2): from depth 4 on, K2's base sits at its cap 2 for every incomplete
// sample, so each row is set by the binomial weight of the samples with more than d spectators.
// For each table, each L in {12, 18, 24} and each d = 1..19 it reports:
//   - whether every sample n <= d has base exactly 0 and every sample n > d has base exactly 2;
//   - w(d) = sum_{n=d+1..19} prob_n, computed in exact rational arithmetic (BigInt) from p = 216 / L^3 = (12/L)^3 / 8;
//   - the relative difference of the table's omitted from 2 w(d), and of its r2 from 144 (2 w(d) + trunc_max * sum_{n<=19}
//     prob_n + tail), tail exact as sum_{n>=20} prob_n.
// It reads only the table files named on the command line; it imports nothing of the profile.
// Usage: node conformance/unify/a5_runs/cap_check.mjs <table.jsonl> [<table.jsonl> ...]
import {readFileSync} from 'node:fs';

const trunc = Math.expm1(12e-18);
const SCALE = 10n ** 60n;
const comb = (a, b) => { let r = 1n; for (let t = 1n; t <= b; t++) r = r * (a - b + t) / t; return r; };
// exact weights as BigInt numerators over a common denominator, returned as doubles via a scaled division
function weights(L) {
  const N = L ** 3 / 72, L3 = BigInt(L) ** 3n, num = 216n, rest = L3 - 216n;
  const den = L3 ** BigInt(N - 1);
  const terms = [];
  for (let n = 0; n <= N - 1; n++) terms.push(comb(BigInt(N - 1), BigInt(n)) * num ** BigInt(n) * rest ** BigInt(N - 1 - n));
  const toNum = x => Number(x * SCALE / den) / Number(SCALE);
  const sumRange = (a, b) => { let s = 0n; for (let n = a; n <= b; n++) s += terms[n]; return s; };
  return {N, w: d => toNum(sumRange(d + 1, 19)), sum19: toNum(sumRange(0, 19)), tail: toNum(sumRange(20, N - 1))};
}
const rel = (a, b) => (a === b ? 0 : Math.abs(a - b) / Math.abs(b));
const W = Object.fromEntries([12, 18, 24].map(L => [L, weights(L)]));
const summary = [];
for (const file of process.argv.slice(2)) {
  const rows = new Map(), samples = new Map();
  for (const line of readFileSync(file, 'utf8').split('\n')) {
    if (!line.trim()) continue;
    const o = JSON.parse(line);
    if (o.kind === 'row') rows.set(`${o.L},${o.d}`, o);
    if (o.kind === 'sample') samples.set(`${o.L},${o.d},${o.n}`, o.base);
  }
  let maxRelOmitted4 = 0, maxRelR2_4 = 0, allPattern4 = true;
  for (const L of [12, 18, 24]) {
    const {w, sum19, tail} = W[L];
    for (let d = 1; d <= 19; d++) {
      const r = rows.get(`${L},${d}`);
      const bases = Array.from({length: 20}, (_, n) => samples.get(`${L},${d},${n}`));
      const zeroUpToD = bases.every((b, n) => n > d || Object.is(b, 0));
      const notAtCap = bases.map((b, n) => [n, b]).filter(([n, b]) => n > d && b !== 2).map(([n]) => n);
      const wd = w(d), predOmitted = 2 * wd, predR2 = 144 * (predOmitted + trunc * sum19 + tail);
      const relOmitted = predOmitted === 0 ? (r.omitted === 0 ? 0 : Infinity) : rel(r.omitted, predOmitted);
      const relR2 = rel(r.r2, predR2);
      const line = {table: file, L, d, zeroUpToD, notAtCap, w: wd, omitted: r.omitted, twoW: predOmitted, relOmitted,
        r2: r.r2, r2FromCap: predR2, relR2, meets: r.meets, r2CapOnly: 288 * wd, tail144: 144 * tail};
      console.log(JSON.stringify(line));
      if (d >= 4) {
        allPattern4 &&= zeroUpToD && notAtCap.length === 0;
        maxRelOmitted4 = Math.max(maxRelOmitted4, relOmitted);
        maxRelR2_4 = Math.max(maxRelR2_4, relR2);
      }
    }
  }
  summary.push({table: file, fromDepth: 4, everyIncompleteAtCapAndCompleteZero: allPattern4, maxRelOmitted: maxRelOmitted4, maxRelR2: maxRelR2_4});
}
for (const s of summary) console.log(JSON.stringify({summary: s}));
