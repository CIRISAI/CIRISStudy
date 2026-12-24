"""A trial for brief 3: node a, sealed on loopback, is given the repository's twelve stores at `self` and a blob folder
with the files the stores only name, and signs every line. Then node b joins node a's owner by pairing, with no store
of its own. It prints how many of node a's rows node b's report gives, as they come. Code only.

usage: python3 -I second_node.py PROGRAM OWNER WORK ROOT BLOBS [LIMIT_SECONDS]"""
import json, pathlib, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[3] / "harness"))   # as run: the path written out
import links_node as L


def main(argv):
    program, owner, work = (pathlib.Path(x).resolve() for x in argv[:3])
    root, blobs = pathlib.Path(argv[3]).resolve(), pathlib.Path(argv[4]).resolve()
    limit = int(argv[5]) if len(argv) > 5 else 1800
    L.seal()
    work.mkdir(parents=True, exist_ok=True)
    run = L.Run(program, owner, work, limit, "add-device")
    a, b = L.Node(run, "a", 24500), L.Node(run, "b", 24600)
    stores = sorted(str(p.parent) for p in root.glob("fields/*/*/store/rows.jsonl"))
    for node, value in ((a, {"spec": L.SPEC, "every_seconds": 5, "blobs": [str(blobs)],
                             "stores": [{"path": s, "place": "self"} for s in stores]}),
                        (b, {"spec": L.SPEC, "every_seconds": 5, "stores": []})):
        folder = node.home / "study"
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "stores.json").write_text(json.dumps(value) + "\n")
    try:
        a.start("none")
        if a.wait("/study/v1/status", 180)[0] is None:
            raise SystemExit("node a did not answer")
        iss = a.json("/study/v1/status")["iss"]
        run.words("identity", "create", "--backend", "software", "--home", str(a.home))
        session = run.claim(a, a.home)
        claimed = time.monotonic()
        print("node a: %d stores at self and one blob folder; claimed" % len(stores), flush=True)
        rows = concluded = None
        seen = None
        while time.monotonic() - claimed < 900:
            report = a.report() or {}
            st = report.get("stores") or []
            if report.get("refused") is None and len(st) == len(stores) and all(s["refused"] is None and s["lines"] is not None for s in st):
                signed = sum(len(s["signed"]) + len(s["followed"]) for s in st)
                key = (sum(s["lines"] for s in st), signed, sum(s["unchanged"] for s in st))
                if signed == 0 and seen is not None:
                    rows, concluded = a.signer(iss)
                    print("node a: %.0f s after the claim, a round that signed nothing: %d lines, %d with a row, %d not held; "
                          "its report gives its key %d rows, %d concluded"
                          % (time.monotonic() - claimed, key[0], key[2], sum(len(s["not_held"]) for s in st), rows, concluded), flush=True)
                    break
                if key != seen:
                    print("node a: %.0f s after the claim: %d lines, %d signed in this round, %d with a row already"
                          % (time.monotonic() - claimed, key[0], key[1], key[2]), flush=True)
                    seen = key
            time.sleep(1)
        if rows is None:
            print("node a made no quiet round within 900 s")
            return
        b.start("127.0.0.1:%d" % a.port)
        if b.wait("/study/v1/status", 180)[0] is None:
            raise SystemExit("node b did not answer")
        if not run.joined(a, b, session):
            print("node b did not join")
            return
        joined = time.monotonic()
        print("node b is joined to node a's owner by pairing: the clock starts", flush=True)
        seen, full, last_print = (0, 0), None, 0.0
        while time.monotonic() - joined < limit:
            now = b.signer(iss)
            t = time.monotonic() - joined
            if now != seen and (t - last_print >= 10 or now == (rows, concluded) or seen == (0, 0)):
                print("  %7.1f s: node b's report gives node a's key %d rows, %d concluded" % (t, now[0], now[1]), flush=True)
                last_print = t
            seen = now
            if now == (rows, concluded):
                full = t
                break
            if a.proc.poll() is not None or b.proc.poll() is not None:
                print("a node ended: a %s, b %s" % (a.proc.poll(), b.proc.poll()))
                break
            time.sleep(0.5)
        if full is None:
            print("NOT ALL within %d s: node b's report gives node a's key %d rows, %d concluded, of %d and %d"
                  % (limit, seen[0], seen[1], rows, concluded))
        else:
            print("ALL: node b's report gives all %d rows, %d concluded, %.1f s after it joined" % (rows, concluded, full))
        print("node b's store file holds of node a's key's study rows:", b.file(iss))
    finally:
        for node in L.NODES:
            node.stop()


if __name__ == "__main__":
    main(sys.argv[1:])
