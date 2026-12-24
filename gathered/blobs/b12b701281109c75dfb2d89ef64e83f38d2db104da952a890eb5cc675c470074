# holon-draw on the WGSL kernel: the migration plan

**Task.** The research lead's direction, 2026-12-18: "Holon-draw should be moved to using the new GPU kernel." This
file states what moves, what stays, the precision each part needs, how the pages load it (with a fallback where
WebGPU is absent), and the gates that certify the drawn output against today's. Nothing is rewritten here.

The kernel on WebGPU is `engine/kernel/SPEC_WGSL.md`, with its first certified unit in `engine/kernel/WGSL_RESULTS.md`.
binary64 is emulated in u32 WGSL (`engine/kernel/wgsl/f64e.wgsl`), and the shaders are translated from the
WebAssembly kernel instruction for instruction (`translate_wgsl.mjs`).

## 1. What holon-draw computes today, and where

| part | what it computes | where it runs | precision |
|---|---|---|---|
| the kernel tiers the pages load: `kernel.wasm` (S0's walk and marks; S1P's 3D walk for the ladder's cycled-beat scene), `kernel_ladder.wasm` (scenes 3, 4, 15), `kernel_copies.wasm` (scene 14) | the physics: walk steps, reads, totals; then the picture, as 52-byte mark records written into the kernel's own memory | CPU, WebAssembly in the page (`web/kernel.js`, `docs/ladder/tier.js`) | f64 state, every bit pinned (`checks/kernel_marks.mjs`, `kernel3d_copies.mjs`, the tier gates); the marks' fields are f32 from `f32.demote_f64` |
| `holon_draw.wasm`, `holon_draw_ladder.wasm`, `holon_draw_atoms.wasm` (Rust) | scene packing, picking, frame digests; the ladder's own Rust physics (`ciris-sim-core`, TIP3P) | CPU, WebAssembly | f32 records; f64 inside Rust |
| `web/draw.js` (WebGL 1/2) and `web/draw-webgpu.js` (WebGPU, "the same contract", used by no page yet) | instanced drawing of the records: quads, discs, glyphs, boxes, ribbons, lighting, shadows, screen batches | GPU | f32: `highp` for the field, screen distances and atlas coordinates; `mediump` lighting (`draw.js`'s precision note) |
| `text.js` | glyph atlases | canvas 2D, then GPU textures | 8-bit |
| `docs/holon-draw/fluid3d.js` | a 64³ fluid for the water cube | GPU, WebGL2 | f32 math, RGBA16F storage |

## 2. What moves, and what stays

**What moves: the kernel tiers' `init`/`frame`, and the marks they write.** These are hand-written WebAssembly
already certified bit for bit. They are exactly what the WGSL translator exists to carry. On a WebGPU page the frame
runs on the GPU and writes the same 52-byte records into a storage buffer. That buffer is created with usage
`STORAGE | VERTEX | COPY_SRC`, so `draw-webgpu.js` can draw it as a resident batch without a copy through script.

**What stays:**

- The drawing shaders, in f32 (section 3).
- The Rust packing and picking crates (`holon_draw*.wasm`). They are CPU work on small scenes and are not the
  kernel.
- The ladder's Rust physics. It is not a kernel tier. It moves only if it becomes one, by its own stake.
- `text.js`.
- `fluid3d.js`, an f32 visual with no certified bits.

## 3. The precision each part needs

| part | needs | why |
|---|---|---|
| the kernel's state and every value that feeds a mark | binary64, bit for bit (emulated, `f64e.wgsl`) | the marks are pinned by FNV-1a digests over their bytes, each frame (`kernel_marks.mjs` (a), (b)). One ulp of state can change an `f32.demote_f64` result, and then a digest. f32 hardware arithmetic changes the state at the first step. |
| the mark records | f32 fields from `f32.demote_f64` (round to nearest even), done on bits | the record is f32 by contract (`SPEC.md` section 7, `draw.js`'s THE RECORD) |
| the drawing | f32 | screen positions and colours that end as 8-bit pixels. The WebGL path already runs lighting at `mediump`. The WebGPU drawer is gated against WebGL by pixel statistics (`tools/webgpu_parity.py`), not by bits. |

## 4. How the pages load it, and the fallback

1. **The files.** Each tier's shader is built from its committed `.wasm` by `translate_wgsl.mjs`, and lands as
   `kernel_<tier>.wgsl` beside the `.wasm` it was translated from. Each `.wgsl` is pinned by sha256, as
   `pins*.sha256` pin the `.wasm`. Its first line names the sha256 of the `.wasm` it came from. The copy steps that
   put `kernel.wasm` into `docs/` (`pages.yml`, the atoms and ladder `build-web.sh`, holon-draw's `build-web.sh` for
   the CEWP dist) copy the `.wgsl` beside it. That changes `pages.yml` and the dist, which is the research lead's to
   approve.
2. **The loader.** `kernel.js` gains `loadKernelGPU(wasmSource, wgslSource, layout, device)`. It returns the same
   object as `loadKernel` (`exports`, `marks`, `decode`, `tile`), with `marks()` naming a `GPUBuffer` and a count.
   - It fetches both files and checks that the `.wgsl`'s named `.wasm` digest equals the bytes it was handed.
   - It instantiates the `.wasm` as well. The CPU instance answers the cheap scalar exports (`t`, `pick`) and is
     the fallback.
3. **The choice, per page, at load.** The page asks `navigator.gpu?.requestAdapter()`.
   - With an adapter, the page uses `draw-webgpu.js` with `loadKernelGPU`.
   - Without one, it uses today's path unchanged: `draw.js` (WebGL) with `loadKernel`. That covers Firefox and
     Safari without WebGPU, and headless SwiftShader, which exposes `navigator.gpu` but returns no adapter
     (`results/ATOMS_BEFORE_AFTER.md`).
   - A query flag (`?gpu=0` / `?gpu=1`) forces either path, for the gates.
4. **The count and the kinds.**
   - The kernel writes `mark_count` into its memory. The WebGPU path reads those 4 bytes back after each `frame`
     dispatch. The marks themselves never leave the GPU.
   - `draw-webgpu.js` takes a resident batch as one `GPUBuffer` today (usage `VERTEX | COPY_DST`) and splits
     records by kind on the CPU. For records that live on the GPU it gains a path that takes the kernel's buffer
     plus a per-kind index the kernel writes, so no record is read back.
   - Until that path exists, the first version reads the records back (601 × 52 bytes at most for S0) and draws them
     as `bytes`, as today.

## 5. The gates that certify the drawn output against today's

Each gate has a plant it must convict.

- **G-D-MARKS (the bytes).**
  - Over `SPEC.md` section 10's scripts (straight and zoom, coins 1.0 and 0.9) and each tier's own scripts, after
    every `frame`, the GPU's mark bytes and FNV-1a digest equal `kernel.wasm`'s. That is equal to
    `kernel_marks.mjs`'s pins: EXACT, in Node (Dawn) and in headless Chrome.
  - Plants: a `f64e.wgsl` plant (PA-TIE) must change a digest; `kernel_marks.mjs`'s own `--plant` (the kind byte of
    record 0) must be caught on the GPU path too.
- **G-D-SAME (the pixels from the two kernels).**
  - `draw-webgpu.js` draws each pinned frame twice: from the GPU kernel's marks and from the CPU kernel's marks. The
    canvases' bytes are equal, EXACT, because the drawer is the same, the records are the same bytes and the device
    is the same.
  - Plant: one record's `pos.x` changed by one f32 ulp on the GPU side; the canvases must differ.
- **G-D-PARITY (today's look).** `tools/webgpu_parity.py`'s existing bars, WebGPU against WebGL on the same records,
  apply unchanged, with its existing plants. The kernel's move changes no record, so it changes nothing this gate
  reads.
- **G-D-FALLBACK.**
  - With `?gpu=0`, and with WebGPU absent (headless SwiftShader), each page draws today's path. Its
    `kernel_marks.mjs` digests and `check_*.py` state digests are unchanged.
  - Plant: a loader that ignores the flag must turn this red.

## 6. The tasks, in order

1. **The memory map** (`SPEC_WGSL.md` section 6, item 3), as an amendment committed alone. A kernel instance's
   memory, the pages a tier touches (S0: 4 pages, 256 KB), is one storage buffer. Every load and store is
   translated against it, under the same guards as the CUDA lanes' maps. Gate: the translator's output on S0's
   `init`/`frame`/`digest` against `kernel.wasm`, with a planted store offset.
2. **`f32.demote_f64`, `f32.store` and `i32.trunc_f64_u`'s use in the marks** in `f64e.wgsl`, through G-W-ARITH
   with a plant (demote rounding ties away).
3. **S0 on the GPU:** `init`, `frame`, `digest` and `marks` translated, then G-D-MARKS.
   - Translated as written, a frame is one invocation walking 601 cells in order. That is correct, and it is serial.
     For S0's 601 cells the CPU is faster, since a dispatch costs more than the frame.
   - The speed comes from a native layout for the larger tiers (S1P's 3D walk, the ladder tiers): cells across
     invocations, sums kept in the kernel's order in one invocation, as `kernel/gpu/NATIVE.md` did for L2. Each
     native layout is staked on its own.
4. **`kernel.js`'s `loadKernelGPU`, and `draw-webgpu.js`'s GPU-resident batch.** Then G-D-SAME, G-D-PARITY and
   G-D-FALLBACK, on `docs/holon-draw/checks/kernel.html` first (no public page is touched).
5. **The ladder's tiers** (`kernel_ladder.wasm`, S1P through `kernel.wasm`, `kernel_copies.wasm`), each through
   G-D-MARKS on its own pins.
6. **The pages and the CEWP dist:** the copy steps, and WebGPU as the default where an adapter exists. These are
   outward-facing, and the research lead approves each one.

## 7. The small piece behind a flag: not taken now

The brief asked to move one small, self-contained piece behind a flag if it could be checked against its existing
tests without breaking the pages. None qualifies yet:

- Every kernel path holon-draw loads (S0's `frame`, S1P's walk, the ladder and copies tiers) reads and writes the
  kernel's memory. The translator refuses memory until task 1's amendment binds the map.
- The marks need `f32.demote_f64`, which is not in the certified library (task 2).
- The exact arm (`gpu/exact.wgsl`) is already WGSL, and is checked by `gpu/exact.html`.

Doing either of the first two now would change the contract after its freeze. Each comes first, as its own
amendment.
