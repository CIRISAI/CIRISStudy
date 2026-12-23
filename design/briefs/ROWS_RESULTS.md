# Results of brief 1: a store's rows, made in Rust

2026-12-23. The brief is [`ROWS.md`](ROWS.md). Run in build mode, as CIRISHolon's `BUILD_MODE.md` sets it out.

## The finding

The Rust program `study`, of the crate `ciris-study`, writes the unsigned rows of each of eleven stores byte for byte as the
Python does: 15,648 rows and 2,298 waiting lines, from 17,946 record files.

- The gate's 383 tests were green on two runs on eleven stores, every line the same across the two but the cost's. With
  the build's own statement in a twelfth store and two more cases there are 389, green on two more runs.
- On 337 pinned cases with 400 commands the program prints, writes and ends as the pins ask.
- 255 of 255 planted faults turned a test red. With the one function brief 2 added, 258 of 258.
- Making the rows took the program 1.03 to 1.37 s where the Python took 23.0 to 28.1 s: one part in 19.7 to 25.5, over six
  readings. The bar was a tenth.
- Of 11,494 files made by rule, the two programs answer 4 differently. Each of the 4 is a difference the brief names. The bar
  was none outside those.

Nothing here touches a node. No row is signed, no door is asked and nothing is replicated: that is brief 2.

## What was run

On one machine: Linux x86-64, 4 cores, Rust 1.97.0, Python 3.13.18. The Python is `format/study.py` and `harness/store.py` as
at `e2bc0e7d`.

| command | what it printed last |
|---|---|
| `python3 harness/pin_rows.py cases` | `337 cases, 400 commands. Every one of the 32 names is given by a case and withheld by a case, and each of the 38 parts has a case.` |
| `cargo fmt --check`, `cargo clippy --release --all-targets`, in `rust/` | nothing: no difference and no warning |
| `cargo test --release`, in `rust/` | 11 tests of the crate pass |
| `rust/target/release/gate`, twice, on eleven stores and 335 cases | `383 tests: 383 green, 0 red` |
| `rust/target/release/plants` | `255 plants: 255 caught, 0 missed, 0 that do not build` |
| `python3 harness/sweep_rows.py` | `Answered differently: 4 of 11494 files. Of a kind the brief does not name: 0.` |
| `rust/target/release/gate`, twice, on twelve stores and 335 cases | `387 tests: 387 green, 0 red` |
| `rust/target/release/gate`, twice, on twelve stores and 337 cases: the tree as committed | `389 tests: 389 green, 0 red` |
| `python3 format/test.py`, `python3 harness/test_store.py`, `harness/.venv/bin/python harness/test.py` | `everything passed`, three times: 64, 23 and 270 checks |
| with `Store::made` added, on 2026-12-23: `cargo fmt --check`, `cargo clippy --release --all-targets`, `cargo test --release` | no difference, no warning, 11 tests pass |
| the same tree: `rust/target/release/gate`, twice | `389 tests: 389 green, 0 red` |
| the same tree: `rust/target/release/plants --jobs 3` | `258 plants: 258 caught, 0 missed, 0 that do not build` |
| the same tree: the three tests | `everything passed`, three times |

The runs are in the order they were made. Each pair of runs of the gate printed the same lines but the cost's. The gate
takes about three minutes, and the planted faults under twenty with four at a time.

## The gate

| test | lines | green when |
|---|---|---|
| G1 the pins are the reference's | 1 | `pin_rows.py cases`, run again, writes `rust/pins/` byte for byte |
| G2 the stores' rows | 12 | what the Python makes now, what the repository holds and what `study store rows` writes are the same bytes |
| G3 the stores' answers | 13 | `study check` prints the Python's lines: twelve stores and `format/examples` |
| G4 the stores hold | 12 | `study store check` prints the Python's lines, and nothing is wrong |
| G5 the cases | 337 | each command of each case does what its pin asks |
| G6 the gate's own count | 12 | read with the gate's own reader: one row or waiting line for each record file, each row's first digest the record's, every cited id with a row before it, each score +1,000,000 or −1,000,000 |
| G7 the second opinion | 1 | CIRISPersist's checker and this crate take the same record files, but for the two listed |
| G8 the cost | 1 | F1, below |

G7's line: `17975 record files, both take 17973, both refuse 0, 2 differ`. The two are examples of this repository that use a
form CIRISPersist's copy of the schema has otherwise. Issue #1364 on CIRISPersist asks about them.

Of the 400 commands, 339 print and write, 49 refuse and 12 say how the program is used. For 36 of the 49 the Python stops
with an error of its own. In 17 commands the program is asked for something other than what the Python does, each by a choice
of the brief:

| commands | the difference | choice |
|---|---|---|
| 4 | an entry of `records` that is not a file named for its record's id | 5 |
| 3 | a file name that is not UTF-8 | 6 |
| 2 | an argument that is not UTF-8 | 6 |
| 3 | a line of a store's own files with a member of another kind | 6 |
| 1 | a line of a store's own files that uses a name twice | 6 |
| 3 | half of a surrogate pair | 6 |
| 1 | more than 512 lists and objects open | 6 |

## Planted faults

255 faults, each an edit of the crate's text that matches exactly once, built into a copy of the workspace and read by the
gate without G1 and G8. The table is of those 255. The three added with `Store::made` (item 11 below) are of that
function alone.

| part of the brief | plants |
|---|---|
| 4.2 reading a file | 42 |
| 4.3 whether a value fits a schema | 29 |
| 4.4, 4.5, 4.7 a folder's records, references, the answer | 13 |
| 4.6 the rules | 93 |
| 4.8, 4.9 the store, writing | 6 |
| making the rows | 22 |
| checking | 14 |
| 4.10 the commands | 5 |
| 4.11 refusals | 31 |

197 of them turned a case red and no test of the stores: no store holds the input that shows them. 56 turned both. 2
turned a store's test red and no case: `file_not_held_only_for_a_statement` and `waiting_cites_what_has_a_row_elsewhere`.
A case was added for each after the run, and each now turns that case red too.

**The first full run missed 30 of 253.** One of the 30 could not be shown by any input, and was replaced: a folder's files
sorted by the path the system gives, which the system compares part by part, as the crate does. The other 29 were clauses
of the crate that no test held: 12 in the rules, 6 in reading (five short escapes and the count of open lists), 3 in
fitting, 3 in the store and 5 in the refusals. 27 cases were added and one was made stronger, and the 29 were caught.
Every new case was green with the crate as it stood, so the 29 were gaps in the pins and not faults of the crate. Two
plants were then added beside the one for the count of open lists, for an empty list and an empty object.

## First measurements

Both bars were written in the brief before the run.

**F1, the cost.** The median of five passes, each alone, with nothing else of the session running. A pass of the program is
one `study store rows STORE --to DIR` for each store. A pass of the Python is one process that makes the rows of every store
and checks each. The program's command checks the store too, as the Python's `rows` does.

| run of the gate | stores | `study` | the Python | one part in |
|---|---|---|---|---|
| first | 11 | 1.073 s | 22.993 s | 21.4 |
| second | 11 | 1.034 s | 23.245 s | 22.5 |
| third | 12 | 1.368 s | 26.943 s | 19.7 |
| fourth | 12 | 1.120 s | 27.697 s | 24.7 |
| fifth | 12 | 1.101 s | 28.122 s | 25.5 |
| sixth | 12 | 1.348 s | 28.138 s | 20.9 |

The estimate was under 2 s against about 22 s. The bar was a tenth of the Python's median, or less. It is met in each run.
The brief defines F1 on eleven stores, so the first two readings are F1 and the other four are the same test once the
twelfth store was there. The Python's time moved from 23.0 s to 28.1 s over the six runs. The twelfth store holds one
record, which does not account for 5 s. The machine is shared, and its load was not measured.

**F2, the files made by rule.**

```
The 28 examples under one edit each: 11439 files, each asked about alone and with the other 27.
  a member removed:               825 files, 0 answered differently
  a member added:                 235 files, 0 answered differently
  a value exchanged:             8994 files, 0 answered differently
  a word of an enum exchanged:    752 files, 0 answered differently
  a line feed added:              633 files, 0 answered differently
  For 118 of them the reference was also started as a process of its own. It answered the same each time.
The files of part 4.2: 55 files, 4 answered differently: 3 half of a pair, 1 the depth.
Answered differently: 4 of 11494 files. Of a kind the brief does not name: 0.
```

The estimate was none but those two kinds. The bar was no difference outside them. It is met.

**What a zero from this sweep is worth.** The sweep was run on the program with each of 14 planted faults built in: every
twelfth of the 164 planted in reading, fitting and the rules. It saw 10. The 4 it did not see need two records or two edits
at once, and the list has single edits only: `ground_not_pinned_asked_of_mentions`, `rests_on_may_name_a_use`,
`scored_twice_whatever_the_statement` and `earlier_record_of_an_id_is_kept`. The gate caught all 14. To run it on a planted
fault: `rust/target/release/plants --jobs 1 --only NAME`, then
`python3 harness/sweep_rows.py --study rust/target/plants/w0/rust/target/release/study`.

## What the build changed after it began

The brief was committed before any code, at `5c314c6a`. `git diff 5c314c6a -- design/briefs/ROWS.md` shows every change.
What the build learned:

1. **A fifth difference from the Python** (choice 6). A line of a store's own files, or an `also.json`, with a member of
   another kind than a store writes is refused. The Python goes on.
2. **An eighth refusal**, `cannot_read`, for something the system will not read or write, such as a `files.jsonl` that is a
   folder. It is the one refusal that can come after a file has been written.
3. **Where a line of a `.jsonl` file ends.** The brief first said at a line feed. The Python ends a line where
   `str.splitlines` does: also at a carriage return and at eight more characters. The crate does the same.
4. **`add` makes the rows before it writes anything**, so a refusal met while the rows are made leaves the store as it was.
   `add` with no folder writes the rows again.
5. **More of what is refused, and when.** `unreadable` also for a `.jsonl` file that is not UTF-8 and for a record file of
   the store met by `add`. `not_a_record_file` also from `add`. `not_a_store` also where the store's path is a file.
   `name_not_utf8` also for an argument.
6. **The pins keep no folder of cases.** A case is its steps in `cases.json`, and a file is its text or its bytes there.
7. **F1's protocol was written again before its first run.** The brief first said one process for each program. The
   program has no command that makes the rows of every store, so a pass of it is one command for each store. The bar was
   not changed.
8. **The gate reads planted faults without G1 and G8.** G1 does not read the crate, and G8 is the cost.
9. **After the first full run of the planted faults**: 27 cases added and one made stronger, from 308 cases to 335. A form
   for an argument that is not UTF-8, in `cases.json`, `PINS_SHAPE.md` and the gate. One plant replaced and two added, from
   253 to 255. After the second full run, 2 more cases, for the two faults that only a store's test had caught: 337. The
   crate's text was not changed after the first full run.
10. **CIRISPersist `v63.4.0` was released while the build ran.** The copy of its checker is of `v63.3.0`. Both copied files
    are the same bytes at `v63.4.0`.
11. **One function was added for brief 2 on 2026-12-23**: `Store::made`, which gives the text of the two row files and
    writes nothing ([`NODE.md`](NODE.md), 4.1). `make` now writes exactly what `made` gives, so the gate's tests of the
    row files hold both. Three planted faults were added for it, 258 in all, and each was caught.

## The statement

`study.rows_in_rust`, in `fields/method/study/store`, is the build's result in the format's own terms (choice 11 of the
brief). It says:

> For each of eleven stores, the Rust program `study store rows` writes `rows.jsonl` and `waiting.jsonl` byte for byte as the
> Python `harness/store.py rows` does, and as the repository holds them: 15,648 rows and 2,298 waiting lines.

It is wrong if one of those stores is found for which the two programs, given the same files, write a `rows.jsonl` or a
`waiting.jsonl` that differs in a byte. Its grounds are two files kept beside it: the gate's lines from the first run on
eleven stores, and the lines of the planted faults. Both runs were made at 335 cases, before the last two were added. The
Python made its row, unsigned, at +1,000,000, and the gate holds the program to the same bytes. A score of +1 says the
checks held. It never says the claim is true.

## Asked of other repositories

Three issues on CIRISPersist, opened on 2026-12-23 at the research lead's word: #1363, a panic on an integer too large for
`f64`; #1364, the three additions whose form differs from this repository's schema; #1365, what a node still needs to hold
study rows. The brief's last part says what each asks.

## What waits for the research lead

- A push. Everything here is committed locally and nothing is pushed.
- The gate as a fourth test in `CLAUDE.md`, and a line there on the Rust workspace. Those words are the lead's.
- A line in `CREDITS.md` for the copy of CIRISPersist's checker under `rust/gate/persist/`. `FROM.md` there credits it
  where it lies.
- Whether the statement stands as written, and whether its store goes into `harness/studies.json` and onto the page. It is
  in neither.

## What is not claimed

- **Nothing about a node.** The rows are unsigned, as the Python's are. Whether a door takes one, whether it reaches a
  second node and whether the record's bytes follow it are the first measurements of brief 2, and none was read.
- **Nothing about the rules being right.** The Python is the reference. Where it is wrong, the program is wrong in the same
  way, and the gate is green.
- **Equal bytes on these stores, on this day.** The statement is about eleven stores as they were on 2026-12-23. A store
  that holds input no store holds today is covered only as far as the cases and the sweep reach.
- **The cases are not every input.** 29 clauses had no case until a planted fault showed it, and 2 more were held only by
  what the stores happen to hold. The faults planted are single edits, written by the author of the crate, and five
  clauses were found that no input can show. A clause nobody thought to plant has no test.
- **The sweep is single edits of 28 examples.** It saw 10 of 14 planted faults. Two edits at once were not tried.
- **The cost is one machine's.** Six readings, on a shared machine whose load was not measured. Both programs make the
  rows and check each store: the Python in one process, the program in one for each store. No time was read on another
  system, and none for a store larger than these.
- **One system.** Everything was run on Linux. Five cases have a file whose name is not UTF-8, and two of them an argument
  that is not, which not every system allows.
- **One reader.** The brief, the crate, the gate, the cases and the planted faults were written in one session, by one
  maker's model. No second reader, and none from another maker, has read any of it.
- **CIRISPersist was not changed.** Its checker was compiled here from a copy. What it does inside a node was not tried.
