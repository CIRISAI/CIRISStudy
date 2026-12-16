#!/usr/bin/env python3
"""Run the whole workflow with stand-ins for the models. No network and no money.  Run: .venv/bin/python test.py"""
import argparse, contextlib, io, json, sys, tempfile, uuid
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import flow

bad = 0


def say(ok, what):
    global bad
    bad += not ok
    print(("ok    " if ok else "WRONG ") + what)


def good(row):
    nums = " ".join(str(row.get(k, "")) for k in ("answer", "conditions", "figures", "pattern")) + " " + " ".join(
        o["what_happened"] for o in row.get("occurrences", []))
    return [{"type": "statement", "id": "lesson", "kind": "lesson", "says": nums or "x", "about": {"what": "method", "name": "x"},
             "when": "x", "strength": "measured", "grounds": [],
             "lesson": {"spot": {"missing": "x"}, "fix": {"missing": "x"}, "refuses": {"missing": "x"}}}]


class Fake:
    def __init__(self):
        self.calls, self.crash = [], set()

    def __call__(self, log, row, step, model, system, user):
        log.hold(0.01)
        self.calls.append((row, step))
        log.settle(0.01, 0.01)
        call = uuid.uuid4().hex
        log.add(event="start", call=call, row=row, step=step)
        if (row, step) in self.crash:
            self.crash.discard((row, step))
            raise RuntimeError("the power went out")
        log.add(event="end", call=call, row=row, step=step, cost=0.01)
        n = self.calls.count((row, step))
        if step == "write":
            asked = json.loads(user.split("<row>\n")[1].split("\n</row>")[0])
            if row == self.stubborn:
                return {"records": [{"type": "statement"}]}
            return None if row == self.slow and n == 1 else {"records": good(asked)}
        if step == "challenge":
            return {"problems": [{"record": "x", "kind": "wrong", "what": "x"}] if "+" in row or row == self.disputed else []}
        return {"sides": [{"what": "x", "for": "x", "against": "x"}]}


def go(f, *a):
    with contextlib.redirect_stdout(io.StringIO()) as o:
        f(*a)
    return o.getvalue()


with tempfile.TemporaryDirectory() as t:
    d = Path(t) / "r"
    a = argparse.Namespace(rows=20, cap=5.0, seed=1)
    fake = flow.ask = Fake()
    fake.stubborn = fake.slow = fake.disputed = None
    # learn which rows will be drawn, by letting the limit stop everything
    go(flow.run, argparse.Namespace(rows=20, cap=0.0, seed=1), d)
    p = json.loads((d / "plan.json").read_text())
    say(len(p["rows"]) == 20 and not fake.calls, "with a limit of nothing, 20 rows are planned and no call is made")
    p["cap"] = 5.0
    (d / "plan.json").write_text(json.dumps(p))
    free = [i for _, i in p["rows"] if i not in p["planted_in"]]
    fake.stubborn, fake.slow, fake.disputed, crash = free[:4]
    fake.crash = {(crash, "challenge")}
    go(flow.run, a, d)
    out = go(flow.run, a, d)
    rep = {r["row"]: r for r in json.loads((d / "report.json").read_text())}
    say(rep[fake.stubborn]["pile"] == "refused by the checker" and fake.calls.count((fake.stubborn, "write")) == 3, "a row the checker keeps refusing stops after three tries")
    say((fake.stubborn, "challenge") not in fake.calls, "a refused row is never sent on")
    say(rep[fake.slow]["pile"] == "agreed" and rep[fake.slow]["tries"] == 2, "a row that failed once is tried again")
    say(rep[fake.disputed]["pile"] == "disputed" and rep[fake.disputed]["sides"], "a disputed row gets both sides set out")
    say(rep[crash]["pile"] == "agreed" and fake.calls.count((crash, "write")) == 1, "after a crash it carries on from the last step, and doesn't pay for the writing twice")
    say("calls that never came back: 1" in out, "the call that died is still counted")
    say(sum("+" in r for r, _ in fake.calls) == 4 and out.count("1 problems raised") == 4, "four planted mistakes are sent, and what was said about them is shown")
    say(not (d / "kept").exists(), "nothing is kept before a person decides")
    dec = Path(t) / "d.json"
    dec.write_text(json.dumps({free[5]: {"keep": True}, fake.disputed: {"keep": False, "why": "x"}}))
    go(flow.decide, argparse.Namespace(decisions=dec), d)
    kept = list((d / "kept").glob("*.json"))
    say(len(kept) == 1 and all(x[0] == "holds" for x in flow.study.check(d / "kept").values()), "only what was accepted is kept, and it passes the checker")
    say("isn't waiting" in go(flow.decide, argparse.Namespace(decisions=dec), d), "a decision can't be made twice")

row = {"answer": "It moved 42,998 prompts, 0.35 of them", "id": "Z"}
s = {"row": row, "id": "Z-1", "table": "agent", "place": {"place": {"repo": "a/b", "commit": "0" * 40, "path": "x"}}}
r = good({"answer": "It moved 42998 prompts"})
say(flow.faults(r, s)[1] == ["numbers in the row and in no record: 0.35"], "a number left out is caught, and 42,998 matches 42998")
say(any("strength_does_not_fit_kind" in x for x in flow.faults([{**good(row)[0], "strength": "proved"}], s)[1]), "a lesson called proved is refused")
base = flow.finish(good(row), s)
say(all(flow.plant(base, k) != base for k in flow.PLANTS), "every planted mistake changes something")
with tempfile.TemporaryDirectory() as t:
    log = flow.Log(Path(t), 1.0)
    log.hold(0.9)
    try:
        log.hold(0.2); ok = False
    except flow.Stop:
        ok = True
    say(ok, "a call that could pass the limit is never made")
print("\n%s" % ("everything passed" if not bad else "%d WRONG" % bad))
sys.exit(1 if bad else 0)
