#!/usr/bin/env python3
"""Run the reference, so that another program can be held to what it says.

    pin_rows.py cases [--to DIR]     write the cases and what the reference says of each. DIR is rust/pins unless given
    pin_rows.py stores --to DIR      what the reference makes of each store now. Nothing is written in the repository
    pin_rows.py time                 how long the reference takes to make the rows of every store: five processes, each alone

The reference is format/study.py and harness/store.py, run by Python 3.13. design/briefs/ROWS.md is the brief. A case is a
few steps: files copied from format/examples, a file written with one thing changed, and a command. What the command
prints, what it writes and the number it ends with are kept in cases.json. PINS_SHAPE.md, written beside it, says what each
member is. This program writes its cases by code and runs the reference on each. It never runs the program being held.
"""
import copy, hashlib, json, os, shutil, statistics, subprocess, sys, tempfile, time
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
EX = ROOT / "format" / "examples"
REFERENCE = ["format/study.py", "format/study.schema.json", "harness/store.py"]
SPEC = "ciris/study-pins/0"
HERE = "{here}"
ENV = {"PATH": os.environ.get("PATH", ""), "PYTHONUTF8": "1", "LC_ALL": "C.UTF-8", "PYTHONDONTWRITEBYTECODE": "1"}

NAMES = ["strength_does_not_fit_kind", "lesson_parts", "reported_without_source", "nothing_could_prove_it_wrong",
         "ground_not_pinned", "proved_without_proof", "measured_without_run", "decided_by_on_something_settled",
         "owed_not_on_a_question", "owed_without_decided_by", "owed_state_does_not_fit", "mark_without_its_ground",
         "replay_does_not_say_what_was_compared", "must_name_a_record", "must_name_a_statement", "lesson_is_not_evidence",
         "rests_on_something_weaker", "case_of_names_no_lesson", "joint_does_not_fit_readers", "rests_on_itself",
         "match_does_not_fit_state", "gap_without_reason", "sealed_without_evidence", "freeze_not_sealed_before",
         "runs_missing_without_reason", "scored_without_a_run", "scored_twice_under_one_rule",
         "record_not_held", "file_not_held", "row_not_checked", "no_method_yet", "tests_link_not_held"]
# must_name_a_statement is one name for two rows of the brief's tables: a statement's ground, and a comparison or a use
PARTS = ["4.2.%d" % n for n in range(1, 8)] + ["4.3.%d" % n for n in range(1, 9)] + ["rows.%d" % n for n in range(1, 7)] \
    + ["checking.%d" % n for n in range(1, 5)] + ["4.4", "4.5", "4.7", "adding", "4.10"] \
    + ["refusal." + x for x in ("unreadable", "no_proper_id", "does_not_fit", "already_here", "not_a_record_file", "not_a_store",
                                "name_not_utf8", "cannot_read")]


def sha(b):
    return hashlib.sha256(b).hexdigest()


# ---------------------------------------------------------------------------------------------------- the examples

REC = {p.stem: json.loads(p.read_bytes()) for p in sorted(EX.glob("*.json"))}
HW, PF, CO = "ontology.repair_hardware", "ontology.repair_proof", "example.repair_conclusion"
FR, AM, VO = "ratchet.authority_uptake.frozen", "ratchet.authority_uptake.amended", "ontology.grammar_question.t5"
LE, CA, VE = "holon.control_cannot_fail", "holon.baryo0_plant", "agent.veto_feedback"
ID, OT, TL = "holon.thirds_are_charge", "holon.thirds_are_charge.test", "holon.thirds_are_charge.test.tests"
LC, FZ, RP, DR = "holon.local_state_computed", "holon.local_state.content.frozen", "holon.local_state.replaces", "holon.local_state.draft"
GQ, BAND, USE, EW, CL = "ontology.grammar_question", "ontology.repair_hardware.band", "example.classifier_use", "ratchet.early_warning", "ratchet.classifier"
SAME, HTP, AU = "example.one_count_not_two", "ontology.hardware_tests_proof", "ratchet.authority_uptake"
PLACE = REC[HW]["grounds"][0]["ref"]
ROW = {"row": {"alg": "sha-256", "value": "0" * 64}}


def file_ref(data):
    return {"file": {"alg": "sha-256", "value": sha(data)}}


def put(**k):
    return lambda r: r.update(k)


def cut(*k):
    return lambda r: [r.pop(x) for x in k]


def both(*changes):
    return lambda r: [c(r) for c in changes]


def edited(i, change):
    r = copy.deepcopy(REC[i])
    change(r)
    return r


def long_escapes(text):
    """A JSON text with each short escape written as a backslash, u and four digits. The value it gives is the same."""
    out, n = [], 0
    while n < len(text):
        if text[n] == "\\" and text[n + 1] != "u":
            c = text[n + 1]
            out.append("\\u%04x" % ord({"b": "\b", "f": "\f", "n": "\n", "r": "\r", "t": "\t"}.get(c, c)))
            n += 2
        elif text[n] == "\\":
            out.append(text[n:n + 2])
            n += 2
        else:
            out.append(text[n])
            n += 1
    return "".join(out)


def named(x):
    """The ids a value names, as the format writes a reference to a record."""
    if isinstance(x, dict):
        if set(x) == {"record"} and isinstance(x["record"], str):
            yield x["record"]
        else:
            for v in x.values():
                yield from named(v)
    elif isinstance(x, list):
        for v in x:
            yield from named(v)


def beside(records, more=()):
    """The examples a folder needs so that what its records name is held: each one named, and what those name."""
    want, todo = set(), [i for r in records.values() if isinstance(r, dict) for i in named(r)] + list(more)
    while todo:
        i = todo.pop()
        if i in REC and i not in want and i not in records:
            want.add(i)
            todo += list(named(REC[i]))
    return sorted(want)


# ---------------------------------------------------------------------------------------------------- a case

CASES = []


class Case:
    def __init__(self, name, about, covers=(), withholds=()):
        assert name not in {c.name for c in CASES}, name
        self.name, self.about, self.covers, self.withholds, self.steps = name, about, list(covers), list(withholds), []
        CASES.append(self)

    def copy(self, i, to):
        self.steps.append({"copy": "format/examples/%s.json" % i, "to": to})
        return self

    def put(self, path, data, here=False):
        if isinstance(data, dict) or isinstance(data, list):
            data = json.dumps(data)                 # as format/test.py writes a record it has changed
        if isinstance(data, str):
            data = data.encode("utf-8")
        try:
            step = {"put": path, "text": data.decode("utf-8")}
            if "\r" in step["text"] or any(ord(c) < 32 and c not in "\n\t" for c in step["text"]) or "\x7f" in step["text"]:
                raise UnicodeDecodeError("utf-8", data, 0, 1, "kept as hex so that no tool changes it")
        except UnicodeDecodeError:
            step = {"put": path, "hex": data.hex()}
        if here:
            step["here"] = True
        self.steps.append(step)
        return self

    def put_named(self, name_hex, data):
        self.steps.append({"put_named": name_hex, "hex": data.hex()})
        return self

    def link(self, path, to):
        self.steps.append({"link": path, "to": to})
        return self

    def mkdir(self, path):
        self.steps.append({"mkdir": path})
        return self

    def remove(self, path):
        self.steps.append({"remove": path})
        return self

    def folder(self, to, records=None, more=(), files=None):
        """A folder: the records given, the examples they name, and any other files."""
        records = records or {}
        for i in beside(records, more):
            self.copy(i, "%s/%s.json" % (to, i))
        for i, r in records.items():
            self.put("%s/%s.json" % (to, i), r)
        for name, data in (files or {}).items():
            self.put("%s/%s" % (to, name), data)
        return self

    def run(self, *args, refusal=None, begins=None, differs=None, stand_in=None, usage=False):
        step = {"run": [a if isinstance(a, str) else {"hex": a.hex()} for a in args]}      # bytes: an argument that is no UTF-8
        if usage:
            step["usage"] = True
        if refusal is not None:
            step["refusal"] = refusal
        if begins is not None:
            step["refusal_begins"] = begins
        if differs is not None:
            step["differs"] = differs
        if stand_in is not None:
            step["stand_in"] = {"put": stand_in[0], "text": stand_in[1]}
        self.steps.append(step)
        return self


def check_case(name, about, records=None, more=(), files=None, covers=(), withholds=(), **run):
    """One folder, ex, and `check ex`."""
    c = Case(name, about, covers, [(w, next(iter(records))) if isinstance(w, str) else w for w in withholds])
    c.folder("ex", records, more, files)
    return c.run("check", "ex", **run)


# ---------------------------------------------------------------------------------------------------- the cases

def cases():
    c = Case("examples", "the 28 examples as they are", covers=["4.7", "4.10"],
             withholds=[(n, i) for n in NAMES if n != "no_method_yet" for i in [None]])
    for i in sorted(REC):
        c.copy(i, "ex/%s.json" % i)
    c.run("check", "ex")

    # ---- 4.6, a statement
    for kind in ("fact", "proof", "conclusion", "lesson", "definition", "choice", "question"):
        for s in (None, "proved", "measured", "open", "wager"):
            if (kind, s) != ("fact", "measured"):
                check_case("strength_%s_%s" % (kind, s or "none"), "a %s whose strength is %s" % (kind, s or "not given"),
                           {HW: edited(HW, both(put(kind=kind), put(strength=s) if s else cut("strength")))})
    check_case("lesson_without_its_parts", "a lesson with no way to spot or fix it", {LE: edited(LE, cut("lesson"))})
    check_case("lesson_parts_on_a_fact", "a fact that carries a lesson's parts", {HW: edited(HW, put(lesson=REC[LE]["lesson"]))})
    check_case("reported_without_source", "a report with no source",
               {HW: edited(HW, put(grounds=[g for g in REC[PF]["grounds"] if g["role"] == "proof"]))})
    check_case("reported_with_a_mention_alone", "a report that mentions a place and names no source",
               {HW: edited(HW, put(grounds=[{"role": "mentions", "ref": PLACE}]))})
    check_case("nothing_could_prove_it_wrong", "a conclusion of one's own that nothing could prove wrong", {CO: edited(CO, cut("wrong_if"))})
    check_case("definition_needs_no_wrong_if", "a definition of one's own, which needs nothing that could prove it wrong",
               {HW: edited(HW, both(put(kind="definition", held="asserted", grounds=[{"role": "mentions", "ref": PLACE}]), cut("strength")))},
               withholds=["nothing_could_prove_it_wrong", "ground_not_pinned"])
    check_case("choice_needs_a_wrong_if", "a choice of one's own that nothing could prove wrong",
               {HW: edited(HW, both(put(kind="choice", held="asserted", grounds=[{"role": "mentions", "ref": PLACE}]), cut("strength")))})
    check_case("ground_not_pinned", "a claim of one's own on a ground that names only a place", {HW: edited(HW, put(held="asserted", wrong_if="x"))})
    check_case("mention_needs_no_pin", "a claim of one's own that mentions a place and rests on records",
               {CO: edited(CO, lambda r: r["grounds"].append({"role": "mentions", "ref": PLACE}))}, withholds=["ground_not_pinned"])
    check_case("one_ground_of_three_not_pinned", "a claim of one's own that rests on two records and names a place as its source",
               {CO: edited(CO, lambda r: r["grounds"].append({"role": "source", "ref": PLACE}))})
    check_case("proved_without_proof", "a proof of one's own with no proof, resting on a measurement",
               {CO: edited(CO, put(kind="proof", strength="proved"))})
    check_case("proof_with_a_pinned_proof", "a proof of one's own whose proof is a file the folder holds",
               {PF: edited(PF, put(held="asserted", wrong_if="x", grounds=[{"role": "proof", "ref": file_ref(b"the proof\n")}]))},
               files={"proof.txt": b"the proof\n"}, withholds=["proved_without_proof", "ground_not_pinned", "file_not_held"])
    check_case("proved_on_a_run", "a proof of one's own with a run and no proof",
               {CO: edited(CO, put(kind="proof", strength="proved", grounds=[{"role": "run", "ref": {"record": HW}}]))})
    check_case("measured_without_run", "measured, with no run and nothing it rests on",
               {CO: edited(CO, put(grounds=[{"role": "mentions", "ref": {"record": HW}}]))})
    check_case("measured_on_a_control", "measured, on a control alone",
               {CO: edited(CO, put(grounds=[{"role": "control", "ref": {"record": HW}}]))})
    check_case("measured_on_a_replay", "measured, on a run made again",
               {CO: edited(CO, put(grounds=[{"role": "replay", "ref": {"record": HW}, "how": "the outputs were compared byte for byte"}]))},
               withholds=["measured_without_run"])
    check_case("measured_on_a_run", "measured, on a run", {CO: edited(CO, put(grounds=[{"role": "run", "ref": {"record": HW}}]))},
               withholds=["measured_without_run"])
    check_case("decided_by_on_a_measurement", "a measurement that says what will decide it", {LC: edited(LC, put(decided_by="a later run"))})
    check_case("decided_by_on_a_choice", "a choice, which has no strength, that says what will decide it", {DR: edited(DR, put(decided_by="a later run"))})
    check_case("owed_not_on_a_question", "an owed test that is a conclusion", {OT: edited(OT, put(kind="conclusion"))}, more=[TL])
    check_case("owed_without_decided_by", "an owed test that does not say what will decide it", {OT: edited(OT, cut("decided_by"))}, more=[TL])
    check_case("owed_registered_names_nothing", "an owed test called registered that names no registration",
               {OT: edited(OT, lambda r: r["owed"].update(state="registered"))}, more=[TL])
    check_case("owed_read_names_nothing", "an owed test called read that names no registration",
               {OT: edited(OT, lambda r: r["owed"].update(state="read"))}, more=[TL])
    check_case("owed_open_names_a_registration", "an owed test called open that names a registration",
               {OT: edited(OT, lambda r: r["owed"].update(registered=[{"record": ID}]))}, more=[TL])
    check_case("owed_registered_names_one", "an owed test called registered that names its registration",
               {OT: edited(OT, lambda r: r["owed"].update(state="registered", registered=[{"record": ID}]))}, more=[TL],
               withholds=["owed_state_does_not_fit"])
    check_case("owed_read_names_one", "an owed test called read that names its registration",
               {OT: edited(OT, lambda r: r["owed"].update(state="read", registered=[{"record": ID}]))}, more=[TL],
               withholds=["owed_state_does_not_fit"])
    check_case("mark_replayed_without_replay", "marked replayed, with no replay",
               {LC: edited(LC, lambda r: (r["paper"].update(mark="replayed"), r["grounds"].pop(2)))})
    check_case("mark_proved_without_proof", "marked proved, with no proof", {LC: edited(LC, lambda r: r["paper"].update(mark="proved"))})
    check_case("mark_replayed_with_replay", "marked replayed, with a replay", {LC: edited(LC, lambda r: r["paper"].update(mark="replayed"))},
               withholds=["mark_without_its_ground"])
    check_case("mark_proved_with_proof", "marked proved, with a proof",
               {PF: edited(PF, put(paper={**REC[LC]["paper"], "mark": "proved"}))}, withholds=["mark_without_its_ground"])
    check_case("mark_not_given", "a paper's mark that is not given", {LC: edited(LC, lambda r: r["paper"].update(mark={"missing": "not marked"}))},
               withholds=["mark_without_its_ground"])
    check_case("replay_without_how", "a replay that does not say what was compared", {LC: edited(LC, lambda r: r["grounds"][2].pop("how"))})
    check_case("rests_on_a_file", "resting on a file", {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": file_ref(b"x")}]))},
               files={"x.txt": b"x"})
    check_case("case_of_a_place", "a case of a place", {CA: edited(CA, lambda r: r["grounds"].__setitem__(1, {"role": "case_of", "ref": PLACE}))})
    check_case("rests_on_a_row", "resting on a signed row", {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": ROW}]))},
               withholds=["must_name_a_record"])
    check_case("source_is_a_file", "a source that is a file the folder holds",
               {HW: edited(HW, put(grounds=[{"role": "source", "ref": file_ref(b"the source\n")}]))}, files={"source.txt": b"the source\n"},
               withholds=["must_name_a_record", "file_not_held"])
    check_case("rests_on_a_comparison", "resting on a comparison", {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": {"record": FR}}]))})
    check_case("rests_on_a_link", "resting on a link", {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": {"record": SAME}}]))})
    check_case("rests_on_a_use", "resting on a use", {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": {"record": USE}}]))})
    check_case("measured_rests_on_a_lesson", "a measured conclusion that rests on a lesson",
               {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": {"record": LE}}]))})
    check_case("proof_rests_on_a_lesson", "a proof that rests on a lesson",
               {CO: edited(CO, put(kind="proof", strength="proved", grounds=[{"role": "rests_on", "ref": {"record": LE}}]))})
    check_case("wager_rests_on_a_lesson", "a wager that rests on a lesson",
               {ID: edited(ID, lambda r: r["grounds"].append({"role": "rests_on", "ref": {"record": LE}}))}, withholds=["lesson_is_not_evidence"])
    check_case("question_rests_on_a_lesson", "an open question that rests on a lesson",
               {GQ: edited(GQ, lambda r: r["grounds"].append({"role": "rests_on", "ref": {"record": LE}}))}, withholds=["lesson_is_not_evidence"])
    check_case("measured_rests_on_a_question", "a measured conclusion that rests on an open question",
               {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": {"record": GQ}}]))})
    check_case("measured_rests_on_a_wager", "a measured conclusion that rests on a wager",
               {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": {"record": ID}}]))})
    check_case("measured_rests_on_a_proof", "a measured conclusion that rests on a proof alone",
               {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": {"record": PF}}]))}, withholds=["rests_on_something_weaker"])
    check_case("proof_rests_on_a_choice", "a proof that rests on a choice, which has no strength",
               {CO: edited(CO, put(kind="proof", strength="proved", grounds=[{"role": "rests_on", "ref": {"record": DR}}, {"role": "proof", "ref": {"record": PF}}]))},
               withholds=["rests_on_something_weaker", "proved_without_proof"])
    check_case("proof_rests_on_a_question", "a proof that rests on an open question",
               {CO: edited(CO, put(kind="proof", strength="proved", grounds=[{"role": "rests_on", "ref": {"record": GQ}}, {"role": "proof", "ref": {"record": PF}}]))})
    check_case("question_rests_on_a_wager", "an open question that rests on a wager",
               {GQ: edited(GQ, lambda r: r["grounds"].append({"role": "rests_on", "ref": {"record": ID}}))}, withholds=["rests_on_something_weaker"])
    check_case("case_of_a_fact", "a case of something that is no lesson",
               {CA: edited(CA, lambda r: r.update(grounds=r["grounds"][:1] + [{"role": "case_of", "ref": {"record": HW}}]))})
    check_case("case_of_a_comparison", "a case of a comparison",
               {CA: edited(CA, lambda r: r.update(grounds=r["grounds"][:1] + [{"role": "case_of", "ref": {"record": FR}}]))})
    check_case("case_of_a_record_not_held", "a case of a record the folder does not hold",
               {CA: edited(CA, lambda r: r.update(grounds=r["grounds"][:1] + [{"role": "case_of", "ref": {"record": "not.here"}}]))},
               withholds=["case_of_names_no_lesson"])
    check_case("one_reader_holding_together", "one reader said to hold something together",
               {VE: edited(VE, lambda r: r["reads"][0].update(joint="held"))})
    check_case("two_readers_called_single", "two readers called single",
               {VE: edited(VE, lambda r: r["reads"][0].update(joint="single", readers=["the first reader", "the second reader"]))})
    check_case("two_readers_holding_together", "two readers said to hold something together",
               {VE: edited(VE, lambda r: r["reads"][0].update(joint="held", readers=["the first reader", "the second reader"]))},
               withholds=["joint_does_not_fit_readers"])
    check_case("second_read_does_not_fit", "two reads, the second with one reader said to hold something together",
               {VE: edited(VE, lambda r: r["reads"][1].update(joint="held"))})
    check_case("rests_on_itself", "a conclusion that rests on itself", {CO: edited(CO, put(grounds=[{"role": "rests_on", "ref": {"record": CO}}]))})
    check_case("rest_on_each_other", "two records that rest on each other",
               {CO: REC[CO], HW: edited(HW, lambda r: r["grounds"].append({"role": "rests_on", "ref": {"record": CO}}))})
    check_case("rests_on_a_ring_it_is_not_in", "a record that rests on two that rest on each other",
               {EW: REC[EW], CL: edited(CL, lambda r: r["grounds"].append({"role": "rests_on", "ref": {"record": HW}})),
                HW: edited(HW, lambda r: r["grounds"].append({"role": "rests_on", "ref": {"record": CL}}))}, withholds=["rests_on_itself"])

    # ---- 4.6, a comparison
    check_case("void_with_a_match", "a void run scored as a miss", {VO: edited(VO, put(match="missed"))})
    check_case("void_with_an_effect", "a void run with an effect", {VO: edited(VO, put(effect="none"))})
    check_case("scored_with_neither_match_nor_verdict", "a scored rule with neither a match nor the answer that came", {FR: edited(FR, cut("match"))})
    check_case("scored_with_verdict_and_reason", "a scored rule that favoured no answer, with the answer that came and why",
               {FR: edited(FR, both(cut("match"), put(verdict="BRANCH-B", why="the plan named three branches and favoured none")))},
               withholds=["match_does_not_fit_state"])
    check_case("scored_with_verdict_and_no_reason", "a scored rule with the answer that came and no reason",
               {FR: edited(FR, both(cut("match", "why"), put(verdict="BRANCH-B")))})
    check_case("scored_with_match_and_effect", "a scored rule with a match and an effect", {FR: edited(FR, put(effect="found"))},
               withholds=["match_does_not_fit_state"])
    check_case("gap_without_reason", "a void run with no reason", {VO: edited(VO, cut("why"))})
    check_case("not_run_without_reason", "a rule not run, with no reason", {VO: edited(VO, both(put(state="not_run"), cut("why")))})
    check_case("unfinished_with_reason", "an unfinished run with its reason", {VO: edited(VO, put(state="unfinished"))}, withholds=["gap_without_reason"])
    check_case("sealed_before_without_evidence", "sealed beforehand, with no evidence", {FR: edited(FR, cut("sealed_by"))})
    check_case("sealed_after_without_evidence", "sealed afterwards, with no evidence", {AM: edited(AM, cut("sealed_by"))})
    check_case("not_known_sealed_with_evidence", "not known when it was sealed, with evidence all the same", {VO: edited(VO, put(sealed_by=[PLACE]))},
               withholds=["sealed_without_evidence"])
    check_case("freeze_sealed_after", "a freeze given as the evidence for a rule sealed afterwards", {FZ: edited(FZ, put(sealed="after"))})
    check_case("freeze_not_known_sealed", "a freeze given for a rule sealed nobody knows when", {FZ: edited(FZ, put(sealed="unknown"))})
    check_case("runs_missing_without_reason", "three runs planned, one finished, no reason given",
               {FR: edited(FR, both(put(runs={"planned": 3, "finished": 1}), cut("why")))})
    check_case("runs_missing_with_reason", "three runs planned, one finished, and the reason", {FR: edited(FR, put(runs={"planned": 3, "finished": 1}))},
               withholds=["runs_missing_without_reason"])
    check_case("runs_all_finished", "three runs planned and finished, no reason given", {FR: edited(FR, both(put(runs={"planned": 3, "finished": 3}), cut("why")))},
               withholds=["runs_missing_without_reason"])
    check_case("runs_more_than_planned", "three runs planned, five finished, no reason given",
               {FR: edited(FR, both(put(runs={"planned": 3, "finished": 5}), cut("why")))}, withholds=["runs_missing_without_reason"])
    check_case("runs_nine_of_ten", "ten runs planned, nine finished, no reason given: 9 is less than 10, though it is written after it",
               {FR: edited(FR, both(put(runs={"planned": 10, "finished": 9}), cut("why")))}, covers=["4.2.5"])
    check_case("runs_past_any_machine_word", "runs counted in numbers of 21 digits, the second less than the first",
               {FR: edited(FR, both(put(runs={"planned": 3 * 10 ** 20, "finished": 2 * 10 ** 20}), cut("why")))}, covers=["4.2.5"])
    check_case("runs_past_any_machine_word_equal", "runs counted in numbers of 21 digits, the same",
               {FR: edited(FR, both(put(runs={"planned": 3 * 10 ** 20, "finished": 3 * 10 ** 20}), cut("why")))},
               covers=["4.2.5"], withholds=["runs_missing_without_reason"])
    check_case("runs_not_given", "a scored rule whose runs are not given, with no reason", {BAND: edited(BAND, cut("why"))},
               withholds=["runs_missing_without_reason", "scored_without_a_run"])
    check_case("scored_without_a_run", "a score with no run", {FR: edited(FR, put(runs={"planned": 1, "finished": 0}))})
    check_case("scored_with_minus_zero_runs", "a score whose finished runs are written -0",
               {FR: json.dumps(edited(FR, put(runs={"planned": 1, "finished": 7777}))).replace("7777", "-0")}, more=[AU], covers=["4.2.5"])
    check_case("void_without_a_run", "a void rule with no run", {VO: edited(VO, put(runs={"planned": 1, "finished": 0}))}, withholds=["scored_without_a_run"])
    check_case("void_with_runs_missing_and_no_reason", "a void rule with three runs planned, one finished and no reason: the gap is what is said",
               {VO: edited(VO, both(put(runs={"planned": 3, "finished": 1}), cut("why")))}, withholds=["runs_missing_without_reason"])
    twice = edited(FR, put(clause=REC[AM]["clause"], stake=REC[AM]["stake"]))
    check_case("scored_twice_under_one_rule", "two scores under one rule", {FR: twice}, more=[AM])
    turned = lambda x: {k: turned(v) for k, v in reversed(list(x.items()))} if isinstance(x, dict) else x
    check_case("scored_twice_members_in_another_order", "two scores under one rule, its members written in another order",
               {FR: edited(FR, put(clause=REC[AM]["clause"], stake=turned(REC[AM]["stake"]), statement=turned(REC[AM]["statement"])))}, more=[AM])
    odd = REC[AM]["clause"] + ' "quoted" back\\slash sl/ash \b\f\n\r\t \u00e9 \U0001F600'
    one = json.dumps(edited(FR, put(clause=odd, stake=REC[AM]["stake"])))        # every character past ASCII as an escape
    assert one.count("sl/ash") == 1 and one.count("back") == 1 and "\\ud83d\\ude00" in one and one.count("\\u00e9") == 1
    one = one.replace("sl/ash", "sl\\/ash").replace("back", "\\u0062ack").replace("\\u00e9", "\\u00E9")
    two = json.dumps(edited(AM, put(clause=odd)), ensure_ascii=False)             # the same clause, written as it is
    assert "\u00e9 \U0001F600" in two
    two = long_escapes(two)                                                       # but for its short escapes, each written with u and four digits
    assert not any(x in two for x in ('\\"', "\\\\", "\\b", "\\f", "\\n", "\\r", "\\t")) and "\\u0022" in two and "\\u005c" in two and "\\u0008" in two
    assert json.loads(one)["clause"] == json.loads(two)["clause"] == odd
    c = Case("scored_twice_one_clause_written_with_escapes",
             "two scores under one rule: one clause has every short escape, the other the same characters as they are or with u and four digits",
             covers=["4.2.6"])
    c.folder("ex", {FR: one, AM: two}, more=[AU]).run("check", "ex")
    check_case("same_clause_another_statement", "the same stake and clause, for another statement",
               {FR: edited(FR, put(clause=REC[AM]["clause"], stake=REC[AM]["stake"], statement={"record": HW}))}, more=[AM],
               withholds=["scored_twice_under_one_rule"])
    check_case("same_stake_another_clause", "the same stake, and another clause",
               {FR: edited(FR, put(clause=REC[AM]["clause"] + " And more.", stake=REC[AM]["stake"]))}, more=[AM], withholds=["scored_twice_under_one_rule"])
    assert REC[FR]["stake"] != REC[AM]["stake"] and REC[FR]["statement"] == REC[AM]["statement"]
    check_case("same_clause_another_stake", "the same statement and clause, under another stake",
               {FR: edited(FR, put(clause=REC[AM]["clause"]))}, more=[AM], withholds=["scored_twice_under_one_rule"])
    check_case("two_void_runs_under_one_rule", "two void runs under one rule: neither is scored, and both are counted",
               {VO: REC[VO], VO + "b": edited(VO, put(id=VO + "b"))})

    # ---- 4.6, a comparison or a use; a link; what a record waits on
    check_case("comparison_names_a_link", "a comparison whose statement is a link", {FR: edited(FR, put(statement={"record": SAME}))})
    check_case("use_names_a_comparison", "a use whose statement is a comparison", {USE: edited(USE, put(statement={"record": FR}))})
    check_case("use_names_a_file", "a use whose statement is a file", {USE: edited(USE, put(statement=file_ref(b"x")))}, files={"x.txt": b"x"})
    check_case("use_names_a_row", "a use whose statement is a signed row", {USE: edited(USE, put(statement=ROW))}, withholds=["must_name_a_statement"])
    check_case("use_names_a_record_not_held", "a use whose statement the folder does not hold", {USE: edited(USE, put(statement={"record": "not.here"}))},
               withholds=["must_name_a_statement"])
    check_case("use_with_a_method", "a use with a method", {USE: edited(USE, put(method={"record": HW}))}, withholds=["no_method_yet"])
    check_case("link_between_any_records", "a link from a comparison to a use", {SAME: edited(SAME, put(**{"from": {"record": FR}, "to": {"record": USE}}))})
    check_case("record_not_held", "a ground that names a record the folder does not hold",
               {CO: edited(CO, lambda r: r["grounds"][0].update(ref={"record": "not.here"}))})
    check_case("file_not_held", "a ground that names a file the folder does not hold",
               {CO: edited(CO, put(grounds=[{"role": "run", "ref": file_ref(b"hello")}]))})
    check_case("file_not_held_by_a_comparison", "a comparison sealed by a file the folder does not hold",
               {FR: edited(FR, put(sealed_by=[file_ref(b"hello")]))})
    check_case("file_held_under_any_name", "the file is in the folder, under a name of its own",
               {CO: edited(CO, put(grounds=[{"role": "run", "ref": file_ref(b"hello")}]))}, files={"data.bin": b"hello"}, withholds=["file_not_held"])
    check_case("file_held_in_a_folder_below", "the file is in a folder inside the folder",
               {CO: edited(CO, put(grounds=[{"role": "run", "ref": file_ref(b"hello")}]))}, files={"kept/deep/data": b"hello"}, withholds=["file_not_held"],
               covers=["4.4"])
    check_case("fails_and_waits", "a record that fails and also names a record not held: it fails",
               {CO: edited(CO, both(cut("wrong_if"), lambda r: r["grounds"][0].update(ref={"record": "not.here"})))}, withholds=["record_not_held"],
               covers=["4.7"])
    check_case("owed_without_its_link", "an owed test whose link says only that it is related",
               {OT: REC[OT], TL: edited(TL, put(relation="related"))})
    check_case("owed_with_another_records_link", "an owed test, and a tests link from another record", {OT: REC[OT]}, more=[HTP])
    check_case("owed_with_its_link", "an owed test and the link that says what it tests", {OT: REC[OT]}, more=[TL], withholds=["tests_link_not_held"])

    # ---- 4.4 and 4.7, a folder
    hw = (EX / (HW + ".json")).read_bytes()
    check_case("id_used_twice", "one id in two files", {HW: REC[HW]}, files={"z.json": hw}, covers=["4.4"])
    c = Case("order_is_by_each_name", "one id in two files: a/b.json is read before a-b.json", covers=["4.4"])
    c.put("ex/a/b.json", hw).put("ex/a-b.json", hw).run("check", "ex")
    c = Case("which_names_are_records", "seven files that cannot be read: three have a record's name", covers=["4.4"])
    for name in ("..json", ".hidden.json", ".json", "a.JSON", "a.json.", "b.json", "c.jsonl"):
        c.put("ex/" + name, "{")
    c.run("check", "ex")
    c = Case("a_link_to_a_file_is_read", "a link to a record file", covers=["4.4"])
    c.copy(HW, "kept/%s.json" % HW).mkdir("ex").link("ex/linked.json", "../kept/%s.json" % HW).run("check", "ex")
    c = Case("a_link_to_a_folder_is_not_entered", "a link to a folder of records", covers=["4.4"])
    c.copy(HW, "kept/%s.json" % HW).mkdir("ex").link("ex/linked", "../kept").run("check", "ex")
    c = Case("a_link_to_nothing_is_passed_over", "a link to nothing, beside a record", covers=["4.4"])
    c.copy(HW, "ex/%s.json" % HW).link("ex/gone.json", "nowhere.json").run("check", "ex")
    Case("folder_not_there", "a folder that is not there", covers=["4.4", "4.10"]).run("check", "nowhere")
    Case("folder_is_a_file", "a file given as the folder", covers=["4.4"]).copy(HW, "ex/%s.json" % HW).run("check", "ex/%s.json" % HW)
    Case("folder_is_empty", "a folder with nothing in it", covers=["4.4"]).mkdir("ex").run("check", "ex")
    c = Case("paths_as_written", "a file that cannot be read, in a folder named in seven ways", covers=["4.4"])
    c.put("ex/z.json", "{")
    for given in ("ex", "ex/", "./ex//", "ex/../ex", HERE + "/ex", "/" + HERE + "/ex", "//" + HERE + "/ex"):
        c.run("check", given)
    c = Case("folder_is_where_the_program_runs", "the folder the program runs in, named as a dot and as nothing", covers=["4.4"])
    c.put("z.json", "{").run("check", ".").run("check", "")
    c = Case("id_that_is_a_bad_files_path", "a record whose id is the same text as the path of a file that cannot be read", covers=["4.7"])
    c.put("x.json", "{").put("record.json", edited(HW, put(id="x.json"))).run("check", ".")
    c = Case("held_in_another_folder", "a record that rests on one another folder holds", covers=["4.10"])
    c.copy(EW, "a/%s.json" % EW).copy(CL, "b/%s.json" % CL)
    c.run("check", "a").run("check", "a", "--also", "b").run("check", "b", "--also", "a").run("check", "a", "--also", "nowhere")
    c.run("check", "a", "--also", usage=True)
    weak = edited(CL, lambda r: r.update(kind="question", strength="open"))
    c = Case("weaker_in_another_folder", "a record that rests on one another folder holds as an open question")
    c.copy(EW, "a/%s.json" % EW).put("b/%s.json" % CL, weak).run("check", "a", "--also", "b")
    c = Case("later_also_folder_wins", "two other folders hold the same id: the one named later is read")
    c.copy(EW, "a/%s.json" % EW).copy(CL, "b1/%s.json" % CL).put("b2/%s.json" % CL, weak)
    c.run("check", "a", "--also", "b1", "b2").run("check", "a", "--also", "b2", "b1")
    c = Case("own_record_wins", "the folder and another both hold an id: the folder's own is read")
    c.copy(EW, "a/%s.json" % EW).copy(CL, "a/%s.json" % CL).put("b/%s.json" % CL, weak).run("check", "a", "--also", "b")
    c = Case("also_bad_files_get_no_answer", "a file that cannot be read, in the other folder")
    c.copy(EW, "a/%s.json" % EW).copy(CL, "b/%s.json" % CL).put("b/z.json", "{").run("check", "a", "--also", "b")
    c = Case("file_held_in_another_folder", "the file a record names is in the other folder", withholds=[("file_not_held", CO)])
    c.folder("a", {CO: edited(CO, put(grounds=[{"role": "run", "ref": file_ref(b"hello")}]))}).put("b/data.bin", b"hello")
    c.run("check", "a", "--also", "b")
    c = Case("tests_link_in_another_folder", "the link that says what an owed test tests is in the other folder", withholds=[("tests_link_not_held", OT)])
    c.folder("a", {OT: REC[OT]}).copy(TL, "b/%s.json" % TL).run("check", "a", "--also", "b")
    c = Case("scored_twice_across_folders", "the other score under the same rule is in the other folder")
    c.folder("a", {FR: twice}).copy(AM, "b/%s.json" % AM).run("check", "a", "--also", "b")
    c = Case("same_id_in_both_folders_is_one", "the same comparison in both folders is one comparison", withholds=[("scored_twice_under_one_rule", FR)])
    c.folder("a", {FR: REC[FR]}).copy(FR, "b/%s.json" % FR).run("check", "a", "--also", "b")

    # ---- 4.2, reading a file
    vo = (EX / (VO + ".json")).read_bytes()
    assert vo.count(b'"finished": 1') == 1 and vo.count(b'"planned": 1') == 1 and vo.count(b'"why": "') == 1

    def read_case(name, about, data, part, **run):
        c = Case(name, about, covers=[part])
        c.copy(GQ, "ex/%s.json" % GQ).put("ex/%s.json" % VO, data)
        return c.run("check", "ex", **run)

    finished = lambda t: vo.replace(b'"finished": 1', b'"finished": ' + t)
    why = lambda t: vo.replace(b'"why": "', b'"why": "' + t)
    read_case("not_utf8", "a byte that is no UTF-8", why(b"\xff"), "4.2.1")
    read_case("byte_order_mark", "a byte-order mark before the record", b"\xef\xbb\xbf" + vo, "4.2.1")
    read_case("utf_16", "the record in UTF-16", vo.decode().encode("utf-16"), "4.2.1")
    read_case("white_space_around", "spaces, tabs, line feeds and carriage returns before and after", b" \t\r\n" + vo + b"\r\n\t ", "4.2.2")
    read_case("form_feed_before", "a form feed before the record", b"\x0c" + vo, "4.2.2")
    read_case("more_after_the_value", "a second value after the record", vo + b"{}", "4.2.2")
    read_case("empty_file", "a file of no bytes", b"", "4.2.2")
    read_case("only_white_space", "a file of white space", b" \n", "4.2.2")
    read_case("a_list_at_the_top", "a list where a record is asked", b"[]", "4.2.2")
    read_case("null_at_the_top", "null where a record is asked", b"null", "4.2.2")
    for word in ("NaN", "Infinity", "-Infinity"):
        read_case("%s_where_an_integer_is_asked" % word.lower().replace("-", "minus_"), "%s where an integer is asked" % word, finished(word.encode()), "4.2.2")
    read_case("minus_nan", "-NaN, which is no word", finished(b"-NaN"), "4.2.2")
    read_case("word_cut_short", "tru, which is no word", finished(b"tru"), "4.2.2")
    read_case("comma_after_the_last_member", "a comma after the last member", vo.rstrip().rstrip(b"}") + b",}", "4.2.2")
    read_case("a_name_twice", "a name used twice in the record", why(b"").replace(b'"why": "', b'"why": "x", "why": "'), "4.2.3")
    read_case("a_name_twice_below", "a name used twice in an object inside the record", vo.replace(b'"finished": 1', b'"finished": 1, "finished": 1'), "4.2.3")
    read_case("a_name_twice_by_escape", "one name written twice, once with an escape", why(b"").replace(b'"why": "', b'"wh\\u0079": "x", "why": "'), "4.2.3")
    for name, byte in (("u0001", b"\x01"), ("tab", b"\t"), ("line_feed", b"\n"), ("u001f", b"\x1f")):
        read_case("raw_%s_in_a_string" % name, "the character %s inside a string, not escaped" % name.replace("_", " "), why(byte), "4.2.4")
    read_case("raw_delete_in_a_string", "the character U+007F inside a string, not escaped", why(b"\x7f"), "4.2.4")
    read_case("long_characters_in_a_string", "characters of two, three and four bytes inside a string", why("é€😀 ".encode()), "4.2.4")
    for name, text in (("a_fraction", b"1.0"), ("an_exponent", b"1e0"), ("a_signed_exponent", b"1E+0")):
        read_case("%s_where_an_integer_is_asked" % name, "%s where an integer is asked" % text.decode(), finished(text), "4.2.5")
    for name, text in (("leading_zero", b"01"), ("dot_without_digits", b"1."), ("exponent_without_digits", b"1e"), ("plus_sign", b"+1"), ("minus_alone", b"-")):
        read_case("number_%s" % name, "%s where a number is asked" % text.decode(), finished(text), "4.2.5")
    read_case("minus_zero", "-0 for the finished runs of a void rule", finished(b"-0"), "4.2.5")
    big = lambda n: vo.replace(b'"planned": 1', b'"planned": ' + b"1" * n)
    read_case("integer_of_4300_digits", "an integer of 4,300 digits", big(4300), "4.2.5")
    read_case("integer_of_4301_digits", "an integer of 4,301 digits", big(4301), "4.2.5")
    read_case("negative_integer_of_4300_digits", "a negative integer of 4,300 digits", finished(b"-" + b"1" * 4300), "4.2.5")
    read_case("negative_integer_of_4301_digits", "a negative integer of 4,301 digits", finished(b"-" + b"1" * 4301), "4.2.5")
    read_case("fraction_of_4301_digits", "a number of 4,301 digits and a fraction", finished(b"1" * 4301 + b".5"), "4.2.5")
    read_case("escapes", "every escape the format has, inside a string", why(b'\\"\\\\\\/\\b\\f\\n\\r\\t\\u0041\\u00e9 '), "4.2.6")
    read_case("surrogate_pair", "two escapes that form one character", why(b"\\ud83d\\ude00 "), "4.2.6")
    read_case("surrogate_pair_in_capitals", "two escapes that form one character, written in capitals", why(b"\\uD83D\\uDE00 "), "4.2.6")
    read_case("escape_not_in_the_format", "an escape the format does not have", why(b"\\x41 "), "4.2.6")
    read_case("escape_cut_short", "an escape of two hex digits", why(b"\\u12"), "4.2.6")
    half = "choice 6: half of a surrogate pair. The reference reads it. The program calls the file unreadable"
    read_case("half_a_pair", "the first half of a pair, alone", why(b"\\ud83d "), "4.2.6", differs=half, stand_in=("ex/%s.json" % VO, "{"))
    read_case("second_half_alone", "the second half of a pair, alone", why(b"\\ude00 "), "4.2.6", differs=half, stand_in=("ex/%s.json" % VO, "{"))
    read_case("half_a_pair_then_a_letter", "the first half of a pair, then the escape of a letter", why(b"\\ud83d\\u0041 "), "4.2.6",
              differs=half, stand_in=("ex/%s.json" % VO, "{"))
    nest = lambda n: vo.replace(b'"finished": 1', b'"finished": ' + b"[" * n + b"]" * n)
    read_case("open_512", "512 lists and objects open at once", nest(510), "4.2.7")
    read_case("open_513", "513 lists and objects open at once", nest(511), "4.2.7", stand_in=("ex/%s.json" % VO, "{"),
              differs="choice 6: more than 512 lists and objects open. The reference reads the file and finds it ill-shaped. The program calls it unreadable")
    read_case("many_opened_few_at_once", "2,400 lists and objects, empty and not, one after another: never more than four are open at once",
              vo.replace(b'"finished": 1', b'"finished": [' + b",".join([b"[]", b"{}", b"[0]", b'{"a":0}'] * 600) + b"]"), "4.2.7")

    # ---- 4.3, whether a value fits
    check_case("id_with_a_capital", "an id with a capital letter", {VO: edited(VO, put(id="Ontology.t5"))}, covers=["4.3.1"])
    check_case("reference_with_a_capital", "a reference to an id with a capital letter", {VO: edited(VO, put(statement={"record": "Ontology"}))}, covers=["4.3.1"])
    check_case("text_that_is_a_number", "a number where text is asked", {VO: edited(VO, put(clause=5))}, covers=["4.3.2"])
    check_case("object_that_is_a_list", "a list where an object is asked", {HW: edited(HW, put(about=[]))}, covers=["4.3.2"])
    check_case("list_that_is_an_object", "an object where a list is asked", {HW: edited(HW, put(grounds={}))}, covers=["4.3.2"])
    check_case("integer_that_is_text", "text where an integer is asked", {FR: edited(FR, put(runs={"planned": 1, "finished": "1"}))}, covers=["4.3.2"])
    check_case("integer_that_is_true", "true where an integer is asked", {FR: edited(FR, put(runs={"planned": 1, "finished": True}))}, covers=["4.3.2"])
    check_case("another_spec", "a record of another format", {VO: edited(VO, put(spec="ciris/study/1"))}, covers=["4.3.3"])
    check_case("another_type", "a record of a type the format does not have", {VO: edited(VO, put(type="note"))}, covers=["4.3.3"])
    check_case("state_outside_its_words", "a state the format does not have", {VO: edited(VO, put(state="done"))}, covers=["4.3.3"])
    check_case("state_that_is_a_list", "a list where one of four words is asked", {VO: edited(VO, put(state=["void"]))}, covers=["4.3.3"])
    check_case("spec_that_is_a_number", "a number where the format's name is asked", {VO: edited(VO, put(spec=5))}, covers=["4.3.3"])
    check_case("state_that_starts_a_word", "a state that is the start of one of the four words", {VO: edited(VO, put(state="voi"))}, covers=["4.3.3"])
    check_case("state_that_is_empty", "a state that is the empty text", {VO: edited(VO, put(state=""))}, covers=["4.3.3"])
    check_case("stake_that_fits_neither", "a stake that is neither a reference nor missing", {VO: edited(VO, put(stake={}))}, covers=["4.3.4"])
    check_case("runs_with_one_number", "runs with the planned number alone", {VO: edited(VO, put(runs={"planned": 1}))}, covers=["4.3.4", "4.3.5"])
    check_case("reference_of_two_kinds", "a reference that names a record and a signed row", {VO: edited(VO, put(statement={"record": GQ, **ROW}))},
               covers=["4.3.4", "4.3.5"])
    check_case("member_missing", "a statement that does not say when it holds", {HW: edited(HW, cut("when"))}, covers=["4.3.5"])
    check_case("member_not_in_the_format", "a record that states its own standing", {HW: edited(HW, put(withdrawn=True))}, covers=["4.3.5"])
    check_case("member_below_not_in_the_format", "a member the format does not have, inside a member",
               {HW: edited(HW, lambda r: r["about"].update(more="x"))}, covers=["4.3.5"])
    check_case("member_below_missing", "a member left out, inside a member", {HW: edited(HW, lambda r: r["about"].pop("name"))}, covers=["4.3.5"])
    check_case("no_grounds", "a statement with no grounds", {HW: edited(HW, put(grounds=[]))}, covers=["4.3.6"])
    check_case("group_named_twice", "an owed test in one group, named twice", {OT: edited(OT, lambda r: r["owed"].update(group=["math", "math"]))},
               more=[TL], covers=["4.3.6"])
    check_case("group_named_twice_apart", "an owed test in two groups, the first named again after the second",
               {OT: edited(OT, lambda r: r["owed"].update(group=["math", "computation", "math"]))}, more=[TL], covers=["4.3.6"])
    check_case("group_outside_its_words", "an owed test in a group the format does not have",
               {OT: edited(OT, lambda r: r["owed"].update(group=["physics"]))}, more=[TL], covers=["4.3.6"])
    check_case("second_group_outside_its_words", "an owed test in two groups, the second one the format does not have",
               {OT: edited(OT, lambda r: r["owed"].update(group=["math", "physics"]))}, more=[TL], covers=["4.3.6"])
    check_case("in_no_group", "an owed test in no group", {OT: edited(OT, lambda r: r["owed"].update(group=[]))}, more=[TL], covers=["4.3.6"])
    check_case("in_two_groups", "an owed test in two groups", {OT: edited(OT, lambda r: r["owed"].update(group=["math", "measurement"]))},
               more=[TL], covers=["4.3.6"])
    check_case("reader_named_twice", "a read with one reader, named twice",
               {VE: edited(VE, lambda r: r["reads"][0].update(joint="held", readers=["the first reader", "the first reader"]))}, covers=["4.3.6"])
    check_case("ground_that_is_text", "text where a ground is asked", {HW: edited(HW, put(grounds=["a source"]))}, covers=["4.3.6"])
    check_case("empty_reason", "an empty reason", {FR: edited(FR, put(why=""))}, covers=["4.3.7"])
    check_case("reason_of_one_long_character", "a reason of one character of two bytes", {FR: edited(FR, put(why="é"))}, covers=["4.3.7"])
    c = Case("id_of_128_characters", "an id of 128 characters", covers=["4.3.7"])
    c.copy(GQ, "ex/%s.json" % GQ).put("ex/long.json", edited(VO, put(id="a" * 128))).run("check", "ex")
    c = Case("id_of_129_characters", "an id of 129 characters", covers=["4.3.7"])
    c.copy(GQ, "ex/%s.json" % GQ).put("ex/long.json", edited(VO, put(id="a" * 129))).run("check", "ex")
    check_case("id_ends_in_a_line_feed", "an id that ends in a line feed", {VO: edited(VO, put(id=VO + "\n"))}, covers=["4.3.7"])
    check_case("id_with_a_line_feed_inside", "an id with a line feed inside it", {VO: edited(VO, put(id="ontology\n.t5"))}, covers=["4.3.7"])
    for name, chance in (("zero", "0"), ("zero_point_zero", "0.0"), ("one", "1"), ("a_half", "0.50"), ("one_point_zero", "1.0"), ("no_leading_zero", ".5")):
        check_case("chance_of_%s" % name, "a chance written %s" % chance, {FR: edited(FR, put(chance=chance))}, covers=["4.3.7"])
    check_case("commit_of_39_characters", "a place whose commit has 39 characters",
               {HW: edited(HW, lambda r: r["grounds"][0]["ref"]["place"].update(commit="0" * 39))}, covers=["4.3.7"])
    check_case("commit_in_capitals", "a place whose commit is written in capitals",
               {HW: edited(HW, lambda r: r["grounds"][0]["ref"]["place"].update(commit="A" * 40))}, covers=["4.3.7"])
    check_case("found_in_month_13", "found in a thirteenth month", {HW: edited(HW, put(found="2026-13-01"))}, covers=["4.3.7"])
    check_case("found_with_a_time", "found on a day, with the time", {HW: edited(HW, put(found="2026-12-01T10:00:00+01:00"))}, covers=["4.3.7"])
    check_case("planned_zero", "no run planned", {VO: edited(VO, put(runs={"planned": 0, "finished": 0}))}, covers=["4.3.8"])
    check_case("finished_below_zero", "fewer than no runs finished", {VO: edited(VO, put(runs={"planned": 1, "finished": -1}))}, covers=["4.3.8"])

    # ---- 4.8, a store
    c = Case("store_of_the_examples", "the 28 examples added to a new store, checked, and their rows made again",
             covers=["adding", "rows.1", "rows.3", "rows.4", "rows.5", "rows.6", "4.10"])
    for i in sorted(REC):
        c.copy(i, "ex/%s.json" % i)
    c.run("store", "add", "s", "ex").run("store", "check", "s").run("store", "rows", "s").run("store", "rows", "s", "--to", "made/here")
    c.run("store", "add", "s", "ex")
    c.put("s/records/%s.json" % PF, (EX / (PF + ".json")).read_bytes() + b"\n").run("store", "check", "s")
    c.remove("s/records/%s.json" % PF).run("store", "check", "s")

    c = Case("store_failing_record", "a record that fails gets a row that says so", covers=["rows.5"])
    c.folder("ex", {CO: edited(CO, cut("wrong_if"))}).run("store", "add", "s", "ex")

    c = Case("store_file_listed", "a record whose file nobody lists waits, gets its row once the file is listed, and a changed file is noticed",
             covers=["rows.2", "rows.5", "checking.4"])
    one = edited(HW, put(grounds=[{"role": "source", "ref": file_ref(b"hello")}]))
    c.put("new/a.json", one).run("store", "add", "s", "new")
    c.put("s/a.txt", b"hello").put("s/files.jsonl", json.dumps({"digest": "sha-256:" + sha(b"hello"), "path": "a.txt"}) + "\n").run("store", "rows", "s")
    c.put("s/a.txt", b"hullo").run("store", "check", "s")
    c.remove("s/a.txt").run("store", "check", "s")

    c = Case("store_two_files_one_listed", "a record that names two files, one of them listed: it waits", covers=["rows.2"])
    two = edited(HW, put(grounds=[{"role": "source", "ref": file_ref(b"hello")}, {"role": "run", "ref": file_ref(b"world")}]))
    c.put("new/a.json", two).put("s/files.jsonl", json.dumps({"digest": "sha-256:" + sha(b"hello")}) + "\n").run("store", "add", "s", "new")
    c.put("s/files.jsonl", json.dumps({"digest": "sha-256:" + sha(b"world")}) + "\n\n" + json.dumps({"digest": "sha-256:" + sha(b"hello")}) + "\r\n")
    c.run("store", "rows", "s")

    c = Case("store_file_named_twice", "a record that names one file twice, and another once: each is in its row once, in the order written",
             covers=["rows.5", "4.5"])
    again = edited(HW, put(grounds=[{"role": "source", "ref": file_ref(b"world")}, {"role": "run", "ref": file_ref(b"hello")},
                                    {"role": "control", "ref": {**file_ref(b"world"), "at": "line 2"}}]))
    c.put("new/a.json", again).put("s/files.jsonl", "".join(json.dumps({"digest": "sha-256:" + sha(x)}) + "\n" for x in (b"hello", b"world")))
    c.run("store", "add", "s", "new")

    c = Case("store_files_entry_replaced", "two lines of files.jsonl with one digest: the later one's path is read, and the entry is counted once",
             covers=["checking.4"])
    c.put("new/a.json", one).put("s/right.txt", b"hello").put("s/wrong.txt", b"hullo")
    c.put("s/files.jsonl", "".join(json.dumps({"digest": "sha-256:" + sha(b"hello"), "path": p}) + "\n" for p in ("wrong.txt", "right.txt")))
    c.run("store", "add", "s", "new")
    c.put("s/files.jsonl", "".join(json.dumps({"digest": "sha-256:" + sha(b"hello"), "path": p}) + "\n" for p in ("right.txt", "wrong.txt")))
    c.run("store", "check", "s")
    c.put("s/files.jsonl", json.dumps({"digest": "sha-256:" + sha(b"hello"), "path": HERE + "/s/right.txt"}) + "\n", here=True).run("store", "check", "s")
    c.put("s/files.jsonl", json.dumps({"digest": "sha-256:" + sha(b"hello"), "path": ""}) + "\n").run("store", "check", "s")

    c = Case("store_files_entry_replaced_keeps_its_place", "three lines of files.jsonl, the third with the first one's digest: the entry keeps the first place",
             covers=["checking.4"])
    c.put("s/files.jsonl", "".join(json.dumps({"digest": "sha-256:" + sha(x), "path": path}) + "\n"
                                   for x, path in ((b"hello", "one.txt"), (b"world", "two.txt"), (b"hello", "three.txt"))))
    c.run("store", "check", "s")

    c = Case("store_stands_on_another", "a store whose record rests on one held in another store", covers=["rows.1", "rows.4", "rows.6", "checking.1"])
    c.copy(CL, "old/%s.json" % CL).copy(EW, "new/%s.json" % EW)
    c.run("store", "add", "b", "old").run("store", "add", "a", "new")
    c.put("a/also.json", json.dumps(["../b"])).run("store", "rows", "a").run("store", "check", "a")
    c.put("b/rows.jsonl", "").run("store", "rows", "a")
    c.put("a/also.json", json.dumps(["../gone", "../b"])).run("store", "check", "a")
    c.put("a/also.json", json.dumps([HERE + "/b"]), here=True).run("store", "rows", "b").run("store", "rows", "a")
    c.put("a/also.json", json.dumps([HERE + "/gone"]), here=True).run("store", "check", "a")

    c = Case("store_waiting_record_cites_one_with_a_row_elsewhere",
             "a record that waits and cites one with a row in a store it stands on: its waiting line does not name that one", covers=["rows.6"])
    c.copy(CL, "old/%s.json" % CL).put("new/%s.json" % EW, edited(EW, lambda r: r["grounds"].append({"role": "mentions", "ref": ROW})))
    c.run("store", "add", "b", "old").put("a/also.json", json.dumps(["../b"])).run("store", "add", "a", "new")

    c = Case("store_stands_on_two_that_hold_one_id", "a store that stands on two stores holding one id: the one named later is read", covers=["rows.1"])
    c.copy(CL, "old1/%s.json" % CL).put("old2/%s.json" % CL, weak).copy(EW, "new/%s.json" % EW)
    c.run("store", "add", "b1", "old1").run("store", "add", "b2", "old2").run("store", "add", "a", "new")
    c.put("a/also.json", json.dumps(["../b1", "../b2"])).run("store", "rows", "a")
    c.put("a/also.json", json.dumps(["../b2", "../b1"])).run("store", "rows", "a")

    c = Case("store_record_names_a_record_file_as_a_file", "a record that names, as a file, the bytes of another record the store holds",
             covers=["rows.1", "checking.2"])
    z = json.dumps(edited(HW, put(id="z"))).encode()
    c.put("new/z.json", z).put("new/a.json", edited(HW, put(id="a", grounds=[{"role": "source", "ref": file_ref(z)}])))
    c.run("store", "add", "s", "new")

    c = Case("store_file_listed_elsewhere", "the file a record names is listed by the store it stands on", covers=["rows.2", "checking.2"])
    c.put("new/a.json", one).mkdir("b").put("b/files.jsonl", json.dumps({"digest": "sha-256:" + sha(b"hello")}) + "\n")
    c.put("a/also.json", json.dumps(["../b"])).run("store", "add", "a", "new").run("store", "check", "a")
    c.put("b/files.jsonl", "").run("store", "check", "a")

    c = Case("store_rows_in_rounds", "a chain of three records: each row comes after the row it cites, whatever the order of the ids",
             covers=["rows.3", "rows.4"])
    c.put("new/z.json", edited(HW, put(id="z")))
    c.put("new/m.json", edited(EW, lambda r: (r.update(id="m"), r["grounds"][1].update(ref={"record": "z"}))))
    c.put("new/a.json", edited(EW, lambda r: (r.update(id="a"), r["grounds"][1].update(ref={"record": "m"}))))
    c.put("new/b.json", edited(EW, lambda r: (r.update(id="b"), r["grounds"][1].update(ref={"record": "z"}), r["grounds"].append({"role": "rests_on", "ref": {"record": "a"}}))))
    c.run("store", "add", "s", "new")

    c = Case("store_waiting_on_a_waiting_record", "a record that holds and cites one that waits: it waits, and says which", covers=["rows.6"])
    c.put("new/w.json", edited(HW, put(id="w", grounds=[{"role": "source", "ref": file_ref(b"nowhere")}])))
    c.put("new/z.json", edited(HW, put(id="z")))
    c.put("new/a.json", edited(EW, lambda r: (r.update(id="a"), r["grounds"][1].update(ref={"record": "w"}), r["grounds"].append({"role": "rests_on", "ref": {"record": "z"}}))))
    c.run("store", "add", "s", "new")

    c = Case("store_rows_in_the_order_of_ids", "two records that cite nothing: their rows are in the order of their ids, which is not that of their file names",
             covers=["rows.4"])
    c.put("new/a.json", edited(HW, put(id="a"))).put("new/a.b.json", edited(HW, put(id="a.b"))).run("store", "add", "s", "new")

    c = Case("store_failing_record_that_cites_a_waiting_one", "a record that fails and cites one that waits: it waits, with what it fails", covers=["rows.6"])
    c.put("new/w.json", edited(HW, put(id="w", grounds=[{"role": "source", "ref": file_ref(b"nowhere")}])))
    c.put("new/f.json", edited(CO, lambda r: (r.update(id="f", grounds=[{"role": "rests_on", "ref": {"record": "w"}}]), r.pop("wrong_if"))))
    c.run("store", "add", "s", "new")

    c = Case("store_checking_rows", "rows that were changed by hand: each thing wrong is said, in order", covers=["checking.2", "checking.3"])
    c.put("new/a.json", edited(HW, put(id="a"))).put("new/a.b.json", edited(EW, lambda r: (r.update(id="a.b"), r["grounds"][1].update(ref={"record": "a"}))))
    c.put("new/c.json", edited(HW, put(id="c", grounds=[{"role": "source", "ref": file_ref(b"hello")}])))
    c.put("s/files.jsonl", json.dumps({"digest": "sha-256:" + sha(b"hello")}) + "\n").run("store", "add", "s", "new")
    c.put("s/rows.jsonl", "").put("s/waiting.jsonl", "").run("store", "check", "s")
    c.put("s/waiting.jsonl", json.dumps({"record": "a", "why": ["record_not_held", "file_not_held"], "cites": []}) + "\n").run("store", "check", "s")
    c.put("s/files.jsonl", "").run("store", "rows", "s").run("store", "check", "s")
    c.put("s/files.jsonl", json.dumps({"digest": "sha-256:" + sha(b"hello")}) + "\n").run("store", "rows", "s")

    c = Case("store_rows_out_of_order", "a row above the row it cites", covers=["checking.2"])
    c.put("new/a.json", edited(HW, put(id="a"))).put("new/b.json", edited(EW, lambda r: (r.update(id="b"), r["grounds"][1].update(ref={"record": "a"}))))
    c.run("store", "add", "s", "new")
    row = lambda i, cites, d: json.dumps({"spec": "ciris/study-store/0", "payload": {"type": "scores", "dimension": "study:statement:v1", "spec": "ciris/study/0",
                                         "record": i, "score": 10 ** 6, "evidence_refs": d}, "cites": cites, "needs": []}) + "\n"
    c.put("s/rows.jsonl", row("b", ["a"], ["sha-256:" + "0" * 64, "sha-256:" + "1" * 64]) + row("a", [], ["sha-256:" + "2" * 64]) + row("gone", ["a", "nowhere"], ["sha-256:" + "3" * 64]))
    c.run("store", "check", "s")

    Case("store_not_there", "a store that is not there", covers=["refusal.not_a_store", "4.10"]) \
        .run("store", "check", "nowhere").run("store", "rows", "nowhere", refusal="not_a_store: nowhere")
    Case("store_not_there_named_in_parts", "a store that is not there, its path written with a dot and two slashes", covers=["refusal.not_a_store"]) \
        .run("store", "rows", "./no//where/", refusal="not_a_store: no/where")
    Case("store_is_a_file", "a file given as the store", covers=["refusal.not_a_store"]).put("s", "not a store") \
        .run("store", "check", "s").run("store", "rows", "s", refusal="not_a_store: s")
    Case("store_folder_empty", "a store that is an empty folder", covers=["rows.4", "4.10"]).mkdir("s").run("store", "check", "s").run("store", "rows", "s")
    Case("store_made_by_adding_nothing", "adding nothing makes the store", covers=["adding"]).run("store", "add", "s").run("store", "add", "t", "nowhere")
    c = Case("store_add_reads_only_json_names", "a folder given to add: only the names that end in .json are read, in the order of their names", covers=["adding"])
    c.put("new/b.json", edited(HW, put(id="b"))).put("new/A.json", edited(HW, put(id="a"))).put("new/notes.txt", "not a record").put("new/c.JSON", "{")
    c.put("new/below/d.json", edited(HW, put(id="d"))).run("store", "add", "s", "new")
    c = Case("store_add_the_same_again", "a record added twice, in two folders of one call, and then again", covers=["adding"])
    c.put("one/a.json", edited(HW, put(id="a"))).put("two/other_name.json", edited(HW, put(id="a")))
    c.run("store", "add", "s", "one", "two").run("store", "add", "s", "two")

    changed = edited(HW, lambda r: r.update(says=r["says"] + " And more."))
    c = Case("store_add_refuses_another_record_of_the_id", "a record of an id the store holds, saying something else", covers=["refusal.already_here"])
    c.copy(HW, "ex/%s.json" % HW).run("store", "add", "s", "ex").put("new/x.json", changed)
    c.run("store", "add", "s", "new", refusal="%s is already here and says something else: take the old one back first" % HW)
    c = Case("store_add_refuses_two_records_of_one_id", "two records of one id in one call, saying different things", covers=["refusal.already_here"])
    c.copy(HW, "one/%s.json" % HW).put("two/x.json", changed)
    c.run("store", "add", "s", "one", "two", refusal="%s is already here and says something else: take the old one back first" % HW)
    swapped = edited(HW, lambda r: r.update(says=r["says"][:-1] + ("x" if r["says"][-1] != "x" else "y")))
    assert len(json.dumps(swapped)) == len(json.dumps(REC[HW])) and swapped != REC[HW]
    c = Case("store_add_refuses_another_record_of_the_same_length", "a record of an id the store holds, as long as the one held and with one character changed",
             covers=["refusal.already_here"])
    c.put("one/x.json", REC[HW]).put("two/x.json", swapped).run("store", "add", "s", "one")
    c.run("store", "add", "s", "two", refusal="%s is already here and says something else: take the old one back first" % HW)
    c = Case("store_add_refuses_an_id_that_points_outside", "a record whose id points outside the folder", covers=["refusal.no_proper_id"])
    c.put("new/x.json", edited(HW, put(id="../../out"))).run("store", "add", "s", "new", refusal="x.json has no proper id")
    c = Case("store_add_refuses_a_list", "a file that holds a list", covers=["refusal.no_proper_id"])
    c.put("new/x.json", "[]").run("store", "add", "s", "new", refusal="x.json has no proper id")
    c = Case("store_add_refuses_a_record_with_no_id", "a record with no id", covers=["refusal.no_proper_id"])
    c.put("new/x.json", edited(HW, cut("id"))).run("store", "add", "s", "new", refusal="x.json has no proper id")
    c = Case("store_add_refuses_what_does_not_fit", "a record that does not fit the format", covers=["refusal.does_not_fit"])
    c.put("new/x.json", edited(HW, cut("when"))).run("store", "add", "s", "new", refusal="does_not_fit: x.json")
    c = Case("store_add_refuses_a_byte_order_mark", "a record with a byte-order mark before it", covers=["refusal.unreadable"])
    c.put("new/x.json", b"\xef\xbb\xbf" + hw).run("store", "add", "s", "new", refusal="unreadable: x.json")
    c = Case("store_add_refuses_a_folder_named_like_a_record", "a folder whose name ends in .json", covers=["refusal.unreadable"])
    c.mkdir("new/x.json").run("store", "add", "s", "new", refusal="unreadable: x.json")
    c = Case("store_add_refuses_before_it_writes", "two records given, the second unreadable: neither is written", covers=["refusal.unreadable", "adding"])
    c.put("new/a.json", edited(HW, put(id="a"))).put("new/b.json", "{").run("store", "add", "s", "new", refusal="unreadable: b.json")
    c = Case("store_rows_refuses_a_record_it_cannot_read", "a store that holds a record file that cannot be read", covers=["refusal.unreadable"])
    c.put("s/records/a.json", "{").run("store", "rows", "s", refusal="unreadable: records/a.json")
    c = Case("store_rows_refuses_a_record_that_does_not_fit", "a store that holds a record that does not fit the format", covers=["refusal.does_not_fit"])
    c.put("s/records/%s.json" % HW, edited(HW, cut("when"))).run("store", "rows", "s", refusal="does_not_fit: records/%s.json" % HW)
    c = Case("store_rows_refuses_a_record_under_another_name", "a store that holds a record under another id's name", covers=["refusal.not_a_record_file"])
    c.put("s/records/another.json", edited(HW, put(id="a"))).run("store", "rows", "s", refusal="not_a_record_file: records/another.json")
    c = Case("store_add_refuses_when_the_store_holds_a_bad_record", "a good record given to a store that holds one that does not fit: nothing is written",
             covers=["refusal.does_not_fit", "adding"])
    c.put("s/records/%s.json" % HW, edited(HW, cut("when"))).put("new/a.json", edited(HW, put(id="a")))
    c.run("store", "add", "s", "new", refusal="does_not_fit: records/%s.json" % HW)
    for name, line in (("a_line_that_is_no_value", "{"), ("a_line_with_no_digest", "{}"), ("a_line_that_is_a_list", "[]")):
        c = Case("store_refuses_files_with_%s" % name, "files.jsonl with %s" % name.replace("_", " "), covers=["refusal.unreadable"])
        c.put("s/files.jsonl", line + "\n").run("store", "check", "s", refusal="unreadable: files.jsonl")
    c = Case("store_refuses_a_line_of_spaces", "files.jsonl with a line of spaces", covers=["refusal.unreadable"])
    c.put("s/files.jsonl", "   \n").run("store", "check", "s", refusal="unreadable: files.jsonl")
    c = Case("store_refuses_files_that_is_not_utf8", "files.jsonl with a byte that is no UTF-8", covers=["refusal.unreadable"])
    c.put("s/files.jsonl", b'{"digest": "sha-256:' + b"0" * 64 + b'", "path": "caf\xe9"}\n').run("store", "check", "s", refusal="unreadable: files.jsonl")
    c = Case("store_refuses_a_folder_named_like_a_record", "a folder in records whose name is an id and .json", covers=["refusal.not_a_record_file"])
    c.mkdir("s/records/a.json").run("store", "check", "s", refusal="not_a_record_file: records/a.json")
    c = Case("store_refuses_a_path_that_is_no_text", "files.jsonl with a path that is a number", covers=["refusal.unreadable"])
    c.put("s/files.jsonl", json.dumps({"digest": "sha-256:" + "0" * 64, "path": 5}) + "\n").run("store", "check", "s", refusal="unreadable: files.jsonl")
    c = Case("store_refuses_rows_it_cannot_read", "rows.jsonl with a line that is no value: no command goes on", covers=["refusal.unreadable"])
    c.put("s/rows.jsonl", "{\n").run("store", "rows", "s", refusal="unreadable: rows.jsonl")
    c = Case("store_refuses_waiting_it_cannot_read", "waiting.jsonl with a line that is no value", covers=["refusal.unreadable"])
    c.put("s/waiting.jsonl", "{\n").run("store", "check", "s", refusal="unreadable: waiting.jsonl")
    c = Case("store_check_refuses_a_row_with_no_payload", "rows.jsonl with a line that has no payload: check refuses it", covers=["refusal.unreadable"])
    c.put("s/rows.jsonl", "{}\n").run("store", "check", "s", refusal="unreadable: rows.jsonl")
    c = Case("store_rows_reads_past_an_old_row", "rows.jsonl with a line that has no payload: the rows are made again all the same", covers=["rows.4"])
    c.mkdir("s").put("s/rows.jsonl", "{}\n").put("s/waiting.jsonl", "[]\n").run("store", "rows", "s")
    c = Case("store_check_refuses_a_row_with_no_evidence", "rows.jsonl with a row, of a record the store holds, whose evidence is an empty list",
             covers=["refusal.unreadable"])
    c.put("s/records/a.json", edited(HW, put(id="a"))).put("s/rows.jsonl", row("a", [], [])).run("store", "check", "s", refusal="unreadable: rows.jsonl")
    c = Case("store_check_row_with_no_evidence_and_no_record", "rows.jsonl with a row, of a record the store does not hold, whose evidence is an empty list",
             covers=["checking.2"])
    c.mkdir("s").put("s/rows.jsonl", row("a", [], [])).run("store", "check", "s")
    c = Case("store_check_refuses_a_waiting_line_with_no_record", "waiting.jsonl with a line that names no record", covers=["refusal.unreadable"])
    c.put("s/waiting.jsonl", json.dumps({"why": ["file_not_held"]}) + "\n").run("store", "check", "s", refusal="unreadable: waiting.jsonl")
    c = Case("store_refuses_an_also_it_cannot_read", "also.json that is no value", covers=["refusal.unreadable"])
    c.put("s/also.json", "[").run("store", "check", "s", refusal="unreadable: also.json")
    c = Case("store_refuses_an_also_of_numbers", "also.json that lists a number", covers=["refusal.unreadable"])
    c.put("s/also.json", "[5]").run("store", "check", "s", refusal="unreadable: also.json")
    c = Case("store_refuses_rows_elsewhere_it_cannot_read", "the store stood on has a rows.jsonl with a line that names no record", covers=["refusal.unreadable"])
    c.put("a/also.json", json.dumps(["../b"])).put("b/rows.jsonl", "{}\n").run("store", "check", "a", refusal="unreadable: ../b/rows.jsonl")
    c = Case("store_refuses_files_elsewhere_it_cannot_read", "the store stood on has a files.jsonl with a line that has no digest", covers=["refusal.unreadable"])
    c.put("a/also.json", json.dumps(["../b"])).put("b/files.jsonl", "{}\n").run("store", "check", "a", refusal="unreadable: ../b/files.jsonl")
    c = Case("store_refuses_files_that_is_a_folder", "files.jsonl that is a folder", covers=["refusal.cannot_read"])
    c.mkdir("s/files.jsonl").run("store", "check", "s", begins="cannot_read: s/files.jsonl: ")
    c = Case("store_add_refuses_where_the_store_is_a_file", "a record given to a store whose path is a file", covers=["refusal.cannot_read"])
    c.put("s", "not a store").put("new/a.json", edited(HW, put(id="a"))).run("store", "add", "s", "new", begins="cannot_read: s/records: ")
    c = Case("store_refuses_a_line_cut_by_a_separator", "files.jsonl with the character U+2028 inside a string: the reference ends the line there",
             covers=["refusal.unreadable"])
    c.put("s/files.jsonl", json.dumps({"digest": "sha-256:" + "0" * 64, "path": "a\u2028b"}, ensure_ascii=False) + "\n")
    c.run("store", "check", "s", refusal="unreadable: files.jsonl")
    c = Case("store_lines_cut_as_the_reference_cuts_them", "files.jsonl with its lines ended in four ways", covers=["4.10"])
    c.mkdir("s").put("s/files.jsonl", "\r\n".join(json.dumps({"digest": "sha-256:" + str(n) * 64}) for n in range(2)) + "\r"
                     + json.dumps({"digest": "sha-256:" + "2" * 64}) + "\x0c" + json.dumps({"digest": "sha-256:" + "3" * 64}) + "\u2028\n\n"
                     + json.dumps({"digest": "sha-256:" + "4" * 64}))
    c.run("store", "check", "s")

    # where the reference goes on and the program refuses: choices 5 and 6
    five = "choice 5: anything in records that is not a file named for its record's id is refused. The reference goes on"
    c = Case("store_refuses_a_stray_file_in_records", "a file in records whose name does not end in .json", covers=["refusal.not_a_record_file"])
    c.copy(HW, "s/records/%s.json" % HW).put("s/records/notes.txt", "not a record")
    c.run("store", "rows", "s", refusal="not_a_record_file: records/notes.txt", differs=five)
    c = Case("store_refuses_a_folder_in_records", "a folder in records", covers=["refusal.not_a_record_file"])
    c.copy(HW, "s/records/%s.json" % HW).copy(CL, "s/records/below/%s.json" % CL)
    c.run("store", "rows", "s", refusal="not_a_record_file: records/below", differs=five)
    c = Case("store_refuses_a_name_that_is_no_id", "a file in records whose name is no id", covers=["refusal.not_a_record_file"])
    c.put("s/records/Not An Id.json", hw).run("store", "check", "s", refusal="not_a_record_file: records/Not An Id.json", differs=five)
    c = Case("store_refuses_two_records_under_each_others_names", "two records, each in the file named for the other", covers=["refusal.not_a_record_file"])
    c.put("s/records/a.json", edited(HW, put(id="b"))).put("s/records/b.json", edited(HW, put(id="a")))
    c.run("store", "rows", "s", refusal="not_a_record_file: records/a.json", differs=five)
    six = "choice 6: a line of a store's own files that uses a name twice is refused. The reference reads the later one"
    c = Case("store_refuses_a_line_with_a_name_twice", "files.jsonl with a line that uses a name twice", covers=["refusal.unreadable"])
    c.put("s/files.jsonl", '{"digest": "sha-256:%s", "digest": "sha-256:%s"}\n' % ("0" * 64, "1" * 64))
    c.run("store", "check", "s", refusal="unreadable: files.jsonl", differs=six)
    kind = "choice 6: a line of a store's own files with a member of another kind than the store writes is refused. The reference goes on"
    c = Case("store_refuses_a_digest_that_is_a_number", "files.jsonl with a digest that is a number", covers=["refusal.unreadable"])
    c.put("s/files.jsonl", '{"digest": 5}\n').run("store", "check", "s", refusal="unreadable: files.jsonl", differs=kind)
    c = Case("store_refuses_evidence_that_is_text", "rows.jsonl with a row whose evidence is text, not a list", covers=["refusal.unreadable"])
    c.put("s/rows.jsonl", json.dumps({"payload": {"record": "a", "evidence_refs": "abc"}, "cites": []}) + "\n")
    c.run("store", "check", "s", refusal="unreadable: rows.jsonl", differs=kind)
    c = Case("store_refuses_an_also_that_is_text", "also.json that is text, not a list", covers=["refusal.unreadable"])
    c.put("s/also.json", '"ab"').run("store", "check", "s", refusal="unreadable: also.json", differs=kind)
    name = "choice 6: a file name that is not UTF-8 is refused. The reference reads the file"
    c = Case("refuses_a_name_that_is_not_utf8", "a file whose name is not UTF-8, beside a record", covers=["refusal.name_not_utf8"])
    c.copy(HW, "ex/%s.json" % HW).put_named(b"ex/caf\xe9.txt".hex(), b"x").run("check", "ex", begins="name_not_utf8: ex/caf", differs=name)
    c = Case("store_refuses_a_record_name_that_is_not_utf8", "a file in records whose name is not UTF-8", covers=["refusal.name_not_utf8"])
    c.copy(HW, "s/records/%s.json" % HW).put_named(b"s/records/caf\xe9.json".hex(), hw)
    c.run("store", "check", "s", begins="name_not_utf8: s/records/caf", differs=name)
    c = Case("store_add_refuses_a_name_that_is_not_utf8", "a file given to add whose name is not UTF-8", covers=["refusal.name_not_utf8"])
    c.put("new/a.json", edited(HW, put(id="a"))).put_named(b"new/caf\xe9.json".hex(), hw)
    c.run("store", "add", "s", "new", begins="name_not_utf8: new/caf", differs=name)
    argument = "choice 6: an argument that is not UTF-8 is refused. The reference reads it"
    c = Case("refuses_an_argument_that_is_not_utf8", "a folder whose name is not UTF-8, given to check", covers=["refusal.name_not_utf8"])
    c.put_named(b"caf\xe9/a.json".hex(), hw).run("check", b"caf\xe9", begins="name_not_utf8: caf", differs=argument)
    c = Case("store_refuses_an_argument_that_is_not_utf8", "a store whose name is not UTF-8", covers=["refusal.name_not_utf8"])
    c.put_named((b"caf\xe9/records/" + HW.encode() + b".json").hex(), hw).run("store", "check", b"caf\xe9", begins="name_not_utf8: caf", differs=argument)

    # ---- 4.10, what is no command
    c = Case("no_command", "what is no command of the program", covers=["4.10"])
    for args in ([], ["check"], ["store"], ["store", "rows"], ["store", "rows", "s", "--to"], ["store", "rows", "s", "--into", "d"],
                 ["store", "check", "s", "more"], ["rows", "s"], ["falls", "ex", "a"], ["check", "ex", "also", "b"], ["--help"]):
        c.run(*args, usage=True)


# ---------------------------------------------------------------------------------------------------- running the reference

def snapshot(root):
    """Every file, link and folder under a folder: what it is, and a file's digest."""
    out = {}
    for dirpath, dirnames, filenames in os.walk(os.fsencode(root)):
        for n in dirnames + filenames:
            p = os.path.join(dirpath, n)
            rel = os.fsdecode(os.path.relpath(p, os.fsencode(root)))
            if os.path.islink(p):
                out[rel] = "link"
            elif os.path.isdir(p):
                out[rel] = "folder"
            else:
                with open(p, "rb") as f:
                    out[rel] = sha(f.read())
    return out


def changes(before, after):
    gone = sorted(set(before) - set(after))
    assert not gone, "the reference removed %s" % gone
    wrote = {p: d for p, d in sorted(after.items()) if d not in ("folder", "link") and before.get(p) != d}
    made = sorted(p for p, d in after.items() if d == "folder" and p not in before)
    return wrote, made


def reference(args, work):
    """Run the reference where the program's command would run. What it printed, the number it ended with, and its own words on an error."""
    if args[:1] == ["check"]:
        cmd = [sys.executable, "-B", str(ROOT / "format" / "study.py"), *args]
    else:
        assert args[:1] == ["store"], args
        cmd = [sys.executable, "-B", str(ROOT / "harness" / "store.py"), *args[1:]]
    cmd = [a.replace(HERE, str(work)) if isinstance(a, str) else bytes.fromhex(a["hex"]) for a in cmd]
    p = subprocess.run(cmd, cwd=work, env=ENV, capture_output=True)
    return p.stdout, p.returncode, p.stderr.decode("utf-8", "replace")


def lines(stdout, work):
    text = stdout.decode("utf-8").replace(str(work), HERE)
    assert text == "" or text.endswith("\n"), text
    return text.split("\n")[:-1]


def apply(step, work):
    """Do one step that is no command."""
    if "copy" in step:
        to = work / step["to"]
        to.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / step["copy"], to)
    elif "put" in step:
        to = work / step["put"]
        to.parent.mkdir(parents=True, exist_ok=True)
        data = bytes.fromhex(step["hex"]) if "hex" in step else step["text"].encode("utf-8")
        to.write_bytes(data.replace(HERE.encode(), str(work).encode()) if step.get("here") else data)
    elif "put_named" in step:
        to = os.path.join(os.fsencode(work), bytes.fromhex(step["put_named"]))
        os.makedirs(os.path.dirname(to), exist_ok=True)
        with open(to, "wb") as f:
            f.write(bytes.fromhex(step["hex"]))
    elif "link" in step:
        (work / step["link"]).parent.mkdir(parents=True, exist_ok=True)
        os.symlink(step["to"], work / step["link"])
    elif "mkdir" in step:
        (work / step["mkdir"]).mkdir(parents=True, exist_ok=True)
    elif "remove" in step:
        (work / step["remove"]).unlink()
    else:
        raise ValueError(step)


def result(args, work):
    """Run the reference, and say what it printed, wrote and ended with. None where it ended with an error of its own."""
    before = snapshot(work)
    out, ends, err = reference(args, work)
    if "Traceback (most recent call last)" in err:
        return None
    wrote, made = changes(before, snapshot(work))
    try:
        return {"out": lines(out, work), "ends": ends, "wrote": wrote, "made": made}
    except UnicodeDecodeError:
        return {"out_hex": out.replace(os.fsencode(work), HERE.encode()).hex(), "ends": ends, "wrote": wrote, "made": made}


def pin(case, tmp):
    """Do a case's steps, running the reference at each command. The steps, with what the reference said."""
    work = Path(tmp).resolve() / "case"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir()
    out, last = [], max(n for n, s in enumerate(case.steps) if "run" in s)
    for n, step in enumerate(case.steps):
        if "run" not in step:
            apply(step, work)
            out.append(step)
            continue
        args, got = step["run"], dict(step)
        if step.get("usage"):
            out.append(got)
            continue
        refused = "refusal" in step or "refusal_begins" in step
        if refused or "differs" in step:
            assert n == last, "%s: a command the two programs answer differently has to be a case's last" % case.name
        if args[:3] == ["store", "rows", args[2] if len(args) > 2 else None] and "--to" in args:
            # the reference has no --to: its rows, made in a copy of the store, are the ones asked for in the other folder
            other = Path(tmp) / "copy"
            shutil.rmtree(other, ignore_errors=True)
            shutil.copytree(work, other, symlinks=True)
            r = result(args[:3], other)
            assert r is not None and len(args) == 5, case.name
            to = args[4]
            parts = [str(Path(*Path(to).parts[:k])) for k in range(1, len(Path(to).parts) + 1)]
            got.update(out=r["out"], ends=r["ends"], wrote={"%s/%s" % (to, f): sha((other / args[2] / f).read_bytes()) for f in ("rows.jsonl", "waiting.jsonl")},
                       made=[p for p in parts if not (work / p).exists()], reference="rows without --to, in a copy of the store")
            for f in ("rows.jsonl", "waiting.jsonl"):
                (work / to).mkdir(parents=True, exist_ok=True)
                shutil.copyfile(other / args[2] / f, work / to / f)
            out.append(got)
            continue
        if "stand_in" in step:
            # what the reference says once the file holds something it cannot read either
            other = Path(tmp) / "copy"
            shutil.rmtree(other, ignore_errors=True)
            shutil.copytree(work, other, symlinks=True)
            (other / step["stand_in"]["put"]).write_text(step["stand_in"]["text"], encoding="utf-8")
            r = result(args, other)
            assert r is not None, case.name
            got.update(r)
        r = result(args, work)
        if refused and "differs" not in step:
            assert r is None, "%s: the reference did not end with an error of its own: %s" % (case.name, r)
            got["reference"] = "ends with an error of its own"
        elif "differs" in step:
            assert r is not None, "%s: the reference ended with an error of its own" % case.name
            got["reference"] = r
            assert refused or {k: got[k] for k in ("out", "ends", "wrote", "made")} != {k: r.get(k) for k in ("out", "ends", "wrote", "made")}, \
                "%s: the reference says the same" % case.name
        else:
            assert r is not None, "%s: the reference ended with an error of its own, and the case names no refusal: %s" % (case.name, args)
            assert "out" in r, "%s: the reference printed what is no UTF-8" % case.name
            got.update(r)
        out.append(got)
    return out


def reasons(line):
    """The names a line of an answer gives."""
    if line[:8] in ("fails   ", "pending ") and ": " in line:
        return line[9:].split(": ", 1)[0], line.split(": ", 1)[1].split(", ")
    return (line[9:], []) if line[:8] in ("fails   ", "pending ", "holds   ") else (None, [])


def write_cases(to):
    cases()
    to = Path(to)
    to.mkdir(parents=True, exist_ok=True)
    doc = {"spec": SPEC, "python": "3.13", "cases": []}
    given, withheld, covered = set(), set(), set()
    with tempfile.TemporaryDirectory(prefix="pins") as tmp:
        for case in CASES:
            steps = pin(case, tmp)
            said = {}
            for s in steps:
                for line in s.get("out", []):
                    i, names = reasons(line)
                    if i is not None:
                        said.setdefault(i, set()).update(names)
                        given.update(names)
            for name, i in case.withholds:
                assert name in NAMES, name
                assert (i in said if i else said) and all(name not in v for k, v in said.items() if i in (None, k)), \
                    "%s does not withhold %s from %s: %s" % (case.name, name, i, said)
                withheld.add(name)
            covered.update(case.covers)
            entry = {"name": case.name, "about": case.about}
            if case.covers:
                entry["covers"] = case.covers
            if case.withholds:
                entry["withholds"] = sorted({n for n, _ in case.withholds})
            entry["steps"] = steps
            doc["cases"].append(entry)
    assert not set(NAMES) - given, "no case gives %s" % sorted(set(NAMES) - given)
    unknown = given - set(NAMES) - {"unreadable", "shape", "id_used_twice"}
    assert not unknown, "a name this program does not know: %s" % sorted(unknown)
    assert not set(NAMES) - withheld, "no case withholds %s" % sorted(set(NAMES) - withheld)
    assert not set(PARTS) - covered, "no case for %s" % sorted(set(PARTS) - covered)
    assert not covered - set(PARTS), "a part this program does not know: %s" % sorted(covered - set(PARTS))
    doc["known_differences"] = [
        {"file": "format/examples/holon.local_state.content.frozen.json", "persist": "study_record_schema",
         "why": "CIRISPersist's copy of the schema has another form for a freeze"},
        {"file": "format/examples/holon.thirds_are_charge.test.json", "persist": "study_record_schema",
         "why": "CIRISPersist's copy of the schema has another form for owed.group and owed.registered"}]
    (to / "cases.json").write_text(json.dumps(doc, indent=1, ensure_ascii=True) + "\n", encoding="utf-8")
    (to / "PINS_SHAPE.md").write_text(SHAPE, encoding="utf-8")
    listed = [(to / "cases.json", "cases.json"), (to / "PINS_SHAPE.md", "PINS_SHAPE.md")] \
        + [(ROOT / f, "../../" + f) for f in REFERENCE] + [(p, "../../format/examples/" + p.name) for p in sorted(EX.glob("*.json"))]
    (to / "pins.sha256").write_text("".join("%s  %s\n" % (sha(p.read_bytes()), name) for p, name in listed), encoding="utf-8")
    runs = sum(1 for c in doc["cases"] for s in c["steps"] if "run" in s)
    print("%d cases, %d commands. Every one of the %d names is given by a case and withheld by a case, and each of the %d parts has a case."
          % (len(doc["cases"]), runs, len(NAMES), len(PARTS)))


SHAPE = """# What `cases.json` holds

Written by `harness/pin_rows.py cases`. Do not edit it by hand: run that command again. `design/briefs/ROWS.md` is the brief.

`pins.sha256` gives the SHA-256 of `cases.json`, of this file, of the three files of the reference and of the 28 examples
the cases are made from. `sha256sum -c pins.sha256`, run in this folder, checks them.

## The file

| member | what it is |
|---|---|
| `spec` | `ciris/study-pins/0` |
| `python` | the version of Python that ran the reference |
| `cases` | the cases, in the order they were written |
| `known_differences` | the record files that CIRISPersist's checker and this one answer differently, and why |

## A case

| member | what it is |
|---|---|
| `name` | a name no other case has |
| `about` | what the case is, in plain words |
| `covers` | the parts of the brief it is a case for: `4.2.3` is line 3 of part 4.2, `rows.2` is step 2 of making the rows, `checking.1` is line 1 of checking, `refusal.unreadable` is a refusal |
| `withholds` | the names of part 4.6 that this case comes near and does not give |
| `steps` | what is done, in order, in a new and empty folder |

## A step

Every path is from the case's folder and is written with `/`.

| step | what is done |
|---|---|
| `{"copy": FILE, "to": PATH}` | a file of the repository is copied to `PATH` |
| `{"put": PATH, "text": TEXT}` | `PATH` is written with `TEXT` as UTF-8, over what was there |
| `{"put": PATH, "hex": HEX}` | `PATH` is written with the bytes `HEX` gives |
| `"here": true` on a `put` | each `{here}` in the bytes is first replaced by the full path of the case's folder |
| `{"put_named": HEX, "hex": HEX}` | a file is written whose path, in bytes, the first `HEX` gives. For a name that is no UTF-8 |
| `{"link": PATH, "to": TARGET}` | a symbolic link at `PATH`, with `TARGET` as its text |
| `{"mkdir": PATH}` | a folder |
| `{"remove": PATH}` | a file is removed |
| `{"run": ARGS, ...}` | the program is run with `ARGS`, in the case's folder. Each `{here}` in an argument is the full path of the case's folder. An argument written `{"hex": HEX}` is the bytes `HEX` gives: for one that is no UTF-8 |

Folders that a path needs are made.

## What a command has to do

One of three things.

- **Print and write.** `out` is the lines it prints, each followed by a line feed, with the full path of the case's folder
  written `{here}`. `ends` is the number it ends with. `wrote` gives each file it made or changed, with the SHA-256 of
  its bytes. `made` is the folders it made. It changes nothing else.
- **Refuse.** `refusal` is the one line it prints to standard error, or `refusal_begins` is how that line begins, where the
  rest is the system's own words. It prints nothing else, ends with 3 and writes nothing.
- **Say how it is used.** `"usage": true`: it ends with 2, prints nothing to standard output and writes nothing.

## Where the contract came from

| `reference` | what it says |
|---|---|
| not there | the reference, run with the same arguments in the same folder, did exactly this |
| `"ends with an error of its own"` | the reference stopped with an error of its own. The refusal is the brief's, part 4.11 |
| `"rows without --to, in a copy of the store"` | the reference has no `--to`. Its `rows`, run in a copy, made these two files |
| an object | what the reference did here. The program is asked for something else, and `differs` names the choice of the brief that says so. Where the command has a `stand_in`, what it is asked for is what the reference does once the file named there holds the text given, which neither program can read |

Where the reference printed bytes that are no UTF-8, `out_hex` holds them in place of `out`.
"""


# ---------------------------------------------------------------------------------------------------- the stores

def stores():
    return sorted(p.relative_to(ROOT).as_posix() for p in (ROOT / "fields").glob("*/*/store") if p.is_dir())


def one_pass(to, checks=True):
    """What the reference makes of every store, written under a folder. The stores themselves are only read."""
    sys.path.insert(0, str(ROOT / "harness"))
    import contextlib, io
    import store, study
    os.chdir(ROOT)
    to = Path(to)
    memo, check, write = {}, study.check, store.write

    def remembered(folder, also=()):
        # store.py and study.py both ask the checker about a store's records. It is asked once
        key = (str(folder), tuple(map(str, also)))
        if key not in memo:
            memo[key] = check(folder, also)
        return memo[key]

    study.check = remembered
    doc = {}
    for name in stores():
        out = to / name.replace("/", "_")
        out.mkdir(parents=True, exist_ok=True)
        store.write = lambda p, rows: write(out / p.name, rows)     # the store's own two files are left as they are
        try:
            s = store.Store(name)
            s.make()
            s.check()                                               # `store.py rows` checks the store once the rows are made
        finally:
            store.write = write
        doc[name] = {"records": len(s.bytes), "rows": len(s.rows), "waiting": len(s.waiting), "files": len(s.files),
                     "rows_sha256": sha((out / "rows.jsonl").read_bytes()), "waiting_sha256": sha((out / "waiting.jsonl").read_bytes())}
        if checks:
            args = ["check", name + "/records"] + (["--also"] + [str(p / "records") for p in s.also] if s.also else [])
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                ends = study.main(args)
            (out / "check.txt").write_text(buf.getvalue(), encoding="utf-8")
            said = subprocess.run([sys.executable, "-B", "harness/store.py", "check", name], cwd=ROOT, env=ENV, capture_output=True)
            assert not said.stderr, said.stderr.decode("utf-8", "replace")
            (out / "store_check.txt").write_bytes(said.stdout)
            doc[name].update(check_args=args, check_ends=ends, store_check_ends=said.returncode)
    if checks:
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            ends = study.main(["check", "format/examples"])
        (to / "examples_check.txt").write_text(buf.getvalue(), encoding="utf-8")
        doc["format/examples"] = {"check_args": ["check", "format/examples"], "check_ends": ends}
    study.check = check
    (to / "stores.json").write_text(json.dumps(doc, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    return doc


def timed():
    """The reference's time to make the rows of every store: five processes, each alone, one after another."""
    times = []
    for n in range(5):
        with tempfile.TemporaryDirectory(prefix="pins") as tmp:
            t = time.perf_counter()
            subprocess.run([sys.executable, "-B", __file__, "rows-once", tmp], check=True, env=ENV, stdout=subprocess.DEVNULL)
            times.append(time.perf_counter() - t)
    print(json.dumps({"seconds": [round(x, 3) for x in times], "median": round(statistics.median(times), 3), "stores": len(stores())}))
    return times


def main(a):
    if sys.version_info[:2] != (3, 13):
        print("The reference is run by Python 3.13, and this is Python %d.%d." % sys.version_info[:2])
        return 2
    if a[:1] == ["cases"] and (len(a) == 1 or len(a) == 3 and a[1] == "--to"):
        write_cases(a[2] if len(a) == 3 else ROOT / "rust" / "pins")
    elif len(a) == 3 and a[:2] == ["stores", "--to"]:
        doc = one_pass(a[2])
        print("%d stores, written under %s" % (len(doc) - 1, a[2]))
    elif len(a) == 2 and a[0] == "rows-once":
        one_pass(a[1], checks=False)
    elif a == ["time"]:
        timed()
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
