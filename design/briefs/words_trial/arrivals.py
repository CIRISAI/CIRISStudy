"""Says when a node first held each study row of one signer, from the node's own store file. Code only. Reads only.

usage: python3 -I arrivals.py STORE_FILE [GAP_SECONDS]

STORE_FILE is a copy of a stopped node's `data/ciris_engine.db`, with its write-ahead file beside it where it has one.
CIRISPersist keeps, for each statement, the time it first held it (`first_held_us`) and admitted it (`admitted_us`),
in microseconds. The rows are put in the order of that time, and a new stretch begins where more than GAP_SECONDS, 20
unless given, pass with no row. Times are counted from the first row.
"""
import collections
import sqlite3
import sys
import time


def main(argv):
    gap = float(argv[1]) if len(argv) > 1 else 20.0
    store = sqlite3.connect("file:%s?mode=ro" % argv[0], uri=True)
    others = collections.Counter(r[0] or "(no family)" for r in store.execute(
        "select family from ceg_statements where family is null or family not like 'study:%'"))
    rows = store.execute("select family, iss, placement, first_held_us, admitted_us, length(bytes) from ceg_statements "
                         "where family like 'study:%'").fetchall()
    print("%d study rows, of %d signer(s); by family: %s; by placement: %s; bytes: %d, from %d to %d a row"
          % (len(rows), len({r[1] for r in rows}), dict(sorted(collections.Counter(r[0] for r in rows).items())),
             dict(collections.Counter(r[2] for r in rows)), sum(r[5] for r in rows), min(r[5] for r in rows), max(r[5] for r in rows)))
    print("other statements in the store: %d; by family: %s" % (sum(others.values()), dict(sorted(others.items()))))
    first = min(r[3] for r in rows)
    print("the first row was first held at %s UTC" % time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime(first / 1e6)))
    for name, col in (("first held", 3), ("admitted", 4)):
        times = sorted(r[col] for r in rows)
        zero = times[0]
        print("%s: stretches with no more than %.0f s between two rows, counted from the first row" % (name, gap))
        start, last, n, total = zero, zero, 0, 0
        for t in times + [None]:
            if t is None or t - last > gap * 1e6:
                total += n
                print("  %8.1f s to %8.1f s: %6d rows, %6d in all" % ((start - zero) / 1e6, (last - zero) / 1e6, n, total))
                if t is None:
                    break
                start, n = t, 0
            last = t
            n += 1


if __name__ == "__main__":
    main(sys.argv[1:])
