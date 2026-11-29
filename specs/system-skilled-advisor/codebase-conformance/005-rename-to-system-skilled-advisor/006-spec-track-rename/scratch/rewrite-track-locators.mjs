#!/usr/bin/env node
// Rewrites the live path locators of a spec track after the track folder moved.
//
// Only fields that record where a packet lives change. Authored prose, research
// and review iterations, scratch files and logs stay as written, because they
// describe the work as it happened.
//
//   description.json   specFolder, specId, packet_id, parent_id (prefix match),
//                      parentChain entries and folderSlug equal to the old track
//   graph-metadata.json packet_id, spec_folder, parent_id, children_ids,
//                      derived.last_active_child_id, manual edge ids (prefix match);
//                      key_topics equal to the file's own old id, and the track
//                      root's "<track> track" trigger phrase
//   packet-level *.md  packet_pointer inside the leading YAML block only
//
// Dry by default; --apply writes. Prints one JSON summary line.
//
// Usage: node rewrite-track-locators.mjs --root specs/<new-track> --from <old> --to <new> [--apply]

import fs from 'node:fs';
import path from 'node:path';

const args = process.argv.slice(2);
const opt = (name) => { const i = args.indexOf(name); return i >= 0 ? args[i + 1] : undefined; };
const ROOT = opt('--root');
const OLD = opt('--from');
const NEW = opt('--to');
const APPLY = args.includes('--apply');
if (!ROOT || !OLD || !NEW) {
  process.stderr.write('usage: --root <dir> --from <old> --to <new> [--apply]\n');
  process.exit(2);
}

// Folders whose documents are records of past work, not packet documents.
const NON_PACKET_SEGMENTS = new Set(['research', 'review', 'scratch', 'iterations', 'logs', 'evidence', 'memory']);

const swap = (v) => {
  if (typeof v !== 'string') return v;
  if (v === OLD) return NEW;
  if (v.startsWith(`${OLD}/`)) return NEW + v.slice(OLD.length);
  if (v.startsWith(`specs/${OLD}/`)) return `specs/${NEW}` + v.slice(`specs/${OLD}`.length);
  return v;
};

const stats = { descriptionFiles: 0, graphFiles: 0, mdFiles: 0, mdPointerLines: 0, fieldEdits: {}, nonCanonicalJson: [] };
const bump = (k) => { stats.fieldEdits[k] = (stats.fieldEdits[k] || 0) + 1; };

function setField(obj, key, label) {
  if (!(key in obj)) return false;
  const next = swap(obj[key]);
  if (next === obj[key]) return false;
  obj[key] = next;
  bump(label);
  return true;
}

function writeJson(file, original, obj) {
  const canonical = JSON.stringify(JSON.parse(original), null, 2);
  const trailing = original.endsWith('\n') ? '\n' : '';
  if (original !== canonical + trailing) stats.nonCanonicalJson.push(file);
  if (APPLY) fs.writeFileSync(file, JSON.stringify(obj, null, 2) + trailing);
}

function rewriteDescription(file) {
  const original = fs.readFileSync(file, 'utf8');
  const obj = JSON.parse(original);
  let changed = false;
  for (const key of ['specFolder', 'specId', 'packet_id', 'parent_id']) changed = setField(obj, key, `description.${key}`) || changed;
  if (Array.isArray(obj.parentChain)) {
    obj.parentChain = obj.parentChain.map((v) => { if (v === OLD) { bump('description.parentChain[]'); changed = true; return NEW; } return v; });
  }
  if (obj.folderSlug === OLD) { obj.folderSlug = NEW; bump('description.folderSlug'); changed = true; }
  if (changed) { stats.descriptionFiles += 1; writeJson(file, original, obj); }
}

function rewriteEdges(list, label) {
  if (!Array.isArray(list)) return [list, false];
  let changed = false;
  const next = list.map((edge) => {
    if (typeof edge === 'string') { const s = swap(edge); if (s !== edge) { bump(label); changed = true; } return s; }
    if (edge && typeof edge === 'object') {
      for (const key of ['packet_id', 'spec_folder']) if (setField(edge, key, `${label}.${key}`)) changed = true;
    }
    return edge;
  });
  return [next, changed];
}

function rewriteGraph(file) {
  const original = fs.readFileSync(file, 'utf8');
  const obj = JSON.parse(original);
  const ownOldId = obj.packet_id;
  let changed = false;
  for (const key of ['packet_id', 'spec_folder', 'parent_id']) changed = setField(obj, key, `graph.${key}`) || changed;
  if (Array.isArray(obj.children_ids)) {
    obj.children_ids = obj.children_ids.map((v) => { const s = swap(v); if (s !== v) { bump('graph.children_ids[]'); changed = true; } return s; });
  }
  if (obj.manual && typeof obj.manual === 'object') {
    for (const key of ['depends_on', 'supersedes', 'related_to']) {
      const [next, c] = rewriteEdges(obj.manual[key], `graph.manual.${key}[]`);
      if (c) { obj.manual[key] = next; changed = true; }
    }
  }
  const d = obj.derived;
  if (d && typeof d === 'object') {
    changed = setField(d, 'last_active_child_id', 'graph.derived.last_active_child_id') || changed;
    if (Array.isArray(d.key_topics)) {
      d.key_topics = d.key_topics.map((t) => {
        if (t !== ownOldId || swap(t) === t) return t;
        bump('graph.derived.key_topics[own-id]');
        changed = true;
        return swap(t);
      });
    }
    if (ownOldId === OLD && Array.isArray(d.trigger_phrases)) {
      d.trigger_phrases = d.trigger_phrases.map((t) => { if (t === `${OLD} track`) { bump('graph.derived.trigger_phrases[track-name]'); changed = true; return `${NEW} track`; } return t; });
    }
  }
  if (changed) { stats.graphFiles += 1; writeJson(file, original, obj); }
}

function rewriteMarkdown(file) {
  const text = fs.readFileSync(file, 'utf8');
  const m = text.match(/^---\n([\s\S]*?)\n---\n/);
  if (!m) return;
  let lines = 0;
  const yaml = m[1].split('\n').map((line) => {
    const p = line.match(/^(\s*packet_pointer:\s*)(["']?)([^"'\n]*)(["']?)(\s*)$/);
    if (!p) return line;
    const next = swap(p[3]);
    if (next === p[3]) return line;
    lines += 1;
    return `${p[1]}${p[2]}${next}${p[4]}${p[5]}`;
  }).join('\n');
  if (lines === 0) return;
  stats.mdFiles += 1;
  stats.mdPointerLines += lines;
  if (APPLY) fs.writeFileSync(file, `---\n${yaml}\n---\n` + text.slice(m[0].length));
}

function walk(dir) {
  const entries = fs.readdirSync(dir, { withFileTypes: true });
  for (const e of entries) if (e.isDirectory() && !e.isSymbolicLink()) walk(path.join(dir, e.name));
  const hasDescription = entries.some((e) => e.isFile() && e.name === 'description.json');
  const hasGraph = entries.some((e) => e.isFile() && e.name === 'graph-metadata.json');
  if (hasDescription) rewriteDescription(path.join(dir, 'description.json'));
  if (hasGraph) rewriteGraph(path.join(dir, 'graph-metadata.json'));
  const segments = path.relative(path.dirname(ROOT), dir).split(path.sep);
  if (hasGraph && !segments.some((s) => NON_PACKET_SEGMENTS.has(s))) {
    for (const e of entries) if (e.isFile() && e.name.endsWith('.md')) rewriteMarkdown(path.join(dir, e.name));
  }
}

walk(ROOT);
process.stdout.write(JSON.stringify({ apply: APPLY, ...stats }) + '\n');
