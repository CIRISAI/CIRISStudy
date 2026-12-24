"""Counts the files of the stores and their sizes: what a row names, what a store holds, and what waits. Code only. Reads only.

usage: python3 -I sizes.py ROOT BLOBS

ROOT is a checkout of this repository. BLOBS is a folder that holds, each under the 64 hex digits of its SHA-256, the
files a row cites and no store holds: the folder `fetch.py` or `fetch_git.py` filled. A file is hashed before it is counted.
"""
import collections
import hashlib
import json
import pathlib
import sys


def sizes(name, items):
    """One line for a set of files, each (digest, length)."""
    lengths = sorted(n for _, n in items)
    if not lengths:
        print("%s: none" % name)
        return
    print("%s: %d, %d bytes; over 16,384 bytes: %d; the largest: %d"
          % (name, len(lengths), sum(lengths), sum(1 for n in lengths if n > 16384), lengths[-1]))


def main(argv):
    root, blobs = pathlib.Path(argv[0]), pathlib.Path(argv[1])
    stores = sorted(p.parent for p in root.glob("fields/*/*/store/rows.jsonl"))
    records, held, named, rows, waiting = {}, {}, {}, [], 0
    lines = collections.Counter()
    by_repo = collections.Counter()
    commits, commit_texts, odd = set(), 0, 0
    waiting_bytes = 0
    for s in stores:
        own = {}
        for f in sorted((s / "records").glob("*.json")):
            b = f.read_bytes()
            own[f.stem] = ("sha-256:" + hashlib.sha256(b).hexdigest(), len(b))
        records.update({(str(s), k): v for k, v in own.items()})
        for line in (s / "files.jsonl").read_text().splitlines() if (s / "files.jsonl").exists() else []:
            x = json.loads(line)
            if "path" in x:
                lines["with a path"] += 1
                b = (s / x["path"]).read_bytes()
                assert "sha-256:" + hashlib.sha256(b).hexdigest() == x["digest"], x["path"]
                held[x["digest"]] = len(b)
            else:
                lines["with a repository, a commit and a path"] += 1
                lines["of them with a second place"] += 1 if x.get("also") else 0
                by_repo[x["repo"]] += 1
                for c in [x["commit"]] + [a["commit"] for a in x.get("also", [])]:
                    commits.add((x["repo"], c))
                    commit_texts += 1
                    odd += not (len(c) == 40 and set(c) <= set("0123456789abcdef"))
                named.setdefault(x["digest"], x.get("kind"))
        for line in (s / "rows.jsonl").read_text().splitlines():
            r = json.loads(line)
            rows.append((str(s), r["payload"]["record"], r["payload"]["evidence_refs"]))
        if (s / "waiting.jsonl").exists():
            for line in (s / "waiting.jsonl").read_text().splitlines():
                w = json.loads(line)
                waiting += 1
                waiting_bytes += own[w["record"]][1]
    print("%d stores, %d record files, %d rows, %d records that wait and have no row" % (len(stores), len(records), len(rows), waiting))
    sizes("record files, all", list(records.values()))
    first = {}
    for (s, record, refs) in rows:
        assert records[(s, record)][0] == refs[0], record
        first[refs[0]] = records[(s, record)][1]
    sizes("record files a row names, its first digest", list(first.items()))
    print("record files no row names: %d, %d bytes" % (len(records) - len(first), waiting_bytes))
    cited = {d for (_, _, refs) in rows for d in refs[1:]}
    cited_held = {d: held[d] for d in cited if d in held}
    lack = sorted(d for d in cited if d not in held and d not in first)
    lacked = {}
    for d in lack:
        b = (blobs / d.split(":", 1)[1]).read_bytes()
        assert "sha-256:" + hashlib.sha256(b).hexdigest() == d, d
        lacked[d] = len(b)
    sizes("other files a row cites, held by a store", list(cited_held.items()))
    sizes("other files a row cites, held by no store", list(lacked.items()))
    ordered = sorted(lacked.values())
    mid = len(ordered) // 2
    print("  of those held by no store, the two sizes in the middle: %d and %d; by the kind its first line gives: %s"
          % (ordered[mid - 1], ordered[mid], dict(sorted(collections.Counter(named[d] for d in lack).items()))))
    every = dict(first)
    every.update(cited_held)
    every.update(lacked)
    sizes("every file a row names", list(every.items()))
    allf = {v[0]: v[1] for v in records.values()}
    allf.update(cited_held)
    allf.update(lacked)
    sizes("those and the record files no row names", list(allf.items()))
    asked = [every[d] for (_, _, refs) in rows for d in refs]
    print("a file counted once for each row that names it: %d, %d bytes" % (len(asked), sum(asked)))
    most = collections.Counter(d for (_, _, refs) in rows for d in refs[1:]).most_common(1)[0]
    print("the file most rows cite: %d rows, %d bytes" % (most[1], every[most[0]]))
    print("lines of the files.jsonl: %s" % dict(lines))
    print("  by repository: %s" % dict(by_repo.most_common()))
    print("  files so named: %d; of them a row cites: %d" % (len(named), len(lack)))
    print("  places given: %d, at %d commits; commits that are not 40 hex digits in lower case: %d" % (commit_texts, len(commits), odd))


if __name__ == "__main__":
    main(sys.argv[1:])
