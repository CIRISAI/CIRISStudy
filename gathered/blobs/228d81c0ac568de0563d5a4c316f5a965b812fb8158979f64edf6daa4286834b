# BREAK-RANK-ONE-1, amendment 1: the referee stage bound, G-PIN's plant replaced, G-PIN's zero row read against `z_R`

Campaign 131. Committed alone on main, before any lane or referee read at the campaign's point. It binds the referee stage
the stake's task 2 asks for, replaces one plant the stake names that cannot be built, and states how G-PIN's zero row is read.
It changes no branch, no prediction, no bar of D7 or D8, and no expected outcome. `BREAK_RANK_ONE1_STAKE.md` (frozen at
`13ffec5b`) stands in every line this file does not replace.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-PROVENANCE-OVERREACH, M-FIRST-VIOLATION-ONLY. The plant gate counts every mode that fails, not the first only (M-FIRST-VIOLATION-ONLY). G-PIN's new plant is read on its own carrier, carrier X at
`L = 12`, in the sector it acts on: the two unread classes. Their weight is nonzero there because X's one-half-cell hop carries
weight out of the read class. The digests in section 1 name the bytes of files at a named commit. They do not name which build
ran; lane R's own gates (SPEC_S1X amendments 2 to 4) read that.

witness: CIRISHolon.Locks.J_sq (three copies and one read: rank one, the keystone this campaign tries to break)

## 1. The referee stage, bound

At `49f61e95` on `kernel/s1x-build`:

| file | sha256 | what it is |
|---|---|---|
| `engine/crates/holon-kernel-ref/examples/br1ref.rs` | `58ae47ebd30e3e641930f33f0123e8dfa80b00fcfba155271ad9cc7dfa889b33` | **the referee stage.** It builds AS1's modes and class vectors with MOVING-READ-1's bound functions, unchanged: `Block::new`, `band_plus`, `block_vec`'s construction, `pure_vec`, `read`, `walk`, `fidelity_vec`, `read_deriv`, `beat_from_n`, `cos_theta`. It writes the requests (`B`: a schedule with any number of reads a beat and any fidelity vectors, so the sector weight too; `D`: `read_deriv`; `R`: one read) and answers them on the frozen instrument (`answer frozen`, the stake's referee) or on `walkr` in kernel mode (`answer kernel`, the bit referee of SPEC_S1X). It also holds G-FLOOR (the frozen driver's stage `g0`, whose one `Block` call is answered by the lane), G-OCT's histogram and G-ARITH's referee side. `emit ... x` builds carrier X for G-PIN's plant |
| `engine/kernel/gate_s1x/br1_host.mjs` | `668aeb8aa13153a7683ee4dc68023d22d879c1e685eab25790fee52a6d4230fc` | **the Node host.** It does the plane schedules (`2 sigma` checked to be an integer at every application, handed in as `(2 sigma) rem_euclid 2L`), `sigma_l(N)`, `rate_fit`, the Richardson combinations, the bars and the branch table. It runs G-SCHED, G-ARITH, G-B2, G-PIN and its plant, G-OCT, and D7 |
| `engine/kernel/gate_s1x/mr1_run.mjs` | `ce93adcee940dda89e36ceec2a69a739daed45d7f90212992dd7d6b068cea5be` | **lane R's runner**, on the WebAssembly kernel: one fresh instance a request, red on any refused call or any refusal count above zero |

The lane is S1X lane R under `SPEC_S1X.md` and amendments 1 to 4 (`a8079d1a`, `6f8d6801`, `193f9142` and before), at
`kernel.wasm` sha256 `6e83934a1fb0c82e…`. A read is taken on the lane only after lane R's letter.

## 2. G-PIN's plant, replaced

**The stake's text:** "*Plant:* G2's plane along `e_1` must not give `(Gamma, 0, 0)` on any mode."

**Why it cannot be built.** `Block`, and so lane R, reads only the diagonal plane `x1 + x2 + x3 = sigma`. A plane along `e_1`
exists only on MOVING-READ-1's full box (`BoxWalk`), whose dimension at `L = 12` is 27,648. Class rates over 512 beats there need
density matrices of that size. A spin axis of `e_1` is reachable, but T2 keeps it `(Gamma', 0, 0)`, so it would not be convicted.

**The plant now.** AS1 (iii)'s test, `(Gamma, <= z_R, <= z_R)`, on **carrier X**:
- the carrier is V-C with sub-step 0 at its original size (the frozen driver's `bad[0].1 /= 3.0`);
- the class vectors are built on X's own band `+`, by AS1's construction;
- the reads are G-PIN's own: AS1's plane schedule, place 0, at `h` and `h/2`;
- the modes are AS1's 1,296, less any that has no band `+` on X (counted and printed).

It must **not** give `(Gamma, <= z_R, <= z_R)` on every mode. The failing outcome is stated with numbers: the count of modes
that fail, and the range of the larger unread-class `|a(h)|` per mode against `z_R`. **The sector it is nonzero in:** classes
1 and 2. X's one-half-cell hop moves every class (G-B2's plant, 3 of 3), so the walk alone carries weight from the read class
into them. Convicted when the count is at least one.

G-ORDER's plant (D8) has the same kind of fault: one block carries one spin axis. It waits for D8 and is ruled in its own
amendment. It is not on the path of the smallest decisive run.

## 3. `z_R` and G-PIN's zero row

**Where `z_R` comes from.** `z_R = 5 n eps / h = 1.3642421e-11`. It is the stake's rounding model: rounding moves `ln F` by at
most `n eps` a beat (`n = 48` terms into one density entry), so a fitted slope by at most `n eps`, and `a(h)` by at most
`5 n eps / h`. The model is about the arithmetic of a beat, not about the instrument's operation order. It bounds the residue
of an exact zero in any f64 evaluation of the beat, the lane's included.

**What the kernel carries.** SPEC_S1X amendment 4 bounds the kernel's rate against the instrument's by `e_first`. For an
unread class that is `3.448e-11` at `h = 2/512`. That bound matters where a gate compares the kernel with an *instrument
value*. G-PIN's row compares the kernel with an *exact zero* through `z_R`, so `e_first` does not enter it.
- **`|a| <= z_R` stands as staked**, for G-PIN's other two classes, for D7's untouched classes and for D8. A residue above it
  is a fault of the build or of the model, read as the stake says.
- **"Their printed values `<= 3.248e-13`" is an instrument value, and the kernel can cross it with no fault.** It moves
  beside. The gate prints the kernel's largest unread-class `|a|` with its ratio to `3.248e-13` and to the zero bar
  `3.543e-13`. It decides nothing.
- **"`Gamma_1 = 1.194707e-1` on 1296 of 1296"** is read as amendment 4's class V: the kernel's value prints to the record's
  digits, so `|kernel - printed| <= 0.5u`.
- **"Bit for bit with the referee"** means `br1ref answer kernel` (walkr's kernel mode), on the 32 drawn modes.

## 4. What was seen before this was written

- **Host gates run before the binding.** They are host arithmetic only, at no lane or referee read.
  - G-SCHED: green. D7a and D7b give `0, 2, 1` one step every `N` at all five `N`; D8 gives `{0, 1}` every beat. Its plant
    (drift dropped) was convicted.
  - G-ARITH: green. The host and the referee stage agree on 6 of 6 lines to seven figures (`f`, `ell = 1.1979167e-1`,
    `f (1 - 3f)`, `z_R`, `z_W`, and the fifteen `sigma_l(N)` with their predictions, equal to the stake's tables). Its plant
    (class sequence `0, 1, 2`) was convicted.
  - G-B2: green. The screw moves 0 of 3 classes, the reversal 2 of 3, the one-cell shift 3 of 3. Its plant (a one-half-cell
    hop) moves 3 of 3 and was convicted.
- **Checks off the campaign's point** (`L = 9`, 8 beats, one `h`):
  - V-C: 3,240 `B` and `D` requests bit-equal between the WebAssembly kernel and walkr's kernel mode, and within `5.44e-15`
    of the frozen referee.
  - Carrier X: 1,620 `B` requests bit-equal between the two, with 540 of 540 modes having a band `+`.
- **G-PIN's 32 modes** were drawn by splitmix64 with seed `0x131`, fixed before any read: 45 130 233 256 288 314 334 346 347
  390 397 491 645 694 701 709 813 854 856 869 955 979 996 1054 1092 1157 1176 1207 1210 1229 1280 1295.
- **The same box, read for lane R's own gate.** SPEC_S1X's XR3 (1) (amendment 4) read MOVING-READ-1's AS1 at `L = 12` on
  the WebAssembly kernel. The schedule is the one G-PIN reads, at `h` and `h/2`. It gave:
  - `Gamma_1` in `[1.194707e-1, 1.194707e-1]`;
  - the unread classes at most `4.579e-13`, which is 1.292 times the zero bar `3.543e-13` and 0.0336 times `z_R`;
  - 1289 of 1296 modes under the bare zero bar, and 1296 of 1296 under amendment 4's rule.
  So G-PIN's first-order numbers on the lane were seen before this was written, and the crossing of `3.248e-13` in section 3
  is a seen value. No `h/4` series, no drifting plane, no second read, no carrier X at `L = 12`, no G-FLOOR, G-OCT or `D`
  request at `L = 12`, and nothing of D7 or D8 was read on the lane or on the referee.
