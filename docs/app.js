// CIRIS Study's explorer. The look (./styles.css), the building blocks (./ui.js) and the drawing engine (./holon-draw) are RATCHET's
// explorer's, copied and unedited. ./board.js is the step-by-step board, ./map.js the map. This file is the views, from the top down:
//   mission    why each project exists, and how far its studies have got
//   fields     the same studies by the kind of question they ask
//   study      one question: the answer so far, what is promised, and every round that led there
//   needs      only what a person has to settle: a dispute, or a direction
//   more       the working detail: the harvest runs, a search of everything, the map, what the models are told
//   engine     one statement and how it was checked; reached from a study. A project's own record has no checks here, and is
//              shown as it was written: what it stands on, and what is tied to it
// Each thing is told in one line first. Picking it opens the panel, and long text there is closed until it is asked for.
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
const STRENGTH = { measured: ["somebody looked", "pass"], open: ["argued", "amber"], proved: ["a proof", "pass"], wager: ["a wager", "amber"] };
const KIND = { left_out: "Something was left out", wrong: "It was wrong", stronger: "It said more than the report does", unsure: "Unsure", not_split: "Two claims in one", quote: "The quote didn't support it", "the writer": "The writer was unsure" };
const PLANT = { "number changed": "a number changed", "limit dropped": "a limit dropped", opposite: "a claim reversed", "wrong object": "the wrong thing named", "made general": "a claim made general", "called measured": "an argument called a measurement", "condition dropped": "a condition dropped" };
const STEP = { write: "Writing", look: "Simple check", conditions: "Check for missing conditions", challenge: "Challenge", mend: "Mending", outside: "Another maker's reading", sides: "Setting out both sides", further: "Going back to the tests" };
const VIEWS = ["mission", "fields", "study", "needs", "engine", "runs", "questions", "more", "map"], TAB = { study: "fields", engine: "fields", runs: "more", questions: "more", map: "more" };
const CONF = { high: ["high confidence", "pass"], medium: ["medium confidence", "eval"], low: ["low confidence", "amber"], checking: ["objection open", "unk"], person: ["needs a person", "act"], kept: ["kept by a person", "draft"], out: ["left out by a person", "unk"], unread: ["not read yet", "unk"], drawn: ["no answer yet", "unk"], own: ["its project's own record", "draft"] };
// what a record's own fields mean, in FORMAT.md's words
const STRONG = { proved: "Proved: a proof that a machine or a person can check.", measured: "Measured: somebody looked and reported what they found.", open: "Open: a conclusion that is not settled.", wager: "A wager." };
const HELD = { asserted: "Asserted: its author stands behind it.", reported: "Reported: a source says so." };
const GROUND = { proof: "A proof", run: "The record of a measurement", replay: "A run made again, with the same output", source: "A document that says so", control: "A check on the instrument", rests_on: "It rests on", case_of: "The lesson it is a case of", mentions: "Named, and not relied on" };
const REL = { tests: ["tests", "is tested by"], supports: ["supports", "is supported by"], contradicts: ["contradicts", "is contradicted by"], qualifies: ["qualifies", "is qualified by"], corrects: ["corrects", "is corrected by"], repeats: ["repeats", "is repeated by"], same_evidence: ["has the same evidence as", "has the same evidence as"],
  led_to: ["led to", "came from"], part_of: ["is part of", "has as a part"], spoils: ["spoils", "is spoiled by"], credits: ["credits", "is credited by"], replaces: ["replaces", "is replaced by"], related: ["is related to", "is related to"] };
const SEALED = { before: ["sealed before the result", "pass"], after: ["sealed after the result", "amber"], unknown: ["order not known", "unk"] };
const MATCH = { met: ["met", "pass"], missed: ["missed", "fail"], unclear: ["unclear", "amber"], "none favoured": ["no answer favoured", "unk"], void: ["void", "unk"], not_run: ["not run", "unk"], unfinished: ["not finished", "unk"] };
const ROLE = { premise: "premise", test: "test", limit: "limit", lesson: "lesson", background: "background" };
const STATUS = { yes: ["yes", "pass"], no: ["no", "fail"], partly: ["partly", "amber"], open: ["not settled", "unk"] };
const ROUND = { broken: ["broken", "fail"], faults: ["faults found", "amber"], held: ["held", "pass"], declined: ["not attacked", "unk"] };
const FOUND = { break: ["a break", "fail"], critical: ["a break", "fail"], high: ["serious", "fail"], fault: ["a fault", "amber"], medium: ["a fault", "amber"], "state machine": ["a fault", "amber"], overstated: ["said too much", "unk"], gap: ["left unsaid", "unk"], doc: ["wording", "unk"], wording: ["wording", "unk"], low: ["minor", "unk"] };
const BY = { machine: ["proved by machine", "pass"], paper: ["proved on paper", "pass"], run: ["tested", "eval"], assumed: ["rests on an assumption", "amber"] };

const $ = (id) => document.getElementById(id);
const S = { view: "", study: null, say: null, box: null, cross: null, ver: null, col: 0, run: null, topic: null, sub: null, more: null, q: "", mode: "questions", field: "", shown: 40, leaving: false, open: new Set(), sheet: false };
let D, H = null, O = null, K = null, byId = new Map(), topics = new Map(), topicOf = new Map(), says = new Map(), uses = new Map(), near = new Map(), map = null, M = null, list = [];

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
const disputes = () => [...says.values()].filter(({ x }) => x.conf === "person" && !chosen[x.id]);
let ways = store.get("directions", {});
const openWays = () => D.directions.filter((w) => !ways[w.id]);
const waiting = () => disputes().length + openWays().length;
const conf = (c) => chip(...CONF[c]);
const why = (x) => ({ high: "It was tried, the tests pass when run again, and models from two makers agree with it.",
  medium: x.outside === 0 ? "It was tried, and models from two makers agree that the report bears it out. The tests haven't been run again here." : "It was tried, and the tests pass when run again. No other maker's model has read it.",
  low: x.strength === "open" ? "The report argues it. Nobody ran it." : x.again === "failed" ? "It was tried, but not every test of that study passes today." : "It was tried, but the tests haven't been run again, and no other maker's model has read it.",
  checking: "Another maker's model objected. The objection hasn't been checked against the report yet.", person: "The models still disagree about it.",
  kept: `A person kept it${x.decided && x.decided.at ? ` on ${day(x.decided.at)}` : ""}. ${x.pile === "disputed" ? "The models still disagreed about it." : "It was sent on for another reading, and that reading did not happen."}`,
  out: `A person left it out${x.decided && x.decided.why ? `: ${x.decided.why}` : "."}`,
  own: `It is its project's own record, taken in as it was written there. ${x.fails ? `The format's checker answers that it fails: ${x.fails.map((w) => w.replaceAll("_", " ")).join(", ")}.` : "The format's checker answers that it holds: it is well formed and its parts agree."} No harvest here read it against its sources, and nothing was run again.` })[x.conf];

// ------------------------------------------------------------------ a study: its answer, and the rounds that led there
const attacked = (T) => T.rounds.filter((r) => r.result !== "declined");
const ofMission = (T) => D.missions.find((m) => m.id === T.mission);
function answer(T) {
  if (T.end) return esc(T.end.answer);
  if (T.conf === "own") return `No answer is drawn here. These are ${esc(ofMission(T).name)}'s own records of its work, shown as they were written.`;
  if (T.conf === "drawn") return "The reports have been read. The answer hasn't been drawn yet.";
  if (!T.rounds) return toRead(T) < T.reports.length ? `No answer yet. ${toRead(T)} of ${many(T.reports.length, "report")} ${toRead(T) === 1 ? "is" : "are"} still to be read.` : `Not read yet. ${many(T.reports.length, "report is", "reports are")} waiting.`;
  const last = attacked(T).at(-1), n = T.rounds.filter((r) => r.result === "broken" && r !== last).length;
  return last.result === "held" ? `Yes, as far as it has been tried. The last attack, on version ${last.version}, found no break. It was broken in ${many(n, "earlier round")}, and each break was answered.` : `Not yet. The last attack, on version ${last.version}, found ${last.result === "broken" ? "a break" : "faults"}.`;
}
// the reports of a study that nobody has drawn a statement from yet
const toRead = (T) => D.studies.filter((s) => T.reports.includes(s.id) && !s.says.length && !s.read).length;
const short = (T) => (T.end ? esc(T.end.short) : T.conf === "own" ? `${many(T.reports.reduce((n, i) => n + byId.get(i).says.length, 0), "statement")} in ${many(T.reports.length, "folder")}, as written there` : T.conf === "drawn" ? "The reports have been read" : T.rounds ? `${attacked(T).at(-1).result === "held" ? "Held" : "Failed"} the last of ${attacked(T).length} attacks` : toRead(T) < T.reports.length ? `${toRead(T)} of ${many(T.reports.length, "report")} still to read` : `${many(T.reports.length, "report")} to read`);
const topicRow = (T) => item(esc(T.asks), { pick: { topic: T.id }, cls: "topic", sub: short(T), flag: flagOf(T) });
const flagOf = (T) => (T.end ? chip(...STATUS[T.end.status]) + " " : "") + (T.end && T.end.status === "open" && T.conf !== "person" ? "" : conf(T.conf));
// a project's own studies come after the ones a harvest read, under a line that says what they are
const topicRows = (L) => { const a = L.filter((T) => !T.own), b = L.filter((T) => T.own); return a.map(topicRow).join("") + (b.length ? `<p class="note ownline">Its own records of work going forward, as it wrote them:</p>${b.map(topicRow).join("")}` : ""); };
const spread = (L) => Object.keys(CONF).map((c) => [c, L.filter((x) => x.conf === c).length]).filter(([, n]) => n);
function viewMission() {
  const fresh = seenBefore ? D.news.filter((n) => n.at > seenBefore) : [], n = waiting();
  return `<h2>What is all this for?</h2>${card("", `<p class="sentence">${esc(D.meta.says)}</p><p class="note">${link(D.meta.at, D.meta.name)}, the CIRIS mission.</p>`, { cls: "head" })}
    ${fresh.length ? `<p>${chip("new", "draft")} ${many(fresh.length, "run")} finished since the last visit. ${action("See what changed", { data: { to: "runs" } })}</p>` : ""}
    ${n ? `<p>${chip(String(n), "act")} ${n === 1 ? "thing needs" : "things need"} a person. ${action("See them", { data: { to: "needs" } })}</p>` : ""}
    ${D.missions.map((m) => card(esc(m.name), `<p class="why-line data">${esc(m.why[0].toUpperCase() + m.why.slice(1))}</p>${topicRows(D.topics.filter((T) => T.mission === m.id))}${doc("How it goes about it", `<p class="data">${esc(m.how[0].toUpperCase() + m.how.slice(1))}</p><p class="note">Both lines are from ${link(`https://github.com/${m.repo}/blob/${m.at}/README.md`, "its own README")}.</p>`)}`, { cls: "mission" })).join("")}`;
}
const viewFields = () => `<h2>Fields</h2>${hint("The same studies, by the kind of question they ask.")}${FIELDS.map(([k, n, , q]) => card(esc(n), `<p>${esc(q)}</p>${topicRows(D.topics.filter((T) => T.field === k))}`, { cls: "battery b-" + k })).join("")}`;
const promiseChips = (p) => p.by.map((b) => chip(...BY[b])).join("");
function viewStudy() {
  const T = topics.get(S.topic), m = D.missions.find((x) => x.id === T.mission), back = `<p class="crumb">${action(`← ${FNAME[T.field]}`, { data: { to: "fields" } })}</p>`;
  if (T.conf === "own") {
    const R = T.reports.map((i) => byId.get(i)), L = R.flatMap((s) => s.says), n = (k) => R.reduce((a, s) => a + (s.records[k] || 0), 0), up = R[0].report.split("/").slice(0, -1).join("/");
    const kinds = Object.entries(L.reduce((o, x) => { o[x.kind] = (o[x.kind] || 0) + 1; return o; }, {})).sort((a, b) => b[1] - a[1]);
    return `${back}<h2>${esc(T.asks)}</h2>
    ${card("", `<p class="sentence">${answer(T)}</p><p>${conf("own")} No harvest here read them against their sources, and nothing was run again. What is known of each is what its record says.</p><p class="note">${many(R.length, "folder")} of ${link(`https://github.com/${R[0].repo}/tree/${R[0].commit}/${up}`, up)} in ${esc(m.name)}, read at <span class="mono">${esc(R[0].commit.slice(0, 8))}</span>: ${many(n("statement"), "statement")}, ${many(n("comparison"), "comparison")}, ${many(n("link"), "link")} and ${many(n("use"), "tie")} to tasks. The folders were grouped, and the question worded, by an AI model.</p>`, { cls: "head" })}
    ${doc(`What its ${many(L.length, "statement")} are`, `${kinds.map(([k, c]) => field(k, String(c))).join("")}${action("See them", { data: { conf: "own" } })}`)}
    ${tied(T.ties)}
    ${doc(`The ${many(R.length, "folder")}`, R.map(studyRow).join(""), { open: true })}`;
  }
  if (T.end) {
    const E = T.end, L = T.reports.flatMap((i) => byId.get(i).says), row = (k) => (p, n) => item(words(p.says), { pick: { point: k + n }, sel: S.sub === k + n, flag: chip(many(p.from.length, "statement"), "draft") });
    return `${back}<h2>${esc(T.asks)}</h2>
    ${card("", `<p class="sentence">${answer(T)}</p><p>${flagOf(T)} ${E.status === "open" ? "The evidence so far doesn't settle it." : T.conf === "person" ? "The models still disagree about this answer." : "That's the confidence of the weakest point under the answer."}</p><p class="note">Drawn by ${esc(E.by[0])} from ${many(E.of, "statement")}, and checked by ${esc(E.by[1])}, from another maker. Where things stood on ${day(T.to)}.${E.behind ? " Some statements have changed since." : ""}</p>`, { cls: "head" })}
    <h3>What it rests on</h3>${E.rests_on.map(row("w")).join("")}
    ${E.against.length ? `<h3>What speaks against it, or limits it</h3>${E.against.map(row("a")).join("")}` : ""}
    <h3>What would settle it</h3><p class="data next">${words(E.next)}</p>
    ${E.said[0].length ? doc(`What ${esc(E.by[1])} objected to at first: ${E.said[0].length}`, `<ul>${E.said[0].map((q) => `<li class="data">${words(q.what)}</li>`).join("")}</ul><p class="note">Each was mended, and it then found ${E.said.at(-1).length ? `${E.said.at(-1).length} still open` : "nothing left to object to"}.</p>`) : ""}
    ${doc(`What was drawn out of it: ${many(L.length, "statement")}`, spread(L).map(([c, n]) => field(many(n, "statement"), `${conf(c)} ${esc(why(L.find((x) => x.conf === c)))} ${action("See them", { data: { conf: c } })}`)).join(""))}
    ${tied(T.ties)}
    ${doc(`The ${many(T.reports.length, "report")}`, T.reports.map((i) => studyRow(byId.get(i))).join(""))}`;
  }
  if (!T.rounds) return `${back}<h2>${esc(T.asks)}</h2>${card("", `<p class="sentence">${answer(T)}</p><p class="note">Written from ${day(T.since)} to ${day(T.to)}. The answer comes once the harvest has read ${toRead(T) < T.reports.length ? "the rest" : "them"}.</p>`, { cls: "head" })}
    ${tied(T.ties)}
    ${doc(`The ${many(T.reports.length, "report")}`, T.reports.map((i) => studyRow(byId.get(i))).join(""))}`;
  const L = T.reports.flatMap((i) => byId.get(i).says), last = T.rounds.length - 1;
  return `${back}<h2>${esc(T.asks)}</h2>
    ${card("", `<p class="sentence">${answer(T)}</p><p>${conf(T.conf)} ${T.outside ? "Somebody from outside has attacked it too." : "Every attack so far was arranged by the project itself. One from outside is what could raise this."}</p>${T.rounds[last].result === "declined" ? `<p class="note">It's now at version ${T.version}. Nobody has attacked a version since ${attacked(T).at(-1).version}.</p>` : ""}`, { cls: "head" })}
    <h3>What it promises</h3>
    ${T.promises.map((p) => item(words(p.says), { pick: { promise: p.n }, sel: S.sub === "p" + p.n, flag: promiseChips(p) })).join("")}
    <h3>How it got here</h3>
    ${hint("Each round, a reader tried to break one version. What they found shaped the next.")}
    <p class="trail rounds">${T.rounds.map((r) => chip(`${r.version} ${ROUND[r.result][0]}`, ROUND[r.result][1] + (S.sub === "r" + r.version ? " on" : ""), { pick: { round: r.version }, title: `Version ${r.version}, ${day(r.date)}` })).join('<span aria-hidden="true">→</span>')}</p>
    ${doc(`What was drawn out of it: ${many(L.length, "statement")}`, spread(L).map(([c, n]) => field(many(n, "statement"), `${conf(c)} ${esc(why(L.find((x) => x.conf === c)))} ${action("See them", { data: { conf: c } })}`)).join(""))}
    ${tied(T.ties)}
    ${doc("Where this comes from", `<p>${link(`https://github.com/${T.file.repo}/blob/${T.file.commit}/${T.file.page}`, `${m.name}'s ${T.file.page}`)} states the promises, and ${link(`https://github.com/${T.file.repo}/blob/${T.file.commit}/${T.file.code}`, T.file.code)} is the code that was attacked.</p>${T.reports.map((i) => studyRow(byId.get(i))).join("")}`)}`;
}
// what is tied to a study's statements, each record counted once
const total = (o) => Object.values(o || {}).reduce((a, b) => a + b, 0);
function tied(t) {
  if (!t || !(t.c || t.l || t.u || t.back)) return "";
  const nc = Object.values(t.c || {}).reduce((a, o) => a + total(o), 0), nl = total(t.l), nu = total(t.u);
  return `<h3>What is tied to its statements</h3>
    ${nc ? doc(`${many(nc, "rule")} of a plan set beside what was found`, `${Object.entries(t.c).map(([k, o]) => field(SEALED[k][0][0].toUpperCase() + SEALED[k][0].slice(1), Object.entries(o).map(([w, n]) => chip(`${n} ${MATCH[w][0]}`, MATCH[w][1])).join(" "))).join("")}<p class="note">Met says the result is what the rule expected. It never says the claim is true. A rule sealed after its result is tentative, and is counted apart.</p>${action("See the statements", { data: { conf: "compared" } })}`) : ""}
    ${nl || t.back ? doc(`${many(nl, "link")} between statements`, `${Object.entries(t.l || {}).map(([k, n]) => field(REL[k] ? REL[k][0] : k, String(n))).join("")}${t.back ? `<p class="note">${many(t.back, "more link")} ${t.back === 1 ? "was" : "were"} taken back by a decision after the run that wrote ${t.back === 1 ? "it" : "them"}.</p>` : ""}<p class="note">A link says how two statements stand to each other. It doesn't say which is right.</p>${action("See the statements", { data: { conf: "linked" } })}`) : ""}
    ${nu ? doc(`${many(nu, "tie")} to tasks`, `${Object.entries(t.u).map(([k, n]) => field(ROLE[k] || k, String(n))).join("")}<p class="note">A tie says where to read. It is not a finding.</p>${action("See the statements", { data: { conf: "tasks" } })}`) : ""}`;
}
const inFile = (T, line, w) => link(`https://github.com/${T.file.repo}/blob/${T.file.commit}/${T.file.code}#L${line}`, w);
function panelPromise(n) {
  const T = topics.get(S.topic), p = T.promises.find((x) => x.n === n);
  side(`<h2 class="data">${words(p.says)}</h2><p>${promiseChips(p)}</p>${p.more ? `<p class="data">${words(p.more.replace(/\*/g, ""))}</p>` : ""}
    <h3>What it rests on</h3><p>${[p.by.includes("machine") && "A proof that a computer has checked.", p.by.includes("paper") && "A proof written out by hand. No computer has checked it.", p.by.includes("assumed") && "Something widely believed and not proved.", p.by.includes("run") && "Tests that try to break it and fail."].filter(Boolean).join(" ")}</p>
    ${p.tests.length ? doc(`${many(p.tests.length, "test")} that guard${p.tests.length === 1 ? "s" : ""} it`, `<ul>${p.tests.map((x) => `<li>${inFile(T, x.line, x.name.replaceAll("_", " "))}</li>`).join("")}</ul>`) : ""}
    ${doc("How it's met", `<p class="data">${words(p.how.replace(/\*/g, ""))}</p>`)}${doc("The whole case, in the design's words", `<p class="data">${words(p.state.replace(/\*/g, ""))}</p>`)}`);
}
function panelPoint(k) {
  const T = topics.get(S.topic), against = k[0] === "a", p = T.end[against ? "against" : "rests_on"][+k.slice(1)];
  side(`<h2>${against ? "A point against, or a limit" : "A point it rests on"}</h2><p class="data">${words(p.says)}</p><h3>It comes from</h3>${p.from.map((i) => { const { x, s } = says.get(i); return item(words(x.says), { pick: { goto: i }, cls: "say", sub: day(s.date), flag: conf(x.conf) }); }).join("")}`);
}
function panelRound(v) {
  const T = topics.get(S.topic), r = T.rounds.find((x) => x.version === v), top = r.found.filter((f) => f.weight < 3), rest = r.found.filter((f) => f.weight > 2), next = r.answered || T.rounds[T.rounds.indexOf(r) + 1]?.version;
  const about = (f) => r.reports.flatMap((i) => byId.get(i).says).filter((x) => x.id === f.id || x.id.startsWith(f.id + "_"));
  const one = (f) => doc(`${chip(...(FOUND[f.kind] || [f.kind, "unk"]))} <span class="data">${words(f.about || f.says.replace(/^[A-Z]+-?\d+\b[\s.,:—-]*(\([^)]*\)[\s.,:—-]*)?((BREAK|FAULT|GAP|DOC|OVERSTATED)\b[\s.,:—-]*)?/, ""))}</span>`, `${f.about ? `<p class="data">${words(f.says)}</p>` : ""}<h3>What was done</h3><p class="data">${f.done ? words(f.done) : `This round came before answers were listed one by one. ${next ? `Version ${next} came next.` : ""}`}</p>${about(f).length ? `<h3>What it says, checked</h3>${about(f).map((x) => item(words(x.says), { pick: { goto: x.id }, flag: conf(x.conf) })).join("")}` : ""}`);
  const held = r.reports.flatMap((i) => byId.get(i).says).filter((x) => /\.held(_\d+)?$/.test(x.id));
  side(`<h2>Version ${v} ${chip(...ROUND[r.result])}</h2><p>${day(r.date)}. ${r.result === "declined" ? `${esc(r.by)} declined to attack, and checked the wording instead.` : `${r.reports.length > 1 ? "Two readers" : "One reader"} tried to break it.`}${next ? ` Version ${next} answered what was found.` : ""}</p>
    ${top.length ? `<h3>What broke</h3>${top.map(one).join("")}` : ""}${rest.length ? doc(`${top.length ? "Smaller things" : "Nothing broke. Smaller things"}: ${rest.length}`, rest.map(one).join("")) : ""}
    ${held.length ? doc(`What was tried and held: ${held.length}`, held.map((x) => item(words(x.says), { pick: { goto: x.id }, flag: conf(x.conf) })).join("")) : ""}
    <h3>The reader's tests, run again</h3><p>${r.failed ? `${r.ran - r.failed} of ${r.ran} pass.` : `All ${r.ran} pass.`}</p>${r.reports.slice(0, 1).map((i) => action("Read the report", { href: gh(fileOf(byId.get(i), "report")[0][1]) })).join("")}`);
}

// ------------------------------------------------------------------ what needs a person, and nothing else
function viewNeeds() {
  const L = disputes(), W = openWays(), n = Object.keys(chosen).length + Object.keys(ways).length;
  return `<h2>Needs a person</h2>${hint("Where the proofs, the code and the checks agree, nothing is asked. What's left is a dispute or a direction.")}
    ${W.map((w) => card(esc(w.asks), `${w.why.map((y) => `<p>${esc(y)}</p>`).join("")}<p>${w.options.map((o) => action(o, { data: { way: w.id, pickway: o } })).join("")}</p>`, { cls: "todo", chip: chip("direction", "act") })).join("")}
    ${L.map(({ x }) => card("Can this stand?", `<p class="data">${words(x.says)}</p>${H ? H[x.id].sides.map((q) => `${doc("The case against", `<p class="data">${words(q.for)}</p>`)}${doc("The case for", `<p class="data">${words(q.against)}</p>`)}`).join("") : ""}<p>${action("Keep it", { cls: "primary", data: { settle: x.id, yes: 1 } })}${action("Leave it out", { data: { settle: x.id } })}${action("How it got here", { data: { goto: x.id, box: "challenge" } })}</p>`, { cls: "todo", chip: chip("disputed", "fail") })).join("")}
    ${!L.length && !W.length ? state("empty", hint("Nothing needs a person.")) : ""}
    ${n ? `<h3>Answered in this browser</h3>${Object.entries(ways).map(([k, v]) => field(D.directions.find((w) => w.id === k)?.asks || k, `${esc(v)} ${action("Change", { data: { unway: k } })}`)).join("")}${Object.entries(chosen).map(([k, v]) => field(v.says, `${chip(v.keep ? "keep" : "leave out", v.keep ? "pass" : "fail")} ${esc(v.why || "")} ${action("Change", { data: { unsettle: k } })}`)).join("")}<p>${action("Save the answers as a file", { cls: "primary", data: { save: 1 } })}</p>` : ""}`;
}
function panelGate(id) {
  const g = D.gates.find((x) => x.id === id);
  side(`<h2>${esc(g.ask)}</h2><p>${chip({ yes: "yes", no: "not passed", you: "waiting for a person", later: "not yet" }[g.is], { yes: "pass", no: "fail", you: "draft", later: "unk" }[g.is])}</p><p>${esc(g.why[0].toUpperCase() + g.why.slice(1))}.</p>${g.next ? `<h3>What happens next</h3><p>${esc(g.next)}</p>` : ""}${g.go ? action({ runs: "See the run", say: "See the statements", needs: "See it", fields: "See the studies" }[g.go.view], { cls: "primary", data: { gate: g.id } }) : ""}`);
}

// ------------------------------------------------------------------ the engine: one statement, step by step
function model(s, x) {
  const h = x && H ? H[x.id] : null, past = h ? h.past : [], plans = fileOf(s, "plan"), read = fileOf(s, "what was read"), tests = fileOf(s, "test"), rep = fileOf(s, "report")[0];
  const checks = past.filter((p) => p.step === "checked"), duels = past.filter((p) => p.step === "challenged"), outs = past.filter((p) => p.step === "outside"), out = outs[outs.length - 1], mends = past.filter((p) => p.step === "mended" || p.step === "added");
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
    challenge: { name: "Challenge", word: !duels.length ? "did not run" : x.pile === "not challenged" ? "not read again" : x.pile === "disputed" ? "disputed" : "agreed", tone: !duels.length || x.pile === "not challenged" ? "unk" : x.pile === "disputed" ? "fail" : "pass", line: !duels.length ? "Nobody asked for one." : duels.some(serious) ? `${duels[0].by} objected ${times(duels.filter(serious).length)}.` : `${duels[0].by} found nothing serious.`, ran: !!duels.length },
    outside: { name: "Another maker", word: !out ? "did not run" : serious(out) ? many(serious(out), "objection") : "agreed", tone: !out ? "unk" : serious(out) ? "fail" : "pass", line: out ? `${out.by} read it.` : "It hasn't been shown to one.", ran: !!out },
    decide: x.decided ? { name: "Decision", word: x.decided.keep ? "kept" : "left out", tone: x.decided.keep ? "pass" : "fail", line: `A person decided${x.decided.at ? `, ${day(x.decided.at)}` : ""}.`, ran: true } : x.conf !== "person" ? { name: "Confidence", word: CONF[x.conf][0].replace(" confidence", ""), tone: CONF[x.conf][1], line: x.conf === "checking" ? "Set once it's checked." : "Set by how far the checks reach.", ran: true } : { name: "Decision", word: !c ? "waiting" : c.keep ? "keep" : "leave out", tone: !c ? "act" : c.keep ? "pass" : "fail", line: c ? "Decided in this browser." : "Waiting for a person.", ran: true } });
  B.sign = { name: "Signature", word: "not yet", tone: "unk", line: "No record is signed.", ran: false };
  const box = (...ks) => ks.map((k) => ({ key: k, ...B[k] }));
  return { s, x, past, sides: h ? h.sides : [], plans, read, tests, rep, checks, duels, outs, out, mends,
    columns: [{ title: "Planned", boxes: box("plan"), cross: { id: "ask", to: "the look" } }, { title: "Looked at", short: "Looked", boxes: box("object", "tests", "report"), cross: x ? { id: "quote", to: "the writer" } : null },
      { title: "Drawn out", short: "Drawn", boxes: box("words", "cond"), cross: x ? { id: "first", to: "the checks" } : null }, { title: "Checked", boxes: box("code", "look", "challenge", "outside"), cross: x ? { id: "final", to: "the result" } : null }, { title: "Settled", boxes: box("decide", "sign"), cross: null }],
    edges: [["plan", "object"], ["plan", "tests"], ["object", "report"], ["tests", "report"], ["report", "words"], ["report", "cond"], ["words", "code"], ["words", "look"], ["cond", "look"], ...(duels.length ? [["look", "challenge"]] : []), ["words", "challenge"], ["words", "outside"], ["code", "decide"], ["look", "decide"], ["challenge", "decide"], ["outside", "decide"]]
      .filter(([a, b]) => B[a].ran !== false && B[b].ran !== false).map(([from, to]) => ({ from, to })) };
}
const versions = (m) => m.past.filter((p) => p.says);
const against = (x) => (x.against ? doc(`${chip(`${many(x.against.length, "record")} ${x.against.length === 1 ? "counts" : "count"} against it`, "amber")}`, x.against.map((a) => `<h3>${a.relation === "contradicts" ? "It is contradicted by" : "It is corrected by"}</h3>${says.has(a.by) ? item(words(says.get(a.by).x.says), { pick: { goto: a.by }, cls: "say", sub: esc(topicOf.get(says.get(a.by).s.id).asks) }) : `<p class="mono">${esc(a.by)}</p>`}<p class="data">${words(a.because)}</p>${!a.own && /\b[AB]\b/.test(a.because) ? `<p class="note">${a.a ? `Where that reason says A, it means ${a.a === x.id ? "this statement, and B the other" : "the other statement, and B this one"}.` : "Where that reason says A or B, it means the two statements, in an order the record does not keep."}</p>` : ""}<p class="note">The tie between the two: ${esc(a.read)}.${a.own ? " The tie is its project's own record, and no reader here was shown it." : ""} A tie says how two statements stand to each other. It doesn't say which is right.</p>`).join("")) : "");
function viewEngine() {
  const s = byId.get(S.study), x = S.say ? says.get(S.say).x : null;
  if (s.own) return viewOwn(s, x);
  if (x && !H) return `${state("loading", hint("Loading what happened to this statement."))}`;
  M = model(s, x);
  const i = x ? list.indexOf(x.id) : -1, V = versions(M), v = S.ver === null ? V.length - 1 : S.ver, shown = V[v], T = topicOf.get(s.id);
  const controls = `<div class="crumb">${action(`← ${esc(T.asks)}`, { data: { back: T.id } })}${x ? `<span class="nav"><span class="note">${s.says.indexOf(x) + 1} of ${s.says.length} from this report</span>${s.says[0] !== x ? action("◀ Previous", { data: { step: -1 } }) : ""}${s.says.at(-1) !== x ? action("Next ▶", { data: { step: 1 } }) : ""}</span>` : ""}</div>`;
  const trail = V.length > 1 ? `<p class="trail">${V.map((p, n) => chip(n === 0 ? "First wording" : n === V.length - 1 ? "Now" : `Wording ${n + 1}`, n === v ? "on" : "", { pick: { ver: n }, title: `Show wording ${n + 1} of ${V.length}` })).join(" → ")}</p>` : "";
  const c = x && chosen[x.id];
  const head = x ? card("", `<p class="sentence says data">${words(shown.says)}</p><p class="holds"><b>Holds when:</b> <span class="data">${words(conditions(shown.when.split(". ").length > 1 && shown !== V[V.length - 1] ? shown.when.split(". ").slice(1).join(". ") : shown === V[V.length - 1] ? x.when : shown.when))}</span></p>${trail}
      ${v < V.length - 1 ? `<p class="note">This is an earlier wording. It was changed after a check.</p>` : S.leaving ? `<p class="why"><label for="why">Why leave it out?</label><input id="why" type="text" autocomplete="off" value="${esc((c && c.why) || "")}"></p>${action("Leave it out", { cls: "primary", data: { refuse: 1 } })}${action("Cancel", { data: { cancel: 1 } })}`
      : x.conf !== "person" ? `<p class="conf">${conf(x.conf)} ${esc(why(x))}</p>` : `<div class="links-row">${c ? `<span class="done">${chip(c.keep ? "keep" : "leave out", c.keep ? "pass" : "fail")} ${c.keep ? "" : esc(c.why)}</span>${action("Change the decision", { data: { undo: 1 } })}` : action("Keep", { cls: "primary", data: { keep: 1 } }) + action("Leave out", { data: { leave: 1 } })}</div>`}${against(x)}${tiesHtml(x)}`, { cls: "head" })
    : card("", `<p class="sentence data">${words(s.asked)}</p><p>${s.read ? "This report was read. It has no finding in it, such as when it only sets out a plan." : "This report is listed, with its files. Its statements haven't been drawn out yet."}</p>${s.parts.length ? doc("The report's own headings", `<ul>${s.parts.map((p) => `<li class="data">${words(p)}</li>`).join("")}</ul>`) : ""}`, { cls: "head" });
  return `${controls}${head}${hint(x ? "How this statement got here, left to right. Pick a step to see what it was given and what it said." : "What's on record so far. Grey steps haven't happened.")}${boardHtml(M, { sel: S.box, cross: S.cross, col: S.col, crossBody })}`;
}
const remark = (q) => `<div class="remark"><p>${chip(q.serious ? "serious" : "small", q.serious ? "fail" : "amber")} <b>${esc(KIND[q.kind] || q.kind || "Remark")}</b></p><p class="data">${words(q.what)}</p></div>`;
const round = (p, n, of) => `${of > 1 ? `<h3>${["First", "Second", "Third", "Fourth"][n] || `Number ${n + 1}`} time, ${esc(p.by)}</h3>` : `<h3>${esc(p.by)} said</h3>`}${p.said.length ? p.said.map(remark).join("") : "<p>No objection.</p>"}`;
const fileRow = ([d, f], line) => item(data(base(f.at)), { pick: { file: d }, sub: `${esc(f.repo.split("/")[1])}${f.date ? `, ${day(f.date)}` : ""}${uses.get(d).size > 1 ? `, in ${uses.get(d).size} reports` : ""}` });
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
  if (k === "sign") return off("No record has been signed so far.");
  if (b.ran === false && ["words", "cond", "code", "decide"].includes(k) || !x && ["look", "challenge", "outside"].includes(k)) return off(s.read ? "This report was read, and has no finding in it." : "This report's statements haven't been drawn out yet.");
  if (k === "plan") return side(top + (M.plans.length ? `<p>${s.planned ? "Written before the report, so it shows what was expected beforehand." : "The plan on record isn't older than the report."}</p>${M.plans.map((p) => fileRow(p)).join("")}` : "<p>No plan was found for this study. What was expected beforehand isn't known.</p>"));
  if (k === "object") return side(top + (M.read.length ? `<p>What the study examined.</p>${M.read.map((p) => fileRow(p)).join("")}` : "<p>The report doesn't name one file that it examined.</p>"));
  if (k === "tests") return side(top + (M.tests.length ? `<p>The tests written for this study.</p>${M.tests.map((p) => fileRow(p)).join("")}` : "<p>No test file is listed with this study.</p>"));
  if (k === "report") return side(`${top}${x ? `<p>The words this statement rests on:</p><blockquote class="data">${words(x.quote)}</blockquote>${action(`Read line ${x.line} of the report`, { href: gh(rep[1], x.line), cls: "primary" })}` : action("Read the report", { href: gh(rep[1]), cls: "primary" })}<h3>The file</h3>${fileRow(rep)}${kin(s)}`);
  if (k === "words") return side(`${top}<p class="data">${words(x.says)}</p>${fields([["Strength", x.strength === "measured" ? "The report describes a measurement, a run, a proof or a reading of the thing itself." : "The report reasons its way there."], ["Written by", esc(M.past[0].by)], ["Kind", esc(x.kind)]])}${M.mends.length ? `<h3>Earlier wordings</h3>${versions(M).slice(0, -1).map((p, n) => doc(n ? `Wording ${n + 1}, by ${esc(p.by)}` : `First, by ${esc(p.by)}`, `<p class="data">${words(p.says)}</p>`)).join("")}` : ""}${ceg(s, x)}`);
  if (k === "cond") return side(`${top}<p class="data">${words(conditions(x.when))}</p>${fields([["Read from", esc(s.repo.split("/")[1])], ["Report written", esc(day(s.date))]])}`);
  if (k === "code") return side(`${top}<p>Code looked for the quote in the report, word for word, and found it at line ${x.line}. It also checks that each number in the statement is in the report, and that the record is complete.</p><h3>What it was given</h3><p>The statement and the whole report.</p>${ceg(s, x)}`);
  if (k === "look") return side(top + (M.checks.length ? `<p>A small model read the statement against the report, looking for what was left out, wrong or overstated.</p>${M.checks.map((p, n) => round(p, n, M.checks.length)).join("")}<h3>What it was given</h3><p>The statement, the whole report and the lessons from earlier harvests.</p>` : "<p>This statement was split off later, by a mend. The challenge read it instead.</p>"));
  if (k === "challenge") return side(top + (M.duels.length ? `<p>A stronger model tried to find fault. It's asked when the simple check or the writer wasn't sure.</p>${M.duels.map((p, n) => round(p, n, M.duels.length)).join("")}${M.sides.map((q) => `<h3>Both sides</h3><p class="data">${words(q.what)}</p>${doc("The objection is right, because", `<p class="data">${words(q.for)}</p>`, { open: true })}${doc("The statement can stand, because", `<p class="data">${words(q.against)}</p>`, { open: true })}`).join("")}${x.pile === "not challenged" ? `<p class="note">After the last objection it was mended and sent on for another reading. That reading did not happen.</p>` : ""}<h3>What it was given</h3><p>The statement, the whole report and the lessons. It wasn't told what the simple check said.${M.duels.length > 1 ? " After a serious objection, it's given the study's own tests as well." : ""}</p>` : "<p>The last simple check found nothing wrong and the writer was sure, so no challenge was needed.</p>"));
  if (k === "outside") return side(top + (M.out ? `<p>A model from another maker read the statement against the report.</p>${M.outs.map((p, n) => round(p, n, M.outs.length)).join("")}${M.outs.length > 1 ? `<p class="note">What it objected to went back to the stronger model, with the study's own tests. Then it looked once more.</p>` : x.conf === "checking" ? `<p class="note">These objections haven't been checked against the report yet.</p>` : ""}` : "<p>This statement hasn't been shown to a model from another maker.</p>"));
  if (k === "decide" && x.decided) return side(`${top}<p>${esc(why(x))}</p><p class="note">${x.decided.keep ? "The checks did not settle it, so no confidence is set for it. Under an answer it counts as low." : "It does not count as a finding, and no answer is drawn from it."}</p>`);
  if (k === "decide" && x.conf !== "person") return side(`${top}<p>${esc(why(x))}</p><h3>How it's set</h3>${fields([["High", "It was tried, the tests pass when run again, and models from two makers agree."], ["Medium", "It was tried, and only one of those two checks has been done."], ["Low", "It's argued and not tried, or a test no longer passes."]])}<p class="note">Nobody has to approve it. A person is asked only when the models can't settle it.</p>`);
  if (k === "decide") { const c = chosen[x.id]; return side(`${top}<p>${c ? (c.keep ? "It's marked to keep." : `It's marked to leave out: ${esc(c.why)}`) : "A person decides whether this counts as a finding."}</p><p class="note">Decisions stay in this browser until they're saved as a file. The harness reads that file, and only then does anything change.</p>${Object.keys(chosen).length ? action("Save the decisions as a file", { data: { save: 1 } }) : ""}`); }
}
const kin = (s) => (near.get(s.id).size ? `<h3>Reports that share a file</h3>${[...near.get(s.id)].map((i) => studyRow(byId.get(i))).join("")}` : "");
const ceg = (s, x) => doc("The CEG row", x.row ? `${fields([["Type", data(x.row.type)], ["Dimension", data(x.row.dimension)], x.conf === "own" && ["Score", x.row.score > 0 ? "+1: the checker's answer is holds. It never says the claim is true." : "−1: the checker's answer is fails."], ["Statement", data(x.id)], ["Signed", "not yet"]])}<h3>Evidence it points to</h3>${x.refs.map((r) => `<p><span class="mono">${esc(r)}</span><br><span class="note">${r === s.digest ? "the study's record" : O && O[x.id] && r === `sha-256:${O[x.id].sha256}` ? "this record's own file" : D.files[r] ? esc(D.files[r].at) : x.conf === "own" ? "a record or a file that a store holds" : "a stored file"}</span></p>`).join("")}` : `<p>It has no row yet${x.waits ? `: ${esc(x.waits.join(", ").replaceAll("_", " "))}` : ""}.</p>`, { cls: "tech" });
function panelFile(d) {
  const f = D.files[d], L = [...uses.get(d)].map((i) => byId.get(i));
  side(`<h2 class="data">${esc(base(f.at))}</h2>${action("Open it on GitHub", { href: gh(f), cls: "primary" })}<h3>${L.length === 1 ? "In one report" : `In ${L.length} reports`}</h3>${L.map(studyRow).join("")}${doc("The record", fields([["Where", data(f.at)], ["Repository", esc(f.repo)], ["Date", esc(f.date || "not recorded")], ["Fingerprint", `<span class="mono">${esc(d)}</span>`], ["Commit", `<span class="mono">${esc(f.commit)}</span>`]]), { cls: "tech" })}`);
}

// ------------------------------------------------------------------ what is tied to a statement: rules compared, links, ties to tasks
// ties.json keeps each store's comparisons, links and uses. A link is put under each of its ends; where an end is a comparison or a
// use, under the statement that record is about.
function tiesIndex(j) {
  const m = new Map(), at = (i) => { if (!m.has(i)) m.set(i, { c: [], l: [], u: [] }); return m.get(i); };
  for (const st of j.stores) {
    const tag = (r) => Object.assign(r, { by: r.by || st.by, own: st.own });
    for (const c of st.comparisons) if (says.has(c.of)) at(c.of).c.push(tag(c));
    for (const u of st.uses) if (says.has(u.of)) at(u.of).u.push(tag(u));
    for (const l of st.links) for (const e of new Set([l.from, l.to].filter((e) => typeof e === "string").map((e) => (l.via && l.via[e]) || e))) if (says.has(e)) at(e).l.push(tag(l));
  }
  m.tasks = j.tasks || {};
  return m;
}
const clip = (t) => (t.length > 140 ? `${t.slice(0, 137).replace(/\s+\S*$/, "")}…` : t);
const where = (p) => `${link(gh({ repo: p.repo, commit: p.commit, at: p.path }, /^line \d+$/.test(p.at || "") ? p.at.slice(5) : 0), base(p.path))}${p.at ? `, <span class="data">${words(p.at)}</span>` : ""}`;
const ref = (p) => (p.path ? where(p) : p.file ? `${D.files[p.file] ? link(gh(D.files[p.file]), base(D.files[p.file].at)) : `<span class="mono">${esc(p.file)}</span>`}${p.at ? `, <span class="data">${words(p.at)}</span>` : ""}` : p.record ? `<span class="mono">${esc(p.record)}</span>` : `not on record${p.missing ? `: <span class="data">${words(p.missing)}</span>` : ""}`);
function cmpHtml(c) {
  const m = MATCH[c.match || (c.state === "scored" ? "none favoured" : c.state)] || [c.state, "unk"], f = c.stake.file && D.files[c.stake.file];
  return doc(`${chip(...m)} ${chip(...SEALED[c.sealed])} <span class="data">${words(c.clause)}</span>`,
    `${fields([["The rule expected", `<span class="data">${words(c.expected)}</span>`], c.verdict && ["The source's own word", `<span class="data">${words(c.verdict)}</span>`], c.effect && ["The effect itself", esc(c.effect === "none" ? "none seen" : c.effect)], c.runs && ["Runs", `${c.runs[1]} finished of ${c.runs[0]} planned`], c.chance && ["The chance the plan gave this answer", esc(c.chance)], ["Written by", esc(c.by)]])}
    ${c.why ? `<p class="data">${words(c.why)}</p>` : ""}
    ${c.stake.missing !== undefined ? `<p class="note">The plan the rule is from is not on record: <span class="data">${words(c.stake.missing)}</span></p>` : `<p class="note">The rule is in ${c.stake.place ? where(c.stake.place) : f ? `${link(gh(f), base(f.at))}: <span class="data">${words(c.stake.at)}</span>` : `<span class="data">${words(c.stake.at)}</span>`}</p>`}
    ${Array.isArray(c.sealed_by) ? (c.sealed_by.length ? `<p class="note">How the order is known: ${c.sealed_by.map(ref).join("; ")}</p>` : "") : `<p class="note">Sealed by a freeze of the plan: ${ref(c.sealed_by.freeze)}.${c.sealed_by.reads.length ? ` Read before the freeze by ${c.sealed_by.reads.map(([w, v]) => `${esc(w)} (${esc(v.replaceAll("_", " "))})`).join(", ")}.` : ""}</p>`}`);
}
function linkHtml(l, x) {
  const at = (e) => (typeof e === "string" ? (l.via && l.via[e]) || e : null), out = at(l.from) === x.id, far = out ? l.to : l.from, i = at(far), o = i && says.get(i), rel = REL[l.rel] || [l.rel, l.rel];
  const there = o ? item(words(o.x.says), { pick: { goto: i }, cls: "say", sub: esc(topicOf.get(o.s.id).asks), flag: conf(o.x.conf) }) : typeof far === "string" ? `<p class="mono">${esc(far)}</p>` : `<p>${where(far)}</p>`;
  return doc(`${chip(`it ${rel[out ? 0 : 1]}`, l.back ? "unk" : l.against ? "amber" : "draft")} <span class="data">${o ? words(clip(o.x.says)) : esc(typeof far === "string" ? far : base(far.path))}</span>`,
    `${there}<p class="data">${words(l.because)}</p>${!l.own && /\b[AB]\b/.test(l.because) ? `<p class="note">${l.a && (l.a === x.id || l.a === i) ? `Where that reason says A, it means ${l.a === x.id ? "this statement, and B the other" : "the other statement, and B this one"}.` : "Where that reason says A or B, it means the two statements, in an order the record does not keep."}</p>` : ""}
    ${l.back ? `<p class="note">A decision took this link back${l.back === "mend" ? ", and wrote it again in another relation" : ""}: <span class="data">${words(l.why)}</span></p>` : ""}${l.against === false ? `<p class="note">It is kept as historical context: the record it points at already carries the correction, so it does not count against it.</p>` : ""}
    <p class="note">${l.read ? `How it was read: ${esc(l.read)}. ` : ""}${l.native ? `The source's own word for it: <span class="data">${words(l.native)}</span>. ` : ""}Written by ${esc(l.by)}.${l.own ? " It is its project's own record, and no reader here was shown it." : ""}</p>`);
}
const useHtml = (u) => field(K.tasks[u.task] ? `${u.task}: ${K.tasks[u.task]}` : u.task, `${chip(ROLE[u.role] || u.role, "draft")} <span class="data">${words(u.why)}</span>`);
function tiesHtml(x) {
  if (!x.t) return "";
  if (!K) return `<p class="note">Loading what is tied to it.</p>`;
  if (K.failed) return `<p class="note">What is tied to it didn't load. Reload the page to try again.</p>`;
  const t = K.get(x.id) || { c: [], l: [], u: [] }, live = t.l.filter((l) => !l.back), back = t.l.filter((l) => l.back), miss = t.c.filter((c) => c.match === "missed").length;
  return `${t.c.length ? doc(`${chip(many(t.c.length, "rule"), "draft")} of a plan set beside it${miss ? ` ${chip(`${miss} missed`, "fail")}` : ""}`, `<p class="note">Met says the result is what the rule expected. It never says the claim is true.</p>${t.c.map(cmpHtml).join("")}`) : ""}
    ${live.length ? doc(`${chip(many(live.length, "link"), "draft")} to other statements`, `<p class="note">A link says how two statements stand to each other. It doesn't say which is right.</p>${live.map((l) => linkHtml(l, x)).join("")}`) : ""}
    ${back.length ? doc(`${chip(many(back.length, "link"), "unk")} taken back by a decision`, back.map((l) => linkHtml(l, x)).join("")) : ""}
    ${t.u.length ? doc(`${chip(many(t.u.length, "tie"), "draft")} to a task`, `<p class="note">A tie says where to read. It is not a finding. No method is signed yet, so a tie has no row. Written by ${[...new Set(t.u.map((u) => u.by))].map(esc).join("; ")}.</p>${t.u.map(useHtml).join("")}`) : ""}`;
}

// ------------------------------------------------------------------ a project's own record: what it says, what it stands on, what is tied to it
function groundHtml(g) {
  const r = g.ref, how = g.how ? `<span class="data">${words(g.how)}</span>` : "";
  if (r.record) { const o = says.get(r.record); return o ? item(words(o.x.says), { pick: { goto: r.record }, cls: "say", sub: how || esc(topicOf.get(o.s.id).asks), flag: conf(o.x.conf) }) : `<p><span class="mono">${esc(r.record)}</span>${how ? `<br>${how}` : ""}</p>`; }
  if (r.place) return `<p>${where(r.place)}${how ? `<br>${how}` : ""}</p>`;
  const d = r.file ? `sha-256:${r.file.value}` : "", f = D.files[d];
  return f ? `${fileRow([d, f])}${how ? `<p>${how}</p>` : ""}` : `<p><span class="mono">${esc(d || JSON.stringify(r))}</span>${r.at ? `<br><span class="data">${esc(r.at)}</span>` : ""}${how ? `<br>${how}` : ""}</p>`;
}
function viewOwn(s, x) {
  M = null;
  const T = topicOf.get(s.id), path = (t) => t.split("/").map(encodeURIComponent).join("/"), n = s.records;
  const crumb = `<div class="crumb">${action(`← ${esc(T.asks)}`, { data: { back: T.id } })}${x ? `<span class="nav"><span class="note">${s.says.indexOf(x) + 1} of ${s.says.length} in this folder</span>${s.says[0] !== x ? action("◀ Previous", { data: { step: -1 } }) : ""}${s.says.at(-1) !== x ? action("Next ▶", { data: { step: 1 } }) : ""}</span>` : ""}</div>`;
  const folder = `<p>${link(`https://github.com/${s.repo}/tree/${s.commit}/${path(s.report)}`, s.report)} in ${esc(ofMission(T).name)}, read at <span class="mono">${esc(s.commit.slice(0, 8))}</span>. ${many(total(n), "record")}: ${many(n.statement || 0, "statement")}, ${many(n.comparison || 0, "comparison")}, ${many(n.link || 0, "link")} and ${many(n.use || 0, "tie")} to tasks.</p>
    ${fields([["Rows", `${s.rows[0]} hold${s.rows[1] ? `, ${s.rows[1]} fail` : ""}${s.rows[2] ? `, and ${s.rows[2]} have none yet (${Object.entries(s.waits).map(([w, c]) => `${esc(w.replaceAll("_", " "))}: ${c}`).join(", ")})` : ""}`], ["Written by", s.by.map(([w, c]) => `${esc(w)} (${c})`).join("; ")], s.tasks.length && ["Tied to tasks", s.tasks.map(([w, c]) => `${esc(w)} (${c})`).join(", ")], ["Latest result on record", esc(day(s.date))]])}`;
  if (!x) return `${crumb}${card("", `<p class="sentence data">${esc(s.asked)}</p><p>${conf("own")} This folder holds no statement, only ties between statements kept in other folders.</p>${folder}`, { cls: "head" })}`;
  if (!O) return `${crumb}${state("loading", hint("Loading the record."))}`;
  const r = O[x.id], G = Object.keys(GROUND).map((k) => [k, r.grounds.filter((g) => g.role === k)]).filter(([, L]) => L.length), odd = r.grounds.filter((g) => !GROUND[g.role]);
  return `${crumb}${card("", `<p class="sentence says data">${words(x.says)}</p><p class="holds"><b>Holds when:</b> <span class="data">${words(conditions(x.when))}</span></p><p class="conf">${conf("own")} ${esc(why(x))}</p>${against(x)}${tiesHtml(x)}`, { cls: "head" })}
    ${card("What it stands on", `${G.map(([k, L]) => `<h3>${GROUND[k]}${L.length > 1 ? `: ${L.length}` : ""}</h3>${L.map(groundHtml).join("")}`).join("")}${odd.map(groundHtml).join("")}`, { cls: "grounds" })}
    ${r.wrong_if ? card("What would show it wrong", `<p class="data">${words(r.wrong_if)}</p>`, { cls: "grounds" }) : ""}
    ${r.numbers ? doc(`Its numbers: ${r.numbers.length}`, r.numbers.map((q) => field(q.name, `<span class="data">${esc(q.value)}${q.unit ? ` ${esc(q.unit)}` : ""}${q.out_of ? ` of ${esc(q.out_of)}` : ""}${q.low || q.high ? ` (${esc(q.low ?? "")} to ${esc(q.high ?? "")})` : ""}</span>`)).join("")) : ""}
    ${doc("The record", `${fields([["Kind", esc(x.kind)], ["Strength, as the record gives it", x.strength ? STRONG[x.strength] || esc(x.strength) : `None. A ${esc(x.kind)} has no strength, because nobody measures it.`], ["Held", HELD[x.held] || esc(x.held)], ["About", `${esc(r.about.what)}: <span class="data">${esc(r.about.name)}</span>`], ["Field", esc(r.field || s.field)], r.found && ["Result on record", esc(r.found)],
      r.harvested && ["Written from a finished record on", `${esc(r.harvested)}. It came after the result, so it is not a prediction.`], r.native && ["The source's own name for it", esc([r.native.id, r.native.label].filter(Boolean).join(", "))], ["Written by", esc(r.author)], ["Id", `<span class="mono">${esc(x.id)}</span>`]])}${action("Read the record's file", { href: `https://github.com/${s.repo}/blob/${s.commit}/${path(`${s.report}/records/${r.file}`)}` })}`)}
    ${ceg(s, x)}
    ${doc(`The folder, and its ${many(s.says.length, "statement")}`, `${folder}${s.says.map((y) => item(words(y.says), { pick: { goto: y.id }, cls: "say", sel: y === x, sub: esc(y.kind) })).join("")}`)}`;
}

// ------------------------------------------------------------------ the runs
const runName = (r) => (r.again ? "Second look" : "First read") + (r.done < r.parts && r.again ? ", stopped at its limit" : "") + (r.again && r.parts < D.runs[0].parts ? ", the rest" : "");
const runChip = (r) => { const n = r.planted.filter((p) => p.seen).length; return r.planted.length ? chip(`${n} of ${r.planted.length} planted mistakes caught`, n === r.planted.length ? "pass" : "amber") : chip("stopped early", "unk"); };
function viewRuns() {
  return `<p class="crumb">${action("← More", { data: { to: "more" } })}</p><h2>Harvest runs</h2>${hint("Each run reads reports and draws out statements. Mistakes are then planted on purpose, to see whether the checking catches them.")}${FIELDS.map(([k, n, , q]) => {
    const R = D.runs.filter((r) => r.field === k), L = D.studies.filter((s) => s.field === k);
    return card(esc(n), `<p>${esc(q)}</p>${R.length ? R.slice().reverse().map((r) => item(esc(runName(r)), { pick: { run: r.id }, sel: S.run === r.id, sub: `${when(r.to)}, $${r.cost.toFixed(2)}`, flag: runChip(r) })).join("") : `<p class="note">${many(L.length, "report")} listed. No run yet.</p>`}`, { cls: "battery b-" + k });
  }).join("")}`;
}
function panelRun(id) {
  const r = D.runs.find((y) => y.id === id), n = r.planted.filter((p) => p.seen).length, mine = [...says.values()].filter(({ x }) => x.run === id).length;
  side(`<h2>${esc(runName(r))}</h2><p>${esc(FNAME[r.field])}, ${when(r.to)}. It finished ${r.done} of ${many(r.parts, "part")}${r.done < r.parts ? " before it reached its limit" : ""}. ${mine ? `${many(mine, "statement")} here come${mine === 1 ? "s" : ""} from it.` : "Later runs replaced its statements."}</p>
    ${r.planted.length ? `<h3>Planted mistakes</h3><p>${n} of ${r.planted.length} caught.</p>${(() => { const row = (p) => item(esc(PLANT[p.kind] ? PLANT[p.kind][0].toUpperCase() + PLANT[p.kind].slice(1) : p.kind), { pick: says.has(p.of) ? { goto: p.of } : null, flag: chip(p.seen ? "caught" : "missed", p.seen ? "pass" : "fail") }); return [...r.planted.filter((p) => !p.seen).map(row), doc(`The ${n} it caught`, r.planted.filter((p) => p.seen).map(row).join(""))]; })().join("")}` : `<p class="note">No mistakes were planted in this run.</p>`}
    ${r.outside[0] ? `<h3>A model from another maker</h3><p>${esc(r.who.outside)} read ${r.outside[0]} statements and raised ${many(r.outside[1], "serious objection")}.</p>` : ""}
    <h3>What it cost</h3><div>${metric(`$${r.cost.toFixed(2)}`, `of a $${r.cap.toFixed(2)} limit`)}</div>${r.by && r.by.claude ? `<p class="note">Claude's calls: ${esc(r.by.claude)}. Other makers: ${esc(r.by.others)}.${r.tokens && !r.cost ? ` ${r.tokens[0].toLocaleString("en")} tokens went in and ${r.tokens[1].toLocaleString("en")} came out.` : ""}</p>` : ""}
    ${r.carried ? `<p class="note">This run's working state was not on the machine that built the page. What is shown of it is carried from the page as it was built on ${when(r.carried)}.</p>` : ""}${doc("Step by step", fields(Object.entries(r.steps).map(([k, c]) => [STEP[k] || k, `$${c.toFixed(2)}`])))}
    ${doc("Who did what", fields([["Writing", esc(r.who.writer)], ["Simple check", esc(r.who.checker)], ["Harder mending", esc(r.who.senior)], ["Challenge", esc(r.who.challenger)], ["Both sides", esc(r.who.third)], ["Another maker", esc(r.who.outside)]]))}`);
}

// ------------------------------------------------------------------ questions and statements, to search
const MODES = [["questions", "reports"], ["all", "every statement"], ["high", "high confidence"], ["medium", "medium confidence"], ["low", "low confidence"], ["checking", "objection open"], ["person", "needs a person"], ["kept", "kept by a person"], ["out", "left out by a person"], ["own", "a project's own record"], ["against", "a record counts against it"], ["compared", "a rule was set beside it"], ["missed", "it missed a rule"], ["linked", "linked to another statement"], ["tasks", "tied to a task"], ["fails", "its row fails"]];
const IN = { all: () => true, against: (x) => !!x.against, compared: (x) => !!(x.t && x.t.c), missed: (x) => !!(x.t && x.t.missed), linked: (x) => !!(x.t && x.t.l), tasks: (x) => !!(x.t && x.t.u), fails: (x) => !!x.fails };
const inMode = (k, x) => (IN[k] ? IN[k](x) : x.conf === k);
const modes = () => MODES.filter(([k]) => ["questions", "all", "high", "medium", "low", "checking", "person"].includes(k) || [...says.values()].some(({ x }) => inMode(k, x)));
function studyRow(s) {
  const n = s.says.length;
  return item(data(s.asked).replace(/`([^`]+)`/g, "$1"), { pick: { study: s.id }, sub: `${day(s.date)}${D.studies.filter((u) => u.asked === s.asked).length > 1 ? `, ${esc(s.id.split(".").pop().replaceAll("_", " "))}` : ""}`, flag: (s.own ? chip("own records", "draft") : "") + (s.planned ? chip(s.own ? "a rule sealed first" : "planned first", "eval") : "") + (n ? chip(many(n, "statement"), "draft") : chip(s.own ? "ties only" : s.read ? "no finding" : "not read yet", "unk")) });
}
const sayRow = ({ x, s }) => item(words(x.says), { pick: { goto: x.id }, cls: "say", sub: `${esc(topicOf.get(s.id).asks)}, ${day(s.date)}`, flag: conf(x.conf) });
function found() {
  const q = S.q.toLowerCase().split(/\s+/).filter(Boolean), hit = (t) => q.every((w) => t.toLowerCase().includes(w));
  if (S.mode === "questions") return D.studies.filter((s) => (!S.field || s.field === S.field) && hit(`${s.asked} ${s.id} ${s.parts.join(" ")} ${s.says.map((x) => x.says).join(" ")}`));
  return [...says.values()].filter(({ x, s }) => (!S.field || s.field === S.field) && hit(`${x.says} ${x.when} ${s.asked} ${x.id}`) && inMode(S.mode, x) && (!S.topic || topicOf.get(s.id).id === S.topic));
}
function resultsHtml() {
  const L = found(), Q = S.mode === "questions", row = Q ? studyRow : sayRow;
  const count = `<p class="note" role="status">${Q ? many(L.length, "report") : many(L.length, "statement")}</p>`;
  if (!L.length) return count + state("empty", hint("Nothing matches. Try fewer words, or show something else."));
  if (Q && !S.q && !S.field) return FIELDS.map(([k, n, , q]) => { const I = L.filter((s) => s.field === k); return card(esc(n), `<p>${esc(q)}</p>${doc(`${many(I.length, "report")} <span class="dim">${I.filter((s) => s.says.length && !s.own).length || "none"} read so far${I.some((s) => s.own) ? `, ${I.filter((s) => s.own).length} a project's own` : ""}</span>`, I.slice().reverse().map(row).join(""), { cls: "runs-group", id: "g-" + k, open: S.open.has("g-" + k) })}`, { cls: "battery b-" + k }); }).join("");
  return count + L.slice(0, S.shown).map(row).join("") + (L.length > S.shown ? action(`Show ${Math.min(40, L.length - S.shown)} more`, { data: { more: 1 } }) : "");
}
const viewQuestions = () => `<p class="crumb">${action("← More", { data: { to: "more" } })}</p><h2>Search everything</h2>${S.topic ? `<p>Only: ${esc(topics.get(S.topic).asks)} ${action("Show all studies", { data: { alltopics: 1 } })}</p>` : ""}<div class="find"><input id="q" type="search" placeholder="Search the reports and statements" aria-label="Search the reports and statements" value="${esc(S.q)}">${choice("Show", "mode", modes(), S.mode)}${choice("Field", "q-field", [["", "all"], ...FIELDS.map(([k, n]) => [k, n])], S.field)}</div><div id="list">${resultsHtml()}</div>`;

// ------------------------------------------------------------------ more
const SHOWN = { cols: ["Writer", "Simple check", "Challenge", "Harder mending", "Both sides", "Another maker", "A person"], rows: [["The question and the report", "yyyyyyy"], ["The plan, where there is one", "yyyyyyy"], ["The statement being checked", "myyyyyy"], ["What a checker objected to", "mnnyynt"], ["The study's own tests", "nnoyont"], ["Lessons from earlier harvests", "yyyynyt"], ["What other studies found", "nnnnnnt"]] };
const MORE = [["runs", "Harvest runs", "What each run read, what it cost, and which planted mistakes it caught."], ["questions", "Search everything", "Every report and every statement."], ["map", "The map", "Every report by date, with lines between those that share a file."], ["shown", "What each step is shown", "Who gets to see what, and what's kept from them."], ["lessons", "Lessons", "How earlier harvests went wrong, and what stops it now."], ["prompts", "Instructions", "The exact words each model is given."]];
function viewMore() {
  return `<h2>More</h2>${hint("The working detail.")}${MORE.map(([k, n, w]) => item(n, { pick: { more: k }, sub: w, sel: S.more === k })).join("")}<h3>Checks on the harvest itself</h3>${D.gates.map((g) => item(esc(g.ask), { pick: { gate: g.id }, sub: esc(g.why), flag: chip({ yes: "yes", no: "not passed", you: "needs a person", later: "not yet" }[g.is], { yes: "pass", no: "fail", you: "act", later: "unk" }[g.is]) })).join("")}`;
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
const DOM = { mission: viewMission, fields: viewFields, study: viewStudy, needs: viewNeeds, engine: viewEngine, runs: viewRuns, questions: viewQuestions, more: viewMore };
function render(keep = true) {
  const v = $("view"), top = v.scrollTop, bx = $("board") ? $("board").scrollLeft : 0;
  badge();
  if (DOM[S.view]) { v.innerHTML = DOM[S.view](); v.scrollTop = keep ? top : 0; if ($("board") && PHONE.matches) $("board").scrollLeft = keep ? bx : 0; }
  arrows();
}
function panel() {
  if (S.view === "engine" && S.cross) return side(`<h2>What crossed to ${esc(M.columns.find((c) => c.cross && c.cross.id === S.cross).cross.to)}</h2>${crossBody(S.cross)}`);
  if (S.view === "engine" && S.box && M) return panelBox(S.box);
  if (S.view === "study" && S.sub) return S.sub[0] === "w" || S.sub[0] === "a" ? panelPoint(S.sub) : S.sub[0] === "r" ? panelRound(+S.sub.slice(1)) : panelPromise(+S.sub.slice(1));
  if (S.view === "runs" && S.run) return panelRun(S.run);
  if (S.view === "more" && S.more) return panelMore(S.more);
  if (S.view === "map" && S.study && S.sheet) return panelStudy(S.study);
  $("sidebody").innerHTML = hint("Pick something to see more about it."); sheet(false);
}
function panelStudy(id) {
  const s = byId.get(id);
  side(`<h2 class="data">${words(s.asked)}</h2><p>${s.own ? `${chip("own records", "draft")} ` : ""}${chip(s.says.length ? many(s.says.length, "statement") : s.own ? "ties only" : s.read ? "no finding in it" : "not read yet", s.says.length ? "draft" : "unk")} ${s.planned ? chip(s.own ? "a rule sealed first" : "planned first", "eval") : ""}</p>${action("Open it in the Engine", { cls: "primary", data: { study: id } })}${fields([["Field", esc(FNAME[s.field])], ["Report written", esc(day(s.date))]])}${s.says.length ? `<h3>What it found</h3>${s.says.slice(0, 4).map((x) => item(words(x.says), { pick: { goto: x.id } })).join("")}${s.says.length > 4 ? `<p class="note">And ${s.says.length - 4} more, in the Engine.</p>` : ""}` : ""}${kin(s)}`);
}
function url(push) {
  const u = new URL(location.href), p = new URLSearchParams(); p.set("view", S.view);
  if (S.view === "engine") { p.set("id", S.say || S.study); if (S.box) p.set("box", S.box); if (S.cross) p.set("cross", S.cross); }
  if (S.view === "study") { p.set("id", S.topic); if (S.sub) p.set("show", S.sub); }
  if (S.view === "runs" && S.run) p.set("run", S.run); if (S.view === "more" && S.more) p.set("show", S.more); if (S.view === "questions" && S.mode !== "questions") p.set("only", S.mode);
  u.search = p; if (u.href !== location.href) history[push ? "pushState" : "replaceState"](null, "", u);
}
async function go(view, o = {}, push = true) {
  const moved = view !== S.view || (o.say && o.say !== S.say) || (o.study && o.study !== S.study) || (view === "study" && o.topic && o.topic !== S.topic);
  if (o.say) { S.say = o.say; S.study = says.get(o.say).s.id; } else if (o.study) { const s = byId.get(o.study); S.study = s.id; S.say = s.says.length ? s.says[0].id : null; }
  if (view === "engine" && !S.study) { S.say = list[0]; S.study = says.get(S.say).s.id; }
  if (o.topic !== undefined) S.topic = o.topic; else if (view === "engine") S.topic = topicOf.get(S.study).id;
  if (view === "study" && !S.topic) view = "fields";
  S.sub = view === "study" ? o.sub || null : null;
  if (moved) { S.ver = null; S.leaving = !!o.leaving; S.col = 0; }
  S.view = view; S.box = o.box ?? (view === "engine" && moved && !o.cross ? null : o.cross ? null : S.box); S.cross = o.cross || null; S.run = o.run || (view === "runs" && !moved ? S.run : null); S.more = o.more || null;
  if (o.only) { S.mode = o.only; S.q = ""; S.field = ""; S.shown = 40; }
  document.body.dataset.view = view; const canvas = view === "map"; document.body.classList.toggle("canvasview", canvas);
  $("view").hidden = canvas; $("stagewrap").hidden = !canvas; $("tip").style.display = "none";
  for (const b of document.querySelectorAll("#tabs button")) { const on = b.dataset.view === (TAB[view] || view); b.classList.toggle("on", on); if (on) b.setAttribute("aria-current", "page"); else b.removeAttribute("aria-current"); }
  url(push);
  if (canvas && !map) map = createMap($("stage"), $("tip"), { studies: D.studies, near, fields: FIELDS, pick: (id) => { S.study = id; S.say = null; panelStudy(id); } });
  if (view === "mission") { lastSeen = D.news[D.news.length - 1].at; store.set("seen", lastSeen); }
  render(!moved);
  await need();
  panel();
}
// what a view needs beyond the first file: a harvested statement's past, a project's own record, and what is tied to a statement
async function need() {
  const own = S.view === "engine" && byId.get(S.study).own, get = async (f) => { const r = await fetch(`data/${f}.json`); if (!r.ok) throw new Error(`data/${f}.json: ${r.status}`); return r.json(); }, jobs = [];
  if ((S.view === "engine" && S.say && !own || S.view === "needs") && !H) jobs.push(get("history").then((j) => { H = j; }));
  if (own && S.say && !O) jobs.push(get("own").then((j) => { O = j; }));
  if (S.view === "engine" && S.say && !K) jobs.push(get("ties").then((j) => { K = tiesIndex(j); }, (e) => { console.error(e); K = tiesIndex({ stores: [] }); K.failed = true; }));
  if (jobs.length) { await Promise.all(jobs); render(false); }
}
function badge() {
  const n = waiting(), b = document.querySelector('#tabs [data-view="needs"] .n');
  b.textContent = n || ""; b.hidden = !n; b.setAttribute("aria-label", `${n} waiting`); document.title = `${n ? `(${n}) ` : ""}CIRIS Study`;
}
function decide(v) { const x = says.get(S.say).x; chosen = current(); if (v) chosen[S.say] = { ...v, says: x.says, when: x.full }; else delete chosen[S.say]; store.set("decisions", chosen); S.leaving = false; }
function save() {
  const L = Object.entries(chosen), out = { runs: {}, directions: ways };
  for (const [k, v] of L) { const r = (out.runs[says.get(k).x.run] ??= { keep: [], refuse: {}, read: {} }); if (v.keep) r.keep.push(k); else r.refuse[k] = v.why; r.read[k] = [v.says, v.when]; }
  const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([JSON.stringify(out, null, 1) + "\n"], { type: "application/json" })); a.download = "decisions.json"; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  notice("Saved to decisions.json.");
}
let fade = 0;
function notice(t, act = "") { $("notice").innerHTML = `<span>${esc(t)}</span>${act}`; $("notice").hidden = false; clearTimeout(fade); if (!act) fade = setTimeout(() => { $("notice").hidden = true; }, 5000); }
function pickOne(o) {
  if (o.goto) return go("engine", { say: o.goto }); if (o.topic) return go("study", { topic: o.topic }); if (o.round) return go("study", { topic: S.topic, sub: "r" + o.round }); if (o.point) return go("study", { topic: S.topic, sub: o.point }); if (o.promise) return go("study", { topic: S.topic, sub: "p" + o.promise }); if (o.study) return S.view === "map" ? panelStudy(o.study) : go("engine", { study: o.study }); if (o.run) return go("runs", { run: o.run });
  if (o.more) return ["map", "runs", "questions"].includes(o.more) ? go(o.more, { topic: null }) : go("more", { more: o.more }); if (o.file) return panelFile(o.file); if (o.gate) return panelGate(o.gate);
  if (o.box) { S.box = o.box; S.cross = null; url(true); render(); return panel(); }
  if (o.ver !== undefined) { S.ver = o.ver; render(); }
}
document.addEventListener("click", (e) => {
  const t = e.target.closest("[data-pick]"), b = e.target.closest("button[data-b=Action], #scrim"), d = b ? b.dataset : {};
  if (t && !(b && t.contains(b))) return pickOne(JSON.parse(t.dataset.pick));
  if (!b) return;
  if (b.id === "sheetclose" || b.id === "scrim") { if (S.view === "engine") { S.box = null; S.cross = null; url(false); render(); } if (S.view === "study") { S.sub = null; url(false); render(); } sheet(false); }
  else if (b.id === "rail") sheet(true);
  else if (d.goto) go("engine", { say: d.goto, box: d.box }); else if (d.study) go("engine", { study: d.study });
  else if (d.to) go(d.to); else if (d.back) go("study", { topic: d.back }); else if (d.conf) go("questions", { only: d.conf, topic: S.topic }); else if (d.alltopics) { S.topic = null; render(); }
  else if (d.way) { ways = { ...store.get("directions", {}), [d.way]: d.pickway }; store.set("directions", ways); render(); notice("Noted. Save the answers as a file when you're done."); }
  else if (d.unway) { ways = { ...store.get("directions", {}) }; delete ways[d.unway]; store.set("directions", ways); render(); }
  else if (d.settle) { S.say = d.settle; S.study = says.get(d.settle).s.id; if (d.yes) { decide({ keep: true }); render(); notice("Marked to keep."); } else { S.leaving = true; go("engine", { say: d.settle, leaving: true }); } }
  else if (d.unsettle) { S.say = d.unsettle; decide(null); render(); }
  else if (d.gate) { const g = D.gates.find((x) => x.id === d.gate).go; go(g.view === "say" ? "questions" : g.view, g); }
  else if (d.cross) { S.cross = d.cross; S.box = null; url(true); render(); panel(); }
  else if (d.ecol) { S.col = +d.ecol; const x = $("board"); x.scrollTo({ left: S.col * x.clientWidth, behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" }); }
  else if (d.step) { const i = list.indexOf(S.say) + +d.step; go("engine", { say: list[i], box: S.box }); }
  else if (d.keep) { decide({ keep: true }); notice("Marked to keep."); go("needs"); }
  else if (d.leave) { S.leaving = true; render(); $("why").focus(); } else if (d.cancel) { S.leaving = false; render(); }
  else if (d.refuse) refuse(); else if (d.undo) { decide(null); render(); panel(); } else if (d.save) save();
  else if (d.more) { S.shown += 40; $("list").innerHTML = resultsHtml(); } else if (d.reload) location.reload();
});
function refuse() { const w = $("why").value.trim(); if (!w) { $("why").focus(); return notice("Say why in a few words. The reason is kept with the record."); } decide({ keep: false, why: w }); notice("Marked to leave out."); go("needs"); }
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
});
document.addEventListener("toggle", (e) => { const d = e.target; if (d.id && d.id.startsWith("g-")) S.open[d.open ? "add" : "delete"](d.id); }, true);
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
  const q = new URLSearchParams(location.search), v = VIEWS.includes(q.get("view")) ? q.get("view") : "mission", id = q.get("id"), o = {};
  if (v === "engine") { if (says.has(id)) o.say = id; else if (byId.has(id)) o.study = id; S.box = null; if (q.get("box")) o.box = q.get("box"); if (q.get("cross")) o.cross = q.get("cross"); }
  if (v === "study" && topics.has(id)) { o.topic = id; o.sub = q.get("show"); }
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
  for (const T of D.topics) { topics.set(T.id, T); for (const i of T.reports) topicOf.set(i, T); }
  for (const set of uses.values()) for (const p of set) for (const q of set) if (p !== q) near.get(p).add(q);
  list = [...says.keys()]; chosen = current();
  FIELDS.sort((a, b) => D.studies.some((s) => s.field === b[0] && s.says.length) - D.studies.some((s) => s.field === a[0] && s.says.length));
  $("about").innerHTML = `<p>Everything here comes from public files at fixed versions in ${esc(D.missions.slice(0, -1).map((m) => m.name).join(", "))} and ${esc(D.missions.at(-1).name)}. The studies are those repositories' own. The statements are drafts drawn out by AI models. Each has a confidence, set by how far the checks on it reach. None is signed. The studies are grouped, and their questions worded, by AI too.${D.studies.some((s) => s.own) ? ` ${many(D.studies.filter((s) => s.own).reduce((n, s) => n + s.says.length, 0), "statement")} are a project's own Study records, taken in as they were written there. No harvest here read them, so they have no confidence.` : ""} The rules of a plan set beside a statement, its links to other statements and its ties to tasks are shown under it.</p><p class="note">Written ${when(D.built)}. The look and the building blocks are ${link("https://cirisai.github.io/RATCHET/explorer/", "RATCHET's explorer")}, the drawing is holon-draw, and the statement of what's in the way follows ${link("https://github.com/CIRISAI/CIRISGrace", "CIRISGrace")}. How statements are drawn out is in ${link("https://github.com/CIRISAI/CIRISStudy/blob/main/HARVEST.md", "HARVEST.md")}.</p>`;
  $("status").textContent = ""; await fromUrl();
} catch (e) { console.error(e); $("status").textContent = `The page didn't load (${e.message}). Reload it to try again.`; }
window.__study = S;
