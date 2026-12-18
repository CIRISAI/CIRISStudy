#!/usr/bin/env python3
"""A first, coarse pass over a repository: a card for each document. Code only: no model reads or writes anything.

    survey.py FOLDER

FOLDER is a source's folder under fields/. FOLDER/source.json says where to look, as it does for gather.py, and may add:

    documents   patterns for what a document is. Without it: every .md file
    leave       patterns for what is passed over
    keys        a pattern for the names a repository gives its questions and experiments, such as HAND-8. Without it: none
    roles       [[role, pattern], ...]: how the name of a file tells what part of an experiment it is. They are tried in order,
                and what a pattern matches is taken off the name. A plan, a report and an amendment that share the rest of their
                name, in one folder, are one experiment. The roles `report` and `plan` decide an experiment's state

It writes cards.jsonl, one line for each document as it stands at the commit read: its digest, path and size, its title, how many
headings it has, the days it names, its keys, the files it links to, how many numbers there are to trace, its role and its
experiment, and when it was first and last on record.

A card says what a document is and what it names. It says nothing of what the document found. It is kept here, beside the source
and never in it. A card decides what is read, and how closely. It is never shown to a writer.
"""
import collections, hashlib, json, posixpath, re, subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from trace import numbers

LINK = re.compile(r"\]\(([^)\s#]+)(?:#[^)]*)?\)")
DAY = re.compile(r"(?<!\d)20\d\d-[01]\d-[0-3]\d(?!\d)")
STATES = ("run, with a plan", "run, no plan of its name", "planned, not run", "notes only")


def role(path, roles):
    """(role, experiment) from a file's name: the first pattern that fits names the role, and endings come off until none fits."""
    folder, name = path.rsplit("/", 1) if "/" in path else ("", path)
    s, first = name.rsplit(".", 1)[0], ""
    for _ in range(4):
        hit = next(((r, m) for r, pat in roles for m in [re.search(pat, s)] if m), None)
        if not hit:
            break
        first = first or hit[0]
        cut = s[:hit[1].start()] + s[hit[1].end():]
        if cut == s:
            break
        s = cut
    return first, ((folder + "/" + s).strip("/") if first else "")


def state(roles_held):
    """An experiment's state, from the roles its files hold."""
    r, p = "report" in roles_held, "plan" in roles_held
    return STATES[0] if r and p else STATES[1] if r else STATES[2] if p else STATES[3]


def links(path, text, files, folders):
    out = set()
    for x in LINK.findall(text):
        if re.match(r"[a-z][a-z0-9+.-]*:", x):
            continue
        y = posixpath.normpath(posixpath.join(posixpath.dirname(path), x))
        if y in files:
            out.add(y)
        elif y in folders:
            out.add(y + "/")
    return sorted(out)


def read(repo, head, paths, shas):
    """The text of many files in one call to git."""
    raw = subprocess.run(["git", "-C", str(repo), "cat-file", "--batch"], input=("\n".join(shas[p] for p in paths) + "\n").encode(), capture_output=True, check=True).stdout
    out, i = {}, 0
    for p in paths:
        nl = raw.index(b"\n", i)
        n = int(raw[i:nl].split()[2])
        out[p] = raw[nl + 1:nl + 1 + n]
        i = nl + 2 + n
    return out


def cards(repo, head, src):
    git = lambda *a: subprocess.run(["git", "-C", str(repo), *a], capture_output=True, check=True).stdout.decode("utf-8", "replace")
    any_of = lambda pats, x: any(re.search(p, x) for p in pats)
    shas = {}
    for l in git("ls-tree", "-r", "-z", head).split("\0"):
        if l:
            meta, path = l.split("\t", 1)
            if meta.split()[1] == "blob":
                shas[path] = meta.split()[2]
    folders = {"/".join(p.split("/")[:n]) for p in shas for n in range(1, p.count("/") + 1)}
    docs = sorted(p for p in shas if any_of(src.get("documents", [r"\.md$"]), p) and not any_of(src.get("leave", []), p))
    body = read(repo, head, docs, shas)
    # when each was first and last on record. A merge shows what it brought in only when asked, and its day is used only for a
    # file that no other commit names.
    seen, merged, day, merge = {}, {}, "", False
    for l in git("log", "--reverse", "--topo-order", "-m", "--name-only", "--no-renames", "--format=@%cI %P", head).split("\n"):
        if l.startswith("@"):
            day, merge = l[1:].split(" ")[0], len(l.split(" ")) > 2
        elif l:
            x = (merged if merge else seen).setdefault(l, [day, day])
            x[0], x[1] = min(x[0], day), max(x[1], day)
    key = re.compile(src["keys"]) if src.get("keys") else None
    out = []
    for p in docs:
        b = body[p]
        t = b.decode("utf-8", "replace")
        heads = re.findall(r"^#{1,6} +(.+)$", t, re.M)
        r, e = role(p, src.get("roles", []))
        when = seen.get(p) or merged.get(p) or ["", ""]
        out.append({"sha256": hashlib.sha256(b).hexdigest(), "path": p, "bytes": len(b), "title": heads[0].strip()[:120] if heads else "", "headings": len(heads),
                    "days": sorted(set(DAY.findall(t)))[:12], "keys": sorted(set(key.findall(t))) if key else [], "links": links(p, t, shas, folders),
                    "numbers": len(numbers(t)[0]), "role": r, "experiment": e, "first": when[0], "last": when[1]})
    return out


def experiments(cs):
    """{experiment: {role: [paths]}} from the cards."""
    out = collections.defaultdict(lambda: collections.defaultdict(list))
    for c in cs:
        if c["experiment"]:
            out[c["experiment"]][c["role"]].append(c["path"])
    return out


def main(folder):
    src = json.loads((folder / "source.json").read_text(encoding="utf-8"))
    repo = Path.home() / src["repo"].split("/")[1]
    head = subprocess.run(["git", "-C", str(repo), "rev-parse", src["branch"]], capture_output=True, check=True).stdout.decode().strip()
    cs = cards(repo, head, src)
    with (folder / "cards.jsonl").open("w", encoding="utf-8") as h:
        h.write(json.dumps({"repo": src["repo"], "commit": head, "cards": len(cs)}) + "\n")
        for c in cs:
            h.write(json.dumps(c, ensure_ascii=False) + "\n")
    n, has = len(cs), lambda f: sum(bool(f(c)) for c in cs)
    keys = collections.Counter(k for c in cs for k in c["keys"])
    into = {y for c in cs for y in c["links"]}
    ex = experiments(cs)
    st = collections.Counter(state(v) for v in ex.values())
    print("at %s: %d documents, %.2f MB" % (head[:12], n, sum(c["bytes"] for c in cs) / 1e6))
    print("a document has: a title %d, a day in its text %d, a key %d, a link to another file %d, a number to trace %d, a time on record %d" % (
        has(lambda c: c["title"]), has(lambda c: c["days"]), has(lambda c: c["keys"]), has(lambda c: c["links"]), has(lambda c: c["numbers"]), has(lambda c: c["first"])))
    print("keys: %d, of which %d are in two documents or more. Documents that name no key, link to nothing and are linked from nowhere: %d" % (
        len(keys), sum(v > 1 for v in keys.values()), sum(not c["keys"] and not c["links"] and c["path"] not in into for c in cs)))
    print("experiments told by name: %d, holding %d documents: %s" % (len(ex), has(lambda c: c["experiment"]), ", ".join("%s %d" % (s, st[s]) for s in STATES)))
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    sys.exit(main(Path(sys.argv[1])))
