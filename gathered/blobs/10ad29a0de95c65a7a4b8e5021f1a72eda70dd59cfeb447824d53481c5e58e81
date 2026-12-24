# FILL-WRITE-1: the first frame's write of the heaviest state, walked on lane W, against FIRST-FILL-1's bar and the arithmetic's `0.998384`

Campaigns 117 and 119. **FROZEN 2026-12-14 after one adversarial review** (`fill_write1_prefreeze/REVIEW.md`: B 1, M 4, S 7, N 3; the draft as reviewed is `9e9c893c`; every finding applied here in one pass, item by item in `fill_write1_prefreeze/REVIEW_RESPONSE.md`). No instrument for this stake exists, and no walk value of it has been
computed. Records will be `conformance/omega/fill_write1_runs/`. Branch `omega/fill-write1`, off FIRST-FILL-1's instrument
(`omega/first-fill1-run`, `24dd1913`).

## Seen when this was written

- `FIRST_FILL1_STAKE.md` (frozen `be5e791f`) whole, its amendment 1, `FIRST_FILL1_RESULTS.md`, `first_fill1_runs/READ1.txt`
  (line G at the cell, lines 4 to 41); `engine/kernel/gate_w/ff1.mjs`; `frozen/baryo_walk1/src/x_fill1.rs`; `wframes.rs`.
- The derivation this run checks: `FIRST_FILL_RATE_NOTE.md` and `lean/CIRISHolon/FirstFillRate.lean` on `omega/first-fill-rate`
  (`6ba43e66`), with its arithmetic `first_fill_rate/fill_rate.mjs` and `RUN2.txt`: the write equals line G at `G = 1.012`,
  `R_fill = 0.99838` (write phase `9.51e-4`, handover `6.65e-4`). These numbers were computed by arithmetic before this stake;
  no walk of the write was made. Already computed by the same arithmetic, beside: `0.99806` (W9s), `0.99869` (W9l), `0.99970`
  (W3); the handover offset `x_ref(z_W) = 2.1786e-4`; RUN2 prints the primary as `0.998384` to `0.998385`.
- The research lead's rulings: the write rule, the first frame's record whole at frame 9 (`RipplesWrite.lean`, 2026-12-14);
  holonomics (2026-12-13), extended to a state's occupation on 2026-12-14 ("Yes holonomics covers it").
- **The forecast, stated, counting zero:** W-INSIDE; A-AGREES, with the two parts of view P within `1e-4` of the arithmetic's
  `9.51e-4` and `6.65e-4`.

## 0. The spine

- `CIRISHolon.StraightLine.step3_thirds`: a read after one frame holds a third, after the beat the whole.
- `CIRISHolon.RipplesWrite.frame_nine`: the first frame's record is whole at frame `9` at every tier.
- `CIRISHolon.FirstFillRate.write_whole_at_nine`: tier one's thirds at frames `3, 6, 9` make the whole at `beatEnd 1 = 9`.
- `CIRISHolon.StraightLine.step5_no_change_no_matter`: the stake changes no read; the write sits in the travel, the heavy
  state's number. The case the run looks at: the heavy state written by the first frame, then walked by the record's `D`.

witness: step3_thirds
witness: frame_nine
witness: write_whole_at_nine

## 0b. The instrument and the statement (M-INSTRUMENT-NOT-THE-STATEMENT)

The walk runs on the record's ladder `edges_tau(n_M, z_s, 60)`, whose first edge is at `z = sqrt(z_s^2 + 2/n_M)`: `0.250` at
`n_M = 32`, `0.125` at `128`. The write (`z` from `0.0104` to `0.0313`, H0's frames 1 to 9) lies inside the walk's first ladder
frame at every rung. It reaches the walk through the heavy state's source table `g = D x` on `ext_grid`, where every one of
H0's frames is resolved (the grid's relative step `1.09e-3`); Richardson over `n_M` resolves the ladder, not the write's frames.
The statement is in H0's frames; the rungs are the instrument.

## 1. The carrier

The record's equation (`x_fill1.rs` `fill_on` at `Rate::record()`: no added rate), at the cell's own length, on the grid
`ext_grid(z_first, 1)`, from `z_s = 0.01044463` (index 40). H0's frame of a grid point is `n(z) = (z / z_first)^2`.

- **The write.** `n_i = (z_i / z_first) * (z_i / z_first)` in `f64`, formed the same way on the builder and the host. At every
  grid point with `n_i < 9`: `x(z_i) = -(1 - w(n_i)) N_eq(z_i)`, `w(n) = floor(n / 3) / 3` (no tie offset). At the first grid point
  with `n_i >= 9` (the handover, index `i_W`), `x = 0`; from there the record's integrator, line for line, with the record's `D`
  alone. The source is the record's, `g = D x`, at every point from `i_s`. Printed: `min_i |n_i - 3k|` for `k = 1, 2, 3` and the
  indices `i_3`, `i_6`, `i_W` against `partition_point(z_first sqrt(3k))`.
- **R-PLACE, a ruling (the note's reading).** `write_whole_at_nine` proves that three thirds make the whole at frame `9`; that
  each of tier one's thirds lands at the end of its three frames (`3, 6, 9`) is the note's reading of the write rule. W9l
  (`w = n / 9`) is printed beside. Its direction of bias: the stepped write carries more deficit than the even one.
- **R-REF, a ruling: the reference.** The reference is the filled start under the record's `D` alone, A2, because the write acts
  only while it writes (the note, step 4). Its direction of bias: against A2 the write's handover at `x = 0` counts the offset
  `x_ref(z_W)` as a shortfall. The other choice, **A2_W** (filled, held at `x = 0` to `i_W`, then `D`: written whole from the
  start), drops that offset; A2_W and `R_W' = A_W / A2_W` are printed beside, with the branch `R_W'` would fire.
- **Inherited from FIRST-FILL-1:** R-BATH (every state but the heaviest thermal at `T(n)` from the first frame, `g* = 228.75`)
  and R-SRC (the source `g = D x`). The regime: the record's decays and inverse decays at zero-temperature kinematics.
- **The reference** is the filled start under the same equation: FIRST-FILL-1's `A2 = +1.2540075e-3` at the cell's `K`
  (`READ1.txt` line 4).
- **The read.** `R_W = A_W / A2`, its tolerance `tol_R` as FIRST-FILL-1 section 3 forms it (`rich_on`, rungs `32, 64, 128`).
- **The ratio's own spread, `tol_A`.** Rung by rung, `R(n_M) = A_W(n_M) / A2(n_M)`; `R_mid = 2 R(64) - R(32)`, `R_top = 2 R(128)
  - R(64)`; `tol_A = |R_top - R_mid|`. Derivation: `A_W` and `A2` share every ladder frame after the first (their sources differ
  only below `z_W = 0.031`, inside the first frame), so their Richardson errors are correlated and largely cancel in the ratio;
  `tol_R` adds them as if independent. Both are printed; line W reads `tol_R`, line A reads `tol_A`.
- **View P, the two parts, deciding nothing.** (i) W9 handed over at `x = x_ref(z_W)` (the filled run's own value) in place of
  `0`: `1 - A / A2` is the write phase alone, against the arithmetic's `9.51e-4`. (ii) The handover alone, `1 - A2_W / A2`, against
  `6.65e-4`.
- **Beside, deciding nothing:** W9s (the write starting at frame 1, whole at frame 10), W9l (`w = n / 9`), W3 (whole at frame
  3, `w = floor(n) / 3`), each with the branch it would fire; `R_W` at `a = 1` (A2 `+1.1526444e-3`, `READ1.txt` line 64) and
  `a = 3.53` (A2 `+2.7845896e-3`, line 124; at this width H0's first frame overfills the record's capacity, B-OVERFULL `4.987`,
  and every statement at it says so).

## 2. Gates (a red gate means no staked read is taken)

`u = 2^-53`. Every gate prints every red row.

| gate | reads | green when |
|---|---|---|
| XW2 (0) | the DIGESTS rows, the new `x_write1.rs` spans included | each span equals `git show` of its commit in every byte |
| G-REDUCE | the write builder with the handover at `i_s` (whole at the start) | its `g`, `w`, `wc` tables equal `fill_on` filled at `Rate::record()` in every bit. EXACT. It exercises the post-handover integrator; the write's profile is G-WRITE's |
| G-A2 | the filled reference at the cell's `K` | `+1.2540075e-3` within half a unit of the last printed figure, order in `[0.98, 1.05]` |
| G-WRITE | the builder's `x` table against the host's port (`bks`, `N_eq`, `n`, `w`, `i_W` operation for operation), W9 at the cell | `i_W` equal; inside the write `|x_host - x_builder| <= (2 N_c + 10) u N_eq(z_i)`; past the handover FIRST-FILL-1's G-X bound `i (2 N_c + 10) u (max |x| + max fm/dm)`. Derivation: the two differ only in the libraries' `exp`, `ln`, `sqrt`, each within one unit; inside the write nothing accumulates |
| G-RICH | the deciding cells (W9, A2) | order in `[0.98, 1.05]` and `e <= 0.01` (`G6_ORDER`, `G6_RICH`); a deciding cell with `tol_R > 0.02` is NOT READ |
| G-K | lane W's certified kernel `488faa8a` on every table | the kernel's records equal the referee's (kernel mode) in every bit |
| G-REC | record strings at their files and lines | `+1.2540075e-3` (`first_fill1_runs/READ1.txt` line 4); `0.998384` (`git show 6ba43e66:conformance/omega/first_fill_rate/RUN2.txt`, the W9 line); `9.509e-4`, `6.653e-4` (the same file) |

Each plant is nonzero in the sector the plant acts on (the heavy state's table, the start, the rungs, the kernel's records,
the span bytes, the strings), and its gate fails if the plant passes.

| plant | fault | gate | failing number (arith) |
|---|---|---|---|
| XW-P | one byte of a scratch copy of `x_write1.rs` | XW2 (0) | the span's sha256 differs |
| P-REDUCE | the handover written `x = +N_eq(z_s)` | G-REDUCE | `g` differs from index `i_s`, by `D N_eq ~ 1.6e-4` |
| P-A2-FILL | the reference started at `x0 = +N_eq(z_s)` | G-A2 | `+5.46e-3` against `+1.2540075e-3` (FIRST-FILL-1's plant) |
| P-W-STEP | the thirds at frames `2, 4, 6`, on the builder's side | G-WRITE | on `2 <= n < 3`, `x` differs by `N_eq / 3 ~ 0.33` against a bound below `1e-13` |
| P-RICH | rungs built at `32, 64, 256`, labelled `32, 64, 128` | G-RICH, and `tol_A` | order `1.5011` (FIRST-HEAT-3 G-A's plant); `tol_A` printed under the plant against its value |
| P-K | the kernel's last record word replaced by its next `f64` | G-K | one word differs |
| P-REC | `0.998394` in place of `0.998384` | G-REC | the strings differ |

## 3. Line W: does the walk's write fill the heaviest state as FIRST-FILL-1 asks?

At the cell, W9. "Inside" is FIRST-FILL-1's bar, `|R_W - 1| + tol_R <= 0.01` (the record's `G6_RICH`), an edge fixed before
that read. Tested in order; the first that holds fires.

| branch | condition | states |
|---|---|---|
| W-NOT-READ | a gate red, or G-RICH fails | no read |
| W-INSIDE | `|R_W - 1| + tol_R <= 0.01` | the first frame's write fills the heaviest state as FIRST-FILL-1 asks: run |
| W-OVER | `R_W > 1` | the write leaves more excess than the filled start, outside the bar |
| W-SHORT | `R_W > 0` | the excess keeps its sign and falls short by more than the bar |
| W-FLIPS | otherwise | the write leaves the wrong sign |

## 4. Line A: the walk against the arithmetic's `0.998384`

`b_A = 7.03e-5`, derived from the arithmetic's own record, term by term:

| term | size |
|---|---|
| the line-G coefficient's spread over `G = 1` to `16`, `9.6e-4` of the write phase `9.51e-4` | `9e-7` |
| the handover's calibration: two calibrations on the record, `3.054` per unit offset (the filled starts at `Z0` and `z_s`) and `3.357` (`A_1 / A2 = 4.209e-3 / 1.254e-3`, FIRST-FILL-1's P-A2-FILL arithmetic); their spread, `9.92 %` of `6.65e-4` | `6.60e-5` |
| the source table's step across one grid cell, `1.7e-3` of the write phase | `1.6e-6` |
| the handover at the first grid point past `n = 9`, `2e-3` of `6.65e-4` | `1.3e-6` |
| `0.998384` printed to six places | `5e-7` |
| sum | `7.03e-5` |

| branch | condition | states |
|---|---|---|
| A-NOT-READ | W-NOT-READ fired | no read |
| A-AGREES | `|R_W - 0.998384| <= tol_A + b_A` | the walk reproduces the derivation's number within `tol_A + b_A` (printed) |
| A-DIFFERS | otherwise | the walk's `R_W` differs from the derivation's by `R_W - 0.998384`, printed as the one number, with view P saying which part moved |

Exactly one fires on each line: the tests are ordered and the last is the complement.

## 4b. Instrument, built only after the freeze

- A new example `engine/crates/holon-baryo/examples/first_write1.rs`, its span (`write_on`, the profiles) bound into frozen
  crate 4 as `x_write1.rs` with DIGESTS rows, by an amendment of `SPEC_S1X_AMEND8.md` committed alone before the build;
  `wframes` gains `fwcell` and `fwx`. The pinned files are not edited. The kernel is lane W's certified `488faa8a`, unchanged:
  the write is source arithmetic on the host in platform mode, as FIRST-FILL-1's added rate was.
- The host `engine/kernel/gate_w/fw1.mjs`: gates, plants, the read, branches. Processor only. Every build and run through
  `~/.local/bin/grace-sched run --owner holon --kind "<what>" --peak <GB> --priority low --wait 86400 --timeout <s> -- nice -n
  19 <cmd>`, one job at a time, its own target directory and data root. The read is made twice in order and the bytes compared.
- Cost from the record: about 15 cells at `3.75` s a cell (FIRST-FILL-1 `COST.txt`).

## 5. Prior art

The early wrong-sign part from an empty start, and zero against thermal initial abundance: Buchmüller, Di Bari and Plümacher,
hep-ph/0401240, hep-ph/0406014, hep-ph/0205349 (`FIRST_FILL_RATE_NOTE.md`, "Prior art and convergent findings").

misfits: M-INSTRUMENT-NOT-THE-STATEMENT, M-REGIME, M-HOMOG, M-COND-PROBE, M-PROVENANCE-OVERREACH, M-SOLVED-THEN-PREDICTED, M-BAR-FROM-THE-READ, M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR, M-FIRST-VIOLATION-ONLY, M-IDLE-CALIBRATED-TIMEOUT

- **M-INSTRUMENT-NOT-THE-STATEMENT.** Section 0b.
- **M-REGIME.** The rulings R-BATH, R-SRC, R-PLACE and R-REF carry their regimes and directions of bias (section 1).
- **M-SOLVED-THEN-PREDICTED.** The arithmetic's `0.998384`, its beside values and its two parts predate this stake and are stated at the top; line A reads the walk
  against it with a derived edge, and line W against FIRST-FILL-1's fixed bar.
- **M-BAR-FROM-THE-READ.** The edges are `0`, `1`, the record's `G6` ceiling and order band, and `b_A` from the arithmetic's
  record. None comes from a walk value of this stake.
- **M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR.** Every gate has a plant acting where its gate reads, with its failing
  number.
- **M-FIRST-VIOLATION-ONLY.** Every gate prints every red row.
- **M-IDLE-CALIBRATED-TIMEOUT.** The scheduler's `--timeout` bounds a job and senses nothing.
- **M-HOMOG.** Contacted only by the word in the scheduler's path; nothing is placed in space.
- **M-COND-PROBE.** "Inside" names line W's interval test, read on its own cells and conditioned on no read.
- **M-PROVENANCE-OVERREACH.** sha256 names the bytes of a span or a read file and claims nothing about where a number came from
  beyond the commit it is checked against.
