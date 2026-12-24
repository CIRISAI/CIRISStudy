# KEPT-READ-1 amendment 2 (2026-12-15): G-PLACE reads the stored places

witness: `ReadStack.kept_three_thirds`, `NuOrbits.three_orbits` (as the stake). Committed alone, after the read, before the
rerun below.

**What was seen.** Every gate green with its plant convicted (`KEPT_READ1_RESULTS.md`, `kept_read1/logs/gates.out`): G-FORK,
G-TURN, G-BEAT, G-SERIES, G-PLACE, G-KEPT, G-MIX, G-FRESH, G-REPLAY-A8, G-MODE, G-RANGE (least `F` `0.418780`), G-ZERO. The
read, twice and byte-equal: M3K MINUS, `Delta = +1.594597168e-4` (`3f24e6948982e840`), bar `7.8799e-13`, `F_min 0.418780`;
C1K holds, `+1.569253792e-3`; beside (i), the beat with a fresh reader each frame, `-9.033518790e-5` (PLUS); beside (ii), one
frame repeated with the kept reader, `+6.481244725e-4` (MINUS); the CPT distance `1.7e-15`.

The forecast was PLUS; the read fired MINUS; this amendment comes after that read. Its source is HOP-READ-1's review,
`hop_read1/REVIEW.md`, item 2, which also asked for a plant that changes the spacing of the places. The log does not print
how far the shifted series' `F` differed from the referee's.

**The fault.** Both sides of G-PLACE were circular. Its green side checked the host's `sig(b)` against `(2b) mod 32`, the
same formula, and never read the place `series` passed. Its plant (every place shifted one cell) was convicted by its series
differing from the referee's; the members are single-`m` translation eigenstates, the walk commutes with translation, and a
common shift of every place conjugates every turn by one translation, a diagonal phase in `m`, so `F` is unchanged in exact
arithmetic and the plant's series differed only through the rounding of the phases. The gate did not convict the plant by
its own read.

**The amendment.** The stake's "the fork's stored place" becomes the place argument the host passes to `sxr_turn`: the fork
stores no place (`sigma2` is a parameter of `sxr_turn` only). G-PLACE (EXACT) runs G-SERIES's carrier (the third pair's
`k1 = +pi/4` member, kept reader, the beat, 6 beats), records the `sigma2` of each of its 36 `sxr_turn` calls (18 frames,
two signs), and is green only if all 36 equal `2b mod 32` for their frame `b`, with G-SERIES green. Plant: the same series run
with every place shifted one cell (`shift: 2`), its passed places recorded and read against `2b mod 32`: convicted by the
place read.

**The replay gate (G-REPLAY-K).** The host gains the place recording and a stage `place2`, and nothing else. On the new host
every gate stage reruns, and `read` runs twice; the two new reads must equal each other and `logs/read_1.txt` byte for byte
(scheduler lines removed), and the series log's lines other than G-PLACE's must equal `logs/series.txt`. Any byte that
differs, or a red G-PLACE, makes the read NOT-READ under the stake. Both host sha256 values are recorded.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-PROVENANCE-OVERREACH (the results record both host sha256 values, the fork's and the
referee binary's, and claim nothing about a file not hashed). The sector the plant acts on is the quantity the gate reads: the stored places; the
plant's fault (a one-cell shift) is nonzero in it at every frame, on the carrier of record.

plants: G-PLACE's plant names its carrier (the staked series of the third pair's `k1 = +pi/4` member) and the sector it is
nonzero in (the stored places).

**Review.** One adversarial review (`kept_read1/REVIEW_A2.md`): one blocker (the replay was not a gate), three major, three
minor; all fixed here in one pass.

Nothing else changes.
