#!/usr/bin/env python3
"""Run the whole workflow with stand-ins for the models and for git. No network and no money.  Run: .venv/bin/python test.py"""
import argparse, contextlib, hashlib, io, json, sys, tempfile, uuid
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import flow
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


class Fake:
    stubborn = slow = disputed = mended = fussy = lost = None
    up = ()                                 # parts where the simple check sends one statement up
    unsure = blind = simple = bare = forgets = None

    def __init__(self):
        self.calls, self.crash, self.prompts, self.mends = [], set(), [], []

    def __call__(self, log, row, step, model, system, user, shape=None):
        log.hold(0.01)
        self.calls.append((row, step))
        self.prompts.append((row, step, user))
        log.settle(0.01, 0.01)
        call = uuid.uuid4().hex
        log.add(event="start", call=call, row=row, step=step)
        if (row, step) in self.crash:
            self.crash.discard((row, step))
            raise RuntimeError("the power went out")
        log.add(event="end", call=call, row=row, step=step, cost=0.01)
        n = self.calls.count((row, step))
        if step in ("write", "mend"):
            assert model == (flow.SENIOR if step == "mend" else flow.WRITER)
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
                return {"look": [said(row.split("+")[0], "wrong")]}
            if row == self.simple:
                return {"look": [said(ids[0], "stronger")] if n == 1 else []}
            return {"look": [said(ids[0], "unsure")] if row in self.up else []}
        if step == "challenge":
            ids = [r["id"] for r in json.loads(user.split("<statements>\n")[1].split("\n</statements>")[0])]
            p = {"record": ids[0], "kind": "wrong", "severity": "must_fix", "what": "x"}
            if "+" in row:
                return {"problems": [{**p, "record": i} for i in ids]}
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
    names = ["lock.v%d.review" % k for k in range(1, 10)]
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
    say("9 experiments, 10 parts" in out and not fake.calls and not d.exists(), "a price is given without a call, and without starting anything")
    go(flow.run, ask(0.0), d)
    p = json.loads((d / "plan.json").read_text())
    say(len(p["parts"]) == 10 and not fake.calls, "with a limit of nothing, the parts are planned and no call is made")
    say([x[2:] for x in p["parts"][:2]] == [[["F%d" % k for k in range(1, 11)], False], [["F11", "F12"], True]], "a long experiment is cut in pieces, and only the last takes what held")
    p["cap"] = 9.0
    p.pop("planted", None)
    (d / "plan.json").write_text(json.dumps(p))
    fake.stubborn, fake.slow, fake.disputed, crash, fake.mended, fake.fussy, fake.lost, fake.simple = names[1:]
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
    say(of(fake.simple) == ["agreed"] * 3 and [s for r, s in fake.calls if r == fake.simple] == ["write", "look", "conditions", "write", "write", "look"],
        "a simple problem is mended and checked again by the same small model, and goes no further")
    say([m for r, m in fake.mends if r == fake.simple]== [[fake.simple + ".f1", fake.simple + ".f2"]] * 2, "a mend is asked for the statements it is about and no others, and asked again when one is forgotten")
    seen2 = [u for r, s, u in fake.prompts if (r, s) == (fake.simple, "look")][1]
    say(len(json.loads(seen2.split("<statements>\n")[1].split("\n</statements>")[0])) == 2, "and only those are checked again")
    say((fake.disputed, "mend") in fake.calls and fake.calls.count((fake.disputed, "write")) == 1, "a serious objection is mended by the senior writer")
    say(fake.calls.count((fake.disputed, "challenge")) == 2 and (fake.disputed, "sides") in fake.calls, "after two rounds it stops, and both sides are set out")
    first, last = [[u for r, s, u in fake.prompts if r == fake.disputed and s in w] for w in (("write", "mend"), ("challenge",))]
    say(all("the_readers_test" not in x[0] and "the_readers_test" in x[1] for x in (first, last)), "an objection sends both models further back, to the reader's own tests")
    say(of(fake.mended) == ["agreed"] * 3 and any(r["first"] for r in rep if r["part"] == fake.mended), "what was mended is agreed, and the first objection is kept on record")
    say(of(fake.fussy) == ["agreed"] * 3 and fake.calls.count((fake.fussy, "write")) == 1, "a minor objection holds nothing up")
    say(sorted(of(fake.lost)) == ["agreed", "agreed", "disputed"], "an objection that names no statement counts against all that were sent up")
    say(of(crash) == ["agreed"] * 3 and fake.calls.count((crash, "write")) == 1, "after a crash it carries on from the last step, and doesn't pay for the writing twice")
    say("calls that never came back: 1" in out, "the call that died is still counted")
    q = json.loads((d / "plan.json").read_text())
    pl = q["planted"]
    say(len(pl) >= 10 and len({x[1] for x in pl}) == len(pl) and "%d of %d seen" % (len(pl), len(pl)) in out and all(pile[x[1]] == "agreed" for x in pl),
        "mistakes are planted, each in a different agreed statement, and the count of those seen is shown")
    say(not any("+" in r and s == "challenge" and not r.endswith("+again") for r, s in fake.calls), "a planted mistake tests the simple check, and costs no dear call")
    say(len(q["again"]) == 2 and all(pile[i] == "agreed" for x in q["again"].values() for i in x) and out.count("serious objections") == 2, "two parts that the simple check passed are shown to the challenger as well")
    say(not (d / "kept").exists() and not (store / "records").exists(), "nothing is kept before a person decides")
    dec = Path(t) / "d.json"
    settle = lambda x: (dec.write_text(json.dumps(x)), go(flow.decide, argparse.Namespace(decisions=dec), d))[1]
    inside = lambda: sorted(flow.Store(store).bytes) if (store / "records").exists() else []
    home_of = {r["id"]: r["part"] for r in rep if r["id"] in pile}
    stuck = {home_of[k] for k, v in pile.items() if v != "agreed"}
    plain = sorted(k for k in pile if home_of[k] not in stuck)
    keep = [k for k, v in pile.items() if k.startswith(fake.disputed) and v == "agreed"]
    no = [k for k, v in pile.items() if k.startswith(fake.disputed) and v == "disputed"]
    shown = json.loads((d / "plan.json").read_text())["again"]       # the stand-in from another maker objects to all it is shown
    plain = [k for k in plain if home_of[k] not in shown]
    out = settle({})
    say(len(shown) == 2 and all("%s waits" % i in out and "has an objection to check" in out and not [k for k in inside() if home_of[k] == i] for i in shown),
        "an objection from another maker holds its part back until it has been checked")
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
say(gather.plans_for("k/EDIT1_RESULTS.md", ["k/PREREG_EDIT1.md", "k/PREREG_EDIT2.md"], {}) == ["k/PREREG_EDIT1.md"] and gather.plans_for("a/RESULTS.md", ["a/PREREGISTRATION.md", "b/PREREGISTRATION.md"], {}) == ["a/PREREGISTRATION.md"]
    and not gather.plans_for("k/CAL_RESULTS.md", ["k/PREREG_EDIT1.md"], {}), "a report gets its own plan, and never a neighbour's")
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
    try:
        log.hold(0.2); ok = False
    except flow.Stop:
        ok = True
    say(ok, "a call that could pass the limit is never made")
print("\n%s" % ("everything passed" if not bad else "%d WRONG" % bad))
sys.exit(1 if bad else 0)
