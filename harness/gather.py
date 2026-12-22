#!/usr/bin/env python3
"""List the experiments in a repository that keeps a plan and a result for each. Code only: no model reads or writes anything.

    gather.py FOLDER

FOLDER is a source's folder under fields/. FOLDER/source.json says where to look:

    repo, branch   the repository, and its main branch
    take, leave    patterns for the reports that belong to this field, and for those that don't
    report, plan   patterns for what a report and a plan are called
    plans          plans that can't be found by name: {report: [plan, ...]}
    trace          true to look for each report's numbers in the files kept with it, and to name the scripts that wrote those files
    kept           patterns for where whole runs are kept apart from the reports. With trace, every report's numbers are looked for there last

It writes evidence.tsv, changes.tsv, experiments.json, findings.tsv and the store, as Lock's collector and loader do. A report's
sections stand where Lock's reports have labelled findings. A plan with no report is listed in unread.tsv, and so is why. With trace,
traced.tsv lists every number looked for and where it was found, and each experiment carries the same under "traced".

A source can be listed again at a later commit. A record names the experiment it was drawn from by the digest of that experiment's
file in the store, so a file that a record stands on is kept byte for byte, as it was read: the records keep their rows. What has
changed in the source since is listed in as_read.tsv, and reading it again is a person's decision. A new report gets a new file. If a
record that had a row has none after the listing, that is said, each with its reason, and the listing ends as failed.
"""
import csv, hashlib, json, re, subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from store import Store, digest, write
from trace import trace, LUCK
import study                                # the checker, on the path once store is loaded

DULL = re.compile(r"^\W*(\d+[.)]?\s*)?(files?|artifacts?|reproduc\w*|provenance|references?|how to (run|reproduce)|commands?|scripts?|see also|contents|sources?|data files)\b.{0,25}$", re.I)
STOP = {"results", "result", "report", "prereg", "preregistration", "registration", "summary", "readme", "findings", "verdict", "md", "protocol", "notes"}


def sections(text):
    """[(label, heading, line)] for each part of a report that says something."""
    L, at, fence = text.split("\n"), [(0, "the opening of the report")], False
    for n, x in enumerate(L):
        fence ^= x.startswith("```")
        if not fence and re.match(r"^#{2,3} \S", x):
            at.append((n, x.strip("# ").strip()))
    out = []
    for k, (n, words) in enumerate(at):
        body = "\n".join(L[n + 1:at[k + 1][0] if k + 1 < len(at) else len(L)]).strip()
        if len(body) >= (300 if n == 0 else 80) and not DULL.match(words):
            out.append(("S%d" % k, words, n + 1))
    return out or [("S0", "the whole report", 1)]


def name(path):
    """A short id from a path: the folders that tell experiments apart, then the file if it says more."""
    f = [x for x in path.lower().rsplit(".", 1)[0].split("/") if x not in ("experiments", "data")]
    last = "_".join(w for w in re.split(r"[^a-z0-9]+", f[-1]) if w and w not in STOP)
    i = re.sub(r"[^a-z0-9_.]+", "_", ".".join(f[:-1][-3:] + ([last] if last else []))).strip("._")
    return i or re.sub(r"[^a-z0-9_]+", "_", f[-1]).strip("_")      # at the top of a repository, with a plain name: the name is all there is


def plans_for(report, plans, named):
    """The plans a report answers to: named by hand, or beside it. Where a folder holds many, the one that shares its name."""
    if report in named:
        return named[report]
    d = report.rsplit("/", 1)[0] if "/" in report else ""
    near = [p for p in plans if (p.rsplit("/", 1)[0] if "/" in p else "") == d]
    tag = lambda p: {w for w in re.split(r"[^a-z0-9]+", p.rsplit("/", 1)[-1].lower()) if w} - STOP - {"amendment", "amend", "amend1", "1"}
    mine = tag(report)
    return [p for p in near if tag(p) and tag(p) <= mine] if mine else [p for p in near if not tag(p)] or near


def stood_on(store):
    """The digests of the files that a record names: a record of this store, or of a store that stands on this one."""
    folders = [store / "records"]
    store = store.resolve()
    for a in store.parents[2].glob("*/*/store/also.json"):
        if any((a.parent / x).resolve() == store for x in json.loads(a.read_text(encoding="utf-8"))):
            folders.append(a.parent / "records")
    return {"sha-256:" + x["file"]["value"] for d in folders for p in sorted(d.glob("*.json")) for x in study.refs(json.loads(p.read_bytes())) if "file" in x}


SINCE = (("report_sha256", "the report"), ("expected", "its plans"), ("traced", "where its numbers are found"), ("tests", "the scripts named"))


def main(folder):
    src = json.loads((folder / "source.json").read_text(encoding="utf-8"))
    repo, main = Path.home() / src["repo"].split("/")[1], src["branch"]
    git = lambda *a, raw=False: (lambda o: o if raw else o.decode("utf-8", "replace"))(subprocess.run(["git", "-C", str(repo), *a], capture_output=True, check=True).stdout)
    head = git("rev-parse", main).strip()
    any_of = lambda pats, x: any(re.search(p, x) for p in pats)
    paths = git("ls-tree", "-r", "--name-only", "-z", head).split("\0")
    reports = [p for p in paths if any_of(src["report"], p) and any_of(src["take"], p) and not any_of(src.get("leave", []), p)]
    allplans = [p for p in paths if any_of(src["plan"], p) and p not in reports]
    when, rows = {}, []
    for line in git("log", "--reverse", "--topo-order", "--raw", "--no-abbrev", "--no-renames", "--format=@%H\t%cI\t%s", head).splitlines():
        if line.startswith("@"):
            commit, date, words = line[1:].split("\t", 2)
        elif line.startswith(":"):
            meta, path = line.split("\t")
            m = meta.split()
            rows.append([date, {"A": "added", "M": "changed", "D": "removed", "T": "changed"}[m[4][0]], path, m[3], commit, words])
    # a file that came in with a merge has no line of its own in the walk above: ask for its history by name
    order = {c: n for n, c in enumerate(git("rev-list", "--reverse", "--topo-order", head).split())}
    for p in sorted((set(reports) | set(allplans)) - {x[2] for x in rows}):
        was = None
        for line in git("log", "--reverse", "--topo-order", "--format=%H\t%cI\t%s", head, "--", p).splitlines():
            commit, date, words = line.split("\t", 2)
            now = (git("ls-tree", commit, "--", p).split() + [""] * 3)[2]
            if now != (was or ""):
                rows.append([date, "removed" if not now else "changed" if was else "added", p, now or "0" * 40, commit, words])
            was = now
    rows.sort(key=lambda x: order[x[4]])
    use = {r: plans_for(r, allplans, src.get("plans", {})) for r in reports}
    mine = set(reports) | {p for x in use.values() for p in x}
    unread = [p for p in allplans if p not in mine and any_of(src["take"], p) and not any_of(src.get("leave", []), p)]
    body = lambda p: git("cat-file", "blob", head + ":" + p, raw=True)
    sha = lambda b: hashlib.sha256(b).hexdigest()
    ev, changes = [], []
    for date, what, path, blob, commit, words in rows:
        if path not in mine and path not in unread:
            continue
        b = b"" if what == "removed" else git("cat-file", "blob", blob, raw=True)
        changes.append([date, what, path, sha(b) if b else "", commit, words])
        when.setdefault(path, []).append((commit, date))
        if b and not any(e[0] == sha(b) and e[2] == path for e in ev):
            ev.append([sha(b), "plan" if path not in reports else "report", path, commit, date, len(b), "yes" if b == body(path) else "no"])
    # a merge can leave a file unlike every side it joined, and the walk gives that version no line. It is the version that is
    # read, so it is listed, at the last commit that touched the file. When a file changed is left as the walk has it.
    have = {(e[0], e[2]) for e in ev}
    for p in sorted(mine | set(unread)):
        if (sha(body(p)), p) not in have:
            commit, date = git("log", "-1", "--format=%H\t%cI", head, "--", p).strip().split("\t")
            ev.append([sha(body(p)), "plan" if p not in reports else "report", p, commit, date, len(body(p)), "yes"])
    ex, flat, seen = [], [], set()
    for r in sorted(reports, key=lambda r: when[r][0][1]):
        text, i = body(r).decode("utf-8"), name(r)
        if i in seen:
            raise SystemExit("two reports are called %s: name one in source.json" % i)
        seen.add(i)
        title = re.search(r"^# +(.+)$", text, re.M)
        sec = sections(text)
        # a plan counts as made before only if it was on record in an earlier commit than the report
        before = [p for p in use[r] if order[when[p][0][0]] < order[when[r][0][0]]]
        ex.append({"id": i, "sort": "run", "asked": (title.group(1) if title else r).strip(), "report": r, "report_sha256": sha(body(r)),
                   "object": {"missing": "the report says what was studied"}, "date": when[r][-1][1], "commit": when[r][-1][0], "first_on_record": when[r][0][1],
                   "expected": [{"plan": p, "sha256": sha(body(p)), "first_on_record": when[p][0][1], "last_changed": when[p][-1][1], "before_the_report": p in before}
                                for p in use[r]] or {"missing": "no plan was found for it"},
                   "tests": [], "verdict": "", "answers": []})
        flat += [[i, a, "section", r, n, w] for a, w, n in sec]
    traced, last = [], {}
    if src.get("trace"):
        every, cache = [p for p in paths if any_of(src["report"], p)], {}
        apart = [p for p in paths if any_of(src.get("kept", []), p)]
        for date, what, path, blob, commit, words in rows:
            last[path] = (commit, date)
        for e in ex:
            e["traced"], e["tests"] = trace(e["report"], body(e["report"]).decode("utf-8"), paths, every, body, cache, apart)
            traced += [[e["id"], x["line"], x["number"], x["how"], x["reach"], x["in"], x["at"], x["as"], x["places"], x["chance"], " ".join(x["shares"])] for x in e["traced"]["found"]]
            traced += [[e["id"], x["line"], x["number"], "not found", "", "", "", "", 0, "", ""] for x in e["traced"]["not_found"]]
        have = {(x[0], x[2]) for x in ev}
        for kind, group in (("script", {t for e in ex for t in e["tests"]}), ("data", {x["in"] for e in ex for x in e["traced"]["found"]})):
            for p in sorted(group):
                b = body(p)
                if (sha(b), p) not in have:
                    have.add((sha(b), p))
                    if p not in last:                                  # it came in with a merge
                        last[p] = tuple(git("log", "-1", "--format=%H\t%cI", head, "--", p).strip().split("\t"))
                    ev.append([sha(b), kind, p, *last[p], len(b), "yes"])
    for f, hd, rs in (("evidence.tsv", ["sha256", "kind", "path", "commit", "date", "bytes", "on_main_now"], ev),
                      ("changes.tsv", ["date", "what", "path", "sha256", "commit", "words"], changes),
                      ("findings.tsv", ["experiment", "label", "kind", "report", "line", "words"], flat),
                      ("unread.tsv", ["plan", "why"], [[p, "no report was found for it"] for p in unread]),
                      ("traced.tsv", ["experiment", "line", "number", "how", "reach", "file", "at", "as", "places", "chance", "shares"], traced))[:5 if src.get("trace") else 4]:
        with (folder / f).open("w", encoding="utf-8", newline="") as h:
            w = csv.writer(h, delimiter="\t", lineterminator="\n")
            w.writerow(hd)
            w.writerows(rs)
    (folder / "experiments.json").write_text(json.dumps({"repo": src["repo"], "commit": head, "experiments": ex}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    store, files = folder / "store", {}
    (store / "experiments").mkdir(parents=True, exist_ok=True)
    (store / "records").mkdir(exist_ok=True)
    for s, kind, path, commit, date, _, _ in ev:
        d = "sha-256:" + s
        if d in files:
            files[d].setdefault("also", []).append({"kind": kind, "commit": commit, "date": date, "at": path})
        else:
            files[d] = {"digest": d, "kind": kind, "repo": src["repo"], "commit": commit, "date": date, "at": path}
    had = {r["payload"]["record"] for r in Store(store).rows}
    stood, as_read = stood_on(store), []
    for e in ex:
        full = {"spec": "ciris/study-experiment/0", "repo": src["repo"], "read_at": head, **e, "rerun": {"missing": "it has not been run again here"},
                "findings": [{"label": a, "kind": k, "report": r, "line": str(n), "words": w} for i, a, k, r, n, w in flat if i == e["id"]]}
        b = (json.dumps(full, ensure_ascii=False, indent=1, sort_keys=True) + "\n").encode()
        at, date = store / "experiments" / (e["id"] + ".json"), e["date"]
        was = at.read_bytes() if at.exists() else b
        if was != b and digest(was) in stood:       # a record stands on it as it was read: it is kept, and what changed since is listed
            old = json.loads(was)
            as_read.append([e["id"], old.get("read_at", ""), ", ".join(w for k, w in SINCE if old.get(k) != full.get(k)) or "nothing"])
            b, date = was, old.get("date", date)
        else:
            at.write_bytes(b)
        files[digest(b)] = {"digest": digest(b), "kind": "experiment", "date": date, "path": "experiments/%s.json" % e["id"]}
    if as_read:
        with (folder / "as_read.tsv").open("w", encoding="utf-8", newline="") as h:
            csv.writer(h, delimiter="\t", lineterminator="\n").writerows([["experiment", "read_at", "changed in the source since"]] + as_read)
    elif (folder / "as_read.tsv").exists():
        (folder / "as_read.tsv").unlink()
    gone = [p.name for p in (store / "experiments").glob("*.json") if p.stem not in seen]
    if gone:
        raise SystemExit("no longer found, look before it goes: " + ", ".join(gone))
    write(store / "files.jsonl", sorted(files.values(), key=lambda f: (f["kind"], f.get("path") or f["at"], f["digest"])))
    now = Store(store).make()
    bad = now.check()
    lost = [w for w in now.waiting if w["record"] in had]
    bad += ["%s had a row before this listing and has none now: %s" % (w["record"], ", ".join(w["why"])) for w in lost]
    print("at %s: %d experiments, %d with a plan on record first, %d sections, %d plans with no report, %d wrong" % (
        head[:12], len(ex), sum(isinstance(e["expected"], list) and any(p["before_the_report"] for p in e["expected"]) for e in ex), len(flat), len(unread), len(bad)))
    if as_read:
        print("kept as read, because records stand on them: %d experiment files. %d of them have changed in the source since, and all are listed in as_read.tsv" % (
            len(as_read), sum(x[2] != "nothing" for x in as_read)))
    for x in bad[:20]:
        print("  WRONG  " + x)
    if src.get("trace"):
        t = [e["traced"] for e in ex]
        firm = lambda x: [r for r in x["found"] if r["chance"] <= LUCK]
        named = lambda x: [r for r in x["found"] if r["chance"] > LUCK and r["shares"]]
        print("traced: of %d numbers, %d found with little chance of luck, %d more where the line and the place share a name, %d found weakly, %d not found; %d found only in a folder below; %d reports with none of the first two; %d numbers too short to look for; %d scripts named" % (
            sum(x["numbers"] for x in t), sum(len(firm(x)) for x in t), sum(len(named(x)) for x in t), sum(len(x["found"]) - len(firm(x)) - len(named(x)) for x in t), sum(len(x["not_found"]) for x in t),
            sum(r["reach"] == "below" for x in t for r in x["found"]), sum(not firm(x) and not named(x) and x["numbers"] > 0 for x in t), sum(x["too_short"] for x in t), len({p for e in ex for p in e["tests"]})))
        if src.get("kept"):
            there = lambda rs: sum(r["reach"] == "kept" for r in rs)
            print("of those, in the %d files of runs kept apart from the reports: %d with little chance of luck, %d more by a shared name, %d weakly" % (
                max((x["looked_in"]["kept"] for x in t), default=0), sum(there(firm(x)) for x in t), sum(there(named(x)) for x in t),
                sum(there(x["found"]) - there(firm(x)) - there(named(x)) for x in t)))
    return 1 if bad else 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    sys.exit(main(Path(sys.argv[1])))
