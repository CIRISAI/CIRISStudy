#!/usr/bin/env python3
"""Run: python3 test_store.py"""
import json, sys, tempfile
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from store import Store, digest

EX, bad = Path(__file__).resolve().parent.parent / "format/examples", 0


def say(ok, what):
    global bad
    bad += not ok
    print(("ok    " if ok else "WRONG ") + what)


with tempfile.TemporaryDirectory() as t:
    s = Store(t).add(EX)
    say(len(s.rows) == 18 and [w["record"] for w in s.waiting] == ["example.classifier_use"], "18 examples get a row, and the undecided one gets none")
    say(s.check() == [], "every digest is right, and every row comes after the rows it cites")
    say(Store(t).rows == s.rows and Store(t).records == s.records, "it reads back the same")
    before = (Path(t) / "rows.jsonl").read_bytes()
    Store(t).make()
    say(before == (Path(t) / "rows.jsonl").read_bytes(), "making the rows again gives the same bytes")
    r = s.records["ontology.repair_hardware"]
    r["says"] += " And more."
    (Path(t) / "new").mkdir()
    (Path(t) / "new/x.json").write_text(json.dumps(r))
    try:
        Store(t).add(Path(t) / "new"); ok = False
    except ValueError:
        ok = True
    say(ok, "a record can't be quietly replaced by one with the same id")
    (Path(t) / "new/x.json").write_text(json.dumps({**r, "id": "../../out"}))
    try:
        Store(t).add(Path(t) / "new"); ok = False
    except ValueError:
        ok = True
    say(ok, "an id can't point outside the folder")
    f = Path(t) / "records/ontology.repair_proof.json"
    f.write_bytes(f.read_bytes() + b"\n")
    say(any("ontology.repair_proof" in b for b in Store(t).check()), "one changed byte in a record is noticed")

with tempfile.TemporaryDirectory() as t:
    r = {"spec": "ciris/study/0", "type": "statement", "id": "a", "author": "x", "held": "reported", "kind": "fact", "says": "x",
         "about": {"what": "record", "name": "x"}, "when": "x", "strength": "measured",
         "grounds": [{"role": "source", "ref": {"file": {"alg": "sha-256", "value": digest(b"hello")[8:]}}}]}
    (Path(t) / "new").mkdir()
    (Path(t) / "new/a.json").write_text(json.dumps(r))
    s = Store(t).add(Path(t) / "new")
    say(not s.rows and s.waiting[0]["why"] == ["file_not_held"], "a record whose file nobody can find waits")
    (Path(t) / "a.txt").write_bytes(b"hello")
    (Path(t) / "files.jsonl").write_text(json.dumps({"digest": digest(b"hello"), "path": "a.txt"}) + "\n")
    s = Store(t).make()
    say(len(s.rows) == 1 and s.rows[0]["payload"]["evidence_refs"][1] == digest(b"hello") and not s.check(), "it gets its row once the file is listed, and the row names the file")
    (Path(t) / "a.txt").write_bytes(b"hullo")
    say(bool(Store(t).check()), "a changed file is noticed")

print("\n%s" % ("everything passed" if not bad else "%d WRONG" % bad))
sys.exit(1 if bad else 0)
