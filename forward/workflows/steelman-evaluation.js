export const meta = {
  name: 'steelman-evaluation',
  description: 'Sort every claim in STEELMAN.md into derived, measured, theory or owed, against the proofs and the record',
  phases: [
    { title: 'Sort', detail: 'eight readers, one per part of the steelman' },
    { title: 'Check', detail: 'a different model re-opens each claim called derived or measured', model: 'opus' },
    { title: 'Write', detail: 'one short document' },
  ],
}
const T = '/Users/macmini/CIRISHolon-wt/gantt-m4'
const S = '/Users/macmini/CIRISStudy/fields/nature/holon'
const F = '/Users/macmini/CIRISHolon-wt/study-fwd/study/forward'
const PARTS = [
  [1, 86, 'the claim, what follows from the walk, the straight line'],
  [87, 181, 'the six papers, the master proof chain, what stands either way'],
  [182, 281, 'floor 0 the read, floor 1 the travel'],
  [282, 397, 'floors 2 to 4: the beat, the thirds, the group, the charge, the sixteen'],
  [398, 555, 'floors 5 to 8: antimatter, three copies, the interacting walk and light\'s speed'],
  [556, 695, 'floor 9, the sized floors and the wall, the frame against a smooth universe'],
  [696, 823, 'what the locks give, the owed edges, the tests that separate'],
  [824, 953, 'on the record outside the papers, what would end the frame, the thirteen questions, what no floor says'],
]
const CLAIMS = { type: 'object', required: ['claims'], properties: { claims: { type: 'array', items: { type: 'object',
  required: ['line', 'claim', 'class', 'steelman_calls_it', 'evidence', 'carries', 'matches_label', 'load_bearing'],
  properties: {
    line: { type: 'integer' },
    claim: { type: 'string', description: 'the claim in one plain sentence, with its quantity or number' },
    class: { enum: ['derived, checked', 'derived, unchecked', 'measured', 'measured, tentative', 'theory', 'owed', 'prior art', 'definition'] },
    steelman_calls_it: { type: 'string', description: 'the steelman\'s own word for its standing: proved, checked, measured, read, owed, assumed, or none given' },
    evidence: { type: 'string', description: 'file:line of the theorem, or the results record and its stake, or "none found"; say how you checked' },
    carries: { type: 'string', description: 'the hypotheses or inputs the result rests on that are not themselves derived: a measured input, a chosen model, an identification. "nothing" if none' },
    matches_label: { type: 'boolean', description: 'false if the steelman\'s wording is stronger than what the evidence gives' },
    mismatch: { type: 'string' },
    load_bearing: { type: 'boolean', description: 'true if a later floor or the headline claim depends on it' } } } } } }

const RULES = `
The classes, and what each needs:
- derived, checked: it follows by a proof a machine has checked. A Lean theorem in a file that is in the tree on origin/main and imported by lean/CIRISHolon.lean, with no sorry and no axiom beyond Lean's own (check by grep; find out from .github/workflows whether CI builds the Lean tree, and say so). Read the theorem's statement: it must say what the steelman says. Name every hypothesis it carries: a derivation from an assumed or measured input is derived GIVEN that input.
- derived, unchecked: a written proof or derivation with no machine check (a paper's proof, a markdown derivation, a Lean file not on origin/main).
- measured: a number from a run, under a rule frozen before the run, with the record in the tree. Give the stake and results files.
- measured, tentative: a run whose rule was amended after a look, whose gate missed, whose record is disputed, or which is not on main.
- theory: a statement about the world that no proof and no run in the record establishes: an identification of a mathematical object with a physical one, a modelling choice, a hypothesis, a reading. Most physical interpretation is this, and it is no fault: it is the claim. Do not call an identification derived because the mathematics beside it is.
- owed: the steelman or the record says it is owed, or it is needed by a later step and nothing supplies it.
- prior art: someone else's result, cited. definition: a definition.
Sources: the tree ${T} (origin/main plus the plan of work); lean/CIRISHolon/; conformance/**; CAMPAIGNS.md; conformance/unify/END_TO_END.md; the audit of the chain's hypotheses on branch docs/f10-audit (git show docs/f10-audit:conformance/unify/END_TO_END_AUDIT_M4.md), which classes 140 hypotheses as carried, owed, run, ruled or outside; CIRISStudy's harvested records ${S}/store/records (read-only; brief/README.md says how to read them: a met comparison is the most it could be) and its brief/M4; today's records under ${F} and ${F}/GANTT_REEVALUATION.md. Lean is not installed: never say you ran a proof. Scratch only under /private/tmp/claude-501/s/948155736116/scratchpad/steelman/. Change nothing in any repository.`

phase('Sort')
const sorted = await pipeline(PARTS,
  ([a, b, what], _o, i) => agent(`Sort the claims of ${T}/STEELMAN.md, lines ${a} to ${b} (${what}), by what kind of thing each is. Read those lines whole, then take every claim that asserts something: about the mathematics, about a number, or about the world. Skip pure narration. Merge a sentence's restatements into one claim. Expect 15 to 40 claims.
${RULES}
For each claim open the evidence yourself. Be exact about what a theorem states against what the prose says. matches_label is false wherever the prose is stronger: "proved" for a statement with an unproved hypothesis, "derived" for an identification, a number quoted without the regime it was read in, a result presented as landed that is on a branch.`,
    { phase: 'Sort', label: 'sort:' + a + '-' + b, schema: CLAIMS }),
  (r, [a, b]) => {
    if (!r) return null
    const strong = r.claims.filter(c => /^derived|^measured/.test(c.class))
    if (!strong.length) return r
    return agent(`You have not seen this sorting being made. Each row says a claim of ${T}/STEELMAN.md (lines ${a} to ${b}) is derived or measured. Try to knock each down. Open the evidence named: does the theorem exist there, on origin/main, with that statement and no sorry? Does it carry a hypothesis the row leaves out? Is the run's rule frozen before the run, is its gate green, is it on main? Is the row calling an identification with something physical "derived" because the algebra beside it is? Return every row with the same fields, corrected where it does not survive; put what you corrected in "mismatch". Default to the weaker class when unsure.
${RULES}
${JSON.stringify(strong, null, 1)}`, { phase: 'Check', label: 'check:' + a + '-' + b, schema: CLAIMS, model: 'opus' })
      .then(v => { if (!v) return r; const m = new Map(v.claims.map(c => [c.line + '|' + c.claim.slice(0, 40), c])); const byLine = new Map(v.claims.map(c => [c.line, c]))
        return { claims: r.claims.map(c => m.get(c.line + '|' + c.claim.slice(0, 40)) || (/^derived|^measured/.test(c.class) && byLine.get(c.line)) || c) } })
  })
const claims = sorted.filter(Boolean).flatMap(r => r.claims).sort((x, y) => x.line - y.line)
const count = {}; for (const c of claims) count[c.class] = (count[c.class] || 0) + 1
log(claims.length + ' claims: ' + JSON.stringify(count) + '; label mismatches ' + claims.filter(c => !c.matches_label).length)

phase('Write')
const out = await agent(`Write ${F}/STEELMAN_EVALUATION.md from these rows and nothing else (${claims.length} claims; counts ${JSON.stringify(count)}):
${JSON.stringify(claims)}
It is for the research lead, who wants to see at a glance what in the steelman is a derivation, what is theory, and what is owed. Form:
1. Three sentences: the counts by class, how many labels are stronger than their evidence, and what was read.
2. "The spine": only the load-bearing claims, in the steelman's order, one table: Line | Claim | What it is | Rests on (the carried inputs) . Under 45 rows; merge neighbours of one class on one floor.
3. "Theory, not derivation": the load-bearing identifications and hypotheses, one line each. These are the claim itself.
4. "Derived, given an input": each derived claim whose "carries" is not nothing, with the input and whether that input is measured, chosen or owed.
5. "Owed": one line each, with what would supply it.
6. "Labels stronger than the evidence": one line each: line, the steelman's word, what the evidence gives.
7. "All claims": the full table by line.
Plain words, no hedging, no record ids outside section 7. Keep steelman_evaluation.json beside it. Then in /Users/macmini/CIRISHolon-wt/study-fwd: git add those two files and commit locally (retry if the index is locked): "Sort the steelman's claims into derived, measured, theory and owed", ending with
Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01A6v8R763WyUhHoYvtPEZSQ
Do not push; do not touch STEELMAN.md. Return sections 1, 3, 5 and 6 as text.`, { phase: 'Write', label: 'write' })
return { count, mismatches: claims.filter(c => !c.matches_label).length, out }
