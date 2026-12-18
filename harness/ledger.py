#!/usr/bin/env python3
"""For each question of a repository's plan: what there is on record for it. Code only.

    ledger.py FOLDER [GROUP]        writes FOLDER/ledger.tsv and FOLDER/ledger.md, for the questions up to GROUP

FOLDER is a source's folder under fields/, with what gather.py, survey.py and path.py wrote, and a store.

For each question it counts what leads to it and what has been made of that:

    the experiments on its path, by how path.py reached them and by what state each is in
    the reports among them that have been read, and the statements written from those
    the statements tied to the question by a `use`, by role
    the rules of their plans that a `comparison` scored: met, missed, unclear, and how many were sealed before the result

It says what there is. It never says a question is answered: that is a person's to say, with these rows open.
A count of nought has two meanings, and the columns keep them apart: nothing was found, or nothing has been looked for yet.
"""
import collections, csv, json, re, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from path import reports_of, upto
from store import Store

WAYS = ["names", "linked", "linked+1", "named+1", "ranked"]
STATES = ["run, with a plan", "run, no plan of its name", "planned, not run", "notes only"]
ROLES = ["premise", "test", "limit", "lesson", "background"]


def main(argv=None):
    a = sys.argv[1:] if argv is None else argv
    if len(a) not in (1, 2):
        print(__doc__)
        return 2
    folder, group = Path(a[0]), a[1] if len(a) == 2 else None
    kept = json.loads((folder / "questions.json").read_text(encoding="utf-8"))
    qs, groups = kept["questions"], kept.get("groups", {})
    mine = upto(qs, groups, group) if group else {i: qs[i].get("group", "") for i in qs}
    with (folder / "path.tsv").open(encoding="utf-8", newline="") as h:
        path = list(csv.DictReader(h, delimiter="\t"))
    reports_for, ex = reports_of(folder)
    recs = Store(folder / "store").records
    of = lambda i: max((e for e in ex.values() if i.startswith(e + ".")), key=len, default=None)
    made = collections.Counter(of(i) for i, r in recs.items() if r["type"] == "statement")
    uses, cmps = collections.defaultdict(list), collections.defaultdict(list)
    for r in recs.values():
        if r["type"] == "use":
            m = re.match(r"\S+ \S+ ([^\s:]+):", r["task"])
            if m:
                uses[m.group(1)].append(r)
        elif r["type"] == "comparison":
            cmps[of(r["statement"].get("record", ""))].append(r)
    shared = [x for x in path if not x["question"]]                    # what the group's own links lead to belongs to every question in it
    needed = collections.defaultdict(list)
    for i, v in qs.items():
        for n in v["needs"]:
            needed[n].append(i)
    rows = []
    for q in mine:
        on = [x for x in path if x["question"] == q]
        docs, exps = {x["document"] for x in on}, {}
        for x in on:
            if x["experiment"]:
                exps.setdefault(x["experiment"], (x["how"], x["state"]))
        reports = {ex[d] for d in docs if d in ex} | {r for k in exps for r in reports_for.get(k, [])}
        read = {e for e in reports if made[e]}
        c = [r for e in reports for r in cmps[e]]
        scored = [r for r in c if r["state"] == "scored"]
        rows.append({"question": q, "group": mine[q], "words": qs[q]["words"], "needs": " ".join(qs[q]["needs"]), "needed_by": " ".join(needed[q]),
                     "documents": len(docs), "experiments": len(exps),
                     **{"by " + w: sum(v[0] == w for v in exps.values()) for w in WAYS if w not in ("linked", "linked+1")},
                     **{s: sum(v[1] == s for v in exps.values()) for s in STATES},
                     "reports": len(reports), "reports read": len(read), "statements": sum(made[e] for e in read),
                     "ties": len(uses[q]), **{"as " + r: sum(u["role"] == r for u in uses[q]) for r in ROLES},
                     "rules scored": len(scored), **{m: sum(r.get("match") == m for r in scored) for m in ("met", "missed", "unclear")},
                     "none favoured": sum("match" not in r for r in scored),
                     "sealed before": sum(r["sealed"] == "before" for r in scored), "sealed after": sum(r["sealed"] == "after" for r in scored)})
    with (folder / "ledger.tsv").open("w", encoding="utf-8", newline="") as h:
        w = csv.DictWriter(h, list(rows[0]) if rows else ["question"], delimiter="\t", lineterminator="\n")
        w.writeheader()
        w.writerows(rows)
    looked = {"ties": any(r["type"] == "use" for r in recs.values()), "rules": any(r["type"] == "comparison" for r in recs.values())}
    cell = lambda r, k, on: str(r[k]) if on else "not looked for"
    every = {ex[x["document"]] for x in path if x["question"] in mine and x["document"] in ex} | {r for x in path if x["question"] in mine for r in reports_for.get(x["experiment"], [])}
    out = ["# What there is on record for each question%s" % (", up to %s" % group if group else ""), "",
           "Written by `harness/ledger.py` from `%s` at `%s`. Code only. It says what there is, and never that a question is answered." % (kept["repo"], kept["commit"][:12]), "",
           "%d questions. %d reports of the experiments on their paths, %d of them read, %d statements. Ties to questions: %s. Rules compared with results: %s." % (
               len(rows), len(every), sum(made[e] > 0 for e in every), sum(made[e] for e in every),
               sum(r["ties"] for r in rows) if looked["ties"] else "not looked for yet", sum(r["rules scored"] for r in rows) if looked["rules"] else "not looked for yet"), "",
           "Reached by the group's own links, and so on every question's path: %d documents." % len({x["document"] for x in shared}), "",
           "A rule sealed after its result was read is counted apart: it keeps a finding under a rule set afterwards, and only a run made under that rule can test it.", "",
           "| Question | Needs first | Experiments on its path | Run with a plan | Planned, not run | Reports read | Statements | Tied to it | Rules met, missed, unclear | Sealed before, after |",
           "|---|---|---:|---:|---:|---:|---:|---|---|---:|"]
    for r in rows:
        out.append("| %s: %s | %s | %d | %d | %d | %d of %d | %d | %s | %s | %s |" % (
            r["question"], r["words"].rstrip(".")[:90], r["needs"] or "nothing", r["experiments"], r["run, with a plan"], r["planned, not run"], r["reports read"], r["reports"], r["statements"],
            ", ".join("%d %s" % (r["as " + x], x) for x in ROLES if r["as " + x]) or "none" if looked["ties"] else "not looked for",
            ("%d, %d, %d" % (r["met"], r["missed"], r["unclear"]) + (", and %d with none favoured" % r["none favoured"] if r["none favoured"] else "")) if looked["rules"] else "not looked for",
            "%d, %d" % (r["sealed before"], r["sealed after"]) if looked["rules"] else "not looked for"))
    (folder / "ledger.md").write_text("\n".join(out) + "\n", encoding="utf-8")
    print("%d questions; %d with an experiment on the path, %d with a report read, %d with a statement tied to them" % (
        len(rows), sum(r["experiments"] > 0 for r in rows), sum(r["reports read"] > 0 for r in rows), sum(r["ties"] > 0 for r in rows)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
