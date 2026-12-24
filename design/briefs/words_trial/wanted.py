"""Counts the files the stores want, going by every record and going by the records that have a row. Code only. Reads only.

usage: python3 -I wanted.py ROOT

ROOT is a checkout of this repository. A record's files are taken by the repository's own checker, `format/study.py`
(`refs`). A store holds a digest where its `files.jsonl` gives it a path: the file there is not hashed again here.
"""
import json
import pathlib
import sys


def main(argv):
    root = pathlib.Path(argv[0])
    sys.path.insert(0, str(root / "format"))
    import study
    every, rowed_only, records, with_row = set(), set(), 0, 0
    stores = sorted(p.parent for p in root.glob("fields/*/*/store/rows.jsonl"))
    for store in stores:
        files = {}
        for line in (store / "files.jsonl").read_text().splitlines() if (store / "files.jsonl").exists() else []:
            x = json.loads(line)
            files[x["digest"]] = x
        held = {d for d, x in files.items() if isinstance(x.get("path"), str)}
        rowed = {json.loads(line)["payload"]["record"] for line in (store / "rows.jsonl").read_text().splitlines()}
        for p in sorted((store / "records").glob("*.json")):
            want = {"sha-256:" + x["file"]["value"] for x in study.refs(json.loads(p.read_bytes())) if "file" in x} - held
            records += 1
            every |= want
            if p.stem in rowed:
                with_row += 1
                rowed_only |= want
    print("%d stores, %d records, %d of them with a row" % (len(stores), records, with_row))
    print("files a record references and its store does not hold: %d going by every record, %d going by the records "
          "that have a row; in the first and not in the second: %d" % (len(every), len(rowed_only), len(every - rowed_only)))


if __name__ == "__main__":
    main(sys.argv[1:])
