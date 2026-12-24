# WORKLOADS-1 stake (Frozen 2026-12-09): where batching the walk's steps pays, measured

**Frozen 2026-12-09**, committed alone before any timing harness is built or any staked timing is
read. The pre-review draft (`ee9ffd51`) underwent one blind adversarial review by a fresh agent
(`conformance/omega/WORKLOADS1_STAKE_REVIEW.md`, `23b98ac0`, verdict `FREEZE AFTER FIXES`). All
six blockers (`B1`–`B6`), ten must-fixes (`M1`–`M10`), and five minor fixes (`m1`–`m5`) are applied
in one pass here, and `python3 Audit/prereg_audit.py conformance/omega/WORKLOADS1_STAKE.md` prints
`ADMITTED`.

## 0. Scope, rule, and two forms kept apart

ARRAY-DRIVE-1 amendments 7 and 8 (`conformance/omega/array_drive1/discover/DIAL_FIRST.md` on
`omega/array-drive1-run` at `02005747`) measured on the RTX 4090 Laptop GPU's 38 processor pairs
that an extra step of a driven block costs `0.81` of a plain tick at `C = 16` cells per position
and `0.675` at `C = 64`, constant across `m = 2, 3, 4` steps per outer tick, because an extra step
skips both the outside neighbour exchange and the per-tick weight record. The front arrives in
`0.852` of the undriven chip time at `m = 4`. The ceiling of that gain is `1 - 0.81 = 19 %` at
`C = 16` and `1 - 0.675 = 32.5 %` at `C = 64`. This is batching — subcycling in time (Berger and
Oliger 1984, credited in `PRIOR_ART.md` C50). It is not a claim of computing faster than classical
computing.

**The rule tested here:** the ceiling of the gain from batching steps on any workload is the share
of one step's cost spent on (i) neighbour exchange, (ii) writing or downloading a record, or (iii)
a launch's fixed round-trip overhead. This campaign measures that share on six workload classes,
states each ceiling with its measured number, and decides which are worth building.

**Two forms, kept apart on every row:**
1. **Same answer (bit-identical).**
   - A halo `h` cells deep stays exact for `h` hops by the hard cone (`Drive.lean`, `front_le_reach`),
     so a slab can exchange once every `h` sub-steps with zero bits changed. Prior art: ghost-cell
     expansion and communication-avoiding stencils (Ding and He 2001; Demmel, Hoemmen, Mohiyuddin
     and Yelick 2008 — cited from memory until opened; search scope: `PRIOR_ART.md` at `ee9ffd51`
     contains Berger and Oliger 1984 in C50 and Demmel–Nguyen–Ahrens 2020 ReproBLAS on line 303,
     and does not contain Ding and He 2001 or Demmel et al. 2008).
   - Eliding per-tick record writes when a stake reads only the end state or sparse checkpoints, or
     batching launches / keeping vectors resident on the device without changing reduction order,
     preserves every output bit.
2. **Different answer by design (driven walk or approximation).**
   - A block stepped behind reflecting walls (`Drive.lean`, `mTickEquiv`, `m_tick_slab_perm`)
     computes the driven walk, a different physical evolution by design (Berger and Oliger 1984,
     `PRIOR_ART.md` C50).
   - Sub-stepping fast molecular forces inside slow forces (r-RESPA: Tuckerman, Berne and Martyna
     1992 — cited from memory until opened; not present in `PRIOR_ART.md` at `ee9ffd51`) is a
     numerical approximation whose ceiling comes with a trajectory and energy-drift error that must
     be staked separately.

## 1. Spine witnesses and constructed hypotheses

- `witness: front_le_reach` (`lean/CIRISHolon/Drive.lean`): Steps of reach `r_0, ..., r_{n-1}`
  compose to reach at most `r_0 + ... + r_{n-1}` lattice steps along the projected 1D axis.
- `witness: onsite_front_zero` (`lean/CIRISHolon/Drive.lean`): On-site operations along an axis
  have reach `0` along that axis.
  - **Hypotheses constructed:** In `S1`, projecting the 3D box onto axis 2 gives `S_0(1)` and
    `S_1(1)` reach `0` along axis 2 (`onsite_front_zero`), and `S_2(2)` reach `r = 2` planes
    (lattice cells along axis 2). The harness constructs a halo of depth `h = 2` planes on each
    side of each slab before `S_2(2)` and verifies bit-equality against `S = 1` (no slab cuts).
    In `S6c` (`holon-mesh`), each colour sweep has reach `r = 1` cell and the harness constructs
    halos of depth `h = n * r` cells for `n in {1, 2, 4}`, checking bit-equality against the
    unsharded `Reference`.
- `witness: mTickEquiv` (`lean/CIRISHolon/Drive.lean`)
- `witness: m_tick_slab_perm` (`lean/CIRISHolon/Drive.lean`)
- `witness: m_tick_slab_bulk` (`lean/CIRISHolon/Drive.lean`): The `m`-tick slab
  `U_m = W_slab^(m-1) ∘ W_full` with reflecting walls is a bijection of the sites; a site deep
  inside moves `m z` per outer tick when `a + |m| z + 2 z <= y` and `y + |m| z + 2 z < b`.
  - **Hypotheses constructed:** `S4` constructs `z = 1`, `a < b`, `0 <= z <= b - a`, and
    reflecting wall boundaries on `[a, b)` for `m in {1, 2, 3, 4}` and slab fractions
    `f in {0.25, 0.50, 1.00}` (`b - a >= 128 > 2*(|m| + 2)*z = 12` at `n = 512, f = 0.25, m = 4`).
    Bijection is verified directly by an index-map permutation check (`0` holes, `0` clashes)
    before reading timings, and unitarity is verified by norm conservation (`G2`).
- `witness: none (Candidates 2, 3, 5, 6a, 6b measure host/device record, launch, and force-split
  timings; no new physical theorem is claimed beyond the arithmetic identity of batching.)`

## 2. Registered misfits contacted

**misfits:** M-DEVICE-CLASS, M-PLACEMENT-LOTTERY, M-IDLE-CALIBRATED-TIMEOUT, M-PLANT-OBS,
M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-BOUND-HYPOTHESIS-UNMET, M-STALE-INSTRUMENT,
M-PROVENANCE-OVERREACH, M-VOLUME-SCALE, M-SPINE-UNREAD, M-VERDICT-DROPS-A-STAKE,
M-VACUOUS-SUCCESS, M-FOREIGN-DOMAIN-CORROBORATION, M-BARE-CHARGE, M-HOMOG, M-LOOP-BLIND,
M-CHEAPER-THAN-ITS-PRICE, M-BASELINE-STARVED, M-SCREEN-SCOPE-UNSTATED.

| id | how this stake discharges it |
|---|---|
| M-DEVICE-CLASS | Every GPU timing is taken on one device class (RTX 4090 Laptop GPU, sm_89) with `-fmad=false`. Cross-device bit-identity is claimed only where both host (`-C target-feature=-fma`) and device (`-fmad=false`) execute identical parenthesized arithmetic on host-precomputed constants (`S4`, `S3 axpy`); `S3 vec dot` compares GPU reduction against sequential CPU within its derived IEEE-754 ULP bound. |
| M-PLACEMENT-LOTTERY | On this `i9-13900HX` host (P-cores `0–15` SMT, E-cores `16–31` non-SMT), every 1-thread CPU capture (`S4a`, `S5` 1-thread) and every GPU host driver thread (`S1`, `S3`, `S4b`, `S6a`, `S6b`) is pinned via `taskset -c 16` to E-core `16`; every 4-thread CPU capture (`S5` 4-thread, `S6c`) is pinned via `taskset -c 16-19` to E-cores `16–19`. Start/end `/proc/loadavg` and `/sys/devices/system/cpu/cpu16/cpufreq/scaling_cur_freq` are logged. Single-thread CPU captures record `CLOCK_THREAD_CPUTIME_ID` beside wall clock and void if `t_wall / t_cpu > 1.15`. |
| M-IDLE-CALIBRATED-TIMEOUT | Every GPU capture runs through `gpu_run.fixed.sh` (full sha256 `be3d0ddad19c0f4f09588813c6a249629f993741ee2319d9c10f184c3fa636c2`) inside `flock /home/emoore/CIRISHolon/.claude/gpu.lock` via `grace-sched`, starts at `<= 70 C` with `0` other compute processes (`nvidia-smi`), and fails/retries (`G4`) on any nonzero `0xEC` thermal/power throttle bit. |
| M-PLANT-OBS, M-PLANT-SECTOR | Every timing and halo gate has a planted fault (`P1`–`P7`, section 5) whose carrier is nonzero in the exact sector the gate reads. |
| M-CONTROL-CANNOT-FAIL | Every control, gate, and plant in sections 3–5 states the exact numeric outcome that counts as FAILING. |
| M-BOUND-HYPOTHESIS-UNMET | Section 1 states the exact hypotheses of `front_le_reach`, `onsite_front_zero`, `m_tick_slab_perm`, and `m_tick_slab_bulk` constructed by each harness. |
| M-STALE-INSTRUMENT, M-PROVENANCE-OVERREACH | Referenced branches are pinned by commit SHA: `omega/array-drive1-run` (`02005747`), `kernel/ripples-lanes` (`4978dce7`), `kernel/lane-w` (`95270a45`), `omega/ripples-reads` (`09069e3f`), `unify/price-form2-run` (`64eeaaea`), `omega/drift2-run-fix` (`ee040a60`). Every result row records commit SHA, binary path, and file sha256; no certified kernel or pinned file is altered. |
| M-VOLUME-SCALE | Candidates `S1`, `S2`, `S3`, `S4`, `S5`, `S6a`, `S6b`, and `S6c` each measure at least two system sizes to separate fixed overhead from volume-scaling work. |
| M-SPINE-UNREAD | `Drive.lean` (`front_le_reach`, `onsite_front_zero`, `mTickEquiv`, `m_tick_slab_perm`, `m_tick_slab_bulk`) was read in full before drafting; same-answer halo batching and driven-walk subcycling are never conflated. |
| M-VERDICT-DROPS-A-STAKE | Every stake ID (`G1`–`G7`, `S1`–`S6c`) is listed in section 3 and receives an explicit verdict in `WORKLOADS1_RESULTS.md`. |
| M-VACUOUS-SUCCESS | Every timing capture logs its work count (cells stepped, ticks, launches, pairs/triples evaluated) and a nonzero checksum/norm. |
| M-FOREIGN-DOMAIN-CORROBORATION, M-BARE-CHARGE | Candidate 5 measures forces within this repository's `holon-render::Sim::compute_forces` (neutral tabulated pair, 3-body, and far-pair sectors; no bare charge in the force law), never transferring textbook charged-water Ewald ratios. |
| M-HOMOG | Candidate 5 measures both the 12-atom box (`waterquench.rs` / `B2_PREREG.md`) and a 192-atom (`64 H2O`) 3D periodic box rather than assuming homogeneous bulk density scaling. |
| M-LOOP-BLIND | `S1` and `S5` time each sub-component separately so opposing effects cannot cancel in one total. |
| M-CHEAPER-THAN-ITS-PRICE | No cost model or core-hour extrapolation is substituted for measured component timings. |
| M-BASELINE-STARVED | Every single-step baseline (`h = 1`, `m = 1`, unbatched launch, per-tick record) runs the exact same initial state and step count with identical history (zero prior-step lag difference) as its batched counterpart. |
| M-SCREEN-SCOPE-UNSTATED | Section 0 states the exact prior-art search scope (`PRIOR_ART.md` at `ee9ffd51`) for every external citation. |

## 3. Candidates, instruments, timing methods, predictions, and branches

For every share measurement `s`, the three mutually exclusive, exhaustive branches on table cell
edges are (assigned independently to every `(candidate, sub-instrument, system size)` row in
`WORKLOADS1_RESULTS.md`):
- **`B-LOW`**: `s < 0.05` (under `5.0 %`; ceiling too small to justify implementation complexity;
  any negative raw share within `G3` noise is reported raw and classified `B-LOW`, or flagged if
  outside `G3` noise)
- **`B-MID`**: `0.05 <= s <= 0.20` (`5.0 %` to `20.0 %`; moderate ceiling; build only where
  bit-safety and engineering cost are low)
- **`B-HIGH`**: `s > 0.20` (above `20.0 %`; large ceiling; worth building or drafting a spec
  amendment)

All medians are taken over `R = 9` independent captures after `2` warmup iterations per capture
process (so the median is the 5th sorted value; IQR is reported beside every median).

**Bulleted stake index (every ID graded in `WORKLOADS1_RESULTS.md`):**
- **S1** Box lane device tier (`n = 64`, `n = 256`, `S = 4` vs `S = 1`): `B-LOW` / `B-MID` / `B-HIGH` on `s_halo` (`0.05`, `0.20` edges).
- **S2** Record cadence (`array_walk2.cu` plain tick, `C = 16`, `C = 64`): `B-LOW` / `B-MID` / `B-HIGH` on `s_rec` (`0.05`, `0.20` edges).
- **S3** Launch batching (`fold`, `vec dot`, `vec axpy`, XG6/PRICE-FORM-2 `L`-launch split): `B-LOW` / `B-MID` / `B-HIGH` on `s_rt` / `s_launch` (`0.05`, `0.20` edges).
- **S4** Driven walk `m`-tick slab (`n = 512`, `n = 4096`, `m = 1..4`, `f = 0.25, 0.50, 1.00`, CPU and GPU): `B4-CHEAPER` / `B4-MATCH` / `B4-DEARER` on `c_extra` (`0.69`, `0.93` edges).
- **S5** Water and atom force split (`holon-render::Sim::compute_forces_timed`, `12` and `192` atoms): `B-LOW` / `B-MID` / `B-HIGH` on `s_slow` and `s_far` (`0.05`, `0.20` edges).
- **S6a** `holon-gpu::mps_blocks::GpuTwoSite` (`D = 16`, `D = 64`): `B-LOW` / `B-MID` / `B-HIGH` on `s_xfer_launch` (`0.05`, `0.20` edges).
- **S6b** `holon-gpu::lanes::GpuLanes` (`dim = 4,096`, `dim = 65,536`): `B-LOW` / `B-MID` / `B-HIGH` on `s_xfer_launch` (`0.05`, `0.20` edges).
- **S6c** `holon-mesh::Mesh` (`32 x 32`, `128 x 128`, `n = 1, 2, 4`): `B-LOW` / `B-MID` / `B-HIGH` on `s_halo_mesh` (`0.05`, `0.20` edges).

### S1. Candidate 1 — Lanes' device tier on the box (`SPEC_S1X.md` Appendix A, Lane B)
- **Code status:** `SPEC_S1X.md` Appendix A (lines 866–869) specifies Lane B as slabs of whole
  planes along axis 2 with a halo of `z` planes on each side refreshed before every axis-2 sub-step,
  and gate XG7(v) requires equal plane digests at two slab counts. Lane B is unbuilt on all branches
  (`kernel/ripples-lanes` `4978dce7`, `kernel/lane-w` `95270a45`, `omega/ripples-reads` `09069e3f`
  implement lanes M, R, C, D, W, D-W). Neither `SPEC_S1X.md` nor any certified kernel is modified.
  Scope: **single-GPU** intra-device slab copies (multi-GPU PCIe/NVLink is a separate regime).
- **Instrument:** standalone CUDA timing harness `workloads_box_halo` (`-O3 -arch=sm_89 -fmad=false`)
  implementing the exact Lane B sub-step `S_a(z)` (4 `f64` = 32 bytes/cell, 5 sub-steps/frame:
  `S_0(1), S_1(1), S_2(2), S_1(1), S_0(1)` with periodic boundary conditions on all three axes),
  initialized to a deterministic non-uniform packet with nonzero axis-2 gradient across every slab
  cut, split into `S = 4` slabs along axis 2, at two box sizes:
  - Small box: `n = 64` (`64^3 = 262,144` cells, `8 MiB`/buffer, `16` planes/slab).
  - Large box: `n = 256` (`256^3 = 16,777,216` cells, `512 MiB`/buffer, `64` planes/slab).
- **Timing method:** `2` warmup frames per capture process, then `20` timed frames per capture,
  `R = 9` captures, host pinned to E-core `16`. All `cudaEventRecord` calls bracket (a) the 5
  sub-step compute kernels (`t_work`), (b) the axis-2 halo refresh copies between slabs (`t_halo`),
  and (c) the per-frame plane-norm/digest reduction + async D2H copy followed by `cudaStreamSynchronize`
  (`t_ckpt`). `clock_gettime(CLOCK_MONOTONIC)` brackets the full 20-frame loop (`t_wall`), and all
  `cudaEventElapsedTime` reads occur strictly **after** `t_wall` stops so event-query latency never
  contaminates `t_wall`. Launch round-trip `t_launch = max(0, t_wall - (t_work + t_halo + t_ckpt))`.
  Shares: `s_halo = t_halo / t_wall`, `s_ckpt = t_ckpt / t_wall`, `s_launch = t_launch / t_wall`.
- **Control:** single-slab run (`S = 1`, `t_halo = 0`, same `n`, initial state, and 20 frames)
  verifying bit-equal final plane digests against `S = 4` (XG7 check). The control FAILS if any
  plane digest differs by 1 bit between `S = 1` and `S = 4`, or if `S = 4` `t_halo <= 0`.
- **Prediction and derivation:**
  - At `n = 64`, one sub-step moves `16 MiB` (read + write); 5 sub-steps = `80 MiB` (`~200 us` at
    `~400 GB/s`). A 2-plane periodic halo refresh across 4 slabs reads `2 MiB` and writes `2 MiB`
    (`4 MiB` total traffic, `~10–30 us` including launch), plus 5 sub-step launches (`~30–50 us`)
    and checkpoint (`~25 us`). Predicted `s_halo` at `n = 64`: `5 %` to `15 %` (`B-MID`).
  - At `n = 256`, one frame moves `5 * 1,024 MiB = 5,120 MiB` (`~12.8 ms`). A 2-plane periodic halo
    on 4 slabs reads `32 MiB` and writes `32 MiB` (`64 MiB` total traffic, `64 / 5120 = 1.25 %`,
    `~0.16 ms`), so `s_halo` is predicted in `0.6 %` to `2.0 %` (`B-LOW`), and `s_launch < 0.5 %`
    (`B-LOW`).
- **Action rule:** if `s_halo` at `n = 256` fires `B-MID` or `B-HIGH` (`>= 5.0 %`), write a draft
  amendment to `SPEC_S1X` for deeper halos preserving XG7 with its own plant (`h - 1` halo) and
  stop with `LINE STATUS: BLOCKED` for the lead. If `n = 256` fires `B-LOW`, record that deeper
  halos are unnecessary for single-GPU production boxes (`n = 256` / `512`) and note the `n = 64`
  ceiling.

### S2. Candidate 2 — Record cadence
- **Inventory of device instruments writing per-tick/per-frame records:**
  1. `array_walk2.cu` (`omega/array-drive1-run` `02005747`, `engine/crates/holon-gpu/kernels/array_walk2.cu:155-157`):
     writes `rec[((size_t)t * npos + p) * C + i] = |psi|^2` and `clk` every outer tick `t`.
  2. S1X Lane B (`SPEC_S1X.md` Appendix A): per-frame plane digest + norm D2H (measured in `S1`).
  3. S1X Lanes M, R, C, D, W (`sxm.cu`, `sxr.cu`, `sxc.cu`, `sxd.cu`, `sxw.cu` on
     `kernel/ripples-lanes` `4978dce7` and `kernel/lane-w` `95270a45`) and L2GPU (`unify/price-form2-run`
     `64eeaaea`): write results once per batch (no per-tick device record within the kernel; Lane
     R's `OP_PINRHO` is host-requested only at checkpoints).
- **Instrument for `array_walk2.cu`:** standalone CUDA harness `workloads_record_cadence` built
  from `array_walk2.cu`'s exact plain-tick loop (`npos = 38` thread blocks, `-O3 -arch=sm_89 -fmad=false`,
  `T = 600` ticks, `C = 16` and `C = 64` cells/position), compiled in three compile-time modes
  (`-DREC_MODE=0|1|2`) so inner-loop branching is identical to production:
  - `EVERY_TICK` (`0`): writes `rec[t, p, i]` every tick `t = 0..T-1`.
  - `END_ONLY` (`1`): writes `rec[0, p, i]` only at `t = T - 1`.
  - `SPARSE_50` (`2`): writes `rec` at `t % 50 == 0` and at `t = T - 1` (`t = 599` into slot `12`).
- **Timing method:** `2` warmup launches per capture process, then `R = 9` captures. Each of the 38
  blocks records one end-to-end cycle delta `(clock64_end - clock64_start) / T` around the full
  `T`-tick loop. Capture cost is the `max` across the 38 blocks (the wall bottleneck; block median
  is also reported). Share `s_rec = (cycles_EVERY - cycles_END) / cycles_EVERY`.
- **Control:** bit-equality of final `psi` and the final `|psi|^2` record row (excluding `clk`)
  across `EVERY_TICK`, `SPARSE_50`, and `END_ONLY`. Control FAILS if any `f64` bit differs.
- **Prediction and derivation:** `DIAL_FIRST.md` measured plain tick `12,347` cycles at `C = 16`
  and `37,565` at `C = 64`, with extra-step cost `0.81` (`C = 16`) and `0.675` (`C = 64`). Because
  an extra step skips both exchange and record, `s_rec` is bounded above by `19 %` (`C = 16`) and
  `32.5 %` (`C = 64`) and grows with `C` (`O(C)` global stores vs `O(1)` exchange). Prediction:
  `s_rec` in `5 %..20 %` (`B-MID`) at `C = 16` and `> 20 %` (`B-HIGH`) at `C = 64`.

### S3. Candidate 3 — Launch batching
- **Instruments (host pinned to E-core `16`, `2` warmups per process, `R = 9` captures of `20` calls each):**
  1. `holon-gpu` `fold` (`engine/crates/holon-gpu/src/gpu.rs`, `GpuBatch::fold_timed`): measures
     CUDA event kernel time (`t_kern`) vs host wall clock (`t_wall`, launch + D2H block partials +
     host lane sum) at `n = 16, k = 8` and `B in {256, 1024, 8192, 65536, 262144}`.
     Share: `s_rt = (t_wall - t_kern) / t_wall`.
  2. `holon-gpu` `vec` (`engine/crates/holon-gpu/src/vecspace.rs`, `kernels/vec.cu`): at vector
     lengths `N in {1024, 16384, 262144, 1048576}`, measures:
     - `dot` (includes `memcpy_dtoh` of block partials per call): `s_rt = (t_wall - t_kern) / t_wall`.
     - `axpy` in two modes: (i) **per-call synced** (`stream.synchronize()` per call) and (ii)
       **async-pipelined** (20 launches then one `stream.synchronize()`): `s_rt = (t_wall - t_kern) / t_wall`.
  3. XG6 / PRICE-FORM-2 launch-split benchmark: splits a fixed batch of `8,192` double-precision
     records (matching L2GPU's saturated batch size in `L2GPU_NATIVE_RESULTS.md`, `64eeaaea`,
     running a deterministic `fmad=false` matrix-chain kernel matching P's ~13.7 ms / 8,192 work)
     across exact divisors `L in {1, 2, 4, 16}` launches, measured both **async-pipelined** on one
     stream and **per-launch synced**. Share: `s_launch(L) = (T_wall(L) - T_wall(1)) / T_wall(L)`.
- **Controls:**
  - `fold`: `Cyc` output is bit-identical across launch shapes (`block = 64, 256`). FAILS if any
    limb differs.
  - `vec dot`: within-device bit-identical across repeated calls, and agrees with sequential CPU
    `f64` dot within derived IEEE-754 bound `<= N * 2^-52 * ||x||_2 * ||y||_2`. FAILS otherwise.
  - `vec axpy`: bit-identical to CPU `-C target-feature=-fma` reference (`0` differing bits). FAILS
    if `diffs > 0`.
  - XG6 launch-split: all `8,192` output doubles bit-identical across `L in {1, 2, 4, 16}`. FAILS
    if `diffs > 0`.
- **Prediction and derivation:** CUDA launch + small D2H sync takes `~20 to 60 us`.
  - `fold`: `B = 256..1,024` has `t_kern < 20 us` -> `s_rt > 50 %` (`B-HIGH`); `B = 262,144` has
    `t_kern ~ 0.5..2 ms` -> `B-LOW` or `B-MID`.
  - `vec dot`: `s_rt > 20 %` (`B-HIGH`) at all `N` up to `1,048,576` due to per-call D2H sync.
  - `vec axpy`: per-call synced `s_rt > 20 %` (`B-HIGH`) at `N <= 262,144`; async-pipelined `s_rt`
    falls to `B-LOW` (`< 5 %`) at `N = 1,048,576`.
  - XG6 / PRICE-FORM-2 (`8,192` points, `~13.7 ms`): `s_launch(4)` and `s_launch(16)` are `< 5 %`
    (`B-LOW`).

### S4. Candidate 4 — The driven walk where it is the thing wanted (`m`-tick slab)
- **Form:** Different answer by design (`Drive.lean::mTickEquiv`, `m_tick_slab_perm`).
- **Specification (identical on CPU and GPU):** 1D two-component walk (`u, d` in `f64` real/imag,
  `z = 1`, coin angle `theta = pi/4` with host-precomputed `c = cos(theta)`, `s = sin(theta)` passed
  as `f64` bits), non-uniform localized Gaussian packet `psi_0` normalized so `|sum |psi_0|^2 - 1| <= 1e-15`,
  rings of `n = 512` and `n = 4096` sites, `m in {1, 2, 3, 4}`, slab fractions `f in {0.25, 0.50, 1.00}`
  where `[a, b) = [0, floor(f * n))` with reflecting walls at `a` and `b` for the `m - 1` inner
  slab steps (`f = 1.00` has reflecting walls at `0` and `n`, matching `mTickEquiv`).
- **Instruments:**
  1. **CPU line referee (`S4a`)** (Rust example in `holon-closure`, compiled with `-C target-feature=-fma`,
     1 thread pinned to E-core `16`, recording both `CLOCK_THREAD_CPUTIME_ID` and wall clock):
     `2` warmups per process, `R = 9` captures of `200` outer ticks.
  2. **GPU line kernel (`S4b`)** (standalone CUDA harness `workloads_mtick_line`, `-O3 -arch=sm_89 -fmad=false`,
     global-memory line buffers at both `n = 512` and `n = 4096`, `B = 256` independent lines in
     parallel, host pinned to E-core `16`): `2` warmups per process, `R = 9` captures of `200` outer
     ticks, measured in two launch modes:
     - **fused** (`U_m` executed inside one outer-tick kernel launch): `c_extra_fused = (T_fused(m) - T(1)) / ((m - 1) * T(1))`
     - **separate** (`1` full launch + `m - 1` slab launches per outer tick): `c_extra_sep = (T_sep(m) - T(1)) / ((m - 1) * T(1))`
- **Controls:** (i) bijection check (`0` holes, `0` clashes) on the discrete site map for all
  `(n, f, m)`; (ii) norm conservation `|sum |psi_T|^2 - sum |psi_0|^2| <= 1e-12` (derived: `800`
  steps × `4` ops/step × `2^-52` ≈ `7.1e-13`, rounded up to `1e-12`); (iii) bit-equality (`0`
  differing bits) between GPU fused, GPU separate, and CPU `-C target-feature=-fma` referee. Control
  FAILS if any check fails.
- **Prediction and derivation:** At `f < 1`, each extra step updates only `f` of the ring, so
  `c_extra ~ f` (`~0.25` at `f = 0.25`, `~0.50` at `f = 0.50`). At `f = 1.00`, `c_extra_fused`
  skips outer launch/record overhead and approaches `1 - s_launch_rec`; `c_extra_sep` pays full
  launch overhead (`~1.00`).
- **Branches for S4 (evaluated independently on every `(device, launch_mode, n, m)` row at `f = 1.00`,
  derived from `G3`'s `15 %` stability band around the chip's `C = 16` value `0.81`, i.e. `0.81 +/- 0.12`;
  direct comparison to `C = 64`'s `0.675` is also reported):**
  - `B4-CHEAPER`: `c_extra < 0.69`
  - `B4-MATCH`: `0.69 <= c_extra <= 0.93`
  - `B4-DEARER`: `c_extra > 0.93`

### S5. Candidate 5 — The water and atom runs (`holon-render::Sim::compute_forces`)
- **Form:** Approximation (r-RESPA fast/slow force splitting, Tuckerman, Berne and Martyna 1992 —
  cited from memory until opened; different trajectory with energy-drift error to stake). The
  measurement here is a bit-identical timing breakdown of `Sim::compute_forces()`.
- **Instrument:** pure additive timing method `Sim::compute_forces_timed` in `engine/crates/holon-render/src/sim.rs`
  (unpinned; `Sim::compute_forces()` untouched) called by `engine/crates/holon-render/examples/workloads_md_split.rs`
  (read only from git in this worktree). Two neutral water scenes using `holon-render`'s own
  tabulated pair + 3-body + far-pair sectors:
  - Small box: `12` atoms (`4 O + 8 H`, `34.6 x 20.8` bohr, matching `waterquench.rs` seed `0x5341_5421`).
  - Medium box: `192` atoms (`64 H2O` molecules on a deterministic `4 x 4 x 4` cubic lattice in a
    3D periodic box of side `23.5` bohr with fixed seed `0x574C_0192` jitter `0.15` bohr, matching
    liquid water density `~1.0 g/cm^3`).
- **Timing method:** `1` thread pinned to E-core `16` (`CLOCK_THREAD_CPUTIME_ID` + wall clock) and
  `4` threads (`holon-md` `WorkerPool` where applicable) pinned to E-cores `16–19`; `2` warmup
  batches per process, `R = 9` captures of `500` force evaluations (with `rebuild_neighbours()`
  called every step, matching `Sim::compute_forces()` verbatim). To prevent per-call `Instant::now()`
  overhead from inflating microsecond-scale stages at 12 atoms, each stage is timed over a `500`-eval
  batch on the same configuration (verifying timer floor `< 1 %` and `sum(stages) / t_total <= 1.05`):
  1. `t_nb`: `rebuild_neighbours()`
  2. `t_pair`: `accumulate_pairs()` (fast short-range pair forces)
  3. `t_3body`: `accumulate_three_body()` (intermediate/slow 3-body forces)
  4. `t_far`: `accumulate_far()` (slow long-range B2 far-pair forces)
  5. `t_other`: `accumulate_many_body() + accumulate_field() + accumulate_seam()` (slow higher-order/field/seam; if inactive, `0` and exempted from `G3`/`G5`)
  Slow-force share `s_slow = (t_3body + t_far + t_nb + t_other) / t_total`, and `s_far = t_far / t_total`
  reported separately.
- **Control:** total force vector from `compute_forces_timed()` matches `compute_forces()`
  bit-for-bit (`0` differing bits), and active work counts (`pairs_eval > 0`, `triples_eval > 0`,
  `far_eval > 0` on 192-atom box; at 12 atoms `far_eval == 0` is explicitly exempted if all pairs
  lie within the short cutoff). Control FAILS if any force bit differs or any active sector does
  zero work.
- **Prediction and derivation:** At 12 atoms, `s_slow` in `20 %..80 %` (`B-HIGH`). At 192 atoms
  (3D liquid box, `O(N * z^2)` triples + `O(N^2)` far pairs vs `O(N * z)` short pairs), `s_slow > 50 %`
  (`B-HIGH`).

### S6. Candidate 6 — Other engine workloads found, and non-candidates
- **6a. `holon-gpu::mps_blocks::GpuTwoSite`** (`engine/crates/holon-gpu/src/mps_blocks.rs:115-155`):
  every matvec executes `memcpy_htod(psi)` + 4 separate kernel launches (`q8_stage1..4`) +
  `memcpy_dtoh(H*psi)`. Measure at two `CompactPlan` bond dimensions (`D = 16` and `D = 64`),
  `2` warmups per process, `R = 9` captures of `20` matvecs, host pinned to E-core `16`.
  Share: `s_xfer_launch = (t_wall - t_kern_4stages) / t_wall` where `t_kern_4stages` is the sum of
  CUDA event times of `q8_stage1..4`. Control: GPU `H*psi` matches host `CompactPlan` reference
  bit-for-bit (`0` differing bits); FAILS if `diffs > 0`. Prediction: `B-HIGH` (`> 20 %`) at
  `D = 16`, `B-MID` or `B-HIGH` at `D = 64`.
- **6b. `holon-gpu::lanes::GpuLanes`** (`engine/crates/holon-gpu/src/lanes.rs:206-211`):
  host-driven `apply` executes `memcpy_htod` + 1 launch + `memcpy_dtoh` per matvec, whereas
  `apply_device` keeps vectors resident on GPU. Measure at `dim = 4,096` and `dim = 65,536`,
  `2` warmups per process, `R = 9` captures of `20` matvecs, host pinned to E-core `16`.
  Share: `s_xfer_launch = (t_host_apply - t_device_apply) / t_host_apply`. Control: host-driven
  `apply` and device-resident `apply_device` (downloaded once at end) are bit-identical (`0`
  differing bits); FAILS if `diffs > 0`. Prediction: `B-HIGH` (`> 20 %`) at `dim = 4,096`, `B-MID`
  at `dim = 65,536`.
- **6c. `holon-mesh::Mesh`** (`engine/crates/holon-mesh/src/mesh.rs:59-103`):
  already implements multi-step halo batching (`colours_per_exchange = n`, halo depth `n * r`,
  bit-identical against `Reference`). Measure at two 2D grid sizes (`32 x 32` and `128 x 128`,
  4 shards, 4 threads pinned to E-cores `16–19`, `2` warmups per process, `R = 9` captures of
  `24` colour sweeps) for `n in {1, 2, 4}`. Share: `s_halo_mesh = (T(n=1) - T(n=4)) / T(n=1)`
  (total savings from reducing halo exchange + barrier frequency by 4x; sequential vs threaded
  barrier breakdown also reported). Control: `compare_to_reference` returns `Ok(Ok(()))` (`0`
  differing bits) at all `n in {1, 2, 4}`; FAILS on any disagreement. Prediction: `B-MID`
  (`5 %..20 %`) at `32 x 32`, falling at `128 x 128`.
- **Explicit non-candidates (and why):**
  - **`holon::mesh::fold_amplitude`** (`engine/crates/holon/src/mesh.rs`): stabilizer branches are
    independent with zero per-step neighbour exchange; only a single final sum occurs.
  - **Two-thing contact across a shard cut every frame** (`ciris-sim-core/src/impact.rs`,
    `holon-sandbox/src/sim.rs`): two bodies exchanging impulse across the boundary every frame
    cannot skip the boundary exchange without altering the contact dynamics.
  - **S1X per-record kernels (`sxm.cu`, `sxw.cu`, `sxd.cu`)**: each thread evolves an independent
    record with zero inter-thread exchange; only launch batching (`S3`) applies, not halo expansion.

## 4. Gates

Every gate must print GREEN before staked timing reads are scored in `WORKLOADS1_RESULTS.md`.

- **G1 (bit-identity of same-answer controls):** EXACT (`0` differing bits) for: `S1` (`S = 1` vs
  `S = 4` plane digests); `S2` (`EVERY_TICK` / `SPARSE_50` / `END_ONLY` final `psi` and `|psi|^2`
  row, excluding `clk`); `S3` (`fold` across shapes, `vec axpy` vs CPU `-fma`, XG6 `L = 1, 2, 4, 16`,
  and `vec dot` within derived `<= N * 2^-52 * ||x||_2 * ||y||_2` + exact within-device repeat);
  `S5` (`compute_forces_timed` vs `compute_forces`); `S6a` (`GpuTwoSite` vs host `CompactPlan`);
  `S6b` (`apply` vs `apply_device`); `S6c` (`Mesh` vs `Reference` at `n = 1, 2, 4`). Fails if any
  check exceeds its criterion (`diffs > 0` or `dot` error above bound).
- **G2 (driven-walk bijection, unitarity, and bit match in S4):** discrete site map has `0` holes
  and `0` clashes; `|sum |psi_T|^2 - sum |psi_0|^2| <= 1e-12` for all `m in {1, 2, 3, 4}`; EXACT
  (`0` differing bits) between GPU fused, GPU separate, and CPU `-C target-feature=-fma` referee.
  Fails if holes/clashes `> 0`, norm drift `> 1e-12`, or `diffs > 0`.
- **G3 (timing-harness accuracy and stability):** across `R = 9` captures, `IQR / median <= 0.15`
  (`15 %`) for every positive-work primary component (`t_work`, `t_halo` at `S = 4`, `t_ckpt`,
  `t_wall` in `S1`; `cycles_EVERY`, `cycles_END` in `S2`; `t_kern`, `t_wall` in `S3`, `S4`, `S6a`,
  `S6b`; `t_pair`, `t_3body`, `t_nb`, `t_total` in `S5`; `T(n)` in `S6c`; excluding `t_halo = 0` at
  `S = 1` and inactive zero sectors in `S5`), `median > 0`, `sum(component_medians) <= 1.05 * total_median`,
  and for 1-thread CPU captures `t_wall / t_cpu <= 1.15`. Fails (row marked `VOID`, never scored) if
  `IQR / median > 0.15` after one quiet-load retry, or if `median <= 0`, sum ratio `> 1.05`, or
  `t_wall / t_cpu > 1.15`.
- **G4 (thermal, throttle, and lock compliance on GPU):** every GPU capture runs inside
  `gpu_run.fixed.sh` (sha256 `be3d0ddad19c0f4f09588813c6a249629f993741ee2319d9c10f184c3fa636c2`),
  starts at `<= 70 C` with `0` other compute processes, records peak temperature `< 83 C`, and has
  `0x0` thermal/power throttle flags (`0xEC` mask). Fails (requiring retry) if peak temperature
  `>= 83 C`, another compute process was present, or any `0xEC` throttle bit is nonzero.
- **G5 (non-vacuous work counts):** every capture logs nonzero active work counts (`cells > 0`,
  `ticks > 0`, `pairs > 0`, etc.; inactive sectors explicitly noted in `S5` exempted) and nonzero
  output checksum. Fails if any active work count equals `0` or checksum is all-zero.
- **G6 (timing-plant conviction):** every planted delay in section 5 (`P1`, `P3`, `P4`, `P5`)
  shifts its target sector time or cycles by at least `50 %` of the planted delay size while
  leaving the unplanted control sector invariant within `10 %`. Fails if any plant misses its
  conviction threshold or perturbs its control sector by more than `10 %`.
- **G7 (halo-depth plant conviction):** shrinking the halo by `1` cell/plane below the cone bound
  (`h - 1`) in `S1` (`P2`) and `S6c` (`P6`) produces nonzero bit differences (`diffs >= 1`) against
  the unsharded reference. Fails if `diffs == 0`.

## 5. Plants (`plants:`)

Each plant names its carrier, the sector the plant acts on, and the failing outcome.

- **P1 (S1 halo-delay plant):**
  - *Carrier:* `workloads_box_halo` at `n = 64`, `S = 4`, repeating the halo-copy kernel `10x`
    (`--plant-halo-delay 10`).
  - *Sector the plant acts on:* nonzero in `t_halo` (halo refresh time), leaving `t_work` unchanged
    within `10 %` and plane digests bit-identical.
  - *Conviction / failure:* G6 passes if `t_halo_planted >= 5.0 * t_halo_clean` and
    `|t_work_planted - t_work_clean| / t_work_clean <= 0.10`; FAILS if `t_halo_planted < 5.0 * t_halo_clean`
    or `t_work` shifts by more than `10 %`.
- **P2 (S1 `h - 1` halo-depth bit plant):**
  - *Carrier:* `workloads_box_halo` at `n = 64`, `S = 4`, copying only `h = z - 1 = 1` halo plane
    instead of `2` before `S_2(2)` (`--plant-halo-depth 1`).
  - *Sector the plant acts on:* nonzero in plane-digest bit differences (`diffs >= 1`) against `S = 1`.
  - *Conviction / failure:* G7 passes if `diffs >= 1`; FAILS if `diffs == 0`.
- **P3 (S2 record-delay plant):**
  - *Carrier:* `workloads_record_cadence` at `C = 16`, writing `5` distinct volatile strided slots
    per cell per tick in `EVERY_TICK` (`-DPLANT_REC_DELAY=5`, preventing `-O3` dead-store elimination).
  - *Sector the plant acts on:* nonzero in `cycles_EVERY - cycles_END`, while `cycles_END` is
    unchanged within `10 %`.
  - *Conviction / failure:* G6 passes if `cycles_EVERY_clean - cycles_END > 0`,
    `(cycles_EVERY_planted - cycles_END) >= 2.5 * (cycles_EVERY_clean - cycles_END)`, and
    `|cycles_END_planted - cycles_END_clean| / cycles_END_clean <= 0.10`; FAILS otherwise.
- **P4 (S3 launch-delay plant):**
  - *Carrier:* `holon-gpu` `fold` timing harness at `B = 8,192`, inserting a `500 us` host sleep
    per call within the launch wrapper (`--plant-rt-delay-us 500`).
  - *Sector the plant acts on:* nonzero in `t_wall - t_kern` (round-trip time), leaving `t_kern`
    unchanged within `10 %`.
  - *Conviction / failure:* G6 passes if `(t_wall_planted - t_kern_planted) - (t_wall_clean - t_kern_clean) >= 250 us`
    and `|t_kern_planted - t_kern_clean| / t_kern_clean <= 0.10`; FAILS otherwise.
- **P5 (S5 slow-force delay plant):**
  - *Carrier:* `workloads_md_split` at `12` atoms, evaluating `accumulate_three_body()` `5x` per
    step in timing-only plant mode (`--plant-3body-repeat 5`).
  - *Sector the plant acts on:* nonzero in `t_3body`, leaving `t_pair` unchanged within `10 %`.
  - *Conviction / failure:* G6 passes if `t_3body_planted >= 2.5 * t_3body_clean` and
    `|t_pair_planted - t_pair_clean| / t_pair_clean <= 0.10`; FAILS otherwise.
- **P6 (S6c `h - 1` halo-depth bit plant):**
  - *Carrier:* `holon-mesh` at `32 x 32`, `4` shards, `n = 2`, with `Mutation::HaloOneShallowerThanHorizon`
    (`h = n * r - 1 = 1` instead of `2`).
  - *Sector the plant acts on:* nonzero in cell/energy bit differences (`diffs >= 1`) against
    `Reference`.
  - *Conviction / failure:* G7 passes if `compare_to_reference` returns `Ok(Err(_))` (`diffs >= 1`);
    FAILS if `diffs == 0`.
- **P7 (S4 reflecting-wall bijection plant):**
  - *Carrier:* `workloads_mtick_line` at `n = 512`, `f = 0.50`, `m = 2`, dropping the spin-flip
    reflection at the right wall `b - 1` (`--plant-no-reflect`).
  - *Sector the plant acts on:* nonzero in bijection holes/clashes and norm drift (`> 1e-12`).
  - *Conviction / failure:* G2 passes conviction if `holes + clashes >= 1` and norm drift `> 1e-12`;
    FAILS if `holes + clashes == 0` or norm drift `<= 1e-12`.

## 6. Resource and build rules

- Builds use `CARGO_TARGET_DIR=/home/emoore/CIRISHolon/.claude/tgt-array`, `CARGO_BUILD_JOBS=4`,
  `CARGO_INCREMENTAL=0`, `RUSTC_WRAPPER=`, through `~/.local/bin/grace-sched`.
- Disk floor: `df -h /` checked before every build; stop at `31 GB` free.
- CPU runs bounded to at most `4` threads, pinned to E-cores `16` or `16–19`.
- GPU runs only through the thermal-guarded runner `gpu_run.fixed.sh` (full sha256
  `be3d0ddad19c0f4f09588813c6a249629f993741ee2319d9c10f184c3fa636c2`; one short job at a time,
  start `<= 70 C`, `0` other compute apps). No RIPPLES-1 long staked reads are touched.
- No Python scripts committed to the repository; harnesses are Rust examples, CUDA `.cu`, or Node/bash.
