#!/usr/bin/env python3
"""Give another challenger the same statements an earlier run's challenger judged, and planted mistakes, and compare.

    compare.py RUN MODEL_NAME_IN_FLOW TIMES CAP [WORKERS] [--no-plants]       e.g. compare.py lock_trial CHALLENGER 3 1.0
"""
import concurrent.futures as cf, json, random, sys
from pathlib import Path
import flow

PLANTS = "--no-plants" not in sys.argv
A = [a for a in sys.argv[1:] if a != "--no-plants"]
run, name, times, cap, workers = A[0], A[1], int(A[2]), float(A[3]), int(A[4]) if len(A) > 4 else 6
model = getattr(flow, name)
src = flow.HERE / "runs" / run
out = flow.HERE / "runs" / ("%s-vs-%s" % (run, model[0].split("/")[-1]))
out.mkdir(parents=True, exist_ok=True)
plan = json.loads((src / "plan.json").read_text())
S = flow.starts(plan)
for s in S.values():
    s["report"] = flow.show(s["experiment"], s["experiment"]["report"])

# every first challenge of the old run: the statements it was shown, and what was said
raw, jobs = {}, []
for l in (src / "attempts.jsonl").read_text().splitlines():
    e = json.loads(l)
    if e["event"] != "end" or e["why"] != "finished":
        continue
    if e["step"] == "write":
        raw[e["row"]] = json.loads(e["answer"])["statements"]
    if e["step"] == "challenge" and "+" not in e["row"] and e["row"] not in {j[0] for j in jobs}:
        recs = flow.finish(raw[e["row"]], S[e["row"]])[0]
        jobs.append((e["row"], recs, json.loads(e["answer"])["problems"], None))
# planted mistakes, each in a statement the old challenger found nothing at all wrong with
rnd, good = random.Random(7), []
for i, recs, said, _ in jobs:
    good += [(i, recs, r) for r in recs if r["id"] not in {q.get("record") for q in said}]
rnd.shuffle(good)
plants = []
for kind in flow.PLANTS * 2 * PLANTS:
    hit = next((g for g in good if flow.plant(g[2], kind)), None)
    if hit:
        good.remove(hit)
        plants.append((hit[0], [flow.plant(r, kind) if r["id"] == hit[2]["id"] else r for r in hit[1]], kind, hit[2]["id"]))
log = flow.Log(out, cap)


def ask(job):
    i, recs, _, n = job
    try:
        a = flow.ask(log, "%s#%s" % (i, n), "challenge", model, flow.CHALLENGE, flow.challenge_prompt(S[i], recs))
    except flow.Stop as x:          # keep what came back before the limit
        print("  not asked:", i, n, x)
        a = None
    p = (a or {}).get("problems")
    return job, p if isinstance(p, list) else None


with cf.ThreadPoolExecutor(workers) as ex:
    same = list(ex.map(ask, [(i, r, p, n) for i, r, p, _ in jobs for n in range(times)]))
    caught = list(ex.map(ask, [(i, r, k, "plant %s %s" % (k, t)) for i, r, k, t in plants]))
ids = lambda p: {q.get("record") for q in flow.serious(p) if isinstance(q, dict)}
res = {"model": model, "same": [], "plants": []}
for i, recs, old, _ in jobs:
    got = [p for j, p in same if j[0] == i]
    for r in recs:
        res["same"].append({"id": r["id"], "says": r["says"], "kind": r["kind"], "strength": r["strength"], "when": r["when"],
                            "old": [q for q in flow.serious(old) if q.get("record") == r["id"]],
                            "new": [None if p is None else [q for q in flow.serious(p) if isinstance(q, dict) and q.get("record") == r["id"]] for p in got]})
for (j, p) in caught:
    target = j[3].split(" ")[-1]
    res["plants"].append({"kind": j[2], "id": target, "seen": None if p is None else target in ids(p), "others": len(ids(p) - {target}) if p else 0})
(out / "compare.json").write_text(json.dumps(res, indent=1, ensure_ascii=False))
a = res["same"]
n = [sum(bool(x) for x in r["new"]) for r in a]
print(model[0], "statements", len(a), "| old challenger objected to", sum(bool(r["old"]) for r in a))
print("objected to by the new one, each time:", [sum(bool(r["new"][k]) for r in a) for k in range(times)], "no answer", sum(x is None for r in a for x in r["new"]))
print("both, by most of its tries:", sum(bool(r["old"]) and m * 2 > times for r, m in zip(a, n)), "| at least once:", sum(bool(r["old"]) and m > 0 for r, m in zip(a, n)))
print("only the new one, by most:", sum(not r["old"] and m * 2 > times for r, m in zip(a, n)), "| same answer every time:", sum(m in (0, times) for m in n))
print("planted:", sum(x["seen"] is True for x in res["plants"]), "of", len(res["plants"]), [x["kind"] for x in res["plants"] if not x["seen"]])
print("spent $%.4f" % log.spent)
