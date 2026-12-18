#!/usr/bin/env python3
"""For each question of a repository's plan, everything on record for it, in one file a person or a session can work from. Code only.

    brief.py FOLDER GROUP [--also FOLDER ...] [--waiting TSV ...]

Writes FOLDER/brief/GROUP/QUESTION.md for each question up to GROUP, FOLDER/brief/GROUP/index.md, and FOLDER/brief/GROUP.json.

FOLDER is a source's folder under fields/, as ledger.py reads it. --also names another folder whose statements and ties to
questions are read with it: the papers and notes of the same repository, say. --waiting names a list of ties a person still has
to settle, as again.py and settle.py write them. A list that a later look has replaced should not be named.

A question's file holds, in order:

    what it needs first and what needs it
    the statements tied to it, by role, each with the words of the report it was written from and where they are
    the ties still disputed
    the rules on its path that were missed, unclear, void or not run
    each experiment on its path: its plans and report, whether the plan was on record first, what it lacks to be banked,
    every statement written from it, every rule compared with its result, and every link to another experiment

It says what is on record. It never says a question is answered, and a rule met says only that the checks held.
"""
import collections, csv, json, re, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from path import reports_of, upto
from store import Store

ROLES = ["premise", "test", "limit", "lesson", "background"]
LACKS = [("sealed", "the plan was not on record before the result"), ("serves", "no plan names the task it serves"),
         ("rules", "no rule lists every answer with a chance and how many runs"), ("answer", "the report does not say which answer came"),
         ("numbers", "not every number is in a kept file"), ("rerun", "no full commit and command to run it again"),
         ("times", "no start and end time")]


def tsv(p):
    with Path(p).open(encoding="utf-8", newline="") as h:
        return list(csv.DictReader(h, delimiter="\t"))


def place(r):
    """Where the words of a statement are: path and line of the report it was written from."""
    for g in r.get("grounds", []):
        p = g.get("ref", {}).get("place")
        if g.get("role") == "source" and p:
            return "`%s` %s" % (p["path"], p.get("at", "")), g.get("how", "")
    return "", ""


def one(s, n=None):
    s = re.sub(r"\s+", " ", str(s or "")).strip()
    return s if n is None or len(s) <= n else s[:n - 1] + "…"


def came(c):
    if c["state"] != "scored":
        return c["state"].replace("_", " ")
    out = [c.get("match") or "none favoured"]
    if c.get("effect"):
        out.append("effect " + c["effect"])
    if c.get("verdict"):
        out.append("the report's word: " + one(c["verdict"], 60))
    return ", ".join(out)


def main(argv=None):
    a = sys.argv[1:] if argv is None else argv
    also, waiting, rest = [], [], []
    while a:
        x = a.pop(0)
        if x == "--also" and a:
            also.append(Path(a.pop(0)))
        elif x == "--waiting" and a:
            waiting.append(Path(a.pop(0)))
        else:
            rest.append(x)
    if len(rest) != 2:
        print(__doc__)
        return 2
    folder, group = Path(rest[0]), rest[1]
    kept = json.loads((folder / "questions.json").read_text(encoding="utf-8"))
    qs, groups = kept["questions"], kept.get("groups", {})
    mine = upto(qs, groups, group)
    path = tsv(folder / "path.tsv")
    reports_for, ex = reports_of(folder)
    exps = {e["id"]: e for e in json.loads((folder / "experiments.json").read_text(encoding="utf-8"))["experiments"]}
    bank = {r["experiment"]: r for r in tsv(folder / "bank.tsv")} if (folder / "bank.tsv").exists() else {}
    sealed = collections.defaultdict(list)
    for r in tsv(folder / "sealed.tsv") if (folder / "sealed.tsv").exists() else []:
        sealed[r["experiment"]].append(r)
    recs = dict(Store(folder / "store").records)
    for f in also:
        recs.update(Store(f / "store").records)
    of = lambda i: max((e for e in exps if i.startswith(e + ".")), key=len, default=None)
    statements, uses, cmps, links = collections.defaultdict(list), collections.defaultdict(list), collections.defaultdict(list), collections.defaultdict(list)
    for r in recs.values():
        if r["type"] == "statement":
            statements[of(r["id"])].append(r)
        elif r["type"] == "use":
            m = re.match(r"\S+ \S+ ([^\s:]+):", r["task"])
            if m:
                uses[m.group(1)].append(r)
        elif r["type"] == "comparison":
            cmps[of(r["statement"].get("record", ""))].append(r)
        elif r["type"] == "link":
            for side in ("from", "to"):
                links[of(r[side].get("record", ""))].append(r)
    held = collections.defaultdict(list)                     # what still waits for a person, by question and by experiment
    for f in waiting:
        for r in tsv(f):
            first = r.get("tie", "").split(" | ")[0]
            r["_list"] = str(f)
            if first in qs:
                held[first].append(r)
            for e in r.get("source", "").split(" + "):
                if e in exps and first not in qs:
                    held[e].append(r)
    needed = collections.defaultdict(list)
    for i, v in qs.items():
        for n in v["needs"]:
            needed[n].append(i)
    out_dir = folder / "brief" / group
    out_dir.mkdir(parents=True, exist_ok=True)
    for old in out_dir.glob("*.md"):
        old.unlink()
    stamp = "Written by `harness/brief.py` from `%s` at `%s`. Code only." % (kept["repo"], kept["commit"][:12])
    index, data = [], {"repo": kept["repo"], "commit": kept["commit"], "group": group, "questions": {}, "experiments": {}}

    def experiment(e):
        x = exps.get(e, {})
        plans = x.get("expected") if isinstance(x.get("expected"), list) else []
        b = bank.get(e, {})
        st = sorted(statements[e], key=lambda r: [int(n) if n.isdigit() else n for n in re.split(r"(\d+)", r["id"])])
        cs = sorted(cmps[e], key=lambda r: (r["statement"]["record"], r["clause"]))
        ls = sorted({r["id"]: r for r in links[e]}.values(), key=lambda r: r["id"])
        data["experiments"][e] = {"report": x.get("report"), "asked": x.get("asked"), "plans": [p["plan"] for p in plans],
                                  "statements": [r["id"] for r in st], "comparisons": [r["id"] for r in cs], "links": [r["id"] for r in ls],
                                  "lacks": [k for k, _ in LACKS if b.get(k) == "no"], "waiting": len(held[e])}
        out = ["### %s" % e, "", one(x.get("asked")), "",
               "- Report: `%s`, first on record %s." % (x.get("report", "?"), (x.get("first_on_record") or x.get("date") or "?")[:10])]
        if not plans:
            out.append("- Plan: none found%s." % (" (%s)" % x["expected"]["missing"] if isinstance(x.get("expected"), dict) and "missing" in x["expected"] else ""))
        for p in plans:
            out.append("- Plan: `%s`, first on record %s." % (p["plan"], (p.get("first_on_record") or "?")[:10]))
        for s in sealed[e]:
            out.append("- Was `%s` on record before the report? %s" % (s["plan"], {"yes": "Yes, in a commit the report was built on.", "no": "Not in a commit the report was built on%s." % (
                ", but earlier on the listed branch" if s.get("earlier_on_the_listed_branch") == "yes" else "")}.get(s.get("built_on"), s.get("built_on", "?"))))
        if b:
            lack = [w for k, w in LACKS if b.get(k) == "no"]
            out.append("- To be banked the day it ends, it lacks %d of 7: %s." % (len(lack), "; ".join(lack) or "nothing"))
        out += ["", "**Statements** (%d). Each quotes the report, and code found the quote." % len(st), ""]
        for r in st:
            where, _ = place(r)
            out.append("- `%s` (%s, %s): %s *%s* %s" % (r["id"][len(e) + 1:], r.get("kind", ""), r.get("strength", "no strength"), one(r["says"]), one(r.get("when")), where))
        if cs:
            out += ["", "**Rules compared with the result** (%d)" % len(cs), "", "| Statement | Rule | Expected | Came | Sealed |", "|---|---|---|---|---|"]
            for r in cs:
                out.append("| `%s` | %s | %s | %s | %s |" % (r["statement"]["record"][len(e) + 1:], one(r["clause"]).replace("|", "/"), one(r.get("expected"), 300).replace("|", "/"),
                                                             came(r).replace("|", "/"), r["sealed"]))
        if ls:
            out += ["", "**Links to other experiments** (%d)" % len(ls), ""]
            for r in ls:
                out.append("- `%s` **%s** `%s`: %s" % (r["from"]["record"], r["relation"], r["to"]["record"], one(r.get("because"))))
        if held[e]:
            out += ["", "**Still disputed, waiting for a person** (%d)" % len(held[e]), ""]
            for r in held[e]:
                out.append("- %s: made as %s. Last objection: %s (`%s`)" % (one(r["tie"]), one(r.get("first_made_as") or r.get("now")),
                                                                           one(r.get("second_objection") or r.get("reasons") or r.get("objection"), 400), r["_list"]))
        return out

    for q in mine:
        on = [x for x in path if x["question"] == q]
        docs = {x["document"] for x in on}
        reached = {}
        for x in on:
            if x["experiment"]:
                reached.setdefault(x["experiment"], (x["how"], x["state"]))
        reports = sorted({ex[d] for d in docs if d in ex} | {r for k in reached for r in reports_for.get(k, [])})
        tied = uses[q]
        notmet = [c for e in reports for c in cmps[e] if c["state"] != "scored" or c.get("match") in ("missed", "unclear")]
        v = qs[q]
        out = ["# %s: %s" % (q, one(v["words"])), "", stamp + " It says what is on record, and never that the question is answered.", "",
               "- Group: %s. Needs first: %s. Needed by: %s." % (mine[q], ", ".join(v["needs"]) or "nothing", ", ".join(needed[q]) or "nothing"),
               "- On its path: %d documents, and %d experiments with a report: %s." % (len(docs), len(reports), ", ".join(reports) or "none"),
               "- Planned and not run, on its path: %s." % (", ".join(sorted(k for k, s in reached.items() if s[1] == "planned, not run")) or "none"), "",
               "## Tied to it (%d)" % len(tied), "",
               "A tie says a statement bears on the question, in a role. Three readers made it; most were made without the report in front of them, so a tie is where to read, not a finding.", ""]
        for role in ROLES:
            these = [u for u in tied if u["role"] == role]
            if these:
                out += ["### %s (%d)" % (role, len(these)), ""]
                for u in sorted(these, key=lambda u: u["statement"]["record"]):
                    s = recs.get(u["statement"]["record"], {})
                    where, how = place(s)
                    out.append("- `%s`: %s *%s* %s, %s.  \n  Tied because: %s" % (u["statement"]["record"], one(s.get("says")), one(s.get("when")), where, s.get("strength", "no strength"), one(u.get("why"))))
                out.append("")
        if held[q]:
            out += ["## Ties to it still disputed (%d)" % len(held[q]), "", "Each was read against the report more than once and the readers still disagree. A person settles it.", ""]
            for r in held[q]:
                out.append("- `%s`, made as %s. Last objection: %s (`%s`)" % (one(r["tie"].split(" | ")[-1]), one(r.get("first_made_as")),
                                                                          one(r.get("second_objection") or r.get("reasons") or r.get("objection"), 400), r["_list"]))
            out.append("")
        out += ["## Rules on its path not met (%d)" % len(notmet), ""]
        for c in sorted(notmet, key=lambda c: c["id"]):
            out.append("- `%s`, %s: expected %s Came: %s." % (c["statement"]["record"], one(c["clause"]), one(c.get("expected"), 300), came(c)))
        out += ["", "## The experiments on its path", ""]
        for e in reports:
            out += experiment(e) + [""]
        (out_dir / ("%s.md" % q)).write_text("\n".join(out) + "\n", encoding="utf-8")
        scored = [c for e in reports for c in cmps[e] if c["state"] == "scored"]
        data["questions"][q] = {"words": v["words"], "group": mine[q], "needs": v["needs"], "needed_by": needed[q], "documents": sorted(docs), "experiments": reports,
                                "ties": [u["id"] for u in tied], "waiting": len(held[q])}
        index.append("| [%s](%s.md) | %s | %s | %d | %s | %d, %d, %d, %d | %d |" % (
            q, q, one(v["words"], 80).replace("|", "/"), ", ".join(v["needs"]) or "nothing", len(reports),
            ", ".join("%d %s" % (sum(u["role"] == r for u in tied), r) for r in ROLES if any(u["role"] == r for u in tied)) or "none",
            sum(c.get("match") == "met" for c in scored), sum(c.get("match") == "missed" for c in scored), sum(c.get("match") == "unclear" for c in scored),
            sum(c["state"] != "scored" for e in reports for c in cmps[e]), len(held[q]) + sum(len(held[e]) for e in reports)))
    head = ["# %s, question by question" % group, "", stamp, "",
            "One file for each question, in the order the plan needs them. Each holds everything on record for it.", "",
            "| Question | Words | Needs first | Experiments | Tied to it | Rules met, missed, unclear, not scored | Waiting for a person |", "|---|---|---|---:|---|---|---:|"]
    (out_dir / "index.md").write_text("\n".join(head + index) + "\n", encoding="utf-8")
    (folder / "brief" / ("%s.json" % group)).write_text(json.dumps(data, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print("%d questions, %d experiments, %d ties, %d still disputed" % (len(data["questions"]), len(data["experiments"]),
                                                                      sum(len(v["ties"]) for v in data["questions"].values()), len({id(r) for h in held.values() for r in h})))
    return 0


if __name__ == "__main__":
    sys.exit(main())
