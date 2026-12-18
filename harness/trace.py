#!/usr/bin/env python3
"""Look for a report's numbers in the files kept with it. Code only: no model reads or writes anything.

    from trace import trace, words

    trace(report, text, paths, reports, body, cache, kept=())   what was found for one report, and the scripts that name the files it was found in
    words(e)                                           the same, as text for a model to read when somebody objects

A number is looked for when it has three figures or more, or is a whole number of four digits or more that isn't a year. A file's
number matches when it is the same, or rounds to it at the places the report gives. A number the report gives as a percent can also
match a share: 43.2% and 0.4321.

Some repositories keep the output of whole runs in one place, apart from the reports. Those files are passed as kept, and are looked
in last of all: a run kept apart was not kept for one report, so a match there has all of the run's numbers to be luck among.

A match says the number is in a file. It doesn't say the file's number means the same thing, and a number that isn't found may have
been worked out from others, or copied from a screen. Files that hold many numbers match by luck, so each match carries its chance: of
all the numbers of that size, written to those places, the share the files looked in would have matched.
"""
import json, re
from decimal import Decimal, InvalidOperation, ROUND_HALF_EVEN, ROUND_HALF_UP

TEXT = (".json", ".jsonl", ".csv", ".tsv", ".txt", ".log", ".stdout", ".out", ".err", ".dat", ".yaml", ".yml")
CODE = (".py", ".sh", ".rs", ".r", ".jl", ".ipynb")
BIG = 4_000_000                             # bytes: a larger file is listed, and not looked in
SCRIPTS = 6                                 # most scripts named as tests for one report
LUCK = 0.05                                 # a match with more chance than this is called weak
NUM = re.compile(r"(?<![\w.])\d+(?:\.\d+)?(?:[eE][-+]?\d+)?(?![\d_]|\.\d|[A-Za-z]+[\d_])")     # 2.3GeV is a number, 4312bb8c is not
IN_DATA = re.compile(r"(?<![\w.])(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?")
DATE = re.compile(r"\d{4}-\d{2}-\d{2}(?:[T ]\d{2}:\d{2}(?::\d{2})?)?")
ROUNDINGS = (ROUND_HALF_EVEN, ROUND_HALF_UP)


def dec(x):
    try:
        d = Decimal(x)
        return d if d.is_finite() and -30 < d.adjusted() < 30 else None
    except InvalidOperation:
        return None


def wanted(tok):
    """Whether a number in a report says enough to be looked for."""
    d = dec(tok)
    if d is None or d == 0:
        return False
    if re.fullmatch(r"\d+", tok):
        return len(tok.lstrip("0")) >= 4 and not 1900 <= int(tok) <= 2100
    return len(d.as_tuple().digits) >= 3


def numbers(text):
    """[(number as written, whether it is a percent, first line, times)] for the numbers in a report that are looked for, and how many aren't."""
    seen, short = {}, 0
    for n, line in enumerate(text.split("\n"), 1):
        line = DATE.sub(lambda m: " " * len(m.group()), line)
        line = re.sub(r"(?<=\d),(?=\d{3}(?!\d))", "", line)
        for m in NUM.finditer(line):
            tok = m.group()
            if not wanted(tok):
                short += 1
                continue
            k = (tok, bool(re.match(r"\s?(%|percent|per cent)", line[m.end():])))
            seen.setdefault(k, [n, 0])[1] += 1
    return [(t, pc, n, c) for (t, pc), (n, c) in seen.items()], short


def walk(x, at=""):
    if isinstance(x, dict):
        for k, v in x.items():
            yield from walk(v, "%s.%s" % (at, k) if at else str(k))
    elif isinstance(x, list):
        for n, v in enumerate(x):
            yield from walk(v, "%s[%d]" % (at, n))
    elif isinstance(x, Decimal):
        yield at, str(x)
    elif isinstance(x, str):
        for m in IN_DATA.finditer(x):
            yield at, m.group()


def places(path, b):
    """{number as written: [where, how many times]} for every number in a file of text."""
    out, text = {}, b.decode("utf-8", "replace")

    def add(tok, at):
        out.setdefault(tok, [at, 0])[1] += 1

    load = lambda t: json.loads(t, parse_float=Decimal, parse_int=Decimal, parse_constant=lambda c: None)
    if path.endswith(".json"):
        try:
            for at, tok in walk(load(text)):
                add(tok, at or "the whole file")
            return out
        except (ValueError, RecursionError):
            out = {}
    for n, line in enumerate(text.split("\n"), 1):
        if path.endswith(".jsonl") and line.strip():
            try:
                for at, tok in walk(load(line)):
                    add(tok, "line %d, %s" % (n, at))
                continue
            except (ValueError, RecursionError):
                pass
        for m in IN_DATA.finditer(DATE.sub(lambda m: " " * len(m.group()), line)):
            add(m.group(), "line %d" % n)
    return out


class Index:
    """The numbers of some files, ready to be asked for at any number of places."""

    def __init__(self):
        self.files, self.keys, self.sizes = {}, {}, {}

    def add(self, path, found):
        self.files[path] = found

    def at(self, exp, times):
        if (exp, times) not in self.keys:
            k, q = {}, Decimal(1).scaleb(exp)
            for path in sorted(self.files):
                for tok, (where, n) in self.files[path].items():
                    d = dec(tok)
                    if d is None:
                        continue
                    d = abs(d) * times
                    for how in ROUNDINGS:
                        try:
                            r = d.quantize(q, rounding=how)
                        except InvalidOperation:
                            continue
                        hit = k.setdefault(r, [])
                        if not hit or hit[-1][:2] != (path, tok):
                            hit.append((path, tok, where, n))
            self.keys[(exp, times)] = k
            n = self.sizes[(exp, times)] = {}
            for r in k:
                if r:
                    n[r.adjusted()] = n.get(r.adjusted(), 0) + 1
        return self.keys[(exp, times)]

    def chance(self, r, exp, times):
        """Of the numbers as large as r, written to the same places, the share these files hold."""
        figures = r.adjusted() - exp + 1
        return min(1.0, self.sizes[(exp, times)].get(r.adjusted(), 0) / (9 * 10 ** (figures - 1))) if figures > 0 else 1.0

    def find(self, tok, percent):
        """(how, [(path, as written, where, times)], chance) for the best kind of match there is, or None."""
        r = abs(dec(tok))
        exp = r.as_tuple().exponent
        hits = self.at(exp, 1).get(r, [])
        same = [h for h in hits if abs(dec(h[1])) == r]
        if same:
            return "same", same, self.chance(r, exp, 1)
        if hits and exp < 0:                              # a whole number is never a rounding of something else
            return "rounds", hits, self.chance(r, exp, 1)
        if percent:
            hits = self.at(exp, 100).get(r, [])
            if hits:
                return "percent", hits, self.chance(r, exp, 100)
        return None


def folder(p):
    return p.rsplit("/", 1)[0] + "/" if "/" in p else ""


def named(text, report, paths):
    """Files a report names, by a path from its own folder or from the top."""
    out = set()
    for w in set(re.findall(r"[\w./-]+\.\w+", text)):
        for p in (folder(report) + w, w.lstrip("./")):
            if p in paths and p != report:
                out.add(p)
    return out


DULL = {"results", "result", "json", "jsonl", "data", "records", "runs", "line", "file", "txt", "the", "and", "for", "out", "log", "stdout", "per", "all", "with", "from"}


def names(x):
    return {w for w in re.split(r"[^a-z0-9]+|(?<=[a-z])(?=\d)|(?<=\d)(?=[a-z])", x.lower()) if len(w) >= 3 and not w.isdigit()} - DULL


def around(lines, n):
    """The names on a report's line, and on the head of the table it is in."""
    out, k = names(lines[n - 1]), n - 1
    while k > 0 and lines[k].lstrip().startswith("|") and lines[k - 1].lstrip().startswith("|"):
        k -= 1
    return out | (names(lines[k]) if k != n - 1 else set())


def trace(report, text, paths, reports, body, cache, kept=()):
    """What code found of one report's numbers. paths is every file at the commit, reports every report, body gives a file's bytes.
    It looks first in the files the report names, then in the rest of its folder, then in folders below that have reports of their own,
    and last in kept: the files of runs the repository keeps apart from its reports."""
    here = folder(report)
    others = {folder(r) for r in reports if folder(r).startswith(here) and folder(r) != here}
    under = [p for p in paths if p.startswith(here) and p != report] if here else []
    said = named(text, report, set(paths))
    beside = {p for p in under if not any(p.startswith(o) for o in others)} - said
    tiers = [("named", sorted(said)), ("beside", sorted(beside)), ("below", sorted(set(under) - beside - said))]
    if kept:
        tiers.append(("kept", sorted(set(kept) - said - set(under) - {report})))
    idx, left = {}, {"too big": 0, "not text": 0}
    for reach, group in tiers:
        idx[reach] = Index()
        for p in group:
            if not p.lower().endswith(TEXT):
                left["not text"] += not p.lower().endswith(CODE + (".md",)) and reach in ("named", "beside")
                continue
            if p not in cache:
                b = body(p)
                cache[p] = places(p, b) if len(b) <= BIG else None
            if cache[p] is None:
                left["too big"] += reach in ("named", "beside")
            else:
                idx[reach].add(p, cache[p])
    want, short = numbers(text)
    lines, rows, lost = text.split("\n"), [], []
    for tok, pc, line, times in sorted(want, key=lambda w: w[2]):
        shown, near, row = tok + ("%" if pc else ""), around(lines, line), None
        for reach, _ in tiers:
            # the first place a number is found is the one given. After a weak match, only a run kept apart is still asked, and it is
            # given in place of the weak match only where its own match is not weak
            got = None if row and reach != "kept" else idx[reach].find(tok, pc)
            if got:
                how, hits, luck = got
                share = lambda h: names(h[0].rsplit("/", 1)[-1] + " " + h[2]) & near
                path, as_, where, _ = best = max(hits, key=lambda h: len(share(h)))       # the first of those that share most
                r = {"line": line, "number": shown, "how": how, "reach": reach, "in": path, "at": where, "as": as_, "places": sum(h[3] for h in hits),
                     "files": len({h[0] for h in hits}), "chance": round(luck, 4), "shares": sorted(share(best))}
                firm = r["chance"] <= LUCK or bool(r["shares"])
                row = r if firm or row is None else row
                if firm:
                    break
        if row:
            rows.append(row)
        else:
            lost.append({"line": line, "number": shown})
    hold = {}
    for r in rows:
        if r["chance"] <= LUCK or r["shares"]:
            hold[r["in"]] = hold.get(r["in"], 0) + 1
    scripts = [p for p in sorted(beside | said) if p.lower().endswith(CODE)]
    score = {}
    for p in scripts:
        t = body(p).decode("utf-8", "replace")
        score[p] = sum(n for d, n in hold.items() if d.rsplit("/", 1)[-1] in t) + (10 ** 6 if p in said else 0)
    tests = sorted((p for p in scripts if score[p]), key=lambda p: (-score[p], p))[:SCRIPTS]
    return {"looked_in": {reach: len(idx[reach].files) for reach, _ in tiers}, "too_big": left["too big"], "not_text": left["not text"],
            "numbers": len(want), "too_short": short, "found": rows, "not_found": lost}, tests


def words(e):
    """The trace as text, for a model that has been sent further back."""
    t = e.get("traced")
    if not isinstance(t, dict):
        return ""
    how = {"same": "", "rounds": " (the report's number is this, rounded)", "percent": " (the report gives it as a percent)"}
    out = ["==== what code found when it looked for this report's numbers in the files kept with it",
           "Code looked in %d files of text that the report names, %d more in its folder and %d in folders below it%s, as they were at commit %s."
           " It found %d of %d numbers."
           " A match says the number is in a file. It doesn't say the file's number means the same thing, so read where it was found."
           " Where a match is called weak, the files hold so many numbers that it could be luck: the share given is how many of all numbers"
           " of that size they would have matched."
           " A number that wasn't found may have been worked out from others. Numbers of under three figures weren't looked for."
           " Where the report's line and the place in the file share a name, the names are given."
           % (t["looked_in"]["named"], t["looked_in"]["beside"], t["looked_in"]["below"],
              ", and then in %d files of runs the repository keeps apart from its reports" % t["looked_in"]["kept"] if "kept" in t["looked_in"] else "",
              e["read_at"][:12], len(t["found"]), t["numbers"])]
    for r in t["found"]:
        out.append("line %d: %s is in %s at %s, as %s%s%s%s%s%s" % (
            r["line"], r["number"], r["in"], r["at"], r["as"], how[r["how"]],
            {"named": ", a file the report names", "beside": "", "below": ", in a folder that has a report of its own",
             "kept": ", in a run kept apart from the reports, which this report does not name"}[r["reach"]],
            "; it is there %d times, in %d files" % (r["places"], r["files"]) if r["places"] > 1 else "",
            ". Both name: " + ", ".join(r["shares"]) if r["shares"] else "",
            ". Weak: %d%% by luck" % round(100 * r["chance"]) if r["chance"] > LUCK else ""))
    if t["not_found"]:
        out.append("not found in any file looked in: " + "; ".join("line %d: %s" % (r["line"], r["number"]) for r in t["not_found"]))
    return "\n".join(out) + "\n"
