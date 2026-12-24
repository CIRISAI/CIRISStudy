"""Lists the files a row of a store cites and no store holds, from the stores' own lines. Code only. Reads only."""
import collections, hashlib, json, pathlib, sys

root = pathlib.Path(sys.argv[1]); out = pathlib.Path(sys.argv[2])
stores = sorted(p.parent for p in root.glob("fields/*/*/store/rows.jsonl"))
held = {}       # digest -> bytes length, where a store holds the bytes (a record's file, or a listed file with a path)
named = collections.defaultdict(list)   # digest -> [(repo, commit, at, kind, store)]
cited = collections.Counter()           # digest -> rows that cite it
rows_of = collections.defaultdict(list)
n_rows = 0
for s in stores:
    name = str(s.relative_to(root))
    for f in sorted((s / "records").glob("*.json")) if (s / "records").is_dir() else []:
        b = f.read_bytes(); held["sha-256:" + hashlib.sha256(b).hexdigest()] = len(b)
    fl = s / "files.jsonl"
    if fl.exists():
        for line in fl.read_text().splitlines():
            x = json.loads(line)
            if "path" in x:
                p = s / x["path"]
                if p.is_file():
                    b = p.read_bytes()
                    d = "sha-256:" + hashlib.sha256(b).hexdigest()
                    assert d == x["digest"], (name, x["path"])
                    held[d] = len(b)
            else:
                named[x["digest"]].append((x["repo"], x["commit"], x["at"], x.get("kind"), name))
    for line in (s / "rows.jsonl").read_text().splitlines():
        r = json.loads(line); n_rows += 1
        for d in r["payload"].get("evidence_refs", []):
            cited[d] += 1; rows_of[d].append((name, r["payload"]["record"]))
want = sorted(d for d in cited if d not in held)
unknown = [d for d in want if d not in named]
print(len(stores), "stores,", n_rows, "rows,", len(cited), "digests cited,", len(held), "digests held")
print("cited and not held:", len(want), "; of them named by repository, commit and path:", len(want) - len(unknown), "; named nowhere:", len(unknown))
by_repo = collections.Counter(); commits = collections.defaultdict(set); two = 0
places = []
for d in want:
    if d in unknown: continue
    repos = {p[0] for p in named[d]}
    two += len(repos) > 1
    for repo in repos:
        by_repo[repo] += 1
    seen = set()
    for (repo, commit, at, kind, store) in named[d]:
        commits[repo].add(commit)
        if (repo, commit, at) not in seen:
            seen.add((repo, commit, at)); places.append({"digest": d, "repo": repo, "commit": commit, "at": at, "kind": kind})
print("by repository:", dict(by_repo), "; named in two repositories:", two)
print("commits:", {k: len(v) for k, v in commits.items()})
print("places to try:", len(places), "; rows that cite one of them:", len({x for d in want for x in rows_of[d]}))
out.write_text("".join(json.dumps(p, sort_keys=True) + "\n" for p in places))
