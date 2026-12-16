#!/usr/bin/env python3
"""List the evidence in CIRISLock and the experiments it belongs to. Code only: no model reads or writes anything.

    python3 collect.py [PATH TO CIRISLock]

evidence.tsv      every version of every file on the main branch, by digest, and the commit that brought it
experiments.json  one for each reader of each version: what it read, what it ran, what it counted, what was done about it
findings.tsv      every finding, in the report's own words, with its line

A count that the report states and this file can't reproduce is printed, never smoothed over.
"""
import csv, hashlib, json, re, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ARGS = [a for a in sys.argv[1:] if a != "--pulls"]
REPO = Path(ARGS[0]) if ARGS else Path.home() / "CIRISLock"
MAIN = "origin/main"


def git(*a, raw=False):
    out = subprocess.run(["git", "-C", str(REPO), *a], capture_output=True, check=True).stdout
    return out if raw else out.decode("utf-8")


HEAD = git("rev-parse", MAIN).strip()
KINDS = [(r"^reports/.*REPORT_\d+\.md$", "report"), (r"^reports/", "reader's test"), (r"^history/.*\.md$", "old page"),
         (r"^history/", "old reference"), (r"^lean/(Lock|Link)\.lean$", "proof"), (r"^(README|LINK|INTEGRATION|HANDOFF)\.md$", "page"),
         (r"^ciris(lock|link)\.rs$", "reference"), (r"^design/", "design"), (r"^ietf/", "draft"), (r"^\.github/", "check")]


def evidence():
    rows, seen, when = [], set(), {}
    log = git("log", "--reverse", "--topo-order", "--raw", "--no-abbrev", "--no-renames", "--format=@%H %cI", MAIN)
    now = {}
    for line in git("ls-tree", "-r", MAIN).splitlines():
        meta, path = line.split("\t")
        now[path] = meta.split()[2]
    for line in log.splitlines():
        if line.startswith("@"):
            commit, date = line[1:].split()
        elif line.startswith(":"):
            meta, path = line.split("\t")
            blob = meta.split()[3]
            if set(blob) == {"0"} or (path, blob) in seen:
                continue
            seen.add((path, blob))
            data = git("cat-file", "blob", blob, raw=True)
            kind = next((k for r, k in KINDS if re.search(r, path)), "other")
            rows.append([hashlib.sha256(data).hexdigest(), kind, path, commit, date, len(data), "yes" if now.get(path) == blob else "no"])
    return rows


def changes():
    """Every file added, changed or removed, commit by commit: when, what, which, and the commit's own words."""
    log = git("log", "--reverse", "--topo-order", "--raw", "--no-abbrev", "--no-renames", "--format=@%H\t%cI\t%s", MAIN)
    out, did = [], {"A": "added", "M": "changed", "D": "removed", "T": "changed"}
    for line in log.splitlines():
        if line.startswith("@"):
            commit, date, words = line[1:].split("\t", 2)
        elif line.startswith(":"):
            meta, path = line.split("\t")
            f = meta.split()
            data = "" if f[4] == "D" else hashlib.sha256(git("cat-file", "blob", f[3], raw=True)).hexdigest()
            out.append([date, did[f[4][0]], path, data, commit, words])
    return out


def pulls():
    """Every pull request, from GitHub. Needs the network."""
    got = json.loads(subprocess.run(["gh", "pr", "list", "-R", "CIRISAI/CIRISLock", "-s", "all", "-L", "1000", "--json",
                                     "number,title,createdAt,mergedAt,closedAt"], capture_output=True, text=True, check=True).stdout)
    return [[p["number"], p["createdAt"], p["mergedAt"] or "", p["closedAt"] or "", p["title"]] for p in sorted(got, key=lambda p: p["number"])]


WORDS = {"B": "break", "F": "fault", "O": "overstated", "G": "gap", "D": "doc"}
LABEL = re.compile(r"^(?:#{2,4} |- |\| )?(?:\*\*)?((?:BREAK|FAULT|OVERSTATED|GAP|DOC)-\d+|[BFOGDCM]0?\d{1,2})\b(?!:? genuine)(.*)$")


def findings(text, first, style):
    """Every labelled finding in one reader's text: (label, kind, line, words)."""
    out, seen = [], set()
    for n, line in enumerate(text.split("\n"), first):
        if style == "numbers":
            m = re.match(r"^### (\d+)\. (.*)$", line)
            if m:
                out.append((m.group(1), m.group(2).split(":")[0].lower() if ":" in m.group(2) else "wording", n, m.group(2)))
            continue
        m = LABEL.match(line)
        if not m or m.group(1) in seen:
            continue
        tail = m.group(2)
        if not re.match(r"^(\.|:|\*\*|,| ?\(|\)| ?—| -| (BREAK|FAULT|OVERSTATED|GAP|DOC)\b)", tail):
            continue
        w = re.search(r"\b(BREAK|FAULT|OVERSTATED|GAP|DOC)\b", (m.group(1) + " " + tail)[:60])
        kind = w.group(1).lower() if w else WORDS.get(m.group(1)[0], "state machine")
        seen.add(m.group(1))
        out.append((m.group(1), kind, n, line.strip("#-*| ").replace("**", "")))
    return out


def declared(text):
    t = re.sub(r"\s+", " ", text)
    m = re.search(r"BREAK (\d+), FAULT (\d+), OVERSTATED (\d+), GAP (\d+), DOC (\d+)", t)
    if m:
        return dict(zip(("break", "fault", "overstated", "gap", "doc"), map(int, m.groups())))
    m = re.search(r"\*\*Counts:\*\* (\d+) breaks?, (\d+) faults?, (\d+) overstated", t)
    if m:
        return dict(zip(("break", "fault", "overstated"), map(int, m.groups())))
    m = re.search(r"Counts: break (\d+), overstated (\d+), gap (\d+)", t)
    return dict(zip(("break", "overstated", "gap"), map(int, m.groups()))) if m else None


def answers(text):
    m = re.search(r"\n#+ (What version (\d+) did)\n(.*)$", text, re.S)
    if not m:
        return None, []
    rows = [[c.strip() for c in x.strip().strip("|").split(" | ")] for x in m.group(3).split("\n") if re.match(r"^\| *\**[A-Z]", x)]
    return int(m.group(2)), [{"finding": r[0], "about": r[1] if len(r) > 2 else None, "done": " | ".join(r[2:]) if len(r) > 2 else r[-1]} for r in rows]


# Link version 6 was never reviewed, so its reports and versions part company after the fifth.
LOCK_OF_LINK = {1: 4, 2: 5, 3: 6, 4: 7, 5: 8, 7: 9, 8: 10, 9: 11, 10: 12, 11: 13, 12: 14, 13: 15}


def old(part, v):
    broken = {("lock", 1), ("lock", 2), ("link", 1)}
    return "history/ciris%s_v%d%s.rs" % (part, v, "_broken" if (part, v) in broken else "") if (part, v) != ("link", 13) else "cirislink.rs"


def experiments(ev):
    paths = {r[2]: r for r in ev if r[6] == "yes"}
    out, flat, odd = [], [], []
    for part, name, last in (("lock", "ATTACK", 15), ("link", "LINK", 12)):
        for i in range(1, last + 1):
            f = "reports/%s_REPORT_%d.md" % (name, i)
            text = git("show", MAIN + ":" + f)
            v = i if part == "lock" or i < 6 else i + 1
            body = re.split(r"\n#+ What version \d+ did\n", text)[0]
            to, done = answers(text)
            if part == "link":
                cut = [m.start() for m in re.finditer(r"^#+ (Part \d|The claims and|The state machine and).*$", body, re.M)]
                if len(cut) != 2:
                    odd.append("%s: expected two readers, found %d" % (f, len(cut)))
                cut.append(len(body))
                intro = body[:cut[0]]
                parts = [(r, body[cut[k]:cut[k + 1]], body[:cut[k]].count("\n") + 1) for k, r in enumerate(("claims", "machine"))]
            else:
                intro, parts = body, [("only", body, 1)]
            for k, (reader, piece, first) in enumerate(parts):
                say = declared(piece if part == "lock" else intro.split("- State machine")[k] if "- State machine" in intro else piece)
                got = findings(piece, first, "numbers" if part == "lock" and i < 4 else "labels")
                count = {}
                for _, kind, _, _ in got:
                    count[kind] = count.get(kind, 0) + 1
                if say and any(count.get(w, 0) != n for w, n in say.items()):
                    odd.append("%s %s: report says %s, labels found %s" % (f, reader, say, count))
                stem = ("attack%d_" if part == "lock" else "link%d_") % i
                mine = [p for p in paths if p.startswith("reports/" + stem) and (part == "lock" or reader in p or i == 1)]
                if part == "link" and i == 1:
                    mine = ["reports/link1_attack.rs" if reader == "claims" else "reports/link1_directed.rs"]
                eid = "%s.v%d.%s" % (part, v, "review%d" % i if part == "lock" else "read%d_%s" % (i, reader))
                outside = "another maker's model" in intro
                out.append({
                    "id": eid, "asked": "does %s version %d hold under a hostile read" % (part, v), "report": f,
                    "report_sha256": paths[f][0], "object": old(part, v), "object_sha256": paths[old(part, v)][0],
                    "beside": old("lock", LOCK_OF_LINK[v]) if part == "link" else None,
                    "date": paths[f][4], "commit": paths[f][3],
                    "reader": "OpenAI GPT-6.3 Astra" if outside else {"missing": "the report doesn't name the reader"},
                    "blind": bool(re.search(r"\b[Bb]lind\b", intro)) or outside, "declined_to_attack": "declined to attack" in intro,
                    "expected": {"missing": "no prediction was written down before the read"},
                    "tests": sorted(mine), "declared": say, "found": count, "verdict": " ".join(
                        (re.search(r"^(?:## )?Verdict: .*?(?=\n\n|\n## )", intro, re.M | re.S) or re.match("", "")).group(0).split()),
                    "answered_by": to or ({"missing": "the report has no list of answers"}), "answers": done if reader in ("only", "claims") else []})
                flat += [[eid, a, b, f, c, d] for a, b, c, d in got]
    return out, flat, odd


def save(name, head, rows):
    with (HERE / name).open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(head)
        w.writerows(rows)


if __name__ == "__main__":
    ev = evidence()
    ex, flat, odd = experiments(ev)
    save("evidence.tsv", ["sha256", "kind", "path", "commit", "date", "bytes", "on_main_now"], ev)
    save("changes.tsv", ["date", "what", "path", "sha256", "commit", "words"], changes())
    if "--pulls" in sys.argv:
        save("pulls.tsv", ["number", "opened", "merged", "closed", "title"], pulls())
    save("findings.tsv", ["experiment", "label", "kind", "report", "line", "words"], flat)
    (HERE / "experiments.json").write_text(json.dumps({"repo": "CIRISAI/CIRISLock", "commit": HEAD, "experiments": ex}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    kinds = {}
    for r in ev:
        kinds[r[1]] = kinds.get(r[1], 0) + 1
    print("at", HEAD[:12], "| evidence", len(ev), kinds)
    print("experiments", len(ex), "| findings", len(flat))
    used = {t for e in ex for t in e["tests"]}
    for r in ev:
        if r[1] == "reader's test" and r[6] == "yes" and r[2] not in used:
            odd.append("no experiment uses " + r[2])
    print("\n".join("CHECK  " + x for x in odd) or "every stated count matches")
