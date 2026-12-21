# Going forward

Two documents brought from CIRISHolon on 2026-12-21, byte for byte. They were written there for Study to hold, in
`study/proposal/` on its `main`, read at `0aa4577b`. Both were last changed there at `17d86674`, on 2026-12-19.

| File | What it is | sha-256 |
|---|---|---|
| [`PROCESS_FORWARD.md`](PROCESS_FORWARD.md) | the eleven steps as six plans ran them on 2026-12-18 and 2026-12-19, with the incident behind each rule that was added | `91c55059f8cafea3aef5e42c6c0e611241cf05c6d81da7741c0248712b908468` |
| [`CHECKLIST.md`](CHECKLIST.md) | one page of yes and no: before a freeze, during a run, after it, and in the paper | `b016a66bc15db469ab025701bd71e0b2b93aa2093e32625eb0ca96ce16c3ca82` |

The short form of the added rules is in [`../PROCESS.md`](../PROCESS.md). The records that work left are in
[`../fields/nature/holon-forward/`](../fields/nature/holon-forward), taken in by `harness/forward.py`.

## Not brought

- **The workflow that runs the steps**, `study/workflows/study-forward.js` in CIRISHolon. It has four stages: plan, run,
  conclude and learn. It refuses its run stage without a freeze commit.
- **The tools that read the records back**, `tools/evidence/` in CIRISHolon: 26 modules for Node, with no dependencies.
  For one task they print a brief for an agent, and draw the task and the whole plan with what stands under each. They also
  list what is owed, what is weak, and where each result of a paper stands.

CIRISHolon's proposal asks for two things before the tools move: that seven CIRISHolon names leave their code for
`config.json`, and that a test runs them on CIRISHolon and on one more repository. Study's harness is Python, and the tools
are Node. Which language Study holds them in is the research lead's choice. `PROPOSAL.md` and `TOOLING.md`, beside these
two documents in CIRISHolon, say what is general in the tools and what CIRISOntology and RATCHET each need.

Neither was run for this copy.
