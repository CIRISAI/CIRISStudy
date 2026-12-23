# What the pins of brief 2 hold

`design/briefs/NODE.md` is the brief, and this file is the shape of what its part 4.11 calls the scripts and the pins.

| file | written by | what it is |
|---|---|---|
| `scripts.json` | `harness/pin_node.py` | the scripts: what is done, call by call |
| `stores/` | `harness/pin_node.py` | the folders a script copies into a node's home. Their row files are made by `harness/store.py` |
| `cases.json` | the referee, `rust/node/referee` | the pins: every value after every call |
| `pins.sha256` | the referee | the SHA-256 of every other file under this folder, at any depth, as `sha256sum` writes them, in the bytewise order of their paths. A path is written from this folder, with no `./` before it |

Do not edit `scripts.json`, `stores/` or `cases.json` by hand: run the program that writes them.

The referee has two commands. `referee pins [--pins DIR] [--to OUT]` runs the scripts of `DIR/scripts.json` with the
homes of `DIR/stores` and writes `cases.json` and `pins.sha256` in DIR, or in OUT where it is given. DIR is this folder
unless given. `referee run SCRIPTS --stores DIR --to FILE` runs the scripts of any such file with the homes of DIR and
writes their pins to FILE. Neither changes a file under `stores/`: a node's home is a new folder elsewhere.

## `scripts.json`

One object, written with an indent of one space.

| member | what it is |
|---|---|
| `spec` | `ciris/study-node-pins/0` |
| `keys` | for each key a script uses, its seed as decimal text, and its identity reference: the `iss` of 4.2 |
| `scripts` | the scripts, in order |

**A key** is made from one byte, its seed: the Ed25519 half from 32 bytes each the seed, and the ML-DSA-65 half from
the same 32 bytes. The gate makes each key so and holds it to the reference `keys` gives. The referee takes the
reference as given. A key is a node's, a node's owner's, or loose.

**A script**

| member | what it is |
|---|---|
| `name` | a name no other script has |
| `about` | what it is for, in plain words |
| `nodes` | the nodes, each with a name |
| `calls` | what is done, in order. Calls are counted from 0 |

**A node**

| member | what it is |
|---|---|
| `name` | its name in the script |
| `key` | the seed of its key |
| `composite` | false where the node's signer has no ML-DSA-65 half: such a node has no `iss`. True where it is left out |
| `owner` | the seed of its owner's key, or null: a node with no owner binding |
| `home` | the folder under `stores/` whose files are copied into the node's new and empty home before the first call, a link followed and never copied as a link. Null: the home starts empty |

When a script begins, each node holds its own key record, where it has an `iss`, and its owner's key record and its
own owner binding, where it has an owner. It also holds the key record and the owner binding of every other node of
the script, and the key record of that node's owner. It holds no other key record and no study row. A node knows no
loose key until a call gives it one.

In the gate a node is an engine with its store in memory, made as `design/briefs/node_trial/study_trial.rs` makes one
in `p14`. A key's record is made as that file's `party` makes one.

## A call

Every call is an object. Its first member says what it is. A PATH is written with `/` and is taken from the node's
home. `T0` below is 1790000000000.

**`{"start": NODE, "config_text": TEXT}`** The file `study/stores.json` is written in the node's home with TEXT, and
the module is made anew on the node: it reads its configuration (4.3) and holds nothing. Without `config_text` the
file is removed where it is there. In TEXT, `{home}` stands for the node's home: whoever writes the file puts the
home's own path, with every link resolved, in its place. In the three files of 4.9 that path is written back as
`{home}` before a file is pinned or compared. A home's path has no character that JSON writes with a backslash.

**`{"round": NODE, "at": T}`** A round (4.4) on the node, whose clock gives T. It may have:

- `door`: a list of rules. A rule is `{"record": R, "answer": A}`, where A is `error`, `pending`, `other` or `row`,
  and with `error` it has a `text`. In this round the put of a row whose payload's `record` is R is not made: the door
  answers as the rule says, an error with the text given, and with `row` a row whose id is 32 bytes each 0x07, which
  is no statement's. A rule answers every such put of the round.
- `stop_after`: a number N. The flag says stop once N puts have been made in the round, and with 0 from its start. A
  put that a rule answers is not made, and is not counted.
- `lines`: `{"store": P, "text": TEXT}`. TEXT is handed to the round for the store whose path the configuration
  writes as P (4.4, "Lines handed to a round").

**`{"edit": NODE, "in": PATH}`** Files of the folder PATH are changed, and nothing else is done. It may have:

- `put`: a list of `{"path": P, "text": TEXT}` or `{"path": P, "hex": HEX}`. The file P, taken from the folder, is
  written with those bytes, over what was there. Folders above it are made.
- `remove`: a list of paths, each a file that is removed.
- `rows`: true or false. Where true, PATH is a store, and after the changes its `rows.jsonl` and `waiting.jsonl` are
  made again by `ciris-study` (`Store::open`, then `Store::make`), which does not refuse.

**`{"sign": SEED, "to": [NODE, ...]}`** A statement is signed by hand with the key SEED and put through the door of
each node named, in order. `to` may be empty. It has:

- `type` and `family`: the row type and the family given to `draft_row`. `kid` and `iss` are the key's, as 4.2 gives
  them for a node's.
- `sub`: a text, the `sub` given to `draft_row`. It may be left out where `row` has a `record`, and the `sub` is then
  that text. A call whose `row` has no `record` has a `sub`. Where a call has both, the `sub` given is the row's,
  whatever its `record` is. Until the mend of 2026-12-23 a call had no such member, and the `sub` was the key's
  `iss`.
- `row`: the payload's members, as below.
- `known`: true or false, and true where it is left out. Where true and the key is loose, the key's record is put
  through each node's door before the statement. A loose key's record is a `user`'s, from 0 and with no end.

The payload is one CBOR map by the rules of 4.2. It has `author`, the key's `iss`, and one member for each of these
that `row` has:

| member of `row` | the payload's member |
|---|---|
| `asserted_at` | `asserted_at`, an unsigned integer |
| `cohort_scope`, `dimension`, `record`, `spec` | the same name, a text |
| `score` | `score`, an integer |
| `evidence_refs` | `evidence_refs`: an array with one `[-16, 32 bytes]` for each entry, which is 64 hex digits |
| `cites` | `refs.also.cites`: one row reference for each entry, in the bytewise order of their encodings |
| `prev` | `refs.prev`: one row reference |
| `target` | `refs.target`: one row reference |

`refs` is there where `row` has `cites`, `prev` or `target`. Its entries, and those of the payload, are in the bytewise
order of their encoded names.

**A row named in a script** is `[C, I]`: the row signed I-th, counted from 0, in call C of the same script. For a
`sign`, I is 0. It may also be 64 hex digits: an id given outright, which may be no row's.

**`{"put": NODE, "row": [C, I]}`** The statement of that row, as it was signed, is put through the node's door.

**`{"carry": NODE, "to": NODE}`** What the first node holds is carried to the second. First every key record the first
holds is put through the second's door. Then, for each study row put through the first's door in this script, in the
order of its first put there, and once each in this carry: where the first node's store says the second node may
receive it (`may_receive`, asked for the second node's `iss`), its statements as the first holds them are put through
the second's door.

**`{"refresh": NODE}`** What is held is brought up to date (4.6), outside a round.

**`{"read": NODE, "view": V}`** The read of a view, written (4.7), as the module holds the view. V is `node` or
`commons`.

**`{"get": NODE, "path": [PIECE, ...]}`** A `GET` to the node's routes (4.8). The request's path and query are the
pieces joined. A piece is a text, taken as written, or `{"row": R}`, the 64 hex digits of the id of a row named as
above.

## `cases.json`

One object, written by the rule of 4.1, as one line.

| member | what it is |
|---|---|
| `spec` | `ciris/study-node-pins/0` |
| `scripts` | for each script, in order, `{"calls", "name"}`: one pin for each call, in order |

**A pin** is an object with these members.

| member | on | what it is |
|---|---|---|
| `files` | every call | for each node of the script, by its name: `{"records.jsonl", "report.json", "wanted.jsonl"}`, each the file's text as it is after the call, or null where the file is not there |
| `signed` | every call | the rows signed in the call, in order, each `{"id", "payload", "taken"}`: the row's id and its payload's bytes in hex. In a `round` they are the rows the module handed to the door's put, and `taken` is false where a rule of `door` answered that put. For a `sign` it is the one row, and `taken` is true. Empty otherwise |
| `carried` | `carry` | the ids of the rows the first node says the second may receive, in the order carried |
| `read` | `read` | the text |
| `status` | `get` | the status, a number |
| `type` | `get` | the content type, or null |
| `body` | `get` | the body as text, where the type is `application/json` |
| `row` | `get` | where the type is `application/cose`: the id of the row whose statement the body is |
| `body_hex` | `get` | where the type is `application/octet-stream`: the body's bytes in hex |

## What the gate holds to a pin

After each call the gate compares what the node did with the pin: the rows the module signed, by payload and id and in
order; the door's answer to each; the three files of each node; the read; and a request's status, content type and
body. For `row/ID` it takes the row id of the statement served. For a `sign` and a `put` it holds that the door
answers with no error, and for a `carry` that the store's `may_receive` picks the rows pinned.
