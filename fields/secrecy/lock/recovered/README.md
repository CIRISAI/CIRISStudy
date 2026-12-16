# Recovered

Two pieces of evidence that CIRISLock doesn't hold. Both came from the saved sessions of the two readers who read link
version 1 on 13 December 2026. Nothing in CIRISLock was changed.

| File | What it is | Where it came from |
|---|---|---|
| `link1_claims_attacks.rs` | the claims reader's six attack tests. The report says "6 passed", and CIRISLock keeps another file of two | the command that wrote them, with the reader's own one-line repair applied |
| `cirislink_v1_as_read.rs` | link version 1 as both readers were given it | both readers opened the whole file, and the two copies are identical |

**The version kept is not quite the version read.** `history/cirislink_v1_broken.rs` in CIRISLock already has two small
changes: a round that is already held is refused as `RoundHeld` where it was `NoRound`, and a stored state whose value is
all zeros is refused.

| Tests | On the version read | On the version kept |
|---|---|---|
| the six recovered | 6 of 6 | 6 of 6 |
| `reports/link1_directed.rs`, the eight directed tests | 8 of 8 | 7 of 8: `m7_round_attempt_does_not_find_a_mixed_far_end` expects the old name |

So both reports were right about what they ran.
