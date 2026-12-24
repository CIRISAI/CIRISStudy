"""Counts what this repository's stores hold of two pieces of work that outside pages name. Code only.

    python3 -I in_use.py REPOSITORY [--holon GITDIR TAG_OBJECT] [--ratchet GITDIR COMMIT BRANCH_COMMIT]

REPOSITORY is a checkout of CIRISStudy with its whole history. GITDIR is a git directory of CIRISHolon or of
RATCHET: with one, the count is also made against that repository's own objects. Nothing of them is run.
What it prints has no date and no path of the machine, so a second run over the same commits prints the same bytes.
"""
import collections
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

PAPER = "paper.clean."
RUN = "claims_registry.m4_battery.review_v3.0.3_g5"
SKETCH = "cirisai-2026-12-09-four-case-v3-0-3-stable-g5"


def git(where, *a):
    return subprocess.run(["git", "-C", str(where), *a], check=True, capture_output=True).stdout


def lines(p):
    return [json.loads(x) for x in Path(p).read_text(encoding="utf-8").splitlines() if x]


def counted(c):
    return ", ".join("%s %d" % (k, c[k]) for k in sorted(c)) or "none"


def first_added(where, commit, path):
    out = git(where, "log", "--diff-filter=A", "--format=%cs", commit, "--", path).decode().split()
    return out[-1] if out else "never"


def paper(repo, holon):
    store = repo / "fields/nature/holon-forward/store"
    here = {p.stem: p.read_bytes() for p in sorted((store / "records").glob(PAPER + "*.json"))}
    kinds = collections.Counter(json.loads(b)["type"] for b in here.values())
    rows = [r for r in lines(store / "rows.jsonl") if r["payload"]["record"].startswith(PAPER)]
    waits = [w for w in lines(store / "waiting.jsonl") if w["record"].startswith(PAPER)]
    source = json.loads((repo / "fields/nature/holon-forward/source.json").read_text(encoding="utf-8"))
    print("1. The paper \"One walk\": CIRISHolon's folder study/forward/paper.clean\n")
    print("   In fields/nature/holon-forward, copied from %s:" % source["repo"])
    print("   records whose id begins %s  %d (%s)" % (PAPER, len(here), counted(kinds)))
    print("   rows for them: %d; with score 1000000: %d; waiting: %d"
          % (len(rows), sum(r["payload"]["score"] == 1000000 for r in rows), len(waits)))
    if not holon:
        print("   CIRISHolon's own objects were not given: nothing was compared with them.\n")
        return
    where, tag = holon
    commit = git(where, "rev-parse", tag + "^{commit}").decode().strip()
    head = git(where, "cat-file", "-p", tag).decode().split("\n\n", 1)
    name = [x.split(" ", 1)[1] for x in head[0].splitlines() if x.startswith("tag ")]
    print("\n   In CIRISHolon's own objects, at the tag %s:" % (name[0] if name else "(a commit, no tag object)"))
    print("   tag object %s, commit %s" % (tag, commit))
    if name:
        print("   the tag's message: %s" % head[1].strip().splitlines()[0])
    folder = "study/forward/paper.clean/records/"
    there = {}
    for entry in git(where, "ls-tree", "-r", "-z", commit, folder).split(b"\0"):
        if entry:
            meta, path = entry.split(b"\t", 1)
            if path.endswith(b".json"):
                there[path.decode()] = git(where, "cat-file", "blob", meta.split()[2].decode())
    ids = {json.loads(b)["id"]: b for b in there.values() if json.loads(b).get("spec") == "ciris/study/0"}
    same = sum(here.get(i) == b for i, b in ids.items())
    print("   files under %s  %d; records of ciris/study/0 among them: %d" % (folder, len(there), len(ids)))
    print("   of those, held in this repository's store under the same id with the same bytes: %d" % same)
    print("   records of this store's %d that the tag does not hold: %d" % (len(here), len(set(here) - set(ids))))
    process = git(where, "show", commit + ":PROCESS.md").decode()
    said = re.split(r"(?<=\.)\s+", " ".join(process.split("\n\n")[1].split()))
    print("   PROCESS.md there, first added %s, says in its first paragraph:" % first_added(where, commit, "PROCESS.md"))
    for s in said:
        print("     %s" % s)
    print("   first added: study/forward/paper.clean %s; papers/one_walk/one_walk.tex %s"
          % (first_added(where, commit, "study/forward/paper.clean"),
             first_added(where, commit, "papers/one_walk/one_walk.tex")))
    tex = git(where, "show", commit + ":papers/one_walk/one_walk.tex").decode()
    part = tex[tex.index("Appendix P. Preregistration"):tex.index("Appendix D. Dependencies")]
    frozen = [m[1].strip() for m in re.findall(r"\\path\{([^}]+)\} & .*? & ([^&]+?) & [^&]+? & .*? \\\\ \\addlinespace",
                                               part, flags=re.S)]
    days = collections.Counter(d if re.fullmatch(r"\d{4}-\d\d-\d\d", d) else "no date: " + d for d in frozen)
    first = first_commit(repo)
    print("   the paper's Appendix P lists %d registrations. Frozen, by day:" % len(frozen))
    print("     %s" % counted(days))
    if first:
        dated = [d for d in frozen if re.fullmatch(r"\d{4}-\d\d-\d\d", d)]
        print("     before this repository's first commit (%s): %d; on or after it: %d; with no date: %d"
              % (first, sum(d < first for d in dated), sum(d >= first for d in dated), len(frozen) - len(dated)))
    print()


def first_commit(repo):
    if git(repo, "rev-parse", "--is-shallow-repository").decode().strip() == "true":
        return None
    roots = git(repo, "rev-list", "--max-parents=0", "HEAD").decode().split()
    return min(git(repo, "log", "-1", "--format=%cs", r).decode().strip() for r in roots)


def run(repo, ratchet):
    field = repo / "fields/conduct/ratchet"
    listed = json.loads((field / "experiments.json").read_text(encoding="utf-8"))
    recs = {p.stem: json.loads(p.read_bytes()) for p in sorted((field / "store/records").glob("*.json"))}
    e = [x for x in listed["experiments"] if x["id"] == RUN][0]
    print("2. The run for market 4: RATCHET's experiments/claims_registry/m4_battery/review-v3.0.3-g5\n")
    print("   In fields/conduct/ratchet, listed from %s at %s:" % (listed["repo"], listed["commit"]))
    print("   experiment %s" % e["id"])
    print("   its report %s" % e["report"])
    print("     sha-256 %s, first on record %s" % (e["report_sha256"], e["first_on_record"]))
    for p in e["expected"]:
        print("   its plan %s" % p["plan"])
        print("     first on record %s, last changed %s, before the report: %s"
              % (p["first_on_record"], p["last_changed"], "yes" if p["before_the_report"] else "no"))
    mine = sorted(i for i, r in recs.items() if r["type"] == "statement" and i.startswith(RUN + "."))
    cmp_ = sorted((r for r in recs.values() if r["type"] == "comparison" and r["statement"]["record"] in mine),
                  key=lambda r: r["id"])
    print("   statements written from the report: %d" % len(mine))
    print("   comparisons of those statements with a rule of a plan: %d" % len(cmp_))
    print("     sealed: %s" % counted(collections.Counter(c["sealed"] for c in cmp_)))
    print("     match: %s" % counted(collections.Counter(c.get("match", "none") for c in cmp_)))
    for c in cmp_:
        print("     %-7s %s (%s)" % (c.get("match", "none"), c["clause"], c["stake"]["at"].split(",")[0].rsplit("/", 1)[-1]))
    for i in ("s0", "s1_2", "s2_3", "s5"):
        r = recs[RUN + "." + i]
        print("   statement %s (%s, %s) says:" % (i, r["kind"], r.get("strength", "no strength")))
        print("     %s" % r["says"])
    battery = "claims_registry.m4_battery."
    named = collections.Counter()
    for i, r in recs.items():
        ends = [i] + [x for x in re.findall(r'"record": "([^"]+)"', json.dumps(r))]
        if any(x.startswith(battery) for x in ends):
            named[r["type"]] += 1
    print("   records of that store whose id, or a record they name, begins %s" % battery)
    print("     %s" % counted(named))
    first = first_commit(repo)
    print("   this repository's first commit: %s" % (first or "not read: this checkout's history is cut short"))
    if not ratchet:
        print("   RATCHET's own objects were not given: nothing was compared with them.\n")
        return
    where, commit, branch = ratchet
    report = git(where, "show", "%s:%s" % (listed["commit"], e["report"]))
    print("\n   In RATCHET's own objects:")
    print("   the report at %s has the sha-256 the store gives: %s"
          % (listed["commit"][:8], "yes" if hashlib.sha256(report).hexdigest() == e["report_sha256"] else "no"))
    text = " ".join(report.decode().split())
    at = text.index(SKETCH)
    print("   it names %s in the words:" % SKETCH)
    print("     %s" % text[text.rindex(". ", 0, at) + 2:text.index(". ", at) + 1])
    print("   at %s:" % commit)
    process = git(where, "show", commit + ":PROCESS.md").decode().split("\n\n")
    print("   PROCESS.md, first added %s, says in its first two paragraphs:" % first_added(where, commit, "PROCESS.md"))
    for para in process[1:3]:
        for s in re.split(r"(?<=\.)\s+", " ".join(para.split())):
            print("     %s" % s)
    print("   records of ciris/study/0 under study/forward: %d" % forward_records(where, commit))
    print("   at %s, a branch that has that commit and %d more:"
          % (branch, int(git(where, "rev-list", "--count", "%s..%s" % (commit, branch)))))
    print("   commits of %s that the branch lacks: %d"
          % (commit[:8], int(git(where, "rev-list", "--count", "%s..%s" % (branch, commit)))))
    for line in git(where, "log", "--reverse", "--format=%cs %s", "%s..%s" % (commit, branch)).decode().splitlines():
        print("     %s" % line)
    print("   files those commits change: %s"
          % ", ".join(git(where, "diff", "--name-only", commit, branch).decode().split()))
    stone = git(where, "show", branch + ":study/milestones/REASONING_TIER.md").decode().split("\n\n")
    print("   study/milestones/REASONING_TIER.md there begins:")
    print("     %s" % stone[0].lstrip("# ").strip())
    for s in re.split(r"(?<=\.)\s+", " ".join(stone[1].split())):
        if s.startswith(("DRAFT", "It defines", "It stakes")):
            print("     %s" % s)
    print("   records of ciris/study/0 under study/forward: %d" % forward_records(where, branch))
    print()


def forward_records(where, commit):
    found = 0
    for entry in git(where, "ls-tree", "-r", "-z", commit, "study/forward/").split(b"\0"):
        if entry and entry.split(b"\t", 1)[1].endswith(b".json"):
            blob = git(where, "cat-file", "blob", entry.split(b"\t", 1)[0].split()[2].decode())
            try:
                found += json.loads(blob).get("spec") == "ciris/study/0"
            except (ValueError, AttributeError):
                pass
    return found


def main():
    a = sys.argv[1:]
    if not a:
        sys.exit(__doc__)
    repo, holon, ratchet = Path(a[0]), None, None
    if "--holon" in a:
        holon = (a[a.index("--holon") + 1], a[a.index("--holon") + 2])
    if "--ratchet" in a:
        ratchet = tuple(a[a.index("--ratchet") + 1:a.index("--ratchet") + 4])
    print("What this repository's stores hold of two pieces of work that outside pages name. Counted by code.")
    print("This repository at %s.\n" % git(repo, "rev-parse", "HEAD").decode().strip())
    paper(repo, holon)
    run(repo, ratchet)


if __name__ == "__main__":
    main()
