#!/usr/bin/env python3
"""The first measurements of design/briefs/NODE.md, part 6, that start a node: F5, F1 and F2.

    python3 -I harness/links_node.py --program PATH --owner PATH [--only F5,F1,F2] [--work DIR] [--limit SECONDS]
                                     [--join add-device|claim-remote]

F1 joins the second node to the first node's owner the way `--join` says: `add-device` is the pairing that
CIRISServer's `tests/add_device_v62.rs` drives, and `claim-remote` is `POST /v1/setup/claim-remote` on the first node.

PROGRAM is `ciris-study-node`, the node with the Study adapter. OWNER is the program `owner` of `rust/node/links`:
CIRISServer's own `identity create`, `claim` and `login`, and nothing else of it. The first two are used here.

Every node is started on 127.0.0.1, with `--bootstrap` naming another node of the same run, or `none` (choice 17 of
the brief). Before anything is started, this program moves itself into a network namespace of its own, which has the
loopback interface and no other, and it stops if an address outside can still be reached. So no node of a run can
dial anyone, whatever it would do elsewhere. A node is given none of the caller's environment.

It prints what was measured, and never a key, a PIN or a session. Where a run is kept, its folder is named on the
error stream, so that no line printed names a folder of the machine. It ends with 1 where a bar was missed, and else
with 0. Code only: no model is called, nothing is fetched and nothing is paid for.
"""
import errno
import fcntl
import json
import os
import shutil
import socket
import sqlite3
import struct
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = "ciris/study-node/0"
FAMILIES = ("study:statement", "study:comparison", "study:link", "study:use")
# An address kept for documents (RFC 5737): nobody answers there, and nothing real is dialled by asking for it.
OUTSIDE = ("192.0.2.1", 443)
OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))
NODES = []


def seal():
    """Moves this process into a network namespace with loopback alone, or stops."""
    if not hasattr(os, "unshare"):
        raise SystemExit("this needs Python 3.12 or later, for os.unshare. Nothing was started.")
    try:
        os.unshare(os.CLONE_NEWNET)
    except OSError as e:
        raise SystemExit("a network namespace could not be made (%s). Nothing was started." % e)
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    get, put, up = 0x8913, 0x8914, 0x1
    flags = struct.unpack("16sH", fcntl.ioctl(s, get, struct.pack("16sH", b"lo", 0))[:18])[1]
    fcntl.ioctl(s, put, struct.pack("16sH", b"lo", flags | up))
    s.close()
    names = [name for _, name in socket.if_nameindex()]
    if names != ["lo"]:
        raise SystemExit("the namespace has %s and not loopback alone. Nothing was started." % names)
    probe = socket.socket()
    probe.settimeout(2)
    try:
        probe.connect(OUTSIDE)
    except OSError as e:
        if e.errno != errno.ENETUNREACH:
            raise SystemExit("an address outside was not refused as unreachable (%s). Nothing was started." % e)
    else:
        raise SystemExit("an address outside was reached. Nothing was started.")
    finally:
        probe.close()
    here = socket.socket()
    here.bind(("127.0.0.1", 0))
    here.listen(1)
    there = socket.socket()
    there.connect(here.getsockname())
    there.close()
    here.close()
    print("sealed: the namespace has the interface lo alone, and %s is unreachable from it" % OUTSIDE[0])


def http(method, url, body=None, token=None, timeout=10):
    """The status and the body, or no status and the error's words."""
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(url, method=method, data=data)
    if data is not None:
        request.add_header("Content-Type", "application/json")
    if token:
        request.add_header("Authorization", "Bearer " + token)
    try:
        with OPENER.open(request, timeout=timeout) as answer:
            return answer.status, answer.read()
    except urllib.error.HTTPError as e:
        return e.code, e.read()
    except (urllib.error.URLError, OSError) as e:
        return None, str(e).encode()


class Node:
    def __init__(self, run, name, port):
        self.run, self.name, self.port = run, name, port
        self.home = run.work / name
        self.base = "http://127.0.0.1:%d" % (port + 1)
        self.proc = None
        self.started = None
        NODES.append(self)

    def config(self, every, stores):
        folder = self.home / "study"
        folder.mkdir(parents=True, exist_ok=True)
        value = {"spec": SPEC, "every_seconds": every, "stores": stores}
        (folder / "stores.json").write_text(json.dumps(value) + "\n")

    def start(self, bootstrap):
        self.home.mkdir(parents=True, exist_ok=True)
        out = open(self.run.work / (self.name + ".out"), "ab")
        self.proc = subprocess.Popen(
            [str(self.run.program), "--home", str(self.home), "--listen", "127.0.0.1:%d" % self.port,
             "--bootstrap", bootstrap],
            stdin=subprocess.DEVNULL, stdout=out, stderr=out, env=self.run.env, cwd=str(self.run.work))
        self.started = time.monotonic()

    def stop(self):
        if self.proc is None or self.proc.poll() is not None:
            return
        self.proc.terminate()
        try:
            self.proc.wait(timeout=30)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            self.proc.wait()

    def get(self, path, token=None):
        return http("GET", self.base + path, token=token)

    def wait(self, path, limit):
        """Seconds from the node's start until PATH answers 200, and the body. None where it does not in time."""
        while time.monotonic() - self.started < limit:
            if self.proc.poll() is not None:
                raise SystemExit("node %s ended with %s before it answered %s. Its words are in %s.out, in the "
                                 "run's folder" % (self.name, self.proc.returncode, path, self.name))
            status, body = self.get(path)
            if status == 200:
                return time.monotonic() - self.started, body
            time.sleep(0.25)
        return None, b""

    def json(self, path, token=None):
        status, body = self.get(path, token)
        if status != 200:
            raise SystemExit("node %s answered %s with %s" % (self.name, path, status))
        return json.loads(body)

    def report(self):
        try:
            return json.loads((self.home / "study" / "report.json").read_text())
        except (OSError, ValueError):
            return None

    def signer(self, iss):
        """The rows and the concluded rows this node's report gives for a signer."""
        report = self.report()
        for one in (report or {}).get("signers", []):
            if one["iss"] == iss:
                return one["rows"], one["concluded"]
        return 0, 0

    def file(self, iss):
        """What this node's store file holds of a signer's study rows, by placement, once the node has stopped.

        It is asked of the file and not of the module, so that a count does not rest on the module's read alone.
        The table and its columns are CIRISPersist's own, as they are at the revision the module is built on."""
        self.stop()
        path = self.home / "data" / "ciris_engine.db"
        try:
            db = sqlite3.connect("file:%s?mode=ro" % path, uri=True)
            marks = ",".join("?" for _ in FAMILIES)
            rows = db.execute("select placement, count(*) from ceg_statements where iss = ? and family in (%s) "
                              "group by placement" % marks, (iss, *FAMILIES)).fetchall()
            db.close()
        except sqlite3.Error as e:
            return "not read (%s)" % e
        return {str(place): n for place, n in rows}

    def answers(self, iss):
        """The lines of this node's own read, `study/records.jsonl`, for a signer: each record with its answer."""
        try:
            text = (self.home / "study" / "records.jsonl").read_text()
        except OSError:
            return {}
        lines = [json.loads(line) for line in text.splitlines() if line]
        return {(one["dimension"], one["record"]): one for one in lines if one["signer"] == iss}


class Run:
    def __init__(self, program, owner, work, limit, join):
        self.program, self.owner, self.work, self.limit, self.join = program, owner, work, limit, join
        for name in ("user", "tmp"):
            (work / name).mkdir(parents=True, exist_ok=True)
        self.env = {"PATH": "/usr/bin:/bin", "HOME": str(work / "user"), "TMPDIR": str(work / "tmp"), "RUST_LOG": "info"}

    def words(self, *args):
        """Runs the owner's program, and gives what it printed. Its words are kept in a file and not printed."""
        done = subprocess.run([str(self.owner), *args], stdin=subprocess.DEVNULL, capture_output=True, env=self.env,
                              cwd=str(self.work), timeout=180)
        with open(self.work / "owner.out", "ab") as kept:
            kept.write(b"--- " + " ".join(args[:2]).encode() + b"\n" + done.stderr)
        if done.returncode != 0:
            raise SystemExit("`owner %s` ended with %s. Its words are in owner.out, in the run's folder"
                             % (" ".join(args[:2]), done.returncode))
        return done.stdout.decode()

    def claim(self, node, owner_home):
        """The owner whose key is in OWNER_HOME claims the node, as CIRISServer's own tests do. The session."""
        code = node.json("/v1/federation/node-code")["code"]
        pin_file = node.json("/v1/setup/status")["data"]["claim_pin_file"]
        said = self.words("claim", "--backend", "software", "--home", str(owner_home), "--node-code", code,
                          "--claim-pin-file", pin_file, "--target-url", node.base)
        if "claim accepted" not in said:
            raise SystemExit("the claim of node %s was not accepted" % node.name)
        return json.loads(said[said.index("{"):])["access_token"]

    def linked(self, a, b, limit=120):
        """Waits until each node's mesh shows a route in force, as the server's own test of two nodes does."""
        start = time.monotonic()
        while time.monotonic() - start < limit:
            both = True
            for node in (a, b):
                status, body = node.get("/v1/mesh/node")
                routes = json.loads(body).get("routes", {}) if status == 200 else {}
                both = both and any(r.get("in_force") is True for r in routes.values())
            if both:
                return time.monotonic() - start
            time.sleep(0.5)
        return None

    def joined(self, a, b, session):
        """Joins node b to node a's owner. False, with a line printed, where it does not come about."""
        if self.join == "claim-remote":
            code = b.json("/v1/federation/node-code")["code"]
            pin = Path(b.json("/v1/setup/status")["data"]["claim_pin_file"]).read_text().strip()
            status, body = http("POST", a.base + "/v1/setup/claim-remote", token=session, timeout=120,
                                body={"node_code": code, "claim_pin": pin, "cohort_scope": "self", "target_url": b.base})
            if status != 200:
                print("F1 MISSED: node a answered the claim of node b with %s: %s"
                      % (status, body.decode(errors="replace")[:600]))
                return False
            flags = {k: v for k, v in json.loads(body).items() if isinstance(v, bool)}
            print("F1 node a answered the claim of node b with 200; what it says is so or not: %s" % json.dumps(flags, sort_keys=True))
            return True
        took = self.linked(a, b)
        if took is None:
            print("F1 MISSED: the two nodes showed no route in force to each other within 120 s")
            return False
        time.sleep(5)
        status, body = http("POST", a.base + "/v1/self/add-device", token=session, body={})
        if status != 200:
            print("F1 MISSED: node a answered `add a device` with %s: %s" % (status, body.decode(errors="replace")[:400]))
            return False
        status, body = http("POST", b.base + "/v1/setup/add-device",
                            body={"code": json.loads(body)["code"], "label": "node b", "device_class": "laptop"})
        if status != 202:
            print("F1 MISSED: node b answered the join with %s: %s" % (status, body.decode(errors="replace")[:400]))
            return False
        start, link = time.monotonic(), None
        while link is None and time.monotonic() - start < 120:
            status, body = http("GET", a.base + "/v1/self/add-device", token=session)
            held = [r for r in (json.loads(body).get("requests") or []) if r.get("state") == "held"] if status == 200 else []
            link = held[0]["link"] if held else None
            if link is None:
                time.sleep(0.5)
        if link is None:
            status, body = b.get("/v1/setup/add-device")
            print("F1 MISSED: node a held no join within 120 s. Node b says: %s" % body.decode(errors="replace")[:400])
            return False
        status, body = http("POST", a.base + "/v1/self/add-device/%d/confirm" % link, token=session, body={})
        if status != 200:
            print("F1 MISSED: node a answered the confirm with %s: %s" % (status, body.decode(errors="replace")[:400]))
            return False
        start, end = time.monotonic(), {}
        while time.monotonic() - start < 180:
            status, body = b.get("/v1/setup/add-device")
            end = json.loads(body) if status == 200 else {}
            if end.get("state") not in (None, "dialling", "waiting_for_owner", "seating"):
                break
            time.sleep(0.5)
        said = {k: end.get(k) for k in ("state", "seated_at_owner", "node_owner", "node_owner_reason_id")}
        print("F1 node b's join ended %.1f s after the owner's confirm: %s" % (time.monotonic() - start, json.dumps(said, sort_keys=True)))
        return end.get("state") == "seated"

    def f5(self):
        node = Node(self, "f5", 24100)
        node.start("none")
        health, _ = node.wait("/health", self.limit)
        status, body = node.wait("/study/v1/status", self.limit)
        node.stop()
        if status is None:
            print("F5 MISSED: no answer to /study/v1/status within %d s (/health after %s s)" % (self.limit, health))
            return
        print("F5 a node started in a new home with --bootstrap none answered /health after %.1f s and "
              "/study/v1/status after %.1f s: %s" % (health, status, body.decode()))
        print("F5 the bar was 60 s: %s" % ("met" if status <= 60 else "MISSED"))

    def f1(self, store):
        a, b = Node(self, "a", 24200), Node(self, "b", 24300)
        a.config(5, [{"path": str(store), "place": "self"}])
        b.config(5, [])
        a.start("none")
        if a.wait("/study/v1/status", 180)[0] is None:
            raise SystemExit("node a did not answer")
        iss = a.json("/study/v1/status")["iss"]
        before = a.report()
        print("F1 node a, before it has an owner: the round is refused %s" % json.dumps((before or {}).get("refused")))
        self.words("identity", "create", "--backend", "software", "--home", str(a.home))
        session = self.claim(a, a.home)
        claimed = time.monotonic()
        print("F1 node a is claimed by an owner whose key is in its home")
        lines = signed = None
        while time.monotonic() - claimed < 180:
            report = a.report()
            stores = (report or {}).get("stores") or []
            if report and report.get("refused") is None and stores and stores[0]["refused"] is None \
                    and stores[0]["lines"] is not None and not stores[0]["signed"] and not stores[0]["followed"] \
                    and stores[0]["unchanged"] > 0:
                lines, signed = stores[0]["lines"], stores[0]["unchanged"]
                break
            time.sleep(0.5)
        if signed is None:
            print("F1 MISSED: node a signed nothing within 180 s of the claim. Its report: %s" % json.dumps(a.report()))
            return
        rows, concluded = a.signer(iss)
        store_report = a.report()["stores"][0]
        print("F1 node a signed the store within %.0f s of the claim: %d lines, %d with a row, %d not held, "
              "%d that cite a line with no row; its report gives its own key %d rows, %d concluded"
              % (time.monotonic() - claimed, lines, signed, len(store_report["not_held"]),
                 len(store_report["cites_unsigned"]), rows, concluded))
        b.start("127.0.0.1:%d" % a.port)
        if b.wait("/study/v1/status", 180)[0] is None:
            raise SystemExit("node b did not answer")
        if not self.joined(a, b, session):
            return
        joined = time.monotonic()
        print("F1 node b is joined to node a's owner by %s: the clock starts" % self.join)
        seen, full = (0, 0), None
        while time.monotonic() - joined < self.limit:
            now = b.signer(iss)
            if now != seen:
                seen = now
                print("F1   %6.1f s: node b's report gives node a's key %d rows, %d concluded"
                      % (time.monotonic() - joined, now[0], now[1]))
            if now == (rows, concluded):
                full = time.monotonic() - joined
                break
            if a.proc.poll() is not None or b.proc.poll() is not None:
                print("F1 a node ended: a %s, b %s" % (a.proc.poll(), b.proc.poll()))
                break
            time.sleep(0.5)
        for node in (a, b):
            status, body = node.get("/v1/mesh/node")
            routes = json.loads(body).get("routes", {}) if status == 200 else {}
            in_force = sum(1 for r in routes.values() if r.get("in_force") is True)
            print("F1 node %s: /v1/mesh/node answers %s, with %d routes, %d in force" % (node.name, status, len(routes), in_force))
        if full is None:
            print("F1 MISSED: after %d s node b's report gives node a's key %d rows, %d concluded, of %d and %d"
                  % (self.limit, seen[0], seen[1], rows, concluded))
            return
        time.sleep(6)
        mine, theirs = a.answers(iss), b.answers(iss)
        print("F1 node b's own read gives node a's key %d answers, and node a's gives it %d: %s"
              % (len(theirs), len(mine), "the same lines" if mine == theirs else "NOT the same lines"))
        file = b.file(iss)
        print("F1 node b's store file, read once node b had stopped, holds of node a's key's study rows: %s"
              % json.dumps(file, sort_keys=True))
        print("F1 every row node a signed at self is held and concluded at node b %.1f s after node b was joined: "
              "%d rows" % (full, rows))
        met = full <= 120 and mine == theirs and file == {"self": rows}
        print("F1 the bar was all of them within 120 s: %s" % ("met" if met else "MISSED"))

    def f2(self, wide, narrow):
        """A stranger's node: every row of the store at `federation`, and none of the store at `self`."""
        a, c = Node(self, "a2", 24400), Node(self, "c", 24500)
        a.config(5, [{"path": str(wide), "place": "federation"}, {"path": str(narrow), "place": "self"}])
        c.config(5, [])
        a.start("none")
        if a.wait("/study/v1/status", 180)[0] is None:
            raise SystemExit("node a did not answer")
        iss = a.json("/study/v1/status")["iss"]
        self.words("identity", "create", "--backend", "software", "--home", str(a.home))
        self.claim(a, a.home)
        c.start("127.0.0.1:%d" % a.port)
        if c.wait("/study/v1/status", 180)[0] is None:
            raise SystemExit("node c did not answer")
        self.words("identity", "create", "--backend", "software", "--home", str(c.home))
        self.claim(c, c.home)
        print("F2 node a and node c are each claimed by an owner of its own, whose key is in its home")
        start, stores = time.monotonic(), []
        while time.monotonic() - start < 180:
            stores = (a.report() or {}).get("stores") or []
            if len(stores) == 2 and all(s["refused"] is None and s["lines"] and s["unchanged"] == s["lines"] for s in stores):
                break
            time.sleep(0.5)
        else:
            print("F2 MISSED: node a did not sign both stores within 180 s. Its report: %s" % json.dumps(a.report()))
            return
        mine = a.answers(iss)
        told = {"federation": set(), "self": set()}
        for store, place in ((wide, "federation"), (narrow, "self")):
            for line in (Path(store) / "rows.jsonl").read_text().splitlines():
                payload = json.loads(line)["payload"]
                told[place].add((payload["dimension"], payload["record"]))
        if set(mine) != told["federation"] | told["self"] or told["federation"] & told["self"]:
            print("F2 MISSED: node a's read does not give its key the lines of the two stores")
            return
        print("F2 node a signed %d rows at federation and %d at self" % (len(told["federation"]), len(told["self"])))
        took = self.linked(a, c)
        if took is None:
            print("F2 MISSED: the two nodes showed no route in force to each other within 120 s")
            return
        linked = time.monotonic()
        print("F2 each node's mesh shows a route in force: the clock starts")
        seen, full = None, None
        while time.monotonic() - linked < self.limit:
            theirs = c.answers(iss)
            now = (len(set(theirs) & told["federation"]), len(set(theirs) & told["self"]), c.signer(iss))
            if now != seen:
                seen = now
                print("F2   %6.1f s: node c's read gives node a's key %d of the records at federation and %d of those at "
                      "self; its report gives that key %d rows, %d concluded"
                      % (time.monotonic() - linked, now[0], now[1], now[2][0], now[2][1]))
            if now[1]:
                print("F2 A ROW AT SELF IS HELD BY A STRANGER'S NODE: %s. Nothing more is run."
                      % sorted(set(theirs) & told["self"]))
                raise SystemExit(3)
            if full is None and now[0] == len(told["federation"]) and now[2] == (now[0], now[0]) \
                    and all(theirs[k] == mine[k] for k in told["federation"]):
                full = time.monotonic() - linked
                print("F2   %6.1f s: every row at federation is held and concluded at node c, with node a's own answers"
                      % full)
            time.sleep(0.5)
        status, body = c.get("/study/v1/records?signer=%s&dimension=study:statement:v1" % iss)
        served = [r["record"] for r in json.loads(body).get("records", [])] if status == 200 else None
        print("F2 node c's route `records` gives node a's key, for statements: %s" % json.dumps(served))
        file = c.file(iss)
        print("F2 node c's store file, read once node c had stopped, holds of node a's key's study rows: %s"
              % json.dumps(file, sort_keys=True))
        none = seen[1] == 0 and isinstance(file, dict) and set(file) <= {"federation"}
        print("F2 after %d s node c's read gives node a's key %d records at self, and its store file holds %s rows of "
              "that key at any place but federation. The bar was none: %s"
              % (self.limit, seen[1], sum(n for place, n in file.items() if place != "federation")
                 if isinstance(file, dict) else "an unknown number of", "met" if none else "MISSED"))
        if full is None:
            print("F2 MISSED: after %d s node c holds %d of the %d rows at federation" % (self.limit, seen[0], len(told["federation"])))
        else:
            print("F2 every row at federation was held and concluded at node c %.1f s after the two were linked. "
                  "The bar was 120 s: %s" % (full, "met" if full <= 120 else "MISSED"))


class Lines:
    """What is printed, passed on as it comes. It remembers whether a line said that a bar was missed."""

    def __init__(self, out):
        self.out, self.missed = out, False

    def write(self, text):
        self.missed = self.missed or "MISSED" in text
        return self.out.write(text)

    def flush(self):
        self.out.flush()


def main(argv):
    args = {"--only": "F5,F1,F2", "--limit": "300", "--join": "add-device"}
    it = iter(argv)
    for name in it:
        if name not in ("--program", "--owner", "--only", "--work", "--limit", "--join"):
            raise SystemExit(__doc__)
        args[name] = next(it, None)
    if not args.get("--program") or not args.get("--owner") or args["--join"] not in ("add-device", "claim-remote"):
        raise SystemExit(__doc__)
    program, owner = Path(args["--program"]).resolve(), Path(args["--owner"]).resolve()
    seal()
    made = args.get("--work") is None
    work = Path(tempfile.mkdtemp(prefix="study-links-")) if made else Path(args["--work"]).resolve()
    work.mkdir(parents=True, exist_ok=True)
    run = Run(program, owner, work, int(args["--limit"]), args["--join"])
    lines = sys.stdout = Lines(sys.stdout)
    try:
        for which in args["--only"].split(","):
            if which == "F5":
                run.f5()
            elif which == "F1":
                run.f1(ROOT / "fields" / "agreement" / "ratchet" / "store")
            elif which == "F2":
                stores = ROOT / "rust" / "node" / "pins" / "stores" / "door3"
                run.f2(stores / "s1", stores / "s2")
            else:
                raise SystemExit("no measurement is named %s" % which)
    finally:
        sys.stdout = lines.out
        for node in NODES:
            node.stop()
        if made:
            shutil.rmtree(work, ignore_errors=True)
        else:
            print("the homes and every node's own words are kept in %s" % work, file=sys.stderr)
    return 1 if lines.missed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
