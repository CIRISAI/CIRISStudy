#!/usr/bin/env python3
"""Run every reader's own Rust tests again, on the version that reader read, put together the way the reports say.

    python3 rerun.py [PATH TO CIRISLock] [--only EXPERIMENT...]

Writes rerun.tsv. With --only, the other experiments' lines are kept as they are. A test here passes when the weakness it names is PRESENT in that version, unless its report says otherwise.
Nothing in CIRISLock is written to: the files are read from git and built in a folder of their own.
"""
import concurrent.futures as cf, csv, hashlib, json, re, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ARGS = sys.argv[1:]
ONLY = set(ARGS[ARGS.index("--only") + 1:]) if "--only" in ARGS else set()
ARGS = ARGS[:ARGS.index("--only")] if "--only" in ARGS else ARGS
REPO = Path(ARGS[0]) if ARGS else Path.home() / "CIRISLock"
DATA = json.loads((HERE / "experiments.json").read_text(encoding="utf-8"))
EX = {e["id"]: e for e in DATA["experiments"]}
LIMIT = 600


def show(path):
    if path.startswith("recovered/"):       # not in CIRISLock: see recovered/README.md
        return (HERE / path).read_text(encoding="utf-8")
    return subprocess.run(["git", "-C", str(REPO), "show", DATA["commit"] + ":" + path], capture_output=True, text=True, check=True).stdout


def lines_from(t, n):
    return "\n".join(t.split("\n")[n - 1:])


def append(base, *files, start=1):
    return base + "\n" + "\n".join(lines_from(show(f), start) for f in files), {}


def before_last(base, *files, start=1):
    b = base.rstrip().split("\n")
    if b[-1] != "}":
        raise ValueError("the reference doesn't end with the brace that closes its tests")
    return "\n".join(b[:-1] + [lines_from(show(f), start) for f in files] + ["}"]) + "\n", {}


def beside(base, *files):
    add = "".join('\n#[cfg(test)]\n#[path = "%s"]\nmod %s;\n' % (Path(f).name, "review_" + str(k)) for k, f in enumerate(files))
    return base + add, {Path(f).name: show(f) for f in files}


def r(name):
    return "reports/" + name


def vectors(b):                             # its test reads a file that the reader's own script makes
    with tempfile.TemporaryDirectory() as d:
        (Path(d) / "make.py").write_text(show(r("link4_claims_vectors.py")), encoding="utf-8")
        subprocess.run([sys.executable, "-I", "make.py", "vectors.txt"], cwd=d, check=True)
        made = (Path(d) / "vectors.txt").read_text(encoding="utf-8")
    return append(b, r("link4_claims_tests.rs"))[0], {"vectors.txt": made}


def jobs():
    for i in range(1, 16):
        e = "lock.v%d.review%d" % (i, i)
        names = {5: ["attack5_tests.rs"], 6: ["attack6_tests.rs", "attack6_fuzz.rs"]}.get(i, ["attack%d_tests.rs" % i])
        for n in names:
            yield e, [r(n)], (lambda b, n=n: before_last(b, r(n))) if i == 4 else (lambda b, n=n: append(b, r(n)))
    for who, n in (("claims", "link1_attack.rs"), ("machine", "link1_directed.rs")):
        yield "link.v1.read1_" + who, [r(n)], lambda b, n=n: append(b, r(n))
    # both readers of link version 1 were given a file that differs slightly from the one that was kept
    read = "recovered/cirislink_v1_as_read.rs"
    for who, n in (("claims", r("link1_attack.rs")), ("claims", "recovered/link1_claims_attacks.rs"), ("machine", r("link1_directed.rs"))):
        yield "link.v1.read1_" + who, [n], lambda b, n=n: append(b, n), read
    for who in ("claims", "machine"):
        yield "link.v2.read2_" + who, [r("link2_%s_tests.rs" % who)], lambda b, w=who: append(b, r("link2_%s_tests.rs" % w))
    yield "link.v3.read3_claims", [r("link3_claims_tests.rs")], lambda b: append(b, r("link3_claims_tests.rs"))
    for n in ("link3_machine_adversary.rs", "link3_machine_probes.rs"):
        yield "link.v3.read3_machine", [r(n)], lambda b, n=n: beside(b, r(n))
    yield "link.v4.read4_claims", [r("link4_claims_tests.rs")], vectors
    for n in ("break1", "break2", "fuzz", "fuzz2", "fuzz_fix", "fuzz_fix2", "panics"):
        yield "link.v4.read4_machine", [r("link4_machine_%s.rs" % n)], lambda b, n=n: append(b, r("link4_machine_%s.rs" % n))
    for n in ("tests", "dump"):
        yield "link.v5.read5_claims", [r("link5_claims_%s.rs" % n)], lambda b, n=n: append(b, r("link5_claims_%s.rs" % n))
    for n in ("directed", "random", "fuzz"):
        yield "link.v5.read5_machine", [r("link5_machine_%s.rs" % n)], lambda b, n=n: append(b, r("link5_machine_common.rs"), r("link5_machine_%s.rs" % n))

    def whole(b):                           # this file ends the reference's test module itself
        x = b.rstrip().split("\n")
        return "\n".join(x[:-1] + [lines_from(show(r("link6_claims_tests.rs")), 5)]), {}
    yield "link.v7.read6_claims", [r("link6_claims_tests.rs")], whole

    def shim(b):
        src, _ = append(b, r("link6_machine_shim.rs"), start=2)
        return src, {n: show(r(n)) for n in ("link6_machine_driver.rs", "link6_machine_names.rs")}
    yield "link.v7.read6_machine", [r("link6_machine_driver.rs"), r("link6_machine_names.rs")], shim
    yield "link.v8.read7_claims", [r("link7_claims_tests.rs")], lambda b: before_last(b, r("link7_claims_tests.rs"), start=5)
    for n in ("driver1", "driver2", "tests"):
        yield "link.v8.read7_machine", [r("link7_machine_%s.rs" % n)], lambda b, n=n: beside(b, r("link7_machine_%s.rs" % n))
    yield "link.v9.read8_claims", [r("link8_claims/tests.rs")], lambda b: append(b, r("link8_claims/tests.rs"), start=4)
    yield "link.v9.read8_machine", [r("link8_machine_driver.rs"), r("link8_machine_tests.rs")], lambda b: before_last(b, r("link8_machine_driver.rs"), r("link8_machine_tests.rs"))
    yield "link.v10.read9_claims", [r("link9_claims/tests.rs")], lambda b: before_last(b, r("link9_claims/tests.rs"), start=5)
    yield "link.v10.read9_machine", [r("link9_machine_tests.rs")], lambda b: beside(b, r("link9_machine_tests.rs"))

    def blocks(b):
        t = show(r("link10_claims/tests.rs"))
        one, two = re.split(r"^// ---- block 2.*\n", re.split(r"^// ---- block 1.*\n", t, flags=re.M)[1], flags=re.M)
        x = b.split("\n")
        return "\n".join(x[:2317] + [one] + x[2317:2546] + [two] + x[2546:]), {}
    yield "link.v11.read10_claims", [r("link10_claims/tests.rs")], blocks
    yield "link.v11.read10_machine", [r("link10_machine_tests.rs")], lambda b: append(b, r("link10_machine_tests.rs"), start=5)
    yield "link.v12.read11_claims", [r("link11_claims/tests.rs")], lambda b: before_last(b, r("link11_claims/tests.rs"), start=5)
    yield "link.v12.read11_machine", [r("link11_machine_tests.rs")], lambda b: before_last(b, r("link11_machine_tests.rs"), start=5)
    for who, n in (("claims", "link12_claims/tests.rs"), ("machine", "link12_machine_tests.rs")):
        yield "link.v13.read12_" + who, [r(n)], lambda b, n=n: append(b, r(n))


def build(d, main, src, extra):
    for n, t in {main: src, **extra}.items():
        (d / n).write_text(t, encoding="utf-8")
    p = subprocess.run(["rustc", "--edition", "2021", "-O", "--cap-lints", "allow", "--test", main, "-o", "t"], cwd=d, capture_output=True, text=True)
    return None if p.returncode == 0 else next((x for x in p.stderr.split("\n") if x.startswith("error")), "didn't build")


def names(d):
    out = subprocess.run(["./t", "--list"], cwd=d, capture_output=True, text=True).stdout
    return {x[:-6] for x in out.split("\n") if x.endswith(": test")}


def one(job):
    eid, files, put = job[:3]
    e, start = EX[eid], time.time()
    main = "cirislink.rs" if e["beside"] else "cirislock.rs"
    version = job[3] if len(job) > 3 else e["object"]
    base = show(version)
    lock = {"cirislock.rs": show(e["beside"])} if e["beside"] else {}
    digest = hashlib.sha256("".join(show(f) for f in files).encode()).hexdigest()
    with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
        a, b = Path(a), Path(b)
        why = build(a, main, base, lock)
        if not why:
            try:
                src, extra = put(base)
                why = build(b, main, src, {**lock, **extra})
            except ValueError as x:
                why = str(x)
        if why:
            return [eid, version, " ".join(files), digest, 0, 0, "", "didn't build: " + why, round(time.time() - start, 1)]
        own, mine = names(a), None
        mine = sorted(names(b) - own)
        good, bad, late = 0, [], []
        for t in mine:
            try:
                p = subprocess.run(["./t", t, "--exact"], cwd=b, capture_output=True, text=True, timeout=LIMIT)
                if p.returncode == 0 and "1 passed" in p.stdout:
                    good += 1
                elif "1 ignored" in p.stdout:
                    late.append(t + " (marked ignore)")
                else:
                    bad.append(t)
            except subprocess.TimeoutExpired:
                late.append(t + " (over %d s)" % LIMIT)
    return [eid, version, " ".join(files), digest, len(mine), good, " ".join(bad), "; ".join(late), round(time.time() - start, 1)]


if __name__ == "__main__":
    OUT = HERE / "rerun.tsv"
    old = list(csv.reader(OUT.open(encoding="utf-8"), delimiter="\t"))[1:] if ONLY and OUT.exists() else []
    rows, todo = [], [j for j in jobs() if not ONLY or j[0] in ONLY]
    with cf.ThreadPoolExecutor(2) as ex:
        for row in ex.map(one, todo):
            rows.append(row)
            print("%-26s %-46s %3d of %3d  %s %s  %ss" % (row[0], row[2][-46:], row[5], row[4], row[6], row[7], row[8]), flush=True)
    order = {j[0]: k for k, j in reversed(list(enumerate(jobs())))}
    rows = sorted([x for x in old if x[0] not in ONLY] + rows, key=lambda x: order[x[0]])
    with OUT.open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["experiment", "version", "tests", "tests_sha256", "run", "passed", "failed", "not_finished", "seconds"])
        w.writerows(rows)
    print("DONE", len(rows), "files,", sum(int(x[4]) for x in rows), "tests,", sum(int(x[5]) for x in rows), "passed")
