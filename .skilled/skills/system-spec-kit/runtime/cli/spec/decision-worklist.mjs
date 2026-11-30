// ───────────────────────────────────────────────────────────────────
// MODULE: Decision Worklist
// ───────────────────────────────────────────────────────────────────
// A decision record says what was decided, but a row whose Carried by cell is
// unlinked, names nothing checkable, or names something that no longer exists
// is a decision nobody can trace to work. Finding those rows by hand means
// opening every record in the tree and reading each table. This tool walks the
// tree once and lists the rows that need attention, so they can be fixed in
// one pass.
//
// The verdicts come from the helper behind the validator's DECISION_CARRIED_BY
// rule, so the list and the rule never disagree about what is open. Rows come
// unlinked first, because that marker is the clearest sign nothing carries the
// decision, then unresolved, then no-referent, each group by packet and id.
//
// Read-only: it reads decision records and prints, never writes.
//
// Usage:
//   node .skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs [<folder>]
//
// Exit codes: 0 = a report, with or without rows,
//             1 = the helper could not run, with its error on stderr,
//             2 = a rejected argument or a folder that is not a directory.
// ───────────────────────────────────────────────────────────────────

import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

// ───────────────────────────────────────────────────────────────
// 1. CONSTANTS
// ───────────────────────────────────────────────────────────────

const DECISIONS_ANCHOR = '<!-- ANCHOR:operator-decisions -->';
const RECORD_NAME = 'decision-record.md';
const SKIP_DIRECTORY = 'scratch';
const DEFAULT_FOLDER = 'specs';
const USAGE = 'usage: node decision-worklist.mjs [<folder>]';
const HELPER_MAX_BUFFER = 64 * 1024 * 1024;

/** Clearest gap first: the unlinked marker, then a missing target, then a cell naming nothing checkable. */
const VERDICT_RANK = { unlinked: 0, unresolved: 1, 'no-referent': 2 };

const NOTE = 'NOTE\tAnswers given but not yet recorded in a decision record are not in this list: '
  + 'node .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/match-decision-table.js '
  + '--scan-orphans lists them.';

// ───────────────────────────────────────────────────────────────
// 2. PATHS
// ───────────────────────────────────────────────────────────────

/** The folder this script lives in, so the helper is found beside it. */
function scriptDirectory() {
  return path.dirname(fileURLToPath(import.meta.url));
}

/** The helper that owns the verdicts, shared with the DECISION_CARRIED_BY rule. */
function helperPath() {
  return path.join(scriptDirectory(), '..', 'rules', 'check-decision-carried-by-helper.mjs');
}

/**
 * Whether a path is a directory. A missing or unreadable path is not one.
 * @param {string} folder
 * @returns {boolean}
 */
function isDirectory(folder) {
  try {
    return fs.statSync(folder).isDirectory();
  } catch {
    return false;
  }
}

/**
 * The text of a file, or null when it cannot be read.
 * @param {string} file
 * @returns {string|null}
 */
function readText(file) {
  try {
    return fs.readFileSync(file, 'utf8');
  } catch {
    return null;
  }
}

// ───────────────────────────────────────────────────────────────
// 3. RECORD DISCOVERY
// ───────────────────────────────────────────────────────────────

/**
 * Every decision record under a folder, paired with the folder that holds it.
 * The given folder counts as a packet itself, so a record sitting directly in
 * it is found. A scratch directory is skipped: its contents are working notes,
 * not recorded decisions. The packet keeps the shape it was walked with, so a
 * relative argument yields relative packet names.
 * @param {string} folder
 * @returns {{ packet: string, record: string }[]}
 */
function collectRecords(folder) {
  const records = [];
  let entries;
  try {
    entries = fs.readdirSync(folder, { withFileTypes: true });
  } catch {
    return records;
  }
  for (const entry of entries) {
    const full = path.join(folder, entry.name);
    if (entry.isDirectory()) {
      if (entry.name === SKIP_DIRECTORY) continue;
      records.push(...collectRecords(full));
    } else if (entry.isFile() && entry.name === RECORD_NAME) {
      records.push({ packet: folder, record: full });
    }
  }
  return records;
}

// ───────────────────────────────────────────────────────────────
// 4. HELPER OUTPUT
// ───────────────────────────────────────────────────────────────

/**
 * The helper's report for one packet. A helper failure is not caught: a
 * checker that cannot run must not be reported as a clean packet.
 * @param {string} packet
 * @returns {string}
 */
function runHelper(packet) {
  return execFileSync(process.execPath, [helperPath(), packet], {
    encoding: 'utf8',
    maxBuffer: HELPER_MAX_BUFFER,
  });
}

/**
 * The rows and the checked count from one helper run. SKIP lines carry no rows,
 * and a run without a CHECKED line leaves the count null so it is not summed.
 * @param {string} stdout
 * @returns {{ rows: { id: string, verdict: string, referent: string }[], checked: number|null }}
 */
function parseHelperOutput(stdout) {
  const rows = [];
  let checked = null;
  for (const line of stdout.split('\n')) {
    if (line === '') continue;
    const cells = line.split('\t');
    if (cells[0] === 'ROW' && cells.length >= 4) {
      rows.push({ id: cells[1], verdict: cells[2], referent: cells.slice(3).join('\t') });
    } else if (cells[0] === 'CHECKED' && cells.length >= 2) {
      const value = Number.parseInt(cells[1], 10);
      if (Number.isFinite(value)) checked = value;
    }
  }
  return { rows, checked };
}

// ───────────────────────────────────────────────────────────────
// 5. ORDERING
// ───────────────────────────────────────────────────────────────

/**
 * The number in a decision id, so Q059 sorts as 59 rather than as text. An id
 * that does not follow the shape sorts last instead of throwing.
 * @param {string} id
 * @returns {number}
 */
function idNumber(id) {
  const match = /^Q(\d+)$/.exec(id);
  return match ? Number.parseInt(match[1], 10) : Number.MAX_SAFE_INTEGER;
}

/**
 * Worklist order: verdict rank, then packet, then decision id.
 * @param {{ packet: string, id: string, verdict: string }} left
 * @param {{ packet: string, id: string, verdict: string }} right
 * @returns {number}
 */
function compareRows(left, right) {
  const rank = (VERDICT_RANK[left.verdict] ?? 3) - (VERDICT_RANK[right.verdict] ?? 3);
  if (rank !== 0) return rank;
  if (left.packet !== right.packet) return left.packet < right.packet ? -1 : 1;
  return idNumber(left.id) - idNumber(right.id);
}

// ───────────────────────────────────────────────────────────────
// 6. MAIN
// ───────────────────────────────────────────────────────────────

/**
 * @param {string[]} argv
 * @returns {number}
 */
function main(argv) {
  const out = (line) => process.stdout.write(`${line}\n`);
  const err = (line) => process.stderr.write(`${line}\n`);
  if (argv.length > 1 || (argv.length === 1 && argv[0].startsWith('-'))) {
    err(USAGE);
    return 2;
  }
  const folder = argv.length === 1 ? argv[0] : DEFAULT_FOLDER;
  if (!isDirectory(folder)) {
    err(USAGE);
    return 2;
  }

  const kept = [];
  const counts = { unlinked: 0, unresolved: 0, 'no-referent': 0 };
  let checkedTotal = 0;
  let checkedRecords = 0;

  for (const { packet, record } of collectRecords(folder)) {
    const text = readText(record);
    if (text === null || !text.includes(DECISIONS_ANCHOR)) continue;
    const { rows, checked } = parseHelperOutput(runHelper(packet));
    if (checked !== null) {
      checkedTotal += checked;
      checkedRecords += 1;
    }
    for (const row of rows) {
      if (row.verdict === 'resolved') continue;
      kept.push({ ...row, packet });
      if (row.verdict in counts) counts[row.verdict] += 1;
    }
  }

  kept.sort(compareRows);
  for (const row of kept) out(`ROW\t${row.verdict}\t${row.packet}\t${row.id}\t${row.referent}`);
  out(`COUNT\tunlinked\t${counts.unlinked}`);
  out(`COUNT\tunresolved\t${counts.unresolved}`);
  out(`COUNT\tno-referent\t${counts['no-referent']}`);
  out(`CHECKED\t${checkedTotal}\t${checkedRecords}`);
  out(NOTE);
  return 0;
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url))) {
  process.exitCode = main(process.argv.slice(2));
}
