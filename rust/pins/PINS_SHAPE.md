# What `cases.json` holds

Written by `harness/pin_rows.py cases`. Do not edit it by hand: run that command again. `design/briefs/ROWS.md` is the brief.

`pins.sha256` gives the SHA-256 of `cases.json`, of this file, of the three files of the reference and of the 28 examples
the cases are made from. `sha256sum -c pins.sha256`, run in this folder, checks them.

## The file

| member | what it is |
|---|---|
| `spec` | `ciris/study-pins/0` |
| `python` | the version of Python that ran the reference |
| `cases` | the cases, in the order they were written |
| `known_differences` | the record files that CIRISPersist's checker and this one answer differently, and why |

## A case

| member | what it is |
|---|---|
| `name` | a name no other case has |
| `about` | what the case is, in plain words |
| `covers` | the parts of the brief it is a case for: `4.2.3` is line 3 of part 4.2, `rows.2` is step 2 of making the rows, `checking.1` is line 1 of checking, `refusal.unreadable` is a refusal |
| `withholds` | the names of part 4.6 that this case comes near and does not give |
| `steps` | what is done, in order, in a new and empty folder |

## A step

Every path is from the case's folder and is written with `/`.

| step | what is done |
|---|---|
| `{"copy": FILE, "to": PATH}` | a file of the repository is copied to `PATH` |
| `{"put": PATH, "text": TEXT}` | `PATH` is written with `TEXT` as UTF-8, over what was there |
| `{"put": PATH, "hex": HEX}` | `PATH` is written with the bytes `HEX` gives |
| `"here": true` on a `put` | each `{here}` in the bytes is first replaced by the full path of the case's folder |
| `{"put_named": HEX, "hex": HEX}` | a file is written whose path, in bytes, the first `HEX` gives. For a name that is no UTF-8 |
| `{"link": PATH, "to": TARGET}` | a symbolic link at `PATH`, with `TARGET` as its text |
| `{"mkdir": PATH}` | a folder |
| `{"remove": PATH}` | a file is removed |
| `{"run": ARGS, ...}` | the program is run with `ARGS`, in the case's folder. Each `{here}` in an argument is the full path of the case's folder. An argument written `{"hex": HEX}` is the bytes `HEX` gives: for one that is no UTF-8 |

Folders that a path needs are made.

## What a command has to do

One of three things.

- **Print and write.** `out` is the lines it prints, each followed by a line feed, with the full path of the case's folder
  written `{here}`. `ends` is the number it ends with. `wrote` gives each file it made or changed, with the SHA-256 of
  its bytes. `made` is the folders it made. It changes nothing else.
- **Refuse.** `refusal` is the one line it prints to standard error, or `refusal_begins` is how that line begins, where the
  rest is the system's own words. It prints nothing else, ends with 3 and writes nothing.
- **Say how it is used.** `"usage": true`: it ends with 2, prints nothing to standard output and writes nothing.

## Where the contract came from

| `reference` | what it says |
|---|---|
| not there | the reference, run with the same arguments in the same folder, did exactly this |
| `"ends with an error of its own"` | the reference stopped with an error of its own. The refusal is the brief's, part 4.11 |
| `"rows without --to, in a copy of the store"` | the reference has no `--to`. Its `rows`, run in a copy, made these two files |
| an object | what the reference did here. The program is asked for something else, and `differs` names the choice of the brief that says so. Where the command has a `stand_in`, what it is asked for is what the reference does once the file named there holds the text given, which neither program can read |

Where the reference printed bytes that are no UTF-8, `out_hex` holds them in place of `out`.
