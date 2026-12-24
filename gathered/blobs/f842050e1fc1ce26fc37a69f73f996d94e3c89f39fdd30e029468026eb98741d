# Wave A landing: land/all-a

Branch `land/all-a` in `/Users/macmini/CIRISHolon-wt/land-all-a`, from `origin/main` at `fd430a56`,
33 items merged in the order given, one `git merge --no-ff` commit each: 31 merge commits, plus
items 28 and 29, which were "Already up to date" (both are ancestors of `land/tiers-b6`, item 17).
Tip: 44ebb6c8, one commit after the merges: the kernel-gate fixes the lead asked for (see "The kernel gate" below).
The lead reworded that commit's title so it claims only the cargo steps; it was 633069e0, with the same tree (6b77926f)
and parent (4dce4e9f).
The merges are as first made, ending at 4dce4e9f. Nothing pushed, no pull request opened.

Superseded: on the lead's earlier word, the hand1/hand9 merge was briefly amended with two of these fixes (d9d317ee, then
item 33 again as 4ab7d685). The lead's later instruction asked for one commit after the merges instead, so `land/all-a`
went back to 4dce4e9f and took the fix commit; d9d317ee and 4ab7d685 are in the reflog only.

Not merged, as the brief says: `origin/bank/hand8-light-read`, and every bank snapshot other than
`local/process/language`. The bank also holds `origin-bank/2026-12-18/process/language` (7e1cd89c),
an uncommitted working-tree snapshot on top of the 13 commits; it is not merged.

"main's" below means the first parent at that merge (the landing tip), which is `origin/main`'s text
unless an earlier merge in this wave changed the file. "Branch's version listed" means the branch's
text stays reachable as `<branch>:<path>`.

## Merges

| # | Branch | Merge commit | Files | Conflicts and how each was resolved | Root documents held back | Crates left out |
|---|---|---|---|---|---|---|
| 1 | lane/ice-seeder | 609a3069 | 0 | `engine/crates/holon-render/src/lib.rs`: mod lines; the union is main's. The branch's one commit (53054e51) is on main by patch-id. | none | none |
| 2 | lane/mbe-generic | 282f0d6f | 0 | `holon-chem/src/{cluster.rs, lib.rs, quaternary.rs (modify/delete)}`, `holon-chem/tests/data/api_surface.txt`, `holon-chem/tests/mbe_generic_identity.rs`: all main's. The branch's commit 8d59b110 is on main as 4966658a by patch-id, and main then retired quaternary.rs (02bc47f2). | none | none |
| 3 | rescue/de4-sim-worktree | af5c4487 | 2 | 21 files, all main's: `docs/workbench/{app.js, index.html}`, `engine/Cargo.lock`, `engine/Cargo.toml`, `holon-chem/{Cargo.toml, src/fci.rs, src/lib.rs, src/tier.rs, tests/data/api_surface.txt, tests/data/elements3_dimers.txt}`, `holon-gpu/{Cargo.toml, build.rs, src/lib.rs}`, `holon-render-3d/{Cargo.lock, src/world.rs, tests/headless.rs}` (modify/delete: main removed Bevy, 02563580), `holon-render/{examples/waterquench.rs, src/lib.rs, src/sim.rs, src/trimer_bank.rs, tests/trimer_door.rs}`. The branch is a stash of a mid-refactor working tree of 2026-09-01; main landed the dE4 work in finished form (many_body_order, de4_momentum.rs, many_body_identity.rs; elements3 dimers re-derived in 5f0b5417 and 07da1d02). The two branch-only files land: `conformance/atomworld/mixtures1_referee/RESUME.md`, `engine/crates/holon/src/bin/holon-mesh-bench.rs`. | none | none |
| 4 | wip/holon-draw-2026-11-16 | 7cc04668 | 23 | `engine/Cargo.lock`: main's, then cargo adds holon-gauge4 (+5 lines). `holon-draw-ladder/Cargo.toml`: dependency union. `holon-draw/web/{draw.js, test.html}`: main's (main landed resident buffers in fb3a3df7, timing in test-scene.js and bench-tiles.html). Rule 7: `holon-draw-ladder/src/scenes/micro/mod.rs` kept at main's (pinned by ladder.{atoms, baryon, drop, ground}); the branch's +3 -3 wires the gauge4 rung, so `scenes/micro/gauge4.rs` lands unwired. | none | none (holon-gauge4 joins and builds) |
| 5 | baryo-vendor-2026-11-23 | d6df3593 | 0 | `holon-baryo/Cargo.toml`: main's (the same comment edit in main's words, plus main's dev-dependency). `engine/ci-gates.sh` auto-merged into a second holon-baryo gate; main's kept (main's gate runs the same `cargo test -q --release -p holon-baryo`). The branch's commit 40742eec is on main. | none | none |
| 6 | carried-front-1 | b22120ec | 1 | none | none | none |
| 7 | exp/melt-t1 | 5535fcb2 | 1 | none | none | none |
| 8 | exp/melt-t2 | 63ddb1e7 | 1 | none | none | none |
| 9 | exp/melt-t3 | 93fa9223 | 1 | none | none | none |
| 10 | prereg/part-b-redundancy-water1 | 8c04a912 | 1 | none | none | none |
| 11 | cube/stage1-matter | 0b29ed42 | 22 | `engine/Cargo.toml`: members union. `holon-render/src/lib.rs`: main's tip3p lines kept; `species_md` becomes the branch's re-export of `holon_matter::md`, because the branch moves species_md.rs into holon-matter. `engine/Cargo.lock`: main's, then cargo adds holon-matter. | none | none (holon-matter joins and builds) |
| 12 | rank/stabfid6b-build | ee9518af | 6 | `holon/src/lib.rs`: mod lines union. | none | none |
| 13 | docs/shtuka-convergence | a0e41773 | 1 | none | none | none |
| 14 | lean/carrier-spectrum | a0b19a98 | 0 | `lean/CIRISHolon.lean`: imports union is main's. `lean/CIRISHolon/CarrierSpectrum.lean` (add/add): main's (6d1d5380, the later form). Record `conformance/unify/NORMAL_GAP.md` (both changed; git blended two addenda): main's whole, branch's version listed. | none | none |
| 15 | lean/no-log-at-one | 7c857b7c | 62 | `lean/CIRISHolon.lean`: imports union (adds ReadLaw, ReadLeak, MirrorCarrier). Records, main's whole, branch's versions listed: `conformance/unify/NO_LOG_AT_ONE.md` (add/add; main's is the branch's plus 8 lines), `conformance/unify/WORD_COST4_AMEND1.md` (add/add, two different texts of the same amendment: main's 2b7a3a55 of 2026-12-12 kept, the branch's cd128310 of 2026-12-11 listed), `conformance/unify/GAPS_18.md` (both changed). `holon-kernel-ref/src/lib.rs`: auto-merged mod union. | `CAMPAIGNS.md` (+54 -0) | none |
| 16 | unify/cell-beat1 | 2aa73fe0 | 353 | `lean/CIRISHolon.lean`: imports union (adds ReadEntropy, HeldRatio). Record `conformance/unify/GAPS_18.md` (both changed): main's whole, branch's version listed. `holon-kernel-ref/src/lib.rs`: auto-merged mod union. | `CAMPAIGNS.md` (+42 -0) | none |
| 17 | land/tiers-b6 | 1c26df57 | 933 | `engine/Cargo.lock`: main's, then cargo adds the six frozen path crates the referee depends on (+41 lines). `holon-kernel-ref/src/lib.rs`: mod union, each module declared once. `engine/kernel/.gitignore`: union. `lean/CIRISHolon.lean`: imports union is the landing side's. `engine/Cargo.toml` auto-merged: the branch's four `kernel/frozen/*` entries in `exclude`. The example `holon-kernel-ref/examples/gater_ref.rs` fails on the branch's own tip (E0004: `walkr::record::Call` gains Kread, PinScr, PinRhoFull and two more); it lands unedited. | `CAMPAIGNS.md` (+54 -0) | none (the frozen crates are in `exclude` by the branch's design, each its own workspace) |
| 18 | unify/carry-wall1-run | 68f88d92 | 1 | none | none | none |
| 19 | unify/nu-pass2 | 7833d3e9 | 13 | `holon-kernel-ref/src/lib.rs`: mod union (adds openl). | none | none |
| 20 | unify/partner-read1 | fa38c342 | 19 | none. Auto-merged: `holon-kernel-ref/src/lib.rs` (adds partner_loop); `holon-unify/src/masses.rs` (both sides made top_mass pub; the branch adds flow_off, solve_yu_off, top_mass_off). | none | none |
| 21 | lean/end-to-end-short | 8627ed69 | 0 | Record `conformance/unify/END_TO_END_SHORT.md` (add/add): main's whole (main's is the branch's plus 11 lines from the relational-closure landing of 2026-12-15). `lean/CIRISHolon.lean`: imports union is main's. | none | none |
| 22 | unify/carrier-response | fdef2962 | 9 | `holon-kernel-ref/src/hand5.rs` (add/add): the branch's text, which is main's HAND-5 referee plus HAND-8's forms and `vertices5f`; form 0 is bit for bit main's and nothing of main's is dropped. `holon-kernel-ref/src/lib.rs`: mod union (adds mass8). Records, main's whole, branch's versions listed: `conformance/unify/MATCHING_CARRIER_RESULTS.md` (add/add, 1 line), `conformance/unify/SPLIT2_SPECTRUM_STAKE.md` (add/add: main holds the FROZEN stake of 2026-12-15, the branch the pre-freeze draft). | none | none |
| 23 | unify/light-families-math | 686c7bc9 | 1 | none | none | none |
| 24 | unify/one-speed | 7ab6957d | 1 | none | none | none |
| 25 | unify/partner-scale | fb312fbd | 37 | `holon-kernel-ref/src/h5e.rs` (add/add): the branch's text, which is main's HAND-5 electron referee plus HAND-8's form (byte-equal from ca3eb207); form 0 unchanged, nothing of main's dropped. `holon-kernel-ref/src/lib.rs`: auto-merged with beat2 and h5e declared twice; resolved to one declaration each (main's cfg-gated lines) plus the branch's ps. | none | none |
| 26 | unify/split-spectrum-2 | 847292f7 | 2 | none | none | none |
| 27 | hand1/hand6-stake | ad69d9b5 | 1 | none | none | none |
| 28 | hand1/drive-amend2 | none | 0 | Already up to date (ancestor of land/tiers-b6). | none | none |
| 29 | hand1/h5-light-gpu | none | 0 | Already up to date (ancestor of land/tiers-b6). | none | none |
| 30 | hand1/hand6-run | 1264bbf2 | 49 | none. `holon-kernel-ref/src/lib.rs` auto-merged with mass8 declared twice; resolved to main's, which declares it. `holon-unify/src/lib.rs` auto-merged (adds hand6, hand6_jet). `engine/kernel/gpu/.gitignore`: union. | none | none |
| 31 | origin-bank/2026-12-18/local/process/language | bdcfeeb6 | 26 | none. `conformance/gravity/MISFITS.md` gains three misfits; only the branch changed it. | `PROCESS.md` (new, +95), `STUDY.md` (new, +97) | none |
| 32 | hand1/hand9 | c94895f7 | 55 | Record `conformance/unify/KEPT_HAND_NOTE.md` (add/add): main's whole (fa154072, the lead's final change of 2026-12-15), branch's version listed. `holon-kernel-ref/src/lib.rs`: union (adds kept9; mass8 already declared). One fix in the merge: the branch adds the field `kplants` to `hand5`'s private `Mass`, and the landing's `vertices5f` (from item 22) built a `Mass` without it, so the merged crate did not compile; `vertices5f` now sets `kplants: crate::kept9::KeptPlants::default()`, the value `pol_integrand5f` passes. `vertices5f` accepts forms 0, 3 and 5 only, where the switches are never read, so its output is unchanged. The example `holon-kernel-ref/examples/hand6_checks.rs` fails on the branch's own tip (E0004: `holon_unify::hand6::Form` gains K9, K10, K11) and lands unedited here; the fix commit 44ebb6c8 mends it. | none | none |
| 33 | docs/gantt-m4-review | 4dce4e9f | 4 | none. Lands whole, the rule-1 exception: `GANTT.md` (+73 -34), `archive/2026-12-18/GANTT.md` (main's text at fd430a56; SHA-256 392bc3fc... matches `archive/2026-12-18/SHA256SUMS`), `archive/README.md`. | none (lands whole) | none |

Root documents changed by the landing against fd430a56: `GANTT.md` only (item 33).
Pinned files (84 paths that holonc reports): none changed against fd430a56.

## Checks

Every cargo call ran from `engine/` with `RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/macmini/CIRISHolon-wt/land-all-a-target
CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 nice -n 19`, tests with `RUST_TEST_THREADS=2`. The disk was checked before each
build; the lowest free space seen was 8.1 GiB.

| Check | Result |
|---|---|
| `cargo check --workspace` after merges 5, 10, 15, 20, 25 and 30 | exit 0 each time (49 to 54 warnings; main had 49) |
| `cargo check --workspace --all-targets --keep-going`, at the end | two targets fail, both examples that fail on their own branch tips: `holon-kernel-ref/examples/gater_ref.rs` (from land/tiers-b6; E0004: `walkr::record::Call` gained Kread, PinScr, PinRhoFull and two more on 2026-12-08, while the example last changed on 2026-12-07; the same blob is on 27 origin branches) and `holon-kernel-ref/examples/hand6_checks.rs` (from hand1/hand9; E0004: `hand6::Form` gains K9, K10, K11). No origin branch has a fixed version of either. Every other target of every member checks clean. At 44ebb6c8, after the fix commit, `cargo check --workspace --all-targets` exits 0 with no errors. |
| `holonc.py --check --vectors`, after the last merge | registry 76: 61 hold, 15 pending, 0 fail; vectors 167 files, 88 of 88 reasons expected, 0 failures; row vectors 12 files, 0 failures (the same as main) |
| `rungs_dump`, then `holonc.py --ladder rungs.tsv --vectors --check` | the engine's 24 rungs checked against the registry, 0 fail |
| `node ../docs/ladder/end_smoke.mjs` | 98 checks pass, 0 fail |
| root documents against fd430a56 | `GANTT.md` only |
| the 84 pinned files against fd430a56 | none changed |
| ci-gates 10a3 (session paths in conformance instruments), by hand | 0 hits |
| ci-gates 10a3b (machine-keyed paths), by hand | 41 against the pin of 43 (main: 41) |
| ci-gates archive gate, by hand (`shasum -a 256 -c`) | all 55 archive folders hold, `archive/2026-12-18` included |
| wasm32 checks of the crates the pages build (holon-draw-ladder, holon-draw-atoms, holon-render) and of holon-matter, holon-gauge4 | clean |
| wasm32 builds of holon-kernel-ref, and of holon-kernel-cmp, which the kernel gate builds | At 4dce4e9f: fail, 14 errors (below). At 44ebb6c8: `cargo build --release -p holon-kernel-cmp --target wasm32-unknown-unknown` (the lead's command; wasm32-unknown-unknown is installed here) exits 0. |
| `cargo check --workspace`, and with `--all-targets`, at 44ebb6c8 | exit 0 both |

`cargo test --release -p <crate>`, for every crate the merges touched:

| Crate | Result | Failures, and why |
|---|---|---|
| holon | 346 passed, 0 failed | |
| holon-closure | 159 passed, 0 failed | |
| holon-draw | 58 passed, 0 failed | |
| holon-unify | 308 passed, 0 failed | |
| holon-kernel-ref (`--lib --tests`) | 65 passed, 0 failed, at 4dce4e9f | At 44ebb6c8, plain `cargo test --release -p holon-kernel-ref`, which also builds every example, exits 0: 65 passed, 0 failed, 10 suites. |
| holon-gauge4 | 7 passed, 2 failed | The branch's own state (wip/holon-draw: "WIP, not finished or tested"). The plaquette gate's constants FINITE_VOLUME_8, EXPECTED_ERR and TOLERANCE are 0.0 placeholders, so it cannot pass. The charge gate's seeded configuration (seed 11, 520 sweeps) flows to Q = 0 here, not -1. |
| holon-matter | 43 passed, 17 failed | 16 in `tests/props_table.rs`: the committed `data/props_v1.json` has 0 rows (stage 1a, tests first; byte-equal to the branch tip). 1, `md::tests::metal_bond_graph_and_msd_on_solid_and_liquid`: main's holon-render test, moved with the file; the test, its fixture and the code it runs are main's (the branch's barostat refactor keeps the same operations in the same order). The silver liquid at 2500 K has a largest fraction of 0.86 against the stake of 0.99. |
| holon-draw-ladder | 151 passed, 2 failed | `scenes::micro::tests::the_built_in_curve_is_the_curve_the_engine_solves`: main's test; its code path (holon-render's sim and pair table, holon-draw-atoms, the micro scene) is unchanged by the merges. `tests/acuity_ladder.rs`: wip/holon-draw's new test, written against the ladder of 2026-11-15, which main has changed since; "the gate is not looking at the frame the ladder drew". |
| holon-render | 355 passed, 8 failed | 3 are main's receipt tests: their files and code path are unchanged, and no external crate version changed. They are channel_ledger (11 of 46 receipt lines move), many_body_identity, and mixtures b1. The other 5 are falsified stakes the branches recorded themselves: melt_t1 a and b (exp/melt-t1's READ: "stake A FAILED, stake B(ii) FAILED"), and melt_t2 part1, part1b and part2 (exp/melt-t2: "failed stakes stay failing: 1b and 1c ..., 1b-trimer, 2c and 2d"). |
| holon-gpu | not built | Outside the workspace (its own `[workspace]`, cudarc and PTX). ci-gates.sh lists it as excluded because it needs an NVIDIA GPU. |

### The kernel gate

ci-gates.sh's kernel gate runs on any pull request that touches holon-kernel-ref. At 4dce4e9f it failed at two steps:

1. `cargo test -q --release -p holon-kernel-ref` compiles the examples, and gater_ref and hand6_checks did not compile.
2. `cargo build --release -p holon-kernel-cmp --target wasm32-unknown-unknown` failed on holon-kernel-ref's library,
   which had 14 errors on wasm32. In each, an ungated module imports a gated one:
   - cell (loop1)
   - hand5 (hand1, loop1)
   - ps (beat2, h5e, loop1)
   - words_pins_a2 and words_pins_a3 (words, words_pins, words_pins_a1)

   Each source branch's tip has the same gating and fails the same way: land/tiers-b6, lean/no-log-at-one,
   unify/cell-beat1 and unify/partner-scale.

Fixed in one commit after the merges, 44ebb6c8, at the lead's direction:

- `holon-kernel-ref/src/lib.rs`: `#[cfg(not(target_arch = "wasm32"))]` on `cell`, `cell_on`, `hand5`, `ps`,
  `words_pins_a2` and `words_pins_a3`, with one comment line each saying which gated module it imports; hand5's comment
  line is land/hand8's. holon-kernel-cmp uses none of the six.
- `holon-kernel-ref/examples/hand6_checks.rs`, line 121: the arm `Form::K9 | Form::K10 | Form::K11 => unreachable!()`,
  as `holon_unify::hand6` does. `form()` returns F0, F3 or F5 only.
- `holon-kernel-ref/examples/gater_ref.rs`: the five `Call` variants that `walkr::record` gained in S1X amendments 5
  and 6, each refused by name, with no wildcard: `Kread`, `PinScr`, `PinRhoFull`, `Axis` and `PinAx`, each
  `unreachable!("gater_ref: Call::<Variant> is not a gater case")`. Every existing arm is unchanged. `block_script` and
  `read_script`, the scripts gater_ref replays, emit none of the five.

The kernel gate's own steps at 44ebb6c8, with the env prefix (logs in the scratchpad's `wave-a/gate_*.log`):

- `cargo test --release -p holon-kernel-ref`, every target: exit 0; 65 passed, 0 failed, 10 suites.
- `cargo build --release -p holon-kernel-cmp --target wasm32-unknown-unknown`: exit 0.
- ci-gates.sh's kernel step as written (engine/ci-gates.sh lines 476 to 489, run with the script's own `cargo`,
  `_ci_skipped`, `ok` and `no`): FAIL. Its parts:
  - `cargo run --example` pin, pin3, pin2, pin3n, pin4, pinl1: exit 0. pin1r and pin3p: exit 1, as at main on this
    Mac (macOS libm). pin2 and pin4 rewrite `pins2.json`, `pins4.json`, `src/91_table2.wat` and `src/98_table4.wat`
    here, as at main; the run restored them to HEAD.
  - `sha256sum -c`: pins3n passes; pins3, pins2, pins4, pins1r, pins3p and pinsl1 each fail on `kernel.wasm` alone.
    This is no platform effect and no merge effect. HEAD's `kernel.wasm` is 9c0fd57e... and the six files pin
    35fa0825..., exactly as on land/tiers-b6's own tip; merge 1c26df57 took that branch's pair whole, and no later
    merge touches either. On the tiers-b6 line, pins3's kernel line last matched at fc7eab54 (2026-12-07, S1X step
    8); `kernel.wasm` changed 15 times after it, ending at 0c051c42 (Join kernel/lane-w, 2026-12-13). Main has the
    same gap: its `kernel.wasm` is 3694277f..., and its pins name fcb2b1be.... CI's `verify.yml` runs ci-gates.sh on
    ubuntu-latest, and the step reaches these checks wherever node is on the path, so the gate stays red until the
    six files pin the committed `kernel.wasm`. That re-pin is not made here.
  - The node gates on the committed files, the step's chain as written (gatel1 `--no-speed`, gate, gate3, gate2,
    gate3n, gate4, gate1r, and gate3p's Q1 to Q4, Q6, Q7 check): exit 0.

Matches over `Form` in the examples the merges bring, checked after the fix:

- `hand6_checks.rs` line 121: fixed as above.
- `hand6_checks.rs` line 20, `fn form()`: matches the form word, not a `Form`, and sends every word other than 3 and 5
  to F0, so HAND-9's words 9, 10 and 11 run there as F0. It compiles, and it is left as the branch wrote it.
- `hand8_survey.rs` line 29: matches the form's name and refuses every name but F0, F3, F5 with a panic.
- `hand8_gm2.rs` line 69 picks F5 or F3 with an `if`. `hand8_ph_check.rs` names F3 without a match.
- Outside the examples, `holon_unify::hand6` matches every K form by name (lines 76, 97, 120).

### Other notes

- B1's `land/hand8` is at a86ed51f on 2026-12-18 (the lead's message named 6ab50373). It declares `hand5` with the
  same comment and cfg lines as the fix commit 44ebb6c8 here, so when B1 merges on top, git sees identical lines for
  hand5.

- Overlap with wave B: none of the files this landing adds are on `origin/bank/hand8-light-read`, whose own additions are
  under `engine/kernel/build/read/`. The landing carries the hand8-referee line's referee files (`hand5.rs`, `h5e.rs`,
  `mass8.rs`, `kept9.rs`), its `engine/kernel/h5e`, `h8` and `h8e` kernels, and `conformance/unify/hand8_runs/` (23 files),
  which came with unify/carrier-response, unify/partner-scale, hand1/hand6-run and hand1/hand9.
- The session's scratchpad is shared between agents: wave B's `tests.sh` replaced mine while it ran, and my run stopped
  at EOF after holon-draw-ladder, having run nothing in land-all-b. The rest were run again from `scratchpad/wave-a/`.

## Lean files owed a check

Lean is not installed on this machine. Each of these is owed `lake env lean <file>` from `lean/`:

- `lean/CIRISHolon/HeldRatio.lean` (new, item 16; 91 lines, no `sorry`, no `axiom`; imports Mathlib only)
- `lean/CIRISHolon/ReadEntropy.lean` (new, item 16; 220 lines, no `sorry`, no `axiom`; imports ReadEdges, Contact, Mathlib)
- `lean/CIRISHolon.lean` (root import list; gains ReadLaw, ReadLeak, MirrorCarrier, ReadEntropy, HeldRatio. The first three exist on main and main already builds them through NoLogAtOne, ClosedGroup and others, so only the two new modules are new to the build.)
