# HAND-9 amendment 1: G-K2's twelve-digit clause in the record's printed form; light on the processor path

Committed alone, before G-K2 is rerun and before any line of the read. Drafted 2026-12-18 on the research lead's word.
It changes two places of `HAND9_STAKE.md` (frozen at `a8826ed8`; the file itself is not edited): G-K2's clause at
starts 1 and 2 (section 3, "New gates") and the venue of the kernel tier (section 3, "Kernel tier"). Every other gate,
bar, plant, branch and clause stands, G-K2's clauses at start 0 and at the modes among them.

## 1. Seen when this was written

Everything the stake's section 7 lists; the kernels and G-K0 (`hand9_runs/gk0_wasm.txt`: green on the WebAssembly
forks, P-K0 convicted); G-K2 to G-K5 with their plants (`hand9_runs/gk2.txt` to `gk5_plantpk5.txt`, taken on the old
box, and their replay on this machine, `hand9_runs/replay_gk1_gk5.txt`, equal to them byte for byte but for one beside
line the replay adds to P-K2's); G-K1 at 2 pairs with its plants; B1's replay of HAND-8 (section 4). No line of the
read, no integral of the carrier and no value of the point on `f = 9, 10, 11`.

G-K2 as staked reads RED, on the old box and on the replay alike:

1. Start 0 against the record's 64-bit hex: `4.441e-16`.
2. Starts 1 and 2 against the record's twelve-digit text: `3.705e-14`, at node 4, `(2 pi/3) e_a`, start 1: the referee
   `1.727457514062629e-1`, the record `1.727457514063e-1`.
3. Beside: the referee printed as the record prints equals the record's text at 72 of 72. The gate's print is Rust's
   `{:.12e}` with the exponent's sign written as ECMAScript writes it.
4. The 1,000 LCG modes against `kept_nodes.mjs`'s `leak`: `2.109e-15`.
5. Beside, `f = 10` by size: the nodes `3.680e-14` against twelve digits, the modes `2.331e-15`.
6. Under P-K2: start 0 `1.121e-1`, starts 1 and 2 `2.031e-1`, printed equal at 2 of 72, the modes `5.489e-1`.

The record's own generator against its own print, computed for this amendment: `kept_nodes.mjs`'s `leak` at full
precision at the 36 nodes of its own main, starts 1 and 2, against the text of `KEPT_NODES.txt`. Of the 72 values, 16
lie in `[0.1, 1)`, 34 in `[0.01, 0.1)`, 18 in `[0.001, 0.01)`, 2 at `3.6e-5`, and 2 are zero. The difference exceeds
`1e-14` at 8 of them (largest `3.722e-14`, node 8, `(2 pi/3) e_a`, start 2) and the print's half unit at none (largest
`0.974` of it). Printed, all 72 equal the text. The nearest any of them lies to an edge of its print's rounding cell is
`0.026` of the half unit, `1.3e-16`, at node 18, `(pi/2)^3 -`, start 1 (`1.680459006248e-2`).

## 2. G-K2 as amended

- **G-K2, the mass against the record.** At the 36 nodes, three starts, the referee's `m` equals `KEPT_NODES.txt`: at
  start 0 the record's 64-bit hex within `1e-14`; at starts 1 and 2 the record's twelve-digit text EXACT, in the
  record's own printed form: `m` printed by ECMAScript's `Number.prototype.toExponential(12)` equals the record's text
  character for character, at all 72 values. At 1,000 LCG modes it equals `kept_nodes.mjs`'s `leak` within `1e-14`.
  Plant **P-K2**: the read's axis `n` set to `(1, 1, 0)/sqrt 2` in the referee: G-K2 fails.

The print is ECMAScript's in every case: 13 significant digits rounded to nearest, an exact decimal tie to the larger
magnitude, minus zero written `0.000000000000e+0`, the exponent written `e+N` or `e-N`. The gate's print of section 1,
item 3, differs from it at an exact decimal tie, which Rust rounds to even, and at minus zero, which Rust writes with
its sign; the rerun prints the referee's values by ECMAScript's rule.

Beside, deciding nothing: at starts 1 and 2 the record prints the staked number, the largest `|m - r|`, with its ratio
to the half unit `h` of its value (section 3); and `f = 10`'s SIZE columns, twelve digits at all three starts, are
compared the same way at their 108 values.

P-K2 stands as staked and is nonzero in the read's axis, the sector the plant acts on. Under the amended clause G-K2
fails if any of the 72 prints differs from the record's text; the plant fails as a control if G-K2 reads green under
it. Under P-K2 each of G-K2's three clauses refuses on its own (section 1, item 6).

## 3. The derivation

`kept_nodes.mjs` writes each STEP and SIZE value as `x.toExponential(12)`. For a text `r` with decimal exponent `e`
(`10^e <= |r| < 10^(e+1)`), the 64-bit values that print as `r` fill the cell `r - h <= x < r + h` for positive `r`
(where `r` is a power of ten, the half below is a tenth of `h`), with

`h = 0.5 x 10^(e - 12)`,

the print's half unit: `5e-14` in `[0.1, 1)`, `5e-15` in `[0.01, 0.1)`, `5e-16` in `[0.001, 0.01)`. A zero text is
printed by zero alone.

The staked clause, `|m - r| <= 1e-14`, sits at a fifth of `h` in `[0.1, 1)`. There a full-precision value and its own
print differ by up to `h`, so the clause reads the print's rounding and not the referee. The record's own generator
fails it, at 8 of the 72 values (section 1): an identity between a fresh value and a record, staked below the record's
printed precision (M-FORMAT-FLOOR).

The amended clause compares in the record's own form: `print(m) = r`, which holds exactly when `m` lies in `r`'s cell.
Its bar is therefore `h` at each value, set by the record's format when `KEPT_NODES.txt` was committed. No number is
chosen by hand and none is taken from a reading. The clause allows the referee no error of its own: a correct referee's
value prints differently from the record exactly when its own error carries it across an edge of the cell, which takes
a value lying nearer the edge than that error; among the 72 the nearest lies `1.3e-16` from an edge (section 1).

The numeric form of the same comparison, with an allowance for the referee's own error, is `|m - r| <= h + 1e-14`:
`|m - r| <= |m - v| + |v - r|`, `v` the generator's value, with `|v - r| <= h` by the print and `|m - v| <= 1e-14` by
the stake's own bar where the record holds full precision. It is not adopted: the exact form is the stricter of the
two and reads the record as it is written.

Start 0's clause and the modes' clause are unchanged: there the record holds the full 64 bits, and `1e-14` stands.

## 4. The venue

The stake's kernel tier reads: "Light on the card under the GPU lock, after HAND-8's chain; the electron on the
processor. Joined to the lanes by digest." It reads, amended:

> Light on the processor path, after HAND-8's chain; the electron on the processor. Joined to the lanes by digest.
> Every run goes under `nice -n 19`, one long job at a time, through the machine's scheduler where it has one.

Light's processor path is HAND-6's driver `hand6_drive.mjs` calling the WebAssembly kernel on worker threads, without
`--rules`. The kernel is the instrument G-K0 certifies against the referee in every bit: at this writing
`kernel_h9.wasm`, digest `caac018a` (`hand9_runs/gk0_wasm.txt`).

On HAND-8's lines the path gives the card's bits. B1 replayed HAND-8 on this machine, which has no card; the record is
`/Users/macmini/hand8-recert-runs/REPLAY_MAC.md`, and it lands in the repository with B1's work. On that path:

- **light:** `hand6_drive.mjs` on `kernel_h8.wasm` at `lam = 1`, the card's five lines on F3 (twice, at 6 and 8
  threads) and F5 (at 8 threads; its second pass is PENDING in the record). Every line equals the card's file in every
  field but threads and seconds.
- **the read:** `hand6_read` and its four plants on those lines equal the card's READ records,
  `hand8_runs/READ_F3_pass1.txt` and `READ_F5_pass1.txt`, at 51 of 51 lines from the first section on.
- **the electron:** the card's four runs (levels 3 and 4 on F3 and F5), their slices combined here by the recorded
  combine (Neumaier's) and audited (L2G7, two seeds), give the card's records in every field but `gpu_digest` and
  `secs_total`. The audits recompute 1,456 directions on the processor, every one equal to the card's slices in all 24
  partials.

The device layouts are then not required for the read. No device layout of the kept forms is built or certified:
neither the CUDA build of HAND-8's light layout (`gpu/hand8_reg2.cuh`, `gpu/hand8_points.cu`) nor the electron's device
translation. No device clause enters G-K0 or the read.

misfits: M-FORMAT-FLOOR, M-BAR-FROM-THE-READ, M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-DEVICE-CLASS,
M-STALE-INSTRUMENT

- M-FORMAT-FLOOR: the staked clause set a fresh value against a record printed at 13 significant digits with a bar a
  fifth of the print's half unit; the amended clause compares in the record's printed form (section 3).
- M-BAR-FROM-THE-READ: the amended bar is the print's half unit, fixed by the record's format before any reading; the
  read's `3.705e-14` sets nothing. The exact form and the numeric form `h + 1e-14` both hold on what section 1 shows,
  so the read does not choose between them.
- M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL: P-K2 is unchanged, nonzero in the read's axis, and its failing
  outcome is stated with its numbers (section 2).
- M-DEVICE-CLASS: every line of the read is made in one device class, the processor's; the GPU lock and the CUDA build
  leave the read. B1's replay shows the processor path gives the card's bits on HAND-8's lines, the instrument this
  one forks.
- M-STALE-INSTRUMENT: B1's replay record is cited at its path on this machine until it lands in the repository with
  B1's work.

The regime of every number here: `lam = 1`; `f = 9` (STEP), with `f = 10` (SIZE) beside; the beat of `beat_list()`
from starts 0, 1 and 2; the 36 nodes of `kept_nodes.mjs`; the 1,000 modes of `hand9_runs/GK2_MODES.txt`.

witness: `CIRISHolon.KeptLeak.leak_drops_P` (the quarter turn's own read drops out of the leak, which is the part of the
turned hops across the read's axis: the quantity the referee and the record both compute, and the axis P-K2 moves),
`CIRISHolon.ReadStack.kept_three_thirds` (three thirds of the quarter turn make one bit whole on one kept reader)
