# Going forward

What CIRISHolon wrote for going forward with Study: its account of the steps, its checklist, its proposal, and the tools and
workflows it runs them with. Brought byte for byte from CIRISHolon's `main`. The two documents came on 2026-12-21, read at
`0aa4577b`. The rest came on 2026-12-22, read at `5c405b3f`, where the two documents are the same bytes.

[`from_holon.tsv`](from_holon.tsv) names all 41 files: where each was in CIRISHolon, its sha-256, and the commit that last
changed it there. `python3 harness/test_store.py` checks that each is still those bytes and that nothing else is in this
folder. None is edited here. A change is made in CIRISHolon and brought again.

| Here | What it is |
|---|---|
| [`PROCESS_FORWARD.md`](PROCESS_FORWARD.md) | the eleven steps as six plans ran them on 2026-12-18 and 2026-12-19, with the incident behind each rule that was added |
| [`CHECKLIST.md`](CHECKLIST.md) | one page of yes and no: before a freeze, during a run, after it, and in the paper |
| [`PROPOSAL.md`](PROPOSAL.md) | what CIRISHolon asked Study to take: the new text of the steps, and six additions to the format, each for Study to decide |
| [`TOOLING.md`](TOOLING.md) | what in the tools is general, what is CIRISHolon's, the keys a second project sets, and what CIRISOntology and RATCHET each need |
| [`tools/evidence/`](tools/evidence) | 33 files: 26 modules for Node with no dependencies, their configuration, and two notes. They read Study's stores and a project's tree, and print what stands under each task, claim and paper result. `HANDOVER.md` lists every view |
| [`workflows/`](workflows) | four scripts for Claude Code's Workflow tool. `study-forward.js` is the eleven steps in four stages: plan, run, conclude and learn. It refuses its run stage without a freeze commit. The other three list and write owed theorems, save a day's results and look at each task again, and sort the claims of one document |

The short form of the added rules is in [`../PROCESS.md`](../PROCESS.md). The records that work left are in
[`../fields/nature/holon-forward/`](../fields/nature/holon-forward), taken in by `harness/forward.py`.

## What they are written in

JavaScript. The tools are ES modules for Node (`.mjs`), with one shell script. The workflows are JavaScript for the Workflow
tool. Study's own harness and its format checker are Python. The research lead said on 2026-12-22 that Study's tools are to
move to Rust, and that Study is in time to become a module of CIRISServer, as CIRISStatus is today. So these are kept as
they came, as what a port starts from, and are not being rewritten in Python.

## Running them from here

Node 22 ran them. There is nothing to install. They read. `graph.mjs` also writes `graph.jsonl` into the forward folder it
is given, unless it is told `--no-write`.

```
node forward/tools/evidence/test.mjs
node forward/tools/evidence/graph.mjs --no-write --tree ~/CIRISHolon --store fields/nature/holon \
     --forward ~/CIRISHolon/study/forward --record kernel.wgsl.step1.scope
```

Tried on 2026-12-22 from this copy, with Node 22.23, Study's stores as they are, and a checkout of CIRISHolon at `5c405b3f`:

- The tools' own tests: 81 of 81 pass.
- On `fields/nature/holon`, each of these views ended without an error: `--record`, `--task`, `--task --brief`, `--falls`,
  `--orphans`, `--since`, `--milestones`, `--goals`, `--owed`, `--predictions`, `--short`, `--weak`, `--clusters` and `--paper`.
- On `fields/models/ratchet`, with RATCHET's checkout as the tree and CIRISHolon's configuration unchanged: `--record`,
  `--falls`, `--orphans` and `--since`. The views that follow a plan were not tried there. RATCHET has no questions file.

That a view ended without an error says it ran. What each printed was not checked against anything.

Not tried: the pictures (`--picture` and the rest, which need Chrome), `--appendix`, the Lean views, `paper_land.mjs`, and the
four workflows. A workflow needs a Claude Code session, and running one is the research lead's decision.

## What is weak

- **They need a checkout of the project.** The plan, the Lean files, the results documents and the forward folders are read
  from the project's own tree, in its layout: `study/forward/<experiment>/records/`. Study holds the same records in one
  folder, `fields/nature/holon-forward/store/records/`, and the tools do not read that.
- **The configuration is CIRISHolon's.** `tools/evidence/config.json` names its plan, its milestones and its Lean files.
  `TOOLING.md` lists the names still written into the code, which have to move to the configuration before a second project
  can use the tools unedited.
- **The workflows hold the paths of the machine they were written on.** They will not run elsewhere as they are.
- **One count differs.** `--since 2026-12-01` lists 5,757 records of the forward store. Study's copy holds 5,874. Of the 117
  it leaves out, 101 are in `paper.clean`, and 16 are in `found.a9a.local_state_2` in files named in other letter case than
  their ids. Why was not looked into.
