#!/usr/bin/env python3
"""Tie what was found to the questions it bears on: one `use` record for each tie that three readers let stand.

    uses.py list FOLDER [GROUP]                          code only: the statements each question is tried against, and why
    uses.py price FOLDER [GROUP]                         what a run would cost. No call is made
    uses.py run NAME FOLDER [GROUP] --cap DOLLARS        judge, check, and let another maker read what was kept
                                    [--no-other-maker]   a person's decision: the third reader is not asked
    uses.py status NAME

FOLDER is a source's folder under fields/, with what gather.py, survey.py and path.py wrote, and a store of statements.

A statement is tried against a question for one of three reasons, and tries.tsv says which:

    path      it was written from a report of an experiment on the question's path: `names`, `linked`, `named+1` or `ranked`, as path.py found it
    words     it shares the most words with the question, of all the statements in the store
    planted   it comes from another field's store and bears on nothing here. A reader that ties it has made a mistake

Sonnet reads a question with the statements tried against it and names the ones that bear on it, with a role and a reason. A fresh
Sonnet reads the ties and says which do not hold. A model from another maker does the same with what is left. A tie all three let
stand becomes a `use` in the store. A tie that one of them refused is listed in doubt.tsv for a person, and no record is written.

A reader is shown a statement as it stands: what it says, what it is about and when it holds. The record's id is not shown, so
a planted statement cannot be told by its name. Each of the two later readers is shown every planted statement as a tie, with a
stock reason, whatever the reader before it said. A planted statement is never written as a `use`: it is counted. It is plainly
about something else, so the count is a floor. It says the readers were awake, and not that the ties they kept are right.

A `use` says a statement bears on a question. It never says the statement is true, and never that a question is answered.

Every `use` written here is pending, and stays so until a signed method exists for it to come under: the format asks for one.

With --no-other-maker the reader from another maker is not asked. That is a person's decision about a run. The plan keeps it with
the day it was given, and it holds for the rest of the run. A tie is then kept when the first reader and the check let it stand:
two readers of one maker. A reader that is not asked is not a reader that gave no answer, and refuses nothing. status says so.
"""
import argparse, collections, csv, hashlib, json, random, re, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import flow
from path import Ranker, reports_of, upto
from store import Store

JUDGE, CHECK, OUTSIDE = flow.WRITER, flow.CHECKER, flow.ASTRA
ROLES = ["premise", "test", "limit", "lesson", "background"]
MOST, WORDS, PLANTS, LOT = 60, 12, 3, 40        # most statements tried for a question; of them by shared words; planted; statements in one call
AUTHOR = "CIRISStudy harness"
STOCK = {"role": "background", "why": "It is about the same object as the question."}       # the reason given for a planted tie
NOT_ASKED = "not asked: a person left the other maker's read out of this run, on %s"

SORT = """You sort findings under the questions of a research plan. You are given one question, in the plan's own words, and a list of statements found earlier. Each statement was written from a finished report and checked against it. For each statement decide whether it bears on the question, and how:

premise: an answer to the question would stand on it
test: it is a test of the very thing the question has to deliver, or the result of one
limit: it bounds or conditions what an answer may claim
lesson: it is advice on how to do the work of this question, with a case behind it
background: it is about the same object and would be read first, but nothing would rest on it

Most statements bear on no given question: leave those out. A shared word is not enough. For each one you keep, say in one plain sentence why it bears: what in the statement meets what in the question. Do not judge whether a statement is true, and do not say a question is answered."""

DOUBT = """Another reader tied statements to a question of a research plan. Each tie has a role and a reason. The roles are: premise (an answer would stand on it), test (a test of the very thing the question has to deliver, or its result), limit (it bounds what an answer may claim), lesson (advice on doing this question's work, with a case), background (the same object, read first, nothing rests on it).

Say which ties do not hold: the statement is about something else, the reason is only a shared word, or the role is wrong. Return only those, each with one plain sentence saying why. If every tie holds, return an empty list. Do not judge whether a statement is true."""

TIES = {"type": "object", "additionalProperties": False, "required": ["ties"], "properties": {"ties": {"type": "array", "items": {
    "type": "object", "additionalProperties": False, "required": ["label", "role", "why"],
    "properties": {"label": {"type": "string"}, "role": {"type": "string", "enum": ROLES}, "why": {"type": "string"}}}}}}
WRONG = {"type": "object", "additionalProperties": False, "required": ["wrong"], "properties": {"wrong": {"type": "array", "items": {
    "type": "object", "additionalProperties": False, "required": ["label", "why"], "properties": {"label": {"type": "string"}, "why": {"type": "string"}}}}}}


def statements(store):
    return {i: r for i, r in Store(store).records.items() if r.get("type") == "statement"}


def owner(i, experiments):
    """The experiment a statement was written from: the longest of their names that its own name starts with."""
    return max((e for e in experiments if i.startswith(e + ".")), key=len, default=None)


def form(shape):
    """The shape of an answer, as words to end a prompt with. Anthropic holds Claude to a shape. A reader reached another way is only
    asked for JSON, so it has to be told the form, or it makes one up and its answer is lost."""
    def show(s):
        if s.get("type") == "object":
            return "{" + ", ".join('"%s": %s' % (k, show(v)) for k, v in s.get("properties", {}).items()) + "}"
        if s.get("type") == "array":
            return "[" + show(s.get("items", {})) + ", ...]"
        return '"%s"' % " or ".join(map(str, s["enum"])) if "enum" in s else '"..."'
    return "\n\nReturn one JSON object in exactly this form, and nothing else: %s\nA list with nothing in it is written []." % show(shape)


def fits(o, s):
    """Whether an answer is in the form asked for: its objects hold what they must, and its lists are lists."""
    if s.get("type") == "object":
        return isinstance(o, dict) and all(k in o and fits(o[k], s.get("properties", {}).get(k, {})) for k in s.get("required", []))
    if s.get("type") == "array":
        return isinstance(o, list) and all(fits(x, s.get("items", {})) for x in o)
    return True


def left_out(p):
    """Whether a person left the other maker's reader out of a run. Its plan says so, with the day."""
    return str(p.get("others", "")).startswith("not asked")


def leave_out(p, a):
    """Write a person's decision to leave the other maker out into the plan. Once written it holds for the rest of the run."""
    if getattr(a, "no_other_maker", False) and not left_out(p):
        p["others"] = NOT_ASKED % time.strftime("%Y-%m-%d")
    return p


def later(p, check, outside):
    """The readers after the first, in order: a fresh check, then another maker. The check alone, where a person left the other out."""
    return (("check", check),) if left_out(p) else (("check", check), ("outside", outside))


def plan_of(d):
    f = d / "plan.json"
    return json.loads(f.read_text(encoding="utf-8")) if f.exists() else {}


def told(p, step, who):
    """One line of status for a later reader that was left out, or None for one that was asked."""
    return "  %s: %s. What is kept was let stand by two readers of one maker" % (who, p["others"]) if step == "outside" and left_out(p) else None


def asker(d, log):
    """A way to ask that reads back an answer already paid for, so a run that stopped carries on where it was. A reader that nothing
    holds to the shape is told the form in words. An answer in another form counts as no answer, and is not kept to be read back."""
    (d / "answers").mkdir(parents=True, exist_ok=True)

    def ask(row, step, model, system, user, shape):
        said = system if model[0].startswith("claude-") else system + form(shape)
        f = d / "answers" / (hashlib.sha256(json.dumps([model[0], model[4], said, user, shape]).encode()).hexdigest()[:20] + ".json")
        if f.exists():
            return json.loads(f.read_text(encoding="utf-8"))["object"]
        o = flow.ask(log, row, step, model, said, user, shape)
        if o is None or not fits(o, shape):
            return None
        f.write_text(json.dumps({"object": o}, ensure_ascii=False), encoding="utf-8")
        return o
    return ask


def each(items, work):
    """Work on several at once and keep their order. Returns what each gave, and the stop that ended it early, if one did."""
    with ThreadPoolExecutor(flow.AT_ONCE) as pool:
        out, stop = [], None
        for f in [pool.submit(work, x) for x in items]:
            try:
                out.append(f.result())
            except flow.Stop as e:
                out.append(None)
                stop = stop or e
    return out, stop


def words(r):
    return " ".join([r["says"], r["about"].get("name", "") if isinstance(r.get("about"), dict) else "", r["when"] if isinstance(r.get("when"), str) else ""])


def tries(folder, group=None, foreign=None, seed=0):
    """{question: [(statement id, why, rank)]}, the questions, and the planted statements by id. Code only."""
    kept = json.loads((folder / "questions.json").read_text(encoding="utf-8"))
    qs, groups = kept["questions"], kept.get("groups", {})
    mine = upto(qs, groups, group) if group else {i: "" for i in qs}
    recs = statements(folder / "store")
    of, report = reports_of(folder)                           # a path leads to an experiment, and so to every report of it
    by = collections.defaultdict(list)                        # the statements written from each report
    for i in recs:
        by[owner(i, set(report.values()))].append(i)
    rows = list(csv.DictReader((folder / "path.tsv").open(encoding="utf-8"), delimiter="\t"))
    rk = Ranker({i: words(r) for i, r in recs.items()}) if recs else None
    far = statements(foreign) if foreign else {}
    out, planted = collections.OrderedDict(), {}
    for q in mine:
        got = collections.OrderedDict()
        for how in ("names", "linked", "named+1", "ranked"):
            for x in rows:
                if x["question"] == q and x["how"] == how:
                    for e in sorted(set(of.get(x["experiment"], [])) | ({report[x["document"]]} if x["document"] in report else set())):
                        for i in sorted(by.get(e, [])):
                            got.setdefault(i, (how, x["rank"]))
        got = collections.OrderedDict(list(got.items())[:MOST - WORDS])
        for n, (i, s) in enumerate(rk.first(qs[q]["words"], WORDS * 3) if rk else [], 1):
            if len(got) >= MOST or sum(v[0] == "words" for v in got.values()) >= WORDS:
                break
            got.setdefault(i, ("words", str(n)))
        rnd = random.Random("%s %s" % (seed, q))
        for i in rnd.sample(sorted(far), min(PLANTS, len(far))) if got else []:
            got["planted." + i] = ("planted", "")
            planted["planted." + i] = far[i]
        order = list(got.items())
        rnd.shuffle(order)                                    # a planted statement is not always last
        out[q] = [(i, how, rank) for i, (how, rank) in order]
    return out, {q: qs[q] for q in mine}, planted, recs, kept


def lots(q, tried, recs, planted, task):
    """[(the words shown, {label: statement id})] for one question."""
    out = []
    for k in range(0, len(tried), LOT):
        part, lab = tried[k:k + LOT], {}
        lines = []
        for n, (i, how, rank) in enumerate(part, 1):
            r = planted.get(i) or recs[i]
            lab["s%d" % (k + n)] = i
            lines.append("s%d. %s\n    About: %s. When: %s" % (k + n, r["says"], r["about"].get("name", "") if isinstance(r.get("about"), dict) else "", r["when"] if isinstance(r.get("when"), str) else "not said"))
        out.append(("<question>\n%s\n</question>\n\n<statements>\n%s\n</statements>" % (task, "\n".join(lines)), lab))
    return out


def task_of(kept, q):
    v = kept["questions"][q]
    need = "It needs first: %s." % ", ".join("%s (%s)" % (n, kept["questions"][n]["words"].rstrip(".")) for n in v["needs"] if n in kept["questions"]) if v["needs"] else "It needs nothing first."
    return "%s: %s\n%s" % (q, v["words"], need)


def shown(labels, ties, recs, planted):
    return "\n".join("%s. %s\n    Tied as %s, because: %s" % (l, (planted.get(labels[l]) or recs[labels[l]])["says"], t["role"], t["why"]) for l, t in ties.items())


def record(folder, kept, x):
    """The use as the format writes it. A folder may have a hyphen in its name, and an id may not."""
    return {"spec": "ciris/study/0", "type": "use", "id": "%s.use.%s.%s" % (flow.slug(folder.name), x["question"].lower(), x["statement"]), "author": AUTHOR,
            "statement": {"record": x["statement"]},
            "task": "%s %s %s: %s" % (kept["repo"].split("/")[-1], kept.get("file") or "its plan", x["question"], kept["questions"][x["question"]]["words"]),
            "method": {"missing": "no signed method exists yet"}, "role": x["role"], "why": x["why"]}


def price(folder, group, foreign, seed):
    T, qs, planted, recs, kept = tries(folder, group, foreign, seed)
    tok = lambda x: len(x) / 3.6 * 1.25
    pay = lambda m, a, b: (a * m[1] + b * m[2]) / 1e6
    low = high = n = calls = 0
    for q, tried in T.items():
        for text, lab in lots(q, tried, recs, planted, task_of(kept, q)):
            a, k = tok(SORT + text), len(lab)
            n, calls = n + k, calls + 1
            first = pay(JUDGE, a, 60 * k * 0.3)
            again = pay(CHECK, a * 0.5, 200) + pay(OUTSIDE, a * 0.5 / 1.25, 200)
            low, high = low + first + 0.5 * again, high + pay(JUDGE, a, 60 * k) + 2 * again
    print("%d questions, %d statements tried in %d calls, %d of them planted" % (len(T), n, calls, sum(i in planted for t in T.values() for i, _, _ in t)))
    print("about $%.2f, and no more than $%.2f" % (low, high))
    return low, high


def run(a, d, folder):
    d.mkdir(parents=True, exist_ok=True)
    plan = d / "plan.json"
    p = json.loads(plan.read_text(encoding="utf-8")) if plan.exists() else {"folder": str(folder.resolve()), "group": a.group, "foreign": str(Path(a.foreign).resolve()) if a.foreign else None, "seed": a.seed,
                                                                             "cap": a.cap, "models": {"judge": JUDGE, "check": CHECK, "outside": OUTSIDE}, "uses": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}
    now = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    if now != p["uses"] and now not in p.get("again", []):
        p.setdefault("again", []).append(now)             # the code has changed since this run began: the plan says so
    leave_out(p, a)
    plan.write_text(json.dumps(p, indent=1) + "\n", encoding="utf-8")
    folder = Path(p["folder"])
    T, qs, planted, recs, kept = tries(folder, p["group"], p["foreign"], p["seed"])
    log = flow.Log(d, a.cap)
    ask = asker(d, log)

    def one(q):
        task, rows, silent = task_of(kept, q), [], 0
        for text, lab in lots(q, T[q], recs, planted, task):
            o = ask(q, "sort", JUDGE, SORT, text, TIES)
            silent += o is None
            ties = collections.OrderedDict((t["label"], t) for t in (o or {}).get("ties", []) if t.get("label") in lab and t.get("role") in ROLES)
            fake = {l for l, i in lab.items() if i in planted}
            why, ran, caught = {}, [], collections.defaultdict(list)
            for step, model in later(p, CHECK, OUTSIDE):
                left = collections.OrderedDict((l, t) for l, t in ties.items() if l not in why and l not in fake)
                if not left:
                    break
                put = collections.OrderedDict((l, left.get(l) or ties.get(l) or STOCK) for l in lab if l in left or l in fake)
                o2 = ask(q, step, model, DOUBT, "<question>\n%s\n</question>\n\n<ties>\n%s\n</ties>" % (task, shown(lab, put, recs, planted)), WRONG)
                if o2 is None:                      # a reader that gave no answer has let nothing stand
                    why.update({l: (step, "no answer") for l in left})
                    continue
                ran.append(step)
                for w in o2.get("wrong", []):
                    if w.get("label") in left:
                        why[w["label"]] = (step, w.get("why", ""))
                    elif w.get("label") in fake:
                        caught[w["label"]].append(step)
            how = {i: (h, r) for i, h, r in T[q]}
            for l, i in lab.items():
                t = ties.get(l)
                rows.append({"question": q, "statement": i, "tried": how[i][0], "rank": how[i][1], "tied": bool(t), "role": t["role"] if t else "", "why": t["why"] if t else "",
                             "refused_by": why[l][0] if l in why else "", "refusal": why[l][1] if l in why else "", "planted": i in planted,
                             **({"shown_to": ran, "caught_by": caught[l]} if i in planted else {})})
        return rows, silent
    got, stop = each(list(T), one)
    out, silent = [x for g in got if g for x in g[0]], sum(g[1] for g in got if g)
    (d / "ties.json").write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    if stop:
        print("stopped: %s. Nothing is written to the store. Run it again and it carries on from here" % stop)
        return 1
    if silent:
        print("%d calls to the first reader gave no answer: run it again and they are made again" % silent)
    (d / "kept").mkdir(exist_ok=True)
    for f in (d / "kept").glob("*.json"):          # what an earlier run of this name kept is made again, not left beside the new
        f.unlink()
    for x in out:
        if x["tied"] and not x["refused_by"] and not x["planted"]:
            rec = record(folder, kept, x)
            (d / "kept" / (rec["id"] + ".json")).write_text(json.dumps(rec, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    with (d / "doubt.tsv").open("w", encoding="utf-8", newline="") as h:
        w = csv.writer(h, delimiter="\t", lineterminator="\n")
        w.writerow(["question", "statement", "role", "why", "refused_by", "refusal"])
        w.writerows([x["question"], x["statement"], x["role"], x["why"], x["refused_by"], x["refusal"]] for x in out if x["tied"] and x["refused_by"] and not x["planted"])
    Store(folder / "store").add(d / "kept")
    return status(d)


def status(d):
    out, p = json.loads((d / "ties.json").read_text(encoding="utf-8")), plan_of(d)
    log = [json.loads(x) for x in (d / "attempts.jsonl").read_text(encoding="utf-8").splitlines()] if (d / "attempts.jsonl").exists() else []
    real, fake = [x for x in out if not x["planted"]], [x for x in out if x["planted"]]
    kept = [x for x in real if x["tied"] and not x["refused_by"]]
    print("%d questions, %d statements tried: %s" % (len({x["question"] for x in out}), len(real), ", ".join("%s %d" % z for z in sorted(collections.Counter(x["tried"] for x in real).items()))))
    print("ties kept: %d, for %d questions: %s" % (len(kept), len({x["question"] for x in kept}), ", ".join("%s %d" % z for z in sorted(collections.Counter(x["role"] for x in kept).items())) or "none"))
    print("  by how the statement came to be tried: %s" % (", ".join("%s %d of %d" % (k, sum(x["tried"] == k for x in kept), sum(x["tried"] == k for x in real)) for k in sorted({x["tried"] for x in real})) or "none"))
    print("ties refused, for a person to look at: %d (by the check %d, by the other maker %d)" % (
        sum(bool(x["tied"] and x["refused_by"]) for x in real), sum(x["refused_by"] == "check" for x in real), sum(x["refused_by"] == "outside" for x in real)))
    print("planted: %d. Tied by the first reader: %d" % (len(fake), sum(x["tied"] for x in fake)))
    for step, who in (("check", "the check"), ("outside", "the other maker")):
        if told(p, step, who):
            print(told(p, step, who))
            continue
        n = [x for x in fake if step in x.get("shown_to", [])]
        print("  shown to %s as ties: %d, refused: %d" % (who, len(n), sum(step in x["caught_by"] for x in n)))
    starts, ends = {x["call"] for x in log if x.get("event") == "start"}, {x["call"] for x in log if x.get("event") == "end"}
    print("spent $%.3f; calls that never came back: %d" % (sum(x.get("cost", 0) for x in log), len(starts - ends)))
    return 0


def listing(folder, group, foreign, seed):
    T, qs, planted, recs, kept = tries(folder, group, foreign, seed)
    with (folder / "tries.tsv").open("w", encoding="utf-8", newline="") as h:
        w = csv.writer(h, delimiter="\t", lineterminator="\n")
        w.writerow(["question", "statement", "tried", "rank"])
        w.writerows([q, i, how, rank] for q, t in T.items() for i, how, rank in t if i not in planted)
    c = collections.Counter(how for t in T.values() for _, how, _ in t)
    print("%d questions, %d with something to try; statements tried: %s" % (len(T), sum(bool(t) for t in T.values()), ", ".join("%s %d" % z for z in sorted(c.items())) or "none"))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="what", required=True)
    for w in ("list", "price", "run"):
        q = sub.add_parser(w)
        if w == "run":
            q.add_argument("name")
            q.add_argument("--cap", type=float, required=True)
            q.add_argument("--no-other-maker", action="store_true", help="ask no reader from another maker. A person's decision, kept in the plan")
        q.add_argument("folder")
        q.add_argument("group", nargs="?")
        q.add_argument("--foreign", help="another field's store, for statements that bear on nothing here")
        q.add_argument("--seed", type=int, default=0)
    sub.add_parser("status").add_argument("name")
    a = ap.parse_args(argv)
    runs = Path(__file__).resolve().parent / "runs"
    if a.what == "status":
        return status(runs / a.name)
    folder = Path(a.folder)
    if a.what == "list":
        return listing(folder, a.group, a.foreign, a.seed)
    if a.what == "price":
        price(folder, a.group, a.foreign, a.seed)
        return 0
    return run(a, runs / a.name, folder)


if __name__ == "__main__":
    sys.exit(main())
