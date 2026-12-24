#!/usr/bin/env python3
"""Write the scripts, the cases, the sources' description and the stores of brief 3's pins.

    pin_words.py [--to DIR]     DIR is rust/node/pins-words unless given

design/briefs/WORDS.md is the brief, and its part 4.9 says what there must be. rust/node/pins-words/PINS_SHAPE.md says
what each file is. This program runs neither git, nor the module, nor the program study-words, nor the referee: it
writes what they are given. It works out each git id itself, from the bytes git hashes. The gate's test W2 and the
referee's own test hold those ids to git's.
"""
import copy, hashlib, json, shutil, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "harness"))
import pin_node as P
from store import Store

SPEC = "ciris/study-words-pins/0"
T0, ONE_M, A, B, C, LOOSE, OWNER, OTHER_OWNER = P.T0, P.ONE, P.A, P.B, P.C, P.LOOSE, P.OWNER, P.OTHER_OWNER
STATEMENT, LINK = P.STATEMENT, P.LINK
sha, dump = P.sha, P.dump
DATE = "2026-12-24T00:00:00+00:00"


def D(data):
    """A digest as a store writes one."""
    return "sha-256:" + sha(data)


# ---------------------------------------------------------------------------------------------------- git ids

WHO = b"Study pins <pins@example.invalid>"
MODES = {"file": b"100644", "run": b"100755", "link": b"120000", "commit": b"160000"}


def blob_id(data):
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def tree_id(entries):
    """The id of the tree of these entries, a path each, as git writes a tree: a folder is sorted as its name and a slash."""
    kids = {}
    for path, (kind, payload) in entries.items():
        head, _, rest = path.partition("/")
        if rest:
            kids.setdefault(head, {})[rest] = (kind, payload)
        else:
            kids[head] = (kind, payload)
    rows = []
    for name, v in kids.items():
        if isinstance(v, dict):
            rows.append((name.encode() + b"/", b"40000", name.encode(), bytes.fromhex(tree_id(v))))
        else:
            kind, payload = v
            rows.append((name.encode(), MODES[kind], name.encode(), bytes.fromhex(payload if kind == "commit" else blob_id(payload))))
    rows.sort(key=lambda r: r[0])
    body = b"".join(mode + b" " + name + b"\0" + oid for _, mode, name, oid in rows)
    return hashlib.sha1(b"tree %d\0" % len(body) + body).hexdigest()


def commit_id(tree, parent, date, message):
    who = WHO + b" %d +0000" % date
    body = (b"tree " + tree.encode() + b"\n" + (b"parent " + parent.encode() + b"\n" if parent else b"")
            + b"author " + who + b"\ncommitter " + who + b"\n\n" + message)
    return hashlib.sha1(b"commit %d\0" % len(body) + body).hexdigest()


class Source:
    """A git repository the cases fetch from, described. `repo` is the text a store names it by."""

    def __init__(self, name, repo):
        self.name, self.repo, self.commits, self.trees, self.entries = name, repo, [], [], []

    def commit(self, date, message, entries, parent=None):
        tree = tree_id(entries)
        cid = commit_id(tree, self.commits[parent]["id"] if parent is not None else None, date, message.encode())
        listed = []
        for path in sorted(entries, key=lambda p: p.encode()):
            kind, payload = entries[path]
            e = {"path": path}
            if kind == "link":
                e["link"] = payload.decode()
            elif kind == "commit":
                e["commit"] = payload
            else:
                try:
                    text = payload.decode("utf-8")
                    plain = text.encode("utf-8") == payload and not any(c in text for c in "\r\0")
                except UnicodeDecodeError:
                    plain = False
                if plain:
                    e["text"] = text
                else:
                    e["hex"] = payload.hex()
                if kind == "run":
                    e["runs"] = True
            listed.append(e)
        self.commits.append({"date": date, "id": cid, "message": message, "parent": parent, "tree": listed})
        self.trees.append(tree)
        self.entries.append(entries)
        return cid

    def at(self, data, n, path, also=None, **more):
        """A line of files.jsonl that names a file at commit n of this source."""
        e = {"at": path, "commit": self.commits[n]["id"], "date": DATE, "digest": D(data), "kind": "data", "repo": self.repo}
        if also is not None:
            e["also"] = also
        e.update(more)
        return e

    def item(self, n, path):
        """An item of `also`: another commit and path of the same repository."""
        return {"at": path, "commit": self.commits[n]["id"], "date": DATE, "kind": "data"}

    def json(self):
        return {"commits": self.commits, "name": self.name}


ONE, ONE2, TWO, THREE, FOUR, FIVE, SIX = b"one\n", b"one, changed\n", b"two\n", b"three\n", b"four\n", b"five\n", b"six\n"
RUN = b"#!/bin/sh\necho run\n"
RAW = bytes.fromhex("000d0a0dfffe0a0a0d")
CRLF = b"a line\r\nanother\r\n"
EMPTY = b""
SPACE = b"a name with a space\n"
UNI = "\u00fc\n".encode()
STAR = b"star\n"
LINK_TEXT = b"docs/one.txt"
KEPT = b"kept in the store\n"
NOWHERE = b"in no source\n"
VENDORED = "89abcdef0123456789abcdef0123456789abcdef"
LACKS = "0123456789abcdef0123456789abcdef01234567"


def sources():
    alpha = Source("alpha", "pins/alpha")
    first = {
        ".gitattributes": ("file", b"*.txt text eol=crlf\n"),
        "bin/run.sh": ("run", RUN),
        "data/empty": ("file", EMPTY),
        "data/raw.bin": ("file", RAW),
        "docs/[a]*.txt": ("file", STAR),
        "docs/a b.txt": ("file", SPACE),
        "docs/crlf.txt": ("file", CRLF),
        "docs/deep/three.txt": ("file", THREE),
        "docs/one.txt": ("file", ONE),
        "docs/two.txt": ("file", TWO),
        "docs/\u00fcn\u00ef.txt": ("file", UNI),
        "link.txt": ("link", LINK_TEXT),
        "vendored": ("commit", VENDORED),
    }
    alpha.commit(1790000000, "first\n", first)
    second = dict(first)
    second["docs/one.txt"] = ("file", ONE2)
    second["docs/four.txt"] = ("file", FOUR)
    del second["docs/two.txt"]
    alpha.commit(1790000100, "second\n", second, parent=0)
    alpha.commit(1790000200, "a root of its own\n\nWith a second paragraph, and an \u00e9.\n", {"other/five.txt": ("file", FIVE)})

    beta = Source("beta", "pins/beta")
    beta.commit(1790000300, "beta\n", {"docs/one.txt": ("file", ONE), "docs/six.txt": ("file", SIX)})

    # Sixty commits in a line, one new file each, and one commit with 210 files: more than one call of each kind (4.4).
    many = Source("many", "pins/many")
    held = {}
    for n in range(60):
        held = dict(held)
        held["n/%02d.txt" % n] = ("file", b"file %02d of sixty\n" % n)
        many.commit(1790001000 + n, "commit %02d\n" % n, held, parent=n - 1 if n else None)
    many.commit(1790002000, "wide\n", {"w/%03d.txt" % n: ("file", b"file %03d of the wide commit\n" % n) for n in range(210)})
    return alpha, beta, many


# ---------------------------------------------------------------------------------------------------- stores for the cases

def held(data, path):
    return {"date": DATE, "digest": D(data), "kind": "data", "path": path}


def jl(*entries):
    """The text of a files.jsonl with these lines."""
    return "".join(json.dumps(e, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n" for e in entries)


def cites(i, datas):
    """A statement whose sources are these files, in this order."""
    return P.with_files(i, datas)


class Tree:
    """One store under stores/cases/NAME, for a case's `tree` step."""

    def __init__(self, out, name, records, listed=(), files=None, rows=True):
        self.name = "cases/" + name
        self.dir = out / "stores" / "cases" / name
        (self.dir / "records").mkdir(parents=True)
        self.records = {}
        for r in records:
            self.records[r["id"]] = dump(r)
            (self.dir / "records" / (r["id"] + ".json")).write_bytes(dump(r))
        (self.dir / "files.jsonl").write_text(jl(*listed), encoding="utf-8")
        for path, data in (files or {}).items():
            p = self.dir / path
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(data)
        if rows:
            Store(self.dir).make()

    def to(self, path="s"):
        return {"tree": self.name, "to": path}


CASES = []
WORDS_43 = ["already", "copied", "unnamed", "no_source", "fetched", "not_found"]
WORDS_44 = ["commit", "path", "other"]
REFUSALS = ["unreadable", "does_not_fit", "not_a_record_file", "not_a_store", "name_not_utf8", "cannot_read", "bad_source",
            "not_a_folder", "no_git"]
PARTS = ["usage", "gather.lines", "pack.lines", "order", "holds", "places", "bytes", "environment", "blobs", "pack", "steps"]
TO = ["--to", "{here}/blobs"]
SA = ["--source", "pins/alpha={source:alpha}"]
SB = ["--source", "pins/beta={source:beta}"]
SM = ["--source", "pins/many={source:many}"]


def case(name, about, covers, steps, args, withholds=(), env=None, git=True):
    for w in list(covers) + list(withholds):
        if w not in WORDS_43 + WORDS_44 + REFUSALS + PARTS:
            raise SystemExit("%s: no part or word %s" % (name, w))
    for w in withholds:
        if w in PARTS:
            raise SystemExit("%s: withholds names a part, %s" % (name, w))
    c = {"about": about, "covers": sorted(covers)}
    if env:
        c["env"] = env
    c.update({"git": git, "name": name, "steps": list(steps) + [{"run": list(args)}], "withholds": sorted(withholds)})
    if any(x["name"] == name for x in CASES):
        raise SystemExit("two cases are named %s" % name)
    CASES.append(c)


def put(path, text=None, hex=None, here=False):
    step = {"put": path}
    if text is not None:
        step["text"] = text
    else:
        step["hex"] = hex
    if here:
        step["here"] = True
    return step


def blob(data, written=None):
    """A file put in the blob folder under the name of `data`'s digest, with those bytes or with others."""
    return put("blobs/" + sha(data), hex=(data if written is None else written).hex())


def gather(*stores, sources=(SA,)):
    return ["gather", *TO, *[x for s in sources for x in s], *stores]


def pack(*stores):
    return ["pack", *TO, *stores]


def cases(out, alpha, beta, many):
    a0, a1, a2 = (c["id"] for c in alpha.commits)
    b0 = beta.commits[0]["id"]

    one = Tree(out, "one", [cites("w.one", [ONE])], [alpha.at(ONE, 0, "docs/one.txt")])
    holds_one = Tree(out, "holds_one", [cites("w.keeper", [ONE])], [held(ONE, "evidence/one.txt")], {"evidence/one.txt": ONE})
    kept = Tree(out, "kept", [cites("w.kept", [KEPT])], [held(KEPT, "evidence/kept.txt")], {"evidence/kept.txt": KEPT})
    unlisted = Tree(out, "unlisted", [cites("w.none", [NOWHERE])])
    two = Tree(out, "two", [cites("w.a", [TWO]), cites("w.b", [ONE])], [alpha.at(TWO, 0, "docs/two.txt"), alpha.at(ONE, 0, "docs/one.txt")])
    rev = Tree(out, "two_reversed", [cites("w.a", [ONE]), cites("w.b", [TWO])], [alpha.at(TWO, 0, "docs/two.txt"), alpha.at(ONE, 0, "docs/one.txt")])
    holds_four = Tree(out, "holds_four", [cites("k.four", [FOUR])], [held(FOUR, "evidence/four.txt")], {"evidence/four.txt": FOUR})
    mixed = Tree(out, "mixed",
                 [cites("w.a", [ONE, KEPT]), cites("w.b", [TWO, ONE]), cites("w.c", [NOWHERE]), cites("w.d", [SIX]), cites("w.e", [THREE]),
                  cites("w.f", [FOUR]), cites("w.g", [FIVE])],
                 [alpha.at(ONE, 0, "docs/one.txt"), held(KEPT, "evidence/kept.txt"), alpha.at(TWO, 0, "docs/two.txt"),
                  beta.at(SIX, 0, "docs/six.txt"), alpha.at(THREE, 0, "docs/deep/three.txt"), alpha.at(FOUR, 1, "docs/four.txt"),
                  alpha.at(FIVE, 2, "other/nope.txt")],
                 {"evidence/kept.txt": KEPT})
    # Ids whose order is not the order of their file names: `w` is before `w.b`, and `w.b.json` is before `w.json`.
    n1, n2, n3, n4, n5 = (b"nowhere %d\n" % n for n in range(1, 6))
    order1 = Tree(out, "order1", [cites("w", [n1]), cites("w.b", [n2, n3, n2]), cites("w.c", [n3, n5])])
    order2 = Tree(out, "order2", [cites("a", [n4])])
    # One record's references in an order that is neither that of their digests nor that order turned round.
    low, mid, high = sorted((b"nowhere %d\n" % n for n in range(6, 9)), key=sha)
    order3 = Tree(out, "order3", [cites("w.q", [mid, high, low])])
    both = Tree(out, "both", [cites("w.x", [ONE, SIX])], [alpha.at(ONE, 0, "docs/one.txt"), beta.at(SIX, 0, "docs/six.txt")])
    sixty = Tree(out, "sixty", [cites("w.sixty", [b"file %02d of sixty\n" % n for n in range(60)])],
                 [many.at(b"file %02d of sixty\n" % n, n, "n/%02d.txt" % n) for n in range(60)])
    wide = Tree(out, "wide", [cites("w.wide", [b"file %03d of the wide commit\n" % n for n in range(210)])],
                [many.at(b"file %03d of the wide commit\n" % n, 60, "w/%03d.txt" % n) for n in range(210)])
    packed = Tree(out, "packed", [cites("w.a", [KEPT, ONE])], [held(KEPT, "evidence/kept.txt"), alpha.at(ONE, 0, "docs/one.txt")],
                  {"evidence/kept.txt": KEPT})
    rec_one, rec_packed = one.records["w.one"], packed.records["w.a"]

    def lines(*entries):
        """The store's files.jsonl written over, for a case that changes where a file is named."""
        return put("s/files.jsonl", jl(*entries))

    count = lambda n, a=0, c=0, f=0, m=0: "%d wanted: %d already there, %d copied, %d fetched, %d missing" % (n, a, c, f, m)

    # ---------------------------------------------------------------- 4.2: how the arguments are read
    usage = lambda name, about, args, steps=(): case(name, about, ["usage"], [one.to()] + list(steps), args)
    usage("no_command", "No argument at all.", [])
    usage("a_command_alone", "The command and nothing after it.", ["gather"])
    usage("another_command", "A command the program does not have.", ["fetch", *TO, "s"])
    usage("asked_for_help", "`--help` in place of a command.", ["--help"])
    usage("to_with_nothing_after", "`--to` is the last argument.", ["gather", "s", "--to"])
    usage("source_with_nothing_after", "`--source` is the last argument.", ["gather", *TO, "s", "--source"])
    usage("an_option_not_taken", "An argument that begins with `--` and is neither option.", ["gather", *TO, "--from", "x", "s"])
    usage("an_option_not_taken_after_a_store", "The same after a store, for `pack`.", ["pack", *TO, "s", "--also"])
    usage("two_dashes_alone", "`--` alone begins with `--`, and is not taken.", ["gather", *TO, "--", "s"])
    usage("to_twice", "`--to` given twice, with the same folder.", ["gather", *TO, *TO, "s"])
    usage("to_never", "No `--to`.", ["gather", "s"])
    usage("no_store", "No store, for `gather`.", ["gather", *TO, *SA])
    usage("no_store_for_pack", "No store, for `pack`.", ["pack", *TO])
    usage("source_for_pack", "`pack` takes no `--source`.", ["pack", *TO, *SA, "s"])
    usage("used_wrongly_before_a_bad_source", "A `--source` with no `=`, and an option that is not taken: the arguments are read "
          "first, so it ends with 2.", ["gather", *TO, "--source", "nothing", "--bad", "s"])
    case("to_takes_what_follows", "`--to` takes the argument after it, whatever it is: here `--source`. So `s` is a store, and "
         "nothing is there.", ["usage", "not_a_store", "steps"], [], ["gather", "--to", "--source", "s"], ["bad_source"])
    case("source_takes_what_follows", "`--source` takes the argument after it, whatever it is: here `--to`, which has no `=`.",
         ["usage", "bad_source"], [one.to()], ["gather", *TO, "--source", "--to", "s"])
    case("one_dash_is_a_store", "An argument that begins with one `-` is a store.", ["usage", "not_a_store"], [],
         ["gather", *TO, "-s"])

    # ---------------------------------------------------------------- 4.6: the refusals, and their order
    case("not_utf8_before_anything", "An argument that is no UTF-8, in a command with no `--to`: refused, and not ended with 2.",
         ["name_not_utf8", "steps"], [], ["gather", {"hex": "636166e9"}])
    case("not_utf8_after_to", "The folder given to `--to` is no UTF-8.", ["name_not_utf8"], [one.to()], ["pack", "--to", {"hex": "ff"}, "s"])
    case("not_utf8_the_first_of_two", "Two arguments that are no UTF-8: the first is named.", ["name_not_utf8", "steps"], [],
         ["gather", *TO, {"hex": "61ff"}, {"hex": "62fe"}])
    case("not_utf8_where_no_command_is", "The command itself is no UTF-8.", ["name_not_utf8", "steps"], [], [{"hex": "fe"}, *TO, "s"])
    for name, text, about in [("bad_source_no_equals", "pins/alpha", "A `--source` with no `=`."),
                              ("bad_source_nothing_before", "=somewhere", "A `--source` with nothing before its `=`."),
                              ("bad_source_nothing_after", "pins/alpha=", "A `--source` with nothing after its `=`.")]:
        case(name, about, ["bad_source"], [one.to()], ["gather", *TO, "--source", text, "s"], ["no_source", "fetched"])
    case("bad_source_named_twice", "Two `--source` with one NAME: the second is refused, as it was given.", ["bad_source"], [one.to()],
         ["gather", *TO, "--source", "pins/alpha=first", "--source", "pins/alpha=second", "s"])
    case("bad_source_the_first_of_two", "Two bad `--source`: the first is named.", ["bad_source", "steps"], [one.to()],
         ["gather", *TO, "--source", "=x", "--source", "y", "s"])
    case("bad_source_before_a_bad_store", "A bad `--source`, and a store whose `files.jsonl` cannot be read: `bad_source`.",
         ["bad_source", "steps"], [one.to(), put("s/files.jsonl", "{")], ["gather", *TO, "--source", "nothing", "s"], ["unreadable"])
    case("bad_source_before_not_a_folder", "A bad `--source`, and a file where the blob folder is to be: `bad_source`.",
         ["bad_source", "steps"], [one.to(), put("blobs", "a file\n")], ["gather", *TO, "--source", "nothing", "s"], ["not_a_folder"])
    case("not_a_folder", "A file is where the blob folder is to be.", ["not_a_folder"], [one.to(), put("blobs", "a file\n")], gather("s"),
         ["fetched"])
    case("not_a_folder_for_pack", "The same for `pack`.", ["not_a_folder"], [packed.to(), put("blobs", "a file\n")], pack("s"))
    case("not_a_folder_before_a_bad_store", "A file where the blob folder is to be, and a store that is not there: `not_a_folder`.",
         ["not_a_folder", "steps"], [put("blobs", "a file\n")], gather("nowhere"), ["not_a_store"])
    case("a_link_to_a_folder_is_a_folder", "The blob folder is a link to a folder elsewhere in the case's folder: nothing is "
         "refused, and nothing is wanted.", ["not_a_folder", "blobs"], [kept.to(), {"mkdir": "real"}, {"link": "blobs", "to": "real"}],
         gather("s"), ["not_a_folder"], git=False)
    case("not_a_store_nothing_there", "A store that is not there.", ["not_a_store"], [], gather("nowhere"))
    case("not_a_store_a_file", "A store that is a file.", ["not_a_store"], [put("s", "not a store\n")], gather("s"))
    case("not_a_store_for_pack", "`pack` refuses a store that is not there, though the crate's `check` reads one as empty.",
         ["not_a_store"], [], pack("nowhere"))
    case("not_a_store_a_file_for_pack", "`pack` refuses a store that is a file.", ["not_a_store"], [put("s", "not a store\n")], pack("s"))
    case("not_a_store_as_the_crate_writes_a_path", "A store given as `./nowhere/`, which is not there: the refusal names it as "
         "the crate writes a path, `nowhere`.", ["not_a_store"], [], gather("./nowhere/"))
    case("not_a_store_as_the_crate_writes_a_path_for_pack", "The same for `pack`.", ["not_a_store"], [], pack("./nowhere/"))
    case("the_second_store_is_not_there", "Two stores, and the second is not there: refused, and nothing of the first is written.",
         ["not_a_store", "steps"], [holds_one.to("k"), one.to()], gather("s", "k", "nowhere", sources=()), ["copied"], git=False)
    case("unreadable_files", "`files.jsonl` with a line that is no value.", ["unreadable"], [one.to(), put("s/files.jsonl", "{\n")], gather("s"))
    case("unreadable_files_for_pack", "The same for `pack`.", ["unreadable"], [packed.to(), put("s/files.jsonl", "{\n")], pack("s"))
    case("unreadable_files_no_digest", "`files.jsonl` with a line that has no `digest`.", ["unreadable"],
         [one.to(), put("s/files.jsonl", "{\"path\": \"evidence/one.txt\"}\n")], gather("s"))
    case("unreadable_files_path_no_text", "`files.jsonl` with a `path` that is no text.", ["unreadable"],
         [one.to(), put("s/files.jsonl", jl({"digest": D(ONE), "path": 7}))], pack("s"))
    case("unreadable_record", "A record file that is no JSON: `gather` reads the records, and refuses.", ["unreadable"],
         [one.to(), put("s/records/w.one.json", "{")], gather("s"))
    case("pack_takes_a_record_it_cannot_read", "The same store for `pack`, which reads names and bytes only: the file is taken.",
         ["pack", "pack.lines"], [one.to(), put("s/records/w.one.json", "{")], pack("s"), ["unreadable"])
    case("does_not_fit", "A record that does not fit the schema: `gather` refuses.", ["does_not_fit"],
         [one.to(), put("s/records/w.one.json", "{\"spec\": \"ciris/study/0\", \"type\": \"statement\", \"id\": \"w.one\"}\n")], gather("s"))
    case("pack_takes_a_record_that_does_not_fit", "The same store for `pack`: the file is taken.", ["pack"],
         [one.to(), put("s/records/w.one.json", "{\"spec\": \"ciris/study/0\", \"type\": \"statement\", \"id\": \"w.one\"}\n")], pack("s"),
         ["does_not_fit"])
    case("not_a_record_file", "A file in `records` that is named for no id.", ["not_a_record_file"],
         [one.to(), put("s/records/notes.txt", "notes\n")], gather("s"))
    case("not_a_record_file_for_pack", "The same for `pack`.", ["not_a_record_file"], [one.to(), put("s/records/notes.txt", "notes\n")],
         pack("s"))
    case("a_record_under_another_name", "A record file whose `id` is not its name's: `gather` refuses.", ["not_a_record_file"],
         [one.to(), put("s/records/w.other.json", rec_one.decode())], gather("s"))
    case("pack_takes_a_record_under_another_name", "The same store for `pack`: both files are taken, and they are one digest.",
         ["pack", "pack.lines"], [one.to(), put("s/records/w.other.json", rec_one.decode())], pack("s"), ["not_a_record_file"])
    case("a_name_that_is_not_utf8", "A file in `records` whose name is no UTF-8.", ["name_not_utf8"],
         [one.to(), {"put_named": b"s/records/caf\xe9.json".hex(), "hex": rec_one.hex()}], gather("s"))
    case("cannot_read_files", "`files.jsonl` is a folder.", ["cannot_read"], [{"mkdir": "s/files.jsonl"}], gather("s"))
    case("cannot_read_files_for_pack", "The same for `pack`.", ["cannot_read"], [{"mkdir": "s/files.jsonl"}], pack("s"))
    case("the_blob_folder_is_a_link_to_nothing", "A link that points at nothing is where the blob folder is to be: nothing is "
         "there, so no `not_a_folder`. The folder cannot be made, at step 6.", ["cannot_read", "steps"],
         [kept.to(), {"link": "blobs", "to": "nowhere/else"}], gather("s"), ["not_a_folder"], git=False)
    case("the_blob_folder_under_a_file", "The blob folder is to be under a file: the system will not say what is there, so no "
         "`not_a_folder`. The folder cannot be made, at step 6.", ["cannot_read", "steps"],
         [kept.to(), put("afile", "a file\n")], ["gather", "--to", "{here}/afile/blobs", "s"], ["not_a_folder"], git=False)
    case("the_blob_folder_under_a_file_and_a_store_not_there", "The same with a store that is not there: the stores are read "
         "before the folder is made, so `not_a_store`.", ["not_a_store", "steps"], [put("afile", "a file\n")],
         ["gather", "--to", "{here}/afile/blobs", "nowhere"], ["cannot_read", "not_a_folder"], git=False)
    case("a_folder_under_a_digests_name", "The blob folder has a folder under the name of the second file wanted. The first is "
         "written, the second cannot be, and the command is refused.", ["cannot_read", "blobs", "steps"],
         [two.to(), {"mkdir": "blobs/" + sha(ONE)}], gather("s"), ["already", "fetched"])
    case("a_folder_under_the_first_digests_name", "The same with the folder under the name of the first file wanted: the second "
         "is not written.", ["cannot_read", "blobs", "steps"], [rev.to(), {"mkdir": "blobs/" + sha(ONE)}], gather("s"), ["fetched"])
    case("a_folder_under_a_records_name", "For `pack`: a folder under the name of the record's digest.", ["cannot_read", "blobs"],
         [packed.to(), {"mkdir": "blobs/" + sha(rec_packed)}], pack("s"))
    case("pack_the_records_by_their_names", "For `pack`: three records, and a folder under the name of the digest of `w.c.json`. "
         "The record files are taken in the order of their names: `w.b.json` is written, `w.c.json` cannot be, and `w.json`, "
         "the first by its id, is not reached.", ["pack", "order", "cannot_read", "blobs"],
         [order1.to(), {"mkdir": "blobs/" + sha(order1.records["w.c"])}], pack("s"))
    case("no_git", "A file to fetch, and no git.", ["no_git", "steps"], [one.to()], gather("s"), ["fetched", "not_found"], git=False)
    case("no_git_and_a_place_of_another_form", "No git, and the one place has a commit git would not be asked about: a place asked "
         "of a source all the same, so `no_git`.", ["no_git", "steps"], [one.to(), lines(alpha.at(ONE, 0, "docs/one.txt", commit=a0.upper()))],
         gather("s"), ["commit", "not_found"], git=False)
    case("no_git_and_a_place_git_is_asked_nothing_about", "No git, and the one place has a commit of 39 digits and a path from "
         "`/`: neither is of a form git is asked about, and it is `no_git` all the same.", ["no_git", "steps"],
         [one.to(), lines(alpha.at(ONE, 0, "/docs/one.txt", commit=a0[:39]))], gather("s"), ["commit", "path", "not_found"], git=False)
    case("no_git_after_a_good_store", "No git, with a second store that has a file to copy: refused, and nothing is copied.",
         ["no_git", "steps"], [holds_four.to("k"), Tree(out, "wants_four_and_one", [cites("w.a", [FOUR]), cites("w.b", [ONE])],
                                                         [alpha.at(ONE, 0, "docs/one.txt")]).to()],
         gather("s", "k"), ["copied"], git=False)

    # ---------------------------------------------------------------- 4.2, 4.3: what is wanted, and the six words
    case("fetched", "One file, named at a commit of a source.", ["fetched", "gather.lines"], [one.to()], gather("s"), ["not_found"])
    case("nothing_wanted", "The store holds the one file its record references: nothing is wanted, and the folder is made.",
         ["holds", "gather.lines", "steps"], [kept.to()], gather("s"), ["already", "copied", "fetched"], git=False)
    case("already", "The blob folder has the file: git is not looked for.", ["already", "blobs"], [one.to(), blob(ONE)], gather("s"),
         ["fetched", "no_git"], git=False)
    case("other_bytes_then_fetched", "The blob folder has a file under the right name with other bytes: it has not the digest, "
         "the file is fetched and written over it.", ["blobs", "fetched"], [one.to(), blob(ONE, b"other bytes\n")], gather("s"), ["already"])
    case("other_bytes_and_not_fetched", "The same with no source: the file stays as it was.", ["blobs", "no_source"],
         [one.to(), blob(ONE, b"other bytes\n")], gather("s", sources=()), ["already", "fetched"], git=False)
    case("copied", "A second store holds the file: it is copied, and git is not looked for.", ["copied", "holds"],
         [one.to(), holds_one.to("k")], gather("s", "k", sources=()), ["no_source", "fetched"], git=False)
    case("copied_and_not_fetched", "The same with a source for the place: copied comes first.", ["copied"], [one.to(), holds_one.to("k")],
         gather("s", "k"), ["fetched"])
    case("held_by_the_first_store_alone", "The store that holds the file is given first: its own record wants nothing, the second "
         "store's record wants the file, and it is copied.", ["copied", "holds", "order"], [holds_one.to("k"), one.to()],
         gather("k", "s", sources=()), ["unnamed"], git=False)
    case("already_before_copied", "The blob folder has the file and a second store holds it: already there.", ["already"],
         [one.to(), holds_one.to("k"), blob(ONE)], gather("s", "k", sources=()), ["copied"], git=False)
    case("the_listed_file_is_gone", "The store lists the file with a path and the file is not there: it does not hold it, and "
         "an entry with a path gives no place.", ["holds", "unnamed"], [holds_one.to(), {"remove": "s/evidence/one.txt"}],
         gather("s"), ["no_source", "fetched"], git=False)
    case("the_listed_file_is_gone_and_its_line_names_a_place", "The same where the line with the path has the three texts of a "
         "place too, one that would give the file, and its repository has a source: an entry with a path gives no place.",
         ["holds", "unnamed", "places"],
         [holds_one.to(), {"remove": "s/evidence/one.txt"}, lines(dict(alpha.at(ONE, 0, "docs/one.txt"), path="evidence/one.txt"))],
         gather("s"), ["fetched", "no_source"])
    case("the_listed_file_has_other_bytes", "The file at the listed path has other bytes: not held.", ["holds", "unnamed"],
         [holds_one.to(), put("s/evidence/one.txt", "other bytes\n")], gather("s"), ["fetched"], git=False)
    case("the_listed_path_is_a_folder", "A folder is at the listed path: it cannot be read as a file, so the store does not hold "
         "the digest, and the command is not refused.", ["holds", "unnamed"],
         [holds_one.to(), {"remove": "s/evidence/one.txt"}, {"mkdir": "s/evidence/one.txt"}], gather("s"), ["cannot_read"], git=False)
    case("a_path_from_the_root", "A `path` that starts with `/` is taken as it is.", ["holds"],
         [holds_one.to(), {"remove": "s/evidence/one.txt"}, put("outside/one.txt", "one\n"),
          put("s/files.jsonl", jl(held(ONE, "{here}/outside/one.txt")), here=True)], gather("s"), ["unnamed"], git=False)
    case("unnamed", "A file the store lists nowhere.", ["unnamed", "gather.lines"], [unlisted.to()], gather("s"), ["no_source"], git=False)
    case("unnamed_where_a_text_is_missing", "Three entries with no path, each lacking one of the three texts of a place, or "
         "having it in another kind.", ["unnamed", "places"],
         [Tree(out, "placeless", [cites("w.a", [ONE]), cites("w.b", [TWO]), cites("w.c", [THREE])],
               [{"commit": a0, "at": "docs/one.txt", "digest": D(ONE), "repo": 7},
                {"commit": None, "at": "docs/two.txt", "digest": D(TWO), "repo": "pins/alpha"},
                {"commit": a0, "digest": D(THREE), "repo": "pins/alpha"}]).to()], gather("s"), ["no_source", "not_found"], git=False)
    case("no_source", "A place, and no `--source` at all.", ["no_source", "gather.lines"], [one.to()], gather("s", sources=()),
         ["unnamed", "no_git"], git=False)
    case("no_source_for_this_repository", "A `--source` for another repository text.", ["no_source"], [one.to()],
         gather("s", sources=(SB,)), ["fetched"], git=False)
    case("a_source_nobody_names", "A `--source` no store names, beside the one that is named.", ["fetched"], [one.to()],
         gather("s", sources=(SB, SA)))
    case("not_found", "The one place has nothing at its path.", ["not_found", "path", "gather.lines"],
         [one.to(), lines(alpha.at(ONE, 0, "docs/nope.txt"))], gather("s"), ["fetched"])
    case("not_found_at_two_places", "Two places, each with its own word: nothing at the first path, and other bytes at the second.",
         ["not_found", "places", "path", "other", "gather.lines"],
         [Tree(out, "wants_two", [cites("w.two", [TWO])], [alpha.at(TWO, 1, "docs/two.txt", also=[alpha.item(0, "docs/one.txt")])]).to()],
         gather("s"), ["fetched"])
    case("the_second_place_gives", "The first place has nothing at its path, and the second, an item of `also`, gives the file.",
         ["fetched", "places"], [one.to(), lines(alpha.at(TWO, 1, "docs/two.txt", also=[alpha.item(0, "docs/two.txt")])),
                                 put("s/records/w.one.json", dump(cites("w.one", [TWO])).decode())], gather("s"), ["not_found", "path"])
    case("items_of_also_that_give_no_place", "`also` with a number, an item with no `at`, an item whose `at` is a number, and "
         "then one that gives the file.", ["places", "fetched"],
         [one.to(), lines(alpha.at(ONE, 0, "docs/nope.txt", also=[7, {"commit": a0}, {"commit": a0, "at": 5}, alpha.item(0, "docs/one.txt")]))],
         gather("s"), ["not_found"])
    case("also_that_is_no_list", "`also` is an object: it gives no place.", ["places", "not_found"],
         [one.to(), lines(alpha.at(ONE, 0, "docs/nope.txt", also=alpha.item(0, "docs/one.txt")))], gather("s"), ["fetched"])
    case("also_without_the_entrys_own_place", "The entry has a `repo` and no `commit` or `at` of its own: its `also` gives the place.",
         ["places", "fetched"], [one.to(), lines({"digest": D(ONE), "repo": "pins/alpha", "also": [alpha.item(0, "docs/one.txt")]})],
         gather("s"), ["unnamed"])
    case("an_item_of_also_with_a_repo_of_its_own", "An item of `also` has a `repo` of its own, the second repository's, and both "
         "repositories have a source: the item's place is at the entry's repository all the same. The entry's own place has "
         "nothing at its path, and the item's gives the file.", ["places", "fetched"],
         [one.to(), lines(alpha.at(ONE, 0, "docs/nope.txt", also=[dict(alpha.item(0, "docs/one.txt"), repo="pins/beta")]))],
         gather("s", sources=(SA, SB)), ["not_found", "commit"])
    case("a_place_listed_once", "The entry's own place comes again in `also`, with a third: two places are asked.",
         ["places", "not_found"], [one.to(), lines(alpha.at(ONE, 0, "docs/nope.txt", also=[alpha.item(0, "docs/nope.txt"), alpha.item(1, "docs/nope.txt")]))],
         gather("s"), ["fetched"])
    case("places_of_every_store", "Two stores list the file, the second with a place the first has too and one more: the first "
         "store's places, then the second's new one.", ["places", "not_found", "order"],
         [one.to(), lines(alpha.at(ONE, 0, "docs/nope.txt")), one.to("t"),
          put("t/files.jsonl", jl(alpha.at(ONE, 0, "docs/nope.txt", also=[alpha.item(0, "docs/two.txt")])))], gather("s", "t"), ["fetched"])
    case("a_place_of_a_store_that_references_nothing", "The second store lists the file at a place that gives it, and no record "
         "of that store references it.", ["places", "fetched"],
         [one.to(), lines(alpha.at(ONE, 0, "docs/nope.txt")), kept.to("t"),
          put("t/files.jsonl", jl(held(KEPT, "evidence/kept.txt"), alpha.at(ONE, 0, "docs/one.txt")))], gather("s", "t"), ["not_found"])
    case("a_store_that_lists_it_with_a_path_gives_no_place", "The second store lists the file with a path, and has no file there: "
         "it neither holds it nor gives a place.", ["places", "holds", "not_found"],
         [one.to(), lines(alpha.at(ONE, 0, "docs/nope.txt")), holds_one.to("k"), {"remove": "k/evidence/one.txt"}], gather("s", "k"),
         ["copied", "unnamed"])
    case("a_place_with_no_source_is_not_asked", "Two places, the first at a repository with no source: only the second is asked "
         "and named.", ["places", "not_found", "gather.lines"],
         [one.to(), lines({"digest": D(ONE), "repo": "pins/gamma", "commit": a0, "at": "docs/one.txt"}), one.to("t"),
          put("t/files.jsonl", jl(alpha.at(ONE, 0, "docs/nope.txt")))], gather("s", "t"), ["no_source"])
    case("a_later_line_gives_the_place", "Two lines with one digest: the later one's value is the entry's. The first names a path "
         "with nothing there, the second the file.", ["places", "fetched"],
         [one.to(), lines(alpha.at(ONE, 0, "docs/nope.txt"), alpha.at(ONE, 0, "docs/one.txt"))], gather("s"), ["not_found"])
    case("a_later_line_takes_the_path_away", "Two lines with one digest: the first has a path, and the file is there. The later "
         "has none, so the store does not hold the file, and its place is asked.", ["holds", "places", "fetched"],
         [holds_one.to(), lines(held(ONE, "evidence/one.txt"), alpha.at(ONE, 0, "docs/one.txt"))], gather("s"), ["unnamed"])
    case("wanted_by_two_stores", "Two stores want one file: wanted once.", ["order", "fetched", "gather.lines"], [one.to(), one.to("t")],
         gather("s", "t"))
    case("wanted_where_it_is_first_wanted", "The first store holds a file its own record references, so that record does not "
         "want it. The second store's first record wants another file and its second wants that one: the order is the second "
         "store's, and not that of the first reference of all. A folder is under the name of the first wanted, so nothing is "
         "written, though the other could be copied.", ["order", "cannot_read", "blobs"],
         [holds_one.to("k"), two.to(), {"mkdir": "blobs/" + sha(TWO)}], gather("k", "s"), ["copied", "fetched"])
    case("a_store_given_twice", "One store, given twice.", ["order", "fetched"], [one.to()], gather("s", "s"))
    case("the_order_of_what_is_wanted", "Two stores, and five files that are named nowhere: the stores as given, a store's "
         "records by their ids, a record's references as written, and each file once. `w` is before `w.b`, though `w.b.json` is "
         "before `w.json`.", ["order", "unnamed", "gather.lines"], [order1.to(), order2.to("t")], gather("t", "s"), [], git=False)
    case("a_records_references_as_written", "One record, and three files that are named nowhere: its references in the order "
         "they are written, which is neither the order of their digests nor that order turned round.",
         ["order", "unnamed", "gather.lines"], [order3.to()], gather("s"), [], git=False)
    case("every_word_at_once", "Seven files: one fetched and one more, one named nowhere, one with no source, one already there, "
         "one copied from the second store, one not found. And one the store holds, which is not wanted.",
         ["gather.lines", "already", "copied", "unnamed", "no_source", "fetched", "not_found", "order"],
         [mixed.to(), holds_four.to("k"), blob(THREE)], gather("s", "k"))
    case("two_repositories", "One record references a file at each of two repositories.", ["fetched", "places"], [both.to()],
         gather("s", sources=(SA, SB)))
    case("two_repositories_and_one_source", "The same with a source for one: the other file has no source.", ["fetched", "no_source"],
         [both.to()], gather("s", sources=(SB,)))
    case("a_repository_named_as_another", "The caller says the first repository is where the second is: the second has the same "
         "file at the same path and not the commit.", ["commit", "not_found"], [one.to()],
         ["gather", *TO, "--source", "pins/alpha={source:beta}", "s"], ["fetched"])

    # ---------------------------------------------------------------- 4.4: the three words
    forms = Tree(out, "commit_forms", [cites("w.a", [ONE]), cites("w.b", [TWO]), cites("w.c", [THREE]), cites("w.d", [STAR]),
                                       cites("w.e", [SPACE]), cites("w.f", [UNI])],
                 [alpha.at(ONE, 0, "docs/one.txt", commit=a0.upper()), alpha.at(TWO, 0, "docs/two.txt", commit=a0[:39]),
                  alpha.at(THREE, 0, "docs/deep/three.txt", commit=a0 + "0"), alpha.at(STAR, 0, "docs/[a]*.txt", commit="main"),
                  alpha.at(SPACE, 0, "docs/a b.txt", commit=a0 + a0[:24]), alpha.at(UNI, 0, "docs/\u00fcn\u00ef.txt", commit="")])
    case("commit_texts_of_another_form", "Six places whose commit is not 40 hex digits in lower case: the commit in capitals, 39 "
         "digits, 41, a name, 64 digits, and the empty text. Git would take the first.", ["commit", "not_found"], [forms.to()], gather("s"),
         ["fetched"])
    no_commit = Tree(out, "no_commit", [cites("w.a", [ONE]), cites("w.b", [TWO]), cites("w.c", [THREE]), cites("w.d", [STAR])],
                     [alpha.at(ONE, 0, "docs/one.txt", commit=LACKS), alpha.at(TWO, 0, "docs/two.txt", commit=alpha.trees[0]),
                      alpha.at(THREE, 0, "docs/deep/three.txt", commit=blob_id(THREE)), alpha.at(STAR, 0, "docs/[a]*.txt")])
    case("ids_that_are_no_commit_of_the_source", "Three places whose commit is an id the source lacks, the id of a tree and the "
         "id of a file, in one call with a fourth that is a commit: that one is fetched.", ["commit", "not_found", "fetched"],
         [no_commit.to()], gather("s"))
    case("a_source_that_is_no_repository", "The source is a folder that is not there.", ["commit", "not_found"], [one.to()],
         ["gather", *TO, "--source", "pins/alpha={here}/nothing", "s"], ["fetched", "no_git"])
    case("a_source_that_is_a_file", "The source is a file.", ["commit", "not_found"], [one.to(), put("afile", "not a repository\n")],
         ["gather", *TO, "--source", "pins/alpha={here}/afile", "s"], ["fetched"])
    not_asked = Tree(out, "paths_not_asked",
                     [cites("w.%s" % x, [d]) for x, d in zip("abcdefghij", [EMPTY, ONE, TWO, THREE, RUN, SPACE, CRLF, UNI, STAR, RAW])],
                     [alpha.at(EMPTY, 0, ""), alpha.at(ONE, 0, "/docs/one.txt"), alpha.at(TWO, 0, "docs/two.txt/"),
                      alpha.at(THREE, 0, "docs//deep/three.txt"), alpha.at(RUN, 0, "./bin/run.sh"), alpha.at(SPACE, 0, "docs/../docs/a b.txt"),
                      alpha.at(CRLF, 0, "docs/./crlf.txt"), alpha.at(UNI, 0, "docs/\u00fcn\u00ef.txt\u0000"), alpha.at(STAR, 0, "docs/"),
                      alpha.at(RAW, 0, "..")])
    case("paths_git_is_not_asked_about", "Ten places whose path is empty, begins or ends with `/`, has a part that is empty, `.` "
         "or `..`, or holds a byte 0. Git would find a file at four of them.", ["path", "not_found"], [not_asked.to()], gather("s"),
         ["fetched", "commit"])
    nothing_there = Tree(out, "nothing_there",
                         [cites("w.%s" % x, [d]) for x, d in zip("abcdef", [ONE, TWO, THREE, STAR, SPACE, RUN])],
                         [alpha.at(ONE, 0, ":/docs/one.txt"), alpha.at(TWO, 0, "docs/two.txt/more"), alpha.at(THREE, 0, "nope/three.txt"),
                          alpha.at(STAR, 0, "docs/*.txt"), alpha.at(SPACE, 0, "DOCS/a b.txt"), alpha.at(RUN, 0, "bin/run")])
    case("paths_with_nothing_there", "Six places with nothing at the path: one that git reads as another path unless it is told to "
         "take paths as written, one through a file, one in a folder that is not there, one with `*`, one in other letters, one "
         "that is the beginning of a name.", ["path", "not_found"], [nothing_there.to()], gather("s"), ["fetched", "other"])
    no_file = Tree(out, "no_plain_file", [cites("w.a", [LINK_TEXT]), cites("w.b", [THREE]), cites("w.c", [ONE]), cites("w.d", [TWO])],
                   [alpha.at(LINK_TEXT, 0, "link.txt"), alpha.at(THREE, 0, "docs/deep"), alpha.at(ONE, 0, "docs"), alpha.at(TWO, 0, "vendored")])
    case("a_folder_a_link_and_a_commit", "Four places where the tree has no plain file: a link, whose own bytes are the digest's, "
         "two folders, and a commit of another repository.", ["path", "not_found"], [no_file.to()], gather("s"), ["fetched", "other"])
    case("other_bytes_at_the_place", "The place has a plain file with other bytes.", ["other", "not_found"],
         [one.to(), lines(alpha.at(ONE, 0, "docs/two.txt"))], gather("s"), ["fetched", "path"])
    case("the_file_changed_in_a_later_commit", "The file is named at the commit after the one that has it.", ["other", "not_found"],
         [one.to(), lines(alpha.at(ONE, 1, "docs/one.txt"))], gather("s"), ["fetched"])
    case("commit_before_path", "A commit in capitals and a path from `/`: the first word that holds is `commit`.", ["commit", "not_found"],
         [one.to(), lines(alpha.at(ONE, 0, "/docs/one.txt", commit=a0.upper()))], gather("s"), ["path"])
    case("a_commit_the_source_lacks_before_path", "An id the source lacks and a path from `/`: the source is asked for the "
         "commit all the same, and the first word that holds is `commit`.", ["commit", "not_found"],
         [one.to(), lines(alpha.at(ONE, 0, "/docs/one.txt", commit=LACKS))], gather("s"), ["path"])
    as_written = Tree(out, "as_written", [cites("w.a", [RUN]), cites("w.b", [SPACE]), cites("w.c", [UNI]), cites("w.d", [STAR])],
                      [alpha.at(RUN, 0, "bin/run.sh"), alpha.at(SPACE, 0, "docs/a b.txt"), alpha.at(UNI, 0, "docs/\u00fcn\u00ef.txt"),
                       alpha.at(STAR, 0, "docs/[a]*.txt")])
    case("names_as_they_are_written", "A file that may be run, and names with a space, with letters outside ASCII and with `[`, "
         "`]` and `*`.", ["fetched"], [as_written.to()], gather("s"), ["not_found", "path"])
    unchanged = Tree(out, "bytes_unchanged", [cites("w.a", [RAW, CRLF, EMPTY])],
                     [alpha.at(RAW, 0, "data/raw.bin"), alpha.at(CRLF, 0, "docs/crlf.txt"), alpha.at(EMPTY, 0, "data/empty")])
    case("bytes_as_git_gives_them", "A file with a byte 0 and carriage returns, a text with carriage returns under an attribute "
         "that would turn its line endings, and an empty file.", ["bytes", "fetched"], [unchanged.to()], gather("s"), ["other"])
    case("a_root_of_its_own", "A commit with no parent, and a message of two paragraphs.", ["fetched"],
         [one.to(), lines(alpha.at(FIVE, 2, "other/five.txt")), put("s/records/w.one.json", dump(cites("w.one", [FIVE])).decode())], gather("s"))
    case("sixty_commits", "Sixty files, each at a commit of its own: more than one call for the commits.", ["fetched"],
         [sixty.to()], gather("s", sources=(SM,)), ["commit"])
    case("sixty_commits_and_one_the_source_lacks", "The same with the eleventh place at an id the source lacks: the call it is in "
         "fails, and each commit of that call is asked alone.", ["commit", "not_found", "fetched"],
         [sixty.to(), put("s/files.jsonl", jl(*[many.at(b"file %02d of sixty\n" % n, n, "n/%02d.txt" % n, **({"commit": LACKS} if n == 10 else {}))
                                               for n in range(60)]))], gather("s", sources=(SM,)))
    case("two_hundred_and_ten_files", "210 files at one commit: more than one call for the files.", ["fetched", "bytes"], [wide.to()],
         gather("s", sources=(SM,)))

    # ---------------------------------------------------------------- 4.4: the caller's environment
    callers = [put("callers.git/HEAD", "ref: refs/heads/main\n"),
               put("callers.git/config", "[core]\n\trepositoryformatversion = 0\n\tbare = true\n"),
               {"mkdir": "callers.git/objects"}, {"mkdir": "callers.git/refs"}]
    case("the_callers_repository", "The caller's environment names a repository of its own, which is in the case's folder: "
         "`GIT_DIR` and `GIT_WORK_TREE`. It is not touched.", ["environment", "fetched"], [one.to(), *callers, {"mkdir": "work"}],
         gather("s"), env={"GIT_DIR": "{here}/callers.git", "GIT_WORK_TREE": "{here}/work"})
    case("the_callers_objects", "The caller's environment says where objects are kept, `GIT_OBJECT_DIRECTORY`, and which index "
         "is used: nothing is written there.", ["environment", "fetched"], [one.to(), *callers], gather("s"),
         env={"GIT_OBJECT_DIRECTORY": "{here}/callers.git/objects", "GIT_INDEX_FILE": "{here}/callers.git/index",
              "GIT_COMMON_DIR": "{here}/callers.git"})
    case("the_callers_other_objects", "The caller's environment names the objects of the first source as a second place to look, "
         "`GIT_ALTERNATE_OBJECT_DIRECTORIES`, and the source given lacks the commit: the place gives `commit`, though the "
         "caller's own objects have it.",
         ["environment", "commit", "not_found"], [one.to()], ["gather", *TO, "--source", "pins/alpha={source:beta}", "s"], ["fetched"],
         env={"GIT_ALTERNATE_OBJECT_DIRECTORIES": "{source:alpha}/objects"})
    case("the_callers_hash", "The caller's environment asks for SHA-256 repositories: the program's own is SHA-1 all the same.",
         ["environment", "fetched"], [one.to()], gather("s"), env={"GIT_DEFAULT_HASH": "sha256"})
    case("the_callers_way_with_paths", "The caller's environment turns off paths as written: the program turns it on again, and a "
         "path that begins with `:/` has nothing there.", ["environment", "path", "not_found"],
         [one.to(), lines(alpha.at(ONE, 0, ":/docs/one.txt"))], gather("s"), ["fetched"], env={"GIT_LITERAL_PATHSPECS": "0"})
    case("the_callers_patterns", "The caller's environment asks git to read every path as a pattern, `GIT_GLOB_PATHSPECS`: "
         "a path is taken as it is written all the same, one with `[`, `]` and `*` among them.", ["environment", "fetched"],
         [as_written.to()], gather("s"), ["not_found", "path"], env={"GIT_GLOB_PATHSPECS": "1"})
    cased = Tree(out, "cased", [cites("w.a", [ONE]), cites("w.b", [SPACE])],
                 [alpha.at(ONE, 0, "docs/one.txt"), alpha.at(SPACE, 0, "DOCS/a b.txt")])
    case("the_callers_letters", "The caller's environment asks git to match a path whatever the case of its letters, "
         "`GIT_ICASE_PATHSPECS`: a path as written is found, and one in other letters has nothing there.",
         ["environment", "fetched", "path", "not_found"], [cased.to()], gather("s"), env={"GIT_ICASE_PATHSPECS": "1"})
    case("no_folder_to_fetch_into", "The caller's environment names a temporary folder that is not there, `TMPDIR`, and a place "
         "is to be asked: refused before the blob folder is made.", ["cannot_read", "steps", "environment"], [one.to()], gather("s"),
         ["fetched"], env={"TMPDIR": "{here}/nowhere"})
    case("no_folder_to_fetch_into_and_nothing_to_ask", "The same where no place is to be asked: no such folder is made, and "
         "the command is not refused.", ["environment", "steps", "unnamed"], [unlisted.to()], gather("s"), ["cannot_read"],
         env={"TMPDIR": "{here}/nowhere"})
    case("no_folder_to_fetch_into_and_a_place_of_another_form", "The same where the one place has a commit in capitals, which "
         "git is not asked about: git was started, so the folder is made all the same, and it cannot be.",
         ["cannot_read", "steps", "environment"], [one.to(), lines(alpha.at(ONE, 0, "docs/one.txt", commit=a0.upper()))],
         gather("s"), ["commit", "not_found"], env={"TMPDIR": "{here}/nowhere"})
    case("a_source_only_a_setting_resolves", "The source is a name that only a setting in the caller's environment resolves: "
         "`GIT_CONFIG_COUNT` and the two it counts.", ["environment", "fetched"], [one.to()],
         ["gather", *TO, "--source", "pins/alpha=nick://alpha", "s"], ["commit"],
         env={"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "url.{source:alpha}.insteadOf", "GIT_CONFIG_VALUE_0": "nick://alpha"})
    case("a_source_only_git_config_parameters_resolves", "The same with the setting in `GIT_CONFIG_PARAMETERS`.",
         ["environment", "fetched"], [one.to()], ["gather", *TO, "--source", "pins/alpha=nick://alpha", "s"], ["commit"],
         env={"GIT_CONFIG_PARAMETERS": "'url.{source:alpha}.insteadOf'='nick://alpha'"})
    case("a_name_no_setting_resolves", "The same name with no setting: no repository is there.", ["commit", "not_found", "environment"],
         [one.to()], ["gather", *TO, "--source", "pins/alpha=nick://alpha", "s"], ["fetched"])
    case("a_source_that_is_the_name_of_a_remote", "The source is the name of a remote that a setting in the caller's environment "
         "defines, `remote.nick.url`: the text of a `--source` is an address or a path and never a remote's name, so no "
         "repository is there.", ["environment", "commit", "not_found"], [one.to()],
         ["gather", *TO, "--source", "pins/alpha=nick", "s"], ["fetched"],
         env={"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "remote.nick.url", "GIT_CONFIG_VALUE_0": "{source:alpha}"})
    case("a_setting_git_cannot_read", "The caller's environment gives a count of settings that is no number, `GIT_CONFIG_COUNT`: "
         "git starts, and then makes no repository to fetch into. The place is `commit`, and the command is not refused.",
         ["environment", "commit", "not_found"], [one.to()], gather("s"), ["fetched", "no_git"], env={"GIT_CONFIG_COUNT": "x"})
    case("a_source_cut_at_its_first_equals", "The text of a `--source` is cut at its first `=`: what is after it has one more, "
         "and a setting resolves it.", ["usage", "environment", "fetched"], [one.to()],
         ["gather", *TO, "--source", "pins/alpha=nick://a=b", "s"], ["bad_source", "no_source"],
         env={"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "url.{source:alpha}.insteadOf", "GIT_CONFIG_VALUE_0": "nick://a=b"})

    # ---------------------------------------------------------------- 4.2, 4.5: pack
    case("pack", "One record, one file the store holds and one it only names: the record and the held file are taken.",
         ["pack", "pack.lines"], [packed.to()], pack("s"))
    case("pack_again", "The blob folder has both already.", ["pack", "pack.lines", "blobs"], [packed.to(), blob(rec_packed), blob(KEPT)], pack("s"))
    case("pack_writes_over", "The blob folder has the record's name with other bytes: written over, and counted as written.",
         ["pack", "blobs", "pack.lines"], [packed.to(), blob(rec_packed, b"other bytes\n"), blob(KEPT)], pack("s"))
    case("pack_an_entry_whose_file_is_gone", "The file at a listed path is not there: a line for it, the record is written all "
         "the same, and it ends with 1.", ["pack", "pack.lines"], [packed.to(), {"remove": "s/evidence/kept.txt"}], pack("s"))
    case("pack_an_entry_whose_path_is_a_folder", "A folder is at a listed path: a line for it, as for a file that is not there.",
         ["pack", "pack.lines"], [packed.to(), {"remove": "s/evidence/kept.txt"}, {"mkdir": "s/evidence/kept.txt"}], pack("s"))
    case("pack_a_store_given_twice", "One store, given twice: its record and its file are each written once and are then already "
         "there, and the line counts two stores.", ["pack", "pack.lines"], [packed.to()], pack("s", "s"))
    case("pack_an_entry_with_other_bytes", "The file at a listed path has other bytes.", ["pack", "pack.lines"],
         [packed.to(), put("s/evidence/kept.txt", "other bytes\n")], pack("s"))
    case("pack_a_digest_two_lines_give", "Two lines with one digest, the later with a path that has nothing there: the entry is "
         "the later one's.", ["pack", "pack.lines"],
         [packed.to(), lines(held(KEPT, "evidence/kept.txt"), held(KEPT, "evidence/gone.txt"))], pack("s"))
    case("pack_a_digest_two_lines_give_the_other_way", "The same two lines the other way round: the entry is taken.", ["pack"],
         [packed.to(), lines(held(KEPT, "evidence/gone.txt"), held(KEPT, "evidence/kept.txt"))], pack("s"))
    case("pack_two_stores_with_one_record", "Two stores with the same record and the same held file: each is counted once for "
         "every store, and written once.", ["pack", "pack.lines"], [packed.to(), packed.to("t")], pack("s", "t"))
    case("pack_wrong_entries_in_order", "Two stores, each with entries whose files are not there: the stores' order, then the "
         "entries' order.", ["pack", "pack.lines"],
         [packed.to(), lines(held(TWO, "evidence/b.txt"), held(KEPT, "evidence/kept.txt"), held(ONE, "evidence/a.txt")), packed.to("t"),
          put("t/files.jsonl", jl(held(THREE, "z.txt"), held(FOUR, "a.txt")))], pack("t", "s"))
    case("pack_a_path_from_the_root", "A listed `path` that starts with `/`.", ["pack", "holds"],
         [packed.to(), put("outside/kept.txt", KEPT.decode()), put("s/files.jsonl", jl(held(KEPT, "{here}/outside/kept.txt")), here=True)],
         pack("s"))
    case("pack_a_record_file_listed_as_a_file", "The store lists its own record file as a file: the record is written, and the "
         "entry is already there.", ["pack", "pack.lines"],
         [one.to(), lines(held(rec_one, "records/w.one.json"), alpha.at(ONE, 0, "docs/one.txt"))], pack("s"))
    case("pack_a_store_with_no_records", "A store that is a folder with a `files.jsonl` and no `records`.", ["pack", "pack.lines"],
         [put("s/files.jsonl", jl(held(KEPT, "kept.txt"))), put("s/kept.txt", KEPT.decode())], pack("s"))
    case("pack_refuses_rows_it_cannot_use", "`rows.jsonl` with a line that has no payload: `pack` reads a store as `check` does, "
         "and refuses.", ["unreadable", "pack"], [packed.to(), put("s/rows.jsonl", "{}\n")], pack("s"))
    case("gather_reads_past_such_rows", "The same store for `gather`, which makes the rows again and does not use the file's.",
         ["fetched"], [packed.to(), put("s/rows.jsonl", "{}\n")], gather("s"), ["unreadable"])
    return one, packed


# ---------------------------------------------------------------------------------------------------- scripts

node, cfg, full, without = P.node, P.cfg, P.full, P.without
st, bad, link, on, rec, text = P.st, P.bad, P.link, P.on, P.rec, P.text


def wager(i):
    """A wager, which holds alone. A measured conclusion that rests on it fails, and read alone it does not."""
    r = copy.deepcopy(P.REC["holon.thirds_are_charge"])
    r["id"] = i
    return r


def blobs(home, folder, *datas, keep=True):
    """Files in a blob folder of a home, each under its digest's name. `keep` is a file that is no blob, so the folder is there."""
    if keep:
        home.file("%s/keep" % folder, b"A blob folder. This file is no blob: its name is no digest.\n")
    for d in datas:
        home.file("%s/%s" % (folder, sha(d)), d)


def scripts(out):
    ends = lambda at, target: {"asserted_at": at, "cohort_scope": "self", "target": target}

    # ---- the four tokens
    tokens = P.Home(out, "tokens")
    tokens.store("s", [st("s.a")])
    tokens.make()
    schema_less = b'{"spec": "ciris/study/0", "type": "statement", "id": "%s"}\n'
    token = {
        "x.cut": b"{",
        "x.bytes": b"\xff\xfe{}",
        "x.list": b'[{"id": "x.list"}]\n',
        "x.null": b"null\n",
        "x.twice": b'{"id": "x.twice", "id": "x.twice"}\n',
        "x.bom": b"\xef\xbb\xbf" + dump(st("x.bom")),
        "x.schema": schema_less % b"x.schema",
        "x.stop": schema_less % b"y.stop",
        "x.fails": dump(bad("x.fails")),
        "x.alias": dump(st("y.other")),
        "x.kind": dump(link("x.kind", "s.a", "s.b")),
        "x.two": dump(bad("y.bad")),
        "x.good": dump(st("x.good")),
    }
    as_link = {"x.aslink": dump(st("x.aslink")), "x.link": dump(link("x.link", "s.a", "s.b"))}
    blobs(tokens, "blobs", *token.values(), *as_link.values())
    s = P.Script("the four tokens", "Rows of a second key whose records are in a blob folder: bytes that are no JSON, in six "
                 "ways; a value that does not fit the schema; a record that fails alone, under a row of -1; one whose id is not the row's; one "
                 "whose type is not the row's, both ways round; one that fails and is not the row's; one that does not fit and "
                 "is not the row's, where nothing more is asked; and two with no finding.", [node("a", A, home="tokens")])
    s.start("a", cfg("s", blobs=["blobs"]))
    s.refresh("a")
    s.round("a", T0)
    for n, (i, data) in enumerate(token.items()):
        s.sign(LOOSE, ["a"], "scores", "study:statement", full(i, [sha(data)], T0 + 10 + n, score=-ONE_M if i == "x.fails" else ONE_M))
    for n, (i, data) in enumerate(as_link.items()):
        s.sign(LOOSE, ["a"], "scores", "study:link", full(i, [sha(data)], T0 + 40 + n, dimension=LINK))
    s.refresh("a")
    s.read("a")
    s.round("a", T0 + 1000)

    # ---- held where
    where = P.Home(out, "where")
    fq, absolute = b"a file the second store keeps\n", b"at a path from the root\n"
    listed_record, second, twice, in_b2, with_abs = (dump(st(i)) for i in ("x.listed", "x.second", "x.twice", "x.b2", "x.abs"))
    where.file("q/evidence/fq.txt", fq)
    where.file("q/kept/x.listed.json", listed_record)
    where.file("outside/abs.txt", absolute)
    where.store("p", [st("p.a")])
    where.store("q", [st("q.a"), P.with_files("q.f", [fq])], listed=[P.held(fq, "evidence/fq.txt"), P.held(listed_record, "kept/x.listed.json")])
    where.make()
    blobs(where, "b1", second, twice, with_abs)
    blobs(where, "b2", in_b2)
    qa, pa = where.record("q", "q.a"), where.record("p", "p.a")
    s = P.Script("held where", "Rows of a second key, each entry held or not by one of the three sources: a record's file in the "
                 "second store; a blob in the second blob folder; a record and a file at paths the second store lists; a second "
                 "entry that is a record's file, which nothing holds; a record's file of another record; nothing; a `record` "
                 "that is no id and, read as a path from a store's `records`, leads to the file its entry names, which is not held by it; one digest twice; a first entry not held; the row's own record "
                 "file as a second entry, after a first that is no record; and a path from the root, listed by an `edit`.", [node("a", A, home="where")])
    s.start("a", cfg("p", "q", blobs=["b1", "b2"]))
    s.round("a", T0)
    for n, (i, digests) in enumerate([
            ("q.a", [qa]),
            ("x.b2", [sha(in_b2)]),
            ("x.listed", [sha(listed_record), sha(fq)]),
            ("x.second", [sha(second), pa]),
            ("p.a", [qa]),
            ("y.nowhere", [sha(b"held nowhere\n")]),
            ("../../q/records/q.a", [qa]),
            ("x.twice", [sha(twice), sha(fq), sha(fq)]),
            ("x.first", [sha(b"held nowhere\n"), sha(fq)]),
            ("q.f", [sha(fq), where.record("q", "q.f")])]):
        s.sign(LOOSE, ["a"], "scores", "study:statement", full(i, digests, T0 + 10 + n))
    s.refresh("a")
    s.read("a")
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.abs", [sha(with_abs), sha(absolute)], T0 + 30))
    s.refresh("a")
    listing = jl(P.held(fq, "evidence/fq.txt"), P.held(listed_record, "kept/x.listed.json"),
                 {"date": "2026-12-23T00:00:00+00:00", "digest": D(absolute), "kind": "data", "path": "{home}/outside/abs.txt"})
    s.edit("a", "q", put=[{"path": "files.jsonl", "text": listing, "home": True}])
    s.refresh("a")
    s.round("a", T0 + 1000)

    # ---- a list that cannot be read
    nolist = P.Home(out, "nolist")
    fr, rx = b"a file the store keeps\n", dump(st("x.f"))
    nolist.file("r/evidence/fr.txt", fr)
    nolist.store("p", [st("p.a")])
    nolist.store("r", [st("r.a"), P.with_files("r.f", [fr])], listed=[P.held(fr, "evidence/fr.txt")])
    nolist.make()
    blobs(nolist, "blobs", rx)
    s = P.Script("a list that cannot be read", "A store's `files.jsonl` is given a second line that is no value, after the "
                 "line that lists its file, then is bytes that are no UTF-8, then is not there, then a folder: it lists nothing, "
                 "the file it listed is no longer held, and the store's record files and the other store are held as before.",
                 [node("a", A, home="nolist")])
    s.start("a", cfg("p", "r", blobs=["blobs"]))
    s.round("a", T0)
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("r.a", [nolist.record("r", "r.a")], T0 + 10))
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.f", [sha(rx), sha(fr)], T0 + 11))
    s.refresh("a")
    s.edit("a", "r", put=[text("files.jsonl", jl(P.held(fr, "evidence/fr.txt")) + "{\n")])
    s.refresh("a")
    s.round("a", T0 + 1000)
    s.edit("a", "r", put=[{"path": "files.jsonl", "hex": "ff"}])
    s.refresh("a")
    s.edit("a", "r", remove=["files.jsonl"])
    s.refresh("a")
    s.edit("a", "r", put=[text("files.jsonl/inside", "")])
    s.refresh("a")
    s.round("a", T0 + 2000)
    s.edit("a", "r", remove=["files.jsonl/inside"])
    s.refresh("a")

    # ---- after the round
    after = P.Home(out, "after")
    after.store("s", [st("s.a")])
    after.make()
    blobs(after, "blobs")
    late, wrong, under = dump(st("x.late")), dump(st("x.wrong")), dump(st("x.folder"))
    s = P.Script("after the round", "No file before the first round. A row that comes after the one round, and a blob folder "
                 "filled after it, each shown by a refresh. A blob under the right name with other bytes, then with its own. A "
                 "blob taken away again. A folder under a digest's name, which is no file.", [node("a", A, home="after")])
    s.start("a", cfg("s", blobs=["blobs"]))
    s.refresh("a")
    s.round("a", T0)
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.late", [sha(late)], T0 + 10))
    s.refresh("a")
    s.edit("a", "blobs", put=[{"path": sha(late), "text": late.decode()}])
    s.refresh("a")
    s.edit("a", "blobs", put=[{"path": sha(wrong), "text": "other bytes\n"}])
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.wrong", [sha(wrong)], T0 + 20))
    s.refresh("a")
    s.edit("a", "blobs", put=[{"path": sha(wrong), "text": wrong.decode()}])
    s.refresh("a")
    s.edit("a", "blobs", remove=[sha(late)])
    s.refresh("a")
    s.refresh("a")
    s.edit("a", "blobs", put=[{"path": sha(under) + "/inside", "text": under.decode()}])
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.folder", [sha(under)], T0 + 30))
    s.refresh("a")

    # ---- heads
    heads = P.Home(out, "heads")
    heads.store("s", [st("s.a"), st("s.b"), st("s.c")])
    heads.make()
    split, over, recanted, ended, above = (dump(st(i)) for i in ("x.split", "x.over", "x.recanted", "x.ends", "x.super"))
    blobs(heads, "blobs", split, over, recanted, ended, above)
    sa, sb = heads.record("s", "s.a"), heads.record("s", "s.b")
    s = P.Script("heads", "Rows of a second key. A head whose `spec` is another text, and one with none: held, and not checked. "
                 "Two plain heads of one record: a line each. A withdraws and a plain row as the two heads: a line for the plain "
                 "row alone. A record ended by a withdraws, and one by a recants: no line. A supersedes at the head: its line.",
                 [node("a", A, home="heads")])
    s.start("a", cfg("s", blobs=["blobs"]))
    s.round("a", T0)
    s.sign(LOOSE, ["a"], "scores", "study:statement", {**full("s.a", [sa], T0 + 10), "spec": "ciris/study/1"})
    s.sign(LOOSE, ["a"], "scores", "study:statement", without(full("s.b", [sb], T0 + 10), "spec"))
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.split", [sha(split)], T0 + 10))
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.split", [sha(split), sha(b"held nowhere\n")], T0 + 20))
    first = s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.ends", [sha(ended)], T0 + 10))
    s.sign(LOOSE, ["a"], "withdraws", "study:statement", ends(T0 + 20, [first, 0]), sub="x.ends")
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.ends", [sha(ended)], T0 + 30))
    first = s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.over", [sha(over)], T0 + 10))
    s.sign(LOOSE, ["a"], "withdraws", "study:statement", ends(T0 + 20, [first, 0]), sub="x.over")
    first = s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.recanted", [sha(recanted)], T0 + 10))
    s.sign(LOOSE, ["a"], "recants", "study:statement", ends(T0 + 20, [first, 0]), sub="x.recanted")
    first = s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.super", [sha(b"held nowhere\n")], T0 + 10))
    s.sign(LOOSE, ["a"], "supersedes", "study:statement", full("x.super", [sha(above)], T0 + 20, target=[first, 0]))
    s.refresh("a")
    s.read("a")
    s.round("a", T0 + 1000)

    # ---- minus one
    minus = P.Home(out, "minus")
    minus.store("s", [bad("s.g"), wager("m.wager"), on("m.top", ["m.wager"])])
    minus.make()
    s = P.Script("minus one", "A record that fails alone: its row is -1, and the names it fails are found. A record that fails "
                 "only beside the record it rests on: its row is -1, and nothing is found. The first is mended.",
                 [node("a", A, home="minus")])
    s.start("a", cfg("s"))
    s.round("a", T0)
    s.read("a")
    s.edit("a", "s", put=[rec(st("s.g"))], rows=True)
    s.round("a", T0 + 1000)

    # ---- refused
    refused = P.Home(out, "refused")
    refused.store("s", [st("s.a"), st("s.b")])
    refused.make()
    kept = dump(st("x.kept"))
    blobs(refused, "blobs", kept)
    s = P.Script("refused", "What a node holds once its configuration is refused: every line has `held` 0. Then with no "
                 "configuration: the file is not written. Then with one again. A round that is stopped writes it too.",
                 [node("a", A, home="refused")])
    s.start("a", cfg("s", blobs=["blobs"]))
    s.round("a", T0)
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.kept", [sha(kept)], T0 + 10))
    s.refresh("a")
    s.start("a", {"spec": "ciris/study-node/9", "stores": [{"path": "s"}], "blobs": ["blobs"]})
    s.round("a", T0 + 1000)
    s.start("a", cfg("s", blobs=["nowhere"]))
    s.round("a", T0 + 2000)
    s.start("a")
    s.round("a", T0 + 3000)
    s.refresh("a")
    s.start("a", cfg("s", blobs=["blobs"]))
    s.refresh("a")
    s.round("a", T0 + 4000, stop_after=0)
    s.start("a", cfg(blobs=["blobs"]))
    s.round("a", T0 + 5000)

    # ---- a refused round
    s = P.Script("a refused round", "A node with no owner: its round is refused, its configuration is not, and the file is "
                 "written with what it holds of a second key's row.", [node("a", A, owner=None, home="refused")])
    s.start("a", cfg("s", blobs=["blobs"]))
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("x.kept", [sha(kept)], T0 + 10))
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("s.a", [refused.record("s", "s.a"), sha(b"held nowhere\n")], T0 + 10))
    s.refresh("a")
    s.round("a", T0)
    s.sign(LOOSE, ["a"], "scores", "study:statement", full("s.b", [refused.record("s", "s.b")], T0 + 20))
    s.refresh("a")

    # ---- three nodes
    three = P.Home(out, "three")
    f1 = b"a file of the first node's store\n"
    three.file("s/evidence/f1.txt", f1)
    three.store("s", [st("s.a"), P.with_files("s.f", [f1]), bad("s.g")], listed=[P.held(f1, "evidence/f1.txt")])
    three.make()
    packed = P.Home(out, "three-blobs")
    blobs(packed, "blobs", *[(three.dir / "s" / "records" / (i + ".json")).read_bytes() for i in ("s.a", "s.f", "s.g")], f1)
    s = P.Script("three nodes", "A node signs its store's rows. A second node of the same owner, with no store "
                 "and a blob folder that holds what the first node's store holds, has the same lines for them. A third, with "
                 "a configuration and no blob folder, has each line with `held` 0. A fourth with no configuration has no file.",
                 [node("a", A, home="three"), node("b", B, home="three-blobs"), node("c", C), node("d", 84)])
    s.start("a", cfg("s"))
    s.round("a", T0)
    s.start("b", cfg(blobs=["blobs"]))
    s.start("c", cfg())
    s.start("d")
    for n in "bcd":
        s.carry("a", n)
        s.refresh(n)
    for n in "bcd":
        s.round(n, T0 + 1000)
    s.read("b")
    s.edit("b", "blobs", remove=[sha(f1)])
    s.round("b", T0 + 2000)

    # ---- the gate's own home for W6
    gathered = P.Home(out, "gathered")
    return gathered


def main(a):
    out = ROOT / "rust" / "node" / "pins-words"
    if a[:1] == ["--to"] and len(a) == 2:
        out = Path(a[1])
    elif a:
        raise SystemExit(__doc__)
    out.mkdir(parents=True, exist_ok=True)
    if (out / "stores").exists():
        shutil.rmtree(out / "stores")
    alpha, beta, many = sources()
    cases(out, alpha, beta, many)
    gathered = scripts(out)
    # W6: a store whose records cite files that the first source has, and a blob folder with no blob.
    gathered.store("s", [cites("g.a", [ONE, TWO]), cites("g.b", [THREE]), cites("g.c", [RAW, ONE]), st("g.d")],
                   listed=[alpha.at(ONE, 0, "docs/one.txt"), alpha.at(TWO, 1, "docs/two.txt", also=[alpha.item(0, "docs/two.txt")]),
                           alpha.at(THREE, 0, "docs/deep/three.txt"), alpha.at(RAW, 0, "data/raw.bin")])
    gathered.make()
    blobs(gathered, "blobs")

    for script in P.SCRIPTS:
        for call in script["calls"]:
            if "sign" in call and "sub" not in call and not isinstance(call["row"].get("record"), str):
                raise SystemExit("%s: a row signed by hand has neither a sub nor a record" % script["name"])
    used = sorted({k for s in P.SCRIPTS for n in s["nodes"] for k in (n["key"], n["owner"]) if k is not None}
                  | {c["sign"] for s in P.SCRIPTS for c in s["calls"] if "sign" in c})
    doc = {"spec": SPEC, "keys": {str(k): P.iss(k) for k in used}, "scripts": P.SCRIPTS}
    (out / "scripts.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    doc = {"sources": [s.json() for s in (alpha, beta, many)], "spec": SPEC}
    (out / "sources.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    doc = {"cases": CASES, "spec": SPEC}
    (out / "program.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1, sort_keys=True) + "\n", encoding="utf-8")

    # The brief's 4.9: each word of 4.3 and 4.4 given and withheld, and each refusal given.
    for word in WORDS_43 + WORDS_44:
        if not any(word in c["covers"] for c in CASES) or not any(word in c["withholds"] for c in CASES):
            raise SystemExit("no case gives %s, or none withholds it" % word)
    for word in REFUSALS + PARTS:
        if not any(word in c["covers"] for c in CASES):
            raise SystemExit("no case is for %s" % word)
    files = sum(1 for p in (out / "stores").rglob("*") if p.is_file())
    print("%d scripts, %d calls, %d keys; %d cases; %d sources, %d commits; %d files in stores/"
          % (len(P.SCRIPTS), sum(len(s["calls"]) for s in P.SCRIPTS), len(used), len(CASES), 3,
             sum(len(s.commits) for s in (alpha, beta, many)), files))


if __name__ == "__main__":
    main(sys.argv[1:])
