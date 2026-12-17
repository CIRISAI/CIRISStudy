#!/usr/bin/env python3
"""Write what the page under docs/ draws. Code only: no model is asked anything.

    .venv/bin/python page.py RUN [RUN ...]

Studies come from the stores under fields/. Statements, and everything that happened to them, come from the harvest runs named, in
the order they were made. Where two runs finished the same part, the later one gives the statements and the earlier one their past.

    docs/data/index.json     the missions, the studies under them, the reports, their files, the statements and the runs
    docs/data/history.json   for each statement: how it was first put, who checked it, what they said, how it was mended
    docs/data/news.json      when this was written, and what finished; small, so an open page can ask for it again
"""
import collections, difflib, json, re, shutil, subprocess, sys, tempfile
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import conclude
import flow
from store import Store

OUT = HERE.parent / "docs" / "data"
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


def runs_of(names):
    """Each run's own figures, and for each part the last run that finished it."""
    runs, last, first = [], {}, {}
    for name in names:
        d = HERE / "runs" / name
        p = json.loads((d / "plan.json").read_text(encoding="utf-8"))
        log = flow.Log(d, p["cap"])
        app = flow.graph(log, d, flow.opened(d))
        who = {k: NAMES.get(m[0] if isinstance(m, list) else m, str(m)) for k, m in p["models"].items()}
        ends = [e for e in log.read() if e["event"] == "end"]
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
        runs.append({"id": name, "field": p["field"], "from": ends[0]["at"], "to": ends[-1]["at"], "cap": p["cap"], "cost": round(sum(cost.values()), 2), "steps": {k: round(c, 2) for k, c in cost.most_common()},
                     "calls": len(ends), "parts": len(p["parts"]), "done": len(done), "planted": planted, "outside": read,
                     "who": who, "again": p.get("from"), "_outside": outside})
    return runs, last, first


def statements(runs, last, first):
    out, history = collections.defaultdict(list), {}
    for part, (name, app, who, eid) in last.items():
        app0, who0 = first[part]
        recs, past, v = walk(app0, name, part, None, None, who0)
        if app0 is not app:
            recs, past, v = walk(app, name, part, recs, past, who)
        seen = next(r["_outside"] for r in runs if r["id"] == name)
        for n, r in enumerate(recs):
            i, p = r["id"], r["grounds"][1]["ref"]["place"]
            h = past[n]
            if i in seen:
                h = h + [{"step": "outside", "by": who.get("outside", "GPT-6.3 Astra"), "at": h[-1]["at"], "said": seen[i]}]
            history[i] = {"past": h, "sides": [{k: x.get(k) for k in ("what", "for", "against")} for x in v.get("sides") or [] if x.get("record") == i]}
            out[r["grounds"][0]["ref"]["file"]["value"]].append({
                "id": i, "says": r["says"], "when": r["when"].split(". ", 1)[-1], "strength": r["strength"], "kind": r["kind"], "run": name, "full": r["when"],
                "quote": r["grounds"][1]["how"].replace("the report says: ", "", 1), "line": int(p["at"].split()[-1]), "pile": v["piles"][i],
                "mended": sum(x["step"] == "mended" for x in h), "outside": sum(x["serious"] for x in seen[i]) if i in seen else next((sum(x["serious"] for x in y["said"]) for y in reversed(h) if y["step"] == "outside"), None), "_row": r})
    return out, history


def again(e):
    """What came of running the study's tests again: "passed", "failed", or nothing when it hasn't been done."""
    ran = [r for r in e["rerun"] if isinstance(r, dict)] if isinstance(e.get("rerun"), list) else []
    return "failed" if any(r["failed"] or r["not_finished"] for r in ran) else "passed" if ran else None


def confidence(x, e):
    """How far the chain behind a statement reaches. A disagreement stops it: between the same makers' models it goes to a person, and
    from another maker it's checked against the report first."""
    if x["pile"] != "agreed":
        return "person"
    if x["outside"]:
        return "checking"
    if x["strength"] != "measured" or again(e) == "failed":
        return "low"
    return ("low", "medium", "high")[(again(e) == "passed") + (x["outside"] == 0)]        # run again with nothing failing, and two makers agreeing


def reports(told):
    out, files, store_bad, rows, quotes = [], {}, [], 0, [0, 0]
    for store in sorted((HERE.parent / "fields").glob("*/*/store")):
        field, source = store.parts[-3], store.parts[-2]
        known = {f["digest"]: f for f in map(json.loads, (store / "files.jsonl").read_text(encoding="utf-8").splitlines())}
        store_bad += Store(store).check()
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
            refs = [("plan", "sha-256:" + p["sha256"]) for p in e["expected"]] if isinstance(e["expected"], list) else []
            refs += [("what was read", "sha-256:" + e["object_sha256"])] if e.get("object_sha256") else []
            refs += [("test", by_path[t][-1]) for t in e["tests"] if by_path.get(t)]
            refs += [("report", "sha-256:" + e["report_sha256"])]
            for _, r in refs:
                k = known[r]
                files.setdefault(r, {"kind": WORDS.get(k["kind"], k["kind"]), "at": k.get("at") or k.get("path"), "repo": e["repo"], "commit": k.get("commit") or e["read_at"], "date": k.get("date", "")[:10]})
            says = told.get(d[8:], [])
            if says:
                text = flow.plain(flow.show(e, e["report"]))[0]
                for x in says:
                    quotes[1] += 1
                    quotes[0] += flow.plain(x["quote"])[0].strip() in text
            plans = e["expected"] if isinstance(e["expected"], list) else []
            out.append({"id": e["id"], "field": field, "source": source, "asked": e["asked"][0].upper() + e["asked"][1:], "date": e.get("first_on_record", e["date"])[:10], "digest": d, "repo": e["repo"], "commit": e["read_at"], "report": e["report"],
                        "refs": [list(x) for x in dict.fromkeys(refs)], "planned": any(p["before_the_report"] for p in plans),
                        "says": [{**{k: v for k, v in x.items() if k != "_row"}, "conf": confidence(x, e), "again": again(e), "refs": row[x["id"]]["evidence_refs"], "row": {k: row[x["id"]].get(k) for k in ("type", "dimension", "score") if k in row[x["id"]]}} for x in says],
                        "_e": e, "read": bool(says) or e["id"] in EMPTY, "parts": [] if says else [f["words"] for f in e["findings"]]})
    out.sort(key=lambda s: (s["date"], s["field"], s["id"]))
    return out, files, store_bad, rows, quotes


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
    says = {x["id"]: x["conf"] for s in mine for x in s["says"]}
    c = told.get(t["id"])
    t["conf"] = "drawn"
    if not c:
        return
    now = conclude.seal(*conclude.study({"topics": [t], "studies": mine}, t["id"]))
    order = ["low", "medium", "high"]
    t["end"] = {k: c[k] for k in ("answer", "short", "status", "rests_on", "against", "next", "of", "said")} | {"by": [NAMES.get(x, x) for x in c["by"]], "behind": now != c["seal"]}
    t["conf"] = "person" if c["disputed"] else min((max((says.get(i, "low") for i in p["from"]), key=order.index) for p in c["rests_on"]), key=order.index)


def topics(S):
    """Missions, and the studies under them. A study is a question and everything done about it, however many reports that took."""
    plan = json.loads((HERE / "studies.json").read_text(encoding="utf-8"))
    told = json.loads(conclude.OUT.read_text(encoding="utf-8")) if conclude.OUT.exists() else {}
    left = {s["id"] for s in S}
    for m in plan["missions"]:
        at = next(s["commit"] for s in S if s["repo"] == m["repo"])
        page = re.sub(r"[*_`]", "", re.sub(r"\s+", " ", shown(m["repo"], at, "README.md")))
        for k in ("why", "how"):
            if m[k] not in page:
                raise SystemExit("%s's README doesn't say: %s" % (m["name"], m[k]))
        m["at"] = at
    for t in plan["studies"]:
        mine = [s for s in S if any(s["id"] == f or s["id"].startswith(f + ".") for f in t["from"])]
        left -= {s["id"] for s in mine}
        t["reports"] = [s["id"] for s in mine]
        t["to"], t["since"] = max(s["date"] for s in mine), min(s["date"] for s in mine)
        if any(s["field"] != t["field"] for s in mine):
            raise SystemExit(t["id"] + " has reports from another field")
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


def gates(S, runs, store_bad, quotes):
    """Grace's rule: ask it as a question, and never let a question nobody asked look like a pass."""
    says = [x for s in S for x in s["says"]]
    used = {x["run"] for x in says}
    planted = [x for r in runs if r["id"] in used for x in r["planted"]]
    got, odd, split = sum(x["seen"] for x in planted), sum(x["outside"] or 0 for x in says), sum(x["pile"] == "disputed" for x in says)
    done = sum(s["read"] for s in S)
    return [
        {"id": "files", "ask": "Is every file the one its record names?", "is": "no" if store_bad else "yes", "why": "%d problems found" % len(store_bad) if store_bad else "all %d reports match their fingerprints" % len(S)},
        {"id": "quotes", "ask": "Is every quote really in its report?", "is": "yes" if quotes[0] == quotes[1] else "no", "why": "%d of %d found word for word" % tuple(quotes)},
        {"id": "planted", "ask": "Does the checking catch mistakes planted on purpose?", "is": "yes" if planted and got == len(planted) else "no", "why": "%d of %d caught" % (got, len(planted)), "go": {"view": "runs", "run": runs[-1]["id"]}},
        {"id": "outside", "ask": "Does a model from another maker agree?", "is": "no" if odd else "yes", "why": "%d serious objections across %d statements it was shown" % (odd, sum(x["outside"] is not None for x in says)), "next": "Each objection gets checked against the report.", "go": {"view": "say", "only": "checking", "topic": None}},
        {"id": "disputed", "ask": "Is every dispute settled?", "is": "you" if split else "yes", "why": "%d statement%s still disputed" % (split, "" if split == 1 else "s"), "go": {"view": "needs"}},
        {"id": "harvested", "ask": "Have all the listed reports been read this way?", "is": "later", "why": "%d of %d so far" % (done, len(S)), "go": {"view": "fields"}},
        {"id": "signed", "ask": "Are the records signed?", "is": "later", "why": "none yet"},
    ]


def main(names):
    runs, last, first = runs_of(names)
    told, history = statements(runs, last, first)
    S, files, bad, rows, quotes = reports(told)
    plan = topics(S)
    for s in S:
        s.pop("_e")
    now = datetime.now(timezone.utc).isoformat(timespec="seconds")
    for r in runs:
        r.pop("_outside")
    news = [{"at": r["to"], "what": "run", "run": r["id"], "field": r["field"], "done": r["done"], "parts": r["parts"], "says": sum(x["run"] == r["id"] for s in S for x in s["says"])} for r in runs]
    prompts = [{"name": n, "by": b, "text": t} for n, b, t in (
        ("Writing the statements", "writer", flow.taught(flow.WRITE, "write")), ("The simple check", "checker", flow.taught(flow.LOOK, "look")), ("The check for missing conditions", "checker", flow.taught(flow.CONDITIONS, "look")),
        ("Mending", "senior", flow.MEND), ("The challenge", "challenger", flow.taught(flow.CHALLENGE, "look")), ("Setting out both sides", "third", flow.SIDES))]
    OUT.mkdir(parents=True, exist_ok=True)
    for f, x in (("index", {"built": now, "meta": plan["meta"], "missions": plan["missions"], "directions": directions(plan), "topics": plan["studies"], "studies": S, "files": files, "runs": runs, "gates": gates(S, runs, bad, quotes), "news": news, "lessons": flow.LESSONS, "prompts": prompts}), ("history", history), ("news", {"built": now, "news": news})):
        (OUT / (f + ".json")).write_text(json.dumps(x, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
        print("%-13s %5d KB" % (f + ".json", (OUT / (f + ".json")).stat().st_size // 1024))
    print("%d studies, %d files, %d statements, %d rows, %d problems" % (len(S), len(files), sum(len(s["says"]) for s in S), rows, len(bad)))


if __name__ == "__main__":
    main(sys.argv[1:])
