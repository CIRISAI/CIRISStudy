#!/usr/bin/env python3
"""Say whether an experiment can be banked the day it ends: seven things, each looked for by code.

    bank.py FOLDER          every run gather.py listed: bank.tsv, and how many have each of the seven
    bank.py FOLDER ID       one experiment: what it has and what it lacks, and where each was found. Ends with 1 if it lacks one

FOLDER is a source's folder under fields/, with what gather.py listed. Nothing is asked of a model, and nothing is paid for.

The seven, and how sure code can be of each:

    1 sealed     from history   every plan is in a commit the report's first was built on, on any pushed branch, and came with no report
    2 serves     by pattern     a plan names the task or campaign it serves, in a way source.json gives under "bank"
    3 rules      by pattern     the plans list the answers, give a chance, and say how many runs
    4 answer     by pattern     the report says which answer came, in a word such as PASS or FALSIFIED
    5 numbers    by tracing     every number looked for in the report was found in a kept file, and each such file is named by its digest
    6 rerun      by pattern     the report gives a full commit and a command
    7 times      by pattern     the report gives two times of day or more

"From history" and "by tracing" are checks. "By pattern" finds a mark, and a mark is not a reading: a pattern can miss what is
there, and can find a word that means something else. Those five become checks when a stake and a report carry these things
in a form code can read. That form is not chosen yet. Until then a "yes" by pattern says where to look, and a "no" says what
to add.

A repository says how its own records put these things in source.json, under "bank": lists of patterns named serves, answers,
chance, runs, answer and command. What is left out falls back to the patterns below, except "serves", which has none.
"""
import collections, csv, json, re, subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stakes import History
from trace import LUCK

N = r"(?:\d+|one|two|three|four|five|six|seven|eight|nine|ten|twelve|twenty)"
PATTERNS = {
    "answers": [r"(?im)^#{1,4}\s.*\b(?:answers?|outcomes?|verdicts?|predictions?|gates?|kill|falsif\w*|what (?:would|will) count)\b"],
    "chance": [r"(?i)\b(?:chance|probabilit(?:y|ies)|prior|credence|odds)\b[^.\n]{0,60}?(?:\b0?\.\d+|\b\d+\s?%)",
               r"(?i)(?:\b0?\.\d+|\b\d+\s?%)[^.\n]{0,40}\b(?:chance|probabilit(?:y|ies)|prior|credence)\b"],
    "runs": [r"(?i)\b%s\s+(?:independent\s+|fresh\s+)?(?:runs?|seeds?|repeats?|replicates?|trials?)\b" % N],
    "answer": [r"\b(?:PASS(?:ED|ES)?|FAIL(?:ED|S)?|MET|MISSED|FALSIFIED|CONFIRMED|REFUTED|VOID|KILLED|HOLDS|SURVIVES?)\b", r"(?im)^\W*verdict\b"],
    "command": [r"(?m)^\s*(?:\$\s+)?(?:cargo|python3?|lake|bash|sh|make|uv|grace-sched)\s+\S+", r"`(?:cargo|python3?|lake|bash|sh|make|uv|grace-sched|\./)[^`\n]+`"],
}
TIME = r"\b\d{4}-\d\d-\d\d[T ]\d\d:\d\d|\b\d\d:\d\d(?::\d\d)?\s?(?:Z\b|UTC\b|[+-]\d\d:?\d\d\b)"
SEVEN = ["sealed", "serves", "rules", "answer", "numbers", "rerun", "times"]
HOW = {"sealed": "from history", "numbers": "by tracing"}


def mark(pats, text):
    """The first place one of the patterns is found: its line and its words."""
    for p in pats:
        m = re.search(p, text)
        if m:
            return "line %d: %s" % (text.count("\n", 0, m.start()) + 1, re.sub(r"\s+", " ", m.group(0)).strip()[:80])
    return ""


class Bank:
    def __init__(self, folder):
        self.h = History(folder)
        src = json.loads((folder / "source.json").read_text(encoding="utf-8"))
        self.pats = {**PATTERNS, "serves": [], **src.get("bank", {})}
        self.reports = src["report"] if isinstance(src["report"], list) else [src["report"]]
        files = [json.loads(x) for x in (folder / "store" / "files.jsonl").read_text(encoding="utf-8").splitlines()] if (folder / "store" / "files.jsonl").exists() else []
        self.digests = collections.defaultdict(set)
        for f in files:
            for at in [f] + f.get("also", []):
                if at.get("at"):
                    self.digests[at["at"]].add(f["digest"].split(":")[1])
        self.added = {}

    def with_it(self, commit):
        """The paths a commit changed."""
        if commit not in self.added:
            o = subprocess.run(["git", "-C", str(self.h.dir), "diff-tree", "--root", "--no-commit-id", "--name-only", "-r", "-m", commit], capture_output=True, text=True, check=True).stdout
            self.added[commit] = sorted(set(o.split("\n")) - {""})
        return self.added[commit]

    def check(self, e):
        """{thing: (yes or no, what was found or what is lacking)} for one experiment."""
        h, out = self.h, collections.OrderedDict()
        report = h.text(h.versions[e["report"]][-1])[0]
        first = h.first(e["report"])
        plans = e["expected"] if isinstance(e["expected"], list) else []
        text = "\n".join(h.text(h.versions[p["plan"]][-1])[0] for p in plans)
        if not plans:
            out["sealed"] = (False, "no plan was found for it")
        else:
            late = [p["plan"] for p in plans if not h.under(first, p["plan"])]
            crowd = [p["plan"] for p in plans if any(re.search(r, x) for r in self.reports for x in self.with_it(h.first(p["plan"])))]
            out["sealed"] = (not late and not crowd, "; ".join(x for x in (
                "not in a commit the report's first was built on: " + ", ".join(late) if late else "",
                "first committed together with a report: " + ", ".join(crowd) if crowd else "") if x)
                or "%d plans, each committed before the report and with no report beside it" % len(plans))
        got = {k: mark(self.pats[k], text) for k in ("serves", "answers", "chance", "runs")}
        out["serves"] = (bool(got["serves"]), got["serves"] or ("source.json does not say how a plan names its task" if not self.pats["serves"] else "no plan names a task or campaign"))
        lacks = [k for k in ("answers", "chance", "runs") if not got[k]]
        out["rules"] = (not lacks and bool(plans), "no mark of: " + ", ".join(lacks) if lacks else "; ".join(got[k] for k in ("answers", "chance", "runs")))
        a = mark(self.pats["answer"], report)
        out["answer"] = (bool(a), a or "no word for which answer came")
        t = e.get("traced")
        t = json.loads(t) if isinstance(t, str) else t
        if not t:
            out["numbers"] = (False, "its numbers were not traced")
        else:
            firm = [r for r in t["found"] if r["chance"] <= LUCK or r["shares"]]
            weak = len(t["found"]) - len(firm)
            kept = sorted({r["in"] for r in firm})
            unnamed = [p for p in kept if not self.digests.get(p) or not self.digests[p] & set(re.findall(r"\b[0-9a-f]{64}\b", report))]
            ok = not weak and not t["not_found"] and not unnamed
            out["numbers"] = (ok, "%d numbers looked for: %d found in a kept file, %d found weakly, %d not found; %d of the %d files they are in are not named by digest" % (
                len(t["found"]) + len(t["not_found"]), len(firm), weak, len(t["not_found"]), len(unnamed), len(kept)))
        full, cmd = re.search(r"\b[0-9a-f]{40}\b", report), mark(self.pats["command"], report)
        out["rerun"] = (bool(full and cmd), "; ".join(x for x in ("no full commit" if not full else "", "no command" if not cmd else "") if x) or "%s; %s" % (full.group(0)[:12], cmd))
        times = re.findall(TIME, report)
        out["times"] = (len(times) >= 2, "%d times of day" % len(times) + (": " + ", ".join(times[:2]) if times else ""))
        return out


def main(argv=None):
    a = sys.argv[1:] if argv is None else argv
    if len(a) not in (1, 2):
        print(__doc__)
        return 2
    folder = Path(a[0])
    b = Bank(folder)
    ex = b.h.listing["experiments"]
    if len(a) == 2:
        e = next((x for x in ex if x["id"] == a[1]), None)
        if not e:
            print("no experiment is called %s" % a[1])
            return 2
        got = b.check(e)
        for n, k in enumerate(SEVEN, 1):
            print("%d %-8s %-3s  %-13s %s" % (n, k, "yes" if got[k][0] else "no", HOW.get(k, "by pattern"), got[k][1]))
        lacks = [k for k in SEVEN if not got[k][0]]
        print("%s: %s" % (e["id"], "has all seven" if not lacks else "lacks " + ", ".join(lacks)))
        return 1 if lacks else 0
    rows, c = [], collections.Counter()
    for e in ex:
        got = b.check(e)
        have = [k for k in SEVEN if got[k][0]]
        c.update(have)
        c["all seven"] += len(have) == 7
        c[len(have)] += 1
        rows.append([e["id"], e["first_on_record"][:10], len(have)] + ["yes" if got[k][0] else "no" for k in SEVEN] + [got[k][1] for k in SEVEN])
    with (folder / "bank.tsv").open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["experiment", "first_on_record", "has"] + SEVEN + [k + "_found" for k in SEVEN])
        w.writerows(rows)
    print("at %s: %d runs" % (b.h.listing["commit"][:12], len(ex)))
    for n, k in enumerate(SEVEN, 1):
        print("%5d  %d %-8s %s" % (c[k], n, k, HOW.get(k, "by pattern")))
    print("%5d  all seven" % c["all seven"])
    print("how many of the seven a run has: " + ", ".join("%d: %d" % (n, c[n]) for n in range(8)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
