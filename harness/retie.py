#!/usr/bin/env python3
"""Put on record what was decided about the links a run kept: one stands, one is mended, one is taken back.

    retie.py check NAME...        what each run's decisions would do. Nothing is written
    retie.py apply NAME...        write the mended links to the store, and log every decision in the run
    retie.py against FOLDER...    the links that count against a record, by FORMAT's rule. Code only, nothing is written

NAME is a run of links.py. links.py keeps a tie that its readers let stand, and none of them is shown a report. Someone who
has read a link against the reports of both statements may find it wrong. What they decided is kept in
runs/NAME/decided.json, by link id:

    {"by": who decided, "on": the day, "basis": what was read,
     "links": {ID: {"do": ..., "from": ..., "to": ..., "why": one or two plain sentences, ...}}}

    stand      the link is right as it is. On a `corrects`, "counts": false says the record it points at already carries
               the correction: the link is historical context, and does not count against that record
    mend       the two are tied, and not in this relation. "relation" and "because" give the link as it should be. That
               link is written to the store beside the old one, under the id its relation gives it, and the old one is
               taken back
    withdraw   the two are not tied in any of the relations. The link is taken back
    wait       two readings differ, or one is unsure, or one reading stands alone and would change what counts. The link
               stays as it is, for a person. "advice" may hold what that reading would decide, as a decision of one of
               the three kinds above. It changes nothing until a person puts it in the decision's place
    add        a link that no run proposed, found by reading the reports. It is listed under the id it will have, with
               "relation" and "because", and is written to the store. No reader of a run was shown the pair, so it takes
               a person's word

"by" at the top says who decided. "settled_by" on an entry names the person who settled a link that waited, or who gave the
word for a link that was added. The log keeps that name for the link in place of the file's "by", and the list of links
that count says a person settled it. "then" at the top says in words what was decided after the file was first written.

The words are again.py's. again.py looks again at what a reader refused, and never touches a record a run kept. Neither
does this. No record is changed and none is removed: "A record that was taken back is taken back by a signed row, and the
file stays as it was" (FORMAT.md). Nothing here is signed yet, so there is no row to take a link back with. Until there
is, the decision is what says a link was taken back, and whoever counts links has to read it. `against` does, and `taken`
gives the list. When the rows are signed, each link taken back owes a row that withdraws it, or one that puts the mended
link in its place (CC 2.4.1). That step is not built.

`against` counts by the three rules in FORMAT.md, "Link and Use". A `contradicts` counts against the record it points at.
A `corrects` counts against it unless a decision says the record already carries the correction. A `qualifies`, a `tests`
and the rest never count against, and neither does a link that was taken back. It reads the decided.json of every run on
that store. A link with no decision counts as it is written, and the list says so beside it: this tool can't tell whether
anyone read it against a report.

What is weak. A decision is one reader's judgement, or two readers' where they agree, and decided.json says whose. A
mended link has a relation and a reason that no run's readers gave. It says two statements are tied in this way. It never
says either is true. The store alone does not say which links were taken back: a reader of the store who leaves
decided.json unread counts every one of them.
"""
import argparse, collections, json, sys, tempfile, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import links
from store import Store, digest

HERE = Path(__file__).resolve().parent
DO = ("stand", "mend", "withdraw", "wait", "add")
AGAINST = ("contradicts", "corrects")
READ = {"stand": "read against its reports, and it stands", "wait": "read against its reports, and it waits for a person",
        "mend": "written by a decision, from a reading of its reports", "add": "written by a decision, from a reading of its reports",
        None: "no decision on record"}


def how(x):
    """How a link that counts was read, in the words the list and the page use."""
    return READ[x.get("do")] + ("; a person settled it" if x.get("settled_by") else "")


def folder_of(p):
    """A plan keeps its folder as a path on the machine that ran it. Here it is the same folder of this repository."""
    f = Path(p["folder"])
    if f.is_dir():
        return f
    parts = f.parts
    if "fields" not in parts:
        raise SystemExit("can't find %s in this repository" % p["folder"])
    return HERE.parent.joinpath(*parts[parts.index("fields"):])


def as_tie(v):
    return {"a": v["from"], "b": v["to"], "way": "a_to_b", "relation": v.get("relation", ""), "because": v.get("because", "")}


def encoded(rec):
    """A record's bytes as links.py writes them."""
    return (json.dumps(rec, indent=1, ensure_ascii=False) + "\n").encode("utf-8")


def read(d):
    """A run's decisions, checked for form: {id: decision}, and who made them."""
    f = d / "decided.json"
    if not f.exists():
        raise SystemExit("%s has no decided.json" % d.name)
    x = json.loads(f.read_text(encoding="utf-8"))
    bad = [k for k in ("by", "on", "basis", "links") if not x.get(k)]
    if not isinstance(x.get("then", ""), str):
        bad.append("then says in words what was decided after")
    for i, v in x.get("links", {}).items():
        if v.get("do") not in DO or not v.get("why") or not v.get("from") or not v.get("to"):
            bad.append("%s: needs do (%s), from, to and why" % (i, ", ".join(DO)))
        elif v["do"] in ("mend", "add") and (v.get("relation") not in links.RELATIONS or not v.get("because")):
            bad.append("%s: a link that is mended or added needs a relation (%s) and a because" % (i, ", ".join(links.RELATIONS)))
        elif v["do"] == "mend" and links.record(as_tie(v))["id"] == i:
            bad.append("%s: mended to the relation it already has" % i)
        elif v["do"] == "add" and links.record(as_tie(v))["id"] != i:
            bad.append("%s: an added link is listed under the id it will have, %s" % (i, links.record(as_tie(v))["id"]))
        elif v["do"] == "add" and not v.get("settled_by"):
            bad.append("%s: an added link takes a person's word, named in settled_by" % i)
        elif "counts" in v and (v["do"] not in ("stand", "mend", "add") or not isinstance(v["counts"], bool)):
            bad.append("%s: only a link that stands, is mended or is added says whether it counts, with true or false" % i)
        if "settled_by" in v and not (isinstance(v["settled_by"], str) and v["settled_by"].strip() and v["do"] != "wait"):
            bad.append("%s: settled_by names the person who settled a link, and a link that waits is not settled" % i)
        a = v.get("advice")
        if a is not None and (v.get("do") != "wait" or not isinstance(a, dict) or a.get("do") not in ("stand", "mend", "withdraw")
                              or a["do"] == "mend" and (a.get("relation") not in links.RELATIONS or not a.get("because"))
                              or "counts" in a and (a["do"] == "withdraw" or not isinstance(a["counts"], bool))):
            bad.append("%s: advice goes with a link that waits, and is a decision to stand, mend or withdraw, in a decision's form" % i)
    if bad:
        raise SystemExit("%s/decided.json: %s" % (d.name, "; ".join(bad)))
    return x


def plan(x, store):
    """What the decisions do with the store as it is now: [(id, decision, what, the link to write or None)]."""
    out, recs = [], store.records
    for i, v in sorted(x["links"].items()):
        old = recs.get(i)
        if v["do"] == "add":
            new = links.record(as_tie(v))
            if "counts" in v and new["relation"] != "corrects":
                raise SystemExit("%s: only a corrects link says whether it counts" % i)
            for end in (v["from"], v["to"]):
                if recs.get(end, {}).get("type") != "statement":
                    raise SystemExit("%s: %s is not a statement in the store" % (i, end))
            if store.bytes.get(i, encoded(new)) != encoded(new):
                raise SystemExit("%s: it is already in the store and says something else" % i)
            out.append((i, v, "no run proposed it, and it %s" % ("is in the store" if old else "is written"), None if old else new))
            continue
        if not old:
            out.append((i, v, "IS NOT IN THE STORE", None))
            continue
        if old.get("type") != "link" or old["from"].get("record") != v["from"] or old["to"].get("record") != v["to"]:
            raise SystemExit("%s: the store's record is not the link the decision names" % i)
        new = links.record(as_tie(v)) if v["do"] == "mend" else None
        if "counts" in v and (new or old)["relation"] != "corrects":
            raise SystemExit("%s: only a corrects link says whether it counts" % i)
        if not new:
            out.append((i, v, {"stand": "stands", "wait": "waits for a person", "withdraw": "is taken back"}[v["do"]], None))
        elif store.bytes.get(new["id"], encoded(new)) != encoded(new):
            raise SystemExit("%s: mended, it would be %s, which is already in the store and says something else" % (i, new["id"]))
        else:
            there = new["id"] in store.bytes
            out.append((i, v, "is taken back, and %s %s beside it" % (new["id"], "is" if there else "is written"), None if there else new))
    return out


def said(v, by, old):
    """A decision as the log keeps it: what was decided, by whom, and the digest of the link it is about."""
    return {"do": v["do"], "by": v.get("settled_by") or by, "record": digest(old), **({"now": links.record(as_tie(v))["id"]} if v["do"] == "mend" else {}),
            **({"counts": v["counts"]} if "counts" in v else {})}


def logged(d):
    """The last decision the run's log holds for each link."""
    out, f = {}, d / "attempts.jsonl"
    for line in f.read_text(encoding="utf-8").splitlines() if f.exists() else []:
        e = json.loads(line)
        if e.get("event") == "decision" and "do" in e.get("decision", {}):
            out[e["row"]] = e["decision"]
    return out


def run(name, write):
    d = HERE / "runs" / name
    p = json.loads((d / "plan.json").read_text(encoding="utf-8"))
    x, folder = read(d), folder_of(p)
    store = Store(folder / "store")
    todo = plan(x, store)
    lost = [i for i, v, what, new in todo if "NOT IN THE STORE" in what]
    count = collections.Counter(v["do"] for i, v, what, new in todo)
    print("%s, %s: %s" % (name, folder.relative_to(HERE.parent) if folder.is_relative_to(HERE.parent) else folder,
                          ", ".join("%s %d" % (k, count[k]) for k in DO if count[k])))
    for i, v, what, new in todo:
        if new or "NOT IN THE STORE" in what:
            print("  %s %s" % (i, what))
    if lost:
        raise SystemExit("nothing is written: %s" % ", ".join(lost))
    before, events = logged(d), []
    for i, v, what, new in todo:
        now = said(v, x["by"], encoded(links.record(as_tie(v))) if v["do"] == "add" else store.bytes[i])
        if before.get(i) != now:
            events.append({"event": "decision", "row": i, "decision": now})
    n = sum(bool(new) for i, v, what, new in todo)
    if not write:
        print("  %d links to write, %d decisions to log. Nothing is written" % (n, len(events)))
        return 0
    with tempfile.TemporaryDirectory() as t:
        for i, v, what, new in todo:
            if new:
                (Path(t) / (new["id"] + ".json")).write_bytes(encoded(new))
        store = store.add(t)
    bad = store.check()
    at = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    if events:
        with (d / "attempts.jsonl").open("a", encoding="utf-8") as f:
            f.write("".join(json.dumps({"at": at, **e}, ensure_ascii=False) + "\n" for e in events))
    print("  %d links written, %d decisions logged. The store has %d records, %d rows ready to sign, %d waiting%s" % (
        n, len(events), len(store.bytes), len(store.rows), len(store.waiting), "".join("\n  WRONG " + b for b in bad)))
    return 1 if bad else 0


def decisions(folder):
    """What was decided about the links of one store, from every run on it: {link id: decision}."""
    out, here = {}, Path(folder).resolve()
    for f in sorted((HERE / "runs").glob("*/decided.json")):
        if folder_of(json.loads((f.parent / "plan.json").read_text(encoding="utf-8"))).resolve() == here:
            out.update(json.loads(f.read_text(encoding="utf-8")).get("links", {}))
    return out


def taken(folder):
    """The links of a store that a decision took back: {link id: decision}. Their files are still in the store."""
    return {i: v for i, v in decisions(folder).items() if v.get("do") in ("mend", "withdraw")}


def against(folder):
    """{record: [(link, how it was read)]} for the links that count against it, the corrects left out as historical
    context, and the links left out because a decision took them back."""
    recs, done = Store(Path(folder) / "store").records, decisions(folder)
    made = {links.record(as_tie(v))["id"]: v for v in done.values() if v.get("do") == "mend"}
    out, context, back = collections.defaultdict(list), [], []
    for i, r in sorted(recs.items()):
        if r.get("type") != "link" or r["relation"] not in AGAINST:
            continue
        x = done.get(i) or made.get(i) or {}
        if i in done and x["do"] in ("mend", "withdraw"):
            back.append(r)
        elif r["relation"] == "corrects" and x.get("counts") is False:
            context.append(r)
        else:
            out[r["to"].get("record", "")].append((r, how(x)))
    return out, context, back


def order(folder):
    """{link id: the statement its reason calls "A"}. A link keeps from, to and a reason. The reason names the two statements A and
    B, as the readers were shown them, and the record does not keep which was which. The run that wrote the link does, in its
    ties.json. A link is listed here only where a tie of a run on this store makes that very link: the same id, the same reason."""
    recs, here, out = Store(Path(folder) / "store").records, Path(folder).resolve(), {}
    for f in sorted((HERE / "runs").glob("*/ties.json")):
        p = json.loads((f.parent / "plan.json").read_text(encoding="utf-8"))
        if "folder" not in p or folder_of(p).resolve() != here:
            continue
        for x in json.loads(f.read_text(encoding="utf-8")):
            if x.get("tied") and x.get("way") in ("a_to_b", "b_to_a") and x.get("relation") in links.RELATIONS:
                i = links.record(x)["id"]
                if recs.get(i, {}).get("because") == x["because"]:
                    out[i] = x["a"]
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="what", required=True)
    for w in ("check", "apply"):
        sub.add_parser(w).add_argument("names", nargs="+")
    sub.add_parser("against").add_argument("folders", nargs="+")
    a = ap.parse_args(argv)
    if a.what == "against":
        for f in a.folders:
            out, context, back = against(f)
            n = collections.Counter(r["relation"] for v in out.values() for r, how in v)
            print("%s: %d records have a link that counts against them: %d contradicts, %d corrects" % (f, len(out), n["contradicts"], n["corrects"]))
            print("  left out: %d corrects that are historical context, and %d links that a decision took back" % (len(context), len(back)))
            for to, v in sorted(out.items()):
                print("  %s" % to)
                for r, how in v:
                    print("    %s by %s: %s" % (r["relation"], r["from"].get("record", ""), how))
        return 0
    return max(run(n, a.what == "apply") for n in a.names)


if __name__ == "__main__":
    sys.exit(main())
