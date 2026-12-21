#!/usr/bin/env python3
"""Break one thing at a time in the examples, and see that the checker says so.  Run: python3 test.py"""
import copy, io, json, shutil, sys, tempfile
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import study

EX = Path(__file__).resolve().parent / "examples"
recs, unread, _ = study.load(EX)
bad = 0


def say(ok, what):
    global bad
    bad += not ok
    print(("ok    " if ok else "WRONG ") + what)


def answer(changed, extra=()):
    with tempfile.TemporaryDirectory() as t:
        shutil.copytree(EX, t, dirs_exist_ok=True)
        for i, r in changed.items():
            (Path(t) / (i + ".json")).write_text(json.dumps(r), encoding="utf-8")
        for name, text in extra:
            (Path(t) / name).write_text(text, encoding="utf-8")
        return study.check(t), study.load(t)[0]


def broken(i, change, token, what):
    r = copy.deepcopy(recs[i])
    change(r)
    res, _ = answer({i: r})
    hit = [w for k, (a, w) in res.items() if a == "fails" and (k == i or k.endswith(i + ".json"))]
    say(any(token in w for w in hit), "refuses: %s (%s)" % (what, token))


res = study.check(EX)
pend = {i for i, (a, _) in res.items() if a == "pending"}
say(not unread and all(a != "fails" for a, _ in res.values()), "accepts every example")
say(pend == {"example.classifier_use"}, "a use with no method is pending, not a pass")

HW, PF, CO = "ontology.repair_hardware", "ontology.repair_proof", "example.repair_conclusion"
FR, AM, VO = "ratchet.authority_uptake.frozen", "ratchet.authority_uptake.amended", "ontology.grammar_question.t5"
LE, CA, VE = "holon.control_cannot_fail", "holon.baryo0_plant", "agent.veto_feedback"
ID, OT, TL = "holon.thirds_are_charge", "holon.thirds_are_charge.test", "holon.thirds_are_charge.test.tests"
LC, FZ, RP, DR = "holon.local_state_computed", "holon.local_state.content.frozen", "holon.local_state.replaces", "holon.local_state.draft"


def put(**k):
    return lambda r: r.update(k)


def cut(*k):
    return lambda r: [r.pop(x) for x in k]


broken(HW, put(strength="proved"), "strength_does_not_fit_kind", "a measurement that calls itself proved")
broken(HW, put(grounds=[]), "shape", "a statement with no grounds")
broken(HW, cut("when"), "shape", "a statement that doesn't say when it holds")
broken(HW, put(withdrawn=True), "shape", "a record that states its own standing")
broken(HW, put(grounds=[g for g in recs[PF]["grounds"] if g["role"] == "proof"]), "reported_without_source", "a report with no source")
broken(HW, put(held="asserted", wrong_if="x"), "ground_not_pinned", "a claim of one's own on grounds nobody pinned")
broken(CO, cut("wrong_if"), "nothing_could_prove_it_wrong", "a conclusion nothing could prove wrong")
broken(CO, put(kind="proof", strength="proved"), "rests_on_something_weaker", "a proof that rests on a measurement")
broken(CO, put(kind="proof", strength="proved"), "proved_without_proof", "proved, with no proof")
broken(CO, put(grounds=[{"role": "rests_on", "ref": {"record": "ontology.grammar_question"}}]), "rests_on_something_weaker", "a measured conclusion that rests on an open question")
broken(CO, put(grounds=[{"role": "mentions", "ref": {"record": HW}}]), "measured_without_run", "measured, with no run and nothing it rests on")
broken(CO, put(grounds=[{"role": "rests_on", "ref": {"record": CO}}]), "rests_on_itself", "a conclusion that rests on itself")
broken(CO, put(grounds=[{"role": "rests_on", "ref": {"record": FR}}]), "must_name_a_statement", "resting on a comparison")
broken(FR, put(clause=recs[AM]["clause"], stake=recs[AM]["stake"]), "scored_twice_under_one_rule", "two scores under one rule")
broken(FR, cut("sealed_by"), "sealed_without_evidence", "sealed beforehand, with no evidence")
broken(FR, put(runs={"planned": 3, "finished": 1}, why="") , "shape", "an empty reason")
broken(FR, lambda r: (r.update(runs={"planned": 3, "finished": 1}), r.pop("why")), "runs_missing_without_reason", "three runs planned, one finished, no reason given")
broken(FR, put(chance="0"), "shape", "a chance of zero")
broken(FR, put(runs={"planned": 1, "finished": 0}), "scored_without_a_run", "a score with no run")
broken(VO, put(match="missed"), "match_does_not_fit_state", "a void run scored as a miss")
broken(VO, cut("why"), "gap_without_reason", "a void run with no reason")
broken(FR, cut("match"), "match_does_not_fit_state", "a scored rule with neither a match nor the answer that came")
r = copy.deepcopy(recs[FR])
r.pop("match"); r.update(verdict="BRANCH-B", why="the plan named three branches and favoured none")
res, _ = answer({FR: r})
say(res[FR] == ("holds", []), "a scored rule that favoured no answer holds with no match, when it gives the answer that came and says why")
broken(LE, put(strength="measured"), "strength_does_not_fit_kind", "a lesson that calls itself measured")
broken(CO, put(grounds=[{"role": "rests_on", "ref": {"record": LE}}]), "lesson_is_not_evidence", "a measured conclusion that rests on a lesson")
broken(CO, put(kind="proof", strength="proved", grounds=[{"role": "rests_on", "ref": {"record": LE}}]), "lesson_is_not_evidence", "a proof that rests on a lesson")
broken(LE, cut("lesson"), "lesson_parts", "a lesson with no way to spot or fix it")
broken(CA, put(grounds=recs[CA]["grounds"][:1] + [{"role": "case_of", "ref": {"record": HW}}]), "case_of_names_no_lesson", "a case of something that isn't a lesson")
broken(VE, lambda r: r["reads"][0].update(joint="held"), "joint_does_not_fit_readers", "one reader said to hold something together")

broken(OT, put(kind="conclusion"), "owed_not_on_a_question", "an owed test that isn't a question")
broken(OT, cut("decided_by"), "owed_without_decided_by", "an owed test that doesn't say what will decide it")
broken(OT, lambda r: r["owed"].update(state="registered"), "owed_state_does_not_fit", "an owed test called registered that names no registration")
broken(OT, lambda r: r["owed"].update(registered=[{"record": ID}]), "owed_state_does_not_fit", "an owed test called open that names a registration")
broken(OT, lambda r: r["owed"].update(group=[]), "shape", "an owed test in no group")
broken(OT, lambda r: r["owed"].pop("kills"), "shape", "an owed test that doesn't say what would kill the claim")
broken(LC, put(decided_by="a later run"), "decided_by_on_something_settled", "a measurement that says what will decide it")
broken(LC, lambda r: r["grounds"][2].pop("how"), "replay_does_not_say_what_was_compared", "a replay that doesn't say what was compared")
broken(LC, lambda r: (r["paper"].update(mark="replayed"), r["grounds"].pop(2)), "mark_without_its_ground", "marked replayed, with no replay")
broken(LC, lambda r: r["paper"].update(mark="proved"), "mark_without_its_ground", "marked proved, with no proof")
broken(LC, lambda r: r["paper"].update(mark="checked"), "shape", "a mark the format doesn't have")
broken(FZ, put(sealed="after"), "freeze_not_sealed_before", "a freeze given as the evidence for a rule sealed afterwards")
broken(FZ, lambda r: r["sealed_by"]["reads"][0].update(verdict="fine"), "shape", "a reader's verdict the format doesn't have")
broken(FZ, lambda r: r["sealed_by"].pop("audit"), "shape", "a freeze that doesn't say whether it was audited")
broken(FZ, lambda r: r["sealed_by"].update(freeze={"record": ID}), "shape", "a freeze that names no commit")
broken(RP, put(relation="supersedes"), "shape", "a link with a word that belongs to CEG")
r = copy.deepcopy(recs[CO])
r["grounds"] = [{"role": "replay", "ref": {"record": HW}, "how": "the outputs were compared byte for byte"}]
res, _ = answer({CO: r})
say(res[CO] == ("holds", []), "a run made again counts as a run")
r = copy.deepcopy(recs[LC])
r["paper"]["mark"] = "replayed"
res, _ = answer({LC: r})
say(res[LC] == ("holds", []), "marked replayed, with a replay, holds")
res, _ = answer({TL: {**recs[TL], "relation": "related"}})
say(res[OT] == ("pending", ["tests_link_not_held"]), "an owed test with no link to what it tests is pending, not a pass")

res, _ = answer({}, [("z.json", json.dumps(recs[HW]))])
say(any(w == ["id_used_twice"] for _, w in res.values()), "refuses: one id used twice (id_used_twice)")
res, _ = answer({}, [("z.json", '{"id": "a", "id": "b"}')])
say(any(w == ["unreadable"] for _, w in res.values()), "refuses: one name used twice in a file (unreadable)")

r = copy.deepcopy(recs[CO])
r["grounds"][0]["ref"] = {"record": "not.here"}
res, _ = answer({CO: r})
say(res[CO] == ("pending", ["record_not_held"]), "a record that isn't held is pending, not a pass")
r["grounds"] = [{"role": "run", "ref": {"file": {"alg": "sha-256", "value": "0" * 64}}}]
res, _ = answer({CO: r})
say(res[CO] == ("pending", ["file_not_held"]), "a file that isn't held is pending, not a pass")

down, also = study.falls(EX, "ratchet.classifier")
say(down == ["ratchet.early_warning"] and also == ["example.classifier_use"], "taking back the classifier flags what rested on it, and nothing else")
down, _ = study.falls(EX, HW)
say(down == [CO], "taking back the hardware result leaves the proof alone")
say(study.falls(EX, ID) == ([], []) and study.falls(EX, DR) == ([], []), "taking back a claim flags neither the test it owes nor the plan that replaced a draft")
c = copy.deepcopy(recs[FR])
for p, bits in (("0.5", 1.0), ("0.01", 6.64), ("1", 0.0)):
    c["chance"] = p
    say(study.surprise(c) == bits, "a chance of %s is %s bits of surprise" % (p, bits))
buf = io.StringIO()
study.table(EX, buf)
rows = {x.split(",")[0]: x for x in buf.getvalue().splitlines()}
say(",proved," not in rows[HW] and "missed" in rows[HW] and ",proved," in rows[PF], "the table calls the proof proved, and the hardware run measured and missed")

with tempfile.TemporaryDirectory() as t:                 # what another folder holds counts as held, and is not answered for
    a, b = Path(t) / "a", Path(t) / "b"
    a.mkdir(); b.mkdir()
    shutil.copy(EX / "ratchet.early_warning.json", a)
    shutil.copy(EX / "ratchet.classifier.json", b)
    alone, both = study.check(a), study.check(a, [b])
    say(alone == {"ratchet.early_warning": ("pending", ["record_not_held"])} and both == {"ratchet.early_warning": ("holds", [])},
        "a record that another folder holds counts as held, and only this folder's records are answered for")
    r = json.loads((b / "ratchet.classifier.json").read_text())
    (b / "ratchet.classifier.json").write_text(json.dumps({**r, "kind": "question", "strength": "open", "wrong_if": r.get("wrong_if", "x")}))
    say(study.check(a, [b])["ratchet.early_warning"] == ("fails", ["rests_on_something_weaker"]),
        "and a record held elsewhere is read: resting on one that is weaker fails")

try:
    import jsonschema
    v = jsonschema.Draft202012Validator(study.SCHEMA)
    n = diff = 0
    junk = [None, "", "x", 0, -1, True, [], {}, {"missing": "x"}, {"record": "a.b"}]

    def spots(x, path=()):
        yield path
        for k, y in (x.items() if isinstance(x, dict) else enumerate(x) if isinstance(x, list) else ()):
            yield from spots(y, path + (k,))

    for rec in recs.values():
        for path in spots(rec):
            for j in junk if path else []:
                m = copy.deepcopy(rec)
                o = m
                for k in path[:-1]:
                    o = o[k]
                o[path[-1]] = j
                n += 1
                diff += v.is_valid(m) != study.fits(m, study.SCHEMA)
    say(diff == 0, "agrees with a separate schema checker on %d broken records" % n)
except ImportError:
    print("skip  jsonschema isn't installed, so the two schema checkers weren't compared")

print("\n%s" % ("everything passed" if not bad else "%d WRONG" % bad))
sys.exit(1 if bad else 0)
