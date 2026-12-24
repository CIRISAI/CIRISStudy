# PRICE-FORM-1 amendment 2 (2026-12-06, committed alone, before any branch is read)

**What was wrong.** Amendment 1 section 2(a) set the extrapolation term of `E` to `2 max(|d45|, |d45| q/(1-q))`.
The instrument's author showed (`PRICE_FORM1_RULINGS_DRAFT.md`) that this makes CONVERGES-TO-32/9 unreachable:
`delta4 = |I_inf - I4| = |d45|/(1-q) = |d45| (1 + q/(1-q)) <= 2 |d45| max(1, q/(1-q)) <= E` for every `q` in
`(0, 1)`, so `delta <= E` always comes with `delta4 <= E`, which is NOT-PINNED. Plant M7 (exact geometric,
`q = 0.54`) reads NOT-PINNED under it. A test that cannot return its positive branch is not a test. Section 2(a)
is withdrawn. No level-5 number had been printed when this was found or when this amendment was committed.

**The rule, replacing 2(a) and 2(b).** A hidden slower error mode (review M-B2) is guarded by data, not by
inflating `E`: three levels cannot see a second mode; four can.
- The extrapolation term of `E` is the frozen stake's: Aitken's own correction `|d45| q/(1-q)`. The other terms
  (FP, FP-dir, level-5 axis spread, dropped core) are as frozen.
- **Level 6 is unconditional** (`m = 21`, `ng 6`, `195,706,368` points; amendment 1's definition), and **gate
  G-MODE** reads before any branch: Aitken on levels (4, 5, 6) must agree with Aitken on (3, 4, 5) within `E`,
  and `q' = d56/d45` must lie in `(0, 1)`. If G-MODE fails, the result is NOT-PINNED.
- The branches are the frozen ones (M-B1's separation rule), evaluated on Aitken (3, 4, 5) with `E` as above.
- **Plants on the branch code:** M7 to M10 as in amendment 1, read under this `E`; **M11**, a two-mode synthetic
  sequence from the review's `aitken2.py` (fast `q1 = 1/8` plus slow `q2 = 0.8`, slow tail `4e-5` at level 4),
  must fail G-MODE and read NOT-PINNED.
- Level 6 runs after census stage 2 (peak about 15.7 GB). The main test's branch is not read before it.

Everything else in the stake and amendment 1 stands.
