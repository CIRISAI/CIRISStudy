#!/usr/bin/env python3
"""Compare what a plan said beforehand with what was found: one `comparison` record for each rule that a statement reports on.

    stakes.py list FOLDER                                 code only: each run's plans, and whether each was on record before its report
    stakes.py price FOLDER [--only IDS]                   what a run would cost. No call is made
    stakes.py run NAME FOLDER --cap DOLLARS [--only IDS]  find the rules, check them, and let another maker read what was kept
    stakes.py status NAME

FOLDER is a source's folder under fields/, with what gather.py listed and a store of statements.

Sonnet reads the plans of one experiment as they stand now, with the statements harvested from its report, and lists the rules:
what each expected, the plan's own words for it, and the statement that reports its result. A fresh Sonnet says which
comparisons do not hold, and a model from another maker does the same with what is left. A comparison all three let stand
becomes a record. One that a reader refused is listed in doubt.tsv for a person. A rule no statement reports on is listed in
unreported.tsv: nothing can be written for it, because a comparison has to name what was found.

Three things are code's and never a model's:

- The rule's words have to be in the plan, letter for letter. A rule whose words are not there is dropped and counted.
- A chance is kept only if the plan's own words hold the number. Where the plan gives it for the other of two answers, code
  takes it from one.
- Whether the rule was sealed before the result. Code finds the first version of the plan that holds the rule's words, and the
  first version of the report that holds the words the statement quotes. `before`: the rule's words are in a commit that the
  commit of the result's words was built on. `after`: no version of that plan is. `unknown`: the plan was there but not these
  words, or the two are on lines of history that met later, or the statement's words were not found.

Two kinds of mistake are planted. Statements from another field's store are put among the experiment's own: a rule tied to
one is a mistake of the first reader. And for one experiment in four, each later reader is asked once more with one comparison
turned round, met for missed: a reader that lets it stand has missed it. What is planted is counted and never written.

What is weak. "On record before" is about the repository's history, and says nothing of what was known off the record. A rule
reworded after its result counts as `unknown`, though an earlier wording may have been sealed. A model reads only the plan as
it stands now, so a rule that was taken out is not seen. A comparison says a result met or missed a rule. It never says the
statement is true.
"""
import argparse, collections, csv, hashlib, json, random, re, subprocess, sys
from decimal import Decimal, InvalidOperation
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import flow
from store import Store, study
from uses import AUTHOR, asker, each, owner, statements

FIND, CHECK, OUTSIDE = flow.WRITER, flow.CHECKER, flow.ASTRA
PLANTS, FLIP, CUT = 2, 4, 300000        # statements planted in each experiment; one experiment in this many gets a turned comparison; most characters of plans shown
STATES, MATCHES, EFFECTS = ["scored", "void", "not_run", "unfinished"], ["met", "missed", "unclear"], ["found", "none", "unclear"]

RULES = """You compare what was planned with what was found. You are given the plans of one experiment, which say beforehand what would count as which result, and the statements harvested from its report. Each statement was checked against the report.

List the rules in the plans. A rule says beforehand what result would count: a gate, a bar, a prediction, a condition under which a claim fails, a list of the possible answers. Leave out how the work is to be done, and what is only described. Where an amendment changes a rule, give the rule as the first plan has it and again as amended: they are two rules. Where a plan lists several answers to one question, that is one rule: "expected" names the answer the plan held most likely, or all of them if it favours none.

For each rule:
- "plan": the label of the plan it is in.
- "clause": the plan's own name or number for the rule, then a few words saying what it is.
- "quote": 5 to 60 words copied exactly from that plan, the ones that state the rule and its bar.
- "expected": one plain sentence saying what the plan said would happen or what had to be met, with its number.
- "chance": the number the plan gives for how likely an answer to this rule is, as a decimal between 0 and 1. "" if the plan gives none. Never work one out.
- "chance_quote": the plan's exact words that hold that number. "" if none.
- "chance_for": "came_out" if that number is for the answer that came out. "other" if the rule has two answers and the number is for the other one. "" if there is no number or no result.
- "planned": how many runs the plan calls for under this rule. 0 if it does not say.
- "statement": the label of the one statement that reports this rule's result. "" if none does. Most plans hold rules that no statement reports on, and many statements report on no rule.

And where there is a statement, otherwise "" or 0:
- "state": "scored" if the result was compared with the rule, "void" if the run or the rule was thrown out, "not_run" if the statement says it was not run, "unfinished" if it stopped part way.
- "match": for a scored rule, "met" if the result is what the rule expected, "missed" if it is not, "unclear" if the statement does not settle it.
- "effect": for a scored rule, "found" if the thing looked for was seen, "none" if it was looked for and not seen, "unclear" if the statement does not say. A rule can be met with none found, when none was expected.
- "verdict": the report's own word for this result, where the statement gives one, such as PASS or FALSIFIED.
- "finished": how many runs the statement says were finished. 0 if it does not say.
- "why": for anything void, not run, unfinished or unclear, and for fewer runs than planned: the reason, in one sentence.

Judge from the words given. Do not judge whether a statement is true."""

DOUBT = """Another reader compared the plans of one experiment with the statements harvested from its report. You are given the plans and the comparisons. Each has a rule in a plan's own words, what the rule expected, the statement said to report its result, and how the two were judged: a state (scored, void, not_run, unfinished), and for a scored one a match (met: the result is what the rule expected; missed: it is not; unclear) and an effect (found, none, unclear).

Say which comparisons do not hold:
- the quoted words are not a rule, or "expected" is not what the plan says there;
- the statement does not report this rule's result;
- the state, the match or the effect is not what the statement's words give.

Return only those, each with one plain sentence saying why. If every comparison holds, return an empty list. Do not judge whether a statement is true."""

S, N = {"type": "string"}, {"type": "integer"}
FOUND = {"type": "object", "additionalProperties": False, "required": ["rules"], "properties": {"rules": {"type": "array", "items": {
    "type": "object", "additionalProperties": False,
    "required": ["plan", "clause", "quote", "expected", "chance", "chance_quote", "chance_for", "planned", "statement", "state", "match", "effect", "verdict", "finished", "why"],
    "properties": {"plan": S, "clause": S, "quote": S, "expected": S, "chance": S, "chance_quote": S, "chance_for": {"type": "string", "enum": ["came_out", "other", ""]}, "planned": N,
                   "statement": S, "state": {"type": "string", "enum": STATES + [""]}, "match": {"type": "string", "enum": MATCHES + [""]},
                   "effect": {"type": "string", "enum": EFFECTS + [""]}, "verdict": S, "finished": N, "why": S}}}}}
WRONG = {"type": "object", "additionalProperties": False, "required": ["wrong"], "properties": {"wrong": {"type": "array", "items": {
    "type": "object", "additionalProperties": False, "required": ["label", "why"], "properties": {"label": S, "why": S}}}}}


def rows(p):
    with p.open(encoding="utf-8", newline="") as h:
        return list(csv.DictReader(h, delimiter="\t"))


class History:
    """Every version of a source's plans and reports, as gather.py listed them, read back from the repository and checked."""

    def __init__(self, folder):
        self.listing = json.loads((folder / "experiments.json").read_text(encoding="utf-8"))
        self.repo, self.dir = self.listing["repo"], flow.HOME / self.listing["repo"].split("/")[1]
        self.versions = collections.defaultdict(list)
        for r in rows(folder / "changes.tsv"):
            if r["what"] != "removed":
                self.versions[r["path"]].append(r)
        self.texts, self.built = {}, {}

    def text(self, v):
        """One version, with marks and spacing evened out. It has to be the bytes that were listed."""
        if v["sha256"] not in self.texts:
            b = subprocess.run(["git", "-C", str(self.dir), "show", "--end-of-options", "%s:%s" % (v["commit"], v["path"])], capture_output=True, check=True).stdout
            if hashlib.sha256(b).hexdigest() != v["sha256"]:
                raise ValueError("%s at %s is not the version that was listed" % (v["path"], v["commit"][:12]))
            self.texts[v["sha256"]] = (b.decode("utf-8", "replace"), flow.plain(b.decode("utf-8", "replace"))[0])
        return self.texts[v["sha256"]]

    def first_with(self, path, words):
        q = flow.plain(words)[0].strip()
        return next((v for v in self.versions.get(path, []) if q and q in self.text(v)[1]), None)

    def before(self, a, b):
        """Was commit b built on commit a?"""
        if a == b:
            return False
        if (a, b) not in self.built:
            self.built[a, b] = subprocess.run(["git", "-C", str(self.dir), "merge-base", "--is-ancestor", a, b], capture_output=True).returncode == 0
        return self.built[a, b]

    def place(self, v, at):
        return {"place": {"repo": self.repo, "commit": v["commit"], "path": v["path"], "at": "%s %s" % (at, v["date"][:10])}}

    def seal(self, plan, quote, report, said):
        """before, after or unknown; the places that say so; and the version of the plan the rule is read from."""
        now = self.versions[plan][-1]
        rule, result = self.first_with(plan, quote), self.first_with(report, said)
        if not rule or not result:
            return "unknown", None, now
        earlier = [v for v in self.versions[plan] if self.before(v["commit"], result["commit"])]
        with_words = [v for v in earlier if flow.plain(quote)[0].strip() in self.text(v)[1]]
        there = self.place(result, "the result's words, first on record")
        if with_words:
            return "before", [self.place(rule, "the rule's words, first on record"), there], with_words[-1]
        if not earlier:
            return "after", [self.place(self.versions[plan][0], "the plan, first on record"), there], now
        return "unknown", [self.place(rule, "the rule's words, first on record"), there], now


def said(r):
    """The words a statement quotes from its report."""
    how = next((g.get("how", "") for g in r.get("grounds", []) if g.get("role") == "source"), "")
    return how.split("the report says: ", 1)[1] if "the report says: " in how else ""


def work(folder, only=None, foreign=None, seed=0):
    """What each experiment's readers are shown. Code only."""
    h = History(folder)
    recs = statements(folder / "store")
    far = statements(foreign) if foreign else {}
    ex = {e["id"]: e for e in h.listing["experiments"]}
    mine = collections.defaultdict(list)
    for i in sorted(recs):
        mine[owner(i, ex)].append(i)
    out = collections.OrderedDict()
    for i, e in ex.items():
        if only and i not in only or not isinstance(e["expected"], list) or not mine[i]:
            continue
        plans, room, cut = collections.OrderedDict(), CUT, 0
        for n, p in enumerate(e["expected"], 1):
            v = h.versions[p["plan"]][-1]
            if v["sha256"] != p["sha256"]:
                raise ValueError("%s is not the version %s was listed with" % (p["plan"], i))
            t = h.text(v)[0]
            cut += len(t) > room
            plans["p%d" % n] = (p["plan"], t[:room] + ("\n==== cut here: %d of %d characters are shown" % (room, len(t)) if len(t) > room else ""))
            room = max(0, room - len(t))
        rnd = random.Random("%s %s" % (seed, i))
        ids = mine[i] + ["planted." + x for x in rnd.sample(sorted(far), min(PLANTS, len(far)))]
        rnd.shuffle(ids)
        out[i] = {"experiment": e, "plans": plans, "labels": {"s%d" % n: x for n, x in enumerate(ids, 1)}, "cut": cut, "turn": rnd.random() < 1 / FLIP}
    return h, recs, {"planted." + k: v for k, v in far.items()}, out


def material(w, recs, planted):
    e = w["experiment"]
    first = {p["plan"]: p for p in e["expected"]}
    plans = "\n".join("==== %s: %s, first on record %s, last changed %s. The report was first on record %s\n%s" % (
        l, path, first[path]["first_on_record"][:10], first[path]["last_changed"][:10], e["first_on_record"][:10], t) for l, (path, t) in w["plans"].items())
    sts = "\n".join("%s. %s\n    When: %s" % (l, (planted.get(i) or recs[i])["says"], (planted.get(i) or recs[i]).get("when", "")) for l, i in w["labels"].items())
    return "<plans>\n%s\n</plans>" % plans, "<statements>\n%s\n</statements>" % sts


def number(x):
    try:
        return Decimal(x.strip().rstrip("%").strip()) / (100 if x.strip().endswith("%") else 1)
    except (InvalidOperation, AttributeError):
        return None


def chance(r, plan_text):
    """The chance the plan gave the answer that came out, as the format writes it, or why there is none."""
    c = number(r.get("chance", ""))
    if c is None:
        return {"missing": "the stake gives none"}
    if not r.get("chance_for"):
        return {"missing": "the reader did not say which answer the plan's number is for"}
    q = flow.plain(r.get("chance_quote", ""))[0].strip()
    held = {Decimal(m.group(1)) / (100 if m.group(2) else 1) for m in re.finditer(r"(\d+(?:\.\d+)?)\s?(%?)", q)}
    if not q or q not in flow.plain(plan_text)[0] or c not in held or not 0 < c <= 1:
        return {"missing": "the reader gave a number that the plan's words do not hold"}
    c = 1 - c if r["chance_for"] == "other" else c
    return format(c.normalize(), "f") if 0 < c <= 1 else {"missing": "the plan's number leaves no chance for the answer that came out"}


def shown(c, recs, planted, match=None):
    st = planted.get(c["statement"]) or recs[c["statement"]]
    judged = ", ".join(x for x in (c["state"], match or c["match"], "effect " + c["effect"] if c["effect"] else "") if x)
    return "%s. Plan %s, rule: %s\n    The plan's words: \"%s\"\n    Expected: %s\n    Statement: %s\n    When: %s\n    Judged: %s%s%s" % (
        c["label"], c["plan"], c["clause"], c["quote"], c["expected"], st["says"], st.get("when", ""), judged,
        ". The report's word: " + c["verdict"] if c["verdict"] else "", ". Why: " + c["why"] if c["why"] else "")


def read_one(ask, i, w, recs, planted):
    """One experiment: its rules, what the two later readers refused, and the planted mistakes each met."""
    plans, sts = material(w, recs, planted)
    o = ask(i, "rules", FIND, RULES, plans + "\n\n" + sts, FOUND)
    out = {"experiment": i, "silent": o is None, "rules": [], "dropped": 0, "turned": None}
    flat = {l: flow.plain(t)[0] for l, (_, t) in w["plans"].items()}
    for r in (o or {}).get("rules", []):
        q = flow.plain(r.get("quote", ""))[0].strip()
        if r.get("plan") not in flat or len(q) < 20 or q not in flat[r["plan"]] or not r.get("clause", "").strip() or not r.get("expected", "").strip():
            out["dropped"] += 1
            continue
        st = w["labels"].get(r.get("statement", ""))
        out["rules"].append({**{k: (r.get(k) if isinstance(r.get(k), int) and not isinstance(r.get(k), bool) else 0) if k in ("planned", "finished") else str(r.get(k) or "").strip()
                                for k in FOUND["properties"]["rules"]["items"]["required"]},
                             "label": "c%d" % (len(out["rules"]) + 1), "path": w["plans"][r["plan"]][0], "statement": st or "", "planted": bool(st) and st in planted,
                             "refused_by": "", "refusal": ""})
    cs = [c for c in out["rules"] if c["statement"] and not c["planted"] and c["state"]]
    can = [c for c in cs if c["state"] == "scored" and c["match"] in ("met", "missed")]
    turned = random.Random("turn %s" % i).choice(can) if w["turn"] and can else None
    if turned:
        out["turned"] = {"label": turned["label"], "shown_to": [], "caught_by": []}
    for step, model in (("check", CHECK), ("outside", OUTSIDE)):
        left = [c for c in cs if not c["refused_by"]]
        if not left:
            break
        o2 = ask(i, step, model, DOUBT, "%s\n\n<comparisons>\n%s\n</comparisons>" % (plans, "\n".join(shown(c, recs, planted) for c in left)), WRONG)
        if o2 is None:                                  # a reader that gave no answer has let nothing stand
            for c in left:
                c["refused_by"], c["refusal"] = step, "no answer"
            continue
        by = {x.get("label"): x.get("why", "") for x in o2.get("wrong", [])}
        for c in left:
            if c["label"] in by:
                c["refused_by"], c["refusal"] = step, by[c["label"]]
        if turned:                                      # once more, with one comparison turned round
            other = {"met": "missed", "missed": "met"}[turned["match"]]
            o3 = ask(i, step + "+", model, DOUBT, "%s\n\n<comparisons>\n%s\n</comparisons>" % (
                plans, "\n".join(shown(c, recs, planted, other if c is turned else None) for c in cs)), WRONG)
            if o3 is not None:
                out["turned"]["shown_to"].append(step)
                if turned["label"] in {x.get("label") for x in o3.get("wrong", [])}:
                    out["turned"]["caught_by"].append(step)
    return out


def record(h, e, c, recs, taken):
    """The comparison as the format writes it, with how it was sealed."""
    st = recs[c["statement"]]
    sealed, by, v = h.seal(c["path"], c["quote"], e["report"], said(st))
    i = "%s.vs.%s" % (c["statement"], flow.slug(c["clause"])[:40].strip("_") or hashlib.sha256(c["quote"].encode()).hexdigest()[:8])
    i = i[:120].rstrip("._")
    i = next(x for x in [i] + ["%s_%d" % (i[:116], n) for n in range(2, 999)] if x not in taken)
    taken.add(i)
    planned, finished = c["planned"], c["finished"]
    r = {"spec": "ciris/study/0", "type": "comparison", "id": i, "author": AUTHOR, "statement": {"record": c["statement"]},
         "stake": {"file": {"alg": "sha-256", "value": v["sha256"]}, "at": "%s, in the words: %s" % (c["path"], c["quote"])},
         "clause": c["clause"], "expected": c["expected"], "chance": chance(c, h.text(h.versions[c["path"]][-1])[0]), "sealed": sealed,
         **({"sealed_by": by} if by else {}),
         "runs": {"planned": planned, "finished": finished} if planned >= 1 and finished >= 1 else
                 {"missing": "the plan gives no number of runs" if planned < 1 else "the plan calls for %d, and the statement does not say how many finished" % planned},
         "state": c["state"]}
    if c["state"] == "scored":
        r["match"] = c["match"] or "unclear"
        if c["effect"]:
            r["effect"] = c["effect"]
    for k in ("verdict", "why"):
        if c[k]:
            r[k] = c[k]
    return r


def run(a, d, folder):
    d.mkdir(parents=True, exist_ok=True)
    plan = d / "plan.json"
    p = json.loads(plan.read_text(encoding="utf-8")) if plan.exists() else {
        "folder": str(folder.resolve()), "only": a.only, "foreign": str(Path(a.foreign).resolve()) if a.foreign else None, "seed": a.seed,
        "models": {"find": FIND, "check": CHECK, "outside": OUTSIDE}, "stakes": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}
    plan.write_text(json.dumps(p, indent=1) + "\n", encoding="utf-8")
    folder = Path(p["folder"])
    h, recs, planted, W = work(folder, set(p["only"]) if p["only"] else None, p["foreign"], p["seed"])
    ask = asker(d, flow.Log(d, a.cap))
    got, stop = each(list(W), lambda i: read_one(ask, i, W[i], recs, planted))
    got = [g for g in got if g]
    (d / "comparisons.json").write_text(json.dumps(got, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    if stop:
        print("stopped: %s. Nothing is written to the store. Run it again and it carries on from here" % stop)
        return 1
    (d / "kept").mkdir(exist_ok=True)
    for f in (d / "kept").glob("*.json"):
        f.unlink()
    taken, doubt, bare = set(), [], []
    for g in got:
        e = W[g["experiment"]]["experiment"]
        for c in g["rules"]:
            if not c["statement"] or not c["state"]:
                bare.append([g["experiment"], c["path"], c["clause"], c["expected"], c["quote"]])
            elif c["planted"]:
                continue
            elif c["refused_by"]:
                doubt.append([g["experiment"], c["statement"], c["clause"], c["state"], c["match"], c["refused_by"], c["refusal"]])
            else:
                r = record(h, e, c, recs, taken)
                bad = sorted(study.comparison(r, {})) if study.fits(r, study.SCHEMA) else ["not in the format's shape"]
                if bad:
                    doubt.append([g["experiment"], c["statement"], c["clause"], c["state"], c["match"], "code", ", ".join(bad)])
                    c["refused_by"], c["refusal"] = "code", ", ".join(bad)
                else:
                    c["record"], c["sealed"] = r["id"], r["sealed"]
                    (d / "kept" / (r["id"] + ".json")).write_text(json.dumps(r, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    (d / "comparisons.json").write_text(json.dumps(got, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    for name, head, body in (("doubt.tsv", ["experiment", "statement", "clause", "state", "match", "refused_by", "refusal"], doubt),
                             ("unreported.tsv", ["experiment", "plan", "clause", "expected", "quote"], bare)):
        with (d / name).open("w", encoding="utf-8", newline="") as f:
            w = csv.writer(f, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, escapechar="\\", quotechar=None)
            w.writerow(head)
            w.writerows([re.sub(r"\s+", " ", str(x)) for x in row] for row in body)
    Store(folder / "store").add(d / "kept")
    return status(d)


def status(d):
    got = json.loads((d / "comparisons.json").read_text(encoding="utf-8"))
    log = [json.loads(x) for x in (d / "attempts.jsonl").read_text(encoding="utf-8").splitlines()] if (d / "attempts.jsonl").exists() else []
    rules = [c for g in got for c in g["rules"]]
    tied = [c for c in rules if c["statement"] and c["state"] and not c["planted"]]
    kept = [c for c in tied if c.get("record")]
    count = lambda xs, k: ", ".join("%s %d" % z for z in sorted(collections.Counter(x[k] or "none" for x in xs).items())) or "none"
    print("%d experiments read, %d with no answer from the first reader" % (len(got), sum(g["silent"] for g in got)))
    print("rules found: %d, and %d more dropped because their words are not in the plan" % (len(rules), sum(g["dropped"] for g in got)))
    print("  no statement reports on them: %d" % sum(not (c["statement"] and c["state"]) for c in rules))
    print("comparisons kept: %d, in %d experiments. State: %s. Match: %s" % (len(kept), sum(any(c.get("record") for c in g["rules"]) for g in got), count(kept, "state"),
                                                                             count([c for c in kept if c["state"] == "scored"], "match")))
    print("  sealed: %s" % count(kept, "sealed"))
    print("  with a chance from the plan: %d. With a number of runs: %d" % (sum(bool(c["chance"] and c["chance_for"]) for c in kept), sum(c["planned"] >= 1 and c["finished"] >= 1 for c in kept)))
    print("refused, for a person to look at: %d (by the check %d, by the other maker %d, not well formed %d)" % (
        sum(bool(c["refused_by"]) for c in tied), *(sum(c["refused_by"] == k for c in tied) for k in ("check", "outside", "code"))))
    print("planted statements: a rule was tied to one %d times" % sum(c["planted"] for c in rules))
    t = [g["turned"] for g in got if g["turned"]]
    for step, who in (("check", "the check"), ("outside", "the other maker")):
        print("  a comparison turned round was shown to %s %d times, and refused %d" % (who, sum(step in x["shown_to"] for x in t), sum(step in x["caught_by"] for x in t)))
    starts, ends = {x["call"] for x in log if x.get("event") == "start"}, {x["call"] for x in log if x.get("event") == "end"}
    print("spent $%.3f; calls that never came back: %d" % (sum(x.get("cost", 0) for x in log), len(starts - ends)))
    return 0


def price(folder, only, foreign, seed):
    h, recs, planted, W = work(folder, only, foreign, seed)
    tok = lambda x: len(x) / 3.6 * 1.25
    pay = lambda m, a, b: (a * m[1] + b * m[2]) / 1e6
    low = high = 0
    for i, w in W.items():
        plans, sts = material(w, recs, planted)
        a, n = tok(RULES + plans + sts), len(w["labels"])
        later = pay(CHECK, a, 300) + pay(OUTSIDE, a / 1.25, 300)
        low += pay(FIND, a, 250 * n * 0.5) + later * (1 + w["turn"]) * 0.8
        high += pay(FIND, a, FIND[3]) + (pay(CHECK, a, CHECK[3]) + pay(OUTSIDE, a, OUTSIDE[3])) * 2
    print("%d experiments with a plan and statements, %d statements, %d of them planted; %d plans cut short" % (
        len(W), sum(len(w["labels"]) for w in W.values()), sum(x in planted for w in W.values() for x in w["labels"].values()), sum(w["cut"] for w in W.values())))
    print("about $%.2f, and no more than $%.2f" % (low, high))


def listing(folder):
    """sealed.tsv: for each plan of each run, whether a version of it was on record before the report first was."""
    h = History(folder)
    out, c = [], collections.Counter()
    for e in h.listing["experiments"]:
        c["runs"] += 1
        if not isinstance(e["expected"], list):
            c["no plan"] += 1
            continue
        first = h.versions[e["report"]][0]
        yes = []
        for p in e["expected"]:
            vs = h.versions[p["plan"]]
            built = sum(h.before(v["commit"], first["commit"]) for v in vs)
            yes.append((bool(built), p["before_the_report"]))
            out.append([e["id"], p["plan"], len(vs), vs[0]["date"], first["date"], "yes" if built else "no", "yes" if p["before_the_report"] else "no", len(vs) - built])
            c["plans"] += 1
            c["plans changed after the report was first on record"] += bool(built) and built < len(vs)
        c["every plan in a commit the report's first was built on"] += all(a for a, _ in yes)
        c["every plan in an earlier commit, by the order gather.py used"] += all(b for _, b in yes)
        c["some plan, and not every one"] += any(a for a, _ in yes) and not all(a for a, _ in yes)
        c["no plan in a commit the report's first was built on"] += not any(a for a, _ in yes)
    with (folder / "sealed.tsv").open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["experiment", "plan", "versions", "plan_first_on_record", "report_first_on_record", "built_on", "earlier_by_order", "versions_not_built_on"])
        w.writerows(out)
    for k, v in c.items():
        print("%5d  %s" % (v, k))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="what", required=True)
    sub.add_parser("list").add_argument("folder")
    for w in ("price", "run"):
        q = sub.add_parser(w)
        if w == "run":
            q.add_argument("name")
            q.add_argument("--cap", type=float, required=True)
        q.add_argument("folder")
        q.add_argument("--only", nargs="+")
        q.add_argument("--foreign", help="another field's store, for statements that are not this experiment's")
        q.add_argument("--seed", type=int, default=0)
    sub.add_parser("status").add_argument("name")
    a = ap.parse_args(argv)
    runs = Path(__file__).resolve().parent / "runs"
    if a.what == "status":
        return status(runs / a.name)
    if a.what == "list":
        return listing(Path(a.folder))
    if a.what == "price":
        price(Path(a.folder), set(a.only) if a.only else None, a.foreign, a.seed)
        return 0
    return run(a, runs / a.name, Path(a.folder))


if __name__ == "__main__":
    sys.exit(main())
