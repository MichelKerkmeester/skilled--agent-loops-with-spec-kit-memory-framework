#!/usr/bin/env node

// ───────────────────────────────────────────────────────────────────
// MODULE: Review Archive Retention
// ───────────────────────────────────────────────────────────────────

// Input:  --archive-root <dir> [--keep-whole N]
// Output: one JSON object on stdout naming the archives kept whole and pruned.
// Exit:   0=ok, 1=script error, 3=refused or invalid input.
//
// A restart moves the whole review packet into the archive, so a chain of
// generations keeps every lineage's pre-dispatch containment baseline and
// executor session folder forever. In the audited run those made up most of an
// 8.8 GB archive. Their evidence matters only while a generation can still be
// resumed or moved back, so the newest archives stay whole and older ones lose
// only that bulk. Reports, registries, state logs, iterations, deltas, logs and
// quarantined evidence always stay.

'use strict';

// ─────────────────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ─────────────────────────────────────────────────────────────────────────────

const fs = require('node:fs');
const path = require('node:path');

// ─────────────────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ─────────────────────────────────────────────────────────────────────────────

const MANIFEST_FILE = 'retention.json';
const EXIT_REFUSED = 3;

// Folder names, relative to a packet or lineage folder, that hold bulk with no
// evidence value once the generation is closed: pre-dispatch byte copies kept for
// a restore, and executor session state. Quarantine copies of a write outside the
// lineage are evidence, so `containment/quarantine` is never listed.
const BULK_PATHS = Object.freeze([
  path.join('containment', 'baseline'),
  'vibe-home',
  'vibe-output',
]);

// ─────────────────────────────────────────────────────────────────────────────
// 3. HELPERS
// ─────────────────────────────────────────────────────────────────────────────

class RefusalError extends Error {}

function sizeOf(target) {
  let stat;
  try {
    stat = fs.lstatSync(target);
  } catch {
    return 0;
  }
  if (stat.isSymbolicLink() || !stat.isDirectory()) return stat.size;
  let total = 0;
  for (const entry of fs.readdirSync(target)) total += sizeOf(path.join(target, entry));
  return total;
}

// Vibe writes its plugin package cache as read-only folders, and an entry cannot
// be unlinked from a folder its owner may not write to, so a recursive remove of
// such a tree stops on ENOTEMPTY. Give every real folder in the tree owner read,
// write and search permission first, before anything reads or removes it. A symlink is left as it is, so its target is never
// touched.
function makeRemovable(target) {
  let stat;
  try {
    stat = fs.lstatSync(target);
  } catch {
    return;
  }
  if (stat.isSymbolicLink() || !stat.isDirectory()) return;
  if ((stat.mode & 0o700) !== 0o700) fs.chmodSync(target, stat.mode | 0o700);
  for (const entry of fs.readdirSync(target)) makeRemovable(path.join(target, entry));
}

function isPresent(target) {
  try {
    fs.lstatSync(target);
    return true;
  } catch {
    return false;
  }
}

// A packet root and each of its lineages can carry the bulk folders.
function bulkCandidates(archiveDir) {
  const owners = [archiveDir];
  const lineagesDir = path.join(archiveDir, 'lineages');
  let lineages = [];
  try {
    lineages = fs.readdirSync(lineagesDir, { withFileTypes: true }).filter((entry) => entry.isDirectory());
  } catch {
    lineages = [];
  }
  for (const entry of lineages) owners.push(path.join(lineagesDir, entry.name));
  return owners.flatMap((owner) => BULK_PATHS.map((relative) => path.join(owner, relative)))
    .filter(isPresent);
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ─────────────────────────────────────────────────────────────────────────────

/**
 * Strip the bulk folders from every archived generation but the newest ones.
 * Archive folder names are timestamp slugs, so name order is age order. A
 * symlinked bulk folder is removed as a link; its target is never followed.
 *
 * @param {{ archiveRoot: string, keepWhole?: number }} options - Retention inputs.
 * @returns {{ kept: string[], pruned: Array<{ archive: string, removed: string[], bytesFreed: number }> }} What was kept and pruned.
 */
function applyRetention({ archiveRoot, keepWhole = 1 }) {
  if (!Number.isInteger(keepWhole) || keepWhole < 1) {
    throw new RefusalError('--keep-whole must be at least 1: a refused re-review moves the newest archive back, so it must stay whole.');
  }
  let archives;
  try {
    archives = fs.readdirSync(archiveRoot, { withFileTypes: true })
      .filter((entry) => entry.isDirectory())
      .map((entry) => entry.name)
      .sort();
  } catch (error) {
    if (error && error.code === 'ENOENT') return { kept: [], pruned: [] };
    throw error;
  }

  const kept = archives.slice(-keepWhole);
  const pruned = [];
  for (const name of archives.slice(0, Math.max(0, archives.length - keepWhole))) {
    const archiveDir = path.join(archiveRoot, name);
    const removed = [];
    let bytesFreed = 0;
    for (const target of bulkCandidates(archiveDir)) {
      makeRemovable(target);
      bytesFreed += sizeOf(target);
      fs.rmSync(target, { recursive: true, force: true });
      removed.push(path.relative(archiveDir, target).split(path.sep).join('/'));
    }
    if (removed.length === 0) continue;
    const manifestPath = path.join(archiveDir, MANIFEST_FILE);
    let earlier = null;
    try {
      earlier = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
    } catch {
      earlier = null;
    }
    const manifest = {
      version: 1,
      prunedAt: new Date().toISOString(),
      removed: [...(Array.isArray(earlier?.removed) ? earlier.removed : []), ...removed],
      bytesFreed: (Number.isFinite(earlier?.bytesFreed) ? earlier.bytesFreed : 0) + bytesFreed,
    };
    fs.writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');
    pruned.push({ archive: name, removed, bytesFreed });
  }
  return { kept, pruned };
}

function parseArgs(argv) {
  const options = {};
  for (let index = 0; index < argv.length; index += 1) {
    const flag = argv[index];
    const value = argv[index + 1];
    if (flag !== '--archive-root' && flag !== '--keep-whole') throw new RefusalError(`Unknown option: ${flag}`);
    if (value === undefined) throw new RefusalError(`${flag} needs a value`);
    index += 1;
    if (flag === '--archive-root') options.archiveRoot = path.resolve(value);
    else options.keepWhole = Number(value);
  }
  if (!options.archiveRoot) throw new RefusalError('--archive-root is required');
  return options;
}

/**
 * Run retention and print its JSON result.
 *
 * @param {string[]} argv - Arguments after the script name.
 * @returns {number} The exit code.
 */
function main(argv) {
  try {
    const result = applyRetention(parseArgs(argv));
    const bytesFreed = result.pruned.reduce((total, entry) => total + entry.bytesFreed, 0);
    process.stdout.write(JSON.stringify({ status: 'ok', ...result, bytesFreed }) + '\n');
    return 0;
  } catch (error) {
    if (error instanceof RefusalError) {
      process.stdout.write(JSON.stringify({ status: 'refused', message: error.message }) + '\n');
      return EXIT_REFUSED;
    }
    process.stderr.write(`[review-archive-retention] ERROR ${error instanceof Error ? error.message : String(error)}\n`);
    return 1;
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. EXPORTS
// ─────────────────────────────────────────────────────────────────────────────

module.exports = { BULK_PATHS, MANIFEST_FILE, applyRetention, main };

if (require.main === module) {
  process.exitCode = main(process.argv.slice(2));
}
