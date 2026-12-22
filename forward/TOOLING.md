# The tooling: what is general, what is CIRISHolon's, and what a second project sets

*Read at CIRISHolon `6dcb090d` (`tools/evidence/`, `Audit/`, `study/workflows/`, `study/forward/`), CIRISStudy
`77074cf`, CIRISOntology `origin/main` at `16273e2` (2026-12-08), and RATCHET's README on GitHub on 2026-12-19 plus
Study's own RATCHET harvests (at RATCHET `8e3ae80b`).*

The evidence tool is `tools/evidence/graph.mjs` and its modules: Node `.mjs`, no npm dependencies, about 30 files.
It reads Study's record format (`ciris/study/0`) and store format (`ciris/study-store/0`), a project's repository
tree, and `tools/evidence/config.json`. It writes only `graph.jsonl` into the forward store, and not with
`--no-write`. `tools/evidence/HANDOVER.md` lists every view.

## What is general

These parts read only Study's formats or file shapes that any project using the forward process will have.

| Part | Files | What it does | Needs from a project |
|---|---|---|---|
| The store reader and graph | `chains.mjs`, `graph.mjs` | reads Study stores and forward stores; one edge per use, link, ground, comparison; queries `--record`, `--file`, `--digest`, `--theorem`, `--falls`, `--orphans`, `--since` | the stores' paths |
| Clusters | `clusters.mjs` | groups statements that are one finding, exact then near | a claim id prefix, words too generic to join on |
| Leg weights | `legs.mjs` | weighs each claim's support and what counts against it, by fixed rules printed with every view: links that support, test, repeat; corrects and contradicts against; qualifies from a proved or run result as support with scope; nothing from a superseded draft; **replayed** where two runs' outputs are equal | the claim source, the classes drawn grey |
| Runs | `runs.mjs` | finds every results document, its registration, whether it was frozen, its gate table, each rule's answer in the registration's own answer words, and the independent read | file naming, the folders to search |
| Met | `met.mjs`, `met.json` | a task counts as met only when it was run, read after the independent read, and every clause of its plan row is covered by something code checks (a declaration with no `sorry`, a file, a rule answered, a gate green) | the ties, written by hand and checked by code |
| Predictions | `predictions.mjs` | frozen registrations not yet read, split into those decided by nature and those decided by an instrument; sealed ones by their head only | the words that mark a measurement of nature |
| The paper | `paperview.mjs`, `appendix.mjs`, `paper_statements.sh`, `study/forward/paper.clean/make_records.mjs` | reads each numbered result's mark and marker, writes a Study record per result, weighs it; generates appendices F, C, P, D at a commit | the paper's path, the record prefix, a question per registration for Appendix P |
| Stages | `stages.mjs` | puts each task, claim and experiment at one of six stages: define, derive, identify, prove, predict, explain | the stage rules (printed by `--stage`) |
| Study's chain of goals | `study.mjs`, `goals.mjs` | reads Study's `harness/studies.json`, `docs/data/index.json`, `harness/conclusions.json`, read only; hangs the project's milestones under Study's studies, never merged with Study's own answer | the project's mission id in Study |
| Pictures | `taskpic.mjs`, `picture.mjs` | self-contained SVG, PNG by headless Chrome; red, amber and green kept for strength alone (a test fails on any other use) | the Chrome path |
| Owed tests | `owed.mjs` (on main) | reads the owed-test records back: a test line and tag under each identification and prediction in `--paper`, and `--owed` grouping every owed test as math, computation, measurement; it weighs no leg | the record prefix |
| Landing a paper | `paper_land.mjs` | lands papers in the one order that keeps every citation true (a rehearsal that commits nothing unless the papers, their PDFs and the project's gates pass; the records rebuilt at a clean commit and committed alone; then every appendix generated at the records' commit, pasted, the PDF rebuilt, the papers committed together) and checks landed papers at a commit or a tag: the appendices name one clean commit in the history, only the papers differ since, the body is the same there, every commit a record cites holds the same body, the PDF names the same commit | `paper_land.records`, `paper_land.statements`, `paper_land.gates`; the two marker lines of a paper |
| Tests | `test.mjs` | 81 tests on fixtures in a temporary folder | none |
| The registration audit | `Audit/prereg_audit.py` (ported from CIRISOntology's) | refuses a freeze: every named proof resolves, every mistake touched is cited, every gate row has a numeric criterion or EXACT, every plant names where it acts | the mistake register's path, the Lean folder |
| The pre-review check | `Audit/prereview_check.py` | checks a draft's own arithmetic before readers are asked: regions, plants landing where they must, branches covering every outcome | none beyond the convention |
| The claims audit | `Audit/claims_audit.py` | every formal claim in the papers has a ledger row saying what Lean holds: PROVED, NARROWER, ABSENT, RUN, OWED; it plants faults in itself (`--self-test`) | the ledger and source list |
| The forward workflow | `study/workflows/study-forward.js` | Study's eleven steps as a workflow script in four stages: `plan` (steps 1 to 4, ends at the freeze), `run` (5 to 8; refuses to start without a freeze commit), `conclude` (9), `learn` (11); each handoff is a `ciris/study/0` record checked by Study's checker; agents run on a named model through one wrapper | the task, the repository, the store, the study |

## What is CIRISHolon's

- **The plan tree.** `GANTT.md`, its task ids (`task_pattern`, `[A-G]\d+[a-z]?`), milestones M1 to M5, the route to
  M4 (`path.*`, `focus.*`, `group_order`), the re-evaluation record (`gantt_reevaluation.json`), the M1 close-out
  (`closeouts`).
- **The steelman claim records.** `steelman.` ids keyed by line of `STEELMAN.md` (`clusters.claim_prefix`,
  `legs.claim_source`), `steelman_evaluation.json`, `steelman_gantt_delta.json`, `weak_links.json`.
- **The short chain.** `short_chain.*` and `chain2.*`: one page and one Lean theorem holding the whole chain.
- **The Lean layout.** `lean/CIRISHolon/Module.lean`, the root `lean/CIRISHolon.lean`, `lean/Audit/AxiomAudit.lean`,
  the duplicate list on a branch (`clusters.lean_duplicates`), and `clusters.lean_inputs` (how the chain's Lean
  inputs are classed).
- **The kernel tiers.** `clusters.machines`, the kernel benchmark registration, and the campaign rule that every run
  names its kernel tier.
- **The mistake register.** `conformance/gravity/MISFITS.md`, read by the audit.
- **Lists of this project's words.** `predictions.nature_words` (arXiv, NuFIT, PDG, DESI, ...),
  `appendix.questions` (one plain question per registration), `clusters.generic_names`.

## The config keys a second project sets

Every key below is in `tools/evidence/config.json` today.

| Key | What it says | A second project gives |
|---|---|---|
| `store_default`, `also`, `forward_default` | where the harvested and forward Study stores are | its field folders in Study, its forward store |
| `task_pattern` | how a task id is found in a use's `task` | its plan's id form, or its issue numbers |
| `questions`, `focus.*`, `group_order` | the questions and the milestone shown first | its questions file (Study's `path.py` writes one) |
| `path.plan`, `path.target`, `path.reevaluation` | the plan document and its target | its plan, roadmap or issue list |
| `task_lists` | other lists of tasks | none, or its own |
| `disputed` | Study's lists still waiting for a person | the same lists for its field |
| `claim_rows` | signed claim rows | its rows, if any |
| `clusters.claim_prefix`, `legs.claim_source`, `legs.grey_classes` | its claim records and which classes are drawn grey | its stance or claims file and its prefix |
| `clusters.lean_dir`, `clusters.chain_theorem`, `clusters.lean_inputs` | where the Lean files are | its Lean folder |
| `legs.weak_links`, `legs.width_cap`, `legs.observation_what` | leg drawing | defaults work |
| `met.file` | the met ties | its own `met.json` |
| `closeouts` | milestone close-out pages | none, or its own |
| `goals.study_mission`, `goals.papers_study` | its place in Study's chain of goals | its mission id |
| `predictions.nature_words` | words that mark a prediction decided by nature | its own (data sets, benchmarks, releases) |
| `paper_statements.prefix`, `paper_statements.paper` | the paper and its record prefix | its paper |
| `paper_land.records`, `paper_land.statements`, `paper_land.gates` | the folder of the paper's records, the step that rebuilds and checks them, and the commands that must pass on the papers as they would land | its records folder, its own step, its audits |
| `appendix.questions` | a plain question per registration | its own |
| `picture.chrome` | the Chrome path | its machine's |
| `luck` | the chance below which a traced number counts as found | default works |

## The adapter points: CIRISHolon names still in the code

These are written into the code today and have to move into `config.json` before a second project can use the tool
without editing it.

| Where | What is fixed in code | The key to add |
|---|---|---|
| `appendix.mjs` lines 132, 133, 140, 220; `leanviews.mjs` lines 123 to 131; `paperview.mjs` line 31 (default) | the Lean namespace `CIRISHolon.`, the root `lean/CIRISHolon.lean`, and the Lean project in `lean/` | `lean.namespace`, `lean.root`, `lean.project_dir` |
| `appendix.mjs` | a module is one file directly in the Lean folder | `lean.nested: true` for `Core/Module.lean` |
| `runs.mjs` line 265 | results are searched under `conformance/` and `engine/` | `runs.roots` |
| `runs.mjs` lines 19 to 23, 170, 271, 283 | the names `*RESULTS*.md`, `*STAKE*.md`, `GATES*` | `runs.results`, `runs.stake`, `runs.gates`; the same regular expressions as Study's `source.json` `report` and `plan` |
| `legs.mjs` line 198, `clusters.mjs` line 371 | a task is read after `GANTT.md` | use `task_pattern` |
| `brief.mjs`, `clusters.mjs`, `chain2.mjs` | the word "steelman" in printed text | `labels.claims` |
| `Audit/prereg_audit.py` | `conformance/gravity/MISFITS.md`, `lean/CIRISHolon/` | `--register`, `--lean` arguments |
| `paper_statements.sh` | the generator `study/forward/paper.clean/make_records.mjs`, the records folder beside it and the paper `papers/one_walk/one_walk.tex` | read `paper_statements.paper`, and a `paper_statements.generator` key |

## CIRISOntology

*Read at `origin/main` `16273e2`. The local checkout is 373 commits behind it, so only `git show` of the remote was
read.*

**What maps onto the same shapes.**

- **Its claims.** `CIRISOntology/Stance.lean` holds the stance as Lean values of type `Claim`: 63 claims (19 proved,
  14 measured, 1 open, 24 wager, 5 dead). The fields map onto a Study statement with almost nothing left over:

  | `Claim` field | Study statement |
  |---|---|
  | `key` | `id` (with a prefix, as `steelman.` is CIRISHolon's) |
  | `headline` | `says` |
  | `plain` | no field: `native` holds it (no format change is proposed) |
  | `status`: proved, measured, open, wager | `strength`: the same four words |
  | `status`: dead, with `killedBy` | a comparison that missed, and a `recants` row; the record stays, as Ontology's does |
  | `kill` (required by the type) | `wrong_if` (required when asserted) |
  | `witness` (Lean names, audited) | grounds of role `proof`, one per declaration |
  | `basis` (where the measurement lives) | a ground of role `run` or `source` |
  | `confidence` | `when` |
  | `promote` (what would move it up a level) | an owed-test record, with a `tests` link to the claim |

  A short generator like `paper.clean/make_records.mjs` turns the stance into records. Ontology already keeps the
  rule the paper step asks for: its page is generated from the Lean, so "the page cannot drift from the repository".
- **Its Lean.** 49 files under `CIRISOntology/Core/`, the root `CIRISOntology.lean`, `Audit/AxiomAudit.lean`. Appendix
  F's rule (declared, no `sorry`, module in the root's imports) applies unchanged once the adapter keys above are set:
  the namespace, the root, the project at the repository's top (its `lakefile.toml` is there, not in `lean/`), and
  nested modules (`Core/X.lean`).
- **Its gates.** `GATES.md` and `GateSpec` in `Core/Epistemics.lean`: each gate carries its family, the incident it
  came from, `knownBad` (the stored case it must catch, the gate's own kill), `knownGood`, `power` (the planted signal
  it has been shown to detect, or UNVERIFIED) and `domain`. That is Study's check with its plant, stated more fully
  than Study states it. Each gate becomes a statement about an instrument, with a `control` ground for its plant.
  `runs.mjs` reads gates from tables in results documents; Ontology's are Lean values, so they need a reader.
- **Its registrations and audit.** `PREREG_STANDARD.md` and `Audit/prereg_audit.py`. CIRISHolon's audit is a port of
  this one. `DEFECTS_REGISTRY.md` is its mistake register, as `MISFITS.md` is CIRISHolon's. The freeze procedure adds
  the reads before the audit; the audit itself works as it is.

**What works unchanged:** the store reader, the graph and its queries, the leg rules, the claims as records once
generated, the registration audit, Appendix F's rule (after the adapter keys), the paper step's marks, and the
checklist.

**What needs an adapter:** the Lean layout keys; a reader for `GateSpec` gates; the folders where its registrations
live (127 files named for a preregistration or a stake, 125 of them under `scratchpad/`, 46 under
`scratchpad/TRANSITION_MAP/`); a plan. Ontology has no task graph like `GANTT.md`. Its nearest are
`scratchpad/TRANSITION_MAP/MECHANIZATION_ROADMAP.md` and `HANDOFF.md`. Until one is named, `--path`, `--milestones`
and readiness have no route to follow, and Study's `path.py` has no questions to start from.

**Not determined:** whether Ontology's registrations carry a stake block code can read (`PREREG_STANDARD.md` requires
six blocks, including the `witness:` line that CIRISHolon's audit reads; the registration files themselves were not
read); and Study holds no Ontology store yet. `HARVEST.md` names Ontology as a source for three fields, and no
`fields/*/ontology` folder exists at `77074cf`.

## RATCHET

*Read: the README on GitHub (2026-12-19), the repository's description, and Study's harvests of it at `8e3ae80b`:
`fields/agreement/ratchet` (6 experiments), `fields/conduct/ratchet` (32), `fields/models/ratchet` (14), with their
`source.json`. One more read-only call was made by mistake beyond the two the brief allowed: a listing of the top
folder of the repository. Nothing was written anywhere.*

**What maps onto the same shapes.**

- **Its labels are Study's.** The README: "Every claim carries one of four labels and we do not round up": proved,
  measured, open, wager. Those are Study's four strengths, word for word.
- **Its experiments are registered and read.** The harvests found registrations named `PREREG_*.md`,
  `*_PREREG.md`, `*_AMENDMENT_N.md`, `READ1_PREDICTIONS.md`, a rubric, and HSL stakes under
  `experiments/claims_registry/hsl/registry/market-04.stakes/`; results named `*_RESULTS.md`, `RESULT.md`,
  `MH_STUDY.md`. TORQUE's design (`TORQUE_FINAL.yaml`) pins the model, the corpus, the taxonomy version and every
  input to the sample size. An independent review was made on an issue (CIRISOntology#5). These are the forward
  steps under other names.
- **Its Lean.** `formal/` holds Lean 4 proofs (the README: of the Kish design effect).
- **Its tests are gates.** The TORQUE corpus is checked by asserting byte-identity on every unchanged line, "a test,
  not a review"; instruction-following had a pre-set 95% line below which a run would be reported broken.

**What works unchanged:** everything that reads Study stores. Study's three RATCHET stores feed the graph, the queries,
the leg rules and the clusters as they are. The checklist and the process apply as they are; RATCHET already keeps
amendments, pre-set lines and independent review.

**What needs an adapter:** `runs.mjs`'s file names (`PREREG` and `RESULT`, not `STAKE`; folders under
`experiments/`). Study's own `source.json` regular expressions for RATCHET are the patterns to give it. The second
instrument: RATCHET's instrument is often a model used as a judge, and its README says a judge "must now clear measured
floors against human labels". The second instrument there is a second judge or a person, which is the open item
"Records for other instruments: a ruler, a graphics card or a person" in `LANGUAGE.md`. The blind-author rule carries
over directly: a second judge's prompt is a sheet, and it must not state the rule under test.

**Not determined:** the layout of `formal/` (so the Lean keys); whether RATCHET's gates have planted faults and in what
form; what RATCHET uses as a plan (its README cites issues #20 to #23; no task graph was seen); whether its
registrations carry a block code can read. The brief limited the reads to the README and the description, so these
were not opened.
