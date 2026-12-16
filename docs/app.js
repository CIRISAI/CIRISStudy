// The evidence graph. The drawing engine (./holon-draw), the building blocks (./ui.js) and the look (./styles.css) are
// RATCHET's explorer's, copied and unedited. This file is the page's own: three views over ./data.json.
//   map     every study, by date and field; a line joins two studies that used the same file
//   study   one study: the files it used, the study, and what it found
//   say     every statement, as a list to search
import { createStage } from "./holon-draw/screen.js";
import { card, item, fields, chip, doc, action, choice, data, hint, esc } from "./ui.js";

const SANS = '-apple-system, "Segoe UI", "DejaVu Sans", sans-serif';
const STYLES = [{ px: 12, weight: "", family: SANS }, { px: 13, weight: "", family: SANS }, { px: 13, weight: "bold ", family: SANS }, { px: 16, weight: "bold ", family: SANS }];
const T = { s12: 5, s13: 6, b13: 7, b16: 8 };
const C = { bg: "#0b1018", band: "#101827", card: "#16223a", sel: "#1f3556", text: "#d6dee8", dim: "#93a0b3", white: "#f2f5f9", measured: "#3fb27f", open: "#d29922", disputed: "#e5534b", file: "#8fb0d8" };
const FIELDS = [["nature", "Nature", "#5f9fe8"], ["agreement", "Agreement", "#b287fa"], ["models", "Models", "#2fc4c4"], ["conduct", "Conduct", "#9fc43f"], ["secrecy", "Secrecy", "#e0a04e"]];
const COL = Object.fromEntries(FIELDS.map(([k, , c]) => [k, c])), FNAME = Object.fromEntries(FIELDS.map(([k, n]) => [k, n]));
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const plain = (s) => String(s).replaceAll("`", "");
const words = (s) => esc(s).replace(/`([^`]+)`/g, "<code>$1</code>");   // a record's text, its code words set as code
const day = (d) => `${+d.slice(8, 10)} ${MONTHS[+d.slice(5, 7) - 1]}`;
const ROLE = { plan: "Plan", "what was read": "What was read", test: "Test", report: "Report" };
const STRENGTH = { measured: "somebody looked", open: "argued, not looked at" };

const $ = (id) => document.getElementById(id);
const S = { view: "", id: null, pick: null, hover: null, scroll: { map: { x: null, y: 0 }, study: { x: null, y: 0 } }, ext: {}, q: "", strength: "", field: "", shown: 60, ready: false, errors: [], frames: 0 };
let D, byId = new Map(), uses = new Map(), says = new Map(), near = new Map();

// ------------------------------------------------------------------ drawing
const canvas = $("stage");
let DPR = window.devicePixelRatio || 1, hits = [], pending = false;
const stage = createStage(canvas, { dpr: DPR, clear: [11 / 255, 16 / 255, 24 / 255, 1], styles: STYLES });
const mctx = document.createElement("canvas").getContext("2d"), mcache = new Map();
function measure(s, st) {
  const k = st + "\0" + s; let w = mcache.get(k);
  if (w === undefined) { const y = STYLES[st - 5]; mctx.font = `${y.weight}${y.px}px ${y.family}`; w = mctx.measureText(s).width; if (mcache.size > 20000) mcache.clear(); mcache.set(k, w); }
  return w;
}
function fit(s, st, max) {
  if (measure(s, st) <= max) return s;
  let lo = 0, hi = s.length;
  while (lo < hi) { const m = (lo + hi + 1) >> 1; if (measure(s.slice(0, m) + "…", st) <= max) lo = m; else hi = m - 1; }
  return lo ? s.slice(0, lo).trimEnd() + "…" : "";
}
function wrap(s, st, max, lines) {
  const out = []; let cur = "";
  for (const w of plain(s).split(/\s+/)) { const t = cur ? cur + " " + w : w; if (!cur || measure(t, st) <= max) cur = t; else { out.push(cur); cur = w; } }
  if (cur) out.push(cur);
  if (out.length > lines) { out[lines - 1] = fit(out.slice(lines - 1).join(" "), st, max); out.length = lines; }
  return out.map((l) => fit(l, st, max));
}
const text = (s, st, x, y, c, max) => stage.text(max ? fit(String(s), st, max) : String(s), st, x, y, c, "left", "middle");
const alpha = (hex, a) => { const n = parseInt(hex.slice(1), 16); return `rgba(${n >> 16},${(n >> 8) & 255},${n & 255},${a})`; };
function bend(x0, y0, x1, y1, w, c, d = Math.max(24, Math.abs(x1 - x0) * 0.45)) {
  const p = [];
  for (let i = 0; i <= 20; i++) { const t = i / 20, u = 1 - t; p.push([u * u * u * x0 + 3 * u * u * t * (x0 + d) + 3 * u * t * t * (x1 - d) + t * t * t * x1, u * u * u * y0 + 3 * u * u * t * y0 + 3 * u * t * t * y1 + t * t * t * y1]); }
  stage.path(p, w, c, null, true);
}
const hit = (x, y, w, h, o) => hits.push({ x, y, w, h, ...o });
function request() { if (!pending) { pending = true; requestAnimationFrame(frame); } }
function frame() {
  pending = false; S.frames++;
  if (!S.ready || S.view === "say") return;
  const W = canvas.clientWidth, H = canvas.clientHeight, d = window.devicePixelRatio || 1;
  if (!W || !H) return;
  if (d !== DPR) { DPR = d; stage.setDpr(d); }
  if (canvas.width !== Math.round(W * DPR) || canvas.height !== Math.round(H * DPR)) { canvas.width = Math.round(W * DPR); canvas.height = Math.round(H * DPR); }
  hits = []; stage.begin();
  (S.view === "map" ? drawMap : drawStudy)(W, H);
  stage.end(canvas.width, canvas.height);
}
const clamp = () => {
  const s = S.scroll[S.view], e = S.ext[S.view]; if (!s || !e) return;
  s.x = Math.max(0, Math.min(s.x, e.w - canvas.clientWidth)); s.y = Math.max(0, Math.min(s.y, e.h - canvas.clientHeight));
};

// ------------------------------------------------------------------ the map
const STEP = 21, UP = 5, GUT = 118, HEAD = 74;
function layMap(H) {
  const dates = [...new Set(D.studies.map((s) => s.date))], cell = new Map();
  for (const s of D.studies) { const k = s.date + s.field; if (!cell.has(k)) cell.set(k, []); cell.get(k).push(s); }
  const lane = Math.max(UP * STEP + 24, (H - HEAD - 12) / FIELDS.length), pos = new Map(), cols = [];
  let x = GUT;
  for (const d of dates) {
    const n = Math.max(...FIELDS.map(([f]) => Math.ceil((cell.get(d + f) || []).length / UP)));
    const w = Math.max(50, n * STEP + 18);
    FIELDS.forEach(([f], r) => (cell.get(d + f) || []).forEach((s, i, all) => {
      const high = Math.min(all.length, UP);
      pos.set(s.id, [x + 14 + Math.floor(i / UP) * STEP, HEAD + r * lane + lane / 2 + (i % UP - (high - 1) / 2) * STEP]);
    }));
    cols.push([d, x, w]); x += w;
  }
  return { pos, cols, lane, w: x + 16, h: HEAD + lane * FIELDS.length };
}
function drawMap(W, H) {
  const L = layMap(H), sc = S.scroll.map; S.ext.map = { w: L.w, h: L.h }; if (sc.x === null) sc.x = L.w; clamp();
  const at = (id) => { const p = L.pos.get(id); return [p[0] - sc.x, p[1] - sc.y]; };
  FIELDS.forEach((f, r) => { if (r % 2 === 0) stage.rect(0, HEAD + r * L.lane - sc.y, W, L.lane, C.band); });
  const on = S.hover && byId.has(S.hover) ? S.hover : S.pick && byId.has(S.pick) ? S.pick : null, kin = on ? near.get(on) : new Set();
  for (const [a, set] of near) for (const b of set) if (a < b) {
    const lit = a === on || b === on, [x0, y0] = at(a), [x1, y1] = at(b);
    const mx = (x0 + x1) / 2 + (Math.abs(x1 - x0) < 30 ? 34 : 0), my = (y0 + y1) / 2 - (Math.abs(x1 - x0) < 30 ? 0 : 26), p = [];
    for (let i = 0; i <= 16; i++) { const t = i / 16, u = 1 - t; p.push([u * u * x0 + 2 * u * t * mx + t * t * x1, u * u * y0 + 2 * u * t * my + t * t * y1]); }
    stage.path(p, lit ? 2.5 : 1.5, lit ? C.white : on ? "rgba(143,176,216,0.2)" : "rgba(143,176,216,0.6)", null, true);
  }
  for (const s of D.studies) {
    const [x, y] = at(s.id); if (x < -20 || x > W + 20) continue;
    const lit = !on || s.id === on || kin.has(s.id), c = alpha(COL[s.field], lit ? 1 : 0.35);
    if (s.says.length) stage.disc(x, y, 8, c); else { stage.disc(x, y, 8, C.bg); stage.strokeCircle(x, y, 7, 2, c); }
    if (s.id === on) stage.strokeCircle(x, y, 11.5, 2, C.white);
    if (y > HEAD - 8) hit(x - STEP / 2, y - STEP / 2, STEP, STEP, { open: s.id, id: s.id, tip: `${plain(s.asked)}\n${day(s.date)}, ${FNAME[s.field].toLowerCase()}. ${s.says.length ? `${s.says.length} statements` : "Statements not drawn out yet"}` });
  }
  stage.rect(0, 0, W, HEAD, C.bg);
  for (const [d, x, w] of L.cols) if (x - sc.x > -w && x - sc.x < W) text(day(d), T.s12, x - sc.x + 6, 58, C.dim, w);
  stage.rect(0, 46, GUT - 12, H, C.bg);
  FIELDS.forEach(([f, n, c], r) => { const y = HEAD + r * L.lane + L.lane / 2 - sc.y; text(n, T.b13, 14, y - 8, c); text(`${D.studies.filter((s) => s.field === f).length} studies`, T.s12, 14, y + 10, C.dim); });
  stage.rect(0, 0, W, 46, C.bg);
  if (sc.x > 4) { for (let i = 0; i < 14; i++) stage.rect(GUT - 12 + i * 2, HEAD, 2, L.h - HEAD, `rgba(11,16,24,${0.9 * (1 - i / 14)})`); stage.rect(GUT - 12, 48, 62, 22, C.bg); text("‹ Earlier", T.b13, GUT - 8, 58, C.white); hit(GUT - 12, 46, 70, 26, { by: -1, id: "", tip: "Earlier studies" }); }
  if (sc.x < L.w - W - 4) { stage.rect(W - 58, 48, 58, 22, C.bg); text("Later ›", T.b13, W - 50, 58, C.white); hit(W - 62, 46, 62, 26, { by: 1, id: "", tip: "Later studies" }); }
  let x = 14; const key = (draw, word, w) => { if (x + w > W) return; draw(x + 8); text(word, T.s13, x + 22, 23, C.text); x += measure(word, T.s13) + 46; };
  const D8 = "#c7d0dc";
  key((a) => stage.disc(a, 23, 7, D8), "statements drawn out", 170);
  key((a) => stage.strokeCircle(a, 23, 6, 2, D8), "not yet", 80);
  key((a) => stage.line(a - 9, 23, a + 8, 23, 2, C.file), "used the same file", 150);
}

// ------------------------------------------------------------------ one study
function layStudy(W) {
  const s = byId.get(S.id), narrow = W < 720, pad = 18;
  const fw = narrow ? 170 : Math.min(250, W * 0.24), gap = narrow ? 46 : Math.max(56, W * 0.07), mw = narrow ? 170 : 210, sw = Math.max(300, W - pad * 2 - fw - mw - gap * 2);
  const n = [], xs = [pad, pad + fw + gap, pad + fw + gap + mw + gap];
  let y = 84;
  for (const [role, f] of s.refs) { const F = D.files[f], lines = wrap(F.at.split("/").pop(), T.s13, fw - 20, 2), h = 34 + lines.length * 17; n.push({ t: "file", id: f, role, lines, x: xs[0], y, w: fw, h, others: uses.get(f).size - 1 }); y += h + 10; }
  let y2 = 84; const list = s.says.length ? s.says : s.parts.map((p, i) => ({ id: "part" + i, says: p, part: true }));
  for (const a of list) { const lines = wrap(a.says, T.s13, sw - 28, a.part ? 1 : 3), h = 18 + lines.length * 17; n.push({ t: a.part ? "part" : "say", id: a.id, a, lines, x: xs[2], y: y2, w: sw, h }); y2 += h + 8; }
  const lines = wrap(s.asked, T.b13, mw - 24, 6), h = lines.length * 18 + 66;
  return { s, n, xs, fw, mw, sw, w: xs[2] + sw + pad, h: Math.max(y, y2) + 20, mid: { x: xs[1], w: mw, h, lines } };
}
function drawStudy(W, H) {
  const L = layStudy(W), sc = S.scroll.study, s = L.s; S.ext.study = { w: L.w, h: L.h }; if (sc.x === null) sc.x = W < 720 ? L.mid.x - 12 : 0; clamp();
  const M = L.mid, my = Math.max(84, Math.min(H * 0.42 - M.h / 2, L.h - M.h - 20)), mx = M.x - sc.x, cy = my + M.h / 2, c = COL[s.field];
  for (const k of L.n) {
    const x = k.x - sc.x, y = k.y - sc.y + k.h / 2, on = S.pick === k.id || S.hover === k.id;
    if (y < -200 || y > H + 200) continue;
    if (k.t === "file") bend(x + k.w, y, mx, cy, on ? 2.5 : 1.5, on ? C.white : alpha(C.file, 0.45));
    else { const cc = k.t === "part" ? "#5b6879" : k.a.disputed ? C.disputed : C[k.a.strength]; bend(mx + M.w, cy, x, y, on ? 2.5 : 1.2, on ? C.white : alpha(cc, 0.45)); }
  }
  for (const k of L.n) {
    const x = k.x - sc.x, y = k.y - sc.y, on = S.pick === k.id, ho = S.hover === k.id;
    if (y + k.h < 40 || y > H) continue;
    stage.rect(x, y, k.w, k.h, on ? C.sel : ho ? "#1b2a46" : k.t === "part" ? C.band : C.card, 5);
    if (k.t === "file") {
      text(ROLE[k.role] || k.role, T.s12, x + 10, y + 14, C.file);
      k.lines.forEach((l, i) => text(l, T.s13, x + 10, y + 33 + i * 17, C.text));
      if (k.others) { const w = `in ${k.others + 1} studies`; text(w, T.s12, x + k.w - measure(w, T.s12) - 10, y + 14, C.white); }
    } else {
      stage.rect(x, y, 4, k.h, k.t === "part" ? "#5b6879" : k.a.disputed ? C.disputed : C[k.a.strength], 2);
      k.lines.forEach((l, i) => text(l, T.s13, x + 16, y + 17 + i * 17, k.t === "part" ? C.dim : C.text));
    }
    if (k.t !== "part") hit(x, Math.max(y, 72), k.w, y + k.h - Math.max(y, 72), k.t === "file" ? { file: k.id, id: k.id, tip: D.files[k.id].at } : { say: k.id, id: k.id });
  }
  stage.rect(mx, my, M.w, M.h, c, 7); stage.rect(mx + 2, my + 2, M.w - 4, M.h - 4, "#121c2c", 6);
  M.lines.forEach((l, i) => text(l, T.b13, mx + 12, my + 20 + i * 18, C.white));
  text(`${FNAME[s.field]}, ${day(s.date)}`, T.s12, mx + 12, my + M.h - 36, c);
  text(s.planned ? "Planned before the report" : "No earlier plan on record", T.s12, mx + 12, my + M.h - 17, C.dim, M.w - 20);
  hit(mx, my, M.w, M.h, { study: s.id, id: s.id });
  stage.rect(0, 0, W, 72, C.bg);
  const n = s.says.length, heads = ["Its files", "The study", n ? `What it found: ${n} statements` : "Sections of its report. Statements not drawn out yet"];
  heads.forEach((h, i) => text(h, T.b13, L.xs[i] - sc.x, 54, C.white, i === 2 ? L.sw : 220));
  let x = 18; for (const [cc, w] of n ? [[C.measured, STRENGTH.measured], [C.open, STRENGTH.open], ...(s.says.some((a) => a.disputed) ? [[C.disputed, "still disputed"]] : [])] : []) { stage.rect(x, 16, 5, 14, cc, 2); text(w, T.s12, x + 12, 23, C.dim); x += measure(w, T.s12) + 34; }
}

// ------------------------------------------------------------------ the panel
const PHONE = matchMedia("(max-width: 760px)");
const gh = (f, line) => `https://github.com/${f.repo}/blob/${f.commit}/${f.at.split("/").map(encodeURIComponent).join("/")}${line ? `${/\.md$/.test(f.at) ? "?plain=1" : ""}#L${line}` : ""}`;
const a = (url, w) => `<a href="${esc(url)}" target="_blank" rel="noopener">${esc(w)}</a>`;
function sheet(open) { S.sheet = open; document.body.classList.toggle("sheet-open", open); $("side").style.removeProperty("--drag"); request(); }
function side(html, open = true) { $("sidebody").innerHTML = html; $("side").scrollTop = 0; sheet(open); }
function width(w) { document.documentElement.style.setProperty("--sheet-w", Math.round(Math.max(300, Math.min(760, innerWidth * 0.6, w))) + "px"); S.w = w; request(); }
const studyRow = (s) => item(words(s.asked), { pick: { open: s.id }, sub: `${FNAME[s.field]}, ${day(s.date)}, ${esc(s.id)}` });

function panelStudy(id, open = true) {
  const s = byId.get(id), kin = [...near.get(id)].map((x) => byId.get(x));
  side(`<h2 class="data">${words(s.asked)}</h2>
    ${fields([["Field", esc(FNAME[s.field])], ["Report written", esc(s.date)], ["Plan", s.planned ? "written before the report" : "none found from before the report"], ["Report", a(gh({ repo: s.repo, commit: s.commit, at: s.report }), s.report.split("/").pop())], ["Statements", s.says.length ? `${s.says.length}, all drafts` : "not drawn out yet"]])}
    ${S.view === "study" && S.id === id ? "" : action("Open this study", { cls: "primary", data: { open: id } })}
    ${kin.length ? `<h3>Studies that used one of the same files</h3>${kin.map(studyRow).join("")}` : `<p class="note">No other study here used the same files.</p>`}
    ${doc("The record", fields([["Name", data(s.id)], ["Fingerprint", `<span class="mono">${esc(s.digest)}</span>`], ["Commit read", `<span class="mono">${esc(s.commit)}</span>`]]), { cls: "tech" })}`, open);
}
function panelFile(d) {
  const f = D.files[d], list = [...uses.get(d)].map((x) => byId.get(x));
  side(`<h2 class="data">${esc(f.at.split("/").pop())}</h2>
    ${fields([["Where", data(f.at)], ["Repository", esc(f.repo)], ["Date", esc(f.date || "not recorded")]])}
    ${action("Open it on GitHub", { href: gh(f), cls: "primary" })}
    <h3>${list.length === 1 ? "Used by one study" : `Used by ${list.length} studies`}</h3>${list.map(studyRow).join("")}
    ${doc("The record", fields([["Fingerprint", `<span class="mono">${esc(d)}</span>`], ["Commit", `<span class="mono">${esc(f.commit)}</span>`]]), { cls: "tech" })}`);
}
function panelSay(id) {
  const { a: x, s } = says.get(id), rep = D.files[s.refs.find((r) => r[0] === "report")[1]];
  const row = { attestation_type: x.type, dimension_of: x.kind, record: x.id, evidence_refs: x.refs, signature: null };
  side(`<p class="says data">${words(x.says)}</p>
    <p>${chip(STRENGTH[x.strength] || x.strength, x.strength === "measured" ? "pass" : "amber")} ${x.disputed ? chip("still disputed", "fail") : ""} ${chip("draft", "unk")}</p>
    <h3>It holds when</h3><p class="data">${esc(x.when === "no other condition is given" ? "The report gives no other condition." : x.when).replace(/`([^`]+)`/g, "<code>$1</code>")}</p>
    <h3>The report's own words</h3><blockquote class="data">${words(x.quote)}</blockquote>
    ${action(`Read line ${x.line} of the report`, { href: gh(rep, x.line), cls: "primary" })}
    <h3>From this study</h3>${studyRow(s)}
    ${doc("The CEG row", `${fields([["Type", data(x.type)], ["Statement", data(x.id)], ["Kind", data(x.kind)], ["Signed", "not yet"]])}
      <h3>Evidence it points to</h3>${x.refs.map((r) => `<p><span class="mono">${esc(r)}</span><br><span class="note">${r === s.digest ? "the study's record" : D.files[r] ? esc(D.files[r].at) : "a stored file"}</span></p>`).join("")}`, { cls: "tech" })}`);
}
function idle() {
  const n = D.studies.length, m = says.size;
  side(`<h2>The evidence graph</h2><p>Each dot is one study. Pick one to see its files and what it found.</p>
    <p>There are ${n} studies so far, and ${m} statements drawn from ${D.studies.filter((s) => s.says.length).length} of them. Every statement points to the line in the report that supports it.</p>
    <p class="note">The statements are drafts. A person hasn't decided yet which to keep, and no row is signed.</p>
    ${action("Open a study", { cls: "primary", data: { open: D.studies.filter((s) => s.says.length).sort((p, q) => near.get(q.id).size - near.get(p.id).size)[0].id } })}`, !PHONE.matches);
}

// ------------------------------------------------------------------ the list of statements
function found() {
  const q = S.q.toLowerCase().split(/\s+/).filter(Boolean);
  return [...says.values()].filter(({ a: x, s }) => (!S.strength || (S.strength === "disputed" ? x.disputed : x.strength === S.strength)) && q.every((w) => (x.says + " " + x.when + " " + s.asked + " " + x.id).toLowerCase().includes(w)));
}
function listHtml() {
  const L = found(), q = S.q.toLowerCase().split(/\s+/).filter(Boolean), other = D.studies.filter((s) => !s.says.length && q.length && !S.strength && q.every((w) => (s.asked + " " + s.parts.join(" ") + " " + s.id).toLowerCase().includes(w)));
  return `<p class="note" role="status">${L.length === 1 ? "1 statement" : `${L.length} statements`}${other.length ? `, and ${other.length === 1 ? "1 study" : `${other.length} studies`} whose statements aren't drawn out yet` : ""}</p>
    ${L.slice(0, S.shown).map(({ a: x, s }) => item(words(x.says), { pick: { say: x.id }, sel: S.pick === x.id, sub: `${words(s.asked)}, ${day(s.date)}`, flag: `${x.disputed ? chip("still disputed", "fail") : ""}${chip(STRENGTH[x.strength] || x.strength, x.strength === "measured" ? "pass" : "amber")}` })).join("")}
    ${L.length > S.shown ? action(`Show ${Math.min(60, L.length - S.shown)} more`, { data: { more: 1 } }) : ""}
    ${other.slice(0, 40).map(studyRow).join("")}
    ${L.length + other.length ? "" : hint("Nothing matches. Try fewer or shorter words.")}`;
}
function drawList() {
  if (!$("list")) $("view").innerHTML = `<div class="find"><input id="q" type="search" placeholder="Search the statements and studies" aria-label="Search the statements and studies" value="${esc(S.q)}">${choice("Show", "strength", [["", "all"], ["measured", STRENGTH.measured], ["open", STRENGTH.open], ["disputed", "still disputed"]], S.strength)}</div><div id="list"></div>`;
  $("list").innerHTML = listHtml();
}

// ------------------------------------------------------------------ moving around
function go(view, id, pick, push = true) {
  if (view === "study" && !byId.has(id)) id = S.id && byId.has(S.id) ? S.id : D.studies.find((s) => s.says.length).id;
  const fresh = view !== S.view || (view === "study" && id !== S.id);
  if (view === "study" && id !== S.id) S.scroll.study = { x: null, y: 0 };
  S.view = view; if (view === "study") S.id = id; S.pick = pick || null; S.hover = null; $("tip").style.display = "none";
  document.body.dataset.view = view; document.body.classList.toggle("canvasview", view !== "say");
  $("view").hidden = view !== "say"; $("stagewrap").hidden = view === "say";
  for (const b of document.querySelectorAll("#tabs button")) { const on = b.dataset.view === view; b.classList.toggle("on", on); if (on) b.setAttribute("aria-current", "page"); else b.removeAttribute("aria-current"); }
  const u = new URL(location.href); u.search = ""; u.searchParams.set("view", view); if (view === "study") u.searchParams.set("id", S.id); if (S.pick) u.searchParams.set("pick", S.pick);
  if (push && u.href !== location.href) history.pushState(null, "", u);
  if (view === "say") drawList();
  if (says.has(S.pick)) { panelSay(S.pick); if (view === "study" && fresh) show(S.pick); }
  else if (D.files[S.pick]) panelFile(S.pick);
  else if (view === "study") panelStudy(S.id, !PHONE.matches);
  else if (byId.has(S.pick)) panelStudy(S.pick);
  else if (view === "map") idle();
  else side("", false);
  request();
}
function show(id) { requestAnimationFrame(() => { const k = layStudy(canvas.clientWidth).n.find((x) => x.id === id); if (k) { S.scroll.study.y = k.y - canvas.clientHeight / 2; if (PHONE.matches) S.scroll.study.x = k.x - 20; request(); } }); }
function act(o) {
  if (o.by) { S.scroll.map.x += o.by * (canvas.clientWidth - GUT) * 0.8; clamp(); return request(); }
  if (o.open) return go("study", o.open);
  if (o.say) return S.view === "say" ? (go("say", null, o.say)) : go("study", says.get(o.say).s.id, o.say);
  if (o.file) return go("study", S.id, o.file);
  if (o.study) { S.pick = null; panelStudy(o.study); }
}
const hitAt = (x, y) => { for (let i = hits.length - 1; i >= 0; i--) { const h = hits[i]; if (x >= h.x && x <= h.x + h.w && y >= h.y && y <= h.y + h.h) return h; } return null; };
function hover(h, x, y) {
  const t = $("tip"); canvas.style.cursor = h ? "pointer" : "default";
  if (h && h.tip) { t.textContent = h.tip; t.style.display = "block"; t.style.left = Math.max(4, Math.min(x + 14, canvas.clientWidth - t.offsetWidth - 6)) + "px"; t.style.top = (y + 18 + t.offsetHeight > canvas.clientHeight ? y - t.offsetHeight - 8 : y + 18) + "px"; } else t.style.display = "none";
  const id = h ? h.id : null; if (id !== S.hover) { S.hover = id; request(); }
}
let down = null;
const xy = (e) => { const r = canvas.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
canvas.addEventListener("pointerdown", (e) => { const [x, y] = xy(e); down = { x, y, sx: S.scroll[S.view].x, sy: S.scroll[S.view].y, moved: false }; canvas.setPointerCapture(e.pointerId); });
canvas.addEventListener("pointermove", (e) => {
  const [x, y] = xy(e);
  if (!down) { if (e.pointerType === "mouse") hover(hitAt(x, y), x, y); return; }
  if (Math.hypot(x - down.x, y - down.y) > 5) down.moved = true;
  if (down.moved) { S.scroll[S.view].x = down.sx - x + down.x; S.scroll[S.view].y = down.sy - y + down.y; clamp(); hover(null); canvas.style.cursor = "grabbing"; request(); }
});
canvas.addEventListener("pointerup", (e) => { const d = down; down = null; canvas.style.cursor = "default"; if (d && !d.moved) { const h = hitAt(...xy(e)); if (h) act(h); } });
canvas.addEventListener("pointercancel", () => { down = null; });
canvas.addEventListener("pointerleave", () => hover(null));
canvas.addEventListener("wheel", (e) => {
  const s = S.scroll[S.view], ex = S.ext[S.view] || { h: 0 }, side = e.shiftKey || (!e.deltaX && ex.h <= canvas.clientHeight + 1);
  s.x += side ? e.deltaY || e.deltaX : e.deltaX; if (!side) s.y += e.deltaY; clamp(); hover(null); request(); e.preventDefault();
}, { passive: false });
canvas.addEventListener("keydown", (e) => { const m = { ArrowLeft: [-60, 0], ArrowRight: [60, 0], ArrowUp: [0, -60], ArrowDown: [0, 60], PageDown: [0, 400], PageUp: [0, -400] }[e.key]; if (m) { const s = S.scroll[S.view]; s.x += m[0]; s.y += m[1]; clamp(); request(); e.preventDefault(); } });
document.addEventListener("click", (e) => {
  const p = e.target.closest("[data-pick]"), o = e.target.closest("[data-open]");
  if (p) act(JSON.parse(p.dataset.pick)); else if (o) go("study", o.dataset.open); else if (e.target.closest("[data-more]")) { S.shown += 60; drawList(); }
  else if (e.target.closest("#sheetclose, #scrim")) sheet(false); else if (e.target.closest("#rail")) sheet(true);
});
document.addEventListener("keydown", (e) => {
  const p = e.target.closest && e.target.closest("[data-pick]");
  if (p && (e.key === "Enter" || e.key === " ")) { e.preventDefault(); act(JSON.parse(p.dataset.pick)); } else if (e.key === "Escape" && S.sheet) sheet(false);
});
document.addEventListener("input", (e) => { if (e.target.id === "q") { S.q = e.target.value; S.shown = 60; drawList(); } });
document.addEventListener("change", (e) => { if (e.target.id === "strength") { S.strength = e.target.value; S.shown = 60; drawList(); } });
for (const b of document.querySelectorAll("#tabs button")) b.addEventListener("click", () => go(b.dataset.view, S.pick && says.has(S.pick) ? says.get(S.pick).s.id : byId.has(S.pick) ? S.pick : S.id));
new ResizeObserver(request).observe($("stagewrap"));
addEventListener("popstate", fromUrl);
{
  const dv = $("divider"); let drag = false;
  dv.addEventListener("pointerdown", (e) => { drag = true; dv.setPointerCapture(e.pointerId); e.preventDefault(); });
  dv.addEventListener("pointermove", (e) => { if (drag) width($("main").getBoundingClientRect().right - e.clientX - 4); });
  dv.addEventListener("pointerup", () => { drag = false; });
  dv.addEventListener("keydown", (e) => { const k = { ArrowLeft: 24, ArrowRight: -24 }[e.key]; if (k) { width((S.w || 400) + k); e.preventDefault(); } });
}
function fromUrl() { const q = new URLSearchParams(location.search), v = q.get("view"); go(["map", "study", "say"].includes(v) ? v : "map", q.get("id"), q.get("pick"), false); }

// ------------------------------------------------------------------ start
try {
  const r = await fetch("data.json"); if (!r.ok) throw new Error(`data.json: ${r.status}`);
  D = await r.json();
  const order = ["plan", "what was read", "test", "report"];
  for (const s of D.studies) { s.asked = s.asked[0].toUpperCase() + s.asked.slice(1); s.refs.sort((p, q) => order.indexOf(p[0]) - order.indexOf(q[0])); byId.set(s.id, s); near.set(s.id, new Set()); for (const x of s.says) says.set(x.id, { a: x, s }); for (const [, f] of s.refs) { if (!uses.has(f)) uses.set(f, new Set()); uses.get(f).add(s.id); } }
  for (const set of uses.values()) for (const p of set) for (const q of set) if (p !== q) near.get(p).add(q);
  $("about").innerHTML = `<p>Everything here comes from public files at fixed versions in CIRISLock, RATCHET and coherence-ratchet. The studies are those repositories' own. AI models drew out the statements, other models checked each one against its report, and code checked that every quote is really there.</p>
    <p>"Somebody looked" means the report describes a measurement, a run, a proof or a reading of the thing itself. It doesn't say how strong the result is. "Argued" means the report reasons its way there.</p>
    <p class="note">The page is built from the parts of ${a("https://cirisai.github.io/RATCHET/explorer/", "RATCHET's explorer")}, and the pictures are drawn by holon-draw. How the statements were drawn out is in ${a("https://github.com/CIRISAI/CIRISStudy/blob/main/HARVEST.md", "HARVEST.md")}.</p>`;
  $("status").textContent = ""; S.ready = true; fromUrl();
} catch (e) { $("status").textContent = `The graph didn't load (${e.message}). Reload the page to try again.`; S.errors.push(String(e)); }
window.__graph = S;
