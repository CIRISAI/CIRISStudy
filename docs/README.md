# The graph page

A page for walking the evidence graph: studies, the files each one used, and the statements drawn from it.

It is built with the parts of [RATCHET's explorer](https://github.com/CIRISAI/RATCHET/tree/master/docs/explorer). `ui.js`,
`styles.css` and `holon-draw/` are byte copies from RATCHET at `8e3ae80b35cd036cf9808e4339863af2457f97e8`, and aren't edited here. `page.css` holds
what this page adds.

`data.json` is written by `harness/page.py`, with code only. To see the page on your own machine:

```
python3 -m http.server -d docs 8000
```
