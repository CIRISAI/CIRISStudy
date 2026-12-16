// CIRIS Study's explorer. The look (./styles.css), the building blocks (./ui.js) and the drawing engine (./holon-draw) are RATCHET's
// explorer's, copied and unedited. ./board.js is the step-by-step board, ./map.js the map. This file is the five views:
//   today      can these findings be used, what is in the way, what waits for a person, what is new
//   engine     one statement, step by step, from the plan to a person's decision
//   runs       each harvest: what it did, what it cost, which planted mistakes it caught
//   questions  every study and every statement, to search
//   more       the map, what each step is shown, the lessons, the instructions
// Each thing is told in one line first. Picking it opens the panel; long text in the panel is closed until it is asked for.
import { card, item, field, fields, chip, doc, action, choice, data, hint, state, metric, esc } from "./ui.js";
import { boardHtml, drawArrows } from "./board.js";
import { createMap } from "./map.js";

const FIELDS = [["nature", "Nature", "#5f9fe8", "How does the physical world work?"], ["agreement", "Agreement", "#b287fa", "When do many voices really know more than one?"], ["models", "Models", "#2fc4c4", "What happens inside a language model?"],
  ["conduct", "Conduct", "#9fc43f", "Does an agent behave as it should, in every language?"], ["secrecy", "Secrecy", "#e0a04e", "Can it be read, forged or faked?"]];
const FNAME = Object.fromEntries(FIELDS.map(([k, n]) => [k, n]));
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const day = (d) => `${+d.slice(8, 10)} ${MONTHS[+d.slice(5, 7) - 1]}`;
const when = (iso) => { const d = new Date(iso); return `${d.getDate()} ${MONTHS[d.getMonth()]}, ${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`; };
const many = (n, w, p = w + "s") => `${n.toLocaleString("en")} ${n === 1 ? w : p}`;
const STRENGTH = { measured: ["somebody looked", "pass"], open: ["argued", "amber"] };
const KIND = { left_out: "Something was left out", wrong: "It was wrong", stronger: "It said more than the report does", unsure: "Unsure", not_split: "Two claims in one", quote: "The quote didn't support it", "the writer": "The writer was unsure" };
const PLANT = { "number changed": "a number changed", "limit dropped": "a limit dropped", opposite: "a claim reversed", "wrong object": "the wrong thing named", "made general": "a claim made general", "called measured": "an argument called a measurement", "condition dropped": "a condition dropped" };
const STEP = { write: "Writing", look: "Simple check", conditions: "Check for missing conditions", challenge: "Challenge", mend: "Mending", sides: "Setting out both sides", further: "Going back to the tests" };
const VIEWS = ["today", "engine", "runs", "questions", "more", "map"];

const $ = (id) => document.getElementById(id);
const S = { view: "", study: null, say: null, box: null, cross: null, ver: null, col: 0, run: null, more: null, q: "", mode: "questions", field: "", shown: 40, leaving: false, open: new Set(), sheet: false };
let D, H = null, byId = new Map(), says = new Map(), uses = new Map(), near = new Map(), map = null, M = null, list = [];

// what a person has decided in this browser: {id: {keep, why, says, when}}. A decision is about the wording that was on the screen, so it
// lapses when a later run words the statement differently.
const store = { get(k, d) { try { return JSON.parse(localStorage.getItem("study." + k)) ?? d; } catch { return d; } }, set(k, v) { try { localStorage.setItem("study." + k, JSON.stringify(v)); } catch { /* a private window */ } } };
const current = () => Object.fromEntries(Object.entries(store.get("decisions", {})).filter(([k, v]) => says.has(k) && says.get(k).x.says === v.says && says.get(k).x.full === v.when));
let chosen = {}, lastSeen = store.get("seen", ""), seenBefore = lastSeen;

const times = (n) => ["", "once", "twice"][n] || `${n} times`;
const words = (s) => esc(s).replace(/`([^`]+)`/g, "<code>$1</code>");
const gh = (f, line) => `https://github.com/${f.repo}/blob/${f.commit}/${f.at.split("/").map(encodeURIComponent).join("/")}${line ? `${/\.md$/.test(f.at) ? "?plain=1" : ""}#L${line}` : ""}`;
const link = (url, w) => `<a href="${esc(url)}" target="_blank" rel="noopener">${esc(w)}</a>`;
const base = (p) => p.split("/").pop();
const fileOf = (s, role) => s.refs.filter((r) => r[0] === role).map((r) => [r[1], D.files[r[1]]]);
const conditions = (w) => (w === "no other condition is given" ? "The report gives no other condition." : w[0].toUpperCase() + w.slice(1));
const strength = (x) => chip(...(STRENGTH[x.strength] || [x.strength, "unk"]));
const undecided = () => [...says.values()].filter(({ x }) => !chosen[x.id]);

// ------------------------------------------------------------------ today
function viewToday() {
  const left = undecided(), G = D.gates.map((g) => (g.id === "decided" ? { ...g, is: left.length ? "you" : "yes", why: left.length ? `${many(left.length, "statement is", "statements are")} waiting` : "every statement has an answer in this browser" } : g));
  const you = G.filter((g) => g.is === "you"), no = G.filter((g) => g.is === "no"), later = G.filter((g) => g.is === "later"), yes = G.filter((g) => g.is === "yes");
  const fresh = seenBefore ? D.news.filter((n) => n.at > seenBefore) : [], n = Object.keys(chosen).filter((k) => says.has(k)).length;
  const two = [...says.values()].find(({ x }) => x.pile === "disputed" && !chosen[x.id]);
  const first = left.find(({ x }) => x.pile === "agreed");
  return `<h2>Can these findings be used yet?</h2>
    ${card("", `<p class="sentence">${you.length + no.length + later.length ? `Not yet. ${many(yes.length, "check")} passed and ${many(you.length + no.length + later.length, "thing is", "things are")} in the way.` : "Yes. Every check has passed."}</p>`, { cls: "head" })}
    <h3>Waiting for a person</h3>
    ${two ? card(`Settle ${many([...says.values()].filter(({ x }) => x.pile === "disputed" && !chosen[x.id]).length, "dispute")}`, `<p class="data">${words(two.x.says)}</p><p class="note">Two models still disagree about this one. Both sides are set out.</p>${action("See both sides", { cls: "primary", data: { goto: two.x.id, box: "challenge" } })}`, { cls: "todo" }) : ""}
    ${first ? card(`Decide what to keep`, `<p>${many(left.length, "statement is", "statements are")} waiting${n ? `, and ${n.toLocaleString("en")} ${n === 1 ? "is" : "are"} decided in this browser` : ""}. Nothing counts as a finding until a person says so.</p>${action(n ? "Carry on" : "Start with the first one", { cls: "primary", data: { goto: first.x.id, box: "decide" } })}${n ? action("Save the decisions as a file", { data: { save: 1 } }) : ""}`, { cls: "todo" }) : ""}
    ${!two && !first ? `<p>Nothing is waiting.</p>${n ? action("Save the decisions as a file", { cls: "primary", data: { save: 1 } }) : ""}` : ""}
    <h3>${fresh.length ? `New since the last visit` : "Latest results"}</h3>
    ${D.news.slice().reverse().map((x) => item(`${runName(D.runs.find((r) => r.id === x.run))}`, { pick: { run: x.run }, sub: `${FNAME[x.field]}. ${when(x.at)}`, flag: (fresh.includes(x) ? chip("new", "draft") : "") + runChip(D.runs.find((r) => r.id === x.run)) })).join("")}
    <h3>In the way</h3>
    ${no.concat(later).map((g) => item(esc(g.ask), { pick: { gate: g.id }, sub: esc(g.why), flag: chip(g.is === "no" ? "not passed" : "not yet", g.is === "no" ? "fail" : "unk") })).join("")}
    ${doc(`Already passed: ${yes.length}`, yes.map((g) => field(g.ask, `${chip("yes", "pass")} ${esc(g.why)}`)).join(""))}
    ${doc("How a finding gets here", `<ol>${["A study from before this process is found, with its plan, its report and its tests.", "One model draws statements out of the report, each with the report's own words.", "Code checks every quote. Other models look for what was left out or overstated, and it's mended.", "Where they still disagree, both sides are set out.", "A person decides what to keep."].map((x) => `<li>${x}</li>`).join("")}</ol>`)}`;
}
function panelGate(id) {
  const g = D.gates.find((x) => x.id === id);
  side(`<h2>${esc(g.ask)}</h2><p>${chip({ yes: "yes", no: "not passed", you: "waiting for a person", later: "not yet" }[g.is], { yes: "pass", no: "fail", you: "draft", later: "unk" }[g.is])}</p><p>${esc(g.why[0].toUpperCase() + g.why.slice(1))}.</p>${g.next ? `<h3>What happens next</h3><p>${esc(g.next)}</p>` : ""}${g.go ? action({ runs: "See the run", say: "See the statements", engine: "Open the Engine", questions: "See the studies" }[g.go.view], { cls: "primary", data: { gate: g.id } }) : ""}`);
}

// ------------------------------------------------------------------ the engine: one statement, step by step
function model(s, x) {
  const h = x && H ? H[x.id] : null, past = h ? h.past : [], plans = fileOf(s, "plan"), read = fileOf(s, "what was read"), tests = fileOf(s, "test"), rep = fileOf(s, "report")[0];
  const checks = past.filter((p) => p.step === "checked"), duels = past.filter((p) => p.step === "challenged"), out = past.find((p) => p.step === "outside"), mends = past.filter((p) => p.step === "mended" || p.step === "added");
  const found = checks.reduce((n, p) => n + p.said.length, 0), lastDuel = duels[duels.length - 1], serious = (p) => p.said.filter((q) => q.serious).length, c = x && chosen[x.id];
  const B = { plan: { name: "Plan", word: s.planned ? "written first" : plans.length ? "no earlier one" : "none found", tone: s.planned ? "pass" : "unk", line: plans.length ? base(plans[0][1].at) : "No plan is on record.", ran: !!plans.length },
    object: { name: "What was read", word: read.length ? many(read.length, "file") : "not listed", tone: read.length ? "eval" : "unk", line: read.length ? base(read[0][1].at) : "The report names no single file.", ran: !!read.length },
    tests: { name: "Tests", word: tests.length ? many(tests.length, "file") : "none listed", tone: tests.length ? "eval" : "unk", line: tests.length ? base(tests[0][1].at) : "No test file is listed.", ran: !!tests.length },
    report: { name: "Report", word: x ? `line ${x.line}` : day(s.date), tone: "eval", line: base(rep[1].at), ran: true } };
  if (!x) Object.assign(B, { words: { name: "Statement", word: "not yet", tone: "unk", line: "Nobody has drawn the statements out of this report.", ran: false }, cond: { name: "Conditions", word: "not yet", tone: "unk", line: "", ran: false }, code: { name: "Code", word: "not yet", tone: "unk", line: "", ran: false },
    look: { name: "Simple check", word: "not yet", tone: "unk", line: "", ran: false }, challenge: { name: "Challenge", word: "not yet", tone: "unk", line: "", ran: false }, outside: { name: "Another maker", word: "not yet", tone: "unk", line: "", ran: false }, decide: { name: "Decision", word: "not yet", tone: "unk", line: "There's nothing to decide here yet.", ran: false } });
  else Object.assign(B, {
    words: { name: "Statement", word: STRENGTH[x.strength][0], tone: "draft", line: mends.length ? `Reworded ${times(mends.length)}.` : "As first written.", ran: true },
    cond: { name: "Conditions", word: x.when === "no other condition is given" ? "none given" : "given", tone: x.when === "no other condition is given" ? "unk" : "draft", line: x.when === "no other condition is given" ? "The report gives none." : "When it holds is stated.", ran: true },
    code: { name: "Code", word: "passed", tone: "pass", line: "The quote is in the report.", ran: true },
    look: { name: "Simple check", word: found ? many(found, "remark") : checks.length ? "passed" : "did not run", tone: found ? "amber" : checks.length ? "pass" : "unk", line: checks.length ? `${checks[0].by} read it ${times(checks.length)}.` : "It was added after this check.", ran: !!checks.length },
    challenge: { name: "Challenge", word: !duels.length ? "did not run" : x.pile === "disputed" ? "disputed" : "agreed", tone: !duels.length ? "unk" : x.pile === "disputed" ? "fail" : "pass", line: !duels.length ? "Nobody asked for one." : duels.some(serious) ? `${duels[0].by} objected ${times(duels.filter(serious).length)}.` : `${duels[0].by} found nothing serious.`, ran: !!duels.length },
    outside: { name: "Another maker", word: !out ? "did not run" : serious(out) ? many(serious(out), "objection") : "agreed", tone: !out ? "unk" : serious(out) ? "fail" : "pass", line: out ? `${out.by} read it.` : "Only a sample goes here.", ran: !!out },
    decide: { name: "Decision", word: !c ? "waiting" : c.keep ? "keep" : "leave out", tone: !c ? "act" : c.keep ? "pass" : "fail", line: c ? "Decided in this browser." : "Waiting for a person.", ran: true } });
  B.sign = { name: "Signature", word: "not yet", tone: "unk", line: "No record is signed.", ran: false };
  const box = (...ks) => ks.map((k) => ({ key: k, ...B[k] }));
  return { s, x, past, sides: h ? h.sides : [], plans, read, tests, rep, checks, duels, out, mends,
    columns: [{ title: "Planned", boxes: box("plan"), cross: { id: "ask", to: "the look" } }, { title: "Looked at", short: "Looked", boxes: box("object", "tests", "report"), cross: x ? { id: "quote", to: "the writer" } : null },
      { title: "Drawn out", short: "Drawn", boxes: box("words", "cond"), cross: x ? { id: "first", to: "the checks" } : null }, { title: "Checked", boxes: box("code", "look", "challenge", "outside"), cross: x ? { id: "final", to: "a person" } : null }, { title: "Decided", boxes: box("decide", "sign"), cross: null }],
    edges: [["plan", "object"], ["plan", "tests"], ["object", "report"], ["tests", "report"], ["report", "words"], ["report", "cond"], ["words", "code"], ["words", "look"], ["cond", "look"], ...(duels.length ? [["look", "challenge"]] : []), ["words", "challenge"], ["words", "outside"], ["code", "decide"], ["look", "decide"], ["challenge", "decide"], ["outside", "decide"]]
      .filter(([a, b]) => B[a].ran !== false && B[b].ran !== false).map(([from, to]) => ({ from, to })) };
}
const versions = (m) => m.past.filter((p) => p.says);
function viewEngine() {
  const s = byId.get(S.study), x = S.say ? says.get(S.say).x : null;
  if (x && !H) return `<h2>Engine</h2>${state("loading", hint("Loading what happened to this statement."))}`;
  M = model(s, x);
  const withSays = D.studies.filter((t) => t.field === s.field && (x ? t.says.length : true)), i = x ? list.indexOf(x.id) : -1, V = versions(M), v = S.ver === null ? V.length - 1 : S.ver, shown = V[v];
  const label = (t) => `${t.asked}${D.studies.filter((u) => u.asked === t.asked).length > 1 ? ` (${t.id.split(".").pop().replaceAll("_", " ")})` : ""}`;
  const pickers = choice("Field", "p-field", FIELDS.map(([k, n]) => [k, n]), s.field) + choice("Study", "p-study", withSays.map((t) => [t.id, label(t)]), s.id) + (x ? choice("Statement", "p-say", s.says.map((y, n) => [y.id, `${n + 1} of ${s.says.length}${chosen[y.id] ? (chosen[y.id].keep ? ", keep" : ", leave out") : ""}`]), x.id) : "");
  const nav = x ? (i > 0 ? action("◀ Previous", { data: { step: -1 } }) : "") + (i < list.length - 1 ? action("Next ▶", { data: { step: 1 } }) : "") : "";
  const controls = card("", doc(`Change statement <span class="chgnow">${esc(x ? `${s.says.indexOf(x) + 1} of ${s.says.length}` : "")}</span>`, pickers, { cls: "chg", id: "chg", open: !PHONE.matches || S.chg }) + `<span class="nav">${nav}</span>`, { cls: "controls" });
  const trail = V.length > 1 ? `<p class="trail">${V.map((p, n) => chip(n === 0 ? "First wording" : n === V.length - 1 ? "Now" : `Wording ${n + 1}`, n === v ? "on" : "", { pick: { ver: n }, title: `Show wording ${n + 1} of ${V.length}` })).join(" → ")}</p>` : "";
  const c = x && chosen[x.id];
  const head = x ? card("", `<p class="sentence says data">${words(shown.says)}</p><p class="holds"><b>Holds when:</b> <span class="data">${words(conditions(shown.when.split(". ").length > 1 && shown !== V[V.length - 1] ? shown.when.split(". ").slice(1).join(". ") : shown === V[V.length - 1] ? x.when : shown.when))}</span></p>${trail}
      ${v < V.length - 1 ? `<p class="note">This is an earlier wording. It was changed after a check.</p>` : S.leaving ? `<p class="why"><label for="why">Why leave it out?</label><input id="why" type="text" autocomplete="off" value="${esc((c && c.why) || "")}"></p>${action("Leave it out", { cls: "primary", data: { refuse: 1 } })}${action("Cancel", { data: { cancel: 1 } })}`
      : `<div class="links-row">${c ? `<span class="done">${chip(c.keep ? "keep" : "leave out", c.keep ? "pass" : "fail")} ${c.keep ? "" : esc(c.why)}</span>${action("Change the decision", { data: { undo: 1 } })}` : action("Keep", { cls: "primary", data: { keep: 1 } }) + action("Leave out", { data: { leave: 1 } })}</div>`}`, { cls: "head" })
    : card("", `<p class="sentence data">${words(s.asked)}</p><p>This study is listed, with its files. Its statements haven't been drawn out yet.</p>${s.parts.length ? doc("The report's own headings", `<ul>${s.parts.map((p) => `<li class="data">${words(p)}</li>`).join("")}</ul>`) : ""}`, { cls: "head" });
  return `<h2>Engine</h2>${controls}${head}${hint(x ? "How this statement got here, left to right. Pick a step to see what it was given and what it said." : "What's on record so far. Grey steps haven't happened.")}${boardHtml(M, { sel: S.box, cross: S.cross, col: S.col, crossBody })}`;
}
const remark = (q) => `<div class="remark"><p>${chip(q.serious ? "serious" : "small", q.serious ? "fail" : "amber")} <b>${esc(KIND[q.kind] || q.kind || "Remark")}</b></p><p class="data">${words(q.what)}</p></div>`;
const round = (p, n, of) => `${of > 1 ? `<h3>${["First", "Second", "Third", "Fourth"][n] || `Number ${n + 1}`} time, ${esc(p.by)}</h3>` : `<h3>${esc(p.by)} said</h3>`}${p.said.length ? p.said.map(remark).join("") : "<p>No objection.</p>"}`;
const fileRow = ([d, f], line) => item(data(base(f.at)), { pick: { file: d }, sub: `${esc(f.repo.split("/")[1])}${f.date ? `, ${day(f.date)}` : ""}${uses.get(d).size > 1 ? `, in ${uses.get(d).size} studies` : ""}` });
function crossBody(id) {
  const { s, x, rep } = M, V = versions(M);
  if (id === "ask") return `<p>The question:</p><blockquote class="data">${words(s.asked)}</blockquote>${M.plans.length ? `<p>${s.planned ? "And a plan, written before the report." : "The plan on record isn't older than the report, so it can't show what was expected beforehand."}</p>${M.plans.map((p) => fileRow(p)).join("")}` : `<p class="note">No plan is on record, so what was expected beforehand isn't known.</p>`}`;
  if (id === "quote") return `<p>The report's own words, from line ${x.line}:</p><blockquote class="data">${words(x.quote)}</blockquote>${action(`Read line ${x.line} of the report`, { href: gh(rep[1], x.line), cls: "primary" })}`;
  if (id === "first") return `<p>The statement as it was first written:</p><blockquote class="data">${words(V[0].says)}</blockquote>${fields([["Strength", STRENGTH[V[0].strength][0]], ["Conditions", words(V[0].when)]])}`;
  return V.length > 1 ? `<p>The statement changed on the way. First:</p><blockquote class="data">${words(V[0].says)}</blockquote><p>Now:</p><blockquote class="data">${words(x.says)}</blockquote>${V[0].when !== V[V.length - 1].when ? `${doc("The conditions changed too", `<p>First: <span class="data">${words(V[0].when)}</span></p><p>Now: <span class="data">${words(V[V.length - 1].when)}</span></p>`)}` : ""}` : `<p>The statement went through unchanged:</p><blockquote class="data">${words(x.says)}</blockquote>`;
}
function panelBox(k) {
  const { s, x, rep } = M, b = M.columns.flatMap((c) => c.boxes).find((y) => y.key === k); if (!b) return;
  const top = `<h2>${esc(b.name)} ${chip(b.word, b.tone)}</h2>`, off = (t) => side(top + `<p>${t}</p>`);
  if (k === "sign") return off("Records get signed after a person has decided. None has been signed so far.");
  if (b.ran === false && ["words", "cond", "code", "decide"].includes(k) || !x && ["look", "challenge", "outside"].includes(k)) return off("This study's statements haven't been drawn out of its report yet.");
  if (k === "plan") return side(top + (M.plans.length ? `<p>${s.planned ? "Written before the report, so it shows what was expected beforehand." : "The plan on record isn't older than the report."}</p>${M.plans.map((p) => fileRow(p)).join("")}` : "<p>No plan was found for this study. What was expected beforehand isn't known.</p>"));
  if (k === "object") return side(top + (M.read.length ? `<p>What the study examined.</p>${M.read.map((p) => fileRow(p)).join("")}` : "<p>The report doesn't name one file that it examined.</p>"));
  if (k === "tests") return side(top + (M.tests.length ? `<p>The tests written for this study.</p>${M.tests.map((p) => fileRow(p)).join("")}` : "<p>No test file is listed with this study.</p>"));
  if (k === "report") return side(`${top}${x ? `<p>The words this statement rests on:</p><blockquote class="data">${words(x.quote)}</blockquote>${action(`Read line ${x.line} of the report`, { href: gh(rep[1], x.line), cls: "primary" })}` : action("Read the report", { href: gh(rep[1]), cls: "primary" })}<h3>The file</h3>${fileRow(rep)}${kin(s)}`);
  if (k === "words") return side(`${top}<p class="data">${words(x.says)}</p>${fields([["Strength", x.strength === "measured" ? "The report describes a measurement, a run, a proof or a reading of the thing itself." : "The report reasons its way there."], ["Written by", esc(M.past[0].by)], ["Kind", esc(x.kind)]])}${M.mends.length ? `<h3>Earlier wordings</h3>${versions(M).slice(0, -1).map((p, n) => doc(n ? `Wording ${n + 1}, by ${esc(p.by)}` : `First, by ${esc(p.by)}`, `<p class="data">${words(p.says)}</p>`)).join("")}` : ""}${ceg(s, x)}`);
  if (k === "cond") return side(`${top}<p class="data">${words(conditions(x.when))}</p>${fields([["Read from", esc(s.repo.split("/")[1])], ["Report written", esc(day(s.date))]])}`);
  if (k === "code") return side(`${top}<p>Code looked for the quote in the report, word for word, and found it at line ${x.line}. It also checks that each number in the statement is in the report, and that the record is complete.</p><h3>What it was given</h3><p>The statement and the whole report.</p>${ceg(s, x)}`);
  if (k === "look") return side(top + (M.checks.length ? `<p>A small model read the statement against the report, looking for what was left out, wrong or overstated.</p>${M.checks.map((p, n) => round(p, n, M.checks.length)).join("")}<h3>What it was given</h3><p>The statement, the whole report and the lessons from earlier harvests.</p>` : "<p>This statement was split off later, by a mend. The challenge read it instead.</p>"));
  if (k === "challenge") return side(top + (M.duels.length ? `<p>A stronger model tried to find fault. It's asked when the simple check or the writer wasn't sure.</p>${M.duels.map((p, n) => round(p, n, M.duels.length)).join("")}${M.sides.map((q) => `<h3>Both sides</h3><p class="data">${words(q.what)}</p>${doc("The objection is right, because", `<p class="data">${words(q.for)}</p>`, { open: true })}${doc("The statement can stand, because", `<p class="data">${words(q.against)}</p>`, { open: true })}`).join("")}<h3>What it was given</h3><p>The statement, the whole report and the lessons. It wasn't told what the simple check said.${M.duels.length > 1 ? " After a serious objection, it's given the study's own tests as well." : ""}</p>` : "<p>The last simple check found nothing wrong and the writer was sure, so no challenge was needed.</p>"));
  if (k === "outside") return side(top + (M.out ? `<p>A model from another maker read a sample of what had been agreed.</p>${round(M.out, 0, 1)}${M.out.said.some((q) => q.serious) ? `<p class="note">These objections haven't been checked against the report yet.</p>` : ""}` : "<p>Only a sample of the agreed statements is shown to a model from another maker. This one wasn't in it.</p>"));
  if (k === "decide") { const c = chosen[x.id]; return side(`${top}<p>${c ? (c.keep ? "It's marked to keep." : `It's marked to leave out: ${esc(c.why)}`) : "A person decides whether this counts as a finding."}</p><p class="note">Decisions stay in this browser until they're saved as a file. The harness reads that file, and only then does anything change.</p>${Object.keys(chosen).length ? action("Save the decisions as a file", { data: { save: 1 } }) : ""}`); }
}
const kin = (s) => (near.get(s.id).size ? `<h3>Studies that share a file</h3>${[...near.get(s.id)].map((i) => studyRow(byId.get(i))).join("")}` : "");
const ceg = (s, x) => doc("The CEG row", `${fields([["Type", data(x.row.type)], ["Dimension", data(x.row.dimension)], ["Statement", data(x.id)], ["Signed", "not yet"]])}<h3>Evidence it points to</h3>${x.refs.map((r) => `<p><span class="mono">${esc(r)}</span><br><span class="note">${r === s.digest ? "the study's record" : D.files[r] ? esc(D.files[r].at) : "a stored file"}</span></p>`).join("")}`, { cls: "tech" });
function panelFile(d) {
  const f = D.files[d], L = [...uses.get(d)].map((i) => byId.get(i));
  side(`<h2 class="data">${esc(base(f.at))}</h2>${action("Open it on GitHub", { href: gh(f), cls: "primary" })}<h3>${L.length === 1 ? "In one study" : `In ${L.length} studies`}</h3>${L.map(studyRow).join("")}${doc("The record", fields([["Where", data(f.at)], ["Repository", esc(f.repo)], ["Date", esc(f.date || "not recorded")], ["Fingerprint", `<span class="mono">${esc(d)}</span>`], ["Commit", `<span class="mono">${esc(f.commit)}</span>`]]), { cls: "tech" })}`);
}

// ------------------------------------------------------------------ the runs
const runName = (r) => (r.again ? "Second look" : "First read") + (r.done < r.parts && r.again ? ", stopped at its limit" : "") + (r.again && r.parts < D.runs[0].parts ? ", the rest" : "");
const runChip = (r) => { const n = r.planted.filter((p) => p.seen).length; return r.planted.length ? chip(`${n} of ${r.planted.length} planted mistakes caught`, n === r.planted.length ? "pass" : "amber") : chip("stopped early", "unk"); };
function viewRuns() {
  return `<h2>Runs</h2>${hint("Each run reads reports and draws out statements. Mistakes are then planted on purpose, to see whether the checking catches them.")}${FIELDS.map(([k, n, , q]) => {
    const R = D.runs.filter((r) => r.field === k), L = D.studies.filter((s) => s.field === k);
    return card(esc(n), `<p>${esc(q)}</p>${R.length ? R.slice().reverse().map((r) => item(esc(runName(r)), { pick: { run: r.id }, sel: S.run === r.id, sub: `${when(r.to)}, $${r.cost.toFixed(2)}`, flag: runChip(r) })).join("") : `<p class="note">${many(L.length, "study", "studies")} listed. No run yet.</p>`}`, { cls: "battery b-" + k });
  }).join("")}`;
}
function panelRun(id) {
  const r = D.runs.find((y) => y.id === id), n = r.planted.filter((p) => p.seen).length, mine = [...says.values()].filter(({ x }) => x.run === id).length;
  side(`<h2>${esc(runName(r))}</h2><p>${esc(FNAME[r.field])}, ${when(r.to)}. It finished ${r.done} of ${many(r.parts, "part")}${r.done < r.parts ? " before it reached its limit" : ""}. ${mine ? `${many(mine, "statement")} here come${mine === 1 ? "s" : ""} from it.` : "Later runs replaced its statements."}</p>
    ${r.planted.length ? `<h3>Planted mistakes</h3><p>${n} of ${r.planted.length} caught.</p>${(() => { const row = (p) => item(esc(PLANT[p.kind] ? PLANT[p.kind][0].toUpperCase() + PLANT[p.kind].slice(1) : p.kind), { pick: says.has(p.of) ? { goto: p.of } : null, flag: chip(p.seen ? "caught" : "missed", p.seen ? "pass" : "fail") }); return [...r.planted.filter((p) => !p.seen).map(row), doc(`The ${n} it caught`, r.planted.filter((p) => p.seen).map(row).join(""))]; })().join("")}` : `<p class="note">No mistakes were planted in this run.</p>`}
    ${r.outside[0] ? `<h3>A model from another maker</h3><p>${esc(r.who.outside)} read ${r.outside[0]} agreed statements and raised ${many(r.outside[1], "serious objection")}.</p>` : ""}
    <h3>What it cost</h3><div>${metric(`$${r.cost.toFixed(2)}`, `of a $${r.cap.toFixed(2)} limit`)}</div>${doc("Step by step", fields(Object.entries(r.steps).map(([k, c]) => [STEP[k] || k, `$${c.toFixed(2)}`])))}
    ${doc("Who did what", fields([["Writing", esc(r.who.writer)], ["Simple check", esc(r.who.checker)], ["Harder mending", esc(r.who.senior)], ["Challenge", esc(r.who.challenger)], ["Both sides", esc(r.who.third)], ["Another maker", esc(r.who.outside)]]))}`);
}

// ------------------------------------------------------------------ questions and statements, to search
const MODES = [["questions", "studies"], ["all", "every statement"], ["waiting", "waiting for a decision"], ["open", "argued, not looked at"], ["disputed", "still disputed"], ["outside", "another maker objected"], ["kept", "decided here"]];
function studyRow(s) {
  const n = s.says.length, left = s.says.filter((x) => !chosen[x.id]).length;
  return item(data(s.asked).replace(/`([^`]+)`/g, "$1"), { pick: { study: s.id }, sub: `${FNAME[s.field]}, ${day(s.date)}${D.studies.filter((u) => u.asked === s.asked).length > 1 ? `, ${esc(s.id.split(".").pop().replaceAll("_", " "))}` : ""}`, flag: (s.planned ? chip("planned first", "eval") : "") + (n ? chip(left ? `${many(n, "statement")}` : "all decided", left ? "draft" : "pass") : chip("not read yet", "unk")) });
}
const sayRow = ({ x, s }) => item(words(x.says), { pick: { goto: x.id }, cls: "say", sub: `${esc(s.asked)}, ${day(s.date)}`, flag: (x.pile === "disputed" ? chip("still disputed", "fail") : "") + (x.outside ? chip(many(x.outside, "objection"), "fail") : "") + strength(x) });
function found() {
  const q = S.q.toLowerCase().split(/\s+/).filter(Boolean), hit = (t) => q.every((w) => t.toLowerCase().includes(w));
  if (S.mode === "questions") return D.studies.filter((s) => (!S.field || s.field === S.field) && hit(`${s.asked} ${s.id} ${s.parts.join(" ")} ${s.says.map((x) => x.says).join(" ")}`));
  return [...says.values()].filter(({ x, s }) => (!S.field || s.field === S.field) && hit(`${x.says} ${x.when} ${s.asked} ${x.id}`) && { all: true, waiting: !chosen[x.id], open: x.strength === "open", disputed: x.pile === "disputed", outside: x.outside, kept: chosen[x.id] }[S.mode]);
}
function resultsHtml() {
  const L = found(), Q = S.mode === "questions", row = Q ? studyRow : sayRow;
  const count = `<p class="note" role="status">${Q ? many(L.length, "study", "studies") : many(L.length, "statement")}</p>`;
  if (!L.length) return count + state("empty", hint("Nothing matches. Try fewer words, or show something else."));
  if (Q && !S.q && !S.field) return FIELDS.map(([k, n, , q]) => { const I = L.filter((s) => s.field === k); return card(esc(n), `<p>${esc(q)}</p>${doc(`${many(I.length, "study", "studies")} <span class="dim">${I.filter((s) => s.says.length).length || "none"} read so far</span>`, I.slice().reverse().map(row).join(""), { cls: "runs-group", id: "g-" + k, open: S.open.has("g-" + k) })}`, { cls: "battery b-" + k }); }).join("");
  return count + L.slice(0, S.shown).map(row).join("") + (L.length > S.shown ? action(`Show ${Math.min(40, L.length - S.shown)} more`, { data: { more: 1 } }) : "");
}
const viewQuestions = () => `<h2>Questions</h2>${hint("What each study asked, and what came out of it.")}<div class="find"><input id="q" type="search" placeholder="Search the studies and statements" aria-label="Search the studies and statements" value="${esc(S.q)}">${choice("Show", "mode", MODES, S.mode)}${choice("Field", "q-field", [["", "all"], ...FIELDS.map(([k, n]) => [k, n])], S.field)}</div><div id="list">${resultsHtml()}</div>`;

// ------------------------------------------------------------------ more
const SHOWN = { cols: ["Writer", "Simple check", "Challenge", "Harder mending", "Both sides", "Another maker", "A person"], rows: [["The question and the report", "yyyyyyy"], ["The plan, where there is one", "yyyyyyy"], ["The statement being checked", "myyyyyy"], ["What a checker objected to", "mnnyynt"], ["The study's own tests", "nnoyont"], ["Lessons from earlier harvests", "yyyynyt"], ["What other studies found", "nnnnnnt"]] };
const MORE = [["map", "The map", "Every study by date, with lines between those that share a file."], ["shown", "What each step is shown", "Who gets to see what, and what's kept from them."], ["lessons", "Lessons", "How earlier harvests went wrong, and what stops it now."], ["prompts", "Instructions", "The exact words each model is given."]];
function viewMore() {
  return `<h2>More</h2>${hint("Views for a closer look.")}${MORE.map(([k, n, w]) => item(n, { pick: { more: k }, sub: w, sel: S.more === k })).join("")}`;
}
function panelMore(k) {
  if (k === "shown") return side(`<h2>What each step is shown</h2><p>No model is shown what another study found. A reader who knows the last answer tends to find it again.</p>${SHOWN.cols.map((c, i) => doc(c, SHOWN.rows.map(([r, v]) => { const t = { y: ["yes", "pass"], m: ["only when mending", "amber"], o: ["if they were opened", "amber"], n: ["never", "unk"], t: ["yes, on this page", "pass"] }[v[i]]; return field(r, chip(...t)); }).join(""), { open: i === 0 })).join("")}`);
  if (k === "lessons") return side(`<h2>Lessons</h2><p>What went wrong in one harvest is told to the next. What a study found never is.</p>${D.lessons.map((l) => doc(esc(l.says), `${fields([["Kept by", esc(l.kept_by)]])}${l.write ? `<h3>What the writer is told</h3><p>${esc(l.write)}</p>` : ""}${l.look ? `<h3>What the checkers are told</h3><p>${esc(l.look)}</p>` : ""}<h3>Where it was seen</h3><ul>${l.seen.map((z) => `<li class="data">${esc(z)}</li>`).join("")}</ul>`)).join("")}`);
  side(`<h2>Instructions</h2><p>The exact words each step is given, before the report itself.</p>${D.prompts.map((p) => doc(`${esc(p.name)} <span class="dim">${esc(D.runs[D.runs.length - 1].who[p.by])}</span>`, `<pre class="data">${esc(p.text.trim())}</pre>`)).join("")}`);
}

// ------------------------------------------------------------------ the panel
const PHONE = matchMedia("(max-width: 760px)");
function sheet(open) { S.sheet = open; document.body.classList.toggle("sheet-open", open); $("side").style.removeProperty("--drag"); arrows(); }
function side(html) { $("sidebody").innerHTML = html; $("side").scrollTop = 0; sheet(true); }
function width(w) { document.documentElement.style.setProperty("--sheet-w", Math.round(Math.max(300, Math.min(760, innerWidth * 0.6, w))) + "px"); S.w = w; arrows(); }
const arrows = () => requestAnimationFrame(() => { if (S.view === "engine" && M && !PHONE.matches) drawArrows(M, S.box); if (map) map.draw(); });

// ------------------------------------------------------------------ moving around
const DOM = { today: viewToday, engine: viewEngine, runs: viewRuns, questions: viewQuestions, more: viewMore };
function render(keep = true) {
  const v = $("view"), top = v.scrollTop, bx = $("board") ? $("board").scrollLeft : 0;
  badge();
  if (DOM[S.view]) { v.innerHTML = DOM[S.view](); v.scrollTop = keep ? top : 0; if ($("board") && PHONE.matches) $("board").scrollLeft = keep ? bx : 0; }
  arrows();
}
function panel() {
  if (S.view === "engine" && S.cross) return side(`<h2>What crossed to ${esc(M.columns.find((c) => c.cross && c.cross.id === S.cross).cross.to)}</h2>${crossBody(S.cross)}`);
  if (S.view === "engine" && S.box && M) return panelBox(S.box);
  if (S.view === "runs" && S.run) return panelRun(S.run);
  if (S.view === "more" && S.more) return panelMore(S.more);
  if (S.view === "map" && S.study && S.sheet) return panelStudy(S.study);
  $("sidebody").innerHTML = hint("Pick something to see more about it."); sheet(false);
}
function panelStudy(id) {
  const s = byId.get(id);
  side(`<h2 class="data">${words(s.asked)}</h2><p>${chip(s.says.length ? many(s.says.length, "statement") : "not read yet", s.says.length ? "draft" : "unk")} ${s.planned ? chip("planned first", "eval") : ""}</p>${action("Open it in the Engine", { cls: "primary", data: { study: id } })}${fields([["Field", esc(FNAME[s.field])], ["Report written", esc(day(s.date))]])}${s.says.length ? `<h3>What it found</h3>${s.says.slice(0, 4).map((x) => item(words(x.says), { pick: { goto: x.id } })).join("")}${s.says.length > 4 ? `<p class="note">And ${s.says.length - 4} more, in the Engine.</p>` : ""}` : ""}${kin(s)}`);
}
function url(push) {
  const u = new URL(location.href), p = new URLSearchParams(); p.set("view", S.view);
  if (S.view === "engine") { p.set("id", S.say || S.study); if (S.box) p.set("box", S.box); if (S.cross) p.set("cross", S.cross); }
  if (S.view === "runs" && S.run) p.set("run", S.run); if (S.view === "more" && S.more) p.set("show", S.more); if (S.view === "questions" && S.mode !== "questions") p.set("only", S.mode);
  u.search = p; if (u.href !== location.href) history[push ? "pushState" : "replaceState"](null, "", u);
}
async function go(view, o = {}, push = true) {
  const moved = view !== S.view || (o.say && o.say !== S.say) || (o.study && o.study !== S.study);
  if (o.say) { S.say = o.say; S.study = says.get(o.say).s.id; } else if (o.study) { const s = byId.get(o.study); S.study = s.id; S.say = s.says.length ? s.says[0].id : null; }
  if (view === "engine" && !S.study) { const f = undecided()[0] || [...says.values()][0]; S.say = f.x.id; S.study = f.s.id; }
  if (moved) { S.ver = null; S.leaving = false; S.col = 0; }
  S.view = view; S.box = o.box ?? (view === "engine" && moved && !o.cross ? null : o.cross ? null : S.box); S.cross = o.cross || null; S.run = o.run || (view === "runs" && !moved ? S.run : null); S.more = o.more || null;
  if (o.only) { S.mode = o.only; S.q = ""; S.field = ""; S.shown = 40; }
  document.body.dataset.view = view; const canvas = view === "map"; document.body.classList.toggle("canvasview", canvas);
  $("view").hidden = canvas; $("stagewrap").hidden = !canvas; $("tip").style.display = "none";
  for (const b of document.querySelectorAll("#tabs button")) { const on = b.dataset.view === (view === "map" ? "more" : view); b.classList.toggle("on", on); if (on) b.setAttribute("aria-current", "page"); else b.removeAttribute("aria-current"); }
  url(push);
  if (canvas && !map) map = createMap($("stage"), $("tip"), { studies: D.studies, near, fields: FIELDS, pick: (id) => { S.study = id; S.say = null; panelStudy(id); } });
  if (view === "today") { lastSeen = D.news[D.news.length - 1].at; store.set("seen", lastSeen); }
  render(!moved);
  if (view === "engine" && S.say && !H) { H = await (await fetch("data/history.json")).json(); render(false); }
  panel();
}
function badge() {
  const n = lastSeen ? D.news.filter((x) => x.at > lastSeen).length : 0, b = document.querySelector('#tabs [data-view="today"] .n');
  b.textContent = n || ""; b.hidden = !n; b.setAttribute("aria-label", many(n, "new result")); document.title = `${n ? `(${n}) ` : ""}CIRIS Study`;
}
function decide(v) { const x = says.get(S.say).x; chosen = current(); if (v) chosen[S.say] = { ...v, says: x.says, when: x.full }; else delete chosen[S.say]; store.set("decisions", chosen); S.leaving = false; }
function save() {
  const L = Object.entries(chosen), out = { runs: {} };
  for (const [k, v] of L) { const r = (out.runs[says.get(k).x.run] ??= { keep: [], refuse: {}, read: {} }); if (v.keep) r.keep.push(k); else r.refuse[k] = v.why; r.read[k] = [v.says, v.when]; }
  const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([JSON.stringify(out, null, 1) + "\n"], { type: "application/json" })); a.download = "decisions.json"; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  notice(`Saved ${many(L.length, "decision")} to decisions.json.`);
}
let fade = 0;
function notice(t, act = "") { $("notice").innerHTML = `<span>${esc(t)}</span>${act}`; $("notice").hidden = false; clearTimeout(fade); if (!act) fade = setTimeout(() => { $("notice").hidden = true; }, 5000); }
function pickOne(o) {
  if (o.goto) return go("engine", { say: o.goto }); if (o.study) return S.view === "map" ? panelStudy(o.study) : go("engine", { study: o.study }); if (o.run) return go("runs", { run: o.run });
  if (o.more) return o.more === "map" ? go("map") : go("more", { more: o.more }); if (o.file) return panelFile(o.file); if (o.gate) return panelGate(o.gate);
  if (o.box) { S.box = o.box; S.cross = null; url(true); render(); return panel(); }
  if (o.ver !== undefined) { S.ver = o.ver; render(); }
}
document.addEventListener("click", (e) => {
  const t = e.target.closest("[data-pick]"), b = e.target.closest("button[data-b=Action], #scrim"), d = b ? b.dataset : {};
  if (t && !(b && t.contains(b))) return pickOne(JSON.parse(t.dataset.pick));
  if (!b) return;
  if (b.id === "sheetclose" || b.id === "scrim") { if (S.view === "engine") { S.box = null; S.cross = null; url(false); render(); } sheet(false); }
  else if (b.id === "rail") sheet(true);
  else if (d.goto) go("engine", { say: d.goto, box: d.box }); else if (d.study) go("engine", { study: d.study });
  else if (d.gate) { const g = D.gates.find((x) => x.id === d.gate).go; go(g.view === "say" ? "questions" : g.view, g); }
  else if (d.cross) { S.cross = d.cross; S.box = null; url(true); render(); panel(); }
  else if (d.ecol) { S.col = +d.ecol; const x = $("board"); x.scrollTo({ left: S.col * x.clientWidth, behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" }); }
  else if (d.step) { const i = list.indexOf(S.say) + +d.step; go("engine", { say: list[i], box: S.box }); }
  else if (d.keep) { decide({ keep: true }); const n = next(); notice("Marked to keep."); if (n) go("engine", { say: n, box: S.box }); else go("today"); }
  else if (d.leave) { S.leaving = true; render(); $("why").focus(); } else if (d.cancel) { S.leaving = false; render(); }
  else if (d.refuse) refuse(); else if (d.undo) { decide(null); render(); panel(); } else if (d.save) save();
  else if (d.more) { S.shown += 40; $("list").innerHTML = resultsHtml(); } else if (d.reload) location.reload();
});
const next = () => { const i = list.indexOf(S.say); return list.slice(i + 1).concat(list.slice(0, i)).find((k) => !chosen[k]); };
function refuse() { const w = $("why").value.trim(); if (!w) { $("why").focus(); return notice("Say why in a few words. The reason is kept with the record."); } decide({ keep: false, why: w }); const n = next(); notice("Marked to leave out."); if (n) go("engine", { say: n, box: S.box }); else go("today"); }
document.addEventListener("keydown", (e) => {
  const t = e.target.closest && e.target.closest("[data-pick]");
  if (t && t.tagName !== "BUTTON" && (e.key === "Enter" || e.key === " ")) { e.preventDefault(); return pickOne(JSON.parse(t.dataset.pick)); }
  if (e.target.id === "why" && e.key === "Enter") return refuse();
  if (e.key === "Escape" && S.sheet) return $("sheetclose").click();
  if (["SELECT", "INPUT"].includes(e.target.tagName) || e.target.id === "divider") return;
  if (S.view === "engine" && S.say && (e.key === "ArrowRight" || e.key === "ArrowLeft")) { const i = list.indexOf(S.say) + (e.key === "ArrowRight" ? 1 : -1); if (list[i]) go("engine", { say: list[i], box: S.box }); }
});
document.addEventListener("input", (e) => { if (e.target.id === "q") { S.q = e.target.value; S.shown = 40; $("list").innerHTML = resultsHtml(); } });
document.addEventListener("change", (e) => {
  const v = e.target.value, f = { mode: () => { S.mode = v; url(false); }, "q-field": () => { S.field = v; } }[e.target.id];
  if (f) { f(); S.shown = 40; $("list").innerHTML = resultsHtml(); }
  if (e.target.id === "p-field") { const L = D.studies.filter((s) => s.field === v); go("engine", { study: (L.find((s) => s.says.length) || L[L.length - 1]).id }); }
  if (e.target.id === "p-study") go("engine", { study: v }); if (e.target.id === "p-say") go("engine", { say: v, box: S.box });
});
document.addEventListener("toggle", (e) => { const d = e.target; if (d.id === "chg" && PHONE.matches) S.chg = d.open; if (d.id && d.id.startsWith("g-")) S.open[d.open ? "add" : "delete"](d.id); }, true);
document.addEventListener("scroll", (e) => { const b = e.target; if (b.id !== "board" || !PHONE.matches) return; S.col = Math.round(b.scrollLeft / b.clientWidth); for (const x of document.querySelectorAll("#estrip [data-ecol]")) x.classList.toggle("on", +x.dataset.ecol === S.col); }, true);
for (const b of document.querySelectorAll("#tabs button")) b.addEventListener("click", () => go(b.dataset.view));
addEventListener("resize", arrows); PHONE.addEventListener("change", () => render());
{
  const dv = $("divider"); let drag = false;
  dv.addEventListener("pointerdown", (e) => { drag = true; dv.setPointerCapture(e.pointerId); e.preventDefault(); });
  dv.addEventListener("pointermove", (e) => { if (drag) width($("main").getBoundingClientRect().right - e.clientX - 4); });
  dv.addEventListener("pointerup", () => { drag = false; });
  dv.addEventListener("keydown", (e) => { const k = { ArrowLeft: 24, ArrowRight: -24 }[e.key]; if (k) { width((S.w || 400) + k); e.preventDefault(); } });
}
function fromUrl() {
  const q = new URLSearchParams(location.search), v = VIEWS.includes(q.get("view")) ? q.get("view") : "today", id = q.get("id"), o = {};
  if (v === "engine") { if (says.has(id)) o.say = id; else if (byId.has(id)) o.study = id; S.box = null; if (q.get("box")) o.box = q.get("box"); if (q.get("cross")) o.cross = q.get("cross"); }
  if (v === "runs" && D.runs.some((r) => r.id === q.get("run"))) o.run = q.get("run"); if (v === "more") o.more = q.get("show"); if (v === "questions") { const m = q.get("only"); S.mode = MODES.some((x) => x[0] === m) ? m : "questions"; }
  return go(v, o, false);
}
addEventListener("popstate", fromUrl);
// an open page asks once a minute whether something finished
setInterval(async () => {
  if (document.hidden) return;
  try { const n = await (await fetch("data/news.json", { cache: "no-store" })).json(); if (n.built !== D.built) notice("New results are in.", action("Show them", { cls: "primary", data: { reload: 1 } })); } catch { /* offline: the page goes on working */ }
}, 60000);

// ------------------------------------------------------------------ start
try {
  const r = await fetch("data/index.json"); if (!r.ok) throw new Error(`data/index.json: ${r.status}`);
  D = await r.json();
  for (const s of D.studies) { byId.set(s.id, s); near.set(s.id, new Set()); for (const x of s.says) says.set(x.id, { x, s }); for (const [, f] of s.refs) { if (!uses.has(f)) uses.set(f, new Set()); uses.get(f).add(s.id); } }
  for (const set of uses.values()) for (const p of set) for (const q of set) if (p !== q) near.get(p).add(q);
  list = [...says.keys()]; chosen = current();
  FIELDS.sort((a, b) => D.studies.some((s) => s.field === b[0] && s.says.length) - D.studies.some((s) => s.field === a[0] && s.says.length));
  $("about").innerHTML = `<p>Everything here comes from public files at fixed versions in CIRISLock, RATCHET and coherence-ratchet. The studies are those repositories' own. The statements are drafts drawn out by AI models. None has been kept by a person or signed.</p><p class="note">Written ${when(D.built)}. The look and the building blocks are ${link("https://cirisai.github.io/RATCHET/explorer/", "RATCHET's explorer")}, the drawing is holon-draw, and the statement of what's in the way follows ${link("https://github.com/CIRISAI/CIRISGrace", "CIRISGrace")}. How statements are drawn out is in ${link("https://github.com/CIRISAI/CIRISStudy/blob/main/HARVEST.md", "HARVEST.md")}.</p>`;
  $("status").textContent = ""; await fromUrl();
} catch (e) { console.error(e); $("status").textContent = `The page didn't load (${e.message}). Reload it to try again.`; }
window.__study = S;
