#!/usr/bin/env python3
"""Make a harvest's working state again from its log. No call is made, and nothing is paid.

    replay.py NAME...

flow.py keeps a run's working state in runs/NAME/progress.sqlite. page.py reads it, and so do flow.py status and decide.
That file is not in the repository. A clone has none, and a run made on a machine that is gone has none anywhere. The log
is in the repository, and it holds the answer to every call.

This runs flow.py's own steps again, in a folder of its own, and gives each call the answer the log holds for it.
- An answer is given back only to the call it answered: the same part, step and model, and a prompt with the same digest.
  The log keeps that digest. For a call answered by a workflow agent the effort and the shape of the answer are held to
  as well. A call that is not in the log stops its part, and the replay fails.
- A call the log says was skipped, because no other maker was asked, is skipped again.
- The decisions in the log are made again, in their order.
- Each step is dated from the log and not from the clock: it carries the time of the last answer before it.

Then it checks what came out, by code:
- the run's report is the report.json in the repository, byte for byte, as flow.py wrote it when the run ended;
- every statement a decision kept is the record in the store, byte for byte;
- every step's date is inside the run's own time.
Only then is progress.sqlite put in the run's folder. The log, the plan and the store are not written.

It needs what the run needed: the source repository where flow.py looks for it, at the commit that was read, and the
flow.py the run was made with. The plan keeps that file's digest, and a run made with another flow.py is refused: its
prompts would not be the prompts that were answered.

What is weak. The answers are the log's, so this shows that the log and the code give the store's records. It does not
show that a model would answer the same way again. The times are the log's times of answers, not the times the steps
were first saved. A planted mistake is judged again from the log, and nothing in the repository says what the first
run found for it, so that part is not checked against anything.
"""
import argparse, collections, hashlib, json, sqlite3, sys, tempfile, threading
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import flow, wf
import langgraph.pregel._checkpoint as saved
from langgraph.types import Command

RUNS = HERE / "runs"
AT = [None]                                 # the log's time for the step under way
AGAIN = (402, 408, 429, 500, 502, 503, 504, 529, 401, 403)      # flow.ask() asks again after these, at once or when the run is carried on


class Clock(datetime):
    """The time a checkpoint is given: the log's, while a run is made again."""

    @classmethod
    def now(cls, tz=None):
        return datetime.strptime(AT[0], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc) if AT[0] else datetime.now(tz)


def here(path):
    """A plan keeps its store as a path on the machine that ran it. Here it is the same folder of this repository."""
    f = Path(path)
    if f.is_dir():
        return f
    parts = f.parts
    if "fields" not in parts:
        raise SystemExit("can't find %s in this repository" % path)
    return HERE.parent.joinpath(*parts[parts.index("fields"):])


def final(e):
    """Did flow.ask() or wf.ask() return on this line of the log, or ask again."""
    if "answer" in e:
        return True
    why = e.get("why") or ""
    return why.startswith("no answer from a workflow agent") or (why.startswith("HTTP ") and why[5:].isdigit() and int(why[5:]) not in AGAIN)


def answers(events):
    """What the log holds: {(part, step, model, digest of the prompt): [(the line a call ended on, the line it began on)]}, and the calls skipped."""
    began, out, skipped = {}, collections.defaultdict(list), set()
    for e in events:
        if e["event"] == "start":
            began[e["call"]] = e
        elif e["event"] == "skipped":
            skipped.add(e["call"])
        elif e["event"] == "end" and e["call"] in began and final(e):
            s = began[e["call"]]
            out[(s["row"], s["step"], s["model"], s["prompt"])].append((e, s))
    return out, skipped


def asker(given, skipped, used):
    """flow.ask(), answered from the log."""
    lock = threading.Lock()

    def ask(log, row, step, model, system, user, shape=None):
        key = wf.key_of(model, system, user, shape)
        if not model[0].startswith("claude-") and key in skipped:
            with lock:
                used["skipped"].add(key)
            return None
        k = (row, step, model[0], hashlib.sha256((system + "\0" + user).encode()).hexdigest())
        with lock:
            got, n = given.get(k), used["asked"][k]
            if not got:
                raise flow.Stop("not in the log: %s, %s, asked of %s" % (row, step, model[0]))
            by_workflow = got[0][1].get("by") == "workflow"
            if by_workflow and got[0][1]["call"] != key:
                raise flow.Stop("in the log at another effort or shape of answer: %s, %s" % (row, step))
            if n >= len(got) and not by_workflow:       # a workflow's answer is kept under its question, and given again
                raise flow.Stop("asked more often than the log holds: %s, %s" % (row, step))
            e = got[min(n, len(got) - 1)][0]
            used["asked"][k] += 1
            AT[0] = e["at"]
        return wf.obj(e.get("answer"))
    return ask


def replay(src, root):
    """Make the run in the folder src again under root/runs. Returns what it found, or raises SystemExit with what went wrong."""
    name, d = src.name, root / "runs" / src.name
    p = json.loads((src / "plan.json").read_text(encoding="utf-8"))
    code = hashlib.sha256((HERE / "flow.py").read_bytes()).hexdigest()
    if p.get("flow") != code:
        raise SystemExit("%s was made with another flow.py (%s, and this one is %s): check that version out to make it again" % (name, str(p.get("flow"))[:12], code[:12]))
    if p.get("from") and not (root / "runs" / p["from"] / "progress.sqlite").exists():
        replay(src.parent / p["from"], root)                    # a run that starts from another needs that one's state first
    events = [json.loads(x) for x in (src / "attempts.jsonl").read_text(encoding="utf-8").splitlines()]
    if not events:
        raise SystemExit("%s has an empty log" % name)
    d.mkdir(parents=True)
    (d / "attempts.jsonl").write_bytes((src / "attempts.jsonl").read_bytes())
    (d / "plan.json").write_text(json.dumps({**p, "store": str(here(p["store"])), "at_once": 1}, indent=1) + "\n", encoding="utf-8")   # one part at a time, so each step has one time
    given, skipped = answers(events)
    used = {"asked": collections.Counter(), "skipped": set()}
    old, clock, AT[0] = flow.ask, saved.datetime, events[0]["at"]
    flow.ask, saved.datetime = asker(given, skipped, used), Clock
    try:
        with wf.all_on(p.get("by", {}).get("claude_model")):
            said = wf.quiet(flow.run, argparse.Namespace(name=name, store=None, only=None, again=None), d)
            bad = [x.strip() for x in said.split("\n\n")[0].splitlines() if " stopped: " in x or " error: " in x]
            if bad:                                 # a part that stopped is not at its decision: nothing more is made of this run
                raise SystemExit("%s can't be made again from its log:\n  %s" % (name, "\n  ".join(bad[:20])))
            ran = (d / "report.json").read_bytes()
            app = flow.graph(flow.Log(d, p["cap"]), d, flow.opened(d))
            made = [e for e in events if e["event"] == "decision"]
            for e in made:
                AT[0] = e["at"]
                app.invoke(Command(resume=e["decision"]), flow.conf(e["row"]))
    finally:
        flow.ask, saved.datetime, AT[0] = old, clock, None
    if not (src / "report.json").exists() or ran != (src / "report.json").read_bytes():
        raise SystemExit("%s: made again, its report is not the report.json in the repository" % name)
    store = here(p["store"]) / "records"
    kept = sorted((d / "kept").glob("*.json")) if (d / "kept").exists() else []
    odd = [f.stem for f in kept if not (store / f.name).exists() or (store / f.name).read_bytes() != f.read_bytes()]
    want = {i for e in made for i in e["decision"]["keep"]}
    if odd or {f.stem for f in kept} != want:
        raise SystemExit("%s: made again, what it keeps is not what the store holds: %s" % (name, ", ".join(odd[:10]) or "the decisions name %d and %d were kept" % (len(want), len(kept))))
    first, last = min(e["at"] for e in events), max(e["at"] for e in events)
    stamp = lambda t: datetime.fromisoformat(t).strftime("%Y-%m-%dT%H:%M:%SZ")
    threads = [x[0] for x in p["parts"]] + [target + "+" + kind for i, target, kind in p.get("planted", [])]
    late = [i for i in threads for c in app.get_state_history(flow.conf(i)) if not first <= stamp(c.created_at) <= last]
    if late:
        raise SystemExit("%s: the steps could not be dated from the log: %s" % (name, ", ".join(sorted(set(late))[:10])))
    seen = [target in (app.get_state(flow.conf(target + "+" + kind)).values.get("why") or {}) for i, target, kind in p.get("planted", [])]
    return {"name": name, "folder": d, "calls": sum(len(v) for v in given.values()), "given": sum(min(n, len(given[k])) for k, n in used["asked"].items()),
            "skipped": len(skipped), "skipped_again": len(used["skipped"]), "decisions": len(made), "kept": len(kept), "statements": len(json.loads(ran)),
            "planted": len(seen), "seen": sum(seen)}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("names", nargs="+")
    a = ap.parse_args(argv)
    for name in a.names:
        src = RUNS / name
        if (src / "progress.sqlite").exists():
            print("%s has its working state already. Nothing is done" % name)
            continue
        with tempfile.TemporaryDirectory() as t:
            r = replay(src, Path(t))
            a_, b_ = sqlite3.connect(r["folder"] / "progress.sqlite"), sqlite3.connect(src / "progress.sqlite")
            with b_:
                a_.backup(b_)                   # one whole file, whatever the first still holds beside it
            a_.close(); b_.close()
        print("%s: %d statements, the report as in the repository. %d of the log's %d answers given back, %d of %d skipped calls skipped again" % (
            name, r["statements"], r["given"], r["calls"], r["skipped_again"], r["skipped"]))
        print("  %d decisions made again: %d statements kept, each the store's record byte for byte" % (r["decisions"], r["kept"]))
        print("  planted mistakes seen by the simple check: %d of %d. progress.sqlite is written" % (r["seen"], r["planted"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
