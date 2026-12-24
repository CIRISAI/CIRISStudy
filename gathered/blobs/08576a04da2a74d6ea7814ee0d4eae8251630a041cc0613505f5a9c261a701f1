#!/usr/bin/env node
// F10a: the ledger of every binder of every chain entry point, generated from the Lean sources by code,
// and its diff against conformance/unify/END_TO_END.md (and the counts of END_TO_END_AUDIT_M4.md).
//
// Entry points (GANTT.md, F10a): every `theorem end_to_end*`, `short_chain`, `rca_end_to_end`,
// `contact_end_to_end`, `link_gauge_group` found in lean/CIRISHolon/*.lean.
//
// For each entry point: every binder of its signature (before the statement's top-level colon), the section
// variables it uses, and, for a binder whose type is a structure declared in lean/CIRISHolon, every field of that
// structure (name, type as written, file:line). Each row is classed Prop or data; a Prop row is a hypothesis.
//
// Usage:
//   node tools/ledger/ledger.mjs [--root DIR] [--tsv FILE] [--md FILE [--note FILE]]   (--note: a hand reading appended to the md)
//   node tools/ledger/ledger.mjs --self-test     (plants an extra binder and an extra field; exit 0 iff both show)
//
// Reads text only; runs no Lean. Output is sorted and deterministic.

import fs from 'node:fs';
import path from 'node:path';
import url from 'node:url';

const ENTRY_RE = /^(?:end_to_end[A-Za-z0-9_']*|short_chain|rca_end_to_end|contact_end_to_end|link_gauge_group)$/;
// Mathlib / core predicates that appear as binder heads (Prop-valued); everything else is decided from the sources.
const PROP_WHITELIST = new Set(['Function.Injective', 'Function.Surjective', 'Function.Bijective', 'Nonempty',
  'Continuous', 'Differentiable', 'IsUnit', 'Odd', 'Even', 'Prime', 'Nat.Prime', 'Squarefree']);
const DATA_HEADS = new Set(['ℝ', 'ℂ', 'ℕ', 'ℤ', 'ℚ', 'Bool', 'Fin', 'Set', 'Matrix', 'Type', 'Type*', 'Sort',
  'List', 'Finset', 'Option', 'String', 'Prop', 'EuclideanSpace', 'Submodule']);

// ---------- source handling ----------

function stripComments(src) {
  // Replace comments by spaces of equal length (newlines kept), so offsets and line numbers survive.
  let out = '';
  let i = 0, depth = 0;
  while (i < src.length) {
    if (depth === 0 && src.startsWith('--', i)) {
      while (i < src.length && src[i] !== '\n') { out += ' '; i++; }
      continue;
    }
    if (src.startsWith('/-', i)) { depth++; out += '  '; i += 2; continue; }
    if (depth > 0 && src.startsWith('-/', i)) { depth--; out += '  '; i += 2; continue; }
    if (depth > 0) { out += src[i] === '\n' ? '\n' : ' '; i++; continue; }
    out += src[i]; i++;
  }
  return out;
}

function lineOf(text, off) {
  let n = 1;
  for (let i = 0; i < off && i < text.length; i++) if (text[i] === '\n') n++;
  return n;
}

const norm = (s) => s.replace(/\s+/g, ' ').trim();

// Find the end of a declaration header: the first `:=` (or ` where` / `|` at line start) at bracket depth 0.
function headerEnd(text, start) {
  let depth = 0;
  for (let i = start; i < text.length; i++) {
    const c = text[i];
    if ('([{⦃⟨'.includes(c)) depth++;
    else if (')]}⦄⟩'.includes(c)) depth--;
    else if (depth === 0 && c === ':' && text[i + 1] === '=') return i;
    else if (depth === 0 && /\swhere\b/.test(text.slice(i, i + 7)) && /\s/.test(c)) return i;
    // a new top-level declaration means we ran past
    if (c === '\n' && /^(theorem|lemma|def|structure|end|namespace|section|#print|abbrev|noncomputable)\b/.test(text.slice(i + 1, i + 20)) && i > start + 10) return i;
  }
  return text.length;
}

// Split a header (text after the declaration name) into bracketed binders before the top-level colon.
function parseBinders(text, from, to) {
  const binders = [];
  let i = from;
  const open = { '(': ')', '{': '}', '[': ']', '⦃': '⦄' };
  const kindOf = { '(': 'explicit', '{': 'implicit', '[': 'instance', '⦃': 'strict' };
  while (i < to) {
    const c = text[i];
    if (/\s/.test(c)) { i++; continue; }
    if (c === ':') break; // the statement's colon
    if (open[c]) {
      // strict implicit written {{ }}
      let kind = kindOf[c];
      let depth = 0, j = i;
      for (; j < to; j++) {
        const d = text[j];
        if ('([{⦃⟨'.includes(d)) depth++;
        else if (')]}⦄⟩'.includes(d)) { depth--; if (depth === 0) break; }
      }
      const inner = text.slice(i + 1, j);
      const innerOff = i + 1;
      if (kind === 'instance') {
        const m = inner.match(/^\s*([A-Za-z_][\w'.]*)\s*:\s*([\s\S]*)$/);
        binders.push({ names: m ? [m[1]] : ['[inst]'], kind, type: norm(m ? m[2] : inner), off: innerOff });
      } else {
        // names : type   (top-level colon inside the group)
        let dd = 0, k = 0;
        for (; k < inner.length; k++) {
          const d = inner[k];
          if ('([{⦃⟨'.includes(d)) dd++;
          else if (')]}⦄⟩'.includes(d)) dd--;
          else if (dd === 0 && d === ':' && inner[k + 1] !== '=') break;
        }
        const names = inner.slice(0, k).trim().split(/\s+/).filter(Boolean);
        binders.push({ names, kind, type: norm(inner.slice(k + 1)), off: innerOff });
      }
      i = j + 1;
      continue;
    }
    // a bare identifier binder (rare in theorems); skip token
    while (i < to && !/\s/.test(text[i]) && !open[text[i]] && text[i] !== ':') i++;
  }
  return { binders, colon: i };
}

// ---------- indexes over lean/CIRISHolon ----------

function loadSources(root, overrides = {}) {
  const dir = path.join(root, 'lean', 'CIRISHolon');
  const files = fs.readdirSync(dir).filter((f) => f.endsWith('.lean')).sort();
  const out = [];
  for (const f of files) {
    const rel = `lean/CIRISHolon/${f}`;
    const raw = overrides[rel] ?? fs.readFileSync(path.join(dir, f), 'utf8');
    out.push({ rel, raw, text: stripComments(raw) });
  }
  return out;
}

function buildIndex(sources) {
  const structures = new Map(); // short name -> [{full, rel, line, isProp, fields, params}]
  const propDefs = new Set(); // short and namespaced names of Prop-valued defs / structures
  const dataDefs = new Set(); // abbrevs/defs of types
  for (const s of sources) {
    const t = s.text;
    const nsStack = [];
    const lines = t.split('\n');
    let off = 0;
    for (let li = 0; li < lines.length; li++) {
      const L = lines[li];
      let m;
      if ((m = L.match(/^namespace\s+(\S+)/))) nsStack.push(m[1]);
      else if ((m = L.match(/^end\s+(\S+)/)) && nsStack.length && nsStack[nsStack.length - 1] === m[1]) nsStack.pop();
      if ((m = L.match(/^(?:noncomputable\s+)?(?:private\s+)?(def|abbrev|structure|class|inductive)\s+([^\s(:{[]+)/))) {
        const kw = m[1], name = m[2];
        const end = headerEnd(t, off);
        const header = t.slice(off, end);
        const ns = nsStack.join('.');
        const full = ns ? `${ns}.${name}` : name;
        const isProp = /:\s*Prop\s*$/.test(header.trim()) || /:\s*Prop\s+where/.test(t.slice(off, end + 8));
        if (isProp) { propDefs.add(name); propDefs.add(full); propDefs.add(full.replace(/^CIRISHolon\./, '')); }
        if (kw === 'abbrev' || kw === 'def') {
          const body = t.slice(end, end + 200).replace(/^:=\s*/, '').trim();
          const head = (body.match(/^([^\s(]+)/) || [])[1];
          if (head && DATA_HEADS.has(head)) { dataDefs.add(name); dataDefs.add(full); }
        }
        if (kw === 'structure' || kw === 'class') {
          const fields = parseFields(s, li);
          const rec = { full, short: name, rel: s.rel, line: li + 1, isProp, fields };
          if (!structures.has(name)) structures.set(name, []);
          structures.get(name).push(rec);
          if (!isProp) { dataDefs.add(name); dataDefs.add(full); }
        }
      }
      off += L.length + 1;
    }
  }
  return { structures, propDefs, dataDefs };
}

// Fields of a structure starting at line index li (0-based) of source s: lines after `where` at the field indentation.
function parseFields(s, li) {
  const lines = s.text.split('\n');
  let j = li;
  while (j < lines.length && !/\bwhere\b/.test(lines[j])) j++;
  j++;
  const fields = [];
  let indent = null;
  for (; j < lines.length; j++) {
    const L = lines[j];
    if (/^\s*$/.test(L)) continue;
    const ind = L.match(/^(\s*)/)[1].length;
    if (ind === 0) break;
    if (indent === null) indent = ind;
    if (ind < indent) break;
    if (ind === indent) {
      const m = L.match(/^\s*([A-Za-z_][\w']*)\s*:\s*(.*)$/);
      if (m) fields.push({ name: m[1], type: m[2], line: j + 1 });
      else if (fields.length) fields[fields.length - 1].type += ' ' + L.trim();
    } else if (fields.length) {
      fields[fields.length - 1].type += ' ' + L.trim();
    }
  }
  for (const f of fields) f.type = norm(f.type);
  return fields;
}

// ---------- classification ----------

function stripOuter(t) {
  t = t.trim();
  while (t.startsWith('(') && t.endsWith(')')) {
    let d = 0, ok = true;
    for (let i = 0; i < t.length; i++) {
      if (t[i] === '(') d++; else if (t[i] === ')') d--;
      if (d === 0 && i < t.length - 1) { ok = false; break; }
    }
    if (!ok) break;
    t = t.slice(1, -1).trim();
  }
  return t;
}

function finalTarget(t) {
  t = stripOuter(t);
  // drop leading ∀ binders
  while (/^∀/.test(t)) {
    const k = t.indexOf(',');
    if (k < 0) break;
    t = t.slice(k + 1).trim();
  }
  // last top-level arrow (not →ₗ)
  let d = 0, last = -1;
  for (let i = 0; i < t.length; i++) {
    const c = t[i];
    if ('([{⦃⟨'.includes(c)) d++;
    else if (')]}⦄⟩'.includes(c)) d--;
    else if (d === 0 && c === '→' && t[i + 1] !== 'ₗ') last = i;
  }
  return stripOuter(last >= 0 ? t.slice(last + 1) : t);
}

function classify(type, idx) {
  const t = type;
  if (/→ₗ/.test(t)) return 'data';
  if (/(^|[^:])=(?!>)|≤|<|≠|∧|∨|↔|∃|¬|≥|>|∈|∉|⊆|∣|\bTrue\b|\bFalse\b/.test(t.replace(/→ₗ\[[^\]]*\]/g, ''))) return 'prop';
  const tgt = finalTarget(t);
  const head = (tgt.match(/^([^\s(]+)/) || [])[1] || '';
  const short = head.split('.').pop();
  if (PROP_WHITELIST.has(head) || idx.propDefs.has(head) || idx.propDefs.has(short)) return 'prop';
  if (DATA_HEADS.has(head) || idx.dataDefs.has(head) || idx.dataDefs.has(short)) return 'data';
  if (/^[A-Za-z]$/.test(head)) return 'data'; // a type variable (E, S, Species applied)
  return 'unknown';
}

// ---------- entry points ----------

function variablesInScope(s, declOff) {
  // section/namespace scopes; variables declared in a scope still open at declOff
  const lines = s.text.slice(0, declOff).split('\n');
  const stack = [{ vars: [] }];
  let off = 0;
  for (let li = 0; li < lines.length; li++) {
    const L = lines[li];
    let m;
    if (/^(section|namespace)\b/.test(L)) stack.push({ vars: [] });
    else if (/^end\b/.test(L) && stack.length > 1) stack.pop();
    else if ((m = L.match(/^variable\b/))) {
      const from = off + L.indexOf('variable') + 'variable'.length;
      const to = off + L.length;
      const { binders } = parseBinders(s.text, from, to + 1);
      for (const b of binders) stack[stack.length - 1].vars.push({ ...b, line: li + 1 });
    }
    off += L.length + 1;
  }
  return stack.flatMap((x) => x.vars);
}

function findEntries(sources) {
  const entries = [];
  for (const s of sources) {
    const re = /^theorem\s+([^\s(:{[]+)/gm;
    let m;
    while ((m = re.exec(s.text))) {
      if (!ENTRY_RE.test(m[1])) continue;
      const start = m.index;
      const end = headerEnd(s.text, start + m[0].length);
      const { binders, colon } = parseBinders(s.text, start + m[0].length, end);
      const sig = s.text.slice(start, end);
      const vars = variablesInScope(s, start).filter((v) => v.names.some((n) => new RegExp(`(^|[^\\w'])${n.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}([^\\w']|$)`).test(sig))
        || (v.kind === 'instance' && /\b[A-Z]\b/.test(v.type) && [...v.type.matchAll(/\b([A-Z])\b/g)].some((x) => new RegExp(`\\b${x[1]}\\b`).test(sig))));
      entries.push({ name: m[1], rel: s.rel, line: lineOf(s.text, start), binders, vars, src: s, statement: norm(s.text.slice(colon + 1, end)) });
    }
  }
  return entries;
}

function resolveStructure(type, idx) {
  const head = (stripOuter(type).match(/^([^\s(]+)/) || [])[1] || '';
  const short = head.split('.').pop();
  const cands = idx.structures.get(short) || [];
  if (!cands.length) return null;
  if (cands.length === 1) return cands[0];
  const exact = cands.find((c) => c.full.endsWith(head));
  return exact || cands[0];
}

export function generate(root, overrides = {}) {
  const sources = loadSources(root, overrides);
  const idx = buildIndex(sources);
  const entries = findEntries(sources);
  const rows = [];
  for (const e of entries) {
    const push = (r) => rows.push({ entry: e.name, entryAt: `${e.rel}:${e.line}`, ...r });
    for (const v of e.vars) {
      for (const n of v.names) push({ binder: n, kind: `variable ${v.kind}`, type: v.type, field: '-', cls: v.kind === 'instance' ? 'instance' : classify(v.type, idx), at: `${e.rel}:${v.line}` });
    }
    for (const b of e.binders) {
      const at = `${e.rel}:${lineOf(e.src.text, b.off)}`;
      for (const n of b.names) {
        const cls = b.kind === 'instance' ? 'instance' : classify(b.type, idx);
        const st = b.kind === 'instance' ? null : resolveStructure(b.type, idx);
        push({ binder: n, kind: b.kind, type: b.type, field: '-', cls: st ? (st.isProp ? 'prop-structure' : 'structure') : cls, at });
        if (st) {
          for (const f of st.fields) {
            push({ binder: `${n}.${f.name}`, kind: 'field', type: f.type, field: `${st.short}.${f.name}`, cls: st.isProp ? 'prop' : classify(f.type, idx), at: `${st.rel}:${f.line}` });
          }
        }
      }
    }
  }
  return { entries, rows, idx };
}

// ---------- the page and the audit ----------

function readPage(root, overrides = {}) {
  const rel = 'conformance/unify/END_TO_END.md';
  const page = overrides[rel] ?? fs.readFileSync(path.join(root, rel), 'utf8');
  const rel2 = 'conformance/unify/END_TO_END_AUDIT_M4.md';
  const audit = overrides[rel2] ?? (fs.existsSync(path.join(root, rel2)) ? fs.readFileSync(path.join(root, rel2), 'utf8') : '');
  // ledger rows
  const rowRefs = new Map(); // token -> [row ids]
  const tableRows = [];
  for (const L of page.split('\n')) {
    const m = L.match(/^\|\s*(\d+|R\d+(?: to R\d+)?|R\d+, R\d+)\s*\|/);
    if (!m) continue;
    tableRows.push({ id: m[1], text: L });
    for (const t of L.matchAll(/`([^`]+)`/g)) {
      for (const tok of t[1].split(/[\s,]+/)) {
        if (!rowRefs.has(tok)) rowRefs.set(tok, []);
        if (!rowRefs.get(tok).includes(m[1])) rowRefs.get(tok).push(m[1]);
      }
    }
  }
  const named = new Set([...page.matchAll(/\b(Ruled|Measured|Owed|EngineRead|Rows)\.([A-Za-z_][\w']*)/g)].map((x) => `${x[1]}.${x[2]}`));
  const witnesses = [...page.matchAll(/^witness:\s*(\S+)/gm)].map((x) => x[1]);
  const num = (re) => { const m = page.match(re); return m ? Number(m[1]) : null; };
  const words = { ten: 10, eleven: 11, twelve: 12, thirteen: 13 };
  const er = page.match(/`EngineRead`,\s*(\w+)\s+fields/);
  const pageCounts = {
    total: num(/carry \*\*(\d+)\*\* named hypotheses/),
    Ruled: num(/\*\*(\d+)\*\* by `Ruled`/),
    Measured: num(/\*\*(\d+)\*\* by `Measured`/),
    Owed: num(/\*\*(\d+)\*\* by `Owed/),
    EngineRead: er ? (words[er[1]] ?? Number(er[1])) : null,
  };
  // the audit's F10a table: | entry (`file:line`) | counts | ...
  const auditCounts = {};
  for (const L of audit.split('\n')) {
    const m = L.match(/^\|\s*`(?:[A-Za-z]+\.)?([A-Za-z_][\w']*)`\s*\(`[^`]*`\)\s*\|\s*([^|]*)\|/);
    if (!m || !ENTRY_RE.test(m[1])) continue;
    const cell = m[2].trim();
    const parts = {};
    let total = 0;
    for (const p of cell.matchAll(/`(\w+)`:?\s*(\d+)/g)) { parts[p[1]] = Number(p[2]); total += Number(p[2]); }
    if (!Object.keys(parts).length) { const n = cell.match(/^(\d+)/); if (n) total = Number(n[1]); }
    auditCounts[m[1]] = { cell, parts, total };
  }
  const auditOwed = (audit.match(/`END_TO_END\.md`, rows 1 to 104 \| (\d+) \| (\d+) \| (\d+) \|/) || []).slice(1).map(Number);
  return { page, tableRows, rowRefs, named, witnesses, pageCounts, auditCounts, auditOwed };
}

function pageRowsFor(r, pg) {
  if (r.kind !== 'field') {
    // an entry point's own binder: does the page name it with its entry point?
    return [];
  }
  const [st, f] = r.field.split('.');
  const ids = new Set();
  for (const tr of pg.tableRows) {
    if (tr.text.includes(`${st}.${f}`)) ids.add(tr.id);
    // a row that names `St.a` and then bare `b`, `c` (the page's shorthand for St.b, St.c)
    if (tr.text.includes(`${st}.`) && new RegExp('`' + f + '`').test(tr.text)) ids.add(tr.id);
    if (st === 'EngineRead') {
      const base = f.replace(/_value$/, '');
      if (new RegExp('`' + base + '`').test(tr.text) && /^R/.test(tr.id)) ids.add(tr.id);
    }
  }
  return [...ids];
}

export function diff(gen, pg) {
  const out = { rows: [], differences: [], counts: {} };
  for (const r of gen.rows) {
    const refs = pageRowsFor(r, pg);
    const named = r.kind === 'field' ? pg.named.has(r.field) || refs.length > 0 : false;
    out.rows.push({ ...r, page: refs.length ? refs.join(',') : (named ? 'named' : '-') });
  }
  // per entry point counts of Prop leaves
  const byEntry = new Map();
  for (const r of out.rows) {
    if (!byEntry.has(r.entry)) byEntry.set(r.entry, { prop: 0, onPage: 0, parts: {}, unknown: 0 });
    const b = byEntry.get(r.entry);
    if (r.cls === 'unknown') b.unknown++;
    if (r.cls !== 'prop') continue;
    b.prop++;
    const part = r.kind === 'field' ? r.field.split('.')[0] : '(own)';
    b.parts[part] = (b.parts[part] || 0) + 1;
    if (r.page !== '-') b.onPage++;
  }
  out.counts.byEntry = byEntry;
  // differences 1: code Prop leaves the page does not carry
  for (const r of out.rows) {
    if (r.cls === 'unknown') out.differences.push({ what: 'unclassified binder', entry: r.entry, binder: r.binder, at: r.at, note: r.type });
    if (r.cls === 'prop' && r.page === '-') out.differences.push({ what: 'hypothesis in the code, not on the page', entry: r.entry, binder: r.binder, at: r.at, note: r.type });
  }
  // differences 2: fields the page names that the code does not have
  const codeFields = new Set();
  for (const [, recs] of gen.idx.structures) for (const s of recs) for (const f of s.fields) codeFields.add(`${s.short}.${f.name}`);
  for (const n of [...pg.named].sort()) {
    if (!codeFields.has(n)) out.differences.push({ what: 'field named on the page, absent from the code', entry: '-', binder: n, at: 'conformance/unify/END_TO_END.md', note: '' });
  }
  // differences 3: entry points
  const codeEntries = new Set(gen.entries.map((e) => e.name));
  for (const e of [...codeEntries].sort()) if (!pg.witnesses.includes(e)) out.differences.push({ what: 'entry point in the code, not a witness on the page', entry: e, binder: '-', at: gen.entries.find((x) => x.name === e).rel, note: '' });
  // structure Prop-field counts (distinct fields), for the page's carried counts
  const fieldCount = (short) => {
    const s = (gen.idx.structures.get(short) || [])[0];
    if (!s) return null;
    return s.fields.filter((f) => (s.isProp ? 'prop' : classify(f.type, gen.idx)) === 'prop').length;
  };
  out.counts.fields = { Ruled: fieldCount('Ruled'), Measured: fieldCount('Measured'), Owed: fieldCount('Owed'), EngineRead: fieldCount('EngineRead'), Rows: fieldCount('Rows') };
  return out;
}

// ---------- output ----------

function tsv(d) {
  const head = ['entry', 'entry_at', 'binder', 'kind', 'class', 'structure_field', 'type_as_written', 'at', 'on_page'];
  const lines = [head.join('\t')];
  for (const r of d.rows) lines.push([r.entry, r.entryAt, r.binder, r.kind, r.cls, r.field, r.type.replace(/\t/g, ' '), r.at, r.page].join('\t'));
  return lines.join('\n') + '\n';
}

function md(gen, pg, d) {
  const L = [];
  L.push('# CHAIN_LEDGER: the binders of the chain entry points, generated by code (F10a)');
  L.push('');
  L.push('Generated by `node tools/ledger/ledger.mjs` from `lean/CIRISHolon/*.lean` (text only, no Lean run); rows in `CHAIN_LEDGER.tsv`.');
  L.push('A row is a binder of an entry point, a section variable it uses, or a field of a structure-typed binder. Class `prop` is a hypothesis;');
  L.push('`data`, `instance`, `structure` and `prop-structure` (a `Prop` structure, counted by its fields) are not counted.');
  L.push('');
  L.push('## Counts by entry point (hypotheses = `prop` rows)');
  L.push('');
  L.push('| entry point | at | rows | hypotheses | by part | on the page | audit (END_TO_END_AUDIT_M4.md) |');
  L.push('|---|---|---:|---:|---|---:|---|');
  for (const e of gen.entries) {
    const b = d.counts.byEntry.get(e.name) || { prop: 0, onPage: 0, parts: {} };
    const n = d.rows.filter((r) => r.entry === e.name).length;
    const parts = Object.entries(b.parts).map(([k, v]) => `${k} ${v}`).join(', ') || '0';
    const a = pg.auditCounts[e.name];
    const astr = a ? `${a.total}${a.total === b.prop ? ' (equal)' : ` (differs: code ${b.prop})`}` : 'not listed';
    L.push(`| \`${e.name}\` | \`${e.rel}:${e.line}\` | ${n} | ${b.prop} | ${parts} | ${b.onPage} | ${astr} |`);
  }
  const distinct = new Set(d.rows.filter((r) => r.cls === 'prop').map((r) => r.kind === 'field' ? r.field : `${r.entry}.${r.binder}`));
  L.push('');
  L.push(`Distinct hypotheses over all entry points (a structure field counted once however many entry points take it): **${distinct.size}**.`);
  L.push('');
  L.push('## The page\'s carried counts against the code');
  L.push('');
  L.push('| structure | `Prop` fields in the code | the page\'s count ("The count") | page fields named |');
  L.push('|---|---:|---:|---|');
  for (const k of ['Ruled', 'Measured', 'Owed', 'EngineRead', 'Rows']) {
    const namedK = [...pg.named].filter((n) => n.startsWith(k + '.')).length;
    L.push(`| \`${k}\` | ${d.counts.fields[k] ?? '-'} | ${pg.pageCounts[k] ?? 'not stated'} | ${namedK} |`);
  }
  L.push('');
  L.push(`The page's total: ${pg.pageCounts.total} named hypotheses of the theorems the chain uses (its rows 1 to 104), not binders of the entry points; the code counts binders of entry points, so the two totals measure different objects and only the carried fields can be matched one to one.`);
  if (pg.auditOwed.length) L.push(`The audit's first row reads the same 104 rows as ${pg.auditOwed[1]} carried, ${pg.auditOwed[2]} owed: "owed" there is a verdict on a row (a derivation owed), not a structure; the code's count of \`Owed\`'s \`Prop\` fields is ${d.counts.fields.Owed}.`);
  L.push('');
  L.push(`## Differences from the page (${d.differences.length})`);
  L.push('');
  L.push('| what | entry point | binder | at | type |');
  L.push('|---|---|---|---|---|');
  for (const x of d.differences) L.push(`| ${x.what} | ${x.entry === '-' ? '-' : '`' + x.entry + '`'} | \`${x.binder}\` | \`${x.at}\` | ${x.note ? '`' + x.note.replace(/\|/g, '\\|').slice(0, 140) + '`' : ''} |`);
  L.push('');
  return L.join('\n');
}

// ---------- self-test ----------

function selfTest(root, log = console.log) {
  const rel = 'lean/CIRISHolon/EndToEnd.lean';
  const raw = fs.readFileSync(path.join(root, rel), 'utf8');
  const sig = 'theorem end_to_end (r : Ruled) (m : Measured) (e : EngineRead) (o : Owed m e) :';
  if (!raw.includes(sig)) { console.error('self-test: end_to_end signature not found as expected'); return 2; }
  const planted = raw.replace(sig, 'theorem end_to_end (r : Ruled) (m : Measured) (e : EngineRead) (o : Owed m e) (hplant : (7 : ℕ) = 7) :')
    .replace('structure Owed (m : Measured) (e : EngineRead) where\n', 'structure Owed (m : Measured) (e : EngineRead) where\n  planted_field : (2 : ℕ) ≤ 3\n');
  const base = diff(generate(root), readPage(root));
  const pl = diff(generate(root, { [rel]: planted }), readPage(root));
  const has = (d, b) => d.differences.some((x) => x.binder === b && x.what === 'hypothesis in the code, not on the page');
  const a = !has(base, 'hplant') && has(pl, 'hplant');
  const b = !has(base, 'o.planted_field') && has(pl, 'o.planted_field');
  const nb = base.counts.byEntry.get('end_to_end').prop, np = pl.counts.byEntry.get('end_to_end').prop;
  log(`self-test: planted binder hplant shows as a difference: ${a}`);
  log(`self-test: planted field Owed.planted_field shows as a difference: ${b}`);
  log(`self-test: end_to_end hypotheses ${nb} -> ${np} (must be +2): ${np === nb + 2}`);
  log(`self-test: differences ${base.differences.length} -> ${pl.differences.length}`);
  return a && b && np === nb + 2 ? 0 : 1;
}

// ---------- main ----------

const isMain = process.argv[1] && url.pathToFileURL(path.resolve(process.argv[1])).href === import.meta.url;
if (isMain) {
  const args = process.argv.slice(2);
  const get = (k) => { const i = args.indexOf(k); return i >= 0 ? args[i + 1] : null; };
  const root = path.resolve(get('--root') || path.join(path.dirname(url.fileURLToPath(import.meta.url)), '..', '..'));
  if (args.includes('--self-test')) process.exit(selfTest(root));
  const gen = generate(root);
  const pg = readPage(root);
  const d = diff(gen, pg);
  const t = tsv(d), m = md(gen, pg, d);
  if (get('--tsv')) fs.writeFileSync(get('--tsv'), t); else process.stdout.write(t);
  if (get('--md')) {
    const st = [];
    const code = selfTest(root, (x) => st.push(x));
    const tail = ['## Self-test', '', 'In memory, a copy of `EndToEnd.lean` with `(hplant : (7 : ℕ) = 7)` added to `end_to_end` and `planted_field : (2 : ℕ) ≤ 3`',
      'added to `Owed`; both must show as differences (`node tools/ledger/ledger.mjs --self-test`, exit 0 iff they do):', '', '```', ...st, `exit ${code}`, '```', ''];
    const note = get('--note') ? '\n' + fs.readFileSync(get('--note'), 'utf8') : '';
    fs.writeFileSync(get('--md'), m + '\n' + tail.join('\n') + note);
  }
  const unknown = d.rows.filter((r) => r.cls === 'unknown').length;
  console.error(`entries ${gen.entries.length}, rows ${d.rows.length}, hypotheses ${d.rows.filter((r) => r.cls === 'prop').length}, unclassified ${unknown}, differences ${d.differences.length}`);
  process.exit(unknown ? 3 : 0);
}
