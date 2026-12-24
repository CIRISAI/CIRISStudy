# Files the records cite, kept here

802 files that the stores' records reference and no store here holds. They are other repositories' own work, and
none is edited here.

| Repository | Files | What its `LICENSE` file is |
|---|---|---|
| [CIRISAI/CIRISHolon](https://github.com/CIRISAI/CIRISHolon) | 687 | GNU Affero General Public License, version 3 |
| [CIRISAI/CIRISOntology](https://github.com/CIRISAI/CIRISOntology) | 98 | GNU Affero General Public License, version 3 |
| [CIRISAI/RATCHET](https://github.com/CIRISAI/RATCHET) | 17 | GNU Affero General Public License, version 3 |

This repository carries the same licence. The copy is kept by the research lead's word of 2026-12-24.

- `blobs/` has each file under its SHA-256, 13,906,705 bytes in all. The bytes are as they were fetched.
- `files.tsv` names each with one place it came from: its repository, a commit and a path. It also names the stores
  whose records want the file. A file can be at more places than one: the stores' own `files.jsonl` have them all.

## Why

A store holds a file's digest and the places it was found at. The bytes stay in the repository they belong to. A
host may drop a commit that no branch holds, and CIRISHolon freezes a stake, which is a plan's rule written before
its result, on a branch. With a copy here, what a record cites can still be read and held to its digest if a place
is lost.

## Using them

`study-words gather --to DIR` (`rust/node/words`) fills a folder with what the stores want, and asks no source for a
file that the folder already has. Keep DIR outside this repository: `pack` writes every record there too.

    mkdir DIR && cp -r gathered/blobs/. DIR/
    study-words gather --to DIR fields/*/*/store
    study-words pack --to DIR fields/*/*/store

On 2026-12-24 the first of the two printed `802 wanted: 802 already there, 0 copied, 0 fetched, 0 missing`, with no
source given and so without the network.

`python3 -I harness/gathered.py check` says what the stores want beside what is kept. A store that grows can come to
want a file that is not here, and nothing fetches it by itself. Then `gather`, given a `--source` for the file's
repository, fetches it into DIR. It is copied into `blobs/`, and `python3 -I harness/gathered.py list` writes the
list again. `harness/test_store.py` holds every file to its name and to the list, and the list to the stores' lines.

## What was done, and what is weak

- **Fetched** on 2026-12-24 by `study-words gather`, by git, from the three repositories at github.com. A file was
  kept only where its SHA-256 is the digest a record gives. Each was hashed again when it was copied here.
- **The licences** were read as the `LICENSE` file of each repository: CIRISHolon at `5c405b3f`, CIRISOntology at
  `16273e2` and RATCHET at `8e3ae80`, the newest this machine had. No file among the 802 was read for a note of its
  own about a licence.
- **Looked for by code, in the files' words:** a line that claims an owner, a line that names a licence, and
  anything in the shape of a key. Nothing in the shape of a key was found, and no file says that rights are
  reserved. Seven files name an outside dataset and its licence, CC BY 4.0 or public domain: six plans and an
  amendment to one. They describe that data. All 802 sit in the three repositories' own folders for experiments,
  runs and proofs, and none was seen to be an outside dataset. A search of words is not proof that nothing here is
  from outside.
- **Nobody read the files for this copy.** The harvests read the reports among them, as each store's records say.
- **Complete on 2026-12-24, and no later:** 802 of the 802 that the twelve stores wanted that day.
