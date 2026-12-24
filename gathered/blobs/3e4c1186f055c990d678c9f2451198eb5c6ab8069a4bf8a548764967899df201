# The kernel on WebGPU: results of the minimum viable unit

Contract: `SPEC_WGSL.md` (frozen at `2d070881`) and `SPEC_WGSL_AMEND1.md` (`90f469e5`). Run on 2026-12-18 on this
Mac: Apple M4 (10-core GPU, Metal 4), macOS 26.5.1. The host is Dawn in Node (npm `webgpu` 0.6.2, Node v26.3.0) and
headless Google Chrome 159.0.8154.108. The kernel is `kernel.wasm` `9c0fd57e…` (base `origin/land/tiers-b6`), built
by wasm-tools 1.263.0.

**S1X step 1 runs on WebGPU and returns the WebAssembly kernel's bits on every one of 20,971,520 arguments.**
binary64 is emulated in u32 arithmetic, and no float type appears in the shader. The same shader text gives the same
bits in Node and in Chrome. All three gates are GREEN, and every plant is convicted.

| gate | read | verdict |
|---|---|---|
| G-W-ARITH | 118,296,954 cases over 70 operations (every f64, i64 and i32 operation of section 1.2), each EXACT against WebAssembly in V8. `fma` (2,903,267 cases) is checked against exact BigInt arithmetic and against Rust `f64::mul_add` on the M4's CPU, and the two referees agree on every case. Every operation has ≥ 2^20 uniform random bit patterns (or pairs), plus the edges, ties, cancellation and over/underflow sets. | GREEN |
| G-W-ARITH plants | PA-TIE (add 43,436, sub 43,170, mul 952, div 41, fma 5,206, convert_i64_s 4,767 cases differ); PA-FTZ (49,271 / 101,086 / 101,188 / 95,195); PA-STICKY at `round_wide`'s jam (amendment 1: add 349, sub 368, mul 846, fma 1,011); PA-DIV 232,486; PA-SQRT 183,280; PA-ZERO 8,651 / 8,719; PA-NEAR 7,912; PA-FMA 347,385; PA-TRUNC 2 (the value −2^31 − 1 and its float neighbour); PA-I64 1,238,550; PA-SHIFT (shl 21,900, shr_u 21,841, shr_s 21,633); PA-CMP 1 (−0 < +0) | 12 of 12 CONVICTED |
| source gate | no `f16`, `f32` or `f64` token, no float literal, no float builtin in the 41,513-byte shader. The `f64e_` call counts equal the translator's instruction counts: add 26, sub 19, mul 41, div 5, sqrt 1, abs 2, neg 6, nearest 1, lt 7, ge 1 | GREEN |
| G-W-UNIT | `l1_sin`, `l1_cos`, `$atan`, `f64.sqrt`, `f64.div`, 2^22 arguments each. Each script's sha256 equals the CUDA run's (`ca3d79aa…`, `fe81df6b…`, `1363179e…`, `72d63a53…`). 0 arguments differ at workgroup 64 × 1,024 (grid-stride), at workgroup 256 × 127 (grid-stride), and at one invocation a record twice. The 10 kernel traps (NaN, ±inf, ±64 for sin and cos) set the flag. | GREEN |
| XP22-W, an `f64.mul` feeding an `f64.add` fused into `f64e_fma` | the source gate is RED (19 `f64e_fma` calls; 7 `f64e_add` calls against 26 adds), and 3,785 arguments differ (sin 1,814, cos 1,923, atan 48) | CAUGHT |
| XP26-W, `nearest` rounding half away | the source gate is RED (0 `f64e_nearest` calls against 1), and 10 arguments differ, all at half-integer `x · 2/π` (sin 8, cos 2). This is CUDA's XP26 count exactly. | CAUGHT |
| G-W-DET | (a) each of the three shapes run twice: one digest per function; (b) splits over 1, 2 and 5 dispatches: the same digest; (c) headless Chrome 159, given the identical shader text (sha256 `71842685…` in the page): every function's digest equals Node's | GREEN |
| G-W-DET plants | PD1 (lowest bit flipped at `local_invocation_id.x == 0`): 3 distinct digests across shapes and splits, while repeats of one shape stay equal. PD2 (slots from `atomicAdd`): a repeat differs on all 5 functions. PD3 (`L1_S1` one bit off in the page's shader): Chrome differs from Node on sin and cos. | 3 of 3 CONVICTED |

**The kernel is the CUDA certificate's.** `wgsl/kernel_same.mjs` rebuilds the gate build from the sources of
`1c10ce21`, whose `kernel.wasm` is `fcb2b1be…`. The result is `1ffaf3fd…`, byte for byte the gate build that
`S1X_RESULTS.md` step 1 names. The printed text of the six reached functions and of the 15 `L1_*` globals they read
is the same as in this base's gate build `447642632eb3bf6d…`. So the WGSL lane and the CUDA lane are certified on the
same functions, with the same scripts and the same plants.

**Throughput, measured beside the gates (it decides nothing).**

- The table gives points a second over 2^22 arguments.
- GPU: one invocation a record, the dispatch's wall time with the readback excluded.
- WebAssembly: V8, the gate build, on 1 thread and on 8 worker threads.

| function | GPU, emulated f64 | GPU with readback | WASM, 1 thread | WASM, 8 threads | GPU / 1 thread | GPU / 8 threads |
|---|---|---|---|---|---|---|
| `l1_sin` | 1.05e8 | 7.9e7 | 5.47e7 | 1.38e8 | 1.91 | 0.76 |
| `l1_cos` | 1.12e8 | 8.1e7 | 3.69e7 | 1.02e8 | 3.04 | 1.10 |
| `$atan` | 1.04e8 | 8.3e7 | 2.63e7 | 1.38e8 | 3.97 | 0.76 |
| `sqrt` | 3.43e8 | 1.80e8 | 7.16e7 | 2.59e8 | 4.79 | 1.32 |
| `div` | 4.31e8 | 1.61e8 | 9.13e7 | 1.24e8 | 4.72 | 3.49 |

On this M4, the emulated-f64 shader runs these leaves at 2 to 5 times one WebAssembly thread, and at 0.8 to 3.5
times all eight. The library has not been tuned yet: every add goes through the 128-bit path.

**Departures from the letter.**

- Amendment 1 moved PA-STICKY to `round_wide`'s jam, took `add` off PA-SHIFT, struck PA-CMP's G-W-UNIT note, and
  changed XP26-W's source gate to RED. It was committed alone, after a run at 1/64 of the random set sizes and
  before the certified runs.
- XP22-W fuses only an `f64.mul` that feeds an `f64.add` directly (19 sites). CUDA's `-fmad=true` also fused
  multiply-subtract (22 fused instructions, 40,043 differ). Both are caught.
- Chrome's adapter reports `device` and `description` as empty strings (Chrome withholds them). Its vendor and
  architecture, `apple` and `metal-3`, are the Node adapter's.
- The machine record has no temperature line. This Mac has no `nvidia-smi`, and `powermetrics` needs root.

**Records:** `wgsl/runs/arith/` (G-W-ARITH), `wgsl/runs/unit/` (G-W-UNIT, the shader `step1.wgsl`, `kernel_same.txt`),
`wgsl/runs/det/` (G-W-DET). The gates replay with:

```
PATH=<wasm-tools 1.263.0>:$PATH node gate_arith.mjs runs/arith --plants
node gate_unit_step1.mjs runs/unit
node gate_det.mjs runs/det
```

All three run from `engine/kernel/wgsl/` after `npm ci`, and `gate_arith.mjs` also needs `fma_ref` built with
`cargo build --release`.

**Owed, as tasks (`SPEC_WGSL.md` section 6):**

- wgpu in Rust (Naga) and mode N on a Vulkan machine;
- Safari's compiler, once `safaridriver` is enabled (the research lead's setting);
- lane M;
- the memory map (lanes R, C, D, W, TS);
- the instance units (L2, HAND-1, HAND-5, HAND-5 electron);
- the hand-written f64 units;
- the integer units;
- holon-draw (`engine/crates/holon-draw/WGSL_MIGRATION.md`).
