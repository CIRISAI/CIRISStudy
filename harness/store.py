#!/usr/bin/env python3
"""Keep Study records as files, with the CEG row each one will become written beside them, unsigned.

    store.py add STORE FOLDER...      copy records in, then write the rows again
    store.py rows STORE               write rows.jsonl and waiting.jsonl again from what is there
    store.py check STORE              is every digest right, and does every row follow the rows it cites

A store is a folder:

    records/ID.json   one record each, byte for byte what its digest is of
    files.jsonl       every file the records cite: its digest, and where its bytes are
    also.json         optional: the other stores these records stand on, as paths from this one. A record held there counts
                      as held here, a row there counts as a row that came before, and a file listed there counts as listed
    rows.jsonl        one unsigned row for each record the checker can decide, with a row after the rows it cites
    waiting.jsonl     the records that get no row, and why

rows.jsonl and waiting.jsonl are made from the rest, so they can be thrown away and made again.

    from store import Store;  s = Store(path);  s.records, s.files, s.rows, s.waiting
"""
import hashlib, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "format"))
import study

SPEC = "ciris/study-store/0"
ONE = 10 ** 6                                # fixed6-score, CC 2.6.1.5
LATER = ["author", "asserted_at", "cohort_scope", "signature"]


def digest(b):
    return "sha-256:" + hashlib.sha256(b).hexdigest()


def lines(p):
    return [json.loads(x) for x in p.read_text(encoding="utf-8").splitlines() if x] if p.exists() else []


def write(p, rows):
    p.write_text("".join(json.dumps(r, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n" for r in rows), encoding="utf-8")


class Store:
    def __init__(self, path):
        self.path = Path(path)
        self.dir = self.path / "records"
        self.files = {f["digest"]: f for f in lines(self.path / "files.jsonl")}
        self.rows = lines(self.path / "rows.jsonl")
        self.waiting = lines(self.path / "waiting.jsonl")
        self.bytes = {p.stem: p.read_bytes() for p in sorted(self.dir.glob("*.json"))} if self.dir.exists() else {}
        self.also = [self.path / x for x in json.loads((self.path / "also.json").read_text(encoding="utf-8"))] if (self.path / "also.json").exists() else []

    def elsewhere(self):
        """What the stores this one stands on give it: the records they have a row for, and the files they list."""
        return ({r["payload"]["record"] for s in self.also for r in lines(s / "rows.jsonl")},
                {f["digest"] for s in self.also for f in lines(s / "files.jsonl")})

    @property
    def records(self):
        return {i: json.loads(b) for i, b in self.bytes.items()}

    def add(self, *folders):
        self.dir.mkdir(parents=True, exist_ok=True)
        for f in folders:
            for p in sorted(Path(f).glob("*.json")):
                b = p.read_bytes()
                i = json.loads(b, object_pairs_hook=study.once).get("id")
                if not study.fits(i, study.SCHEMA["$defs"]["id"]):
                    raise ValueError("%s has no proper id" % p.name)
                if self.bytes.get(i, b) != b:
                    raise ValueError("%s is already here and says something else: take the old one back first" % i)
                (self.dir / (i + ".json")).write_bytes(b)
                self.bytes[i] = b
        return self.make()

    def make(self):
        recs, answers = self.records, study.check(self.dir, [s / "records" for s in self.also])
        rowed, listed = self.elsewhere()
        held = {}
        for i, (answer, why) in answers.items():
            why = [w for w in why if w != "file_not_held" or self.absent(recs[i], listed)] if i in recs else why
            held[i] = ("holds", []) if answer == "pending" and not why else (answer, why)
        cites = {i: sorted({x["record"] for x in study.refs(r) if "record" in x}) for i, r in recs.items()}
        out, done, left = [], set(), sorted(recs)
        while True:
            ready = [i for i in left if held[i][0] != "pending" and all(c in done or c in rowed for c in cites[i])]
            if not ready:
                break
            for i in ready:
                out.append(self.row(i, recs[i], cites[i], held[i]))
            done |= set(ready)
            left = [i for i in left if i not in done]
        wait = [{"record": i, "why": held[i][1] or ["cites_a_record_with_no_row"], "cites": [c for c in cites[i] if c not in done and c not in rowed]} for i in left]
        write(self.path / "rows.jsonl", out)
        write(self.path / "waiting.jsonl", wait)
        self.rows, self.waiting = out, wait
        return self

    def absent(self, r, listed=()):
        return [x for x in study.refs(r) if "file" in x and "sha-256:" + x["file"]["value"] not in self.files and "sha-256:" + x["file"]["value"] not in listed]

    def row(self, i, r, cites, answer):
        seen = [digest(self.bytes[i])]
        for x in study.refs(r):
            if "file" in x and "sha-256:" + x["file"]["value"] not in seen:
                seen.append("sha-256:" + x["file"]["value"])
        p = {"type": "scores", "dimension": "study:%s:v1" % r["type"], "spec": r["spec"], "record": i,
             "score": ONE if answer[0] == "holds" else -ONE, "evidence_refs": seen}
        row = {"spec": SPEC, "payload": p, "cites": cites, "needs": LATER}
        if answer[1]:
            row["checks"] = answer[1]
        return row

    def check(self):
        bad, done = [], set()
        rowed, listed = self.elsewhere()
        bad += ["%s: a store this one stands on isn't there" % s for s in self.also if not (s / "records").is_dir()]
        for n, row in enumerate(self.rows, 1):
            i = row["payload"]["record"]
            if i not in self.bytes or row["payload"]["evidence_refs"][0] != digest(self.bytes[i]):
                bad.append("%s: the record isn't the one its row names" % i)
            bad += ["%s: cites %s, which has no row before it" % (i, c) for c in row["cites"] if c not in done and c not in rowed]
            bad += ["%s: nobody says where %s is" % (i, d) for d in row["payload"]["evidence_refs"][1:] if d not in self.files and d not in listed]
            done.add(i)
        have = done | {w["record"] for w in self.waiting}
        bad += ["%s: no row, and no reason" % i for i in self.bytes if i not in have]
        for d, f in self.files.items():
            p = self.path / f["path"] if "path" in f else None
            if p and (not p.is_file() or digest(p.read_bytes()) != d):
                bad.append("%s: not the file its digest names" % f["path"])
        return bad


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[1] not in ("add", "rows", "check"):
        raise SystemExit(__doc__)
    s = Store(sys.argv[2])
    if sys.argv[1] == "add":
        s.add(*sys.argv[3:])
    elif sys.argv[1] == "rows":
        s.make()
    bad = s.check()
    print("%d records, %d rows ready to sign, %d waiting, %d files" % (len(s.bytes), len(s.rows), len(s.waiting), len(s.files)))
    print("\n".join(["  waiting  %s: %s" % (w["record"], ", ".join(w["why"])) for w in s.waiting] + ["  WRONG    " + b for b in bad]))
    sys.exit(1 if bad else 0)
