# HAND-8 replayed on the Mac: the card's records, byte for byte

HAND-8's two lines at full strength were read on the old box's card (`HAND8_RESULTS.md`; F3 `d = -0.0597278`, F5
`d = -0.1150757`, LIGHT-FASTER on both). On 2026-12-18 the record was replayed on the new box, which has no card: the
same kernels on the processor path. Every light line, every read and every electron record equals the card's, except
the fields that name the machine (threads, seconds, the device digest).

## The machine and the instrument

- Apple M4 (4 performance and 6 efficiency cores), 16 GB, macOS 26.5.1; node v26.3.0; rustc 1.96.0.
- Light: `hand6_drive.mjs` (sha256 `7cf86080...`) on `kernel_h8.wasm` (`91e5f2a6...`), `--form 3` and `--form 5`, at
  `lam = 1`, the card's five lines (main, np, npp, b34, half), under `nice -n 19`.
- The reader: `hand6_read` built from `hand1/hand8-recert` at `5d040e5d` (binary `116e60f4...`), the read and its four
  plants (`--plant-zero-consts`, `--plant-p6`, `--plant-p9`, `--plant-z5c`).
- Electron: `h5egpu_run.mjs` (`ac215253...`, `hand1/h5-electron` at `ff9ade86`), F3 on `kernel_h8e2.wasm`
  (`2e0149ed...`) and F5 on `kernel_h8e.wasm` (`46db2f11...`), the kernels the record names. The electron was not run
  again (research lead, 2026-12-18): the card's slice files were combined and audited here.

## Light

Each line was run twice here: F3 on 6 threads and then 8, F5 on 8 both times. Each F3 line, with the card's `threads`
and `secs` put back, has the sha256 the old box gave for the card's line.

| form | pass | threads | lines equal to the card's | seconds (main, np, npp, b34, half) |
|---|---|---|---|---|
| F3 | m1 | 6 | 5 of 5, every field; 5 of 5 sha256 | 333.7, 108.0, 32.8, 21.6, 157.7 |
| F3 | m2 | 8 | 5 of 5, every field; 5 of 5 sha256 | 265.5, 93.7, 27.9, 19.4, 137.5 |
| F5 | m1 | 8 | 5 of 5, every field | 907.5, 550.0, 326.7, 29.5, 603.9 |
| F5 | m2 | 8 | 5 of 5, every field | 861.1, 538.4, 317.6, 16.0, 738.8 |

The card's F5 lines (`bank/hand8-light-read`, `fcd5d6b5`) have the sha256 the old box sent: main `8f8af9d2...`,
np `f381f675...`, npp `100455ee...`, b34 `410a51db...`, half `27b7bb8f...`.

## The read

`read_compare.sh <form> <pass> <delta_f> <e_f>` runs the read and its four plants on the Mac's five lines, with the
electron values the card's read was given, and compares the output with the card's record
(`hand8_runs/READ_F<form>_pass1.txt`) from its first `## ` line on.

| form | pass | `--delta-f` | `--e-f` | the record | `d` |
|---|---|---|---|---|---|
| F3 | m1 | 0.018721512169800753 | 1.069e-14 | equal, 51 of 51 lines | -5.972778996e-2, LIGHT-FASTER |
| F3 | m2 | 0.018721512169800753 | 1.069e-14 | equal, 51 of 51 lines | -5.972778996e-2, LIGHT-FASTER |
| F5 | m1 | 0.021948740839253907 | 1.064e-14 | equal, 51 of 51 lines | -1.150757298e-1, LIGHT-FASTER |
| F5 | m2 | 0.021948740839253907 | 1.064e-14 | equal, 51 of 51 lines | -1.150757298e-1, LIGHT-FASTER |

## Electron

The card's four runs: slices, plan and record, now the release asset `hand8-electron-runs.tar` (sha256
`c7a53ad830adec237696129e5524ddc29fc22d1101de309f6aec756f0d8ea09d`, draft release `oldbox-backup-2026-12-18`, 498
files). Command: `node h5egpu_run.mjs 1 0 <level> --dir <copy> --slices <N> --combine --wasm <kernel> --form <f>`.
The combine is Neumaier's. The audit (L2G7) checks four things:
- coverage;
- every direction's volume term, against `l2_vol_dir`;
- the quadrupole terms, under `1e-10`;
- each sampled direction `d = s + 1009 i`, recomputed by `h5e_dir` with all 24 partials bit-equal.

| run | kernel | record fields equal to the card's | `x_mean` | audit, seed 20261213 (`s = 493`) | audit, seed 20261218 (`s = 498`) |
|---|---|---|---|---|---|
| L3 F3 | `2e0149ed` | 25 of 25 but `gpu_digest`, `secs_total` | 0.018721512169811442 | GREEN: 0 of 145 directions, 0 of 146,016 volume terms differ | GREEN: 0 of 145 differ |
| L4 F3 | `2e0149ed` | 25 of 25 but `gpu_digest`, `secs_total` | 0.018721512169800753 | GREEN: 0 of 219 directions, 0 of 221,184 volume terms differ | GREEN: 0 of 219 differ |
| L3 F5 | `46db2f11` | 25 of 25 but `gpu_digest`, `secs_total` | 0.02194874083926455 | GREEN: 0 of 145 directions, 0 of 146,016 volume terms differ | GREEN: 0 of 145 differ |
| L4 F5 | `46db2f11` | 25 of 25 but `gpu_digest`, `secs_total` | 0.021948740839253907 | GREEN: 0 of 219 directions, 0 of 221,184 volume terms differ | GREEN: 0 of 219 differ |

1,456 directions were recomputed on the processor across the eight audits, and all 1,456 equal the card's
slices in all 24 partials.

## HAND-6's first-order line, beside

F0 at `lam = 1` (N = 288, 256, 224) on `kernel_h8.wasm`, against HAND-6's committed lines
(`hand6_runs/read_l1/*_p1.txt`), 8 threads: all five lines equal the committed lines in every field but `threads` and `secs`.

| line | seconds |
|---|---|
| main | 2366.6 |
| np | 1988.8 |
| npp | 1040.0 |
| b34 | 18.0 |
| half | 1436.7 |
