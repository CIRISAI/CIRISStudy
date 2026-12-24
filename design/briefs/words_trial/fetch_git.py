"""Gathers the files of PLACES that are in one repository by git alone, into OUT, each named by its SHA-256.

usage: python3 -I fetch_git.py PLACES.jsonl REPO URL WORK OUT

A bare repository is made in WORK with URL as a promisor remote that sends no blob until one is asked for. Every
commit named is fetched at depth 1, each path is turned into its blob's id from the trees, the blobs are fetched in
calls of 200, and a file is kept only where its SHA-256 is the digest listed. What is fetched is hashed and never run.
"""
import hashlib
import json
import subprocess
import sys
import time
from pathlib import Path


def git(work, *args, data=None, check=True):
    done = subprocess.run(["git", "-C", str(work), *args], input=data, capture_output=True,
                          env={"PATH": "/usr/bin:/bin", "HOME": str(work), "GIT_TERMINAL_PROMPT": "0",
                               "GIT_CONFIG_NOSYSTEM": "1", "HTTPS_PROXY": __import__("os").environ.get("HTTPS_PROXY", ""),
                               "GIT_SSL_CAINFO": __import__("os").environ.get("GIT_SSL_CAINFO", "")})   # as run: written out
    if check and done.returncode != 0:
        raise SystemExit("git %s: %s" % (" ".join(args[:3]), done.stderr.decode(errors="replace")[:400]))
    return done


def main(argv):
    places_file, repo, url, work, out = argv[0], argv[1], argv[2], Path(argv[3]).resolve(), Path(argv[4]).resolve()
    places = [json.loads(l) for l in Path(places_file).read_text().splitlines() if l.strip()]
    places = [p for p in places if p["repo"] == repo]
    work.mkdir(parents=True, exist_ok=True)
    out.mkdir(parents=True, exist_ok=True)
    start = time.monotonic()
    if not (work / "HEAD").exists():
        git(work, "init", "--bare", "--quiet", ".")
        git(work, "remote", "add", "origin", url)
        git(work, "config", "remote.origin.promisor", "true")
        git(work, "config", "remote.origin.partialclonefilter", "blob:none")
    commits = sorted({p["commit"] for p in places})
    missed_commits = []
    for i in range(0, len(commits), 50):
        part = commits[i:i + 50]
        done = git(work, "fetch", "--quiet", "--no-tags", "--depth", "1", "--filter=blob:none", "origin", *part, check=False)
        if done.returncode != 0:
            for c in part:      # one by one, to name the commit that is not given
                if git(work, "fetch", "--quiet", "--no-tags", "--depth", "1", "--filter=blob:none", "origin", c, check=False).returncode != 0:
                    missed_commits.append(c)
    t_commits = time.monotonic() - start
    ids = {}
    for p in places:
        done = git(work, "rev-parse", "--verify", "--quiet", "%s:%s" % (p["commit"], p["at"]), check=False)
        if done.returncode == 0:
            ids[(p["commit"], p["at"])] = done.stdout.decode().strip()
    want = sorted(set(ids.values()))
    for i in range(0, len(want), 200):
        git(work, "fetch", "--quiet", "--no-tags", "--filter=blob:none", "origin", *want[i:i + 200], check=False)
    t_blobs = time.monotonic() - start
    kept, wrong, absent = set(), 0, 0
    total = 0
    for p in places:
        blob = ids.get((p["commit"], p["at"]))
        if blob is None:
            absent += 1
            continue
        done = git(work, "-c", "fetch.negotiationAlgorithm=noop", "cat-file", "blob", blob, check=False)
        if done.returncode != 0:
            absent += 1
            continue
        digest = hashlib.sha256(done.stdout).hexdigest()
        if "sha-256:" + digest != p["digest"]:
            wrong += 1
            continue
        if digest not in kept:
            (out / digest).write_bytes(done.stdout)
            kept.add(digest)
            total += len(done.stdout)
    listed = {p["digest"] for p in places}
    print("%s: %d places, %d digests listed, %d commits; commits not given: %d; places with no such path: %d; "
          "with another digest: %d; digests kept: %d of %d, %d bytes; %.0f s to the commits, %.0f s to the blobs, %.0f s in all"
          % (repo, len(places), len(listed), len(commits), len(missed_commits), absent, wrong, len(kept), len(listed), total,
             t_commits, t_blobs, time.monotonic() - start))


if __name__ == "__main__":
    main(sys.argv[1:])
