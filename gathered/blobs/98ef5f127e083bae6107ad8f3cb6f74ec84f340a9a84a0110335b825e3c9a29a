# ONE-READ-1, WC's kind 0 pass: the first job's stop, and the restart (amendment 5, item 6)

2026-12-09. A record of the tiers line, owed under amendment 5, item 6 ("A host stopped ... before its rows are printed has not
read. Its stop is recorded"). It is not a ruling and moves no row, bar or branch.

**The order, plainly: this record is committed after the second job started, and after it finished** (`fadc5bf9`, its outputs) and
after the operator pass (`9c461d56`). It should have been committed alone before the second job's first session. That is a slip in
order. A one-line note of the stop went into the tiers log inside `9c461d56`, not alone.

**What stopped the first job.** Scheduler job `094133-914a8c`, started 09:41 on 2026-12-09: the host `oneread_wc.mjs` of
`07481964` (`omega/one-read1-run`), run from a working copy exported to the tiers line's scratch folder with `git archive 07481964`
of `engine`, `conformance/omega/one_read1` and the stake. The copy lacked `conformance/omega/NODES_READ1_RUN.txt`, which the host
reads for G5's record lines. The job ran 62 sessions, each replayed equal on `Words` (kernel mode), and stopped after 61 s on
`ENOENT` for that file, exit 1. It was a missing file in the working copy, not a replay difference and not a refusal. It printed no
row and wrote no `tier_WC` file; the 62 call logs it left were overwritten by the second job's.

**What changed before the second job.**
- The missing file was supplied from `07481964` (`git archive 07481964 conformance/omega/NODES_READ1_RUN.txt`). Nothing of the host,
  the referee or the kernel changed.
- A resubmission at 09:43 (`094300-be13d5`, declared peak 6 GB) waited in the queue and was cancelled by exact PID before it started;
  it made no call.
- The declared peak went from 6 GB to 2 GB (the first job's measured peak was 0.23 GB), and node's heap flag from
  `--max-old-space-size=5120` to `2560`.

**The second job.** `095254-5a4e9c`, started 09:52:54, read the pass from the first session: 123 sessions, 40,722,592 calls, 0
refused, 0 differing, outputs at `fadc5bf9`. Its first 62 sessions carry the same names, call counts and sha256 as the first job's,
62 of 62, compared from the two jobs' printed session lines (the lead session made the same comparison on the logs).
