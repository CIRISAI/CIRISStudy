# Makes the six vectors of p17 again from the words of NODE.md 4.2, with no CIRIS code, and compares with the kept lines.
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
def payload(iss, dimension, record, score, blobs, at, cites=(), prev=None):
    m = {"spec": "ciris/study/0", "score": score, "author": iss, "record": record, "dimension": dimension,
         "asserted_at": at, "cohort_scope": "self", "evidence_refs": [[-16, sha(b)] for b in blobs]}
    refs = {}
    if cites: refs["also"] = {"cites": sorted((ref(c) for c in cites), key=enc)}
    if prev: refs["prev"] = ref(prev)
    if refs: m["refs"] = refs
    return enc(m)
def row_id(family, iss, pl): return sha(enc(["CEG-row/2", "scores", family, iss, iss, pl]))
kept = open(sys.argv[1], encoding="utf-8").read().splitlines()
iss = [l for l in kept if l.startswith("TRIAL vector: the signer's iss")][0].split(": ", 2)[2]
printed = {}
for l in kept:
    m = re.match(r"TRIAL vector: (.*), (study:\w+): (payload|row id) ([0-9a-f]+)", l)
    if m: printed[(m.group(1), m.group(3))] = m.group(4)
T0 = 1790000000000
S, L = "study:statement", "study:link"
made = {}
for name, blob in (("trial.vector.a", b"a"), ("trial.vector.b", b"b"), ("trial.vector.c", b"c")):
    pl = payload(iss, S + ":v1", name, 1000000, [blob], T0); made[name] = (pl, row_id(S, iss, pl))
a, b, c = (made[n][1] for n in ("trial.vector.a", "trial.vector.b", "trial.vector.c"))
pl = payload(iss, L + ":v1", "trial.vector.d", -1000000, [b"d1", b"d2"], T0, cites=[a, b, c]); made["trial.vector.d"] = (pl, row_id(L, iss, pl))
pl = payload(iss, S + ":v1", "trial.vector.a", 1000000, [b"a2"], T0 + 1, cites=[b], prev=a)
made["trial.vector.a, the row that follows and cites one"] = (pl, row_id(S, iss, pl))
pl = payload(iss, S + ":v1", "trial.vector.b", 1000000, [b"b2"], T0 + 1, prev=b)
made["trial.vector.b, the row that follows and cites nothing"] = (pl, row_id(S, iss, pl))
ok = 0
for name, (pl, rid) in made.items():
    same_p = printed[(name, "payload")] == pl.hex(); same_i = printed[(name, "row id")] == rid.hex()
    ok += same_p and same_i
    print(f"{name}: payload {len(pl)} bytes, the same: {same_p}; row id the same: {same_i}")
print("vectors made again from 4.2:", ok, "of", len(made))
