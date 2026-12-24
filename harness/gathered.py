#!/usr/bin/env python3
"""The copy this repository keeps of the files its stores' records reference and no store here holds.

    python3 -I harness/gathered.py check    what the stores want, beside what gathered/blobs holds. Nothing is written
    python3 -I harness/gathered.py list     write gathered/files.tsv again, from the stores' lines and the folder

A record names a file by its SHA-256. Where a store does not hold that file, its `files.jsonl` gives the places it
was found at: a repository, a commit and a path. `gathered/blobs/` keeps the bytes of each such file under its
digest, so that the evidence stays readable if a place is lost. The files are other repositories' own. None is
edited here, and `harness/test_store.py` holds each to its name.

What the stores want is counted as `harness/words_node.py` counts it for G1: by `refs` of the repository's own
checker, `format/study.py`. Neither command fetches anything. A file the stores want and the folder lacks is fetched
by `study-words gather --to DIR` (`rust/node/words`), with DIR outside this repository: `gathered/README.md` says how.

`check` ends with 1 where the folder lacks a file the stores want, or holds one whose bytes are not its name, and
else with 0. A file the folder holds and no store wants any more is printed and is no fault: nothing is removed.

`list` gives each kept file one place: the one in the line of the first store, in the order of their paths, that
wants it. The stores' own lines have every place.

Code only: no model is called, nothing is fetched and nothing is paid for.
"""
import json
import sys
from pathlib import Path

# Run with -I, the folder of this file is not looked in for a module, so it is named.
sys.path.insert(0, str(Path(__file__).resolve().parent))
import words_node

ROOT = Path(__file__).resolve().parent.parent
KEPT = ROOT / "gathered"
COLUMNS = ("sha256", "bytes", "repository", "commit", "path", "date of that commit", "kind", "wanted by")


def places():
    """For each file a record references and its own store does not hold: the stores that want it, and the line
    that the first of them has for it."""
    sys.path.insert(0, str(ROOT / "format"))
    import study
    found = {}
    for store in words_node.stores():
        lines, held = {}, set()
        listing = store / "files.jsonl"
        for line in listing.read_text().splitlines() if listing.exists() else []:
            entry = json.loads(line)
            lines[entry["digest"]] = entry
            if isinstance(entry.get("path"), str):
                held.add(entry["digest"])
            else:
                held.discard(entry["digest"])
        name = str(store.parent.relative_to(ROOT / "fields"))
        for path in sorted((store / "records").glob("*.json")):
            for ref in study.refs(json.loads(path.read_bytes())):
                digest = "sha-256:" + ref["file"]["value"] if "file" in ref else None
                if digest is None or digest in held:
                    continue
                at = found.setdefault(ref["file"]["value"], {"stores": [], "line": lines.get(digest)})
                if name not in at["stores"]:
                    at["stores"].append(name)
    return found


def check():
    want, records = words_node.wanted()
    good, other, size = words_node.folder(KEPT / "blobs")
    print("%d stores, %d records; they reference %d files that their own store does not hold"
          % (len(words_node.stores()), records, len(want)))
    print("gathered/blobs holds %d files under their own SHA-256, %d bytes: %d of the %d wanted"
          % (len(good), size, len(want & good), len(want)))
    for name in other:
        print("  WRONG    %s: its bytes are not its name, or it is no file" % name)
    for name in sorted(want - good):
        print("  lacking  %s" % name)
    for name in sorted(good - want):
        print("  kept     %s: no store wants it any more" % name)
    return 1 if other or want - good else 0


def write_list():
    found = places()
    good, other, _ = words_node.folder(KEPT / "blobs")
    if other:
        raise SystemExit("gathered/blobs has %d entries whose bytes are not their name. Nothing was written." % len(other))
    rows = []
    for name in sorted(good):
        at = found.get(name) or {"stores": [], "line": None}
        line = at["line"] or {}
        rows.append((name, str((KEPT / "blobs" / name).stat().st_size), line.get("repo", ""), line.get("commit", ""),
                     line.get("at", ""), line.get("date", ""), line.get("kind", ""), ", ".join(at["stores"])))
    for row in rows:
        if any("\t" in cell or "\n" in cell for cell in row):
            raise SystemExit("a line of a store has a tab or a line end in it: %s. Nothing was written." % row[0])
    text = "".join("\t".join(row) + "\n" for row in [COLUMNS, *rows])
    (KEPT / "files.tsv").write_text(text, encoding="utf-8")
    print("gathered/files.tsv: %d files, %d of them with a place and %d that no store wants any more"
          % (len(rows), sum(1 for row in rows if row[2]), sum(1 for row in rows if not row[7])))
    return 0


def main(argv):
    if argv == ["check"]:
        return check()
    if argv == ["list"]:
        return write_list()
    raise SystemExit(__doc__)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
