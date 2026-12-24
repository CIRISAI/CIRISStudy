# RIPPLES-1 line P in parts (DRAFT): twelve sub-phases by spec, or aligned block ranges, with no bit changed

DRAFT 2026-12-18, on branch `omega/ripples-enable` (from `origin/omega/ripples-reads` at `976ff8db`), committed alone, for the
research lead before any run. Not reviewed. **Nothing in it has been run. No read of RIPPLES-1 has been taken.** It binds how
specs and blocks are grouped into runs. RIPPLES-1 amendment 3 binds the lane, the replay, the audit and the record
(`RIPPLES1_AMEND3.md:139-157`) and does not bind that grouping (`SPIKE_RIPPLES.md:127-132`, branch `kernel/final-spike`). No branch,
edge, bar, carrier, read set or prediction moves.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-PROVENANCE-OVERREACH, M-FIRST-VIOLATION-ONLY, M-VOLUME-SCALE,
M-DEVICE-CLASS, M-LOOP-BLIND, M-SCREEN-SCOPE-UNSTATED.
- **M-LOOP-BLIND.** Contacted by "loop" (the program loops of `specs()`); no holonomy is read.
- **M-SCREEN-SCOPE-UNSTATED.** "Not on the record" here means: not in `RIPPLES_READS_LOG.md`, `SPIKE_RIPPLES.md`, `S1X_RESULTS.md`, `LANES_LOG.md` or the run records under `conformance/omega/ripples*_runs/` and `engine/kernel/ripples_runs/`, the files searched.
- **M-PLANT-OBS, M-PLANT-SECTOR.** Each plant names the gate and the off-point phase it is read on and the sector where it is
  nonzero (section 4).
- **M-CONTROL-CANNOT-FAIL.** Each plant changes which summands enter a tree, never only the order of a commutative pair.
- **M-VOLUME-SCALE.** Contacted by "lattice" and "box": the boxes are the stake's; the gate's boxes are off every staked `L`.
- **M-DEVICE-CLASS.** The parts are held to the unsplit run's bits, never to a tolerance.
- **M-PROVENANCE-OVERREACH.** Sizes cite the record's per-block byte counts; nothing here was measured on this machine.
- **M-FIRST-VIOLATION-ONLY.** G-SPLIT prints every differing row.

witness: none (a grouping of runs; no Lean statement names a phase or a file layout)

## 1. The problem, from the record

`r-p2048` as one phase is 180 specs of `2048^3` summands, `1.51e9` blocks of `2^10`. The driver holds 16 B per block (`res`,
`ripples_po.mjs:84`) and writes 16 B per block to `blocks.bin`; on the device route the chunk files hold 32 B per block more
(`ripples_po.mjs:103-128`). As one phase: **24.2 GB of driver memory and 72.5 GB of scratch at peak**, and the replay reads all of
`blocks.bin` into memory (`SPIKE_RIPPLES.md:80-90`, `103-106`; `ripples1_host.rs:198-206`). This Mac has 16 GB of memory and
8.8 GB free on its data volume (`df`, 2026-12-18); the lead's floor for this Mac is 5 GB free (ruling of 2026-12-18; `CLAUDE.md`
still says 30 GB), so **3.8 GB of scratch is usable**.

## 2. Split A: twelve sub-phases by spec

**Definition.** `specs("r-p2048")` (`ripples1_host.rs:151-166`) nests its loops as state-width (C1; C2 at `a = 1`; C2 at
`a = 3.53`), then vertex (`n`, `E`), then carrier (frame, beat), then `m` (5), then `d` (3). Part `i`, `i = 0 .. 11`, is rows
`15 i .. 15 i + 14` of that list, unchanged, tag included: one (state-width, vertex, carrier) each. The filter is
`ripples1_host specs r-p2048 --part i/12`. Because `m` and `d` are the innermost loops, each part is a contiguous run, and the
twelve parts' `specs.tsv` concatenated in order are the unsplit `specs.tsv` byte for byte. The same filter cuts `r-p1024` (12 parts
of 15) and `r-slab512` (12 parts of 512: one per (state-width, vertex, carrier), `ripples1_host.rs:168-182`).

**Proof that no bit changes.** In every quantity the run forms, nothing crosses specs except the order of rows and files:
- a record is `rec(s, blk)`, a function of the spec's base record and the block index alone (`ripples_po.mjs:51`);
- a spec's `S` is `pairsumAll` over its own block sums (`ripples_po.mjs:67-81`, `162`), `P = S / L^3`;
- the audit's seed is the FNV-1a of the spec's own base record (`ripples_po.mjs:156`), so the audited blocks are the same;
- the replay re-executes each block from its spec and index and recomputes each spec's tree on the referee
  (`ripples1_host.rs:204-262`);
- the device's chunk boundaries move with the grouping, and they move no bit: XC6 holds records split over 1, 2 and 5 launches
  (`SPEC_S1X_AMEND7.md`, section 8, XC6 row; `engine/kernel/ripples_runs/step3/xc6.log:4-14`, 0 differ).

So every record, block sum, `S`, `P` and `fnv_o0` is the unsplit run's. The twelve `results.tsv` bodies concatenated are the
unsplit body, with one exception the gate states: each row's last two columns are the run-wide counters `badDev` and `flags`
(`ripples_po.mjs:168`), equal to the unsplit run's exactly when both are `0`, which every accepted run requires. The twelve
`blocks.bin` concatenated are the unsplit `blocks.bin`. Any partition into contiguous runs of whole specs has the same proof.

## 3. Split B: aligned block ranges within a spec

Needed when one part must carry many specs at once (the record `bsumk` of `engine/kernel/SPEC_S1X_AMEND10.md` gives one carrier's 90
specs per call), or when one spec is too large.

**Definition.** At `L` in `{512, 1024, 2048}` a spec has `L^3 / 2^10 = 2^(3 log2 L - 10)` blocks: `2^17`, `2^20`, `2^23`, each a
power of two. Part `(c, r)` holds blocks `[r 2^c, (r + 1) 2^c)` of every spec it carries, `c >= 16`. It writes, per spec, the
range's tree by `pairsumAll`. The spec's `S` is the bound tree of its `2^(n - c)` range trees, again by `pairsumAll`.

**Proof that no bit changes.** The bound tree splits over aligned blocks of `2^b` with no bit changed
(`SPEC_S1X_AMEND7.md:108-116`). With the count a power of two, the spec's tree is the perfect binary tree, and each aligned range
of `2^c` blocks is one of its subtrees. `pairsumAll` takes groups of `2^16` (`ripples_po.mjs:67-81`); with `c >= 16` each range
is a whole number of those groups, so the range tree is that subtree's value in bits, and the tree over range trees is the tree
above them. The records and the audit are per block, as in split A. The replay compares every block and recomputes each spec's
tree over all its blocks (`ripples1_host.rs:262`), so it checks the combination independently.

## 4. The gate, and its plants

**G-SPLIT** (off every staked point; on the kernel route of the venue draft, `conformance/omega/RIPPLES_VENUE.md`): a phase with
line P's 180-spec layout at `L = 96` (the pins' box, `SPEC_S1X_AMEND7.md`, section 6), `m` in `{1, 2, 4, 8, 16}`, `T` drawn by L1's
generator, seed `0x5358_2026`, in `[0.05, 0.5]`. Run (a) unsplit, (b) split A in 12 parts. And at `L = 128` (`2^11` blocks, off
point), (c) unsplit, (d) split B with `c = 8` over 8 ranges. In (b) and (d), the kernel route run with chunks of `2^6` records,
against chunks of `2^18`, byte for byte (the boxes have 864 and 2,048 blocks a spec, so at `2^18` no chunk boundary is reached). EXACT: the concatenated `specs.tsv`, `results.tsv` bodies and
`blocks.bin` of (b) equal (a)'s byte for byte, by `sha256`; (d)'s `S`, `P` and `fnv_o0` per spec equal (c)'s; the replay EQUAL on
every part. And (e): `pairsumAll` over `2^20` words drawn by L1's generator, seed `0x5358_2026`, against the tree of its range
trees at `c = 16` and `c = 18` (the `2^16`-group recursion that (d) at `c = 8` does not reach): EXACT. Every differing row printed.
Each part's peak resident memory and peak scratch printed beside it.

- **G-SPLIT-P1**, the part filter writing C2's beat rows with the frame's temperature (`temp(t, 0)` in place of `temp(t, p)`,
  `ripples1_host.rs:188-190`). Carrier: split A's filter on the `L = 96` phase. Nonzero in the four parts of C2 on the beat: every
  summand there depends on `T` through `$a_exp`. G-SPLIT must turn red.
- **G-SPLIT-P2**, one range shifted by one block (`[r 2^c + 1, (r + 1) 2^c + 1)` for `r = 1`). Carrier: split B on the `L = 128`
  phase. Nonzero in every spec whose blocks `2^c` and `2^(c+1)` have different sums: one block's sum is dropped and another's
  counted twice. G-SPLIT must turn red. The same plant is also run on (e) at `c = 16`, nonzero in every range pair whose
  boundary words differ.

- **G-SPLIT-P3**, one chunk's records built from its start index plus one. Carrier: the kernel route at chunks of `2^6` in (b).
  Nonzero in every spec whose shifted chunk's block sums differ from their neighbours': each record of that chunk is the next
  block's. G-SPLIT must turn red.

The plant FAILS if G-SPLIT stays green.

## 5. Peak memory and scratch per part

From the record's per-block bytes (`SPIKE_RIPPLES.md:80-83`): driver `res` 16 B, `blocks.bin` 16 B, device chunks 32 B per block.
The replay reads `blocks.bin` as bytes and then as words (`ripples1_host.rs:198-202`): twice the file at its peak. Node's own
heap beside `res` and each kernel instance (62 MB at 950 pages, 379 MB joined; `SPIKE_RIPPLES.md:279-280`) are not on the record:
G-SPLIT prints them.

**The kernel route's objects, counted.** As written, the kernel route builds every record of a spec at once
(`ripples_po.mjs:145`: `Array.from` over `s.nblk` of `rec(s, b)`, each a JavaScript array of 16 numbers), gets back one triple per
record with two BigInts each (`ripples_po.mjs:54-65`), and `pairsumAll` takes `Array.from(r.o0)`, one BigInt per block
(`ripples_po.mjs:162`). At `L = 2048` that is `2^23` record arrays, `2^23` triples with `2^24` BigInts, and `2^23` BigInts more,
per spec, beside `res`. Their bytes are V8's and are underived here. **This draft binds the kernel route chunked:** records are
built, run and stored into `res` in chunks of `2^18` per spec, and `pairsumAll` reads `res` in groups of `2^16` without
`Array.from`, so at most `2^18` record arrays and triples exist at once. Chunking moves no bit: each record's outputs depend on its
own inputs only (`rec(s, blk)`, `ripples_po.mjs:51`), and the groups `pairsumAll` combines are the same values in the same order.
G-SPLIT's byte compare of `blocks.bin` and `results.tsv` holds the chunked route to the unchunked one at `L = 96` and `128`.

| run | blocks | driver `res` | `blocks.bin` | replay peak | scratch peak, kernel route | scratch peak, device route |
|---|---|---|---|---|---|---|
| `r-p2048` as one phase | `1.51e9` | 24.2 GB | 24.2 GB | 48.3 GB | 24.2 GB | 72.5 GB |
| `r-p2048`, split A part (15 specs) | `1.26e8` | 2.01 GB | 2.01 GB | 4.03 GB | 2.01 GB | 6.04 GB |
| `r-p2048`, split B part (90 specs, `c = 20`) | `9.44e7` | 1.51 GB | 1.51 GB | 3.02 GB | 1.51 GB | 4.53 GB |
| `r-p1024`, split A part | `1.57e7` | 0.25 GB | 0.25 GB | 0.50 GB | 0.25 GB | 0.75 GB |
| `r-p512` as one phase | `2.36e7` | 0.38 GB | 0.38 GB | 0.75 GB | 0.38 GB | 1.13 GB |
| `r-slab512`, split A part (512 specs) | `6.71e7` | 1.07 GB | 1.07 GB | 2.15 GB | 1.07 GB | 3.22 GB |
| `r-slab256` as one phase | `5.03e7` | 0.81 GB | 0.81 GB | 1.61 GB | 0.81 GB | 2.42 GB |
| gate phase `g-an-sum` as one | `1.44e8` | 2.30 GB | 2.30 GB | 4.60 GB | 2.30 GB | 6.89 GB |
| gate phase `g-sum` as one | `1.34e8` | 2.15 GB | 2.15 GB | 4.29 GB | 2.15 GB | 6.44 GB |

**Against this Mac.** Memory: the replay of every part above stays under 5 GB against 16 GB. The driver's peak is `res` plus
the chunked route's transients and Node's heap: its bound waits on G-SPLIT's printed peak. Scratch:
on the kernel route every part fits the 3.8 GB usable, with `blocks.bin` deleted after its replay prints EQUAL
(`ripples1_lane2.sh:30`; the record keeps each spec's `S`, `P`, count and FNV-1a, `RIPPLES1_AMEND3.md:153-157`). On the device
route split A's `r-p2048` part (6.04 GB) does not fit; what fits is a finer split A into 36 parts of 5 specs (one `m` and three
`d`: 2.01 GB at peak), by the same proof. The gate phases `g-an-sum` and `g-sum` on the device route fit in parts of whole specs
by the same filter.

## 6. Tasks, in order

1. The filter `--part i/n` in `ripples1_host specs`, and split B's range arguments in the driver and the replay.
2. G-SPLIT with G-SPLIT-P1 and G-SPLIT-P2; the log committed to `conformance/omega/ripples1_runs/gates/`.
3. The parts recorded in `RIPPLES_READS_LOG.md` before the first part runs.
