# SPEC_S1X amendment 11 (DRAFT): lane D-W's `f = 7` on the kernel by `sxdw_mom_next`, for RIPPLES-3

DRAFT 2026-12-18, on branch `omega/ripples-enable` (from `origin/omega/ripples-reads` at `976ff8db`), committed alone before its
blind review and before RIPPLES-3's venue part (`conformance/omega/RIPPLES_VENUE.md`, part C), which takes effect only after this
file is frozen. Not reviewed, not frozen. **Nothing in it has been written, built or run. No read of RIPPLES-3 has been taken: no
moment `E_k` and no `sum U` of the doubling history at any `f`.** `SPEC_S1X.md` and amendments 1 to 10 stand in every line this
file does not replace. It adds no export, no page and no fragment: the kernel `4134a5bc...` is unchanged.

misfits: M-DEVICE-CLASS, M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-PROVENANCE-OVERREACH, M-FIRST-VIOLATION-ONLY,
M-VOLUME-SCALE, M-LOOP-BLIND, M-HOMOG.
- **M-DEVICE-CLASS.** The `f = 7` trees are held to the referee's bits, never to a tolerance; the device, when run, is held to them.
- **M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL.** XW-P7 names its gate, its carrier and its sector (section 3); it moves
  which sites enter a tree, not the order of a commutative pair.
- **M-PROVENANCE-OVERREACH.** Every file and line cited names bytes at a commit.
- **M-FIRST-VIOLATION-ONLY.** Every gate prints every red row.
- **M-VOLUME-SCALE.** Contacted by "cube": the cube is the reach of the history, `|D_a| <= h_f`, no box (amendment 9's own line).
- **M-LOOP-BLIND, M-HOMOG.** Contacted by "loop": program loops over sites; no holonomy is read and no region is chosen.

witness: none (a kernel contract: it moves which tier forms the `f = 7` trees and compares bits; RIPPLES-3 carries the spine's
witnesses)

## 1. What changes

1. **The `f = 7` trees on the kernel.** For a built `A_6` (doubling, `p = 0`, `r_0` in `{0, 1, 2}`), the six trees over all
   16,581,375 sites of `A_7` (`SPEC_S1X_AMEND9.md:82-83`) are formed by `sxdw_mom_next` over aligned ranges of `2^10` sites, the last
   partial, and the range trees combined by `sxc_pairsum` in the bound tree (`SPEC_S1X_AMEND7.md:108-116`). These are the bits the
   device's mode `mom` over `A_7` is audited against block by block, and G-BIT's comparand at `f = 7` (`SPEC_S1X_AMEND9.md:116-117`
   and section 7's G-BIT row).
2. **Section 7's G-UNITAL row** reads: doubling, `F = 6` on the kernel, and `f = 7` on the kernel by item 1 (the device's `F = 7`
   is no longer named).
3. **Section 9's letter (c) clause** "RIPPLES-3's reads at `f = 7` wait (the kernel holds `f <= 6`)" (`SPEC_S1X_AMEND9.md:204-205`)
   reads: at (c) RIPPLES-3's reads at `f = 7` are taken on the kernel by item 1. Letters (a) and (d) stand. XW6, XW-P4 and XW-P5
   keep their place in the lane's letter; whether they gate a read made on the kernel is the research lead's ruling
   (`conformance/omega/RIPPLES_LEAD_BRIEF.md`, section 2). XW6 and G-BIT have not run; letter (c) applies only after one reads red.
  Until the lead rules, `RIPPLES3_AMEND1.md:131-138` holds the `f = 7` reads.
4. **The replay.** Every `sxdw_mom_next` call of item 1 is replayed by `holon_unify::ripples_dw::moments_next` in kernel mode
   (`engine/crates/holon-unify/src/ripples_dw.rs:146`); one difference voids the run (`RIPPLES3_AMEND1.md:120-125`).

This amendment changes no RIPPLES-3 text; the venue's part C (`conformance/omega/RIPPLES_VENUE.md`) moves those reads.

## 2. Why the bits are the device's

`sxdw_mom_next` forms each site of `A_7` with `$sdw_site` from the built `A_6` and pushes its terms with `$sdw_terms`, the leaves the
device translates (`SPEC_S1X_AMEND9.md`, sections 4 and 5). XW1 holds `sxdw_mom_next` equal to the referee's `moments_next` on its
off-point list (`SPEC_S1X_AMEND9.md`, section 8). A range's tree on the kernel is one cascade, equal to its aligned block trees
combined (`SPEC_S1X_AMEND9.md`, section 1).

## 3. Gate and plant

- **XW7**: on the tripling list at `F = 4` and the off-point list `m = (1, 3, 5, 7, 9, 11)` (XW1's), `sxdw_mom_next` over every site
  of `A_(F + 1)` in aligned ranges of `2^10` combined by `sxc_pairsum`, against one `sxdw_mom_next` call over the whole cube and
  against the referee's `moments_next`; and on ruling 5's `f = 5` pins (`ydiv = 32`, `reach = 31`, `l = 243`), tree TL, the one tree
  that rounds there, at a non-dyadic `l` (`SPEC_S1X_AMEND9.md:26`, `:171`): EXACT.
- **XW-P7**: the ranges taken at `2^10 + 1` sites with the next range starting where the last ended plus one (one site dropped per
  boundary). Carrier: the runner's range loop. Nonzero in every tree whose dropped sites carry weight: `U` at every boundary site
  within the reach. XW7 must turn red.
- **XW-P7b**: the range trees combined left to right in place of `sxc_pairsum`. Carrier: the runner's combination. Nonzero in TL
  on ruling 5's `f = 5` pins, where TL's sums round. XW7 must turn red on TL.

The plant FAILS if XW7 stays green.

## 4. Memory

One instance of the joined kernel is 379 MB (`SPIKE_RIPPLES.md:279-280`, branch `kernel/final-spike`); `A_6` is 131,096,512 B of it
(`SPEC_S1X_AMEND9.md:82`). Each thread builds its own `A_6`.
