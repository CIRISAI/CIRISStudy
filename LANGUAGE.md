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
   so a public statement cites only rows its readers can have. A row does not wait for its file. A reader that can't
   fetch a file has no evidence for the record, and the row is taken all the same.
4. **Taking something back needs no new record.** That is `supersedes`, `withdraws` or `recants`, naming the row in
   `refs.target`. It acts on the signer's own rows for that record, and on no one else's.
5. **The Constitution never reads a record's file.** No row is refused for what its file holds. Whether a record is
   well formed is for the format's checker and for the reader, and what a node finds is its own report beside the row.

A claim written in HSL already has its rows, `holon:claim` and `holon:stake` (CC 3.1.11), and keeps them. Those rows can
only cite their own kind, so the other records have names of their own: `study:statement`, `study:comparison`,
`study:link` and `study:use`. The Constitution took the four names as CC 3.1.12, published on its `rc24` branch at
`5134916d` on 2026-12-20. The registration is provisional, because the format is not frozen.
[`design/CC_ENTRY.md`](design/CC_ENTRY.md) keeps the draft that was sent, and says where the published entry differs.

What happens to a row once it is signed is the mesh's, and not Study's. Its signer chooses who receives it. Each
reader's trust set decides whose records count. A room's moderation reaches a row placed in it as it reaches any other
row there (CC 3.1.12). Study adds no rule of its own to any of the three.

### When a record is taken back

*Decided by the research lead on 2026-12-21: CEG settles this already, and Study inherits it.*

When a statement is taken back, what rested on it needs another look. This was listed as open, under the name "falling
dominoes". Study adds nothing of its own for it. Each part is already in CEG:

- **The taking back is a row.** `supersedes`, `withdraws` or `recants`, naming its target (CC 2.4.1). For the four
  `study` families it acts within the signer's own rows for that record (CC 3.1.12, "Taking a record back").
- **Whether a row is live is a named answer of the Kernel.** *State* says of any row that it is admitted, withdrawn,
  recanted or superseded (CC 2.7.5). It is worked out each time, because a later row can change it.
- **What a row names can be followed to its end.** The Kernel has an operator for it, the closure over what rows name
  (CC 2.7.4). A `study` row names the rows it cites, and the record's file says which of them it rests on.

So what falls is worked out by a reader, each time, and is never stored. Start at the row that was taken back, and follow
`rests_on` through the files. `format/study.py falls` does this for files in a folder.

CC 3.1.12 draws the line in these words: "A row that cites a record taken back keeps its own state. Whether the citing
record is still supported is a question for a reader of the blobs, and no rule of this document answers it." So a fall is
never the state of a row, and no node marks it. It is the reader's own report, made from rows CEG keeps and files the
rows name. A reader that works from signed rows, and not from a folder, is still to be written: it is a tool, and it
needs no new rule.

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
  record. A blind author's log of what its harness loaded and what it opened is such a list for one author.
- **Freezing the format.** The Constitution took the four names on 2026-12-20 (CC 3.1.12). The registration stays
  provisional until `ciris/study/0` is frozen. When to freeze it is the research lead's decision.
- **How likely each answer was.** A stake block's `chance.ANSWER` lines hold it, in CIRISHolon's stakes since
  2026-12-19. `harness/bank.py` reads that block where a plan has one. None of the 289 runs listed at `fd430a56` has
  one, and no comparison written from CIRISHolon has a chance. The first that do are RATCHET's: 50 of the 91 written on
  2026-12-21 for its Models experiments, each from a number in the plan's own words (`harness/stakes.py`).
- **"Fact".** Three reads that agree can share one mistake, so the word may be too strong.
- **Records for other instruments:** a ruler, a graphics card or a person, or a model used as a judge, as in RATCHET, where
  the second instrument is a second judge or a person, and its prompt is a sheet.
- **Moving in.** HSL stays in CIRISHolon and HRL in RATCHET until this can replace them.

How records are kept as files, with their rows ready to sign, is in [`HARVEST.md`](HARVEST.md).

The full list of needs is in [`design/MISSING.md`](design/MISSING.md), and how today's formats meet them is in
[`design/COMPARISON.md`](design/COMPARISON.md).
