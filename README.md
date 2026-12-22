# CIRISStudy

**A careful way to find things out, with people in charge of it.**

CIRISStudy exists so that a claim has grounds, a step has permission, and a person can always say stop.

*This is a draft. The process grew out of a working project. CIRISHolon reports that six of its registrations went
through the eleven steps in order on 2026-12-18 and 2026-12-19, and that five of the steps asked too little. The steps
were amended from that account on 2026-12-21. Study hasn't checked the account against the records. The record format
has a checker that runs. It isn't frozen.*

## Five rules

1. **If in doubt, stop.** When something is missing, unclear or unmeasured, the answer is "you may not go on".
2. **Permission is narrow, and it runs out.** It says which step, how far, and who said yes. Finishing one step never
   permits the next.
3. **Ask first whether to ask.** Some questions should be left alone, for now or for good. "No" is an answer, and the
   reason gets written down.
4. **A person can always halt it.** Nothing can switch that off ahead of time.
5. **Stopping counts.** It's written down with the same care as a finding.

## What it looks like

Say you want to know whether music makes bean plants grow faster. You write down every possible answer before you look.
Someone who hasn't seen your work tries to find holes in the plan. You seal it, grow the beans, and measure them three
times. Then you open the envelope and say only what you earned.

The whole thing is eleven steps, told with the beans, in [`PROCESS.md`](PROCESS.md).

Work that was done before any of this existed gets its own route, the [harvest](HARVEST.md). It goes back to the original
record, lists what was tried, and brings out the findings with their evidence attached.

## Trying it

```
python3 format/study.py check format/examples
python3 format/study.py table format/examples
python3 format/test.py
```

That needs Python and nothing else.

## What's here

| File | What it is |
|---|---|
| [`PROCESS.md`](PROCESS.md) | the eleven steps, the thirteen things you write down, and the six things you can do with them |
| [`LANGUAGE.md`](LANGUAGE.md) | how to write it all down so that a person can read it and a computer can check it |
| [`HARVEST.md`](HARVEST.md) | how past work becomes records: eight fields, eight steps, and the order of work |
| [`format/`](format/FORMAT.md) | the record format, its checker, and real findings written in it |
| [`harness/`](harness) | the workflow that writes and challenges records, and the store that keeps them |
| [`fields/`](fields) | what each harvest has found so far |
| [`forward/`](forward) | what CIRISHolon wrote for going forward: its account, its checklist, its proposal, and the tools and workflows it runs them with, each copied with where it came from |
| [`docs/`](docs) | the page for exploring it: <https://cirisai.github.io/CIRISStudy/> |
| [`CREDITS.md`](CREDITS.md) | whose ideas these are, and which credits have been checked |
| [`design/`](design) | the working papers: what's missing, what exists already, and an outside review |

## What it won't do

- **It doesn't do research by itself.** Models write and challenge records in fixed steps, and a person settles disputes and says where to go next.
- **It can't tell whether a claim is true.** It checks that a record is complete and that its parts agree.
- **It can't hold back anyone who doesn't use it.**
- **It hasn't been shown to work.** Whether it catches more mistakes than a simpler way is the first thing to test.

## Why "Study"

It's a plain word. Behind it is an old idea: Thomas Aquinas called the good kind of wanting to know *studiousness*, and
[counted it as a form of self-restraint](https://www.newadvent.org/summa/3166.htm).

Philosophers would call this an epistemology, an account of what it takes to know something.

## Licence

GNU AGPL-3.0, in [`LICENSE`](LICENSE).
