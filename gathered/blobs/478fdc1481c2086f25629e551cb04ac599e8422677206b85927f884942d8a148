# land/all-b: wave B merge notes

Worktree /Users/macmini/CIRISHolon-wt/land-all-b, branch land/all-b, from origin/main fd430a56. 30 merges, one merge
commit each (`git merge --no-ff`), then one commit that regenerates standard/rows/claims.json (6a6ff015). Nothing pushed.
Baseline holonc on main: 76 declarations; 61 hold, 15 pending, 0 fail; vectors 167 files, 0 failures.

## The merges

"first parent's" is main's line as merged so far (main fd430a56 plus the earlier merges). A branch version that was not
kept is at `<branch>:<path>`, and every one stays reachable from land/all-b as `<merge>^2:<path>`.

| # | branch (tip) | merge | files | conflicts and how each was resolved | root docs held back | crates left out |
|---|---|---|---|---|---|---|
| 1 | origin/scaffold/s5 (65e35171) | b6bc48ad | 2 | 11 kernel files (gate{,2,3,3n,4}.mjs, plants4.mjs, pins{2,3,4}.sha256, 00_memory.wat: the page count 486 to 489 and its digest, against main's 500): first parent's; kernel.wasm first parent's whole | none | none |
| 2 | origin/docs/frame-fivebits-dial (d6b8f30a) | e371749d | 1 | docs/frame/index.html: style and script additions, both kept; the paragraphs after the bits section, first parent's | none | none |
| 3 | origin/bandprice/dial1 (b5906b0f) | 1ed706fc | 10 | holon-unify src/lorentz3.rs: 4 hunks combined (the branch's weighted loop_core carrying main's wrapped-list body; both end sections); examples/lorentz3c_formula.rs: first parent's whole (the branch moved the evaluator to route_r.rs, main extended it in place) | none | none |
| 4 | origin/kernel/d1 (b18d21ba) | bc3b3dcf | 72 | kernel.wasm first parent's whole; 00_memory.wat first parent's whole (the branch's 550 pages and its DRAWBUF, ACU* and D1* region globals left out); gate{,1r,2,3,3n,3p,4,l1}.mjs and plants{1r,4}.mjs page counts first parent's; the kernel.wasm lines of pins{1r,2,3,3p,4,l1}.sha256 first parent's; holon-kernel-ref lib.rs mod lines united; holon-draw-ladder abi.rs both; scenes/frame/grid.rs first parent's; Cargo.lock first parent's, then cargo metadata | none | none |
| 5 | origin/wip/read1-instrument (89b17e9e) | d730ba17 | 10 | holon-closure lib.rs mod lines united. Build fix: four untyped literals typed 2.0f64 (E0689 on the branch itself) | none | none |
| 6 | origin/omega/drift2-line (f0bfb79e) | 0903668a | 0 | gl.rs, rl.rs, src/drift2/slab.rs: first parent's (the branch's commits are in main by patch-id, and main amended them since) | none | none |
| 7 | origin/omega/drift2-slab (57667c9e) | 5b1ef430 | 0 | rl.rs, src/drift2/slab.rs: first parent's (in main by patch-id) | none | none |
| 8 | origin/papers/drafts-2026-12-07 (07c8ac19) | b35fc48b | 135 | none | none | none |
| 9 | origin/land/draw-surface-2026-12-08 (537bab90) | 2b1b4842 | 13 | none | none | none |
| 10 | origin/omega/one-read1-run (07481964) | 78865013 | 149 | kernel.wasm first parent's whole; 00_memory.wat, gate and plant page counts first parent's; kernel.wasm lines of pins{,1r,2,3,3p,4,l1}.sha256 first parent's; holon-closure held_charge.rs both; lib.rs mod lines united | none | none |
| 11 | origin/hand1/kernel-lane (f6db6910) | a9bbc5b4 | 407 | kernel.wasm, pins_hand1.sha256, 00_memory.wat first parent's; add/add HAND-1 files (src/d0_hand1.wat, hand1_drive.mjs, holon-kernel-ref src/hand1.rs, examples/pin_hand1.rs) first parent's (main's a16d6d74 is the later form); record conformance/unify/hand1_runs/KERNEL_B_LOG.md first parent's whole; engine/kernel/.gitignore united; the branch's duplicate `pub mod hand1;` removed | none | none |
| 12 | origin/harden/ledger-omega (8431fded) | b373fd79 | 32 | none | none | none |
| 13 | origin/harden/ledger-scene (0510e7ee) | 81e1c802 | 40 | standard/rows/claims.json (generated): first parent's, regenerated in 6a6ff015 | none | none |
| 14 | origin/harden/ledger-unify-papers (3822953a) | 8b844c85 | 62 | none | none | none |
| 15 | origin/kernel/b2x (487de2db) | e060d017 | 372 | kernel.wasm first parent's whole; 00_memory.wat, gate and plant page counts first parent's; kernel.wasm lines of pins{1r,2,3,3p,4,l1}.sha256 first parent's; holon-kernel-ref Cargo.toml united by table; lib.rs mod lines united; Cargo.lock first parent's, then cargo metadata; the branch's duplicate `pub mod one_read;` removed. Build fix: examples/gater_ref.rs gains one arm for the amendment 5 and 6 calls (E0004 on the branch itself) | none | none |
| 16 | origin/kernel/goldworm (ee8e3fba) | e7d2bcaa | 58 | 24: kernel.wasm first parent's whole; 00_memory.wat and gate, plant and gate_s1x scripts: page counts first parent's (every hunk a page count or its comment); Cargo.lock first parent's, then cargo metadata. vendor/trace_engine builds and joined the workspace | none | none |
| 17 | origin/omega/one-read1-hosts (6195389b) | 186bff2c | 8 | none | none | none |
| 18 | origin/omega/ripples-reads (976ff8db) | 1109fb74 | 106 | 25: kernel.wasm first parent's whole (the branch's is 5788 pages); 00_memory.wat and 22 gate and plant scripts: page counts first parent's; gate_s1x/gpu_run.sh: two competing watcher fixes, first parent's | none | none |
| 19 | origin/stake/trace-frame1 (fca42cae) | 0889290b | 3 | none | none | none |
| 20 | origin/unify/price-form2-run (2aab315d) | 2957b973 | 48 | none | none | none |
| 21 | origin/unify/word-cost4 (d262e130) | 78e03665 | 2 | none | none | none |
| 22 | origin/kernel/ts-tp17-amend2 (816db539) | 1591a067 | 15 | holon-gpu/s1x/translate.mjs: competing (S1X amendment 7's slot arguments against TS amendment 1's --ts mode on the same lines): first parent's whole | none | none |
| 23 | origin/kernel/s1x-place-move1 (f72e3f18) | 7c11508c | 8 | engine/kernel/S1X_RESULTS.md: both appended sections kept, amendment 6 then amendment 7 | none | none |
| 24 | origin/omega/fill-write1 (58558a36) | 1e8318d8 | 94 | 25: kernel.wasm first parent's whole (the branch's is 1784 pages); 00_memory.wat and 23 gate and plant scripts: page counts first parent's; Cargo.lock first parent's, then cargo metadata (holon-walkw-frozen) | none | none |
| 25 | origin/unify/mixing-b1 (3f12705a) | 7e0466e6 | 2 | lean/CIRISHolon/LightFamilies.lean, add/add: first parent's (main's is the branch's copy plus kvec_orth and level_read_change). Record conformance/unify/turn_one1_runs/logs/lanes_L21.txt, added by both: first parent's whole, merged by git without a conflict (main's is the 60-line log; the branch's copy is empty, main's own earlier state at e386291c) | none | none |
| 26 | origin/kernel/kept-read1 (4c08d0fe) | f07c53c1 | 1 | none | none | none |
| 27 | origin-bank/2026-12-18/local/omega/tf3-walk1 (45d96b34) | 8ae4ec09 | 44 | frozen/baryo_walk1/DIGESTS: both sides' lines (22 lines, all checked against the files); examples/wframes.rs `use` lines both; SPEC_S1X_AMEND8_A4.md, add/add of two different documents both numbered amendment 4: first parent's (FILL-WRITE-1's builder), the branch's DL2-WASH-1 lane W2 amendment left out | none | none |
| 28 | origin/unify/cross-rate1-run (2cc0f00a) | e5ecbe7c | 15 | records CROSS_RATE1_RESULTS.md and cross_rate1_runs/tools/cross_host.mjs, add/add: taken whole from the BRANCH (main's copies are byte-equal to the branch's own earlier states 0aa8cb13 and 42ec72cf; only the branch changed them since); examples/br3ref.rs: main's options and the branch's refonly= both kept | none | none |
| 29 | origin/unify/one-tan-beta (9be93b1e) | f5d04a20 | 25 | examples/lanew_ref.rs: the same edit in two forms (root's optional scan), first parent's hunk; the branch's arith_at kept | none | none |
| 30 | origin/unify/turn-one2-run (7e78b0ea) | 40f7a72a | 65 | none | none | none |
|  | (holonc --write) | 6a6ff015 | 1 | standard/rows/claims.json regenerated: new digests of engine/ci-gates.sh, standard/registry/tiers.fluid_element.json, conformance/replace1/OBJECTIVE1_RESULTS.md | | |

Root documents held back: none in any merge. No branch changed a root document since its merge base, and land/all-b
has no change at the top level or in papers/README.md against main (checked by git for all 30 merges).
Crates left out of the workspace: none. holon-gpu (CUDA) was outside the workspace on main and stays outside; it
gained wc, s1x, ts and opcount sources and cannot build on macOS. The frozen instrument crates under
engine/kernel/frozen stay in the workspace's exclude list as their branches wrote them and build as path dependencies.

## Checks

Run from /Users/macmini/CIRISHolon-wt/land-all-b/engine with RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/macmini/CIRISHolon-wt/land-all-b-target
CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 under nice -n 19, the disk checked before each build: 16 GB free at the start, 7.6 GB at the end (floor 5 GB).

- cargo check --workspace after merges 1-5: clean. After 6-10: clean (run late, at 78865013, after merge 15 was
  committed). After 11-15: clean. After 16-20: clean. After 21-25: clean. After 26-30: clean.
- Each merge: holonc --check --vectors (0 fail every time) and cargo check --lib --examples --tests of the crates it
  touched, before its commit.
- python3 ../standard/tools/holonc.py --check --vectors: exit 0 at 6a6ff015. 76 declarations, 61 hold, 15 pending,
  0 fail; vectors 167 files, 88 of 88 reasons expected, 0 failures; conversion rule 118 of 118 answer as before; row
  vectors 12 files, 0 failures. Before 6a6ff015 it exited 1 on the stale claims.json alone.
- cargo run -q --release -p holon-draw-ladder --example rungs_dump > rungs.tsv: exit 0, 24 rungs (written to the
  scratchpad, not the worktree).
- python3 ../standard/tools/holonc.py --ladder rungs.tsv --vectors --check: exit 0, the engine's 24 rungs checked
  against the registry, 0 fail.
- node ../docs/ladder/end_smoke.mjs: 98 checks pass, 0 fail.
- The kernel: kernel.wasm (3694277f), src/00_memory.wat and main's gate and plant scripts are byte-identical to main.
  shasum -c pins_hand1.sha256: 2 OK. pins{1r,2,3,3p,4,l1}.sha256: 2 OK and 1 FAILED each (the kernel.wasm line),
  exactly as on main.
- Declaration pins: 84 pinned files; 83 byte-identical to main; conformance/replace1/OBJECTIVE1_RESULTS.md moved with
  its declaration in merge 13's branch and holds.
- Every merge message: format, file count and both trailer lines checked by git, 30 of 30. Every branch tip (and
  origin/omega/tf3-walk1) is an ancestor of land/all-b. Working tree clean.
- cargo test --release -p <crate>, one crate at a time, RUST_TEST_THREADS=2, for every crate the merges touched
  (first run below; the rerun from scratchpad/wave-b/ with --no-fail-fast on every crate gives every count the same,
  see "Reruns from scratchpad/wave-b/"):

  | crate | suites | passed | failed | ignored | time |
  |---|---|---|---|---|---|
  | holon-closure | 8 | 175 | 0 | 3 | 134 s |
  | holon-baryo | 11 | 77 | 0 | 13 | 59 s |
  | holon-unify | 22 | 318 | 0 | 26 | 713 s |
  | q8-mps | 22 | 91 | 0 | 7 | 1022 s |
  | trace_engine | 2 | 0 | 0 | 0 | 1 s |
  | holon-kernel-ref | 10 | 86 | 0 | 0 | 135 s |
  | holon-drift1-frozen | 2 | 43 | 0 | 0 | 17 s |
  | holon-moving-read1-frozen | 2 | 25 | 0 | 0 | 5 s |
  | holon-ts-baryo-frozen | 2 | 11 | 0 | 0 | 5 s |
  | holon-ts-closure-frozen | 2 | 28 | 0 | 0 | 4 s |
  | holon-ts-spans-frozen | 2 | 0 | 0 | 0 | 1 s |
  | holon-walkw-frozen | 2 | 0 | 0 | 0 | 2 s |
  | holon-draw | 2 | 63 | 4 | 0 | 7 s (--no-fail-fast) |
  | holon-draw-ladder | 12 | 151 | 1 | 3 | 68 s (--no-fail-fast) |
  | holon-render | 42 | 368 | 4 | 1 | 1223 s (--no-fail-fast) |

  The nine failures:
  - holon-draw, 4: shade::tests::{planck_closed_forms, black_body_colours, referee_fixture_is_current,
    demo_fixture_is_current}. shade.rs is new from origin/land/draw-surface-2026-12-08 (merge 9) and byte-identical to
    that branch's tip; main has no shade.rs. The branch tip's shade.rs and digest.rs, compiled alone with rustc --test,
    fail the same 4 tests (9 pass). The two fixture tests read web/surface_ref.json and web/surface_demo.json, which
    the branch never committed; planck_closed_forms asks Rayleigh-Jeans to hold to 1e-2 at lambda 1 mm and 300 K,
    where it is off by 2.4 %.
  - holon-draw-ladder, 1: scenes::micro::tests::the_built_in_curve_is_the_curve_the_engine_solves (an exact float
    comparison of the solved H2 curve with holon-draw-atoms/data/h2_sto3g.json). The micro scene, holon-draw-atoms,
    holon-chem and the curve file are byte-identical to main.
  - holon-render, 4: species_md::tests::metal_bond_graph_and_msd_on_solid_and_liquid (liquid silver at 2500 K:
    largest fraction 0.86, the test asks 0.99), and three bit-for-bit receipts:
    the_engine_reproduces_the_pre_ledger_receipt_bit_for_bit (11 of 46 lines move, e.g. water4.e_kin ...88e2 against
    ...88fd), the_many_body_sector_reproduces_its_receipt_bit_for_bit, b1_all_hydrogen_is_bit_identical_to_the_single_table
    (last-bit differences). holon-render differs from main by one doc comment in hadron.rs; holon, holon-chem,
    holon-lattice and the receipt files are byte-identical to main, and Cargo.lock only gained packages.
  So the holon-draw-ladder and holon-render failures come from code and data identical to main and give the same
  result on main's code on this machine; the merges changed nothing they run.
- holon-gpu (CUDA): outside the workspace, not built on macOS.
- Lean: no .lean file changed between main and land/all-b (LightFamilies.lean kept main's; the Lean files of
  cross-rate1-run and turn-one2-run equal main's). No Lean check is owed.

## Reruns from scratchpad/wave-b/

Every agent of the session shares one scratchpad, and same-named files overwrite each other (my top-level tests.sh
replaced wave A's while its run read it). On the lead's word, every scratch file of wave B now sits in
/private/tmp/claude-501/s/948155736116/scratchpad/wave-b/, and every check that read a top-level scratch file was run
again from there, or replaced by a check that reads git alone:

- Merge messages (the helper wrote msg.txt and committed it in one step): all 30 name the branch that is their own
  second parent, with the brief's format, file count and both trailers. 6a6ff015's message is mine. My msg2.txt
  (16:10) shares a name with wave A's numbered message files (msg1.txt to msg33.txt, 15:41 to 16:01), all older.
- Rule 6, by git alone over all 30 merges (wave-b/records_check.sh, blob ids only, no record opened): 1,070
  record paths only the branch changed are exactly the branch's; every path only main changed is main's; no record
  was edited and no change came in by rename. Four record paths changed on both sides: KERNEL_B_LOG.md (merge 11)
  and lanes_L21.txt (merge 25) are main's whole; the two CROSS-RATE-1 records (merge 28) are the branch's whole, as
  decided. lanes_L21.txt is newly listed: git merged it without a conflict because the branch's copy is empty.
- Declaration pins: the list regenerated from standard/registry (84 paths, the same 84 as before). 83 are
  byte-identical to main; conformance/replace1/OBJECTIVE1_RESULTS.md changed in merge 13 together with its declaration
  standard/registry/tiers.fluid_element.json, both by origin/harden/ledger-scene (625d434e).
- The audit of whole-file resolutions (wave-b/audit.sh): the same output as the first run.
- Before a merge: rungs_dump into wave-b/rungs.tsv (24 rungs, byte-identical to the rungs.tsv the first ladder
  check read); holonc --ladder exit 0; holonc --check --vectors exit 0 (76 declarations, 61 hold, 15 pending, 0 fail);
  end_smoke.mjs 98 pass, 0 fail.
- The branch tip's shade.rs and digest.rs compiled alone in wave-b/: the same 4 failures, 9 pass.
- cargo test --release --no-fail-fast from wave-b/tests.sh, logs in wave-b/tests/: holon-closure 175/0, holon-baryo
  77/0, holon-unify 318/0, holon-draw 63/4, holon-draw-ladder 151/1, holon-render 368/4, q8-mps 91/0, trace_engine
  0/0, holon-kernel-ref 86/0, the six frozen crates 43/0, 25/0, 11/0, 28/0, 0/0, 0/0 (passed/failed). The same
  tests fail as in the first run.
- cg.sh and the check_*.log files at the top level are wave A's; wave B never ran them.
- Wave B's earlier top-level scratch files (34 items: the merge helper m.sh, its state files, the test runners and
  logs, the audit, the notes drafts, the resolution drafts), each checked as wave B's by its content or, for the
  helper's state files, by name and time, were moved into wave-b/old-top-level/. Nothing else at the top level was
  touched.

## For the lead

- One kernel binary. land/all-b keeps main's engine/kernel/kernel.wasm (3694277f, 500 pages); kernel.wasm,
  src/00_memory.wat and main's gate and plant scripts are byte-identical to main. The tier branches carried their own
  kernels (s5 489 pages, d1 550, WC 509, b2x 1785, goldworm 1206, ripples 5788, lane W 1784); none was taken. Their fragments,
  referees, gates and pins came in, so src/ now holds every tier's fragments under main's memory map (the tiers' region
  globals, such as d1's DRAWBUF, ACU* and D1*, are in no 00_memory.wat), and the tiers' gates and pins name their own
  kernels and page counts. Joining the tiers into one certified kernel is a build of its own. build.sh on
  land/all-b's src/ stops at the parse: the joined text reads 18 globals that no fragment defines (ACUBUF, ACUCAM,
  ACUCERT, ACUSCR, ACUTAB, ACUTHR, D1CELLS_A, D1CELLS_B, D1HEAD, D1RHO, D1SECT0, D1SECT1, D1SHELL, D1SOLID, DRAWBUF
  and DRAWTAB from kernel/d1's 00_memory.wat; HEADGW from kernel/goldworm's; HEADWC from word-cost4's and
  one-read1-run's), and defines no name twice. That is a static name check of the text build.sh assembles
  (wave-b/kcheck/ids.sh), which finds nothing in main's src/ or in the src/ of the d1, goldworm, word-cost4 and
  fill-write1 tips; wasm-tools is not on PATH here and was not run. CI never assembles src/ (no build.sh or
  wasm-tools in .github or ci-gates.sh), so this blocks a rebuild, not CI.
- Pins already stale on main: pins{1r,2,3,3p,4,l1}.sha256 name kernel fcb2b1be, the committed kernel is 3694277f
  (a16d6d74 updated only pins_hand1.sha256). CI's kernel step fails on main and on land/all-b alike. Merge 4 adds the
  draw-buffer lines (pindraw, pinsdraw.sha256, gatedraw.mjs) to that step; main's kernel has no draw buffer.
- Two documents numbered "SPEC_S1X amendment 8, amendment 4" (merge 27): FILL-WRITE-1's builder (kept) and DL2-WASH-1's
  lane W2 (left out; 8ae4ec09^2:engine/kernel/SPEC_S1X_AMEND8_A4.md). The DL2 code, gate and host that came in, and
  the branch's amendment 5 (TF3-WALK-1, lane W3), cite amendment 4 as lane W2. One of the two needs a new number.
- Two CROSS-RATE-1 records taken from the branch, not main (merge 28): main's copies are the branch's own earlier
  states, so only the branch changed them. To take main's instead: git checkout e5ecbe7c^1 -- the two paths.
- translate.mjs (merge 22): the branch's --ts mode is left out; the branch's gate_ts/build_tsd.sh calls
  translate.mjs --ts and needs origin/kernel/ts-tp17-amend2's version.
- gpu_run.sh (merge 18): two watcher fixes compete; main's be6ab9af kept, the branch's 7de0167d left out.
- Merge 8 brings 135 earlier paper drafts (papers/1-7, tower, drafts_open, reviews_2026-12-07) beside papers/I-VI:
  28 byte-identical to archived copies, 16 earlier versions of archived files, 91 not in the archive.
- docs/frame (merge 2): the dial's box says the second beat bit is "not yet derived from the walk"; the record has it
  forced (SIXTEEN-FORCED-1).
- Build fixes made inside merges: four f64 literals (merge 5, E0689), one match arm in gater_ref.rs (merge 15, E0004),
  two duplicate mod lines removed (merges 11 and 15). Each fails on its branch alone.

## Audit of whole-file resolutions

Every merge was rechecked by git: for each file the branch changed whose merged result is the first parent's, the
hunk-level merge (conflicts to the first parent, clean hunks kept) was recomputed. 124 files lost no clean hunk. The
others are each deliberate and listed above: kernel.wasm (8 merges, binary); the kernel.wasm lines of the pins files
(merges 4, 10, 15); 00_memory.wat (merges 4, 10, 11: the branch's region globals with its page count);
lorentz3c_formula.rs (merge 3); claims.json (merge 13, regenerated); the duplicate mod line (merge 15); translate.mjs
(merge 22). Merge 6's rl.rs shows 249 lines only because git's alignment would append the wall arm main already holds;
main's and the branch's files differ in 4 lines. Declaration-pinned files: of the 84, one differs from main,
conformance/replace1/OBJECTIVE1_RESULTS.md, and merge 13's branch updated its declaration
(standard/registry/tiers.fluid_element.json) with it; holonc reads it as holding.

## Running log, one entry per merge

1. origin/scaffold/s5 (65e35171) -> b6bc48ad. 2 files (engine/SCAFFOLD.md section, engine/kernel/SPEC_S5.md).
   Conflicts (11): engine/kernel/{gate,gate2,gate3,gate3n,gate4,plants4}.mjs, pins{2,3,4}.sha256, src/00_memory.wat,
   kernel.wasm. The branch's only edit in each is the memory size 486 -> 489 pages (S5's scratch region) and the
   rebuilt kernel's digest; main is at 500 pages (S1R 496, L1 497, HAND-1 500). Competing: main's kept, kernel.wasm
   main's whole. Branch versions: origin/scaffold/s5:<path>. Root docs held back: none. Crates left out: none.

2. origin/docs/frame-fivebits-dial (d6b8f30a) -> e371749d. 1 file (docs/frame/index.html).
   Conflict: the style block and the script (independent additions: main's live player, the branch's dial; both kept,
   the script parses under node --check); the paragraphs after the bits section (the branch deleted them in its
   rewrite, main rewrote "The left-over amounts" and added "What changed since 2 December": main's kept). The dial
   section itself merged clean. Branch version: origin/docs/frame-fivebits-dial:docs/frame/index.html.
   Concern for the lead: the dial's box says the second beat bit is "not yet derived from the walk"; the record has it
   forced (SIXTEEN-FORCED-1). Root docs held back: none. Crates left out: none.

3. origin/bandprice/dial1 (b5906b0f) -> 1ed706fc. 10 files.
   Conflicts: engine/crates/holon-unify/src/lorentz3.rs, 4 hunks, combined: the branch's loop_core over WalkOps with
   weights now carries main's wrapped-list body (ng runs, nb frames, comment) with the ng index and the branch's weight;
   photon_w_from_matrix divides by its argument and photon_w_band passes main's frame_count(list); both end-of-file
   sections kept (main's WORLDS-CENSUS-1 section and tests, the branch's BANDPRICE-DIAL-1 functions).
   engine/crates/holon-unify/examples/lorentz3c_formula.rs: main's whole. The branch moved the evaluator into the new
   src/route_r.rs; main extended it in place by ~2,600 lines. Branch version:
   origin/bandprice/dial1:engine/crates/holon-unify/examples/lorentz3c_formula.rs. route_r.rs, bandprice_dial.rs and
   examples/bandprice_dial1.rs come in and compile (cargo check -p holon-unify --lib --examples).
   Note: the branch's new contact_wts uses the block count where main's contact_w now uses frame_count; equal on every
   unwrapped list. Root docs held back: none. Crates left out: none.

4. origin/kernel/d1 (b18d21ba) -> bc3b3dcf. 72 files (DRAW_ABI, A1 acuity, D1 scene 1, KBENCH-1; referee modules
   acuity/d1/draw; examples pinacu/pind1/pindraw; gated1/gatedraw; holon-closure sincos; abi exports).
   Conflicts: engine/kernel/kernel.wasm main's whole (the branch's is the 550-page A1+D1+draw kernel); with it the
   kernel.wasm lines of pins{1r,2,3,3p,4,l1}.sha256 kept at main's (they merged clean to the branch's digest; binary and
   digest kept on one side). engine/kernel/src/00_memory.wat, gate{,1r,2,3,3n,3p,4,l1}.mjs, plants{1r,4}.mjs: page count
   500 (main) against 550 (branch), main's. holon-kernel-ref/src/lib.rs: mod lines united. holon-draw-ladder/src/abi.rs:
   both (main's hl_story_say; the branch's hl_view_world, hl_acucam, hl_pass_digest, hl_braid_pt).
   holon-draw-ladder/src/scenes/frame/grid.rs: main's (main removed the clock ring; the branch re-drew it with
   push_ring_k). engine/Cargo.lock: main's, then cargo metadata (adds holon-draw-ladder under holon-kernel-ref).
   Branch versions: origin/kernel/d1:<path>.
   engine/ci-gates.sh merged clean (rule 2): the kernel gate now also runs the pindraw example, sha256 -c
   pinsdraw.sha256 and gatedraw.mjs --no-dg5, which test the draw buffer main's kernel.wasm does not carry.
   Found on main itself: pins{1r,2,3,3p,4,l1}.sha256 name kernel fcb2b1be, main's kernel.wasm is 3694277f (a16d6d74
   rebuilt it for HAND-1 and updated only pins_hand1.sha256), so CI's kernel step fails on main before any merge.
   On the branch itself pinsdraw.sha256 names kernel a80fa395 and an earlier b8_draw.wat; its kernel is 66ca2eaf.
   holonc: claims.json goes stale because it digests engine/ci-gates.sh (the holon-baryo gate's evidence); no
   declaration fails. Regenerated once at the end. cargo check -p holon-closure -p holon-draw-ladder -p holon-kernel-ref
   --lib --examples --tests: clean. Root docs held back: none. Crates left out: none.

5. origin/wip/read1-instrument (89b17e9e) -> d730ba17. 10 files (READ-1 instrument, "WIP, not built").
   Conflict: holon-closure/src/lib.rs, mod lines united. Build fix in the merge: four untyped float literals,
   (-(2.0 + 1.0 / 512.0)).exp(), fail E0689 in examples/read1/gates.rs:99, examples/read1/stages.rs:77 and :722 and
   src/read_tests.rs:8 (they fail on the branch itself); typed 2.0f64, the same value. holon-closure lib, examples and
   tests then compile. Root docs held back: none. Crates left out: none.

CHECK after merges 1-5: cargo check --workspace: clean (warnings only). Disk 12 GB free.

6. origin/omega/drift2-line (f0bfb79e) -> 0903668a. 0 files. Both branch commits are in main by patch-id (9825cbae,
   fb81a842); main amended the code after them. Conflicts gl.rs, rl.rs, src/drift2/slab.rs: main's (the same edit in
   two forms). The merge records the branch and changes nothing. Root docs held back: none.

7. origin/omega/drift2-slab (57667c9e) -> 5b1ef430. 0 files. 57667c9e is in main by patch-id (f3adb943); 7f48a282 is
   main's 1b1a9788 with the same additions on other context lines. Conflicts rl.rs, src/drift2/slab.rs: main's. The
   merge changes nothing. Root docs held back: none.

8. origin/papers/drafts-2026-12-07 (07c8ac19) -> b35fc48b. 135 files, all added by the branch, clean merge: papers/1-7,
   papers/tower, papers/drafts_open, papers/reviews_2026-12-07 (sources, PDFs, 22 check scripts, earlier versions).
   They sit beside main's six-paper series (papers/I-VI). Against archive/2026-12-15f/papers/: 28 byte-identical,
   16 earlier versions of archived files, 91 not in the archive. Root docs held back: none (papers/README.md untouched).

9. origin/land/draw-surface-2026-12-08 (537bab90) -> 2b1b4842. 13 files, clean merge (holon-draw shade.rs, the
   surface and sky on both web backends, referee and shots). cargo check -p holon-draw --lib --examples --tests: clean.
   Root docs held back: none.

10. origin/omega/one-read1-run (07481964) -> 78865013. 149 files (the WC kernel tier: c0_words fragment, referee
   words*.rs, pinswc{,a,b,c}, gates and plants, wca/wcb runs; ONE-READ-1 hosts and referee one_read.rs; holon-gpu wc.cu,
   wc.ptx, wcgpu).
   Conflicts: kernel.wasm main's whole (the branch's is the 509-page WC kernel 6fe2bdea); the kernel.wasm lines of
   pins{,1r,2,3,3p,4,l1}.sha256 kept at main's; 00_memory.wat, gate{,1r,2,3,3n,3p,4,l1}.mjs, plants{1r,4}.mjs main's
   (500 against 509). The new pinswc{,a,b,c}.sha256 come in as written (they name the WC kernel).
   holon-closure/src/held_charge.rs: both (READ-1's p_modes_strength, strength_seen, p_modes_read; WC's
   p_modes_scaled). holon-closure/src/lib.rs: mod lines united. holon-gpu is outside the workspace and needs CUDA: not
   built here. cargo check -p holon-closure -p holon-baryo -p holon-kernel-ref --lib --examples --tests: clean.
   Root docs held back: none.

11. origin/hand1/kernel-lane (f6db6910) -> a9bbc5b4. 407 files (the L2 tier: c0_beat2.wat, c1_table_l2.wat, referee
   beat2.rs, pinsl2/pinsl2j, gates, l2/l2j runs, GPU lanes and opcount; PRICE-FORM-2 instrument and records under
   conformance/unify/price_form2; holon-unify price_form2.rs).
   Conflicts: kernel.wasm main's whole; pins_hand1.sha256 (add/add) main's; 00_memory.wat main's; add/add HAND-1 files
   src/d0_hand1.wat, hand1_drive.mjs, holon-kernel-ref src/hand1.rs and examples/pin_hand1.rs main's (main's a16d6d74 is
   the later form of the same HAND-1 work; the branch's own lines are imports from its beat2 module);
   conformance/unify/hand1_runs/KERNEL_B_LOG.md (record, add/add) main's whole; engine/kernel/.gitignore united.
   After the merge the branch's second `pub mod hand1;` in holon-kernel-ref/src/lib.rs (E0428) was removed, main's kept.
   cargo check -p holon-kernel-ref -p holon-unify --lib --examples --tests: clean. Root docs held back: none.

12. origin/harden/ledger-omega (8431fded) -> b373fd79. 32 files, clean (review-ledger sources and OMEGA ledger; two
   conformance/omega records the branch alone changed; holon-draw web/draw.js comment). Root docs held back: none.

13. origin/harden/ledger-scene (0510e7ee) -> 81e1c802. 40 files (review-ledger reruns and the SCENE_AND_REST ledger;
   21 records fixed in place, none of which main changed since the base; tiers.fluid_element.json updated with its
   evidence OBJECTIVE1_RESULTS.md, so that pin moves with its declaration and holds; holon-render hadron.rs and q8-mps
   schwinger.rs doc comments). Conflict: standard/rows/claims.json (generated): main's, regenerated at the end.
   HOLONS.md came in from the branch and is current. cargo check -p holon-render -p q8-mps: clean. Root docs held back:
   none (Audit/PREREVIEW.md is under a directory).

14. origin/harden/ledger-unify-papers (3822953a) -> 8b844c85. 62 files, clean (review-ledger sources and texts for the
   UNIFY_PAPERS area; conformance/unify/LORENTZ3D_PROGRESS.md, which main did not change since the base). Root docs held
   back: none.

15. origin/kernel/b2x (487de2db) -> e060d017. 372 files (S1X lanes M, R, C, D; the two-sector tier TS; X2; RIPPLES
   lanes; five frozen instrument crates under engine/kernel/frozen, each its own workspace, excluded and used as path
   dependencies of holon-kernel-ref; holon-gpu s1x).
   Conflicts: kernel.wasm main's whole (the branch's is a 1785-page kernel); kernel.wasm lines of
   pins{1r,2,3,3p,4,l1}.sha256 kept at main's; 00_memory.wat, gate{,1r,2,3,3n,3p,4,l1}.mjs, plants{1r,4}.mjs main's
   (500 against 1785). holon-kernel-ref/Cargo.toml united by table: the branch's ts_closure in [dependencies], main's
   native-only holon-draw-ladder table, the branch's [dev-dependencies]. holon-kernel-ref/src/lib.rs: mod lines united.
   engine/Cargo.lock: main's, then cargo metadata adds the five frozen crates. engine/Cargo.toml exclude list gained the
   frozen crates (clean). After the merge: the branch's second `pub mod one_read;` in holon-closure/src/lib.rs removed.
   Build fix: examples/gater_ref.rs fails E0004 on the branch itself (walkr::record::Call gained Kread, PinScr,
   PinRhoFull, Axis, PinAx in amendments 5 and 6); one arm added that panics on those calls, which its amendment 2
   scripts never issue. cargo check -p holon-kernel-ref -p holon-unify -p holon-closure --lib --examples --tests:
   clean. Root docs held back: none.

CHECK after merges 11-15: cargo check --workspace: clean. Disk 12 GB free.
CHECK after merges 6-10, run late at 78865013 (merge 10) after merge 15 was committed: cargo check --workspace: clean.

16. origin/kernel/goldworm (ee8e3fba) -> e7d2bcaa. 58 files (GOLDWORM tier: referee goldworm.rs, gw gates and logs,
   00_memory_gw.wat for a standalone gw.wasm, build.sh skips it in the joined kernel; vendor/trace_engine).
   Conflicts (24): kernel.wasm first parent's whole (the branch's is a 1206-page kernel); 00_memory.wat and main's gates
   and plants at 500 pages; the b2x tier gates (gate{c,d,r,ts,x}.mjs, plants{r,ts,x}.mjs, gate_s1x/{mr1_run.mjs,
   plantsk.mjs,xk0.sh,xr4.sh}) at merge 15's 1785; every hunk was a page count or its comment. engine/Cargo.lock: first
   parent's, then cargo metadata. New crate vendor/trace_engine (zero-dep): builds, joined the workspace (its own
   [profile.release] is ignored with a cargo warning). cargo check -p trace_engine -p holon-kernel-ref --lib --examples
   --tests: clean. New pinsgw.sha256 as written. Root docs held back: none.

17. origin/omega/one-read1-hosts (6195389b) -> 186bff2c. 8 files, clean (ONE-READ-1 ruling logs and TS step 5 record,
   oneread_r/oneread_ts hosts and their referee examples; the rest of the branch was already in by earlier merges).
   cargo check -p holon-kernel-ref --examples: clean. Root docs held back: none.

18. origin/omega/ripples-reads (976ff8db) -> 1109fb74. RIPPLES-1/2/3 reads, the DW lane (ripples_dw.rs, pinsdw),
   gate_s1x scripts. Conflicts (25): kernel.wasm first parent's whole (the branch's is a 5788-page kernel);
   00_memory.wat and 22 gate and plant scripts at the first parent's page counts; gate_s1x/gpu_run.sh: two harness
   fixes of the GPU watcher compete (first parent's be6ab9af from goldworm follows the run's PID because the process
   group does not exist until setsid has run; the branch's 7de0167d polls the group): first parent's kept, branch
   version origin/omega/ripples-reads:engine/kernel/gate_s1x/gpu_run.sh. New pins files come in as written.
   cargo check -p holon-unify -p holon-kernel-ref --lib --examples --tests: clean. Root docs held back: none.

19. origin/stake/trace-frame1 (fca42cae) -> 0889290b. 3 files, clean (TRACE-FRAME-1 stake, review, log). Root docs
   held back: none.

20. origin/unify/price-form2-run (2aab315d) -> 2957b973. 48 files, clean, all added (PRICE-FORM-2 run outputs under
   conformance/unify/price_form2/runs/P; the rest of the branch was in by merge 11). Root docs held back: none.

CHECK after merges 16-20: cargo check --workspace: clean. Disk 11 GB free.

21. origin/unify/word-cost4 (d262e130) -> 78e03665. 2 files, clean (examples/word_cost4_held.rs, kernel/wordcost4.mjs;
   its records were already in by earlier merges). cargo check -p holon-closure --examples: clean. Root docs held back:
   none.

22. origin/kernel/ts-tp17-amend2 (816db539) -> 1591a067. 15 files (TS amendment 2, gate_ts tsg0/tsg7/tsgh, tshost,
   holon-gpu ts/tsd.cu; gatets.mjs and gatets_ref.rs gain the amendment cleanly).
   Conflict: holon-gpu/s1x/translate.mjs, the WebAssembly-to-CUDA translator: first parent's whole. Its S1X amendment 7
   (--slot-base, --slot-bytes, used-table emission) and the branch's TS amendment 1 (--ts mode) edit the same lines,
   the hunks depend on each other, and the output is digest-pinned by GPU gates that cannot run here. Branch version
   origin/kernel/ts-tp17-amend2:engine/crates/holon-gpu/s1x/translate.mjs; the branch's gate_ts/build_tsd.sh
   calls translate.mjs --ts and needs that version. Root docs held back: none.

23. origin/kernel/s1x-place-move1 (f72e3f18) -> 7c11508c. 8 files (SPEC_PLACE_MOVE1 and amendment 1, br1/br3 referee
   examples, amendment 6 device records). Conflict: engine/kernel/S1X_RESULTS.md, both sides appended after amendment
   5: both kept, the branch's amendment 6 sections first, then the first parent's amendment 7 sections (which cite
   amendment 6 as done). cargo check -p holon-kernel-ref --examples: clean. Root docs held back: none.

24. origin/omega/fill-write1 (58558a36) -> 1e8318d8. FILL-WRITE-1 and FIRST-HEAT-3 run records, lane W (SPEC_S1X
   amendment 8: walkw referee and scripts, frozen crate 4 baryo_walk1, gate_w, pinsw/pinst). Conflicts (25):
   kernel.wasm first parent's whole (the branch's is a 1784-page kernel); 00_memory.wat and 23 gate and plant scripts
   at the first parent's page counts; engine/Cargo.lock first parent's, then cargo metadata adds holon-walkw-frozen.
   No record conflicts; the registry holds (the FIRST-HEAT-3 pinned files are unchanged). S1X_RESULTS.md gains lane W
   after lane D, clean. cargo check -p holon-kernel-ref --lib --examples --tests: clean. Root docs held back: none.

25. origin/unify/mixing-b1 (3f12705a) -> 7e0466e6. 2 files (the rest of its 190 was in by earlier merges). Conflict:
   lean/CIRISHolon/LightFamilies.lean, add/add: main's (main's is the branch's copy plus kvec_orth and
   level_read_change; the branch brought the earlier copy). The merge changes no Lean file. cargo check -p
   holon-kernel-ref --examples: clean. Root docs held back: none. Found in the wave-b rule 6 recheck: the record
   conformance/unify/turn_one1_runs/logs/lanes_L21.txt, added on both sides, merged without a conflict to main's
   60-line log; the branch's copy is empty (main's own state at e386291c). The commit message does not list it.

CHECK after merges 21-25: cargo check --workspace: clean. Disk 12 GB free.

26. origin/kernel/kept-read1 (4c08d0fe) -> f07c53c1. 1 file, clean (examples/kr1ref.rs). cargo check -p
   holon-kernel-ref --examples: clean. Root docs held back: none.

27. origin-bank/2026-12-18/local/omega/tf3-walk1 (45d96b34; contains origin/omega/tf3-walk1 7bc30932 and two commits
   past it) -> 8ae4ec09. 44 files: DL2-WASH-1 and TF3-WALK-1 stakes, reviews and run records, fork kernels fork_dl2 and
   fork_tf3 (new .wasm files, as written), crate 4's x_dl2.rs and x_tf3.rs, referees walkw_dl2 and walkw_tf3, gate_w
   dl2.mjs and tf3.mjs, SPEC_S1X_AMEND8_A5.md.
   Conflicts:
   - engine/kernel/frozen/baryo_walk1/DIGESTS: an additive list; both sides' lines kept (the first parent's x_write1
     line, then the branch's two x_dl2 lines). All 22 lines checked against the merged files: 22 equal.
   - engine/crates/holon-kernel-ref/examples/wframes.rs: the `use` lines; both kept (x_write1 and x_dl2). The bodies
     merged clean.
   - engine/kernel/SPEC_S1X_AMEND8_A4.md, add/add: two different documents, both numbered "amendment 8, amendment 4".
     The first parent's is FILL-WRITE-1's builder (42 lines); the branch's is DL2-WASH-1's kernel fork, lane W2 (140
     lines). First parent's kept. The branch's version is
     origin-bank/2026-12-18/local/omega/tf3-walk1:engine/kernel/SPEC_S1X_AMEND8_A4.md (also 8ae4ec09^2). The DL2 code,
     gate and host this merge brings cite "amendment 8, amendment 4" for lane W2, and the branch's amendment 5 builds
     on that lane W2. One of the two amendment 4s needs a new number.
   cargo check -p holon-kernel-ref -p holon-baryo -p holon-walkw-frozen --lib --examples --tests: clean. Registry
   holds. Root docs held back: none.

28. origin/unify/cross-rate1-run (2cc0f00a) -> e5ecbe7c. 15 files (CROSS-RATE-1 amendment 2, convergence logs and
   tools, CAMPAIGNS_LINE.md, and the three below).
   Conflicts:
   - conformance/unify/CROSS_RATE1_RESULTS.md and conformance/unify/cross_rate1_runs/tools/cross_host.mjs, add/add
     records: each taken whole from the BRANCH. Main got both by a records copy (fdc8b761), and main's blobs are
     byte-equal to the branch's own earlier states (0aa8cb13 for the results, 42ec72cf for the host); main has not
     changed them since. The branch's versions are the same records 15 and 11 commits later (amendment 1's results,
     amendment 2 drafted and its order check, the host check on the converged solve, the departure tool). Only the
     branch changed them, so rule 6's "main's when both changed it" does not apply. Main's versions are
     e5ecbe7c^1:<path>. The records were compared by blob id only, never opened.
   - engine/crates/holon-kernel-ref/examples/br3ref.rs: independent edits in one hunk pair. Main's TURN-SPREAD-1 and
     TURN-ONE-1 options (epsv=, place=, modes=, lev=, subv=) and the branch's CROSS-RATE-1 refonly= are both kept:
     the request lines are written under `if !refonly` with main's `spec(l, k, rplace, ...)`. The diff against the
     first parent is exactly the branch's own change. The branch's `let subs = turned(eps, &axes)` is main's default
     arm. cargo check -p holon-kernel-ref --example br3ref: clean.
   Root docs held back: none.

29. origin/unify/one-tan-beta (9be93b1e) -> f5d04a20. 25 files: JOIN-RATE-1, JOIN-RATE-2, JOIN-PRODUCT-1,
   THIRD-JOIN-1 stakes and runs; holon-unify join_rate1, join_product1, join_rate2, join_rate2_gl (mod lines added).
   Conflict: engine/crates/holon-kernel-ref/examples/lanew_ref.rs, the same edit in two forms (root's optional scan
   after the six reader values; main's skips every -- flag, the branch's only --platform): main's hunk kept; the
   branch's clean hunks (arith_at, its usage lines) kept. cargo check -p holon-unify -p holon-kernel-ref --lib
   --examples --tests: clean. Root docs held back: none.

30. origin/unify/turn-one2-run (7e78b0ea) -> 40f7a72a. 65 files, clean (TURN-ONE-2 stake, amendments, review and
   runs; form_solve_check; sixspin_one.mjs and br3ref.rs's xvec= mode, which only the branch changed). cargo check -p
   holon-kernel-ref --example br3ref: clean. Root docs held back: none.
