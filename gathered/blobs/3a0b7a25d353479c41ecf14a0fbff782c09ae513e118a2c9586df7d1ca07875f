# SPLIT-SPECTRUM-2 stake: the partner scale on the finite boundary, two lines side by side: H (the Higgs bilinear held with the soft terms, the scale from electroweak breaking) and E (the bilinear and `mu` from breaking, the scale from `alpha_em` with the matching constant)

**FROZEN 2026-12-15, committed alone.** Draft 1 (`b4e94ec4`) was reviewed (`split_spectrum2_prefreeze/REVIEW.md`) and answered
in draft 2 (`9bcd158f`, `3d7fac6c`); the lead session's instruction of 2026-12-15 restructured it into two lines, draft 3
(`ac35c9b2`), reviewed fresh (`split_spectrum2_prefreeze/REVIEW2.md`, FIX-THEN-FREEZE, no blocker), every item answered in
one pass ("What the second review changed", at the end). Campaigns 87, 88, 136, with 73. No code for this stake exists.
**Disclosed: line E's root search was run before this stake** (`matching_carrier_runs/SCALE.txt`, `5942e780`: no root at
either candidate matching constant, at one common scale and on SPLIT-1's grid). Line E is its replay on this stake's
instrument: a reproduction, not a prediction; its forecast is the seen result. **Disclosed: line H's band is the scale
variation alone, chosen knowing its size** (`~0.067 M` per factor 2 against a target `~1.4e-3 M`, both in view below);
it is HIGGS-2's convention.

witness: `CIRISHolon.PartnerScale.finite_boundary` (`lean/CIRISHolon/PartnerScale.lean`, the soft terms at `A = -M` and the
sum rule, ruled 2026-12-14, `EndToEnd.Ruled.soft_hold`); `GaugeCarryPaid.carry_paid` (`1/alpha_U = 8 pi` at the meeting
scale, `b = 0` above); `ThirdShare.third_coupling` and `Whole.lean` (`y_U = 1/sqrt 3`); `EndToEnd.wall_symmetry` (the
`10 10` term forbidden by the unbroken `Z_4^R` and allowed with a power of an R-charge-2 breaking).

misfits: M-LOOP-BLIND, M-PLANT-OBS, M-PLANT-SECTOR, M-BARE-CHARGE, M-SOLVED-THEN-PREDICTED, M-OWED, M-REGIME, M-HOMOG,
M-IDLE-CALIBRATED-TIMEOUT. M-SOLVED-THEN-PREDICTED: line H's `M` is read from breaking alone (`alpha_em` an output); line
E's search was run before the stake and is disclosed above. M-OWED: the gauge carrier's own loop (the matching constant's
number), the size of the breaking that opens `mu`, and the ruling on `B`. M-LOOP-BLIND: "loop" names the order of a
running or a threshold; no holonomy is read. M-BARE-CHARGE: "R-charge" names the `Z_4^R` charge of a term; no electric
charge is read. M-REGIME: every number carries its regime. M-HOMOG: the only such word is the scheduler's path,
`~/.local/bin`. M-IDLE-CALIBRATED-TIMEOUT: the scheduler's `--timeout` kills a stuck job; no branch reads a time.

## Written with these numbers in view (counting zero)

- SPLIT-SPECTRUM-1 (`split_spectrum1_runs/READ.txt` lines 112 to 119): at `M = 690.4957290111222` GeV (fixed by `alpha_em`
  at `Delta = 0`), tan beta `49.057`, `Q = 1293.98`, `mu = 955.70`, `m_A = 212.99`, `B(Q) = 0.967` GeV (breaking's value,
  `1.4e-3 M`); `M_t = 161.1334` at every `M`; `alpha_s +3.29 %`; C-FAIL. HIGGS-2 there: `109.99 +- 2.13` GeV.
- MATCHING-CARRIER (`MATCHING_CARRIER_RESULTS.md`): the gauge carrier's own loop undefined on the walk; `Delta = -4/pi` or
  `-56/(3 pi)`; with either, no root of `1/alpha_em(M_Z) = 127.951` on `[300, 5000]` GeV at one common scale or on SPLIT-1's
  grid (69 Ok, 28 Err; 60 Ok, 37 Err).
- The reviews' off-point checks: the one-loop run moves `B` by `+1.08 M`, `+0.97 M` from `B_0 = -M`; `dB/d ln q ~ -0.097 M` per
  e-fold at the low end, so `r` moves by at least `~0.31` across the grid, monotonically, and a factor 2 in `Q` moves `B` by
  `~0.067 M`; `1/alpha_em(M_Z)` moves `~0.9` per factor 2 in `M`.

**Forecast (counts zero):** H-ROOT fires ROOT-IN, its root near SPLIT-1's `690` GeV, its interval about a factor 2 wide; at
the root E-MET, W-MET, S-MISS (near `+3.3 %`), T-MISS (`161.1` against `172.57`, `-6.6 %`), H-BELOW, C-FAIL. E-ROOT (a) and
E-ROOT (b) fire NO-ROOT (the replay of `SCALE.txt`); their outputs NOT-READ.

## 0. The spine and the record, read first; what the record says of `mu` and `B`

- The ruling of 2026-12-14 ("Dont hold, rule and proceed, split spectrum is owed", `PARTNER_SCALE_NOTE.md` line 152;
  `link_partner_scale`) holds, above `M*`, the trilinears at `A = -M`, the scalar masses on the sum rule and the gaugino
  mass. **Its words do not cover the Higgs bilinear `B` or `mu`.**
- **`mu`:** `EndToEnd.wall_symmetry` proves that the `10 10` term is forbidden by the unbroken `Z_4^R` (`not allowed q 0 0
  2`) and allowed with some power of an R-charge-2 breaking (`allowedWith q 2 0 2`, an existence over the power). So `mu`
  exists only with the breaking; the theorem does not give its size, which is campaign 87's.
- **`b = B mu`:** the record's charges put the `10` at R-charge `0` (`r10 = 0`), so the scalar bilinear `H_u H_d` carries
  R-charge `0` and the unbroken `Z_4^R` allows it, as it allows `m_H^2`; `wall_symmetry`'s lifted soft terms (the gaugino mass
  and the trilinears, R-charge `2`) do not include it. Its size is campaign 87's.
- Line H takes `B = -M` at `M_h` (the finite boundary's value: Kazakov, Kalmykov, Kondrashuk and Gladyshev, hep-ph/9511419,
  abstract, "`A_t = A_b = A_tau = -m_1/2`, `B = -m_1/2`", and section 3, "if `A_i = -M_5`, neither `A_i` nor `B_i` are running";
  `PRIOR_ART.md` C80 credits the source for `A = -M`, `m^2 = M^2/3`) and `|mu|` from breaking. Line E takes `B` and `mu` both
  from breaking, as SPLIT-SPECTRUM-1 did.

## 1. The ruling asked (one sentence, to the research lead)

Does holonomics hold the Higgs bilinear at `B = -M` on `[M*, cell]`, as it holds the trilinears? Line H reads under
`B = -M`; no row moves without the ruling.

## 2. The common boundary and conventions

At `M_h = 1.353e16` GeV (the meeting scale): `y_t = y_b = y_tau = 1/sqrt 3`; `M_1/2 = M`, `A_0 = -M`, `m_16^2 = M^2/3`,
`m_Hu^2 = m_Hd^2 = M^2/3` (SPLIT-1's staked split); `mu > 0` (staked; `mu < 0` beside); tan beta from the tau jointly with
`M`, by SPLIT-1's `evaluate` unchanged (its `spectrum_from` stops at `1e-3` in `ln q`; the tan beta loop at `1e-9`; the
`1e-3` jump in `q` moves `tau ∝ 1/tan beta` by about `1e-3 tau`, far below the band). **Conventions** (Martin,
hep-ph/9709356, the record's definitions; the engine follows them): `-L ⊃ (1/2) M_a lambda lambda + (a_t u~ Q~ H_u + ...)
+ b H_u H_d + c.c.`, `a_t = A_t y_t`, `b = B mu`; the engine's trilinear equation is Martin's (6.5.29) divided by `y_t`; the
stop off-diagonal `m_t (A_t - mu cot beta)`; breaking (8.1.8), (8.1.9), `b > 0`, the sign of `B` the sign of `mu`; from
(6.5.25), (6.5.32): `16 pi^2 dB/dt = 6 y_t^2 A_t + 6 y_b^2 A_b + 2 y_tau^2 A_tau + 6 g_2^2 M_2 + (6/5) g_1^2 M_1`.

## 3. Line H: `B = -M`, the scale from breaking

- `1/alpha_U = 8 pi` (the record's `Delta = 0`; the candidates beside), `B_0 = -M`. Regime: the light doublets' `B` equal to
  the multiplet's `-M` at `M_h`, no threshold; beside, `B_0 = -M (1 +- 0.0253)` (`alpha_U C_A / (4 pi)`, SO(10)).
- **`Q_B`**: from the state `evaluate` returns, `Q_B = sqrt(m_t1(Q_B) m_t2(Q_B))` iterated with `spectrum::run_state` and a
  new `pub fn spectrum_at(state, q, tan beta, sign)` (the engine's private `build` made reachable; nothing else changes),
  until an extra pass moves `Q_B` by less than `1e-12` relative, at most 60 passes; tan beta and the species offsets held at
  `evaluate`'s values.
- `B` from `M_h` to `Q_B` along the engine's state: nodes `t_k = ln M_h + k (ln Q_B - ln M_h)/n`, `n = ceil(|ln Q_B - ln
  M_h| / 0.02)`, the state at nodes and half nodes by `run_state` from `M_h`, classical RK4 for `B`.
- At `Q_B`: `r(M) = B_run / M`; `tau(M) = b_EW / (mu M)`, `b_EW = (m_Hu^2 + m_Hd^2 + 2 mu^2) sin 2 beta / 2`, `mu` by the
  engine's `mu_squared`; `d(M) = r - tau`. `d = 0` is a solution of breaking (8.1.8), (8.1.9) at the tau's tan beta with
  `b = B_run mu`.
- **The band** `delta_r(M) = max over Q' in {Q_B/2, 2 Q_B} of |d(Q') - d(Q_B)|`: tan beta and the offsets held, the state run
  to `Q'` by `run_state`, `mu` by `mu_squared` and `B_run` re-evaluated there; the scale variation alone (HIGGS-2's rule's
  first term; the two-loop soft terms, the one-loop tadpoles and `Delta_b` are not added). A point whose band refuses
  (`mu^2 <= 0` at `Q'`, or any Err) counts as Err for the WITHIN/FAR test only.
- **The root interval**: `I = {grid M : |d(M)| <= delta_r(M)}`, printed with its ends.
- The grid: SPLIT-1's 97 points log-spaced on `[200, 5000]` GeV, each Ok or Err (as SPLIT-1, or a failed `Q_B` iteration). A
  sign change of `d` counts only between grid neighbours both Ok; 60 halvings in `M` (bracket `1e-12 M`: 60 geometric
  halvings of a `3.4 %` cell reach the floating-point spacing); a midpoint that is Err fires ROOT-UNRESOLVED for that cell.
  Interior Err gaps across which `d` changes sign are printed.

## 4. Line E: `B` and `mu` from breaking, the scale from `alpha_em` with the matching constant (a replay)

`1/alpha_U = 8 pi + Delta`, `Delta_a = -4/pi` and `Delta_b = -56/(3 pi)` (MATCHING-CARRIER defines exactly these two). The
rule is the code that made `SCALE.txt`, verbatim (`examples/matching_scale.rs`, `5942e780`, SPLIT-1's `roots()`): the 97-point
grid; the residual `1/alpha_em(M_Z) - 127.951` at each Ok point; a root in every window of two consecutive Ok points (across
Err gaps) whose residuals differ in sign, bisected 60 times in the geometric mean, the bisection stopping at an Err midpoint
and taking its bracket's geometric mean. `Delta = 0` beside (SPLIT-1's root).

## 5. The outputs, at every root

`1/alpha_em(M_Z)`, `sin^2 theta_W(M_Z)`, `alpha_s(M_Z)` and the run's top `M_t` (SCAN-8PI-1's `flow_off`, `top_mass_off`
with the species thresholds at the spectrum's masses); the light Higgs `m_h` by HIGGS-2's instrument (`examples/higgs2.rs`'s
`assess`, copied, with its `sigma` and range); E8. Under line H's ROOT-IN or ROOT-MANY every output is also printed at both
ends of `I`, deciding nothing. Kernel tier: none (the masses engine; `HIGGS1_STAKE.md` section 5).

## 6. Gates (green before any line is read; each with its plant)

| gate | reads | plant, nonzero in the gate's observable |
|---|---|---|
| G-SPLIT1 | SPLIT-1's root recomputed by its unchanged `evaluate` (`M = 690.4957290111222`, `mu > 0`): `M`, tan beta, `Q`, `M_t`, `alpha_s`, `m_A` equal as strings to `split_spectrum1_runs/READ.txt` lines 113, 115 | P-SPLIT1: `M = 690.0` |
| G-EREPLAY | line E's rule at `Delta = 0` returns SPLIT-1's root string `690.4957290111222`; at `Delta_a`, `Delta_b` it prints `1/alpha_U` `23.8595016840`, `19.1909566866`, the Ok/Err counts `69/28`, `60/37` and roots `[]`, `[]`, each equal as strings to `SCALE.txt` | P-EREPLAY: `8 pi - Delta` |
| G-ROOT | on line E's `Delta = 0` root, before any line is read: the bracket's residuals have opposite signs and its width is at most `1e-12 M` | P-ROOT: the bracket read at `1.01 M` |
| G-BEW | at G-SPLIT1's point and `q`, `b_EW / mu` prints `0.967` (READ.txt line 115), a regression of `b_EW/mu = m_A^2 sin 2beta / (2 mu)` | P-BEW: `sin beta` for `sin 2 beta` |
| G-BTWIN | Yukawas off, one-loop gauge, `M = 1000`, `M_h` to `Q = 1000`: `B(Q) - B_0` against `sum_a c_a M (g_a^2(Q)/g_U^2 - 1) / (2 b_a)`, `c = (6/5, 6)`, `b = (33/5, 1)`, within `1e-6` relative | P-BTWIN: `c_2 = 3` |
| G-BMU | Yukawas on, at G-SPLIT1's boundary: `mu` by (6.5.25) and `b` by (6.5.32) coded literally from `mu_0 = 1000` GeV, `b_0 = -M mu_0` at `M_h` to `Q_B` on the same nodes; `b / mu` against `B_run` within `1e-6 M` (`1e-3` of the target `1.4e-3 M`) | P-BMU: `6 y_t^2 A_t` as `3 y_t^2 A_t` in `B`'s equation |
| G-SIGN | at G-SPLIT1's point the stop matrix's off-diagonal from `spectrum_at` equals `m_t (A_t - mu / tan beta)`, to `1e-12` relative | P-SIGN: `+mu / tan beta` |
| G-QB | at G-SPLIT1's point and `M = 400, 1000, 2500`: the `Q_B` iteration closes, an extra pass moving `Q_B` by less than `1e-12` relative | P-QB: the iteration stopped at the engine's `1e-3`, its extra pass read |
| G-BSTEP | at G-SPLIT1's point `B_run(Q_B)` with node step `0.02` and `0.01` differ by at most `1e-6 M` (`1e-3` of the target) | P-BSTEP: one node for the whole run |
| G-H2 | HIGGS-2's G-EQ9 and G-BENCH strings (`109.8255`, `124.3610`; `123.588378`) on this build | P-H2: HIGGS-2's P-BENCH |
| G-CUT | E8 passes `3440` of `3851` | P-CUT: the gluino edge at `2000` |

## 7. Lines (exactly one branch per line, in the order written)

| line | read | branches |
|---|---|---|
| H-ROOT | `d`, `delta_r` on the grid | ROOT-UNRESOLVED (a bisection meets Err, or a root's bracket fails G-ROOT's bar); ROOT-IN (exactly one sign change; the root and `I` printed); ROOT-MANY (more than one; the outputs read at each); NO-ROOT-WITHIN (no sign change, `|d| <= delta_r` at one or more Ok points, each printed); NO-ROOT-FAR (no sign change, `|d| > delta_r` at every Ok point; all Err falls here) |
| E-ROOT (a), E-ROOT (b) | line E's rule at `Delta_a`, `Delta_b` | DIFFERS (counts or roots differ from `SCALE.txt`); ROOT-IN; ROOT-MANY; NO-ROOT |
| at each root: E | `1/alpha_em(M_Z)` against `127.951 +- 0.009` | NOT-READ at line E's roots (line E solves it) or without a root; E-MET (HALF-1's `in_bar`, the record's 1 % rule, `SCAN_EIGHT_PI1_STAKE.md` line 44); E-MISS |
| W | `sin^2 theta_W(M_Z)` against `0.23122 +- 0.00004` | NOT-READ without a root; W-MET (`in_bar`); W-MISS |
| S | `alpha_s(M_Z)` against `0.1179 +- 0.0009` | NOT-READ; S-MET (`in_bar`); S-MISS |
| T | the run's top `M_t` against `172.57 +- 0.29` (PDG 2024); set by `y_U` and tan beta, moving with `M` only through the thresholds | NOT-READ; T-MET (`in_bar`, the record's 1 % rule); T-MISS |
| H | `m_h` by HIGGS-2, `d_h = m_h - 125.25` against `sigma + 0.17` | NOT-READ; H-OUT; H-TACH; H-MET; H-BELOW; H-ABOVE |
| C | E8 | NOT-READ; C-PASS; C-FAIL (parts named) |

Printed beside, deciding nothing: `r`, `tau`, `d`, `delta_r` at every Ok grid point of line H, and `d` at `Q_B/2`, `2 Q_B`; line
H at `mu < 0`, at `s = 1/2`, with `B_0 = -M (1 +- 0.0253)` and with `Delta_a`, `Delta_b`; the outputs at both ends of `I`;
under NO-ROOT-WITHIN the outputs at the grid point of least `|d| / delta_r`, labelled as no root; line E's residual at every
Ok grid point; line E at `Delta = 0`.

## 8. What each outcome states

- **H-ROOT ROOT-IN** (`1` sign change): with `B = -M` held, breaking at the measured `v` has a solution at the tau's tan beta at
  one scale; the band fixes it to the interval `I`; the couplings, the top, the Higgs and E8 are read at the root and printed
  at `I`'s ends. **NO-ROOT-WITHIN**: breaking is met within the run's own missing orders but not at this order; the order
  that decides it (two-loop soft terms, the one-loop potential) is the run owed (88, 136). **NO-ROOT-FAR**: breaking is not
  met at any `M` with `B = -M`; `B`'s size is then owed with `mu`'s (87). **ROOT-UNRESOLVED**: the instrument does not
  resolve the root; no output is read.
- **E-ROOT NO-ROOT** (`0` sign changes, the replay): with the matching constant either form gives, `alpha_em` sets no partner
  scale on the grid; the gauge carrier's own loop on the walk decides `Delta` (136, 130).
- No branch moves a row of the fair table; a proposal goes to the research lead.

## 9. Records

`conformance/unify/split_spectrum2_runs/`: `GATES.txt`, the planted reads, `READ_raw.txt` (twice, bytes compared),
`READ.txt`; results `SPLIT2_SPECTRUM_RESULTS.md`. Builds and runs:
`~/.local/bin/grace-sched run --owner holon --kind "split2 <what>" --peak 4 --priority low --wait 86400 --timeout 7200 -- nice -n 19 <cmd>`,
target `/home/emoore/CIRISHolon/.claude/target-higgs`.

## 10. Prior art

`PRIOR_ART.md` C80 (the finite boundary's soft terms; `B = -M` from the same source's abstract). Radiative breaking with `B`
fixed at the unification scale, and its tension at large tan beta: searched with generic terms before the results are
written, with `PRIOR_ART.md` read line by line.

## What the second review changed

1 (M): the root interval `I`, outputs at its ends, the forecast restated (ROOT-IN with the outputs named). 2 (M): what the
band holds and re-evaluates; its Err rule; the band stated as the scale variation alone. 3 (M): line E's rule written as the
code's, verbatim; G-EREPLAY with P-EREPLAY; DIFFERS; "a reproduction, not a prediction". 4 (M): G-ROOT before the reads on
line E's `Delta = 0` root; ROOT-UNRESOLVED. 5 (M): section 0 cites what `wall_symmetry` proves; `b`'s R-charge `0` stated;
sections 0 and 8 reworded; `mu`'s and `b`'s sizes owed (87). 6 (S): G-QB is the closure of an extra pass; the continuity
clause dropped. 7 (S): tan beta's path and its bound stated; G-SPLIT1 on SPLIT-1's unchanged path. 8 (S): row E's NOT-READ at
line E's roots. 9 (S): G-BMU's, G-BSTEP's and G-ROOT's bars tied to the target and the halvings. 10 (S): T-MISS and S near
`+3.3 %` in the forecast; T's note moved. 11 (S): `m_h`. 12 (N): the band's known size disclosed. 13 (N): "a solution"; all
Err falls to NO-ROOT-FAR; Err gaps printed. 14 (N): the source's line for `B = -M` cited.
