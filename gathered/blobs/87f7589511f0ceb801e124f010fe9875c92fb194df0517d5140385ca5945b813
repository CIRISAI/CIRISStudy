# ONE-READ-1: TS's rows read again, in amendment 7's order

2026-12-09, by the lead session, on the research lead's question "Why no reread?". This replaces the "no reread" of
`ONE_READ1_RULING_ORDER.md`: the read is a replay on a certified kernel, it takes 42 seconds, and reading it again in
the order amendment 7 sets is a stronger record than a ruling that excuses the order.

**Order.** The binding's check first (`oneread_ts_notd.sh` at `kernel/ts-build` `96f04637`): PASS, 32 bound lines byte
for byte, kernel `06805289f41893112783271144a4a70871bec4987170d4c1d6a8219a36e95a24` (`ts_notd_reread.txt`). Then the
staked read, twice, on that kernel with the host at `85fc1c0f` (scheduler job "ONE-READ-1 TS reread in order").

**Result.** 98 sessions, 8,110 calls, 0 refused, 0 differing from the referee; 12 of 12 rows PASS; R1 at 18 of 18 points.

| read | lead word | `tier_ts.txt` against the read at `201b67f0` | record (`tier_ts.json`) | 94 call logs, 7,676 lines |
|---|---|---|---|---|
| 1 | the first read's, word for word | byte-identical (sha256 `afabf0a3…`) | equal in every field but the log paths and the gzip digests | equal in every line but the table files' directory |
| 2 | names amendment 7 and `TS_NOT_D.md` | equal but for the lead-word line (`tier_ts_reread.txt`) | the same, and the lead word | the same |

The host gained its `--tsgh` line and plant TP29 after the first read (`d21352cb`); read 1 being byte-identical shows
that change moved nothing on the staked path. TS's rows and branch ONE stand on a read made in order.
