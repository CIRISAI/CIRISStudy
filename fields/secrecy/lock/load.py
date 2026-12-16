#!/usr/bin/env python3
"""Put this harvest's evidence and experiments in its store, ready for statements to be harvested from.

    python3 load.py

Reads evidence.tsv, experiments.json, findings.tsv and rerun.tsv. Writes store/experiments/ID.json, one for each experiment,
and store/files.jsonl, which says where every file is. No statement is written here.
"""
import csv, json, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "harness"))
from store import Store, digest, write


def table(name):
    with (HERE / name).open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


data = json.loads((HERE / "experiments.json").read_text(encoding="utf-8"))
store, files = HERE / "store", {}
(store / "experiments").mkdir(parents=True, exist_ok=True)

for e in table("evidence.tsv"):
    d = "sha-256:" + e["sha256"]
    if d in files:                          # the same bytes in a second place, such as a version and its copy in history/
        files[d].setdefault("also", []).append({"kind": e["kind"], "commit": e["commit"], "date": e["date"], "at": e["path"]})
    else:
        files[d] = {"digest": d, "kind": e["kind"], "repo": data["repo"], "commit": e["commit"], "date": e["date"], "at": e["path"]}
for p in sorted((HERE / "recovered").glob("*.rs")):
    d = digest(p.read_bytes())
    files.setdefault(d, {"digest": d, "kind": "recovered", "path": "../recovered/" + p.name})

found, again = {}, {}
for f in table("findings.tsv"):
    found.setdefault(f.pop("experiment"), []).append(f)
for r in table("rerun.tsv"):
    again.setdefault(r.pop("experiment"), []).append({
        "version": r["version"], "tests": r["tests"].split(), "run": int(r["run"]), "passed": int(r["passed"]),
        "failed": r["failed"].split(), "not_finished": r["not_finished"]})

keep = set()
for e in data["experiments"]:
    body = {"spec": "ciris/study-experiment/0", "repo": data["repo"], "read_at": data["commit"], **e,
            "findings": found.pop(e["id"], []),
            "rerun": again.pop(e["id"], None) or {"missing": "there is no test here that this machine ran again"}}
    b = (json.dumps(body, ensure_ascii=False, indent=1, sort_keys=True) + "\n").encode()
    (store / "experiments" / (e["id"] + ".json")).write_bytes(b)
    files[digest(b)] = {"digest": digest(b), "kind": "experiment", "date": e["date"], "path": "experiments/%s.json" % e["id"]}
    keep.add(e["id"])
if found or again:
    raise SystemExit("belongs to no experiment: %s" % sorted(set(found) | set(again)))
for p in (store / "experiments").glob("*.json"):
    if p.stem not in keep:
        raise SystemExit("%s is no longer in experiments.json: look at it before it goes" % p.name)
write(store / "files.jsonl", sorted(files.values(), key=lambda f: (f["kind"], f.get("path") or f["at"], f["digest"])))
(store / "records").mkdir(exist_ok=True)
s = Store(store).make()
bad = s.check()
print("%d experiments, %d files, %d records, %d wrong" % (len(keep), len(s.files), len(s.bytes), len(bad)))
print("\n".join(bad))
sys.exit(1 if bad else 0)
