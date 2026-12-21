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

The records written on 2026-12-21 for CIRISOntology and RATCHET were read by models of one maker only, so none of them can be high. They
are not on the page yet.

Where a study is a series of attacks, it's medium when the last one found no break, and high when somebody from outside has attacked it too.
Where it isn't, `harness/conclude.py` draws the answer from the study's statements. Each point of it names the statements it rests on, and the
answer has the confidence of its weakest point. A check that hasn't been done is never
shown as passed. That rule is from [CIRISGrace](https://github.com/CIRISAI/CIRISGrace).

It's built with the parts of [RATCHET's explorer](https://github.com/CIRISAI/RATCHET/tree/master/docs/explorer). `ui.js`, `styles.css` and
`holon-draw/` are byte copies from RATCHET at `8e3ae80b35cd036cf9808e4339863af2457f97e8`, and aren't edited here. `page.css` holds what this page
adds. `board.js` draws the step-by-step board from plain data and knows nothing about statements, so another explorer can use it.

The files in `data/` are written by `harness/page.py`, with code only. To see the page on your own machine:

```
python3 -m http.server -d docs 8000
```

Answers stay in the browser until they're saved as `decisions.json`. `flow.py decide RUN decisions.json` then takes the ones for that run, if each was
made on the wording the run still has. Without a file, it keeps what the checks agree on and lists what waits.
