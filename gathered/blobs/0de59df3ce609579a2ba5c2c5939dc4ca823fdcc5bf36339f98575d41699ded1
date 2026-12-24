# SPLIT-SPECTRUM-1 stake: HALF-1's three lines with the partners at the finite boundary's own masses

**FROZEN 2026-12-14, committed alone.** Reviewed once by a fresh agent (`split_spectrum1_prefreeze/REVIEW.md`, verdict
FIX-THEN-FREEZE, model opus); every item is answered in one pass ("What the review changed", at the end). The draft as
reviewed is `split_spectrum1_prefreeze/STAKE_DRAFT_as_reviewed.md` (`a2c21831`). No code for this stake existed when it
was reviewed.

witness: `CIRISHolon.PartnerScale.finite_boundary` (`lean/CIRISHolon/PartnerScale.lean`): above the meeting scale the
soft terms hold at `A = -M` and `m_1^2 + m_2^2 + m_3^2 = M^2`, read onto the soft terms by the research lead's ruling
of 2026-12-14 ("Dont hold, rule and proceed, split spectrum is owed"); spine `ForceWholeCarry.no_run_on`, discharged by
`GaugeCarryPaid.carry_paid` (`1 / alpha_U = 8 pi` at the meeting scale, `b = 0` above it); `Whole.lean` (the family's
coupling squared a third, `y_U = 1/sqrt 3`). Campaigns 88, 136, with 73.

misfits: M-LOOP-BLIND, M-PLANT-OBS, M-PLANT-SECTOR, M-BARE-CHARGE. M-BARE-CHARGE: the word appears only inside "discharged"; no charge is read. M-LOOP-BLIND: "loop" names the order of the running and of the
soft equations; no holonomy is read. M-PLANT-OBS and M-PLANT-SECTOR: each plant is nonzero in the sector its gate reads
and moves that gate's observable (listed with each gate).

## Written with these numbers in view (all arithmetic or other reads, counting zero)

`partner_scale/SPLIT.txt` (`partner_split.mjs`): one loop, at `s = 1/3`: `alpha_em` fixes `M = 652.07` GeV; gluino
`1517.75`, stops `1151.63`, `1338.01`, bino `289.19`, stau `330.27`, `m_A = 205.58` GeV; `X_t / M_SUSY = 1.0409`;
`sin^2 theta_W +0.31 %`, `alpha_s +4.08 %`; Eq. (9) `116.78` GeV. SCAN-8PI-1 (`SCAN_EIGHT_PI1_RESULTS.md`): over
SPECTRUM-1's survivors at `8 pi`, `alpha_s` `0.122` to `0.147`, N-NONE.

## The boundary (the object)

At `M_h = 1.353e16` GeV (HALF-1's and SCAN-8PI-1's meeting scale; `1.3529e16` printed beside): `1 / alpha_U = 8 pi`
(bits `0x403921FB54442D18`); `y_t = y_b = y_tau = y_U = 1/sqrt 3` (`Whole.lean`, THIRD-JOIN-1); soft terms on the
`16 16 10` vertex: `M_1/2 = M`, `A_0 = -M` on all three vertices, `m_16^2 = s M^2` for every sixteen, `m_Hu^2 = m_Hd^2
= (1 - 2 s) M^2`. In `spectrum::Soft`: `m_half = M`, `m0 = sqrt(s) M`, `a0 = -M`, `mhu2 = mhd2 = (1 - 2 s) M^2`. The
sum rule leaves `s` underived (`split_free`); the staked split is `s = 1/3`, each leg a third, the convergent boundary
of Kazakov, Kalmykov, Kondrashuk and Gladyshev (hep-ph/9511419); `s = 1/2` is printed with its branches beside.
Finiteness also gives `B = -M` (the same source); `PartnerScale.lean` does not carry `B`, it is not used, and the `B(Q)`
that symmetry breaking implies is printed. Sign of `mu` positive (staked); `mu < 0` printed beside.

**tan beta (the review's item 3, ruled here as choice A):** `y_U = 1/sqrt 3` is held, and tan beta is solved from the
tau on the split spectrum, jointly with `M`: HIGGS-1's own rule redone on this spectrum. Choice B (tan beta
`49.290225931` held, `y_U` from the tau) is printed beside, deciding nothing.

## Instrument

- The spectrum: `spectrum::spectrum_from(Boundary::unified(M_h, 8 pi, 1/sqrt 3, tan beta), soft, Opts::standard(),
  +1, 1000)`, `q_start = 1000` GeV on every call (one-loop soft equations on the engine's two-loop gauge and Yukawa
  running; `Q = sqrt(m_t1 m_t2)` by the engine's fixed point; tree-level symmetry breaking; physical masses from the
  mass matrices). The spectrum's own running keeps the gluino and squarks in the running down to `Q`, a one-loop
  decoupling it omits above `Q` (about `0.6 %` on `M_3(Q)`); it reaches only line C, and only near the cut's edge.
- The couplings at `M_Z`: SCAN-8PI-1's instrument (`masses::flow_off`, `top_mass_off`; `135d1e14`): from `M_h` with
  `8 pi` and `y_U`, `m_S = T_SUSY` of the spectrum, the record's species thresholds at the spectrum's own masses
  (`triplet::species_offsets`), `delta = 0` (`Point::new`; the spectrum's `Delta_b` printed beside).
- tan beta: for a given `M`, start at `49.290225931`; build the spectrum; solve tan beta on `[30, 70]` by 60 halvings so
  that the run's tau equals `lepton_mz(M_TAU_POLE)` (the residual `s[5] V_EW / sqrt 2 - lepton_mz`, as `solve_yu`);
  rebuild; repeat until tan beta moves by less than `1e-9`, at most 30 passes.
- Line M's scale: a fixed grid of 97 points log-spaced on `[200, 5000]` GeV, each Ok (a spectrum and three couplings)
  or Err (any refusal: no symmetry breaking, a negative mass squared, no tau root, the tan beta loop not closing),
  with `1/alpha_em(M_Z) - 127.951` printed at each Ok point; a root is a sign change between adjacent Ok points,
  bisected 60 times within that cell.
- Line H: Eq. (9) of hep-ph/9504316 as HIGGS-1 implements it, at `ms = Q`, with HIGGS-1's definition `x = X_t /
  M_SUSY`, `X_t = abs(A_t(Q) - mu cot beta)`, `M_SUSY = sqrt(Q^2 + m_t^2)`, `m_t` Eq. (8)'s running mass from
  `top_mass_off`'s pole `M_t`, `alpha_s(M_Z)` the run's own. Eq. (9) assumes degenerate stop soft masses;
  `ms = sqrt(m_t1 m_t2)` is the geometric-mean reading, and `(m_Q3^2 - m_U3^2) / (m_Q3^2 + m_U3^2)` is printed.
- Kernel tier: none; a running, no walk. The Rust in `holon-unify` is the instrument.

## Gates (green before any line is read; each with its plant)

| gate | reads | plant, nonzero in the gate's own observable |
|---|---|---|
| G-SCAN | SCAN-8PI-1's G-HALF and G-SIGN on this build, equal to `scan_8pi1_runs/GATES.txt` | P-SCAN: an offset `1e-3` on `1/alpha_3` |
| G-BOUND | the spectrum flow's state at `M_h` (`s = 1/2`, `M = 1000`): `A_t = A_b = A_tau = -M`, `M_a = M`, and the three vertex sums `m_Q3^2 + m_U3^2 + m_Hu^2`, `m_Q3^2 + m_D3^2 + m_Hd^2`, `m_L3^2 + m_E3^2 + m_Hd^2` equal to `M^2`, to `1e-12` relative (it reads the inputs back) | P-BOUND: `a0 = +M` |
| G-TWIN | Yukawas off, one-loop gauge (`Opts { two_loop_gauge: false, yukawa: false }`), `s = 1/2`, `M = 1000`, at `Q = 1000` GeV: the first-family scalar masses and `m_Hu^2` against the analytic one-loop solution `m^2 = m^2(M_h) + sum_a (2 C_a / b_a)(1 - alpha_a(Q)^2 / alpha_U^2) M^2` (SPECTRUM-1's P-Y0 form and bar), within `1e-6` relative | P-TWIN: the engine's `m_half = 0.5 M` |
| G-CONS | at the gate point, `spectrum.state.inv` at `Q` against `flow_off` from `M_h` to `Q` (pure MSSM when `Q > T_SUSY`, which the gate also checks), within `1e-9` relative (the same equations, RK4 at step `0.02` in both) | P-CONS: `two_loop_gauge: false` on the spectrum side |
| G-TACHYON | at the gate point every mass squared positive and `mu^2 > 0` (an Ok spectrum) | P-TACHYON: `mhd2 = -10 M^2` (an Err) |
| G-QFIX | at the gate point `sqrt(m_t1 m_t2)` within `1e-3` of the returned `Q` (the engine's own tolerance; `spectrum_from` did not stop at its cap) | P-QFIX: the check against `1.01 Q` |
| G-TAU | at the gate point and at every Ok grid point: tan beta in `(30, 70)` and the tau's residual bracketed at tan beta plus or minus one ulp | P-TAU: the bracket set to `(30, 35)` |
| G-ITER | at the gate point the tan beta loop closes (`< 1e-9`) within 30 passes | P-ITER: the cap set to 1 pass with a start of `30.5` |
| G-EQ9 | Eq. (9) at HIGGS-1's cell (`m_S = 808.31482597`, tan beta `49.290225931`, `M_t = 171.70211681`, `alpha_s = 0.11746063585`) gives `109.8255` and `124.3610` GeV at `x = 0` and `sqrt 6`, to the printed four decimals | P-EQ9: `1/6` written for `1/12` in `X` |
| G-CUT | SPECTRUM-1's `lhc_ok` passes `3440` of `3851` survivors | P-CUT: the first passing survivor's gluino set to `2000` (`3439`) |
| G-ROOT | at each root the residual `abs(1/alpha_em - 127.951) <= 1e-6` | P-ROOT: the target `128.951` with the root of `127.951` |

## Lines (exactly one branch per line)

| line | read | branches |
|---|---|---|
| M | the roots of `1/alpha_em(M_Z) = 127.951` on the grid | ROOT-IN (exactly one; `M` printed with the physical masses); ROOT-MANY (more than one; every root printed and lines W, S, H, C read at each, each root's branches printed); ROOT-NONE (no sign change among the Ok points, including all Err) |
| W | `sin^2 theta_W(M_Z)` at the root, against `0.23122 +- 0.00004` | W-MET (HALF-1's `in_bar`: `[0.99 v, 1.01 v]` meets `[c - s, c + s]`); W-MISS otherwise; W-NOT-READ under ROOT-NONE |
| S | `alpha_s(M_Z)` at the root, against `0.1179 +- 0.0009` | S-MET (`in_bar`); S-MISS otherwise; S-NOT-READ under ROOT-NONE |
| H | Eq. (9) at the root | H-OUT if `Q > 1500` GeV or `x > sqrt 6` (outside the formula's stated range); else H-MET in `[122.25, 128.25]` GeV, H-BELOW under, H-ABOVE over; H-NOT-READ under ROOT-NONE |
| C | the spectrum at the root against SPECTRUM-1's `lhc_ok` (gluino `>= 2300`, first and second family squarks `>= 1850`, lightest stop `>= 1250` GeV; ATLAS arXiv:2010.14293, arXiv:2004.14060; CMS arXiv:1908.04722) | C-PASS; C-FAIL, each failing part named; C-NOT-READ under ROOT-NONE |

Printed, deciding nothing: at each root `M`, tan beta, `Q`, `T_SUSY`, `M_t`, `1/alpha_em`, the physical spectrum
(gluino, stops, sbottoms, staus, first-family squarks and sleptons, neutralinos, charginos, `m_A`, the lightest
partner), `X_t / M_SUSY`, the stop soft splitting, `Delta_b`, `B(Q) = m_A^2 sin(2 beta) / (2 mu)`; the grid's Ok and Err
counts; the same lines at `s = 1/2`, at `mu < 0`, at `M_h = 1.3529e16`, and under choice B; beside H, finite SU(5),
`121` to `126` GeV with coloured partners above `1.5` TeV (Heinemeyer, Mondragon and Zoupanos, arXiv:1201.5171), and
arXiv:1802.04666 (above `2.7` TeV).

## Forecast (arithmetic, counts zero)

ROOT-IN near `650` GeV, W-MET, S-MISS (`alpha_s` near `0.122`), H-BELOW (near `117` GeV, `Q` near `1240` GeV within the
range), C-FAIL (gluino, first-family squarks, lightest stop).

## Records

`conformance/unify/split_spectrum1_runs/`: `GATES.txt`, the planted reads, `READ_raw.txt` (made twice in order, bytes
compared), `READ.txt`; results `SPLIT1_SPECTRUM_RESULTS.md`.

## What the review changed

1: P-BOUND is `a0 = +M`; all three vertex sums; the gate says it reads its inputs back. 2: G-CONS added; the spectrum's
omitted decoupling above `Q` stated; `delta = 0` stated, `Delta_b` printed. 3: choice A ruled (`y_U = 1/sqrt 3`, tan
beta from the tau, jointly with `M`), B printed; G-TAU on every solve; the start and a fixed `q_start` stated; G-QFIX.
4 (BLOCKER): the grid, the Err rule, ROOT-IN, ROOT-MANY, ROOT-NONE, G-ROOT. 5: G-TACHYON at a fixed point away from the
staked one with a sure plant; G-TWIN now the analytic one-loop twin with SPECTRUM-1's P-Y0 bar, away from the staked
point; G-EQ9 and G-CUT added. 6: line H's `m_t`, `x` and the stop splitting named. 7: `s`, the sign of `mu`, the meeting
scale and `B` stated, each printed beside.
