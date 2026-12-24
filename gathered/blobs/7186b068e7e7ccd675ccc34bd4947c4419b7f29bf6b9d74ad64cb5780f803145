# STABFID-3 Amendment 1 — S1 fired on the preregistration's own arithmetic error

*Frozen 2026-11-28 after the calibration gate ran and BEFORE any `n = 8` exhaustion was
executed. `STABFID3_PREREG.md` (`1fc874b`) is preserved unchanged.*

- `witness: CIRISHolon.Object.Closed, CIRISHolon.Object.NonFactoring, CIRISHolon.Object.nonfactoring_iff_not_closed`
- `misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-NULL-MISSTAKE, M-DEVICE-CLASS`
- **Carrier-sector statement (`M-PLANT-SECTOR`, `M-PLANT-OBS`):** The sector the plant acts on
  is nonzero in both calibration gates, unchanged from the preregistration: `P-GPU-FAULT` at
  `n = 6` and the exact `n = 7` regression run through the same integer Gaussian-FWHT kernel
  (`stabfid3_cuda.cu`) as the `n = 8` exhaustion.

## 1. What happened (recorded at full strength)
The calibration run reported:
- `S1`: enumerated `|S_8| = 41,780,418,451,200` vs the frozen constant `41,861,703,316,480` -> FAILED.
- `S2a`: `n = 7` `|CCZ> x |K_4^(3)>` = `81/256` in `1.060 s` -> MET.
- `S2b`: `P-GPU-FAULT` at `n = 6` = `225/512` (not `81/256`) -> MET, fault convicted.

The preregistration states the closed form `|S_n| = 2^n * prod_{j=1}^{n} (2^j + 1)` and then
writes its value wrong. Evaluated: `3*5*9*17*33*65*129*257 = 163,204,759,575`, times `2^8 = 256`
gives `41,780,418,451,200`, equal to the enumeration. The same formula gives `81,284,860,800` at
`n = 7`, equal to `STABFID-2`'s count. S1 as frozen is VOID by the preregistration's own error;
it did not convict the instrument. The ratio to the `n = 6` count (`315,057,600`) is exactly
`132,612` and replaces the `132,870` quoted in the preregistration's header.

## 2. Frozen changes
- **S1-A1:** The enumerated count must equal the closed form evaluated in exact integer
  arithmetic by the same executable (two routes: enumeration and formula), and equal
  `41,780,418,451,200`. *Kill:* any of the three disagree.
- **S2, S3 unchanged** (same state `|K_4^(3)> x |K_4^(3)>`, same baseline `81/256`, same
  branches (a) / (b), same kill `F < 81/256` or wall `> 1200 s`).
