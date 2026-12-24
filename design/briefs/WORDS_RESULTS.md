# Results of brief 3: the words, gathered and checked

2026-12-24. The brief is [`WORDS.md`](WORDS.md). Run in build mode, as CIRISHolon's `BUILD_MODE.md` sets it out.

Four things were written into this file after it was first committed, each on 2026-12-24 and each marked where it
stands: that the build was pushed, that G4's reading was posted on CIRISEdge #1224, that a copy of the 802 files
is kept, and that the question for CIRISServer was posted. No number was changed.

It is built on what brief 2's module names since its mend: CIRISServer's tag `v0.7.7`, CIRISPersist `v63.4.2`,
CIRISEdge `v47.7.0`, CIRISKernel `kernel-v0.9.0` and CIRISVerify `v26.1.0`. Every number below was read on
2026-12-24, and on the tree of this repository's commit `61e240f3` but where another is named. The planted faults
were run on that tree, and then again on `a208e84a`, which differs from it in one planted fault and a paragraph of
the brief. Both are before this build's statement was added to the store of the field Method, so the twelve stores
are counted as they were: 17,950 record files and 15,652 rows. "The statement" below has what was run again once it
was added.

## The finding

A program, `study-words`, gathers the files that a store's records reference and the store does not hold. It takes
them by git from the places the store names, and keeps a file only where its SHA-256 is the digest. A node given
the folder it fills signs every row of this repository's twelve stores. And a node now writes, for each row it
holds, whether it holds the record's own bytes and what the crate of brief 1 finds in that record alone.

- **Gathered.** Given the twelve stores and three public repositories their lines name, `gather` fetched all 802
  files that their records reference and their own store does not hold: 13,906,705 bytes, in 14 s. The harness
  counted the 802 by this repository's own checker, and hashed each file itself. `pack` then wrote the stores' own
  17,950 record files and 623 listed files into the same folder. It has 19,375 files, 46.0 MB, and it is outside
  this repository.
- **Every row signed.** A node given the twelve stores at `self` and that folder signed all 15,652 rows in its first
  round, and none in the next. Without the folder it signs 12,158 and holds back 3,494, which is brief 2's count
  with the two rows added since. It was read twice: at the gate's own node, in five processes, and at a process of
  the program that an owner had claimed.
- **A second node of the same owner.** On loopback, a second node with no store was joined to the first node's owner
  by pairing. It held and concluded all 15,652 rows 1,072 s after its first, where the bar was 2,400 s. Its
  configuration named the same folder, and its `words.jsonl` was the first node's, byte for byte: 15,652 lines,
  each with every file held. The rows came by the nodes' own replication. The folder did not move at all.
- **What a node finds.** `words.jsonl` has a line for each head row: how many of the row's files the node holds,
  whether it holds the record's own bytes, and what brief 1's crate finds in that record alone. On today's stores
  every record was checked and none has a finding. So the four words for a finding are shown by scripts alone.
- **The gate.** Eighteen tests, the eleven of brief 2 and seven new, green on two runs, with every line the same but
  the cost's. 157 cases of the program and 9 scripts with 138 calls are held to pins a referee wrote, whose author
  had the brief and the shape of the pins and never the program or the module. One exception is on record below:
  after its last file was written, that author saw two lines of the program by accident.
- **Planted faults.** 373 faults, brief 2's 225 and 148 new ones, were each built into a copy of a committed tree,
  `a208e84a`, and each turned a test red. The run before it, on `61e240f3`, caught 372: the fault it missed was a
  change no case can show, and it was replaced. A pass made during the build had counted that fault caught. A race
  in git's own upkeep could then turn a case red whatever was planted, so no catch of those passes is relied on.
- **The cost.** The first round over the twelve stores with every file held took 103.1 s, the median of five, where
  100 s was estimated and the bar was 145 s. One writing of `words.jsonl` for 15,652 rows took 1.3 s, where 2 s was
  estimated and the bar was 4 s.
- **Found by the gate, and mended.** After a fetch git starts its own upkeep of a repository, and once the
  repository has more than fifty packs that goes on in the background. It outlived the command and wrote into the
  folder the command had removed: on a busy machine, a case with sixty commits left that folder behind in 7 of 12
  runs. The program now gives every call of git two settings that keep the upkeep off, and the gate sets a trap
  that shows any command that starts it.

A record's words still do not move on the mesh. A second node gets them only where its keeper runs `gather` and
`pack` on a checkout, or carries the folder. Part 2 of the brief says what CIRISPersist lacks for more, and
CIRISPersist #1365 asks for it.

## What was run

On one machine: Linux x86-64, 4 cores, 15 GB of memory, Rust 1.97.0, Python 3.13.18, git 2.43.0. The lock of
`rust/node` holds 823 packages: the one that is new is the program, which stands on brief 1's crate and on `sha2`.

| command | what it printed last |
|---|---|
| `python3 harness/pin_words.py` | `9 scripts, 138 calls, 6 keys; 157 cases; 3 sources, 65 commits; 251 files in stores/` |
| `referee pins --pins rust/node/pins-words`, the program of `rust/node/referee` | `9 scripts, 138 calls, 68 rows signed` and `157 cases: 46 end with 0, 45 with 1, 15 with 2, 51 with 3`, then the size and the SHA-256 of each of its three files |
| `cargo fmt --check` and `cargo clippy --release --all-targets --locked --offline` for the module, the gate, the program and the plants, in `rust/node/` | nothing: no difference and no warning |
| the same two for the referee, by its author | nothing, by its report |
| `rust/target/release/gate`, the gate of brief 1, with `rust/study` as this build changed it | `389 tests: 389 green, 0 red` |
| `rust/target/release/plants`, the planted faults of brief 1 | `258 plants: 258 caught, 0 missed, 0 that do not build` |
| `python3 format/test.py`, `python3 harness/test_store.py`, `harness/.venv/bin/python harness/test.py` | `everything passed`, three times |
| `gate --root . --referee REFEREE --words WORDS`, twice | `18 tests: 18 green, 0 red, 0 skipped` |
| `python3 -I harness/words_node.py gather --words WORDS --blobs DIR` with the three sources | G1, with `met` |
| `gate --measure DIR` | G3 and G6, each under its bar |
| `python3 -I harness/words_node.py nodes --program PROGRAM --owner OWNER --blobs DIR` | G2, G4 and G5, each with `met` |
| `plants`, its list in three parts, each part with a copy of its own, on the tree of `61e240f3` unpacked beside the repository | `124 plants: 124 caught, 0 missed`, `125 plants: 125 caught, 0 missed` and `124 plants: 123 caught, 1 missed`, each with `0 that do not build, 0 that end the gate another way` |
| one plant changed: `plants --only` for the new plant and the one beside it, on the working tree, which was then committed as `a208e84a` | `2 plants: 2 caught, 0 missed, 0 that do not build, 0 that end the gate another way` |
| `plants` again, the whole list in three parts, on the tree of `a208e84a` unpacked the same way | `124 plants: 124 caught, 0 missed`, `125 plants: 125 caught, 0 missed` and `124 plants: 124 caught, 0 missed`, each with `0 that do not build, 0 that end the gate another way` |
| with this build's statement in the store: the three tests, the gate of brief 1, and `gate` twice more | `everything passed` three times, `389 tests: 389 green, 0 red`, and `18 tests: 18 green, 0 red, 0 skipped` twice |

The rows are near the order the runs were made in, and the planted faults of this build came after all but the last
row. The gate takes fourteen minutes, most of it the cost and the twelve stores. `gate --measure` took twelve. The
two nodes took 24 minutes, 20 of them waiting on the second node. The planted faults took 56 to 67 minutes in three
parts side by side the first time, and 66 to 68 the second.

To run it again, in `rust/node/`, with what brief 2 needs and git on the `PATH`:

```
cargo build --release --locked
target/release/gate
python3 -I ../../harness/words_node.py gather --words target/release/study-words --blobs DIR \
    --source CIRISAI/RATCHET=https://github.com/CIRISAI/RATCHET \
    --source CIRISAI/CIRISOntology=https://github.com/CIRISAI/CIRISOntology \
    --source CIRISAI/CIRISHolon=https://github.com/CIRISAI/CIRISHolon
target/release/gate --measure DIR
python3 -I ../../harness/words_node.py nodes --program target/release/ciris-study-node \
    --owner target/release/owner --blobs DIR
target/release/plants
```

DIR is a folder outside this repository. The first command needs the network, for CIRISServer and what it stands
on, as brief 2's results say. The third needs it for the three repositories. No other does. The fifth needs Linux
and the right to make a network namespace: it was run as root.

## The gate

The lines of the first run. The second run's are the same but the last test's, which read F3 71.8 s and F4 13.5 s.

```
N1 the pins are the referee's: green: cases.json and pins.sha256 byte for byte; 268 files summed
N2 the referee against what it does not compute: green: 80 tests of the referee's passed
N3 the scripts: green: 45 scripts, 652 calls, 190 rows signed by the module, 4668 things held
N4 the stores: green: 12 stores, 12158 rows signed, 3494 lines that lack a file or a cited row
N5 the gate's own count: green: 74255 things held, 72949 of them of the stores
N6 concluded: green: 49784 things held, 48632 of them of the stores; 11 times a row was not concluded
N7 a second node: green: 15 things held
N8 the commons: green: 714 things held
N9 refusals: green: 26 codes and words, 471 things held
N10 the adapter: green: 32 rows signed by the lifecycle's one round, 32 records served through the router
W1 the pins of the words are the referee's: green: cases.json, program.pins.json and pins.sha256 byte for byte; 257 files summed, and the 268 of brief 2 unchanged
W2 the sources: green: 3 sources, 65 commits, each with the id written
W3 the cases: green: 157 cases: 46 end with 0, 45 end with 1, 15 end with 2, 51 end with 3; 1414 things held
W4 the scripts of the words: green: 9 scripts, 138 calls, 20 rows signed by the module, 1790 things held
W5 the gate's own count of the words: green: 216 lines of words.jsonl, 74 cases of gather, 75 payloads read, 137 things of the rows signed
W6 gathered, then signed: green: 3 lines not_held; gather: 4 wanted: 0 already there, 0 copied, 4 fetched, 0 missing; then each of them signed, and 4 lines with every digest held
W7 the stores' words: green: 12 stores, 12158 lines at each of three nodes, 0 with a finding; pack: 17950 records and 623 files of 12 stores: 18573 written, 0 already there, 0 entries wrong; 85115 things held
N11 the cost: green: F3 67.8 s (the bar is 114 s), F4 12.8 s (the bar is 24 s): the medians of 5 processes
18 tests: 18 green, 0 red, 0 skipped
```

N1 to N10 hold what they held in brief 2, on brief 2's pins, which are byte for byte the files brief 2 left: W1
holds `rust/node/pins/pins.sha256` to one SHA-256 written in the gate. The brief said no line of theirs changes.
Four do, against the lines kept with brief 2's mend. N2 counts the referee's own tests, which grew from 52 to 80
with the referee. N4, N5 and N6 count the stores, which have the two rows more that the mend's own record and link
added: 12,158 rows signed where the kept line has 12,156.

What the seven hold, beyond the brief's table:

- **W3** holds 1,414 things: that the pins are of these cases, and nine of each of the 157. That its pin is its
  own. What it printed. The number it ends with. That it says how it is used where it ends with 2, and nowhere else.
  What it wrote on standard error. The blob folder's names, each with the SHA-256 of its bytes. That nothing else in
  the case's folder changed. That the temporary folder is empty again. And that git's own upkeep was not started.
- **W4** holds of a script of the words what N3 holds of a script of brief 2, and what N6 and N9 hold too.
- **W5** is the gate's own count, and it asks git nothing. It counted 216 lines of `words.jsonl`, 74 cases of
  `gather` and 75 payloads. It was wrong once itself: see "What the build changed after it began".
- **W7** is the twelve stores at three nodes of the gate's own, with no gathered file. The first has the stores and
  no blob folder. The second has no store, and is given the first's rows and the folder `pack` filled. The third is
  given the rows and no folder. Each has 12,158 lines, the rows that can be signed without the gathered files, and
  none has a finding. 85,115 things are held.

N11's two bars each gained the new step's 4 s, as part 5 of the brief set before the build: 114 s and 24 s. It read
67.8 s and 71.8 s for the first round, and 12.8 s and 13.5 s for a start with nothing to sign.

## Planted faults

The node's list has 373 faults: brief 2's 225, and 148 of this build. Of the 148, 119 are for the 76 parts of the
brief's table and 29 for other parts. 100 are in the program and 48 in the module. Each is one edit of one file,
built into a copy of the workspace and read by the gate. A fault in the program is read by W2, W3, W5 and W6. A
fault in the module is read by N3, N5 to N10 and W2 to W6. The twelve stores, N4 and W7, are asked only where those
are all green.

**The run that counts** was made on the tree of commit `a208e84a`, unpacked beside the repository, with the list in
three parts side by side. All 373 turned a test red, and none failed to build. The parts printed
`124 plants: 124 caught, 0 missed`, `125 plants: 125 caught, 0 missed` and `124 plants: 124 caught, 0 missed`, each
with `0 that do not build, 0 that end the gate another way`. No plant came to the twelve stores.

**The run before it**, on the tree of `61e240f3`, caught 372 of 373. It missed `the_callers_git_dir_stays`, which
left the caller's `GIT_DIR` in the environment of the program's git, alone. No case can show that. Every call but
`init` names its repository with `--git-dir`, and `init` is given the folder, which stands over the variable in git
2.43.0. Tried by hand: the repository is made where the program says, and the caller's is untouched. So the plant
changed nothing the program does, and it was the list that was at fault: its header says no plant is such a change.
The plant in its place leaves `GIT_WORK_TREE` in. Git then makes no repository to fetch into, and the case of the
caller's repository is red. `a208e84a` differs from `61e240f3` in that one plant, the header above it and a
paragraph of the brief. That `GIT_DIR` itself is taken out is now held by nothing, and the last part says so.

**No catch of the passes made during the build is relied on, and one of them misled.** They were made to find
missing cases, on trees that were not committed, and partly with the program's own output standing in for pins. Of
the 140 faults the list then had, 131 were counted caught and 9 missed. Each of the 9 got a case or a change to a
script, and each is caught in both runs above. A miss there was a true miss. A catch was not always one: the passes
were made before the race in git's own upkeep was found, and the race turns a case red whatever is planted. 60
lines of a caught fault were kept from them. 7 have `sixty_commits_and_one_the_source_lacks: the temporary folder
is not empty after the command` beside the red the fault itself had made, and each of the 7 is a fault in the
module, which cannot change what the program does. `the_callers_git_dir_stays` was counted caught there. What had
turned red for it was never printed, because that pass stopped early at a hold of its own. The program was then as
it is now but for the mend of the upkeep, so the race is the likely cause.

**Shown for the first time on a committed tree.** `a_records_file_under_any_name` and `a_list_read_line_by_line`,
the two faults in the module that the first pass missed: each is caught by W4 and W5, through the script that was
changed for it. And `gits_own_upkeep_is_left_on`, which takes the mend of git's upkeep out: in the second run W3 has
46 things wrong of 1,414, the first of them "git's own upkeep of a repository was started", and W6 has 1.

**The two runs, plant by plant.** 372 faults are in both. For 371 the line is the same in both, once the number of
the work folder and of a process are taken out: the same tests red, with the same counts, and the same words for the
first thing wrong as far as a line gives them. The one that differs is `gits_own_upkeep_is_left_on`: W3 had 55
things wrong the first time and 46 the second. What that fault leaves on is a race, so its count moves. It was red
both times.

The commit that holds these results adds the statement, its four run files and words. No line of the program, the
module, the gate, the referee, the cases or the pins differs from `a208e84a`, and the planted faults were not run
again on it.

The header of `rust/node/plants/src/words.rs` names the kinds of fault that were thought of and left out, each with
why no case can show it. Brief 1's 258 were run on its own workspace, as changed: 258 caught.

## First measurements

Each bar was written in the brief before the run.

| | what was read | estimate | bar | read |
|---|---|---|---|---|
| G1 | `gather` over the twelve stores, from the three public repositories | 802 of 802, in 16 s | all 802, each with its digest | 802 of 802, each hashed by the harness, in 14 s: met |
| G2 | a node with the twelve stores at `self` and that folder: lines signed in the first round, and in the next | every line, then none | every line, then none | 15,652 of 15,652, then 0: met |
| G3 | the first round of G2, the median of five processes, each alone with a new file | 100 s | 145 s | 103.1 s, of 97.6, 101.3, 109.9, 105.8 and 103.1: met |
| G4 | the rows of G2 at a second node of the same owner, joined by pairing on loopback | all, about 1,100 s after it joined | all within 2,400 s of its first row | all 15,652 held and concluded 1,072.3 s after the first: met |
| G5 | `words.jsonl` at that second node, which has no store and is given the same folder, 120 s after G4's last row | a line for each row, each with every file held, and the first node's findings | the same | 15,652 lines, the same bytes as the first node's file: met |
| G6 | one writing of `words.jsonl` at a node that holds every row and every file, the median of five processes | 2 s | 4 s | 1.3 s, of 1.2, 1.3, 1.4, 1.3 and 1.2: met |

**G1.** The harness counts what the stores want without the program, by `refs` of `format/study.py`: 802 files. It
runs `gather` over all twelve stores with the three sources, each given as its address at github.com, and then
hashes every file in the folder itself. The folder had none of the 802 before, and `gather` printed
`802 wanted: 0 already there, 0 copied, 802 fetched, 0 missing`. The 14 s is the network's and has no bar. A first
run the same day, with the program as it was before the mend of git's upkeep, took 16 s and fetched the same 802.
`pack` then took 1 s: `17950 records and 623 files of 12 stores: 18573 written, 0 already there`.

**G2.** It was read at two kinds of node. The gate's node is made as the gate makes one for the cost, with a key
made from fixed bytes and its store in a new file: each of the five processes of G3 counted 15,652 rows signed and
no line not held, and each next round signed none.
The harness's node is a process of the program, claimed by an owner: its first round that signed was reported
192 s after the claim with 15,652 lines signed, and its next round signed none. Its report gives its own key 15,652
rows, all concluded. The 192 s is counted from the claim, at a whole node that had just started. It is no reading
of G3.

**G3 and G6** are the gate's, by the protocol of brief 2's F3 and F4: a new file for each run, and each timed part a
process of its own. G6 times the text of `words.jsonl` and its writing as the module writes it, on the file a G3
run left. The round after, which signs nothing, took 21.0 s, the median of five: it has no bar in this brief. Brief
2's F4 is that round with 12,158 rows and no folder, 12.8 s and 13.5 s.

**G4.** The second node's report first gave the first node's key a row 3.5 s after the join. The rows then came in
three stretches, as in the trial:

| seconds after the first row | rows held at the second node |
|---|---|
| 11.5 | 743 |
| 99.6 | 4,680 |
| 212.7 | 11,527 |
| 536.4 | 12,073 |
| 569.4 | 13,191 |
| 1,012.3 | 13,471 |
| 1,072.3 | 15,652 |

Two waits separate them: one of between 309 s and 324 s, and one of between 428 s and 443 s. The harness looks
every half second, and prints a count that has changed once 15 s have passed since its last line, so the end of a
stretch is known to 15 s. The trial read 1,099 s from the join for 15,650 rows. The rows move by CIRISEdge's
replication into CIRISPersist's store. What part of the time is whose was not measured here. CIRISEdge #1224 asks
about the waits.

**G5.** The second node has no store, so it holds no record but through the folder, which is the one the first
node reads: both configurations name it. Its file is the first node's byte for byte, so every line has the first
node's findings: none. Its store file, read once it had stopped, holds 15,652 study rows of the first node's key,
all at `self`.

## The referee and its pins

The referee of brief 2 grew, by a fresh author. It was given the brief, `PINS_SHAPE.md`, the scripts, the cases, the
sources' description and the stores, and a list of what not to open: `rust/node/words`, `module`, `gate`, `plants`
and `links`, the three scripts `harness/pin_words.py`, `pin_node.py` and `words_node.py`, and the trial's own git
plan. The other builder wrote the program, the module's fourth file, the gate and the planted faults, and opened
none of the referee's source or test files. It did read two lines of the referee's `README.md`.

The referee wrote its pins twice. The first time for 136 cases and the scripts as they then were. Its author
reported 21 places where the brief left it a reading to take. Seventeen agreed with the program. Nine of those were
then written into `PINS_SHAPE.md`, and the pins got a case for each. One reading was settled the other way, and the
brief changed for it: 4.2, a source is never the name of a remote. Three stay weak: sources the referee did not
make, with the settings of a caller's that it does not follow; an empty text for the blob folder; and an entry of a
script given in a longer encoding. The referee's `README.md` has them, with what else its model does not follow.

The second time for 157 cases and two changed scripts. By its author's report: its model changed in three things,
the reading settled the other way among them; all 136 earlier pins came out value for value; 17 pinned values of
the script "held where" differ, all from the one new row; and no pinned value of "a list that cannot be read"
moved. Seven runs in seven temporary folders gave the same bytes. Brief 2's pins came out byte for byte. Its 80
tests pass, and clippy gives no warning.

Three inputs changed after that report: a sentence of `PINS_SHAPE.md` on the gate's trap, one `covers` line and one
script's account of itself. The referee's program was run again for them, by the other builder. `cases.json` and
`program.pins.json` came out byte for byte as its author had written them, and three sums of `pins.sha256` differ.

**What its author saw of the other side.** By its own account: it never ran `study-words`, opened no file on the
list above, and read no output of the program or of this brief's gate. With one exception. At 04:10 UTC it listed
the machine's processes by their command lines, and the list held the command line of the other builder's shell.
From it the author read the names of two planted faults and what they cover, two lines of the program's `git.rs`
with what each fault puts in their place, and a comment on git's upkeep. Its newest source file was written at
04:02 and its pins at 04:03, which the files' own times bear out, and nothing was asked of it after. It also saw,
by commands that were not narrow enough: the names of changed files, the names in the trial's folder, the names of
built programs, what changed in the workspace's `Cargo.toml` and lock, and one line of `NODE_RESULTS.md`. It read
`WORDS_FOLLOWUPS.md` once, which was on neither list.

Its own words on what is weak in the pins: the account of each case that holds one of its earlier readings was
written after its first report, "so their agreement is not two readings made apart".

## What the build changed after it began

The brief was written before any code. The build found it must differ in these places, and each is in `WORDS.md`
in its place. The brief as it stood before the build is at this repository's commit `2072422e`.

- **4.2, a source.** "Whatever git takes as a repository" was too wide: a remote's name is one. WHERE is an address
  or a path, and never the name of a remote. The program's git works in a repository of its own, where a remote of
  the caller's could not be meant.
- **4.4, the caller's environment.** Five things are changed in it, where the brief had three. `GIT_GLOB_PATHSPECS`
  and `GIT_ICASE_PATHSPECS` are taken out: with either set, git 2.43.0 stops at `ls-tree`, and every place would
  be `path`. And every call is given `-c maintenance.auto=false -c gc.auto=0`: the next part says why.
- **4.4, the remote** is set by `git config remote.origin.url WHERE`, so that a WHERE that begins with `-` is a
  value and no option.
- **4.6, `not_a_folder`.** A link at BLOBS is followed, and a link that points at nothing has nothing there.
- **4.6, step 5.** Git is started wherever a wanted digest comes to step 5 of 4.3, whatever the form of its places:
  one that git is then not asked about among them.
- **4.6, step 6.** The folder git works in is made before BLOBS. Made after, as the first build did, a command
  could be refused and leave an empty blob folder behind. The files are written in the order of 4.3, and the lines
  are printed last. What a `cannot_read` at this step leaves is now said: the files before it stay, none later is
  written, nothing is left under another name, and nothing is printed.
- **4.8 and W5, an entry of another form.** The door of CIRISPersist `v63.4.2` takes no row whose `evidence_refs`
  has an entry that is not `[-16, 32 bytes]`. It was tried with eleven forms, and `PINS_SHAPE.md` has each with
  what was answered. So no script can have such a row, and the gate hands the module's one function that reads a
  payload's entries such payloads itself.
- **4.9, the cases.** A `put` of an `edit` may have `"home": true`. A case's environment has `TMPDIR` at a new and
  empty folder, which the gate holds empty after the command. One case's blob folder is under a file. And
  `GIT_CONFIG_GLOBAL` is at a file of the gate's: its trap.

**Git's own upkeep.** The gate's W3 turned red on a busy machine, on a case it had been green on: after a case of
sixty commits, "the temporary folder is not empty after the command". The same line stands in the planted faults'
passes of half an hour before, beside the red each plant had made, and it was not taken up there. Run alone twelve
times, the case left the folder git works in behind seven times, and in one of those the folder came back after the
program had removed it. A trace of git showed why. After each fetch git runs `maintenance run --auto`. In a
repository that takes only part of a source every fetch leaves a pack, and at the fifty-first git starts
`gc --auto`, which goes into the background. The program ended and removed its folder while that was still
writing. The twelve stores need fifteen fetches in all today, counted from git's own trace, so G1 never came to it.
A store can: where a call for fifty commits fails, the program asks each of them alone, and the case is a store
with sixty commits of which the source lacks one.

The program now turns the upkeep off for every call, in a way that stands over a setting of the caller's. The gate
gives every case a file of settings that names a folder of hooks, with the one hook git runs before its upkeep, and
that has the upkeep start at a repository's second pack. The hook leaves a mark, and the gate holds that no command
leaves it. With the trap and without the mend, 39 of the 157 cases started the upkeep. With the mend none does. A
planted fault takes the mend out, and the trap catches it.

**In the pins' inputs**, after the referee had written its first pins: 21 cases were added and two scripts changed
by a call each. Eight of the cases and both changes are for the nine planted faults that the first pass missed. The
other thirteen cases hold the readings the referee's author had named: the nine as it had read them, and the one
that was settled the other way. Three `covers` lines were wrong, and the referee's author named each.

**In the gate.** Its own count of `gather` was wrong for a caller's `GIT_CONFIG_COUNT` that git cannot read: it
counted the file as fetched, where git then makes no repository to fetch into and no place gives an object. A new
case showed it, the program was right, and the gate's count was mended. `gate --measure` is new: it takes G3 and
G6, and reads G2 at the gate's node.

**In the planted faults.** Four plants of briefs 1 and 2 were written again, because this build changed the text
they edit in `rust/study/src/store.rs`. The plants program no longer builds the referee. One plant of this build was
replaced after the first run on a committed tree: "Planted faults" above says which and why, and part 5 of the
brief has a paragraph on it.

## The statement

The build's result is a Study record too, as choice 17 has it: `study.words_gathered_and_checked`, in
`fields/method/study/store/`, a fact with strength `measured`. Its grounds are the gate's lines, the lines of both
runs of the planted faults and the lines of G1 to G6, each kept in the store's `runs/` under its digest. It rests
on brief 2's statement as mended, `study.rows_under_their_record`, and on brief 1's, `study.rows_in_rust`. It says
when it is wrong.

Adding it changes the twelfth store by one record, one row and four listed files. The numbers above are of the
stores before it. With it in the store, the three tests pass and brief 1's gate printed
`389 tests: 389 green, 0 red`. The node's gate was run twice more and printed `18 tests: 18 green, 0 red, 0 skipped`
both times, with every line the same but the cost's. Against the lines above, four lines differ by the one record.
N4 signs 12,159 rows and holds back 3,494. N5 and N6 hold a few things more. W7 has 12,159 lines at each of its
three nodes, none with a finding, and its `pack` writes 17,951 records and 627 files. N11 read F3 71.7 s and
69.6 s, and F4 13.8 s and 13.0 s. G1 to G6 and the planted faults were not run again.

It is not in `harness/studies.json` and not on the page. Whether it goes there, with the three before it, is the
research lead's.

## Asked of other repositories

Nothing was posted during the build. One comment was posted after it.

- **CIRISEdge #1224** sets out the trial's eighteen minutes, and asks whether that is what is meant for a first
  catch-up between two nodes of one owner. G4 is a second reading of the same thing, with no build beside it: 15,652
  rows at `self`, 1,072 s from the first row to the last, in three stretches with waits of 309 s to 324 s and of
  428 s to 443 s between them. The issue named as weak that it was one run, with other work on the machine.
  **Posted after the build:** on 2026-12-24, by the research lead's word, G4's reading went there as a comment. For
  it the times were counted again from the second node's own store file, as the trial's were: no row was first held
  for 322 s, and then for 443 s. [`WORDS_FOLLOWUPS.md`](WORDS_FOLLOWUPS.md) has the comment as posted, and what was
  read before it.
- **CIRISPersist #1365**, "The bytes": this build is the way round that its comment of 2026-12-24 describes, and it
  ends when the store serves the bytes a study row names. A node now says which rows' bytes it lacks, in
  `words.jsonl`, and in `wanted.jsonl` since brief 2.
- **The question for CIRISServer**, whether a module's own key may place a row at a private room, belongs to the
  next brief. **Posted after the build:** on 2026-12-24, by the research lead's word, as CIRISServer #1107.
  [`WORDS_FOLLOWUPS.md`](WORDS_FOLLOWUPS.md) has it as posted, and the answers that CIRISEdge #1224 and CIRISServer
  #678 and #1105 had that day.

## What waits for the research lead

- **The push** no longer waits. The build is three commits: `61e240f3`, `a208e84a` and the one with these results,
  `e840ce8c`. They were pushed to the branch on 2026-12-24, on the research lead's word, and `main` was moved to
  the last of them.
- **The brief's twenty choices**, taken for the build as they were written.
- **What the build chose where the brief was silent.** A source is never a remote's name. Git's upkeep is turned
  off, over a setting of the caller's. A `GIT_CONFIG_COUNT` that git cannot read is no refusal: every place of that
  source is `commit`. A git that starts and does not answer `--version` well is `no_git`. `pack` counts the stores
  as they are given, so one given twice counts twice. An empty text for a store, or for the blob folder, is the
  folder the command is run in: no case holds either, and for the blob folder the referee makes no pin.
- **The 802 files** no longer wait. They are other repositories' own, and none was committed in the build. Whether
  a copy is kept, and under what credit, was choice 2. On 2026-12-24 the research lead decided that one is: it is in
  [`gathered/`](../../gathered), with a list of where each file came from and a line in `CREDITS.md`. The `LICENSE`
  file of each of the three repositories was read that day. Each is the GNU Affero General Public License,
  version 3, as this repository's is. [`gathered/README.md`](../../gathered/README.md) says what was looked for in
  the files and what is weak.
- **A store at `federation`.** No store of this repository is placed there, and no node of this build could reach
  the mesh.
- **The page and the root documents.** The four statements of the field Method are not in `studies.json`. No line
  of `CLAUDE.md`, `README.md` or `CREDITS.md` says this build exists.
- **From before:** brief 2's nineteen choices and its mend's; what a node should do with a record that has left its
  store; the 98 links of CIRISHolon's own that count against a statement with no decision on record.

## What is not claimed

- **The words do not move on the mesh.** A second node held every row by replication, and every record only because
  its configuration named the first node's folder, on the same machine. Nothing here sends a record's bytes from
  one node to another.
- **Nothing left one machine.** Two processes on loopback, with the network shut out. No second machine, no relay,
  no node of the real mesh, and no key in hardware. G1 alone used the network, to read three public repositories.
- **The gate's sources are not GitHub.** They are small repositories the gate makes from a description, asked by
  path. Only G1 asked a real host, over HTTPS: three runs in all, two of them with the program as it is committed.
  No source that needs a login was tried, and none that hangs: the program sets no limit of time on a fetch.
- **One git.** Everything was run with git 2.43.0. The two settings that keep its upkeep off, and the two variables
  taken out of the caller's environment, were found by running that version.
- **The check is of a record alone.** It is brief 1's crate on the one record, and it does not find what a record
  breaks beside another. On today's stores it found nothing, so that it finds anything is shown by scripts only.
- **`words.jsonl` is a node's own report.** No route serves it and nothing signs it. Another node cannot tell who
  said it.
- **That a file is read and hashed once in a writing** is how the module is written, and no test holds it.
- **The referee is not independent of the brief.** It and the program were written from the same words, and both
  take a store's lines from brief 1's crate. A wrong reading that both took from the brief is green. Where the
  brief was silent the cases now speak, and most of those were written after the referee's author had said how it
  read them. And its author saw two lines of the program, after its last file was written.
- **The cases are not every input.** Nine places were held by nothing until a planted fault showed it. The faults
  are single edits, written by the author of the program. Three readings have no case: an empty blob folder's name,
  a source given as a path that does not begin at the root, and a git that starts and answers badly.
- **That `GIT_DIR` itself is taken out of the caller's environment** is held by no case, and none can hold it: the
  program names its repository on every call. What the cases hold is that the variables beside it are taken out.
- **The planted faults were trusted too early once.** The passes made during the build ran while a race could turn
  a case red whatever was planted. Only the two runs on committed trees are relied on. That every fault of the list
  is one a case can show is the claim of its author, and one of 148 was not.
- **What a killed command leaves.** A command stopped by a signal leaves the folder git works in. An empty `TMPDIR`
  works in the folder the command is run in.
- **The cost is one machine's**, shared, with its load not measured. G4's time is CIRISEdge's, read once here and
  once in the trial.
- **One system, one maker's model.** Everything was run on Linux. The program, the module, the gate, the cases and
  the planted faults were written in one session, and the referee in another that was given the brief and never the
  program. No reader from another maker has read any of it, and no person has yet.
- **Nothing about what a row means.** `ciris/study/0` is not frozen, and the four names for rows are provisional. A
  score of +1 says the checks held. It never says the claim is true.
