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
    say(len(s.rows) == 27 and [w["record"] for w in s.waiting] == ["example.classifier_use"], "27 examples get a row, and the undecided one gets none")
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

with tempfile.TemporaryDirectory() as t:                 # a store that stands on another
    import shutil
    t = Path(t)
    for x in ("old", "new", "a", "b"):
        (t / x).mkdir()
    shutil.copy(EX / "ratchet.classifier.json", t / "old")
    shutil.copy(EX / "ratchet.early_warning.json", t / "new")
    Store(t / "b").add(t / "old")
    alone = Store(t / "a").add(t / "new")
    say(not alone.rows and alone.waiting[0]["why"] == ["record_not_held"], "a record that rests on one held in another store waits when this store stands alone")
    (t / "a" / "also.json").write_text(json.dumps(["../b"]))
    s = Store(t / "a").make()
    say([r["payload"]["record"] for r in s.rows] == ["ratchet.early_warning"] and s.rows[0]["cites"] == ["ratchet.classifier"] and not s.waiting and not s.check(),
        "once the store says which store it stands on, the record gets its row, after the row it cites there")
    (t / "b" / "rows.jsonl").write_text("")
    s = Store(t / "a").make()
    say(not s.rows and s.waiting[0]["why"] == ["cites_a_record_with_no_row"], "and it waits again when the record it cites has no row there")
    (t / "a" / "also.json").write_text(json.dumps(["../gone"]))
    say(any("isn't there" in b for b in Store(t / "a").check()), "a store stood on that isn't there is noticed")

with tempfile.TemporaryDirectory() as t:                 # forward.py: the records a project wrote itself, taken in from its repository
    import forward, subprocess
    t = Path(t)
    repo, folder, base = t / "Proj", t / "fields" / "nature" / "proj-forward", t / "fields" / "nature" / "proj"
    git = lambda *a: subprocess.run(["git", "-C", str(repo), "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", *a], capture_output=True, text=True, check=True).stdout.strip()
    (repo / "data").mkdir(parents=True)
    subprocess.run(["git", "init", "-q", "-b", "main", str(repo)], check=True)
    (repo / "data" / "a.txt").write_bytes(b"first")
    (repo / "data" / "b.txt").write_bytes(b"older")
    git("add", "."); git("commit", "-q", "-m", "data")
    c1 = git("rev-parse", "HEAD")
    (repo / "data" / "a.txt").write_bytes(b"second")                     # the file moves on. The record names it as it was
    (repo / "data" / "b.txt").write_bytes(b"newer")
    one = lambda i, d, at=None, more=(): {"spec": "ciris/study/0", "type": "statement", "id": i, "author": "x", "held": "reported", "kind": "fact", "says": "x",
                                          "about": {"what": "record", "name": "x"}, "when": "x", "strength": "measured",
                                          "grounds": [{"role": "source", "ref": {"file": {"alg": "sha-256", "value": digest(d)[8:]}, **({"at": at} if at else {})}}, *more]}
    recs = {"p.says": one("p.says", b"first", "Org/Proj %s data/a.txt, lines 1 to 2" % c1), "p.older": one("p.older", b"older"), "p.lost": one("p.lost", b"nowhere"),
            "p.stands": one("p.stands", b"second", more=[{"role": "rests_on", "ref": {"record": "ratchet.classifier"}}])}
    for n, (i, r) in enumerate(recs.items()):
        f = repo / "fwd" / ("e%d" % (n % 2)) / "records"
        f.mkdir(parents=True, exist_ok=True)
        (f / ("%s.json" % ("named_otherwise" if i == "p.older" else i))).write_text(json.dumps(r))
    (repo / "fwd" / "e0" / "cited").mkdir()
    shutil.copy(EX / "ratchet.classifier.json", repo / "fwd" / "e0" / "cited")
    git("add", "."); git("commit", "-q", "-m", "records")
    (base / "store").mkdir(parents=True)
    (t / "old").mkdir(); shutil.copy(EX / "ratchet.classifier.json", t / "old")
    Store(base / "store").add(t / "old")
    folder.mkdir(parents=True)
    (folder / "source.json").write_text(json.dumps({"repo": "Org/Proj", "branch": "main", "forward": "fwd", "also": ["../proj"]}))
    home, forward.HOME = forward.HOME, t
    try:
        import contextlib, io
        with contextlib.redirect_stdout(io.StringIO()) as o:
            code = forward.main(folder)
        s, read = Store(folder / "store"), json.loads((folder / "read.json").read_text())
        files = {f["digest"]: f for f in s.files.values()}
        say(code == 0 and all(s.bytes[i] == json.dumps(r).encode() for i, r in recs.items()) and read["records"] == 4 and read["folders"] == 2 and read["file_named_other_than_its_id"] == 1,
            "the records a project wrote itself are taken in from its repository byte for byte, each under its own id")
        say(files[digest(b"first")]["commit"] == c1 and files[digest(b"first")]["found"] == "where the record says" and files[digest(b"second")]["commit"] == git("rev-parse", "HEAD")
            and files[digest(b"older")]["commit"] == c1 and "history" in files[digest(b"older")]["found"] and files[digest(b"older")]["at"] == "data/b.txt",
            "a file named by digest is found where the record says, or at the commit read, or as an earlier version in the history")
        lost = (folder / "lost.tsv").read_text().splitlines()
        say(len(lost) == 2 and lost[1].split("\t")[:2] == [digest(b"nowhere")[8:], "p.lost"] and [w["record"] for w in s.waiting] == ["p.lost"] and s.waiting[0]["why"] == ["file_not_held"],
            "a file that is found nowhere is listed, and the record that names it waits")
        say({r["payload"]["record"] for r in s.rows} == {"p.says", "p.older", "p.stands"} and read["records_named_outside"] == {"ids": 1, "held_by": {"nature/proj": 1}}
            and "nature/proj, the same bytes" in (folder / "cited.tsv").read_text(), "a record that rests on one held in a store here gets its row, and a copy the project keeps of it is matched to that store")
        with contextlib.redirect_stdout(io.StringIO()) as o2:
            forward.main(folder)
        say("0 new here, 4 already here" in o2.getvalue(), "taking them in again adds nothing")
        (repo / "fwd" / "e0" / "records" / "p.says.json").write_text(json.dumps({**recs["p.says"], "says": "y"}))
        git("add", "."); git("commit", "-q", "-m", "a record changed")
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                forward.main(folder)
            ok = False
        except ValueError as e:
            ok = "p.says" in str(e)
        say(ok and s.bytes["p.says"] == Store(folder / "store").bytes["p.says"], "a record that changed in the project is refused, and the one here stays as it was")
    finally:
        forward.HOME = home

# what was brought from CIRISHolon, byte for byte: forward/from_holon.tsv names each file and its digest
import csv, hashlib, shutil, subprocess
FWD = Path(__file__).resolve().parent.parent / "forward"
listed = list(csv.DictReader((FWD / "from_holon.tsv").open(encoding="utf-8"), delimiter="\t"))
here = sorted(str(p.relative_to(FWD)) for p in FWD.rglob("*") if p.is_file() and p.name not in ("README.md", "from_holon.tsv"))
say(here == sorted(x["file"] for x in listed), "every file under forward/ is one the list of what came from CIRISHolon names, and every file it names is there")
say(all((FWD / x["file"]).is_file() and hashlib.sha256((FWD / x["file"]).read_bytes()).hexdigest() == x["sha256"] for x in listed), "and each is still the bytes that came: none was edited here")
if shutil.which("node"):
    with tempfile.TemporaryDirectory() as t:
        out = subprocess.run(["node", str(FWD / "tools" / "evidence" / "test.mjs")], capture_output=True, text=True, env={**__import__("os").environ, "TMPDIR": t})
    say(out.returncode == 0 and "# fail 0" in out.stdout and "# pass 81" in out.stdout, "the evidence tools' own 81 tests pass from the copy here")
else:
    print("not run: the evidence tools' own tests, because node is not on this machine")

# what is kept of other repositories' files: gathered/files.tsv names each with a place that a store gives for it
KEPT = Path(__file__).resolve().parent.parent / "gathered"
kept = list(csv.DictReader((KEPT / "files.tsv").open(encoding="utf-8"), delimiter="\t"))
say(sorted(p.name for p in (KEPT / "blobs").iterdir()) == sorted(x["sha256"] for x in kept) and len({x["sha256"] for x in kept}) == len(kept),
    "every file under gathered/blobs is one its list names once, and every file the list names is there")
say(all(hashlib.sha256((KEPT / "blobs" / x["sha256"]).read_bytes()).hexdigest() == x["sha256"] and str((KEPT / "blobs" / x["sha256"]).stat().st_size) == x["bytes"]
        for x in kept), "and each is the bytes its name says: none was edited here")
given = set()
for listing in sorted(KEPT.parent.glob("fields/*/*/store/files.jsonl")):
    for line in listing.read_text(encoding="utf-8").splitlines():
        f = json.loads(line)
        given |= {(f["digest"], f["repo"], at["commit"], at["at"]) for at in [f, *f.get("also", [])] if "repo" in f and "commit" in at}
say(all(("sha-256:" + x["sha256"], x["repository"], x["commit"], x["path"]) in given for x in kept),
    "and the place the list gives for each is one that a store's own line gives for that digest")

print("\n%s" % ("everything passed" if not bad else "%d WRONG" % bad))
sys.exit(1 if bad else 0)
