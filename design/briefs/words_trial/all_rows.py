"""A trial for brief 3: one node, sealed on loopback, given the repository's twelve stores at `self`, with or without a
blob folder that holds the files the stores only name. It prints what the node's report gives. Code only."""
import json, pathlib, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[3] / "harness"))   # as run: the path written out
import links_node as L

def main(argv):
    program, owner, work = (pathlib.Path(x).resolve() for x in argv[:3])
    root = pathlib.Path(argv[3]).resolve()
    blobs = pathlib.Path(argv[4]).resolve() if len(argv) > 4 else None
    L.seal()
    work.mkdir(parents=True, exist_ok=True)
    run = L.Run(program, owner, work, 900, "add-device")
    a = L.Node(run, "a", 24400)
    stores = sorted(str(p.parent) for p in root.glob("fields/*/*/store/rows.jsonl"))
    folder = a.home / "study"; folder.mkdir(parents=True, exist_ok=True)
    value = {"spec": L.SPEC, "every_seconds": 5, "stores": [{"path": s, "place": "self"} for s in stores]}
    if blobs is not None:
        value["blobs"] = [str(blobs)]
    (folder / "stores.json").write_text(json.dumps(value) + "\n")
    try:
        a.start("none")
        if a.wait("/study/v1/status", 180)[0] is None:
            raise SystemExit("the node did not answer")
        iss = a.json("/study/v1/status")["iss"]
        run.words("identity", "create", "--backend", "software", "--home", str(a.home))
        run.claim(a, a.home)
        claimed = time.monotonic()
        print("%d stores at self%s; the node is claimed" % (len(stores), "" if blobs is None else ", and one blob folder"))
        seen = None
        while time.monotonic() - claimed < 900:
            report = a.report() or {}
            st = report.get("stores") or []
            if report.get("refused") is None and len(st) == len(stores) and all(s["refused"] is None and s["lines"] is not None for s in st):
                signed = sum(len(s["signed"]) + len(s["followed"]) for s in st)
                key = (sum(s["lines"] for s in st), signed, sum(s["unchanged"] for s in st))
                if signed == 0 and seen is not None:
                    rows, concluded = a.signer(iss)
                    print("%.0f s after the claim, a round that signed nothing: %d lines, %d with a row already, %d not held, "
                          "%d that cite a line with no row; the report gives the node's key %d rows, %d concluded"
                          % (time.monotonic() - claimed, key[0], key[2], sum(len(s["not_held"]) for s in st),
                             sum(len(s["cites_unsigned"]) for s in st), rows, concluded))
                    try:
                        wanted = [json.loads(l) for l in (a.home / "study" / "wanted.jsonl").read_text().splitlines() if l]
                    except OSError:
                        wanted = None
                    print("wanted.jsonl:", "not there" if wanted is None else "%d digests" % len(wanted))
                    if wanted:
                        (work / "wanted.jsonl").write_text("".join(json.dumps(w, sort_keys=True) + "\n" for w in wanted))
                    break
                if key != seen:
                    print("%.0f s after the claim: %d lines, %d signed in this round, %d with a row already"
                          % (time.monotonic() - claimed, key[0], key[1], key[2]))
                    seen = key
            time.sleep(1)
        else:
            print("no quiet round within 900 s; the last report:", json.dumps(a.report())[:600])
        print("the node's store file holds of its key's study rows:", a.file(iss))
    finally:
        for node in L.NODES:
            node.stop()

if __name__ == "__main__":
    main(sys.argv[1:])
