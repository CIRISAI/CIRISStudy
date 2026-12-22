export const meta = {
  name: 'save-and-reevaluate',
  description: 'Save today\'s results as Study records, then re-evaluate each M4 GANTT task against the records',
  phases: [
    { title: 'Save', detail: 'today\'s results become ciris/study/0 records, checked by code' },
    { title: 'Re-evaluate', detail: 'each GANTT task: where it stands, on what, what is against, what is next' },
    { title: 'Check', detail: 'a different model tries to knock down each changed standing', model: 'opus' },
    { title: 'Write', detail: 'one table, and the commit' },
  ],
}
const R = '/Users/macmini/CIRISHolon-wt/study-fwd'
const S = '/Users/macmini/CIRISStudy'
const STORE = R + '/study/forward'
const WT = '/Users/macmini/CIRISHolon-wt'
const HOUSE = `
- CIRISStudy is at ${S}: READ ONLY; never run anything in its harness that spends money. Its format is ${S}/format/FORMAT.md with the schema beside it; the checker is python3 ${S}/format/study.py check <folder>. Its harvested records for CIRISHolon (read at fd430a56, before today) are in ${S}/fields/nature/holon/store/records; the brief for each M4 task is ${S}/fields/nature/holon/brief/M4/<TASK>.md and brief/README.md says how to read a record.
- Today's records go under ${STORE}/<experiment id>/records/, one JSON file per record. Write files only: do NOT run git add or git commit (another job is committing in that worktree).
- The plan of work is GANTT.md in ${WT}/gantt-m4 (the latest, 782a9714).
- Scratch files only under /private/tmp/claude-501/s/948155736116/scratchpad/reeval/<your label>/. Never push. No cargo builds. Do not open sealed records.
- A statement says what was found, in its conditions. "met" never says a claim is true. Unreviewed work is marked unreviewed in "when".`
const J = x => JSON.stringify(x, null, 1)

const SAVED = { type: 'object', required: ['experiments', 'check'], properties: {
  experiments: { type: 'array', items: { type: 'object', required: ['id', 'task', 'results'], properties: {
    id: { type: 'string' }, task: { type: 'string' },
    results: { type: 'array', items: { type: 'object', required: ['record', 'says', 'standing'], properties: {
      record: { type: 'string' }, says: { type: 'string' },
      standing: { type: 'string', description: 'sealed before or after; met, missed, the outcome that came, or not scored; reviewed or not' } } } },
    bears_on_older: { type: 'array', items: { type: 'string' }, description: 'older record id: relation: why' } } } },
  check: { type: 'object', required: ['holds', 'pending', 'fails'], properties: { holds: { type: 'integer' }, pending: { type: 'integer' }, fails: { type: 'integer' } } },
  could_not_save: { type: 'array', items: { type: 'string' } } } }

const SAVE = [
  ['hand8+landing', `HAND-8's replay on this Mac and the landing. Sources: /Users/macmini/hand8-recert-runs/REPLAY_MAC.md and the copy committed at faf1da0d on branch hand1/hand9-spec-forms35 (worktree ${WT}/carrier1); branch land/hand8 (worktree ${WT}/land-hand8); the merge waves' notes ${WT}/land-all-a-NOTES.md and ${WT}/land-all-b-NOTES.md and branch land/all-2026-12-18 (worktree ${WT}/land-all-a). GANTT tasks: B1, F8, F9.`],
  ['carrier1+bars', `HAND-CARRIER-1 read 1 and the derivations that followed. Sources: worktree ${R} (branch from hand1/carrier1-run): conformance/unify/HAND_CARRIER1_STAKE.md, HAND_CARRIER1_AMEND1.md, HAND_CARRIER1_RESULTS.md and hand_carrier1_runs/read1/ (logs/ is the first run, where gate G-RANGE-F was RED and line C was NOT-READ; logs_a1/ is the rerun under amendment 1, where line C read MINUS). Keep BOTH comparisons: the rule as sealed (NOT-READ), and the rule as amended, with what had been seen when it was amended. Then ${WT}/derive (branch lean/derived-bars at af120c07): conformance/unify/DERIVED_BARS.md sections 1 to 12 and lean/CIRISHolon/DerivedBars.lean: each derived bar as a conclusion with its inputs named as proved, measured or chosen; the Lean file is unchecked (no Lean on this machine); section 12 and its Review part say what read 1's MINUS is and is not, and that the CPT argument needs three checks K1 to K3 not yet made. Also the draft ladder stake on branch hand1/hand9-spec-forms35 (${WT}/carrier1: conformance/unify/HAND_LADDER1_STAKE.md), a draft, not frozen. GANTT tasks: B4a, B1b, B4.`],
  ['hand9+wgsl', `HAND-9's kernel gates and surveys, and the WebGPU port. Sources: worktree ${WT}/hand9k (branch hand1/hand9-kernels): conformance/unify/HAND9_STAKE.md and its amendments 1 and 2 (amendment 2 is a draft ruled in part, not final), the gate records for G-K1 and G-K2 and their plants, the surveys, engine/kernel/SPEC_HAND6_DRIVE_AMEND5.md; no read of HAND-9 has been taken. Worktree ${WT}/wgsl (branch kernel/wgsl-port at 06c7c0a2): engine/kernel/SPEC_WGSL.md, SPEC_WGSL_AMEND1.md, WGSL_RESULTS.md, engine/kernel/wgsl/runs/, engine/crates/holon-draw/WGSL_MIGRATION.md: gates G-W-ARITH, G-W-UNIT, G-W-DET with their plants, and the measured throughput. Also worktree ${WT}/ripples-draft (branch omega/ripples-enable): drafts only, nothing read. GANTT tasks: B2, F8, F9.`],
]

phase('Save')
const saved = (await parallel(SAVE.map(([label, what]) => () => agent(`Save results of 2026-12-18 as Study records, so that they are on record and tied to the plan of work.
${HOUSE}
Your part: ${what}
Read the sources themselves. For each experiment (id like unify.hand_carrier1.read1; lower-case words joined by full stops):
- one statement of kind fact (held "asserted", strength "measured", found = the commit's date) for each rule's WHOLE result, with numbers[] and grounds: role run by file digest (sha256 of the committed log or results file: compute it) and role control for each gate, and wrong_if. One statement of kind conclusion (strength open or measured) for each derivation or reading of a result, saying in "when" whether it has been reviewed and by whom, and with rests_on grounds to what it stands on.
- one comparison for each rule of a frozen stake that was run: stake by place (repo "CIRISAI/CIRISHolon", the FULL freeze commit found with git log, the path), sealed before or after from git history (is the freeze commit an ancestor of the run's commit?), sealed_by, runs planned and finished, state, and match, or verdict and why where the stake favoured no answer (chance: {"missing": "the stake gives none"}). A rule amended after a result keeps both comparisons. effect only for a rule about the thing studied; gates and bit-for-bit checks have none.
- one use for each statement: the GANTT task it serves, role test, premise, limit or lesson, method {"missing": "no signed method yet"}, and why.
- links from the new statements to older harvested records they repeat, support, qualify or correct (search the store by experiment family and by quantity); because quotes both. Copy each cited older record byte for byte into <experiment>/cited/.
Author: "CIRISHolon forward study, Claude Fable 5.2". Author of every record the same. Author by author field only: author: that string.
Then run the checker over what you wrote, mend only the shape of what fails, and return what you saved. Say what you could not save and why. Be complete over your sources rather than deep on one.`,
  { phase: 'Save', label: 'save:' + label, schema: SAVED })))).filter(Boolean)
log('Saved: ' + saved.map(s => s.experiments.length + ' experiments (' + s.check.holds + ' hold, ' + s.check.fails + ' fail)').join('; '))

const ROWS = { type: 'object', required: ['tasks'], properties: { tasks: { type: 'array', items: { type: 'object',
  required: ['task', 'title', 'gantt_says', 'standing', 'because', 'rests_on', 'against', 'next', 'changed'],
  properties: {
    task: { type: 'string' }, title: { type: 'string' },
    gantt_says: { type: 'string', description: 'the state GANTT.md gives it now, in ten words' },
    standing: { enum: ['met', 'met with a limit', 'part done', 'planned, not run', 'not started', 'blocked', 'needs another look'] },
    because: { type: 'string', description: 'one or two sentences a physicist can read alone: what is established and under what conditions' },
    rests_on: { type: 'array', items: { type: 'string' }, description: 'at most four record ids or file:line, strongest first, each with five words on what it is' },
    against: { type: 'array', items: { type: 'string' }, description: 'missed rules, corrections, disputes, unchecked proofs: at most four, most serious first' },
    next: { type: 'string', description: 'the one next step, and what it waits on' },
    changed: { type: 'boolean', description: 'true if this standing differs from what GANTT.md says' },
    changed_why: { type: 'string' } } } } } }

const BATCHES = [
  ['F8', 'F9', 'F10', 'A9', 'A10', 'A11'], ['A12', 'A14', 'A1', 'A2', 'A3', 'A4'], ['A5', 'A6', 'A7', 'A8', 'A13', 'B5'],
  ['B1', 'B1b', 'B2', 'B3', 'B4a', 'B4', 'B6', 'B17'], ['F3', 'B7', 'B8', 'B9', 'B10', 'B11'], ['B12', 'B13', 'B15', 'B14', 'B16'],
]
phase('Re-evaluate')
const evald = await pipeline(BATCHES,
  (ids) => agent(`Re-evaluate these GANTT tasks of milestone M4 against the record: ${ids.join(', ')}.
${HOUSE}
For each task read: its row and any text about it in GANTT.md; its file in the brief (tasks B1b and B4a and any lettered sub-task are newer than the brief: use the parent's file and GANTT.md); the harvested records the brief names; and today's records under ${STORE} (saved a moment ago; what was saved: ${J(saved.map(s => s.experiments.map(e => ({ id: e.id, task: e.task, results: e.results.map(r => r.says + ' [' + r.standing + ']') }))))}).
Decide where the task stands by what the task itself asks for (its GANTT row says what done means), not by how much has been written:
- met: what the row asks for is on record, under a rule sealed before its result, with nothing against it that is unanswered.
- met with a limit: as above, in conditions narrower than the row asks; say the limit.
- part done: some of what it asks is on record; say which part.
- planned, not run: a stake or plan exists and nothing is read.
- not started; blocked (say on what); needs another look (something it stood on was qualified, corrected, missed, or rests on an unchecked proof or an underived bar).
Hold these in mind: readers leaned toward met, so a met in a harvested comparison is the most it could be; a tie says where to read, not a finding; a result under a rule amended after a look is tentative until a run sealed under the amended rule; a Lean file not on origin/main has been checked by no one.
"because" is for the research lead, who has not read the records: plain words, the quantities by name, no record ids in it. Mark changed = true only where your standing differs from what GANTT.md says today, and say why.`,
    { phase: 'Re-evaluate', label: 'tasks:' + ids[0] + '..' + ids[ids.length - 1], schema: ROWS }),
  (rows, ids) => {
    if (!rows) return null
    const moved = rows.tasks.filter(t => t.changed || t.standing === 'met' || t.standing === 'needs another look')
    if (!moved.length) return rows
    return agent(`You have not seen this evaluation being made. Each row below gives a standing for a research task. Try to knock each one down: open what it rests on and check that it says what the row says; check that nothing listed against it is left out (missed rules in ${S}/fields/nature/holon/brief/M4/<TASK>.md, disputes, results amended after a look, proofs no checker has run); check that "met" is not claimed for what was only planned or only partly read. Records are in ${S}/fields/nature/holon/store/records and ${STORE}; the plan is ${WT}/gantt-m4/GANTT.md. Return every row, corrected where it does not survive, with the same fields; in changed_why say what you corrected. Default to the weaker standing when unsure.
${J(moved)}`, { phase: 'Check', label: 'check:' + ids[0] + '..', schema: ROWS, model: 'opus' })
      .then(v => { if (!v) return rows; const m = new Map(v.tasks.map(t => [t.task, t])); return { tasks: rows.tasks.map(t => m.get(t.task) || t) } })
  })
const tasks = evald.filter(Boolean).flatMap(r => r.tasks)
log('Re-evaluated ' + tasks.length + ' tasks; ' + tasks.filter(t => t.changed).length + ' differ from GANTT.md')

phase('Write')
const out = await agent(`Write ${R}/study/forward/GANTT_REEVALUATION.md from these rows, and nothing that is not in them:
${J(tasks)}
Form: a first paragraph of three sentences: how many tasks stand where, how many differ from GANTT.md, and what the records were read from (CIRISStudy's harvest at CIRISHolon fd430a56, plus today's records under study/forward). Then ONE table in the plan's order: Task | Stands | Because | Against | Next. Then "What changed from GANTT.md": one line per changed task. Then "What today's results did to older records": from ${J(saved.flatMap(s => s.experiments.flatMap(e => e.bears_on_older || [])))}. Plain words, no hedging, no record ids in the table (put them in a last section "Records", task by task). Keep ${R}/study/forward/gantt_reevaluation.json beside it with the rows as given. Then, in ${R}: run the checker over every records folder under study/forward and report its counts; git add study/forward and commit locally (retry if the index is locked), message "Save 2026-12-18's results as Study records and re-evaluate M4's tasks against the record", ending with the two lines
Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01A6v8R763WyUhHoYvtPEZSQ
Do not touch GANTT.md. Do not push. Return the commit hash and the checker's counts in one line.`, { phase: 'Write', label: 'write', effort: 'low' })
return { tasks, saved: saved.map(s => ({ experiments: s.experiments.map(e => e.id), check: s.check, could_not_save: s.could_not_save })), out }
