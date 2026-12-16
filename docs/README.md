# The explorer

A page for following a finding from its plan to a person's decision.

| View | What it answers |
|---|---|
| Today | Can these findings be used yet? What waits for a person, what's new, and what's in the way. |
| Engine | How one statement got here, step by step. Keep it or leave it out. |
| Runs | What each harvest did, what it cost, and which planted mistakes it caught. |
| Questions | Every study and statement, to search. |
| More | The map, what each step is shown, the lessons, and the instructions given to the models. |

A check that hasn't been done is never shown as passed. That rule is from [CIRISGrace](https://github.com/CIRISAI/CIRISGrace).

It's built with the parts of [RATCHET's explorer](https://github.com/CIRISAI/RATCHET/tree/master/docs/explorer). `ui.js`, `styles.css` and
`holon-draw/` are byte copies from RATCHET at `8e3ae80b35cd036cf9808e4339863af2457f97e8`, and aren't edited here. `page.css` holds what this page
adds. `board.js` draws the step-by-step board from plain data and knows nothing about statements, so another explorer can use it.

The files in `data/` are written by `harness/page.py`, with code only. To see the page on your own machine:

```
python3 -m http.server -d docs 8000
```

Decisions stay in the browser until they're saved as `decisions.json`. Then `flow.py decide RUN decisions.json` takes the ones for that run. It
checks that each was made on the wording the run still has.
