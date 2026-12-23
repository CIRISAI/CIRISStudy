# Makes the rows of p20 again from the words of NODE.md 4.2 as mended, with no CIRIS code, and compares with the kept
# lines: a row's `sub` is its record's id, and a withdraws or a recants has its target's.
import hashlib, re, sys
def head(major, n):
    if n < 24: return bytes([major << 5 | n])
    for add, size in ((24, 1), (25, 2), (26, 4), (27, 8)):
        if n < 1 << (8 * size): return bytes([major << 5 | add]) + n.to_bytes(size, "big")
def enc(v):
    if isinstance(v, bool): raise ValueError
    if isinstance(v, int): return head(0, v) if v >= 0 else head(1, -1 - v)
    if isinstance(v, bytes): return head(2, len(v)) + v
    if isinstance(v, str): b = v.encode(); return head(3, len(b)) + b
    if isinstance(v, list): return head(4, len(v)) + b"".join(enc(x) for x in v)
    if isinstance(v, dict):
        items = sorted((enc(k), enc(x)) for k, x in v.items())
        return head(5, len(items)) + b"".join(k + x for k, x in items)
    raise ValueError
sha = lambda b: hashlib.sha256(b).digest()
ref = lambda rid: [2, [-16, rid]]
def payload(iss, dimension, record, score, blobs, at, cites=(), prev=None, scope="self", target=None):
    m = {"spec": "ciris/study/0", "score": score, "author": iss, "record": record, "dimension": dimension,
         "asserted_at": at, "cohort_scope": scope, "evidence_refs": [[-16, sha(b)] for b in blobs]}
    refs = {}
    if cites: refs["also"] = {"cites": sorted((ref(c) for c in cites), key=enc)}
    if prev: refs["prev"] = ref(prev)
    if target: refs["target"] = ref(target)
    if refs: m["refs"] = refs
    return enc(m)
def ending(iss, at, target): return enc({"author": iss, "asserted_at": at, "cohort_scope": "self", "refs": {"target": ref(target)}})
def row_id(kind, family, sub, iss, pl): return sha(enc(["CEG-row/2", kind, family, sub, iss, pl]))
kept = open(sys.argv[1], encoding="utf-8").read().splitlines()
def said(start): return [l for l in kept if l.startswith(start)][0][len(start):]
printed = {}
for l in kept:
    m = re.match(r"TRIAL sub(?: vector| act)?: (.*?)(?:, study:\w+)?: (payload|row id) ([0-9a-f]+)", l)
    if m: printed[(m.group(1), m.group(2))] = m.group(3)
T0 = 1790000000000
S, L = "study:statement", "study:link"
made = {}
def plain(iss, record, blob, sub=None, scope="self"):
    pl = payload(iss, S + ":v1", record, 1000000, [blob], T0, scope=scope)
    return pl, row_id("scores", S, record if sub is None else sub, iss, pl)

# the six vectors, each under its record's id
iss = said("TRIAL sub vector: the signer's iss and author: ").split(";")[0]
for name, blob in (("trial.vector.a", b"a"), ("trial.vector.b", b"b"), ("trial.vector.c", b"c")):
    made[name] = plain(iss, name, blob)
a, b, c = (made[n][1] for n in ("trial.vector.a", "trial.vector.b", "trial.vector.c"))
pl = payload(iss, L + ":v1", "trial.vector.d", -1000000, [b"d1", b"d2"], T0, cites=[a, b, c])
made["trial.vector.d"] = (pl, row_id("scores", L, "trial.vector.d", iss, pl))
pl = payload(iss, S + ":v1", "trial.vector.a", 1000000, [b"a2"], T0 + 1, cites=[b], prev=a)
made["trial.vector.a, the row that follows and cites one"] = (pl, row_id("scores", S, "trial.vector.a", iss, pl))
pl = payload(iss, S + ":v1", "trial.vector.b", 1000000, [b"b2"], T0 + 1, prev=b)
made["trial.vector.b, the row that follows and cites nothing"] = (pl, row_id("scores", S, "trial.vector.b", iss, pl))

# one payload under both subs, and a sub that is not the record's id
made["one payload, sub the signer"] = (None, plain(iss, "trial.sub.both", b"both", sub=iss)[1])
made["one payload, sub the record"] = (None, plain(iss, "trial.sub.both", b"both")[1])
long = "\u00e9" * 65
for what, sub, record in (("an empty sub", "", "trial.sub.empty"), ("a sub of 130 bytes, the record the same text", long, long),
                          ("a sub of 130 bytes, the record another", long, "trial.sub.long"),
                          ("a sub that is another record's id", "trial.sub.elsewhere", "trial.sub.other"),
                          ("a sub with a colon and a space", "trial: sub", "trial: sub")):
    made[what] = (None, plain(iss, record, what.encode(), sub=sub)[1])

# the row of p02 and the two of p04, each under its record's id
q = said("TRIAL sub: the signer of p02 is ")
made["trial.one at self, as in p02"] = (None, plain(q, "trial.one", b'{"spec":"ciris/study/0","type":"statement","id":"trial.one"}')[1])
w = said("TRIAL sub: the signer of p04 is ")
for i, scope in ((1, "self"), (2, "federation")):
    made[f"trial.place{i} at {scope}, as in p04"] = (None, plain(w, f"trial.place{i}", f"blob {i}".encode(), scope=scope)[1])

# the acts
s = said("TRIAL sub act: the signer is ")
names = ["trial.act." + x for x in "abcdefgh"]
t = []
for name in names:
    made[f"{name}, a plain row under its record"] = (None, plain(s, name, name.encode())[1]); t.append(made[f"{name}, a plain row under its record"][1])
for label, kind, n, sub in (("a withdraws of a, its sub its target's", "withdraws", 0, names[0]), ("a withdraws of b, its sub the signer", "withdraws", 1, s),
                            ("a recants of c, its sub its target's", "recants", 2, names[2]),
                            ("a recants of d, its sub the id of another record", "recants", 3, "trial.act.elsewhere")):
    pl = ending(s, T0 + 3, t[n]); made[label] = (pl, row_id(kind, S, sub, s, pl))
for label, n, record, sub in (("a supersedes of e that states e again, its sub its record", 4, names[4], names[4]),
                              ("a supersedes of f that states f again, its sub the signer", 5, names[5], s),
                              ("a supersedes of g that states another record, its sub that record", 6, "trial.act.other", "trial.act.other")):
    pl = payload(s, S + ":v1", record, 1000000, [b"again"], T0 + 5, target=t[n]); made[label] = (pl, row_id("supersedes", S, sub, s, pl))
pl = ending(s, T0 + 3, t[7])
made["the engine's own withdraws of h, given its target's sub"] = (pl, row_id("withdraws", S, names[7], s, pl))
printed[("the engine's own withdraws of h, given its target's sub", "payload")] = said("TRIAL sub act: the engine's own withdraws of h: type").rsplit("payload ", 1)[1]

ok = with_bytes = 0
for name, (pl, rid) in made.items():
    same_i = printed[(name, "row id")] == rid.hex()
    same_p = pl is None or printed[(name, "payload")] == pl.hex()
    ok += same_p and same_i; with_bytes += pl is not None
    print(f"{name}: " + ("" if pl is None else f"payload {len(pl)} bytes, the same: {same_p}; ") + f"row id the same: {same_i}")
print("rows of p20 made again from 4.2 as mended:", ok, "of", len(made), "; with the payload's bytes beside the id:", with_bytes)
sys.exit(0 if ok == len(made) else 1)
