# WORKLOADS-1 amendment 1 (Frozen 2026-12-09): G4 laptop GPU throttle-flag regime (`timed1`)

**Frozen 2026-12-09**, committed alone before resuming GPU measurements.

## What was already seen before this amendment

- `S4a` (CPU `m`-tick slab + `P7`), `S5` (`water12_2d`, `P5`, `water192_3d`), and `S6c` (`holon-mesh`
  + `P6`) ran on CPU with all gates green (`rel IQR <= 0.081`, `w/c <= 1.0008`).
- `S1` (`workloads_box_halo` at `n = 64`, `n = 256`, `P1`, `P2`) ran 6 consecutive attempts inside
  `gpu_run.fixed.sh timed` at `65 C` to `70 C` with `0` other compute processes and `rel IQR = 0.0007`
  to `0.0498`. Every attempt exited `rc 0` with `P1` and `P2` convicted and `diffs = 0`, yet
  reported `clocks_throttle_reasons.active = 0x24` (`0x04` SW power cap | `0x20` SW thermal
  slowdown), causing `timed` to retry until its 180 s scope timeout. This matches `DIAL_FIRST.md`
  (`omega/array-drive1-run` `02005747`), which recorded `0x24` set in every hold on this RTX 4090
  Laptop GPU at `63 C` to `71 C`, and `gpu_run.fixed.sh`'s own `timed1` mode ("a timed run started
  at or below 70 C, made once; its throttle flags are reported, not retried").

## Amendment to G4

- `witness: none (hardware thermal/power telemetry rule for G4; no physical claim altered)`
- **misfits:** M-IDLE-CALIBRATED-TIMEOUT, M-DEVICE-CLASS, M-STALE-INSTRUMENT,
  M-PROVENANCE-OVERREACH, M-CONTROL-CANNOT-FAIL, M-PLANT-OBS, M-PLANT-SECTOR.
- **G4 (amended):** every GPU capture runs inside `gpu_run.fixed.sh` (sha256
  `be3d0ddad19c0f4f09588813c6a249629f993741ee2319d9c10f184c3fa636c2`) in `timed1` mode, starts at
  `<= 70 C` with `0` other compute processes, records peak temperature `< 83 C`, and has `0x0`
  hardware slowdown / hardware thermal / hardware power-brake bits (`flags & 0xC8 == 0`). Software
  cap bits (`0x24`) are reported beside every GPU row; because all ratios in `S1`–`S6` are
  within-run component shares (`t_comp / t_wall` or `T(m) / T(1)`) under the same laptop power
  envelope, `0x24` is disclosed and does not void the run. **Fails** if peak temperature `>= 83 C`,
  another compute process was present, or `(flags & 0xC8) != 0`.
- **No other gate, plant, prediction, or branch changes.** `S1` attempt 1 (peak `65 C`, `0x24`,
  `flags & 0xC8 == 0`, `rel IQR <= 0.0037`) stands under this amendment, and a fresh `timed1`
  capture of `S2`, `S3`, `S4b`, `S6a`, `S6b` follows.
- **plants:** no plant changes (`P1`–`P7` remain identical and nonzero in their declared sectors;
  any plant fails under its original criterion in `WORKLOADS1_STAKE.md`).
