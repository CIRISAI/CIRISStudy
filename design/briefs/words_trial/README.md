# The trial behind brief 3

What was tried on 2026-12-23 before [`../WORDS.md`](../WORDS.md) was written, with the lines each part printed, and
four things added on 2026-12-24 after a fresh reader read the brief: `git_plan.sh`, `sizes.py`, `arrivals.py` and
`wanted.py`. It is the measured part of that brief's basis. It is no part of a build and no gate reads it. Nothing in
it is asserted, and no bar was set before it.

The planted faults of the mend of brief 2 ran on the same machine at the same time, on its 4 cores. So no time in
these files is a measurement, and each is given only to say how long was waited.

| file | what |
|---|---|
| `named.py`, `named.txt` | t1: what the twelve stores' rows cite and no store holds, and where each is named. Reads only. 5 lines |
| `fetch.py`, `fetch.txt` | t2: each of those fetched by its file address at one host, and kept where its SHA-256 is the digest listed. 9 lines |
| `fetch_git.py`, `fetch_git.txt` | t3: each fetched by git alone, a repository at a time. 3 lines |
| `all_rows.py`, `all_rows_plain.txt`, `all_rows_blobs.txt` | t4 and t5: one node with the twelve stores at `self`, without a blob folder and with one. 6 lines each |
| `second_node.py`, `second_node.txt` | t6: the node of t5, and a second node joined to its owner by pairing. 31 lines |
| `arrivals.py`, `arrivals.txt` | t6: when the second node first held each row, counted from its own store file. Reads only. 21 lines |
| `git_plan.sh`, `git_plan.txt` | t7: the plan of the brief's 4.4 against a source made by git's own plumbing, with no network. 40 lines |
| `sizes.py`, `sizes.txt` | the counts and sizes of the brief's part 2, from the stores as they are committed and the folder of t2. Reads only. 15 lines |
| `wanted.py`, `wanted.txt` | the files the stores want, going by every record and going by the records that have a row. Reads only. 2 lines |
| `words_trial.rs`, `words_trial.txt` | w1 to w3: three probes run inside CIRISPersist, 546 lines, and the 202 lines they printed |
| `words_private_append.rs`, `words_private.txt` | w4: one probe, 92 lines, put after the last line of a copy of CIRISPersist's own `tests/blob_gate_private_room.rs`, and the 10 lines it printed |
| `owner_files.py`, `owner_files_1.txt`, `owner_files_2.txt` | s2: CIRISServer's own file routes on two nodes of one owner. Two runs, 32 and 68 lines |

s1 of the brief is reading and has no file here: CIRISServer at its tag `v0.7.7` (`213aa37c`), `src/adapter.rs`,
`src/rooms.rs` and `src/communities.rs`.

The scripts are kept as they were run, but for two things. Where a script named a folder of the machine it ran on,
the harness of this repository or the machine's list of certificates, the copy here takes it from its own place or
from the environment, and each such line says so. And the head of `fetch_git.py` said the blobs are fetched in one
call, where its code fetches them in calls of 200: the head was mended on 2026-12-24 and no line of code was.
`fetch.py` and `fetch_git.py` were run again from these copies on 2026-12-23, and `fetch.txt` and `fetch_git.txt` are
the lines of that second run.

## t1 to t3: the files, and two ways to fetch them

```
python3 -I named.py ROOT PLACES.jsonl
python3 -I fetch.py PLACES.jsonl BLOBS LOG.jsonl
python3 -I fetch_git.py PLACES.jsonl REPO URL WORK BLOBS
```

ROOT is a checkout of this repository. `named.py` writes one line for each place a wanted file is named at: 873 places
for 802 digests. The list is not kept here: the script makes it again from the stores.

`named.txt` is of the stores before the mend's two records. With them its first line reads `12 stores, 15652 rows,
17031 digests cited, 18573 digests held`, the other four lines are the same, and so is the list of places.

`fetch.py` asks `raw.githubusercontent.com` for each place, six at a time, and tries a digest's next place where one
gives other bytes. It ran twice: 802 of 802 in 27 s, and again in 24 s, each file at the first place tried. The first
run's lines are not kept, and its time is from the notes made then.

`fetch_git.py` takes one repository. It makes a bare repository with the source as a remote that sends no file until
one is asked for, fetches every named commit by its id at depth 1, turns each path into the id of its blob from the
trees, fetches the blobs in calls of 200, and keeps a file only where its SHA-256 is the digest listed. It ran twice
for each of the three: 2 s, 3 s and 9 s the first time, and 2 s, 3 s and 11 s the second. Both times every place gave a
file with the digest listed, and the 802 files were byte for byte those `fetch.py` kept. The git was 2.43.0. The three
bare repositories took about 12 MB, which no kept line says.

```
python3 -I sizes.py ROOT BLOBS
```

`sizes.py` counts the stores' files and their sizes: the records, those a row names and those that wait; the other
files a row cites, held by a store and held by none; the two sizes in the middle and the kinds of the 802; what the
rows name in all, once and once for each row that names it; and the lines of the twelve `files.jsonl`. BLOBS is the
folder `fetch.py` filled. It was run on 2026-12-24 on the stores as they are committed, with the mend's two records:
15,652 rows. So its counts are a little above those of `named.txt`, and the 802 are the same.

```
python3 -I wanted.py ROOT
```

`wanted.py` takes each record's files by the repository's own checker (`refs` in `format/study.py`), and counts those
the record's store gives no path for. Going by all 17,950 records and going by the 15,652 that have a row, it is the
same 802: no record that waits names a file that the rows do not.

## t7: the plan for git, tried with no network

```
sh git_plan.sh WORK
```

WORK is a new and empty folder, and nothing outside it is read or written. The script makes a source by git's own
plumbing, as the brief's 4.9 says: two commits with a plain file, a file that may be run, a folder, a link and a commit
of another repository, and no branch and no tag. It makes a repository of a caller's, and sets `GIT_DIR`,
`GIT_WORK_TREE` and `GIT_DEFAULT_HASH=sha256` as a caller inside a git hook would have them, and a setting given
through `GIT_CONFIG_COUNT`. Then it runs the four steps of the brief's 4.4 with the variables git lists as belonging
to one repository taken out, but for the two that carry a caller's settings, and prints what each gave. Two lines
show such a setting as access to a source: a source named `nick://src`, which only the caller's setting resolves, is
fetched from, and is not once the setting is taken out. Its last line but one is beside the plan: what git itself
hands to a submodule's process from a caller that names a repository and gives a setting. It keeps the setting and
not the repository. The script ran twice on 2026-12-24 with the same 40 lines, and the source's two commit ids were
the same both times. The git was 2.43.0. An earlier form of the plan took out all 15 variables, and with them a
caller's settings: it ran twice too, and its lines are not kept.

What is fetched is hashed and never run. No checkout is made.

## t4 to t6: nodes

```
python3 -I all_rows.py PROGRAM OWNER WORK ROOT [BLOBS]
python3 -I second_node.py PROGRAM OWNER WORK ROOT BLOBS [LIMIT_SECONDS]
python3 -I owner_files.py PROGRAM OWNER WORK
```

PROGRAM is `ciris-study-node` and OWNER is `owner`, both built from `rust/node` as the mend left it, on CIRISServer
`v0.7.7`. Each script uses the driver of brief 2, `harness/links_node.py`: before it starts a node it moves itself into
a network namespace that has the loopback interface and no other, and it stops if an address outside can still be
reached. A node's owner is made and claims the node with CIRISServer's own words. Every key is made for the run, in
the run's own folder. No script prints a key, a PIN or a session, and long texts are cut before they are printed.

t4 and t5 ran on the stores as they stood before the mend's two records: 15,650 lines.

t6 ran on the same stores. Node a signed 15,650 lines in its first round. Node b, with no store, was then joined to
node a's owner by pairing. From there the script reads node b's own report twice a second: the file `report.json`
that the module writes at the end of each round, every 5 s in this run. It prints a line where a count has changed
and 10 s have passed since its last line, so a change in those 10 s is printed only if another follows it: its lines
do not say when each row came. It stops when node b holds and has concluded every row node a signed, or after
1,800 s.

```
python3 -I arrivals.py STORE_FILE
```

`arrivals.py` says when each row came. CIRISPersist keeps, for each statement, the time it first held it and the time
it admitted it. The script reads a copy of node b's store file, made once the node had stopped, puts the rows in the
order of that time, and begins a new stretch where more than 20 s pass with no row. The first row was first held at
23:15:56 UTC, a second or two after the join that node b's log gives, and the last 1,093.8 s after the first. No row
was first held between 236 s and 547 s after the first, or between 574 s and 1,025 s. Its second line counts the
store's other statements by family: 32, all of them key records, occurrences, owner bindings and one trust row, or
with no family. Node a's store, counted the same way and not kept, has the same 32. The store files are not kept
here: node b's is 94 MB, and they are a node's.

The nodes' own logs are not kept here: they name folders of the machine. Two things the brief says were read from
them, and are in no file here:

- Node b's log has four lines `ciris_field: refused token="mesh_have_dropped"`, with the counts 772, 2,448, 2,205 and
  1,219, between 23:17:53 and 23:18:18 UTC: 118 s to 143 s after it joined. Its own summary of repeated lines counts
  one more at 23:18:23 that it did not print. No such line comes after that.
- Each node's log says at its start: "mesh: replication limits (a serve seat sets CIRIS_MESH_MAX_WITHHELD and
  CIRIS_MESH_REASK_MAX_INTERVAL_MS; a person's node keeps edge's defaults) max_withheld=1024
  reask_max_interval_ms=30000".

Node b's store file, read once the node had stopped, keeps node a's 15,650 rows in 62,357,934 bytes, 3,881 to 5,118 a
row: 10,287 of `study:statement`, 2,951 of `study:link` and 2,412 of `study:comparison`. That is the first line of
`arrivals.txt`.

What CIRISEdge does with an offer it has no room for was read in its source at `v47.7.0` (`c1ba362c`):
`src/mesh/driver.rs`, the head, and `src/mesh/replicate.rs`: `on_have`, the defaults of `ReplicateConfig` with the
words written over each, and `tick` and `plan_slices`, which make the repeating passes.

## w1 to w4: inside CIRISPersist

In a checkout of CIRISAI/CIRISPersist at the tag `v63.4.2` (`e43d5a782e6b9135dc3bbee946cfbdadaf2ba147`), with
`words_trial.rs` put into its `tests/` folder, and, for w4, a copy of its own `tests/blob_gate_private_room.rs` with
`words_private_append.rs` put after its last line, under the name `words_private_trial.rs`:

```
cargo test --locked --offline --release --features sqlite --test words_trial --no-run
target/release/deps/words_trial-HASH --nocapture --test-threads=1
cargo test --locked --offline --release --features sqlite --test words_private_trial --no-run
target/release/deps/words_private_trial-HASH words_trial --nocapture --test-threads=1
```

Rust 1.97.0. Stores are SQLite in memory, and every key is made from fixed bytes in the test. The lines kept are every
part of the output from `TRIAL` to the end of its line.

- **w1** is `w01_a_nodes_key_in_its_owners_room`. Two people found a public community room. The owner has two nodes and
  the member one, each bound at the scope `federation`. A first version of the probe dated the room an hour back, before
  the keys' own records began, and the door answered `Pending` for every row. That was the probe's fault. The lines
  here are of the probe as mended, with every row dated after every key.
- **w2** is `w02_sizes`, and **w3** is `w03_the_gates_on_a_blob`.
- **w4** is `words_trial_a_study_row_placed_at_a_private_room`. Its room and its nodes are those of CIRISPersist's own
  test, made by that test's own functions. Its last four lines hand a row to the member's node through the two
  replication verbs, `statement_for_peer` and `apply_replicated_statement_from`. Those two do not ask who the row is
  for: a row at `self` was handed over and admitted the same way. So those lines show what a door takes. Who is served
  is in the lines of `may_receive`.

## s2: the owner's own file routes

Node a is claimed by an owner. With the owner's session it asks for a room that is not private, writes files with
`POST /v1/files`, and reads them back with `GET /v1/files/ROW`. Node b joins the owner by pairing, the owner logs in
there, and the same files are asked of node b. Then both nodes are stopped and each store file is read, for the rows
and the blobs it names.

- The first run read an answer wrongly. `GET /v1/files/ROW` answers JSON that holds the bytes in base 64, and the
  script compared that text with the bytes written. So its lines say "the same bytes: False" where the lengths agree.
  The second run decodes the answer.
- The second run labels three files "the room that is not private". No such room could be made, so those three went
  to the owner's own room as the other three did. The label is the script's mistake.

## What was not tried

- A study row placed at a room by a real node.
- A room shared with a second person, through CIRISServer's routes.
- A host other than the one, and a git other than 2.43.0.
- What a helper of the caller's asks when git needs a password.
- A repository of SHA-256 objects.
- Whether a `file:v1` row signed by a node's key counts among a room's content.
