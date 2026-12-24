# SCAN-8PI-1 stake: `1 / alpha_U = 8 pi` at the meeting scale over SPECTRUM-1's survivors at their own masses

**FROZEN 2026-12-14, committed alone.** Reviewed once by a fresh agent (`scan_8pi1_prefreeze/REVIEW.md`, verdict
FIX-THEN-FREEZE); every item is answered in one pass ("What the review changed", at the end). The draft as reviewed is
`6848f4b1`. No code for this stake existed when it was reviewed.

witness: `CIRISHolon.ForceWholeCarry.no_run_on` (`lean/CIRISHolon/ForceWholeCarry.lean`), discharged by `GaugeCarryPaid.carry_paid` (branch `unify/gauge-carry-paid`):
the unified coupling is `1/2`, `1 / alpha_U = 8 pi`, at every scale from the cell down to the meeting scale, where the
group breaks. The object read is the record's spectra (SPECTRUM-1's 3,851 survivors) with that coupling held at the
meeting scale. Campaigns 66, 88, 136; `STEELMAN.md`: "One run is owed on what it already has: the superpartners it
shares with the smooth GUT against the colliders"; HALF-1's owed "a partner spectrum in place of one common scale".

misfits: M-LOOP-BLIND, M-PLANT-OBS, M-PLANT-SECTOR, M-BARE-CHARGE. M-BARE-CHARGE: the word appears only inside "discharged"; no charge is read. M-LOOP-BLIND: "loop" names the order of the running; no holonomy
is read. M-PLANT-OBS and M-PLANT-SECTOR: each plant is nonzero in the sector its gate reads and moves that gate's own
observable (listed with each gate).

## Written with these numbers in view (counting zero)

HALF-1 (`half1_runs/READ.txt`): at one common scale `m_S = 796.62` GeV, tan beta `50`, `8 pi` at `1.353e16` GeV, the
three couplings are `127.951`, `0.231962`, `0.117392`; all three hold under the `1 %` rule on its grid from `833` to
`1017` GeV and fail above. SPECTRUM-1 (`SPECTRUM1_RESULTS.md`): `T_SUSY` `522` to `1722` GeV (median `721`), gluino
median `6926`, wino median `2626`, `|mu|` median `4402` GeV, lightest stop `>= 2259` GeV; `3440` of `3851` pass the
coloured cut. `PARTNER_SCALE_NOTE.md` section 5: a gluino at `M_3(Q)` `2.3` times the electroweak partners' scale puts
`alpha_s` `4 %` high (this stake's offsets take the gluino at `sp.gluino`, TRIPLET-1's convention).

## Carrier and instrument

- The survivors: `holon_unify::triplet::survivors()` (SPECTRUM-1's `Grid::stake()` at tan beta `48.9`, the scan
  recomputed deterministically), each with its `Spectrum`, as they stand. They were built on the engine's own
  unification boundary (`1 / alpha_U = 25.2511` at `1.353e16`, against `8 pi = 25.1327`), which moves their gaugino
  masses by about `0.5 %`; they are read as recorded.
- The running: HALF-1's call, `solve_yu` then the top-down flow from `M_h = 1.353e16` GeV with `1 / alpha_U = 8 pi`
  (bits `0x403921FB54442D18`), two orders, MSSM down to `m_S`, DR-bar to MS-bar and tree-level matching there,
  Standard Model below. Three changes from HALF-1's read, each named: (i) the record's species thresholds
  (`TRIPLET1_STAKE.md`, line 27; `triplet::species_offsets`) subtracted from `1 / alpha_i` at `m_S` on the DR-bar
  side, right after the MSSM stage and before the `c / 12 pi` step, the inverse of `triplet::unify`'s
  `st0.inv[i] + s.offsets[i]`; (ii) `m_S = T_SUSY` of each survivor, the offsets relative to it, as `triplet::setup_for`
  does; (iii) tan beta `48.9`, the survivors' own. New functions `masses::flow_off`, `solve_yu_off` and `top_mass_off`
  carry the offsets; at zero offsets each is its original operation for operation (G-HALF pins this on the tan beta `50`
  path only). The meeting scale `1.3529e16` of `GAUGE_CARRY_PAID.md` is `0.007 %` from HALF-1's `1.353e16`; the read
  uses HALF-1's and prints the count N at `1.3529e16` beside.
- No coupling is measured: `1 / alpha_em(M_Z) = (5/3)/alpha_1 + 1/alpha_2`, `sin^2 theta_W = (1/alpha_2)/(1/alpha_em)`
  and `alpha_s(M_Z)` are all three outputs.
- The bar: HALF-1's `in_bar` (MASSES-1's `1 %` rule): a value `v` holds when `[0.99 v, 1.01 v]` meets `[c - s, c + s]`,
  with `(c, s)` = `(127.951, 0.009)`, `(0.23122, 0.00004)`, `(0.1179, 0.0009)`.
- The coloured cut: SPECTRUM-1's `lhc_ok` (E8): gluino `>= 2300`, every first and second family squark `>= 1850`,
  lightest stop `>= 1250` GeV (ATLAS arXiv:2010.14293, arXiv:2004.14060; CMS arXiv:1908.04722).
- Kernel tier: none; a running over a recorded scan, no walk. The Rust in `holon-unify` is the instrument.

## Gates (green before any line is read; each with its plant)

| gate | reads | plant, nonzero in the gate's own observable |
|---|---|---|
| G-HALF | zero offsets, `m_S = 796.62127327235203`, tan beta `50`: `1/alpha_em = 1.2795100000000008e2`, `sin^2 = 2.3196154277428394e-1`, `alpha_s = 1.1739215696134919e-1`, `y_U = 5.9969999023586040e-1`, each string equal at 17 figures (`READ.txt`); and `top_mass_off` equal to the engine's `top_mass` at that point, bit for bit | P-HALF: an offset `1e-3` on `1/alpha_3` (the `alpha_s` string differs) |
| G-SIGN | at G-HALF's point with `y` held at `5.9969999023586040e-1` (no re-solve), offsets `offsets_with(m_S, |_, _| e m_S)` `= (5/2, 25/6, 4) / 2 pi`: `r_i = [s_i^off(M_Z) - s_i^0(M_Z)] / (-delta_i)` each in `[0.98, 1.02]` (one loop gives `1`; the largest second-order term about `+0.009`; the edge twice that) | P-SIGN: the offsets added (`r = -1`); P-INDEX: the offsets rotated one index |
| G-TAU | every call of `solve_yu_off`: `y` inside `(0.05, 1.5)` and the tau's residual bracketed at `y` plus or minus one ulp | P-TAU: the bracket set to `(0.05, 0.1)` |
| G-SURV | `survivors()` holds `3851`; `lhc_ok` passes `3440` (`SPECTRUM1_RESULTS.md`, S3 and S6) | P-SURV: the list truncated by one (`3850`); P-CUT: the first survivor that passes, with its gluino set to `2000` GeV (`3439`) |
| G-OFF | the species weights sum to `(5/2, 25/6, 4)` to `1e-15`; every species at `m_S` gives offsets `0` | P-OFF: the gluino's weight `(0, 0, 1)`; P-OFF-REF: the logarithm taken against `M_Z` in place of `m_S` (offsets nonzero) |
| G-ERR | every survivor returns three finite couplings with no `Err` | P-ERR: survivor 0's `m_S` set to `-1` (an `Err`, the gate red) |

## Lines (exactly one branch per line)

| line | read | branches |
|---|---|---|
| N | the count of survivors whose three couplings all hold | N-NONE `0`; N-SOME `1` to `3851` (the count printed) |
| C | of N's survivors, the count that passes the coloured cut | C-NOT-READ if N-NONE; C-NONE `0`; C-SOME `>= 1` |

**The Higgs is printed, not staked.** Eq. (9) of hep-ph/9504316 is stated by its sources for stop scales up to about
`1.5` TeV and `x <= sqrt 6`; SPECTRUM-1's lightest stop is `2259` GeV, so every survivor lies outside it and a line on
it would be fixed before the run. The record holds no Higgs instrument valid with stops of several TeV. Printed beside,
labelled outside the formula's range: Eq. (9) as HIGGS-1 implements it at `ms = Q = sqrt(m_t1 m_t2)`,
`x = |A_t(Q) - mu cot beta| / sqrt(Q^2 + m_t^2)`, tan beta `48.9`, `M_t` from `top_mass_off` and the run's own
`alpha_s(M_Z)`, for every survivor of line C (of line N if C is empty; of all survivors if N is empty), with the count
inside `[122.25, 128.25]` GeV; beside it, finite SU(5), `121` to `126` GeV with coloured partners above `1.5` TeV
(Heinemeyer, Mondragon and Zoupanos, arXiv:1201.5171). A Higgs instrument valid at multi-TeV stops is a run owed
(campaign 88).

Printed, deciding nothing: for all 3,851 the count holding each coupling alone, the ranges of the three couplings; N
at `1.3529e16`; HALF-1's common point re-read at tan beta `48.9` with zero offsets.

## Forecast (arithmetic, counts zero)

N-NONE: SPECTRUM-1's gluino sits at about `2.6` times its wino, past section 5's ratio, so `alpha_s` lands above its
bar at every survivor. Then C-NOT-READ.

## Records

`conformance/unify/scan_8pi1_runs/`: `GATES.txt`, the planted reads, `READ_raw.txt` (made twice in order, bytes
compared), `READ.txt`; results `SCAN_EIGHT_PI1_RESULTS.md`.

## What the review changed

1 (BLOCKER): G-SIGN with P-SIGN and P-INDEX, as the review wrote it. 2: `solve_yu_off`, `top_mass_off`, pinned by
G-HALF. 3: G-TAU with P-TAU. 4: the three changes listed. 5: where the offsets enter, stated. 6: line H removed; the
Higgs printed, labelled, with the owed instrument named. 7: P-CUT on the first passing survivor; P-SURV. 8: P-OFF-REF.
9: P-ERR in the gate's terms. 10: N at `1.3529e16` printed. 11: the survivors' boundary stated. 12: the gluino
convention named. 13: the per-coupling counts printed.
