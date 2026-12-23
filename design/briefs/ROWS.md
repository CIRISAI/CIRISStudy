# Brief 1: a store's rows, made in Rust

Build mode. The research lead's word of 2026-12-23, as CIRISHolon's `BUILD_MODE.md` quotes it: "We can stop pre-registering
stakes etc... since we know it works, we are in build mode." That file was read on CIRISHolon's branch
`claude/laughing-heisenberg-jrdlp6` at `932ffe3b`, and this brief has its seven parts. Two more words of the lead set the
direction. On 2026-12-22: Study's tools move to Rust, and Study becomes a module of CIRISServer. On 2026-12-23: the statements
are to live as CEG statements on the mesh, replicated by their owner's usual replication, and able to be shared.

This file is the first capability's basis, its exact build and its tests. It is edited in place as the build learns. Nothing of
it is built when it is first written. It was built on 2026-12-23: [`ROWS_RESULTS.md`](ROWS_RESULTS.md) holds what was read, and
what the build changed here after it began.

## 1. What it does

One Rust crate, `ciris-study`, reads a store of Study records and writes the row each record becomes. It does what
`format/study.py check` and `harness/store.py` do today, and its output is theirs to the byte: `rows.jsonl`, `waiting.jsonl`
and every line the two programs print.

It comes first because every later step signs, sends or shows exactly these rows. A row says its signer ran the format's checks
on a record. A node can say that only if the node can run the checks, and today only Python can.

- **The demo.** `study store rows fields/nature/holon/store --to OUT` writes two files whose digests are the committed files'.
  The same holds for each of the ten stores that hold records. `study check format/examples` prints the 29 lines the Python
  prints.
- **Commands.** `study check FOLDER [--also FOLDER...]`, `study store add STORE FOLDER...`,
  `study store rows STORE [--to DIR]`, `study store check STORE`.
- **The library.** `read` (bytes to a value), `fits` (a value against the schema), `check` (a folder's answers), and `Store`
  with `open`, `add`, `make` and `check`. Nothing in `read`, `fits` or the rules touches a file or a clock, so the same code
  builds where a node has no operating system under it (`wasm32-unknown-unknown`). CIRISPersist's CI holds its node build to
  that target.

Not in this capability:

- signing a row, putting it through a node's door, keeping its record where a peer can fetch it, and reading a signer's
  records back: brief 2, the module;
- the page, built from the rows a node holds: brief 3. `study.py table` and the surprise in bits go with it;
- `study.py falls`. What has to be looked at again when a record is taken back is settled by CEG (the lead, 2026-12-21);
- CIRISHolon's forward tools, which are JavaScript: brief 4;
- the harvest tools that call models. No brief yet: whether they move at all is the research lead's decision.

## 2. Basis and justification

**What the build stands on.**

| what | number | where |
|---|---|---|
| The four row names are registered, and the entry says what a row holds | type `scores`; `score` +10^6 or −10^6; `spec` and `record` of 1 to 128 bytes; `evidence_refs` led by the record's own digest, then each file the record cites, in the record's order | CIRISConstitution `rc24`, CC 3.1.12, published at `5134916d`; read again at the branch's head `3fd6b192` on 2026-12-23 |
| The Python store already writes, for each record, the members of that entry that need no key: `dimension`, `spec`, `record`, `score` and the digests, in the entry's order | 15,648 rows, 28 of them at −1; 2,298 records wait | the ten stores at CIRISStudy `e2bc0e7d` |
| Made again by the Python on 2026-12-23, each store's two files are the committed bytes | 20 files of 20 | the table of stores below |
| Every record held fits the schema and breaks no rule that one record alone can break | 17,974 of 17,974 | `format/study.py` on each file alone: 17,946 in stores, 28 examples |
| The records are plain | deepest nesting 6; 388,944 strings and 2,254 integers and no other kind of value; longest file 14,224 bytes; no `\u` escape | counted on 2026-12-23 |
| The stores are plain | every entry of a `records` folder is a file named for its record's id: 17,946 of 17,946. `files.jsonl`: 5,817 lines, 615 with a `path`, no digest twice in one file | the same count |
| What is written is plainer | every string in a row or a waiting line is an id, a digest, a `spec` or a fixed name: lower-case ASCII letters, digits and `_ . : / -`. No byte over 127 and no backslash in any `rows.jsonl` or `waiting.jsonl` | the schema, and the same count |
| The schema is small | 18 words. 7 patterns, each anchored at both ends, with its classes written out (`[0-9]`, never `\d`). 99 values under `const` and `enum`, every one a string. `minimum` twice, each beside `type: integer`. `uniqueItems` twice, each on a list that only strings fit. The only integers in a record are a comparison's `runs.planned` and `runs.finished` | `format/study.schema.json`, sha256 `4a619d24…931c5c` |

**The reference** is the Python at `e2bc0e7d`: `format/study.py` (sha256 `5c5832fd…546376`, 304 lines) and `harness/store.py`
(`988d258c…fdc060`, 146 lines), with `format/test.py` (64 checks) and `harness/test_store.py` (23). It was run by Python
3.13.18. One run on this machine, each store in a copy:

| store | records | rows | at −1 | waiting | seconds |
|---|---|---|---|---|---|
| `nature/holon` | 6,069 | 5,836 | 0 | 233 | 10.63 |
| `nature/holon-forward`, which stands on the two stores beside it | 5,874 | 3,943 | 28 | 1,931 | 7.87 |
| `nature/ontology` | 2,773 | 2,773 | 0 | 0 | 2.80 |
| `conduct/ratchet` | 814 | 814 | 0 | 0 | 0.23 |
| `models/ontology` | 674 | 674 | 0 | 0 | 0.28 |
| `agreement/coherence-ratchet` | 542 | 542 | 0 | 0 | 0.18 |
| `nature/coherence-ratchet` | 517 | 517 | 0 | 0 | 0.17 |
| `models/ratchet` | 305 | 305 | 0 | 0 | 0.14 |
| `nature/holon-documents` | 259 | 125 | 0 | 134 | 0.06 |
| `agreement/ratchet` | 119 | 119 | 0 | 0 | 0.03 |
| all ten | 17,946 | 15,648 | 28 | 2,298 | 22.5 |

`secrecy/lock` has a store with 277 files listed, no record and no `records` folder. It is the eleventh store the gate reads.
The build's own statement (choice 11) made a twelfth on 2026-12-23, `method/study`, with one record.

**The arithmetic that sizes it.** Profiled on the largest store, about 70% of the Python's time is one rule,
`scored_twice_under_one_rule`, which reads every record for each of 1,157 comparisons and writes a key for each pair: 2.7
million keys. A table built once gives the same answer in one pass. Most of the rest is `fits`. CIRISPersist's checker, which
reads the schema with a general library, took the 17,974 files in 1.8 s on this machine. So the build's budget is seconds, and
part 6 gives it a bar.

**What is already built elsewhere**, read on 2026-12-23. Nothing in this table was run.

| where | what it holds for Study | what it does not hold |
|---|---|---|
| CIRISPersist `v63.3.0` (`ec5b228f`), 2026-12-21 | `schema::study`: `check_row` (a row's own members), `check_record` and `check_blob` (a node's report on a record it holds), and a schema it vendored | no producer of a study row, no read of one, nothing that serves a record's bytes, and nothing that calls the three checks. Its Kernel is 0.8.3 |
| CIRISKernel `0.9.0` (`54c3d51`), 2026-12-22 | `study::door`: four refusals of a row. `study::read`: one signer's record for each `dimension` and `record`, as one head, ended, or no answer. The four families may be placed at self, a family, a room or the commons, and any registered key signs | 0.8.3 and 0.8.4 hold none of it. There `place` answers `FamilyUnknown` for a family its table lacks |
| CIRISPersist `v63.4.0` (`9467cc96`), released on 2026-12-23. When this brief was first written it was the branch `pin-63.4.0` (`cbd59f5`) | pins Kernel 0.9.0 and CIRISVerify 26.1.0. Its own claim `CLM-study-rows` says the row check is not wired into the statement door, and that it waits for the Kernel to place the four families | `schema::study` is the same bytes as at `v63.3.0`, and nothing calls it, nor the Kernel's `study::door` and `study::read`. It presents a row as naming a blob only where the row is a file's or one of the two manifests'. Still no producer |
| CIRISServer | the module seam is in the 0.7 line as in 0.5: `Adapter`, `AdapterContext`, `serve_with_adapter` | `main` is 0.5.255 on persist `v61.4.4`. The newest release, `v0.7.6`, pins `v63.2.1`. Branch `next/0.7.7` (`0cef7e4`) pins `v63.3.0`: the first server that carries the study checks, on a Kernel that does not place a study row. Later the same day the branch was at `81369eac`, on the files of `v63.4.1`: [brief 2](NODE.md) stands on that |
| CIRISStatus `a2048f2` | the pattern: a module in a crate of its own | it stands on server `v0.5.206`, where a row is a JSON envelope written by `emit_attestation_self`. From persist 62 that call answers `Unsupported`. A row is drafted, signed (`Engine::sign_draft`) and put through `Engine::put_edition2_statement` |
| CIRISHolon branch `claude/laughing-heisenberg-jrdlp6` (`932ffe3b`) | `BUILD_MODE.md`, its first brief (`engine/kernel/briefs/CLOCK.md`), five results files | no new Study record. `study/forward` holds the 5,874 records copied here at `0aa4577b`, and two new folders of review notes. The water tiers are in its register, in `ciris/hsl/0` |

**The two checkers do not agree.** CIRISPersist's `check_record` was run on 2026-12-23, its source file unchanged (sha256
`99156c11…c63c17`), built outside CIRISPersist with the library versions of its lock file and the features of its manifest. No
bar was set beforehand, and the guess made before the first run, hundreds of refusals, was wrong.

- Over the 17,974 record files it takes 17,972 and refuses 2, both as `study_record_schema`. Both are examples here:
  `holon.thirds_are_charge.test`, an owed test, and `holon.local_state.content.frozen`, a comparison sealed by a freeze.
- The cause: both sides added the six forms of CIRISHolon's proposal, apart, and wrote three of them differently. Here
  `owed.group` is a list, and `owed.registered` is required and is a list of references or `missing`. There `group` is one
  word, and `registered` is text or one reference and may be left out. Here a freeze names its `audit`, each reader's `model`
  and each reader's `ref`, as a value or `missing`, and a verdict is one of four words. There the three may be left out and a
  verdict is any text. Here `paper.mark` may be `missing`.
- The other way round: the two records CIRISPersist's own tests use for the additions do not fit the schema here.
- No record in a store uses one of the six forms yet. All 8 uses are in examples. So the 17,946 agree today, and the first
  owed test or freeze that is written going forward will not.
- Of the 27 names a failing record can be given here, 15 are the same there, 4 differ in the name only, 3 that one record
  alone can break are here and not there (`owed_state_does_not_fit`, `mark_without_its_ground`,
  `replay_does_not_say_what_was_compared`), and the 5 that read another record are here only, as its notes say.
- Sixteen records were made from one example that both take, `ontology.grammar_question.t5`, one edit each. CIRISPersist's
  checker takes `3.0` and `3e0` where an integer is asked, and a file that uses a name twice. The Python refuses all three.
  The Python reads half of a surrogate pair written as an escape, and CIRISPersist's refuses it.
- **An integer of 310 digits stops CIRISPersist's checker with a panic.** The panic is in the `jsonschema` library
  (`keywords/type_.rs:497`, "Numbers always fit in u64/i64/f64 without arbitrary-precision"): `serde_json` is built with
  `arbitrary_precision` and `jsonschema` without it. With 309 digits, which still fit `f64`, the record is taken. The
  Python reads both, as it reads any integer of up to 4,300 digits. At `v63.4.0` nothing in CIRISPersist calls
  `check_record`, and this was not tried inside CIRISPersist. The library is asked the same question on the path of its
  trace doors (`check_trace_format`). That was read and not tried.

**Three faults in the Python store**, each tried on 2026-12-23 in a store made for it. None touches a store held: no record
held is of these kinds.

- `add` of a record that does not fit the schema, or that starts with a byte-order mark, copies the file in and then stops
  with `KeyError`. Every later run stops the same way until a person takes the file out.
- `add` of two files that give one id different words stops at the second, with the files before it already written.
- A record file put into `records` under a name that is not its id stops `rows` with `KeyError`. A record in a folder inside
  `records` is read by the checker and gets no row and no line in `waiting.jsonl`.

## 3. Choices made here

Each is for the research lead to overrule.

1. **Rows before the module.** The other order is the module first, signing the rows the Python already writes. It is not
   taken for two reasons. No released server can hold a study row yet, so the module could not be shown working on a release.
   And the rows a node signs should be rows that node can make.
2. **The code lives in this repository, under `rust/`.** One workspace. The crate is `ciris-study`, its program `study`.
   The module of brief 2 is a second crate beside it, `ciris-study-node`, as CIRISStatus is a crate of its own. The root of
   the repository gains nothing but that folder. Briefs are kept in `design/briefs/`.
3. **Study's checker is the reference, and CIRISPersist's is the second opinion.** CC 3.1.12 names the study repository as
   steward of the format, and a row's score is its signer's word that the format's checks held. Those checks include the five
   rules that read another record: 28 rows are at −1 today for one of them. So the crate takes the names and the forms that
   are here, and the gate reads CIRISPersist's answer beside it and prints every difference.
4. **The crate reads JSON and the schema itself**, with no general library for either. Three lines of 4.2 are not what
   `serde_json` does (a name used twice, `NaN`, the depth), and a general schema library takes `3.0` for an integer. The
   crate has two dependencies, `sha2` and `regex-lite`, so that CIRISPersist could depend on it.
5. **Where the Python stops with an error, the crate refuses, and writes nothing.** The three faults of part 2:
   - `add` reads every file it is given before it writes one, and writes all of them or none;
   - a record that cannot be read, or does not fit the format, is refused by `add` and by `rows`;
   - an entry of `records` that is not a file named for its record's id is refused. Four cases pin it: a file whose
     name does not end in `.json`, a folder, a name that is no id, and two records each in the file named for the other.
6. **Five more differences from the Python, on input no store holds.** In each the crate refuses.
   - Half of a surrogate pair written as an escape makes a file unreadable. The Python reads it. CIRISPersist's checker
     refuses it too.
   - More than 512 lists and objects open at once make a file unreadable. Python 3.13.18 reads 9,998 and calls the file
     `shape`. The file fails either way.
   - A line of `files.jsonl`, `rows.jsonl` or `waiting.jsonl` that uses a name twice is refused. The Python keeps the last.
   - A line of those files, or an `also.json`, with a member of another kind than a store writes is refused: a `digest`
     that is a number, an `evidence_refs` that is text. The Python goes on. Added on 2026-12-23, when the build met it.
   - A file name that is not UTF-8 is refused, and so is an argument that is not. The Python reads both.
7. **`rows` can write somewhere else** (`--to DIR`), so a gate reads a store without changing it. The Python writes in place.
8. **The program ends with 2 for a command it does not know and 3 for a refusal.** The Python's store ends with 1 for both,
   the second with a traceback.
9. **A copy of CIRISPersist's checker file and of its schema is kept under `rust/gate/persist/`**, byte for byte, with the
   commit they came from, for the second opinion. CIRISPersist keeps a copy of this format's schema the same way. The copy
   is credited where it lies. A line in `CREDITS.md` is the research lead's to write.
10. **The Python stays, as the reference, until the research lead retires it.** Fifteen files import `store.py`: fourteen
    in the harness and one loader under `fields/`. They move with their own briefs.
11. **The build's result is written as Study records too**, in the field Method: one statement that the two programs write
    the same bytes, with the run as its ground. It is the register's statement of `BUILD_MODE.md`, in this format, and the
    first rows the module of brief 2 would sign for Study itself. It is `study.rows_in_rust`, in
    `fields/method/study/store`. The lines of the gate and of the planted faults are kept beside it, under `runs/`, as the
    two files it names. They are of the run on eleven stores, made before that store was there.

## 4. Build, precisely

### 4.1 The files

```
rust/Cargo.toml             the workspace: study, gate, gate/stand-in, plants
rust/rust-toolchain.toml    1.97.0, as CIRISServer, CIRISPersist and CIRISStatus pin it. Edition 2021
rust/study/                 the crate ciris-study: the library ciris_study and the program study
  src/lib.rs
  src/json.rs               reading and writing (4.2, 4.9)
  src/schema.rs             fits (4.3)
  src/check.rs              a folder's records, references, the rules, the answer (4.4 to 4.7)
  src/store.rs              the store (4.8)
  src/main.rs               the commands and the refusals (4.10, 4.11)
rust/gate/                  the gate: a program of its own, with a JSON reader that is not the crate's
rust/gate/persist/          CIRISPersist's checker file and schema, and FROM.md, which says where they came from (choice 9)
rust/gate/stand-in/         a few lines in place of the one type that CIRISPersist's file names from CIRISVerify
rust/plants/                the planted faults: the program, and the list
rust/pins/                  cases.json, PINS_SHAPE.md and pins.sha256: the cases, and what the reference says of each
harness/pin_rows.py         runs the reference: writes the pins, says what it makes of each store now, and times it
harness/sweep_rows.py       asks both programs about a set of files made by rule: the second first measurement (part 6)
fields/method/study/store/  the build's own statement, and the two runs it names (choice 11)
design/briefs/ROWS_RESULTS.md   what was read, and what the build changed after it began
```

The crate depends on `sha2` and `regex-lite`. The gate depends on the crate, on the stand-in, and on `serde_json` and
`jsonschema` at the versions of CIRISPersist's lock file, with `sha2` and `hex`. The plants program depends on nothing.

The schema is `format/study.schema.json`, read into the crate when it is built. There is one copy, the format's.

### 4.2 Reading a file

A value is null, true, false, an integer, a number that is no integer, a string, a list, or an object. An object keeps its
members in the order they were written. From a file's bytes:

1. The bytes are UTF-8, strictly. A byte-order mark is not skipped, so a file that starts with one is unreadable.
2. The text is one JSON value as RFC 8259 has it, with white space (space, tab, line feed, carriage return) before and after
   and nothing else. Three more words are read, each as a number that is no integer, because the reference reads them:
   `NaN`, `Infinity` and `-Infinity`.
3. A name used twice in one object makes the file unreadable.
4. A character below U+0020 inside a string, not escaped, makes it unreadable. Any other character is taken as written.
5. A number written with no fraction and no exponent is an integer, compared by its value. `-0` is the integer 0. One of
   more than 4,300 digits, the sign not counted, makes the file unreadable. A number written with a fraction or an exponent
   is no integer, whatever its size.
6. `\uXXXX` twice, forming a surrogate pair, is one character. Half a pair makes the file unreadable (choice 6).
7. More than 512 lists and objects open at once make the file unreadable (choice 6).

Each line was tried on the reference on 2026-12-23. It does what the line says, but for the two that choice 6 names.

### 4.3 Whether a value fits a schema

When the program starts it reads the schema once and stops, naming what it met, where any schema inside it has: a word
outside the 18 (`$schema`, `title`, `$defs`, `$ref`, `type`, `const`, `enum`, `required`, `properties`,
`additionalProperties`, `oneOf`, `items`, `minItems`, `uniqueItems`, `minLength`, `maxLength`, `pattern`, `minimum`); a `type`
other than `object`, `array`, `string` or `integer`; a `const` or a word of an `enum` that is no string; a `minimum` without
`type: integer` beside it; `uniqueItems` on a list whose `items` is neither an `enum` nor a schema of `type: string`, itself
or by its `$ref`; a `$ref` whose last part names nothing in `$defs`; a pattern that `regex-lite` cannot read. The schema held
has none of these.

`fits(v, s)` for a value `v` and a schema `s`, in this order. "No" ends it.

1. `$ref`: the name after the last `/` is looked up in `$defs`. If `v` does not fit it, no. The other words of `s` are still
   asked.
2. `type`: `integer` asks an integer. `object`, `array` and `string` ask that kind.
3. `const`: `v` is that string. `enum`: `v` is one of them.
4. `oneOf`: `v` fits exactly one of them.
5. If `v` is an object: every name in `required` is a member. Where `additionalProperties` is `false`, every member's name is
   in `properties`. Every member named in `properties` fits its schema. That is the answer for an object.
6. If `v` is a list: it has at least `minItems` items. Where `uniqueItems` is true, no two of its strings are the same. Where
   `s` has `items`, every item fits it. That is the answer for a list.
7. If `v` is a string: its length, counted in characters, is at least `minLength` and at most `maxLength`. Where `s` has
   `pattern`, the pattern is found in `v` and `v` does not end in a line feed. That is the answer for a string.
8. Otherwise, where `s` has `minimum`: `v` is at least it. Step 2 has left only an integer to ask.

### 4.4 A folder's records

`load(folder)` reads every file under the folder, at any depth. A link to a file is read as the file. A link to a folder is
not entered. A folder that is not there, or that is a file, holds nothing. The files are taken in the order of their paths,
compared one name at a time from the folder down, each name by code point. It gives three things.

- `held`: the SHA-256, in hex, of every file's bytes, whatever its name.
- `recs`: the records by id. A file is a record file when its name ends in `.json` after at least one other character.
- `bad`: a record file that cannot be read is `unreadable`. One whose value does not fit the schema is `shape`. One whose
  `id` an earlier file already gave is `id_used_twice`.

A bad file is named by its path, written as Python's `pathlib` writes it: the folder's parts and then the file's, joined by
`/`. A part is what lies between two slashes. An empty part and a part `.` are dropped, and `..` is kept. One slash at the
very start is kept, exactly two are kept as two, and more are one.

### 4.5 References

`refs(x)` gives every reference inside a value, in the order written. An object that fits `$defs/ref` is given and not
entered. Any other object gives the references of each member's value in turn, and a list those of each item.

### 4.6 The rules

`recs` is every record the check may read: the folder's own, and those of the folders named after `--also`. A later `--also`
folder's record replaces an earlier one's of the same id, and the folder's own replaces both. A record is *held* when its id
is in `recs`.

For a statement `r`, with `s` its `strength` (none where it has none), `roles` the set of its grounds' roles, and, for a
ground `g`, `t` the held record whose id is `g.ref.record` (none where the reference names no record or it is not held):

| name | the record fails when |
|---|---|
| `strength_does_not_fit_kind` | `s` is not one its `kind` allows: `proof` proved; `fact` measured; `question` open; `definition`, `choice` and `lesson` none; `conclusion` measured, open or wager |
| `lesson_parts` | it has a `lesson` member and its kind is not `lesson`, or the other way round |
| `reported_without_source` | `held` is `reported` and no ground has the role `source` |
| `nothing_could_prove_it_wrong` | `held` is `asserted`, the kind is not `definition`, and it has no `wrong_if` |
| `ground_not_pinned` | `held` is `asserted` and a ground whose role is not `mentions` has a reference with a `place` member |
| `proved_without_proof` | `held` is `asserted`, `s` is proved, and no ground has the role `proof` |
| `measured_without_run` | `held` is `asserted`, `s` is measured, and no ground has the role `run`, `replay` or `rests_on` |
| `decided_by_on_something_settled` | it has `decided_by` and `s` is neither open nor wager |
| `owed_not_on_a_question` | it has `owed` and its kind is not `question` |
| `owed_without_decided_by` | it has `owed` and no `decided_by` |
| `owed_state_does_not_fit` | it has `owed`, and `owed.state` is `open` while `owed.registered` is not the `missing` form, or the other way round |
| `mark_without_its_ground` | `paper.mark` is `proved` and no ground has the role `proof`, or it is `replayed` and none has `replay` |
| `replay_does_not_say_what_was_compared` | a ground with the role `replay` has no `how` |
| `must_name_a_record` | a ground with the role `rests_on` or `case_of` has a reference with neither `record` nor `row` |
| `must_name_a_statement` | a `rests_on` ground has a `t`, and it is not a statement |
| `lesson_is_not_evidence` | a `rests_on` ground's `t` is a statement of kind `lesson`, and `s` is proved or measured |
| `rests_on_something_weaker` | a `rests_on` ground's `t` is a statement, and not a lesson where `s` is proved or measured, and either `s` is proved and `t`'s strength is neither proved nor none, or `s` is measured and `t`'s strength is open or wager |
| `case_of_names_no_lesson` | a `case_of` ground has a `t`, and its kind is not `lesson` |
| `joint_does_not_fit_readers` | one of its `reads` has `joint` equal to `single` with a number of readers other than one, or the other way round |
| `rests_on_itself` | following `rests_on` grounds that name records, from record to held record, comes back to `r` |

For a comparison `r`, with `scored` true where its `state` is `scored`:

| name | the record fails when |
|---|---|
| `match_does_not_fit_state` | it is not scored and has `match` or `effect`; or it is scored, has no `match`, and lacks `verdict` or `why` |
| `gap_without_reason` | it is not scored and has no `why` |
| `sealed_without_evidence` | `sealed` is not `unknown` and it has no `sealed_by` |
| `freeze_not_sealed_before` | `sealed_by` is an object and `sealed` is not `before` |
| `runs_missing_without_reason` | it is scored, `runs` has `planned`, `runs.finished` is less than `runs.planned`, and it has no `why` |
| `scored_without_a_run` | it is scored and `runs.finished` is 0 |
| `scored_twice_under_one_rule` | another comparison in `recs`, of another id, has the same `statement`, `stake` and `clause`: the same strings in the same members, in any order of members |

For a comparison or a use:

| name | the record fails when |
|---|---|
| `must_name_a_statement` | its `statement` has neither `record` nor `row`, or names a held record that is not a statement |

A link has no rule of its own. A record that fails nothing may wait:

| name | the record waits when |
|---|---|
| `record_not_held` | one of its references names a record that is not held |
| `file_not_held` | one of its references names a file whose digest is not in `held`, of the folder or of an `--also` folder |
| `row_not_checked` | one of its references has a `row` member |
| `no_method_yet` | it is a use and its `method` is the `missing` form |
| `tests_link_not_held` | it has `owed`, and no link in `recs` has the relation `tests` and this record as its `from` |

### 4.7 The answer

`check(folder, also)` gives one answer for each bad file of the folder, under its path: `fails`, with the one reason. It gives
one for each of the folder's records, under its id: `fails` with the names it fails, sorted, where there is one; else
`pending` with the names it waits on, sorted, where there is one; else `holds`. A record or a bad file of an `--also` folder
gets no answer. The bad files are entered first, so a record whose id is the same text as a bad file's path replaces it.

### 4.8 The store

A store is a folder: `records/ID.json`, `files.jsonl`, optional `also.json`, and the two files made from the rest,
`rows.jsonl` and `waiting.jsonl`. A store may have no `records` folder, and then it has no record.

**Reading its parts.**

- A `.jsonl` file is read a line at a time. A line ends where Python's `str.splitlines` ends one: at a line feed, at a
  carriage return, and at U+000B, U+000C, U+001C, U+001D, U+001E, U+0085, U+2028 and U+2029. An empty line is passed over.
  Every other line is one value by 4.2. A file that is not there has no line. Neither has one the system will not say is
  there, as for Python's `Path.exists`: a store given as the path of a file has no `files.jsonl`.
- `files` is `files.jsonl`, kept by `digest` in the order first seen. A later line with the same digest replaces the earlier
  one's value and keeps its place.
- `also` is the list in `also.json`. Each is a path from the store's folder, or, where it starts with `/`, a path as it is.
  A store named there gives three things, and its own `also.json` is not read: its `records` folder, as an `--also` folder of
  4.6; `rowed`, the `payload.record` of every line of its `rows.jsonl`; and `listed`, the `digest` of every line of its
  `files.jsonl`.
- The records are the files of `records`, each under the id its name gives. `add` and `rows` read each one (4.2), and it
  must fit the schema and give that id as its `id`. `check` reads names and bytes only.
- The rows and the waiting lines as they are found: every command reads each line of `rows.jsonl` and `waiting.jsonl`
  (4.2). Only `check` uses them. It requires of a row its `payload.record`, and its `payload.evidence_refs` and its `cites`
  as lists of text, and of a waiting line its `record` and its `why`. A row with no digest at all is refused where its
  record is held: there the reference stops with an error of its own.

**Adding.** For each folder given, in the order given, each entry directly in it whose name ends in `.json`, in the order
of their names by code point: it must be a file; its bytes are read (4.2); the value must be an object whose `id` fits
`$defs/id`; it must fit the schema; and a record already here under that id, or given earlier in this call, must have the
same bytes. A folder that is not there has no entry. When every file has passed, the rows are made, with nothing written
yet. Then `records` is made if it is not there, each file is written as `records/ID.json`, and the two files are written.
So a refusal met while the rows are made leaves the store as it was. `add` may be given no folder: it then writes the rows
again, and makes the store's folder and `records` where they are not there.

**Making the rows.**

1. `answers` is `check(records, [each also store's records, in the order of also.json])`.
2. For each record `i`, `why` is its reasons, with `file_not_held` taken out where every file it references is in `files` or
   in `listed`, the digest written `sha-256:` and then the hex. Its state is `holds` where its answer was `pending` and `why`
   is now empty, and else its answer with `why`.
3. `cites` of a record is the ids its references name, each once, sorted by code point.
4. `left` is every id, sorted by code point. Repeat: `ready` is the ids of `left`, in order, whose state is not `pending` and
   whose every cited id is in `done` or in `rowed`. If `ready` is empty, stop. A row is written for each id of `ready`, in
   order. Then they join `done` and leave `left`.
5. A row for record `i`, read as value `r`:
   `{"spec": "ciris/study-store/0", "payload": P, "cites": cites, "needs": ["author", "asserted_at", "cohort_scope",
   "signature"]}`, with a member `"checks"`, its reasons, where the record fails. `P` is `{"type": "scores", "dimension":
   "study:" + r.type + ":v1", "spec": r.spec, "record": i, "score": S, "evidence_refs": E}`. `S` is 1000000 where the state
   is `holds` and −1000000 otherwise. `E` starts with the digest of the record's bytes. Then comes the digest of each file
   `r` references, in the order of 4.5, where it is not in `E` already.
6. What is still in `left` waits: `{"record": i, "why": W, "cites": C}`, in order. `W` is its reasons, or
   `["cites_a_record_with_no_row"]` where it has none. `C` is its cited ids that are in neither `done` nor `rowed`.

**Checking.** After `add` and `rows` the rows and the waiting lines are the ones just made. For `check` they are read from
the store's two files. Each thing wrong is one line, in this order:

1. for each also store whose `records` is not a folder: `PATH: a store this one stands on isn't there`, the path written as
   in 4.4 from the store's folder as given;
2. for each row, in order, with `i` its record: `i: the record isn't the one its row names` where no record `i` is held or the
   first digest of `evidence_refs` is not its bytes'; then `i: cites C, which has no row before it` for each cited id that
   has no row above this one and is not in `rowed`; then `i: nobody says where D is` for each later digest of `evidence_refs`
   that is in neither `files` nor `listed`;
3. for each record with neither a row nor a waiting line: `i: no row, and no reason`. The records are taken in the order of
   their file names, `ID.json` by code point, which is not always the order of their ids;
4. for each entry of `files` that has a `path`, in order: `PATH: not the file its digest names`, where the store has no file
   at that path or its bytes hash to something else. The path is taken from the store's folder, or as it is where it starts
   with `/`, and it is printed as the entry has it.

### 4.9 Writing

A line of `rows.jsonl` or `waiting.jsonl` is one object and a line feed. An object's members are written in the order of
their names, by code point, at every depth. Nothing separates the parts but `,` and `:`. An integer is written in decimal. A
string is written between double quotes, as it is: the program stops, as on a fault of its own, if a string to be written
has a character outside `a` to `z`, `0` to `9` and `_ . : / -`. No rows makes a file of no bytes.

### 4.10 The commands

- `study check FOLDER [--also FOLDER...]`, with at least one folder after `--also`, prints one line for each answer, in the
  order of its key by code point: the answer's word, padded on the right with spaces to 8 characters, a space, the key, and,
  where there are reasons, `: ` and the reasons joined by `, `. Its last line is `N records: H hold, P pending, F fail`, with
  `N` the number of answers. It ends with 1 where an answer is `fails` or there is no answer at all, and else 0.
- `study store add STORE FOLDER...`, `study store rows STORE [--to DIR]` and `study store check STORE` each end by checking
  the store and printing `N records, R rows ready to sign, W waiting, F files`, with `N` the record files and `F` the
  entries of `files`. Then comes a line `  waiting  ID: REASONS` for each waiting line, the reasons joined by `, `, and then
  a line `  WRONG    ` and the words for each thing wrong. Where there is neither, one empty line is printed, as the Python
  prints it. Each ends with 1 where something is wrong, and else 0.
- `rows` writes `rows.jsonl` and `waiting.jsonl` in the store, or in `DIR` where `--to` names one.
- Anything else prints how to use the program and ends with 2. Those words are the program's own.

### 4.11 Refusals

Each stops the command, prints one line to standard error and ends with 3. But for the last, nothing has been written when
it comes.

| the line | when |
|---|---|
| `unreadable: NAME` | `add`: an entry given that is no file, or that 4.2 cannot read. `add`, `rows`: a record file of the store. Any command: a `.jsonl` file that is not UTF-8, a line of one or an `also.json` that cannot be read, or one that lacks a member the command uses or has it in another kind |
| `NAME has no proper id` | `add`: the value is no object, or its `id` does not fit `$defs/id` |
| `does_not_fit: NAME` | `add`, `rows`: the value does not fit the schema |
| `ID is already here and says something else: take the old one back first` | `add`: a record of that id is held, or was given earlier in the call, with other bytes |
| `not_a_record_file: NAME` | any command: an entry of `records` that is not a file named for an id and `.json`. `add`, `rows`: a record file whose `id` is not its name's |
| `not_a_store: PATH` | `rows`: the store's path is no folder: nothing is there, or a file is. `check` reads such a store as empty, as the Python does, and `add` makes the folder where nothing is there |
| `name_not_utf8: PATH` | any command: a file name that is not UTF-8, or an argument that is not |
| `cannot_read: PATH: WORDS` | any command: the system would not read or write something that is there, such as a `files.jsonl` that is a folder. `WORDS` are the system's own, so a pin holds only how the line begins |

`NAME` is the file's name for a file given to `add`, and its path inside the store for a file of the store.

The eighth was added on 2026-12-23, when the build met it. A `cannot_read` met while files are being written can leave some
of them written.

### 4.12 What the referee is

The Python at `e2bc0e7d`, run by Python 3.13. `BUILD_MODE.md` writes its referee first and its kernel second. Here the
referee was written first, by other hands, in another language, and has run every harvest. The crate is the thing built, and
it equals the referee with no tolerance: bytes of files and bytes of printed lines.

`harness/pin_rows.py` runs the reference in two ways.

- `pin_rows.py cases` writes `rust/pins/`: `cases.json`, `PINS_SHAPE.md` and `pins.sha256`. A case is its steps: the files
  to put in a new and empty folder, most of them made from the 28 examples with one edit each, and the commands to run
  there. With each command comes what the reference did: the lines it printed, the digest of each file it wrote and the
  number it ended with. No folder of cases is kept. `PINS_SHAPE.md` says what each member is. `pins.sha256` gives the
  digests of the other two, of the three reference files and of the 28 examples. Every name of 4.6 is given by at least
  one case and withheld by at least one. Every line of 4.2 and of checking, every step of 4.3 and of making the rows, and
  every refusal has a case. The program holds itself to that, and stops where a name or a part has none. On 2026-12-23
  there are 337 cases with 400 commands. An argument that is not UTF-8 is written as its bytes.
- `pin_rows.py stores --to DIR` writes nothing in the repository. For each store it writes under `DIR` what
  the reference makes of it now: the two files, the lines `study.py check` prints for its records with its also stores, and
  the lines `store.py check` prints. The gate runs it, or reads a folder it wrote (`--reference DIR`).
- `pin_rows.py time` gives the reference's time for F1.

`pin_rows.py` never runs the program being held. `harness/sweep_rows.py` runs both, for F2.

Where the reference ends with an error of its own, the pin says only that it did. For such a case the contract is 4.11: the
crate's line, its 3, and nothing written.

## 5. Done when

The gate is one program, `rust/gate`: `gate [--root DIR] [--study PROGRAM] [--python PROGRAM] [--reference DIR] [--skip
G1,G8]`. It prints a line a test, `green  G5  NAME` or `RED    G5  NAME: why`, and a last line with the count, and it ends
with 1 where a test is red. A test of many parts is a line a part: G2, G3, G4 and G6 a line a store, and G5 a line a case.
It is green twice, every line equal across the two runs but the cost's.

| test | green when |
|---|---|
| G1 the pins are the reference's | `pin_rows.py cases`, run again, writes the committed `rust/pins/` byte for byte, and `pins.sha256` checks |
| G2 the stores' rows | for each store, three things are the same bytes: what the reference makes now, the committed `rows.jsonl` and `waiting.jsonl`, and what `study store rows STORE --to DIR` writes |
| G3 the stores' answers | for each store, and for `format/examples`, `study check` prints the lines the reference prints now |
| G4 the stores hold | for each store, `study store check` prints the lines the reference prints now, and nothing is wrong in any |
| G5 the cases | for each case, each command prints the pinned lines, writes the pinned files and ends with the pinned number; or, where the reference ended with an error, refuses as 4.11 says |
| G6 the gate's own count | read with the gate's own reader, for each store: the rows and the waiting lines together are its record files, one each; each row's first digest is the SHA-256 the gate takes of that record's bytes; every cited id has a row above it or in a store it stands on; each score is +1000000 or −1000000, and −1000000 exactly where the row has `checks` |
| G7 the second opinion | CIRISPersist's `check_record`, compiled from the copy of choice 9, takes exactly the record files that this crate, reading each alone, neither calls unreadable nor ill-shaped nor fails on a rule both have; but for the files `cases.json` lists as known differences, which today are the two examples of part 2. The gate prints the count and each difference. The one type that file names from CIRISVerify is stood in for by a few lines that only its `check_row` reads. Here, and nowhere else, the gate calls the crate as a library |
| G8 the cost | part 6, F1 |

**Planted faults.** One program, `rust/plants`. Each fault is an edit of the crate's text that matches exactly once, built into
a copy of the workspace, and read by the whole gate but G1, which does not read the crate, and G8, the cost. A plant is
caught when any test is red. A plant that nothing catches is a missing case, and a case is added until it is caught. At
least one plant for each row of the tables of 4.6 (33), each line of 4.2 (7), each step of 4.3 (8), each step of making the
rows (6), each line of checking (4) and each refusal (8): 66 at the least. The program checks its own list first: every
edit matches once, no name is used twice, and each of the 66 has a plant. After each plant it compares every store's two
files with what they were, and stops if one has changed. On 2026-12-23 the list holds 255 plants.

No plant is written for a clause that no input can show. With the schema as it is there are four: `oneOf` asked as "at
least one"; a string's length counted in bytes; a number that is no integer inside a comparison's rule; and a line feed
at the end of a string that a pattern is asked of, which the pattern's own `$` already refuses. A fifth was planted, missed
and taken out: a folder's files sorted by the path the system gives, which the system compares part by part, as the crate
does. And three kinds of fault
are not planted because they could write into the repository's stores or never end: one that changes where `rows --to`
writes, one that makes `store check` write, and a loop without its end.

## 6. First measurements

| | the number nobody has read | estimate | bar, written before the run | if it is missed |
|---|---|---|---|---|
| F1 | the time to make the rows of all eleven stores: the median of five passes, each alone, with nothing else of the session running. A pass of the crate is the eleven commands `study store rows STORE --to DIR`, one after another. A pass of the Python is one process that makes the rows of all eleven and checks each store, as `store.py rows` does (`pin_rows.py time`) | under 2 s against about 22 s | a tenth of the Python's median, or less | the result is reported with where the time goes. The contract is not changed for speed |
| F2 | how many files, of a set made by rule, the two programs answer differently. The set: each of the 28 examples under each single edit of a fixed list, and the files of 4.2 one by one. The list: each member removed; a member added to each object; each value exchanged for each of `null`, `true`, `0`, `1`, `-1`, `1.0`, `""`, `"x"`, `[]` and `{}`; each word of an `enum` exchanged for each other; a line feed added to each string | none but the first two kinds of choice 6: half of a pair, and the depth | no difference outside those two kinds | each new kind is mended, or named in part 3 on the research lead's word, before the build ships |

`harness/sweep_rows.py` makes F2's set and asks both programs. An edited example is asked about twice: alone in a folder,
and in a folder with the other 27 examples as they are. The files of 4.2 are the files of the pinned cases that cover a
line of 4.2. Both numbers were read on 2026-12-23, and both bars were met: [`ROWS_RESULTS.md`](ROWS_RESULTS.md).

## 7. Tasks

1. This brief, shown to the research lead.
2. `harness/pin_rows.py`, the cases, and `rust/pins/`.
3. The crate: reading and writing, `fits`, the rules, `check`, the store, the commands.
4. The gate, green twice.
5. The planted faults, every one caught.
6. F1 by the protocol, and F2.
7. Ship in one batch: the results, with the finding first and what is not claimed last; the statement in the field Method
   (choice 11); the gate as a fourth test in `CLAUDE.md`, in the research lead's words. Then a push on the lead's word.

Tasks 1 to 6 are done, and of 7 the results and the statement. The line in `CLAUDE.md` and the push wait for the research
lead.

## The queue

A brief each. None is written.

2. **The module.** A crate, `ciris-study-node`, that implements CIRISServer's `Adapter` on the 0.7 line. It takes a store,
   and for each row, in the store's order, drafts the statement with the signer's name, the instant, the placement and the
   row ids of the rows it cites, has the node's key or its owner's sign it, puts it through the door, and keeps the record's
   bytes under it. It reads a signer's records back through the Kernel's `study::read`. Its first measurements, named now so
   that they are on record before anything of it is written: whether the door of a node on CIRISPersist `v63.4.0` or
   later takes a row of `study:statement:v1` drafted from this crate's payload; whether that row reaches a second node of
   the same owner under the owner's replication; whether the record's bytes reach it. From reading, the first two are
   expected to pass, and the third to fail until CIRISPersist serves the bytes a study row cites.
   [It is written](NODE.md), and it has the node's key sign. A trial ran before it: the door takes the row; the store
   says the owner's second node may receive it, and nothing was sent over a link; and at `self` a store takes no bytes
   for a study row.
3. **The page**, built from the rows a node holds and served by the module.
4. **CIRISHolon's forward tools**, as reads of the module.
5. **The harvest tools**, if the research lead moves them.

Brief 2 puts one brief before the page: a record's words, carried between nodes.

## Asked of other repositories

- **CIRISPersist.** Three issues, opened on 2026-12-23 at the research lead's word, against `v63.4.0`.
  - #1363: `jsonschema` is built without `arbitrary-precision`, and an integer too large for `f64` panics a type check.
    It asks for the feature, or for a refusal of an over-long number before a schema is asked. Closed the same day by
    `v63.4.1`, which builds the library with the feature.
  - #1364: three of the six additions have another form in this repository's schema. It asks CIRISPersist to take the
    schema, the four rule names and the three rules from here at a named commit, or to depend on this crate.
  - #1365: study rows on a node. The door, the bytes a row names, the read, and a producer.
- **CIRISServer.** Nothing yet. The module needs a release on a CIRISPersist that does the four things of #1365.
