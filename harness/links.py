#!/usr/bin/env python3
"""Tie statements from different experiments to each other: one `link` record for each tie that three readers let stand.

    links.py list FOLDER                           code only: the pairs that would be shown, in pairs.tsv
    links.py price FOLDER                          what a run would cost. No call is made
    links.py run NAME FOLDER --cap DOLLARS         judge, check, and let another maker read what was kept
                              [--no-other-maker]   a person's decision: the third reader is not asked
    links.py status NAME

    list, price and run also take:
                              [--only EXPERIMENT...]   only the pairs with a statement of one of these experiments
                              [--after RUN...]         leave out the pairs a reader of these earlier runs was shown

FOLDER is a source's folder under fields/, with what gather.py listed and a store of statements.

Code chooses the pairs. For each statement, the few statements of other experiments that share the most words with it. Two
statements of one experiment are never paired: their report already ties them. A pair is shown once, whichever of the two
it was found from.

Sonnet reads the pairs in lots and names the ones that are tied, with the relation, which way it runs, and a reason:

    supports      what one found makes the other more likely to be right
    contradicts   both cannot be right as they stand
    qualifies     one says when, or how far, the other holds
    corrects      one says the other was wrong, and puts it right
    repeats       one is the same thing measured or shown again
    tests         one is a test of what the other claims

A fresh Sonnet says which ties do not hold, and a model from another maker does the same with what is left. A tie all three
let stand becomes a `link`. One that a reader refused is listed in doubt.tsv for a person.

Pairs are planted: a statement here, with one from another field's store that has nothing to do with it. A first reader that
ties such a pair has made a mistake. Each later reader is shown every planted pair as a tie, with a stock reason. A planted
pair is never written. It is plainly about two things, so the count is a floor: it says the readers were awake.

A store grows after its links were written: a part that waited is kept, or an experiment is read later. Run again under a new
name, this tool would show every pair of the store again, the ones already read with the rest. --only and --after are for that.
--only keeps the pairs with a statement of an experiment named. --after leaves out each pair that a first reader of an earlier
run was shown and answered for: it is read from that run's ties.json, so that run has to have ended. Both are kept in the plan,
and the pairs are still chosen from the whole store. Give the run a new name: under an old name the old run's links are made again.
What that costs. New statements change which words are rare, so a few pairs of two old statements can be chosen now that were
not chosen before. --after alone shows those too. With --only they are shown only where one of the two is of an experiment named.

What is weak. Shared words choose the pairs, so two statements that say the same thing in different words are never shown.
A link says two statements are tied in this way. It never says either is true. "Rests on" is never a link: it is a ground.

With --no-other-maker the reader from another maker is not asked. That is a person's decision about a run. The plan keeps it with
the day it was given, and it holds for the rest of the run. A tie is then kept when the first reader and the check let it stand:
two readers of one maker. A reader that is not asked is not a reader that gave no answer, and refuses nothing. status says so.
"""
import argparse, collections, csv, hashlib, json, random, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import flow
from path import Ranker
from store import Store
from uses import AUTHOR, asker, each, later, leave_out, owner, plan_of, statements, told, words

JUDGE, CHECK, OUTSIDE = flow.WRITER, flow.CHECKER, flow.ASTRA
NEAR, LOT, PLANTS = 3, 25, 2            # statements of other experiments paired with each one; pairs in one call; planted in each lot
RELATIONS = ["supports", "contradicts", "qualifies", "corrects", "repeats", "tests"]
STOCK = {"relation": "supports", "way": "a_to_b", "because": "Both report on the same object."}

SORT = """You are given pairs of statements, A and B, found in different experiments of one body of research. Each statement was written from a finished report and checked against it. For each pair decide whether the two are tied, and how:

supports: what one found makes the other more likely to be right
contradicts: both cannot be right as they stand
qualifies: one says when, or how far, the other holds
corrects: one says the other was wrong, and puts it right
repeats: one is the same thing measured or shown again
tests: one is a test of what the other claims

Most pairs are not tied: leave those out. Two statements about the same object are not tied by that alone, and a shared word is not enough. For each pair you keep give the relation, which way it runs ("a_to_b": A supports, contradicts, qualifies, corrects, repeats or tests B; "b_to_a": the other way), and one plain sentence saying why: what in one meets what in the other. Do not judge whether a statement is true."""

DOUBT = """Another reader tied pairs of statements, A and B, from different experiments of one body of research. Each tie has a relation, a direction and a reason. The relations are: supports (what one found makes the other more likely to be right), contradicts (both cannot be right as they stand), qualifies (one says when, or how far, the other holds), corrects (one says the other was wrong and puts it right), repeats (the same thing measured or shown again), tests (one is a test of what the other claims).

Say which ties do not hold: the two are about different things, the reason is only a shared word or a shared object, or the relation or its direction is wrong. Return only those, each with one plain sentence saying why. If every tie holds, return an empty list. Do not judge whether a statement is true."""

S = {"type": "string"}
TIES = {"type": "object", "additionalProperties": False, "required": ["ties"], "properties": {"ties": {"type": "array", "items": {
    "type": "object", "additionalProperties": False, "required": ["label", "relation", "way", "because"],
    "properties": {"label": S, "relation": {"type": "string", "enum": RELATIONS}, "way": {"type": "string", "enum": ["a_to_b", "b_to_a"]}, "because": S}}}}}
WRONG = {"type": "object", "additionalProperties": False, "required": ["wrong"], "properties": {"wrong": {"type": "array", "items": {
    "type": "object", "additionalProperties": False, "required": ["label", "why"], "properties": {"label": S, "why": S}}}}}


def asked(d):
    """The pairs a run showed to a first reader that answered, each as its two ids in order. Read from the run's ties.json."""
    if not (d / "ties.json").exists():
        raise SystemExit("--after takes a run of links.py that has ended. %s has no ties.json" % d.name)
    return {tuple(sorted((x["a"], x["b"]))) for x in json.loads((d / "ties.json").read_text(encoding="utf-8")) if not x["planted"] and not x["silent"]}


def pairs(folder, foreign=None, seed=0, near=NEAR, only=None, after=()):
    """[(a, b, rank, score)] with a before b, the planted statements by id, and the lots they are shown in. Code only.
    `only` names experiments: a pair is kept if one of its two statements is theirs. `after` is the folders of earlier runs:
    a pair one of them showed to a reader is left out. The pairs are chosen from the whole store either way."""
    recs = statements(folder / "store")
    ex = {e["id"] for e in json.loads((folder / "experiments.json").read_text(encoding="utf-8"))["experiments"]}
    if set(only or ()) - ex:
        raise SystemExit("--only takes experiments of %s. Not one of them: %s" % (folder, ", ".join(sorted(set(only) - ex))))
    of = {i: owner(i, ex) for i in recs}
    rk = Ranker({i: words(r) for i, r in recs.items()}) if recs else None
    seen = {}
    for i in sorted(recs):
        n = 0
        for j, s in rk.first(words(recs[i]), near * 6 + 1):
            if of[j] != of[i] and n < near:
                n += 1
                seen.setdefault(tuple(sorted((i, j))), (n, round(s, 4)))
    done = set().union(*(asked(Path(d)) for d in after or ()))
    real = [(a, b, n, s) for (a, b), (n, s) in sorted(seen.items()) if (not only or of[a] in only or of[b] in only) and (a, b) not in done]
    far = statements(foreign) if foreign else {}
    planted, lots = {"planted." + k: v for k, v in far.items()}, []
    for k in range(0, len(real), LOT):
        rnd = random.Random("%s %d" % (seed, k))
        lot = real[k:k + LOT] + [(rnd.choice(sorted(recs)), "planted." + x, 0, 0.0) for x in rnd.sample(sorted(far), min(PLANTS, len(far)))]
        rnd.shuffle(lot)
        lots.append({"p%d" % (k + n): x for n, x in enumerate(lot, 1)})
    return real, planted, lots, recs


def one(i, recs, planted):
    r = planted.get(i) or recs[i]
    return "%s\n       When: %s" % (r["says"], r.get("when", ""))


def shown(lot, ties, recs, planted):
    return "\n".join("%s.\n    A: %s\n    B: %s\n    Tied: %s. Because: %s" % (
        l, one(lot[l][0], recs, planted), one(lot[l][1], recs, planted), "A %s B" % t["relation"] if t["way"] == "a_to_b" else "B %s A" % t["relation"], t["because"]) for l, t in ties.items())


def record(x):
    """The link as the format writes it, the way the reader said it runs."""
    frm, to = (x["a"], x["b"]) if x["way"] == "a_to_b" else (x["b"], x["a"])
    i = ("%s.%s.%s" % (frm, x["relation"], hashlib.sha256(to.encode()).hexdigest()[:10]))[-128:].lstrip("._")
    return {"spec": "ciris/study/0", "type": "link", "id": i, "author": AUTHOR, "from": {"record": frm}, "relation": x["relation"], "to": {"record": to}, "because": x["because"]}


def decided(d):
    """What was decided about this run's links after it ended, by link id. retie.py says what the file holds."""
    f = d / "decided.json"
    return json.loads(f.read_text(encoding="utf-8"))["links"] if f.exists() else {}


def narrowed(folder, foreign, seed, only, after):
    """One line for a person where a run does not show every pair: how many pairs the whole store gives, and what was left out."""
    if not only and not after:
        return None
    return "of %d pairs across experiments.%s%s" % (len(pairs(folder, foreign, seed)[0]), " Only pairs with a statement of: %s." % ", ".join(sorted(only)) if only else "",
                                                     " Left out, as an earlier run showed them to a reader: %s." % ", ".join(Path(d).name for d in after) if after else "")


def price(folder, foreign, seed, only=None, after=()):
    real, planted, lots, recs = pairs(folder, foreign, seed, only=only, after=after)
    tok = lambda x: len(x) / 3.6 * 1.25
    pay = lambda m, a, b: (a * m[1] + b * m[2]) / 1e6
    low = high = 0
    for lot in lots:
        a = tok(SORT + "\n".join(one(x[0], recs, planted) + one(x[1], recs, planted) for x in lot.values()))
        again = pay(CHECK, a * 0.4, 300) + pay(OUTSIDE, a * 0.4 / 1.25, 300)
        low, high = low + pay(JUDGE, a, 80 * len(lot) * 0.3) + again, high + pay(JUDGE, a, 80 * len(lot)) + 3 * again
    print("%d statements, %d pairs in %d calls, and %d planted pairs" % (len(recs), len(real), len(lots), sum(x[1] in planted for l in lots for x in l.values())))
    if narrowed(folder, foreign, seed, only, after):
        print(narrowed(folder, foreign, seed, only, after))
    print("about $%.2f, and no more than $%.2f" % (low, high))


def run(a, d, folder):
    d.mkdir(parents=True, exist_ok=True)
    plan = d / "plan.json"
    p = json.loads(plan.read_text(encoding="utf-8")) if plan.exists() else {"folder": str(folder.resolve()), "only": getattr(a, "only", None), "after": getattr(a, "after", None),
                                                                             "foreign": str(Path(a.foreign).resolve()) if a.foreign else None, "seed": a.seed,
                                                                             "models": {"judge": JUDGE, "check": CHECK, "outside": OUTSIDE}, "links": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}
    if d.name in (p.get("after") or ()):
        raise SystemExit("a run can't come after itself: give this one a new name")
    now = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    if now != p["links"] and now not in p.get("again", []):
        p.setdefault("again", []).append(now)             # the code has changed since this run began: the plan says so
    leave_out(p, a)
    plan.write_text(json.dumps(p, indent=1) + "\n", encoding="utf-8")
    folder = Path(p["folder"])
    real, planted, lots, recs = pairs(folder, p["foreign"], p["seed"], only=p.get("only"), after=[d.parent / n for n in p.get("after") or ()])       # a plan from before these two has neither
    ask = asker(d, flow.Log(d, a.cap))

    def work(n):
        lot, row = lots[n], "lot %d" % (n + 1)
        text = "<pairs>\n%s\n</pairs>" % "\n".join("%s.\n    A: %s\n    B: %s" % (l, one(x[0], recs, planted), one(x[1], recs, planted)) for l, x in lot.items())
        o = ask(row, "sort", JUDGE, SORT, text, TIES)
        ties = collections.OrderedDict((t["label"], t) for t in (o or {}).get("ties", []) if t.get("label") in lot and t.get("relation") in RELATIONS and t.get("way") in ("a_to_b", "b_to_a"))
        fake = {l for l, x in lot.items() if x[1] in planted}
        why, ran, caught = {}, [], collections.defaultdict(list)
        for step, model in later(p, CHECK, OUTSIDE):
            left = collections.OrderedDict((l, t) for l, t in ties.items() if l not in why and l not in fake)
            if not left:
                break
            put = collections.OrderedDict((l, left.get(l) or ties.get(l) or STOCK) for l in lot if l in left or l in fake)
            o2 = ask(row, step, model, DOUBT, "<ties>\n%s\n</ties>" % shown(lot, put, recs, planted), WRONG)
            if o2 is None:                              # a reader that gave no answer has let nothing stand
                why.update({l: (step, "no answer") for l in left})
                continue
            ran.append(step)
            for w in o2.get("wrong", []):
                if w.get("label") in left:
                    why[w["label"]] = (step, w.get("why", ""))
                elif w.get("label") in fake:
                    caught[w["label"]].append(step)
        out = []
        for l, (x, y, rank, score) in lot.items():
            t = ties.get(l)
            out.append({"a": x, "b": y, "rank": rank, "score": score, "tied": bool(t), "relation": t["relation"] if t else "", "way": t["way"] if t else "", "because": t["because"] if t else "",
                        "refused_by": why[l][0] if l in why else "", "refusal": why[l][1] if l in why else "", "planted": l in fake, "silent": o is None,
                        **({"shown_to": ran, "caught_by": caught[l]} if l in fake else {})})
        return out
    got, stop = each(range(len(lots)), work)
    out = [x for g in got if g for x in g]
    (d / "ties.json").write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    if stop:
        print("stopped: %s. Nothing is written to the store. Run it again and it carries on from here" % stop)
        return 1
    (d / "kept").mkdir(exist_ok=True)
    for f in (d / "kept").glob("*.json"):          # what an earlier run of this name kept is made again, not left beside the new
        f.unlink()
    for x in out:
        if x["tied"] and not x["refused_by"] and not x["planted"]:
            rec = record(x)
            (d / "kept" / (rec["id"] + ".json")).write_text(json.dumps(rec, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    with (d / "doubt.tsv").open("w", encoding="utf-8", newline="") as h:
        w = csv.writer(h, delimiter="\t", lineterminator="\n")
        w.writerow(["a", "b", "relation", "way", "because", "refused_by", "refusal"])
        w.writerows([x["a"], x["b"], x["relation"], x["way"], x["because"], x["refused_by"], x["refusal"]] for x in out if x["tied"] and x["refused_by"] and not x["planted"])
    Store(folder / "store").add(d / "kept")
    return status(d)


def status(d):
    out, p = json.loads((d / "ties.json").read_text(encoding="utf-8")), plan_of(d)
    log = [json.loads(x) for x in (d / "attempts.jsonl").read_text(encoding="utf-8").splitlines()] if (d / "attempts.jsonl").exists() else []
    real, fake = [x for x in out if not x["planted"]], [x for x in out if x["planted"]]
    kept = [x for x in real if x["tied"] and not x["refused_by"]]
    print("%d pairs shown, %d of them with no answer from the first reader" % (len(real), sum(x["silent"] for x in real)))
    if p.get("only") or p.get("after"):
        print("not every pair of the store:%s%s" % (" only pairs with a statement of %s." % ", ".join(sorted(p["only"])) if p.get("only") else "",
                                                    " Left out, as an earlier run showed them to a reader: %s." % ", ".join(p["after"]) if p.get("after") else ""))
    print("links kept: %d: %s" % (len(kept), ", ".join("%s %d" % z for z in sorted(collections.Counter(x["relation"] for x in kept).items())) or "none"))
    done = collections.Counter(v.get("do") for v in decided(d).values())
    if done:
        print("decided after the run, in decided.json: %s. The links kept are counted as the readers left them: retie.py says what a decision does" % (
            ", ".join("%s %d" % (k, done[k]) for k in ("stand", "mend", "withdraw", "wait", "add") if done[k])))
    print("ties refused, for a person to look at: %d (by the check %d, by the other maker %d)" % (
        sum(bool(x["tied"] and x["refused_by"]) for x in real), sum(x["refused_by"] == "check" for x in real), sum(x["refused_by"] == "outside" for x in real)))
    print("planted pairs: %d. Tied by the first reader: %d" % (len(fake), sum(x["tied"] for x in fake)))
    for step, who in (("check", "the check"), ("outside", "the other maker")):
        if told(p, step, who):
            print(told(p, step, who))
            continue
        n = [x for x in fake if step in x.get("shown_to", [])]
        print("  shown to %s as ties: %d, refused: %d" % (who, len(n), sum(step in x["caught_by"] for x in n)))
    starts, ends = {x["call"] for x in log if x.get("event") == "start"}, {x["call"] for x in log if x.get("event") == "end"}
    print("spent $%.3f; calls that never came back: %d" % (sum(x.get("cost", 0) for x in log), len(starts - ends)))
    return 0


def listing(folder, foreign, seed, only=None, after=()):
    real, planted, lots, recs = pairs(folder, foreign, seed, only=only, after=after)
    with (folder / "pairs.tsv").open("w", encoding="utf-8", newline="") as h:
        w = csv.writer(h, delimiter="\t", lineterminator="\n")
        w.writerow(["a", "b", "rank", "score"])
        w.writerows(real)
    print("%d statements, %d pairs across experiments, %d calls" % (len(recs), len(real), len(lots)))
    if narrowed(folder, foreign, seed, only, after):
        print(narrowed(folder, foreign, seed, only, after))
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
        q.add_argument("--foreign", help="another field's store, for statements that have nothing to do with these")
        q.add_argument("--seed", type=int, default=0)
        q.add_argument("--only", nargs="+", metavar="EXPERIMENT", help="only the pairs with a statement of one of these experiments")
        q.add_argument("--after", nargs="+", metavar="RUN", help="leave out the pairs a reader of these earlier runs was shown")
    sub.add_parser("status").add_argument("name")
    a = ap.parse_args(argv)
    runs = Path(__file__).resolve().parent / "runs"
    if a.what == "status":
        return status(runs / a.name)
    after = [runs / n for n in getattr(a, "after", None) or ()]
    if a.what == "list":
        return listing(Path(a.folder), a.foreign, a.seed, a.only, after)
    if a.what == "price":
        price(Path(a.folder), a.foreign, a.seed, a.only, after)
        return 0
    return run(a, runs / a.name, Path(a.folder))


if __name__ == "__main__":
    sys.exit(main())
