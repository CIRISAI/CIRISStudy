# The explorer

A page for following each mission down to its studies, and each study down to its evidence: <https://cirisai.github.io/CIRISStudy/>

| View | What it answers |
|---|---|
| Mission | What is all this for? Each project's purpose in its own README's words, and how far its studies have got. |
| Fields | The same studies, by the kind of question they ask. |
| Needs you | Only what a person has to settle: a dispute, or a direction. |
| More | The harvest runs, a search of everything, the map, what each step is shown, the lessons and the instructions. |

A study is a question and everything done about it, however many reports that took. Its page gives the answer so far, what is promised, and each
round that led there. From a round, each finding opens to what was done about it, and each statement to how it was checked.

`harness/studies.json` says which reports belong to which study. The quotes in it are checked against the README they come from.

**Confidence** is set by code, from how far the checks reach:

| Confidence | When |
|---|---|
| high | It was tried, the tests pass when run again, and models from two makers agree. |
| medium | It was tried, and only one of those two checks has been done. |
| low | It's argued and not tried, or a test no longer passes. |
| none yet | Another maker's model objected, and the objection is still to be checked. |

A statement that is a project's own record has none of these. It is marked as its project's own record.

A statement that a person decided has no confidence set by code. It is shown as kept by a person, or as left out by a person, with what
the checks had left open. Under an answer, a kept one counts as low.

CIRISOntology is on the page since 2026-12-21, as a fifth mission. Its statements were read by models of one maker only, and its tests
have not been run again, so each is low: 2,067 of them, and 7 more that a person kept. Its 16 studies are a draft grouping, and their
questions are drafts.

CIRISHolon's own Study records are on the page since 2026-12-22: the 46 folders of `fields/nature/holon-forward/`, 2,416 statements,
under 12 studies of its mission that `studies.json` marks `own`. They are shown as they were written. No harvest here read them against
their sources, and nothing was run again, so a statement of theirs has no confidence and a study of theirs has no answer. What the page
gives for each is what its record says: what it stands on, what would show it wrong, its numbers, and the answer of the format's checker.
28 of them have a row that fails, each because it rests on something weaker. The 12 studies are a draft grouping, and their questions are
drafts.

Every comparison, link and tie to a task that a store holds is shown under the statement it is about: 2,412 comparisons, 2,951 links and
2,298 ties to tasks. A link is under each of its ends. Where an end is a comparison, the link is under the statement that comparison is
about. A link that a decision took back stays, marked so, and is counted apart. A study's page counts what is tied to its statements, each
record once. The search has a way to show the statements a rule was set beside, those that missed a rule, those linked to another, and
those tied to a task.

A statement that a link on record counts against shows those links first, and how each was read. For the links of a harvest,
`harness/retie.py against` is the count. A link among a project's own records that corrects or contradicts a statement counts against
it by the format's rule, and is shown as its project's own record with no decision on record: no reader here was shown it. 102 of
CIRISHolon's own links are of those two kinds. 98 count against a statement on the page: 96 against 64 of its own statements, and 2
against 2 that a harvest wrote. The other 4 end at a place or at a comparison. A link says how two statements stand to each other. It
never says which is right, and it changes no confidence.

Where a study is a series of attacks, it's medium when the last one found no break, and high when somebody from outside has attacked it too.
Where it isn't, `harness/conclude.py` draws the answer from the study's statements. Each point of it names the statements it rests on, and the
answer has the confidence of its weakest point. A check that hasn't been done is never
shown as passed. That rule is from [CIRISGrace](https://github.com/CIRISAI/CIRISGrace).

It's built with the parts of [RATCHET's explorer](https://github.com/CIRISAI/RATCHET/tree/master/docs/explorer). `ui.js`, `styles.css` and
`holon-draw/` are byte copies from RATCHET at `8e3ae80b35cd036cf9808e4339863af2457f97e8`, and aren't edited here. `page.css` holds what this page
adds. `board.js` draws the step-by-step board from plain data and knows nothing about statements, so another explorer can use it.

The files in `data/` are written by `harness/page.py`, with code only. `index.json` is read first. The other three are read when
a view first needs them: `history.json` holds how each harvested statement was checked, `own.json` the rest of each record that is a
project's own, and `ties.json` the comparisons, links and ties to tasks. It reads each run's working state, which is not in the repository.
`harness/replay.py` makes a run's state again from its log, where the log is kept and the run was made with the `flow.py` at hand. For a
run with no state on the machine, what the data already built says of it is carried as it is, and the run's panel says so. On 2026-12-21
the three CIRISOntology runs were read from state made again, and the 13 earlier runs were carried from the data built on 2026-12-18.

To see the page on your own machine:

```
python3 -m http.server -d docs 8000
```

Answers stay in the browser until they're saved as `decisions.json`. `flow.py decide RUN decisions.json` then takes the ones for that run, if each was
made on the wording the run still has. Without a file, it keeps what the checks agree on and lists what waits.
