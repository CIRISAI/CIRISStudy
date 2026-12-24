# What the pins of brief 3 hold

`design/briefs/WORDS.md` is the brief, and this file is its part 4.9 with every member spelled out. Where the two
differ, the brief is mended first. `rust/node/pins/PINS_SHAPE.md` is the shape of brief 2's scripts and pins, and
`rust/pins/PINS_SHAPE.md` that of brief 1's cases. This file says only what is added to them or differs from them.

| file | written by | what it is |
|---|---|---|
| `scripts.json` | `harness/pin_words.py` | scripts for the module, in the shape of brief 2's |
| `stores/` | `harness/pin_words.py` | the folders a script or a case copies. Their row files are made by `harness/store.py` |
| `sources.json` | `harness/pin_words.py` | the git repositories the cases fetch from, described |
| `program.json` | `harness/pin_words.py` | the cases of `study-words` |
| `cases.json` | the referee, `rust/node/referee` | the pins of the scripts |
| `program.pins.json` | the referee | the pins of the cases |
| `pins.sha256` | the referee | the SHA-256 of every other file under this folder, as brief 2's is written |

Do not edit a file of this folder by hand, but for this one: run the program that writes it.

`referee pins --pins DIR [--to OUT]` writes `cases.json` and `pins.sha256` as it does for brief 2's folder. Where DIR
has a `program.json` it writes `program.pins.json` too, and it then needs `git` on its `PATH`, to make the sources.
`referee run SCRIPTS --stores DIR --to FILE` is as it was. Run on `rust/node/pins` the referee writes what it wrote
before brief 3, byte for byte.

Every file here that holds JSON has the member `spec`, and its text is `ciris/study-words-pins/0`.

## `scripts.json`

As brief 2's, with these differences.

- `spec` is `ciris/study-words-pins/0`.
- **Four files.** A pin's `files` has, for each node, the four members `records.jsonl`, `report.json`,
  `wanted.jsonl` and `words.jsonl`, each the file's text after the call, or null where the file is not there. The
  fourth is the file of the brief's 4.8, `study/words.jsonl` in the node's home. Where a `scripts.json` has brief 2's
  `spec`, a pin has the three members it had, and no fourth.
- **`"home": true` on a `put` of an `edit`.** Each `{home}` in the entry's `text` is then written as the node's home,
  as it is in a `config_text`: the home's own path, with every link resolved. For a `files.jsonl` that names a path
  from `/`.
- **`{"cbor": HEX}` as an entry of a `sign` call's `evidence_refs`.** One CBOR item, put into the array as it is, for
  an entry of another form than `[-16, 32 bytes]`. The module counts such an entry among `digests` and holds it by
  nothing (the brief's 4.7 and 4.8). No script of this folder has one, because the door takes no such row. Tried on
  2026-12-24 at a node of CIRISServer `v0.7.7` with CIRISPersist `v63.4.2`: a statement signed by hand, whose second
  entry was a text, a digest of 31 bytes, one of 33, `[-44, 64 bytes]`, `[-17, 32 bytes]`, bare bytes, an integer, an
  empty map, an empty list or a list of three, was refused by the node's door with `malformed:evidence_refs`, and one
  whose second entry was null with `malformed:ceg-value`. The same row with `[-16, 32 bytes]` given this way was
  taken. CIRISPersist's own drafting refuses such a payload before it signs, so the gate signs it without that step.
  A referee reads the member all the same: it counts the entry, and holds it by nothing.

A blob folder is a folder in the node's home that the configuration names. An `edit` writes its files. A folder
under `stores/` cannot be empty, so a blob folder that starts with no blob has one file, `keep`, whose name is no
digest's.

The same door was tried for two more things the scripts use. It takes a row whose `evidence_refs` gives one digest
twice. It takes a plain row whose `record` is a text the format's id does not allow, such as `../q/records/q.a`.

## `stores/`

A folder a script names as a node's `home` is copied as brief 2 says. A case's `tree` step copies a folder too. Under
`stores/cases/` are the stores the cases use, each one store. `stores/gathered` is the home of the gate's test W6:
a store `s` whose records cite files that the source `alpha` has, and a blob folder `blobs`.

## `sources.json`

One object, written with an indent of one space: `{"sources", "spec"}`.

| member | what it is |
|---|---|
| `sources` | the sources, in order. Each is `{"commits", "name"}` |
| `name` | a name no other source has, of lower-case letters. `{source:NAME}` names the source's folder |
| `commits` | the commits, in order, counted from 0. Each is `{"date", "id", "message", "parent", "tree"}` |
| `date` | the author's and the committer's time, in whole seconds since 1970 |
| `id` | the commit's id, 40 hex digits |
| `message` | the commit's message, whole, as it is given on standard input |
| `parent` | the place in `commits` of its one parent, which is before it, or null |
| `tree` | the entries, in the bytewise order of their paths |

**An entry** has `path`, written with `/`, with no part empty, and one of:

| member | what the path is |
|---|---|
| `text` | a plain file, with the text's UTF-8 as its bytes |
| `hex` | a plain file, with the bytes the hex gives |
| `link` | a link, mode 120000, whose blob is the text's UTF-8 |
| `commit` | a commit of another repository, mode 160000: 40 hex digits |

A plain file may have `"runs": true`. Its mode is then 100755, and otherwise 100644. A folder is there where a path
passes through it, and nowhere else. No path is both an entry and a folder.

**Making a source.** A bare repository of SHA-1 objects. Each blob is written with `git hash-object -w`, each tree
with `git mktree`, and each commit with `git commit-tree`, with its parent where it has one. The author and the
committer are both `Study pins <pins@example.invalid>`. Both dates are `date` with the zone `+0000`. The message is
given on standard input as `message` has it. Each commit's id is held to `id`. The repository has no branch and no
tag. It is made to give any object by its id, and to take a filter: `uploadpack.allowAnySHA1InWant` and
`uploadpack.allowFilter` are true. Nothing of the machine's own configuration is read while it is made.

`harness/pin_words.py` does not run git. It works each id out itself, from the bytes git hashes. The gate's test W2
and the referee's own test hold those ids to git's.

## `program.json`

One object, written with an indent of one space: `{"cases", "spec"}`. A case is
`{"about", "covers", "env", "git", "name", "steps", "withholds"}`.

| member | what it is |
|---|---|
| `name` | a name no other case has |
| `about` | what the case is, in plain words |
| `covers` | the parts of the brief it is a case for, each a text of this file's list below |
| `withholds` | the words of the brief's 4.3, 4.4 and 4.6 that the case comes near and does not give |
| `git` | true, or false for a case that is run with no `git` on its `PATH` |
| `env` | variables added to the command's environment, by name. Left out where there is none |
| `steps` | what is done, in order, in a new and empty folder: the case's folder |

**A step.** Every path is from the case's folder and is written with `/`. Folders that a path needs are made.

| step | what is done |
|---|---|
| `{"tree": NAME, "to": PATH}` | the folder `stores/NAME` of this folder is copied to PATH: every file under it, at any depth, a link followed and never copied as a link |
| `{"put": PATH, "text": TEXT}` | PATH is written with TEXT as UTF-8, over what was there |
| `{"put": PATH, "hex": HEX}` | PATH is written with the bytes HEX gives |
| `"here": true` on a `put` | each `{here}` in the bytes is first replaced by the full path of the case's folder |
| `{"put_named": HEX, "hex": HEX}` | a file is written whose path, in bytes, the first HEX gives. For a name that is no UTF-8 |
| `{"link": PATH, "to": TARGET}` | a symbolic link at PATH, with TARGET as its text |
| `{"mkdir": PATH}` | a folder |
| `{"remove": PATH}` | a file is removed |
| `{"run": ARGS}` | the last step, and the only one of its kind: `study-words` is run with ARGS, in the case's folder |

In an argument, `{here}` is the full path of the case's folder, with every link resolved, and `{source:NAME}` is
that of the folder of the source NAME, which is made outside the case's folder. Both paths have ASCII letters,
digits, `/`, `.`, `-` and `_` and nothing else, so that one can stand inside the text of a setting. An argument written `{"hex": HEX}`
is the bytes HEX gives. A value of `env` has `{here}` and `{source:NAME}` written out in the same way. A case whose
command comes to step 6 of the brief's 4.6 gives `--to {here}/blobs`, so that everything it writes is in that one
folder. One case does not: its blob folder is to be under a file, and nothing can be written. What the blob folder
holds before the command is what the steps put there.

**The command's environment** is these and nothing else: `PATH`; `HOME`, a new and empty folder; `TMPDIR`, a new and
empty folder; `GIT_CONFIG_NOSYSTEM=1`; `GIT_CONFIG_GLOBAL`, the path of a file of the gate's; and then the case's `env`,
which may set one of these again. `HOME`, `TMPDIR` and that file are outside the case's folder. The file gives git
nothing that changes what a command prints or writes. It is the gate's trap for git's own upkeep of a repository,
which the program is to start none of (the brief's 4.4 and 4.9): it names a folder of hooks with one hook, and it
has that upkeep start as soon as a repository has two packs. Until 2026-12-24 the file was empty, and a builder that
makes this environment for itself may give an empty file. Where `git` is
true, `PATH` is one on which `git` is found. Where it is false, `PATH` is a new and empty folder. The command is
given no standard input. So no configuration of the machine reaches a case. A case's `env` may give git a setting,
as `GIT_CONFIG_COUNT` with `GIT_CONFIG_KEY_0` and `GIT_CONFIG_VALUE_0`, or as `GIT_CONFIG_PARAMETERS`. The cases
give two settings: `url.BASE.insteadOf`, by which git reads a source written as the setting's value as BASE, and
`remote.NAME.url`, which defines a remote that the program does not look up. One case gives a `GIT_CONFIG_COUNT`
that is no number: git then starts, and ends badly whenever it reads its settings.

**What `covers` may name.**

| text | the part |
|---|---|
| `usage` | 4.2: how the arguments are read, and what ends with 2 |
| `gather.lines`, `pack.lines` | 4.2: what the command prints, and the number it ends with |
| `order` | 4.3: the order of stores, of records and of references, and wanted once |
| `holds` | 4.3: what a store holds |
| `already`, `copied`, `unnamed`, `no_source`, `fetched`, `not_found` | 4.3: the word |
| `places` | 4.3: a digest's places, and each listed once |
| `commit`, `path`, `other` | 4.4: the word |
| `bytes` | 4.4: a file's bytes as git gives them |
| `environment` | 4.4: what of the caller's environment reaches git |
| `blobs` | 4.5: what the folder has, and a file written over |
| `pack` | 4.5: what `pack` takes |
| `unreadable`, `does_not_fit`, `not_a_record_file`, `not_a_store`, `name_not_utf8`, `cannot_read`, `bad_source`, `not_a_folder`, `no_git` | 4.6: the refusal |
| `steps` | 4.6: the order of what is done |

`withholds` names words only: the six of 4.3, the three of 4.4 and the nine refusals.

## `program.pins.json`

One object, written by the rule of brief 2's 4.1, as one line: `{"cases", "spec"}`. `cases` has one pin for each case
of `program.json`, in order.

**A case's pin** is `{"blobs", "ends", "name", "out", "refusal", "refusal_begins", "usage"}`.

| member | what it is |
|---|---|
| `name` | the case's |
| `out` | everything the command printed to standard output, as one text, with the full path of the case's folder written back as `{here}`. The empty text where it printed nothing |
| `ends` | the number the command ended with |
| `usage` | true where it ended with 2, and false otherwise. Standard error then holds how the program is used, in the program's own words, which no pin holds |
| `refusal` | the one line on standard error, without its line feed and with the case's folder written back as `{here}`. Null where the command did not refuse, and where `refusal_begins` is given |
| `refusal_begins` | where the refusal ends in the system's own words, how the line begins: `cannot_read: PATH: ` with the path, or `no_git: `. Null otherwise |
| `blobs` | each file directly in `{here}/blobs` after the command, `{"name", "sha256"}`, in the bytewise order of the names. A folder there is no file and is not listed. Null where `{here}/blobs` is no folder |

Where the command neither refuses nor ends with 2, nothing is on standard error. Where it refuses, it ends with 3 and
nothing is on standard output. Where it ends with 2, nothing is on standard output. No pin has a source's folder in
it: no case prints one.

## What a command does, where the brief leaves a choice

The brief's 4.2 to 4.6 are the contract. These are the places where two builders could read it in two ways, and how
it is read here.

- **A refusal of the crate's is in the crate's words**, as `Store::open` and the two functions below give it, with
  the store's path as the crate writes it: `not_a_store: s`, `unreadable: files.jsonl`, `unreadable: rows.jsonl`,
  `unreadable: records/w.one.json`, `does_not_fit: records/w.one.json`, `not_a_record_file: records/notes.txt`,
  `name_not_utf8: s/records/caf` and then U+FFFD and `.json`, `cannot_read: s/files.jsonl: `. A store whose path is
  no folder is `not_a_store: ` and that path for both commands, and nothing of it is read. The crate writes a path
  part by part: a store given as `./nowhere/` is `not_a_store: nowhere`.
- **`gather` reads a store as `rows` does and writes nothing in it.** It refuses what `Store::open` and then
  `Store::made` refuse. **`pack` reads it as `check` does**: what `Store::open` and then
  `Store::take_rows_as_found` refuse. So a record file that does not fit the schema is refused by `gather` and taken
  by `pack`.
- **An argument that is no UTF-8** is refused with `name_not_utf8: ` and the argument, each part of it that is no
  UTF-8 written as U+FFFD, as Rust's `to_string_lossy` writes it. This comes before anything else, the reading of
  the arguments too.
- **`not_a_folder`** is given where something is at BLOBS, following a link, and it is no folder. A link that
  points at nothing has nothing there: the folder is then made at step 6, which the system refuses, and that is a
  `cannot_read: PATH: ` with BLOBS as it was given. A BLOBS that the system will not describe, a path through a
  file, has nothing there in the same way: the stores are read first, and the refusal comes at step 6.
- **A file that cannot be read as a file is a file that is not there.** A folder at a path a store lists, or under
  a digest's name in the blob folder: the store does not hold the digest, `pack` prints its `WRONG` line, and the
  folder has not the digest. None of these is a refusal. A link is followed.
- **A digest is met where it is first wanted.** A reference by a record of a store that holds the digest is no
  meeting, so the order of what is wanted is the order of the references that want.
- **A place.** An item of `also` gives a place at the entry's `repo`, whatever `repo` the item has of its own. A
  line that has a `path` gives no place, whatever else it has.
- **The WHERE of a `--source`** is an address or a path, as git takes one for the `url` of a remote. It is never
  the name of a remote: a name that the caller's settings define as a remote is read as a path, and with nothing
  at it the place is `commit`.
- **Git is started** where at least one wanted digest comes to step 5 of the brief's 4.3, whatever the form of its
  places: a place whose commit or path is of a form git is not asked about is still a place asked of a source. So
  with no git such a command is `no_git`. Where no digest comes to step 5, git is not looked for.
- **`no_git` is for a git that cannot be started.** A git that starts and then makes no repository to fetch into,
  as with a setting it cannot read, gives `commit` for every place of that source, and the command is not refused.
  The program also gives `no_git` where git starts and does not answer `--version` or the question for its list of
  variables. No case shows that.
- **A commit before a path.** A place whose commit is of the right form is asked of its source whatever the form of
  its path, so an id the source lacks is `commit` where the path is of a form git is not asked about too.
- **BLOBS is made at step 6 by both commands**, and where nothing is wanted or taken too. Then every file to be
  written is written in the order of the brief's 4.3 for `gather`, and of its 4.5 for `pack`. Where a file cannot
  be written, the command is refused with `cannot_read: PATH: `, the path being BLOBS as given, a `/` and the 64 hex
  digits. The files before it in that order stay written, no later one is written, and nothing is left in the folder
  under another name. A folder that is there under a digest's name is such a case: the folder has not that digest,
  and a file cannot be moved onto it.
- **The lines are printed after everything is written.** A command that is refused prints nothing to standard
  output.
- **A line of `gather` for a missing file** is two spaces, `missing`, two spaces, `sha-256:` and the 64 hex digits,
  `: ` and the word. For `not_found` the word is followed by `: ` and each place asked, in order, as
  `NAME@COMMIT:PATH WORD`, joined by `; `. The three texts are written as the store has them. A place whose
  repository has no source is not asked and is not named.
- **A line of `pack` for a wrong entry** is two spaces, `WRONG`, four spaces, the path as the entry has it, and
  `: not the file its digest names`.
- **`pack` asks the blob folder for each file when its turn comes**, so a digest taken twice is written once and is
  then already there. S in its last line is the number of stores given: a store given twice counts twice.
- **The folder git works in** is made where git was started, whatever the form of the places, and before BLOBS is
  made. It is a new folder directly under the system's temporary folder, which is `TMPDIR`, or `/tmp` where that
  is not set, and no folder above it is made. Where it cannot be made the command is refused with `cannot_read: `,
  the temporary folder's path as the environment gives it, and `: `, and BLOBS is not made. The program names it
  `study-words.`, its process's number, `.` and a count, gives it to its owner alone, and removes it when the
  command ends, however it ends. Git's own words are not passed on.

## What the gate holds

For a script, everything brief 2's gate holds, with four files in place of three. For a case: the two outputs, the
number, the names and digests in the blob folder, that nothing else in the case's folder was made, changed or
removed, and that the folder `TMPDIR` names is empty again.
