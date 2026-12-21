#!/usr/bin/env python3
"""Take in the records a project wrote itself, by the forward process, in its own repository.

    forward.py FOLDER

FOLDER/source.json says where they are:

    {"repo": "CIRISAI/CIRISHolon", "branch": "origin/main", "forward": "study/forward", "also": ["../holon", "../holon-documents"]}

The repository is expected at ~/NAME, with its history. Everything is read at the commit the branch is at, from git and never from
the working copy. "also" names the folders here whose stores the records stand on. Code only: no model is asked anything, and no
record is changed. A record is kept byte for byte, under the id it gives itself, and one that is already here with other bytes is
refused: the old one is taken back first, by a person.

It writes, in FOLDER:

    store/records/ID.json     the records
    store/files.jsonl         each file a record names by digest, and where its bytes were found
    store/also.json           the stores the records stand on
    store/rows.jsonl, store/waiting.jsonl      as store.py makes them
    folders.tsv               each folder of the forward store: its records by type, and what the checker says of them
    records.tsv               each record: its folder, its file there, its type and who wrote it
    cited.tsv                 the copies of older records that the folders keep, and where the same bytes are held
    lost.tsv                  each file named by digest that was not found, and a record that names it
    read.json                 the commit read, and the counts

The bytes of a file are looked for in this order: the place the record gives ("REPO COMMIT PATH", with or without words after
the path), at that commit, in that repository where it is at ~/NAME too; the same path at the commit read; any file of the forward
store at the commit read; any file of the repository at the commit read; any earlier version of a file, in the history that the
branches fetched reach. A file that is found is listed with the commit and the path it was found at. One that is not found is
listed in lost.tsv, and the records that name it wait.
"""
import collections, csv, hashlib, json, re, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "format"), str(HERE)]
import study
from store import Store, write

HOME = Path.home()
PLACE = re.compile(r"^(\S+/\S+) ([0-9a-f]{40}) (.+)$")
TYPES = ("statement", "comparison", "link", "use")


def sha(b):
    return hashlib.sha256(b).hexdigest()


class Repo:
    def __init__(self, path):
        self.path = Path(path)

    def git(self, *a, raw=False, ok=False):
        r = subprocess.run(["git", "-C", str(self.path), *a], capture_output=True)
        if r.returncode and not ok:
            raise SystemExit("git %s: %s" % (" ".join(a[:3]), r.stderr.decode("utf-8", "replace").strip()[:300]))
        return None if r.returncode else r.stdout if raw else r.stdout.decode("utf-8", "replace")

    def tree(self, commit):
        """{path: blob} of every file at a commit."""
        out = {}
        for x in self.git("ls-tree", "-r", "-z", commit).split("\0"):
            if x:
                meta, path = x.split("\t", 1)
                mode, kind, blob = meta.split()
                if kind == "blob":
                    out[path] = blob
        return out

    def blobs(self, names):
        """The bytes of many blobs, through one git process. Yields (name, bytes)."""
        names = list(names)
        if not names:
            return
        p = subprocess.Popen(["git", "-C", str(self.path), "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        try:
            for start in range(0, len(names), 500):                      # written and read in turns, so neither pipe fills
                part = names[start:start + 500]
                p.stdin.write(("\n".join(part) + "\n").encode())
                p.stdin.flush()
                for n in part:
                    head = p.stdout.readline().split()
                    if len(head) < 3 or head[1] == b"missing":
                        raise SystemExit("git has no object %s" % n)
                    b = p.stdout.read(int(head[2]))
                    p.stdout.read(1)
                    yield n, b
        finally:
            p.stdin.close()
            p.wait()

    def at(self, commit, path):
        return self.git("cat-file", "blob", "%s:%s" % (commit, path), raw=True, ok=True)

    def date(self, commit):
        return self.git("show", "-s", "--format=%cI", commit).strip()


def tsv(p, head, rows):
    with open(p, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(head)
        w.writerows(rows)


def main(folder):
    folder = Path(folder)
    src = json.loads((folder / "source.json").read_text(encoding="utf-8"))
    repo, root = Repo(HOME / src["repo"].split("/")[1]), src["forward"].strip("/")
    head = repo.git("rev-parse", src["branch"]).strip()
    tree = repo.tree(head)
    inside = {p: b for p, b in tree.items() if p.startswith(root + "/")}
    mine = {p: b for p, b in inside.items() if re.match(re.escape(root) + r"/[^/]+/records/[^/]+\.json$", p)}
    copies = {p: b for p, b in inside.items() if re.match(re.escape(root) + r"/[^/]+/cited/[^/]+\.json$", p)}
    if not mine:
        raise SystemExit("no records under %s/*/records at %s" % (root, head[:12]))
    body = dict(repo.blobs(sorted(set(mine.values()) | set(copies.values()))))

    # the records, byte for byte. Store.add refuses an id that is already here with other bytes
    store = Store(folder / "store")
    (folder / "store").mkdir(parents=True, exist_ok=True)
    stands = [Path("..") / x / "store" for x in src.get("also", [])]              # from the store, the stores beside it
    gone = [str(x) for x in src.get("also", []) if not (folder / x / "store" / "records").is_dir()]
    if gone:
        raise SystemExit("no store at: " + ", ".join(gone))
    (folder / "store" / "also.json").write_text(json.dumps([str(x) for x in stands]) + "\n", encoding="utf-8")
    recs, where, names = {}, {}, collections.Counter()
    with tempfile.TemporaryDirectory() as t:
        for n, (p, blob) in enumerate(sorted(mine.items())):
            r = json.loads(body[blob].decode("utf-8"), object_pairs_hook=study.once)
            i = r.get("id")
            if i in recs:
                raise SystemExit("%s is held twice, in %s and %s" % (i, where[i][0], p))
            recs[i], where[i] = r, (p.split("/")[-3], p.split("/")[-1])
            names[p.split("/")[-1] == "%s.json" % i] += 1
            (Path(t) / ("%06d.json" % n)).write_bytes(body[blob])
        before = set(store.bytes)
        store = Store(folder / "store")
        store.add(t)
    left = sorted(set(store.bytes) - set(recs))

    # the files the records name by digest, and where their bytes are
    named, first = {}, {}
    for i, r in sorted(recs.items()):
        for x in study.refs(r):
            if "file" in x:
                d = x["file"]["value"]
                first.setdefault(d, i)
                m = PLACE.match(x.get("at") or "")
                if m:
                    named.setdefault(d, []).append(m.groups())
                else:
                    named.setdefault(d, [])
    found, dates, repos = {}, {}, {src["repo"]: repo}
    def keep(d, commit, path, how, rp=src["repo"]):
        dates[rp, commit] = dates.get((rp, commit)) or repos[rp].date(commit)
        found[d] = {"digest": "sha-256:" + d, "kind": "evidence", "repo": rp, "commit": commit, "date": dates[rp, commit], "at": path, "found": how}
    def other(rp):
        """Another repository a record names, where it is kept beside this one."""
        if rp not in repos:
            q = HOME / rp.split("/")[-1]
            repos[rp] = Repo(q) if re.fullmatch(r"[\w.-]+/[\w.-]+", rp) and (q / ".git").exists() else None
        return repos[rp]
    paths = lambda rest: list(dict.fromkeys([rest, rest.split()[0].rstrip(",;:")]))     # the path, with or without words after it
    for d, places in named.items():
        for rp, commit, rest in places:                                                 # 1. where the record says
            for path in paths(rest) if other(rp) and d not in found else ():
                b = repos[rp].at(commit, path)
                if b is not None and sha(b) == d:
                    keep(d, commit, path, "where the record says", rp)
                    break
    for d, places in named.items():                                                     # 2. the same path, at the commit read
        for rp, commit, rest in places:
            for path in paths(rest) if rp == src["repo"] and d not in found else ():
                if path in tree and sha(repo.at(head, path)) == d:
                    keep(d, head, path, "the path the record gives, at the commit read")
                    break
    todo = [d for d in named if d not in found]
    if todo:                                                                            # 3. any file of the forward store
        by = {}
        for blob, b in repo.blobs(sorted(set(inside.values()) - set(body))):
            by.setdefault(sha(b), blob)
        for blob, b in body.items():
            by.setdefault(sha(b), blob)
        path_of = {}
        for p, blob in sorted(inside.items()):
            path_of.setdefault(blob, p)
        for d in todo:
            if d in by:
                keep(d, head, path_of[by[d]], "a file of the forward store, at the commit read")
    todo = [d for d in named if d not in found]
    if todo:                                                                            # 4. any file of the repository
        rest, path_of = sorted(set(tree.values()) - set(inside.values())), {}
        for p, blob in sorted(tree.items()):
            path_of.setdefault(blob, p)
        want = set(todo)
        for blob, b in repo.blobs(rest):
            d = sha(b)
            if d in want and d not in found:
                keep(d, head, path_of[blob], "a file of the repository, at the commit read")
    todo = {d for d in named if d not in found}
    if todo:                                                                            # 5. any earlier version of a file
        every = [x.split()[1] for x in repo.git("cat-file", "--batch-all-objects", "--batch-check=%(objecttype) %(objectname)").splitlines() if x.startswith("blob ")]
        seen = set(tree.values())
        for blob, b in repo.blobs([x for x in every if x not in seen]):
            d = sha(b)
            if d in todo and d not in found:
                commit = path = None
                for line in repo.git("log", "--all", "--reverse", "--raw", "--no-abbrev", "--no-renames", "--format=@%H", "--find-object=" + blob).splitlines():
                    if line.startswith("@"):
                        c = line[1:]
                    elif line.startswith(":") and line.split()[3] == blob:
                        commit, path = c, line.split("\t", 1)[1]
                        break
                if commit:
                    keep(d, commit, path, "an earlier version of a file, in the repository's history")
    lost = sorted(d for d in named if d not in found)
    write(folder / "store" / "files.jsonl", sorted(found.values(), key=lambda f: (f["at"], f["digest"])))

    store = Store(folder / "store")
    store.make()
    wrong = store.check()

    # what the checker says, folder by folder
    ans = {r["payload"]["record"]: "holds" if r["payload"]["score"] > 0 else "fails" for r in store.rows}
    ans.update({w["record"]: "waits" for w in store.waiting})
    rows, per = [], collections.defaultdict(collections.Counter)
    for i, r in recs.items():
        per[where[i][0]].update([r["type"], ans.get(i, "no answer")])
    for f in sorted(per):
        c = per[f]
        rows.append([f, sum(c[t] for t in TYPES), *[c[t] for t in TYPES], c["holds"], c["waits"], c["fails"]])
    tsv(folder / "folders.tsv", ["folder", "records", "statements", "comparisons", "links", "uses", "holds", "waits", "fails"], rows)
    tsv(folder / "records.tsv", ["record", "folder", "file", "type", "author", "sha256"],
        [[i, where[i][0], where[i][1], r["type"], r.get("author", ""), sha(store.bytes[i])] for i, r in sorted(recs.items())])

    # the copies of older records the folders keep
    here = collections.defaultdict(dict)
    for x in src.get("also", []):
        name = "/".join((folder / x).resolve().parts[-2:])                      # FIELD/SOURCE
        for p in sorted((folder / x / "store" / "records").glob("*.json")):
            here[p.stem][sha(p.read_bytes())] = name
    crow, cc = [], collections.Counter()
    for p, blob in sorted(copies.items()):
        b = body[blob]
        i = json.loads(b.decode("utf-8")).get("id")
        if i in recs:
            how = "a record of this forward store, the same bytes" if sha(store.bytes[i]) == sha(b) else "a record of this forward store, as it was before it changed"
        elif sha(b) in here.get(i, {}):
            how = "the store %s, the same bytes" % here[i][sha(b)]
        elif i in here:
            how = "the store %s, other bytes" % sorted(here[i].values())[0]
        else:
            how = "held nowhere else"
        cc[re.sub(r"the store \S+,", "a store here,", how)] += 1
        crow.append([p.split("/")[-3], i, sha(b), how])
    tsv(folder / "cited.tsv", ["folder", "record", "sha256", "where the same record is held"], crow)
    tsv(folder / "lost.tsv", ["sha256", "a record that names it", "where the record says it is"],
        [[d, first[d], "; ".join(" ".join(x) for x in named[d]) or "it gives no place"] for d in lost])

    out = set()
    for r in recs.values():
        out |= {x["record"] for x in study.refs(r) if "record" in x and x["record"] not in recs}
    held_by = collections.Counter(next(iter(here[i].values())) if i in here else "nowhere" for i in out)
    why = collections.Counter(tuple(w["why"]) for w in store.waiting)
    read = {"repo": src["repo"], "branch": src["branch"], "commit": head, "date": repo.date(head), "forward": root,
            "folders": len(per), "records": len(recs), "by_type": {t: sum(1 for r in recs.values() if r["type"] == t) for t in TYPES},
            "by_field": dict(sorted(collections.Counter(r.get("field", "none") for r in recs.values() if r["type"] == "statement").items())),
            "file_named_other_than_its_id": names[False],
            "records_named_outside": {"ids": len(out), "held_by": dict(sorted(held_by.items()))},
            "files": {"named": len(named), "found": dict(sorted(collections.Counter(f["found"] for f in found.values()).items())), "not_found": len(lost)},
            "copies": {"files": len(copies), "where": dict(sorted(cc.items()))},
            "store": {"rows": len(store.rows), "holds": sum(1 for r in store.rows if r["payload"]["score"] > 0), "fails": sum(1 for r in store.rows if r["payload"]["score"] < 0),
                      "waiting": len(store.waiting), "why": {", ".join(k): n for k, n in sorted(why.items(), key=lambda x: -x[1])}},
            "here_and_no_longer_there": left}
    (folder / "read.json").write_text(json.dumps(read, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")

    print("%s at %s (%s), %s" % (src["repo"], head[:12], read["date"], root))
    print("%d folders, %d records: %s" % (len(per), len(recs), ", ".join("%d %ss" % (read["by_type"][t], t) for t in TYPES)))
    print("%d new here, %d already here with the same bytes" % (len(set(recs) - before), len(set(recs) & before)))
    print("%d records are named that are not among them: %s" % (len(out), ", ".join("%d in %s" % (n, k) for k, n in sorted(held_by.items())) or "none"))
    print("%d files are named by digest: %d found, %d not found" % (len(named), len(found), len(lost)))
    print("%d rows ready to sign (%d hold, %d fail), %d waiting" % (len(store.rows), read["store"]["holds"], read["store"]["fails"], len(store.waiting)))
    for k, n in read["store"]["why"].items():
        print("  %5d wait: %s" % (n, k))
    if left:
        print("%d records are here that the commit read no longer holds: %s" % (len(left), ", ".join(left[:5])))
    print("\n".join("WRONG " + b for b in wrong))
    return 1 if wrong else 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    sys.exit(main(sys.argv[1]))
