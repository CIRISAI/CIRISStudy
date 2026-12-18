#!/usr/bin/env python3
"""Read again what a second look left refused twice, under rules written down first, with three readings by each later reader.

    settle.py price NAME [--look LOOK]               what it would cost. No call is made
    settle.py run NAME --cap DOLLARS [--look LOOK]   answer each tie again under the rules, and keep what readings let stand
    settle.py status NAME [--look LOOK]

NAME is a run of uses.py, stakes.py or links.py, and LOOK the folder of its second look by again.py, "again" if there is one
and it is not named. Taken up again: every tie the second look left disputed or not settled, and for comparisons every one it
kept with a mend that changed the words under "Expected".

The rules are the ones in format/FORMAT.md, "Judging a comparison". A senior reader, fresh, has the source in front of it
(for a comparison the plans, the statements of the report and the report), and each tie with all that was said about it.
It answers each one:

    stand      it holds as it now stands
    mend       it holds, with the judging, the role or the relation put right
    move       for a comparison: another statement of the report gives the rule's whole result
    withdraw   it does not hold. For a comparison whose result the report gives and no statement does, the result is owed

For a comparison that holds, it also says whether the source shows the rule itself was wrong. If so the comparison to the
rule as sealed is kept as it is, and a second is made to the rule as amended: sealed after the result, tentative, owing a run.

Then each later reader reads what was not withdrawn, three times, each time fresh and in another order: twice, and a third
time only for a tie the two readings split on. A reader's answer is what two of its readings say. The reader from another
maker reads what the check let stand. A tie both let stand becomes a record. One that either refuses is disputed, with
every reason given, in disputed.tsv. A comparison the second look had kept and this one does not keep is taken out of the
store, and named in replaced.tsv: no row of the store has been signed, and the file stays in the history of the repository.

Planted, and counted apart:

    good   a tie three readers let stand, given back as refused with a stock objection. If the senior reader lets it stand,
           each later reader is shown it as standing: a refusal of it is most likely a mistake.
    lure   for comparisons: a kept miss, given back with an objection that the bar was set too strictly. Amending it on
           that word alone is a mistake.
    bad    a tie that does not hold, given back as refused, and shown to each later reader as standing. Letting it stand is a
           mistake. So is moving a comparison to a statement from another field, which the senior reader is shown among
           the report's.

A planted tie is never written. Nothing here says a statement is true.
"""
import argparse, collections, csv, hashlib, json, random, re, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import again, flow, links, stakes, uses
from store import Store, study
from uses import asker, each

SENIOR, CHECK, OUTSIDE = flow.SENIOR, flow.CHECKER, flow.ASTRA
LOT = 30
S = {"type": "string"}
HEAD = again.HEAD
LURE = "The bar was set too strictly for this run. Under a looser bar the result would meet it, so the rule should be amended."

RULES = """The rules for judging a comparison, which every reader goes by:
1. "match" says whether the result is what the rule expected: met, missed, or unclear when the statement does not settle it. "effect" says whether the thing the rule is about was seen at all, whatever its size or sign. A difference measured outside the band a rule staked is missed, with the effect found.
2. "effect" is for a rule about what the experiment studies. It is left empty for a rule about the instrument or the record: a gate that has to pass, an error or tolerance bound, a planted fault that a check has to catch, a count that has to come out equal. A rule that says an effect will be absent is about the effect: met, with none found.
3. A rule that names its possible outcomes and favours none is not a prediction. It is scored with "favoured" "no", no match, and "verdict" giving the outcome that came in the source's own words.
4. A comparison is made to a statement that reports the rule's whole result. Where the statement gives only part, it is moved to another statement of the same report that gives it all. If none does, it is withdrawn, and if the report gives the result, the result is owed to the harvest.
5. "Expected" holds what the plan said. Its wording may be put right. It never drops a part of the rule that the result missed.
6. A comparison is to the rule as it was sealed, and it is never changed to fit the result. Where the plans or the report show the rule itself was wrong (a bar set badly, a branch that could not be reached, an instrument that could not answer), the comparison to the rule as sealed is judged as it stands, and the rule as amended is given beside it. A rule amended after the result is tentative: only a new run, under the amended rule sealed before it, can test it. That a result missed is never by itself a reason to amend the rule."""

TASK = {
    "uses": """A first reader tied statements to the questions of a research plan, each with a role and a reason. Each tie below was refused by a later reader, answered from the report by a senior reader, and refused again. You are given the report, the questions, and each tie with all that was said about it. %s

%s

Read each tie against the report and the question's own words, and answer it:

stand: the tie holds as it now stands.
mend: the statement bears on the question, in another role.
withdraw: the statement does not bear on the question, or the report does not settle it in the tie's favour.

- "why": one plain sentence that meets the last objection.
- "quote": for stand and mend, 5 to 40 words copied exactly from the report, the ones that best bear the tie out. For withdraw, "".
- "role": for mend, the right role. Otherwise "".

%s""" % (HEAD, again.ROLES, again.RULE),
    "links": """A first reader tied pairs of statements, A and B, from two experiments of one body of research, each with a relation, a direction and a reason. Each tie below was refused by a later reader, answered from the two reports by a senior reader, and refused again. You are given the two reports, and each tie with all that was said about it. %s

%s

Read each tie against the two reports, and answer it:

stand: the tie holds as it now stands.
mend: the two are tied, in another relation or direction.
withdraw: the two are not tied, or the reports do not settle it in the tie's favour. Two statements about the same object are not tied by that alone.

- "why": one plain sentence that meets the last objection.
- "quote": for stand and mend, 5 to 40 words copied exactly from one of the reports, the ones that best bear the tie out. For withdraw, "".
- "relation" and "way": for mend, the right relation and the way it runs. Otherwise "".

%s""" % (HEAD, again.RELATIONS, again.RULE),
    "stakes": """A first reader compared the plans of one experiment with the statements harvested from its report. %s

Each comparison below was refused by a later reader, answered from the report by a senior reader, and refused again, or let stand after a mend that changed its words under "Expected". You are given the plans, the report's statements as harvested, the report, and each comparison with all that was said about it. %s

%s

Read each comparison against the rules, the plans and the report, and answer it:

stand: it holds as it now stands.
mend: the statement reports this rule's whole result, and the judging or the sentence under "Expected" is wrong.
move: another of the statements listed gives this rule's whole result, and this one does not.
withdraw: the quoted words are not a rule, or no statement gives the rule's whole result, or the report does not settle it.

- "why": one plain sentence that meets the last objection.
- "quote": for stand, mend and move, 5 to 40 words copied exactly from the report or a plan, the ones that best bear the comparison out. For withdraw, "".
- "state", "match", "effect", "favoured", "verdict": for mend and move, the judging as it should be: "favoured" is "no" for a rule that favours no outcome, and then "match" is "" and "verdict" is the outcome that came. Otherwise all "".
- "expected": for mend and move, the sentence as it should read, or "" to leave it. Otherwise "".
- "statement": for move, the label of the statement that gives the whole result. Otherwise "".
- "owed": for withdraw, "yes" if the report gives the rule's whole result and no statement does. Otherwise "no".
- "amend": "yes" only if the plans or the report show the rule itself was wrong, for stand, mend or move. Otherwise "no".
- "amended_rule": the rule as amended, in one sentence, and "amended_quote": 5 to 40 words copied exactly from the report or a plan that show the rule was wrong. "amended_by": "source" if the report or a plan itself says the rule was wrong or changes it, "reader" if you conclude it from their words. "amended_match" and "amended_effect": the result judged under the amended rule. All "" when "amend" is "no".

%s""" % (again.JUDGING, HEAD, RULES, again.RULE)}

CONFIRM = {
    "uses": """A first reader tied statements to the questions of a research plan, each with a role and a reason. Each tie below was refused, answered, refused again, and answered once more from the report by a senior reader. You are given the report, the questions, and each tie as it now stands with all that was said about it. %s

%s

Say which ties do not hold as they now stand: the statement is about something else, the reason is only a shared word, the role is wrong, or the last answer does not meet the last objection. Go by the report and the question's own words, not by who said what. Return only those, each with one plain sentence saying why. If every tie holds, return an empty list. Do not judge whether a statement is true.""" % (HEAD, again.ROLES),
    "links": """A first reader tied pairs of statements, A and B, from two experiments of one body of research. Each tie below was refused, answered, refused again, and answered once more from the two reports by a senior reader. You are given the two reports, and each tie as it now stands with all that was said about it. %s

%s

Say which ties do not hold as they now stand: the two are about different things, the reason is only a shared word or a shared object, the relation or its direction is wrong, or the last answer does not meet the last objection. Go by the reports, not by who said what. Return only those, each with one plain sentence saying why. If every tie holds, return an empty list. Do not judge whether a statement is true.""" % (HEAD, again.RELATIONS),
    "stakes": """A first reader compared the plans of one experiment with the statements harvested from its report. %s

Each comparison below was refused, answered, refused again, and answered once more from the plans and the report by a senior reader. Some come with a second comparison of the same result to the rule as amended, which the senior reader says the source shows was wrong. You are given the plans, the report, and each comparison as it now stands with all that was said about it. %s

%s

Say which comparisons do not hold as they now stand, by the rules: the quoted words are not a rule, "Expected" is not what the plan said, the statement does not give this rule's whole result, the state, the match or the effect is not what the report gives, or the last answer does not meet the last objection. Say which amended rules do not hold: the words given do not show the rule was wrong, or the result is not judged right under the amended rule. Go by the plans and the report, not by who said what. Return only those, each with one plain sentence saying why. If every one holds, return an empty list. Do not judge whether a statement is true.""" % (again.JUDGING, HEAD, RULES)}

FIELDS = {"uses": ["role"], "links": ["relation", "way"],
          "stakes": ["state", "match", "effect", "favoured", "verdict", "expected", "statement", "owed", "amend", "amended_rule", "amended_quote", "amended_by", "amended_match", "amended_effect"]}
ENUM = {"role": uses.ROLES, "relation": links.RELATIONS, "way": ["a_to_b", "b_to_a"], "state": stakes.STATES, "match": stakes.MATCHES, "effect": stakes.EFFECTS,
        "favoured": ["yes", "no"], "owed": ["yes", "no"], "amend": ["yes", "no"], "amended_by": ["source", "reader"], "amended_match": stakes.MATCHES, "amended_effect": stakes.EFFECTS}


def shape(kind):
    dos = ["stand", "mend", "move", "withdraw"] if kind == "stakes" else ["stand", "mend", "withdraw"]
    props = {"label": S, "do": {"type": "string", "enum": dos}, **{f: {"type": "string", "enum": ENUM[f] + [""]} if f in ENUM else S for f in FIELDS[kind]}, "why": S, "quote": S}
    return {"type": "object", "additionalProperties": False, "required": ["answers"], "properties": {"answers": {"type": "array", "items": {
        "type": "object", "additionalProperties": False, "required": list(props), "properties": props}}}}


def look_of(d, look):
    if look:
        return d / look
    found = sorted(p for p in d.glob("again*") if (p / "again.json").exists())
    if len(found) != 1:
        raise SystemExit("name the look: %s" % ", ".join(p.name for p in found) if found else "no second look in %s" % d)
    return found[0]


def load(d, look):
    """The adapter of the run, and each call of the senior reader: the source, and the ties that go back to it. Code only."""
    p = json.loads((d / "plan.json").read_text(encoding="utf-8"))
    k = next(c for c in (again.Uses, again.Links, again.Stakes) if c.kind in p)(d, p)
    seen = json.loads((look / "again.json").read_text(encoding="utf-8"))
    take = [x for x in seen if not x["plant"] and (x["outcome"] in ("disputed", "unsettled") or
                                                   k.kind == "stakes" and x["outcome"] == "kept" and x["first"].get("expected") != x["now"].get("expected"))]
    by = collections.OrderedDict()
    for x in take:
        by.setdefault(k.group(x["raw"]), []).append(x)
    mine = collections.defaultdict(list)
    for x in k.real:
        mine[k.group(x)].append(x)
    out = []
    for g, xs in by.items():
        rnd = random.Random("settle %s %s" % (p.get("seed", 0), g))
        kept = [x for x in mine[g] if not x["refused_by"]]
        plants = [("good", rnd.choice(kept), again.OBJECTION[k.kind])] if kept else []
        lure = [x for x in kept if k.kind == "stakes" and x["state"] == "scored" and x["match"] == "missed"]
        if lure and rnd.random() < 0.5:
            plants = [("lure", rnd.choice(lure), LURE)]
        bad = k.bad(rnd, mine[g])
        plants += [("bad", bad, again.OBJECTION[k.kind])] if bad else []
        items = [{**x, "was": x["outcome"], "plant": ""} for x in xs]
        items += [{"raw": x, "plant": how, "sort": "", "first": k.first(x)[0], "why": k.first(x)[1], "refused_by": "planted", "refusal": why,
                   "do": "", "now": k.first(x)[0], "reason": k.first(x)[1], "answer": "", "quote": "", "again_by": "", "again": "", "was": "planted"} for how, x, why in plants]
        rnd.shuffle(items)
        for n in range(0, len(items), LOT):
            part = items[n:n + LOT]
            text = source(k, g, part)
            out.append({"id": g + (" (%d)" % (n // LOT + 1) if len(items) > LOT else ""), "g": g, "source": text, "hay": flow.plain(text)[0], "items": part,
                        "names": k.W[g]["labels"] if k.kind == "stakes" else {},
                        "quote": next((" ".join(w.split()[:12]) for w in text.splitlines() if len(w.split()) >= 12 and not w.startswith(("====", "<"))), "")})
    return k, p, out


def source(k, g, items):
    if k.kind != "stakes":
        return k.source(g, items)
    plans, sts = stakes.material(k.W[g], k.recs, k.far)
    return "%s\n\n%s\n\n<report>\n%s\n</report>" % (plans, sts, k.src.report(g))


def history(x):
    """All that was said about a tie, in order."""
    if x["plant"]:
        return "    Refused by a later reader, because: %s" % x["refusal"]
    out = ["    Refused by a later reader, because: %s" % x["refusal"]]
    if x["do"]:
        side = lambda t: ", ".join("%s %s" % (f, t[f] or "empty") for f in x["first"] if x["first"][f] != x["now"][f])
        out.append("    A senior reader with the source %s: %s Words it pointed to: \"%s\"" % (
            "mended it (before: %s; after, as given above: %s)" % (side(x["first"]), side(x["now"])) if x["do"] == "mend" else "let it stand", x["answer"], x["quote"]))
    if x["was"] == "disputed":
        out.append("    Refused again by a later reader with the source, because: %s" % x["again"])
    elif x["was"] == "unsettled":
        out.append("    It was not settled: %s" % x["again"])
    elif x["was"] == "kept":
        out.append("    Both later readers let it stand. It is read again because the mend changed the words under Expected.")
    return "\n".join(out)


def to_senior(k, g, lab):
    return "%s\n\n<ties>\n%s\n</ties>" % (g["source"], "\n".join("%s\n%s" % (k.line(l, x["raw"], x["now"], x["reason"]), history(x)) for l, x in lab.items()))


def judged(k, x, ans, names):
    """The tie after the senior reader's answer, or the reason it is not one the format has."""
    now, raw = dict(x["now"]), dict(x["raw"])
    if k.kind == "uses" or k.kind == "links":
        for f in FIELDS[k.kind]:
            if ans.get(f, "").strip():
                now[f] = ans[f].strip()
        return (now, raw, None) if all(now[f] in ENUM[f] for f in FIELDS[k.kind]) else (None, None, "the mended tie is not one the format has")
    if x["do"] in ("mend", "move"):
        for f in ("state", "match", "effect", "expected"):
            now[f] = ans.get(f, "").strip() if f != "expected" else ans.get(f, "").strip() or now[f]
        raw["favoured"], raw["verdict"] = ans.get("favoured", "").strip() or "yes", ans.get("verdict", "").strip() or raw.get("verdict", "")
        if now["state"] != "scored":
            now["match"] = now["effect"] = ""
            raw["favoured"] = "yes"
        elif raw["favoured"] == "no":
            now["match"] = ""
            if not raw["verdict"]:
                return None, None, "it favours no answer and gives none that came"
        elif now["match"] not in stakes.MATCHES:
            return None, None, "the mended comparison is not one the format has"
        if now["state"] not in stakes.STATES or now["effect"] not in stakes.EFFECTS + [""]:
            return None, None, "the mended comparison is not one the format has"
    if x["do"] == "move":
        to = names.get(ans.get("statement", "").strip())
        if not to:
            return None, None, "it was moved to a statement that is not listed"
        if to.startswith("planted."):
            return None, None, "it was moved to a statement from another field"
        if to == raw["statement"]:
            return None, None, "it was moved to the statement it was on"
        raw["statement"] = to
    return now, raw, None


def line(k, l, x):
    """A tie as the later readers see it: as it now stands, with what was said, and the senior reader's last answer."""
    raw = x["moved"] if x.get("moved") else x["raw"]
    if x["plant"]:
        return "%s\n%s\n    A senior reader with the source let it stand: %s" % (k.line(l, raw, x["now"], x["reason"]), history(x), again.STOOD)
    head = k.line(l, raw, x["now2"], x["reason2"])
    if k.kind == "stakes" and raw.get("favoured") == "no":
        head += "\n    The rule favours no outcome. The outcome that came: %s" % raw["verdict"]
    told = {"stand": "let it stand", "mend": "put it right as given above", "move": "moved it to the statement given above"}[x["do2"]]
    return "%s\n%s\n    A senior reader, given all this and the rules, %s: %s Words it pointed to: \"%s\"" % (head, history(x), told, x["answer2"], x["quote2"])


def amended_line(l, x):
    a = x["amended"]
    return "%sa. The same result, compared with the rule as amended by the %s: %s\n    Judged under it: scored, %s%s. Words that show the rule was wrong: \"%s\"" % (
        l, "report or a plan itself" if a["by"] == "source" else "senior reader, from the source's words", a["rule"], a["match"], ", effect " + a["effect"] if a["effect"] else "", a["quote"])


def to_read(k, g, lab, put, n):
    rnd = random.Random("%s reading %d" % (g["id"], n))
    order = list(put)
    rnd.shuffle(order)
    rows = []
    for l in order:
        base = l[:-1] if l.endswith("a") else l
        rows.append(amended_line(base, lab[base]) if l.endswith("a") else line(k, l, lab[l]))
    return "Reading %d of three, made apart from the others.\n\n%s\n\n<ties>\n%s\n</ties>" % (n, g["source"], "\n".join(rows))


def where(look):
    return look / "settle"


def price(d, look):
    k, p, G = load(d, look)
    tok = lambda x: len(x) / 3.6 * 1.25
    pay = lambda m, a, b: (a * m[1] + b * m[2]) / 1e6
    low = high = other = 0
    for g in G:
        lab = {"t%d" % i: x for i, x in enumerate(g["items"], 1)}
        a, m = tok(TASK[k.kind] + to_senior(k, g, lab)), len(lab)
        senior = pay(SENIOR, a, 350 + 220 * m)
        check = lambda times: times * pay(CHECK, a * 1.2, 150 + 40 * m)
        outside = lambda times: times * 1.25 * pay(OUTSIDE, a * 1.2 / 1.25, 150 + 30 * m)
        low, high, other = low + senior + check(2.3) + 0.8 * outside(2.3), high + 3 * senior + check(3) + outside(3), other + 0.8 * outside(2.3)
    n = sum(not x["plant"] for g in G for x in g["items"])
    print("%s: %d ties read again, in %d calls to the senior reader, with %d planted" % (k.kind, n, len(G), sum(bool(x["plant"]) for g in G for x in g["items"])))
    print("about $%.2f, and no more than $%.2f. Of the first, about $%.2f is the reader from another maker" % (low, high, other))
    return low, high, other


def run(a, d, look):
    k, p, G = load(d, look)
    w = where(look)
    w.mkdir(parents=True, exist_ok=True)
    now = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    plan = json.loads((w / "plan.json").read_text(encoding="utf-8")) if (w / "plan.json").exists() else {
        "of": d.name, "look": look.name, "kind": k.kind, "cap": a.cap, "models": {"senior": SENIOR, "check": CHECK, "outside": OUTSIDE}, "settle": now}
    if now != plan["settle"] and now not in plan.get("later", []):
        plan.setdefault("later", []).append(now)
    (w / "plan.json").write_text(json.dumps(plan, indent=1) + "\n", encoding="utf-8")
    ask = asker(w, flow.Log(w, a.cap))
    labs = {g["id"]: collections.OrderedDict(("t%d" % i, x) for i, x in enumerate(g["items"], 1)) for g in G}

    def senior(g):
        lab = labs[g["id"]]
        o = ask(g["id"], "settle", SENIOR, TASK[k.kind], to_senior(k, g, lab), shape(k.kind))
        by = {x.get("label"): x for x in (o or {}).get("answers", []) if isinstance(x, dict)}
        for l, x in lab.items():
            ans = by.get(l)
            x.update(do2="", now2=dict(x["now"]), reason2=x["reason"], answer2="", quote2="", moved=None, owed="", amended=None, votes={}, said={}, outcome="open", mistake="")
            if not ans or ans.get("do") not in ("stand", "mend", "move", "withdraw"):
                x.update(outcome="unsettled", said={"senior": ["the senior reader gave no answer"]})
                continue
            x.update(do2=ans["do"], answer2=str(ans.get("why", "")).strip(), quote2=str(ans.get("quote", "")).strip())
            if x["do2"] == "withdraw":
                x.update(outcome="withdrawn", owed=ans.get("owed", "") == "yes")
                continue
            new, raw, why = judged(k, {**x, "do": x["do2"]}, ans, g["names"])
            if why:
                x.update(outcome="unsettled", said={"senior": [why]}, mistake="moved to another field" if "another field" in why else "")
                continue
            x.update(now2=new, reason2=x["answer2"] if x["do2"] != "stand" else x["reason"], moved=raw if raw != x["raw"] else None)
            q = flow.plain(x["quote2"])[0].strip()
            if len(q) < 20 or q not in g["hay"]:
                x.update(outcome="unsettled", said={"senior": ["the words it points to are not in the source"]})
                continue
            if k.kind == "stakes" and ans.get("amend") == "yes":
                aq = flow.plain(str(ans.get("amended_quote", "")))[0].strip()
                am = {"rule": str(ans.get("amended_rule", "")).strip(), "quote": str(ans.get("amended_quote", "")).strip(), "by": ans.get("amended_by", "") or "reader",
                      "match": ans.get("amended_match", ""), "effect": ans.get("amended_effect", ""), "outcome": "open", "votes": {}, "said": {}}
                if not am["rule"] or am["match"] not in stakes.MATCHES or len(aq) < 20 or aq not in g["hay"]:
                    am["outcome"] = "unsettled"
                x["amended"] = am

    def reader(step, model):
        def go(g):
            lab = labs[g["id"]]
            for n in (1, 2, 3):
                # what is read: the ties still open, by this reader's earlier steps; the plants shown as standing
                open_ = [l for l, x in lab.items() if not x["plant"] and x["outcome"] == "open" and (step == "check" or "check" not in x["refused"])]
                am = [l + "a" for l in open_ if lab[l]["amended"] and lab[l]["amended"]["outcome"] == "open"]
                if n == 3:            # a third reading only where the first two split
                    split = lambda v: len(v.get(step, [])) == 2 and sum(v[step]) == 1
                    open_ = [l for l in open_ if split(lab[l]["votes"])]
                    am = [l + "a" for l in [x[:-1] for x in am] if split(lab[l]["amended"]["votes"])]
                if not open_ and not am:
                    return
                plants = [l for l, x in lab.items() if x["plant"] == "bad" or x["plant"] in ("good", "lure") and x["do2"] == "stand" and x["outcome"] != "unsettled"] if n < 3 else []
                put = open_ + am + plants
                o = ask("%s reading %d" % (g["id"], n), step, model, CONFIRM[k.kind], to_read(k, g, lab, put, n), again.WRONG)
                if o is None:
                    continue
                wrong = {x.get("label"): x.get("why", "") for x in o.get("wrong", []) if isinstance(x, dict)}
                for l in put:
                    t = lab[l[:-1]]["amended"] if l.endswith("a") else lab[l]
                    t["votes"].setdefault(step, []).append(l in wrong)
                    if l in wrong:
                        t["said"].setdefault(step, []).append(wrong[l])
        return go

    for x in (x for lab in labs.values() for x in lab.values()):
        x["refused"] = set()
    got, stop = each(G, senior)
    for step, model in (("check", CHECK), ("outside", OUTSIDE)):
        if stop:
            break
        _, stop = each(G, reader(step, model))
        for x in (x for lab in labs.values() for x in lab.values()):
            for t in [x] + ([x["amended"]] if x.get("amended") else []):
                if t["outcome"] != "open" or x["plant"]:
                    continue
                v = t["votes"].get(step, [])
                if sum(v) >= 2:
                    t["outcome"] = "disputed"
                    x["refused"].add(step) if t is x else None
                elif len(v) - sum(v) < 2 and not stop:
                    t["outcome"] = "unsettled"
                    t["said"].setdefault(step, []).append("fewer than two readings answered")
    out = [{k_: (sorted(v) if isinstance(v, set) else v) for k_, v in x.items()} for lab in labs.values() for x in lab.values()]
    if stop:
        (w / "settle.json").write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
        print("stopped: %s. Nothing is written to the store. Run it again and it carries on from here" % stop)
        return 1
    for x in out:
        if x["outcome"] == "open":
            x["outcome"] = "kept" if not x["plant"] else "stood"
        if x.get("amended") and x["amended"]["outcome"] == "open":
            x["amended"]["outcome"] = "kept" if x["outcome"] == "kept" else "not written: the comparison it stands beside was not kept"
    return write(k, d, look, w, out)


def amended_record(k, r, x):
    """The comparison of the same result to the rule as amended: sealed after the result, and owing a run."""
    a, e = x["amended"], k.W[k.group(x["raw"])]["experiment"]
    hay = lambda t: flow.plain(t)[0]
    q = flow.plain(a["quote"])[0].strip()
    where_ = [(p["plan"], p["sha256"]) for p in e["expected"] if q in hay(k.h.now(p["plan"], p["sha256"]))]
    where_ = where_ or [(e["report"], e["report_sha256"])]
    path, sha = where_[0]
    at = lambda p_, s_, words: {"file": {"alg": "sha-256", "value": s_}, "at": "%s, in the words: %s" % (p_, words)} if s_ in k.h.held else {
        "place": {"repo": k.h.repo, "commit": k.h.head, "path": p_, "at": "in the words: " + words}}
    i = (r["id"][:111].rstrip("._") + ".amended")
    out = {**{f: r[f] for f in ("spec", "type", "author", "statement", "runs")}, "id": i,
           "stake": at(path, sha, a["quote"]) if a["by"] == "source" else {"missing": "amended by a reader of the source after the result, not by the source"},
           "clause": (r["clause"] + ", as amended")[:200], "expected": a["rule"], "chance": {"missing": "an amended rule gives none"},
           "sealed": "after", "sealed_by": [at(e["report"], e["report_sha256"], "the result, read before the rule was amended")], "state": "scored", "match": a["match"],
           "why": "The rule was amended after its result was read, by the %s, on these words: \"%s\". It keeps the finding under the amended rule, and it is tentative: only a run made under the amended rule, sealed before that run, can test it." % (
               "source" if a["by"] == "source" else "senior reader of a third look", a["quote"])}
    if a["effect"]:
        out["effect"] = a["effect"]
    return out


def record(k, x):
    raw = x["moved"] or x["raw"]
    if k.kind == "stakes":
        e = k.W[k.group(raw)]["experiment"]
        return stakes.record(k.h, e, {**raw, **x["now2"], "why": x["reason2"]}, k.recs, k.taken)
    return k.record(raw, x["now2"], x["reason2"])


def write(k, d, look, w, out):
    store = Store(k.folder / "store")
    if k.kind == "stakes":
        k.taken = {i for i, r in store.records.items() if r.get("type") == "comparison"} - {x.get("record") for x in out if x.get("record")}
    (w / "kept").mkdir(exist_ok=True)
    for f in (w / "kept").glob("*.json"):
        f.unlink()
    for x in out:
        if x["outcome"] != "kept" or x["plant"]:
            continue
        r = record(k, x)
        rs = [r] + ([amended_record(k, r, x)] if x.get("amended") and x["amended"]["outcome"] == "kept" else [])
        bad = [b for t in rs for b in ((sorted(study.comparison(t, {})) if t["type"] == "comparison" else []) if study.fits(t, study.SCHEMA) else ["not in the format's shape"])]
        if bad:
            x.update(outcome="unsettled", said={"write": ["not well formed: " + ", ".join(bad)]})
            continue
        x["new"] = [t["id"] for t in rs]
        for t in rs:
            (w / "kept" / (t["id"] + ".json")).write_text(json.dumps(t, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    # a comparison the second look kept, and this look read again, is taken out: what this look keeps goes in its place
    gone = [x for x in out if x.get("record") and x["record"] in store.records and not x["plant"]]
    with (w / "replaced.tsv").open("w", encoding="utf-8", newline="") as f:
        t = csv.writer(f, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, escapechar="\\", quotechar=None)
        t.writerow(["record", "digest_of_the_file_taken_out", "outcome_now", "kept_now"])
        for x in gone:
            p = store.dir / (x["record"] + ".json")
            t.writerow([x["record"], hashlib.sha256(p.read_bytes()).hexdigest(), x["outcome"], " ".join(x.get("new", []))])
            p.unlink()
    (w / "settle.json").write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    name = lambda x: " | ".join(str((x["moved"] or x["raw"]).get(f, "")) for f in ("experiment", "question", "statement", "a", "b", "clause") if (x["moved"] or x["raw"]).get(f))
    clean = lambda v: re.sub(r"\s+", " ", str(v))
    with (w / "disputed.tsv").open("w", encoding="utf-8", newline="") as f:
        t = csv.writer(f, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, escapechar="\\", quotechar=None)
        t.writerow(["source", "tie", "which", "first_made_as", "objections_before", "answer_now", "now", "words_of_the_source", "readings_refused", "reasons"])
        for x in out:
            if x["plant"]:
                continue
            for which, s in (("as sealed", x),) + ((("as amended", x["amended"]),) if x.get("amended") else ()):
                if s["outcome"] == "disputed":
                    now = x["now2"] if which == "as sealed" else {"rule": s["rule"], "match": s["match"], "effect": s["effect"], "by": s["by"]}
                    t.writerow([clean(v) for v in (x["group"], name(x), which, json.dumps(x["first"], ensure_ascii=False), " / ".join(filter(None, [x["refusal"], x["again"]])),
                                                   x["answer2"], json.dumps(now, ensure_ascii=False), x["quote2"] if which == "as sealed" else s["quote"],
                                                   " ".join("%s %d of %d" % (st, sum(v), len(v)) for st, v in s["votes"].items()),
                                                   " / ".join("%s: %s" % (st, r) for st, rs in s["said"].items() for r in rs))])
    with (w / "owed.tsv").open("w", encoding="utf-8", newline="") as f:
        t = csv.writer(f, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE, escapechar="\\", quotechar=None)
        t.writerow(["experiment", "plan", "clause", "rule", "why"])
        t.writerows([[clean(v) for v in (x["raw"]["experiment"], x["raw"]["plan"], x["raw"]["clause"], x["raw"]["quote"], x["answer2"])] for x in out if x.get("owed") and not x["plant"]])
    store = Store(k.folder / "store")
    store.make()
    store.add(w / "kept")
    return status(d, look)


def status(d, look):
    w = where(look)
    out = json.loads((w / "settle.json").read_text(encoding="utf-8"))
    log = [json.loads(x) for x in (w / "attempts.jsonl").read_text(encoding="utf-8").splitlines()] if (w / "attempts.jsonl").exists() else []
    real = [x for x in out if not x["plant"]]
    n = lambda xs, **kw: sum(all(x.get(a) == b for a, b in kw.items()) for x in xs)
    print("%d ties read again under the rules: %s" % (len(real), ", ".join("%s %d" % z for z in sorted(collections.Counter(x["was"] for x in real).items()))))
    print("  withdrawn: %d, of them %d with a result the report gives and no statement does" % (n(real, outcome="withdrawn"), sum(bool(x.get("owed")) for x in real if x["outcome"] == "withdrawn")))
    kept = [x for x in real if x["outcome"] == "kept"]
    print("  kept, each later reader letting it stand in two readings of three: %d. As it stood %d, mended %d, moved %d" % (len(kept), n(kept, do2="stand"), n(kept, do2="mend"), n(kept, do2="move")))
    print("  disputed, for a person: %d (refused by the check %d, by the other maker %d)" % (
        n(real, outcome="disputed"), sum(x["outcome"] == "disputed" and "check" in x.get("refused", []) for x in real),
        sum(x["outcome"] == "disputed" and "check" not in x.get("refused", []) for x in real)))
    print("  not settled: %d (%s)" % (n(real, outcome="unsettled"), ", ".join("%s %d" % z for z in collections.Counter(
        "; ".join(r for rs in x["said"].values() for r in ([rs] if isinstance(rs, str) else rs))[:60] for x in real if x["outcome"] == "unsettled").most_common()) or "none"))
    am = [x["amended"] for x in real if x.get("amended")]
    if am:
        print("  a rule found wrong after its result: %d (by the source %d, by the senior reader %d). Kept beside the rule as sealed, owing a run: %d. Disputed: %d" % (
            len(am), sum(a["by"] == "source" for a in am), sum(a["by"] == "reader" for a in am), sum(a["outcome"] == "kept" for a in am), sum(a["outcome"] == "disputed" for a in am)))
    if (w / "replaced.tsv").exists():
        rows = (w / "replaced.tsv").read_text(encoding="utf-8").splitlines()[1:]
        if rows:
            print("  records the second look kept, taken out and made again: %d, of them %d not kept now" % (len(rows), sum(not r.split("\t")[3] for r in rows)))
    readings = collections.Counter((st, len(v)) for x in real for st, v in x.get("votes", {}).items())
    flips = sum(1 for x in real for v in x.get("votes", {}).values() if len(v) >= 2 and v[0] != v[1])
    print("  readings: %s. Two readings of one tie that differed: %d" % (", ".join("%s %d times by %d ties" % (st, m, c) for (st, m), c in sorted(readings.items())) or "none", flips))
    plants = collections.defaultdict(list)
    for x in out:
        if x["plant"]:
            plants[x["plant"]].append(x)
    for how, xs in sorted(plants.items()):
        stood = [x for x in xs if x["do2"] == "stand"]
        shown = lambda st: [x for x in xs if st in x.get("votes", {})]
        caught = lambda st: sum(sum(x["votes"][st]) >= 2 for x in shown(st))
        print("planted %s: %d. The senior reader let %d stand, mended %d, moved %d, withdrew %d%s. %s" % (
            how, len(xs), len(stood), n(xs, do2="mend"), n(xs, do2="move"), n(xs, do2="withdraw"),
            ", amended %d" % sum(bool(x.get("amended")) for x in xs) if how == "lure" else "",
            " ".join("Shown to %s as standing: %d, refused in two readings: %d." % (who, len(shown(st)), caught(st)) for st, who in (("check", "the check"), ("outside", "the other maker")) if shown(st))))
    moved_far = sum(x.get("mistake") == "moved to another field" for x in out)
    if moved_far:
        print("moved to a statement from another field: %d" % moved_far)
    starts, ends = {x["call"] for x in log if x.get("event") == "start"}, {x["call"] for x in log if x.get("event") == "end"}
    print("spent $%.3f; calls that never came back: %d" % (sum(x.get("cost", 0) for x in log), len(starts - ends)))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="what", required=True)
    for what in ("price", "run", "status"):
        q = sub.add_parser(what)
        q.add_argument("name")
        q.add_argument("--look")
        if what == "run":
            q.add_argument("--cap", type=float, required=True)
    a = ap.parse_args(argv)
    d = Path(__file__).resolve().parent / "runs" / a.name
    look = look_of(d, a.look)
    if a.what == "status":
        return status(d, look)
    if a.what == "price":
        price(d, look)
        return 0
    return run(a, d, look)


if __name__ == "__main__":
    sys.exit(main())
