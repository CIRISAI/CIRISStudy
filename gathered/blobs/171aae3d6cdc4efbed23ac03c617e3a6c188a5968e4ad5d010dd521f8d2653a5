# SPEC_S1X amendment 10 (DRAFT): lane C's record over every read momentum at once, `bsumk`, for RIPPLES-1 line P

DRAFT 2026-12-18, on branch `omega/ripples-enable` (from `origin/omega/ripples-reads` at `976ff8db`), committed alone before its
blind review and before any code. Not reviewed, not frozen. **Nothing in it has been written, built or run. No read of RIPPLES-1
has been taken: no `P_O(k)` of any state of the walk at any staked `L`.** `SPEC_S1X.md` and amendments 1 to 9 stand in every line
this file does not replace. Amendment 8 is lane W's (`origin/kernel/lane-w`); this is the next free number.

**Who uses it.** RIPPLES-1's line P read set (`r-p512`, `r-p1024`, `r-p2048`: C1 and C2 at two widths, on `n` and `E`, on the frame
and the beat, the read momenta `m` in `{L/256 .. L/16}`, three `d`; `SPEC_S1X_AMEND7.md:785-787`; `ripples1_host.rs:151-166`). Line F's
C0 to C3 and line T's densities read the same bits. No other read and no gate is moved onto it by this file.

**Where it comes from.** `SPIKE_RIPPLES.md` (branch `kernel/final-spike` at `7d525017`), proposal O3, lines 139-149; the record's
summary in `archive/2026-12-13g/GANTT3.md:60` on `origin/main`: "a record that carries every momentum at once takes 16 band
evaluations where today's takes 180, by an amendment to the lane's contract".

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-DEVICE-CLASS, M-CONTROL-CANNOT-FAIL, M-PROVENANCE-OVERREACH, M-FIRST-VIOLATION-ONLY,
M-VOLUME-SCALE, M-LOOP-BLIND, M-HOMOG.
- **M-DEVICE-CLASS.** The new record is held to fn 3's bits, kernel and referee, never to a tolerance. No device mode is bound here.
- **M-PLANT-OBS, M-PLANT-SECTOR.** Each plant names the gate it must turn red, the pins it is read on, and the sector where it is
  nonzero (section 5).
- **M-CONTROL-CANNOT-FAIL.** Each plant moves which summands enter which tree, never the order inside one tree, so it changes
  bits wherever the two trees it confuses differ; the pins are chosen so that they differ (drawn `Delta`, off the cones).
- **M-PROVENANCE-OVERREACH.** Every file and line cited names bytes at a commit; no timing here was taken on this machine.
- **M-FIRST-VIOLATION-ONLY.** Every gate prints every red row.
- **M-VOLUME-SCALE.** Contacted by "lattice" and "torus": the boxes are the stake's `L` in `{512, 1024, 2048}`; this file adds no
  staked box and widens none.
- **M-LOOP-BLIND, M-HOMOG.** Contacted by "loop" (program loops over momenta; no holonomy is read) and by the read set's
  translation-invariant states (the stake's own M-HOMOG line).

witness: none (a kernel contract: its gates compare bits of the new record against fn 3's on the kernel and the referee; it states
no Lean claim; RIPPLES-1 carries the spine's witnesses)

## 1. What today's record does, and where the band is computed

Lane C's fn 3, `bsum`, sums one block of `2^b` summands of one `P_O(k)` (`SPEC_S1X_AMEND7.md:352`). Each summand is `$sc_term`
(`engine/kernel/src/d6_corrx.wat:353-397`): it calls `$sc_band` at `q` and at `q + k` (lines 375-377), `$sc_corr` on each (lines
378-383), then two or four `$sc_m2mul` (lines 384-394). The band is `$sx_beat`, `$sx_omega_of`, `$sx_eig` (`SPEC_S1X_AMEND7.md:130-134`).

Line P at one `L` is 180 sums (`ripples1_host.rs:151-166`): 3 state-widths (C1; C2 at `a = 1`; C2 at `a = 3.53`) x 2 vertices x 2
carriers x 15 momenta (5 `m` x 3 `d`). Within one carrier the band at `q` is the same for all 90 sums, and the band at `q + k`
is the same for the 6 sums that share `k`. Today each of the 90 sums calls the band twice per `q`: **180 band evaluations per `q`
per carrier**. A record that computes the band once at `q` and once at each `q + k_j` makes **16**. The correlation `C` is formed
180 times per `q` per carrier today (two per summand); the new record forms it once per state-width and point: **48**.

## 2. What changes in the contract

**One new export on the kernel, beside fn 3; fn 3 and every other function stand unchanged.**

`sxc_bsumk(L f64, p f64, rule f64, b f64, blk f64, skip0 f64, nk i32, ns i32) -> i32`

- Inputs as fn 3's, integers passed as f64 and refused unless integral and in range: `L` even in `[2, 2048]`; `p` in `{0, 1}`;
  `rule` in `{0, 1}`; `b` in `[0, 15]`; `blk` with `blk 2^b < L^3`; `skip0` in `{0, 1}`; `nk` in `[1, 15]`; `ns` in `[1, 3]`.
- **`KLIST`**: `nk` momenta `Delta_j` (three integers each, as f64, each in `[0, L)`, as fn 3's `I4` to `I6`; `d6_corrx.wat`, `$sc_term_ok`), written by the host before the call.
- **`SLIST`**: `ns` entries (`state`, `pa`, `pb`, `pc`), `state` in `0 .. 5`, as fn 3's `I8` and `I11 .. I13`.
- **`FOUT`**: for state entry `s`, vertex `v` and momentum `j`, `j = 1 .. nk`, output index `c = 2 ((2 s + v) nk + j - 1)`: `FOUT[c]` the tree of the
  block's real parts and `FOUT[c + 1]` the tree of the imaginary parts, as fn 3's `O0` and `O1` for the spec
  `(L, Delta_j, p, state_s, v, rule, pa_s, pb_s, pc_s, skip0)`. **`FREF[s][j]`**, 48 flags (3 x 16): the OR over the block's terms of the four bad flags of `(s, j)` (`$sc_band` at `q` and at `q + k_j`, `$sc_corr` at both), as fn 3 refuses a spec when any term's flag is set (`d6_corrx.wat`, `$sxc_rec`, fns 2 and 3). A flagged `(s, j)` has both its vertices' components written `+0`, as fn 3's refused record.
- Returns `0`, or the refusal value with one more in `sxc_refusals()`.

**The order of operations, for each term `i = blk 2^b + t`, `t = 0 .. n - 1`, `n = min(2^b, L^3 - blk 2^b)` (fn 3's partial last block, `$sxc_rec`), in rising `t`:**
1. `m = (i mod L, (i / L) mod L, i / L^2)`; `$sc_band(L, m, p, rule)` into `BK[0]`.
2. For `j = 1 .. nk`: `n_j = $sc_wrap(m + Delta_j)` per axis; `$sc_band(L, n_j, p, rule)` into `BK[j]`.
3. For each state entry `s`: `$sc_corr(L, m_0, BK[0], state_s, rule, pa_s, pb_s, pc_s)` into `CK[s][0]`, and for each `j`
   `$sc_corr(L, n_(j,0), BK[j], ...)` into `CK[s][j]`.
4. For `s`, then `v` in `{0, 1}`, then `j`: the tail of `$sc_term` (`d6_corrx.wat:384-397`) with `b1 = BK[0]`, `b2 = BK[j]`,
   `c1 = CK[s][0]`, `c2 = CK[s][j]`: `T1 = I - C'`; vertex 0, `X = C T1`; vertex 1, `V = (h + h') * 0.5` entrywise, then
   `V T1`, then that times `V`, then `C` times that. The two traces are pushed by `$sc_pushk` to components `c` and `c + 1`:
   `$sc_push`'s operations (`d6_corrx.wat:45-58`) with base `HEADC + 0x153000` and stride `0x80` per component in place of
   `$SC_STACK` and `0x200` (`$SC_STACK`'s room holds five components below the band slots at `0xC00`).
   With `skip0 = 1`, steps 1 to 4 are skipped at `i = 0` and `+0` is pushed to every component, as fn 3 never evaluates that term.
5. After the last term, `$sc_endk` per component with `n` into `FOUT`: `$sc_end`'s operations (`d6_corrx.wat:61-75`) with the
   same base and stride.

**Why every output equals fn 3's in bits.** `$sc_band` is a function of `(L, m, p, rule)` alone and `$sc_corr` of its band and its
parameters alone: neither reads any other memory, and each writes only its destination. So the band, `C`, `C'`, `V` and `X` that
step 4 forms for `(s, v, j)` at term `i` are the same f64 operations on the same operands as fn 3's `$sc_term` for that spec at
that `q`, and the pushed terms are the same bits. Each component's terms enter its own cascade in the same order `t = 0 .. 2^b - 1`
as fn 3's, so each tree is the bound tree of `SPEC_S1X_AMEND7.md:108-116` on the same terms: the same bits. The arithmetic rules
of amendment 7 section 1 hold (f64, no fused multiply-add, IEEE `sqrt`, no `v128`). Only where the intermediate values are stored
changes, and a store address does not change an f64 result. Section 4's gates test this; the argument is why they should be green.

**Memory.** Inside lane C's region (`$HEADC = 0x38E0000`, `0x200000` bytes, `SPEC_S1X_AMEND7.md:376-391`), whose last used byte
is `FFT`'s end at `0x14D000`. New arrays, offsets from `HEADC`:

| offset | size | name |
|---|---|---|
| `0x150000` | `0x200` | `KLIST`: 15 x 3 f64, then `nk` |
| `0x150200` | `0x100` | `SLIST`: 3 x 4 f64, then `ns` |
| `0x150300` | `0x180` | `FREF`: 3 x 16 f64 |
| `0x151000` | `0x1000` | `BK`: 16 band slots of `0x100` (the layout of `$sc_term`'s band slots, `d6_corrx.wat:189`) |
| `0x152000` | `0xC00` | `CK`: 3 x 16 matrices of 64 bytes |
| `0x153000` | `0x5A00` | `FSTK`: the cascades, 180 components x 16 f64 (a block of `2^b` terms needs at most `b + 1 <= 16`) |
| `0x159000` | `0x5A0` | `FOUT`: 180 f64 |

The new arrays end at `0x1595A0`, below `0x200000`: **no page moves.** The certified 950-page kernel stays `(memory 950 950)` and
the joined kernel `(memory 5788 5788)`. The kernel's bytes change, so its digest changes, and the join gate below holds every
earlier pin.

**The referee.** `holon-unify/src/ripples_c.rs` gains `bsum_k(tx, l, p, rule, b, blk, skip0, klist, slist) -> (Vec<f64>, Vec<f64>)`
in the operation order above; `holon-kernel-ref/src/walkc.rs` gains the export in `eval_c`'s export list. **The driver.** A per-block
call gives one carrier's 90 block sums; the driver writes each into its spec's place in `blocks.bin`, the layout of
`ripples_po.mjs:157-167` unchanged. `results.tsv`, the per-spec trees by `sxc_pairsum` (`ripples_po.mjs:67-81`, `162`) and the
FNV-1a digests stand.

**Not bound here: a device mode.** The device slot today is `0x1000` per thread (`SPEC_S1X_AMEND7.md:582`); `bsumk`'s working set
is `0x95A0` from `0x150000`. A device form of `bsumk` is a later amendment with its own XC6-form gate. Under the venue draft
(`conformance/omega/RIPPLES_VENUE.md`) line P runs on the kernel, where this file applies.

## 3. Which staked bits change

**None.** Every block sum `bsumk` writes equals fn 3's for the same spec and block (section 2, and gate XK1 below). So every `P_O`
of line P, every block sum, every FNV-1a digest and every row of `results.tsv` is the bits fn 3 gives. What changes in the record
of a read is: the kernel's digest (new bytes), the call log (one call per carrier and block in place of 90), and the name of the
record function in RIPPLES-1 amendment 3 item 9 (section 7).

## 4. Gates, before any staked use

Every gate prints every red row. All are off every staked point except XK3, which compares bits and prints counts only, as G-BIT
does (`conformance/omega/ripples1_runs/gates/G-BIT.txt:1-4`).

| gate | what | bar |
|---|---|---|
| XK0 | the join, as XC4 (`SPEC_S1X_AMEND7.md`, section 8) and XW0 (`SPEC_S1X_AMEND9.md`, section 8): every earlier pin and table of lanes M, R, C, D, D-W and TS regenerated byte-identical on the new kernel; no import, no `memory.grow`; the page count before and after as above | EXACT |
| XK1 | **`bsumk` against fn 3 on the kernel**, every output and refusal: `L` in `{48, 96}` (c-term's boxes, `SPEC_S1X_AMEND7.md`, section 6); both carriers, both cone rules; states `0 .. 5` in lists of three (`ns = 3`) and of one; `nk = 15` with `Delta` drawn by L1's generator, seed `0x5358_2026`, restarted, plus `Delta = (0, 0, 0)`, one `Delta` that carries a cone to a cone, and one with a component at `L - 1` (the wrap); `b` in `{0, 1, 5, 10, 15}` (at `L = 48`, `b = 15` gives a partial last block); `skip0` both; refusals compared per `(s, j)` with fn 3's per spec; every block of one whole `P_O` per carrier at `L = 48` (`48^3 = 2^12 x 27`, four set bits in its block count at `b = 10`) and at `L = 96` | EXACT |
| XK2 | the referee's `bsum_k` (kernel mode) against the referee's `term`/`power` per spec, and the kernel's `bsumk` against the referee's `bsum_k`, on XK1's inputs | EXACT |
| XK3 | on RIPPLES-1's G-BIT pin families (block 0 of every family at every read `L` and `Delta`, `ripples1_runs/gates/G-BIT.txt:2`, and ruling 5's 256 records at `b = 2` per family), `bsumk`'s block against fn 3's, on the kernel: the count of records that differ, printed; no sum is printed | EXACT |
| XK4 | the referee's replay of every `bsumk` call by `bsum_k` (`ripples1_host replay` extended); one difference voids the run (RIPPLES-1 amendment 3 item 9) | EXACT |

## 5. Plants, each on a copy, each must turn its gate red

- **XK-P1**: `FOUT` written with momenta `j = 0` and `j = 1` exchanged. Carrier: the kernel copy, read by XK1. Nonzero in every
  family whose two first `Delta` give different block sums: every drawn pair on XK1's pins. Read also by XK3 (nonzero on the pin
  families whose first two read momenta differ in block sum; the count printed, no sum).
- **XK-P2**: the band cache read one slot off, `b2 = BK[(j mod nk) + 1]` in place of `BK[j]`. Carrier: the kernel copy, read by
  XK1. Nonzero in every family with `nk >= 2` and two distinct `Delta`.
- **XK-P3**: vertex 1's `V` formed as `(h + h) * 0.5` from `BK[0]` alone. Carrier: the kernel copy, read by XK1. Nonzero in every
  quasi-energy family whose `q + k` band differs from `q`'s: every `Delta != 0` off the cones.
- **XK-P4**: the referee's `bsum_k` with the same fault as XK-P1. Carrier: the referee copy, read by XK2 and by XK4. Nonzero as XK-P1.
- **XK-P6**: the last block taken at full length `2^b`. Carrier: the kernel copy, read by XK1 at `L = 48`, `b = 15`. Nonzero in
  the partial last block (`48^3 = 110,592 = 3 x 2^15 + 12,288`): it reads terms past `L^3`.
- **XK-P5**: an import; a `memory.grow` in a dead function. Carrier: the module, read by XK0. Nonzero in the module.

The plant FAILS if its gate stays green.

## 6. Memory and time, before and after

**Memory per kernel instance.** Unchanged: the new arrays sit inside lane C's pages. 62 MB at 950 pages, 379 MB for the joined
kernel (`SPIKE_RIPPLES.md:279-280`).

**Memory of a line P phase.** Today a phase holds 16 B per block in the driver and writes 16 B per block to `blocks.bin`
(`SPIKE_RIPPLES.md:80-83`): 24.2 GB for `r-p2048` as one phase. `bsumk` yields one carrier's 90 specs together, so its natural
part is one carrier and an aligned range of blocks (`conformance/omega/RIPPLES1_LINEP_SPLIT.md`, split B): at `L = 2048` a spec has
`2^23` blocks of `2^10`; a part of `2^20` blocks of 90 specs holds `90 x 2^20 x 16 B = 1.51 GB` in the driver and in `blocks.bin`,
against 2.01 GB for split A's part of 15 specs.

**Time.** The record's rates, one thread, the old machine, at one point off every staked read (`L = 2046`, `Delta = (9, 0, 0)`,
C1's `E` on the beat, `b = 10`; `RIPPLES_READS_LOG.md:72-73`; `RIPPLES1_AMEND3.md:19-24`): kernel `1.65e6` summands a second,
referee in kernel mode `3.0e6`. Line P's three boxes are `1.7636e12` summands. **Before**, on 8 threads at those per-thread rates:
`1.7636e12 / (8 x 1.65e6)` = 37.1 hours of kernel and `1.7636e12 / (8 x 3.0e6)` = 20.4 hours of replay.

**After:** the same, times `1 - beta_b (1 - 16/180) - beta_c (1 - 48/180)`, where `beta_b` is the band's share and `beta_c` the
correlation's share of one summand's time. **Both shares are underived**: the record has no measure of either
(`SPIKE_RIPPLES.md:148-149`). The factor lies in `[16/180, 1]`. The measurement that fixes it, off every staked point, once XK1 is
green: at the record's timing point above, on one thread, the time of `bsumk` over a block of `2^10` terms with `nk = 15`,
`ns = 3` against 90 times the time of fn 3 over the same block; the same for the referee's `bsum_k` against `power`. That ratio is
the factor itself, for the kernel and for the replay separately. It is printed with the gate log and decides nothing.

## 7. What RIPPLES-1 must amend to use it

RIPPLES-1 amendment 3 item 9 (`RIPPLES1_AMEND3.md:141-146`) names "Lane C's `bsum` records with `b = 10`". To read line P through
`bsumk`, a RIPPLES-1 amendment, committed alone after this file is frozen and XK0 to XK4 are green with XK-P1 to XK-P6 caught,
replaces that clause for line P's read set by: "lane C's `bsumk` calls with `b = 10`, one per carrier and block, `nk = 15`,
`ns = 3`, each giving the 90 block sums of that carrier's specs, written to `blocks.bin` in fn 3's layout; every call replayed by
the referee's `bsum_k`". The replay, the record and "one difference voids the run" stand as written. No branch, edge, bar, read
set or prediction moves.

## 8. The build, in certified steps

| step | builds | certified by | committed at its green boundary |
|---|---|---|---|
| 1 | `ripples_c::bsum_k`, `walkc` export, pins of XK1's inputs | XK2 (referee half); XK-P4 | the referee and pins |
| 2 | `bsumk`, `$sc_pushk`, `$sc_endk` in `src/d6_corrx.wat`; `gatek.mjs` | XK0, XK1, XK2; XK-P1, XK-P2, XK-P3, XK-P5, XK-P6 | the fragment, the kernel's digest |
| 3 | the driver's `bsumk` route; the replay's | XK3, XK4 on an off-point phase | the driver |
| 4 | the timing of section 6 | printed | the log |

## 9. What it rests on

`SPEC_S1X_AMEND7.md` sections 1, 2.1, 2.2, 2.8 and 6; `d6_corrx.wat:186-397`; `ripples1_host.rs:79-166`; `ripples_po.mjs`;
`SPIKE_RIPPLES.md` O3 and its cost table; `RIPPLES_READS_LOG.md`. The counts 180, 90, 16 and 48 follow from the read set's loops;
the memory offsets from amendment 7's table. Nothing was computed on a staked point.
