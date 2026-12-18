#!/usr/bin/env python3
"""The path from a repository's open questions to the documents that lead to them. Code only: no model reads or writes anything.

    path.py FOLDER [GROUP]

FOLDER is a source's folder under fields/, with the cards.jsonl that survey.py wrote. GROUP is a milestone or other group of
questions: with it, only that group and the groups before it are followed, with what their questions need first.

Questions come from FOLDER/questions.json if it is there. Any repository can have one written for it, from a roadmap or from open
issues: {"questions": {id: {"words", "needs", "group"}}, "groups": {id: {"adds", "words"}}}. Otherwise they are read from tables
in a file of the repository, as FOLDER/source.json says under "questions":

    file              the file that holds the plan
    ids, needs, words the headings of the columns that hold a row's questions, what they need first, and what each has to deliver
    id                a pattern for one question's id
    aliases           {name: [ids]} for a name the plan gives to several questions together
    standing          words in the needs column that mean "for each result", and not another question
    groups            {ids, adds, words, id}: the same for the table of groups, where `adds` holds the questions a group adds
    ranked            how many documents to take by shared words for a question that names nothing. Without it: 10

A question reaches a document in four ways, and path.tsv says which:

    names    a key in the question's own words is in the name of an experiment. Every file of that experiment is on the path
    linked   the question's own words, or its group's, link to the file. One link further is `linked+1`
    named+1  a document reached in one of those two ways names a key, and the key is in the name of an experiment. A document
             that names more than `wide` keys (40, unless source.json says) is an index, and its keys are not followed
    ranked   the question names nothing, and the document shares the most words with it. Only its headings and its first 1,200
             characters are weighed. This is a guess at where to look, and it is tested before it is trusted

A question's id is never a tie: "A1" is also an equation's number. The path decides what is read, and how closely. It is never
shown to a writer, and a writer is not told which question sent it to a document.

It writes questions.json, path.tsv and, where gather.py has listed the experiments, path.ids: the reports on the path, by id.
"""
import collections, csv, json, math, posixpath, re, subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from survey import LINK, experiments, read, state

DULL = set("a an and are as at be by for from has have in is it its of on or that the this to was were which with not no each both all into their them than then per one two".split())
LOW = 1200


def table_rows(text, want):
    """[{heading: cell}] for every row of every table whose headings include all of `want`. A heading may be one of several names."""
    out, heads = [], None
    for line in text.split("\n"):
        if not line.startswith("|"):
            heads = None
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if heads is None:
            heads = cells if all(any(x in cells for x in w) for w in want) else []
        elif heads and not set("".join(cells)) <= set("-: "):
            out.append(dict(zip(heads, cells)))
    return out


def spread(cell, one):
    """The ids in a cell, with a range such as F8–F10 written out."""
    out = []
    for a, b in re.findall(r"(%s)(?:\s*[–-]\s*(%s))?" % (one, one), cell):
        if b and re.sub(r"\d+$", "", a) == re.sub(r"\d+$", "", b):
            out += [re.sub(r"\d+$", "", a) + str(n) for n in range(int(re.search(r"\d+$", a).group()), int(re.search(r"\d+$", b).group()) + 1)]
        else:
            out += [a] + ([b] if b else [])
    return out


def questions(text, q):
    names = lambda x: x if isinstance(x, list) else [x]
    col = lambda row, x: next((row[n] for n in names(x) if n in row), "")
    out = collections.OrderedDict()
    for row in table_rows(text, [names(q["ids"]), names(q["needs"]), names(q["words"])]):
        ids = [x.strip() for x in re.split(r",|→", col(row, q["ids"])) if re.fullmatch(q["id"], x.strip())]
        if not ids:
            continue
        cell = col(row, q["needs"])
        need = []
        for x in [y.strip() for y in cell.split(",")]:
            need += q.get("aliases", {}).get(x) or ([x] if re.fullmatch(q["id"], x) else [])
        words = col(row, q["words"])
        chain = "→" in col(row, q["ids"])
        parts = [x.strip() for x in re.split(r";|→", words)]
        for n, i in enumerate(ids):
            out[i] = {"words": parts[n] if len(parts) == len(ids) else words, "row": col(row, q["ids"]), "shared_row": len(parts) != len(ids) and len(ids) > 1,
                      "needs": need + ([ids[n - 1]] if chain and n else []), "standing": any(s in cell for s in q.get("standing", []))}
    groups = collections.OrderedDict()
    g = q.get("groups")
    for row in table_rows(text, [names(g["ids"]), names(g["adds"])]) if g else []:
        m = re.match(g["id"], col(row, g["ids"]))
        if m:
            groups[m.group()] = {"adds": spread(col(row, g["adds"]), q["id"]), "words": col(row, g["words"])}
    for k, v in groups.items():
        for i in v["adds"]:
            if i in out:
                out[i]["group"] = k
    return out, groups


def reports_of(folder):
    """{experiment, as survey.py names it: the names gather.py gave its reports}. A path leads to an experiment, and so to every report of it."""
    by = {e["report"]: e["id"] for e in json.loads((folder / "experiments.json").read_text(encoding="utf-8"))["experiments"]}
    cards = [json.loads(x) for x in (folder / "cards.jsonl").read_text(encoding="utf-8").splitlines()[1:]]
    return {k: sorted(by[p] for p in v.get("report", []) if p in by) for k, v in experiments(cards).items()}, by


def upto(qs, groups, last):
    """{question: the first group that needs it}, for the groups up to `last`, with what their questions need first."""
    first = {}

    def need(i, g):
        if i in qs and i not in first:
            first[i] = g
            for x in qs[i]["needs"]:
                need(x, g)
    for g, v in groups.items():
        for i in v["adds"]:
            need(i, g)
        if g == last:
            break
    for g, v in groups.items():                     # a question belongs to the group that adds it, even when an earlier one needs it
        for i in v["adds"]:
            if i in first:
                first[i] = g
        if g == last:
            break
    return first


def terms(text):
    w = [x for x in re.findall(r"[a-z0-9]{2,}", text.lower()) if x not in DULL]
    return w + [a + " " + b for a, b in zip(w, w[1:])]


class Ranker:
    """Shared words, weighed so that a rare word counts for more (TF-IDF). Nothing is learned and nothing is called."""

    def __init__(self, texts):
        self.names = list(texts)
        tf = [collections.Counter(terms(texts[n])) for n in self.names]
        df = collections.Counter(t for c in tf for t in c)
        n = len(tf)
        self.idf = {t: math.log((1 + n) / (1 + d)) + 1 for t, d in df.items() if d <= max(1, n // 2)}
        self.index = collections.defaultdict(list)
        for k, c in enumerate(tf):
            v = {t: (1 + math.log(f)) * self.idf[t] for t, f in c.items() if t in self.idf}
            size = math.sqrt(sum(x * x for x in v.values())) or 1
            for t, x in v.items():
                self.index[t].append((k, x / size))

    def first(self, words, n):
        c = collections.Counter(t for t in terms(words) if t in self.idf)
        v = {t: (1 + math.log(f)) * self.idf[t] for t, f in c.items()}
        size = math.sqrt(sum(x * x for x in v.values())) or 1
        score = collections.Counter()
        for t, x in v.items():
            for k, y in self.index[t]:
                score[k] += x * y / size
        return [(self.names[k], s) for k, s in sorted(score.items(), key=lambda z: (-z[1], self.names[z[0]]))[:n]]


def low(text):
    return " ".join(re.findall(r"^#{1,6} +(.+)$", text, re.M)[:40] + [re.sub(r"\s+", " ", text[:LOW])])


def main(folder, last=None):
    src = json.loads((folder / "source.json").read_text(encoding="utf-8"))
    lines = (folder / "cards.jsonl").read_text(encoding="utf-8").split("\n")
    head, cs = json.loads(lines[0])["commit"], [json.loads(x) for x in lines[1:] if x]
    card = {c["path"]: c for c in cs}
    repo = Path.home() / src["repo"].split("/")[1]
    git = lambda *a: subprocess.run(["git", "-C", str(repo), *a], capture_output=True, check=True).stdout.decode("utf-8", "replace")
    shas = {l.split("\t", 1)[1]: l.split()[2] for l in git("ls-tree", "-r", "-z", head).split("\0") if l}
    q = src.get("questions", {})
    if (folder / "questions.json").exists() and not q:
        kept = json.loads((folder / "questions.json").read_text(encoding="utf-8"))
        qs, groups, plan = collections.OrderedDict(kept["questions"]), collections.OrderedDict(kept.get("groups", {})), None
    else:
        plan = q["file"]
        qs, groups = questions(git("cat-file", "blob", head + ":" + plan), q)
        (folder / "questions.json").write_text(json.dumps({"repo": src["repo"], "commit": head, "file": plan, "questions": qs, "groups": groups}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    if last and last not in groups:
        raise SystemExit("no such group: %s. There are: %s" % (last, ", ".join(groups) or "none"))
    mine = upto(qs, groups, last) if last else {i: v.get("group", "") for i, v in qs.items()}
    key = re.compile(src["keys"]) if src.get("keys") else None
    flat = lambda x: re.sub(r"[^A-Z0-9]", "", x.upper())
    ex = experiments(cs)
    named = collections.defaultdict(set)
    for e in ex:
        named[flat(e.rsplit("/", 1)[-1])].add(e)
    own = lambda k: sorted(e for s, es in named.items() if flat(k) in s for e in es)

    def linked(words, at):
        out = []
        for x in LINK.findall(words):
            y = posixpath.normpath(posixpath.join(posixpath.dirname(at), x)) if at else x
            if y in shas and y not in out:
                out.append(y)
        return out
    rows, seen = [], set()

    def put(i, g, how, p, rank=""):
        if (i, p) not in seen:
            seen.add((i, p))
            c = card.get(p, {})
            rows.append([i, g, how, rank, p, c.get("experiment", ""), state(ex[c["experiment"]]) if c.get("experiment") else ""])
    ties = {}
    for i, g in mine.items():
        ks = sorted(set(key.findall(qs[i]["words"]))) if key else []
        ls = linked(qs[i]["words"], plan or "")
        ties[i] = (ks, ls)
        for k in ks:
            for e in own(k):
                for ps in ex[e].values():
                    for p in sorted(ps):
                        put(i, g, "names", p)
        for p in ls:
            put(i, g, "linked", p)
    for g, v in groups.items():                         # what a group's own row links to, and one link further
        if True:
            for p in linked(v.get("words", ""), plan or ""):
                put("", g, "linked", p)
                for y in card.get(p, {}).get("links", []):
                    if y in shas:
                        put("", g, "linked+1", y)
        if g == last:
            break
    for i, g, how, rank, p, e, s in list(rows):         # the rest of each experiment a path document belongs to
        if e:
            for ps in ex[e].values():
                for y in sorted(ps):
                    put(i, g, how, y)
    wide, passed = int(q.get("wide", 40)), set()
    for i, g, how, rank, p, e, s in list(rows):         # the experiments that those documents name
        ks = card.get(p, {}).get("keys", [])
        if len(ks) > wide:
            passed.add(p)
            continue
        for k in ks:
            for x in own(k):
                for ps in ex[x].values():
                    for y in sorted(ps):
                        put(i, g, "named+1", y)
    n = int(q.get("ranked", 10))
    quiet = [i for i in mine if not ties[i][0] and not ties[i][1]]
    if quiet and n:
        docs = [c["path"] for c in cs if c["path"] != plan]
        body = read(repo, head, docs, shas)
        rk = Ranker({p: low(body[p].decode("utf-8", "replace")) for p in docs})
        for i in quiet:
            for r, (p, s) in enumerate(rk.first(qs[i]["words"], n), 1):
                put(i, mine[i], "ranked", p, r)
    with (folder / "path.tsv").open("w", encoding="utf-8", newline="") as h:
        w = csv.writer(h, delimiter="\t", lineterminator="\n")
        w.writerow(["question", "group", "how", "rank", "document", "experiment", "state"])
        w.writerows(rows)
    exact = [r for r in rows if r[2] not in ("ranked", "named+1")]
    near = [r for r in rows if r[2] != "ranked"]
    es = lambda rs: {r[5] for r in rs if r[5]}
    st = lambda rs: collections.Counter(state(ex[e]) for e in es(rs))
    print("at %s: %d questions%s. %d name a key or a link of their own, %d name nothing" % (head[:12], len(mine), " up to " + last if last else "", len(mine) - len(quiet), len(quiet)))
    print("by names and links: %d documents, %d experiments: %s" % (len({r[4] for r in exact}), len(es(exact)), ", ".join("%s %d" % x for x in sorted(st(exact).items()))))
    print("and the experiments those documents name: %d documents, %d experiments: %s. Passed over as indexes: %s" % (
        len({r[4] for r in near}), len(es(near)), ", ".join("%s %d" % x for x in sorted(st(near).items())), ", ".join(sorted(passed)) or "none"))
    print("with the first %d by shared words for each question that names nothing: %d documents, %d experiments: %s" % (
        n, len({r[4] for r in rows}), len(es(rows)), ", ".join("%s %d" % x for x in sorted(st(rows).items()))))
    if (folder / "experiments.json").exists():
        by = {e["report"]: e["id"] for e in json.loads((folder / "experiments.json").read_text(encoding="utf-8"))["experiments"]}
        reports = sorted({p for e in es(rows) for p in ex[e].get("report", [])})
        ids = sorted(by[p] for p in reports if p in by)
        (folder / "path.ids").write_text("\n".join(ids) + "\n", encoding="utf-8")
        print("reports on the path: %d, of which gather.py listed %d" % (len(reports), len(ids)))
    return 0


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    sys.exit(main(Path(sys.argv[1]), *sys.argv[2:]))
