# The language

*A design, not a finished thing. Nothing here is frozen, and there is no checker yet.*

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
- **A list of every attempt.** Runs that die leave no record today.
- **Falling dominoes.** When a fact is withdrawn, what rested on it should be flagged. Whether the Kernel can
  do this for a study hasn't been checked.
- **"Fact".** Three reads that agree can share one mistake, so the word may be too strong.
- **Records for other instruments:** a ruler, a graphics card or a person.
- **Moving in.** HSL stays in CIRISHolon and HRL in RATCHET until this can replace them.

The full list of needs is in [`design/MISSING.md`](design/MISSING.md), and how today's formats meet them is in
[`design/COMPARISON.md`](design/COMPARISON.md).
