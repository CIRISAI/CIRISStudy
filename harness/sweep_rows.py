#!/usr/bin/env python3
"""Ask the reference and the program held to it about a set of files made by rule, and count where the two differ.

    sweep_rows.py [--study PROGRAM] [--jobs N] [--to FILE]

The second first measurement of design/briefs/ROWS.md (part 6, F2). The set:

- each of the 28 examples of format/examples under each single edit of a fixed list: each member of each object
  removed; a member added to each object; each value exchanged for each of null, true, 0, 1, -1, 1.0, "", "x", [] and
  {}; each word of an enum of the schema exchanged for each other word of that enum; a line feed added to each string;
- the files of the pinned cases that cover a line of the brief's part 4.2, one by one.

An edited example is asked about twice: alone in a folder, and in a folder with the other 27 examples as they are. A
file is answered differently where what `check` prints, or the number it ends with, differs in either folder.

The reference is format/study.py. For the edited examples its `main` is called inside this program, once a folder, and
for one file in every 97 the reference is also started as a process of its own and the two answers compared. For the
files of part 4.2 it is started as a process of its own each time. PROGRAM is rust/target/release/study unless given.

It prints the counts and every difference, and ends with 1 where a difference is of a kind the brief does not name.
With --to, the same is written to FILE as JSON. Nothing is written in the repository unless FILE is in it.
"""
import contextlib, copy, importlib.util, io, json, multiprocessing, os, shutil, subprocess, sys, tempfile
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "harness"))
import pin_rows                                       # the examples, the steps of a case, and how the reference is started

SWAPS = [None, True, 0, 1, -1, 1.0, "", "x", [], {}]
ADDED = ("added", "x")
EVERY = 97                                            # one file in this many is also asked of the reference started anew
KINDS = ["a member removed", "a member added", "a value exchanged", "a word of an enum exchanged", "a line feed added"]
NAMED = {"choice 6: half of a surrogate pair": "half of a pair", "choice 6: more than 512 lists and objects open": "the depth"}


def enums(s, out):
    """Every enum of the schema."""
    if isinstance(s, dict):
        if isinstance(s.get("enum"), list):
            out.append(s["enum"])
        for v in s.values():
            enums(v, out)
    elif isinstance(s, list):
        for v in s:
            enums(v, out)
    return out


def places(v, at=()):
    """The path of every value in a record, the record itself first."""
    yield at
    if isinstance(v, dict):
        for k in v:
            yield from places(v[k], at + (k,))
    elif isinstance(v, list):
        for n, x in enumerate(v):
            yield from places(x, at + (n,))


def value_at(v, at):
    for k in at:
        v = v[k]
    return v


def changed(rec, at, new):
    """The record with the value at a path exchanged."""
    if not at:
        return copy.deepcopy(new)
    r = copy.deepcopy(rec)
    value_at(r, at[:-1])[at[-1]] = copy.deepcopy(new)
    return r


def text(v):
    return json.dumps(v, ensure_ascii=False, indent=1) + "\n"


def edits(rec, words):
    """Every single edit of a record: (kind, what was done, the file's bytes). No file is given twice."""
    seen, was = {text(rec)}, text(rec)
    assert json.loads(was) == rec

    def give(kind, what, v):
        t = text(v)
        if t not in seen:
            seen.add(t)
            yield kind, what, t.encode("utf-8")

    where = lambda at: "/" + "/".join(str(k) for k in at)
    for at in places(rec):
        v = value_at(rec, at)
        if isinstance(v, dict):
            for k in v:
                r = copy.deepcopy(rec)
                del value_at(r, at)[k]
                yield from give(KINDS[0], "%s without %s" % (where(at), k), r)
            r = copy.deepcopy(rec)
            assert ADDED[0] not in v
            value_at(r, at)[ADDED[0]] = ADDED[1]
            yield from give(KINDS[1], "%s with %s" % (where(at), ADDED[0]), r)
        for new in SWAPS:
            if json.dumps(new) != json.dumps(v):
                yield from give(KINDS[2], "%s is %s" % (where(at), json.dumps(new)), changed(rec, at, new))
        if isinstance(v, str):
            for enum in words:
                if v in enum:
                    for w in enum:
                        if w != v:
                            yield from give(KINDS[3], "%s is %s, was %s" % (where(at), json.dumps(w), json.dumps(v)), changed(rec, at, w))
            yield from give(KINDS[4], "%s ends with a line feed" % where(at), changed(rec, at, v + "\n"))


# ---------------------------------------------------------------------------------------------------- asking

WORK = REF = STUDY = None
ORIGINAL = {}


def start(study, top):
    """A worker's own folder: `all` with the 28 examples, and `one`, empty."""
    global WORK, REF, STUDY
    WORK = Path(tempfile.mkdtemp(prefix="w", dir=top))
    (WORK / "all").mkdir()
    (WORK / "one").mkdir()
    for p in sorted(pin_rows.EX.glob("*.json")):
        ORIGINAL[p.stem] = p.read_bytes()
        (WORK / "all" / p.name).write_bytes(ORIGINAL[p.stem])
    spec = importlib.util.spec_from_file_location("study_reference", ROOT / "format" / "study.py")
    REF = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(REF)
    STUDY = study
    os.chdir(WORK)


def reference_here(folder):
    """What the reference's own `main` prints for `check FOLDER`, and the number it gives. None where it stops with an error."""
    out = io.StringIO()
    try:
        with contextlib.redirect_stdout(out):
            ends = REF.main(["check", folder])
        return out.getvalue().encode("utf-8"), ends
    except Exception:
        return None


def reference_anew(folder, cwd):
    """The same, from the reference started as a process of its own."""
    out, ends, err = pin_rows.reference(["check", folder], cwd)
    return None if "Traceback (most recent call last)" in err else (out, ends)


def held(folder, cwd):
    """What the program held to the reference prints for `check FOLDER`, and the number it ends with."""
    p = subprocess.run([STUDY, "check", folder], cwd=cwd, env=pin_rows.ENV, capture_output=True)
    if p.stderr or p.returncode not in (0, 1):
        return "ends with %d and says %s" % (p.returncode, p.stderr.decode("utf-8", "replace").strip()[:200]), p.returncode
    return p.stdout, p.returncode


def shown(answer):
    if answer is None:
        return "stops with an error of its own"
    out, ends = answer
    return {"prints": out.decode("utf-8", "replace").split("\n")[:-1] if isinstance(out, bytes) else out, "ends": ends}


def ask(task):
    """One edited example, alone and with the other 27. The folders in which the two programs differ."""
    n, name, kind, what, data = task
    f = WORK / "all" / (name + ".json")
    f.write_bytes(data)
    with_others = reference_here("all"), held("all", WORK)
    anew = reference_anew("all", WORK) if n % EVERY == 0 else with_others[0]
    f.write_bytes(ORIGINAL[name])
    g = WORK / "one" / (name + ".json")
    g.write_bytes(data)
    alone = reference_here("one"), held("one", WORK)
    g.unlink()
    assert anew == with_others[0], "the reference started anew answers otherwise: %s, %s" % (name, what)
    differs = [{"folder": folder, "reference": shown(r), "study": shown(h)}
               for folder, (r, h) in (("with the other 27 examples", with_others), ("alone", alone)) if r != h]
    return n, name, kind, what, differs, n % EVERY == 0


def part_4_2(study, top):
    """The files of the pinned cases that cover a line of part 4.2: each case's folder, and its one command."""
    doc = json.loads((ROOT / "rust" / "pins" / "cases.json").read_bytes())
    out = []
    for case in doc["cases"]:
        if not any(p.startswith("4.2.") for p in case.get("covers", [])):
            continue
        work = Path(tempfile.mkdtemp(prefix="c", dir=top))
        runs = [s for s in case["steps"] if "run" in s]
        assert len(runs) == 1 and runs[0]["run"][0] == "check" and case["steps"][-1] is runs[0], case["name"]
        for step in case["steps"][:-1]:
            pin_rows.apply(step, work)
        args = runs[0]["run"]
        assert len(args) == 2, case["name"]
        r, h = reference_anew(args[1], work), held(args[1], work)
        named = next((kind for start, kind in NAMED.items() if runs[0].get("differs", "").startswith(start)), None)
        assert named or "differs" not in runs[0], "%s names a difference this program does not know" % case["name"]
        out.append({"case": case["name"], "named": named, "differs": r != h, "reference": shown(r), "study": shown(h)})
    return out


def main(a):
    if sys.version_info[:2] != (3, 13):
        print("The reference is run by Python 3.13, and this is Python %d.%d." % sys.version_info[:2])
        return 2
    study, jobs, to = ROOT / "rust" / "target" / "release" / "study", os.cpu_count() or 1, None
    while a:
        if len(a) >= 2 and a[0] == "--study":
            study = Path(a[1]).resolve()
        elif len(a) >= 2 and a[0] == "--jobs" and a[1].isdigit() and int(a[1]) > 0:
            jobs = int(a[1])
        elif len(a) >= 2 and a[0] == "--to":
            to = Path(a[1])
        else:
            print(__doc__)
            return 2
        a = a[2:]
    if not Path(study).is_file():
        print("There is no program at %s. Build it first: cargo build --release, in rust/." % study)
        return 2

    global STUDY
    STUDY = str(study)
    words = enums(json.loads((ROOT / "format" / "study.schema.json").read_bytes()), [])
    tasks = []
    for name, rec in sorted(pin_rows.REC.items()):
        for kind, what, data in edits(rec, words):
            tasks.append((len(tasks), name, kind, what, data))
    files = {k: 0 for k in KINDS}
    differ = {k: 0 for k in KINDS}
    differences, anew = [], 0
    with tempfile.TemporaryDirectory(prefix="sweep") as top:
        with multiprocessing.Pool(jobs, start, (str(study), top)) as pool:
            for n, name, kind, what, differs, again in pool.imap(ask, tasks, chunksize=64):
                files[kind] += 1
                anew += again
                if differs:
                    differ[kind] += 1
                    differences.append({"example": name, "edit": kind, "what": what, "where": differs})
        read = part_4_2(str(study), top)

    unnamed = [d for d in read if d["differs"] and not d["named"]]
    same_but_named = [d for d in read if d["named"] and not d["differs"]]
    by_name = {}
    for d in read:
        if d["differs"] and d["named"]:
            by_name[d["named"]] = by_name.get(d["named"], 0) + 1
    total, n_differ = len(tasks) + len(read), len(differences) + sum(d["differs"] for d in read)
    outside = len(differences) + len(unnamed)

    print("The 28 examples under one edit each: %d files, each asked about alone and with the other 27." % len(tasks))
    for k in KINDS:
        print("  %-28s %6d files, %d answered differently" % (k + ":", files[k], differ[k]))
    print("  For %d of them the reference was also started as a process of its own. It answered the same each time." % anew)
    print("The files of part 4.2: %d files, %d answered differently%s." % (
        len(read), sum(d["differs"] for d in read),
        ": " + ", ".join("%d %s" % (n, k) for k, n in sorted(by_name.items())) if by_name else ""))
    print("Answered differently: %d of %d files. Of a kind the brief does not name: %d." % (n_differ, total, outside))
    for d in differences:
        print("  DIFFERS  %s, %s: %s" % (d["example"], d["edit"], d["what"]))
        for w in d["where"]:
            print("           %s: the reference %s; study %s" % (w["folder"], json.dumps(w["reference"]), json.dumps(w["study"])))
    for d in unnamed:
        print("  DIFFERS  the case %s: the reference %s; study %s" % (d["case"], json.dumps(d["reference"]), json.dumps(d["study"])))
    for d in same_but_named:
        print("  THE SAME the case %s, where the pins name a difference (%s)" % (d["case"], d["named"]))
    if to:
        doc = {"spec": "ciris/study-sweep/0", "python": "3.13",
               "reference": {f: pin_rows.sha((ROOT / f).read_bytes()) for f in ("format/study.py", "format/study.schema.json")},
               "study": pin_rows.sha(Path(study).read_bytes()),
               "edited_examples": {"files": len(tasks), "by_edit": {k: {"files": files[k], "differ": differ[k]} for k in KINDS},
                                   "also_asked_of_the_reference_started_anew": anew, "differences": differences},
               "part_4_2": {"files": len(read), "differ": sum(d["differs"] for d in read), "by_named_kind": by_name,
                            "cases": [d for d in read if d["differs"] or d["named"]]},
               "answered_differently": n_differ, "files": total, "of_a_kind_the_brief_does_not_name": outside}
        to.write_text(json.dumps(doc, indent=1, ensure_ascii=True) + "\n", encoding="utf-8")
    return 1 if outside or same_but_named else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
