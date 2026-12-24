"""Tries to fetch each named file from its public repository by commit and path, and keeps it only where its SHA-256
is the digest the store lists. Code only: no model, nothing paid. The bytes fetched are data and are never run."""
import concurrent.futures, hashlib, json, os, pathlib, ssl, sys, time, urllib.error, urllib.parse, urllib.request

places_file = pathlib.Path(sys.argv[1]); blobs = pathlib.Path(sys.argv[2]); log = pathlib.Path(sys.argv[3])
ctx = ssl.create_default_context(cafile=os.environ.get("SSL_CERT_FILE"))    # as run: the machine's own bundle, written out
by_digest = {}
for line in places_file.read_text().splitlines():
    p = json.loads(line); by_digest.setdefault(p["digest"], []).append(p)

def get(url):
    last = None
    for attempt in range(4):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "study-words-trial"})
            with urllib.request.urlopen(req, timeout=40, context=ctx) as r:
                return r.status, r.read()
        except urllib.error.HTTPError as e:
            if e.code in (404, 403, 400, 410):
                return e.code, b""
            last = "http %d" % e.code
        except Exception as e:   # a network error: wait and try again
            last = type(e).__name__
        time.sleep(2 * (attempt + 1))
    return last, b""

def one(digest):
    want = digest.split(":", 1)[1]
    target = blobs / want
    if target.is_file() and hashlib.sha256(target.read_bytes()).hexdigest() == want:
        return {"digest": digest, "got": "kept before", "bytes": target.stat().st_size, "tried": 0}
    tried = []
    for p in by_digest[digest]:
        url = "https://raw.githubusercontent.com/%s/%s/%s" % (p["repo"], p["commit"], urllib.parse.quote(p["at"]))
        status, body = get(url)
        if status == 200:
            have = hashlib.sha256(body).hexdigest()
            if have == want:
                target.write_bytes(body)
                return {"digest": digest, "got": "matches", "bytes": len(body), "tried": len(tried) + 1,
                        "repo": p["repo"], "commit": p["commit"], "at": p["at"], "kind": p.get("kind")}
            tried.append({"repo": p["repo"], "commit": p["commit"], "at": p["at"], "status": 200, "bytes": len(body), "sha": have})
        else:
            tried.append({"repo": p["repo"], "commit": p["commit"], "at": p["at"], "status": status})
    return {"digest": digest, "got": "not matched", "tried": len(tried), "places": tried, "kind": by_digest[digest][0].get("kind")}

t0 = time.time(); results = []
with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
    for i, r in enumerate(pool.map(one, sorted(by_digest)), 1):
        results.append(r)
        if i % 100 == 0:
            print(i, "of", len(by_digest), "after %.0f s" % (time.time() - t0), flush=True)
log.write_text("".join(json.dumps(r, sort_keys=True) + "\n" for r in results))
ok = [r for r in results if r["got"] in ("matches", "kept before")]
print(len(results), "digests;", len(ok), "fetched with the listed digest;", len(results) - len(ok), "not; bytes kept:", sum(r["bytes"] for r in ok), "; %.0f s" % (time.time() - t0))
