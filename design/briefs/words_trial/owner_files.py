"""A sealed trial for brief 3: CIRISServer's own file routes for an owner, on two real nodes on loopback.

usage: python3 -I owner_files.py PROGRAM OWNER WORK

PROGRAM is the module's node program and OWNER the owner's program, as `harness/links_node.py` takes them. An owner
claims node a, writes three files through `POST /v1/files` with no room named, and reads them back. Node b joins the
owner by pairing, the owner logs in there, and the files are asked of node b. It prints what was seen, and never a
key, a PIN or a session. Nothing here is a measurement of time: other work ran beside it.
"""
import base64
import hashlib
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "harness"))   # as run: the path written out
import links_node as L  # noqa: E402


def noise(seed, n):
    out, i = b"", 0
    while len(out) < n:
        out += hashlib.sha256(("%s %d" % (seed, i)).encode()).digest()
        i += 1
    return out[:n]


def shape(value, depth=0):
    """A value with its long texts cut, so that a line stays a line and no long secret-like text is printed."""
    if isinstance(value, dict):
        return {k: shape(v, depth + 1) for k, v in value.items()} if depth < 3 else "{%d members}" % len(value)
    if isinstance(value, list):
        return [shape(v, depth + 1) for v in value[:3]] + (["... %d in all" % len(value)] if len(value) > 3 else [])
    if isinstance(value, str) and len(value) > 80:
        return value[:24] + "... (%d characters)" % len(value)
    return value


def say(label, status, body):
    try:
        value = json.loads(body)
    except ValueError:
        value = body[:200].decode(errors="replace")
    print("%s: %s %s" % (label, status, json.dumps(shape(value), sort_keys=True)[:900]))
    return value if isinstance(value, dict) else {}


def read_back(base, row, token):
    """The status, and the bytes the node gives for a file row: `GET /v1/files/ROW` answers JSON with `data_base64`."""
    status, body = L.http("GET", base + "/v1/files/%s" % row, token=token, timeout=120)
    if status != 200:
        return status, body
    try:
        value = json.loads(body)
        data = value.get("data_base64")
        return status, base64.b64decode(data) if isinstance(data, str) else b""
    except (ValueError, AttributeError):
        return status, b""


def in_store(home, digests):
    """Which of DIGESTS (hex) the node's store file names in its table of blobs, read once the node has stopped."""
    import sqlite3
    try:
        db = sqlite3.connect("file:%s/data/ciris_engine.db?mode=ro" % home, uri=True)
        held = {}
        for d in digests:
            rows = db.execute("select storage_kind, size_bytes, cohort_scope, crypto_tier from federation_blobs "
                              "where sha256 = ? or sha256 = ?", (d, bytes.fromhex(d))).fetchall()
            held[d[:12]] = rows
        files = db.execute("select placement, count(*) from ceg_statements where family = 'file:.version' group by placement").fetchall()
        acks = db.execute("select placement, count(*) from ceg_statements where family = 'custody:.kind' group by placement").fetchall()
        db.close()
        return held, files, acks
    except sqlite3.Error as e:
        return "not read (%s)" % e, None, None


def main(argv):
    program, owner, work = Path(argv[0]).resolve(), Path(argv[1]).resolve(), Path(argv[2]).resolve()
    L.seal()
    work.mkdir(parents=True, exist_ok=True)
    run = L.Run(program, owner, work, 300, "add-device")
    try:
        a, b = L.Node(run, "a", 25200), L.Node(run, "b", 25300)
        a.config(0, [])
        b.config(0, [])
        a.start("none")
        if a.wait("/study/v1/status", 180)[0] is None:
            raise SystemExit("node a did not answer")
        run.words("identity", "create", "--backend", "software", "--home", str(a.home))
        session = run.claim(a, a.home)
        print("node a is claimed by an owner whose key is in its home")

        say("node a, GET /v1/drive before any file", *L.http("GET", a.base + "/v1/drive", token=session))
        files = [
            ("words.small.json", b'{"spec":"ciris/study/0","type":"statement","id":"words.owner.file","statement":"a record"}'),
            ("words.blob.bin", noise("owner files blob", 20000)),
            ("words.large.bin", noise("owner files large", 582665)),
        ]
        status, body = L.http("POST", a.base + "/v1/communities", token=session, timeout=60,
                              body={"name": "study words trial", "private": False})
        room = say("node a, POST /v1/communities, a room that is not private", status, body)
        public = room.get("community_id") or room.get("id")
        made = []
        for where, to in (("no room named", None), ("the room that is not private", public)):
            for name, data in files:
                data = data + where.encode()          # other bytes in each room
                body = {"name": name, "format": "application/octet-stream", "data_base64": base64.b64encode(data).decode()}
                if to:
                    body["community_id"] = to
                status, answer = L.http("POST", a.base + "/v1/files", token=session, timeout=180, body=body)
                said = say("node a, POST /v1/files, %d bytes, %s" % (len(data), where), status, answer)
                if status == 201:
                    made.append((where + ", " + name, data, said.get("attestation_id"), said.get("community_id")))
        rooms = sorted({room for _, _, _, room in made})
        print("the files went to %d room(s)" % len(rooms))
        for name, data, row, _ in made:
            status, got = read_back(a.base, row, session)
            print("node a, GET /v1/files/ROW for %s: %s, %d bytes, the same bytes: %s" % (name, status, len(got), got == data))
            said = say("node a, GET /v1/files/ROW/custody for %s" % name,
                       *L.http("GET", a.base + "/v1/files/%s/custody" % row, token=session))
            print("    the digest it gives is the SHA-256 of the bytes written: %s; its size %s, the bytes written %d"
                  % (said.get("sha256") == hashlib.sha256(data).hexdigest(), said.get("size"), len(data)))
        say("node a, GET /v1/communities", *L.http("GET", a.base + "/v1/communities", token=session))
        status, body = L.http("GET", a.base + "/v1/files/%s" % made[0][2])
        print("node a, the first file asked with no session: %s" % status)

        b.start("127.0.0.1:%d" % a.port)
        if b.wait("/study/v1/status", 180)[0] is None:
            raise SystemExit("node b did not answer")
        if not run.joined(a, b, session):
            return 1
        joined = time.monotonic()
        said = run.words("login", "--backend", "software", "--home", str(a.home), "--target-url", b.base)
        there = json.loads(said[said.index("{"):])["access_token"]
        print("node b is joined to node a's owner by pairing, and the owner is logged in at node b")
        left = {name: (data, row) for name, data, row, _ in made}
        last = {}
        while left and time.monotonic() - joined < 300:
            for name in sorted(left):
                data, row = left[name]
                status, body = read_back(b.base, row, there)
                now = (status, len(body) if status == 200 else body[:120], body == data)
                if last.get(name) != now:
                    last[name] = now
                    print("  %6.1f s after the join: node b, GET /v1/files/ROW for %s: %s, %d bytes, the same bytes: %s"
                          % (time.monotonic() - joined, name, status, len(body) if status == 200 else 0, body == data))
                    if status != 200:
                        print("      it says: %s" % body[:300].decode(errors="replace"))
                if status == 200 and body == data:
                    del left[name]
            time.sleep(1)
        print("node b gave back %d of the %d files, each with the bytes node a was given" % (len(made) - len(left), len(made)))
        say("node b, GET /v1/communities", *L.http("GET", b.base + "/v1/communities", token=there))
        digests = [hashlib.sha256(data).hexdigest() for _, data, _, _ in made]
        for node in (a, b):
            node.stop()
            held, rows, acks = in_store(node.home, digests)
            print("node %s's store file, read once the node had stopped: file rows by placement %s; receipts by placement %s"
                  % (node.name, rows, acks))
            if isinstance(held, dict):
                for (name, data, _, _), d in zip(made, digests):
                    print("    %s (%d bytes): the SHA-256 of the bytes written is named in its table of blobs: %s"
                          % (name, len(data), held[d[:12]] or "no"))
            else:
                print("    %s" % held)
        return 0
    finally:
        for node in L.NODES:
            node.stop()
        print("the homes and every node's own words are kept in %s" % work, file=sys.stderr)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
