# RIPPLES venue amendment (DRAFT): the reads on the processor through the certified WebAssembly kernel, in place of the card

DRAFT 2026-12-18, on branch `omega/ripples-enable` (from `origin/omega/ripples-reads` at `976ff8db`), committed alone before its
blind review. Not reviewed, not frozen. At freeze its three parts are committed alone as RIPPLES-1 amendment 4, RIPPLES-2
amendment 2 and RIPPLES-3 amendment 3 (RIPPLES-3's amendment 2 is drafted and untracked, banked at
`refs/bank/2026-12-18/omega/ripples-reads`, `1cf98eb3`). **Nothing in it has been run. No staked read of RIPPLES-1, -2 or -3 has
been taken.** No branch, edge, bar, carrier, read set or prediction moves. It does not lift the research lead's hold of 2026-12-09
on RIPPLES-1's long reads (`CAMPAIGNS.md:1630-1632` on `origin/main`); it states what the reads need on this machine when he does.

**Why.** The old machine's card idled at 80 C and jammed on 2026-12-09; every device run of this line is held
(`RIPPLES_READS_LOG.md:104-112`), and that machine is away until it returns. This machine is an Apple M4 (4 performance and 6 efficiency
cores, 16 GB), with no CUDA and no 64-bit floats in Metal. The kernel runs here as it runs anywhere: a WebAssembly module with no
import (XC4, XW0).

misfits: M-DEVICE-CLASS, M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-PROVENANCE-OVERREACH, M-FIRST-VIOLATION-ONLY,
M-VOLUME-SCALE, M-SCREEN-SCOPE-UNSTATED, M-LOOP-BLIND, M-IDLE-CALIBRATED-TIMEOUT.
- **M-DEVICE-CLASS.** The kernel on this machine is held to the pinned bits, which the device equalled (section 2); never a
  tolerance.
- **M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL.** Each plant names its gate, its carrier and the sector where it is nonzero;
  XV-P2's sector is counted before it runs, and a count of zero records it MISSED (section 2).
- **M-PROVENANCE-OVERREACH.** Every rate cited was measured on the old machine at one point off every staked read; none on this one.
- **M-VOLUME-SCALE.** Contacted by "lattice" and "box": the boxes are the stakes'.
- **M-SCREEN-SCOPE-UNSTATED.** "Not on the record" means: not in `RIPPLES_READS_LOG.md`, `SPIKE_RIPPLES.md` (branch
  `kernel/final-spike`), `S1X_RESULTS.md`, `LANES_LOG.md` or the run records under `conformance/omega/ripples*_runs/` and
  `engine/kernel/ripples_runs/`, the files searched.
- **M-LOOP-BLIND.** Contacted by "loop": program loops; no holonomy is read.
- **M-IDLE-CALIBRATED-TIMEOUT.** No scheduler exists on this machine (the record's `grace-sched` is absent); runs go under `nice -n 19`,
  one at a time, at most 8 threads, and a timeout is a per-job limit, not a sensor.
- **M-FIRST-VIOLATION-ONLY.** Every gate prints every red row.

witness: none (a venue for certified lanes: its gates compare bits on this machine against the pinned bits; it states no Lean claim;
the stakes carry the spine's witnesses)

## 1. The rule this rests on, from the record

- "Bits are what certify a read; the device is for throughput." An arm with no Rust instrument "may be read on the certified
  WebAssembly kernel at (c), (b) or (a)" (`SPEC_S1X.md:500-505`). Lanes C and D have no Rust instrument (`SPEC_S1X_AMEND7.md:69`);
  nor has D-W (`SPEC_S1X_AMEND9.md`, section 0).
- A move to the kernel is "an amendment to that campaign, committed alone, that names the functions it uses, the lane's letter and
  the kernel's digest" (`SPEC_S1X.md:516-517`). This file is that amendment for the three stakes.
- RIPPLES-2 already reads on the kernel: "Every staked read of RIPPLES-2 runs on lane D ... on the certified kernel"
  (`RIPPLES2_AMEND1.md:120-122`); its raw `p_j` were taken there (`ripples2_runs/reads/raw_run.txt:1`).
- At D-W's `f = 7` the kernel export `sxdw_mom_next` is the reference the device is audited against and G-BIT's comparand
  (`SPEC_S1X_AMEND9.md:116-117`, section 7's G-BIT row; `RIPPLES3_AMEND1.md:131-136`).

## 2. What certifies that this machine's processor gives the device's bits

The chain on the record: the device equals the kernel in every bit on every pin of section 6 of amendment 7 (XC6: 144,052 records,
0 differ, five launch shapes, twice, `engine/kernel/ripples_runs/step3/xc6.log:4-18`; XD6: 13,897 records,
`LANES_LOG.md:11`); the kernel equals the referee's pins (XC1, XD1; `pinsc.json`, `pinsd.json`). D-W's device was never run (XW6
owed, `RIPPLES_READS_LOG.md:129-130`); D-W's kernel equals `pinsdw.json` (XW1). So the gate on this machine is:

- **XV1, the kernel here against the pins**: `engine/kernel/gatec.mjs`, `gated.mjs` and `gatedw.mjs` run on this machine's Node
  against `pinsc.json`, `pinsd.json`, `pinsdw.json`, on the certified kernels `60a46681...` (lanes C, D; `git show
  4978dce7:engine/kernel/kernel.wasm`) and `4134a5bc...` (joined, D-W; this branch's `engine/kernel/kernel.wasm`), each checked by
  sha256 before the run. EXACT. Green means this processor gives the pinned bits, and through XC6 and XD6 the device's bits, on
  every pin the device was certified on. If `SPEC_S1X_AMEND10.md` is built, XV1 runs again on that kernel, by its new digest,
  before any `bsumk` output is a read.
- **XV2, the referee here**: `pinc.rs`, `pind.rs` and `pindw.rs` built and run on this machine; each rewrites its pins file byte for
  byte (`git diff --exit-code`). EXACT. The replay of every call (section 3) runs on this referee, so it must reproduce the pins here
  first. On this machine on 2026-12-18, other tiers' pin scripts that call the platform's `libm` rewrote their tables
  (`pin1r`, `pin3p`); lanes C, D and D-W's kernel-mode referee calls transcribed transcendentals (`walkx::trig::l1_sincos`,
  `ln_fdlibm`, `a_exp`; `SPEC_S1X_AMEND7.md`, section 4), and XV2 is what shows it.
- **XV-P1**: XC-P1's planted kernel copy (the cascade combining the final stack from the bottom up), run through XV1 on this machine.
  Carrier: the kernel copy. Nonzero in every tree whose length has three or more set bits (c-term's whole `P_O` at `L = 48`;
  `SPEC_S1X_AMEND7.md`, section 8). XV1 must turn red.
- **XV-P2**: the replay's referee built with `walkc::Platform` (this machine's `sin`, `cos`, `exp`, `ln`) in place of
  `walkc::Kernel`, replaying c-term's pins. Carrier: the referee copy. Nonzero in the pins where this machine's platform functions
  and the transcribed ones round differently; that count is printed before the plant runs, and a count of zero records XV-P2
  MISSED and asks for a replacement. XV2 must turn red: the replay prints a difference.
- **XV-P2b**: the referee's bound tree combined from the bottom up (XC-P1's fault, placed in the referee). Carrier: the referee
  copy, run through XV2 on this machine. Nonzero in c-term's whole `P_O` at `L = 48` (a tree of four set bits in its length). XV2
  must turn red.

The plant FAILS if its gate stays green.

## 3. What stays, and what drops out

**Stays, unchanged:** the lanes' letters ((a) for C and D, `S1X_RESULTS.md`; D-W's kernel steps 1 and 2, `RIPPLES_READS_LOG.md:121-128`);
every stake gate that is not a device gate, with its plant; the replay of every call on the referee in kernel mode, "one difference
voids the run" (`RIPPLES1_AMEND3.md:147-150`, `RIPPLES2_AMEND1.md:123-126`, `RIPPLES3_AMEND1.md:120-125`); raw outputs committed alone
before the host reads them; the kernel's digest in every record.

**Drops out, because no device output is produced:**
1. The device units, their builds and PTX gates, and XC6's re-run on the rebuilt unit (`RIPPLES1_AMEND3.md:141-144`).
2. The audit of every device record `r = s0 + 1009 i` (`SPEC_S1X_AMEND7.md:596-598`; `RIPPLES1_AMEND3.md:151-152`;
   `SPEC_S1X_AMEND9.md:116-117`; `RIPPLES3_AMEND1.md:131-136`): every output is a kernel output and the replay recomputes all of them.
3. The thermal rules, the card queue and the device lock (`SPIKE_RIPPLES.md:108-123`).
4. The device's chunk files (32 B per block; `conformance/omega/RIPPLES1_LINEP_SPLIT.md`, section 5).
5. G-C6's cube as one device buffer (`SPEC_S1X_AMEND7.md`, section 5): the cube route runs on the kernel through `sxc_line`
   (`ripples_cube.mjs`), the cube `729^3` complex, 6.2 GB of host memory, run alone.

**Device gates, held for the lead** (`conformance/omega/RIPPLES_LEAD_BRIEF.md`): G-BIT and G-BIT-P with ruling 5's reruns in
RIPPLES-1 and RIPPLES-2, and in RIPPLES-3 G-BIT, XW6, XW-P4 and XW-P5. This draft proposes that each keeps its place in its lane's
letter and runs when a card is available, and that none of them gates a read made on the kernel. The record's basis: a red G-BIT
gives letter (c), at which the arms "can be read on the certified WebAssembly kernel" at the lead's decision
(`SPEC_S1X_AMEND7.md:744-746`; `SPEC_S1X.md:500-505`). The record's text against it: "The stakes' gates (section 7) are read after
the letter ... a red one stops that stake's reads" (`SPEC_S1X_AMEND7.md:750`), and each stake lists G-BIT among the gates run
before any read (`RIPPLES1_STAKE.md:616`, `RIPPLES2_STAKE.md:522`, `RIPPLES3_STAKE.md:508`). That reading is the lead's.

**G-BIT under ruling 5 has not run.** Letter (c) applies only after it reads red. Until the lead rules,
`SPEC_S1X_AMEND7.md:750` and `RIPPLES3_AMEND1.md:137-138` ("waiting is not RED ... no line is read") hold the reads.

## 4. Part A, RIPPLES-1 (amendment 4 at freeze)

RIPPLES-1 amendment 3 item 9's first bullet becomes: lane C's `bsum` records with `b = 10` run on the certified kernel
`60a46681...` (or the joined `4134a5bc...`, which XW0 holds equal on every earlier pin), on at most 8 threads, each thread an instance
of the kernel taking aligned ranges of records; block sums combined by `sxc_pairsum` as written. Line P's phases run in the parts
of `RIPPLES1_LINEP_SPLIT.md`, after G-SPLIT is green with its plants caught. Line P's record function may become `bsumk` by
`SPEC_S1X_AMEND10.md` section 7, after that amendment's gates. C-6's `eps_j` run on the kernel (`ripples_eps.mjs` gains a kernel route;
its usage today is the device's, `ripples_eps.mjs:6`). The replay runs at up to 8 threads when no kernel run holds them.

The driver: `ripples_po.mjs --kernel` runs one thread (`ripples_po.mjs:143-147`); the threaded route follows `ripples_sweep.mjs`'s
workers. Records are independent and the combination is unchanged, so the threads move no bit; G-SPLIT runs on the threaded route.

## 5. Part B, RIPPLES-2 (amendment 2 at freeze)

Every read is already a kernel read (`RIPPLES2_AMEND1.md:118-128`). This part only states, as section 3 does, that the device's
G-BIT and G-BIT-P under ruling 5 do not gate step 6 (iv) and (v) on the kernel, if the lead so rules.

**Seen while drafting this part.** For provenance and timing the drafter read `conformance/omega/ripples2_runs/reads/raw_run.txt`
lines 1 to 20 (the run line, the replay line, and the committed raw `p_j` and `p^ctl` bits) and
`conformance/omega/ripples2_runs/gates/gates2.txt` lines 1 to 9 (the run line and G-DRAW's printed frequencies against `p_j`). No
other line of either file was read after; no host was run and nothing was formed from them.

## 6. Part C, RIPPLES-3 (amendment 3 at freeze)

- **The tier.** The stake's sentence "Hand-written WebAssembly computes `f <= 6` ... The same lane runs native on the GPU for
  `f <= 7`" (`RIPPLES3_STAKE.md:520-522`) becomes: the kernel holds `A_f` for `f <= 6` and forms every site of `A_7` from the built
  `A_6` by `sxdw_mom_next` (`SPEC_S1X_AMEND9.md`, section 5), certified by XW1 on its off-point list.
- **The read at `f = 7`.** For `r_0 = 0, 1, 2`: `sxdw_mom_next` over all 16,581,375 sites (`SPEC_S1X_AMEND9.md:82-83`) in aligned
  ranges of `2^10`, the last partial, the six trees of each range combined by `sxc_pairsum` in the bound tree
  (`SPEC_S1X_AMEND7.md:108-116`). These are the bits the device's `mom` over `A_7` was to be audited against, block by block.
- **G-UNITAL at `f = 7`** on the same calls (`SPEC_S1X_AMEND9.md`, section 7's G-UNITAL row names the device for `F = 7`).
- **Memory.** One joined-kernel instance is 379 MB (`SPIKE_RIPPLES.md:279-280`); each thread builds its own `A_6`: 3.0 GB on 8.
- **The replay.** Every `sxdw_mom_next` call, every site of `A_7` in it, is replayed by the referee in kernel mode
  (`holon_unify::ripples_dw::moments_next`, `SPEC_S1X_AMEND9.md`, section 6); one difference voids the run.
- **The lane contract.** Amendment 9's letter (c) clause "RIPPLES-3's reads at `f = 7` wait (the kernel holds `f <= 6`)"
  (`SPEC_S1X_AMEND9.md:204-205`), and its G-UNITAL row's device at `F = 7`, are the lane contract's, not the stake's. Their change
  is `engine/kernel/SPEC_S1X_AMEND11.md`, a SPEC_S1X amendment drafted and committed alone; this part takes effect only after that
  amendment is frozen.
- **Seen before this part.** RIPPLES-3's step 5 (i) gate records (`976ff8db`, `conformance/omega/ripples3_runs/gates/`): G-H, G-A,
  G-FOURIER, G-KERNEL, G-MOVER, G-TRIPLE and G-CONE green with their plants caught; G-TIERS, G-FIG, G-TONE check (a) and G-SLOPE red,
  each stopped before its plant; and the banked amendment 2 that answers them. No moment of the doubling history was formed.

## 7. Run time per read line, on 8 threads of this machine

**Rates on the record** (one thread each, the old machine, one point off every staked read: `L = 2046`, `Delta = (9, 0, 0)`, C1's
`E` on the beat, `b = 10`; `RIPPLES_READS_LOG.md:72-73`): kernel `1.65e6` summands a second, referee in kernel mode `3.0e6`. On 8
threads at those per-thread rates, a summand costs `1 / (8 x 1.65e6) + 1 / (8 x 3.0e6) = 1.174e-7` s of production plus replay.
**Two factors are underived**: `rho`, this machine's per-thread rate over the old machine's on these exports, with 8 threads
spread over 4 performance and 4 efficiency cores; and the scaling to 8 threads. Each row's time is the hours below divided by
`rho`. Summand counts are `specs x L^3` from `ripples1_host.rs:79-182`.

| stake, line | phases | summands | kernel h | replay h | total h at `rho = 1` |
|---|---|---|---|---|---|
| RIPPLES-1 P (and F's C0 to C3, T's densities on the same bits) | `r-p512` | `2.416e10` | 0.51 | 0.28 | 0.79 |
| | `r-p1024` | `1.933e11` | 4.07 | 2.24 | 6.30 |
| | `r-p2048` | `1.546e12` | 32.54 | 17.90 | 50.43 |
| | line P together | `1.764e12` | 37.11 | 20.41 | **57.53** |
| RIPPLES-1 P printed, C-3 slabs | `r-slab256`, `r-slab512` | `8.762e11` | 18.43 | 10.14 | **28.58** |
| RIPPLES-1 gates in summand phases | G-C0, G-AN-SUM, slab-c0, slab-c1n-frame | `3.769e11` | 7.93 | 4.36 | 12.30 |
| | G-SUM and G-SUM-P (`ripples1_host.rs:118-125`) | `2.062e11` | 4.34 | 2.39 | 6.72 |
| | the plants G0-P1, G-AN-SUM-P, G-PAULI-P, G-FS, G-FS-P | `4.13e9` | 0.09 | 0.05 | 0.14 |
| | gates together | `5.872e11` | 12.36 | 6.80 | **19.15** |
| **RIPPLES-1, every summand phase** | | **`3.227e12`** | **67.91** | **37.35** | **105.3** |
| RIPPLES-1 F (C6), T (C6) | `eps_j`, 24 series, `j = 1 .. 6`, `(3^j)^3` alias terms each | `9.66e9` alias terms | underived | underived | underived: no `absum` rate on the record |
| RIPPLES-1 P printed, C-4 | capacity chains | `2.95e7` chains | underived | underived | underived: no chain rate (`SPIKE_RIPPLES.md:72-74`) |
| RIPPLES-1 R | C-7 | done, raw outputs committed (`d4a303fd`) | | | 0 |
| RIPPLES-2 L, A | step 6 (iv) outputs, (v) host | the largest call set on record drew all `953,650,368` keys at `J = 6` in `8.8` s of kernel (`ripples2_runs/gates/gates2.txt:1-9`) | | | minutes |
| RIPPLES-3 S2, S3, R2, R3 | `f <= 6` on the runner; `f = 7`, `3 x 16,581,375` sites | | underived | underived | underived: no D-W site rate on the record |

**A correction to the record's total.** `SPIKE_RIPPLES.md:37`, `92-93` and `GANTT3.md:60` give `3.02e12` summands with the gates.
That total leaves out G-SUM and its plant: `specs("g-sum")` is `2 x 64^3` specs of `64^3` summands and `p-sum` `64^3` more
(`ripples1_host.rs:118-125`), `2.06e11`. With them: `3.227e12`.

**What a measurement fixes, off every staked point, before any read:** `rho` and the thread scaling, by the record's own timing
point on 1 and 8 threads, kernel and referee; the `absum` rate at G-R6's carrier 1 shape; the chain rate at c-chain's
`L = 144`, `R = 64` pin; D-W's site rate at XW1's off-point list. Each printed, deciding nothing.

## 8. What fits here, and what needs a card

Memory and scratch fit for every phase in parts (`RIPPLES1_LINEP_SPLIT.md`, section 5, the driver's bound waiting on G-SPLIT's
printed peak); the cube route needs 6.2 GB alone. The hours are section 7's, divided by `rho` once it is measured; whether a line
runs here is the lead's.

- **RIPPLES-2**: its remaining reads are minutes of kernel work. It waits on the lead's reading of G-BIT under ruling 5.
- **RIPPLES-3**: four host gates wait on amendment 2; the read at `f = 7` is `5.0e7` site evaluations, its time underived; it waits
  on `SPEC_S1X_AMEND11.md` and the lead's reading of the device gates.
- **RIPPLES-1 line P**: 57.5 h at `rho = 1`; with `bsumk`, times the factor of `SPEC_S1X_AMEND10.md` section 6.
- **RIPPLES-1, every summand phase**: 105.3 h at `rho = 1`, beside the underived `eps_j`, C-4 and G-C6 sweeps.
- **Needs a card by definition**: G-BIT and G-BIT-P with ruling 5's four reruns, XW6, XW-P4, XW-P5.

## 9. Tasks, in order

1. XV1, XV2 with XV-P1, XV-P2, XV-P2b on this machine; the log in `conformance/omega/ripples_runs_m4/`.
2. The timings of section 7, off point.
3. The threaded kernel route of `ripples_po.mjs`, the part filter, G-SPLIT with its plants.
4. The kernel route of `ripples_eps.mjs`.
5. This file reviewed once, frozen, its three parts committed alone as the stakes' amendments.
6. The lead's rulings on the device gates (`RIPPLES_LEAD_BRIEF.md`), then each stake's remaining gates, then its reads, each once.

## What was already seen

The record named above, and what parts B and C name as seen.
