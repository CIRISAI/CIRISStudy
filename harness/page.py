#!/usr/bin/env python3
"""Write docs/data.json, which the graph page draws. Code only.

    page.py [RUN ...]

Every study comes from the stores under fields/. Statements come from the harvest runs named, in order: where two runs finished the
same part, the later one counts. The rows are the ones harness/store.py would make, worked out in a folder that is thrown away.
"""
import collections, json, shutil, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from store import Store

WORDS = {"reader's test": "test", "reference": "code", "old reference": "code", "old page": "page", "proof": "proof", "report": "report", "plan": "plan"}


def main(runs):
    parts = collections.OrderedDict()
    for r in runs:
        got = collections.defaultdict(list)
        for x in json.loads((HERE / "runs" / r / "report.json").read_text(encoding="utf-8")):
            got[x["part"]].append(x)
        parts.update({p: L for p, L in got.items() if p not in parts or all(x["pile"] != "not sorted" for x in L)})
    said = collections.defaultdict(list)
    for L in parts.values():
        for x in L:
            said[x["record"]["grounds"][0]["ref"]["file"]["value"]].append(x)
    studies, files, rows = [], {}, 0
    for store in sorted((HERE.parent / "fields").glob("*/*/store")):
        field, source = store.parts[-3], store.parts[-2]
        known = {}
        for line in (store / "files.jsonl").read_text(encoding="utf-8").splitlines():
            f = json.loads(line)
            known[f["digest"]] = f
        by_path = {}
        for d, f in known.items():
            for at in [f] + f.get("also", []):
                if at.get("at"):
                    by_path.setdefault(at["at"], {})[d] = at
        here = []
        for d, f in known.items():
            if f["kind"] != "experiment":
                continue
            e = json.loads((store / f["path"]).read_bytes())
            refs = [("report", "sha-256:" + e["report_sha256"])]
            refs += [("plan", "sha-256:" + p["sha256"]) for p in e["expected"]] if isinstance(e["expected"], list) else []
            if e.get("object_sha256"):
                refs.append(("what was read", "sha-256:" + e["object_sha256"]))
            for t in e["tests"]:
                now = [x for x, at in by_path.get(t, {}).items()]
                refs += [("test", x) for x in now[-1:]]
            for role, r in refs:
                k = known[r]
                files.setdefault(r, {"kind": WORDS.get(k["kind"], k["kind"]), "at": k.get("at") or k.get("path"), "repo": e["repo"], "commit": k.get("commit") or e["read_at"], "date": k.get("date", "")[:10]})
            here.append((d, e, refs))
        mine = [x for d, _, _ in here for x in said.get(d[8:], [])]
        row = {}
        if mine:
            with tempfile.TemporaryDirectory() as t:
                copy = Path(t) / "store"
                shutil.copytree(store, copy)
                (Path(t) / "new").mkdir()
                for x in mine:
                    (Path(t) / "new" / (x["id"] + ".json")).write_text(json.dumps(x["record"]), encoding="utf-8")
                s = Store(copy).add(Path(t) / "new")
                row = {r["payload"]["record"]: r["payload"] for r in s.rows}
                rows += len(row)
        for d, e, refs in here:
            st = []
            for x in said.get(d[8:], []):
                r, p = x["record"], x["record"]["grounds"][1]["ref"]["place"]
                st.append({"id": r["id"], "says": r["says"], "when": r["when"].split(". ", 1)[-1], "strength": r["strength"], "kind": r["kind"],
                           "quote": r["grounds"][1]["how"].replace("the report says: ", "", 1), "line": int(p["at"].split()[-1]),
                           "disputed": x["pile"] == "disputed", "refs": (row.get(r["id"]) or {}).get("evidence_refs", []), "type": (row.get(r["id"]) or {}).get("attestation_type", "scores")})
            plans = e["expected"] if isinstance(e["expected"], list) else []
            studies.append({"id": e["id"], "field": field, "source": source, "asked": e["asked"], "date": e.get("first_on_record", e["date"])[:10], "digest": d,
                            "repo": e["repo"], "commit": e["read_at"], "report": e["report"], "refs": [[a, b] for a, b in dict.fromkeys(refs)],
                            "planned": any(p["before_the_report"] for p in plans), "says": st,
                            "parts": [] if st else [f["words"] for f in e["findings"]]})
    studies.sort(key=lambda s: (s["date"], s["field"], s["id"]))
    out = HERE.parent / "docs" / "data.json"
    out.write_text(json.dumps({"studies": studies, "files": files}, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print("%d studies, %d files, %d statements, %d rows, %d KB" % (len(studies), len(files), sum(len(s["says"]) for s in studies), rows, out.stat().st_size // 1024))


if __name__ == "__main__":
    main(sys.argv[1:])
