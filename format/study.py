#!/usr/bin/env python3
"""Check records of the Study format, ciris/study/0.

    study.py check FOLDER        one answer for each record: holds, pending or fails
    study.py check FOLDER --also FOLDER...    the same, with what the other folders hold counted as held
    study.py falls FOLDER ID     what needs another look if this record is taken back
    study.py table FOLDER        the records as one table (CSV)

It needs nothing but Python. The shape of a record is in study.schema.json, and only there.
The checks say that a record is well formed and its parts agree. They never say that it is true.
"""
import csv, hashlib, json, math, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCHEMA = json.loads((HERE / "study.schema.json").read_text(encoding="utf-8"))
TYPES = {"object": dict, "array": list, "string": str}


def fits(v, s):
    """True when v fits the schema s. Covers the words study.schema.json uses, and refuses any other."""
    known = {"$schema", "title", "$defs", "$ref", "type", "const", "enum", "required", "properties",
             "additionalProperties", "oneOf", "items", "minItems", "uniqueItems", "minLength", "maxLength",
             "pattern", "minimum"}
    if set(s) - known:
        raise ValueError("schema word not supported: %s" % sorted(set(s) - known))
    if "$ref" in s and not fits(v, SCHEMA["$defs"][s["$ref"].rsplit("/", 1)[1]]):
        return False
    t = s.get("type")
    if t == "integer" and (not isinstance(v, int) or isinstance(v, bool)):
        return False
    if t in TYPES and not isinstance(v, TYPES[t]):
        return False
    if "const" in s and v != s["const"] or "enum" in s and v not in s["enum"]:
        return False
    if "oneOf" in s and sum(fits(v, x) for x in s["oneOf"]) != 1:
        return False
    if isinstance(v, dict):
        p = s.get("properties", {})
        if any(k not in v for k in s.get("required", [])):
            return False
        if s.get("additionalProperties") is False and set(v) - set(p):
            return False
        return all(fits(v[k], p[k]) for k in v if k in p)
    if isinstance(v, list):
        if len(v) < s.get("minItems", 0):
            return False
        if s.get("uniqueItems") and len({json.dumps(x, sort_keys=True) for x in v}) != len(v):
            return False
        return all(fits(x, s["items"]) for x in v) if "items" in s else True
    if isinstance(v, str):
        if not s.get("minLength", 0) <= len(v) <= s.get("maxLength", len(v)):
            return False
        return "pattern" not in s or re.search(s["pattern"], v) is not None and not v.endswith("\n")
    return "minimum" not in s or v >= s["minimum"]


def once(pairs):
    d = {}
    for k, v in pairs:
        if k in d:
            raise ValueError("a name is used twice: " + k)
        d[k] = v
    return d


def load(folder):
    """Every record in the folder, by id, and the files that can't be read as one."""
    recs, bad, held = {}, [], set()
    for f in sorted(Path(folder).rglob("*")):
        if not f.is_file():
            continue
        raw = f.read_bytes()
        held.add(hashlib.sha256(raw).hexdigest())
        if f.suffix != ".json":
            continue
        try:
            r = json.loads(raw.decode("utf-8"), object_pairs_hook=once)
        except (ValueError, RecursionError):
            bad.append((str(f), "unreadable"))
            continue
        if not fits(r, SCHEMA):
            bad.append((str(f), "shape"))
        elif r["id"] in recs:
            bad.append((str(f), "id_used_twice"))
        else:
            recs[r["id"]] = r
    return recs, bad, held


def refs(x):
    """Every reference inside a record."""
    if isinstance(x, dict):
        if fits(x, SCHEMA["$defs"]["ref"]):
            yield x
        else:
            for v in x.values():
                yield from refs(v)
    elif isinstance(x, list):
        for v in x:
            yield from refs(v)


def rests_on(r):
    return [g["ref"]["record"] for g in r.get("grounds", []) if g["role"] == "rests_on" and "record" in g["ref"]]


def circular(i, recs):
    seen, todo = set(), rests_on(recs[i])
    while todo:
        j = todo.pop()
        if j == i:
            return True
        if j in recs and j not in seen:
            seen.add(j)
            todo += rests_on(recs[j])
    return False


def strength_fails(r):
    k, s = r["kind"], r.get("strength")
    only = {"proof": ["proved"], "fact": ["measured"], "question": ["open"], "definition": [None], "choice": [None],
            "lesson": [None], "conclusion": ["measured", "open", "wager"]}
    return s not in only[k]


def statement(r, recs):
    bad = set()
    roles = {g["role"] for g in r["grounds"]}
    s = r.get("strength")
    if strength_fails(r):
        bad.add("strength_does_not_fit_kind")
    if ("lesson" in r) != (r["kind"] == "lesson"):
        bad.add("lesson_parts")
    if r["held"] == "reported" and "source" not in roles:
        bad.add("reported_without_source")
    if r["held"] == "asserted":
        if r["kind"] != "definition" and "wrong_if" not in r:
            bad.add("nothing_could_prove_it_wrong")
        if any("place" in g["ref"] for g in r["grounds"] if g["role"] != "mentions"):
            bad.add("ground_not_pinned")
        if s == "proved" and "proof" not in roles:
            bad.add("proved_without_proof")
        if s == "measured" and not roles & {"run", "replay", "rests_on"}:
            bad.add("measured_without_run")
    if "decided_by" in r and s not in ("open", "wager"):
        bad.add("decided_by_on_something_settled")
    if "owed" in r:
        o = r["owed"]
        if r["kind"] != "question":
            bad.add("owed_not_on_a_question")
        if "decided_by" not in r:
            bad.add("owed_without_decided_by")
        if (o["state"] == "open") != ("missing" in o["registered"]):
            bad.add("owed_state_does_not_fit")
    mark = r.get("paper", {}).get("mark")
    if mark == "proved" and "proof" not in roles or mark == "replayed" and "replay" not in roles:
        bad.add("mark_without_its_ground")
    for g in r["grounds"]:
        if g["role"] == "replay" and "how" not in g:
            bad.add("replay_does_not_say_what_was_compared")
        t = recs.get(g["ref"].get("record"))
        if g["role"] in ("rests_on", "case_of") and not {"record", "row"} & set(g["ref"]):
            bad.add("must_name_a_record")
        if t is None:
            continue
        if g["role"] == "rests_on":
            if t["type"] != "statement":
                bad.add("must_name_a_statement")
            elif t["kind"] == "lesson" and s in ("proved", "measured"):
                bad.add("lesson_is_not_evidence")
            elif s == "proved" and t.get("strength") not in ("proved", None):
                bad.add("rests_on_something_weaker")
            elif s == "measured" and t.get("strength") in ("open", "wager"):
                bad.add("rests_on_something_weaker")
        if g["role"] == "case_of" and t.get("kind") != "lesson":
            bad.add("case_of_names_no_lesson")
    for d in r.get("reads", []):
        if (d["joint"] == "single") != (len(d["readers"]) == 1):
            bad.add("joint_does_not_fit_readers")
    if circular(r["id"], recs):
        bad.add("rests_on_itself")
    return bad


def comparison(r, recs):
    bad = set()
    scored = r["state"] == "scored"
    if not scored and ("match" in r or "effect" in r):
        bad.add("match_does_not_fit_state")
    if scored and "match" not in r and not ("verdict" in r and "why" in r):     # a rule that favoured no answer gives the one that came
        bad.add("match_does_not_fit_state")
    if not scored and "why" not in r:
        bad.add("gap_without_reason")
    if r["sealed"] != "unknown" and "sealed_by" not in r:
        bad.add("sealed_without_evidence")
    if isinstance(r.get("sealed_by"), dict) and r["sealed"] != "before":
        bad.add("freeze_not_sealed_before")
    n = r["runs"]
    if scored and "planned" in n and n["finished"] < n["planned"] and "why" not in r:
        bad.add("runs_missing_without_reason")
    if scored and n.get("finished") == 0:
        bad.add("scored_without_a_run")
    key = lambda c: json.dumps([c["statement"], c["stake"], c["clause"]], sort_keys=True)
    if any(c["type"] == "comparison" and c["id"] != r["id"] and key(c) == key(r) for c in recs.values()):
        bad.add("scored_twice_under_one_rule")
    return bad


def check(folder, also=()):
    """{id: (answer, reasons)}. A record or a file in one of the folders of "also" counts as held, and gets no answer here."""
    mine, bad, held = load(folder)
    recs = {}
    for f in also:
        r2, _, h2 = load(f)
        recs.update(r2)
        held |= h2
    recs.update(mine)                           # a record held in both is read as this folder has it
    out = {f: ("fails", [why]) for f, why in bad}
    for i, r in mine.items():
        fails = statement(r, recs) if r["type"] == "statement" else comparison(r, recs) if r["type"] == "comparison" else set()
        if r["type"] in ("comparison", "use"):
            t = recs.get(r["statement"].get("record"))
            if t and t["type"] != "statement" or not {"record", "row"} & set(r["statement"]):
                fails.add("must_name_a_statement")
        wait = set()
        for x in refs(r):
            if "record" in x and x["record"] not in recs:
                wait.add("record_not_held")
            if "file" in x and x["file"]["value"] not in held:
                wait.add("file_not_held")
            if "row" in x:
                wait.add("row_not_checked")
        if r["type"] == "use" and "missing" in r["method"]:
            wait.add("no_method_yet")
        if "owed" in r and not any(x["type"] == "link" and x["relation"] == "tests" and x["from"].get("record") == i
                                   for x in recs.values()):
            wait.add("tests_link_not_held")         # an owed test says what it decides through a link
        out[i] = ("fails", sorted(fails)) if fails else ("pending", sorted(wait)) if wait else ("holds", [])
    return out


def falls(folder, i):
    """The records that lose a ground, directly or through others, when record i is taken back."""
    recs, _, _ = load(folder)
    if i not in recs:
        raise SystemExit("no such record: " + i)
    out, gone = [], {i}
    while True:
        new = [j for j in sorted(recs) if j not in gone and set(rests_on(recs[j])) & gone]
        if not new:
            break
        out += new
        gone |= set(new)
    also = [j for j, r in sorted(recs.items())
            if r["type"] in ("comparison", "use") and r["statement"].get("record") in gone]
    return out, also


def surprise(c):
    """How surprising the answer was, in bits. None where the stake gave it no chance."""
    return None if isinstance(c["chance"], dict) else abs(round(-math.log2(float(c["chance"])), 2))


def table(folder, to):
    recs, _, _ = load(folder)
    ans = check(folder)
    w = csv.writer(to)
    w.writerow(["id", "kind", "held", "says", "about", "when", "strength", "predictions", "rests on", "checks"])
    for i, r in sorted(recs.items()):
        if r["type"] != "statement":
            continue
        ps = []
        for c in recs.values():
            if c["type"] == "comparison" and c["statement"].get("record") == i:
                b = surprise(c)
                ps.append("%s: %s, sealed %s%s" % (c["clause"], c.get("match", c["state"]), c["sealed"],
                                                  "" if b is None else ", %s bits of surprise" % b))
        w.writerow([i, r["kind"], r["held"], r["says"], r["about"]["what"] + ": " + r["about"]["name"], r["when"],
                    r.get("strength", ""), "; ".join(sorted(ps)) or "none", ", ".join(rests_on(r)), ans[i][0]])


def main(a):
    if a[:1] == ["check"] and (len(a) == 2 or len(a) > 3 and a[2] == "--also"):
        res = check(a[1], a[3:])
        for i, (ans, why) in sorted(res.items()):
            print("%-8s %s%s" % (ans, i, ": " + ", ".join(why) if why else ""))
        n = [x[0] for x in res.values()]
        print("%d records: %d hold, %d pending, %d fail" % (len(n), n.count("holds"), n.count("pending"), n.count("fails")))
        return 1 if "fails" in n or not n else 0
    if len(a) == 3 and a[0] == "falls":
        down, also = falls(a[1], a[2])
        print("needs another look: " + (", ".join(down) or "nothing"))
        print("comparisons and uses to revisit: " + (", ".join(also) or "none"))
        return 0
    if len(a) == 2 and a[0] == "table":
        table(a[1], sys.stdout)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
