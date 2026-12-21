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
there, and can find a word that means something else. Those five become checks when a stake carries a stake block (one line
each: `task:`, `rule.NAME.answers:`, `expected:`, `chance.ANSWER:`, `runs:`, `rerun:`, `frozen at:`; CIRISHolon's
`conformance/omega/DE_NU1_STAKE.md`, lines 33 to 71, is an example) and a report names each rule's answer in the stake's
answer words. Until then a "yes" by pattern says where to look, and a "no" says what to add.

Where a plan has a stake block, three of the five are read from it, and the patterns are not used for them:

    2 serves     the block's `task:` line
    3 rules      every rule lists two answers or more, has an expected answer, and has a chance for each answer or the reason there
                 is none ("missing: ..."), and the block says how many runs
    4 answer     the report has a line `rule.NAME: ANSWER` for every rule, and each such answer is one the stake lists

The block's `rerun:` line gives the command of 6. The full commit of 6 and the times of 7 are still looked for in the report by
pattern, and 1 is still read from history: a line `frozen at:` is a plan's own word and seals nothing. Two forms of the block
are read, because CIRISHolon's stakes use two. Of its 11 stakes with `rule.NAME.answers:` lines at 0aa4577b, 2 give `expected:`
and 1 gives `chance.ANSWER:` as above, and 9 give them for each rule, as `rule.NAME.expected:` (8 with `rule.NAME.chance:`, one
of them once for every rule, as `rule.*.chance:`). None of the 289 runs listed from CIRISHolon at fd430a56 has a block.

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
BLOCK = "from its block"


WORD = r"[A-Z][A-Z0-9]*(?:[-_][A-Z0-9]+)*"            # an answer's word, as a stake block writes it: CONTENT-DIFFERS


def block(text):
    """A plan's stake block: the "key: value" lines of the first fenced block that names a task and a rule's answers. None where
    the plan has none."""
    for m in re.finditer(r"(?ms)^```[^\n]*\n(.*?)^```", text):
        d = collections.OrderedDict()
        for line in m.group(1).splitlines():
            k, sep, v = line.partition(":")
            if sep and re.fullmatch(r"[A-Za-z][\w .*-]{0,60}", k):
                d.setdefault(k.strip(), v.strip())
        if d.get("task") and any(re.fullmatch(r"rule\..+\.answers", k) for k in d):
            return d
    return None


def by_block(b, report):
    """What a stake block settles, with its report: {thing: (yes or no, what was found or what is lacking)} for serves, rules and
    answer."""
    rules = collections.OrderedDict()
    for k, v in b.items():
        m = re.fullmatch(r"rule\.(.+)\.answers", k)
        if m:
            rules[m.group(1)] = [w.group(0) for w in (re.match(WORD, x.strip()) for x in v.split("|")) if w]

    def chance(n, a):
        return bool(b.get("rule.%s.chance" % n) or b.get("rule.*.chance") or b.get("chance." + a)
                    or any(v for k, v in b.items() if k.startswith("chance.") and k.endswith("*") and a.startswith(k[7:-1])))
    lacks = [x for x in (
        "fewer than two answers for: " + ", ".join(n for n, a in rules.items() if len(a) < 2) if any(len(a) < 2 for a in rules.values()) else "",
        "no expected answer for: " + ", ".join(n for n in rules if not b.get("rule.%s.expected" % n)) if not b.get("expected") and any(not b.get("rule.%s.expected" % n) for n in rules) else "",
        "no chance for: " + ", ".join(a for n, ans in rules.items() for a in ans if not chance(n, a)) if any(not chance(n, a) for n, ans in rules.items() for a in ans) else "",
        "no runs" if not b.get("runs") else "") if x]
    said = collections.defaultdict(list)
    for m in re.finditer(r"(?m)^(?:rule|answer)\.([^:\s]+):[ \t]*(\S*)", report):
        for n in rules:
            if m.group(1) == n or m.group(1).startswith(n + "."):
                said[n].append(m.group(2).rstrip(".,;"))
    none = [n for n in rules if not said[n]]
    odd = ["%s: %s" % (n, w) for n in rules for w in said[n] if w not in rules[n]]
    return {"serves": (True, "task: " + b["task"][:80]),
            "rules": (not lacks, "; ".join(lacks) or "%d rules with %d answers, each with a chance or the reason there is none; runs: %s" % (
                len(rules), sum(map(len, rules.values())), b["runs"][:40])),
            "answer": (not none and not odd, "; ".join(x for x in ("no answer named for: " + ", ".join(none) if none else "",
                                                                    "an answer the stake does not list: " + ", ".join(odd) if odd else "") if x)
                       or "; ".join("%s: %s" % (n, ", ".join(sorted(set(said[n])))) for n in rules)[:200])}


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
        report = h.now(e["report"], e["report_sha256"])
        first = h.first(e["report"])
        plans = e["expected"] if isinstance(e["expected"], list) else []
        text = "\n".join(h.now(p["plan"], p["sha256"]) for p in plans)
        if not plans:
            out["sealed"] = (False, "no plan was found for it")
        else:
            late = [p["plan"] for p in plans if not h.under(first, p["plan"])]
            crowd = [p["plan"] for p in plans if any(re.search(r, x) for r in self.reports for x in self.with_it(h.first(p["plan"])))]
            out["sealed"] = (not late and not crowd, "; ".join(x for x in (
                "not in a commit the report's first was built on: " + ", ".join(late) if late else "",
                "first committed together with a report: " + ", ".join(crowd) if crowd else "") if x)
                or "%d plans, each committed before the report and with no report beside it" % len(plans))
        b = next((x for x in (block(h.now(p["plan"], p["sha256"])) for p in plans) if x), None)
        if b:                                              # the first plan that carries a stake block is read, and no pattern is
            for k, v in by_block(b, report).items():
                out[k] = v + (BLOCK,)
        else:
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
        full, cmd = re.search(r"\b[0-9a-f]{40}\b", report), "rerun: " + b["rerun"][:80] if b and b.get("rerun") else mark(self.pats["command"], report)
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
            print("%d %-8s %-3s  %-14s %s" % (n, k, "yes" if got[k][0] else "no", got[k][2] if len(got[k]) > 2 else HOW.get(k, "by pattern"), got[k][1]))
        lacks = [k for k in SEVEN if not got[k][0]]
        print("%s: %s" % (e["id"], "has all seven" if not lacks else "lacks " + ", ".join(lacks)))
        return 1 if lacks else 0
    rows, c = [], collections.Counter()
    for e in ex:
        got = b.check(e)
        have = [k for k in SEVEN if got[k][0]]
        c.update(have)
        c["all seven"] += len(have) == 7
        c["block"] += any(len(v) > 2 for v in got.values())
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
    print("%5d  have a stake block, and are read from it" % c["block"])
    print("how many of the seven a run has: " + ", ".join("%d: %d" % (n, c[n]) for n in range(8)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
