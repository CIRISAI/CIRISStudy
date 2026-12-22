#!/usr/bin/env python3
"""Run the whole workflow with stand-ins for the models and for git. No network and no money.  Run: .venv/bin/python test.py"""
import argparse, contextlib, hashlib, io, json, sys, tempfile, threading, time, uuid
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import flow
real_ask = flow.ask
import gather

bad = 0


def say(ok, what):
    global bad
    bad += not ok
    print(("ok    " if ok else "WRONG ") + what)


REPORT = "# A report\n\n" + "\n".join("**F%d.** The reader sent %d messages in a row\nand the lock lost `count` number %d." % (n, n + 100, n) for n in range(1, 13)) \
    + "\n\n## What held\nA changed letter was refused in 5,000 tries.\n"
COMMIT = "0" * 40


def experiment(i, n):
    return {"id": i, "repo": "CIRISAI/Pretend", "read_at": COMMIT, "asked": "does it hold", "object": "x.rs", "date": "2026-12-01", "verdict": "",
            "rerun": [], "answers": [], "report": "R.md", "report_sha256": hashlib.sha256(REPORT.encode()).hexdigest(), "tests": ["t.rs"],
            "findings": [{"label": "F%d" % k, "kind": "gap", "line": str(k), "report": "R.md", "words": "F%d" % k} for k in range(1, n + 1)]}


flow.show = lambda e, path: REPORT if path == "R.md" else "fn the_readers_test() {}"


def one(L):
    if L == "held":
        return {"finding": L, "kind": "fact", "strength": "measured", "says": "A changed letter was refused in 5000 tries.", "about": {"what": "instrument", "name": "x"},
                "when": "no other condition is given", "quote": "A changed letter was refused in 5,000 tries", "unsure": ""}
    n = int(L[1:])
    return {"finding": L, "kind": "fact", "strength": "measured", "says": "After %d messages the lock lost its count." % (n + 100), "about": {"what": "instrument", "name": "x"},
            "when": "the attacker can send as many messages as they like, one after another", "quote": "The reader sent %d messages in a row and the lock lost count" % (n + 100), "unsure": ""}


flow.SIDE_BY_SIDE = 1                       # so that the order of calls can be read below


class Fake:
    stubborn = slow = disputed = mended = fussy = lost = None
    up = ()                                 # parts where the simple check sends one statement up
    unsure = blind = simple = bare = forgets = outsider = stands = None
    asleep = False                          # the simple check sees no planted mistake

    def __init__(self):
        self.calls, self.crash, self.prompts, self.mends, self.now, self.most, self.by = [], set(), [], [], 0, 0, []
        self.meet, self.late = threading.Condition(), False

    def __call__(self, log, row, step, model, system, user, shape=None):
        log.hold(0.01)
        self.calls.append((row, step))
        self.prompts.append((row, step, user))
        log.settle(0.01, 0.01)
        with self.meet:                     # the first calls wait for each other, so a busy machine can't hide that they overlap
            self.now += 1
            self.most = max(self.most, self.now)
            self.meet.notify_all()
            self.meet.wait_for(lambda: self.most >= 6, timeout=0 if self.late else 10)
            self.late = self.late or self.most < 6
            self.now -= 1
        call = uuid.uuid4().hex
        log.add(event="start", call=call, row=row, step=step)
        if (row, step) in self.crash:
            self.crash.discard((row, step))
            raise RuntimeError("the power went out")
        log.add(event="end", call=call, row=row, step=step, cost=0.01)
        n = self.calls.count((row, step))
        if step in ("write", "mend"):
            assert model in ((flow.SENIOR, flow.LAST) if step == "mend" else (flow.WRITER,))
            self.by.append((row, model[0]))
            n = self.calls.count((row, "write")) + self.calls.count((row, "mend"))
            if row == self.stubborn:
                return {"statements": [{"says": "x"}]}
            if row == self.slow and n == 1:
                return None
            if "<to mend>" in user:
                old = {x["record"]: x for x in json.loads(user.split("<your statements>\n")[1].split("\n</your statements>")[0])}
                todo = user.split("<to mend>\n")[1].split("\n</to mend>")[0].split("\n")
                self.mends.append((row, todo))
                if row == self.forgets and len([1 for r, _ in self.mends if r == row]) == 1:
                    return {"mends": []}
                return {"mends": [{"record": i, "do": "mend", "why": "", "statements": [{**{k: v for k, v in old[i].items() if k != "record"}, "unsure": ""}]} for i in todo]}
            self.only = user.split("for these findings only, all of them for each: ")[1].split(". ")[0].split(", ") if "for these findings only" in user else None
            L = [x.split(" ")[0] for x in user.split("<findings>\n")[1].split("\n</findings>")[0].split("\n") if x.startswith("F")]
            out = [one(x) for x in L + ["held"] * ("Also: what was tried" in user)]
            if row == self.unsure:
                out[1]["unsure"] = "one claim or two"
            return {"statements": [x for x in out if self.only is None or x["finding"] in self.only]}
        if step == "conditions":
            if row == self.bare:
                i = [x["id"] for x in json.loads(user.split("<statements>\n")[1].split("\n</statements>")[0])]
                return {"look": [{"record": i[1], "kind": "left_out", "why": "only when it rains"}]}
            return {"look": []}
        if step == "look":
            ids = [r["id"] for r in json.loads(user.split("<statements>\n")[1].split("\n</statements>")[0])]
            n = self.calls.count((row, "look"))
            said = lambda i, k: {"record": i, "kind": k, "why": "x"}
            if row == self.blind:
                return None
            if "+" in row:
                return {"look": [] if self.asleep else [said(row.split("+")[0], "wrong")]}
            if row == self.simple:
                return {"look": [said(ids[0], "stronger")] if n == 1 else []}
            return {"look": [said(ids[0], "unsure")] if row in self.up else []}
        if step == "outside":
            assert model == flow.ASTRA
            ids = [r["id"] for r in json.loads(user.split("<statements>\n")[1].split("\n</statements>")[0])]
            p = {"record": ids[0], "kind": "left_out", "severity": "must_fix", "what": "y"}
            if "+" in row:
                return {"problems": [{**p, "record": row.split("+")[0]}]}
            if row in (self.stands, self.disputed) or row == self.outsider and n == 1:
                return {"problems": [p]}
            return {"problems": [{**p, "record": "nobody"}] if row == self.lost else []}
        if step == "challenge":
            ids = [r["id"] for r in json.loads(user.split("<statements>\n")[1].split("\n</statements>")[0])]
            p = {"record": ids[0], "kind": "wrong", "severity": "must_fix", "what": "x"}
            if row == self.disputed or row == self.mended and n == 1:
                return {"problems": [p]}
            if row == self.lost:
                return {"problems": [{**p, "record": "nobody"}]}
            return {"problems": [{**p, "severity": "minor"}] if row == self.fussy else []}
        return {"sides": [{"record": "x", "what": "x", "for": "x", "against": "x"}]}


def go(f, *a):
    with contextlib.redirect_stdout(io.StringIO()) as o:
        f(*a)
    return o.getvalue()


with tempfile.TemporaryDirectory() as t:
    store = Path(t) / "fields/secrecy/pretend/store"
    (store / "experiments").mkdir(parents=True)
    names = ["lock.v%d.review" % k for k in range(1, 12)]
    files = []
    for k, i in enumerate(names):
        b = json.dumps(experiment(i, 12 if k == 0 else 2)).encode()
        (store / "experiments" / (i + ".json")).write_bytes(b)
        files.append({"digest": flow.digest(b), "path": "experiments/%s.json" % i})
    (store / "files.jsonl").write_text("\n".join(map(json.dumps, files)) + "\n")
    d = Path(t) / "r"
    ask = lambda cap: argparse.Namespace(store=str(store), only=None, cap=cap, seed=1)
    fake = flow.ask = Fake()
    out = go(flow.price, ask(5.0), d)
    say("11 experiments, 12 parts" in out and not fake.calls and not d.exists(), "a price is given without a call, and without starting anything")
    go(flow.run, ask(0.0), d)
    p = json.loads((d / "plan.json").read_text())
    say(len(p["parts"]) == 12 and not fake.calls, "with a limit of nothing, the parts are planned and no call is made")
    say([x[2:] for x in p["parts"][:2]] == [[["F%d" % k for k in range(1, 11)], False], [["F11", "F12"], True]], "a long experiment is cut in pieces, and only the last takes what held")
    p["cap"] = 9.0
    p.pop("planted", None)
    (d / "plan.json").write_text(json.dumps(p))
    fake.stubborn, fake.slow, fake.disputed, crash, fake.mended, fake.fussy, fake.lost, fake.simple, fake.outsider, fake.stands = names[1:]
    fake.asleep = True
    fake.crash = {(crash, "look")}
    fake.up = {fake.disputed, fake.mended, fake.fussy, fake.lost}
    fake.forgets = fake.bare = fake.simple
    fake.unsure, fake.blind = names[0] + ".part1", names[0] + ".part2"
    go(flow.run, ask(9.0), d)
    out = go(flow.run, ask(9.0), d)
    rep = json.loads((d / "report.json").read_text())
    pile = {r["id"]: r["pile"] for r in rep}
    of = lambda i: [v for k, v in pile.items() if k.startswith(i + ".")]
    say(not of(fake.stubborn) and "refused by the checker" in out and fake.calls.count((fake.stubborn, "write")) == 2 and fake.calls.count((fake.stubborn, "mend")) == 2, "a part refused twice goes to the senior writer, and stops after four tries")
    say(not {(fake.stubborn, "look"), (fake.stubborn, "challenge")} & set(fake.calls), "a refused part is never sent on")
    say(of(fake.slow) == ["agreed"] * 3 and fake.calls.count((fake.slow, "write")) == 2, "a part that failed once is tried again")
    say(sorted(of(fake.disputed)) == ["agreed", "agreed", "disputed"], "one objection holds up one statement, and not its neighbours")
    say((fake.slow, "challenge") not in fake.calls, "what is plain never reaches the dear model")
    sent = lambda i: [len(json.loads(u.split("<statements>\n")[1].split("\n</statements>")[0])) for r, s, u in fake.prompts if (r, s) == (i, "challenge")]
    say(sent(fake.unsure) == [1] and sent(fake.fussy) == [1], "only the statement in doubt is sent up, whether the writer or the checker doubted it")
    say(sent(fake.blind) == [3], "when the simple check gives no answer, everything is sent up")
    say(of(fake.simple) == ["agreed"] * 3 and [s for r, s in fake.calls if r == fake.simple] == ["write", "look", "conditions", "write", "write", "look", "outside"],
        "a simple problem is mended and checked again by the same small model, and goes no further")
    say([m for r, m in fake.mends if r == fake.simple]== [[fake.simple + ".f1", fake.simple + ".f2"]] * 2, "a mend is asked for the statements it is about and no others, and asked again when one is forgotten")
    seen2 = [u for r, s, u in fake.prompts if (r, s) == (fake.simple, "look")][1]
    say(len(json.loads(seen2.split("<statements>\n")[1].split("\n</statements>")[0])) == 2, "and only those are checked again")
    say((fake.disputed, "mend") in fake.calls and fake.calls.count((fake.disputed, "write")) == 1, "a serious objection is mended by the senior writer")
    say(fake.calls.count((fake.disputed, "challenge")) == 2 and (fake.disputed, "sides") in fake.calls, "after two rounds each it stops, and both sides are set out")
    first, last = [[u for r, s, u in fake.prompts if r == fake.disputed and s in w] for w in (("write", "mend"), ("challenge",))]
    say(all("the_readers_test" not in x[0] and "the_readers_test" in x[1] for x in (first, last)), "an objection sends both models further back, to the reader's own tests")
    say(of(fake.mended) == ["agreed"] * 3 and any(r["first"] for r in rep if r["part"] == fake.mended), "what was mended is agreed, and the first objection is kept on record")
    say(of(fake.fussy) == ["agreed"] * 3 and fake.calls.count((fake.fussy, "write")) == 1, "a minor objection holds nothing up")
    say(of(fake.lost) == ["disputed"] * 3, "an objection that names no statement counts against all that were shown")
    steps = lambda i: [s for r, s in fake.calls if r == i]
    say(all(steps(i)[-1] == "outside" and steps(i).count("outside") == 1 and of(i) == ["agreed"] * 3 for i in (fake.slow, fake.fussy, crash)), "a model from another maker reads every statement before it counts as agreed")
    say(steps(fake.outsider) == ["write", "look", "conditions", "outside", "mend", "outside"] and of(fake.outsider) == ["agreed"] * 3, "its objection is mended by the senior writer, and it looks once more at what changed")
    two = [len(json.loads(u.split("<statements>\n")[1].split("\n</statements>")[0])) for r, s, u in fake.prompts if (r, s) == (fake.outsider, "outside")]
    say(two == [3, 1], "the second time it is shown only what changed")
    say(sorted(of(fake.stands)) == ["agreed", "agreed", "disputed"] and steps(fake.stands)[-1] == "sides", "what is still disputed at the end waits for a person")
    say([m for r, m in fake.by if r == fake.stands] == [flow.WRITER[0], flow.SENIOR[0], flow.LAST[0]] and steps(fake.stands).count("outside") == 3, "before that, a third model mends it once, and the other maker looks a last time")
    late = [u for r, s, u in fake.prompts if (r, s) == (fake.stands, "outside")]
    say("<objections>" not in late[0] and all("<objections>" in u for u in late[1:]), "after its first look, the other maker is asked only whether its objections were answered")
    say(of(crash) == ["agreed"] * 3 and fake.calls.count((crash, "write")) == 1, "after a crash it carries on from the last step, and doesn't pay for the writing twice")
    say(fake.most >= 6, "many parts are worked on at the same time")
    say("calls that never came back: 1" in out, "the call that died is still counted")
    q = json.loads((d / "plan.json").read_text())
    pl = q["planted"]
    say(len(pl) >= 10 and len({x[1] for x in pl}) == len(pl) and "0 of %d seen by the simple check, %d more by another maker" % (len(pl), len(pl)) in out and all(pile[x[1]] == "agreed" for x in pl),
        "mistakes are planted, each in a different agreed statement, and the count of those seen is shown")
    say(not any("+" in r and s == "challenge" for r, s in fake.calls), "a mistake the simple check misses is shown to the other maker")
    say(not (d / "kept").exists() and not (store / "records").exists(), "nothing is kept before a person decides")
    dec = Path(t) / "d.json"
    settle = lambda x: (dec.write_text(json.dumps(x)), go(flow.decide, argparse.Namespace(decisions=dec), d))[1]
    inside = lambda: sorted(flow.Store(store).bytes) if (store / "records").exists() else []
    home_of = {r["id"]: r["part"] for r in rep if r["id"] in pile}
    stuck = {home_of[k] for k, v in pile.items() if v != "agreed"}
    plain = sorted(k for k in pile if home_of[k] not in stuck)
    keep = [k for k, v in pile.items() if k.startswith(fake.disputed) and v == "agreed"]
    no = [k for k, v in pile.items() if k.startswith(fake.disputed) and v == "disputed"]
    app, odd = flow.graph(None, d, flow.opened(d)), home_of[plain[0]]       # an earlier run had the other maker read a sample, afterwards
    app.update_state(flow.conf(odd + "+again"), {"problems": [{"record": plain[0], "severity": "must_fix", "what": "x"}]}, as_node="sort")
    plain = [k for k in plain if home_of[k] != odd]
    out = settle({})
    say(odd + " waits: " in out and "has an objection to check" in out and not [k for k in inside() if home_of[k] == odd], "an objection that nobody has looked into holds its part back")
    say(inside() == plain and plain, "what the checks agree on is kept, and nobody is asked")
    say("%s is disputed" % no[0] in out, "a dispute waits for a person")
    page = lambda says: {"runs": {d.name: {"keep": [], "refuse": {no[0]: "x"}, "read": {r["record"]["id"]: [says(r["record"]["says"]), r["record"]["when"]] for r in rep if r["record"]["id"] in no}}}}
    say("another wording" in settle(page(lambda w: w + " Or so it was.")) and inside() == plain, "a decision made on another wording isn't taken")
    settle({"runs": {"another": page(str)["runs"][d.name]}})
    say(inside() == plain, "a decision made for another run isn't taken")
    settle(page(str))
    s = flow.Store(store)
    say(inside() == sorted(plain + keep) and len(s.rows) == len(s.bytes) and not s.waiting and not s.check(), "what was accepted goes in the store, with a row for each, and nothing else does")
    say(all(r["payload"]["evidence_refs"][1] in s.files for r in s.rows), "each row names its experiment")
    say("not waiting" in go(flow.decide, argparse.Namespace(decisions=dec), d), "a decision can't be made twice")

    # The page's data: page.py, from this run's working state and its store. Nothing is asked of a model.
    def the_page():
        import page
        stood = [k for k, v in pile.items() if k.startswith(fake.stands) and v == "disputed"]
        settle({"runs": {d.name: {"keep": stood, "refuse": {}}}})              # a person keeps a statement the models still disputed
        known = [json.loads(x) | {"kind": "experiment"} for x in (store / "files.jsonl").read_text().splitlines()]
        (store / "files.jsonl").write_text("\n".join(map(json.dumps, known + [{"digest": flow.digest(REPORT.encode()), "kind": "report", "at": "R.md"}])) + "\n")
        real = page.RUNS, page.FIELDS, page.OUT, page.topics
        page.RUNS, page.FIELDS, page.OUT, page.topics = Path(t), Path(t) / "fields", Path(t) / "out", lambda S: {"meta": {}, "missions": [], "studies": []}
        read = lambda f: json.loads((page.OUT / f).read_text(encoding="utf-8"))
        try:
            go(page.main, ["r"])
            one, past = read("index.json"), read("history.json")
            X = {x["id"]: x for s in one["studies"] for x in s["says"]}
            waits = [k for k, v in pile.items() if k.startswith(fake.lost)]
            say(len(X) == len(pile) and all(X[k]["pile"] == v for k, v in pile.items()) and {X[k]["conf"] for k in waits} == {"person"} and not any("decided" in X[k] for k in waits + keep + plain),
                "the page shows every statement of the run. What is disputed needs a person, and what the checks agree on shows no decision")
            say(X[stood[0]]["conf"] == "kept" and X[stood[0]]["decided"]["keep"] and X[stood[0]]["pile"] == "disputed" and past[stood[0]]["past"][-1]["step"] == "decided",
                "a statement a person kept over a dispute is shown as kept by a person, with no confidence set for it")
            say(X[no[0]]["conf"] == "out" and X[no[0]]["decided"]["why"] == "x" and not X[no[0]]["decided"]["keep"], "one a person left out is shown as left out, with the reason")
            gate = {g["id"]: g for g in one["gates"]}
            say(gate["disputed"]["is"] == "you" and gate["disputed"]["why"].startswith("%d statements still disputed, and a person has decided 2" % len(waits)) and gate["quotes"]["is"] == "yes" and gate["files"]["is"] == "yes",
                "the count of disputes is of those that still wait, and says how many a person decided")
            say(one["runs"][0]["who"]["outside"] != "not asked" and "carried" not in one and "carried" not in one["runs"][0], "a run with its working state here is read from it, and nothing is carried")
            (d / "progress.sqlite").rename(Path(t) / "aside.sqlite")
            said = go(page.main, ["r"])
            two = read("index.json")
            held = sum(x["id"] in flow.Store(store).bytes for x in X.values())
            say(all(one[k] == two[k] for k in ("studies", "files", "gates", "news")) and read("history.json") == past and two["runs"] == [one["runs"][0] | {"carried": one["built"]}],
                "without a run's working state, the page says of it what the page data built before said, and marks the run as carried")
            say(two["carried"] == {"runs": {"r": one["built"]}, "statements": len(X), "held": held} and 0 < held < len(X) and "%d of those are in a store" % held in said and "WRONG" not in said,
                "each carried statement that the store holds is held beside its record and its row there, and the count is given")
            b = (store / "records" / (keep[0] + ".json")).read_bytes()
            (store / "records" / (keep[0] + ".json")).write_bytes(b.replace(b"lost its count", b"kept its count"))
            say("%s: what the page carries for it is not the record the store holds" % keep[0] in go(page.main, ["r"]), "a carried statement that is not the store's record is named")
            (store / "records" / (keep[0] + ".json")).write_bytes(b)
            go(page.main, ["r"])
            try:
                go(page.main, ["r", "another"]); refused = ""
            except SystemExit as e:
                refused = str(e)
            say("nothing in the page data to carry: another" in refused, "a run with no working state and nothing built before is refused, and never left out in silence")
            (Path(t) / "aside.sqlite").rename(d / "progress.sqlite")
            x = read("index.json")
            x["runs"] = [x["runs"][0] | {"id": "earlier"}]
            for s in x["studies"][:1]:
                s["says"] = [y | {"run": "earlier"} for y in s["says"]]
            (page.OUT / "index.json").write_text(json.dumps(x), encoding="utf-8")
            try:
                go(page.main, ["earlier", "r"]); refused = ""
            except SystemExit as e:
                refused = str(e)
            say("was read by earlier, whose working state is not here, and by r, whose is" in refused, "a report read by a run that is here and by one that is not is refused: the page needs both, or neither")
        finally:
            page.RUNS, page.FIELDS, page.OUT, page.topics = real
    the_page()

# The real ask(), with a stand-in for the provider.
real_claude, M = flow.claude, ("claude-x", 1.0, 1.0, 10, "low")


def provider(*does):
    does, seen, lock = list(does), [], threading.Lock()

    def call(model, system, user, shape):
        with lock:
            seen.append(time.monotonic())
            x = does.pop(0) if does else None
        time.sleep(0.05)
        if x:
            raise x
        return '{"ok": 1}', "finished", "claude-x", 1, 1, 0.001, 0.0
    flow.claude, flow.GATES = call, {}
    return seen


with tempfile.TemporaryDirectory() as t:
    log = flow.Log(Path(t), 5.0)
    ask1 = lambda i=0: real_ask(log, "row%d" % i, "write", M, "s", "u")
    jit, flow.random.uniform = flow.random.uniform, lambda a, b: 0.0 if a == 0 else 0.02
    at = provider(flow.Refused(429, 0.3))
    ok = ask1() == {"ok": 1}
    say(ok and len(at) == 2 and 0.3 <= at[1] - at[0] < 1.0 and flow.gate("claude-x").limit < flow.AT_ONCE, "told to slow down, it waits as long as it was asked to, and sends fewer at a time")
    at = provider(*[flow.Refused(429, 0.2)] * 4)
    with flow.cf.ThreadPoolExecutor(8) as ex:
        out = list(ex.map(ask1, range(8)))
    say(out == [{"ok": 1}] * 8 and len(at) == 12 and flow.AT_ONCE / 2 <= flow.gate("claude-x").limit, "calls refused together cut the number once, everybody waits, and none is lost")
    provider(flow.Refused(500), OSError("gone"))
    say(ask1() == {"ok": 1} and flow.gate("claude-x").limit == flow.AT_ONCE, "a fault or a lost connection is tried again, and slows nobody else")
    old, flow.PATIENCE = flow.PATIENCE, 0.1
    provider(*[flow.Refused(529, 0.2)] * 9)
    try:
        ask1(); ok = False
    except flow.Stop:
        ok = True
    flow.PATIENCE = old
    say(ok, "a provider that stays down stops the run, which can carry on later. It's never taken for an answer")
    provider(flow.Refused(400, None, "Your credit balance is too low"))
    try:
        ask1(); ok = False
    except flow.Stop:
        ok = True
    say(ok and abs(log.held) < 1e-9 and flow.gate("claude-x").now == 0, "so does an empty account, and nothing stays set aside")
    at = provider(flow.Refused(402, None, "This request would exceed your available credits given your current in-flight requests."))
    ok = ask1() == {"ok": 1} and len(at) == 2 and flow.gate("claude-x").limit < flow.AT_ONCE
    provider(flow.Refused(402, None, "Insufficient credits"))
    try:
        ask1(); stopped = False
    except flow.Stop:
        stopped = True
    say(ok and stopped, "refused only for the money held by calls in flight, it sends fewer and asks again. Refused for money alone, it stops")
    flow.random.uniform, flow.claude = jit, real_claude
h = {"anthropic-ratelimit-input-tokens-limit": "1000", "anthropic-ratelimit-input-tokens-remaining": "20",
     "anthropic-ratelimit-input-tokens-reset": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(time.time() + 9))}
say(5 < flow.low(h) < 10 and flow.low({**h, "anthropic-ratelimit-input-tokens-remaining": "500"}) == 0.0, "when nearly all of a minute's share is used, it holds back before it's refused")

with tempfile.TemporaryDirectory() as t:
    log, got = flow.Log(Path(t), 1.0), []
    log.hold(0.6)
    w = threading.Thread(target=lambda: got.append(log.hold(0.6)))
    w.start(); time.sleep(0.1)
    waits = not got
    log.settle(0.6, 0.1); w.join(5)
    say(waits and got == [None] and abs(log.held - 0.6) < 1e-9, "near the limit, a call waits for what the others really cost")
    log.settle(0.6, 0.6)
    try:
        log.hold(0.6); ok = False
    except flow.Stop:
        ok = True
    say(ok, "and is refused when the money is gone")

say(all(m[0].startswith("claude-") for m in (flow.WRITER, flow.CHECKER, flow.SENIOR)) and not flow.ASTRA[0].startswith(("claude-", "anthropic/")), "the outside check comes from a different maker than the writer")
home, flow.HOME = flow.HOME, Path("/nowhere")
env = {v[0]: flow.os.environ.pop(v[0], None) for v in flow.KEYS.values()}
try:
    flow.key("anthropic"); ok = False
except SystemExit as x:
    ok = ".study_ant_key" in str(x)
flow.HOME = home
flow.os.environ.update({k: v for k, v in env.items() if v})
say(ok, "without the key kept for Study it stops, and says where to put it")

text = "# A run\n\n## Result\nThe measured drift was 0.25 per step across all 40 trials we ran, above the bar.\n\n## Files\n" + "run.py and data.csv hold everything that is needed to do this again from the start, in order.\n" + "\n## Setting\nForty trials were run one after another on one machine, with the same seed for each of them.\n"
say([x[:2] for x in gather.sections(text)] == [("S1", "Result"), ("S3", "Setting")], "a report is cut at its headings, and a list of files isn't a finding")
say(gather.name("README.md") == "readme" and gather.name("a/b/RESULTS.md") == "a.b" and gather.name("kernel/KERNEL.md") == "kernel.kernel",
    "a report at the top of a repository with a plain name still has an id")
say(gather.plans_for("k/EDIT1_RESULTS.md", ["k/PREREG_EDIT1.md", "k/PREREG_EDIT2.md"], {}) == ["k/PREREG_EDIT1.md"] and gather.plans_for("a/RESULTS.md", ["a/PREREGISTRATION.md", "b/PREREGISTRATION.md"], {}) == ["a/PREREGISTRATION.md"]
    and not gather.plans_for("k/CAL_RESULTS.md", ["k/PREREG_EDIT1.md"], {}), "a report gets its own plan, and never a neighbour's")
with tempfile.TemporaryDirectory() as t:                 # a repository whose report came in with a merge, as CIRISHolon's do
    import subprocess
    r, f = Path(t) / "Pretend", Path(t) / "fields" / "models" / "pretend"
    r.mkdir(); f.mkdir(parents=True)
    g = lambda *a: subprocess.run(["git", "-C", str(r), "-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false", *a], check=True, capture_output=True)
    g("init", "-q", "-b", "main")
    (r / "X_PREREG.md").write_text("# The plan\n\nThe bar is 0.1 per step, set before the run.\n")
    g("add", "."); g("commit", "-q", "-m", "the plan")
    g("checkout", "-q", "-b", "side"); (r / "other.txt").write_text("x\n"); g("add", "."); g("commit", "-q", "-m", "side work")
    g("checkout", "-q", "main"); (r / "more.txt").write_text("y\n"); g("add", "."); g("commit", "-q", "-m", "main work")
    g("merge", "-q", "--no-ff", "--no-commit", "side")
    (r / "X_RESULTS.md").write_text(text + "\n## Mean\nThe mean drift was 0.2537 per step over the 40 trials kept in `data.csv`, and nothing else was changed in that run. The peak was 61.375.\n")
    (r / "data.csv").write_text("what,value\nmean_drift,0.2537\n")
    (r / "runs" / "one").mkdir(parents=True); (r / "runs" / "one" / "steps.log").write_text("step 3: peak 61.375, ok\n")
    (r / "run.py").write_text("open('data.csv').read()\n"); g("add", "."); g("commit", "-q", "-m", "merge, with the report and its data written in it")
    (f / "source.json").write_text(json.dumps({"repo": "CIRISAI/Pretend", "branch": "main", "report": ["_RESULTS\\.md$"], "plan": ["_PREREG\\.md$"], "take": ["."],
                                               "plans": {"X_RESULTS.md": ["X_PREREG.md"]}, "trace": True, "kept": ["^runs/"]}))
    home, Path.home = Path.home, classmethod(lambda c: Path(t))
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            gather.main(f)
    finally:
        Path.home = home
    x = json.loads((f / "experiments.json").read_text())["experiments"]
    kept = [l.split("\t")[1:3] for l in (f / "evidence.tsv").read_text().splitlines()[1:]]
    say(len(x) == 1 and x[0]["expected"][0]["before_the_report"] is True and x[0]["first_on_record"],
        "a report that came in with a merge still has its time, and its plan still counts as made before it")
    say(["data", "data.csv"] in kept, "and a file its numbers were found in, which came in with the same merge, is listed with its commit")
    apart = [l.split("\t") for l in (f / "traced.tsv").read_text().splitlines()[1:] if l.split("\t")[4] == "kept"]
    say([a[2:6] for a in apart] == [["61.375", "same", "kept", "runs/one/steps.log"]] and ["data", "runs/one/steps.log"] in kept and x[0]["traced"]["looked_in"]["kept"] == 1,
        "a number the report gives without naming a file is found in the run the source says is kept apart, and that file is listed too")
with tempfile.TemporaryDirectory() as t:                 # a plan that both sides of a merge changed, and the merge settled in words of its own
    r, f = Path(t) / "Twice", Path(t) / "fields" / "models" / "twice"
    r.mkdir(); f.mkdir(parents=True)
    g = lambda *a, check=True: subprocess.run(["git", "-C", str(r), "-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false", *a], check=check, capture_output=True)
    plan = "# The plan\n\nThe bar is 0.1 per step, set before the run.\n"
    g("init", "-q", "-b", "main"); (r / "X_PREREG.md").write_text(plan); g("add", "."); g("commit", "-q", "-m", "the plan")
    (r / "X_RESULTS.md").write_text(text); g("add", "."); g("commit", "-q", "-m", "the report")
    g("checkout", "-q", "-b", "side"); (r / "X_PREREG.md").write_text(plan + "A note from the side.\n"); g("add", "."); g("commit", "-q", "-m", "side")
    g("checkout", "-q", "main"); (r / "X_PREREG.md").write_text(plan + "A note from main.\n"); g("add", "."); g("commit", "-q", "-m", "main")
    g("merge", "-q", "--no-ff", "--no-commit", "side", check=False)
    (r / "X_PREREG.md").write_text(plan + "A note that neither side wrote.\n"); g("add", "."); g("commit", "-q", "-m", "merge, settled in new words")
    (f / "source.json").write_text(json.dumps({"repo": "CIRISAI/Twice", "branch": "main", "report": ["_RESULTS\\.md$"], "plan": ["_PREREG\\.md$"], "take": ["."], "plans": {"X_RESULTS.md": ["X_PREREG.md"]}}))
    home, Path.home = Path.home, classmethod(lambda c: Path(t))
    try:
        with contextlib.redirect_stdout(io.StringIO()) as o:
            gather.main(f)
    finally:
        Path.home = home
    x = json.loads((f / "experiments.json").read_text())["experiments"][0]
    held = [json.loads(l) for l in (f / "store" / "files.jsonl").read_text().splitlines()]
    now = "sha-256:" + x["expected"][0]["sha256"]
    say(x["expected"][0]["sha256"] == hashlib.sha256((plan + "A note that neither side wrote.\n").encode()).hexdigest() and [h["at"] for h in held if h["digest"] == now] == ["X_PREREG.md"]
        and sum(h.get("at") == "X_PREREG.md" for h in held) == 4 and "0 wrong" in o.getvalue(),
        "a version that only a merge made is listed with the others: it is the one that is read")
with tempfile.TemporaryDirectory() as t:                 # a source listed again at a later commit, after records were written from it
    from store import Store
    r, f = Path(t) / "Again", Path(t) / "fields" / "models" / "again"
    r.mkdir(); f.mkdir(parents=True)
    g = lambda *a: subprocess.run(["git", "-C", str(r), "-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false", *a], check=True, capture_output=True).stdout.decode().strip()
    plan = "# The plan\n\nThe bar is 0.1 per step, set before the run.\n"
    g("init", "-q", "-b", "main"); (r / "X_PREREG.md").write_text(plan); g("add", "."); g("commit", "-q", "-m", "the plan")
    (r / "X_RESULTS.md").write_text(text); (r / "Y_RESULTS.md").write_text(text.replace("A run", "Another run")); g("add", "."); g("commit", "-q", "-m", "two reports")
    src = {"repo": "CIRISAI/Again", "branch": "main", "report": ["_RESULTS\\.md$"], "plan": ["_PREREG\\.md$"], "take": ["."], "plans": {"X_RESULTS.md": ["X_PREREG.md"]}}

    def listed():
        (f / "source.json").write_text(json.dumps(src))
        home, Path.home = Path.home, classmethod(lambda c: Path(t))
        try:
            with contextlib.redirect_stdout(io.StringIO()) as o:
                return gather.main(f), o.getvalue()
        finally:
            Path.home = home

    listed()
    one_, store = g("rev-parse", "HEAD"), f / "store"
    was = (store / "experiments" / "x.json").read_bytes()
    file = lambda b: {"ref": {"file": {"alg": "sha-256", "value": hashlib.sha256(b).hexdigest()}}}
    for i, more in (("x.s1", []), ("x.s2", [{"role": "source", **file(plan.encode()), "how": "the plan, as it was when the report was read"}])):
        (store / "records" / (i + ".json")).write_text(json.dumps({"spec": "ciris/study/0", "type": "statement", "id": i, "author": "a test", "held": "reported", "kind": "fact", "field": "models",
            "says": "The measured drift was 0.25 per step.", "about": {"what": "instrument", "name": "x"}, "when": "forty trials on one machine", "strength": "measured",
            "grounds": [{"role": "run", **file(was), "how": "the experiment"}, {"role": "source", "ref": {"place": {"repo": "CIRISAI/Again", "commit": one_, "path": "X_RESULTS.md", "at": "line 4"}},
                         "how": "the report says: The measured drift was 0.25 per step"}] + more}, indent=2) + "\n")
    rows = lambda: sorted(x["payload"]["record"] for x in Store(store).make().rows)
    say(rows() == ["x.s1", "x.s2"], "two records written from a listed experiment each get a row")
    (r / "notes.txt").write_text("nothing to do with any report\n"); g("add", "."); g("commit", "-q", "-m", "other work")
    two = g("rev-parse", "HEAD")
    code, out = listed()
    read_at = lambda i: json.loads((store / "experiments" / (i + ".json")).read_bytes())["read_at"]
    say(code == 0 and rows() == ["x.s1", "x.s2"] and (store / "experiments" / "x.json").read_bytes() == was and read_at("y") == two and json.loads((f / "experiments.json").read_text())["commit"] == two,
        "listed again at a later commit, an experiment that records stand on is kept as it was read and they keep their rows; one with no record is listed afresh")
    say((f / "as_read.tsv").read_text().splitlines()[1:] == ["x\t%s\tnothing" % one_] and "kept as read" in out, "and the listing says which were kept, at which commit, and that nothing in them has changed")
    (r / "X_RESULTS.md").write_text(text + "\n## Later\nA later run gave 0.31 per step over 40 more trials, on the same machine and with the same seed as before.\n")
    (r / "Z_RESULTS.md").write_text(text.replace("A run", "A third run")); g("add", "."); g("commit", "-q", "-m", "the report changed, and a new one")
    code, out = listed()
    say(code == 0 and rows() == ["x.s1", "x.s2"] and (store / "experiments" / "x.json").read_bytes() == was and (f / "as_read.tsv").read_text().splitlines()[1:] == ["x\t%s\tthe report" % one_]
        and read_at("z") == g("rev-parse", "HEAD") and len(json.loads((f / "experiments.json").read_text())["experiments"]) == 3,
        "when the report itself changes, the reading the records were made from is still kept, the change is listed, and a new report is listed beside it")
    src.update(plan=["_NOPE\\.md$"], plans={})
    code, out = listed()
    say(code == 1 and rows() == ["x.s1"] and "x.s2 had a row before this listing and has none now: file_not_held" in out and "1 wrong" in out,
        "a record that loses its row in a listing is named with the reason, and the listing ends as failed")

import survey, path as way
with tempfile.TemporaryDirectory() as t:                 # a small repository with a plan of work, to survey and to find the path in
    r, f = Path(t) / "Small", Path(t) / "fields" / "nature" / "small"
    f.mkdir(parents=True)
    docs = {"PLAN.md": "# Plan\n\n| Milestone | Total | Tasks added at this milestone | Evidence required |\n|---|---:|---|---|\n| M1 · First | 2 | T1–T2 | [the paper](paper.md) |\n"
                       "| M2 · Second | 3 | T3 | later |\n\n| Tasks | Requires | Deliverable |\n|---|---|---|\n"
                       "| T1, T2 | — | ALPHA-1 drift on the bench; measure tidal locking of the inner moons. |\n| T3 | T1, T2 | Bake bread in a hot oven. |\n",
            "paper.md": "# Paper\n\nSee [the note](notes/EQ.md).\n",
            "notes/EQ.md": "# Equations\n\nEquation T2 and equation A1 hold. BETA-2 is staked on the same carrier.\n",
            "x/ALPHA1_STAKE.md": "# ALPHA-1\n\nThe bar is 0.1 per step.\n", "x/ALPHA1_AMEND1.md": "# ALPHA-1, amended\n\nThe bar stays.\n",
            "x/ALPHA1_RESULTS.md": "# ALPHA-1: the read\n\nOn 2026-12-01 the drift was 0.2537 per step.\n",
            "x/BETA2_STAKE.md": "# BETA-2\n\nNot run yet.\n", "y/GAMMA3_RESULTS.md": "# GAMMA-3\n\nIt ran.\n",
            "y/MOONS.md": "# Tidal locking of the inner moons\n\nThe inner moons are locked by tides, and the locking was measured twice.\n",
            "y/BREAD.md": "# Bread\n\nFlour, water and salt, and the oven is hot.\n"}
    g = lambda *a: subprocess.run(["git", "-C", str(r), "-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false", *a], check=True, capture_output=True)
    for k, v in docs.items():
        (r / k).parent.mkdir(parents=True, exist_ok=True)
        (r / k).write_text(v)
    g("init", "-q", "-b", "main"); g("add", "."); g("commit", "-q", "-m", "all of it")
    (f / "source.json").write_text(json.dumps({"repo": "CIRISAI/Small", "branch": "main", "keys": "\\b[A-Z][A-Z]+-\\d+\\b",
        "roles": [["report", "_RESULTS$"], ["plan", "_STAKE$"], ["amendment", "_AMEND\\d*$"]],
        "questions": {"file": "PLAN.md", "ids": ["Tasks", "Task"], "needs": "Requires", "words": "Deliverable", "id": "T\\d+",
                      "groups": {"ids": "Milestone", "adds": "Tasks added at this milestone", "words": "Evidence required", "id": "M\\d"}, "ranked": 2}}))
    home, Path.home = Path.home, classmethod(lambda c: Path(t))
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            survey.main(f); way.main(f, "M1")
        upto1 = [l.split("\t") for l in (f / "path.tsv").read_text().splitlines()[1:]]
        with contextlib.redirect_stdout(io.StringIO()):
            way.main(f, "M2")
        upto2 = [l.split("\t") for l in (f / "path.tsv").read_text().splitlines()[1:]]
    finally:
        Path.home = home
    cs = {c["path"]: c for c in map(json.loads, (f / "cards.jsonl").read_text().splitlines()[1:])}
    ex = survey.experiments(cs.values())
    say(len(cs) == len(docs) and cs["x/ALPHA1_RESULTS.md"]["sha256"] == hashlib.sha256(docs["x/ALPHA1_RESULTS.md"].encode()).hexdigest()
        and cs["x/ALPHA1_RESULTS.md"]["days"] == ["2026-12-01"] and cs["x/ALPHA1_RESULTS.md"]["numbers"] == 1 and cs["paper.md"]["links"] == ["notes/EQ.md"]
        and cs["notes/EQ.md"]["keys"] == ["BETA-2"] and all(c["first"] for c in cs.values()), "every document gets a card, under its digest, with what it names")
    say([cs[x]["role"] for x in ("x/ALPHA1_STAKE.md", "x/ALPHA1_AMEND1.md", "x/ALPHA1_RESULTS.md", "y/BREAD.md")] == ["plan", "amendment", "report", ""]
        and {k: survey.state(v) for k, v in ex.items()} == {"x/ALPHA1": "run, with a plan", "x/BETA2": "planned, not run", "y/GAMMA3": "run, no plan of its name"},
        "a plan, an amendment and a report that share a name are one experiment, and its state is told from them")
    say(not g("status", "--porcelain").stdout and "0.2537" not in (f / "cards.jsonl").read_text(), "nothing is written into the source, and a card holds none of a document's findings")
    q = json.loads((f / "questions.json").read_text())
    say(q["questions"]["T1"]["words"] == "ALPHA-1 drift on the bench" and q["questions"]["T2"]["words"].startswith("measure tidal") and q["questions"]["T3"]["needs"] == ["T1", "T2"]
        and q["groups"]["M1"]["adds"] == ["T1", "T2"] and q["questions"]["T3"]["group"] == "M2", "a plan's tables give each question its own words, what it needs first, and its group")
    of = lambda rows, i, how: [x[4] for x in rows if x[0] == i and x[2] == how]
    say(sorted(of(upto1, "T1", "names")) == ["x/ALPHA1_AMEND1.md", "x/ALPHA1_RESULTS.md", "x/ALPHA1_STAKE.md"] and of(upto1, "T2", "ranked")[:1] == ["y/MOONS.md"]
        and "y/BREAD.md" not in [x[4] for x in upto1], "a question that names a key reaches that experiment, and one that names nothing reaches the document that shares its words")
    say("notes/EQ.md" not in [x[4] for x in upto1 if x[0]] and of(upto1, "", "linked") == ["paper.md"] and of(upto1, "", "linked+1") == ["notes/EQ.md"]
        and of(upto1, "", "named+1") == ["x/BETA2_STAKE.md"], "a question's id is never a tie: a document that says 'equation T2' is reached by the group's links, and not by T2")
    say("T3" not in {x[0] for x in upto1} and of(upto2, "T3", "ranked")[:1] == ["y/BREAD.md"] and "y/GAMMA3_RESULTS.md" not in [x[4] for x in upto2], "only the groups asked for are followed")
rk = way.Ranker({"a": "the walk returns after three frames of the beat", "b": "the oven is hot and the bread is done", "c": "frames of film in the oven"})
say([x[0] for x in rk.first("when does the walk return, in frames of the beat?", 3)][:1] == ["a"] and "b" not in [x[0] for x in rk.first("the walk and the beat", 3)],
    "shared words are weighed so that a rare one counts for more, and a document that shares none is not listed")

e = {"id": "kind.drift", "sort": "run", "repo": "CIRISAI/Pretend", "read_at": COMMIT, "report": "R.md", "date": "2026-12-01", "asked": "A run", "expected": [], "answers": [],
     "findings": [{"label": a, "kind": "section", "words": w, "line": str(n), "report": "R.md"} for a, w, n in gather.sections(text)]}
s = {"experiment": e, "file": "0" * 64, "field": "models", "today": "2026-12-16", "labels": ["S1", "S3"], "held": False, "report": text, "plan": "The bar is 0.1 per step."}
one_s = {"finding": "S1", "kind": "fact", "strength": "measured", "says": "The drift was 0.25 per step, above the bar of 0.1.", "about": {"what": "model", "name": "x"}, "when": "40 trials",
         "quote": "The measured drift was 0.25 per step across all 40 trials", "unsure": ""}
raw = flow.clean([{"finding": "S3", "kind": "nothing"}, one_s], s)
recs, no = flow.finish(raw, s)
say(not no and [r["id"] for r in recs] == ["kind.drift.s1"] and recs[0]["when"].startswith("Pretend, kind.drift, on record 2026-12-01. "), "a section can be marked as finding nothing, and a number from the plan is allowed")
say("<plan>" in flow.material(s) and "<answers>" not in flow.material(s), "the plan is shown beside the report")
say(any("S3" in b for b in flow.finish([one_s], s)[1]), "a section that was passed over without a word is refused")
say(any("word for word" in b for b in flow.finish([{**one_s, "quote": "The bar is 0.1 per step, and no more"}, {"finding": "S3", "kind": "nothing"}], s)[1]), "a quote from the plan is refused: a plan is no evidence that it happened")
e = experiment("link.v3.read", 2)
s = {"experiment": e, "file": "0" * 64, "field": "secrecy", "today": "2026-12-16", "labels": ["F1", "F2"], "held": True, "report": REPORT}
raw = [one("F1"), one("F2"), one("held")]
recs, no = flow.finish(raw, s)
say(not no and [r["id"] for r in recs] == ["link.v3.read.f1", "link.v3.read.f2", "link.v3.read.held_1"], "good statements pass, and code gives them their names")
say(recs[0]["when"].startswith("Pretend, link version 3. ") and recs[0]["harvested"] == "2026-12-16" and recs[0]["held"] == "reported", "the version, the day and \"reported\" are filled in by code")
say(recs[0]["grounds"][1]["ref"]["place"]["at"] == "line 3", "a quote that runs over two lines is found, and its line is right")
fails = lambda k, v, word: any(word in x for x in flow.finish([{**raw[0], k: v}] + raw[1:], s)[1])
say(fails("quote", "The reader sent 101 messages and the lock was fine", "word for word"), "a made-up quote is refused")
say(fails("says", "After 999 messages the lock lost its count.", "not in the report: 999"), "a made-up number is refused")
say(fails("strength", "proved", "measured or open") and fails("kind", "lesson", "a fact or a conclusion"), "nothing can be harvested as proved")
say(fails("strength", "open", "strength_does_not_fit_kind"), "a fact called open is refused")
say(any("no statement: F2" in x for x in flow.finish([raw[0], raw[2]], s)[1]), "a finding left out is caught")
say(any("not a finding here" in x for x in flow.finish([{**raw[0], "finding": "F9"}] + raw, s)[1]), "a statement can't come from a finding that isn't there")
say(flow.clean(raw, {**s, "held": False}) == raw[:2] and len(flow.clean([one("held")] * 11, s)) == 8, "what held is left out when it wasn't asked for, and cut at eight")
ids = [r["id"] for r in recs]
mend = lambda i, do, why="", st=(): {"record": i, "do": do, "why": why, "statements": list(st)}
out, new, gone, no = flow.apply(raw, ids, [ids[0]], [mend(ids[0], "mend", st=[raw[0], {**raw[0], "finding": "F9"}])])
say(not no and out[2:] == raw[1:] and new == [0, 1] and {r["finding"] for r in out[:2]} == {"F1"}, "a statement can be split in two, under its own finding, and its neighbours aren't touched")
say(flow.apply(raw, ids, [ids[0]], [])[3] and flow.apply(raw, ids, [ids[0]], [mend(ids[0], "keep", "the report says so plainly"), mend(ids[1], "drop", "nobody asked about this one")])[3],
    "a mend that is missing is refused, and so is one for a statement nobody asked about")
say(flow.apply(raw, ids, [ids[2]], [mend(ids[2], "drop")])[3] and flow.apply(raw, ids, [ids[2]], [mend(ids[2], "drop", "it repeats what another statement says")])[2:] ==
    ([{"record": ids[2], "says": raw[2]["says"], "why": "it repeats what another statement says"}], []), "nothing is dropped without a reason, and the reason is kept")
say(any("nothing would be left" in b for b in flow.apply(raw, ids, [ids[0]], [mend(ids[0], "drop", "it repeats what another statement says")])[3]), "a finding can't lose its last statement")
say(all(x["seen"] and x["kept_by"] and (x["kept_by"].startswith("code") or x.get("look")) for x in flow.LESSONS) and flow.LESSONS[0]["write"] in flow.taught(flow.WRITE, "write"),
    "every lesson has a real case, and is kept by code or told to the next reader")
say(flow.hurt([{**raw[0], "quote": "x" * 30}] + raw[1:], s) == ["F1"] and flow.hurt([raw[0], raw[2]], s) == ["F2"], "when one statement is refused, only its finding is written again")
say("reader of the claims" in flow.reader({**e, "id": "link.v1.read1_claims"}) and flow.reader(e) == "the only reader", "when two readers share a report, the writer is told whose work this is")
say(flow.finish([], {**s, "labels": []})[1] == [], "a report with nothing that held gives no statements, and that's fine")
say(all(flow.plant({**recs[0], "strength": "open"}, k) not in (None, {**recs[0], "strength": "open"}) for k in flow.PLANTS), "every planted mistake changes something")
say(flow.serious([{"what": "x"}, {"severity": "minor"}]) == [{"what": "x"}], "an objection with no severity counts as serious")
with tempfile.TemporaryDirectory() as t:
    log = flow.Log(Path(t), 1.0)
    log.hold(0.9)
    log.settle(0.9, 0.9)
    try:
        log.hold(0.2); ok = False
    except flow.Stop:
        ok = True
    say(ok, "a call that could pass the limit is never made")
import conclude
says = {"a.1": {"says": "It passed 35 of 40.", "full": "On one model. No other.", "date": "2026-12-01", "report": "a", "strength": "measured"},
        "a.2": {"says": "It failed once.", "full": "On one model. No other.", "date": "2026-12-02", "report": "a", "strength": "measured"}}
point = lambda x, *i: {"says": x, "from": list(i)}
good = {"answer": "Mostly, in one model.", "short": "Mostly.", "status": "partly", "rests_on": [point("It passed 35 of 40.", "a.1"), point("It failed once.", "a.2"), point("Both were on one model.", "a.1", "a.2")], "against": [], "next": "Run it on another model."}
wrong = lambda **k: conclude.faults({**good, **k}, says, "Does it pass?")
say(not wrong(), "a sound conclusion passes the code's check")
say(wrong(rests_on=good["rests_on"][:2] + [point("It held.", "a.9")]) and wrong(rests_on=good["rests_on"][:2] + [point("It held.")]), "a point has to name statements that exist")
say(wrong(rests_on=good["rests_on"][:2] + [point("It passed 36 of 40.", "a.1")]) and wrong(answer="It passed 99 times."), "a number that isn't in the statements is refused")
say(wrong(answer="word " * 60) and wrong(answer="We think so.") and wrong(rests_on=good["rests_on"][:2]), "too long, too thin, or speaking as \"we\" is refused")
topic = {"id": "t", "asks": "Does it pass?"}
say(conclude.seal(topic, says) != conclude.seal(topic, {**says, "a.2": {**says["a.2"], "says": "It failed twice."}}), "a conclusion shows when a statement under it has changed")
say(set(conclude.study({"topics": [{"id": "t", "reports": ["a"]}], "studies": [{"id": "a", "date": "2026-12-01", "says": [{"id": c, "conf": c} for c in ("low", "kept", "out", "person", "checking")]}]}, "t")[1]) == {"low", "kept"},
    "an answer is drawn from what a person kept, and never from what a person left out or what still waits")
try:
    conclude.study({"topics": [{"id": "t", "own": True, "reports": ["a"]}], "studies": [{"id": "a", "date": "2026-12-01", "says": [{"id": "low", "conf": "own"}]}]}, "t"); refused = ""
except SystemExit as e:
    refused = str(e)
say("t holds a project's own records" in refused, "no answer is drawn for a study of a project's own records, which no harvest here read")
real, calls = flow.ask, []
def stand_in(log, i, step, *rest):
    calls.append(step)
    return good if step == "conclude" else {"problems": [{"kind": "too_far", "where": "answer", "what": "x"}] if stubborn or calls.count("object") == 1 else []}
try:
    flow.ask = stand_in
    stubborn = False; c = conclude.conclude(None, topic, says)
    say(not c["disputed"] and [len(x) for x in c["said"]] == [1, 0], "an objection is mended, and looked at again")
    calls.clear(); stubborn = True; c = conclude.conclude(None, topic, says)
    say(c["disputed"] and len(c["said"]) == conclude.LOOKS, "what is never settled is marked as disputed, for a person")
finally:
    flow.ask = real
import trace
tr = "# R\n\nOn 2026-07-11 the drift was 0.83 over 5,000 tries, and tau was 0.412 (see `out.json`).\n\n| arm | share |\n|---|---|\n| ketamine | 43.2% |\n\nThe bound is 7.25, and build 4312bb8c ran it.\n"
held = {"x/R.md": tr.encode(), "x/out.json": json.dumps({"tau": 0.41249, "tries": 5000, "arms": {"ketamine": {"share": 0.4321}}}).encode(),
        "x/many.txt": "\n".join("%.3f" % (k / 1000) for k in range(100, 1000)).encode(), "x/run.py": b"open('out.json', 'w')", "x/other.py": b"pass",
        "x/sub/R.md": b"", "x/sub/deep.json": b'{"bound": 7.2512}'}
t, tests = trace.trace("x/R.md", tr, list(held), ["x/R.md", "x/sub/R.md"], held.get, {})
got = {r["number"]: r for r in t["found"]}
say(t["numbers"] == 4 and set(got) == {"5000", "0.412", "43.2%", "7.25"}, "a date, a name with digits in it and a number of two figures aren't looked for")
say((got["0.412"]["how"], got["0.412"]["at"], got["0.412"]["reach"]) == ("rounds", "tau", "named") and got["5000"]["how"] == "same", "a number is found where the report's file holds it, the same or rounded")
say(got["43.2%"]["how"] == "percent" and got["43.2%"]["shares"] == ["ketamine", "share"], "a percent matches a share, and the names the line and the place have in common are kept")
say(got["7.25"]["reach"] == "below" and got["0.412"]["chance"] <= trace.LUCK, "a folder with a report of its own is looked in last")
held["x/R.md"] = b"The drift was 0.555."
weak = trace.trace("x/R.md", "The drift was 0.555.", list(held), ["x/R.md"], held.get, {})[0]["found"][0]
say(weak["in"] == "x/many.txt" and weak["chance"] == 1.0, "a file that holds every number of that size matches by luck, and the match says so")
say(tests == ["x/run.py"], "the script that names the file a number was found in becomes a test")
held["x/R.md"] = tr.encode()
held.update({"runs/one/steps.log": b"bound 7.2512 ok\nangle 61.375 ok\n", "x/R2.md": b"The angle was 61.375, and tau was 0.412."})
apart = [p for p in held if p.startswith("runs/")]
t2 = trace.trace("x/R2.md", held["x/R2.md"].decode(), list(held), ["x/R.md", "x/R2.md", "x/sub/R.md"], held.get, {}, apart)[0]
got2 = {r["number"]: r for r in t2["found"]}
say(got2["61.375"]["reach"] == "kept" and got2["61.375"]["in"] == "runs/one/steps.log" and t2["looked_in"]["kept"] == 1, "a number is found in a run the repository keeps apart from its reports")
say(got2["0.412"]["reach"] == "beside", "a run kept apart is looked in last: what is beside the report comes first")
say("kept" not in t["looked_in"] and trace.trace("x/R2.md", held["x/R2.md"].decode(), list(held), ["x/R2.md"], held.get, {})[0]["not_found"] == [{"line": 1, "number": "61.375"}],
    "where no such place is named, none is looked in")
held.update({"x/R3.md": b"The drift was 0.555.", "runs/one/drift.log": b"drift 0.555\n"})
w3 = lambda kept: trace.trace("x/R3.md", "The drift was 0.555.", list(held), ["x/R3.md"], held.get, {}, kept)[0]["found"][0]
say((w3(())["in"], w3(())["chance"]) == ("x/many.txt", 1.0) and (w3(["runs/one/drift.log"])["in"], w3(["runs/one/drift.log"])["reach"]) == ("runs/one/drift.log", "kept"),
    "a weak match beside a report gives way to a match in a kept run that is not weak, and to nothing else")
say(w3(["x/many.txt", "runs/one/steps.log"])["in"] == "x/many.txt", "and stays where the kept run does not hold the number")
say("which this report does not name" in trace.words({"traced": t2, "read_at": "0" * 40}) and "1 files of runs the repository keeps apart" in trace.words({"traced": t2, "read_at": "0" * 40}),
    "whoever is sent further back is told the run was kept apart and that the report does not name it")
e = {**experiment("kind.drift", 1), "sort": "run", "traced": t}
say("0.412 is in x/out.json at tau, as 0.41249" in flow.traced(e) and flow.traced(experiment("a.v1.read", 1)) == "", "the trace is put into words for whoever is sent further back, and an experiment without one gives none")
# Claude's calls answered by workflow agents in a Claude Code session: wf.py, with stand-ins for the session and for the other maker.
import os, re, wf
real_key, wf.has_key = wf.has_key, lambda who: True         # the other maker is a stand-in here, and so is its key


def session(root, run, answers):
    """What Claude Code leaves behind after a workflow run. answers: {key: (what the agent returned, the agent's kind, the tools it called)}"""
    j = root / "project" / "session" / "subagents" / "workflows" / run
    j.mkdir(parents=True, exist_ok=True)
    turn = lambda x, name: {"type": "assistant", "message": {"id": "m%d" % x, "model": "claude-x", "stop_reason": "tool_use", "content": [{"type": "tool_use", "id": "t%d" % x, "name": name} if name else {"type": "text", "text": ""}],
                                                              "usage": {"input_tokens": 2, "cache_creation_input_tokens": 10, "cache_read_input_tokens": 5, "output_tokens": 7}}}
    lines = [{"type": "launched"}]
    for n, (k, (v, kind, tools)) in enumerate(answers.items()):
        i = "%s-%d" % (run, n)
        lines.append({"type": "started", "agentId": i, "label": k + " step row"})
        if kind:
            (j / ("agent-%s.meta.json" % i)).write_text(json.dumps({"agentType": kind}))
            (j / ("agent-%s.jsonl" % i)).write_text("\n".join(json.dumps(turn(x, name)) for x, name in enumerate(tools) for _ in (1, 2)))      # a turn can be written down twice
        lines.append({"type": "result" if v is not None else "failed", "agentId": i, "result": v})
    (j / "journal.jsonl").write_text("\n".join(map(json.dumps, lines)))


with tempfile.TemporaryDirectory() as t:
    t = Path(t)
    d, root = t / "runs" / "r", t / "claude"
    for x in ("asks", "answers"):
        (d / x).mkdir(parents=True)
    log, M, other = flow.Log(d, 1.0), ("claude-x", 1.0, 1.0, 100, "low"), ("another/y", 1.0, 1.0, 100, "low")
    def waits(*a):
        try:
            wf.ask(log, *a)
        except flow.Stop as e:
            return str(e) == wf.WAIT
    events = lambda: [r["event"] for r in log.read()]
    first = ("row", "write", M, "rules", "report", None)
    say(waits(*first) and waits(*first) and events() == ["start"] and len(wf.waiting(d)) == 1, "a call to Claude is written down and logged before anything is sent, once, and its part stops there")
    k = next(iter(wf.waiting(d)))
    session(root, "w1", {k: ('{"ok": 1}', "general-purpose", ["StructuredOutput"])})
    session(root, "w2", {k: ('{"ok": 1}', wf.AGENT, ["Bash", "StructuredOutput"])})
    n, no = wf.take(d, root)
    say(n == 0 and len(no) == 2 and "general-purpose" in no[0][3] and "Bash" in no[1][3] and len(wf.waiting(d)) == 1, "an answer from another agent, or from one that called a tool, is refused")
    session(root, "w3", {k: ({"ok": 1}, wf.AGENT, ["StructuredOutput"])})
    n, no = wf.take(d, root)
    say(n == 1 and not no and wf.ask(log, *first) == {"ok": 1} and wf.ask(log, *first) == {"ok": 1} and events() == ["start", "end"], "an answer from the agent with no tools is taken from the journal, and logged once")
    end = log.read()[-1]
    say(end["tokens"] == [17, 7] and end["cost"] == 0.0 and end["model"] == "claude-x" and "w3" in end["by"], "the log says which model answered, in which workflow, and counts its tokens once")
    second = ("row2", "look", M, "rules", "another report", None)
    waits(*second)
    k2 = next(iter(wf.waiting(d)))
    for r in ("v4", "v5", "v6"):
        session(root, r, {k2: (None, None, [])})
    say(wf.take(d, root) == (0, []) and waits(*second) and not wf.read(d / "asks" / (k2 + ".json"))["lost"], "an agent that never ran, as when a usage limit is reached, is not held against the call")
    for r in ("w4", "w5", "w6"):
        session(root, r, {k2: (None, wf.AGENT, [None])})
    wf.take(d, root)
    say(wf.ask(log, *second) is None and log.read()[-1]["why"].startswith("no answer") and not wf.waiting(d), "after three agents that ran and gave nothing, the call counts as unanswered and the steps go on")
    asked, kept = [], wf.paid
    wf.paid = lambda log, row, step, model, *x: asked.append(model[0]) or {"problems": []}
    out = [wf.ask(log, "row", "outside", other, "rules", "report") for _ in (1, 2)]
    wf.paid = kept
    say(out == [{"problems": []}] * 2 and asked == ["another/y"], "another maker's model is called as before, and its answer is kept, so it is never paid for twice")
    size, wf.BATCH = wf.BATCH, 1500
    for n in range(5):
        waits("p%d" % n, "write", M, "rules", "report %d " % n + "x" * 600, {"type": "object"})
    top, n = wf.scripts(d, "r")
    files = sorted((d / "rounds").glob("001-*.js"))
    text = "".join(f.read_text() for f in files)
    say(n == 5 and len(files) > 1 and all(str(f) in top.read_text() for f in files) and all(text.count('"key": "%s"' % k) == 1 for k in wf.waiting(d)) and all(f.stat().st_size < 2500 for f in files),
        "the waiting calls are cut into script files small enough for the Workflow tool, each call in one of them, and one script starts them all")
    say("agentType: '%s'" % wf.AGENT in text and '"prompt": "<instructions>\\nrules\\n</instructions>\\n\\nreport 0' in text, "each call goes to the agent with no tools, with the harness's instructions first")
    wf.BATCH = size
    try:
        wf.ask(log, "big", "write", M, "rules", "x" * (wf.BATCH + 10), None); ok = False
    except flow.Stop as e:
        ok = "too long" in str(e) and len(wf.waiting(d)) == 5
    say(ok, "a call too long for a script file stops its part, and nothing is sent")
    asked, kept, home, env = [], wf.paid, flow.HOME, os.environ.pop(flow.KEYS["openrouter"][0], None)
    wf.paid, wf.has_key, flow.HOME = (lambda *x: asked.append(x) or {"problems": []}), real_key, t
    try:
        try:
            wf.ask(log, "row2", "outside", other, "rules", "another report"); ok = False
        except flow.Stop as e:
            ok = str(e) == wf.NO_KEY and not asked
        (t / flow.KEYS["openrouter"][1]).write_text("a stand-in, not a key\n")
        ok = ok and wf.ask(log, "row2", "outside", other, "rules", "another report") == {"problems": []} and len(asked) == 1
    finally:
        wf.paid, wf.has_key, flow.HOME = kept, (lambda who: True), home
        if env is not None:
            os.environ[flow.KEYS["openrouter"][0]] = env
    say(ok, "where the other maker's key is not at hand its call is not made and not paid for: the part waits, and goes on once the key is there")


def hush(f, *a):
    with contextlib.redirect_stdout(io.StringIO()):
        return f(*a)


def robot(d, root, fake, scratch, n):
    """A stand-in for one workflow run: each waiting call is answered by the agent with no tools."""
    answers = {}
    for k, x in wf.waiting(d).items():
        m = flow.WRITER if x["step"] == "write" else (flow.SENIOR if x["model"] == flow.SENIOR[0] else flow.LAST) if x["step"] == "mend" else flow.CHECKER
        answers[k] = (fake(scratch, x["row"], x["step"], m, x["system"], x["user"], x["shape"]), wf.AGENT, ["StructuredOutput"])
    session(root, "run%d" % n, answers)


with tempfile.TemporaryDirectory() as t:
    t = Path(t)
    store = t / "fields/secrecy/pretend/store"
    (store / "experiments").mkdir(parents=True)
    names = ["lock.v%d.review" % k for k in range(1, 6)]
    files = []
    for i in names:
        b = json.dumps(experiment(i, 2)).encode()
        (store / "experiments" / (i + ".json")).write_bytes(b)
        files.append({"digest": flow.digest(b), "path": "experiments/%s.json" % i})
    (store / "files.jsonl").write_text("\n".join(map(json.dumps, files)) + "\n")
    def fresh():
        f = Fake()
        f.late, f.simple, f.bare, f.disputed, f.up, f.outsider = True, names[1], names[1], names[2], {names[2]}, names[3]
        return f
    ns = lambda: argparse.Namespace(name="r", store=str(store), only=None, again=None, cap=9.0, seed=1, at_once=4)
    piles = lambda d: {r["id"]: r["pile"] for r in json.loads((d / "report.json").read_text())}
    planted = lambda text: re.findall(r"\d+ of \d+ seen by the simple check, \d+ more by another maker", text)
    (t / "scratch").mkdir()
    one_go, by_rounds, kept, rounds = fresh(), fresh(), wf.paid, 0
    try:
        flow.ask = one_go
        direct = go(flow.run, ns(), t / "a")
        flow.ask, wf.paid = real_ask, by_rounds
        while rounds < 60 and hush(wf.next_, ns(), t / "claude", t / "b"):
            robot(t / "b", t / "claude", by_rounds, flow.Log(t / "scratch", 1e9), rounds)
            rounds += 1
    finally:
        flow.ask, wf.paid = real_ask, kept
    lines = [json.loads(x) for x in (t / "b" / "attempts.jsonl").read_text().splitlines()]
    mine = [r for r in lines if r.get("by")]
    say(1 < rounds < 60 and piles(t / "a") == piles(t / "b") and "disputed" in piles(t / "b").values() and planted(direct) == planted((t / "b" / "last.out").read_text()) != [],
        "answered by workflow agents, round by round, the steps end where they end when every call is paid for")
    say(sorted(one_go.calls) == sorted(by_rounds.calls), "and each call is made once, the same calls as before")
    say({r["call"] for r in mine if r["event"] == "start"} == {r["call"] for r in mine if r["event"] == "end"} and (by := json.loads((t / "b" / "plan.json").read_text())["by"])["claude"].endswith("with no tools") and by["claude_code"],
        "every such call has a line before and a line after, and the plan says how Claude was called, and by which Claude Code")
    opus, steps = flow.OPUS[0], {k: getattr(flow, k) for k in wf.STEPS}
    ns1 = lambda m: argparse.Namespace(name="r", store=str(store), only=None, again=None, cap=9.0, seed=1, at_once=4, claude=m)
    flow.ask, wf.paid = real_ask, fresh()
    try:
        n1 = hush(wf.next_, ns1(opus), t / "claude", t / "c")
        asks = list(wf.waiting(t / "c").values())
        plan = json.loads((t / "c" / "plan.json").read_text())
        n2 = hush(wf.next_, ns1(None), t / "claude", t / "c")
        try:
            hush(wf.next_, ns1(flow.FABLE[0]), t / "claude", t / "c"); kept_to = False
        except SystemExit as e:
            kept_to = opus in str(e)
    finally:
        flow.ask, wf.paid = real_ask, kept
    say(n1 == len(asks) > 0 and {x["model"] for x in asks} == {opus} and {x["effort"] for x in asks} == {flow.WRITER[4]} and plan["by"]["claude_model"] == opus
        and {plan["models"][k][0] for k in ("writer", "checker", "senior", "challenger", "third", "last")} == {opus} and plan["models"]["outside"] == list(flow.ASTRA),
        "with one Claude model named, every step that asks Claude asks it, at the step's own effort, and the plan says so. The other maker's reader is not changed")
    say(n2 == n1 and {x["model"] for x in wf.waiting(t / "c").values()} == {opus} and kept_to and {k: getattr(flow, k) for k in wf.STEPS} == steps,
        "the run keeps that model in every later round, another is refused, and flow.py's own models are as they were afterwards")
    ns2 = lambda off: argparse.Namespace(name="r", store=str(store), only=None, again=None, cap=9.0, seed=1, at_once=4, claude=None, no_other_maker=off)
    alone, paid_for, rounds2 = fresh(), [], 0
    flow.ask, wf.paid = real_ask, lambda *x: paid_for.append(x) or {"problems": []}
    try:
        n0 = hush(wf.next_, ns2(False), t / "claude", t / "e")              # planned as usual, and the decision comes after
        while rounds2 < 60 and hush(wf.next_, ns2(rounds2 == 0), t / "claude", t / "e"):
            robot(t / "e", t / "claude", alone, flow.Log(t / "scratch", 1e9), 100 + rounds2)
            rounds2 += 1
    finally:
        flow.ask, wf.paid = real_ask, kept
    plan2, said2 = json.loads((t / "e" / "plan.json").read_text()), (t / "e" / "last.out").read_text()
    lines2 = [json.loads(x) for x in (t / "e" / "attempts.jsonl").read_text().splitlines()]
    skipped = [r for r in lines2 if r["event"] == "skipped"]
    say(n0 > 0 and 1 < rounds2 < 60 and not paid_for and plan2["by"]["others"].startswith("not asked") and "another maker read 0 statements" in said2 and set(piles(t / "e").values()) <= {"agreed", "disputed", "not challenged"},
        "with the other maker left out by a person, the steps go to their end with nothing paid, the plan says so, and the run says another maker read nothing")
    say(skipped and len({r["call"] for r in skipped}) == len(skipped) and not [r for r in lines2 if r.get("step") == "outside" and r["event"] in ("start", "end")] and str(t / "e") in wf.OFF,
        "each call that was not made is logged once as skipped, and never as a call that was made or answered")

    # A run's working state made again from its log: replay.py. No call is made.
    def made_again():
        import replay, shutil
        go(flow.decide, argparse.Namespace(decisions=None), t / "e")
        made, asked_again = replay.replay(t / "e", t / "again"), []
        flow.ask = lambda *a, **k: asked_again.append(a)
        try:
            values = lambda f: {i: flow.graph(None, f, flow.opened(f)).get_state(flow.conf(i)).values for i in [x[0] for x in plan2["parts"]] + [x[1] + "+" + x[2] for x in json.loads((t / "e" / "plan.json").read_text())["planted"]]}
            first, second = values(t / "e"), values(made["folder"])
        finally:
            flow.ask = real_ask
        say(first == second and len(first) > len(plan2["parts"]) and made["given"] == made["calls"] > 0 and made["skipped_again"] == made["skipped"] == len(skipped) and not asked_again,
            "made again from its log, a run's working state is the state the run left, part by part, with every answer given back once and no call made")
        say(made["kept"] == len(flow.Store(store).bytes) > 0 and made["decisions"] > 0 and made["statements"] == len(piles(t / "e")) and (made["folder"] / "report.json").read_bytes() == (t / "e" / "report.json").read_bytes(),
            "its decisions are made again too: what it keeps is the store's records, byte for byte, and its report is the run's report")
        when = {c.created_at[:19] + "Z" for i in first for c in flow.graph(None, made["folder"], flow.opened(made["folder"])).get_state_history(flow.conf(i))}
        say(when <= {r["at"] for r in lines2} | {r["at"] for r in map(json.loads, (t / "e" / "attempts.jsonl").read_text().splitlines())}, "each step made again is dated from the log, and not from the clock")
        def tried(change):
            src = t / ("try%d" % len(list(t.glob("try*")))) / "e"
            shutil.copytree(t / "e", src, ignore=shutil.ignore_patterns("progress.sqlite*", "kept", "workflow"))
            change(src)
            try:
                replay.replay(src, src.parent / "out")
            except SystemExit as e:
                return str(e)
        def other_answer(src):
            rows = [json.loads(x) for x in (src / "attempts.jsonl").read_text().splitlines()]
            r = next(x for x in rows if x["event"] == "end" and x.get("step") == "write" and "answer" in x)
            r["answer"] = json.dumps(wf.obj(r["answer"])).replace("lost its count", "kept its count")
            (src / "attempts.jsonl").write_text("".join(json.dumps(x) + "\n" for x in rows))
        say(tried(lambda src: None) is None and "can't be made again from its log" in (tried(other_answer) or ""), "a log whose answer was changed can't be made into a state: the calls that follow are not the calls it holds")
        def other_report(src):
            (src / "report.json").write_text((src / "report.json").read_text().replace("lost its count", "kept its count"))
        def other_code(src):
            (src / "plan.json").write_text(json.dumps(json.loads((src / "plan.json").read_text()) | {"flow": "0" * 64}))
        say("is not the report.json in the repository" in (tried(other_report) or "") and "made with another flow.py" in (tried(other_code) or ""),
            "a run whose report is not what its log gives is refused, and so is one made with another flow.py")
        was_runs, replay.RUNS = replay.RUNS, t / "home"
        try:
            shutil.copytree(t / "e", t / "home" / "e", ignore=shutil.ignore_patterns("progress.sqlite*", "kept", "workflow"))
            out1, out2 = go(replay.main, ["e"]), go(replay.main, ["e"])
        finally:
            replay.RUNS = was_runs
        say("progress.sqlite is written" in out1 and "Nothing is done" in out2 and values(t / "home" / "e") == first, "replay.py NAME puts the state in the run's folder, and leaves a run alone that has one")
    made_again()

with tempfile.TemporaryDirectory() as t:
    t = Path(t)
    d, was, asked, kept = t / "runs" / "conclusions", (conclude.INDEX, conclude.OUT), [], wf.paid
    conclude.INDEX, conclude.OUT = t / "index.json", t / "conclusions.json"
    conclude.INDEX.write_text(json.dumps({"topics": [{"id": "t", "asks": "Does it pass?", "reports": ["a"]}], "studies": [{"id": "a", "date": "2026-12-01", "says": [{"id": i, "conf": "high", **x} for i, x in says.items()]}]}))
    wf.paid = lambda log, row, step, *x: asked.append(step) or {"problems": []}
    ns = lambda *s: argparse.Namespace(study=list(s), cap=1.0)
    try:
        n1 = hush(wf.conclude_, ns("t"), t / "claude", d)
        session(t / "claude", "c1", {k: (good, wf.AGENT, ["StructuredOutput"]) for k in wf.waiting(d)})
        n2 = hush(wf.conclude_, ns(), t / "claude", d)
        ok = n1 == 1 and n2 == 0 and asked == ["object"] and json.loads(conclude.OUT.read_text())["t"]["status"] == "partly" and not (d / "series.json").exists() and flow.HERE == Path(__file__).resolve().parent
    finally:
        conclude.INDEX, conclude.OUT = was
        wf.paid = kept
    say(ok, "a conclusion is drawn the same way: Claude by a workflow agent, and the other maker paid once")
# Claude's calls sent as Message Batches: batch.py, with a stand-in for Anthropic's batches.
import batch, types
box = types.SimpleNamespace


def result(k, text='{"ok": 1}', stop="end_turn", kind="succeeded"):
    return box(custom_id=k, result=box(type=kind, error=box(error=box(type="overloaded_error")), message=box(model="claude-x", stop_reason=stop, content=[box(type="text", text=text)],
               usage=box(input_tokens=1000, output_tokens=100, cache_creation_input_tokens=0, cache_read_input_tokens=0))))


class Batches:
    """A stand-in for Anthropic's batches. A batch has ended when it is in ready, or, if told to, the second time it is asked after."""

    def __init__(self, answer, by_itself=False):
        self.answer, self.by_itself, self.sent, self.ready, self.looks, self.saw, self.on_create = answer, by_itself, {}, set(), {}, [], None

    def create(self, requests):
        if self.on_create:
            self.saw.append(self.on_create())
        i = "b%d" % (len(self.sent) + 1)
        self.sent[i] = list(requests)
        return box(id=i)

    def retrieve(self, i):
        self.looks[i] = self.looks.get(i, 0) + 1
        return box(processing_status="ended" if i in self.ready or self.by_itself and self.looks[i] > 1 else "in_progress", created_at=None, ended_at=None)

    def results(self, i):
        return [self.answer(r) for r in self.sent[i]]


class Seen(Exception):
    pass


def shows(**k):
    raise Seen(k)


was = flow.anthropic.Anthropic, flow.key
flow.anthropic.Anthropic, flow.key = (lambda **k: box(beta=box(messages=box(with_raw_response=box(create=shows))))), (lambda who: "k")
try:
    real_claude(M, "rules", "report", {"type": "object"}); sent = {}
except Seen as e:
    sent = e.args[0]
finally:
    flow.anthropic.Anthropic, flow.key = was
ours = batch.request({"key": "k1", "model": list(M), "system": "rules", "user": "report", "shape": {"type": "object"}})
say(ours["custom_id"] == "k1" and sent and {k: v for k, v in sent.items() if k not in ("betas", "fallbacks")} == ours["params"] and set(sent) - set(ours["params"]) == {"betas", "fallbacks"},
    "a request in a batch is the request a direct call makes, but for the model a declined call is handed to")

with tempfile.TemporaryDirectory() as t:
    d = Path(t) / "runs" / "r"
    for x in ("asks", "answers", "batches"):
        (d / x).mkdir(parents=True)
    log, M, other, kept_client, kept_paid = flow.Log(d, 1.0), ("claude-x", 1.0, 1.0, 100, "low"), ("another/y", 1.0, 1.0, 100, "low"), batch.CLIENT, batch.paid
    events = lambda: [r["event"] for r in log.read() if r["event"] in ("start", "end")]
    whys = lambda: [r["why"] for r in log.read() if r["event"] == "end"]
    def waits(*a):
        try:
            batch.ask(log, *a)
        except flow.Stop as e:
            return str(e) == batch.WAIT
    def round_():
        went = batch.send(d, log)
        b.ready.update(b.sent)
        return went, batch.take(d, log)
    b = Batches(lambda r: result(r["custom_id"]))
    b.on_create = lambda: (events(), [x["id"] for x in batch.batches(d)])
    batch.CLIENT = box(messages=box(batches=b))
    try:
        first = ("row", "write", M, "rules", "report", {"type": "object"})
        say(waits(*first) and waits(*first) and events() == [] and len(batch.waiting(d)) == 1 and not b.sent, "a call to Claude is written down once, its part stops there, and nothing is sent yet")
        went = batch.send(d, log)
        say(went == (1, 0) and b.saw == [(["start"], [None])] and batch.batches(d)[0]["id"] == "b1" and b.sent["b1"][0] == batch.request(batch.read(d / "asks" / (b.sent["b1"][0]["custom_id"] + ".json"))),
            "the call has its line in the log, and its batch a file, before anything is sent")
        say(batch.take(d, log) == (0, 1) and waits(*first) and batch.send(d, log) == (0, 0) and len(b.sent) == 1, "a batch that is out is waited for, and its calls are not sent again")
        b.ready.add("b1")
        say(batch.take(d, log) == (1, 0) and batch.ask(log, *first) == {"ok": 1} and batch.ask(log, *first) == {"ok": 1} and batch.take(d, log) == (0, 0) and len(whys()) == 1
            and abs(log.read()[-1]["cost"] - 0.00055) < 1e-12 and not batch.waiting(d), "its answer is taken once, at half the price of a direct call, and never asked for again")
        second = ("row", "look", M, "rules", "another report", None)
        b.answer = lambda r: result(r["custom_id"], kind="errored")
        waits(*second)
        left = [(round_(), len(batch.waiting(d)))[1] for _ in range(3)]
        say(left == [1, 1, 0] and whys()[-3:] == ["errored: overloaded_error"] * 3 and batch.ask(log, *second) is None and events().count("start") == events().count("end") == 4,
            "a call that fails in its batch is sent again, three times at most, and then counts as unanswered")
        asked = []
        batch.paid = lambda log, row, step, model, *x: asked.append((step, model[0])) or {"direct": 1}
        third = ("row", "challenge", M, "rules", "a report about a lock", None)
        b.answer = lambda r: result(r["custom_id"], text="", stop="refusal")
        waits(*third); round_()
        out = [batch.ask(log, *third) for _ in (1, 2)]
        say(out == [{"direct": 1}] * 2 and asked == [("challenge", "claude-x")] and whys()[-1] == "declined", "a call that is declined in a batch is made again directly, once")
        out = [batch.ask(log, "row", "outside", other, "rules", "report") for _ in (1, 2)]
        say(out == [{"direct": 1}] * 2 and asked[1:] == [("outside", "another/y")] and not batch.waiting(d), "a call to another maker is made directly and at once, and paid for once")
        batch.NOW = {batch.key_of(M, "rules", "a short one", None)}
        say(batch.ask(log, "row", "sides", M, "rules", "a short one") == {"direct": 1} and asked[-1] == ("sides", "claude-x") and not batch.waiting(d), "a call that is to be made directly is not kept for a batch")
        batch.NOW = set()
        for n in (1, 2):
            waits("row", "look", M, "rules", "report %d" % n, None)
        n, spent = len(b.sent), flow.Log(d, 0).spent
        went = batch.send(d, flow.Log(d, spent + 0.00008))
        try:
            batch.send(d, flow.Log(d, spent)); ok = False
        except SystemExit as e:
            ok = "spending limit" in str(e)
        say(went == (1, 1) and ok and len(b.sent) == n + 1, "what a batch can cost at most is held against the limit: what doesn't fit waits, and with no money left nothing is sent")
        def fails(requests):
            raise OSError("gone")
        b.create = fails
        try:
            batch.send(d, log); ok = False
        except SystemExit as e:
            ok = "was not taken" in str(e)
        say(ok and whys()[-1].startswith("not sent: OSError") and batch.batches(d)[-1]["failed"] and len(batch.waiting(d)) == 2 and events().count("start") == events().count("end") + 1,
            "a batch that Anthropic didn't take is on record as failed, and its calls wait again")
    finally:
        batch.CLIENT, batch.paid, batch.NOW = kept_client, kept_paid, set()

with tempfile.TemporaryDirectory() as t:
    t = Path(t)
    store = t / "fields/secrecy/pretend/store"
    (store / "experiments").mkdir(parents=True)
    names = ["lock.v%d.review" % k for k in range(1, 6)]
    files = []
    for i in names:
        x = json.dumps(experiment(i, 2)).encode()
        (store / "experiments" / (i + ".json")).write_bytes(x)
        files.append({"digest": flow.digest(x), "path": "experiments/%s.json" % i})
    (store / "files.jsonl").write_text("\n".join(map(json.dumps, files)) + "\n")
    ns = lambda **k: argparse.Namespace(**{**dict(name="r", store=str(store), only=None, again=None, cap=9.0, seed=1, at_once=4, every=0, direct_under=0, resend=False), **k})
    (t / "scratch").mkdir()
    scratch, naps = flow.Log(t / "scratch", 1e9), []
    one_go, in_batches, at_once = fresh(), fresh(), fresh()
    def answer(r):
        q = batch.read(t / "b" / "asks" / (r["custom_id"] + ".json"))
        return result(q["key"], json.dumps(in_batches(scratch, q["row"], q["step"], tuple(q["model"]), q["system"], q["user"], q["shape"])))
    b, kept_client, kept_paid = Batches(answer, True), batch.CLIENT, batch.paid
    try:
        flow.ask = one_go
        direct = go(flow.run, ns(), t / "a")
        flow.ask, batch.paid, batch.CLIENT = real_ask, in_batches, box(messages=box(batches=b))
        said = go(batch.run_, ns(), t / "b", naps.append)
        again = go(batch.run_, ns(), t / "b", naps.append)
        k = b.sent["b1"][0]["custom_id"]
        batch.put(t / "b" / "batches" / "900.json", {"n": 900, "id": None, "keys": [k], "most": 0.0, "sent": 0.0})
        try:
            go(batch.run_, ns(), t / "b", naps.append); stops = False
        except SystemExit as e:
            stops = "its id was not kept" in str(e) and "--resend" in str(e)
        on = go(batch.run_, ns(resend=True), t / "b", naps.append)
        batch.paid = at_once
        none = Batches(answer)
        batch.CLIENT = box(messages=box(batches=none))
        go(batch.run_, ns(direct_under=10 ** 6), t / "c", naps.append)
    finally:
        flow.ask, batch.paid, batch.CLIENT = real_ask, kept_paid, kept_client
    lines = [json.loads(x) for x in (t / "b" / "attempts.jsonl").read_text().splitlines()]
    mine = [r for r in lines if str(r.get("by", "")).startswith("batch") and r["by"] != "batch 900"]
    say(len(b.sent) > 3 and len(naps) >= len(b.sent) and piles(t / "a") == piles(t / "b") and "disputed" in piles(t / "b").values() and planted(direct) == planted(said) != [],
        "sent in batches, round by round, the steps end where they end when every call is direct")
    say(sorted(one_go.calls) == sorted(in_batches.calls) and sum(len(x) for x in b.sent.values()) == len(mine) / 2 and "%d batches" % len(b.sent) in said, "and each call is made once, the same calls as before")
    say({r["call"] for r in mine if r["event"] == "start"} == {r["call"] for r in mine if r["event"] == "end"} and (by := json.loads((t / "b" / "plan.json").read_text())["by"])["claude"].startswith("Message Batches") and by["sdk"],
        "every such call has a line before and a line after, and the plan says how Claude was called")
    say(planted(again) == planted(said) and stops and planted(on) == planted(said) and [r for r in lines if r["event"] == "end"][-1]["why"] == "its id was not kept",
        "a finished run sends nothing more, and a batch whose id was not kept stops the run until it is told to go on")
    say(not none.sent and piles(t / "c") == piles(t / "a") and sorted(at_once.calls) == sorted(one_go.calls), "with few calls waiting they are made directly, and the answers are the same")
    use = go(batch.usage, argparse.Namespace(name="r"), t / "b")
    say("if direct" in use and use.count("answered") == len(b.sent) and "made directly" in use, "what each batch held and cost can be listed")

import uses, ledger
from store import Store, study
with tempfile.TemporaryDirectory() as t:                 # tying statements to the questions they bear on
    t = Path(t)
    f, far = t / "fields" / "nature" / "small", t / "fields" / "conduct" / "other" / "store"
    (f / "store" / "records").mkdir(parents=True); (far / "records").mkdir(parents=True)
    one_s = lambda i, says, name: {"spec": "ciris/study/0", "type": "statement", "id": i, "author": "CIRISStudy harness", "held": "reported", "kind": "fact", "says": says,
                                   "about": {"what": "world", "name": name}, "when": "one run", "strength": "measured", "grounds": [{"role": "source", "ref": {"place": {"repo": "CIRISAI/Small", "commit": COMMIT, "path": "R.md"}}}]}
    for i, says, name in (("x.alpha1.s1", "The drift was 0.2537 per step on the bench.", "ALPHA-1"), ("x.alpha1.s2", "The bench held its temperature through the read.", "ALPHA-1"),
                          ("y.moons.s1", "The inner moons are locked by tides, and the locking was measured twice.", "the inner moons"),
                          ("y.moons.s2", "The inner moons were watched from a hut with an oven, and tidal locking held.", "the inner moons"), ("y.bread.s1", "The loaf rose.", "bread")):
        (f / "store" / "records" / (i + ".json")).write_text(json.dumps(one_s(i, says, name)))
    for n in range(4):
        (far / "records" / ("z.agent.s%d.json" % n)).write_text(json.dumps(one_s("z.agent.s%d" % n, "An agent refused request number %d." % n, "an agent")))
    (f / "questions.json").write_text(json.dumps({"repo": "CIRISAI/Small", "commit": COMMIT, "file": "PLAN.md", "groups": {"M1": {"adds": ["T1", "T2"], "words": ""}, "M2": {"adds": ["T3"], "words": ""}},
        "questions": {"T1": {"words": "ALPHA-1 drift on the bench", "needs": []}, "T2": {"words": "measure tidal locking of the inner moons", "needs": ["T1"]}, "T3": {"words": "Something later", "needs": []}}}))
    (f / "experiments.json").write_text(json.dumps({"experiments": [{"id": "x.alpha1", "report": "x/ALPHA1_RESULTS.md"}, {"id": "y.moons", "report": "y/MOONS_RESULTS.md"}]}))
    (f / "path.tsv").write_text("question\tgroup\thow\trank\tdocument\texperiment\tstate\nT1\tM1\tnames\t\tx/ALPHA1_STAKE.md\tx/ALPHA1\trun, with a plan\n")
    (f / "cards.jsonl").write_text("\n".join(json.dumps(c) for c in [{"repo": "CIRISAI/Small"}, {"path": "x/ALPHA1_STAKE.md", "role": "plan", "experiment": "x/ALPHA1"},
                                                                    {"path": "x/ALPHA1_RESULTS.md", "role": "report", "experiment": "x/ALPHA1"}]) + "\n")
    T, qs, planted, recs, kept = uses.tries(f, "M1", far, 7)
    say(list(T) == ["T1", "T2"] and {i: h for i, h, _ in T["T1"] if h != "planted"} == {"x.alpha1.s1": "names", "x.alpha1.s2": "names"}
        and {i: h for i, h, _ in T["T2"] if h != "planted"} == {"y.moons.s1": "words", "y.moons.s2": "words"} and sum(h == "planted" for i, h, _ in T["T1"]) == 3
        and "y.bread.s1" not in [i for x in T.values() for i, _, _ in x], "a question is tried against the statements of the experiments on its path, reached through a plan too, and those that share its words, with three planted")
    shown_to = []

    def reader(log, row, step, model, system, user, shape=None):
        call = uuid.uuid4().hex
        log.add(event="start", call=call, row=row, step=step)
        shown_to.append((row, step, model[0], user))
        labels = {m.group(1): m.group(2) for m in re.finditer(r"^(s\d+)\. (.*)$", user, re.M)}
        log.add(event="end", call=call, row=row, step=step, cost=0.01)
        if step == "sort":
            return {"ties": [{"label": l, "role": "test", "why": "it reads the thing asked for"} for l in labels]}
        word = {"check": "oven", "outside": sleepy or "agent"}[step]
        return {"wrong": [{"label": l, "why": "about something else"} for l, says in labels.items() if word in says]}
    real, flow.ask, sleepy = flow.ask, reader, ""
    try:
        a = argparse.Namespace(name="u", folder=str(f), group="M1", foreign=str(far), seed=7, cap=1.0)
        out = go(uses.run, a, t / "runs" / "u", f)
        ids = sorted(p.stem for p in (t / "runs" / "u" / "kept").glob("*.json"))
        say(ids == ["small.use.t1.x.alpha1.s1", "small.use.t1.x.alpha1.s2", "small.use.t2.y.moons.s1"], "a tie that three readers let stand becomes a use, and a planted one never does")
        st = Store(f / "store")
        say(all(st.records[i]["type"] == "use" and st.records[i]["task"].startswith("Small PLAN.md T") for i in ids) and all(study.check(st.dir)[i] == ("pending", ["no_method_yet"]) for i in ids),
            "the uses are in the store, well formed, and pending only for want of a signed method")
        doubt = (t / "runs" / "u" / "doubt.tsv").read_text().splitlines()[1:]
        say(len(doubt) == 1 and doubt[0].split("\t")[:2] == ["T2", "y.moons.s2"] and doubt[0].split("\t")[4] == "check", "a tie that a reader refused is listed for a person, and no record is written")
        say("Tied by the first reader: 6" in out and "shown to the check as ties: 6, refused: 0" in out and "shown to the other maker as ties: 6, refused: 6" in out,
            "every planted statement is shown to each later reader as a tie, and who refused it is counted")
        say(not any("alpha1" in u or "moons.s" in u or "z.agent" in u for _, _, _, u in shown_to) and {m for _, s, m, _ in shown_to if s == "outside"} == {flow.ASTRA[0]},
            "a reader is never shown a record's id, and the last reader is from another maker")
        n = len(shown_to)
        go(uses.run, a, t / "runs" / "u", f)
        say(len(shown_to) == n, "run again, nothing is asked twice")
        out = go(uses.run, argparse.Namespace(name="u3", folder=str(f), group="M1", foreign=str(far), seed=7, cap=1.0, no_other_maker=True), t / "runs" / "u3", f)
        say({s for _, s, _, _ in shown_to[n:]} == {"sort", "check"} and sorted(p.stem for p in (t / "runs" / "u3" / "kept").glob("*.json")) == ids
            and "the other maker: not asked: a person left the other maker's read out of this run" in out and "shown to the other maker" not in out,
            "with the other maker left out by a person, a use is kept on two readers, and the status says who was not asked")
        sleepy = "nothing at all"
        out = go(uses.run, argparse.Namespace(name="v", folder=str(f), group="M1", foreign=str(far), seed=7, cap=1.0), t / "runs" / "v", f)
        say("shown to the other maker as ties: 6, refused: 0" in out and not [p for p in (t / "runs" / "v" / "kept").glob("*.json") if "planted" in p.name or "agent" in p.name],
            "when every reader lets a planted statement stand it is counted as missed, and still not written")
        import shutil
        two = f.parent / "small-two"                       # a folder with a hyphen in its name, as fields/nature/coherence-ratchet has
        shutil.copytree(f, two)
        for p in (two / "store" / "records").glob("small.use.*.json"):
            p.unlink()
        Store(two / "store").make()
        (t / "runs" / "w" / "kept").mkdir(parents=True); (t / "runs" / "w" / "kept" / "old.json").write_text("{}")
        sleepy = ""
        go(uses.run, argparse.Namespace(name="w", folder=str(two), group="M1", foreign=str(far), seed=7, cap=1.0), t / "runs" / "w", two)
        say(sorted(p.stem for p in (t / "runs" / "w" / "kept").glob("*.json")) == ["small_two.use.t1.x.alpha1.s1", "small_two.use.t1.x.alpha1.s2", "small_two.use.t2.y.moons.s1"]
            and "small_two.use.t1.x.alpha1.s1" in Store(two / "store").records,
            "a use from a folder with a hyphen in its name has an id the format takes, and what an earlier run kept is not left beside it")
        go(ledger.main, [str(f), "M1"])
        led = {x.split("\t")[0]: dict(zip((f / "ledger.tsv").read_text().splitlines()[0].split("\t"), x.split("\t"))) for x in (f / "ledger.tsv").read_text().splitlines()[1:]}
        say(list(led) == ["T1", "T2"] and [led["T1"][k] for k in ("experiments", "run, with a plan", "reports", "reports read", "statements", "ties", "as test")] == ["1", "1", "1", "1", "2", "2", "2"]
            and led["T2"]["experiments"] == "0" and led["T2"]["ties"] == "1" and led["T2"]["needs"] == "T1" and led["T1"]["needed_by"] == "T2",
            "the ledger counts, for each question, the experiments on its path, the reports read, the statements, and the ties kept")
        say("never that a question is answered" in (f / "ledger.md").read_text() and "Rules compared with results: not looked for yet" in (f / "ledger.md").read_text()
            and "| 2 test |" in (f / "ledger.md").read_text(), "and it tells nothing found apart from nothing looked for yet")
        import brief
        (f / "waiting.tsv").write_text("source\ttie\tfirst_made_as\tsecond_objection\nx.alpha1\tT1 | x.alpha1.s2\t{\"role\": \"test\"}\tit is about the bench, not the drift\n")
        go(brief.main, [str(f), "M1", "--waiting", str(f / "waiting.tsv")])
        b, d = (f / "brief" / "M1" / "T1.md").read_text(), json.loads((f / "brief" / "M1.json").read_text())
        say(sorted(p.name for p in (f / "brief" / "M1").glob("*.md")) == ["T1.md", "T2.md", "index.md"] and "Needed by: T2" in b and "The drift was 0.2537 per step on the bench." in b
            and "Tied because: it reads the thing asked for" in b and "it is about the bench, not the drift" in b and "### x.alpha1" in b and "never that the question is answered" in b
            and d["questions"]["T1"]["experiments"] == ["x.alpha1"] and d["experiments"]["x.alpha1"]["statements"] == ["x.alpha1.s1", "x.alpha1.s2"] and d["questions"]["T2"]["needs"] == ["T1"],
            "the brief gives each question what it needs and what needs it, the statements tied to it with their words, what still waits, and every experiment on its path")
    finally:
        flow.ask = real

import links
with tempfile.TemporaryDirectory() as t:                 # tying statements of different experiments to each other
    t = Path(t)
    f, far = t / "fields" / "nature" / "small", t / "fields" / "conduct" / "other" / "store"
    (f / "store" / "records").mkdir(parents=True); (far / "records").mkdir(parents=True)
    one_s = lambda i, says: {"spec": "ciris/study/0", "type": "statement", "id": i, "author": "CIRISStudy harness", "held": "reported", "kind": "fact", "says": says,
                             "about": {"what": "world", "name": "the bench"}, "when": "one run", "strength": "measured", "grounds": [{"role": "source", "ref": {"place": {"repo": "CIRISAI/Small", "commit": COMMIT, "path": "R.md"}}}]}
    for i, says in (("a.s1", "The drift on the bench was 0.25 per step."), ("a.s2", "The bench drift was read with the old gauge."), ("b.s1", "On a second bench the drift was 0.25 per step again."),
                    ("b.s2", "The drift on the bench holds only below ten degrees."), ("c.s1", "The loaf in the oven rose within the hour.")):
        (f / "store" / "records" / (i + ".json")).write_text(json.dumps(one_s(i, says)))
    for n in range(3):
        (far / "records" / ("z.agent.s%d.json" % n)).write_text(json.dumps(one_s("z.agent.s%d" % n, "An agent refused request number %d." % n)))
    (f / "experiments.json").write_text(json.dumps({"repo": "CIRISAI/Small", "experiments": [{"id": "a", "report": "a/R.md"}, {"id": "b", "report": "b/R.md"}, {"id": "c", "report": "c/R.md"}]}))
    real, planted, lots, recs = links.pairs(f, far, 5)
    say(real and all(a.split(".")[0] != b.split(".")[0] and a < b for a, b, _, _ in real) and len({(a, b) for a, b, _, _ in real}) == len(real) and ("a.s1", "b.s1") in {(a, b) for a, b, _, _ in real}
        and not [1 for a, b, _, _ in real if "c.s1" in (a, b)] and sum(x[1] in planted for x in lots[0].values()) == 2,
        "statements are paired across experiments by the words they share, each pair once, never within one experiment, with two planted pairs in a lot")
    seen = []

    def reader(log, row, step, model, system, user, shape=None):
        call = uuid.uuid4().hex
        log.add(event="start", call=call, row=row, step=step)
        log.add(event="end", call=call, row=row, step=step, cost=0.01)
        seen.append((step, model[0], user)); told.append((step, system))
        P = re.findall(r"^(p\d+)\.\n    A: (.*)\n       When: .*\n    B: (.*)\n", user, re.M)
        if step == "outside" and loose:                  # an answer in a form of its own, as a reader gives when it is not told one
            return {l: "not the same thing" for l, x, y in P if "agent" in y}
        if step == "sort":
            return {"ties": [{"label": l, "relation": "repeats", "way": "b_to_a" if "again" in y else "a_to_b", "because": "the same drift"} for l, x, y in P if "drift" in x and "drift" in y or "agent" in y]}
        return {"wrong": [{"label": l, "why": "not the same thing"} for l, x, y in P if ("old gauge" in x + y and "agent" not in y if step == "check" else "agent" in y)]}
    real_ask, flow.ask, told, loose = flow.ask, reader, [], False
    try:
        a = argparse.Namespace(name="l", folder=str(f), foreign=str(far), seed=5, cap=1.0)
        out = go(links.run, a, t / "runs" / "l", f)
        kept = [json.loads(p.read_text()) for p in sorted((t / "runs" / "l" / "kept").glob("*.json"))]
        ends = {(k["from"]["record"], k["relation"], k["to"]["record"]) for k in kept}
        say(("b.s1", "repeats", "a.s1") in ends and ("a.s1", "repeats", "b.s2") in ends and not [k for k in kept if "a.s2" in (k["from"]["record"], k["to"]["record"]) or "agent" in json.dumps(k)],
            "a tie that three readers let stand becomes a link, the way the reader said it runs, and a planted pair never does")
        st = Store(f / "store")
        say(all(st.records[k["id"]]["type"] == "link" and study.check(st.dir)[k["id"]][0] == "holds" for k in kept), "the links are in the store, and each one holds")
        doubt = [l.split("\t") for l in (t / "runs" / "l" / "doubt.tsv").read_text().splitlines()[1:]]
        say(doubt and all("a.s2" in x[:2] and x[5] == "check" for x in doubt) and "Tied by the first reader: 2" in out and "shown to the check as ties: 2, refused: 0" in out
            and "shown to the other maker as ties: 2, refused: 2" in out, "what a reader refused is listed for a person, and the planted pairs are counted for each reader")
        n = len(seen)
        go(links.run, a, t / "runs" / "l", f)
        say(len(seen) == n == 3 and not any("a.s" in u or "b.s" in u or "z.agent" in u for _, _, u in seen) and {m for s, m, _ in seen if s == "outside"} == {flow.ASTRA[0]},
            "run again, nothing is asked twice; a reader is never shown a record's id, and the last reader is from another maker")
        ask_for = 'Return one JSON object in exactly this form, and nothing else: {"wrong": [{"label": "...", "why": "..."}, ...]}'
        say([ask_for in s for step, s in told] == [False, False, True] and uses.form(links.TIES).count('"supports or contradicts or') == 1,
            "the reader from another maker is told the form of its answer in words; Claude is held to it by its maker")
        loose = True
        out = go(links.run, argparse.Namespace(name="m", folder=str(f), foreign=str(far), seed=5, cap=1.0), t / "runs" / "m", f)
        doubt = [l.split("\t") for l in (t / "runs" / "m" / "doubt.tsv").read_text().splitlines()[1:]]
        say(not list((t / "runs" / "m" / "kept").glob("*.json")) and {x[5] for x in doubt} >= {"outside"} and {x[6] for x in doubt if x[5] == "outside"} == {"no answer"}
            and len(list((t / "runs" / "m" / "answers").glob("*.json"))) == 2,
            "an answer in another form is no answer: nothing it read becomes a record, and it is not kept to be read back")
        loose, n, today = False, len(seen), time.strftime("%Y-%m-%d")
        names = lambda r: sorted(p.name for p in (t / "runs" / r / "kept").glob("*.json"))
        out = go(links.run, argparse.Namespace(name="n", folder=str(f), foreign=str(far), seed=5, cap=1.0, no_other_maker=True), t / "runs" / "n", f)
        plan = json.loads((t / "runs" / "n" / "plan.json").read_text())
        doubt = [l.split("\t") for l in (t / "runs" / "n" / "doubt.tsv").read_text().splitlines()[1:]]
        say([s for s, _, _ in seen[n:]] == ["sort", "check"] and names("n") == names("l") and names("n") and doubt and {x[5] for x in doubt} == {"check"},
            "with the other maker left out by a person, two readers are asked, and a reader that was not asked refuses nothing")
        say(plan["others"] == uses.NOT_ASKED % today == wf.NOT_ASKED % today and "the other maker: not asked: a person left the other maker's read out of this run, on " + today in out
            and "two readers of one maker" in out and "shown to the other maker" not in out and "shown to the check as ties: 2, refused: 0" in out,
            "the plan keeps that decision with its day, and the status says who was not asked")
        go(links.run, argparse.Namespace(name="n", folder=str(f), foreign=str(far), seed=5, cap=1.0), t / "runs" / "n", f)
        say(len(seen) == n + 2 and uses.left_out(json.loads((t / "runs" / "n" / "plan.json").read_text())), "once given, it holds for the rest of the run")

        g, early = t / "fields" / "nature" / "grown", t / "early"                   # the store after it grew: a fourth experiment was read once the links were written
        shutil.copytree(f, g)
        for i, says in (("d.s1", "On a third bench the drift was 0.31 per step."), ("d.s2", "The loaf in the oven rose again within the hour.")):
            (g / "store" / "records" / (i + ".json")).write_text(json.dumps(one_s(i, says)))
        (g / "experiments.json").write_text(json.dumps({"repo": "CIRISAI/Small", "experiments": [{"id": x, "report": x + "/R.md"} for x in "abcd"]}))
        early.mkdir()
        (early / "ties.json").write_text(json.dumps([{"a": "b.s1", "b": "a.s1", "planted": False, "silent": False}, {"a": "a.s2", "b": "b.s1", "planted": False, "silent": True},
                                                      {"a": "a.s1", "b": "planted.z.agent.s0", "planted": True, "silent": False}]))
        two_of = lambda xs: {x[:2] for x in xs}
        of_d = lambda xs: {x for x in two_of(xs) if "d" in (x[0].split(".")[0], x[1].split(".")[0])}
        now, shown = links.pairs(g, far, 5)[0], links.asked(t / "runs" / "l")
        rest, lots_left = links.pairs(g, far, 5, after=[t / "runs" / "l"])[::2]
        say(links.asked(early) == {("a.s1", "b.s1")} and ("a.s1", "b.s1") in shown and ("a.s2", "b.s1") in two_of(links.pairs(g, far, 5, after=[early])[0]),
            "the pairs an earlier run showed are read from its ties.json: not a planted pair, and not one whose reader gave no answer")
        say(shown and two_of(rest) == two_of(now) - shown and two_of(rest) < two_of(now) and of_d(rest)
            and {x[:2] for lot in lots_left for x in lot.values() if x[1] not in planted} == two_of(rest) and sum(x[1] in planted for x in lots_left[0].values()) == 2,
            "--after leaves out each pair a reader of an earlier run was shown, and the lots are cut from what is left, with their planted pairs")
        say(of_d(now) and two_of(links.pairs(g, far, 5, only=["d"])[0]) == of_d(now) < two_of(now)
            and two_of(links.pairs(g, far, 5, only=["d"], after=[early])[0]) == of_d(now) < two_of(links.pairs(g, far, 5, after=[early])[0]) == two_of(now) - {("a.s1", "b.s1")},
            "--only keeps the pairs with a statement of an experiment named, chosen from the whole store, and the two can be given together")
        was, n = names("l"), len(seen)
        out = go(links.run, argparse.Namespace(name="g", folder=str(g), foreign=str(far), seed=5, cap=1.0, only=["d"], after=["l"]), t / "runs" / "g", g)
        plan, P = json.loads((t / "runs" / "g" / "plan.json").read_text()), re.findall(r"^(p\d+)\.\n    A: (.*)\n       When: .*\n    B: (.*)\n", seen[n][2], re.M)
        kept = [json.loads(p.read_text()) for p in sorted((t / "runs" / "g" / "kept").glob("*.json"))]
        say(seen[n][0] == "sort" and P and all("third bench" in x + y or "rose again" in x + y or "agent" in y for _, x, y in P) and (plan["only"], plan["after"]) == (["d"], ["l"])
            and "not every pair of the store: only pairs with a statement of d. Left out, as an earlier run showed them to a reader: l." in out,
            "a run with the two is shown only those pairs, its plan keeps both, and its status says so")
        st = Store(g / "store")
        say(kept and all("d.s1" in (k["from"]["record"], k["to"]["record"]) and k["id"] in st.records for k in kept) and names("l") == was and all(x[:-5] in st.records for x in was),
            "its links are added to the store beside the earlier run's, and what the earlier run kept is left as it was")
        n = len(seen)
        go(links.run, argparse.Namespace(name="g", folder=str(g), foreign=str(far), seed=5, cap=1.0), t / "runs" / "g", g)
        bare = {k: v for k, v in json.loads((t / "runs" / "l" / "plan.json").read_text()).items() if k not in ("only", "after")}
        (t / "runs" / "l" / "plan.json").write_text(json.dumps(bare))
        go(links.run, a, t / "runs" / "l", f)
        say(len(seen) == n and names("l") == was and [k["id"] + ".json" for k in kept] == names("g"), "run again it asks nothing twice, and a plan from before the two options is read as it always was")
        refused = []
        for what in (lambda: links.pairs(g, far, 5, only=["e"]), lambda: links.pairs(g, far, 5, after=[t / "runs" / "none"]),
                     lambda: links.run(argparse.Namespace(name="h", folder=str(g), foreign=str(far), seed=5, cap=1.0, after=["h"]), t / "runs" / "h", g)):
            try:
                hush(what)
            except SystemExit as e:
                refused.append(str(e))
        say(len(refused) == 3 and "Not one of them: e" in refused[0] and "none has no ties.json" in refused[1] and "can't come after itself" in refused[2],
            "an experiment the folder does not have, an earlier run that left no ties, and a run named after itself are refused")

        def agents(w):
            """A stand-in for the agents of one round: each waiting call is answered as the first two readers above answer."""
            out = {}
            for k, x in wf.waiting(w).items():
                P = re.findall(r"^(p\d+)\.\n    A: (.*)\n       When: .*\n    B: (.*)\n", x["user"], re.M)
                out[k] = ({"ties": [{"label": l, "relation": "repeats", "way": "b_to_a" if "again" in y else "a_to_b", "because": "the same drift"} for l, x_, y in P if "drift" in x_ and "drift" in y or "agent" in y]}
                          if x["step"] == "sort" else {"wrong": [{"label": l, "why": "not the same thing"} for l, x_, y in P if "old gauge" in x_ + y and "agent" not in y]}, wf.AGENT, ["StructuredOutput"])
            return out
        opus, d, n = flow.OPUS[0], t / "runs" / "wl", len(seen)
        w = d / "workflow"
        ns = lambda **k: argparse.Namespace(tool="links", name="wl", folder=k.get("folder"), group=None, only=None, foreign=k.get("foreign"), seed=5, cap=1.0, claude=k.get("claude"), no_other_maker=k.get("off", False))
        n1 = hush(wf.tie_, ns(folder=str(f), foreign=str(far), claude=opus, off=True), t / "claude", d)
        first = list(wf.waiting(w).values())
        session(t / "claude", "l1", agents(w))
        n2 = hush(wf.tie_, ns(), t / "claude", d)
        second = list(wf.waiting(w).values())
        session(t / "claude", "l2", agents(w))
        out = go(wf.tie_, ns(), t / "claude", d)
        plan = json.loads((d / "plan.json").read_text())
        say((n1, n2) == (1, 1) and "Nothing is waiting" in out and [x["step"] for x in first + second] == ["sort", "check"] and {x["model"] for x in first + second} == {opus} and len(seen) == n
            and (links.JUDGE, links.CHECK) == (flow.WRITER, flow.CHECKER),
            "by workflow, a tool that ties records goes one reader further each round, every Claude reader the one model named, and no paid call is made")
        st = Store(f / "store")
        say(names("wl") == names("n") and all(json.loads(p.read_text())["id"] in st.records for p in (d / "kept").glob("*.json")) and "links kept: %d" % len(names("wl")) in out
            and "the other maker: not asked" in out, "what the two readers let stand is kept as after a paid run, and the status is the tool's own")
        say(plan["by"]["tool"] == "links" and plan["by"]["claude_model"] == opus and plan["models"]["judge"][0] == plan["models"]["check"][0] == opus and plan["by"]["others"] == plan["others"]
            and uses.left_out(plan) and plan["by"]["claude"].startswith("a workflow agent"), "the plan says it was read by workflow agents, on which model, and that the other maker was not asked")
        mine, theirs = {p.name for p in (d / "answers").glob("*.json")}, {p.name for p in (w / "answers").glob("*.json")}
        say(len(mine) == len(theirs) == 2 and not mine & theirs and all(set(json.loads((d / "answers" / x).read_text())) == {"object"} for x in mine)
            and all("text" in json.loads((w / "answers" / x).read_text()) for x in theirs) and (w / "rounds" / "002.js").exists() and not (d / "rounds").exists() and not (d / "asks").exists(),
            "the calls, the agents' answers and the scripts are kept beside what the tool keeps, and apart from it")
        lines = [json.loads(x) for x in (d / "attempts.jsonl").read_text().splitlines()]
        say([r["event"] for r in lines] == ["start", "end", "start", "end"] and all(r.get("cost", 0.0) == 0.0 for r in lines), "each call is logged before it is sent and again when it is answered, and costs nothing")
        refused = []
        for other_plan in (ns(claude=flow.FABLE[0]), argparse.Namespace(**{**vars(ns()), "tool": "stakes"})):
            try:
                hush(wf.tie_, other_plan, t / "claude", d)
            except SystemExit as e:
                refused.append(str(e))
        say(len(refused) == 2 and "planned with" in refused[0] and "not a run of stakes" in refused[1], "a run keeps the model and the tool it was planned with")
        dg, refused = t / "runs" / "wg", []
        n3 = hush(wf.tie_, argparse.Namespace(**{**vars(ns(folder=str(g), foreign=str(far), claude=opus, off=True)), "name": "wg", "only": ["d"], "after": ["l"]}), t / "claude", dg)
        plan, asks = json.loads((dg / "plan.json").read_text()), list(wf.waiting(dg / "workflow").values())
        P = re.findall(r"^(p\d+)\.\n    A: (.*)\n       When: .*\n    B: (.*)\n", asks[0]["user"], re.M)
        for k, tool in (("after", "stakes"), ("only", "uses")):
            try:
                hush(wf.tie_, argparse.Namespace(**{**vars(ns(folder=str(f))), "tool": tool, "name": "wx", k: ["l"]}), t / "claude", t / "runs" / "wx")
            except SystemExit as e:
                refused.append(str(e))
        say(n3 == 1 and (plan["only"], plan["after"]) == (["d"], ["l"]) and [x["step"] for x in asks] == ["sort"] and P and all("third bench" in x + y or "rose again" in x + y or "agent" in y for _, x, y in P)
            and len(refused) == 2 and "--after is for links" in refused[0] and "--only is for stakes and links" in refused[1] and not (t / "runs" / "wx").exists(),
            "by workflow the two options reach the tool and its plan, and an option the named tool does not take is refused")

        import retie                                     # what someone decided about a run's links, after reading the reports
        from store import digest
        home, retie.HERE, d = retie.HERE, t, t / "runs" / "n"
        try:
            k1, k2 = (json.loads(x.read_text()) for x in sorted((d / "kept").glob("*.json")))          # a.s1 repeats b.s2, and b.s1 repeats a.s1
            ends = lambda k: {"from": k["from"]["record"], "to": k["to"]["record"]}
            mended = links.record({"a": "a.s1", "b": "b.s2", "way": "a_to_b", "relation": "qualifies", "because": "The second bench holds only below ten degrees."})
            dec = {"by": "a person", "on": today, "basis": "both reports", "links": {
                k1["id"]: {"do": "mend", **ends(k1), "relation": "qualifies", "because": mended["because"], "why": "one says how far the other holds"},
                k2["id"]: {"do": "withdraw", **ends(k2), "why": "two benches, and nothing ties them"}}}
            put = lambda x: (d / "decided.json").write_text(json.dumps(x))
            events = lambda: [json.loads(x) for x in (d / "attempts.jsonl").read_text().splitlines() if '"decision"' in x]
            put(dec)
            before, kept_before = dict(Store(f / "store").bytes), names("n")
            out = go(retie.run, "n", False)
            say(Store(f / "store").bytes == before and not events() and "mend 1, withdraw 1" in out and "%s is taken back, and %s is written beside it" % (k1["id"], mended["id"]) in out
                and "1 links to write, 2 decisions to log. Nothing is written" in out, "checking the decisions on a run's links says what they would do, and writes nothing")
            code = hush(retie.run, "n", True)
            st = Store(f / "store")
            say(code == 0 and set(st.bytes) == set(before) | {mended["id"]} and all(st.bytes[i] == b for i, b in before.items()) and st.records[mended["id"]] == mended and st.check() == []
                and {r["payload"]["record"] for r in st.rows} >= {mended["id"], k1["id"], k2["id"]} and study.check(st.dir)[mended["id"]][0] == "holds",
                "a mended link is written beside the old one, under the id its relation gives it. No record is changed and none is removed")
            ev = {e["row"]: e["decision"] for e in events()}
            say(len(events()) == 2 and ev[k1["id"]] == {"do": "mend", "by": "a person", "record": digest(before[k1["id"]]), "now": mended["id"]}
                and ev[k2["id"]] == {"do": "withdraw", "by": "a person", "record": digest(before[k2["id"]])} and set(retie.taken(f)) == {k1["id"], k2["id"]},
                "the run's log keeps each decision, with who made it and the digest of the link it is about, and the links taken back can be listed")
            out = go(retie.run, "n", True)
            say("0 links written, 0 decisions logged" in out and len(events()) == 2 and Store(f / "store").bytes == st.bytes, "applied again, nothing is written and nothing is logged twice")
            shown_as, way = retie.order(f), {links.record(x)["id"]: x["way"] for x in json.loads((d / "ties.json").read_text()) if x["tied"]}
            say(set(shown_as) == {k1["id"], k2["id"]} and all(shown_as[k["id"]] == k["from" if way[k["id"]] == "a_to_b" else "to"]["record"] for k in (k1, k2)) and len(set(way.values())) == 2,
                "which statement a link's reason calls A is read from the run's own ties: the one it points from where the tie ran A to B, and the one it points at where it ran B to A. A link a decision wrote has no such tie")
            out = go(links.run, argparse.Namespace(name="n", folder=str(f), foreign=str(far), seed=5, cap=1.0, no_other_maker=True), d, f)
            say(names("n") == kept_before and Store(f / "store").bytes == st.bytes and "decided after the run, in decided.json: mend 1, withdraw 1" in out,
                "made again, the run keeps what its readers let stand, the store keeps the mended link, and the status says what was decided since")
            (t / "more").mkdir()
            k3, k4 = (links.record({"a": "c.s1", "b": b_, "way": "a_to_b", "relation": r, "because": "It says otherwise."}) for b_, r in (("a.s1", "corrects"), ("a.s2", "contradicts")))
            for k in (k3, k4):
                (t / "more" / (k["id"] + ".json")).write_text(json.dumps(k, indent=1) + "\n")
            Store(f / "store").add(t / "more")
            out, context, back = retie.against(f)
            say({i: [(r["relation"], how) for r, how in v] for i, v in out.items()} == {"a.s1": [("corrects", retie.READ[None])], "a.s2": [("contradicts", retie.READ[None])]} and not context and not back,
                "a corrects and a contradicts count against the record they point at, a qualifies does not, and a link with no decision is listed as that")
            dec["links"][k3["id"]] = {"do": "stand", **ends(k3), "counts": False, "why": "the record already carries the correction"}
            dec["links"][k4["id"]] = {"do": "wait", **ends(k4), "why": "two readings differ"}
            put(dec)
            out, context, back = retie.against(f)
            shown = go(retie.main, ["against", str(f)])
            say(list(out) == ["a.s2"] and [r["id"] for r in context] == [k3["id"]] and "1 corrects that are historical context" in shown,
                "a corrects that a decision calls historical context does not count against its record")
            say([how for r, how in out["a.s2"]] == [retie.READ["wait"]] and "contradicts by c.s1: read against its reports, and it waits for a person" in shown and not back,
                "a link that waits for a person still counts, and is listed as waiting")
            advised, no = {"do": "mend", "relation": "corrects", "because": "The later bench gives the reading as it should have been."}, []
            for i, a in ((k4["id"], advised), (k4["id"], {"do": "mend", "relation": "corrects"}), (k4["id"], {"do": "wait"}), (k4["id"], {"do": "withdraw", "counts": False}), (k3["id"], {"do": "withdraw"})):
                put({**dec, "links": {**dec["links"], i: {**dec["links"][i], "advice": a}}})
                try:
                    no.append(go(retie.run, "n", False))
                except SystemExit as e:
                    no.append("refused: " + str(e))
            say("stand 1, mend 1, withdraw 1, wait 1" in no[0] and "0 links to write" in no[0] and [how for r, how in retie.against(f)[0]["a.s2"]] == [retie.READ["wait"]]
                and all(x.startswith("refused: ") and "advice goes with a link that waits" in x for x in no[1:]),
                "a link that waits can carry what one reading advises, and the advice changes nothing. Advice that is no decision, or on a link that does not wait, is refused")
            put(dec)
            k5 = links.record({"a": "c.s1", "b": "a.s2", "way": "a_to_b", "relation": "corrects", "because": "The later bench gives the reading as it should have been."})
            dec["links"][k4["id"]] = {"do": "mend", **ends(k4), "relation": "corrects", "because": k5["because"], "why": "it puts the other right"}
            put(dec)
            hush(retie.run, "n", True)
            out, context, back = retie.against(f)
            say({i: [(r["id"], how) for r, how in v] for i, v in out.items()} == {"a.s2": [(k5["id"], retie.READ["mend"])]} and [r["id"] for r in back] == [k4["id"]]
                and k4["id"] in Store(f / "store").bytes and len(events()) == 4 and "1 links that a decision took back" in go(retie.main, ["against", str(f)]),
                "a link taken back no longer counts and its file stays; the link it was mended to counts as its relation says, and a changed decision is logged")
            dec["links"][k4["id"]]["counts"] = False
            put(dec)
            out, context, back = retie.against(f)
            say(not out and {r["id"] for r in context} == {k3["id"], k5["id"]} and len(context) == 2, "a link mended to corrects can be marked as historical context too")
            (t / "also").mkdir()
            k6 = links.record({"a": "b.s1", "b": "a.s1", "way": "a_to_b", "relation": "qualifies", "because": "Another reason."})
            (t / "also" / (k6["id"] + ".json")).write_text(json.dumps(k6, indent=1) + "\n")
            Store(f / "store").add(t / "also")
            refused, kept_as, n_events = [], Store(f / "store").bytes, len(events())
            for wrong in ({k3["id"]: {"do": "withdraw", "from": "a.s1", "to": "c.s1", "why": "the wrong way round"}}, {"x.s9.supports.0000000000": {"do": "stand", "from": "x.s9", "to": "a.s1", "why": "it holds"}},
                          {k3["id"]: {"do": "mend", **ends(k3), "relation": "qualifies", "why": "no reason for the new link"}}, {k3["id"]: {"do": "mend", **ends(k3), "relation": "corrects", "because": "It says otherwise.", "why": "nothing new"}},
                          {k2["id"]: {"do": "mend", **ends(k2), "relation": "qualifies", "because": "It holds in winter only.", "why": "a link of that relation is there, with another reason"}},
                          {k2["id"]: {"do": "stand", **ends(k2), "counts": False, "why": "a repeats link has nothing to count"}}):
                put({**dec, "links": wrong})
                try:
                    hush(retie.run, "n", True)
                except SystemExit as e:
                    refused.append(str(e))
            say(len(refused) == 6 and "not the link the decision names" in refused[0] and "nothing is written" in refused[1] and "needs a relation" in refused[2] and "already has" in refused[3]
                and "says something else" in refused[4] and "only a corrects link" in refused[5] and Store(f / "store").bytes == kept_as and len(events()) == n_events,
                "a decision that names another link, a link that is not there, a mend that mends nothing, a mend onto a link that says something else or a count on a link that has none is refused, and nothing is written")
            lead = "the lead, who took one reading's advice"
            dec["links"][k3["id"]] = {"do": "stand", **ends(k3), "why": "the record does not carry the correction", "settled_by": lead}
            put({**dec, "then": "the lead settled what waited"})
            hush(retie.run, "n", True)
            ev, st = {e["row"]: e["decision"] for e in events()}, Store(f / "store")
            say(ev[k3["id"]] == {"do": "stand", "by": lead, "record": digest(st.bytes[k3["id"]])} and ev[k1["id"]]["by"] == "a person"
                and [(r["id"], how) for r, how in retie.against(f)[0]["a.s1"]] == [(k3["id"], retie.READ["stand"] + "; a person settled it")]
                and "corrects by c.s1: read against its reports, and it stands; a person settled it" in go(retie.main, ["against", str(f)]),
                "a link that a person settled is logged under that person's name, and the list of links that count says a person settled it")
            k7 = links.record({"a": "b.s2", "b": "a.s2", "way": "a_to_b", "relation": "corrects", "because": "Below ten degrees the old gauge reads low."})
            add = {"do": "add", "from": "b.s2", "to": "a.s2", "relation": "corrects", "because": k7["because"], "why": "no reader was shown the pair", "settled_by": lead}
            dec["links"][k7["id"]] = add
            put(dec)
            out = go(retie.run, "n", False)
            say("add 1" in out and "%s no run proposed it, and it is written" % k7["id"] in out and "1 links to write, 1 decisions to log" in out and k7["id"] not in Store(f / "store").bytes,
                "a link that no run proposed is listed under the id it will have, and checking it writes nothing")
            hush(retie.run, "n", True)
            ev, st = {e["row"]: e["decision"] for e in events()}, Store(f / "store")
            say(st.records[k7["id"]] == k7 and st.check() == [] and ev[k7["id"]] == {"do": "add", "by": lead, "record": digest(st.bytes[k7["id"]])}
                and [(r["id"], how) for r, how in retie.against(f)[0]["a.s2"]] == [(k7["id"], retie.READ["add"] + "; a person settled it")] and k7["id"] not in retie.taken(f)
                and "0 links written, 0 decisions logged" in go(retie.run, "n", True),
                "the added link is written once, under a person's name, and counts as its relation says")
            refused, kept_as, n_events = [], Store(f / "store").bytes, len(events())
            for wrong in ({"b.s2.corrects.0000000000": add}, {k7["id"]: {k: v for k, v in add.items() if k != "settled_by"}},
                          {links.record({"a": "x.s9", "b": "a.s2", "way": "a_to_b", "relation": "corrects", "because": "x"})["id"]: {**add, "from": "x.s9"}},
                          {k6["id"]: {**add, "from": "b.s1", "to": "a.s1", "relation": "qualifies", "because": "It holds in winter only."}},
                          {k3["id"]: {"do": "wait", **ends(k3), "why": "two readings differ", "settled_by": lead}}):
                put({**dec, "links": wrong})
                try:
                    hush(retie.run, "n", True)
                except SystemExit as e:
                    refused.append(str(e))
            say(len(refused) == 5 and "under the id it will have" in refused[0] and "takes a person's word" in refused[1] and "is not a statement in the store" in refused[2]
                and "says something else" in refused[3] and "a link that waits is not settled" in refused[4] and Store(f / "store").bytes == kept_as and len(events()) == n_events,
                "an added link under another id, with no person named, from a statement the store does not hold or onto a link that says something else is refused. So is a name on a link that waits")
        finally:
            retie.HERE = home
    finally:
        flow.ask = real_ask

import os, stakes, bank
with tempfile.TemporaryDirectory() as t:                 # what a plan said beforehand, against what was found
    t = Path(t)
    r, f, far = t / "Bench", t / "fields" / "nature" / "bench", t / "fields" / "conduct" / "other" / "store"
    (r / "x").mkdir(parents=True); f.mkdir(parents=True); (far / "records").mkdir(parents=True)
    tick = iter(range(1, 99))                              # each commit a minute after the last, so that their order is the clock's too

    def g(*a):
        day = "2026-12-01T10:%02d:00+00:00" % next(tick) if a[0] == "commit" else "2026-12-01T10:00:00+00:00"
        return subprocess.run(["git", "-C", str(r), "-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false", *a], check=True, capture_output=True,
                              text=True, env={**os.environ, "GIT_COMMITTER_DATE": day, "GIT_AUTHOR_DATE": day}).stdout.strip()

    def put(name, text, words, also=()):
        for n, x in ((name, text),) + tuple(also):
            (r / n).parent.mkdir(parents=True, exist_ok=True)
            (r / n).write_text(x)
        g("add", ".")
        g("commit", "-q", "-m", words)
        return g("rev-parse", "HEAD")
    stake = "# ALPHA-1\n\nG1: the drift is at most 0.30 per step on the bench, or the claim fails. G1 is given a chance of 0.7 to be met. Three runs.\n\nG5: the read is repeated at night.\n"
    report = "# ALPHA-1: the read\n\n## The bench\nOn the bench the drift was 0.2537 per step, in each of three runs. Meanwhile the loaf rose in the oven beside the bench.\n"
    g("init", "-q", "-b", "main")
    put("x/ALPHA1_STAKE.md", stake, "the stake")
    put("x/ALPHA1_RESULTS.md", report, "the first read")
    put("x/ALPHA1_AMEND1.md", "# Amendment 1\n\nG2: the drift at double load is at most 0.50 per step. G2 is given a chance of 0.8 to be met.\n", "an amendment, before the second read")
    put("x/ALPHA1_RESULTS.md", report + "\n## Double load\nAt double load the drift was 0.61 per step. The bench stayed within one degree through the read.\n", "the second read")
    put("x/ALPHA1_STAKE.md", stake + "\nG3: the bench stays within one degree through the read. G3 is given a chance of 0.8 to be met.\n", "a rule written in after its result")
    put("x/ALPHA1_AMEND2.md", "# Amendment 2\n\nG4: the drift is read on the bench and nowhere else.\n", "an amendment, after everything")
    g("checkout", "-q", "-b", "work")                      # a second experiment, staked and run on a branch, and landed on main in one commit
    beta = "# BETA-2\n\nCampaign 7.\n\n## Answers\nPASS if the mean drift is at most 0.30 per step, FAIL if not. PASS is given a chance of 0.7. Three runs.\n"
    data = "what,value\nmean_drift,0.2537\n"
    frozen = put("y/BETA2_STAKE.md", beta, "BETA-2 stake, committed alone")
    result = "# BETA-2: the read\n\nStarted 2026-12-01T10:20:00Z and ended 2026-12-01T10:25:00Z. The instrument was at %s, run with `python3 run.py`.\n\n## Mean\nPASS. The mean drift was 0.2537 per step, kept in `beta2_runs/data.csv` (sha256 %s).\n" % (
        frozen, hashlib.sha256(data.encode()).hexdigest())
    put("y/BETA2_RESULTS.md", result, "BETA-2 read", [("y/beta2_runs/data.csv", data)])
    g("checkout", "-q", "main")
    put("y/BETA2_STAKE.md", beta, "Records: BETA-2, the stake and the read", [("y/BETA2_RESULTS.md", result), ("y/beta2_runs/data.csv", data)])
    (f / "source.json").write_text(json.dumps({"repo": "CIRISAI/Bench", "branch": "main", "report": ["_RESULTS\\.md$"], "plan": ["_STAKE\\.md$", "_AMEND\\d\\.md$"], "take": ["."],
                                               "plans": {"x/ALPHA1_RESULTS.md": ["x/ALPHA1_STAKE.md", "x/ALPHA1_AMEND1.md", "x/ALPHA1_AMEND2.md"], "y/BETA2_RESULTS.md": ["y/BETA2_STAKE.md"]},
                                               "trace": True, "bank": {"serves": ["\\bCampaign \\d+"]}}))
    home, Path.home, flow_home, flow.HOME, flip, stakes.FLIP = Path.home, classmethod(lambda c: t), flow.HOME, t, stakes.FLIP, 1
    real = flow.ask
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            gather.main(f)
        e, e2 = json.loads((f / "experiments.json").read_text())["experiments"]
        head = subprocess.run(["git", "-C", str(r), "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
        one_s = lambda i, says, quote: {"spec": "ciris/study/0", "type": "statement", "id": i, "author": "CIRISStudy harness", "held": "reported", "kind": "fact", "says": says,
                                        "about": {"what": "world", "name": "the bench"}, "when": "Bench, %s, on record 2026-12-01. Three runs." % e["id"], "strength": "measured",
                                        "grounds": [{"role": "source", "ref": {"place": {"repo": "CIRISAI/Bench", "commit": head, "path": "x/ALPHA1_RESULTS.md"}}, "how": "the report says: " + quote}]}
        S = {"s1": ("The drift on the bench was 0.2537 per step, under G1's bar, in three runs.", "On the bench the drift was 0.2537 per step"),
             "s2": ("At double load the drift was 0.61 per step, over G2's bar.", "At double load the drift was 0.61 per step"),
             "s3": ("The bench stayed within one degree.", "The bench stayed within one degree through the read"), "s4": ("The loaf rose.", "the loaf rose in the oven beside the bench")}
        for k, (says, quote) in S.items():
            (f / "store" / "records" / ("%s.%s.json" % (e["id"], k))).write_text(json.dumps(one_s("%s.%s" % (e["id"], k), says, quote)))
        for n in range(3):
            (far / "records" / ("z.agent.s%d.json" % n)).write_text(json.dumps(one_s("z.agent.s%d" % n, "An agent refused request number %d." % n, "x")))
        rule = lambda plan, clause, quote, st="", match="", **k: {"plan": plan, "clause": clause, "quote": quote, "expected": "what " + clause + " asks", "chance": "", "chance_quote": "", "chance_for": "",
                                                                  "planned": 0, "statement": st, "state": "scored" if match else "", "match": match, "effect": "", "verdict": "", "finished": 0, "why": "", **k}
        truth, asked = {"G1": "met", "G2": "missed", "G3": "met", "G4": "met", "G8": "met"}, []

        def reader(log, row, step, model, system, user, shape=None):
            call = uuid.uuid4().hex
            log.add(event="start", call=call, row=row, step=step)
            log.add(event="end", call=call, row=row, step=step, cost=0.01)
            asked.append((step, model[0], user))
            if step == "rules":
                P = {m.group(2): m.group(1) for m in re.finditer(r"^==== (p\d+): (\S+),", user, re.M)}
                L = {says: l for l, says in re.findall(r"^(s\d+)\. (.*)$", user, re.M)}
                p1, p2, p3 = (P["x/ALPHA1_%s.md" % x] for x in ("STAKE", "AMEND1", "AMEND2"))
                s = {k: L[v[0]] for k, v in S.items()}
                return {"rules": [
                    rule(p1, "G1", "the drift is at most 0.30 per step on the bench", s["s1"], "met", chance="0.7", chance_quote="G1 is given a chance of 0.7 to be met", chance_for="came_out",
                         planned=3, finished=3, verdict="PASS", effect="none"),
                    rule(p2, "G2", "the drift at double load is at most 0.50 per step", s["s2"], "missed", chance="0.8", chance_quote="G2 is given a chance of 0.8 to be met", chance_for="other"),
                    rule(p1, "G3", "the bench stays within one degree through the read", s["s3"], "met", chance="0.9", chance_quote="G3 is given a chance of 0.8 to be met", chance_for="came_out"),
                    rule(p3, "G4", "the drift is read on the bench and nowhere else", s["s1"], "met"),
                    rule(p1, "G5", "the read is repeated at night"),
                    rule(p1, "G6", "the moon is full on the night of the read"),
                    rule(p1, "G7", "the read is repeated at night", L["An agent refused request number 0."] if "An agent refused request number 0." in L else next(l for x, l in L.items() if "agent" in x), "met"),
                    rule(p1, "G8", "the drift is at most 0.30 per step on the bench", s["s4"], "met"),
                    rule(p1, "G10", "the read is repeated at night", s["s2"], state="void")]}
            blocks = re.findall(r"^(c\d+)\. Plan p\d+, rule: (\S+)\n(.*?)Judged: scored, (\w+)", user, re.M | re.S)
            if step.endswith("+"):
                return {"wrong": [{"label": l, "why": "turned round"} for l, c, _, m in blocks if truth[c] != m]} if step == "check+" else {"wrong": []}
            return {"wrong": [{"label": l, "why": "about a loaf"} for l, c, body, m in blocks if step == "check" and "loaf" in body]}
        flow.ask = reader
        a = argparse.Namespace(name="s", folder=str(f), only=None, foreign=str(far), seed=3, cap=1.0)
        out = go(stakes.run, a, t / "runs" / "s", f)
        kept = {json.loads(p.read_text())["clause"]: json.loads(p.read_text()) for p in (t / "runs" / "s" / "kept").glob("*.json")}
        say(sorted(kept) == ["G1", "G2", "G3", "G4"], "a rule that a statement reports on, and three readers let stand, becomes a comparison")
        say([kept[k]["sealed"] for k in ("G1", "G2", "G3", "G4")] == ["before", "before", "unknown", "after"],
            "sealed is told from when the rule's words and the result's words were first on record: an amendment before the second read is before, a rule written in afterwards is not")
        v1 = hashlib.sha256(stake.encode()).hexdigest()
        say(kept["G1"]["stake"]["file"]["value"] == v1 and kept["G3"]["stake"]["file"]["value"] != v1 and len(kept["G1"]["sealed_by"]) == 2 and kept["G1"]["sealed_by"][0]["place"]["path"] == "x/ALPHA1_STAKE.md",
            "the stake is the version of the plan that stood before the result, with the two places that say so")
        say(kept["G1"]["chance"] == "0.7" and kept["G2"]["chance"] == "0.2" and "do not hold" in kept["G3"]["chance"]["missing"] and kept["G4"]["chance"] == {"missing": "the stake gives none"},
            "a chance is kept only when the plan's words hold the number, and code takes it from one when it was for the other answer")
        say(kept["G1"]["runs"] == {"planned": 3, "finished": 3} and "missing" in kept["G2"]["runs"] and kept["G1"]["verdict"] == "PASS" and kept["G1"]["effect"] == "none" and kept["G2"]["match"] == "missed",
            "runs, the report's own word and the effect are kept where they are given")
        st = Store(f / "store")
        ready = {x["payload"]["record"] for x in st.rows if not x.get("checks") and not str(x["payload"]["score"]).startswith("-")}
        say(all(st.records[x["id"]]["type"] == "comparison" and x["id"] in ready for x in kept.values()) and not [w for w in st.waiting if ".vs." in w["record"]],
            "the comparisons are in the store with the versions they name, and each has a row ready to sign")
        doubt = [l.split("\t") for l in (t / "runs" / "s" / "doubt.tsv").read_text().splitlines()[1:]]
        bare = [l.split("\t")[2] for l in (t / "runs" / "s" / "unreported.tsv").read_text().splitlines()[1:]]
        say(sorted((x[2], x[5]) for x in doubt) == [("G10", "code"), ("G8", "check")] and bare == ["G5"],
            "what a reader refused, and what does not fit the format, is listed for a person; a rule with no statement is listed apart")
        say("1 more dropped" in out and "a rule was tied to one 1 times" in out and "shown to the check 1 times, and refused 1" in out and "shown to the other maker 1 times, and refused 0" in out,
            "a rule whose words are not in the plan is dropped, and planted mistakes are counted for each reader")
        say(not any(e["id"] + ".s" in u or "z.agent" in u for _, _, u in asked) and {m for s, m, _ in asked if s.startswith("outside")} == {flow.ASTRA[0]} and len(asked) == 5,
            "a reader is never shown a record's id, and the last reader is from another maker")
        go(stakes.run, a, t / "runs" / "s", f)
        say(len(asked) == 5, "run again, nothing is asked twice")
        out3 = go(stakes.run, argparse.Namespace(name="s3", folder=str(f), only=None, foreign=str(far), seed=3, cap=1.0, no_other_maker=True), t / "runs" / "s3", f)
        say([s for s, _, _ in asked[5:]] == ["rules", "check", "check+"] and sorted(json.loads(p.read_text())["clause"] for p in (t / "runs" / "s3" / "kept").glob("*.json")) == ["G1", "G2", "G3", "G4"]
            and "shown to the check 1 times, and refused 1" in out3 and "the other maker: not asked: a person left the other maker's read out of this run" in out3 and "shown to the other maker" not in out3,
            "with the other maker left out by a person, a comparison is kept on two readers, and a turned one is shown to the check alone")
        with contextlib.redirect_stdout(io.StringIO()) as o:
            stakes.listing(f)
        sealed = {x.split("\t")[1]: x.split("\t")[4:6] for x in (f / "sealed.tsv").read_text().splitlines()[1:]}
        say("1  every plan in a commit the report's first was built on, on any pushed branch" in o.getvalue() and "0  every plan in an earlier commit of the branch that was listed" in o.getvalue()
            and "1  some plan, and not every one" in o.getvalue() and sealed["y/BETA2_STAKE.md"] == ["yes", "no"] and sealed["x/ALPHA1_AMEND1.md"] == ["no", "no"] and e2["expected"][0]["before_the_report"] is False,
            "a stake frozen on a branch, and landed on main in one commit with its result, is found on record before it; the listed branch alone does not show it")
        with contextlib.redirect_stdout(io.StringIO()) as o:
            yes, no, all_of = bank.main([str(f), e2["id"]]), bank.main([str(f), e["id"]]), bank.main([str(f)])
        o, table = o.getvalue(), {x.split("\t")[0]: x.split("\t") for x in (f / "bank.tsv").read_text().splitlines()[1:]}
        say(yes == 0 and "%s: has all seven" % e2["id"] in o and "1  all seven" in o and table[e2["id"]][3:10] == ["yes"] * 7,
            "an experiment with all seven things can be banked: sealed on its branch, its task named, its rules, its answer, its numbers and their file's digest, its commit and command, its times")
        say(no == 1 and "%s: lacks sealed, serves, rules, answer, numbers, rerun, times" % e["id"] in o and "x/ALPHA1_AMEND1.md" in table[e["id"]][10] and "no mark of: answers" in table[e["id"]][12],
            "one that lacks any is refused, and each thing it lacks is named")
        blk = ("# GAMMA-3\n\n## The stake block\n\n```\ntask: T7\nexperiment: gamma3\nrule.DRIFT.answers: DRIFT-NOT-READ | DRIFT-LOW | DRIFT-HIGH (over the bar)\n"
               "rule.HEAT.answers: HEAT-NOT-READ | HEAT-STEADY | HEAT-RISES\nexpected: DRIFT-LOW; HEAT-STEADY\nchance.DRIFT-NOT-READ: 0.1\nchance.DRIFT-LOW: 0.7\n"
               "chance.DRIFT-HIGH: 0.2\nchance.HEAT-*: missing: nobody gave one\nruns: 3\nrerun: python3 run.py\nfrozen at: at freeze\n```\n\nThe rest of the plan.\n")
        sb = bank.block(blk)
        got = bank.by_block(sb, "# GAMMA-3: the read\n\n```\nrule.DRIFT: DRIFT-LOW\nrule.HEAT.night: HEAT-STEADY\nrule.HEAT.day: HEAT-STEADY\n```\n")
        say(bank.block(stake) is None and bank.block(beta) is None and sb["task"] == "T7" and all(v[0] for v in got.values()) and "2 rules with 6 answers" in got["rules"][1],
            "a stake block is read where a plan has one: its task, each rule's answers with a chance or the reason there is none, its runs, and the report's answer for each rule")
        got = bank.by_block(sb, "rule.DRIFT: DRIFT-FINE\n")
        say(got["answer"] == (False, "no answer named for: HEAT; an answer the stake does not list: DRIFT: DRIFT-FINE"),
            "a report that leaves a rule out, or answers in a word the stake never listed, is refused, and each is named")
        got = bank.by_block(bank.block(blk.replace("chance.DRIFT-HIGH: 0.2\n", "").replace("runs: 3\n", "")), "")
        say(got["rules"] == (False, "no chance for: DRIFT-HIGH; no runs"), "a block that gives one answer no chance, or no runs, is refused, and each is named")
        per = bank.block("```\ntask: T8\nrule.A.answers: A-NOT-READ | A-YES | A-NO\nrule.A.expected: A-YES\nrule.*.chance: missing: no chances on this lane\nruns: 3\nfrozen_at: the freeze commit\n```\n")
        say(bank.by_block(per, "rule.A: A-NO\n")["rules"][0] and bank.by_block(per, "rule.A: A-NO\n")["answer"][0], "the form that gives expected and chance for each rule is read too")
        import again, shutil                              # the second look: what a later reader refused goes back to the report
        f2 = f.parent / "bench2"
        shutil.copytree(f, f2)
        for p in (f2 / "store" / "records").glob("*.vs.*.json"):
            p.unlink()
        for i, says, quote in ((e2["id"] + ".s1", "The mean drift was 0.2537 per step.", "The mean drift was 0.2537 per step"), (e2["id"] + ".s2", "PASS was called on the mean drift.", "PASS. The mean drift")):
            (f2 / "store" / "records" / (i + ".json")).write_text(json.dumps({**one_s(i, says, quote), "when": "Bench, %s. One run." % e2["id"]}))
        Store(f2 / "store").make()
        (f2 / "questions.json").write_text(json.dumps({"repo": "CIRISAI/Bench", "commit": head, "file": "PLAN.md", "groups": {"M1": {"adds": ["T1"], "words": ""}},
                                                       "questions": {"T1": {"words": "the drift per step on the bench at double load", "needs": []}}}))
        (f2 / "path.tsv").write_text("question\tgroup\thow\trank\tdocument\texperiment\tstate\n")
        (f2 / "cards.jsonl").write_text(json.dumps({"repo": "CIRISAI/Bench"}) + "\n")
        words = {"G1": "On the bench the drift was 0.2537 per step", "G2": "At double load the drift was 0.61 per step", "G3": "The bench stayed within one degree through the read"}
        truth, seen, phase = {"G1": "met", "G2": "missed", "G3": "met", "G4": "met"}, [], "first"

        def reader2(log, row, step, model, system, user, shape=None):
            call = uuid.uuid4().hex
            log.add(event="start", call=call, row=row, step=step)
            log.add(event="end", call=call, row=row, step=step, cost=0.01)
            seen.append((phase, step, model[0], system, user))
            if phase == "first":
                if step == "rules":
                    P = {m.group(2): m.group(1) for m in re.finditer(r"^==== (p\d+): (\S+),", user, re.M)}
                    L = {says: l for l, says in re.findall(r"^(s\d+)\. (.*)$", user, re.M)}
                    if "x/ALPHA1_STAKE.md" not in P:
                        return {"rules": []}
                    p1, p2 = P["x/ALPHA1_STAKE.md"], P["x/ALPHA1_AMEND1.md"]
                    return {"rules": [rule(p1, "G1", "the drift is at most 0.30 per step on the bench", L[S["s1"][0]], "met"), rule(p2, "G2", "the drift at double load is at most 0.50 per step", L[S["s2"][0]], "met"),
                                      rule(p1, "G3", "the bench stays within one degree through the read", L[S["s3"][0]], "met"), rule(p1, "G4", "G1 is given a chance of 0.7 to be met", L[S["s1"][0]], "met"),
                                      rule(p1, "G8", "the drift is at most 0.30 per step on the bench", L[S["s4"][0]], "met")]}
                if step == "sort" and "<question>" in user:
                    return {"ties": [{"label": l, "role": "test", "why": "it reads the drift"} for l, says in re.findall(r"^(s\d+)\. (.*)$", user, re.M) if "agent" not in says]}
                if step == "sort":
                    return {"ties": [{"label": l, "relation": "supports", "way": "a_to_b", "because": "the same drift"} for l, x, y in re.findall(r"^(p\d+)\.\n    A: (.*)\n       When: .*\n    B: (.*)\n", user, re.M)
                                     if "drift" in x and "drift" in y]}
                blocks = dict(re.findall(r"^([cs]\d+|p\d+)\.(.*?)(?=^(?:[cs]\d+|p\d+)\.|\Z)", user.split("<comparisons>")[-1].split("<ties>")[-1], re.M | re.S))
                if step == "check":
                    return {"wrong": [{"label": l, "why": "it is over the bar" if "double load" in b else "about a loaf" if "loaf" in b else "a chance is not a rule"} for l, b in blocks.items()
                                      if "double load" in b or "loaf" in b or "rule: G4" in b]}
                return {"wrong": [{"label": l, "why": "not this rule's result"} for l, b in blocks.items() if step == "outside" and ("rule: G3" in b or "agent" in b)]}
            blocks = dict(re.findall(r"^(t\d+)\.(.*?)(?=^t\d+\.|\Z)", re.split(r"<refused>|<ties>", user)[-1], re.M | re.S))
            if step == "mend":
                out = []
                for l, b in blocks.items():
                    rule_, judged = (re.search(r"rule: (\w+)", b) or [0, ""])[1], (re.search(r"Judged: scored, (\w+)", b) or [0, ""])[1]
                    a = {"label": l, "do": "stand", "why": "the report says so", "quote": words.get(rule_, words["G2"]), **{k: "" for k in again.FIELDS[kind]}}
                    if "loaf" in b or "agent" in b:
                        a.update(do="withdraw", why="it is about a loaf", quote="")
                    elif rule_ == "G4":
                        a.update(quote="words that are nowhere in the source at all")
                    elif kind == "stakes" and judged != truth[rule_]:
                        a.update(do="mend", state="scored", match=truth[rule_], effect="found", why="0.61 is over the bar of 0.50")
                    elif kind == "uses" and "double load" in b and "Tied as test" in b:
                        a.update(do="mend", role="limit", why="it bounds the drift at double load")
                    elif kind == "links" and "double load" in b and "A supports B" in b:
                        a.update(do="mend", relation="qualifies", way="b_to_a", why="one holds at single load and the other at double")
                    out.append(a)
                return {"answers": out}
            return {"wrong": [{"label": l, "why": "still not this rule's result"} for l, b in blocks.items()
                              if step == "outside" and ("rule: G3" in b or "agent" in b or (m := re.search(r"rule: (\w+).*Judged: scored, (\w+)", b, re.S)) and truth[m[1]] != m[2])]}
        flow.ask, plant = reader2, again.PLANT
        ns = lambda name, **k: argparse.Namespace(name=name, folder=str(f2), foreign=str(far), seed=3, cap=1.0, **k)
        go(stakes.run, ns("s2", only=None), t / "runs" / "s2", f2)
        go(uses.run, ns("u2", group="M1"), t / "runs" / "u2", f2)
        go(links.run, ns("l2"), t / "runs" / "l2", f2)
        first = len(seen)
        with contextlib.redirect_stdout(io.StringIO()) as o:
            for name in ("s2", "u2", "l2"):
                again.price(t / "runs" / name, None)
        say(len(seen) == first and o.getvalue().count("no more than $") == 3 and "stakes: 4 refused ties would be looked at again, in 1 calls" in o.getvalue(), "the price of a second look is worked out without a call")
        phase, kind, again.PLANT = "again", "stakes", ("bad",)
        out = go(again.run, argparse.Namespace(name="s2", only=None, cap=1.0), t / "runs" / "s2")
        w = t / "runs" / "s2" / "again"
        new = [json.loads(p.read_text()) for p in (w / "kept").glob("*.json")]
        say(len(new) == 1 and new[0]["clause"] == "G2" and new[0]["match"] == "missed" and new[0]["effect"] == "found" and new[0]["why"] == "0.61 is over the bar of 0.50" and new[0]["id"] in Store(f2 / "store").records,
            "a refused comparison that the report bears out, once its judging is put right, becomes a record")
        rows = {x["raw"]["clause"]: x for x in json.loads((w / "again.json").read_text()) if not x["plant"]}
        say({k: v["outcome"] for k, v in rows.items()} == {"G2": "kept", "G3": "disputed", "G4": "unsettled", "G8": "withdrawn"} and rows["G4"]["again"] == "the words it points to are not in the source",
            "one the senior reader agrees does not hold is withdrawn, and an answer whose words are not in the source settles nothing")
        dis = [l.split("\t") for l in (w / "disputed.tsv").read_text().splitlines()[1:]]
        say(len(dis) == 1 and "G3" in dis[0][1] and dis[0][4:6] == ["outside", "not this rule's result"] and dis[0][10:] == ["outside", "still not this rule's result"] and "disputed, for a person: 1" in out,
            "one that a later reader refuses again waits for a person, with both objections and the answer between them")
        mine = [x for x in seen if x[0] == "again"]
        say([x[1:3] for x in mine] == [("mend", flow.SENIOR[0]), ("check", flow.CHECKER[0]), ("outside", flow.ASTRA[0])] and all("<report>" in u and "Meanwhile the loaf rose in the oven" in u and "<plans>" in u for *_, u in mine)
            and "Return one JSON object in exactly this form" in mine[2][3] and not any(e["id"] + ".s" in u or "z.agent" in u for *_, u in mine),
            "every reader of a second look has the report in front of it, the senior reader first and the reader from another maker last")
        say(all("mended it (before the mend: match met, effect empty; after the mend, as given above: match missed, effect found)" in x[4] and "match was" not in x[4] for x in mine[1:]),
            "a mended tie is shown with what it was and what it now is, each named, so the old judging is not taken for the new")
        say("match: met to missed 1" in out and "1 ties that do not hold were given back as refused. The senior reader let 0 stand" in out and "shown to the other maker as ties that stood: 1, refused: 1" in out
            and "shown to the check as ties that stood: 1, refused: 0" in out, "a kept comparison turned round is planted for each reader, and who let it stand is counted")
        n = len(seen)
        go(again.run, argparse.Namespace(name="s2", only=None, cap=1.0), t / "runs" / "s2")
        say(len(seen) == n, "looked at again a second time, nothing is asked twice")
        again.PLANT = ("good",)
        out = go(again.run, argparse.Namespace(name="s2", only=["met"], cap=1.0), t / "runs" / "s2")
        say((t / "runs" / "s2" / "again-met" / "again.json").exists() and "1 ties that three readers had let stand were given back as refused. The senior reader withdrew 0" in out and "4 refused ties looked at again" in out,
            "a look at one sort is kept apart, and a tie that three readers had let stand is planted to see that it is not withdrawn")
        kind = "uses"
        out = go(again.run, argparse.Namespace(name="u2", only=None, cap=1.0), t / "runs" / "u2")
        new = [json.loads(p.read_text()) for p in (t / "runs" / "u2" / "again" / "kept").glob("*.json")]
        say(new and all(x["type"] == "use" and x["role"] == "limit" and x["why"] == "it bounds the drift at double load" and x["statement"]["record"] == e["id"] + ".s2" for x in new) and "role: test to limit" in out
            and all(x["id"] in Store(f2 / "store").records for x in new) and "<questions>" in seen[-1][4] and "<report>" in seen[-1][4],
            "a refused tie to a question comes back in the role the report bears out")
        kind = "links"
        out = go(again.run, argparse.Namespace(name="l2", only=None, cap=1.0), t / "runs" / "l2")
        new = [json.loads(p.read_text()) for p in (t / "runs" / "l2" / "again" / "kept").glob("*.json")]
        say(new and all(x["type"] == "link" and x["relation"] == "qualifies" and e["id"] + ".s2" in (x["from"]["record"], x["to"]["record"]) for x in new) and "relation: supports to qualifies" in out
            and seen[-1][4].count("==== ") == 2 and all(study.check(Store(f2 / "store").dir)[x["id"]][0] == "holds" for x in new),
            "a refused link comes back in the relation the two reports bear out, both reports in front of the reader")
        import settle                                     # the third look: what the second left refused, read again under the rules
        def reader3(log, row, step, model, system, user, shape=None):
            if phase != "settle":
                return reader2(log, row, step, model, system, user, shape)
            call = uuid.uuid4().hex
            log.add(event="start", call=call, row=row, step=step)
            log.add(event="end", call=call, row=row, step=step, cost=0.01)
            seen.append((phase, step, model[0], system, user))
            blocks = dict(re.findall(r"^(t\d+a?)\.(.*?)(?=^t\d+a?\.|\Z)", user.split("<ties>")[-1], re.M | re.S))
            if step == "settle":
                out = []
                for l, b in blocks.items():
                    rule_, judged = (re.search(r"rule: (\w+)", b) or [0, ""])[1], (re.search(r"Judged: scored, (\w+)", b) or [0, ""])[1]
                    a = {"label": l, "do": "stand", "why": "the report says so", "quote": words.get(rule_, words["G2"]), **{f: "" for f in settle.FIELDS["stakes"]}, "owed": "no", "amend": "no"}
                    if rule_ == "G4" or judged != truth.get(rule_):
                        a.update(do="withdraw", quote="")
                    elif rule_ == "G3":
                        a.update(amend="yes", amended_rule="the bench stays within two degrees through the read", amended_quote=words["G3"], amended_by="reader", amended_match="met")
                    out.append(a)
                return {"answers": out}
            first = "Reading 1 of three" in user
            return {"wrong": [{"label": l, "why": "not over the bar" if "missed" in b else "the bench moved"} for l, b in blocks.items()
                              if (re.search(r"Judged: scored, missed", b) and "rule: G1" in b) or (step == "check" and first and "rule: G3" in b and not l.endswith("a"))]}
        flow.ask, phase, kind = reader3, "settle", "stakes"
        look = t / "runs" / "s2" / "again"
        n = len(seen)
        with contextlib.redirect_stdout(io.StringIO()) as o:
            settle.price(t / "runs" / "s2", look)
        say(len(seen) == n and "stakes: 2 ties read again, in 1 calls to the senior reader, with 2 planted" in o.getvalue(), "the price of a third look is worked out without a call")
        out = go(settle.run, argparse.Namespace(name="s2", cap=1.0), t / "runs" / "s2", look)
        got = {x["raw"]["clause"]: x for x in json.loads((look / "settle" / "settle.json").read_text()) if not x["plant"]}
        mine = [x for x in seen[n:]]
        say(got["G3"]["outcome"] == "kept" and got["G3"]["votes"] == {"check": [True, False, False], "outside": [False, False]} and got["G4"]["outcome"] == "withdrawn",
            "a tie refused in one reading of three stands; a third reading is made only where two split, and the other maker reads what the check let stand")
        third = [u for p_, st, m, sy, u in mine if "Reading 3 of three" in u]
        say(len(third) == 1 and third[0].count("rule: G1") == 0 and all("<report>" in u and "1. \"match\" says" in sy for p_, st, m, sy, u in mine),
            "the third reading holds only the tie the two split on, and every reader has the rules and the report")
        new = {json.loads(p_.read_text())["clause"]: json.loads(p_.read_text()) for p_ in (look / "settle" / "kept").glob("*.json")}
        am = new.get("G3, as amended", {})
        held = study.check(Store(f2 / "store").dir)
        say(sorted(new) == ["G3", "G3, as amended"] and am.get("sealed") == "after" and "missing" in am.get("stake", {}) and am.get("match") == "met" and "only a run made under the amended rule" in am.get("why", "")
            and new["G3"]["expected"] != am["expected"] and all(held[x["id"]][0] != "fails" for x in new.values()),
            "a rule shown wrong after its result keeps the comparison to the rule as sealed, and gains one to the rule as amended: sealed after, tentative, owing a run")
        say("planted bad: 1. The senior reader let 0 stand, mended 0, moved 0, withdrew 1. Shown to the check as standing: 1, refused in two readings: 1. Shown to the other maker as standing: 1, refused in two readings: 1." in out
            and "planted good: 1. The senior reader let 1 stand, mended 0, moved 0, withdrew 0. Shown to the check as standing: 1, refused in two readings: 0." in out and "owing a run: 1" in out,
            "planted ties are counted for each reader")
        n = len(seen)
        go(settle.run, argparse.Namespace(name="s2", cap=1.0), t / "runs" / "s2", look)
        say(len(seen) == n, "read again a second time, nothing is asked twice")
    finally:
        Path.home, flow.HOME, stakes.FLIP, flow.ask = home, flow_home, flip, real
        if "again" in sys.modules and "plant" in dir():
            again.PLANT = plant
# The page: a project's own records, shown as they were written, and every comparison, link and tie to a task under the statement it
# is about. The format's examples stand in for the project's records. Nothing is asked of a model.
with tempfile.TemporaryDirectory() as t:
    import page, shutil
    t = Path(t)
    EXS = Path(__file__).resolve().parent.parent / "format" / "examples"
    ex, rec = lambda i: json.loads((EXS / (i + ".json")).read_text(encoding="utf-8")), lambda i: {"record": i}
    tie = lambda i, a, rel, b: {"spec": "ciris/study/0", "type": "link", "id": i, "author": "CIRISStudy examples", "from": a, "relation": rel, "to": b, "because": "A says more than B found."}
    held, place = "ab" * 32, ex("ratchet.classifier")["grounds"][0]["ref"]["place"]
    made = [ex("ontology.repair_proof") | {"id": "proj.rests", "grounds": ex("ontology.repair_proof")["grounds"] + [{"role": "rests_on", "ref": rec("holon.thirds_are_charge")}]},
            ex("ratchet.classifier") | {"id": "proj.filed", "found": "2026-03-04T05:06:07Z", "grounds": ex("ratchet.classifier")["grounds"] + [{"role": "run", "ref": {"file": {"alg": "sha-256", "value": held}}}]},
            tie("proj.fixes", rec("ontology.repair_proof"), "corrects", rec("ontology.repair_hardware")),
            tie("proj.rule_led", rec("ratchet.authority_uptake.frozen"), "led_to", rec("ratchet.authority_uptake.amended")) | {"author": "another hand"},
            tie("proj.elsewhere", rec("ratchet.classifier"), "credits", {"place": place})]
    theirs_at, other = t / "fields" / "nature" / "proj-forward", t / "fields" / "nature" / "proj"
    (t / "in").mkdir(); (t / "in2").mkdir()
    for f in EXS.glob("*.json"):
        shutil.copy(f, t / "in")
    for r in made:
        (t / "in" / (r["id"] + ".json")).write_text(json.dumps(r), encoding="utf-8")
    for r in [ex("ratchet.classifier") | {"id": "other.a"}, ex("ratchet.veto_feedback") | {"id": "other.b"}, ex("agent.veto_feedback") | {"id": "other.c"},
              tie("other.fix", rec("other.a"), "corrects", rec("other.b")), tie("other.loose", rec("other.c"), "credits", {"place": place})]:
        (t / "in2" / (r["id"] + ".json")).write_text(json.dumps(r), encoding="utf-8")
    (theirs_at / "store").mkdir(parents=True)
    (theirs_at / "store" / "files.jsonl").write_text(json.dumps({"digest": "sha-256:" + held, "kind": "evidence", "at": "data/a.txt", "repo": "Org/Proj", "commit": "c" * 40, "date": "2026-01-02T03:04:05Z"}) + "\n", encoding="utf-8")
    kept = Store(theirs_at / "store").add(t / "in")
    Store(other / "store").add(t / "in2")
    (theirs_at / "read.json").write_text(json.dumps({"repo": "Org/Proj", "commit": "c" * 40, "date": "2026-01-02T03:04:05Z", "forward": "fwd"}), encoding="utf-8")
    into = lambda i: "only.ties" if i == "proj.rule_led" else "e1" if i.startswith("holon.") else "e0"
    (theirs_at / "records.tsv").write_text("record\tfolder\tfile\ttype\tauthor\tsha256\n" + "".join(
        "\t".join([i, into(i), i + ".json", r["type"], r["author"], hashlib.sha256(kept.bytes[i]).hexdigest()]) + "\n" for i, r in sorted(kept.records.items())), encoding="utf-8")
    real = page.FIELDS, page.PLAN, page.shown
    page.FIELDS, page.PLAN, page.shown = t / "fields", t / "studies.json", lambda repo, at, path: "Proj. why it is, and how it goes."
    try:
        files = {}
        theirs, more = page.own(files)
        by, X = {s["id"]: s for s in theirs}, {x["id"]: x for s in theirs for x in s["says"]}
        n = sum(r["type"] == "statement" for r in kept.records.values())
        say(sorted(by) == ["e0", "e1", "only.ties"] and all(s["own"] and s["repo"] == "Org/Proj" and s["report"] == "fwd/" + s["id"] for s in theirs) and len(X) == n == 20
            and all(x["conf"] == "own" and x["run"] is None and x["outside"] is None and x["again"] is None and x["says"] == kept.records[i]["says"] and x["when"] == kept.records[i]["when"] for i, x in X.items()),
            "a project's own records give one report for each of its folders and one statement for each statement record, in the record's words, with no run, no reader and no confidence")
        say(X["proj.rests"]["fails"] == ["rests_on_something_weaker"] and X["proj.rests"]["row"]["score"] < 0 and "fails" not in X["ontology.repair_proof"] and X["ontology.repair_proof"]["row"]["score"] > 0
            and by["e0"]["rows"][1:] == [1, 1] and by["e0"]["waits"] == {"no_method_yet": 1} and by["e1"]["rows"][1:] == [0, 0],
            "a row that fails is shown with the checker's reason, and a record with no row is counted with why it waits")
        say(more["proj.filed"]["grounds"] == kept.records["proj.filed"]["grounds"] and more["proj.filed"]["file"] == "proj.filed.json" and more["proj.filed"]["sha256"] == hashlib.sha256(kept.bytes["proj.filed"]).hexdigest()
            and "says" not in more["proj.filed"] and files == {"sha-256:" + held: {"kind": "evidence", "at": "data/a.txt", "repo": "Org/Proj", "commit": "c" * 40, "date": "2026-01-02"}}
            and by["e0"]["refs"] == [["evidence", "sha-256:" + held]] and by["e1"]["refs"] == [],
            "the rest of a record is kept for when it is opened, and a file it names is listed where the store says where it is")
        say(by["e0"]["date"] == "2026-03-04" and by["e1"]["date"] == "2026-01-02" and by["only.ties"]["says"] == [] and by["only.ties"]["records"] == {"link": 1},
            "a folder is dated by its latest result on record, or by the commit read where it gives none, and a folder of ties only has no statement")
        S = theirs + [{"id": "e0.report", "field": "nature", "repo": "Org/Proj", "commit": "d" * 40, "date": "2026-01-01", "read": True, "says": [{"id": "other.a", "conf": "low"}, {"id": "other.b", "conf": "low"}]}]
        tied, per, loose = page.ties(S)
        T, L = {s["source"]: s for s in tied["stores"]}, {l["id"]: l for s in tied["stores"] for l in s["links"]}
        under = lambda i, k: sorted(r["id"] for r in per[i][k])
        say(set(T) == {"proj-forward", "proj"} and T["proj-forward"]["own"] and not T["proj"]["own"] and [len(T["proj-forward"][k]) for k in ("comparisons", "links", "uses")] == [5, 7, 1]
            and under("ratchet.authority_uptake", "c") == ["ratchet.authority_uptake.amended", "ratchet.authority_uptake.frozen"] and under("ratchet.classifier", "u") == ["example.classifier_use"]
            and "holon.thirds_are_charge.test.tests" in under("holon.thirds_are_charge", "l") and "holon.thirds_are_charge.test.tests" in under("holon.thirds_are_charge.test", "l"),
            "every comparison, link and tie to a task of every store is kept for the page: a comparison and a tie under the statement they are about, a link under each of its ends")
        say(under("ratchet.authority_uptake", "l") == ["proj.rule_led"] and L["proj.rule_led"]["via"] == {"ratchet.authority_uptake.frozen": "ratchet.authority_uptake", "ratchet.authority_uptake.amended": "ratchet.authority_uptake"}
            and L["proj.rule_led"]["by"] == "another hand" and "by" not in L["proj.fixes"] and under("ratchet.classifier", "l") == ["proj.elsewhere"] and L["proj.elsewhere"]["to"] == place and loose == ["other.loose"],
            "a link between two comparisons is under the statement they are about, once; one that ends at a place is under its other end; one that reaches no statement on the page is named")
        C = {c["id"]: c for s in tied["stores"] for c in s["comparisons"]}
        say(C["ontology.grammar_question.t5"]["stake"] == {"missing": "not looked up"} and C["ontology.grammar_question.t5"]["sealed_by"] == [] and "match" not in C["ontology.grammar_question.t5"]
            and C["holon.local_state.content.frozen"]["sealed_by"]["freeze"]["path"] == "conformance/unify/A9A_LOCAL_STATE_STAKE_2.md" and C["holon.local_state.content.frozen"]["sealed_by"]["reads"][0] == ["reader 1 of draft 2", "fix_first"]
            and C["ratchet.authority_uptake.frozen"]["sealed_by"][0]["path"].endswith("RESULT.md") and C["ratchet.authority_uptake.frozen"]["runs"] == [1, 1] and "chance" not in C["ratchet.authority_uptake.frozen"],
            "a comparison keeps where its rule is, or that the plan is not on record, and how the order is known: a list of places, or the freeze with each reading before it")
        say(X["ratchet.authority_uptake"]["t"] == {"c": 2, "met": 1, "missed": 1, "l": 1} and X["ratchet.classifier"]["t"] == {"l": 1, "u": 1} and "t" not in X["proj.filed"] and "t" not in by["only.ties"]
            and by["e0"]["t"] == {"c": {"after": {"met": 1}, "before": {"missed": 1}, "unknown": {"void": 1, "missed": 1}}, "l": {"same_evidence": 1, "tests": 1, "corrects": 1, "led_to": 1, "credits": 1}, "u": {"lesson": 1}},
            "each statement counts what is tied to it, and a report counts each record once, however many of its statements it is under")
        say(X["ontology.repair_hardware"]["against"] == [{"by": "ontology.repair_proof", "relation": "corrects", "because": "A says more than B found.", "read": "no decision on record", "a": None, "own": True}]
            and L["proj.fixes"]["against"] is True and L["other.fix"]["against"] is True and "against" not in S[-1]["says"][1] and "against" not in X["ontology.repair_proof"],
            "a link among a project's own records that corrects a statement counts against it, with no decision on record; a harvest's link is left to the harvest's own count")
        g = {x["id"]: x for x in page.own_gates(theirs, tied, loose)}
        say(g["own"]["is"] == "no" and g["own"]["why"] == "1 of 20 statements have a row that fails (rests on something weaker: 1), and 1 of their 13 other records have no row yet (no method yet: 1)"
            and g["ties"]["is"] == "no" and g["ties"]["why"].endswith("1 of them name no statement on this page") and [x["is"] for x in page.own_gates([], tied, [])] == ["yes"],
            "the checks say how many of a project's own records fail or wait, and whether every tie is under a statement")
        plan = {"missions": [{"id": "m", "name": "Proj", "repo": "Org/Proj", "why": "why it is", "how": "how it goes"}],
                "studies": [{"id": "read", "mission": "m", "field": "nature", "asks": "?", "from": ["e0"]}, {"id": "theirs", "mission": "m", "field": "nature", "own": True, "asks": "?", "from": ["e0", "e1", "only"]}]}
        page.PLAN.write_text(json.dumps(plan), encoding="utf-8")
        got = page.topics(S)
        say([x["reports"] for x in got["studies"]] == [["e0.report"], ["e0", "e1", "only.ties"]] and got["studies"][1]["conf"] == "own" and "end" not in got["studies"][1] and got["studies"][0]["conf"] != "own"
            and got["missions"][0]["at"] == "d" * 40, "a study marked as a project's own holds its own folders only, and one that is not holds none of them; no answer is drawn for it; a mission is read at the commit a harvest read")
        page.PLAN.write_text(json.dumps(plan | {"studies": plan["studies"] + [{"id": "none", "mission": "m", "field": "nature", "own": True, "asks": "?", "from": ["e0.report"]}]}), encoding="utf-8")
        try:
            page.topics(S); refused = ""
        except SystemExit as e:
            refused = str(e)
        say(refused == "none has no report", "a study marked as a project's own that names no such folder is refused")
    finally:
        page.FIELDS, page.PLAN, page.shown = real

print("\n%s" % ("everything passed" if not bad else "%d WRONG" % bad))
sys.exit(1 if bad else 0)
