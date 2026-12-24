# ONE-READ-1, amendment 3: the kernel bar of floor 4's two untouched classes is `z_R`

Frozen 2026-12-07, committed alone on main before any tier read of ONE-READ-1. It amends amendment 2 (`025662c4`), section 5 (d3),
in one bullet and one landing, and tightens the bar. Nothing else changes: no branch, no other bar, no grid point, no other row.

## What was seen when this was written

- Everything amendment 2 discloses, including the kernel value of lane R's own gate XR3 (1) (`2ff393f3` on `kernel/s1x-build`): the
  untouched classes of MOVING-READ-1's AS1 at `L = 12` read at most `4.579e-13` on the WebAssembly kernel through Channel::A.
- Why there is a third amendment. Amendment 2 was committed with (d3)'s kernel rule as `3.543e-13 + e_row`. The research lead had
  asked the drafter to weigh campaign 131's `z_R` for that row; the drafter's answer, with its reasons, reached the lead after the
  commit. No tier read of ONE-READ-1 was taken between the two commits.
- Against the three numbers, the kernel's `4.579e-13` reads `1.292` of the bare `3.543e-13`, `0.0131` of `3.543e-13 + e_row =
  3.484e-11`, and `0.0336` of `z_R = 1.3642e-11`. The rule below is written after that value was seen. `z_R` itself was frozen in
  campaign 131's stake (`13ffec5b`) before any kernel value existed.

## 1. The rule

**As amendment 2 left it** (section 5 (d3), "On the kernel"): the row reads `|Gamma| <= 3.543e-13 + e_row`, `e_row = 3.448e-11` for an
untouched class.

**Amended.** On the kernel and on the device, G4's and G6 (d)'s row for the two untouched classes reads

`|Gamma| <= z_R`, `z_R = 5 n eps / h = 1.3642e-11` (`n = 4L = 48`, `eps = 2^-52`, `h = 2/512`),

campaign 131's rounding bar for the rate of an exact zero (`BREAK_RANK_ONE1_STAKE.md`, frozen at `13ffec5b`: rounding moves `ln F` by
at most `n eps` a beat, so the fitted slope by at most `n eps`, and the once-extrapolated rate by at most `(4 + 1) n eps / h`). The
count `(Gamma, 0, 0)` on 1,296 of 1,296 uses the same bar per mode. The gate prints the kernel's value, its ratio to `z_R` and its
ratio to the bare `3.543e-13` beside the row, in every read.

**Why `z_R` and not `3.543e-13 + e_row`.** The untouched classes are zero in exact arithmetic (MOVING-READ-1's T1 and T2;
`one_class_read` in `OneClass.lean` for every member of the class). The row therefore asks how far rounding carries an exact zero in
an f64 evaluation of the beat. `z_R` answers that from `eps`, `n` and `h` alone, the same on the referee, the kernel and the device.
`3.543e-13 + e_row` answers a different question, the kernel's distance from the instrument, and rests on XR2 (b)'s `1.4e-14 t`,
which SPEC_S1X amendment 2 states as expected with room and does not prove. `z_R` is `2.6` times tighter.

**In plain words.** `z_R` is `38.5` times the campaign's `3.543e-13`, so on the kernel `z_R` sets what this row can detect. It is a
rounding model and not a worst case: amendment 2's worst-case bound on the same rows is `7.000e-11`, `5.1` times `z_R`. A kernel
residue above `z_R` is read as the stake reads a red gate, a fault of the build or of the model, and no staked read of floor 4 is
taken on that tier.

**Unchanged.** On the referee the row stays as frozen, `|Gamma| <= 3.543e-13`. Lane R's own record rows (SPEC_S1X amendment 4, class
R) keep that amendment's rule; this rule is the stake's.

## 2. The plant's landing on the kernel

**A2-P3**, an untouched class's rate lifted by twice the allowance. On the referee it is as amendment 2 wrote it (twice the bare bar,
0 of 1,296). On the kernel the lift is twice `z_R` (`+2.728e-11`): with residues of at most `4.579e-13` the row lands at least at
`1.966` times `z_R`, and the count reads 0 of 1,296. The plant **fails** if the row or the count stays green, and the run is then
FAULT. It is nonzero in the first untouched class of every mode.

misfits: M-PLANT-OBS (A2-P3's kernel landing is arithmetic on `z_R` and the kernel residue printed by lane R's own gate, on the
carrier of record), M-PLANT-SECTOR (the plant's nonzero states named above), M-SPINE-UNREAD (contacted: the row amended is a rounding
bar on a zero the spine proves; no spine statement is tested).

witness: one_class_read (OneClass: every member of the class gives rank one, so the two untouched classes are exact zeros and the row
is a rounding bar)
