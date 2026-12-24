# PRICE-FORM-1 amendment 3: levels 5 and 6 on the kernel tier L2, on the GPU kernel's native layout

2026-12-07. Committed alone, before any level-5 or level-6 value is computed through L2, once `L2_RESULTS.md` and
`SPEC_L2_AMEND2.md` are committed (branch `kernel/l2-build`, `99e6bdbe` and `969b1885`). The draft of 2026-12-06 was
reviewed with the kernel amendment; the replacements below are those `SPEC_L2_AMEND2.md` section 8 lists.

**What was seen:** every L2 gate and rate named in `SPEC_L2_AMEND2.md` section 1; route R's levels 2, 3 and 4; this
stake's status record (`PRICE_FORM1_STATUS.md`, `D_FP`, `D_dir`, G-OLD, G-CAL). No level-5 or level-6 value of any
source.

## 1. What changes

**Levels 5 and 6 of the main test may be computed through L2** (P at offset 0, the census name `Cc00o0`,
`SPEC_L2.md` section 3, levels 5 and 6, which are this stake's definitions): by the GPU kernel's native layout
under `SPEC_L2_AMEND2.md`. The source is named in the run record with the digests of `kernel.wasm` and of the GPU
binary.

**`D_FP` and `D_dir` carry over** (PRICE-FORM-2's G-ORDER (i) asks this amendment to say). They are properties of the
point rule: the change in the integral when the radial rule and the direction rule are refined, measured on the Rust
instrument. The kernel computes the same rule: by G-L2 (ii) its level-`k` integral equals route R's within `1e-8` in
`PV`, four orders below `|D_dir| = 3.6e-5`. So `D_FP = -1.0738e-4` and `D_dir = +3.5588e-5` are read into `E` for
the kernel's levels 5 and 6 as measured.

**One source for the sequence.** When this amendment is in use, Aitken's rule and G-MODE read `I3`, `I4`,
`I5`, `I6` from L2, always: `I3` and `I4` are L2's own, made by the same build for gate G-L2 below, and the
banked `I3`, `I4` are that gate's reference. Any level the instrument has printed (level 5, if it ran before
this amendment was committed) is printed beside L2's value of the same level, with the check
`|PV_j(L2) - PV_j(instrument)| < 1e-8` on each axis; the branch reads L2's.

**A new gate, G-L2, read before any branch with the other gates:**
- (i) `L2_RESULTS.md` and `L2GPU_NATIVE_RESULTS.md` read every bit gate green and every plant caught, the gates of
  `SPEC_L2_AMEND2.md` section 6 are green on the build that runs, and the run record names the digests of
  `kernel.wasm` and of the GPU binary;
- (ii) certified equality with route R: the producing source, in the same build, reproduces route R on P at
  levels 2, 3 and 4 within `SPEC_L2.md` L2G3's bars (`X_j` within `1e-10` of `0.0204695950, 0.0204696000,
  0.0204695958`; `0.0205132497, 0.0205132448, 0.0205132440`; `0.0205137979, 0.0205137930, 0.0205137922`;
  `PV_j` within `1e-8` of the printed values on each axis; the volume of `F` within `1e-8` of `4.95968318`),
  with the point counts `11,400,000`, `60,450,624`, `95,551,488` read as the sums of the counts the
  directions return;
- (iii) the audit L2G7 is green on the level-5 and level-6 runs (coverage, every direction's volume against
  the kernel's `l2_vol_dir`, the quadrupole, the sampled partials).
A red G-L2 is NOT READ.

**How the frozen gates read an L2 run.**
- G-COUNT5 reads the counts the L2 run's directions actually return (L2G7 (i)), not `l2_ndir()`: level 5
  `311,904` directions, `450` radial points, `140,356,800` points; and, for level 6, `418,176`, `468`,
  `195,706,368`.
- G-SUB is run on the producing generator (the kernel's, and the lane's where the lane produces level 5):
  the 10,000 drawn level-4 points are found among level 5's through the level-4-to-level-5 index map, computed
  from the dyadic definition (edge `2^-i` of level 4 is edge `2^-i` of level 5), not from the ED arrays a
  plant may edit; position and weight to `1e-15` relative, and the integrand there equal to the level-4
  integrand to `1e-12`.
- G-F5 reads the volume and the quadrupole integrals from the L2 run's channels 3 to 6; the derivative
  self-check at the ten points is the instrument's `selfcheck`, which does not depend on the level.
- G-AX5 reads the L2 run's `X_j`.
- G-OLD, G-FP, G-CAL, FP and FP-dir are unchanged and stay on the instrument.

**Plants.** M1 (one direction cell dropped: the 36 directions of the panel pair `u, v in [1/2, 1]` on the
pyramid `+e_0`), M2 (level 5 left at level 4's rule), M3 (the wedge depth left at 15) and M5 (level 4 silently
at level 5's settings) are installed in L2's rule as well as in the instrument's, and must convict the same
gates. Under L2, M1 is convicted by G-COUNT5 because G-COUNT5 reads the returned counts (short by
`36 x 450 = 16,200`), and M5 by G-L2(ii) (level 4's returned count `140,356,800` against `95,551,488`). M4 (a
panel shift in `u`) is installed in the producing generator and convicted by G-SUB, whose index map does not
read the edited edges. New: **M12**, an L2 level-5 run with the partials of `SPEC_L2.md`'s named direction
`d* = 102,822` (level 5; its volume share about `1e-4`, printed) zeroed, with the audit seed chosen so that
`d*` is outside the sampled directions, must turn G-L2(iii) (that direction's volume against `l2_vol_dir`)
and G-F5 (the volume) red; **M13**, the native layout built with `SPEC_L2.md`'s LP14 (a contact pair left
out), must turn G-L2(ii) red.

**The memory clauses.** The stake runs level 5 "beside the census under that cap or after the census's
stage 2" and amendment 2 runs level 6 "after census stage 2 (peak about 15.7 GB)". Both conditions exist
because `gen_points` holds every point. An L2 run on the GPU holds a fixed device memory (`7.6 GB` at level 2,
about `10.9 GB` from level 3 on, measured by `SPEC_L2_AMEND2.md`'s G-FIT (c), inside its `12 GB` budget) and under
`1 GB` of host memory. For an L2 run the two clauses are replaced by `SPEC_L2.md` section 12 (the
scheduler, and the graphics processor's rule against LOCK-ENTROPY and ARRAY-DRIVE-1). The main test's branch
is still not read before level 6. Moving levels 5 and 6 ahead of census stage 2 changes no blindness: that
ordering existed for memory only.

G-CAL's `m = 18` run stays on the instrument, so the memory clause, with its `11.2 GB` peak, still governs
that run.

## 2. What does not change

The question, the hypothesis, the definitions of levels 5 and 6, the extrapolation rule and `E` (amendment
2), G-MODE, the branches and their order, plants M6 to M11, the second instrument's printed line, and the
whole secondary test.
