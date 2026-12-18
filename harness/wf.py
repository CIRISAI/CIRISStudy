#!/usr/bin/env python3
"""Run flow.py or conclude.py with Claude's calls answered by workflow agents in a Claude Code session, and not by the paid API.

    wf.py next NAME [--store STORE] [--only EXPERIMENT...] [--again RUN] [--cap DOLLARS] [--seed N]
    wf.py conclude [STUDY...] [--cap DOLLARS]
    wf.py usage NAME

"next" takes the answers the workflows have given, carries flow.py on as far as it goes, and writes one workflow script for the
calls that now wait. Launch the script it names with the Workflow tool, wait until it has finished, and run "next" again, until it
says that nothing is waiting. "conclude" does the same for conclude.py, in the run called "conclusions": name the studies the first
time, and nothing after that. "usage" counts the tokens the agents used.

flow.py and conclude.py are not changed. Only ask() is replaced, so the steps, the prompts, the code checks and the log are the same.
- A call to Claude is written to runs/NAME/asks/ before anything is sent, with a line in the log, and that part stops there.
- A workflow agent answers it: the agent "study-reader", on the model and at the effort the harness names. It has no tools. Claude
  Code gives it one way to hand its answer back, and nothing to read, search or run with.
- The answer is taken from the workflow's own journal by code. No model carries a prompt or an answer.
- An answer is refused when it came from any other agent, or from one that called anything else. That call is sent again, and
  after three agents that ran and gave nothing usable it counts as unanswered. An agent that never ran, as when a usage limit is
  reached, doesn't count: the call waits for the next round.
- A call to another maker's model is made as before and paid for, under --cap. Its answer is kept, so it is never paid for twice.

Four things differ from a paid call, and the plan of a run says so:
- The harness's instructions come first in the message, and not as a system prompt. The agent is told that only that first block is
  instructions, and that everything after it is data.
- Claude Code adds words of its own that the harness didn't write: that this is a step of a workflow, the folder, the date, and the
  repository's git status with its last commits. It also sets every line of the message in by two spaces.
- No limit can be set on how much an agent writes.
- A call costs no money. It is counted in tokens, against the limits of the plan the session is signed in to.

The agent is defined in .claude/agents/study-reader.md. A session only knows the agents that were there when it started.
"""
import argparse, collections, contextlib, hashlib, io, json, os, re, subprocess, sys, threading, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import flow

AGENT = "study-reader"
ROOT = Path(os.environ.get("CLAUDE_CONFIG_DIR") or Path.home() / ".claude") / "projects"
FILE = 524288               # the Workflow tool takes no script file over this many bytes
BATCH = 440000              # most bytes of calls in one script file
ROUND = 900                 # most calls in one round: one workflow run may start 1,000 agents
SENDS = 3                   # agents that may fail to answer one call before it counts as no answer
STALE = 600                 # seconds after which an agent that began and left no word counts as lost
WAIT = "waiting for a workflow"
HANDS_BACK = ("StructuredOutput", "SubagentHandback")       # how an agent returns its answer. It may call nothing else
BY = {"claude": "a workflow agent in Claude Code, %s, with no tools" % AGENT, "others": "the paid API",
      "differs": ["the instructions come first in the message, not as a system prompt",
                  "Claude Code adds that this is a workflow step, the folder, the date and the git status, and sets each line in by two spaces",
                  "no limit on how much an agent writes", "a call costs no money, and is counted in tokens"]}

paid, LOCK = flow.ask, threading.RLock()


def version():
    """Which Claude Code this is. What an agent is given, and what a journal holds, are its doing and can change with it."""
    try:
        return subprocess.run(["claude", "--version"], capture_output=True, text=True, timeout=20).stdout.strip() or "not known"
    except (OSError, subprocess.SubprocessError):
        return "not known"


def read(p):
    return json.loads(Path(p).read_text(encoding="utf-8"))


def put(p, x):
    t = Path(str(p) + ".part")
    t.write_text(json.dumps(x, ensure_ascii=False), encoding="utf-8")
    t.replace(p)


def key_of(model, system, user, shape):
    """The same question to the same model at the same effort has the same key, so an answer is never asked for twice."""
    return hashlib.sha256(json.dumps([model[0], model[4], system, user, shape], sort_keys=True, ensure_ascii=False).encode()).hexdigest()[:20]


def message(system, user):
    return "<instructions>\n%s\n</instructions>\n\n%s" % (system.strip(), user)


def js(x):
    """JSON that is also a JavaScript literal."""
    return json.dumps(x, ensure_ascii=False).replace("\u2028", "\\u2028").replace("\u2029", "\\u2029")


def obj(text):
    """The JSON object in an answer, as flow.ask() finds it."""
    m = re.search(r"\{.*\}", text or "", re.S)
    try:
        o = json.loads(m.group(0)) if m else None
    except ValueError:
        o = None
    return o if isinstance(o, dict) else None


def ask(log, row, step, model, system, user, shape=None):
    """flow.ask(), with Claude answered by a workflow. It returns the object the model wrote, or stops this part until there is an answer."""
    d, k = log.path.parent, key_of(model, system, user, shape)
    a, q = d / "answers" / (k + ".json"), d / "asks" / (k + ".json")
    with LOCK:
        if a.exists():
            r = read(a)
            if r.get("paid"):
                return r["object"]
            if not r.get("logged"):
                log.add(event="end", call=k, row=row, step=step, why=r["why"], cost=0.0, model=r["model"], tokens=r["tokens"], answer=r["text"], by=r.get("by"))
                put(a, {**r, "logged": True})
            return obj(r["text"])
    if not model[0].startswith("claude-"):
        o = paid(log, row, step, model, system, user, shape)
        if o is not None:
            put(a, {"key": k, "paid": True, "object": o})
        return o
    with LOCK:
        if not q.exists():
            size = len(json.dumps(message(system, user), ensure_ascii=False).encode()) + len(json.dumps(shape))
            if size > BATCH:
                raise flow.Stop("a call of %d bytes is too long for a workflow script" % size)
            log.add(event="start", call=k, row=row, step=step, model=model[0], prompt=hashlib.sha256((system + "\0" + user).encode()).hexdigest(), by="workflow")
            put(q, {"key": k, "row": row, "step": step, "model": model[0], "effort": model[4], "system": system, "user": user, "shape": shape, "lost": []})
        elif len(read(q)["lost"]) >= SENDS:
            why = "no answer from a workflow agent in %d tries" % SENDS
            log.add(event="end", call=k, row=row, step=step, why=why, cost=0.0)
            put(a, {"key": k, "why": why, "text": "", "model": None, "tokens": None, "by": "workflow", "logged": True})
            return None
    raise flow.Stop(WAIT)


def waiting(d):
    return {p.stem: read(p) for p in sorted((d / "asks").glob("*.json")) if not (d / "answers" / p.name).exists()}


def agent_said(path):
    """From one agent's own transcript: the models that answered, the tokens, the tools it called, and how its last turn ended."""
    last, tools, ended = {}, {}, None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        try:
            r = json.loads(line)
        except ValueError:
            continue
        m = r.get("message") or {}
        if r.get("type") != "assistant" or not m.get("usage"):
            continue
        last[m.get("id")] = m["usage"] | {"model": m.get("model")}          # one request can be written down in several lines
        ended = m.get("stop_reason") or ended
        for x in m.get("content") or []:
            if isinstance(x, dict) and x.get("type") == "tool_use":
                tools[x.get("id")] = x.get("name")
    u = list(last.values())
    return {"models": sorted({x["model"] for x in u if x["model"]}), "requests": len(u), "ended": ended, "tools": sorted(tools.values()),
            "new": sum((x.get("input_tokens") or 0) + (x.get("cache_creation_input_tokens") or 0) for x in u),
            "cached": sum(x.get("cache_read_input_tokens") or 0 for x in u), "out": sum(x.get("output_tokens") or 0 for x in u)}


def take(d, root=None):
    """Look through the journals of the workflows that ran since the oldest waiting call, and keep each answer that may be kept.
    Returns how many were kept, and why each of the others was not."""
    wait, n, no = waiting(d), 0, []
    if not wait:
        return 0, no
    since = min((d / "asks" / (k + ".json")).stat().st_mtime for k in wait) - 5
    for j in sorted((root or ROOT).glob("*/*/subagents/workflows/*/journal.jsonl")):      # project, session, workflow run
        if j.stat().st_mtime < since:
            continue
        began, ended = {}, {}
        for line in j.read_text(encoding="utf-8").splitlines():
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if r.get("type") == "started" and r.get("label") and r.get("agentId"):
                began[r["agentId"]] = r["label"].split()[0]
            elif r.get("type") in ("result", "failed") and r.get("agentId"):
                ended[r["agentId"]] = r.get("result")
        for i, k in began.items():
            a, q = d / "answers" / (k + ".json"), d / "asks" / (k + ".json")
            if k not in wait or a.exists():
                continue
            t, meta, v, why, u = j.parent / ("agent-%s.jsonl" % i), j.parent / ("agent-%s.meta.json" % i), ended.get(i), None, None
            if v is None:
                if i not in ended and time.time() - j.stat().st_mtime < STALE:
                    continue                                    # it may still be at work
                if not t.exists() or not agent_said(t)["requests"]:
                    continue                                    # it never ran: a usage limit, or a fault. That isn't the model failing to answer
                why = "the agent gave no answer"
            elif not t.exists() or not meta.exists():
                why = "the agent's own record isn't there to check"
            else:
                u, kind = agent_said(t), read(meta).get("agentType")
                other = [x for x in u["tools"] if x not in HANDS_BACK]
                if kind != AGENT:
                    why = "it was answered by the agent %s, not %s" % (kind, AGENT)
                elif other:
                    why = "the agent called a tool: %s" % ", ".join(other)
            if why:
                ask_ = read(q)
                if i not in ask_["lost"]:                       # each agent's failure is told once
                    put(q, {**ask_, "lost": ask_["lost"] + [i]})
                    no.append((k, wait[k]["step"], wait[k]["row"], why))
                continue
            put(a, {"key": k, "why": "finished" if u["ended"] in (None, "end_turn", "tool_use", "stop_sequence") else "cut short: %s" % u["ended"],
                    "text": v if isinstance(v, str) else json.dumps(v, ensure_ascii=False), "model": ", ".join(u["models"]) or None,
                    "tokens": [u["new"] + u["cached"], u["out"]], "usage": u, "by": "workflow %s, agent %s" % (j.parent.name, i)})
            n += 1
    return n, [x for x in no if not (d / "answers" / (x[0] + ".json")).exists()]


ONE = """export const meta = {
  name: 'study-round',
  description: 'Study harness, %s: answer the calls the harness is waiting on, one fresh agent with no tools for each',
  phases: [{ title: 'Answer' }],
}
const ASKS = %s
const out = await parallel(ASKS.map(a => () =>
  agent(a.prompt, { label: a.key + ' ' + a.step + ' ' + a.row, phase: 'Answer', agentType: '%s', model: a.model, effort: a.effort, ...(a.shape ? { schema: a.shape } : {}) })
    .then(r => (r == null ? { key: a.key, error: 'no answer' } : null), e => ({ key: a.key, error: String((e && e.message) || e).slice(0, 300) }))))
return { asked: ASKS.length, failed: out.filter(Boolean) }
"""

MANY = """export const meta = {
  name: 'study-round',
  description: 'Study harness, %s: answer the calls the harness is waiting on, one fresh agent with no tools for each',
  phases: [{ title: 'Answer' }],
}
const FILES = %s
const out = await parallel(FILES.map(f => () =>
  workflow({ scriptPath: f }).then(r => r, e => ({ asked: 0, failed: [{ file: f, error: String((e && e.message) || e).slice(0, 300) }] }))))
const all = out.filter(Boolean)
return { asked: all.reduce((n, x) => n + x.asked, 0), failed: all.flatMap(x => x.failed) }
"""


def scripts(d, name):
    """Write the script for the next round. Returns its path and how many calls it holds, or None when nothing waits."""
    w = list(waiting(d).values())[:ROUND]
    if not w:
        return None, 0
    out = d / "rounds"
    out.mkdir(exist_ok=True)
    n = 1 + max([int(p.name[:3]) for p in out.glob("[0-9][0-9][0-9]*.js")] or [0])
    batches, size = [[]], 0
    for x in w:
        c = {"key": x["key"], "row": x["row"], "step": x["step"], "model": x["model"], "effort": x["effort"], "prompt": message(x["system"], x["user"]), "shape": x["shape"]}
        b = len(json.dumps(c, ensure_ascii=False).encode()) + 2
        if batches[-1] and size + b > BATCH:
            batches.append([])
            size = 0
        batches[-1].append(c)
        size += b
    what = "%s round %d" % (re.sub(r"[^A-Za-z0-9_.-]", "_", name), n)
    one = lambda b: ONE % (what, js(b), AGENT)
    top = out / ("%03d.js" % n)
    if len(batches) == 1:
        top.write_text(one(batches[0]), encoding="utf-8")
    else:
        files = []
        for k, b in enumerate(batches):
            files.append(out / ("%03d-%03d.js" % (n, k + 1)))
            files[-1].write_text(one(b), encoding="utf-8")
        top.write_text(MANY % (what, js([str(f) for f in files])), encoding="utf-8")
    big = [p for p in out.glob("%03d*.js" % n) if p.stat().st_size > FILE]
    if big:
        raise SystemExit("a script came out too long for the Workflow tool: %s" % big[0])
    return top, len(w)


def tell(d, name, took, no, again):
    for k, step, row, why in no:
        print("refused: %s of %s (%s): %s" % (step, row, k, why))
    left = len(waiting(d))
    top, n = scripts(d, name)
    print("%d answers taken. %d calls wait for a workflow." % (took, left))
    if not top:
        print("Nothing is waiting: this has gone as far as it can.")
        return 0
    print("Launch this with the Workflow tool, as scriptPath:\n  %s\nIt holds %d calls. When it has finished, run this again:\n  %s" % (top, n, again))
    if left > n:
        print("%d more calls wait for the round after." % (left - n))
    return n


def quiet(f, *a):
    """Run it and return what it printed. A long run prints a line for each part, every round."""
    with contextlib.redirect_stdout(io.StringIO()) as o:
        f(*a)
    return o.getvalue()


def next_(a, root=None, d=None):
    d = d or flow.HERE / "runs" / a.name
    for x in ("asks", "answers"):
        (d / x).mkdir(parents=True, exist_ok=True)
    took, no = take(d, root)
    if not (d / "plan.json").exists():
        if not a.store:
            raise SystemExit("a new run needs --store")
        p = flow.planned(a) | {"by": BY | {"claude_code": version()}}
        if a.again:
            p["from"] = a.again
        (d / "plan.json").write_text(json.dumps(p, indent=1) + "\n", encoding="utf-8")
    old, flow.ask = flow.ask, ask
    try:
        said = quiet(flow.run, a, d)
    finally:
        flow.ask = old
    (d / "last.out").write_text(said, encoding="utf-8")
    ends = collections.Counter(m.group(1) for m in (re.search(r" (already done|sorted|plant|refused by the checker|None|error: \w+|stopped: .{0,70})", x)
                                                   for x in said.split("\n\n")[0].splitlines()) if m)
    print("parts: " + ", ".join("%d %s" % (n, k) for k, n in ends.most_common()))
    n = tell(d, a.name, took, no, "harness/.venv/bin/python harness/wf.py next %s" % a.name)
    if not n:
        print(said.split("\n\n", 1)[-1].rstrip())
    return n


def conclude_(a, root=None, d=None):
    import conclude
    d = d or flow.HERE / "runs" / "conclusions"
    for x in ("asks", "answers"):
        (d / x).mkdir(parents=True, exist_ok=True)
    took, no = take(d, root)
    spent, w = flow.Log(d, 0).spent, d / "series.json"
    if w.exists():
        s = read(w)
        if a.study and sorted(a.study) != sorted(s["studies"]):
            raise SystemExit("conclusions are still being drawn for: %s. Run it with no study named to go on" % ", ".join(s["studies"]))
    elif not a.study:
        raise SystemExit("name the studies to conclude")
    else:
        s = {"studies": a.study, "done": [], "cap": a.cap, "from": spent}
    todo = [i for i in s["studies"] if i not in s["done"]]
    before = read(conclude.OUT) if conclude.OUT.exists() else {}
    old, argv, here, flow.ask, flow.HERE = flow.ask, sys.argv, flow.HERE, ask, d.parent.parent          # conclude.py works in HERE/runs/conclusions
    try:
        sys.argv = ["conclude.py", "run", *todo, "--cap", "%.4f" % max(0.0, s["cap"] - (spent - s["from"]))]
        said = quiet(conclude.main) if todo else ""
    finally:
        flow.ask, sys.argv, flow.HERE = old, argv, here
    after = read(conclude.OUT) if conclude.OUT.exists() else {}
    s["done"] += [i for i in todo if after.get(i) != before.get(i)]            # a conclusion that is drawn is not opened again
    put(w, s)
    print(said.rstrip())
    n = tell(d, "conclusions", took, no, "harness/.venv/bin/python harness/wf.py conclude")
    if not n:
        w.unlink()
    return n


def usage(a):
    d = flow.HERE / "runs" / a.name
    by, asks = collections.defaultdict(collections.Counter), {p.stem: read(p) for p in (d / "asks").glob("*.json")}
    for p in sorted((d / "answers").glob("*.json")):
        r = read(p)
        if not r.get("usage"):
            continue
        q, u = asks[p.stem], r["usage"]
        by[(q["step"], q["model"])].update(calls=1, requests=u["requests"], new=u["new"], cached=u["cached"], out=u["out"],
                                           other=sum(m != q["model"] for m in u["models"]), text=int(len(message(q["system"], q["user"])) / 3.6 * 1.25))
    line = "%-11s %-20s %6s %10s %10s %9s %11s %6s"
    print(line % ("step", "model", "calls", "in, new", "in, cached", "out", "text alone", "other"))
    for k, c in sorted(by.items()) + [(("all", ""), sum(by.values(), collections.Counter()))]:
        print(line % (*k, c["calls"], c["new"], c["cached"], c["out"], c["text"], c["other"]))
    print('"text alone" is a guess at the tokens of the prompts themselves. "other" counts answers that came from another model than the one asked.')


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="what", required=True)
    q = sub.add_parser("next"); q.add_argument("name"); q.add_argument("--store"); q.add_argument("--only", nargs="+"); q.add_argument("--again")
    q.add_argument("--cap", type=float, default=5.0); q.add_argument("--seed", type=int, default=20261216); q.add_argument("--at-once", type=int, default=flow.AT_ONCE)
    q = sub.add_parser("conclude"); q.add_argument("study", nargs="*"); q.add_argument("--cap", type=float, default=5.0)
    q = sub.add_parser("usage"); q.add_argument("name")
    a = ap.parse_args(argv)
    {"next": next_, "conclude": conclude_, "usage": usage}[a.what](a)


if __name__ == "__main__":
    main()
