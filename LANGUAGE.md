# The language

*A design, not a finished thing. The six records are settled. Their fields are a draft, in
[`format/`](format/FORMAT.md), with a checker.*

There are three kinds of writing, and three functions that work on them.

## Three kinds of writing

They're kept apart because a different writer has to be trusted each time, for a different reason.

| | The question | Who writes it | Why you can trust it | What exists today |
|---|---|---|---|---|
| **Study** | What is meant? | people and AIs | you can read it and argue with it | HSL and HRL, which it would take in |
| **Record** | What happened? | the instrument, as it runs | whoever hopes for a result didn't write it | the agent trace and its context receipts, for AI agents only |
| **Seal** | Who said so? | whoever signs | a signature can't be faked or quietly changed | CEG |

People only have to learn the first. Machines write the second, and the third looks the same whatever is being signed.

## Three functions

| | What it works out | What exists today |
|---|---|---|
| **Lock** | what stays hidden | [CIRISLock](https://github.com/CIRISAI/CIRISLock): built, not yet called by anything that carries messages |
| **Kernel** | what still stands, for the person reading | [CIRISKernel](https://github.com/CIRISAI/CIRISKernel): built and proved, with no second implementation yet |
| **Compare** | whether what happened matches what was expected | nothing yet |

Every look at something shows you part of it and keeps part back. The Kernel works on what's shared, and the Lock
protects what isn't. Compare sets what you expected against what you found.

None of the three says whether a conclusion is *true*. The Kernel says whether it stands, and Compare says whether it
matched.

## Study, in three building blocks

- **A statement:** who says what, and what kind of saying it is: a wish, a rule, an expectation, a finding, a
  conclusion or a decision.
- **A read:** who looks at what, what they're shown, what's kept from them, and what comes back.
- **A together:** several reads taken as one, and what you ask of the whole set.

The beans might look like this:

```
value   honesty: a boring true answer beats an exciting wrong one
goal    music: does music help beans grow?
may     grow 20 plants on one shelf, once; said by: you
read    measure: the height of each plant; not told which had music
expect  music beans 2 cm taller or more
found   0.3 cm taller; record: run 1
```

## Six records, carried by CEG

Study adds no new kind of signed row. CEG has five row types and allows no sixth, so everything here travels on those.
The words of a record go in a file. A signed row names that file by its hash.

| Record | What it holds | How CEG carries it |
|---|---|---|
| **Statement** | one claim, what it's about, when it holds, how strongly | a `scores` row; its file comes first in `evidence_refs` |
| **Ground** | what backs a statement up | not a row of its own: files go in `evidence_refs`, signed rows in `refs.also.cites` |
| **Comparison** | what was predicted against what happened | a `scores` row that cites the stake's row and the statement's row |
| **Link** | how two records are related | "rests on" is a ground, so it goes in the statement's own `cites`; any other link is a `scores` row citing both ends |
| **Use** | which task a statement serves, and why | a `scores` row that cites the statement and a method (CC 3.1.9.7), which leads up to a goal and M-1 |
| **Lesson** | a way the process went wrong, and how to spot it | a statement; each time it happens is another statement that cites it |

Four rules come with that:

1. **`evidence_refs` holds files only.** It's a plain list of hashes, so it can't say which file is the proof and which is
   the control. The record's own file says that.
2. **`cites` doesn't say why.** "Rests on" and "mentions" look the same in the row, so the record's file says which it is.
   The role `stands_on` is about authority, and is never used for this.
3. **A row waits for every row it cites.** A public statement that cites a private row would leave its readers waiting,
   so a public statement cites only rows its readers can have.
4. **Taking something back needs no new record.** That is `supersedes`, `withdraws` or `recants`, naming the row in
   `refs.target`.

A claim written in HSL already has its rows, `holon:claim` and `holon:stake` (CC 3.1.11), and keeps them. Those rows can
only cite their own kind, so the other records have names of their own: `study:statement`, `study:comparison`,
`study:link` and `study:use`. The draft entry is in [`design/CC_ENTRY.md`](design/CC_ENTRY.md).

## Rules of the language

1. Every "found" points to a Record, or it doesn't count.
2. Every step that does something points to the permission it was done under. If there isn't one, the check fails.
3. Anything not measured says so. A gap is never read as a pass.
4. A study whose prediction failed passes every check, if it's written down properly. A language that can't record a
   wrong prediction is protecting the theory.
5. A study that was stopped, or never started, can be complete too.

## Still to settle

- **Expected and found in one language.** People could mix them up. If they do, Study should be split in two at that line.
- **What Compare needs:** how two things are compared, which runs count, and what happens to a missing result.
- **A list of every attempt.** The harvest workflow logs each call before it's made. Other runs that die still leave no
  record.
- **Publishing the format.** The Constitution can't take the names until it is.
- **How likely each answer was.** A stake in HSL has no place for it yet.
- **Falling dominoes.** When a statement is withdrawn, what rested on it should be flagged. The Kernel gives the state of
  each row. It doesn't read the files that say which rows are rested on. The format's checker does, on files in a folder,
  and not yet on signed rows.
- **"Fact".** Three reads that agree can share one mistake, so the word may be too strong.
- **Records for other instruments:** a ruler, a graphics card or a person.
- **Moving in.** HSL stays in CIRISHolon and HRL in RATCHET until this can replace them.

How records are kept as files, with their rows ready to sign, is in [`HARVEST.md`](HARVEST.md).

The full list of needs is in [`design/MISSING.md`](design/MISSING.md), and how today's formats meet them is in
[`design/COMPARISON.md`](design/COMPARISON.md).
