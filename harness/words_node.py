#!/usr/bin/env python3
"""The first measurements of design/briefs/WORDS.md, part 6, that the gate does not take: G1, G2, G4 and G5.

    python3 -I harness/words_node.py gather --words PATH --blobs DIR --source NAME=WHERE [--source NAME=WHERE]...
    python3 -I harness/words_node.py nodes --program PATH --owner PATH --blobs DIR [--only G2,G4,G5] [--work DIR]
                                           [--limit SECONDS]

`gather` is G1, and it needs the network. It runs `study-words gather` over every store of this repository with the
sources given, and then `study-words pack` into the same folder. WORDS is the program `study-words`. DIR is a folder
outside this repository: `pack` writes every record there too. The files `gather` fetches are other repositories'
own. Since 2026-12-24 a copy of them is kept in `gathered/`, and `harness/gathered.py` says what it holds. What the
stores want is counted here too, by the repository's own checker (`refs` in `format/study.py`), and every file of
DIR is hashed here, so that neither count rests on the program alone.

`nodes` is G2, G4 and G5. PROGRAM is `ciris-study-node` and OWNER is the program `owner` of `rust/node/links`. DIR is
the folder `gather` filled. Before anything is started it moves itself into a network namespace that has the loopback
interface and no other, as `harness/links_node.py` does, whose nodes and whose owner's program it uses. So no node of
a run can dial anyone, and a node is given none of the caller's environment.

G2: a node with every store of this repository at `self` and the folder: what its first round signs, and its next.
G4: a second node with no store, joined to the first node's owner by pairing: how many of the first node's rows it
holds and concludes, and when, counted from its first. G5: that second node's `words.jsonl`, read 120 s after the
last row came, beside the first node's.

It prints what was measured, and never a key, a PIN or a session. Where a run is kept, its folder is named on the
error stream. It ends with 1 where a bar was missed, and else with 0. Code only: no model is called, and nothing is
paid for.
"""
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEX = set("0123456789abcdef")
# The bars of the brief's part 6, written before any run.
G4_BAR, G5_WAIT = 2400, 120


def stores():
    return sorted(p.parent for p in ROOT.glob("fields/*/*/store/rows.jsonl"))


def sha(data):
    return hashlib.sha256(data).hexdigest()


def options(argv, single, many=()):
    """The options of a command: each takes the argument after it. Those of `many` may come more than once."""
    args = {name: [] for name in many}
    it = iter(argv)
    for name in it:
        value = next(it, None)
        if value is None or (name not in single and name not in many):
            raise SystemExit(__doc__)
        if name in many:
            args[name].append(value)
        else:
            args[name] = value
    return args


def wanted():
    """What the stores want, counted without the program: each file a record references that its store's
    `files.jsonl` gives no path for, by its 64 hex digits. And how many records were read."""
    sys.path.insert(0, str(ROOT / "format"))
    import study
    want, records = set(), 0
    for store in stores():
        held = set()
        listing = store / "files.jsonl"
        for line in listing.read_text().splitlines() if listing.exists() else []:
            entry = json.loads(line)
            if isinstance(entry.get("path"), str):
                held.add(entry["digest"])
            else:
                held.discard(entry["digest"])
        for path in sorted((store / "records").glob("*.json")):
            records += 1
            for ref in study.refs(json.loads(path.read_bytes())):
                if "file" in ref and "sha-256:" + ref["file"]["value"] not in held:
                    want.add(ref["file"]["value"])
    return want, records


def folder(blobs):
    """Every file directly in the folder, hashed: the names that are their own SHA-256, and the names that are not."""
    good, other, size = set(), [], 0
    for path in sorted(blobs.iterdir()) if blobs.is_dir() else []:
        data = path.read_bytes() if path.is_file() else None
        if data is not None and len(path.name) == 64 and set(path.name) <= HEX and sha(data) == path.name:
            good.add(path.name)
            size += len(data)
        else:
            other.append(path.name)
    return good, other, size


def gather(argv):
    args = options(argv, ("--words", "--blobs"), ("--source",))
    if not args.get("--words") or not args.get("--blobs") or not args["--source"]:
        raise SystemExit(__doc__)
    words, blobs = Path(args["--words"]).resolve(), Path(args["--blobs"]).resolve()
    if ROOT in blobs.parents or blobs == ROOT:
        raise SystemExit("the folder is inside this repository. Nothing was run.")
    given = stores()
    want, records = wanted()
    print("G1 %d stores, %d records; by the repository's own checker they reference %d files that their store does not "
          "hold" % (len(given), records, len(want)))
    before, _, _ = folder(blobs)
    print("G1 the folder had %d of them before the run" % len(want & before))
    sources = [x for source in args["--source"] for x in ("--source", source)]
    start = time.monotonic()
    done = subprocess.run([str(words), "gather", "--to", str(blobs), *sources, *map(str, given)],
                          stdin=subprocess.DEVNULL, capture_output=True, cwd=str(ROOT))
    took = time.monotonic() - start
    lines = done.stdout.decode(errors="replace").splitlines()
    missing = [line for line in lines if line.startswith("  missing  ")]
    for line in missing[:40]:
        print("G1 " + line.strip())
    if len(missing) > 40:
        print("G1 and %d more lines for a missing file" % (len(missing) - 40))
    if done.returncode not in (0, 1):
        print("G1 MISSED: `gather` ended with %d: %s" % (done.returncode, done.stderr.decode(errors="replace").strip()[:600]))
        return
    print("G1 `gather` with %d sources ended with %d after %.0f s. Its last line: %s"
          % (len(args["--source"]), done.returncode, took, lines[-1] if lines else ""))
    good, other, size = folder(blobs)
    print("G1 the folder now has %d files named by their own SHA-256, each hashed here, and %d other entries; of the %d "
          "wanted it has %d, %d bytes" % (len(good), len(other), len(want), len(want & good),
                                         sum((blobs / name).stat().st_size for name in want & good)))
    met = done.returncode == 0 and not missing and want <= good
    print("G1 the bar was every wanted file, each with its digest: %s" % ("met" if met else "MISSED"))
    start = time.monotonic()
    done = subprocess.run([str(words), "pack", "--to", str(blobs), *map(str, given)],
                          stdin=subprocess.DEVNULL, capture_output=True, cwd=str(ROOT))
    lines = done.stdout.decode(errors="replace").splitlines()
    wrong = [line for line in lines if line.startswith("  WRONG")]
    if done.returncode not in (0, 1):
        print("pack MISSED: `pack` ended with %d: %s" % (done.returncode, done.stderr.decode(errors="replace").strip()[:600]))
        return
    good, other, size = folder(blobs)
    print("pack ended with %d after %.0f s, with %d lines for a wrong entry. Its last line: %s"
          % (done.returncode, time.monotonic() - start, len(wrong), lines[-1] if lines else ""))
    print("pack the folder now has %d files named by their own SHA-256, %d bytes, and %d other entries"
          % (len(good), size, len(other)))


class Lines:
    """What is printed, passed on as it comes, with the name of this program's measurement where the nodes' own
    harness names its own. It remembers whether a line said that a bar was missed."""

    def __init__(self, out):
        self.out, self.missed = out, False

    def write(self, text):
        self.missed = self.missed or "MISSED" in text
        return self.out.write(text.replace("F1 ", "G4 ") if text.startswith("F1 ") else text)

    def flush(self):
        self.out.flush()


def words_of(node):
    """A node's `words.jsonl`: its text, or none where it is not there."""
    try:
        return (node.home / "study" / "words.jsonl").read_text()
    except OSError:
        return None


def nodes(argv):
    args = {"--only": "G2,G4,G5", "--limit": "3000"}
    args.update(options(argv, ("--program", "--owner", "--blobs", "--only", "--work", "--limit")))
    if not args.get("--program") or not args.get("--owner") or not args.get("--blobs"):
        raise SystemExit(__doc__)
    only = args["--only"].split(",")
    if any(which not in ("G2", "G4", "G5") for which in only) or "G2" not in only or ("G5" in only and "G4" not in only):
        raise SystemExit("--only takes G2, then G4, then G5: each needs the one before it")
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import links_node as L
    program, owner, blobs = (Path(args[name]).resolve() for name in ("--program", "--owner", "--blobs"))
    limit = int(args["--limit"])
    L.seal()
    made = args.get("--work") is None
    work = Path(tempfile.mkdtemp(prefix="study-words-")) if made else Path(args["--work"]).resolve()
    work.mkdir(parents=True, exist_ok=True)
    run = L.Run(program, owner, work, limit, "add-device")
    lines = sys.stdout = Lines(sys.stdout)
    try:
        measure(L, run, blobs, only, limit)
    finally:
        sys.stdout = lines.out
        for node in L.NODES:
            node.stop()
        if made:
            shutil.rmtree(work, ignore_errors=True)
        else:
            print("the homes and every node's own words are kept in %s" % work, file=sys.stderr)
    return 1 if lines.missed else 0


def measure(L, run, blobs, only, limit):
    a, b = L.Node(run, "a", 24700), L.Node(run, "b", 24800)
    given = [str(store) for store in stores()]
    for node, listed in ((a, [{"path": store, "place": "self"} for store in given]), (b, [])):
        home = node.home / "study"
        home.mkdir(parents=True, exist_ok=True)
        value = {"spec": L.SPEC, "every_seconds": 5, "blobs": [str(blobs)], "stores": listed}
        (home / "stores.json").write_text(json.dumps(value) + "\n")

    # ---- G2
    a.start("none")
    if a.wait("/study/v1/status", 180)[0] is None:
        raise SystemExit("node a did not answer")
    iss = a.json("/study/v1/status")["iss"]
    run.words("identity", "create", "--backend", "software", "--home", str(a.home))
    session = run.claim(a, a.home)
    claimed = time.monotonic()
    print("G2 node a has %d stores at self and one blob folder, and is claimed by an owner whose key is in its home"
          % len(given))
    first = quiet = None
    while time.monotonic() - claimed < 1200:
        report = a.report() or {}
        got = report.get("stores") or []
        if report.get("refused") is None and len(got) == len(given) and all(s["refused"] is None and s["lines"] is not None for s in got):
            count = {
                "lines": sum(s["lines"] for s in got),
                "signed": sum(len(s["signed"]) + len(s["followed"]) for s in got),
                "followed": sum(len(s["followed"]) for s in got),
                "unchanged": sum(s["unchanged"] for s in got),
                "not_held": sum(len(s["not_held"]) for s in got),
                "cites_unsigned": sum(len(s["cites_unsigned"]) for s in got),
                "at": report.get("at"),
            }
            if first is None and count["signed"]:
                first = count
                print("G2 %.0f s after the claim, the first round that signed: %d lines, %d signed, %d of them after a row "
                      "they cite, %d with a row already, %d not held, %d that cite a line with no row"
                      % (time.monotonic() - claimed, count["lines"], count["signed"], count["followed"], count["unchanged"],
                         count["not_held"], count["cites_unsigned"]))
            elif first is not None and count["at"] != first["at"]:
                quiet = count
                print("G2 %.0f s after the claim, the next round: %d lines, %d signed, %d with a row already, %d not held, "
                      "%d that cite a line with no row"
                      % (time.monotonic() - claimed, count["lines"], count["signed"], count["unchanged"], count["not_held"],
                         count["cites_unsigned"]))
                break
        time.sleep(0.5)
    if first is None or quiet is None:
        print("G2 MISSED: node a made no round that signed and then another within 1200 s of the claim. Its report: %s"
              % json.dumps(a.report())[:900])
        return
    rows, concluded = a.signer(iss)
    every = first["signed"] == first["lines"] and first["not_held"] == 0 and first["cites_unsigned"] == 0
    none = quiet["signed"] == 0 and quiet["unchanged"] == quiet["lines"] == first["lines"]
    print("G2 node a's report gives its own key %d rows, %d concluded" % (rows, concluded))
    print("G2 the bar was every line, then none: %s" % ("met" if every and none and rows == concluded == first["lines"] else "MISSED"))
    mine = words_of(a)
    told = [json.loads(line) for line in (mine or "").splitlines()]
    full = sum(1 for line in told if line["held"] == line["digests"])
    checked = sum(1 for line in told if line["words"] is True)
    found = sum(1 for line in told if line["findings"])
    failing = sum(1 for line in told if line["fails"])
    print("G2 node a's words.jsonl has %d lines: %d with every digest held, %d whose record was checked, %d with a finding, "
          "%d whose record fails" % (len(told), full, checked, found, failing))
    if "G4" not in only:
        return

    # ---- G4
    b.start("127.0.0.1:%d" % a.port)
    if b.wait("/study/v1/status", 180)[0] is None:
        raise SystemExit("node b did not answer")
    if not run.joined(a, b, session):
        print("G4 MISSED: node b did not join")
        return
    joined = time.monotonic()
    print("G4 node b, which has no store, is joined to node a's owner by pairing")
    seen, began, full, last = (0, 0), None, None, 0.0
    while time.monotonic() - joined < limit:
        now = b.signer(iss)
        t = time.monotonic() - joined
        if began is None and now[0]:
            began = t
            print("G4 %7.1f s after the join, node b's report first gives node a's key a row: the clock starts" % t)
        if now != seen and (t - last >= 15 or now == (rows, concluded)):
            print("G4   %7.1f s after the first row: node b's report gives node a's key %d rows, %d concluded"
                  % (t - (began or t), now[0], now[1]))
            last = t
        seen = now
        if now == (rows, concluded):
            full = t - began
            break
        if a.proc.poll() is not None or b.proc.poll() is not None:
            print("G4 a node ended: a %s, b %s" % (a.proc.poll(), b.proc.poll()))
            break
        time.sleep(0.5)
    if full is None:
        print("G4 MISSED: %d s after the join node b's report gives node a's key %d rows, %d concluded, of %d and %d"
              % (limit, seen[0], seen[1], rows, concluded))
        return
    print("G4 every row node a signed is held and concluded at node b %.1f s after its first: %d rows" % (full, rows))
    print("G4 the bar was all of them within %d s of the first: %s" % (G4_BAR, "met" if full <= G4_BAR else "MISSED"))
    if "G5" not in only:
        print("G4 node b's store file, read once node b had stopped, holds of node a's key's study rows: %s"
              % json.dumps(b.file(iss), sort_keys=True))
        return

    # ---- G5
    time.sleep(G5_WAIT)
    theirs, mine = words_of(b), words_of(a)
    if theirs is None or mine is None:
        print("G5 MISSED: a node has no words.jsonl: a %s, b %s" % (mine is not None, theirs is not None))
        return
    told = [json.loads(line) for line in theirs.splitlines()]
    full = sum(1 for line in told if line["held"] == line["digests"])
    print("G5 %d s after the last row, node b's words.jsonl has %d lines, %d with every digest held; node a's has %d lines"
          % (G5_WAIT, len(told), full, len(mine.splitlines())))
    same = theirs == mine
    if not same:
        ours, others = set(mine.splitlines()), set(theirs.splitlines())
        print("G5 lines of node a's that node b's has not: %d; of node b's that node a's has not: %d"
              % (len(ours - others), len(others - ours)))
        for line in sorted(others - ours)[:10]:
            print("G5   node b alone: %s" % line[:400])
        for line in sorted(ours - others)[:10]:
            print("G5   node a alone: %s" % line[:400])
    met = same and len(told) == rows and full == len(told)
    print("G5 the bar was a line for each row, each with every digest held, and the first node's findings: the two files "
          "are %s: %s" % ("the same bytes" if same else "not the same bytes", "met" if met else "MISSED"))
    print("G5 node b's store file, read once node b had stopped, holds of node a's key's study rows: %s"
          % json.dumps(b.file(iss), sort_keys=True))


def main(argv):
    if argv[:1] == ["gather"]:
        lines = sys.stdout = Lines(sys.stdout)
        try:
            gather(argv[1:])
        finally:
            sys.stdout = lines.out
        return 1 if lines.missed else 0
    if argv[:1] == ["nodes"]:
        return nodes(argv[1:])
    raise SystemExit(__doc__)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
