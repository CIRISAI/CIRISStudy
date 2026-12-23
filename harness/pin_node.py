#!/usr/bin/env python3
"""Write the scripts of brief 2, and the stores they use.

    pin_node.py [--to DIR]     DIR is rust/node/pins unless given

design/briefs/NODE.md is the brief, and its part 4.11 lists the scripts. rust/node/pins/PINS_SHAPE.md says what a script
is. A store here is a few of the format's examples with an id changed, and its row files are made by harness/store.py.
This program runs neither the module nor the referee: it writes what both are given.
"""
import copy, hashlib, json, shutil, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "harness"))
from store import Store, LATER, SPEC as STORE_SPEC

EX = ROOT / "format" / "examples"
REC = {p.stem: json.loads(p.read_bytes()) for p in sorted(EX.glob("*.json"))}
PINS = "ciris/study-node-pins/0"
NODE = "ciris/study-node/0"
T0 = 1790000000000
ONE = 10 ** 6
STATEMENT, LINK = "study:statement:v1", "study:link:v1"
CKT = "urn:ietf:params:oauth:ckt:sha-256:"
# The identity reference of the key made from each seed, as CIRISPersist's `signer_identity` gave it on 2026-12-23 at
# 9832cee6. The gate makes each key again and holds it to this.
KEYS = {81: "dVzAkAZNarWoFBz5dJuVBbZpAHE7WovkwYzewd3aw78", 82: "1ettTc0C0tNHrdor8p8wvwv6GW1URvxm_IUNUzLMuuA",
        83: "ACQkFN6NvVxnNthI4rgPzwsAHIZJLGSJwQlT3QtmNJ8", 84: "8z7bHlMTkVTsSk76xpr10Tg-xeuBh_p9KMN2x0cpEig",
        85: "6lfGm6_s8GJk9xEGZDfqtA5CwpWwddfuqXS4JpHxOTc", 86: "FCBGE98c3uHyrhFY0fjYGqE_-oUgIBcULIvOCi49hXk",
        87: "ICQnK8_RhY0YhTtCcUIikjEoZlyY2ZLV_o-k_38riZs", 88: "dQzOEt-g4ndGmTfsIDaNH-v8kePDgi_AGapsBCdb0Ms"}
A, B, C, BARE, LOOSE, OWNER, OTHER_OWNER, UNKNOWN = 81, 82, 83, 84, 85, 86, 87, 88
NEVER = "07" * 32


def iss(seed):
    return CKT + KEYS[seed]


def sha(b):
    return hashlib.sha256(b).hexdigest()


def dump(r):
    return (json.dumps(r, ensure_ascii=False, indent=1) + "\n").encode()


# ---------------------------------------------------------------------------------------------------- records

def st(i, says=None):
    """A statement that holds and cites nothing."""
    r = copy.deepcopy(REC["holon.control_cannot_fail"])
    r["id"] = i
    if says:
        r["says"] = says
    return r


def bad(i):
    """A statement that fails two rules: its row is at -1."""
    r = st(i)
    r["held"] = "asserted"
    return r


def meas(i):
    """A measured fact, which a conclusion can rest on."""
    r = copy.deepcopy(REC["ontology.repair_hardware"])
    r["id"] = i
    return r


def on(i, ids):
    """A conclusion that rests on the records named."""
    r = copy.deepcopy(REC["example.repair_conclusion"])
    r["id"] = i
    r["grounds"] = [{"role": "rests_on", "ref": {"record": x}} for x in ids]
    return r


def link(i, a, b):
    r = copy.deepcopy(REC["example.one_count_not_two"])
    r["id"], r["from"], r["to"] = i, {"record": a}, {"record": b}
    return r


def with_files(i, datas):
    """A statement whose sources are files, named by their digests."""
    r = st(i)
    r["grounds"] = [{"role": "source", "ref": {"file": {"alg": "sha-256", "value": sha(d)}}, "how": "reading the source"} for d in datas]
    return r


def on_files(i, ids, datas):
    """A conclusion that rests on the records named and has files among its sources."""
    r = on(i, ids)
    r["grounds"] += with_files(i, datas)["grounds"]
    return r


def held(data, path):
    return {"date": "2026-12-23T00:00:00+00:00", "digest": "sha-256:" + sha(data), "kind": "data", "path": path}


def named(data, at):
    return {"at": at, "commit": "0123456789abcdef0123456789abcdef01234567", "date": "2026-12-23T00:00:00+00:00",
            "digest": "sha-256:" + sha(data), "kind": "data", "repo": "CIRISAI/CIRISStudy"}


def bare(data):
    return {"date": "2026-12-23T00:00:00+00:00", "digest": "sha-256:" + sha(data), "kind": "data"}


# ---------------------------------------------------------------------------------------------------- homes

class Home:
    """A folder under stores/, copied into a node's home."""

    def __init__(self, out, name):
        self.dir, self.name, self.stores = out / "stores" / name, name, []

    def file(self, path, data):
        p = self.dir / path
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(data)
        return sha(data)

    def store(self, path, records, listed=(), also=None):
        d = self.dir / path
        (d / "records").mkdir(parents=True, exist_ok=True)
        for r in records:
            (d / "records" / (r["id"] + ".json")).write_bytes(dump(r))
        (d / "files.jsonl").write_text("".join(json.dumps(f, sort_keys=True, separators=(",", ":")) + "\n" for f in listed), encoding="utf-8")
        if also is not None:
            (d / "also.json").write_text(json.dumps(also) + "\n", encoding="utf-8")
        self.stores.append(path)

    def make(self):
        """Make every store's rows, twice over, so that a store reads the rows of the stores it stands on."""
        for _ in range(2):
            for path in self.stores:
                Store(self.dir / path).make()
        for path in self.stores:
            wrong = Store(self.dir / path).check()
            if wrong:
                raise SystemExit("%s/%s: %s" % (self.name, path, wrong))
        return self

    def digest(self, path):
        return sha((self.dir / path).read_bytes())

    def record(self, store, i):
        return self.digest("%s/records/%s.json" % (store, i))

    def order(self, *stores):
        """The records of the lines of these stores, in the order a round signs them all."""
        return [json.loads(x)["payload"]["record"] for s in stores for x in (self.dir / s / "rows.jsonl").read_text(encoding="utf-8").splitlines()]


# ---------------------------------------------------------------------------------------------------- scripts

SCRIPTS = []


def node(name, key, owner=OWNER, home=None, composite=True):
    n = {"name": name, "key": key, "owner": owner, "home": home}
    if not composite:
        n["composite"] = False
    return n


def cfg(*stores, **more):
    return {"spec": NODE, **more, "stores": [s if isinstance(s, dict) else {"path": s} for s in stores]}


def fed(path):
    return {"path": path, "place": "federation"}


def text(path, t):
    return {"path": path, "text": t}


def rec(r):
    return {"path": "records/%s.json" % r["id"], "text": dump(r).decode()}


def line(record, dimension, digests, score=ONE, cites=()):
    """A line as a store writes one, for a round that is handed its lines."""
    return {"spec": STORE_SPEC, "payload": {"type": "scores", "dimension": dimension, "spec": "ciris/study/0", "record": record,
                                            "score": score, "evidence_refs": ["sha-256:" + d for d in digests]},
            "cites": list(cites), "needs": LATER}


def lines(store, *ls):
    return {"store": store, "text": "".join(json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n" for x in ls)}


def without(row, *names):
    """A row signed by hand, with members left out."""
    return {k: v for k, v in row.items() if k not in names}


def full(record, digests, at, scope="self", dimension=STATEMENT, score=ONE, **refs):
    """The members of a plain row signed by hand."""
    return {"asserted_at": at, "cohort_scope": scope, "dimension": dimension, "record": record, "score": score,
            "spec": "ciris/study/0", "evidence_refs": list(digests), **refs}


class Script:
    def __init__(self, name, about, nodes):
        self.calls = []
        SCRIPTS.append({"name": name, "about": about, "nodes": nodes, "calls": self.calls})

    def _add(self, call):
        self.calls.append(call)
        return len(self.calls) - 1

    def start(self, n, config=None, config_text=None):
        call = {"start": n}
        if config is not None:
            call["config_text"] = json.dumps(config)
        if config_text is not None:
            call["config_text"] = config_text
        return self._add(call)

    def round(self, n, at, **more):
        return self._add({"round": n, "at": at, **more})

    def refused(self, n, at, config=None, config_text=None):
        """A start and a round, for a configuration that is refused."""
        self.start(n, config, config_text)
        return self.round(n, at)

    def edit(self, n, folder, put=(), remove=(), rows=False):
        call = {"edit": n, "in": folder}
        if put:
            call["put"] = list(put)
        if remove:
            call["remove"] = list(remove)
        call["rows"] = rows
        return self._add(call)

    def sign(self, seed, to, kind, family, row, known=None, sub=None):
        """A row signed by hand. Its sub is its record where none is given, and a row with no record is given one."""
        call = {"sign": seed, "to": list(to), "type": kind, "family": family, "row": row}
        if sub is not None:
            call["sub"] = sub
        if known is not None:
            call["known"] = known
        return self._add(call)

    def put(self, n, row):
        return self._add({"put": n, "row": row})

    def carry(self, a, b):
        return self._add({"carry": a, "to": b})

    def refresh(self, n):
        return self._add({"refresh": n})

    def read(self, n, view="node"):
        return self._add({"read": n, "view": view})

    def get(self, n, *pieces):
        return self._add({"get": n, "path": list(pieces)})

    def records(self, n, seed, dimension=STATEMENT, more=""):
        return self.get(n, "/study/v1/records?signer=%s&dimension=%s%s" % (iss(seed), dimension, more))

    def record(self, n, seed, record, dimension=STATEMENT):
        return self.get(n, "/study/v1/record?signer=%s&dimension=%s&record=%s" % (iss(seed), dimension, record))

    def row(self, n, r):
        return self.get(n, "/study/v1/row/", {"row": r})

    def blob(self, n, digest):
        return self.get(n, "/study/v1/blob/" + digest)


def scripts(out):
    mended = "A check passed whatever happened. Nobody had said what failing would look like."

    # ---- three
    basic = Home(out, "basic")
    basic.store("s", [st("s.a"), st("s.b"), link("l.ab", "s.a", "s.b")])
    basic.make()
    s = Script("three", "Two statements and a link that cites both. A round signs three rows, a second signs none, and so does a "
               "third after the module is started again.", [node("a", A, home="basic")])
    s.start("a", cfg("s"))
    s.round("a", T0)
    s.read("a")
    s.read("a", "commons")
    s.round("a", T0 + 1000)
    s.start("a", cfg("s"))
    s.round("a", T0 + 2000)
    s.read("a")

    # ---- a mend
    s = Script("a mend", "A record's bytes change: one row that follows the record's last. The link that cites it is not signed "
               "again.", [node("a", A, home="basic")])
    s.start("a", cfg("s"))
    s.round("a", T0)
    s.edit("a", "s", put=[rec(st("s.a", mended))], rows=True)
    s.round("a", T0 + 1000)
    s.read("a")
    s.round("a", T0 + 2000)
    s.edit("a", "s", put=[rec(st("s.a"))], rows=True)
    s.round("a", T0 + 3000)
    s.read("a")

    # ---- a score turns
    turn = Home(out, "turn")
    turn.store("s", [bad("s.g")])
    turn.make()
    s = Script("a score turns", "A record fails a rule and is signed at -1, is mended, and is followed at +1.", [node("a", A, home="turn")])
    s.start("a", cfg("s"))
    s.round("a", T0)
    s.read("a")
    s.edit("a", "s", put=[rec(st("s.g"))], rows=True)
    s.round("a", T0 + 1000)
    s.read("a")
    s.edit("a", "s", put=[rec(bad("s.g"))], rows=True)
    s.round("a", T0 + 2000)

    # ---- a store on a store
    stands = Home(out, "stands")
    stands.store("ground", [st("s.a"), st("s.b")])
    stands.store("upper", [link("l.ab", "s.a", "s.b")], also=["../ground"])
    stands.store("r1", [st("q.a")], also=["../r2"])
    stands.store("r2", [st("q.b")], also=["../r1"])
    stands.store("lone", [link("l.lone", "s.a", "s.b")], also=["../ground"])
    stands.make()
    s = Script("a store on a store", "Cites across two stores, named in the configuration in the other order. A store whose ground "
               "was refused. A ring. An also.json that names no configured store, that is no list, and that cannot be read.",
               [node("a", A, home="stands")])
    s.start("a", cfg("upper", "ground"))
    s.round("a", T0)
    s.read("a")
    s.edit("a", "ground", put=[rec(st("s.c"))])
    s.round("a", T0 + 1000)
    s.edit("a", "ground", rows=True)
    s.round("a", T0 + 2000)
    s.start("a", cfg("r1", "r2"))
    s.round("a", T0 + 3000)
    s.start("a", cfg("r1", "ground", "r2"))
    s.round("a", T0 + 4000)
    s.start("a", cfg("lone"))
    s.round("a", T0 + 5000)
    s.edit("a", "lone", put=[text("also.json", "{\"a\": 1}\n")])
    s.round("a", T0 + 6000)
    s.edit("a", "lone", put=[text("also.json", "[\"../ground\", 7]\n")])
    s.round("a", T0 + 7000)
    s.edit("a", "lone", put=[text("also.json", "[\"../nowhere\"]\n")])
    s.round("a", T0 + 8000)
    s.edit("a", "lone", put=[text("also.json", "[")])
    s.round("a", T0 + 9000)
    s.edit("a", "lone", put=[text("also.json", "[\"../ground\"]\n")])
    s.start("a", cfg("lone", "ground"))
    s.round("a", T0 + 10000)
    s.read("a")

    # ---- the extremes
    extremes = Home(out, "extremes")
    sixteen = [b"evidence %02d\n" % n for n in range(16)]
    for n, data in enumerate(sixteen):
        extremes.file("s/evidence/%02d.txt" % n, data)
    extremes.store("s", [meas("e.%02d" % n) for n in range(24)] + [on("g.top", ["e.%02d" % n for n in range(24)])]
                   + [with_files("f.17", sixteen)] + [meas("c.1")] + [on("c.%d" % n, ["c.%d" % (n - 1)]) for n in range(2, 7)],
                   listed=[held(data, "evidence/%02d.txt" % n) for n, data in enumerate(sixteen)])
    extremes.make()
    s = Script("the extremes", "A row with 24 cites, a row with 17 digests and a chain of six, in a store placed at federation.",
               [node("a", A, home="extremes")])
    s.start("a", cfg(fed("s")))
    s.round("a", T0)
    s.read("a", "commons")
    s.records("a", A)
    s.records("a", A, more="&limit=5")
    s.records("a", A, more="&limit=5&after=c.5")
    s.records("a", A, more="&limit=1000&after=e.22")
    s.record("a", A, "g.top")
    s.record("a", A, "f.17")
    s.record("a", A, "c.6")
    s.blob("a", sha(sixteen[0]))
    s.blob("a", extremes.record("s", "g.top"))
    s.round("a", T0 + 1000)

    # ---- waiting
    waiting = Home(out, "waiting")
    waiting.store("s", [st("s.a"), link("l.ax", "s.a", "s.x")])
    waiting.make()
    s = Script("waiting", "A record that waits gets no row, and gets one once what it names is held.", [node("a", A, home="waiting")])
    s.start("a", cfg("s"))
    s.round("a", T0)
    s.edit("a", "s", put=[rec(st("s.x"))], rows=True)
    s.round("a", T0 + 1000)
    s.read("a")

    # ---- not held
    nothold = Home(out, "nothold")
    f1, f2, f3, f4, f5, f6 = (b"held in the store\n", b"held in a blob folder\n", b"held nowhere\n", b"named rightly, with other bytes\n",
                              b"listed with no place at all\n", b"listed twice, the last time with no path\n")
    nothold.file("s/evidence/f1.txt", f1)
    nothold.file("s/evidence/f6.txt", f6)
    nothold.file("blobs/" + sha(f2), f2)
    nothold.file("blobs/" + sha(f4), b"other bytes\n")
    nothold.store("s", [with_files("n.in", [f1]), with_files("n.blob", [f2]), with_files("n.none", [f3]), with_files("n.bad", [f4]),
                        with_files("n.bare", [f5]), with_files("n.twice", [f6]), link("n.cites", "n.none", "n.in")],
                  listed=[held(f1, "evidence/f1.txt"), named(f2, "docs/f2.txt"), named(f3, "docs/f3.txt"), named(f4, "docs/f4.txt"),
                          bare(f5), held(f6, "evidence/f6.txt"), named(f6, "docs/f6.txt")])
    nothold.make()
    s = Script("not held", "A cited file in the store, in a blob folder, in neither, and in a blob folder under the right name with "
               "other bytes. A file listed with no place, and one listed twice. A line that cites a line not held. The list of "
               "files wanted.", [node("a", A, home="nothold")])
    s.start("a", cfg("s", blobs=["blobs"]))
    s.round("a", T0)
    s.edit("a", "blobs", put=[{"path": sha(f3), "text": f3.decode()}, {"path": sha(f4), "text": f4.decode()}])
    s.round("a", T0 + 1000)
    s.edit("a", "blobs", put=[{"path": sha(f6), "hex": f6.hex()}])
    s.round("a", T0 + 2000)
    s.read("a")

    # ---- placement
    s = Script("placement", "A store at federation on a store at self. A placement changed after the first round, each way.",
               [node("a", A, home="stands"), node("b", B, home="stands")])
    s.start("a", cfg("ground", fed("upper")))
    s.round("a", T0)
    s.start("a", cfg(fed("ground"), fed("upper")))
    s.round("a", T0 + 1000)
    s.start("a", cfg("ground", "upper"))
    s.round("a", T0 + 2000)
    s.start("a", cfg(fed("ground"), "upper"))
    s.round("a", T0 + 3000)
    s.start("b", cfg(fed("ground"), fed("upper")))
    s.round("b", T0)
    s.read("b", "commons")
    s.start("b", cfg("ground", fed("upper")))
    s.round("b", T0 + 1000)
    s.start("b", cfg("ground", "upper"))
    s.round("b", T0 + 2000)

    # ---- stale
    stale = Home(out, "stale")
    g = b"a listed file\n"
    stale.file("s4/evidence/g.txt", g)
    stale.store("s1", [st("a.1")])
    stale.store("s2", [st("b.1"), link("b.l", "b.1", "b.x")])
    stale.store("s3", [st("c.1")])
    stale.store("s4", [with_files("d.1", [g])], listed=[held(g, "evidence/g.txt")])
    stale.store("s5", [st("e.1")])
    stale.store("s6", [st("f.1")])
    stale.store("s7", [st("g.1")])
    stale.store("s8", [st("h.1")])
    stale.store("s9", [link("i.l", "i.1", "i.x")])
    stale.make()
    s = Script("stale", "A store whose rows.jsonl is not what its records make, one whose waiting.jsonl is not, three the crate "
               "refuses, one its check faults, one whose rows.jsonl is gone, and one that has no row and no rows.jsonl.",
               [node("a", A, home="stale")])
    s.start("a", cfg(*["s%d" % n for n in range(1, 10)]))
    s.round("a", T0)
    s.edit("a", "s1", put=[text("rows.jsonl", "")])
    s.edit("a", "s2", put=[text("waiting.jsonl", "")])
    s.edit("a", "s3", put=[text("records/c.1.json", "{")])
    s.edit("a", "s4", put=[text("evidence/g.txt", "other bytes\n")])
    s.edit("a", "s6", put=[text("records/f.1.json", "{\"spec\": \"ciris/study/0\", \"type\": \"statement\", \"id\": \"f.1\"}\n")])
    s.edit("a", "s7", put=[text("records/No Id.json", "{}\n")])
    s.edit("a", "s8", remove=["rows.jsonl"])
    s.edit("a", "s9", remove=["rows.jsonl"])
    s.round("a", T0 + 1000)
    s.edit("a", "s1", rows=True)
    s.edit("a", "s2", rows=True)
    s.edit("a", "s8", rows=True)
    s.round("a", T0 + 2000)

    # ---- twice
    twice = Home(out, "twice")
    twice.store("t1", [st("s.a"), st("s.b")])
    twice.store("t2", [st("s.a", mended), st("s.b"), st("s.c")])
    twice.make()
    s = Script("twice", "A record's id in two stores: the second store is refused, and is signed once the id is in one.",
               [node("a", A, home="twice")])
    s.start("a", cfg("t1", "t2"))
    s.round("a", T0)
    s.edit("a", "t2", remove=["records/s.a.json", "records/s.b.json"], rows=True)
    s.round("a", T0 + 1000)
    s.start("a", cfg("t2", "t1"))
    s.edit("a", "t2", put=[rec(st("s.b"))], rows=True)
    s.round("a", T0 + 2000)

    # ---- the configuration
    one = Home(out, "one")
    b1, b2 = b"a file in a blob folder\n", b"another file in a blob folder\n"
    one.file("blobs/" + sha(b1), b1)
    one.file("blobs/" + sha(b2), b2)
    b3 = b"a file in a second blob folder\n"
    one.file("more/" + sha(b3), b3)
    one.file("notafolder", b"a file where a folder is asked for\n")
    one.store("s", [st("s.a")])
    one.make()
    s = Script("the configuration", "No file. Each of the eight words, and which comes first. Each of the three left out. A path "
               "from the home and an absolute one. One folder under two names.", [node("a", A, home="one")])
    s.start("a")
    s.round("a", T0)
    s.get("a", "/study/v1/status")
    t = T0
    for config_text in ["{", "[]", "{\"spec\":\"%s\",\"spec\":\"%s\",\"stores\":[]}" % (NODE, NODE), ""]:
        t += 1000
        s.refused("a", t, config_text=config_text)
    for config in [
            {"spec": NODE, "stores": [], "more": 1}, cfg({"path": "s", "more": 1}), {"spec": "other", "more": 1, "stores": 5},
            {"stores": [{"path": "s"}]}, {"spec": "ciris/study-node/1", "stores": []}, {"spec": 1, "stores": []},
            {"spec": "other", "every_seconds": -1, "stores": []},
            cfg(every_seconds=-1), cfg(every_seconds=86401), cfg(every_seconds="60"), cfg(every_seconds=1.5), cfg(every_seconds=None),
            {"spec": NODE, "every_seconds": -1, "blobs": 5, "stores": 5},
            cfg(blobs="blobs"), cfg(blobs=[1]), {"spec": NODE, "blobs": 5, "stores": 5},
            {"spec": NODE}, {"spec": NODE, "stores": {}}, {"spec": NODE, "stores": ["s"]}, cfg({"place": "self"}), cfg({"path": 1}),
            cfg({"path": "s", "place": "commons"}), cfg({"path": "s", "place": None}), cfg("nowhere", {"path": "s", "place": "x"}),
            cfg("nowhere"), cfg("notafolder"), cfg("s", blobs=["nowhere"]), cfg("s", blobs=["blobs", "notafolder"]),
            cfg("s", "./s/../s"), cfg("s", "{home}/s"), cfg("nowhere", "s", "s")]:
        t += 1000
        s.refused("a", t, config=config)
    s.start("a", cfg("s"))
    s.round("a", T0 + 100000)
    s.start("a", cfg({"path": "{home}/s", "place": "self"}, every_seconds=86400, blobs=["blobs", "{home}/blobs"]))
    s.round("a", T0 + 101000)
    s.start("a", cfg(every_seconds=0, blobs=[]))
    s.round("a", T0 + 102000)
    s.start("a")
    s.round("a", T0 + 103000)

    # ---- no key, no owner
    s = Script("no key, no owner", "A node with no composite key, and a node with no owner binding: each signs nothing.",
               [node("n1", BARE, owner=None, home="one", composite=False), node("n2", C, owner=None, home="one")])
    s.start("n1", cfg("s"))
    s.get("n1", "/study/v1/status")
    s.round("n1", T0)
    s.get("n1", "/study/v1/status")
    s.start("n2", cfg("s"))
    s.round("n2", T0)
    s.get("n2", "/study/v1/status")

    # ---- ends and splits
    five = Home(out, "five")
    five.store("s", [st("s.%s" % x) for x in "abcde"])
    five.make()
    s = Script("ends and splits", "A withdraws and a recants, each with its target alone and its target's sub, a supersedes, "
               "and a second head, each signed by hand with the node's own key: reported, and nothing signed but after the "
               "supersedes, which the next round follows.", [node("a", A, home="five")])
    s.start("a", cfg("s"))
    r = s.round("a", T0)
    withdrawn = s.sign(A, ["a"], "withdraws", "study:statement", {"asserted_at": T0 + 10, "cohort_scope": "self", "target": [r, 0]},
                       sub="s.a")
    s.sign(A, ["a"], "recants", "study:statement", {"asserted_at": T0 + 10, "cohort_scope": "self", "target": [r, 1]}, sub="s.b")
    s.sign(A, ["a"], "supersedes", "study:statement", full("s.c", [five.record("s", "s.c")], T0 + 10, target=[r, 2]))
    second = s.sign(A, ["a"], "scores", "study:statement", full("s.d", [five.record("s", "s.d")], T0 + 10))
    s.round("a", T0 + 1000)
    s.read("a")
    s.round("a", T0 + 2000)
    # a row that names both heads is the one head. It cites rows of its own record, so its line is signed again
    s.sign(A, ["a"], "scores", "study:statement", full("s.d", [five.record("s", "s.d")], T0 + 2010, cites=[[r, 3], [second, 0]]))
    s.round("a", T0 + 3000)
    s.read("a")
    # a new row after an end names it and is the record
    s.sign(A, ["a"], "scores", "study:statement", full("s.a", [five.record("s", "s.a")], T0 + 3010, prev=[withdrawn, 0]))
    s.round("a", T0 + 4000)
    s.read("a")

    # ---- unsettled
    chain2 = Home(out, "chain2")
    chain2.store("s", [meas("s.a"), on("s.b", ["s.a"])])
    chain2.make()
    s = Script("unsettled", "A row of the node's own, signed by hand, that waits on a row not held: its line is not signed again. "
               "Once that row is held, the line is unchanged.", [node("a", A, home="chain2")])
    s.start("a", cfg("s"))
    r = s.round("a", T0)
    x = s.sign(A, [], "scores", "study:statement", full("s.a", [chain2.record("s", "s.a")], T0 + 10, prev=[r, 0]))
    s.sign(A, ["a"], "scores", "study:statement", full("s.b", [chain2.record("s", "s.b")], T0 + 10, prev=[r, 1], cites=[[x, 0]]))
    s.round("a", T0 + 1000)
    s.read("a")
    s.put("a", [x, 0])
    s.round("a", T0 + 2000)
    s.read("a")

    # ---- gone
    pair = Home(out, "pair")
    pair.store("s", [st("s.a"), st("s.b")])
    pair.make()
    s = Script("gone", "A record removed from its store: reported, and its row is neither ended nor signed again.", [node("a", A, home="pair")])
    s.start("a", cfg("s"))
    s.round("a", T0)
    s.edit("a", "s", remove=["records/s.b.json"], rows=True)
    s.round("a", T0 + 1000)
    s.read("a")
    s.start("a", cfg())
    s.round("a", T0 + 2000)

    # ---- the Kernel's door
    s = Script("the Kernel's door", "Each of its four refusals, on a line written by hand, and which comes first. A line that lacks "
               "a file is not asked. A row the node's door seats and the Kernel refuses, signed by hand: held, and not read.",
               [node("a", A, home="one")])
    s.start("a", cfg("s", blobs=["blobs"]))
    d1, d2 = sha(b1), sha(b2)
    t = T0
    for handed in [[line("h.family", "study:other:v1", [d1])], [line("h.leaf", "study:statement", [d1])],
                   [line("h.score", STATEMENT, [d1], 2 * ONE)], [line("h.zero", STATEMENT, [d1], 0)], [line("h.one", STATEMENT, [d1], 1)],
                   [line("", STATEMENT, [d1])], [line("r" * 129, STATEMENT, [d1])], [line("h.evidence", STATEMENT, [])],
                   [line("", STATEMENT, [], 0)], [line("", STATEMENT, [])],
                   [line("h.good", STATEMENT, [d1]), line("h.bad", STATEMENT, [d2], 3 * ONE)],
                   [line("h.lacks", STATEMENT, [sha(b"held nowhere at all\n")], 2 * ONE)],
                   [line("h.cites", STATEMENT, [d1], 2 * ONE, cites=["h.nothing"])]]:
        t += 1000
        s.round("a", t, lines=lines("s", *handed))
    s.round("a", T0 + 50000, lines=lines("s", line("r" * 128, STATEMENT, [d1]), line("h.minus", LINK, [d2], -ONE)))
    low = s.sign(LOOSE, ["a"], "scores", "study:statement", full("k.low", [d1], T0 + 10, score=1))
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("k.cites", [d2], T0 + 10, cites=[[low, 0]]))
    s.refresh("a")
    s.read("a")
    s.round("a", T0 + 60000)
    s.read("a")

    # ---- the door refuses
    door3 = Home(out, "door3")
    for name, letter in [("s1", "p"), ("s2", "q"), ("s3", "r")]:
        door3.store(name, [st("%s.%s" % (letter, x)) for x in "abc"])
    door3.make()
    s = Script("the door refuses", "The gate's door answers one row's put with an error, one with pending and one with other: each "
               "time the row before it stays, the report names the record, and the next round signs the rest.", [node("a", A, home="door3")])
    s.start("a", cfg("s1", "s2", "s3"))
    s.round("a", T0, door=[{"record": "p.b", "answer": "error", "text": "the script refuses p.b: no row is kept"},
                           {"record": "q.b", "answer": "pending"}, {"record": "r.b", "answer": "other"}])
    s.read("a")
    s.round("a", T0 + 1000, door=[{"record": "p.b", "answer": "pending"}])
    s.round("a", T0 + 2000)
    s.read("a")

    # ---- stopped
    stopped = Home(out, "stopped")
    stopped.store("s", [st("s.%s" % x) for x in "abc"])
    stopped.store("t", [st("t.a")])
    stopped.make()
    s = Script("stopped", "A round stopped after its second row; the next signs the rest.", [node("a", A, home="stopped")])
    s.start("a", cfg("s", "t"))
    s.round("a", T0, stop_after=2)
    s.round("a", T0 + 1000, stop_after=1)
    s.round("a", T0 + 2000, stop_after=1)
    s.round("a", T0 + 3000, stop_after=0)
    s.read("a")

    # ---- another signer
    s = Script("another signer", "Rows of a second key at the node: read apart. A row whose signer's key record is not held: "
               "unread, until the record is.", [node("a", A, home="one")])
    s.start("a", cfg("s"))
    s.round("a", T0)
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("s.a", [one.record("s", "s.a")], T0 + 10))
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.other", [d1], T0 + 10))
    s.sign(UNKNOWN, ["a"], "scores", "study:statement", full("y.unread", [d2], T0 + 10), known=False)
    s.refresh("a")
    s.read("a")
    s.round("a", T0 + 1000)
    s.sign(UNKNOWN, ["a"], "scores", "study:statement", full("y.read", [d1], T0 + 1010))
    s.refresh("a")
    s.read("a")

    # ---- a second node
    second = Home(out, "second")
    second.store("p", [st("f.a"), st("f.b"), link("f.ab", "f.a", "f.b")])
    second.store("q", [st("s.a"), st("s.b"), link("l.ab", "s.a", "s.b")])
    second.make()
    order = second.order("p", "q")
    s = Script("a second node", "What a node holds, carried to a node of the same owner and to a stranger's: the first holds and "
               "concludes every row, the second every row at federation and none at self.",
               [node("a", A, home="second"), node("b", B), node("c", C, owner=OTHER_OWNER)])
    s.start("a", cfg(fed("p"), "q"))
    r = s.round("a", T0)
    s.start("b")
    s.start("c")
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.loose", [sha(b"a loose key's file\n")], T0 + 10))
    s.carry("a", "b")
    s.carry("a", "c")
    s.refresh("b")
    s.refresh("c")
    for n, view in [("a", "node"), ("b", "node"), ("a", "commons"), ("c", "commons"), ("c", "node"), ("b", "commons")]:
        s.read(n, view)
    s.records("c", A)
    s.records("b", A)
    s.record("c", A, "f.ab", LINK)
    s.row("c", [r, order.index("f.a")])
    s.row("b", [r, order.index("s.a")])
    s.blob("c", second.record("p", "f.a"))
    s.blob("a", second.record("p", "f.a"))
    s.edit("a", "p", put=[rec(st("f.a", mended))], rows=True)
    s.round("a", T0 + 1000)
    s.carry("a", "c")
    s.refresh("c")
    s.read("c", "commons")
    s.record("c", A, "f.a")

    # ---- the commons
    commons = Home(out, "commons")
    e1, e2, e3, secret = b"evidence one\n", b"evidence two\n", b"evidence three\n", b"kept at self\n"
    commons.file("pub/evidence/e1.txt", e1)
    commons.file("pub/evidence/e2.txt", e2)
    commons.file("blobs/" + sha(e2), e2)
    commons.file("blobs/" + sha(e3), e3)
    commons.file("priv/evidence/secret.txt", secret)
    commons.store("pub", [st("f.a"), st("f.b"), link("f.ab", "f.a", "f.b"), with_files("f.e", [e1, e2, e3])],
                  listed=[held(e1, "evidence/e1.txt"), held(e2, "evidence/e2.txt"), named(e3, "docs/e3.txt")])
    commons.store("priv", [st("s.a"), with_files("s.b", [secret])], listed=[held(secret, "evidence/secret.txt")])
    commons.make()
    order = commons.order("pub", "priv")
    s = Script("the commons", "Every route, and every way a request is ill-formed, on a node that holds rows at self and at "
               "federation, a row that waits, a row at federation signed by hand that cites a row at self, a row at self that "
               "follows a row at federation, and a stranger's row at federation that names a digest of a store at self.",
               [node("a", A, home="commons")])
    s.start("a", cfg(fed("pub"), "priv", blobs=["blobs"]))
    s.get("a", "/study/v1/status")
    s.records("a", A)
    s.get("a", "/study/v1/nothing")
    r = s.round("a", T0)
    at = lambda i: [r, order.index(i)]
    w = s.sign(LOOSE, ["a"], "scores", "study:statement", full("w.a", [sha(b"w")], T0 + 10, "federation", cites=[NEVER]))
    x = s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.a", [sha(b"x")], T0 + 10, "federation", cites=[at("s.a")]))
    y = s.sign(A, ["a"], "scores", "study:statement", full("f.b", [commons.record("pub", "f.b")], T0 + 10, "self", prev=at("f.b")))
    z = s.sign(LOOSE, ["a"], "scores", "study:statement", full("z.a", [commons.record("priv", "s.a"), sha(secret)], T0 + 10, "federation"))
    s.refresh("a")
    s.read("a")
    s.read("a", "commons")
    s.get("a", "/study/v1/status")
    s.records("a", A)
    s.records("a", A, more="&limit=2")
    s.records("a", A, more="&limit=2&after=f.b")
    s.records("a", A, more="&after=f.e")
    s.records("a", A, more="&limit=0001")
    s.records("a", A, more="&limit=1000")
    s.records("a", A, LINK)
    s.records("a", A, "study:use:v1")
    s.records("a", A, "study:comparison:v1")
    s.records("a", LOOSE)
    s.records("a", OTHER_OWNER)
    s.get("a", "/study/v1/records?dimension=%s&signer=%s" % (STATEMENT, iss(A)))
    s.get("a", "/study/v1/records?signer=%s&dimension=%s" % (iss(A).replace(":", "%3A"), STATEMENT.replace(":", "%3a")))
    for i in ["f.e", "f.a", "f.b", "s.a", "s.b", "never.signed"]:
        s.record("a", A, i)
    s.record("a", A, "f.ab", LINK)
    s.record("a", A, "f.ab")
    for i in ["z.a", "x.a", "w.a"]:
        s.record("a", LOOSE, i)
    for ref in [at("f.a"), at("f.ab"), at("s.a"), at("s.b"), [w, 0], [x, 0], [y, 0], [z, 0], NEVER]:
        s.row("a", ref)
    for digest in [commons.record("pub", "f.a"), commons.record("pub", "f.ab"), commons.record("pub", "f.e"), sha(e1), sha(e2), sha(e3),
                   commons.record("priv", "s.a"), commons.record("priv", "s.b"), sha(secret), sha(b"w"), NEVER]:
        s.blob("a", digest)
    # every way a request is ill-formed
    good = "signer=%s&dimension=%s" % (iss(A), STATEMENT)
    for path in ["/study/v1/status?x=1", "/study/v1/status?",
                 "/study/v1/records", "/study/v1/records?signer=" + iss(A), "/study/v1/records?dimension=" + STATEMENT,
                 "/study/v1/records?%s&signer=%s" % (good, iss(A)), "/study/v1/records?%s&dimension=%s" % (good, STATEMENT),
                 "/study/v1/records?%s&record=f.a" % good, "/study/v1/records?%s&limit=1&limit=1" % good,
                 "/study/v1/records?%s&after=f.a&after=f.a" % good, "/study/v1/records?%s&x=" % good,
                 "/study/v1/records?signer=&dimension=" + STATEMENT, "/study/v1/records?signer=%s&dimension=%s" % ("s" * 257, STATEMENT),
                 "/study/v1/records?signer=%s&dimension=%s" % ("s" * 256, STATEMENT),
                 "/study/v1/records?signer=a+b&dimension=" + STATEMENT, "/study/v1/records?signer=a%20b&dimension=" + STATEMENT,
                 "/study/v1/records?signer=a%7Fb&dimension=" + STATEMENT, "/study/v1/records?signer=%C3%A9&dimension=" + STATEMENT,
                 "/study/v1/records?signer=%s&dimension=study:statement" % iss(A), "/study/v1/records?signer=%s&dimension=study:other:v1" % iss(A),
                 "/study/v1/records?signer=%s&dimension=" % iss(A), "/study/v1/records?signer=%s&dimension=STUDY:STATEMENT:V1" % iss(A),
                 "/study/v1/records?%s&after=" % good, "/study/v1/records?%s&after=%s" % (good, "r" * 129),
                 "/study/v1/records?%s&after=%s" % (good, "r" * 128),
                 "/study/v1/records?%s&limit=0" % good, "/study/v1/records?%s&limit=1001" % good, "/study/v1/records?%s&limit=00001" % good,
                 "/study/v1/records?%s&limit=" % good, "/study/v1/records?%s&limit=%%2B1" % good, "/study/v1/records?%s&limit=1.0" % good,
                 "/study/v1/records?%s&limit=-1" % good, "/study/v1/records?%s&limit=ten" % good,
                 "/study/v1/record?" + good, "/study/v1/record?%s&record=" % good, "/study/v1/record?%s&record=%s" % (good, "r" * 129),
                 "/study/v1/record?%s&record=%s" % (good, "r" * 128), "/study/v1/record?%s&record=f.a&record=f.a" % good,
                 "/study/v1/record?%s&record=f.a&limit=1" % good, "/study/v1/record?%s&record=f.a&after=f.a" % good,
                 "/study/v1/record?record=f.a", "/study/v1/record",
                 "/study/v1/row/" + "0" * 63, "/study/v1/row/" + "0" * 65, "/study/v1/row/" + "AB" * 32, "/study/v1/row/" + "g" * 64,
                 "/study/v1/row/%s?x=1" % NEVER,
                 "/study/v1/blob/" + "0" * 63, "/study/v1/blob/" + "AB" * 32, "/study/v1/blob/sha-256:" + "0" * 64,
                 "/study/v1/blob/%s?x=1" % NEVER,
                 "/study/v1/", "/study/v1", "/study/v1/nothing", "/study/v1/row", "/study/v1/row/", "/study/v1/row/%s/more" % NEVER,
                 "/study/v1/blob", "/study/v1/blob/", "/study/v1/status/", "/study/v1/records/", "/study/v1/Status"]:
        s.get("a", path)
    # a row of the node's own at self blocks its store; the store goes on serving what it served
    s.round("a", T0 + 1000)
    s.blob("a", commons.record("pub", "f.a"))
    # the first source that had a digest is the one served, and it is hashed again each time
    s.edit("a", "pub", put=[text("evidence/e2.txt", "changed\n")])
    s.blob("a", sha(e2))
    s.edit("a", "blobs", put=[text(sha(e3), "changed\n")])
    s.blob("a", sha(e3))
    s.blob("a", sha(e1))
    s.edit("a", "pub", put=[text("records/f.a.json", "changed\n")])
    s.blob("a", commons.record("pub", "f.a"))
    s.record("a", A, "f.a")
    s.row("a", at("f.a"))

    # ---- another placement
    order = second.order("p", "q")
    s = Script("another placement", "Rows the module never signs, signed by hand at a placement that is neither self nor federation. "
               "A row of the node's own key at species for a record of a store at federation, and an end at federation of a record "
               "of a store at self: each store is then refused for the placement, and the second is not reported as ended. A "
               "loose key's rows at species and at biosphere: in the commons, and a stranger's node may receive them.",
               [node("a", A, home="second"), node("b", B), node("c", C, owner=OTHER_OWNER)])
    s.start("a", cfg(fed("p"), "q"))
    r = s.round("a", T0)
    at = lambda i: [r, order.index(i)]
    s.sign(A, ["a"], "scores", "study:statement", full("f.a", [second.record("p", "f.a")], T0 + 10, "species", prev=at("f.a")))
    s.sign(A, ["a"], "withdraws", "study:statement", {"asserted_at": T0 + 10, "cohort_scope": "federation", "target": at("s.a")},
           sub="s.a")
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.species", [sha(b"at species\n")], T0 + 10, "species"))
    s.sign(LOOSE, ["a"], "scores", "study:link", full("x.biosphere", [sha(b"at biosphere\n")], T0 + 10, "biosphere", dimension=LINK))
    s.round("a", T0 + 1000)
    s.read("a")
    s.read("a", "commons")
    s.get("a", "/study/v1/status")
    s.record("a", A, "f.a")
    s.record("a", A, "s.a")
    s.record("a", LOOSE, "x.species")
    s.record("a", LOOSE, "x.biosphere", LINK)
    s.start("b")
    s.start("c")
    s.carry("a", "b")
    s.carry("a", "c")
    s.refresh("b")
    s.refresh("c")
    s.read("b")
    s.read("c")
    s.read("c", "commons")
    s.record("c", A, "f.a")

    # ---- not read
    two_bytes = "\u00e9" * 65
    s = Script("not read", "Rows the node's door seats and the Kernel's door refuses, signed by hand at federation: a plain row "
               "with no score, with no record, with a record that is empty, with a record of 65 characters that is 130 bytes, "
               "with no dimension and with no evidence, and a row of a type that is none of the four. Each is held, and none "
               "is read or served. A row with no spec is read. A record of 64 such characters may be asked for, and one of 65 "
               "may not.", [node("a", A, home="one")])
    s.start("a", cfg(fed("s"), blobs=["blobs"]))
    s.round("a", T0)
    plain = lambda i: full(i, [d1], T0 + 10, "federation")
    unread = [s.sign(LOOSE, ["a"], "scores", "study:statement", row, sub=sub) for row, sub in [
        (without(plain("k.score"), "score"), None), (without(plain("k.record"), "record"), "k.record"), (plain(""), None),
        (plain(two_bytes), None), (without(plain("k.dimension"), "dimension"), None),
        (without(plain("k.evidence"), "evidence_refs"), None)]]
    unread.append(s.sign(LOOSE, ["a"], "delegates_to", "study:statement", plain("k.type")))
    spec = s.sign(LOOSE, ["a"], "scores", "study:statement", without(plain("k.spec"), "spec"))
    s.refresh("a")
    s.read("a")
    s.read("a", "commons")
    s.get("a", "/study/v1/status")
    s.records("a", LOOSE)
    s.record("a", LOOSE, "k.spec")
    for c in unread + [spec]:
        s.row("a", [c, 0])
    good = "signer=%s&dimension=%s" % (iss(LOOSE), STATEMENT)
    s.get("a", "/study/v1/record?%s&record=%s" % (good, "%C3%A9" * 65))
    s.get("a", "/study/v1/record?%s&record=%s" % (good, "%C3%A9" * 64))
    s.get("a", "/study/v1/records?%s&after=%s" % (good, "%C3%A9" * 65))
    s.get("a", "/study/v1/records?%s&after=%s" % (good, "%C3%A9" * 64))

    # ---- a supersedes at the head
    s = Script("a supersedes at the head", "A record whose head is a supersedes, signed by hand at federation: the route gives "
               "it with no prev, since it names its row under target. The next round follows it, and the route gives that.",
               [node("a", A, home="one")])
    s.start("a", cfg(fed("s")))
    r = s.round("a", T0)
    s.sign(A, ["a"], "supersedes", "study:statement", full("s.a", [one.record("s", "s.a")], T0 + 10, "federation", target=[r, 0]))
    s.refresh("a")
    s.record("a", A, "s.a")
    s.round("a", T0 + 1000)
    s.record("a", A, "s.a")

    # ---- what a head says
    order = basic.order("s")
    s = Script("what a head says", "A head signed by hand with the node's own key that differs from its line in one thing: it "
               "has no spec, another spec, a cited row of another signer, one cited record fewer. Each line is signed again, "
               "following that head. A head that differs in nothing is left, and is the line's row.", [node("a", A, home="basic")])
    s.start("a", cfg("s"))
    r = s.round("a", T0)
    at = lambda i: [r, order.index(i)]
    sa, sb, lab = (basic.record("s", i) for i in ("s.a", "s.b", "l.ab"))
    s.sign(A, ["a"], "scores", "study:statement", without(full("s.a", [sa], T0 + 10, prev=at("s.a")), "spec"))
    s.round("a", T0 + 1000)
    s.sign(A, ["a"], "scores", "study:statement", {**full("s.b", [sb], T0 + 1010, prev=at("s.b")), "spec": "ciris/study/1"})
    s.round("a", T0 + 2000)
    same = s.sign(A, ["a"], "scores", "study:link", full("l.ab", [lab], T0 + 2010, dimension=LINK, prev=at("l.ab"), cites=[at("s.a"), at("s.b")]))
    s.round("a", T0 + 3000)
    loose = s.sign(LOOSE, ["a"], "scores", "study:statement", full("s.a", [sa], T0 + 3010))
    s.sign(A, ["a"], "scores", "study:link", full("l.ab", [lab], T0 + 3020, dimension=LINK, prev=[same, 0], cites=[[loose, 0], at("s.b")]))
    again = s.round("a", T0 + 4000)
    s.sign(A, ["a"], "scores", "study:link", full("l.ab", [lab], T0 + 4010, dimension=LINK, prev=[again, 0], cites=[at("s.b")]))
    s.round("a", T0 + 5000)
    s.read("a")

    # ---- an own row not read
    s = Script("an own row not read", "Rows of the node's own key that the Kernel's door refuses, signed by hand: one with no "
               "evidence and one with a score of 1. Each line is unsettled, and nothing is signed for it.", [node("a", A, home="pair")])
    s.start("a", cfg("s"))
    r = s.round("a", T0)
    s.sign(A, ["a"], "scores", "study:statement", without(full("s.a", [pair.record("s", "s.a")], T0 + 10, prev=[r, 0]), "evidence_refs"))
    s.sign(A, ["a"], "scores", "study:statement", full("s.b", [pair.record("s", "s.b")], T0 + 10, score=1, prev=[r, 1]))
    s.round("a", T0 + 1000)
    s.read("a")

    # ---- a score turns alone
    weaker = Home(out, "weaker")
    weaker.store("s", [meas("c.base"), on("c.top", ["c.base"])])
    weaker.make()
    s = Script("a score turns alone", "A conclusion whose ground is replaced by a weaker record: its own file is as it was and "
               "its score turns to -1. Both lines are signed again, each following its row.", [node("a", A, home="weaker")])
    s.start("a", cfg("s"))
    s.round("a", T0)
    s.edit("a", "s", put=[rec(st("c.base"))], rows=True)
    s.round("a", T0 + 1000)
    s.read("a")
    s.round("a", T0 + 2000)

    # ---- cites a line with no row
    order, across = basic.order("s"), stands.order("ground", "upper")
    s = Script("cites a line with no row", "A link whose file changes after one of the records it cites was ended: that record's "
               "line has no row in the round, so the link is reported and not signed. In one store, and with the record in a "
               "store the link's store stands on. Until its file changes the link is left as it is.",
               [node("a", A, home="basic"), node("b", B, home="stands")])
    turned = rec(link("l.ab", "s.b", "s.a"))
    s.start("a", cfg("s"))
    r = s.round("a", T0)
    s.sign(A, ["a"], "withdraws", "study:statement", {"asserted_at": T0 + 10, "cohort_scope": "self", "target": [r, order.index("s.a")]},
           sub="s.a")
    s.round("a", T0 + 1000)
    s.edit("a", "s", put=[turned], rows=True)
    s.round("a", T0 + 2000)
    s.read("a")
    s.start("b", cfg("upper", "ground"))
    r = s.round("b", T0)
    s.sign(B, ["b"], "withdraws", "study:statement", {"asserted_at": T0 + 10, "cohort_scope": "self", "target": [r, across.index("s.a")]},
           sub="s.a")
    s.edit("b", "upper", put=[turned], rows=True)
    s.round("b", T0 + 1000)
    s.read("b")

    # ---- refused and still standing
    s = Script("refused and still standing", "A store whose also.json names a configured store and a folder that is none, in a "
               "ring with that store: it is refused for its also.json, and the other for the ring.", [node("a", A, home="stands")])
    s.edit("a", "r1", put=[text("also.json", "[\"../r2\", \"../nowhere\"]\n")])
    s.start("a", cfg("r1", "r2"))
    s.round("a", T0)

    # ---- served when stopped
    s = Script("served when stopped", "A store at federation serves the bytes of its lines that have a row, where its pass was "
               "stopped and where the door refused a put. A put that a rule of the door answers is not counted toward the stop.",
               [node("a", A, home="stopped")])
    s.start("a", cfg(fed("s"), fed("t")))
    s.round("a", T0, stop_after=1)
    s.blob("a", stopped.record("s", "s.a"))
    s.blob("a", stopped.record("s", "s.b"))
    s.round("a", T0 + 1000, door=[{"record": "s.c", "answer": "error", "text": "the script refuses s.c"}])
    s.blob("a", stopped.record("s", "s.b"))
    s.blob("a", stopped.record("s", "s.c"))
    s.blob("a", stopped.record("t", "t.a"))
    s.edit("a", "t", put=[rec(st("t.b"))], rows=True)
    s.round("a", T0 + 2000, door=[{"record": "s.c", "answer": "pending"}], stop_after=1)
    s.round("a", T0 + 3000)

    # ---- a row with another id
    s = Script("a row with another id", "The gate's door answers a put with a row whose id is not the statement's: the pass "
               "stops there, and the next round signs the row.", [node("a", A, home="pair")])
    s.start("a", cfg("s"))
    s.round("a", T0, door=[{"record": "s.b", "answer": "row"}])
    s.round("a", T0 + 1000)

    # ---- wanted when refused
    s = Script("wanted when refused", "A store with lines that lack a file. Where the door refuses a put, they are reported and "
               "their files are wanted. Where the Kernel's door refuses a line below them, nothing of the store is reported or "
               "wanted.", [node("a", A, home="nothold"), node("b", B, home="one")])
    s.start("a", cfg("s", blobs=["blobs"]))
    s.round("a", T0, door=[{"record": "n.blob", "answer": "error", "text": "the script refuses n.blob"}])
    s.start("b", cfg("s", blobs=["blobs"]))
    s.round("b", T0, lines=lines("s", line("h.lacks", STATEMENT, [sha(b"held nowhere at all\n")]), line("h.bad", STATEMENT, [d2], 3 * ONE)))

    # ---- wanted by two stores
    wanted2 = Home(out, "wanted2")
    lacked = b"a file two stores name and neither holds\n"
    wanted2.store("ground", [with_files("g.x", [lacked])], listed=[named(lacked, "docs/ground.txt")])
    wanted2.store("upper", [with_files("u.x", [lacked])], listed=[named(lacked, "docs/upper.txt")], also=["../ground"])
    wanted2.make()
    s = Script("wanted by two stores", "Two stores lack one file, and the store named first in the configuration is passed "
               "second: the file is wanted once, for the store named first.", [node("a", A, home="wanted2")])
    s.start("a", cfg("upper", "ground"))
    s.round("a", T0)

    # ---- served from two files
    twofiles = Home(out, "twofiles")
    ta, ua = dump(st("t.a")), dump(st("u.a"))
    twofiles.file("p/evidence/t.json", ta)
    twofiles.file("p/evidence/u.json", ua)
    twofiles.store("p", [st("t.a"), with_files("t.b", [ta]), st("u.a"), with_files("u.b", [ua])],
                   listed=[held(ta, "evidence/t.json"), held(ua, "evidence/u.json")])
    twofiles.make()
    s = Script("served from two files", "A digest that two lines of a store at federation hold from two files: a record's own "
               "file, and a copy of it listed as another record's source. It is served while either file still has the bytes.",
               [node("a", A, home="twofiles")])
    s.start("a", cfg(fed("p")))
    s.round("a", T0)
    s.blob("a", sha(ta))
    s.blob("a", sha(ua))
    s.edit("a", "p", put=[text("records/t.a.json", "changed\n")])
    s.edit("a", "p", put=[text("evidence/u.json", "changed\n")])
    s.blob("a", sha(ta))
    s.blob("a", sha(ua))
    s.edit("a", "p", put=[text("evidence/t.json", "changed\n")])
    s.edit("a", "p", put=[text("records/u.a.json", "changed\n")])
    s.blob("a", sha(ta))
    s.blob("a", sha(ua))

    # ---- evidence in another order
    order = twofiles.order("p")
    s = Script("evidence in another order", "A head signed by hand with the node's own key whose digests are its line's in "
               "another order: the line is signed again, following that head. A head with them in the line's order is left.",
               [node("a", A, home="twofiles")])
    s.start("a", cfg("p"))
    r = s.round("a", T0)
    at = lambda i: [r, order.index(i)]
    s.sign(A, ["a"], "scores", "study:statement", full("t.b", [sha(ta), twofiles.record("p", "t.b")], T0 + 10, prev=at("t.b")))
    s.sign(A, ["a"], "scores", "study:statement", full("u.b", [twofiles.record("p", "u.b"), sha(ua)], T0 + 10, prev=at("u.b")))
    s.round("a", T0 + 1000)
    s.read("a")

    # ---- lacks a file and cites a line with no row
    both = Home(out, "both")
    m1, m2 = b"a file the ground lacks\n", b"a file the conclusion lacks\n"
    both.store("s", [with_files("b.none", [m1]), on_files("b.top", ["b.none"], [m2])],
               listed=[named(m1, "docs/m1.txt"), named(m2, "docs/m2.txt")])
    both.make()
    s = Script("lacks a file and cites a line with no row", "A line that lacks a file and cites a line with no row: it is "
               "reported as lacking the file, and the file is wanted.", [node("a", A, home="both")])
    s.start("a", cfg("s"))
    s.round("a", T0)

    # ---- also with an entry that is no text
    s = Script("also with an entry that is no text", "An also.json whose texts each name a configured store, with an entry that "
               "is no text: the store is refused for it, and the store it names is passed.", [node("a", A, home="stands")])
    s.edit("a", "lone", put=[text("also.json", "[\"../ground\", 7]\n")])
    s.start("a", cfg("lone", "ground"))
    s.round("a", T0)

    # ---- a second blob folder
    s = Script("a second blob folder", "A file that only the second blob folder holds: its line is signed, and a store at "
               "federation serves it.", [node("a", A, home="one")])
    s.start("a", cfg(fed("s"), blobs=["blobs", "more"]))
    s.round("a", T0, lines=lines("s", line("h.first", STATEMENT, [d1]), line("h.second", STATEMENT, [sha(b3)])))
    s.blob("a", d1)
    s.blob("a", sha(b3))

    # ---- no longer served
    s = Script("no longer served", "A record of a store at federation stops naming a file: the next round signs the record "
               "again, and the store no longer serves the file, which is still where it was.", [node("a", A, home="stale")])
    s.start("a", cfg(fed("s4")))
    s.round("a", T0)
    s.blob("a", sha(g))
    s.blob("a", stale.record("s4", "d.1"))
    s.edit("a", "s4", put=[rec(st("d.1"))], rows=True)
    s.round("a", T0 + 1000)
    s.blob("a", sha(g))
    s.blob("a", stale.record("s4", "d.1"))
    s.blob("a", sha(dump(st("d.1"))))

    # ---- a refresh before a round
    s = Script("a refresh before a round", "What is held is brought up to date before the module has made a round: no file is "
               "written. After a round it is. A module started again writes none until its own first round.",
               [node("a", A, home="one")])
    s.start("a", cfg("s"))
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.first", [d1], T0 + 10))
    s.refresh("a")
    s.read("a")
    s.round("a", T0)
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.second", [d2], T0 + 20))
    s.refresh("a")
    s.start("a", cfg("s"))
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.third", [d1], T0 + 30))
    s.refresh("a")
    s.read("a")
    s.round("a", T0 + 1000)

    # ---- unchanged in a refused store
    s = Script("unchanged in a refused store", "A line handed to a store cites a line of an earlier store. That store's plan "
               "found the line unchanged, and the store was then refused for a placement: the line has no row in the round, "
               "and the handed line is reported as citing a line with no row.", [node("a", A, home="door3")])
    s.start("a", cfg("s1", "s2"))
    r = s.round("a", T0)
    s.sign(A, ["a"], "scores", "study:statement", full("p.b", [door3.record("s1", "p.b")], T0 + 10, "federation", prev=[r, 1]))
    s.round("a", T0 + 1000, lines=lines("s2", line("q.a", STATEMENT, [door3.record("s2", "q.a")], cites=["p.a"])))
    s.read("a")

    # ---- another sub
    s = Script("another sub", "Rows of a second key signed by hand at federation under a sub that is not their record: the "
               "signer's name, as the build before the mend of 2026-12-23 had it, another record's id, and an empty one; and a "
               "supersedes of a row that is read, under the signer's name. Each is held, and none is read or served. The row "
               "the supersedes names stays the record's one head.", [node("a", A, home="one")])
    s.start("a", cfg(fed("s"), blobs=["blobs"]))
    s.round("a", T0)
    plain = lambda i: full(i, [d1], T0 + 10, "federation")
    good = s.sign(LOOSE, ["a"], "scores", "study:statement", plain("q.good"))
    unread = [s.sign(LOOSE, ["a"], "scores", "study:statement", plain(i), sub=sub)
              for i, sub in [("q.signer", iss(LOOSE)), ("q.other", "q.elsewhere"), ("q.empty", "")]]
    unread.append(s.sign(LOOSE, ["a"], "supersedes", "study:statement",
                         full("q.good", [d2], T0 + 20, "federation", target=[good, 0]), sub=iss(LOOSE)))
    s.refresh("a")
    s.read("a")
    s.read("a", "commons")
    s.get("a", "/study/v1/status")
    s.records("a", LOOSE)
    for i in ["q.good", "q.signer", "q.other", "q.elsewhere", "q.empty"]:
        s.record("a", LOOSE, i)
    for c in [good] + unread:
        s.row("a", [c, 0])

    # ---- an end under another sub
    order = five.order("s")
    s = Script("an end under another sub", "Ending rows of the node's own key signed by hand whose sub is not their target's. A "
               "withdraws under the signer's name, as the build before the mend had it: the record it names is not ended, and "
               "the read has an end for a record with that name for its id. A recants under the id of another record of the "
               "store: the record it names is not ended, and that other record is split. A withdraws under an empty sub: held, "
               "and not read. A recants under its target's sub ends the record.", [node("a", A, home="five")])
    s.start("a", cfg("s"))
    r = s.round("a", T0)
    end = lambda i: {"asserted_at": T0 + 10, "cohort_scope": "self", "target": [r, order.index(i)]}
    s.sign(A, ["a"], "withdraws", "study:statement", end("s.a"), sub=iss(A))
    s.sign(A, ["a"], "recants", "study:statement", end("s.b"), sub="s.c")
    s.sign(A, ["a"], "withdraws", "study:statement", end("s.d"), sub="")
    s.sign(A, ["a"], "recants", "study:statement", end("s.e"), sub="s.e")
    s.round("a", T0 + 1000)
    s.read("a")
    s.get("a", "/study/v1/status")

    # ---- an own row under another sub
    s = Script("an own row under another sub", "A row of the node's own key for a line's record, signed by hand under the "
               "signer's name before the module's first round, as the build before the mend signed it. It says what the line "
               "says. The line is unsettled, and nothing is signed for it. The store's other line is signed.",
               [node("a", A, home="pair")])
    s.start("a", cfg("s"))
    s.sign(A, ["a"], "scores", "study:statement", full("s.a", [pair.record("s", "s.a")], T0), sub=iss(A))
    s.round("a", T0 + 1000)
    s.read("a")
    s.round("a", T0 + 2000)

    # ---- an end that waits
    s = Script("an end that waits", "A withdraws of the node's own key, signed by hand under a line's record, that names a row "
               "the node does not hold. It is held and not concluded: the line is unsettled, and nothing is signed for it. "
               "Once the row it names is held, it is the record's end.", [node("a", A, home="pair")])
    s.start("a", cfg("s"))
    r = s.round("a", T0)
    x = s.sign(A, [], "scores", "study:statement", full("s.a", [pair.record("s", "s.a")], T0 + 10, prev=[r, 0]))
    s.sign(A, ["a"], "withdraws", "study:statement", {"asserted_at": T0 + 20, "cohort_scope": "self", "target": [x, 0]}, sub="s.a")
    s.round("a", T0 + 1000)
    s.read("a")
    s.put("a", [x, 0])
    s.round("a", T0 + 2000)
    s.read("a")


def main(a):
    out = ROOT / "rust" / "node" / "pins"
    if a[:1] == ["--to"] and len(a) == 2:
        out = Path(a[1])
    elif a:
        raise SystemExit(__doc__)
    out.mkdir(parents=True, exist_ok=True)
    if (out / "stores").exists():
        shutil.rmtree(out / "stores")
    scripts(out)
    for script in SCRIPTS:
        for call in script["calls"]:
            if "sign" in call and "sub" not in call and not isinstance(call["row"].get("record"), str):
                raise SystemExit("%s: a row signed by hand has neither a sub nor a record" % script["name"])
    used = sorted({k for s in SCRIPTS for n in s["nodes"] for k in (n["key"], n["owner"]) if k is not None}
                  | {c["sign"] for s in SCRIPTS for c in s["calls"] if "sign" in c})
    doc = {"spec": PINS, "keys": {str(k): iss(k) for k in used}, "scripts": SCRIPTS}
    (out / "scripts.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    files = sum(1 for p in (out / "stores").rglob("*") if p.is_file())
    print("%d scripts, %d calls, %d keys, %d files in stores/" % (len(SCRIPTS), sum(len(s["calls"]) for s in SCRIPTS), len(used), files))


if __name__ == "__main__":
    main(sys.argv[1:])
