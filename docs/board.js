// The board: how one thing got to where it is, left to right. It knows nothing about statements, so any explorer can use it.
//
//   model = { columns: [{ title, short, boxes: [box], cross }], edges: [{ from, to }] }
//   box   = { key, name, word, tone, line, ran }     tone: eval | draft | pass | fail | amber | act | unk
//   cross = { id, to }                               what passed to the next column; null when nothing did
//
// A box with ran: false is a step that didn't happen. It stays on the board, in grey.
import { card, chip, action, doc, esc } from "./ui.js";

export function boardHtml(M, { sel, cross, col = 0, crossBody }) {
  const strip = card("", M.columns.map((c, i) => action(c.short || c.title, { data: { ecol: i }, cls: i === col ? "on" : "" })).join(""), { cls: "estrip", id: "estrip" });
  const cols = M.columns.map((c, i) => {
    const boxes = c.boxes.map((b) => card(esc(b.name), `<p class="line">${esc(b.line)}</p>`, { cls: `box t-${b.tone}${sel === b.key ? " sel" : ""}${b.ran === false ? " off" : ""}`, chip: chip(b.word, b.tone), pick: { box: b.key }, key: b.key })).join("");
    const phone = c.cross ? doc(`What crossed to ${esc(c.cross.to)}`, crossBody(c.cross.id), { cls: "conn-m" }) : "";
    const gap = i === M.columns.length - 1 ? "" : card("", c.cross ? `<button data-b="Action" class="action conn-d${cross === c.cross.id ? " on" : ""}" data-cross="${esc(c.cross.id)}" aria-label="What crossed to ${esc(c.cross.to)}">what crossed <span class="ar">→</span></button>` : "", { cls: `conn${c.cross ? "" : " none"}` });
    return card(esc(c.title), boxes + phone, { cls: "col" }) + gap;
  }).join("");
  return strip + `<section data-b="CardShell" class="card board with-conn" id="board" style="--cols:${M.columns.slice(1).map(() => "minmax(0,1fr) 34px").join(" ")} minmax(0,1fr)">${cols}<svg data-b="GraphView" id="arrows" class="arrows" aria-hidden="true"></svg></section>`;
}

/** The arrows of the picked box only: what it was given, and who used what it gave. */
export function drawArrows(M, sel) {
  const svg = document.getElementById("arrows"), board = document.getElementById("board");
  if (!svg || !board) return;
  const br = board.getBoundingClientRect(), c = getComputedStyle(document.documentElement).getPropertyValue("--teal").trim();
  svg.setAttribute("width", br.width); svg.setAttribute("height", br.height);
  const rect = (k) => { const e = board.querySelector(`[data-key="${k}"]`); if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.left - br.left, y: r.top - br.top, w: r.width, h: r.height }; };
  let out = `<defs><marker id="ah" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0,0 L10,5 L0,10 z" fill="${c}"/></marker></defs>`;
  for (const e of sel ? M.edges.filter((x) => x.from === sel || x.to === sel) : []) {
    const p = rect(e.from), q = rect(e.to); if (!p || !q) continue;
    let d;
    if (Math.abs(p.x - q.x) < 4) { const x = p.x + p.w - 12; d = `M${x},${p.y + p.h} L${x},${q.y}`; }
    else { const x0 = p.x + p.w, y0 = p.y + Math.min(p.h / 2, 28), x1 = q.x, y1 = q.y + Math.min(q.h / 2, 28), m = (x1 - x0) / 2; d = `M${x0},${y0} C${x0 + m},${y0} ${x1 - m},${y1} ${x1},${y1}`; }
    out += `<path d="${d}" fill="none" stroke="${c}" stroke-width="2" marker-end="url(#ah)"/>`;
  }
  svg.innerHTML = out;
}
