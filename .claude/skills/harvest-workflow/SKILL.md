---
name: harvest-workflow
description: Run a Study harvest (flow.py) or its conclusions (conclude.py) with Claude's calls answered by workflow agents in this session, round by round, through harness/wf.py. Use when asked to harvest, or to draw conclusions, by workflow or on the subscription.
---

# Harvest by workflow

`harness/wf.py` does the work. The session only starts each round. The steps are fixed, and no prompt or answer passes through
the session: the calls go out in a script that code wrote, and the answers are taken from the workflow's journal by code.

Whoever typed this has asked for workflows to be run. A round can hold hundreds of agents.

## Before the first round

1. `study-reader` must be among this session's agents. It is defined in `.claude/agents/study-reader.md`, and a session only knows
   the agents that were there when it started. If a script fails with "agent type 'study-reader' not found", stop and ask for a
   new session.
2. Price it: `harness/.venv/bin/python harness/flow.py price NAME --store STORE`. That price is for paying for every call. By
   workflow only the other maker's calls are paid for. State the figure, and set `--cap`.

## Each round

1. Run `grace-sched run --peak 1 -- harness/.venv/bin/python harness/wf.py next NAME --store STORE --cap DOLLARS`, with no time
   limit round it. The store and the cap are needed the first time only.
2. If it names a script, launch it with the Workflow tool: `scriptPath`, and nothing else. Wait for the notice that it has finished.
3. Run step 1 again. Stop when it says that nothing is waiting, and show what it printed.

For conclusions, step 1 is `harness/wf.py conclude STUDY... --cap DOLLARS` the first time, and `harness/wf.py conclude` after that.
For links, comparisons and uses, step 1 is `harness/wf.py tie TOOL NAME FOLDER --foreign STORE` the first time, with TOOL one of
`links`, `stakes` or `uses`, and `harness/wf.py tie TOOL NAME` after that. What it keeps is the tool's own, as after a paid run.

## Rules

- Never change a script, a call or an answer, and never answer a call yourself. Don't read the answers to pass them on.
- If a workflow reports calls that failed, run step 1 again all the same. A call that failed is sent again, three times at most.
- If every call fails the same way, stop and say why: the agent isn't known, or a usage limit was reached.
- `flow.py status NAME` and `flow.py decide NAME` work as they do after a paid run. Nothing is kept in a store before a person decides.
- `harness/wf.py usage NAME` counts the tokens the agents used.
- Nothing is pushed or published without the research lead's word.
