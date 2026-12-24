# M1 replay: every computation papers I to III cite, run twice on this Mac

Run 2026-12-18 23:53 to 2026-12-19 01:37 CST on an Apple M4 Mac (arm64, macOS 26.5.1, no graphics card), one line at a
time under `nice -n 19`, by `conformance/m1/replay.sh` from `conformance/m1/MANIFEST.tsv` (written by
`conformance/m1/manifest.mjs`). Rows: `conformance/m1/replay_results.tsv`; pass 1 against pass 2:
`conformance/m1/PASS_EQUALITY.tsv`; the table below by `conformance/m1/results.mjs`.

- **Python lines**: `/Users/macmini/CIRISHolon-wt/venv-m1` (Python 3.12.13, numpy 2.5.5, scipy 1.18.1, sympy 1.14.0,
  mpmath 1.3.0), `-I`, `OMP_NUM_THREADS=1`, each in a fresh scratch copy of its `checks/` folder. `-I` drops the
  script's own folder from `sys.path`, so the five scripts that import a sibling module without adding their folder
  (`c3_held_exact.py` imports `qs2`; four `check_*.py` import `toywalk`) run through `runpy` with the copy first on
  `sys.path`. The archived scripts pin no versions; no run printed a warning or a deprecation (every stderr is empty).
  An earlier pass of the same 21 lines in a private environment of the same versions gave the same bytes on all 17 lines
  that print no elapsed time.
- **Rust lines**: rustc 1.95.0 (the pinned toolchain), release, from the engine tree as of `34ec4904` (the last change to
  `holon-closure` and `holon-unify`). The instrument files of III-rate (`moving_read1.rs`, `moving_read.rs`,
  `held_reads.rs`) are byte-identical to the record's commit `0c74eddc`; THREE-FAMILIES-1's driver to `a00e0fe2`.
  Binary sha256: `moving_read1` 1fec6a6cdda92e7f56722c81c7a8680f6801c047e2f3193e125966ce25a43992,
  `offset1` dc3a99fab34b2123..., `mass_period1` e48c66a6d658298c..., `period_speeds1` 27cc394c814a2f1b...,
  `held_reads1` be0a6a04f46bdf1a..., `held_reads1b` adef5c16e05523bc..., `beat_cycle1` cbb1ea9aaec13cc4...,
  `held_charge1` dd7189605e9914ed..., `three_families1` 3d48a01809636408... No kernel tier is cited by papers I to III:
  every cited computation is an archived Python check or a Rust referee run.
- **The manifest**: 42 lines: III-rate (the ledger's one RUN row) with its floor G0 and the empty box at L = 6 printed
  beside it; 23 scripts in the six `checks/` folders the papers and their linked sources carry (two are modules with no
  output); 15 engine runs the linked sources name as the basis of a statement the paper carries; one run behind a number
  the paper quotes that no linked source names (tier D). The papers cite more than the evidence tool's count of one
  computation owed for M1: the tool counts ledger RUN rows; I.md and II.md link checks folders whose 16 scripts compute
  what they quote (a 17th is a module), and III.md's sources carry five more (and a module). 40 further records the
  linked sources name serve statements outside I to III; they are listed at the end of the manifest and not run.
- **No record means a first run.** 14 lines (the thirds, word and copies checks, `closed_form.py`, and read_order's five)
  have no output on record: those runs are first runs, judged by the digits the paper or its source quotes.

## The table

| id | tier | ran (pass 1, 2) | exit | seconds | log sha256, pass 1 | pass 2 equal to pass 1 | record | quoted digits |
|---|---|---|---|---|---|---|---|---|
| `II.qs2` | A | n/a (module) | | | | | | |
| `III.toywalk` | B | n/a (module) | | | | | | |
| `I.PERIODS32_CENSUS` | D | yes, yes | 0, 0 | 1, 0 | `470b9b85d7ee378c` | yes | equal to the record's body (its # header removed) | 3/3 |
| `II.SIXTEEN_FORCED1` | C | yes, yes | 0, 0 | 0, 1 | `068b8a74274d2f0e` | yes | equal | 1/1 |
| `III.rate.g0` | A | yes, yes | 0, 0 | 0, 0 | `16c10156818b49a8` | yes | equal | 2/2 |
| `III.rate.L6` | B | yes, yes | 0, 0 | 0, 0 | `f47c9ddc4d102dab` | yes | differs | 2/2 |
| `I.check_sup_speed` | A | yes, yes | 0, 0 | 4, 5 | `6a2ed40995d89b08` | yes | equal | 4/4 |
| `I.MASS_PERIOD1` | C | yes, yes | 0, 0 | 2, 2 | `dacf854a68b02618` | yes | equal | 1/1 |
| `I.PERIOD_SPEEDS1` | C | yes, yes | 0, 0 | 0, 0 | `a1b802811985eccc` | yes | differs | 3/3 |
| `II.c1_beat` | A | yes, yes | 0, 0 | 1, 1 | `09f889aa0e6e91ba` | yes | no record: a first run | 4/4 |
| `II.c2_held_float` | A | yes, yes | 0, 0 | 0, 1 | `d5c315aee27f86e7` | yes | no record: a first run | 4/4 |
| `II.c3_held_exact` | A | yes, yes | 0, 0 | 1, 0 | `475781932c43b4fa` | yes | no record: a first run | 5/5 |
| `II.c6_symm` | A | yes, yes | 0, 0 | 2, 0 | `0ce2357fd3e6e38a` | yes | no record: a first run | 1/1 |
| `II.check_keystone` | A | yes, yes | 0, 0 | 1, 0 | `93dedfa9c67fb20f` | yes | no record: a first run | 8/8 |
| `II.HELD_READS1B` | C | yes, yes | 0, 0 | 0, 0 | `01d6cbb268312f8a` | yes | equal | 1/1 |
| `II.verify` | A | yes, yes | 0, 0 | 0, 1 | `a838515f0cbe3913` | yes | no record: a first run | 2/2 |
| `I.closed_form` | A | yes, yes | 0, 0 | 3, 3 | `18cbe9e8b0dc8301` | yes | no record: a first run | 2/2 |
| `I.OFFSET1` | C | yes, yes | 0, 0 | 4, 4 | `2236ce08d1805db9` | yes | equal | 1/1 |
| `II.BEAT_CYCLE1` | C | yes, yes | 0, 0 | 5, 5 | `093c86366aab8c2e` | yes | differs | 1/1 |
| `II.c5_identities` | A | yes, yes | 0, 0 | 1, 2 | `d1500318cdd1b8d2` | yes | no record: a first run | 4/4 |
| `III.check_algebra` | B | yes, yes | 0, 0 | 0, 1 | `9dada68a980fc886` | yes | no record: a first run | 3/3 |
| `III.check_shift` | B | yes, yes | 0, 0 | 4, 1 | `20d91e513c35d14d` | yes | no record: a first run | 1/1 |
| `III.check_tau` | B | yes, yes | 0, 0 | 2, 1 | `30f4d4403bdf60e4` | yes | no record: a first run | 1/2 (missing: second difference / \|net(1)-net(0)\| = 2.8e-11) |
| `III.check_first_heat` | B | yes, yes | 0, 0 | 3, 4 | `a19e6693f4301342` | apart from elapsed times | no record: a first run | 1/1 |
| `III.check_ladders` | B | yes, yes | 0, 0 | 5, 7 | `cfcfae04fba5098c` | apart from elapsed times | no record: a first run | 2/2 |
| `I.float_frame_and_beat` | A | yes, yes | 0, 0 | 1, 1 | `cfb9ab2a48cb641e` | yes | differs | 3/3 |
| `III.rate` | A | yes, yes | 0, 0 | 15, 13 | `29c4c7556bee4f39` | yes | differs | 2/3 (missing: modes with class rates (Gamma, 0, 0): 1296 of 1296) |
| `I.beat_exact` | A | yes, yes | 0, 0 | 8, 18 | `fcfc1584a724876a` | yes | equal | 2/2 |
| `I.census_exact` | A | yes, yes | 0, 0 | 3, 4 | `5b15158fcbf1d797` | yes | equal | 2/2 |
| `II.HELD_CHARGE1.exact16` | C | yes, yes | 0, 0 | 4, 4 | `952c888b67fd29a9` | apart from elapsed times | differs | 1/1 |
| `II.HELD_CHARGE1.exact32` | C | yes, yes | 0, 0 | 4, 3 | `717cf102b96eecb4` | apart from elapsed times | differs | 1/1 |
| `II.HELD_CHARGE1.gates16` | C | yes, yes | 0, 0 | 4, 3 | `73e57860ea2c4f3f` | apart from elapsed times | differs | 1/1 |
| `II.HELD_CHARGE1.gates32` | C | yes, yes | 0, 0 | 3, 3 | `867504c510946152` | apart from elapsed times | differs | 1/1 |
| `I.offaxis_check` | A | yes, yes | 0, 0 | 54, 65 | `cedd76e35dabf87b` | apart from elapsed times | equal apart from elapsed times | 2/2 |
| `I.speeds_exact` | A | yes, yes | 0, 0 | 3, 4 | `8c28c5d8ff0612a4` | yes | equal | 2/2 |
| `II.c4_nodes` | A | yes, yes | 0, 0 | 56, 63 | `0afa9b9be72864ec` | yes | no record: a first run | 4/4 |
| `II.HELD_CHARGE1.plants32` | C | yes, yes | 0, 0 | 11, 9 | `2399bc57364f80e7` | apart from elapsed times | differs | 1/1 |
| `II.HELD_CHARGE1.measure32` | C | yes, yes | 0, 0 | 64, 61 | `f1c06baa5f10065f` | apart from elapsed times | differs | 1/1 |
| `I.sweep_periods` | A | yes, yes | 0, 0 | 579, 508 | `fcbe6b9bf06cb798` | apart from elapsed times | equal apart from elapsed times | 3/3 |
| `III.THREE_FAMILIES1.gates` | C | no: over an hour on this Mac: arm B of the gates (nine beats x G 64, 128, 256, single-threaded) reached 4 of its 27 grids in 25 min under nice -n 19 at load 4 to 5; no: over an hour on this Mac: arm B of the gates (nine beats x G 64, 128, 256, single-threaded) reached 4 of its 27 grids in 25 min under nice -n 19 at load 4 to 5 | | | | | | |
| `III.THREE_FAMILIES1.read` | C | no: the read needs the gates run first in its folder (the marker), over an hour as above; no: the read needs the gates run first in its folder (the marker), over an hour as above | | | | | | |
| `II.HELD_READS1` | C | yes, yes | 0, 0 | 177, 178 | `0c129012caeaeb05` | apart from elapsed times | differs | 1/1 |

Lines 42: 38 ran twice, 2 modules with no output, 2 not run. Of the 38 run: two passes byte-equal 27, equal apart from elapsed times 11, different 0; equal to the record byte for byte 10, equal apart from elapsed times 2, different from the record 12, no record, so a first run (the quoted digits decide) 14; every quoted string found 36, a quoted string missing 2.

## III-rate does not reproduce on arm64 macOS

**NOT REPRODUCED here.** `moving_read1 read-a 4 12` (MOVING-READ-1 test (a), AS1 at L = 12, place 0, d = +3), with
`MR1_PHI = 3.543173e-15` from `moving_read1 g0 4`, which reproduces `g0.txt` byte for byte:

| | modes with class rates `(Gamma, 0, 0)` | largest zero class | against the zero bar `100 phi = 3.543e-13` |
|---|---|---|---|
| the record (`read-a_L12.txt`, 0c74eddc; KEYSTONE1_READ.md; papers/III.md:48) | **1296 of 1296** | `3.248e-13` | 0.92 of the bar |
| this Mac, the repository's build (macOS libm) | **1184 of 1296** | `6.863e-13` | 1.94 of the bar |

Every other number of the log is the record's: 1296 modes off the cone, AS1 (i) `1.555e-18`, AS1 (ii) `4.166667e-2`,
`Gamma_1 = 1.194707e-1` on every mode. With the numerals removed the log equals the record. The bytes are the same at 1
and at 4 threads and on both passes. The record names no machine.

A second account of the same difference, by another agent of this session, is in
`conformance/m1/iii_rate/III_RATE_REPLAY.md` (commit `50af1321`): it adds an x86-64 macOS build under Rosetta (1236 of
1296), three builds with fused multiply-add forced (1077 to 1260; Rust fuses nothing by default, 0 `fmadd` in the
arm64 binary), and the mechanism: the zero classes track the walk's floating-point non-unitarity,
`-(3/h) mean(|q|^2 - 1)`, correlation 0.99 mode by mode. The two accounts agree on every count they share.

### 1. Which operation differs

A diagnostic (`arith.sh`, kept outside the repository with its output, dumps and `soft.rs.txt` and handed to the iii-rate
agent, which owns `conformance/m1/iii_rate/`) copies the repository's three instrument files into a work folder, routes
every `sin`, `cos`, `exp`, `ln`, `atan2` and `powf` through a switch between the platform's libm and the `libm` crate,
and builds the read four ways. Nothing in the repository's instrument changes.

| arithmetic | g0's floor `phi` | modes `(Gamma, 0, 0)`, at the record's bar | largest zero class |
|---|---|---|---|
| macOS libm (this Mac) | `3.543173e-15` (the record's, byte for byte) | 1184 | `6.863e-13` |
| the `libm` crate 0.2.16 (a port of musl) for all six functions | `3.219647e-15` | 1289 (1288 at its own bar) | `4.580e-13` |
| wasm32-wasip1 (wasi-libc's musl libm) under node's WASI | `3.219647e-15` | 1289 | `4.580e-13` |
| macOS libm with a correctly rounded sine | (not run) | 1289 | `4.580e-13` |
| the record | `3.543173e-15` | 1296 | `3.248e-13` |

- **Only `sin` matters.** Switching one function at a time to the `libm` crate, `cos`, `exp`, `ln`, `atan2` and `powf`
  each leave 1184; `sin` alone gives 1289, the same as all six.
- **Three arguments, one ulp each.** macOS libm and the `libm` crate disagree on the read's sines at exactly three
  arguments, 17,280 calls in all: `sin(2.75 pi)` (13,392 calls), `sin(6.25 pi)` (1,296) and `sin(-4 pi/3)` (2,592),
  each by one unit in the last place. At 200 bits (mpmath), the correctly rounded values are the `libm` crate's at
  `2.75 pi` and `6.25 pi` (macOS is 0.63 and 0.65 ulp away) and macOS's at `-4 pi/3`. With the correctly rounded sine
  at those three, the read gives 1289: the two `sqrt(2)/2` sines decide it.
- **Neither software libm, nor the correctly rounded sine, reproduces the record.** All three give a third answer
  (1289 of 1296, `4.580e-13`). The record's arithmetic is a fourth: it matches macOS on G0 (the same floor) and on
  every number of read-a but the zero classes, and matches none of the three on those. A run on Linux x86-64 with glibc
  settles whether it is glibc's.

### 2. How the failing modes are distributed

From per-mode dumps of the three zero classes (the diagnostic's `ana.mjs`):

- **Not a structure in momentum.** The 112 failing modes on macOS fall in 32 of the 55 classes of `|n|` (up to sign and
  permutation), spread like the modes themselves; the 7 that fail on musl and on the correctly rounded sine are among
  the 112.
- **One residue, in both zero classes.** On every mode the two zero-class rates agree to `2.5e-14` (macOS) and
  `1.3e-14` (musl), a tenth of their size, and they carry a common mean offset: `-1.28e-13` on macOS, `-4.87e-14` on
  musl (rms `2.03e-13` and `1.22e-13`). It is a rounding residue of the arithmetic, not a scatter centred on zero, and
  not a rate of a class.
- **The size of the arithmetic's noise on this read.** A one-ulp change in two sine values moves a zero-class rate by
  up to `4.84e-13` and the main rate by up to `3.92e-12` of itself (`4.7e-13` absolute, about 34,000 ulps of
  `Gamma_1`). The largest zero-class value over the four arithmetics is `6.863e-13`, 194 `phi`.
- **What bar the scatter supports.** Derived from the spread, not picked: a zero bar must exceed the largest |zero-class
  rate| any IEEE-conforming arithmetic gives; on the four seen that is at least `6.9e-13`, and the response to one ulp
  in one sine, `4.8e-13`, is the scale. `100 phi = 3.543e-13` sits under both. The separation that carries K-RANK-ONE
  is not in question: `Gamma_1 = 0.1195` against a residue under `7e-13` on every arithmetic, rank one to `6e-12` of
  the rate.

### 3. What the bar was derived from

MOVING_READ1_STAKE.md:318-319: "The floor `phi` is the largest residual of G0's reproductions. Every 'zero' bar is
`100 phi`." Ruling 2 (MOVING_READ1_RULINGS.md:32-39): the largest residual of D2's checks (`M n = n`, the trace, the
determinant) over every free (mode, place) at L = 16 and 32, floored at machine epsilon. KEYSTONE1_STAKE.md:174-176
takes the frozen stake's bars and adds none ("The bars are the frozen stakes' own", :184); amendment 1 moves the
deciding point to L = 12 and adds no bar. So the bar is a hundred times the rounding residual of a different and
shorter computation (two- and three-component checks at L = 16 and 32), on whatever machine runs G0. It does not scale
with the read's arithmetic at L = 12 (block states, the channel's exponentials and sines) and says nothing about
another libm: G0's own floor moves from `3.543e-15` to `3.220e-15` between macOS and musl. It does not bound
cross-platform rounding of AS1 (iii). Nothing is amended here: the stake's owner and the research lead decide.

## Other lines that did not reproduce as recorded

1. **III, source 6, `check_tau.py`** (a first run): the coefficient `-9.832965e-02` reproduces; the linearity residual
   prints `2.6e-11` where `read_order.tex:222` quotes `2.8e-11` (both of order `1e-11`, linear either way).
2. **Logs that differ from their record in floating-point digits only, every count, gate, branch and verdict the
   record's** (with the numerals removed each equals its record, except where stated):
   - `I.PERIOD_SPEEDS1`: which mode is printed for the largest `|v_a|` (a tie at exactly `1.000000000`) and G2's worst
     central difference (`4.074e-10` here, `4.859e-10` recorded).
   - `I.float_frame_and_beat`: the frame's `max |Im tr/2|`, `1.1e-16` here, `2.2e-16` recorded.
   - `II.HELD_READS1`: nine residuals far under their bars (177 s here against the record's 1204.8 s).
   - `II.HELD_CHARGE1` gates 16 and 32, exact 16 and 32, plants 32: four residual lines each; every gate green and every
     plant convicted as recorded.
   - `II.HELD_CHARGE1.measure32`: 1508 of 3343 lines in fitted digits, and MS-2 counts 979 failing pairs of 4251 against
     the record's 988 (nine pairs at their bar); every gate and every BRANCH line (MS-1 AB-LINKED, MS-2 RHO-FAILS,
     MS-3 LIN-SOME, MS-5 N1-TOTAL) is the record's.
   - `II.BEAT_CYCLE1`: the plants and beat P hold the record's lines as a set (beat P: 36 nodes, the same set in both
     searches, the number II carries), in another order; beat S's unconverged search differs in its counts (2198 and
     4072 nodes here, 2207 and 4068 recorded; "the same set: false" in both).
   - `III.rate.L6`: only the header, which gained "(box per MOVING_READ1_AMEND2)" in `8c3b34b3` after the record was
     written.
3. **Not run: THREE-FAMILIES-1's gates and read** (tier C, KEYSTONE's other source; papers/III.md quotes none of its
   numbers). Arm B of the gates, nine beats on grids of 64, 128 and 256, single-threaded, reached 4 of its 27 grids in
   25 minutes under `nice -n 19` at a machine load of 4 to 5, so one run is over an hour, and the read reruns the gates
   in its folder: returned to the lead under CLAUDE.md's hour rule. The quoted digits `|O_h| = 48`, `|D_6h| = 24` and
   GC2's 27 of 27 printed before it was stopped, as recorded.

Every two-pass comparison holds: 27 lines byte-equal on the rerun, the other 11 equal once their elapsed-time fields
are removed (they print seconds).

## Against PAPERS_REEVALUATION.md, sections 6 and 7

Both lists hold the archived checks of I and II, read_order's five, OFFSET-1, MASS-PERIOD-1, PERIOD-SPEEDS-1 and III-rate.
- **In section 7 and not in the manifest until this comparison:** `periods32_census` (I's decisive check, exact) and
  `sixteen_forced` (II's one of 65,536). Both are now lines (tier D and C) and both reproduce their records twice.
- **In sections 6 and 7 and not in the manifest:** WORD-COST-4 (`wordcost4.mjs`, `word_cost4_held`), counted there for
  III through source 8. III.md carries no closed-set mass (II.md hands it to VI), so the manifest lists
  `WORD_COST4_RESULTS.md` as out of scope. The Lean files are Part 3's (`lean_check.sh`), not manifest lines.
- **In the manifest and not in section 7:** III-rate's floor G0 and the empty box at L = 6; BEAT-CYCLE-1, HELD-READS-1,
  HELD-READS-1B and HELD-CHARGE-1 (the held census, fractions and node searches II's source names); THREE-FAMILIES-1
  (named there for II as KEYSTONE-1).
- Section 6 counts 21 computations; the manifest counts 40 computing lines (42 less two modules), the difference being
  the tier B and C runs and the per-script split of the census folder.
