#!/usr/bin/env python3
"""Run flow.py, conclude.py, or one of the three tools that tie records, with Claude's calls answered by workflow agents in a
Claude Code session, and not by the paid API.

    wf.py next NAME [--store STORE] [--only EXPERIMENT...] [--again RUN] [--cap DOLLARS] [--seed N] [--claude MODEL] [--no-other-maker]
    wf.py conclude [STUDY...] [--cap DOLLARS]
    wf.py tie TOOL NAME [FOLDER] [GROUP] [--only EXPERIMENT...] [--after RUN...] [--foreign STORE] [--seed N] [--cap DOLLARS] [--claude MODEL] [--no-other-maker]
    wf.py usage NAME

"next" takes the answers the workflows have given, carries flow.py on as far as it goes, and writes one workflow script for the
calls that now wait. Launch the script it names with the Workflow tool, wait until it has finished, and run "next" again, until it
says that nothing is waiting. "conclude" does the same for conclude.py, in the run called "conclusions": name the studies the first
time, and nothing after that. "tie" does the same for uses.py, stakes.py or links.py, named as TOOL: give the folder the first
time, and only the tool and the run's name after that. --only is for stakes.py and links.py, and --after for links.py: each tool
says what it does with them, and keeps them in its plan. "usage" counts the tokens the agents used.

flow.py, conclude.py and the three tools are not changed by this. Only ask() is replaced, so the steps, the prompts, the code checks
and the log are the same.
- A call to Claude is written to runs/NAME/asks/ before anything is sent, with a line in the log, and that part stops there.
- A workflow agent answers it: the agent "study-reader", on the model and at the effort the harness names. It has no tools. Claude
  Code gives it one way to hand its answer back, and nothing to read, search or run with.
- The answer is taken from the workflow's own journal by code. No model carries a prompt or an answer.
- An answer is refused when it came from any other agent, or from one that called anything else. That call is sent again, and
  after three agents that ran and gave nothing usable it counts as unanswered. An agent that never ran, as when a usage limit is
  reached, doesn't count: the call waits for the next round.
- A call to another maker's model is made as before and paid for, under --cap. Its answer is kept, so it is never paid for twice.
  Where that maker's key is not at hand the call is not made: its part waits, and the other parts go on.
- With --claude MODEL every step that asks Claude asks that one model, at the effort and the length the step already has. It is
  given once, when the run is planned, and the plan says so. The steps that go up to a senior model, or across to a third, then
  go to the same model, each still a fresh agent. The other maker's reader is not changed.
- With --no-other-maker no model of another maker is asked anything, and nothing is paid. That is a person's decision about a
  harvest, and the plan keeps it with the day it was given. Each such call is logged as skipped and gives no answer, which
  flow.py already takes as "another maker read 0 statements": no objection is made up, a planted mistake that the simple check
  missed stays missed, and no statement of the run counts as agreed by two makers. Once given it holds for the rest of the run.
  harness/compare.py can give another maker's reader the same statements later.
- A tool that ties records keeps what it always keeps in runs/NAME/: its plan, its log, the answers it could use, what it kept
  and what it refused. The calls, the answers as the agents gave them, and the scripts are kept beside, in runs/NAME/workflow/.
  With --no-other-maker the tool's own plan says the third reader was not asked, and the tool asks two readers and not three.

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
NO_KEY = "waiting for the other maker's key"
NOT_ASKED = "not asked: a person left the other maker's read out of this run, on %s"
OFF = set()                 # the runs, by folder, in which no other maker is asked
UNDER = {}                  # a run's folder -> where its calls, answers and scripts are kept, when that is not the run's folder itself
TOOLS = {"uses": ("JUDGE", "CHECK"), "stakes": ("FIND", "CHECK"), "links": ("JUDGE", "CHECK")}      # the tools that tie records, and the names each gives its Claude readers
STEPS = ("WRITER", "CHECKER", "SENIOR", "CHALLENGER", "THIRD", "LAST")      # the names flow.py gives the Claude model of each step
KNOWN = {m[0]: m for m in (flow.WRITER, flow.OPUS, flow.FABLE, flow.HAIKU)}  # the Claude models flow.py has a price for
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


def has_key(who):
    """Is this maker's key at hand. It is looked for where flow.key() looks, and never read out."""
    name, file = flow.KEYS[who]
    return bool(os.environ.get(name) or ((flow.HOME / file).exists() and (flow.HOME / file).read_text(encoding="utf-8").strip()))


@contextlib.contextmanager
def all_on(name, where=flow, steps=STEPS):
    """While this is open, every step of flow.py that asks Claude asks the one model named. Prices are that model's own.
    Given another module and the names it gives its Claude readers, it does the same there."""
    if name and name not in KNOWN:
        raise SystemExit("--claude takes one of: " + ", ".join(sorted(KNOWN)))
    was = {s: getattr(where, s) for s in steps}
    try:
        for s, m in was.items() if name else ():
            setattr(where, s, (name, KNOWN[name][1], KNOWN[name][2], m[3], m[4]))
        yield
    finally:
        for s, m in was.items():
            setattr(where, s, m)


def home(d):
    """Where a run's calls, answers and scripts are kept: the run's own folder, unless it was given another."""
    return UNDER.get(str(d), d)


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
    run, k = log.path.parent, key_of(model, system, user, shape)
    d = home(run)
    a, q = d / "answers" / (k + ".json"), d / "asks" / (k + ".json")
    with LOCK:
        if a.exists():
            r = read(a)
            if r.get("paid"):
                return r["object"]
            if r.get("skipped"):
                return None
            if not r.get("logged"):
                log.add(event="end", call=k, row=row, step=step, why=r["why"], cost=0.0, model=r["model"], tokens=r["tokens"], answer=r["text"], by=r.get("by"))
                put(a, {**r, "logged": True})
            return obj(r["text"])
    if not model[0].startswith("claude-"):
        if str(run) in OFF:
            with LOCK:
                if not a.exists():                  # said once in the log: this call was not made
                    log.add(event="skipped", call=k, row=row, step=step, model=model[0], why="no other maker is asked in this run")
                    put(a, {"key": k, "skipped": True})
            return None
        if not has_key("openrouter"):
            raise flow.Stop(NO_KEY)                 # nothing is sent and nothing is paid. The part stops, as it does for a workflow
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
    one = getattr(a, "claude", None)
    if (d / "plan.json").exists():
        was = read(d / "plan.json").get("by", {}).get("claude_model")
        if one and one != was:
            raise SystemExit("this run was planned with %s. A run keeps the model it was planned with" % (was or "the model of each step"))
        one = was
        p = read(d / "plan.json")
        if getattr(a, "no_other_maker", False) and not p.get("by", {}).get("others", "").startswith("not asked"):
            p["by"] = p.get("by", {}) | {"others": NOT_ASKED % time.strftime("%Y-%m-%d"),
                                         "differs": p.get("by", {}).get("differs", []) + ["no model of another maker reads the statements: those calls are skipped, and give no answer"]}
            (d / "plan.json").write_text(json.dumps(p, indent=1) + "\n", encoding="utf-8")
        if p.get("by", {}).get("others", "").startswith("not asked"):
            OFF.add(str(d))
    with all_on(one):
        if not (d / "plan.json").exists():
            if not a.store:
                raise SystemExit("a new run needs --store")
            p = flow.planned(a) | {"by": BY | {"claude_code": version()}}
            if one:
                p["by"] = p["by"] | {"claude_model": one, "differs": BY["differs"] + ["every step that asks Claude asks %s: a step that goes up, or across to a third, goes to the same model" % one]}
            if getattr(a, "no_other_maker", False):
                p["by"] = p["by"] | {"others": NOT_ASKED % time.strftime("%Y-%m-%d"),
                                     "differs": p["by"]["differs"] + ["no model of another maker reads the statements: those calls are skipped, and give no answer"]}
                OFF.add(str(d))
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
    held = sum(v for k, v in ends.items() if NO_KEY in k)
    if held:
        print("%d parts wait for the other maker's reader: its key is not at hand (%s, or ~/%s). Those calls are paid for, under --cap."
              % (held, *flow.KEYS["openrouter"]))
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


def tie_(a, root=None, d=None):
    """uses.py, stakes.py or links.py, with its Claude readers answered by a workflow. The tool's run is called again each round,
    and goes as far as the answers it has: it asks nothing twice, and writes to the store only when every reader has answered."""
    if a.tool not in TOOLS:
        raise SystemExit("a tool that ties records is one of: " + ", ".join(sorted(TOOLS)))
    for k, takes in (("only", ("stakes", "links")), ("after", ("links",))):
        if getattr(a, k, None) and a.tool not in takes:                 # said, and not passed by: the tool would do nothing with it
            raise SystemExit("--%s is for %s. %s.py does not take it" % (k, " and ".join(takes), a.tool))
    tool = __import__(a.tool)
    d = d or flow.HERE / "runs" / a.name
    w = UNDER[str(d)] = d / "workflow"
    for x in ("asks", "answers"):
        (w / x).mkdir(parents=True, exist_ok=True)
    took, no = take(w, root)
    plan, one = d / "plan.json", getattr(a, "claude", None)
    if plan.exists():
        by = read(plan).get("by", {})
        if by.get("tool") != a.tool:
            raise SystemExit("the run %s is not a run of %s by workflow" % (a.name, a.tool))
        if one and one != by.get("claude_model"):
            raise SystemExit("this run was planned with %s. A run keeps the model it was planned with" % (by.get("claude_model") or "the model of each reader"))
        one, folder = by.get("claude_model"), Path(read(plan)["folder"])
    elif not a.folder:
        raise SystemExit("a new run needs its folder")
    else:
        folder = Path(a.folder)
    def by_workflow():
        """The tool writes its own plan. That it was read by workflow agents is added to it, once."""
        if not plan.exists():
            return
        p = read(plan)
        if "by" not in p:
            p["by"] = BY | {"claude_code": version(), "tool": a.tool}
            if one:
                p["by"] = p["by"] | {"claude_model": one, "differs": BY["differs"] + ["every reader that is Claude is %s, each a fresh agent" % one]}
        if p.get("others") and p["by"].get("others") != p["others"]:      # the tool's plan keeps a person's decision to leave the other maker out
            p["by"] = p["by"] | {"others": p["others"], "differs": p["by"]["differs"] + ["no reader from another maker is asked: two readers let a tie stand, and not three"]}
        plan.write_text(json.dumps(p, indent=1) + "\n", encoding="utf-8")
    with all_on(one, tool, TOOLS[a.tool]):
        old, flow.ask = flow.ask, ask
        try:
            said = quiet(tool.run, a, d, folder)
        finally:
            flow.ask = old
            by_workflow()
    (w / "last.out").write_text(said, encoding="utf-8")
    print(said.rstrip())
    return tell(w, a.name, took, no, "harness/.venv/bin/python harness/wf.py tie %s %s" % (a.tool, a.name))


def usage(a):
    d = home(flow.HERE / "runs" / a.name)
    d = d / "workflow" if (d / "workflow" / "asks").exists() else d         # a tool that ties records keeps its calls there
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
    q.add_argument("--claude", metavar="MODEL", help="ask this one Claude model at every step that asks Claude: " + ", ".join(sorted(KNOWN)))
    q.add_argument("--no-other-maker", action="store_true", help="ask no model of another maker, and pay nothing. A person's decision, kept in the plan")
    q = sub.add_parser("conclude"); q.add_argument("study", nargs="*"); q.add_argument("--cap", type=float, default=5.0)
    q = sub.add_parser("tie"); q.add_argument("tool", choices=sorted(TOOLS)); q.add_argument("name"); q.add_argument("folder", nargs="?"); q.add_argument("group", nargs="?")
    q.add_argument("--only", nargs="+", help="stakes and links: only these experiments"); q.add_argument("--after", nargs="+", metavar="RUN", help="links: leave out the pairs a reader of these earlier runs was shown")
    q.add_argument("--foreign", help="another field's store, for what is planted"); q.add_argument("--seed", type=int, default=0)
    q.add_argument("--cap", type=float, default=5.0); q.add_argument("--claude", metavar="MODEL", help="ask this one Claude model as every reader that is Claude: " + ", ".join(sorted(KNOWN)))
    q.add_argument("--no-other-maker", action="store_true", help="ask no reader from another maker. A person's decision, kept in the plan")
    q = sub.add_parser("usage"); q.add_argument("name")
    a = ap.parse_args(argv)
    {"next": next_, "conclude": conclude_, "tie": tie_, "usage": usage}[a.what](a)


if __name__ == "__main__":
    main()
