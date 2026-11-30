#!/usr/bin/env node
// ───────────────────────────────────────────────────────────────
// COMPONENT: CHECK-DECISION-CARRIED-BY HELPER
// ───────────────────────────────────────────────────────────────
// Reads the operator-decisions table of a packet's decision-record.md and
// checks what each row's Carried by cell names: a task id, a requirement id or
// a doc path that exists. The check says nothing about whether the named task
// or doc actually carries the decision.
//
// Usage: node check-decision-carried-by-helper.mjs <packet-folder>
// Output, one record per line, tab-separated:
//   SKIP    <reason>
//   ROW     <id>    <verdict>    <referent>
//   CHECKED <count>
// A verdict is resolved, unlinked, no-referent or unresolved. For unresolved
// the referent is the first token that did not resolve; for unlinked and
// no-referent it is the cell text. Exit 0 after any of those; exit 2 on a
// usage error.

import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

// ───────────────────────────────────────────────────────────────
// 1. CONSTANTS
// ───────────────────────────────────────────────────────────────

const DECISIONS_OPEN = '<!-- ANCHOR:operator-decisions -->';
const DECISIONS_CLOSE = '<!-- /ANCHOR:operator-decisions -->';

/** The value the session-stop hook writes when no requirement carries a decision yet. */
export const UNLINKED_MARKER = 'Not linked to a requirement yet.';

const FENCE_RE = /^\s*(```|~~~)/;
const ROW_ID_RE = /^Q\d{3,}$/;
const SEPARATOR_CELL_RE = /^:?-{3,}:?$/;
const TASK_ID_RE = /(?<![\w-])T\d{3,}(?![\w-])/g;
const REQUIREMENT_ID_RE = /(?<![\w-])(REQ|SC|AC|ADR)-\d{3,}(?![\w-])/g;
// Two or more ids joined by a hyphen or slash, as in a task range or a pair of
// task ids. The id guards above reject an id beside a hyphen, so a joined word
// is split into its ids before they apply.
const ONE_ID = '(?:T\\d{3,}|(?:REQ|SC|AC|ADR)-\\d{3,})';
const JOINED_IDS_RE = new RegExp(`^${ONE_ID}(?:[-/]${ONE_ID})+$`);
const JOINED_ID_PART_RE = new RegExp(ONE_ID, 'g');
const PATH_EXTENSION_RE = /\.(md|json|jsonc|ya?ml|toml|txt|ts|tsx|js|mjs|cjs|sh|py|rs|html|css)$/i;
const TOKEN_SPLIT_RE = /[\s,;()[\]`'"<>]+/;
const PHASE_CHILD_RE = /^[0-9]{3}-[a-z0-9][a-z0-9-]*$/;
const PHASE_FOLDER_WORD_RE = /^[0-9]{3}-[a-z0-9][a-z0-9-]*\/?$/;

/** The doc each requirement prefix is defined in, and the line shapes that define it. */
const REQUIREMENT_HOMES = {
  REQ: 'spec.md',
  SC: 'spec.md',
  AC: 'acceptance-criteria.md',
  ADR: 'decision-record.md',
};

// ───────────────────────────────────────────────────────────────
// 2. TABLE READING
// ───────────────────────────────────────────────────────────────

/**
 * Cells of one Markdown table line. A backslash-escaped pipe, which the
 * decision-record writer emits for a pipe inside a value, stays in its cell.
 * @param {string} line
 * @returns {string[]}
 */
export function splitCells(line) {
  const cells = [];
  let current = '';
  for (let index = 0; index < line.length; index += 1) {
    const char = line[index];
    if (char === '\\' && line[index + 1] === '|') {
      current += '|';
      index += 1;
    } else if (char === '|') {
      cells.push(current.trim());
      current = '';
    } else {
      current += char;
    }
  }
  cells.push(current.trim());
  if (line.trim().startsWith('|')) cells.shift();
  if (line.trim().endsWith('|') && !line.trim().endsWith('\\|')) cells.pop();
  return cells;
}

/**
 * The Q rows of the operator-decisions table, with each row's Carried by cell.
 * Lines inside a fenced block are skipped. The Carried by column is found by
 * its header, so an added or reordered column still reads the right cell. A Q
 * row above that header has no cell to read, so it is skipped.
 * @param {string} text
 * @returns {{ status: 'ok', rows: Array<{ id: string, carriedBy: string }> } | { status: 'skip', reason: string }}
 */
export function readDecisionRows(text) {
  let inFence = false;
  let inAnchor = false;
  let sawAnchor = false;
  let idColumn = -1;
  let carriedColumn = -1;
  // The last Carried by header seen, kept while another table is open: the
  // decision-record writer appends a new decision after the last table line in
  // the anchor, so a decision can sit below an answer log with no header.
  let decisionTable = null;
  let otherTableWidth = -1;
  let rowsWithoutColumn = 0;
  const rows = [];
  for (const line of text.split(/\r?\n/)) {
    if (FENCE_RE.test(line)) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;
    if (line.includes(DECISIONS_OPEN)) {
      inAnchor = true;
      sawAnchor = true;
      continue;
    }
    if (line.includes(DECISIONS_CLOSE)) {
      inAnchor = false;
      continue;
    }
    if (!inAnchor || !line.trim().startsWith('|')) continue;

    const cells = splitCells(line);
    const header = cells.findIndex((cell) => cell.toLowerCase() === 'carried by');
    if (header !== -1) {
      carriedColumn = header;
      const id = cells.findIndex((cell) => cell.toLowerCase() === 'id');
      idColumn = id === -1 ? 0 : id;
      decisionTable = { carriedColumn, idColumn, width: cells.length };
      otherTableWidth = -1;
      continue;
    }
    const rowId = cells[idColumn === -1 ? 0 : idColumn] ?? '';
    if (!ROW_ID_RE.test(rowId) && cells.some((cell) => cell.toLowerCase() === 'id')) {
      // A header with an ID cell and no Carried by cell starts another table,
      // such as an answer log, whose Q rows are not decisions. A Q row whose
      // text happens to read ID is still a decision, so it is not a header.
      carriedColumn = -1;
      otherTableWidth = cells.length;
      continue;
    }
    if (cells.every((cell) => SEPARATOR_CELL_RE.test(cell))) continue;
    // Below another table, a Q row with the decision table's width and not that
    // table's is a decision appended after it. When the widths match the row
    // cannot be told apart, so it stays unread.
    const appended = carriedColumn === -1 && decisionTable !== null
      && cells.length === decisionTable.width && cells.length !== otherTableWidth;
    const table = appended ? decisionTable : { carriedColumn, idColumn };
    const id = cells[table.idColumn === -1 ? 0 : table.idColumn] ?? '';
    if (!ROW_ID_RE.test(id)) continue;
    if (table.carriedColumn === -1) {
      rowsWithoutColumn += 1;
      continue;
    }
    rows.push({ id, carriedBy: cells[table.carriedColumn] ?? '' });
  }
  if (!sawAnchor) return { status: 'skip', reason: 'decision-record.md has no operator-decisions anchor' };
  if (rows.length === 0 && rowsWithoutColumn > 0) return { status: 'skip', reason: 'the operator-decisions table has no Carried by column' };
  if (rows.length === 0) return { status: 'skip', reason: 'the operator-decisions table has no Q rows' };
  return { status: 'ok', rows };
}

// ───────────────────────────────────────────────────────────────
// 3. REFERENT CLASSIFICATION
// ───────────────────────────────────────────────────────────────

/**
 * A word that may name a file: it ends in a doc or code extension or holds a
 * slash, once a trailing `:line`, `::anchor` or `#anchor` is cut. A URL names
 * no file in the repository and is not a path here.
 * @param {string} word
 * @returns {{ bare: string, hasExtension: boolean }|null} The bare path, or null when the word is not one.
 */
function pathOf(word) {
  if (word.includes('://')) return null;
  const trimmed = word.replace(/[.,:;!?]+$/, '');
  const bare = trimmed.replace(/::.*$/, '').replace(/#.*$/, '').replace(/:\d+(-\d+)?$/, '');
  if (bare === '' || bare === '/') return null;
  const hasExtension = PATH_EXTENSION_RE.test(bare);
  if (hasExtension || bare.includes('/')) return { bare, hasExtension };
  return null;
}

function isDirectory(target) {
  try {
    return fs.statSync(target).isDirectory();
  } catch {
    return false;
  }
}

/**
 * Whether a slash word with no extension starts where a path could: its first
 * segment exists under the packet, a phase child, the repository root, or the
 * file-system root for an absolute word. Prose such as `read/write`, `N/A` or
 * `origin/main` fails this and stays prose instead of warning as a lost file.
 * @param {string} bare
 * @param {{ folder: string, repoRoot: string|null, children: string[] }} context
 * @returns {boolean}
 */
function startsLikePath(bare, context) {
  const [first] = bare.split('/').filter((segment) => segment !== '');
  if (first === undefined) return false;
  if (path.isAbsolute(bare)) return fs.existsSync(path.join(path.sep, first));
  return [context.folder, ...context.children, context.repoRoot]
    .some((base) => base !== null && fs.existsSync(path.join(base, first)));
}

/**
 * Whether a bare `NNN-slug` word names a phase folder: a direct child of the
 * packet or a sibling beside it.
 * @param {string} name
 * @param {{ folder: string }} context
 * @returns {boolean}
 */
function namesPhaseFolder(name, context) {
  return isDirectory(path.join(context.folder, name)) || isDirectory(path.join(path.dirname(context.folder), name));
}

/**
 * The referents one Carried by cell names. Paths are taken out of the text
 * before ids are read, so an id inside a path is not counted twice. A word that
 * only might be a path, a slash word with no extension or a bare `NNN-slug`,
 * counts as one only when it starts somewhere real, so prose does not warn.
 * @param {string} cell
 * @param {{ folder: string, repoRoot: string|null, children: string[] }} context
 * @returns {{ marker: boolean, tokens: Array<{ kind: 'task'|'requirement'|'path'|'folder', value: string, prefix?: string }> }}
 */
function referentsOf(cell, context) {
  if (cell.trim().toLowerCase() === UNLINKED_MARKER.toLowerCase()) return { marker: true, tokens: [] };
  const tokens = [];
  const rest = [];
  for (const word of cell.split(TOKEN_SPLIT_RE)) {
    if (word === '') continue;
    const trimmed = word.replace(/[.,:;!?]+$/, '');
    if (JOINED_IDS_RE.test(trimmed)) {
      rest.push(...trimmed.match(JOINED_ID_PART_RE));
      continue;
    }
    if (PHASE_FOLDER_WORD_RE.test(trimmed) && namesPhaseFolder(trimmed.replace(/\/$/, ''), context)) {
      tokens.push({ kind: 'folder', value: trimmed.replace(/\/$/, '') });
      continue;
    }
    const candidate = pathOf(word);
    if (candidate !== null && (candidate.hasExtension || startsLikePath(candidate.bare, context))) {
      tokens.push({ kind: 'path', value: candidate.bare });
    } else {
      rest.push(word);
    }
  }
  const prose = rest.join(' ');
  for (const match of prose.matchAll(TASK_ID_RE)) tokens.push({ kind: 'task', value: match[0] });
  for (const match of prose.matchAll(REQUIREMENT_ID_RE)) tokens.push({ kind: 'requirement', value: match[0], prefix: match[1] });
  return { marker: false, tokens };
}

// ───────────────────────────────────────────────────────────────
// 4. RESOLUTION
// ───────────────────────────────────────────────────────────────

/**
 * The repository root, found by walking up to a `.git` entry, which is a
 * directory in a checkout and a file in a linked worktree. No git call is made,
 * so a hung file-system monitor cannot stall the validator here.
 * @param {string} folder
 * @returns {string|null}
 */
function repositoryRoot(folder) {
  let current = path.resolve(folder);
  for (;;) {
    if (fs.existsSync(path.join(current, '.git'))) return current;
    const parent = path.dirname(current);
    if (parent === current) return null;
    current = parent;
  }
}

function readText(file) {
  try {
    return fs.readFileSync(file, 'utf8');
  } catch {
    return null;
  }
}

function escapeRegExp(value) {
  return value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/**
 * Whether a folder's own docs define one id: a task line in tasks.md, a table
 * row or bold list item in the requirement's home doc, or an ADR heading or
 * anchor in decision-record.md.
 * @param {string} folder
 * @param {{ kind: string, value: string, prefix?: string }} token
 * @param {Map<string, string|null>} cache
 * @returns {boolean}
 */
function definesId(folder, token, cache) {
  const docName = token.kind === 'task' ? 'tasks.md' : REQUIREMENT_HOMES[token.prefix];
  const file = path.join(folder, docName);
  if (!cache.has(file)) cache.set(file, readText(file));
  const text = cache.get(file);
  if (text === null) return false;
  const id = escapeRegExp(token.value);
  if (token.kind === 'task') return new RegExp(`^\\s*- \\[[ xXB]\\] ${id}(?![\\w-])`, 'm').test(text);
  if (token.prefix === 'ADR') {
    return new RegExp(`^#+ .*${id}(?![\\w-])`, 'm').test(text)
      || new RegExp(`ANCHOR:${escapeRegExp(token.value.toLowerCase())}(?![\\w-])`, 'i').test(text);
  }
  return new RegExp(`^\\s*\\|\\s*\\*{0,2}${id}\\*{0,2}\\s*\\|`, 'm').test(text)
    || new RegExp(`^\\s*[-*] \\*\\*${id}\\*\\*`, 'm').test(text);
}

/**
 * Direct phase children of a folder: numbered folders that hold a spec.md or
 * description.json. A folder with none is not a phase parent.
 * @param {string} folder
 * @returns {string[]}
 */
function phaseChildren(folder) {
  let entries;
  try {
    entries = fs.readdirSync(folder, { withFileTypes: true });
  } catch {
    return [];
  }
  return entries
    .filter((entry) => entry.isDirectory() && PHASE_CHILD_RE.test(entry.name))
    .map((entry) => path.join(folder, entry.name))
    .filter((child) => fs.existsSync(path.join(child, 'spec.md')) || fs.existsSync(path.join(child, 'description.json')))
    .sort();
}

/**
 * Whether one referent resolves. A path resolves against the packet folder,
 * then, in a phase parent, each direct child, then the repository root. An id
 * resolves in the packet's own docs, then in each direct child, because
 * cross-phase decisions land in the parent's record. A phase folder resolves
 * as a child or a sibling.
 * @param {{ kind: string, value: string, prefix?: string }} token
 * @param {{ folder: string, repoRoot: string|null, children: string[], cache: Map<string, string|null> }} context
 * @returns {boolean}
 */
function resolves(token, context) {
  if (token.kind === 'folder') return namesPhaseFolder(token.value, context);
  if (token.kind === 'path') {
    if (path.isAbsolute(token.value)) return fs.existsSync(token.value);
    return [context.folder, ...context.children, context.repoRoot]
      .some((base) => base !== null && fs.existsSync(path.join(base, token.value)));
  }
  if (definesId(context.folder, token, context.cache)) return true;
  return context.children.some((child) => definesId(child, token, context.cache));
}

/**
 * The verdict for one row's Carried by cell.
 * @param {string} cell
 * @param {{ folder: string, repoRoot: string|null, children: string[], cache: Map<string, string|null> }} context
 * @returns {{ verdict: 'resolved'|'unlinked'|'no-referent'|'unresolved', referent: string }}
 */
function verdictFor(cell, context) {
  const { marker, tokens } = referentsOf(cell, context);
  if (marker) return { verdict: 'unlinked', referent: cell };
  if (tokens.length === 0) return { verdict: 'no-referent', referent: cell };
  const missing = tokens.find((token) => !resolves(token, context));
  if (missing) return { verdict: 'unresolved', referent: missing.value };
  return { verdict: 'resolved', referent: tokens.map((token) => token.value).join(' ') };
}

// ───────────────────────────────────────────────────────────────
// 5. MAIN
// ───────────────────────────────────────────────────────────────

/** Keeps a free-text field on its own tab-separated column. */
function field(value) {
  return value.replace(/[\t\r\n]+/g, ' ');
}

/**
 * @param {string[]} argv
 * @returns {number}
 */
function main(argv) {
  const out = (line) => process.stdout.write(`${line}\n`);
  const err = (line) => process.stderr.write(`${line}\n`);
  const folder = argv[0];
  if (argv.length !== 1 || folder.startsWith('-') || !fs.existsSync(folder)) {
    err('usage: node check-decision-carried-by-helper.mjs <packet-folder>');
    return 2;
  }

  const text = readText(path.join(folder, 'decision-record.md'));
  if (text === null) {
    out('SKIP\tno decision-record.md');
    return 0;
  }
  const table = readDecisionRows(text);
  if (table.status === 'skip') {
    out(`SKIP\t${table.reason}`);
    return 0;
  }

  const context = {
    folder: path.resolve(folder),
    repoRoot: repositoryRoot(folder),
    children: phaseChildren(folder),
    cache: new Map(),
  };
  for (const row of table.rows) {
    const { verdict, referent } = verdictFor(row.carriedBy, context);
    out(`ROW\t${row.id}\t${verdict}\t${field(referent)}`);
  }
  out(`CHECKED\t${table.rows.length}`);
  return 0;
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url))) {
  process.exitCode = main(process.argv.slice(2));
}
