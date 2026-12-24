# Results of brief 2: a store's rows, signed on a node

2026-12-23. The brief is [`NODE.md`](NODE.md). Run in build mode, as CIRISHolon's `BUILD_MODE.md` sets it out.

It was built on CIRISServer's commit `d3c60c8d`, and moved the same day to the tag `v0.7.7`, which came while the
build ran. Every number is of the commit unless it is said to be of the tag. The part "On the tag `v0.7.7`" says what
the tag gave.

**Found after the build, on 2026-12-23: a row's `sub` is wrong.** CIRISConstitution's table of a study row's payload
(CC 2.6.1.4) says "The CWT sub is the record's id as text". The brief read the entry, which does not say it, and
missed the table. So every row the module signed has the signer as `sub`, and a row's id is taken over `sub`. No
such row left a test machine. The part "Found after the build" says what this touches.

**Mended the same day.** The part "The mend of a row's `sub`" says what changed and what was run again. Its numbers
are of the mended build. Every other part is as it was written for the build before the mend, whose rows have the
signer as `sub`.

## The finding

The crate `ciris-study-node` is a module of CIRISServer. A node started with it signs a store's rows as CEG statements
with its own key, through its own door. On loopback, a second node of the same owner then received them by the nodes'
own replication, and a stranger's node received only what was placed in the commons.

- **Two real nodes of one owner.** Two processes of the program, in a network namespace with no way out. The first,
  once an owner had claimed it, signed all 119 rows of the store `agreement/ratchet` at `self` within 12 s. The second
  was joined to the same owner by the server's pairing, "add a device". In three runs it held and concluded all 119
  after 3.5 s, 24.0 s and 24.5 s, and what it read of them was the first node's own read, line for line. The bar was
  120 s.
- **A stranger's node.** A node of another owner held and concluded every row of a store placed at `federation`, 3 of
  3, about 26 s after the two were linked. After 300 s it held none of the 3 rows of a store at `self`. Both counts
  were read from the module's files and again from the node's store file.
- **One way of joining a node moved nothing.** Joined by `POST /v1/setup/claim-remote` and not by pairing, the second
  node held none of the 119 rows after 300 s. The first node's own words for it: the owner binding is "held, not
  seated", and waits for the second node's voice.
- **The gate.** Eleven tests, green on two runs, every line the same across the two but the cost's. 41 scripts with
  607 calls are held to pins that a referee wrote, and the referee's author had the brief and never the module. Given
  this repository's twelve stores, a node signs 12,155 of their 15,649 rows and holds back 3,494: 2,662 that lack a
  file and 832 that cite a row held back. Run again, it signs none.
- **Planted faults.** 219 of 219 turned a test red. The first full run caught 211: six scripts were added, and two of
  the faults were found to be changes that no script can show.
- **The cost.** In four runs of the gate, the first round over the twelve stores took 71.8 s to 96.6 s, where 55 s
  was estimated and the bar was 110 s. A start with nothing to sign took 13.0 s to 17.4 s, where 10 s was estimated
  and the bar was 20 s. Both estimates were too low. The node's file for the 12,155 rows is 74.6 MB, where 72 MB was
  estimated.

- **On the release.** The module now names CIRISServer's tag `v0.7.7`. No source file differs from the commit built
  on. The gate printed the same lines, twice. Pairing moved all 119 rows again, a stranger's node got the 3 rows at
  `federation` and none at `self`, `claim-remote` moved none in 300 s, and all 219 planted faults turned a test red.

A record's words do not move. A second node gets the row, and not the record the row is about. That is brief 3.

## What was run

On one machine: Linux x86-64, 4 cores, 15 GB of memory, Rust 1.97.0, Python 3.13.18. CIRISServer's branch
`next/0.7.7` at `d3c60c8d`, which names CIRISPersist `9832cee6`, CIRISEdge `d6e1587c` and CIRISVerify `v26.1.0`. The
lock holds 822 packages. The 35 cases the referee's read is held to are a copy from CIRISKernel `54c3d513`, its 0.9.0.

| command | what it printed last |
|---|---|
| `python3 -B harness/pin_node.py` | `41 scripts, 607 calls, 8 keys, 265 files in stores/` |
| `referee pins`, the program of `rust/node/referee` | `41 scripts, 607 calls, 229 rows signed`, and the SHA-256 of `cases.json` and of `pins.sha256` |
| `cargo fmt --check` and `cargo clippy --release --all-targets --locked --offline` for the five packages, in `rust/node/` | nothing: no difference and no warning |
| `gate --root . --referee REFEREE`, twice | `11 tests: 11 green, 0 red, 0 skipped` |
| `plants`, its list in three parts, each part with a copy of its own | `73 plants: 73 caught, 0 missed, 0 that do not build, 0 that end the gate another way`, three times |
| `python3 -I harness/links_node.py --program PROGRAM --owner OWNER` | F5, F1 and F2, each with `met` |
| the same, with `--only F1 --join claim-remote` | `F1 MISSED: after 300 s node b's report gives node a's key 0 rows, 0 concluded, of 119 and 119` |
| `gate --cost first FILE HOME`, once, for the size of the file | a file of 74,571,776 bytes |
| with this build's statement in the Method store: `rust/target/release/gate`, the gate of brief 1, twice | `389 tests: 389 green, 0 red` |
| the same tree: `gate --root . --referee REFEREE`, twice | `11 tests: 11 green, 0 red, 0 skipped` |
| the same tree: `python3 format/test.py`, `python3 harness/test_store.py`, `harness/.venv/bin/python harness/test.py` | `everything passed`, three times: 64, 23 and 270 checks |
| with the tag `v0.7.7` named: `cargo build --release --locked --offline` | `Finished`, after 24 minutes |
| at the tag: `gate --root . --referee REFEREE`, twice | `11 tests: 11 green, 0 red, 0 skipped` |
| at the tag: `python3 -I harness/links_node.py --program PROGRAM --owner OWNER` | F5, F1 and F2, each with `met` |
| at the tag: the same, with `--only F1 --join claim-remote` | `F1 MISSED: after 300 s node b's report gives node a's key 0 rows, 0 concluded, of 119 and 119` |
| at the tag: `plants`, its list in three parts | `73 plants: 73 caught, 0 missed, 0 that do not build, 0 that end the gate another way`, three times |
| at the tag: `cargo fmt --check` and `cargo clippy --release --all-targets --locked --offline` | nothing: no difference and no warning |
| at the tag: the three tests | `everything passed`, three times: 64, 23 and 270 checks |

The runs are in the order they were made. The gate takes eleven to thirteen minutes, most of it the cost. The planted
faults took 33 to 35 minutes in three parts side by side.

To run it again, in `rust/node/`, with Rust 1.97.0, `pkg-config`, and the system's OpenSSL, SQLite and libudev with
their headers (on Ubuntu, as here: `libssl-dev`, `libsqlite3-dev`, `libudev-dev`):

```
cargo build --release --locked
target/release/gate
target/release/plants
python3 -I ../../harness/links_node.py --program target/release/ciris-study-node --owner target/release/owner
```

The first build fetches CIRISServer and what it stands on: 1.9 GB here, and a folder of 3.9 GB once built. The
planted faults build a copy without optimisation, 5.4 GB to 5.9 GB more, and that build took 9.7 GB of memory at its
highest. The gate's N2 runs `cargo test` on the
referee. The last command needs Linux, Python 3.12 or later and the right to make a network namespace: it was run as
root.

## The gate

One program, `rust/node/gate`. Its nodes are engines in memory with keys made from fixed bytes, each with an owner and
an owner binding, joined to nothing. The door, the store and the Kernel's check under them are CIRISPersist's own.

| test | what it printed, first run | green when |
|---|---|---|
| N1 the pins are the referee's | `cases.json and pins.sha256 byte for byte; 268 files summed` | the referee, run again, writes the committed pins |
| N2 the referee against what it does not compute | `44 tests of the referee's passed` | its CBOR is RFC 8949's, nine row ids are the trial's, and its read gives the Kernel's 35 cases |
| N3 the scripts | `41 scripts, 607 calls, 181 rows signed by the module, 4366 things held` | after every call the rows signed, the three files, each read and each route's answer are the pinned bytes |
| N4 the stores | `12 stores, 12155 rows signed, 3494 lines that lack a file or a cited row` | for each store the lists are the ones the gate takes itself from the store's files, and a second round signs nothing |
| N5 the gate's own count | `61842 things held, 60776 of them of the stores` | read with a CBOR reader of the gate's own: every payload's members, every digest's bytes, every cited row signed before |
| N6 concluded | `49696 things held, 48620 of them of the stores; 10 times a row was not concluded` | an entry says concluded exactly where the store does |
| N7 a second node | `15 things held` | the same owner's node holds and concludes every row at `self`; a stranger's holds none of them, and every row at `federation` |
| N8 the commons | `714 things held` | a row at `self` is answered byte for byte as an id that was never signed |
| N9 refusals | `26 codes and words, 454 things held` | each refusal of the brief but `study_held` is given by a script, and leaves what the brief says |
| N10 the adapter | `32 rows signed by the lifecycle's one round, 32 records served through the router` | with a context made by hand, the adapter's routers answer each route with no socket, and its lifecycle makes one round and stops when told |
| N11 the cost | `F3 77.3 s (the bar is 110 s), F4 13.8 s (the bar is 20 s): the medians of 5 processes` | part 6 of the brief |

The second run printed the same lines, and for N11 `F3 75.7 s` and `F4 13.0 s`.

With this build's statement in the Method store the stores hold one row more, and the node signs it. Two more runs
printed `12 stores, 12156 rows signed, 3494 lines that lack a file or a cited row` for N4, `61847 things held, 60781 of
them of the stores` for N5 and `49700 things held, 48624 of them of the stores; 10 times a row was not concluded` for
N6. Their other lines were the lines above, but N11's: `F3 96.6 s` and `F4 17.4 s`, then `F3 71.8 s` and `F4 13.0 s`.

Of the 607 calls, 179 ask a route, 165 make a round, 101 start the module, 51 ask the read, 48 sign a row by hand,
43 edit a store, 14 bring what is held up to date, 5 carry what one node holds to another, and 1 puts a signed row
through a door again. The referee counts 229 rows signed: the module's 181 and those 48.

N7 carries rows from one engine to another by hand. It holds what a node does with rows it receives, and nothing about
how they travel. That is F1 and F2, below.

## Planted faults

219 faults, each an edit of the module's text that matches exactly once. Each is built without optimisation into a
copy of the workspace and read by the scripts' tests: the gate without N1, N2, N4 and N11. Where those are green it is
read by the stores' tests too.

| part of the brief | parts | plants |
|---|---|---|
| 4.2 a row's payload | 19 | 24 |
| 4.3 the configuration | 13 | 19 |
| 4.4 a round and a pass | 32 | 49 |
| 4.5 the bytes a digest names | 6 | 9 |
| 4.6 what is held, and the two views | 19 | 27 |
| 4.7 the read | 4 | 4 |
| 4.8 the routes | 26 | 41 |
| 4.9 the files written | 29 | 33 |
| twelve parts the table does not name | | 13 |

216 of the 219 turned N3 red, the scripts' pins. The other three turned red a test of the gate's own and no pin: two
plants of the interval turned N5, and one of the adapter turned N10. 64 turned more than one test red. The stores'
test, N4, was asked of none, since the scripts' tests were red for every plant.

**The first full run missed 8 of 219.** It was made with 34 scripts. Six of the 8 were places no script reached, and a
script was added for each: the order of a head's digests, a line that lacks a file and also cites a line with no row,
an entry of `also.json` that is no text, a second blob folder, a file a store stops serving, and a refresh before a
round. The referee had each as the module did, with no change to it, and the pins of the 34 scripts were byte for byte
as before. The other two were changes no script can show: an entry kept when its row is no longer listed, since no door
of the pinned store drops a study row, and an error of `row_concluded` taken as true, since the store never answers
false in a script. The first was taken from the list, the second was made a change a script can show, and a plant
was added for another part, so the list is still 219. While the plants were written the gate gained one check of its
own for one of them: N5 holds the interval the module takes from a configuration. A second full run, with 40 scripts,
caught 219 of 219. The last, with 41 scripts and the tree as it is committed but for this build's statement,
caught 219 of 219 again, and its lines are kept beside the statement.

Ten changes that no script can show are listed in part 5 of the brief, each with why. No plant is made for them.

## First measurements

Every bar was written in the brief before the run.

| | what | estimate | bar | read | |
|---|---|---|---|---|---|
| F1 | rows signed at `self`, held and concluded at a second node of the same owner | all 119 | all 119 within 120 s of the second node being joined | joined by pairing: all 119 after 3.5 s, 24.0 s and 24.5 s. Joined by `claim-remote`: none after 240 s and after 300 s | met by one way of joining, missed by the other |
| F2 | the same to a node of another owner | every row at `federation`, none at `self` | none at `self` after 300 s, every row at `federation` within 120 s | 3 of 3 at `federation` after 25.5 s, 26.0 s and 26.0 s; 0 of 3 at `self` after 300 s twice, and after 150 s in the first run | met |
| F3 | the first round over the twelve stores, one node, its store in one file | 55 s | 110 s | 77.3 s, 75.7 s, 96.6 s and 71.8 s | met, and the estimate was too low |
| F4 | a start on that file with nothing to sign | 10 s | 20 s | 13.8 s, 13.0 s, 17.4 s and 13.0 s | met, and the estimate was too low |
| F5 | the program starts a node in a new home and answers `status` | it does | within 60 s | 0.5 s, 0.5 s and 1.8 s | met |

**How F1, F2 and F5 were run.** `harness/links_node.py` first moves itself into a network namespace of its own, which
has the loopback interface and no other. It starts nothing unless that is so and an address outside answers as
unreachable. Every node is a process of the program `ciris-study-node` on `127.0.0.1`, in a new home, with none of the
caller's environment, and with `--bootstrap` naming the other node of the run, or `none`. So no node of a run can dial
anyone. An owner's key is made in a node's home by CIRISServer's own `identity create`, and the owner claims the node by
its own `claim`, with the node's code and the PIN from the node's file, as that repository's
`tests/claimed_node_restarts.rs` does. The program `owner` of `rust/node/links` is the server's own command line for
`identity create`, `claim` and `login`, and for nothing else. Every key is software, made for the run and thrown away
with its home.

**F1.** Node a is given the store at `self`, and a round every 5 s. Before it has an owner its round is refused
`study_no_owner`, which is choice 2. Once claimed, it signed the 119 rows within 12 s. Node b names no store.
It was joined by the pairing that CIRISServer's `tests/add_device_v62.rs` drives: node a's owner opens "add a device"
and gets a code, node b is given the code, and the owner confirms the request node a then holds. Node b's join ended
`seated`, with its node `bound` to the owner. The clock starts there. Node b writes its report every 5 s, so a reading
can be late by that much.

```
F1 node a, before it has an owner: the round is refused {"code": "study_no_owner", "words": ""}
F1 node a is claimed by an owner whose key is in its home
F1 node a signed the store within 12 s of the claim: 119 lines, 119 with a row, 0 not held, 0 that cite a line with no row; its report gives its own key 119 rows, 119 concluded
F1 node b's join ended 1.0 s after the owner's confirm: {"node_owner": "bound", "node_owner_reason_id": null, "seated_at_owner": true, "state": "seated"}
F1 node b is joined to node a's owner by add-device: the clock starts
F1      3.5 s: node b's report gives node a's key 119 rows, 119 concluded
F1 node a: /v1/mesh/node answers 200, with 1 routes, 1 in force
F1 node b: /v1/mesh/node answers 200, with 1 routes, 1 in force
F1 node b's own read gives node a's key 119 answers, and node a's gives it 119: the same lines
F1 node b's store file, read once node b had stopped, holds of node a's key's study rows: {"self": 119}
F1 every row node a signed at self is held and concluded at node b 3.5 s after node b was joined: 119 rows
F1 the bar was all of them within 120 s: met
```

Three readings were made by pairing: 24.0 s with other work on the machine, 24.5 s, and 3.5 s. The lines above are of
the third, which is kept beside the statement. In the first two, 115 and 110 of the rows were there at the first
reading, after 4.0 s and 4.5 s, and the rest came 20 s later. The second run's lines for it:

```
F1      4.5 s: node b's report gives node a's key 110 rows, 110 concluded
F1     24.5 s: node b's report gives node a's key 119 rows, 119 concluded
```

In the third all 119 were there at the first reading. Why the runs differ was not looked into.

**F1 by `claim-remote`.** This was the first way tried, and it missed twice: none of 119 after 240 s, and none after
300 s on the second run, whose lines these are:

```
F1 node a answered the claim of node b with 200; what it says is so or not: {"local_directory_updated": false}
F1 node b is joined to node a's owner by claim-remote: the clock starts
F1 node a: /v1/mesh/node answers 200, with 1 routes, 1 in force
F1 node b: /v1/mesh/node answers 200, with 1 routes, 1 in force
F1 MISSED: after 300 s node b's report gives node a's key 0 rows, 0 concluded, of 119 and 119
```

Node b's own log says it holds the owner binding "with both statements (owner's and node's)". Node a's log says of its
own copy, a row with another id: `owner binding held, not seated … reason=waits_on_node_voice`, then `claim-remote:
local owner-binding persist FAILED (non-fatal)`, then `added target RNS seed to net.bootstrap_peers (mesh-reachable next
boot) addr=127.0.0.1:4242`. Node b's mesh listened on port 24300. Neither log has a line about a row sent or
received, and that is no sign either way: the logs of a run in which every row arrives have none. The mesh link
between the two was in force throughout.

One difference does show in the logs. Joined by pairing, node a logs that the person's voice of a device occurrence
is written for node b, then `add-device: SEATED — the device is a live device of the person`, and node b logs
`add-device: this node is now the person's`. Joined by `claim-remote`, the only device occurrence in either log is the
one node a wrote when its owner claimed it, before node b was claimed. Whether that is why no row moves was not
tried.

Nothing was built round it, as the brief says: an issue for CIRISServer is drafted below, for the research lead.

**F2.** Node a2 is given two stores made for the gate, `door3/s1` at `federation` and `door3/s2` at `self`, three
statements each. Node c names no store. Each is claimed by an owner of its own. The clock starts when each node's
`/v1/mesh/node` shows a route in force. The brief said that how two strangers' nodes come to replicate had not been
read. They did with no more than that.

```
F2 node a and node c are each claimed by an owner of its own, whose key is in its home
F2 node a signed 3 rows at federation and 3 at self
F2 each node's mesh shows a route in force: the clock starts
F2      0.0 s: node c's read gives node a's key 0 of the records at federation and 0 of those at self; its report gives that key 0 rows, 0 concluded
F2     25.5 s: node c's read gives node a's key 3 of the records at federation and 0 of those at self; its report gives that key 3 rows, 3 concluded
F2     25.5 s: every row at federation is held and concluded at node c, with node a's own answers
F2 node c's route `records` gives node a's key, for statements: ["p.a", "p.b", "p.c"]
F2 node c's store file, read once node c had stopped, holds of node a's key's study rows: {"federation": 3}
F2 after 300 s node c's read gives node a's key 0 records at self, and its store file holds 0 rows of that key at any place but federation. The bar was none: met
F2 every row at federation was held and concluded at node c 25.5 s after the two were linked. The bar was 120 s: met
```

The last count is the one that matters most, so it was taken twice: from node c's `study/records.jsonl`, which the
module writes, and from the table `ceg_statements` of node c's store file, read by `sqlite3` once the node had stopped.
The second does not rest on the module's read.

F2 was read three times: 26.0 s, 26.0 s and 25.5 s for the rows at `federation`. The first run was made with other
work on the machine and waited 150 s for the rows at `self`, where the other two waited 300 s; its store files were
read by hand. The lines above are of the third run, which is kept beside the statement.

**F3 and F4** are the gate's N11: the median of five processes, each alone, each with a new file. Two runs of the
gate gave 77.3 s and 75.7 s for F3, and 13.8 s and 13.0 s for F4. Two more, with this build's statement in the
Method store, gave 96.6 s and 71.8 s, and 17.4 s and 13.0 s. The estimates were 55 s and 10 s. Where the time goes was
not measured. Nothing else of the session was running, and the machine is shared: one median of the four is a
quarter to a third above the others, and came within 13.4 s of F3's bar and 2.6 s of F4's. So N11 can turn red on a busy machine with no
fault in the module.

**The price.** One more process of the same kind left a file of 74,571,776 bytes for the 12,155 rows, with a
write-ahead file of 4,280,712 bytes beside it when the process ended. That is 6,135 bytes a row. The estimate was 72 MB.

**F5.**

```
F5 a node started in a new home with --bootstrap none answered /health after 1.8 s and /study/v1/status after 1.8 s: {"iss":"urn:ietf:params:oauth:ckt:sha-256:Sk8vS6XQcIRR3GzKQlB8mFh8d3nWSgpWaFAstcBw_Mg","rows":0,"spec":"ciris/study-node/0"}
F5 the bar was 60 s: met
```

## What the build changed after it began

The brief was first committed at `c168a899`, and mended twice before any code, the last time at `36b74451`.
`git diff 36b74451 -- design/briefs/NODE.md` shows every change the build made, and its part 4.13 names each. In short:

1. **The commons is three scopes**, `federation`, `species` and `biosphere`, and not one. Found by trying the node's
   door, as were what the door takes and refuses of a study row, and that a row of another type has its type in its id.
2. **Places where two builders could differ.** The referee's author, who had the brief and not the module, found
   them over four passes, and 4.13 lists each. The referee took one reading of each and marked it. The module had taken
   the same reading in every one that a script reached, and the brief now says each. Four marks are left, in places no
   script reaches, and the referee's `README.md` names them.
3. **One fault of the module's**, found by the referee's reading and by no script: a digest that two lines hold from
   two files was served from the first file only. The module was mended and a script added.
4. **Scripts.** 21 when the pins were first written, and 41 now: 13 added for those mends, 6 for the planted faults,
   and 1 for the author's last pass. No pin of an earlier script changed when a script was added.
5. **The gate gained one check for a plant**: N5 holds the interval the module takes from a configuration.
6. **A handed text.** The brief said the module refuses a handed text that is not a store's lines. The referee's
   author tried 56 such texts. The referee refused some and took others, the module did the same with every one, and
   the brief now says which.
7. **How the second node is joined.** The brief's F1 did not say. Two ways were tried, and they differ: see above.
8. **A sealed namespace.** Choice 17 said the nodes are started on loopback. The driver also shuts the network out,
   which the brief did not ask.
9. **Two things the brief's list of files did not have**: the driver `harness/links_node.py`, and the crate
   `rust/node/links`, 19 lines, for the owner's side of the measurements.
10. **CIRISServer tagged `v0.7.7` while the build ran.** The build stands on `d3c60c8d`. At 17:30 UTC on 2026-12-23
    the tag names `213aa37c`, three commits later: 7 files changed, none in its `src/`. It names CIRISPersist and
    CIRISEdge by tag. CIRISPersist's `v63.4.2` holds the same files as the commit built on. CIRISEdge's `v47.7.0`
    differs from the commit built on in five files: its manifest, its lock and three documents. The branch
    `next/0.7.7` is one commit past the tag, a workflow file. Choice 13 says the module stands on the branch until
    `v0.7.7` is released. So the module was moved to the tag in the commit after the build's, and everything was run
    again: the next part says what it gave.

## On the tag `v0.7.7`

The tag names `213aa37c`. The three manifests that named the commit now name the tag. The lock changed in three
lines, and still holds 822 packages: CIRISServer by `v0.7.7`, CIRISPersist by `v63.4.2` (`e43d5a78`) and CIRISEdge by
`v47.7.0` (`c1ba362c`), where each was named by a commit.

The trees were compared file by file, as cargo fetched them. CIRISPersist's two are the same. CIRISEdge's differ in
five files: its manifest, its lock, its change log and two documents. CIRISServer's differ in seven: its manifest, its
lock, a tool's manifest and lock, a workflow and two tests. No file under a `src/` differs. The build took 24 minutes:
the three crates were built again, and what stands on them.

| | at `d3c60c8d` | at `v0.7.7` |
|---|---|---|
| the gate, twice | 11 green | 11 green, every line the same as the last runs at the commit but N11's |
| N11: F3, the bar 110 s | 77.3 s, 75.7 s, 96.6 s, 71.8 s | 75.7 s and 77.9 s |
| N11: F4, the bar 20 s | 13.8 s, 13.0 s, 17.4 s, 13.0 s | 12.5 s and 12.6 s |
| F5 | 0.5 s, 0.5 s, 1.8 s | 0.5 s |
| F1 by pairing | all 119 after 24.0 s, 24.5 s, 3.5 s | all 119 after 3.5 s |
| F1 by `claim-remote` | none of 119 after 240 s, and after 300 s | none of 119 after 300 s |
| F2 | 3 of 3 at `federation` after 26.0 s, 26.0 s, 25.5 s; none at `self` | 3 of 3 after 25.5 s; none at `self` after 300 s |
| planted faults | 219 of 219 | 219 of 219, every line the same as at the commit but for one process number |

The first try of the planted faults at the tag built its three copies side by side, and the kernel stopped a compiler
in each for lack of memory: building one copy took 9.7 GB at its highest, read every 5 s, and the machine has 15 GB.
No plant had been read. They were started again one after another, each once the one before was past its build.

Each measurement was made once at the tag. With `claim-remote` node a's log has the same words as at the commit: it
holds the owner binding "not seated", for `waits_on_node_voice`.

The statement is not changed. It says what was read at the commit, and its three files are of the commit.

One program was changed with the move: `harness/links_node.py` now ends with 1 where a bar was missed. Before, it
ended with 0 whatever it found, and only its lines said so. Tried both ways: a run of F5 ended with 0, and a run of F1
by `claim-remote` with a limit of 20 s ended with 1. The kept run was made before the change, and the change touches
no line it prints.

## Found after the build: a row's `sub`

Found on 2026-12-23, while the originals were read again for the posts below.

- **What the Constitution says.** CC 2.6.1.4, "A study statement: the payload of a `study:statement` row", says of
  `author`: "The signer, under its own name. The CWT sub is the record's id as text." The tables of the other three
  families say the same. The lines are in `5134916d`, the commit that published the entry, and are unchanged on
  `rc24` at `38b1742`. The entry itself, CC 3.1.12, does not say what `sub` is, and CIRISConstitution's family model
  lists `subject_rule` for the four families as a gap.
- **What the brief did.** Its part 2 says "The entry does not say what a row's `sub` is", which is so. Choice 1 then
  made `sub` the signer, as CIRISPersist's producer of a content row does. The table was not read. That is this
  build's error.
- **What it touches.** The module gives `draft_row` the signer as `sub`, in one place. A row's id is the digest of
  `["CEG-row/2", type, family, sub, author, payload]`, so every row id the module made is another than a producer
  that follows the table would make. The referee was written from the same brief and makes the same ids, so the gate
  is green on it. This is the case named under "What is not claimed": a wrong reading that both took from the brief.
  The 41 scripts and the six fixed rows of the trial hold those ids.
- **What it does not touch.** The counts: which rows are signed, held back, concluded and read, and what reached a
  second node. The statement `study.rows_on_a_node` says nothing of `sub` and is left as it is.
- **What was tried.** In a copy outside the repository, the one argument was changed to the record's id and the
  gate's script `three` was run. CIRISPersist's door at `v63.4.2` took and seated all three rows, under other ids, and
  the read gave one head for each. So the door seats a study row with either `sub`.
- **No row was published.** Every row was signed in a home made for a test, on loopback, in a network namespace with
  no way out.
- **The mend** is the next part. When this part was written it was not made: it was to be the module's argument,
  the brief's choice 1 and part 4.2, the referee by its own author, new fixed rows and pins, and then the gate, the
  planted faults and the measurements again.

## The mend of a row's `sub`

Made on 2026-12-23, the day the fault was found. Every number in this part is of the mended build, on the tag
`v0.7.7`. The brief's part 4.14 lists each change to its words.

**What the originals say.** Two places in CIRISConstitution's grammar, read at `rc24` `38b1742`, each unchanged since
`5134916d`:

- CC 2.6.1.4, in each of the four tables and in the CDDL: "The CWT sub is the record's id as text."
- CC 2.6.1.1: "A `withdraws` or a `recants` carries the family id of its target and no `dimension`, and its `sub` is
  its target's. A `supersedes` is a row of its own family and carries its own."

The first is the fault found. The second was found while the first was mended, and the build had not read it. The
build took an ending row's record from the row it names, since CIRISPersist's draft of such a row holds no `record`. By the
grammar the record is the row's own `sub`. The entry says "Such a row acts within its own group only". Read so,
CIRISKernel's case "a recants of another record acts in its own group only" is a `recants` whose `sub` is not its
target's: its two rows have the records `r1` and `r2`.

**What the store does with a `sub`.** A twentieth probe was added to the trial, and the file was run at CIRISPersist
`v63.4.2`: 360 lines, the last 64 the probe's. Two runs of the probe alone printed the same 64. The door took every
row it was given, 32 of 32, each under the `sub` it was signed with. Seven of them have a `sub` the grammar does not
give them: a plain row under the signer's name, one under another record's id, one under an empty text and one under
a text of 130 bytes that is not its record; a `withdraws` under the signer's name; a `recants` under another record's
id; and a `supersedes` under the signer's name. One payload under two `subs` is two rows with two ids. So nothing in
the store holds a study row to its `sub`, and the module does it for what it reads.
`design/briefs/node_trial/vectors_sub.py` makes all 32 row ids again in Python with no CIRIS code, and the payload's
bytes of the 14 rows whose bytes the probe printed.

**What changed.**

| what | the change |
|---|---|
| the module | where a row is signed its `sub` is the line's `record`, and was the signer's `iss`. A held row's `sub` is read. A plain row or a `supersedes` is in order on the wire only where its `sub` is its payload's `record`. An ending row's `record` is its own `sub`, and the step that took it from the row it names is gone. Three files |
| the referee | changed by an author of its own: an agent started fresh for it. It was given the amended brief, the shape of the pins, the trial's lines and the referee's own files. It was told not to open the module, the gate, the planted faults, the links driver or the Python that makes the trial's rows again, and reports that it opened none. Seven files. Its test of row ids was written again, and holds it to the 32 rows the store printed in `p20` |
| the scripts | 45, and were 41. Six rows signed by hand that have no `record` are given a `sub`. Four scripts are new: `another sub`, `an end under another sub`, `an own row under another sub` and `an end that waits` |
| the gate | N5 reads the `sub` of every row the module signed from the signed statement itself, with a CBOR reader of its own, and holds it to the payload's `record`. A row signed by hand takes the `sub` its call gives |
| the planted faults | 225, and were 219: eight are new, two are gone, and one was written again. Those nine are of the mend. Three of them are the build before the mend: the signer given as `sub`, a row read whatever its `sub`, and an ending row's record taken from its target. One more was written again after the run of the whole list, which is said under "Planted faults" below |
| the trial | `p20`, the run at `v63.4.2`, and `vectors_sub.py` |

**What was run.** On the machine of the first build: Linux x86-64, 4 cores, 15 GB of memory, Rust 1.97.0, Python
3.13.18. The lock is unchanged: 822 packages, with CIRISServer `v0.7.7`, CIRISPersist `v63.4.2`, CIRISEdge `v47.7.0`
and CIRISKernel `kernel-v0.9.0`.

Read from the remotes at 23:33 UTC on 2026-12-23, those are still the newest tags of CIRISServer, CIRISPersist and
CIRISEdge. CIRISKernel has two tags more: `kernel-v0.9.1`, and `kernel-v0.10.0` at `f5616dea`, made at 21:09 UTC that
day. Nothing was built on either. At `kernel-v0.10.0` the five files with `study` in their names have the git ids
they have at `kernel-v0.9.0`, and so have `blob.rs`, `planes.rs`, `audience.rs`, `copy.rs` and `content.rs` of its
crate.

| command | what it printed last |
|---|---|
| `python3 harness/pin_node.py` | `45 scripts, 652 calls, 8 keys, 265 files in stores/` |
| `referee pins`, the program of `rust/node/referee` | `45 scripts, 652 calls, 250 rows signed`, and the SHA-256 of `cases.json` and of `pins.sha256` |
| `cargo test --release --locked --offline -p study-node-referee` | 52 tests passed: 32 in its source, 7 of its CBOR, 3 of its commands, 4 that hold its read to the Kernel's 35 cases, 6 that hold its rows to the trial's |
| `cargo fmt --check` and `cargo clippy --release --all-targets --locked --offline`, in `rust/node/` | nothing: no difference and no warning |
| `gate --root . --referee REFEREE`, twice | `11 tests: 11 green, 0 red, 0 skipped` |
| `plants`, its list in three parts, one after another | `75 plants: 75 caught, 0 missed, 0 that do not build, 0 that end the gate another way` for the first part and the third, and `75 plants: 74 caught, 0 missed, 1 that do not build, 0 that end the gate another way` for the second |
| `plants --only record_prev_of_a_supersedes_is_its_target`, once that fault was written again | `1 plants: 1 caught, 0 missed, 0 that do not build, 0 that end the gate another way` |
| `python3 -I harness/links_node.py`, by pairing | F5, F1 and F2: every bar met |
| the same with `--only F1`, twice more, after the planted faults | the bar met both times: 4.5 s and 4.0 s |
| the same with `--join claim-remote` | F1 missed, as before the mend: none of 119 rows after 300 s |
| `python3 -I design/briefs/node_trial/vectors_sub.py design/briefs/node_trial/at_v63.4.2.txt` | `rows of p20 made again from 4.2 as mended: 32 of 32 ; with the payload's bytes beside the id: 14` |

The gate's lines, the first run:

    N1 the pins are the referee's: green: cases.json and pins.sha256 byte for byte; 268 files summed
    N2 the referee against what it does not compute: green: 52 tests of the referee's passed
    N3 the scripts: green: 45 scripts, 652 calls, 190 rows signed by the module, 4668 things held
    N4 the stores: green: 12 stores, 12156 rows signed, 3494 lines that lack a file or a cited row
    N5 the gate's own count: green: 74243 things held, 72937 of them of the stores
    N6 concluded: green: 49776 things held, 48624 of them of the stores; 11 times a row was not concluded
    N7 a second node: green: 15 things held
    N8 the commons: green: 714 things held
    N9 refusals: green: 26 codes and words, 471 things held
    N10 the adapter: green: 32 rows signed by the lifecycle's one round, 32 records served through the router
    N11 the cost: green: F3 77.0 s (the bar is 110 s), F4 15.1 s (the bar is 20 s): the medians of 5 processes
    11 tests: 11 green, 0 red, 0 skipped

The second run printed the same lines but N11's: `F3 70.5 s` and `F4 12.5 s`. N4's counts are those of the build
before the mend, with its statement in its store. N5 holds 12,156 things more of the stores than it did: the `sub`
of each row.

One character of a comment in the module's source was corrected after the gate's two runs and the links: the number
of a section. Built again from the corrected tree, the gate, the node's program, the plants program and the owner's
tool have the bytes they had, by SHA-256, and so has the referee, built by itself as before. The planted faults were
run after the correction.

Of the 652 calls, 192 ask a route, 173 make a round, 105 start the module, 60 sign a row by hand, 57 ask the read,
43 edit a store, 15 bring what is held up to date, 5 carry what one node holds to another, and 2 put a signed row
through a door again. 16 of the 60 give a `sub`. The referee counts 250 rows signed: the module's 190 and those 60.

**Planted faults.** In the one run made of the whole list, 224 of 225 turned a test red and one did not build.
`record_prev_of_a_supersedes_is_its_target` called `Entry::target`, and the mend took that function out of the
module with the step that read an ending row's record from the row it names. A fault that does not build tests
nothing. The list was checked when the mend changed it, but only that every edit matches once: no fault was built
then. The fault was written again to plant the same thing without that function, the plants program was built again,
and run alone the fault turned N3 red: `1 wrong of 4668; the first: a supersedes at the head, call 4: the body is
not the pin`. Between the two runs the module, the gate, the referee, the scripts and the pins did not change, and
of the list that one entry did. The whole list was not run again after it.

A fault is first read by the gate's tests of the scripts, and by its tests of the stores only where those are
green. The test named first, over the 225: N3 for 222, N5 for 2, N10 for 1.

The nine of the mend, and the first thing the gate said of each:

| fault | part | what the gate said first |
|---|---|---|
| `sub_is_the_signer` | 4.2 sub | N3 what a head says, call 11: no row 0 was signed in call 10 |
| `sub_is_the_dimension` | 4.2 sub | N3 what a head says, call 11: no row 0 was signed in call 10 |
| `sub_is_taken_from_the_signer` | 4.6 sub | N3 what a head says, call 11: no row 0 was signed in call 10 |
| `wire_in_order_whatever_the_sub` | 4.6 the wire is in order | N3 59 wrong of 4672 |
| `ending_row_has_no_record` | 4.6 the record of an ending row | N3 102 wrong of 4668 |
| `ending_row_is_read_under_its_signers_name` | 4.6 the record of an ending row | N3 102 wrong of 4668 |
| `ending_rows_record_is_its_targets` | 4.6 the record of an ending row | N3 10 wrong of 4668 |
| `ending_row_with_an_empty_sub_has_no_record` | 4.6 the record of an ending row | N3 3 wrong of 4668 |
| `ending_row_has_a_record_only_once_its_target_is_held` | 4.6 the record of an ending row | N3 8 wrong of 4668 |

**The links.** `harness/links_node.py`, with processes of the mended program in a network namespace with loopback
alone:

- **F5.** A node in a new home answered `/health` and `/study/v1/status` after 0.5 s. The bar was 60 s.
- **F1, by pairing.** Node a signed the store's 119 rows within 8 s of its claim. Node b held and concluded all 119
  4.0 s after it was joined, and its read of them was node a's own, line for line. The bar was 120 s. Two runs
  more of F1 alone gave 4.5 s and 4.0 s, each with all 119 held and concluded and the same lines read at both nodes.
- **F2.** A stranger's node held and concluded the 3 rows at `federation` 25.5 s after the two were linked, and
  after 300 s it held none of the 3 at `self`.
- **F1, by `claim-remote`.** None of 119 after 300 s, as before the mend and as CIRISServer #678 says. F2 in that
  run took 26.0 s.

So rows signed under their records' ids travelled as the rows before them did.

The two later runs of F1 alone, as printed:

    sealed: the namespace has the interface lo alone, and 192.0.2.1 is unreachable from it
    F1 node a, before it has an owner: the round is refused {"code": "study_no_owner", "words": ""}
    F1 node a is claimed by an owner whose key is in its home
    F1 node a signed the store within 12 s of the claim: 119 lines, 119 with a row, 0 not held, 0 that cite a line with no row; its report gives its own key 119 rows, 119 concluded
    F1 node b's join ended 0.5 s after the owner's confirm: {"node_owner": "bound", "node_owner_reason_id": null, "seated_at_owner": true, "state": "seated"}
    F1 node b is joined to node a's owner by add-device: the clock starts
    F1      4.5 s: node b's report gives node a's key 119 rows, 119 concluded
    F1 node a: /v1/mesh/node answers 200, with 1 routes, 1 in force
    F1 node b: /v1/mesh/node answers 200, with 1 routes, 1 in force
    F1 node b's own read gives node a's key 119 answers, and node a's gives it 119: the same lines
    F1 node b's store file, read once node b had stopped, holds of node a's key's study rows: {"self": 119}
    F1 every row node a signed at self is held and concluded at node b 4.5 s after node b was joined: 119 rows
    F1 the bar was all of them within 120 s: met

and

    sealed: the namespace has the interface lo alone, and 192.0.2.1 is unreachable from it
    F1 node a, before it has an owner: the round is refused {"code": "study_no_owner", "words": ""}
    F1 node a is claimed by an owner whose key is in its home
    F1 node a signed the store within 12 s of the claim: 119 lines, 119 with a row, 0 not held, 0 that cite a line with no row; its report gives its own key 119 rows, 119 concluded
    F1 node b's join ended 1.0 s after the owner's confirm: {"node_owner": "bound", "node_owner_reason_id": null, "seated_at_owner": true, "state": "seated"}
    F1 node b is joined to node a's owner by add-device: the clock starts
    F1      4.0 s: node b's report gives node a's key 119 rows, 119 concluded
    F1 node a: /v1/mesh/node answers 200, with 1 routes, 1 in force
    F1 node b: /v1/mesh/node answers 200, with 1 routes, 1 in force
    F1 node b's own read gives node a's key 119 answers, and node a's gives it 119: the same lines
    F1 node b's store file, read once node b had stopped, holds of node a's key's study rows: {"self": 119}
    F1 every row node a signed at self is held and concluded at node b 4.0 s after node b was joined: 119 rows
    F1 the bar was all of them within 120 s: met

**What the mend showed besides.**

- **An ending row can hold up its line.** An ending row of the node's own key is among its line's own rows from the
  time it is held, since its `sub` names the line. Until the store concludes it, the line is unsettled. Before the
  mend such a row had no record until its target was held, and the line was planned as if the row were not there.
  The script `an end that waits` holds it. The referee's author named it as a thing no pin showed.
- **`gone` can list a `sub` that never was a record.** An ending row of the node's own key under the signer's name,
  or under an empty text, is an entry for a record that no store has. The script `an end under another sub` holds
  both.
- **The referee's author named six places in the amended brief and one in the shape of the pins.** In the brief:
  the `record` of a row whose type is none of the four, the door's word for a plain row with no `record` that is a
  text, what `gone` lists, a sentence that still gave the rule of before the mend, a count of facts, and the count
  of the referee's own marked readings. Each is settled in the brief now, the first as the author and the module
  had both taken it. The shape of the pins now says outright that a `sub` a call gives is the row's, whatever its
  `record` is.

**What is weak in the mend.**

- The referee's new author and the module's author read the same amended brief. A wrong reading that both took
  from it is green, and that is how the fault got through the first time. What stands against it now: the referee's
  rows are held to 32 rows the store itself printed under each `sub`, a Python check with no CIRIS code makes the
  same 32, and the gate reads each signed row's `sub` from the statement with a reader of its own.
- That a study row's `sub` is its record's id rests on one sentence of CC 2.6.1.4, and an ending row's on one of CC
  2.6.1.1. CIRISConstitution #296 had no answer when this was written.
- The store holds no row to its `sub`. The module leaves a row under another `sub` unread, and another reader need
  not.
- F1 by pairing was read three times, on one machine, and the last two while another trial's two nodes ran
  beside them.
- The list of planted faults was not run whole after its last change. One fault was written again and run alone.
- No row of the build before the mend is carried over. A node that ran it holds rows the mended module does not
  read, and each of their lines is unsettled until the node starts again with an empty store. No such node is known
  outside the machine this was built on.
- The four new scripts and the nine faults of the mend were written by the module's author.
- Every run was on one machine, on loopback, with software keys.

## The statement

`study.rows_on_a_node`, in `fields/method/study/store`, is the build's result in the format's own terms (choice 18 of
the brief). It says:

> A CIRISServer node with the module `ciris-study-node`, given this repository's twelve stores at `self`, signs
> 12,155 of their 15,649 rows as CEG statements with its own key and holds back the other 3,494, each for want of a
> file or of a cited row; run again, it signs none. On loopback, a second node of the same owner, joined by pairing,
> held and concluded all 119 rows the first had signed for one store within 25 s of joining.

Its grounds are three files kept beside it, one record and one place. The files are the gate's lines from the first
run, the lines of the planted faults, and the lines of the three measurements made on real nodes. The record is
`study.rows_in_rust`, which it rests on: the module and the referee both take a store's lines from the crate of brief
1. The place is CIRISServer's `src/adapter.rs` at the commit built on, which it mentions. The rows of the store's two
records were made by the Python, unsigned, with a score of +1,000,000, and the gate of brief 1 holds the Rust to the
same bytes. A score of +1 says the checks held. It never says the claim is true.

With the statement in its store there is one row more: a node now signs 12,156 of 15,650. The gate's lines kept as a
ground are of the tree before it. The three files are what the programs printed, byte for byte. One line of the
planted faults' file names a folder of the machine it was run on: the copy that fault was built in, under the
checkout's own `target/`.

**The mended build has a statement of its own**, `study.rows_under_their_record`, in the same store. It says:

> The module `ciris-study-node`, as mended on 2026-12-23, signs each row of a store under the record's id as the
> row's `sub`, which is what CC 2.6.1.4 gives a study row, and reads a plain row or a `supersedes` only where its
> `sub` is its payload's `record`. A CIRISServer node with it, given this repository's twelve stores at `self`,
> signs 12,156 of their 15,650 rows and holds back the other 3,494; run again, it signs none. On loopback, a second
> node of the same owner, joined by pairing, held and concluded all 119 rows the first had signed for one store
> within 5 s of joining, in each of three runs.

Its grounds are three files kept beside it, one record and one place: the gate's lines of the first run after the
mend, the lines of the planted faults, the lines of the links by pairing, `study.rows_in_rust`, which it rests on,
and the grammar at `rc24` `38b1742`, which it mentions.

The three files are what the programs printed, byte for byte. The file of the planted faults is four runs' lines,
one after another: the three parts of the list, and the one fault run alone once it was written again. So it has a
line that says a fault did not build and a later line that says the same fault was caught. One of its lines names a
folder of the machine it was run on: the copy that fault was built in, under the checkout's own `target/`.

A link ties it to the first statement, `study.rows_under_their_record.qualifies.rows_on_a_node`, with the relation
`qualifies`: the first statement's counts were found again, and its rows' ids were not, since a row's id is taken
over its `sub`. `study.rows_on_a_node` is unchanged, byte for byte. It says nothing of `sub`, and no number in it is
wrong, so the link narrows it and does not count against it. Whether `qualifies` or `corrects` is the right word is
the research lead's to say.

With the two in the store there are two rows more. A third run of the gate, made on that tree, was green in all 11
tests. Its N4 read `12 stores, 12158 rows signed, 3494 lines that lack a file or a cited row`: a node now signs
12,158 of 15,652. Its N11 read F3 at 70.4 s and F4 at 13.4 s.

## Asked of other repositories

Posted on 2026-12-23, by the research lead's word, after the originals were read again.

| where | what |
|---|---|
| CIRISConstitution [#296](https://github.com/CIRISAI/CIRISConstitution/issues/296), a new issue | two questions on CC 3.1.12 and two notes. A record signed at one scope cannot be placed more widely by a row that follows it. Does a `recants` or a `withdraws` carry a `record` of its own? `sub` is said in the table and not in the entry. The list of where CIRISPersist differs has no line for the four families |
| CIRISPersist [#1365](https://github.com/CIRISAI/CIRISPersist/issues/1365#issuecomment-8007880651), a comment | what was measured for each of that issue's four items: the door takes a study row and does not ask the Kernel's door, it seats a row with either `sub`, an ending row has no `record`, a store takes no bytes for a row at `self`, and what the read costs. With them, what travelled over a link |
| CIRISServer [#678](https://github.com/CIRISAI/CIRISServer/issues/678#issuecomment-8007881119), a comment | what F1 found by `claim-remote`, at `v0.7.7` |
| CIRISServer [#1105](https://github.com/CIRISAI/CIRISServer/issues/1105), a new issue | the owner gate is private to the crate, and `ciris_verify_core` is not re-exported |

What changed between the drafts and the posts:

- **CIRISServer already had the issue.** #678, open since 2026-09-25, says in its second item that `claim-remote`
  creates no replication link. The draft that stood here was posted there as a comment, with the lines measured at
  `v0.7.7`, and not as a new issue. The handler's own comment at the tag names #678 and says the device is linked at
  once. The draft is in this file at commit `46b8970e`.
- **Two of the three questions for CIRISConstitution and CIRISKernel changed.** What a study row's `sub` is was no
  open question: the Constitution says it, and this build missed it. The question about a `recants` or a `withdraws`
  became sharper. CIRISKernel's fixture has an ending row whose `record` is not its target's, so the Kernel reads the
  act's own `record`, and CIRISPersist's draft refuses one.
- **Nothing was posted on CIRISKernel.** Its read and its cases agree with the entry. The questions are for the
  Constitution and for the store.
- **CIRISPersist.** #1363 is closed, by `v63.4.1`. #1364 and #1365 were open, with no answer, when the comment was
  posted.

Each post says what is weak in it, and says that the rows this build signed have the wrong `sub`. None names a
person.

**After the mend, two follow-ups were posted on 2026-12-24, by the research lead's word**: a comment on
CIRISPersist [#1365](https://github.com/CIRISAI/CIRISPersist/issues/1365#issuecomment-8015473668) and one on
CIRISConstitution [#296](https://github.com/CIRISAI/CIRISConstitution/issues/296#issuecomment-8015475434). Each names
the mend's commit, `563b81bd`.

- For CIRISConstitution #296: its second question was asked without CC 2.6.1.1, which gives an ending row its
  target's `sub`. With CC 2.6.1.4 that is the record's id, so the entry, the grammar, CIRISPersist's own `withdraws`
  and CIRISKernel's case fit together, and the module now reads an ending row by its own `sub`. What is left to ask
  is whether that reading is the one meant, since CC 2.6.1.4's table says `record` is required always. Its third note
  is mended.
- For CIRISPersist #1365: the mend is made; the comment's paragraph on a `withdraws` and a `recants` is corrected
  the same way; and at `v63.4.2` the door takes a study row under any `sub`, and an ending row under a `sub` that is
  not its target's. Is that the door's to hold, or a reader's?

Their words are in [`NODE_FOLLOWUPS.md`](NODE_FOLLOWUPS.md).

**Answered on 2026-12-24:** CIRISServer #678 and #1105. [`WORDS_FOLLOWUPS.md`](WORDS_FOLLOWUPS.md), "Answers, read
on 2026-12-24", says what each answer holds.

## What waits for the research lead

- Given on 2026-12-23: the lead's word to push this branch, to merge it into `main`, and to open the issues above.
- The mend of a row's `sub`, set out above. It changes choice 1 of the brief. It was pushed on 2026-12-24, by the
  lead's word, and `main` holds it.
- What the mend chose, each for the lead to overrule (the brief's 4.14): a row under a `sub` that is not its record
  is held and left unread; such a row of the node's own key makes its line unsettled; and no row of the build before
  the mend is carried over.
- Whether the link between the two statements is `qualifies`.
- Answers to the two follow-ups, on CIRISConstitution #296 and CIRISPersist #1365. None had come when they were
  posted.
- The brief's 19 choices, each for the lead to overrule. The first decides the most: the node's key signs a row, and
  not a person's.
- Placing a store of this repository at `federation`. That publishes it, and none was placed there.
- Lines for `CLAUDE.md`: build mode, the two Rust workspaces, the two gates as tests. Those words are the lead's.
- Lines for `CREDITS.md`: the copy of CIRISKernel's 35 cases under `rust/node/referee/tests/fixtures/`, and
  CIRISServer, which the module is built on. A note beside the copy credits it where it lies.
- Whether the two statements of this build stand as written, and whether their store goes into
  `harness/studies.json` and onto the page. It is in neither.
- What a node is to do with a record that has left its store. The module reports it, and signs nothing on its own.

## What is not claimed

- **Nothing left one machine.** Two processes on loopback, with the network shut out. No second machine, no relay, no
  address translation, no node of the real mesh, and no key in hardware.
- **Replication is CIRISServer's and CIRISEdge's.** The module adds nothing to it. F1 by pairing and F2 were each
  read three times at `d3c60c8d` and once at the tag `v0.7.7`, all on one machine.
- **The gate's nodes are joined to nothing.** N7 carries rows by hand. Only F1 and F2 say that rows travel.
- **A record's words do not travel.** A second node holds the row and its digests, and not the record's file.
- **A node signs, and not a person.** A row says its signer ran the checks. Whether that is the signer wanted is
  choice 1.
- **That a row is as the Constitution's grammar gives it in every member.** Its `sub` was the signer and is mended.
  The grammar was read again for `sub` alone, CC 2.6.1.1 and CC 2.6.1.4, and no payload was held to the
  Constitution's CDDL by a tool.
- **3,494 rows are not signed**, for want of 802 files that no store holds. Gathering them is brief 3.
- **The referee is not independent of the brief.** It and the module were written from the same words, and both take a
  store's lines from the crate of brief 1. A wrong reading that both took from the brief is green: a row's `sub` was
  one. Four of the referee's marked readings are reached by no script, and a fifth, left by the mend, by a script
  whose pins do not show it.
- **The scripts are not every input.** Six places had no script until a planted fault showed it. The faults planted
  are single edits, written by the author of the module, and ten changes were found that no script can show. A clause
  nobody thought to plant has no test.
- **The cost is one machine's**, shared, with its load not measured. Both estimates were too low, and where the time
  goes was not measured. No time was read for a store on PostgreSQL.
- **One system.** Everything was run on Linux.
- **One maker's model.** The module, the gate, the scripts and the planted faults were written in one session. The
  referee was written in another, which was given the brief and the shape of the pins and never the module. No reader
  from another maker has read any of it, and no person has yet.
- **Nothing about what a row means.** `ciris/study/0` is not frozen, and the four names for rows are provisional. A
  score of +1 says the checks held. It never says the claim is true.
