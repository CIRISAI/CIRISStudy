#!/usr/bin/env python3
"""Put everything a harvest has a time for in one list, in order.

    timeline.py FOLDER          write FOLDER/timeline.tsv, and print it day by day

FOLDER is a source's folder under fields/. It reads changes.tsv, pulls.tsv and the store, and makes nothing up: a thing with no
time isn't in it. A time is when something was put on record, so the work itself came before it. Times are written in UTC.
"""
import csv, json, sys
from datetime import datetime, timezone
from pathlib import Path


def utc(x):
    return datetime.fromisoformat(x.replace("Z", "+00:00")).astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def rows(p):
    if not p.exists():
        return []
    with p.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def events(folder):
    """[(time, what, which, words, where it's from)]"""
    out = []
    for r in rows(folder / "changes.tsv"):
        out.append((utc(r["date"]), "file " + r["what"], r["path"], r["words"], "commit " + r["commit"][:12]))
    for r in rows(folder / "pulls.tsv"):
        for k in ("opened", "merged"):
            if r[k]:
                out.append((utc(r[k]), "pull request " + k, "#" + r["number"], r["title"], "GitHub"))
        if r["closed"] and not r["merged"]:
            out.append((utc(r["closed"]), "pull request closed", "#" + r["number"], r["title"], "GitHub"))
    for p in sorted((folder / "store/experiments").glob("*.json")):
        e = json.loads(p.read_bytes())
        n = {}
        for f in e["findings"]:
            n[f["kind"]] = n.get(f["kind"], 0) + 1
        out.append((utc(e["date"]), "experiment on record", e["id"], "%s: %s" % (e["asked"], ", ".join("%d %s" % (v, k) for k, v in n.items())), "commit " + e["commit"][:12]))
    for p in sorted((folder / "store/records").glob("*.json")):
        r = json.loads(p.read_bytes())
        if r.get("found"):
            at = r["found"] if "T" in r["found"] else r["found"] + "T00:00:00Z"
            out.append((utc(at), "finding", r["id"], r["says"], "harvested " + r.get("harvested", "")))
    return sorted(set(out))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    folder = Path(sys.argv[1])
    ev = events(folder)
    with (folder / "timeline.tsv").open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["time", "what", "which", "words", "from"])
        w.writerows(ev)
    print("%d events, %s to %s" % (len(ev), ev[0][0], ev[-1][0]))
    day = None
    for t, what, which, words, _ in ev:
        if what in ("experiment on record", "pull request merged"):
            if t[:10] != day:
                day = t[:10]
                print("\n" + day)
            print("  %s  %-28s %s" % (t[11:16], which, words[:120]))
