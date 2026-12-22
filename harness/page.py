#!/usr/bin/env python3
"""Write what the page under docs/ draws. Code only: no model is asked anything.

    .venv/bin/python page.py RUN [RUN ...]

Studies come from the stores under fields/. Statements, and everything that happened to them, come from the harvest runs named, in
the order they were made. Where two runs finished the same part, the later one gives the statements and the earlier one their past.

A run's working state (runs/NAME/progress.sqlite) is not in the repository. Where a run named has none on this machine, what the page
data already built says of it is carried: its figures, its statements and their past, as they are. replay.py makes a run's state again
from its log, where the log is kept. What is carried is held beside the stores: a carried statement that a store holds has to be the
record there, with the row there. The page says which runs were carried, and from the data built when.

    docs/data/index.json     the missions, the studies under them, the reports, their files, the statements and the runs. A statement
                             that a link on record counts against carries those links, each with how it was read (retie.py against).
                             Each statement, report and study carries the counts of what is tied to it
    docs/data/history.json   for each statement: how it was first put, who checked it, what they said, how it was mended
    docs/data/ties.json      every comparison, link and use the stores hold, with what was decided about a link after its run
    docs/data/own.json       for each statement that is a project's own record: the rest of the record, as it was written
    docs/data/news.json      when this was written, and what finished; small, so an open page can ask for it again

A repository may keep Study records of its own, and forward.py takes them into a store byte for byte. Each of its folders is a
report here, marked `own`, and each statement record a statement, in the record's words. No harvest read them: they have no run,
no quote and no reader, and the page gives them no confidence. A study in studies.json marked `own` holds such folders and no
harvested report, so no answer is drawn across the two kinds.
"""
import collections, csv, difflib, json, re, shutil, subprocess, sys, tempfile
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import conclude
import flow
import retie
import store as _store
from store import Store

study = _store.study                        # the format's checker, as the store module loads it

OUT = HERE.parent / "docs" / "data"
RUNS = HERE / "runs"
FIELDS = HERE.parent / "fields"
PLAN = HERE / "studies.json"
WORDS = {"reader's test": "test", "reference": "code", "old reference": "code", "old page": "page"}
NAMES = {"claude-sonnet-5-5": "Sonnet 5.5", "claude-opus-5-5": "Opus 5.5", "claude-fable-5-2": "Fable 5.2", "openai/gpt-6.3-astra": "GPT-6.3 Astra"}
EMPTY = set()                               # experiments that were read and had no finding in them, such as a plan


def key(r):
    return r["says"], r["when"], r["strength"]


def parents(old, new):
    """{place in new: place in old}. What a mend didn't touch is the same on both sides; the rest is matched by finding, then by wording."""
    out = {}
    for op, a, b, c, d in difflib.SequenceMatcher(None, [key(r) for r in old], [key(r) for r in new], autojunk=False).get_opcodes():
        for n in range(c, d):
            if op == "equal":
                out[n] = a + n - c
            elif op == "replace":
                near = [m for m in range(a, b) if old[m]["native"]["id"] == new[n]["native"]["id"]]
                if near:
                    out[n] = max(near, key=lambda m: difflib.SequenceMatcher(None, old[m]["says"], new[n]["says"], autojunk=False).ratio())
    return out


def said(x):
    return {"kind": x.get("kind"), "serious": x.get("severity") == "must_fix", "what": x.get("what") or x.get("why") or ""}


def walk(app, run, part, recs, past, who):
    """Read one part of one run from its first step to its last. past[n] is what happened to statement n so far."""
    before = {}
    for c in reversed(list(app.get_state_history(flow.conf(part)))):
        v = c.values
        if v.get("records") and not v.get("faults"):
            now = flow.finish(v["records"], v)[0]
            if recs is None:
                past = [[{"step": "written", "by": who["writer"], "at": c.created_at[:10], "says": r["says"], "when": r["when"], "strength": r["strength"]}] for r in now]
            elif [key(r) for r in now] != [key(r) for r in recs]:
                up, then = parents(recs, now), past
                past = []
                for n, r in enumerate(now):
                    m = up.get(n)
                    h = list(then[m]) if m is not None else []
                    if m is None or key(recs[m]) != key(r):
                        h.append({"step": "mended" if m is not None else "added", "by": who.get("last", "Fable 5.2") if v.get("outs", 0) > 1 else who["senior" if v.get("senior") else "writer"], "at": c.created_at[:10], "says": r["says"], "when": r["when"], "strength": r["strength"]})
                    past.append(h)
            recs = now
        if recs:
            at = {r["id"]: n for n, r in enumerate(recs)}
            if v.get("looks", 0) > before.get("looks", 0):
                again = before.get("looks", 0) > 0
                got = collections.defaultdict(list)
                if v.get("asked") and v.get("todo"):
                    for x in v["asked"]:
                        got[x.get("record")].append(said(x))
                else:
                    for i, w in (v.get("why") or {}).items():
                        kind, _, what = w.partition(": ")
                        got[i].append({"kind": kind, "serious": False, "what": what or w})
                for n in (v.get("new") or []) if again else range(len(recs)):
                    if n < len(recs):
                        past[n].append({"step": "checked", "by": who["checker"], "at": c.created_at[:10], "said": got.get(recs[n]["id"], [])})
            if v.get("rounds", 0) > before.get("rounds", 0):
                for i in v.get("sent") or []:
                    if i in at:
                        past[at[i]].append({"step": "challenged", "by": who["challenger"], "at": c.created_at[:10], "said": [said(x) for x in v.get("problems") or [] if isinstance(x, dict) and x.get("record") == i]})
            if v.get("outs", 0) > before.get("outs", 0) and v.get("ext") is not None:
                for i in v.get("ext_ids") or []:
                    if i in at:
                        past[at[i]].append({"step": "outside", "by": who["outside"], "at": c.created_at[:10], "said": [said(x) for x in v["ext"] if isinstance(x, dict) and x.get("record") == i]})
        before = v
    return recs, past, before


def runs_of(names, was=None):
    """Each run's own figures, and for each part the last run that finished it. A run with no working state here is carried from was,
    the page data already built."""
    runs, last, first = [], {}, {}
    old = {r["id"]: r for r in (was or {}).get("runs", [])}
    gone = [n for n in names if not (RUNS / n / "progress.sqlite").exists()]
    if [n for n in gone if n not in old]:
        raise SystemExit("no working state here, and nothing in the page data to carry: %s. replay.py makes a run's state again from its log" % ", ".join(n for n in gone if n not in old))
    for name in names:
        d = RUNS / name
        if name in gone:
            runs.append({**old[name], "carried": old[name].get("carried", was["built"]), "_outside": {}, "_decided": {}})
            continue
        p = json.loads((d / "plan.json").read_text(encoding="utf-8"))
        if p.get("from") in gone:
            raise SystemExit("%s starts from %s, whose working state is not here. The page needs both, or neither" % (name, p["from"]))
        log = flow.Log(d, p["cap"])
        app = flow.graph(log, d, flow.opened(d))
        who = {k: NAMES.get(m[0] if isinstance(m, list) else m, str(m)) for k, m in p["models"].items()}
        by = p.get("by", {})
        if str(by.get("others", "")).startswith("not asked"):       # a person's decision, kept in the plan
            who["outside"] = "not asked"
        events = log.read()
        ends = [e for e in events if e["event"] == "end"]
        cost = collections.Counter()
        for e in ends:
            cost[e.get("step", "other")] += e.get("cost") or 0
        done = []
        for part, eid, *_ in p["parts"]:
            first.setdefault(part, (app, who))
            if app.get_state(flow.conf(part)).values.get("pile") == "sorted" and not app.get_state(flow.conf(part)).values.get("piles"):
                EMPTY.add(eid)
                done.append(part)
            if app.get_state(flow.conf(part)).values.get("piles"):
                last[part] = (name, app, who, eid)
                done.append(part)
        planted = []
        for i, target, kind in p.get("planted", []):
            v = app.get_state(flow.conf(target + "+" + kind)).values
            if v.get("pile"):
                planted.append({"of": target, "kind": kind, "seen": target in (v.get("sent") or []) or target in [x.get("record") for x in flow.serious(v.get("ext")) if isinstance(x, dict)]})
        outside = {}
        for i, ids in p.get("again", {}).items():
            v = app.get_state(flow.conf(i + "+again")).values
            for k in ids if v.get("problems") is not None else []:
                outside[k] = [said(x) for x in v["problems"] if isinstance(x, dict) and x.get("record") == k]
        mine = [app.get_state(flow.conf(x[0])).values for x in p["parts"]]
        read = [len(outside) + sum(v.get("ext_n") or 0 for v in mine), sum(x["serious"] for L in outside.values() for x in L) + sum(len(flow.serious(v.get("ext_first"))) for v in mine)]
        tokens = [e["tokens"] for e in ends if isinstance(e.get("tokens"), list) and len(e["tokens"]) == 2]
        runs.append({"id": name, "field": p["field"], "from": ends[0]["at"], "to": ends[-1]["at"], "cap": p["cap"], "cost": round(sum(cost.values()), 2), "steps": {k: round(c, 2) for k, c in cost.most_common()},
                     "calls": len(ends), "parts": len(p["parts"]), "done": len(done), "planted": planted, "outside": read,
                     "who": who, "again": p.get("from"), "by": {k: by[k] for k in ("claude", "others") if k in by}, "tokens": [sum(t[0] for t in tokens), sum(t[1] for t in tokens)],
                     "_outside": outside, "_decided": {e["row"]: e["at"][:10] for e in events if e["event"] == "decision"}})
    return runs, last, first


def statements(runs, last, first):
    out, history = collections.defaultdict(list), {}
    for part, (name, app, who, eid) in last.items():
        app0, who0 = first[part]
        recs, past, v = walk(app0, name, part, None, None, who0)
        if app0 is not app:
            recs, past, v = walk(app, name, part, recs, past, who)
        seen, at = next((r["_outside"], r["_decided"].get(part)) for r in runs if r["id"] == name)
        told = v.get("decision") or {}
        for n, r in enumerate(recs):
            i, p = r["id"], r["grounds"][1]["ref"]["place"]
            h = past[n]
            if i in seen:
                h = h + [{"step": "outside", "by": who.get("outside", "GPT-6.3 Astra"), "at": h[-1]["at"], "said": seen[i]}]
            # What the checks agree on is kept and nobody is asked. A person's decision shows where it went past them, or left a statement out.
            decided = {"keep": False, "why": told["refuse"][i], "at": at} if i in (told.get("refuse") or {}) else {"keep": True, "at": at} if v["piles"][i] != "agreed" and i in (told.get("keep") or []) else None
            if decided:
                h = h + [{"step": "decided", "by": "a person", **decided}]
            history[i] = {"past": h, "sides": [{k: x.get(k) for k in ("what", "for", "against")} for x in v.get("sides") or [] if x.get("record") == i]}
            out[r["grounds"][0]["ref"]["file"]["value"]].append(shown_of(r, name) | {"pile": v["piles"][i],
                "mended": sum(x["step"] == "mended" for x in h), "outside": sum(x["serious"] for x in seen[i]) if i in seen else next((sum(x["serious"] for x in y["said"]) for y in reversed(h) if y["step"] == "outside"), None),
                **({"decided": decided} if decided else {}), "_row": r})
    return out, history


def shown_of(r, run):
    """What the page shows of a statement's own record."""
    return {"id": r["id"], "says": r["says"], "when": r["when"].split(". ", 1)[-1], "strength": r["strength"], "kind": r["kind"], "run": run, "full": r["when"],
            "quote": r["grounds"][1]["how"].replace("the report says: ", "", 1), "line": int(r["grounds"][1]["ref"]["place"]["at"].split()[-1])}


def again(e):
    """What came of running the study's tests again: "passed", "failed", or nothing when it hasn't been done."""
    ran = [r for r in e["rerun"] if isinstance(r, dict)] if isinstance(e.get("rerun"), list) else []
    return "failed" if any(r["failed"] or r["not_finished"] for r in ran) else "passed" if ran else None


def confidence(x, e):
    """How far the chain behind a statement reaches. A disagreement stops it: between the same makers' models it goes to a person, and
    from another maker it's checked against the report first. Where a person has decided, the page says that and sets no confidence:
    the checks did not settle it."""
    if x.get("decided"):
        return "kept" if x["decided"]["keep"] else "out"
    if x["pile"] != "agreed":
        return "person"
    if x["outside"]:
        return "checking"
    if x["strength"] != "measured" or again(e) == "failed":
        return "low"
    return ("low", "medium", "high")[(again(e) == "passed") + (x["outside"] == 0)]        # run again with nothing failing, and two makers agreeing


def reports(told, was=None, gone=None):
    """Every report listed in a store, with the statements drawn from it. gone is {run: field} for the runs with no working state here:
    what was (the page data already built) says of their reports is carried, and held beside the store."""
    out, files, store_bad, rows, quotes, carried, gone = [], {}, [], 0, [0, 0], {"statements": 0, "held": 0}, gone or {}
    before = {(s["field"], s["source"], s["id"]): s for s in (was or {}).get("studies", [])}
    for store in sorted(FIELDS.glob("*/*/store")):
        field, source = store.parts[-3], store.parts[-2]
        known = {f["digest"]: f for f in map(json.loads, (store / "files.jsonl").read_text(encoding="utf-8").splitlines())}
        kept = Store(store)
        store_bad += kept.check()
        rowed = {r["payload"]["record"]: r["payload"] for r in kept.rows}
        by_path = collections.defaultdict(list)
        for d, f in known.items():
            for at in [f] + f.get("also", []):
                if at.get("at"):
                    by_path[at["at"]].append(d)
        here = []
        for d, f in known.items():
            if f["kind"] == "experiment":
                here.append((d, json.loads((store / f["path"]).read_bytes())))
        mine = [x for d, _ in here for x in told.get(d[8:], [])]
        counts = retie.against(store.parent)[0] if here else {}        # the links that count against a record, by FORMAT's rule
        first = retie.order(store.parent) if counts else {}             # and which statement each one's reason calls "A"
        row = {}
        if mine:
            with tempfile.TemporaryDirectory() as t:
                shutil.copytree(store, Path(t) / "store")
                (Path(t) / "new").mkdir()
                for x in mine:
                    (Path(t) / "new" / (x["id"] + ".json")).write_text(json.dumps(x["_row"], indent=2, ensure_ascii=False) + "\n", encoding="utf-8")        # as it is kept
                s = Store(Path(t) / "store").add(Path(t) / "new")
                row = {r["payload"]["record"]: r["payload"] for r in s.rows}
                rows += len(row)
        for d, e in here:
            refs = [("plan", "sha-256:" + p["sha256"]) for p in e["expected"]] if isinstance(e.get("expected"), list) else []
            refs += [("what was read", "sha-256:" + e["object_sha256"])] if e.get("object_sha256") else []
            refs += [("test", by_path[t][-1]) for t in e["tests"] if by_path.get(t)]
            refs += [("report", "sha-256:" + e["report_sha256"])]
            for _, r in refs:
                k = known[r]
                files.setdefault(r, {"kind": WORDS.get(k["kind"], k["kind"]), "at": k.get("at") or k.get("path"), "repo": e["repo"], "commit": k.get("commit") or e["read_at"], "date": k.get("date", "")[:10]})
            says = [{**{k: v for k, v in x.items() if k != "_row"}, "refs": row[x["id"]]["evidence_refs"], "row": {k: row[x["id"]].get(k) for k in ("type", "dimension", "score") if k in row[x["id"]]}} for x in told.get(d[8:], [])]
            old = before.get((field, source, e["id"]))
            lent = [{k: v for k, v in x.items() if k not in ("against", "t")} for x in old["says"] if x["run"] in gone] if old else []        # what is tied to it is worked out again each time
            if lent and says:
                raise SystemExit("%s was read by %s, whose working state is not here, and by %s, whose is. The page needs both, or neither" % (e["id"], lent[0]["run"], says[0]["run"]))
            if lent and old["digest"] != d:
                raise SystemExit("%s has changed since the page data was built, and the working state of %s is not here to read it again" % (e["id"], lent[0]["run"]))
            for x in lent:                          # a carried statement that a store holds is the record there, with the row there
                carried["statements"] += 1
                if x["id"] in kept.bytes:
                    pay = rowed.get(x["id"], {})
                    same = shown_of(json.loads(kept.bytes[x["id"]]), x["run"]).items() <= x.items() and x["refs"] == pay.get("evidence_refs") and x["row"] == {k: pay[k] for k in ("type", "dimension", "score") if k in pay}
                    carried["held"] += same
                    store_bad += [] if same else ["%s: what the page carries for it is not the record the store holds" % x["id"]]
            says = says or [dict(x) for x in lent]
            if says:
                text = flow.plain(flow.show(e, e["report"]))[0]
                for x in says:
                    quotes[1] += 1
                    quotes[0] += flow.plain(x["quote"])[0].strip() in text
            plans = e["expected"] if isinstance(e.get("expected"), list) else []
            empty = e["id"] in EMPTY or bool(old and old["read"] and not old["says"] and field in gone.values())     # read, with no finding in it
            out.append({"id": e["id"], "field": field, "source": source, "asked": e["asked"][0].upper() + e["asked"][1:], "date": e.get("first_on_record", e["date"])[:10], "digest": d, "repo": e["repo"], "commit": e["read_at"], "report": e["report"],
                        "refs": [list(x) for x in dict.fromkeys(refs)], "planned": any(p["before_the_report"] for p in plans),
                        "says": [{**x, "conf": confidence(x, e), "again": again(e)} | ({"against": [{"by": r["from"]["record"], "relation": r["relation"], "because": r["because"], "read": how, "a": first.get(r["id"])} for r, how in counts[x["id"]]]} if x["id"] in counts else {})
                                 for x in says],
                        "_e": e, "read": bool(says) or empty, "parts": [] if says else [f["words"] for f in e["findings"]]})
    out.sort(key=lambda s: (s["date"], s["field"], s["id"]))
    return out, files, store_bad, rows, quotes, carried


def is_own(folder):
    """Whether a folder under fields/ holds a repository's own records, taken in by forward.py."""
    at = Path(folder) / "read.json"
    return at.exists() and "forward" in json.loads(at.read_text(encoding="utf-8"))


def own(files):
    """The Study records a repository keeps of its own: one report for each of its folders, and one statement for each statement
    record, in the record's words. files gets the files their records name. Returns the reports, and for each statement the rest
    of its record, which the page loads only when the statement is opened. A row keeps the checker's answer and not its reason,
    so where a row fails the checker is asked again."""
    out, more = [], {}
    for folder in sorted(p.parent for p in FIELDS.glob("*/*/read.json") if is_own(p.parent)):
        info = json.loads((folder / "read.json").read_text(encoding="utf-8"))
        kept = Store(folder / "store")
        recs, rowed, waits = kept.records, {r["payload"]["record"]: r["payload"] for r in kept.rows}, {w["record"]: w["why"] for w in kept.waiting}
        fails = {i: why for i, (answer, why) in study.check(kept.dir, [a / "records" for a in kept.also]).items() if answer == "fails"} if any(r["score"] < 0 for r in rowed.values()) else {}
        folders = collections.defaultdict(list)
        with (folder / "records.tsv").open(encoding="utf-8", newline="") as h:
            for x in csv.DictReader(h, delimiter="\t"):
                folders[x["folder"]].append(x)
        for name, listed in folders.items():
            mine = [recs[x["record"]] for x in listed]
            sha, named_as = {x["record"]: x["sha256"] for x in listed}, {x["record"]: x["file"] for x in listed}
            named = [g for g in dict.fromkeys("sha-256:" + x["file"]["value"] for r in mine for x in study.refs(r) if "file" in x) if g in kept.files]
            for g in named:
                k = kept.files[g]
                files.setdefault(g, {"kind": "evidence", "at": k["at"], "repo": k["repo"], "commit": k["commit"], "date": k.get("date", "")[:10]})
            says = []
            for r in sorted((r for r in mine if r["type"] == "statement"), key=lambda r: r["id"]):
                pay, i = rowed.get(r["id"]), r["id"]
                says.append({"id": i, "says": r["says"], "when": r["when"], "strength": r.get("strength"), "kind": r["kind"], "held": r["held"], "run": None, "conf": "own", "again": None, "outside": None,
                             "mended": 0, "refs": pay["evidence_refs"] if pay else [], "row": {k: pay[k] for k in ("type", "dimension", "score")} if pay else None,
                             **({"fails": fails[i]} if i in fails else {}), **({"waits": waits[i]} if i in waits else {})})
                more[i] = {k: v for k, v in r.items() if k not in ("spec", "type", "id", "says", "when", "kind", "strength", "held")} | {"sha256": sha[i], "file": named_as[i]}
            found = sorted(str(r["found"])[:10] for r in mine if r["type"] == "statement" and r.get("found"))
            ids = [r["id"] for r in mine]
            out.append({"id": name, "field": folder.parts[-2], "source": folder.parts[-1], "own": True, "asked": name, "date": found[-1] if found else info["date"][:10], "digest": None,
                        "repo": info["repo"], "commit": info["commit"], "report": info["forward"] + "/" + name, "refs": [["evidence", g] for g in named],
                        "planned": any(r["type"] == "comparison" and r["sealed"] == "before" for r in mine), "says": says, "read": True, "parts": [],
                        "records": dict(collections.Counter(r["type"] for r in mine)), "rows": [sum(i in rowed and rowed[i]["score"] > 0 for i in ids), sum(i in rowed and rowed[i]["score"] < 0 for i in ids), sum(i in waits for i in ids)],
                        "waits": dict(collections.Counter(w for i in ids for w in waits.get(i, [])).most_common()),
                        "by": collections.Counter(r["author"] for r in mine).most_common(), "tasks": collections.Counter(r["task"] for r in mine if r["type"] == "use").most_common()})
    return out, more


def summed(L, per):
    """What is tied to a set of statements, each record counted once: comparisons by when the rule was sealed and how it came out,
    links by relation, and ties to tasks by role. A link that a decision took back is counted apart."""
    c, l, u = {}, {}, {}
    for x in L:
        for k, into in (("c", c), ("l", l), ("u", u)):
            into.update({r["id"]: r for r in per.get(x["id"], {}).get(k, [])})
    out = {}
    if c:
        table = collections.defaultdict(collections.Counter)
        for r in c.values():
            table[r["sealed"]][r.get("match") or ("none favoured" if r["state"] == "scored" else r["state"])] += 1
        out["c"] = {k: dict(v) for k, v in sorted(table.items())}
    live = collections.Counter(r["rel"] for r in l.values() if "back" not in r)
    if live:
        out["l"] = dict(live.most_common())
    if any("back" in r for r in l.values()):
        out["back"] = sum("back" in r for r in l.values())
    if u:
        out["u"] = dict(collections.Counter(r["role"] for r in u.values()).most_common())
    return out


def ties(S):
    """Every comparison, link and use that a store holds, for the page to show under the statement it is about. A link is shown
    under each of its ends. Where an end is a comparison or a use, it is shown under the statement that record is about. A link
    that a decision took back stays, marked so, and is counted apart. Each statement gets the counts of what is tied to it, and a
    link among a project's own records that counts against a statement is put on that statement, as reports() does for the links
    of a harvest. Returns what ties.json holds, the records under each statement, and the ids that no statement here shows."""
    says = {x["id"]: x for s in S for x in s["says"]}
    words, held, stores = {}, {}, []
    for q in sorted(FIELDS.glob("*/*/questions.json")):
        for k, v in json.loads(q.read_text(encoding="utf-8")).get("questions", {}).items():
            words.setdefault(k, v["words"])
    for store in sorted(FIELDS.glob("*/*/store")):
        recs = Store(store).records
        held.update(recs)
        if any(r["type"] != "statement" for r in recs.values()):
            stores.append((store.parent, recs))

    def about(i):
        r = held.get(i)
        i = r["statement"].get("record") if r and r["type"] in ("comparison", "use") else i
        return i if i in says else None

    def place(e):
        return {k: e[k] for k in ("repo", "commit", "path", "at") if k in e}

    def ref(e):
        """What the page shows of a ref: a place, a file by its digest, a record, or why there is none."""
        if "place" in e:
            return place(e["place"])
        if "file" in e:
            return {"file": "sha-256:" + e["file"]["value"], **({"at": e["at"]} if "at" in e else {})}
        return {k: e[k] for k in ("record", "missing") if k in e}

    def seal(by):
        """How the order of rule and result is known: a list of refs, or the freeze of the plan with each reading made before it."""
        if isinstance(by, dict) and "freeze" in by:
            return {"freeze": ref(by["freeze"]), "reads": [[x.get("by", ""), x.get("verdict", "")] for x in by.get("reads", [])]}
        return [ref(e) for e in by] if isinstance(by, list) else []

    out, loose, tasks, per = [], [], {}, collections.defaultdict(lambda: {"c": [], "l": [], "u": []})
    for folder, recs in stores:
        done, (counted, context, _) = retie.decisions(folder), retie.against(folder)
        how, context = {r["id"]: h for L in counted.values() for r, h in L}, {r["id"] for r in context}
        theirs, by = is_own(folder), collections.Counter(r["author"] for r in recs.values() if r["type"] != "statement").most_common(1)[0][0]
        first = {} if theirs else retie.order(folder)        # which end a harvest's reason calls "A": only its run keeps that
        got = {"field": folder.parts[-2], "source": folder.parts[-1], "own": theirs, "by": by, "comparisons": [], "links": [], "uses": []}
        for i, r in sorted(recs.items()):
            who = {} if r["author"] == by else {"by": r["author"]}
            if r["type"] == "comparison":
                x = {"id": i, "of": r["statement"].get("record"), "clause": r["clause"], "expected": r["expected"], "sealed": r["sealed"], "state": r["state"], **{k: r[k] for k in ("match", "effect", "verdict", "why") if k in r},
                     "stake": {"file": "sha-256:" + r["stake"]["file"]["value"], "at": r["stake"].get("at", "")} if "file" in r["stake"] else {"place": place(r["stake"]["place"])} if "place" in r["stake"]
                     else {"missing": r["stake"].get("missing", "")}, "sealed_by": seal(r.get("sealed_by")), **who}
                if isinstance(r["chance"], str):
                    x["chance"] = r["chance"]
                if "planned" in r["runs"]:
                    x["runs"] = [r["runs"]["planned"], r["runs"]["finished"]]
                at, kind = [about(i)], "c"
                got["comparisons"].append(x)
            elif r["type"] == "use":
                x = {"id": i, "of": r["statement"].get("record"), "task": r["task"], "role": r["role"], "why": r["why"], **who}
                if r["task"] in words:
                    tasks[r["task"]] = words[r["task"]]
                at, kind = [about(i)], "u"
                got["uses"].append(x)
            elif r["type"] == "link":
                ends = [e.get("record") for e in (r["from"], r["to"])]
                x = {"id": i, "from": ends[0] or place(r["from"]["place"]), "to": ends[1] or place(r["to"]["place"]), "rel": r["relation"], "because": r["because"], **({"native": r["native"]} if r.get("native") else {}), **who}
                d = done.get(i)
                if i in first:
                    x["a"] = first[i]
                if d and d["do"] in ("mend", "withdraw"):
                    x.update({"back": d["do"], "why": d.get("why", "")})
                elif i in how or i in context:
                    x.update({"against": i in how, "read": how[i] if i in how else retie.how(d or {})})
                elif d:
                    x["read"] = retie.how(d)
                at, kind = [about(e) for e in ends if e], "l"
                via = {e: about(e) for e in ends if e and about(e) and about(e) != e}
                if via:
                    x["via"] = via
                got["links"].append(x)
                if theirs and i in how and ends[1] in says:        # it counts against a statement here, by FORMAT's rule
                    says[ends[1]].setdefault("against", []).append({"by": ends[0], "relation": r["relation"], "because": r["because"], "read": how[i], "a": None, "own": True})
            else:
                continue
            at = [a for a in dict.fromkeys(at) if a]
            if not at:
                loose.append(i)
            for a in at:
                per[a][kind].append(x)
        out.append(got)
    for i, x in says.items():
        mine = per.get(i)
        if mine:
            t = {"c": len(mine["c"]), "met": sum(c.get("match") == "met" for c in mine["c"]), "missed": sum(c.get("match") == "missed" for c in mine["c"]),
                 "l": sum("back" not in l for l in mine["l"]), "back": sum("back" in l for l in mine["l"]), "u": len(mine["u"])}
            x["t"] = {k: n for k, n in t.items() if n}
    for s in S:
        t = summed(s["says"], per)
        if t:
            s["t"] = t
    return {"stores": out, "tasks": tasks}, per, loose


def shown(repo, at, path):
    return subprocess.run(["git", "-C", str(flow.HOME / repo.split("/")[1]), "show", "--end-of-options", at + ":" + path], capture_output=True, text=True, check=True).stdout


def promises(page, code, at):
    """The numbered constraints of a design page, with the strongest support each one states for itself."""
    out = []
    for line in page.splitlines():
        m = re.match(r"\| (\d+) \| (.*) \|$", line)
        if not m:
            continue
        says, how, state = m[2].split(" | ")
        by = [w for w, yes in (("machine", "PROVED" in state and "lean/" in state), ("paper", "PROVED on paper" in state), ("assumed", "ASSUMED" in state), ("run", "RUN" in state)) if yes]
        tests = [n for n in dict.fromkeys(re.findall(r"`([a-z][a-z0-9_]{12,})`", state)) if "fn %s(" % n in code]
        says = says.replace("**", "").strip()
        head = re.match(r"\*\*(.+?)\*\*", m[2])[1].rstrip(".")
        out.append({"n": int(m[1]), "says": head, "more": says[len(head):].lstrip(". "), "how": how.replace("**", ""), "state": state, "by": by, "tests": [{"name": n, "line": code[:code.index("fn %s(" % n)].count("\n") + 1} for n in tests]})
    return out


def match(r, answers):
    """Which finding each answer is about. Two readers can use one label, and their answers then come as two lists, one after the other."""
    parts = [{f["label"]: f for f in r["found"] if f["id"].startswith(i + ".")} for i in r["reports"]]

    def labels(a):
        x = a["finding"]
        for m in re.findall(r"([A-Z]+-?)(\d+) to [A-Z]+-?(\d+)", x):
            x += " " + " ".join(m[0] + str(n) for n in range(int(m[1]), int(m[2]) + 1))
        return list(dict.fromkeys(re.findall(r"[A-Z]+-?\d+", x)))

    def pairs(k, first):
        got = []
        for n, a in enumerate(answers):
            for label in labels(a):
                have = [p for p in parts if label in p]
                if len(have) > 1 and "both readers" not in a["finding"]:
                    said = re.search(r"(Claims|claims|Machine|machine) " + label, a["finding"])
                    have = [p for p, i in zip(parts, r["reports"]) if i.endswith(said[1].lower())] if said else [parts[first if n < k else 1 - first]]
                got += [(p[label], a) for p in have if label in p]
        return got

    return max((pairs(k, first) for k in range(len(answers) + 1) for first in range(len(parts))), key=lambda g: len({f["id"] for f, _ in g}))


WEIGHT = {"critical": 0, "break": 0, "high": 1, "fault": 1, "medium": 2, "state machine": 2}
def rounds(S):
    """One attack on one version, with everyone who took part in it. The readers' parts come together here."""
    out = {}
    for s in S:
        e = s["_e"]
        r = out.setdefault(e["report"], {"version": int(re.search(r"\.v(\d+)\.", s["id"])[1]), "date": s["date"], "reports": [], "found": [], "answered": None, "declined": False, "ran": 0, "failed": 0, "by": None, "broken": False})
        r["reports"].append(s["id"])
        r["declined"] |= e["declined_to_attack"]
        if isinstance(e["reader"], str):
            r["by"] = e["reader"]
        if isinstance(e["answered_by"], int):
            r["answered"] = e["answered_by"]
        r["broken"] |= bool(re.match(r"\W*Verdict:\W*broken", e["verdict"] or ""))
        for x in e["rerun"] if isinstance(e["rerun"], list) else []:
            r["ran"] += x["run"]
            r["failed"] += len(x["failed"])
        for f in e["findings"]:
            kind = re.split(r" \(| to ", f["kind"])[0]
            r["found"].append({"id": s["id"] + "." + f["label"].lower(), "label": f["label"], "kind": kind, "says": f["words"], "weight": WEIGHT.get(kind, 3), "about": "", "done": ""})
    for r in out.values():
        answers = [a for s in S if s["id"] in r["reports"] for a in s["_e"]["answers"]]
        for f, a in match(r, answers):
            f["about"], f["done"] = a["about"], a["done"]
        r["found"].sort(key=lambda f: f["weight"])
        w = [f["weight"] for f in r["found"]]
        r["result"] = "broken" if r["broken"] or 0 in w else "declined" if r["declined"] else "faults" if 1 in w or 2 in w else "held"
        del r["broken"], r["declined"]
    return sorted(out.values(), key=lambda r: r["version"])


def concluded(t, mine, told):
    """A study whose answer was drawn from its statements by conclude.py. Its confidence is that of its weakest point, and a point has
    that of the best statement under it."""
    order = ["low", "medium", "high"]
    says = {x["id"]: x["conf"] if x["conf"] in order else "low" for s in mine for x in s["says"]}        # a statement a person kept has no confidence of its own: it counts as the lowest
    c = told.get(t["id"])
    t["conf"] = "drawn"
    if not c:
        return
    now = conclude.seal(*conclude.study({"topics": [t], "studies": mine}, t["id"]))
    t["end"] = {k: c[k] for k in ("answer", "short", "status", "rests_on", "against", "next", "of", "said")} | {"by": [NAMES.get(x, x) for x in c["by"]], "behind": now != c["seal"]}
    t["conf"] = "person" if c["disputed"] else min((max((says.get(i, "low") for i in p["from"]), key=order.index) for p in c["rests_on"]), key=order.index)


def topics(S):
    """Missions, and the studies under them. A study is a question and everything done about it, however many reports that took."""
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    told = json.loads(conclude.OUT.read_text(encoding="utf-8")) if conclude.OUT.exists() else {}
    left = {s["id"] for s in S}
    for m in plan["missions"]:
        at = next(s["commit"] for s in sorted(S, key=lambda s: bool(s.get("own"))) if s["repo"] == m["repo"])        # the commit a harvest read, where there was one
        page = re.sub(r"[*_`]", "", re.sub(r"\s+", " ", shown(m["repo"], at, "README.md")))
        for k in ("why", "how"):
            if m[k] not in page:
                raise SystemExit("%s's README doesn't say: %s" % (m["name"], m[k]))
        m["at"] = at
    for t in plan["studies"]:
        mine = [s for s in S if bool(s.get("own")) == bool(t.get("own")) and any(s["id"] == f or s["id"].startswith(f + ".") for f in t["from"])]
        if not mine:
            raise SystemExit(t["id"] + " has no report")
        left -= {s["id"] for s in mine}
        t["reports"] = [s["id"] for s in mine]
        t["to"], t["since"] = max(s["date"] for s in mine), min(s["date"] for s in mine)
        if any(s["field"] != t["field"] for s in mine):
            raise SystemExit(t["id"] + " has reports from another field")
        if t.get("own"):                    # a project's own records: nothing here was read by a harvest, and no answer is drawn
            t["conf"] = "own"
            continue
        t["conf"] = "unread"
        if not all(s["says"] or s["read"] for s in mine):
            continue
        at, repo = mine[0]["commit"], mine[0]["repo"]
        if "page" not in t:
            concluded(t, mine, told)
            continue
        page, code = shown(repo, at, t["page"]), shown(repo, at, t["code"])
        t["version"] = int(re.search(r"^\*Version (\d+)", page, re.M)[1])
        t["promises"], t["rounds"] = promises(page, code, at), rounds(mine)
        t["file"] = {"repo": repo, "commit": at, "page": t["page"], "code": t["code"]}
        attacked = [r for r in t["rounds"] if r["result"] != "declined"]
        # An attack from outside is what the design page itself says is missing.
        t["outside"] = "no attack has yet come from outside" not in re.sub(r"\s+", " ", page.lower())
        t["conf"] = {"broken": "low", "faults": "low", "held": "high" if t["outside"] else "medium"}[attacked[-1]["result"]]
        t["unanswered"] = [f["id"] for r in t["rounds"] for f in r["found"] if f["weight"] < 2 and r["answered"] and not f["done"]]
    if left:
        raise SystemExit("no study holds: " + ", ".join(sorted(left)))
    return plan


def directions(plan):
    """What the evidence can't settle: somebody has to say where to go next."""
    idle = []
    for t in plan["studies"]:
        if t.get("rounds") and t["rounds"][-1]["result"] == "declined":
            last = max(r["version"] for r in t["rounds"] if r["result"] != "declined")
            idle.append((t["id"], t["rounds"][-1]["by"], last, t["version"]))
    if not idle:
        return []
    return [{"id": "attack-next", "asks": "Who should attack %s next?" % " and ".join("the " + i[0] for i in idle), "topics": [i[0] for i in idle],
             "why": ["%s read the newest versions and declined to attack them." % idle[0][1]] + ["Nobody has attacked the %s since version %d. It's now at version %d." % (i[0], i[2], i[3]) for i in idle],
             "options": ["Find a person from outside", "Ask another maker's model", "Leave it for now"]}]


def gates(S, runs, store_bad, quotes, tied=None, loose=()):
    """Grace's rule: ask it as a question, and never let a question nobody asked look like a pass. The checks on the harvest are
    over what a harvest read. A project's own records have a check of their own, and so does what is tied to a statement."""
    theirs, S = [s for s in S if s.get("own")], [s for s in S if not s.get("own")]
    says = [x for s in S for x in s["says"]]
    used = {x["run"] for x in says}
    planted = [x for r in runs if r["id"] in used for x in r["planted"]]
    got, odd, split = sum(x["seen"] for x in planted), sum(x["outside"] or 0 for x in says), sum(x["conf"] == "person" for x in says)
    unshown, settled = sum(x["outside"] is None for x in says), sum("decided" in x for x in says)
    done = sum(s["read"] for s in S)
    return [
        {"id": "files", "ask": "Is every file the one its record names?", "is": "no" if store_bad else "yes", "why": "%d problems found" % len(store_bad) if store_bad else "all %d reports match their fingerprints" % len(S)},
        {"id": "quotes", "ask": "Is every quote really in its report?", "is": "yes" if quotes[0] == quotes[1] else "no", "why": "%d of %d found word for word" % tuple(quotes)},
        {"id": "planted", "ask": "Does the checking catch mistakes planted on purpose?", "is": "yes" if planted and got == len(planted) else "no", "why": "%d of %d caught" % (got, len(planted)), "go": {"view": "runs", "run": runs[-1]["id"]}},
        {"id": "outside", "ask": "Does a model from another maker agree?", "is": "no" if odd else "later" if unshown else "yes",
         "why": "%d serious objections across %d statements it was shown%s" % (odd, len(says) - unshown, ", and %d statements it was not shown" % unshown if unshown else ""), "next": "Each objection gets checked against the report.", "go": {"view": "say", "only": "checking", "topic": None}},
        {"id": "disputed", "ask": "Is every dispute settled?", "is": "you" if split else "yes", "why": "%d statement%s still disputed%s" % (split, "" if split == 1 else "s", ", and a person has decided %d" % settled if settled else ""), "go": {"view": "needs"}},
        {"id": "harvested", "ask": "Have all the listed reports been read this way?", "is": "later", "why": "%d of %d so far" % (done, len(S)), "go": {"view": "fields"}},
        {"id": "signed", "ask": "Are the records signed?", "is": "later", "why": "none yet"},
    ] + own_gates(theirs, tied, loose)


def own_gates(theirs, tied, loose):
    out = []
    if theirs:
        mine = [x for s in theirs for x in s["says"]]
        fails, waits = [x for x in mine if x.get("fails")], collections.Counter()
        for s in theirs:
            waits.update(s["waits"])
        told = lambda c: " (%s)" % ", ".join("%s: %d" % (w.replace("_", " "), n) for w, n in c.most_common()) if c else ""
        out.append({"id": "own", "ask": "Do the projects' own records hold?", "is": "no" if fails else "later" if waits else "yes",
                    "why": "%d of %d statements have a row that fails%s, and %d of their %d other records have no row yet%s" % (
                        len(fails), len(mine), told(collections.Counter(w for x in fails for w in x["fails"])), sum(s["rows"][2] for s in theirs), sum(sum(s["records"].values()) for s in theirs) - len(mine), told(waits)),
                    "next": "A record that rests on something weaker is its project's to mend. Nothing here changes a record that was taken in.", "go": {"view": "say", "only": "fails", "topic": None}})
    if tied:
        n = {k: sum(len(s[k]) for s in tied["stores"]) for k in ("comparisons", "links", "uses")}
        out.append({"id": "ties", "ask": "Is every comparison, link and tie to a task shown under a statement?", "is": "no" if loose else "yes",
                    "why": "%d comparisons, %d links and %d ties to tasks are in the stores, and %s" % (n["comparisons"], n["links"], n["uses"], "%d of them name no statement on this page" % len(loose) if loose else "each is shown under a statement")})
    return out


def main(names):
    was = json.loads((OUT / "index.json").read_text(encoding="utf-8")) if (OUT / "index.json").exists() else None
    runs, last, first = runs_of(names, was)
    gone = {r["id"]: r["field"] for r in runs if "carried" in r}
    told, history = statements(runs, last, first)
    S, files, bad, rows, quotes, carried = reports(told, was, gone)
    theirs, more = own(files)
    twice = sorted({s["id"] for s in S} & {s["id"] for s in theirs}) + sorted({x["id"] for s in S for x in s["says"]} & set(more))
    if twice:
        raise SystemExit("a project's own record and a harvested one have the same id: " + ", ".join(twice[:10]))
    S = sorted(S + theirs, key=lambda s: (s["date"], s["field"], s["id"]))
    if carried["statements"]:
        past = json.loads((OUT / "history.json").read_text(encoding="utf-8"))
        lent = [x["id"] for s in S for x in s["says"] if x["run"] in gone]
        if [i for i in lent if i not in past]:
            raise SystemExit("history.json has nothing for a statement that is carried: " + ", ".join([i for i in lent if i not in past][:10]))
        history.update({i: past[i] for i in lent})
    tied, per, loose = ties(S)
    plan = topics(S)
    for t in plan["studies"]:
        t["ties"] = summed([x for s in S if s["id"] in t["reports"] for x in s["says"]], per)
    for s in S:
        s.pop("_e", None)
    now = datetime.now(timezone.utc).isoformat(timespec="seconds")
    for r in runs:
        r.pop("_outside"), r.pop("_decided")
    news = [{"at": r["to"], "what": "run", "run": r["id"], "field": r["field"], "done": r["done"], "parts": r["parts"], "says": sum(x["run"] == r["id"] for s in S for x in s["says"])} for r in runs]
    prompts = [{"name": n, "by": b, "text": t} for n, b, t in (
        ("Writing the statements", "writer", flow.taught(flow.WRITE, "write")), ("The simple check", "checker", flow.taught(flow.LOOK, "look")), ("The check for missing conditions", "checker", flow.taught(flow.CONDITIONS, "look")),
        ("Mending", "senior", flow.MEND), ("The challenge", "challenger", flow.taught(flow.CHALLENGE, "look")), ("Setting out both sides", "third", flow.SIDES))]
    OUT.mkdir(parents=True, exist_ok=True)
    index = {"built": now, "meta": plan["meta"], "missions": plan["missions"], "directions": directions(plan), "topics": plan["studies"], "studies": S, "files": files, "runs": runs, "gates": gates(S, runs, bad, quotes, tied, loose), "news": news, "lessons": flow.LESSONS, "prompts": prompts}
    if gone:
        index["carried"] = {"runs": {r["id"]: r["carried"] for r in runs if "carried" in r}, **carried}
    for f, x in (("index", index), ("history", history), ("ties", {"built": now, **tied}), ("own", more), ("news", {"built": now, "news": news})):
        (OUT / (f + ".json")).write_text(json.dumps(x, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
        print("%-13s %5d KB" % (f + ".json", (OUT / (f + ".json")).stat().st_size // 1024))
    print("%d studies, %d files, %d statements, %d rows, %d problems" % (len(S), len(files), sum(len(s["says"]) for s in S), rows, len(bad)))
    if theirs:
        print("a project's own records: %d folders, %d statements, %d of them with a row that fails" % (len(theirs), len(more), sum(bool(x.get("fails")) for s in theirs for x in s["says"])))
    print("tied to a statement: %d comparisons, %d links, %d uses. %d name no statement on the page" % (*(sum(len(s[k]) for s in tied["stores"]) for k in ("comparisons", "links", "uses")), len(loose)))
    if gone:
        print("carried from the page data built before, for want of their working state: %d runs, %d statements. %d of those are in a store, each the record and the row there, and %d are in no store" % (
            len(gone), carried["statements"], carried["held"], carried["statements"] - carried["held"] - sum("what the page carries" in b for b in bad)))
    for b in bad[:40]:
        print("  WRONG  " + b)


if __name__ == "__main__":
    main(sys.argv[1:])
