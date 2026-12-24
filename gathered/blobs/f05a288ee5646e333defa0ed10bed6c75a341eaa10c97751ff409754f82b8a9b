# NU-DOSE-1 amendment 3 (2026-12-14): G-RANGE's plant, and what its gate showed of the staked point

Committed alone, before the rerun.

**What was seen.** The run under amendment 2 (`nu_dose1_run` at eb5310a6): G-FORK, G-REPLAY, G-REF, G-CPT, G-MODE and
G-ZERO green, each plant convicted. G-RANGE green (every staked series has `F(512) >= 0.5`) but its plant not convicted: at
`h = 1` the third orbit's with member keeps `F(512) = 0.566406250`. The read saturates: the plane at even `sigma2` never
reads the other half-cell sublattice, which holds half the start (the stake's carrier says so), so no strength of this read
takes `F` far below one half. The plant was chosen, not derived. No line was read.

**What the gate printed at the staked point**, `F(512)` at `h = 2/512`: first orbit with `0.960950101`, against
`0.943062532`; third orbit with `0.942505148`, against `0.942502005`; rest `0.941301193`. These bear on the staked line: in
the third orbit the member moving with the read keeps `3.1e-6` more of its start after 512 frames than the member against
it. M3 reads the slope `G` over frames 64 to 512, not `F(512)`, and is read as staked; it is no longer blind, and the results
say so.

**The change.** G-RANGE's plant: the same series with the start vector scaled by `2^(-1/2)` (a fault in the fidelity, the
quantity the gate reads): `F` scales by `1/4`, so `F(512)` falls to about `0.236`, under `0.5`. Nothing else changes.
