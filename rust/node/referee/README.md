# The referee

`design/briefs/NODE.md`, 4.12. This crate is a model of a node that signs the rows of Study's stores, written from the
brief's words a second time and apart from the module. It runs the scripts of `rust/node/pins/scripts.json` on that
model and writes the pins: every value after every call. The gate holds the node to them.

`design/briefs/WORDS.md`, 4.10, grows it, by another author who was given the three briefs and the shape of the pins
and read nothing of the module, the gate or the program. For a script of brief 3 a pin holds a fourth file,
`words.jsonl`. And the crate has a model of the program `study-words`: for each case of
`rust/node/pins-words/program.json` it says what the command prints, the number it ends with, the line it refuses
with and what its blob folder holds after. The program is not run for this.

It depends on `ciris-study` and on `sha2`. Nothing of CIRISServer, CIRISPersist, CIRISVerify or CIRISKernel is under
it. It writes CBOR and JSON, takes a row's id, and has the Kernel's door and its read, in code of its own. It makes no
signature: a pin holds a row's id and its payload, and not its statement.

For brief 2 it asks `ciris-study` for a store's lines. For brief 3 it asks it for more. WORDS names four of these: a
store's `files` (4.3, 4.7), a store opened as `rows` and as `check` open one (4.2), whether a record fits the schema,
and which rules it fails alone (4.10). The model asks for three more: the files a record references and their order,
a path as the crate writes it, and whether a text is a name the format's id allows. Where the module, the program
and the gate ask the same crate, as the brief says they do for the first four, a pin is no second reading of it, and
a mistake there is in all of them. For the cases it also runs `git` as a program: to make the sources, to read one
object of a source by its id, and to ask how git reads the text of a `--source`.

A row's `sub` is its record's id, as the brief has it since the mend of 2026-12-23 (4.14). A row the model signs for a
line has the line's `record` for its `sub`. A row a script signs by hand has the `sub` its call gives, or the `record`
of its `row` where the call gives none. A held row's `sub` is one of its facts: a plain row or a `supersedes` is read
only where its `sub` is its payload's `record`, and the `record` of a `recants` or a `withdraws` is its own `sub`.
Nothing is taken from the row an ending row names.

## What is in it

| file | what it is | brief |
|---|---|---|
| `src/cbor.rs`, `src/hash.rs` | the six forms of CBOR a payload uses, and SHA-256 | 4.2 |
| `src/json.rs` | the one rule JSON is written by | 4.1 |
| `src/rows.rs` | a row's payload, its `sub` and its id, and the facts of a held row | 4.2, 4.6 |
| `src/kernel.rs` | the Kernel's door of a row, and its read | 4.6, 4.7 |
| `src/config.rs` | `study/stores.json` and its eight refusals | 4.3 |
| `src/bytes.rs` | the bytes a digest names | 4.5 |
| `src/held.rs` | a node's store, what the module holds of it, and the two views | 4.6, 4.12 |
| `src/round.rs` | a round and a pass, with the gate's door rules, its stop flag and lines handed to a round | 4.4, 4.10 |
| `src/files.rs` | `report.json`, `records.jsonl` and `wanted.jsonl`, and `words.jsonl` beside them | 4.9, W 4.8 |
| `src/routes.rs` | what each `GET` under `/study/v1/` is answered | 4.8 |
| `src/script.rs` | the calls of a script, and the pin of each | 4.11, both `PINS_SHAPE.md` |
| `src/words.rs` | the node's own check of the records its head rows name, and the lines of `words.jsonl` | W 4.7, 4.8 |
| `src/sources.rs` | the git sources of the cases: made from `sources.json`, and read object by object | W 4.9, 4.4 |
| `src/program.rs` | the cases of `study-words`: its two commands done in a case's folder, and each pin | W 4.2 to 4.6 |
| `src/main.rs` | the two commands | both `PINS_SHAPE.md` |

A part number alone is NODE.md's, and one after a W is WORDS.md's.

## Running it

The crate is a member of the workspace of `rust/node`, and it builds without the rest of it: `cargo tree -p
study-node-referee` names what is under it. From `rust/node`:

```
cargo build --release -p study-node-referee
target/release/referee pins
target/release/referee pins --to OUT
target/release/referee pins --pins pins-words
target/release/referee run SCRIPTS --stores DIR --to FILE
```

- `referee pins [--pins DIR] [--to OUT]` runs the scripts of `DIR/scripts.json` with the homes of `DIR/stores`, and
  writes `cases.json` and `pins.sha256` in DIR, or in OUT where it is given. DIR is `rust/node/pins` of the checkout
  the program was built in, unless it is given. `pins.sha256` has the SHA-256 of every other file under DIR, as
  `sha256sum` writes them, in the bytewise order of their paths. With `--to`, nothing in DIR changes.
- Where DIR has a `program.json`, as `rust/node/pins-words` has, it also works out the cases of that file, with the
  sources `DIR/sources.json` describes and the stores of `DIR/stores`, and writes `program.pins.json` too.
  `pins.sha256` then lists that file among the others. `git` has to be on the `PATH` for this. Git 2.43.0 is the one
  it was run with.
- `referee run SCRIPTS --stores DIR --to FILE` runs the scripts of any such file with the homes of DIR, and writes
  their pins to FILE. A file of either `spec` is taken, and the pins say which they are.

Each prints what it counted and the SHA-256 of what it wrote. For a folder with cases it also prints how many cases
there are and how many end with 0, 1, 2 and 3. It ends with 0, with 1 where the work could not be done, and with 2
where it was not asked as above. Two runs write the same bytes, whatever the temporary folder is.

A node's home is a new folder under the system's temporary folder (`TMPDIR`). The script's home is copied into it, a
link followed, and every edit is made there. The folder is removed when its script ends. Nothing under `stores/` is
changed.

For the cases one more folder is made there, and removed at the end. It holds the sources, a home for the referee's
own git, and for each case, while it is done: the case's folder, the home and the temporary folder its environment
names, an empty file, and an empty folder to be the `PATH` of a case with no git. A case's folder is written back as
`{here}` in its pin, and a pin that would hold a source's folder stops the run. The path of that folder stands inside
the text of a setting in some cases, so it has to be ASCII letters, digits, `/`, `.`, `-` and `_`: where `TMPDIR` has
another character, the run ends and says so.

While one command of a case is modelled, the process works in the case's folder: its working folder is changed, and
changed back after. A store's path is then read, and written in a refusal, as it was given. So `program::run` is not
for a program that does other work with paths from its working folder at the same time.

## What the model of the node takes as given

The four things NODE 4.12 lists, and no more: the door takes every row; a store lists a row it was given, and gives it
as a row once it holds the key record of its signer; a store concludes a row where it gives it and holds and concludes
every row the row names; and a row is in the commons where its `cohort_scope` is `federation`, `species` or
`biosphere`, which any node may receive, while a row at `self` may be received by its signer and by a node of the
signer's owner.

So the model is not CIRISPersist. What the node's door refuses (4.6) is not modelled: a script that signs such a row
by hand is in error, and the model takes the row all the same. That holds for a row with an entry of `evidence_refs`
in another form than `[-16, 32 bytes]`, which a script of brief 3 can write as `{"cbor": HEX}`: a real door takes
none (`rust/node/pins-words/PINS_SHAPE.md`), no script of the pins has one, and the model takes it, counts the entry
and holds it by nothing. The model's store asks nothing of a row's `sub`, as CIRISPersist asks nothing of a study
row's at `v63.4.2` (p20): it holds a row under the `sub` it was signed with, and concludes it whatever that is. Where
a node and a pin differ, either can be the one that is wrong.

## What the model of the program does, and what it does not

A case's steps are done in a new folder. The command's own work is then done there by the model, file by file, in the
order WORDS 4.6 gives: the arguments, each `--source`, the blob folder, each store, what is wanted, and then the
folder made and the files written, each under another name and moved into place. What the blob folder holds after is
read from the folder. Nothing is worked out beside it.

Step 6 of 4.6 begins, where git was started, with a new folder under the system's temporary folder, and the command
is refused where that cannot be made. The program keeps its own repositories there. The model keeps nothing there:
it makes a folder under the `TMPDIR` of the command's environment, or under `/tmp` where that is not set, and removes
it at once, to say whether one can be made.

**The sources.** Each source of `sources.json` is made as `PINS_SHAPE.md` says: a bare repository of SHA-1 objects,
each blob by `git hash-object -w`, each tree by `git mktree`, each commit by `git commit-tree`, and each commit's id
held to the one written. The referee's git has an environment of its own, in which nothing of the machine's
configuration is read. The repository is made with no template.

**What a place gives** is read from the source that was made, and not as the program does it (WORDS 4.4, "The
program's own way"): nothing is fetched and no path is handed to git. One object is asked for by its id (`git
cat-file --batch`), and the commit and its trees are read here byte by byte: the tree's id from the commit's first
line, each part of the path compared with a tree's names as they are written, a plain file known by its mode. The
git that reads an object is the referee's own, so nothing of a case's environment reaches it: a variable that names
other objects or another repository changes nothing, which is what the brief says of the program.

**The command's environment** is built as `PINS_SHAPE.md` says, and the model uses it for two things. It starts
`git --version` with it, to say whether git can be started and answers. And it asks git how it reads the text of a
`--source`, because a setting in the caller's environment can say that one address is read as another
(`url.BASE.insteadOf`). For each call, the variables git lists as belonging to one repository are taken out first,
two of them stay, two more are taken out, and two are set, as WORDS 4.4 has it.

The text of a `--source` is an address or a path, and never the name of a remote (WORDS 4.2). So it is given to git
as an address: as the `url` of a remote that the one call defines, of which git then says the address it would talk
to (`git -c remote.NAME.url=TEXT ls-remote --get-url NAME`, which talks to nothing). Given outright, git would look
the text up as a remote's name first, and a caller's settings can define one. NAME is a name to which the caller's
settings give no address: git is asked that before (`git config --get-all`), since with two addresses under one name
it would answer with the caller's. What git answers is taken as a path, from the case's folder where it does not
begin with `/`, and the place is asked of the source that was made at that path. By WORDS 4.4 the program writes the
text as the `url` of a remote too, in a repository of its own. The model is like it in that one thing, and in
nothing that follows: it fetches nothing.

The two more are `GIT_GLOB_PATHSPECS` and `GIT_ICASE_PATHSPECS`, which ask git to read a path another way than as it
is written. They change nothing in the model either way, since it compares a path's parts with a tree's names
itself. With git 2.43.0 none of the calls above is refused where one of them is set.

**What is not modelled**, and is weak:

- A source that is not one the referee made. A path with nothing at it, a file, a folder that is no repository, a
  name no setting resolves and the name of a remote all give `commit`, as the brief says. An address that begins
  with `file://`, and a path at which git would find a repository the description did not make, stop the run with
  words for it and no pin. No case of the pins has either.
- Any setting of the caller's but one that changes how an address is read. A setting that would keep git from
  reaching a folder, or from being given an object by its id, is not seen: the model answers as if it were not there.
  The cases give two settings: `url.BASE.insteadOf`, which is followed, and `remote.NAME.url`, which changes nothing.
  A setting git cannot read is the one other thing seen: git then refuses each call that reads its settings, and the
  source is taken to give no object.
- What a fetch would refuse. The sources are made to give any object by its id and to take a filter, and the model
  never asks them in that way. That the program's own fetch gets the same bytes is the gate's to show.
- Where a path of a `--source` that does not begin with `/` is taken from. The model takes it from the folder the
  command is run in. No case can show it with these sources: they are outside a case's folder, and a case is given
  the whole path of one and no way to it from its own folder.
- A git that starts and does not do its work. `no_git` is given where `git --version` cannot be started, and where
  it ends with another number than 0. `PINS_SHAPE.md` says the program gives it too where git does not give its
  list of variables. The model asks its own git for that list, once, so it cannot see that. No case shows either.
- An empty text for BLOBS. It is taken as an argument, and the brief does not say what is then done: no folder has
  that path. No case has one. The model stops the run with words for it and makes no pin.
- A store given as the empty text is `.`, as the crate writes a path. And which of two bad entries of a store's
  `records` is refused is the crate's to say: it meets them in the order the system lists them. No case has either.
- A source that changes while a command runs, and two commands at once.
- The list of variables that belong to one repository is asked of the git on the machine. With another git the list
  can differ, and so could the pin of a case whose `env` has such a variable.
- What `ciris-study` is asked is not read a second time here. Brief 1's own gate is the second reading of that
  crate.

## What its tests hold it to

`cargo test --release -p study-node-referee`. The first three files, and `tests/words.rs`, hold the crate to things
it does not compute the same way.

- `tests/cbor.rs`: the encodings of RFC 8949, appendix A, for the forms a payload uses. The expected bytes are written
  out from the RFC.
- `tests/row_ids.rs`: the 32 rows the trial's last probe, p20, printed at CIRISPersist `v63.4.2`
  (`design/briefs/node_trial/at_v63.4.2.txt`). Each is made again from the probe's inputs under the `sub` it was
  signed with, and has the id the store printed. 14 have the payload's bytes beside the id, and the payload made here
  is those bytes: the six rows of p17, three of them with `refs`, seven acts signed by hand, and the store's own draft
  of a `withdraws`. Every id and every byte a row is held to is read from the kept lines. A row that names another is
  given the id the store printed for it. Until the mend of 2026-12-23 the file held nine row ids of p02, p04 and p17,
  each with the signer as `sub`.
- `tests/kernel.rs`: CIRISKernel's own cases, `tests/fixtures/study.json`, kept byte for byte. The read is held to
  the 35 cases, and to the 55 sets of its sweep, and the door to the 23 cases of `door`. The findings an answer
  carries about a blob are not compared: the referee keeps none.
- `tests/words.rs`: what WORDS 4.10 asks, and one thing more. It needs `git`.
  - Each commit id of `sources.json` against git's own. Whoever wrote the description ran no git. Here each source
    is made with git's plumbing, which gives each commit its id, and git is then asked what it holds, apart from the
    referee's reading: no branch and no tag, the two settings, each commit's parent, author, committer and message,
    and each entry of its tree with its mode and its bytes. 65 commits of three sources, and 2,067 files and links.
  - Each blob's SHA-256 against the name it is kept under, in the nine blob folders under `rust/node/pins-words/stores`:
    30 blobs. A blob folder is one with a file named as a digest is, or with the `keep` of `PINS_SHAPE.md`.
  - The four tokens against the texts of `Finding::as_str` in CIRISKernel's `crates/ciris-kernel/src/study.rs`,
    which `tests/fixtures/study.rs` keeps byte for byte from commit `54c3d513`. The file's SHA-256 is held too.
    `tests/fixtures/README.md` says where it came from.
  - And what the referee reads from a source it made is held to the description and to what git lists there: each of
    the 2,065 plain files gives its bytes, and a link, a commit of another repository, a folder, a path under a file
    and a name that only begins as another does give none. A tree's id, a file's id and an id the source lacks are no
    commit.
- `tests/program.rs`: 19 cases the pins have not, each with what the command is to print and end with, worked out by
  hand from the brief and from `PINS_SHAPE.md`. One of them needs the system's `false` for a git that does not
  answer, and is left out where the machine has none: it shows the one reading starred below. Three have a remote
  that the caller's settings define. Two of them hold that the text of a `--source` is never looked up as a remote's
  name, and the third that a remote named as the model's own call names one changes nothing. Fourteen cases that
  were here before the pins had a case for the same thing are gone. The file also holds that a source that is not
  modelled, an empty text for BLOBS and a case that cannot be done stop the run. The cases are by the author of the
  model, so they show what the model does and are no second reading of the brief.
- `tests/commands.rs`: the two commands, run as the program. For each of the two pins folders, `referee pins` twice
  writes the same bytes, changes nothing in the pins folder, leaves no temporary folder, and writes the files the
  pins folder keeps: two for brief 2's, three for brief 3's. For brief 3's the two runs are given temporary folders
  of different paths. It fails when a script, a case, a store, the sources or the referee has changed and
  `referee pins` has not been run since.

The unit tests in `src/` hold single parts to the briefs' words: the order of a payload's members, what a row's `sub`
does to its id and to its facts, the group an ending row is read in, the `sub` a script's `sign` gives, the eight
words of the configuration, the order the sources of a digest are asked in, the two views, and how a query is read.
And for brief 3: how the arguments of the program are read, how a `--source` is cut, the places of a digest, the
paths git is not asked about, what of an environment reaches git, how a refusal of the crate's is kept, a tree and
an answer of `cat-file` as they are read, how the description of a source is read, the first two steps of the node's
check, and the two forms a script of brief 3 may have, with a row whose entry has another form.

What no test here holds: that a round, the files, the routes, and the lines and numbers of a case are what the
briefs mean. They are one reading. The gate compares that reading with the node and with the program.

## Where the brief leaves a choice

Each such place has a comment that starts `CHOICE:` and says the reading taken. Part 4.13 of NODE.md lists the
places its words have settled since, and those marks are gone. Four were left before the mend of 2026-12-23, and no
script reaches any of them:

- `src/config.rs`: a `stores.json` that is there and cannot be read is refused `unreadable`;
- `src/held.rs`: a row at a scope that is neither the commons nor `self` may be received by those who may receive a
  row at `self`;
- `src/round.rs`: the records a head cites, put in order, are held to a line's `cites` as the line lists them;
- `src/rows.rs`: a `score` that is there and is no integer is 0.

The mend left one more, in `src/rows.rs`: a row whose type is none of the four has the `record` of its payload where
that is a text, as a plain row has. 4.6 gives the `record` of a row of each of the four types, and says nothing of a
row of another. The other reading gives such a row no `record`. Its wire is not in order under either, so it is never
read. The script "not read" signs one such row, with a loose key, and no pin shows which reading was taken: only a
row of the node's own key would show it, in a line reported unsettled and in `gone`.

One mark more was settled as the model had it: no line of a store refused before step 5 has a row in the round (4.4).
The script "unchanged in a refused store" reaches that place.

The model has no node's router (4.12): `src/routes.rs` answers a path that 4.8 leaves to the node as one that is no
route, and no script asks one.

### In brief 3

`rust/node/pins-words/PINS_SHAPE.md` has a part of its own for the places where the brief leaves a choice, "What a
command does, where the brief leaves a choice". Nine readings this model took before that part had them are in it
now, as the model had them. The pins have a case for each of the nine, and their marks are gone:

- a digest is wanted where it is first wanted, and a reference by a record of a store that holds it is no meeting;
- a place whose commit the source lacks is `commit`, whatever the form of its path;
- a setting git cannot read gives `commit` for every place of the source, and no refusal;
- a file that cannot be read as a file is a file that is not there: not held, and `WRONG` for `pack`;
- `pack` asks the blob folder for each file when its turn comes;
- S in the line of `pack` is the number of stores given, one given twice counted twice;
- a store that is no folder is named in the refusal as the crate writes a path;
- a BLOBS the system will not describe has nothing there, and the refusal comes at step 6, after the stores are read;
- the folder git works in is made under `TMPDIR`, or `/tmp`, with no folder above it made, and the refusal has the
  temporary folder's path as the environment gives it.

One was settled the other way. A text of a `--source` that the caller's settings define as a remote's name was read
here as that remote. WORDS 4.2 now says the text is an address or a path and never the name of a remote, a case
holds it, and the model was changed.

What is left has a mark each. No case and no script of the pins shows the other reading of any of these.
`tests/program.rs` has a case for the one with a star.

- `src/program.rs`, a git that starts and does not answer `--version`. It is taken as a git that cannot be started:
  `no_git`. WORDS 4.6 says only "git cannot be started", and `PINS_SHAPE.md` says the program gives `no_git` for
  both. "Does not answer" is read as ending with another number than 0. ★
- `src/program.rs`, the variables that belong to one repository. The list is asked of git when the pins are made,
  and is not the 15 names of git 2.43.0 written out.
- `src/program.rs`, what of a caller's settings reaches a source: "What is not modelled" above says what is followed
  and what is not.
- `src/rows.rs`, an entry a script gives as `{"cbor": HEX}`. It is `[-16, 32 bytes]` where the bytes are that form's
  one shortest encoding. The same array encoded another way is read as another form: nothing decodes CBOR here. This
  is weak, and no script has that array in a longer encoding.
- `src/rows.rs`, the digests brief 2's routes are given. Where one entry has another form they are given none, as
  WORDS 4.8 says of the module. Before brief 3 this gave the entries that had the form.
- `src/script.rs`: `"home": true` and `{"cbor": HEX}` are read under the `spec` of brief 3 alone.

The brief and `PINS_SHAPE.md` differ in one sentence. WORDS 4.9 says every case whose command comes to step 6 of 4.6
gives `--to {here}/blobs`. `PINS_SHAPE.md` says one case does not, and the pins have it: its blob folder is to be
under a file. The model does what the command's `--to` says, and a pin's `blobs` is what `{here}/blobs` holds after,
as both have it: null for that case.

Three things more are the referee's own way and no reading of the brief. `pins.sha256` lists `cases.json` and
`program.pins.json` as they were just made, and not a copy that DIR may hold. `words.jsonl` is written in a node's
home under either `spec`, and pinned under brief 3's alone. And where the referee itself asks git how it reads a
text, it sets `GIT_CEILING_DIRECTORIES`, so that no repository above the temporary folder is looked at.
