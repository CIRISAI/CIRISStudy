#!/usr/bin/env python3
"""Run flow.py with Claude's calls sent as Message Batches, at half the price of a direct call.

    batch.py run NAME [--store STORE] [--only EXPERIMENT...] [--again RUN] [--cap DOLLARS] [--seed N]
                      [--every SECONDS] [--direct-under N] [--resend]
    batch.py usage NAME

"run" carries flow.py on as far as it goes, sends the calls that now wait as one batch, waits for it, takes the answers and goes
round again, until nothing waits. Anthropic answers most batches within the hour and every batch within a day, so a harvest that
takes minutes when every call is direct can take hours this way. Stop it at any time and run it again: a batch that was sent is
waited for, and is never sent twice. "usage" says what each batch held, how long it took and what it cost.

flow.py is not changed. Only ask() is replaced, so the steps, the prompts, the code checks and the log are the same.
- A request in a batch is the request a direct call makes: the same model, effort, limit, instructions, text and shape of answer.
  One thing differs. A batch may not name a model to hand a declined call to, so a call that is declined is made again directly.
- A call is written to runs/NAME/asks/ when its part reaches it, and that part stops there. It has a line in the log before its
  batch is sent, and one after with what it cost.
- The most a batch can cost is counted against --cap before it is sent. What doesn't fit waits for the round after.
- A call that fails or runs out of time in a batch is sent again, three times at most. After that it counts as unanswered.
- A call to another maker's model is made as before, at once and at the full price. Its answer is kept, so it is never paid for twice.
- --direct-under N: when fewer than N calls wait, they are made directly, at the full price, to save the wait.

Two things are not done here.
- The report is not cached between calls. Anthropic keeps its cache apart for each model, effort, set of instructions and shape of
  answer, and a harvest's steps differ in those. Counted over the ten harvests run before this was written, with the prompts as
  they are, it would have saved at most 2% of what Claude cost in batches.
- conclude.py is not run this way.

If a run stops in the seconds between Anthropic taking a batch and its id reaching the disk, that batch is paid for and its
answers are lost to the run. The next run says so and stops, and goes on with --resend.
"""
import argparse, collections, contextlib, hashlib, io, json, re, sys, threading, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import flow

HALF = 0.5                  # a batch costs half of a direct call, for every token
SENDS = 3                   # times one call may be sent before it counts as unanswered
MOST = 10000                # calls in one batch. Anthropic takes 100,000
BYTES = 200_000_000         # bytes of calls in one batch. Anthropic takes 256 MB
WAIT = "waiting for a batch"
BY = {"claude": "Message Batches at Anthropic, at half the price of a direct call", "others": "a direct call",
      "differs": ["a batch may not name a model to hand a declined call to, so a declined call is made again directly"]}

paid, LOCK = flow.ask, threading.RLock()
CLIENT = None               # a test puts a stand-in here
NOW = set()                 # the calls to make directly in this pass


def client():
    """Anthropic's client, with the key kept for Study."""
    if CLIENT is not None:
        return CLIENT
    import anthropic
    return anthropic.Anthropic(api_key=flow.key("anthropic"), max_retries=2, timeout=600)


def sdk():
    """Which version of Anthropic's library sends the batches. What a batch takes can change with it."""
    try:
        import anthropic
        return anthropic.__version__
    except Exception:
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


def obj(text):
    """The JSON object in an answer, as flow.ask() finds it."""
    m = re.search(r"\{.*\}", text or "", re.S)
    try:
        o = json.loads(m.group(0)) if m else None
    except ValueError:
        o = None
    return o if isinstance(o, dict) else None


def ask(log, row, step, model, system, user, shape=None):
    """flow.ask(), with Claude answered through a batch. It returns the object the model wrote, or stops this part until there is an answer."""
    d, k = log.path.parent, key_of(model, system, user, shape)
    a, q = d / "answers" / (k + ".json"), d / "asks" / (k + ".json")
    with LOCK:
        r = read(a) if a.exists() else None
    if r and "object" in r:                 # it was made directly
        return r["object"]
    if r and not r.get("declined"):
        return obj(r["text"])
    if r or k in NOW or not model[0].startswith("claude-"):
        o = paid(log, row, step, model, system, user, shape)
        put(a, {"key": k, "object": o})
        return o
    with LOCK:
        if not q.exists():
            put(q, {"key": k, "row": row, "step": step, "model": list(model), "system": system, "user": user, "shape": shape, "sends": 0})
    raise flow.Stop(WAIT)


def waiting(d):
    return {p.stem: read(p) for p in sorted((d / "asks").glob("*.json")) if not (d / "answers" / p.name).exists()}


def batches(d):
    return [read(p) for p in sorted((d / "batches").glob("[0-9]*.json"))]


def request(q):
    """What flow.claude() sends for a direct call, without the model to hand a declined call to: a batch may not name one."""
    name, pin, pout, most_out, effort = q["model"]
    out = {"effort": effort, **({"format": {"type": "json_schema", "schema": q["shape"]}} if q["shape"] else {})}
    return {"custom_id": q["key"], "params": {"model": name, "max_tokens": most_out, "system": q["system"],
                                              "messages": [{"role": "user", "content": q["user"]}], "output_config": out}}


def most(q):
    """The most one call can cost in a batch, counted as flow.ask() counts it."""
    name, pin, pout, most_out, effort = q["model"]
    return HALF * (1.25 * len(q["system"] + q["user"]) / 2.5 * pin / 1e6 + most_out * pout / 1e6)


def call_of(q):
    return "%s.%d" % (q["key"], q["sends"])


def give_up(d, log, b, why):
    """A batch that didn't go: say so for each of its calls, which wait again."""
    for k in b["keys"]:
        q = read(d / "asks" / (k + ".json"))
        log.add(event="end", call=call_of(q), row=q["row"], step=q["step"], why=why, cost=0.0, by="batch %d" % b["n"])
        if q["sends"] >= SENDS and not (d / "answers" / (k + ".json")).exists():
            put(d / "answers" / (k + ".json"), {"key": k, "text": "", "why": "no answer in %d sends" % SENDS})
    put(d / "batches" / ("%03d.json" % b["n"]), {**b, "failed": why})


def send(d, log):
    """Send the calls that wait, as many as the spending limit allows, as one batch. Returns how many went, and how many still wait."""
    out = {k for b in batches(d) if b["id"] and not b.get("taken") and not b.get("failed") for k in b["keys"]}        # in a batch that is still out
    w = [q for k, q in waiting(d).items() if k not in out]
    if not w:
        return 0, 0
    spent, go, held, size = flow.Log(d, log.cap).spent, [], 0.0, 0
    for q in w:
        m, b = most(q), len(json.dumps(request(q), ensure_ascii=False).encode())
        if spent + held + m > log.cap or len(go) >= MOST or go and size + b > BYTES:
            break
        go, held, size = go + [q], held + m, size + b
    if not go:
        raise SystemExit("the spending limit of $%.2f would be passed: $%.2f is spent, and the next call could cost $%.2f. %d calls wait" % (log.cap, spent, most(w[0]), len(w)))
    n = 1 + max([b["n"] for b in batches(d)] or [0])
    b = {"n": n, "id": None, "keys": [q["key"] for q in go], "most": held, "sent": time.time()}
    put(d / "batches" / ("%03d.json" % n), b)                # on record before anything is sent
    for i, q in enumerate(go):
        go[i] = q = {**q, "sends": q["sends"] + 1}
        put(d / "asks" / (q["key"] + ".json"), q)
        log.add(event="start", call=call_of(q), row=q["row"], step=q["step"], model=q["model"][0],
                prompt=hashlib.sha256((q["system"] + "\0" + q["user"]).encode()).hexdigest(), by="batch %d" % n)
    try:
        got = client().messages.batches.create(requests=[request(q) for q in go])
    except Exception as e:
        why = "%s: %s" % (type(e).__name__, str(e)[:200])
        give_up(d, log, b, "not sent: " + why)
        raise SystemExit("batch %d was not taken: %s\nIf that was a lost connection, Anthropic may have it all the same: look in the Console before running this again." % (n, why))
    put(d / "batches" / ("%03d.json" % n), {**b, "id": got.id})
    log.add(event="batch", n=n, id=got.id, calls=len(go), most=round(held, 4))
    return len(go), len(w) - len(go)


def when(x):
    return x.timestamp() if hasattr(x, "timestamp") else None


def take(d, log):
    """Ask after every batch that is out, and keep the answers of those that have ended. Returns how many answers were kept, and how many batches are still out."""
    kept, out = 0, 0
    for b in batches(d):
        if not b["id"] or b.get("taken") or b.get("failed"):
            continue
        state = client().messages.batches.retrieve(b["id"])
        if state.processing_status != "ended":
            out += 1
            continue
        seen, ends = set(), collections.Counter()
        for r in client().messages.batches.results(b["id"]):
            k = r.custom_id
            if k not in b["keys"] or k in seen:
                continue
            seen.add(k)
            q, a = read(d / "asks" / (k + ".json")), d / "answers" / (k + ".json")
            name, pin, pout, most_out, effort = q["model"]
            line = dict(event="end", call=call_of(q), row=q["row"], step=q["step"], by="batch %d" % b["n"])
            if r.result.type != "succeeded":
                e = getattr(getattr(getattr(r.result, "error", None), "error", None), "type", None)
                why = "%s%s" % (r.result.type, ": %s" % e if e else "")
                log.add(**line, why=why, cost=0.0)
                ends[r.result.type] += 1
                if q["sends"] >= SENDS:
                    put(a, {"key": k, "text": "", "why": "no answer in %d sends" % SENDS})
                continue
            m = r.result.message
            u = m.usage
            t_in = u.input_tokens + (getattr(u, "cache_creation_input_tokens", 0) or 0) + (getattr(u, "cache_read_input_tokens", 0) or 0)
            cost = HALF * (t_in * pin + u.output_tokens * pout) / 1e6
            text = "".join(x.text for x in m.content if x.type == "text")
            if m.stop_reason == "refusal":
                log.add(**line, why="declined", cost=cost, model=m.model, tokens=[t_in, u.output_tokens])
                put(a, {"key": k, "declined": True})
                ends["declined"] += 1
                continue
            why = "finished" if m.stop_reason == "end_turn" else "cut short: %s" % m.stop_reason
            log.add(**line, why=why, cost=cost, model=m.model, tokens=[t_in, u.output_tokens], answer=text)
            put(a, {"key": k, "text": text, "why": why})
            ends["answered"] += 1
            kept += 1
        for k in b["keys"]:                 # a batch that ended and says nothing of a call
            if k not in seen:
                q = read(d / "asks" / (k + ".json"))
                log.add(event="end", call=call_of(q), row=q["row"], step=q["step"], why="not in the batch's results", cost=0.0, by="batch %d" % b["n"])
                ends["missing"] += 1
                if q["sends"] >= SENDS:
                    put(d / "answers" / (k + ".json"), {"key": k, "text": "", "why": "no answer in %d sends" % SENDS})
        put(d / "batches" / ("%03d.json" % b["n"]), {**b, "taken": time.time(), "began": when(getattr(state, "created_at", None)) or b["sent"],
                                                      "ended": when(getattr(state, "ended_at", None)) or time.time(), "ends": dict(ends)})
    return kept, out


def quiet(f, *a):
    """Run it and return what it printed. A long run prints a line for each part, every round."""
    with contextlib.redirect_stdout(io.StringIO()) as o:
        f(*a)
    return o.getvalue()


def run_(a, d=None, nap=time.sleep):
    global NOW
    d = d or flow.HERE / "runs" / a.name
    for x in ("asks", "answers", "batches"):
        (d / x).mkdir(parents=True, exist_ok=True)
    if not (d / "plan.json").exists():
        if not a.store:
            raise SystemExit("a new run needs --store")
        p = flow.planned(a) | {"by": BY | {"sdk": sdk()}}
        if a.again:
            p["from"] = a.again
        (d / "plan.json").write_text(json.dumps(p, indent=1) + "\n", encoding="utf-8")
    log = flow.Log(d, read(d / "plan.json")["cap"])
    for b in batches(d):
        if not b["id"] and not b.get("failed"):
            if not getattr(a, "resend", False):
                raise SystemExit("batch %d was being sent when the run stopped, and its id was not kept. If Anthropic took it, it is paid for and its answers are "
                                 "lost to this run: look in the Console. Run this again with --resend to send its %d calls again." % (b["n"], len(b["keys"])))
            give_up(d, log, b, "its id was not kept")
    said, n = "", 0
    while True:
        kept, out = take(d, log)
        if out:
            nap(a.every)
            continue
        old, flow.ask = flow.ask, ask
        try:
            said = quiet(flow.run, a, d)
        finally:
            flow.ask, NOW = old, set()
        (d / "last.out").write_text(said, encoding="utf-8")
        w = waiting(d)
        if not w:
            break
        n += 1
        if len(w) < a.direct_under:
            NOW = set(w)
            print("round %d: %d calls wait, and are made directly" % (n, len(w)), flush=True)
            continue
        went, left = send(d, log)
        print("round %d: %d calls sent as batch %d, which can cost $%.2f at most%s. Spent so far: $%.2f" % (
            n, went, batches(d)[-1]["n"], batches(d)[-1]["most"], ", and %d more wait for the limit" % left if left else "", flow.Log(d, log.cap).spent), flush=True)
    print(said.split("\n\n", 1)[-1].rstrip())
    done = [b for b in batches(d) if b.get("taken")]
    print("%d batches, %.0f minutes waited for them in all" % (len(done), sum(b["ended"] - b["began"] for b in done) / 60))


def usage(a, d=None):
    d = d or flow.HERE / "runs" / a.name
    ev, line = flow.Log(d, 0).read(), "%-7s %6s %9s %10s  %s"
    print(line % ("batch", "calls", "minutes", "cost", "how its calls ended"))
    for b in batches(d):
        c = sum(e.get("cost") or 0 for e in ev if e["event"] == "end" and e.get("by") == "batch %d" % b["n"])
        t = "%.1f" % ((b["ended"] - b["began"]) / 60) if b.get("taken") else "failed" if b.get("failed") else "out"
        print(line % (b["n"], len(b["keys"]), t, "$%.3f" % c, ", ".join("%d %s" % (v, k) for k, v in sorted((b.get("ends") or {}).items())) or b.get("failed", "")))
    by, other = collections.defaultdict(lambda: [0, 0, 0, 0.0]), [0, 0.0]
    for e in ev:
        if e["event"] != "end":
            continue
        if not str(e.get("by", "")).startswith("batch"):
            other = [other[0] + 1, other[1] + (e.get("cost") or 0)]
        elif e.get("tokens"):
            x = by[(e["step"], e["model"])]
            x[0] += 1; x[1] += e["tokens"][0]; x[2] += e["tokens"][1]; x[3] += e["cost"]
    line = "%-11s %-20s %6s %10s %9s %9s %12s"
    print("\n" + line % ("step", "model", "calls", "in", "out", "cost", "if direct"))
    for (s, m), x in sorted(by.items()) + [(("all", ""), [sum(v[i] for v in by.values()) for i in range(4)])]:
        print(line % (s, m, x[0], x[1], x[2], "$%.3f" % x[3], "$%.3f" % (x[3] / HALF)))
    print("made directly: %d calls, $%.3f. In all: $%.3f" % (other[0], other[1], other[1] + sum(v[3] for v in by.values())))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="what", required=True)
    q = sub.add_parser("run"); q.add_argument("name"); q.add_argument("--store"); q.add_argument("--only", nargs="+"); q.add_argument("--again")
    q.add_argument("--cap", type=float, default=5.0); q.add_argument("--seed", type=int, default=20261216); q.add_argument("--at-once", type=int, default=flow.AT_ONCE)
    q.add_argument("--every", type=float, default=60.0, help="seconds between two looks at a batch that is out")
    q.add_argument("--direct-under", type=int, default=0); q.add_argument("--resend", action="store_true")
    q = sub.add_parser("usage"); q.add_argument("name")
    a = ap.parse_args(argv)
    if not re.fullmatch(r"[a-z0-9_-]+", a.name):
        raise SystemExit("a run's name is lower-case letters, digits, - and _")
    if a.what == "run":
        flow.key("anthropic"), flow.key("openrouter")           # say so now, and not halfway through
    {"run": run_, "usage": usage}[a.what](a)


if __name__ == "__main__":
    main()
