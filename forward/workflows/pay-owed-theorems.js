export const meta = {
  name: 'pay-owed-theorems',
  description: 'List every theorem and derivation the record owes on the route to M4, then write them in Lean in parallel, one new file per group, for CI to check',
  phases: [{ title: 'List' }, { title: 'Write' }, { title: 'Review', model: 'opus' }, { title: 'Join' }],
}
const W = '/Users/macmini/CIRISHolon-wt/pay'
const TOOL = '/Users/macmini/CIRISHolon-wt/evidence/tools/evidence'
const FWD = '/Users/macmini/CIRISHolon-wt/study-fwd/study/forward'
const SCR = '/private/tmp/claude-501/s/948155736116/scratchpad/pay'
const HOUSE = `Worktree ${W} (branch lean/pay-owed, CIRISHolon: the landing branch plus ShortChain2). Lean 4 with Mathlib pinned (Lean v4.14.0; see lean/lakefile and lean-toolchain). Lean is NOT installed here: nothing can be checked locally, CI's lake build is the check, so write proofs that are likely to check: reuse proof terms and tactics already used for like statements in the same files, prefer exact citations, norm_num, simp with named lemmas, decide on small finite types, nlinarith with explicit hints; no sorry, no new axiom, no native_decide unless the file you imitate uses it. Read-only on every existing file. Scratch only under ${SCR}/<your label>/. Do not commit; do not push; do not run lake, cargo or kernels.
The evidence tool: node ${TOOL}/graph.mjs <view> --tree ${W} --plan-tree /Users/macmini/CIRISHolon-wt/gantt-m4 --store /Users/macmini/CIRISStudy/fields/nature/holon --forward ${FWD} --no-write (views: --weak, --claim <line or id> --down, --task <ID>, --chain2, --help). The research lead's rules: take existing statements as true as generated (check they exist, do not re-judge them); and the three relational misfits in conformance/gravity/MISFITS.md (M-LONE-READ-FOR-A-JOINT, M-READER-LEFT-OUT, M-JOINT-NOT-MEASURED) apply to every new statement: say for each theorem whether it speaks of one thing or of the set, and where the reader is.`
phase('List')
const LIST = { type: 'object', required: ['items'], properties: { items: { type: 'array', items: { type: 'object',
  required: ['id', 'what', 'kind', 'area', 'source'], properties: {
    id: { type: 'string' }, what: { type: 'string' }, kind: { type: 'string', enum: ['theorem', 'discharge', 'derivation_to_lean', 'restate_on_walk', 'move_literal', 'not_lean'] },
    area: { type: 'string' }, source: { type: 'string' }, legs: { type: 'string' }, tasks: { type: 'string' }, existing: { type: 'string' }, size: { type: 'string', enum: ['small', 'medium', 'large'] } } } } } }
const listed = await agent(`${HOUSE}
Make the list of everything the record OWES that a Lean theorem or a written derivation could pay, on the route to M4. Sources, all of them:
1. ${FWD}/weak_links.json and WEAK_LINKS.md: every help of kind theorem or derivation (mended form), with its leg and tasks.
2. ${W}/conformance/unify/LEAN_DUPLICATES.md: hypotheses that could be discharged by citing a proof that exists (Phi k != 0 at the corners by Forced.corner_turns; hP in grid8_share_quadratic; hg in eleven LinkRead and ForceWholeJoin theorems by ne_zero_of_unit; and the rest of that section); Ruled's doubled principles; the nine measured numbers held as bare literals.
3. ${W}/conformance/unify/END_TO_END_SHORT_2.md, the section "For the strengthening pass" (twelve items: no theorem states card Word = 32; A3 polar_link_covariant not concluded by rca_end_to_end; 3/16 through Whole's hand table; hand_two_rows carrying measured literals; and the others).
4. The tool's --weak list: every red leg and every amber leg whose "has" line shows a derivation document with no checked theorem, or an unchecked theorem.
5. ${W}/conformance/unify/END_TO_END_AUDIT_M4.md: hypotheses it classes as carried that a proof in the tree already gives, and its owed rows that are mathematics, not runs.
6. GANTT rows for M4 that are Lean tasks needing nothing first and not already being planned elsewhere (A9a and B16a ARE being planned by another job: leave them out; include B14a's definition of S, F3a's G6, B7a's Gauss constraint only if it needs no A14, B12a's axis cycle and reflection in Lean, B15a's units).
For each item: an id, what exactly is owed in one sentence, kind (theorem: a new statement; discharge: remove a hypothesis by citing an existing proof; derivation_to_lean: a derivation document to state in Lean; restate_on_walk: replace a hand table by the walk's own form; move_literal: a measured literal to a structure field; not_lean: owed work that is a run or an outside observation, listed so it is not lost), the Lean area (the file or files it lives beside), its source, the legs and tasks it serves, any existing theorem that nearly gives it (file:line), and its size. Merge duplicates. Order by how many downstream legs it carries. Be complete: this list is what gets paid.`, { label: 'list', phase: 'List', schema: LIST })
const items = (listed ? listed.items : [])
const pay = items.filter(i => i.kind !== 'not_lean')
log(`${items.length} owed items; ${pay.length} payable in Lean; ${items.length - pay.length} are runs or observations`)
// group by area into at most 8 groups
const byArea = {}
pay.forEach(i => { const k = (i.area || 'misc').split(/[ ,;/]/)[0].replace(/\.lean$/, ''); (byArea[k] = byArea[k] || []).push(i) })
const areas = Object.entries(byArea).sort((a, b) => b[1].length - a[1].length)
const N = 8
const groups = Array.from({ length: N }, () => [])
areas.forEach(([k, v], i) => { const g = groups.reduce((m, x, j) => groups[j].length < groups[m].length ? j : m, 0); groups[g].push(...v) })
const OUT = { type: 'object', required: ['file', 'paid'], properties: { file: { type: 'string' }, paid: { type: 'array', items: { type: 'object',
  required: ['id', 'outcome', 'theorem'], properties: { id: { type: 'string' }, outcome: { type: 'string', enum: ['proved as stated', 'proved with an added hypothesis', 'stated, proof likely to fail CI', 'refuted', 'not attempted'] },
    theorem: { type: 'string' }, statement: { type: 'string' }, added_hypothesis: { type: 'string' }, one_or_set: { type: 'string' }, reader: { type: 'string' }, risk: { type: 'string' }, note: { type: 'string' } } } } } }
const written = await pipeline(groups.map((g, i) => ({ g, i })).filter(x => x.g.length),
  ({ g, i }) => agent(`${HOUSE}
Your label: pay${i}. Pay these owed items in Lean, in ONE new file ${W}/lean/CIRISHolon/Paid${i}.lean (namespace CIRISHolon.Paid${i} or as the tree's files do: read two neighbours for the header, imports and style). Do not edit any existing file, and do not touch lean/CIRISHolon.lean (the import line is added later by one agent).
For each item, BEFORE writing the proof, write in a docstring on the theorem: what it pays (the item id, the leg and task), the outcome you expect, what it must NOT assume (so the conclusion is not put in by hand), whether it speaks of one thing or of the set (walkers, copies, words, readers together), and where the reader is (kept, fresh, or does not enter). Then:
- discharge: state the same theorem without the hypothesis and prove it by citing the existing proof of the hypothesis and the original theorem.
- restate_on_walk / move_literal: state the walk's-own or field form and prove it equal to the present one; leave the old file alone.
- theorem / derivation_to_lean: state it exactly as the source asks; open every theorem you cite and copy its name and binders exactly. If it cannot be proved as stated, prove the strongest form you can with the missing piece as a NAMED hypothesis and say so (outcome "proved with an added hypothesis"); if you find it false, write the counterexample as a theorem (outcome "refuted"). Never leave a sorry: an item you cannot do is "not attempted" with the reason, and gets no theorem.
Also write for each theorem a planted false variant as a comment block (the statement with one number or one direction changed) for a later CI check that it fails.
Keep each proof short and in the style the cited files use. Return the file path and one entry per item.
Items:\n${JSON.stringify(g)}`, { label: `write:${i}`, phase: 'Write', schema: OUT }),
  (w, { i }) => w && agent(`You review a new Lean 4 file another model wrote without a compiler: ${w.file} in ${W} (CIRISHolon; Lean v4.14.0 with Mathlib). Lean is not installed: read as the compiler would. Scratch under ${SCR}/review${i}/. You MAY edit that one file to fix what you find; edit nothing else; do not commit.
For each theorem: open every cited theorem in lean/CIRISHolon/ and check its exact name, namespace, binder order, implicit arguments and conclusion against how it is used; check the imports cover every name; check each tactic step would close its goal (norm_num and simp goals: do the arithmetic; decide: is the type small and Decidable; nlinarith: are the hints enough); check universe and coercion issues (Nat against Int against Real casts) and that no name clashes with an existing one. Fix what is fixable. Where a proof will likely fail and you cannot fix it, replace the theorem by its strongest provable form with the gap as a named hypothesis, or remove it and say so: a file that does not compile turns CI's whole Lean job red, so the file must be one you expect to compile. Also check the docstrings' claims: does the theorem assume its conclusion; is "one or the set" answered truly; are the three relational misfits respected (a theorem about one walker, cell, schedule or fresh reader offered for a claim only the set or a kept reader can hold is refused: say which).
Return the same entries with outcomes corrected, what you changed, and which theorems you judge at risk in CI. What the writer returned:\n${JSON.stringify(w)}`, { label: `review:${i}`, phase: 'Review', model: 'opus', schema: OUT }).then(r => r || w))
const files = written.filter(Boolean)
phase('Join')
const joined = await agent(`${HOUSE}
EXCEPTION for you: you may edit lean/CIRISHolon.lean and write new files, and you commit (no push).
Join the paid theorems. Files written: ${files.map(f => f.file).join(', ')}.
1. Add one import line per PaidN.lean to lean/CIRISHolon.lean, in the file's own order and style. Check each file's imports form no cycle and that no two files declare the same name.
2. Write ${W}/conformance/unify/PAID_THEOREMS.md: say first that no machine has checked these and CI's Lean job is the check; then one table: item | what was owed | theorem (file) | outcome | added hypothesis, if any | one thing or the set | reader | leg and task it serves | risk in CI. Then "Not paid in Lean": the items that are runs or observations, and the ones not attempted, each with its reason. Then "Planted false variants": where each is, for a CI check.
3. Write Study records under ${FWD}/../forward/paid.theorems/records in ${W} (the path study/forward/paid.theorems/records in THIS worktree): for each theorem a statement record in ciris/study/0 (read /Users/macmini/CIRISStudy/format/FORMAT.md and two records in study/forward/weak.reties/records for the shape): kind and strength as the format allows for a theorem NOT yet checked (say in "when" that it is unchecked until CI's Lean job passes at the commit), a ground of role proof with a place ref to the file (repo CIRISAI/CIRISHolon; use the commit you make: write the records in a second commit after the first so the hash exists), and a use record tying it to its GANTT task. Run python3 /Users/macmini/CIRISStudy/format/study.py check on that folder: 0 fail.
4. Commit: first the Lean files, the import lines and PAID_THEOREMS.md; then the records. Messages end with exactly:
Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_012q7dLeY2TvtuUEpLz3ctcg
Return the two hashes, the counts by outcome, and the five theorems most at risk in CI.
All items listed (for the not-paid section): ${JSON.stringify(items.filter(i => i.kind === 'not_lean'))}
What was written and reviewed: ${JSON.stringify(files)}`, { label: 'join', phase: 'Join' })
return { owed: items.length, payable: pay.length, files: files.length, joined, not_lean: items.filter(i => i.kind === 'not_lean').map(i => i.id + ': ' + i.what) }