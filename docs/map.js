// The map: every study by date and field, a line joining two that share a file. Drawn with holon-draw.
import { createStage } from "./holon-draw/screen.js";

const SANS = '-apple-system, "Segoe UI", "DejaVu Sans", sans-serif';
const STYLES = [{ px: 12, weight: "", family: SANS }, { px: 13, weight: "", family: SANS }, { px: 13, weight: "bold ", family: SANS }];
const T = { s12: 5, s13: 6, b13: 7 };
const C = { bg: "#0b1018", band: "#101827", text: "#d6dee8", dim: "#93a0b3", white: "#f2f5f9", file: "#8fb0d8" };
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const day = (d) => `${+d.slice(8, 10)} ${MONTHS[+d.slice(5, 7) - 1]}`;
const plain = (s) => String(s).replaceAll("`", "");

/** studies: [{id, date, field, asked, says}]; near: Map(id -> Set(id)); fields: [[id, name, colour]]; pick(id) on a click. */
export function createMap(canvas, tipEl, { studies, near, fields, pick }) {
const D = { studies }, FIELDS = fields, COL = Object.fromEntries(fields.map(([k, , c]) => [k, c])), FNAME = Object.fromEntries(fields.map(([k, n]) => [k, n]));
const S = { scroll: { x: null, y: 0 }, ext: null, hover: null, pick: null }, byId = new Map(studies.map((s) => [s.id, s]));
// ------------------------------------------------------------------ drawing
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
const text = (s, st, x, y, c, max) => stage.text(max ? fit(String(s), st, max) : String(s), st, x, y, c, "left", "middle");
const alpha = (hex, a) => { const n = parseInt(hex.slice(1), 16); return `rgba(${n >> 16},${(n >> 8) & 255},${n & 255},${a})`; };
const hit = (x, y, w, h, o) => hits.push({ x, y, w, h, ...o });
function request() { if (!pending) { pending = true; requestAnimationFrame(frame); } }
function frame() {
  pending = false;
  const W = canvas.clientWidth, H = canvas.clientHeight, d = window.devicePixelRatio || 1;
  if (!W || !H) return;
  if (d !== DPR) { DPR = d; stage.setDpr(d); }
  if (canvas.width !== Math.round(W * DPR) || canvas.height !== Math.round(H * DPR)) { canvas.width = Math.round(W * DPR); canvas.height = Math.round(H * DPR); }
  hits = []; stage.begin(); drawMap(W, H); stage.end(canvas.width, canvas.height);
}
const clamp = () => { const s = S.scroll, e = S.ext; if (!e) return; s.x = Math.max(0, Math.min(s.x, e.w - canvas.clientWidth)); s.y = Math.max(0, Math.min(s.y, e.h - canvas.clientHeight)); };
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
  const L = layMap(H), sc = S.scroll; S.ext = { w: L.w, h: L.h }; if (sc.x === null) sc.x = L.w; clamp();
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
    if (s.own) { stage.disc(x, y, 8, c); stage.disc(x, y, 3, C.bg); } else if (s.says.length) stage.disc(x, y, 8, c); else { stage.disc(x, y, 8, C.bg); stage.strokeCircle(x, y, 7, 2, c); }
    if (s.id === on) stage.strokeCircle(x, y, 11.5, 2, C.white);
    if (y > HEAD - 8) hit(x - STEP / 2, y - STEP / 2, STEP, STEP, { id: s.id, tip: `${plain(s.asked)}\n${day(s.date)}, ${FNAME[s.field].toLowerCase()}. ${s.says.length ? `${s.says.length} statements` : s.own ? "Ties only" : "Not read yet"}${s.own ? ". Its project's own records" : ""}` });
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
  key((a) => stage.disc(a, 23, 7, D8), "read", 170);
  key((a) => stage.strokeCircle(a, 23, 6, 2, D8), "not read yet", 80);
  key((a) => stage.line(a - 9, 23, a + 8, 23, 2, C.file), "share a file", 150);
  if (D.studies.some((s) => s.own)) key((a) => { stage.disc(a, 23, 7, D8); stage.disc(a, 23, 2.5, C.bg); }, "a project's own records", 210);
}


const hitAt = (x, y) => { for (let i = hits.length - 1; i >= 0; i--) { const h = hits[i]; if (x >= h.x && x <= h.x + h.w && y >= h.y && y <= h.y + h.h) return h; } return null; };
function hover(h, x, y) {
  canvas.style.cursor = h ? "pointer" : "default";
  if (h) { tipEl.textContent = h.tip; tipEl.style.display = "block"; tipEl.style.left = Math.max(4, Math.min(x + 14, canvas.clientWidth - tipEl.offsetWidth - 6)) + "px"; tipEl.style.top = (y + 18 + tipEl.offsetHeight > canvas.clientHeight ? y - tipEl.offsetHeight - 8 : y + 18) + "px"; } else tipEl.style.display = "none";
  const id = h ? h.id : null; if (id !== S.hover) { S.hover = id; request(); }
}
let down = null;
const xy = (e) => { const r = canvas.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
canvas.addEventListener("pointerdown", (e) => { const [x, y] = xy(e); down = { x, y, sx: S.scroll.x, sy: S.scroll.y, moved: false }; canvas.setPointerCapture(e.pointerId); });
canvas.addEventListener("pointermove", (e) => {
  const [x, y] = xy(e);
  if (!down) { if (e.pointerType === "mouse") hover(hitAt(x, y), x, y); return; }
  if (Math.hypot(x - down.x, y - down.y) > 5) down.moved = true;
  if (down.moved) { S.scroll.x = down.sx - x + down.x; S.scroll.y = down.sy - y + down.y; clamp(); hover(null); request(); }
});
canvas.addEventListener("pointerup", (e) => {
  const d = down; down = null; const h = d && !d.moved ? hitAt(...xy(e)) : null;
  if (h && h.by) { S.scroll.x += h.by * (canvas.clientWidth - GUT) * 0.8; clamp(); request(); } else if (h) { S.pick = h.id; request(); pick(h.id); }
});
canvas.addEventListener("pointercancel", () => { down = null; });
canvas.addEventListener("pointerleave", () => hover(null));
canvas.addEventListener("wheel", (e) => { const flat = S.ext && S.ext.h <= canvas.clientHeight + 1 && !e.deltaX; S.scroll.x += flat || e.shiftKey ? e.deltaY : e.deltaX; if (!flat && !e.shiftKey) S.scroll.y += e.deltaY; clamp(); hover(null); request(); e.preventDefault(); }, { passive: false });
canvas.addEventListener("keydown", (e) => { const m = { ArrowLeft: [-60, 0], ArrowRight: [60, 0], ArrowUp: [0, -60], ArrowDown: [0, 60] }[e.key]; if (m) { S.scroll.x += m[0]; S.scroll.y += m[1]; clamp(); request(); e.preventDefault(); } });
new ResizeObserver(request).observe(canvas);
return { draw: request, select(id) { S.pick = id; request(); } };
}
