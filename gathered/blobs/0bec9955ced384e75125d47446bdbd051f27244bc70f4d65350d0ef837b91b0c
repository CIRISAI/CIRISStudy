# land/all-2026-12-18: the landing notes

Branch `land/all-2026-12-18` in /Users/macmini/CIRISHolon-wt/land-all-a, cut from land/all-a at 44ebb6c8 (wave A),
committed locally only: nothing pushed, no PR opened, nothing merged to main. Against main (fd430a56): 2,724 files
changed. Against 44ebb6c8: 1,159 files. Every merge and commit message ends with the two trailer lines.

Scratch: /private/tmp/claude-501/s/948155736116/scratchpad/land-all/ (gate logs in `gates/`, tests in `tests/`).
Build tools: wasm-tools 1.264.0 (hand9k-target's, linked into the scratchpad's `bin/`) and a `realpath -m` stand-in.
Cargo ran with RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/macmini/CIRISHolon-wt/land-all-a-target CARGO_BUILD_JOBS=2
CARGO_INCREMENTAL=0 under nice -n 19. The disk stayed at or above 5.8 GB free (floor 5 GB).

## The commits, in order (first parent)

| commit | what | files | conflicts |
|---|---|---|---|
| d0568cd5 | Merge land/all-b (6a6ff015), wave B's 30 merges | 1021 | 36 |
| 4514928e | Merge land/hand8 (a86ed51f), HAND-8's landing B1 | 25 | 7 |
| ccdae4f0 | conformance/unify/hand8_runs/REPLAY_MAC.md, byte for byte from /Users/macmini/hand8-recert-runs/ | 1 | - |
| fbf764b1 | Merge land/record-merged (268f17ac), record only; its tree is main's | 0 | 0 |
| 73ec29d0 | Merge tools/bank-macos (6253aacd), tools/bank_worktrees.sh | 1 | 0 |
| 6b808ecc | Merge docs/f10-audit (f64be9d5), END_TO_END_AUDIT_M4.md | 1 | 0 |
| fa190afc | Merge hand1/hand9-kernels at e51ae414 (the lead's ruling) | 17 | 0 |
| c1d0ccf3 | Merge hand1/carrier1-stake (1fff8951) | 2 | 0 |
| 421e37c8 | Merge hand1/carrier1-run (0727a166) | 52 | 3 |
| 7d4ee048 | kernel/d1's work in progress to wip/kernel-d1/; f0_tensorx.wat to src_first_heat3/ | moves | - |
| 080e6681 | Lane D-W as its own module: src_dw/, kernel_dw.wasm 4134a5bc | - | - |
| 53e4faca | GW and B2X joined into the one kernel: kernel.wasm ce5ead1d | - | - |
| 32a631be | docs/frame: the dial's box cites SIXTEEN-FORCED-1 | 1 | - |
| 6bfa32f0 | The 135 paper drafts of 2026-12-07 to archive/2026-12-07-paper-drafts/ | 135 moves | - |
| c37b3088 | DL2-WASH-1's lane W2 amendment renumbered 4 to 6 | 11 | - |
| 9c3689e4 | build_h9.sh builds from src_fork499/ | 1 | - |

### Conflicts and their resolutions

d0568cd5, land/all-b:
- 33 in engine/kernel, all first parent's (land/all-a's joined kernel, 1786 pages): kernel.wasm; src/00_memory.wat
  (500 against 1786, and the $HEADL2 block); the page-count hunks of gate.mjs, gate1r, gate2, gate3, gate3n, gate3p,
  gate4, gatec, gated, gatel1, gatel2, gatel2j, gater, gatets, gatex, plants1r, plants4, plantsr, plantsts, plantsx,
  gate_s1x/{mr1_run.mjs, plantsk.mjs, xk0.sh, xr4.sh}; the kernel.wasm line of pins{1r,2,3,3p,4,l1}.sha256
  (35fa0825 kept against fcb2b1be; both stale); gpu/build_hand1.sh (same bytes; mode 100644 kept against 100755).
- holon-closure/src/lib.rs: mod lines unioned (read, read_tests).
- holon-kernel-ref/src/lib.rs: unioned, each module once; acuity, d1, draw, x2 added; the first parent's cfg lines
  kept for beat2, cell, cell_on, words_pins_a2/a3.
- holon-kernel-ref/examples/gater_ref.rs: first parent's (the five calls refused by name); the branch's single arm
  is `land/all-b:engine/crates/holon-kernel-ref/examples/gater_ref.rs`.
- Fixed after the auto-merge: the two lines have six merge bases, and git's virtual base let wave B's copy of
  engine/kernel/pins.sha256 (main's kernel line 6a7a9701) replace land/all-a's (6fe2bdea) with no conflict. Restored
  to the first parent's. Every other auto-merged path was audited by blob against fd430a56: 60 take the branch's
  text, 8 extend land/all-a's line, 4 are blends (Cargo.toml, Cargo.lock, two lib.rs mod lists).
- Cargo.lock: first parent's, then cargo metadata (+8 lines, vendor/trace_engine).

4514928e, land/hand8:
- HAND8_RESULTS.md (record): the branch's whole; the parent copy is the first parent's blob 4a4cb952 and only the
  branch changed it after.
- build_h8.sh: the branch's (builds from src_fork499/).
- holon-kernel-ref/src/{hand5.rs, h5e.rs}, holon-unify/src/{hand6.rs, hand6_jet.rs}: first parent's (HAND-9 extended
  HAND-8's files; the branch's text is the earlier state). Branch copies: `land/hand8:<path>`.
- examples/hand6_checks.rs: combined, the first parent's K9..K11 arm plus the branch's corners and cornerprobe.
- lib.rs mod lines: first parent's; a duplicate `pub mod beat2;` that git auto-merged was removed.

421e37c8, hand1/carrier1-run:
- kr1ref.rs: the branch's (the first parent's plus the `fresh` plant).
- walkx/mod.rs: first parent's (it declares `tensor`); `hand1/carrier1-run:<path>` listed.
- holon-kernel-ref/src/lib.rs: first parent's. A duplicate `pub mod one_read;` auto-merged into holon-closure's
  lib.rs was removed.

### Held back

- hand1/hand9-kernels past e51ae414 (the branch is at 828f5808): later commits land in a later PR (the lead's ruling).
- gater_ref.rs's branch arm, walkx/mod.rs's branch copy, HAND-8's earlier hand5/h5e/hand6/hand6_jet texts: listed above.
- Root documents: none held back. Against fd430a56, GANTT.md is the only top-level .md (or papers/README.md) that differs.

## The kernel

The principle (research lead): the kernel models the dynamics; the latest is merged, and the kernel follows what is
proven so far.

- kernel.wasm = ce5ead1d0b121d3c5351a825c99e1a3970541ad2377969e153b81969bdf657d8, 279,697 bytes, 0 imports, 1786
  pages. It rebuilds byte for byte from src/ (build.sh). The previous kernel 9c0fd57e rebuilds byte for byte from
  44ebb6c8's src/.
- Page map: L2 497-498; S1X lane M from 499; lane R 508 on; TS 525-909; lanes C and D 910-949; GW 1078-1205; lane W
  1206-1783; B2X 1784; HAND-1 1785.
- Joined in 53e4faca:
  - GW (SPEC_GOLDWORM) at pages 1078-1205. g0_goldworm.wat and 00_memory_gw.wat are byte-identical to goldworm
    ee8e3fba. $HEADGW = 0x4360000 goes in 00_memory.wat with goldworm's comment lines.
  - B2X at page 1784: c0_x2.wat, byte-identical to b2x 487de2db (the lead's ruling).
  - Page lines move to 1786 in gategw.mjs, gate_gw/gw4.mjs, gate_gw/step3_join.sh (comment), plantsgw.mjs,
    gatex2_xg0.sh and plantsx2.mjs.
- D-W is its own module (080e6681, the lead's ruling):
  - src_dw/ holds all 32 fragments of ripples-reads 976ff8db, and build_dw.sh builds kernel_dw.wasm = 4134a5bc
    (cmp equal).
  - d9_doublex.wat leaves src/.
  - Path edits: gatedw.mjs and ripples3_run.mjs default to kernel_dw.wasm; plantsdw.sh copies src_dw/.
  - On kernel_dw.wasm: XW1 GREEN; plants XW-P1, P2, P3a, P3b each caught.
- Moved out of src/ (7d4ee048), since build.sh compiles every file there:
  - kernel/d1's b8_draw, b9_acuity, ba_table_acu and c8_scene_d1 go to wip/kernel-d1/ with a README.
  - FIRST-HEAT-3's f0_tensorx.wat goes to src_first_heat3/ with a README.
  - Path edits: pinsdraw.sha256's b8 line; pinacu.rs and acuity.rs.
- Every module rebuilds byte for byte from the landed tree:

  | module | builder | sha256 |
  |---|---|---|
  | kernel.wasm | build.sh src | ce5ead1d |
  | kernel_wc.wasm | build_wc.sh | 6fe2bdea |
  | kernel_dw.wasm | build_dw.sh | 4134a5bc |
  | gw.wasm (standalone) | build_gw.sh | 319939cf |
  | kernel_h5.wasm | build_h5.sh | 3cb5be4c |
  | kernel_h8.wasm | build_h8.sh | 91e5f2a6 |
  | kernel_h8e2.wasm | build_h5e.sh | 2e0149ed |
  | kernel_h8e.wasm | build_h5e.sh with 14f63d19's f0_h5e.wat | 46db2f11 |
  | kernel_h9.wasm | build_h9.sh (after 9c3689e4) | caac018a |
  | kernel_h9e.wasm | build_h5e.sh kernel_h9e.wasm h9e/f0_h9e.wat | e9f92e29 |

  9c3689e4: build_h9.sh read src/, which is now the joined kernel. It gets the path edit build_h8.sh has (src_fork499/).
- The forks of lanes W2 and W3 do not rebuild on the landed src/. fork_dl2/build.sh and fork_tf3/build.sh copy
  "every fragment of src/ but 00_memory.wat". The landed src/ is the 1786-page kernel and holds 00_memory_gw.wat, so
  both stop at `duplicate export name memory`. Copied onto cf66e5af's src/ (their base), the same scripts rebuild
  kernel_tf3.wasm e985b7f9 and kernel_dl2.wasm 48932bc1 byte for byte. Neither is changed here: fork_tf3/DIGESTS pins
  the base fragments by their `src/` paths. This is owed (see below).
- Pins: not re-pinned. The six pins*.sha256 kernel.wasm lines were stale before this landing.

## Checks on the landed tree

### The kernel's gates (on ce5ead1d)

The full suite ran from engine/kernel (logs in `gates/`):
- gatel1, gate, gate3, gate2, gate3n, gate4 and gate1r: green.
- gate_hand1 and gate_hand1_read: green.
- gatel2 and gatel2j: green.
- gatex, gater, gatec, gated and gatex2: green.
- gatew on freshly regenerated W tables: GATEW GREEN.
- gate3p: Q5 red, its recorded branch (b), from this Mac's libm. Q1 to Q4, Q6 and Q7 are true.
- GW: GW4 EXACT on kernel.wasm and on gw.wasm --standalone. gategw H-W and H-S: GW EXACT. GW3 hw2 and hs2: 16 of 16
  logits files equal pinsgw.sha256. plantsgw: every plant caught.
- B2X: plantsx2 7 of 7 convicted.
- XW4 and XG0: RED, the same on the base. Their reds:
  - pin1r and pin3p fail.
  - pins2/pins4 and src/91_table2.wat and 98_table4.wat regenerate with other bytes.
  - G1, G3, G5, G6, A1 and A2 differ against the regenerated pins.
  - pinsx, pinsrk, pinsd, pinsts and pinsw regenerate with other bytes. So do w_calls/w-solve.calls and, in XG0,
    pinsra.

  Control: the same regenerators were run on a scratch worktree of 44ebb6c8 (wave A, before any of this landing).
  - Every regenerated file is byte-equal to the landed tree's: pins2, pins4, pinsd, pinsrk, pinsts, pinsw, pinsx,
    pinsra, both tables and w-solve.calls.
  - XW4's red lines are the same, line for line (only the timing fields differ).
  So the reds are this Mac's (macOS libm), not the landing. The Linux run is owed. The run left the tracked files
  modified; they were restored to HEAD.
- Inside XW4 and XG0: XR1, XA5 and XK1 are green, and gatek, gatea and gatets are green (full).

### Translators (the lead's ruling: keep the split, change no file)

translate.mjs (b3c95bd7, lane W's) and translate_ts.mjs (9e7ee6ec, TS amendment 2's) were each run against its
branch's translator: `origin/kernel/lane-w:.../translate.mjs` and `origin/kernel/ts-tp17-amend2:.../translate.mjs`.
- Inputs:
  - The certified kernels in kernel/certified/: lane W 488faa8a, lanes C/D 60a46681, lane R 7a6214de and TS 06805289.
  - Then the landed kernel.wasm.
  - The root lists and flags its records use:
    - lane W: sxw_walk at --slot-bytes 0xC20000; sxw_lnk, sxw_solve and sxw_tail at 0x20000; both at slot base 0x4B60000.
    - lane C: sxc_rec, line, pairsum and chain.
    - lane D: sxd_rec.
    - lane M: the S1X default.
    - lane R: --slot, with and without sxr_kread_s.
    - TS: --ts on the walk roots and the TSG0 gate roots.
  - Every plant flag either translator knows: XP26, XR-P17, XR-P18, XR-P20, TP15, TP16, TP25, TP26, TP27.
- translate.mjs against lane-w's: 28 of 28 runs give sha256-equal .cuh and equal stdout.
- translate_ts.mjs against ts-tp17-amend2's: 28 of 28.
- The runs where both refused did so the same way. Lane M's g_atan root is absent from lane R's kernel. TS's tsx_
  probes are only in the TSG0 gate build. Both give the same error.

### Records, pins, archives, root documents

- conformance/: each of the 1,093 files added or changed against fd430a56 is byte-equal to a merged branch's tip.
  The one exception is the added REPLAY_MAC.md, a byte-for-byte copy. No landing commit edits a record.
- The archive gate: `shasum -a 256 -c SHA256SUMS` passes in all 56 archive folders, including the new
  2026-12-07-paper-drafts (135 lines).
- Root documents against fd430a56: only GANTT.md differs.
- holonc --check --vectors at the tip:
  - Exit 0. Of 76 declarations, 61 hold, 15 are pending and 0 fail.
  - Vectors: 167 files, 88 of 88 reasons expected, 0 failures. Conversion: 118 of 118 answer as before.
  - Row vectors: 12 files, 0 failures.

### Replays (each under 10 minutes)

- HAND-8, on kernel_h8.wasm with hand6_drive.mjs (7cf86080), at 4 threads: F3 b34, F5 b34 and F3 npp.
  - Every field equals the card's line (hand8_runs/f3, f5 *_p1.txt), except threads and secs.
- HAND-CARRIER-1 read 1: RESULT_HC1

### Cargo

- cargo check --workspace --all-targets: clean (warnings only, unused imports).
- cargo test --release --no-fail-fast, one crate at a time, on every crate changed since 44ebb6c8:

RESULT_TESTS

- wasm32: RESULT_WASM
- rungs_dump and holonc --ladder: RESULT_LADDER
- node ../docs/ladder/end_smoke.mjs: RESULT_SMOKE

## Other fixes made on the landing

- 32a631be, docs/frame/index.html: the dial's box read "not yet derived". It now reads "forced by the walk" and links
  SIXTEEN-FORCED-1 (conformance/omega/SIXTEEN_FORCED1_RESULTS.md).
  - Line 287's paragraph is main's text and is left as main's: "The rule that puts each particle at its own word is
    not yet derived."
- 6bfa32f0: wave B's 135 paper drafts move to archive/2026-12-07-paper-drafts/<their repo path>, each whole, with a
  SHA256SUMS. archive/README.md gains the section.
- c37b3088: the two "SPEC_S1X amendment 8, amendment 4" documents.
  - FILL-WRITE-1's builder keeps the number. DL2-WASH-1's lane W2 amendment lands as SPEC_S1X_AMEND8_A6.md, the next
    free number.
  - Its citations are fixed in non-pinned code and in amendment 5.
  - Left citing 4, as pinned or frozen: fork_dl2/g0_dl2walk.wat (in fork_tf3/DIGESTS), frozen crate 4's x_dl2.rs and
    the conformance records.
- Translator split: kept as found (translate.mjs, translate_ts.mjs; build_tsd.sh and tsg0.mjs call the latter).
- RIPPLES stays in. It carries no staked read; its reads/ folders hold raw outputs.

## Owed

1. The re-pin of the six pins*.sha256 kernel.wasm lines (pins1r, 2, 3, 3p, 4, l1), through Linux CI, on the lead's
   word.
   - They name 35fa0825; the kernel is ce5ead1d.
   - ci-gates' kernel step is red until then, on main as well.
2. The Linux run of XW4 and XG0, and of pin1r and pin3p. On this Mac they are red from libm alone (shown against
   44ebb6c8 above).
3. D-W re-placed off page 1785 into the joined kernel, with its re-certification.
4. Lanes W2 and W3's forks (fork_dl2, fork_tf3): a frozen base like src_fork499/.
   - cf66e5af's src/ rebuilds both byte for byte.
   - Their DIGESTS name `src/` paths, so the path change needs the lead's word.
5. kernel/d1's draw and acuity work (wip/kernel-d1/) is not joined.
   - ci-gates' kernel step runs pindraw, pinsdraw.sha256 and gatedraw.mjs, and those fail on a kernel with no draw
     buffer.
   - Also unjoined: plantsdraw.mjs and plantsd1.edits.mjs, which copy src/.
6. FIRST-HEAT-3's fh3t_gates.sh and fh3t_plants.sh build from that branch's src/ and stay bound to it.
7. Stale src/ paths in prose, left unedited:
   - holon-draw-ladder/src/story.rs:460 (src/f0_tensorx.wat)
   - holon-unify/src/ripples_dw.rs:2 (src/d9_doublex.wat)
   - standard/registry/cosmos.first_frame_shake.json, which is a pinned declaration
8. docs/frame line 287 (main's text, above).
9. gpu/build_hand1.sh's mode (100644 kept; the branch had 100755).
10. Lean checks owed from wave A: HeldRatio.lean, ReadEntropy.lean and CIRISHolon.lean's import list. No .lean file
    changed after 44ebb6c8.
11. Known test failures carried from waves A and B (holon-draw 4, holon-draw-ladder 1, holon-render 4, and
    holon-gauge4 and holon-matter where wave A listed them). Each comes from code that this landing did not change.
