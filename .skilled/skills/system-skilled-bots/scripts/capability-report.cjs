#!/usr/bin/env node
'use strict';
// ───────────────────────────────────────────────────────────────────
// MODULE: Capability Report
// ───────────────────────────────────────────────────────────────────
//
// The feature catalog names each feature's test files and the playbook names
// its manual scenarios, but no output said which feature has a passing
// automated test today and which rests on a manual scenario alone. This script
// joins the catalog's "Validation And Tests" tables to a vitest JSON report and
// a cargo test log and prints one row per feature. It runs no test itself.
//
// A feature passes only when every automated test it lists passed in the
// results given. A failed test fails it. A feature that lists no automated
// test, or one whose test is absent from the results, reads as not run, never
// as a pass, so a missing result can never look like coverage.
//
// Usage:
//   node capability-report.cjs [--catalog <dir>] [--vitest <report.json>] [--cargo <test.log>] [--json]
//
// Make the inputs with `npx vitest run --reporter=json --outputFile=<report.json>` in the runtime and
// `cargo test --locked --manifest-path <crate>/Cargo.toml 2>&1 | tee <test.log>`.
// Exit 0 when no feature failed, 1 when one did, 2 when an input does not read.

const fs = require('node:fs');
const path = require('node:path');

const DEFAULT_CATALOG = path.join(__dirname, '..', 'feature-catalog');
const STATUSES = ['pass', 'fail', 'not run'];

// ───────────────────────────────────────────────────────────────────
// 1. CATALOG
// ───────────────────────────────────────────────────────────────────

/** Every feature file under the catalog, as `<group>/<name>` beside its path, sorted. */
function featureFiles(catalog) {
  const found = [];
  for (const group of fs.readdirSync(catalog, { withFileTypes: true })) {
    if (!group.isDirectory()) continue;
    for (const file of fs.readdirSync(path.join(catalog, group.name))) {
      if (file.endsWith('.md')) found.push({ feature: `${group.name}/${file.slice(0, -3)}`, file: path.join(catalog, group.name, file) });
    }
  }
  return found.sort((left, right) => left.feature.localeCompare(right.feature));
}

/** The kind of one listed test: vitest, cargo or script are automated, manual is a playbook scenario, null is neither. */
function kindOf(file, type) {
  if (type === 'Manual playbook') return 'manual';
  if (file.endsWith('.vitest.ts')) return 'vitest';
  if (file.endsWith('.rs') && file.includes('/bots-tui/tests/')) return 'cargo';
  if (type === 'Automated test') return 'script';
  return null;
}

/** The rows of a feature's "Validation And Tests" table. */
function listedTests(text) {
  const rows = [];
  let inTable = false;
  for (const line of text.split('\n')) {
    if (/^###\s+Validation And Tests/.test(line)) {
      inTable = true;
      continue;
    }
    if (inTable && (/^#{2,3}\s/.test(line) || line === '---')) break;
    if (!inTable) continue;
    const match = /^\|\s*`([^`]+)`\s*\|\s*([^|]+?)\s*\|/.exec(line);
    if (match === null) continue;
    const kind = kindOf(match[1], match[2]);
    if (kind !== null) rows.push({ file: match[1], kind });
  }
  return rows;
}

// ───────────────────────────────────────────────────────────────────
// 2. RESULTS
// ───────────────────────────────────────────────────────────────────

/** Each vitest file's status from a JSON report, by absolute path. */
function readVitest(file) {
  const report = JSON.parse(fs.readFileSync(file, 'utf8'));
  if (report === null || !Array.isArray(report.testResults)) throw new Error(`${file} holds no testResults`);
  return report.testResults.map((entry) => ({ name: String(entry.name), status: entry.status === 'passed' ? 'pass' : 'fail' }));
}

/** Each cargo test target's status from a test log, by its `tests/<name>.rs` path. */
function readCargo(file) {
  const results = new Map();
  let current = null;
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
    const running = /^\s*Running (tests\/\S+\.rs)\b/.exec(line);
    if (running !== null) {
      current = running[1];
      continue;
    }
    const result = /^test result: (ok|FAILED)\./.exec(line);
    if (result !== null && current !== null) {
      results.set(current, result[1] === 'ok' ? 'pass' : 'fail');
      current = null;
    }
  }
  return results;
}

function testStatus(test, vitest, cargo) {
  if (test.kind === 'vitest') return vitest.find((entry) => entry.name.endsWith(`/${test.file}`))?.status ?? 'not run';
  if (test.kind === 'cargo') return cargo.get(test.file.slice(test.file.indexOf('/bots-tui/') + '/bots-tui/'.length)) ?? 'not run';
  return 'not run';
}

// ───────────────────────────────────────────────────────────────────
// 3. REPORT
// ───────────────────────────────────────────────────────────────────

/** One row per feature with its verdict, its tests and its manual scenario count. */
function buildReport(input) {
  const vitest = input.vitest ?? [];
  const cargo = input.cargo ?? new Map();
  return featureFiles(input.catalog).map(({ feature, file }) => {
    const listed = listedTests(fs.readFileSync(file, 'utf8'));
    const tests = listed.filter((test) => test.kind !== 'manual').map((test) => ({ ...test, status: testStatus(test, vitest, cargo) }));
    const manual = listed.length - tests.length;
    const status = tests.some((test) => test.status === 'fail') ? 'fail' : tests.length > 0 && tests.every((test) => test.status === 'pass') ? 'pass' : 'not run';
    return { feature, status, passed: tests.filter((test) => test.status === 'pass').length, automated: tests.length, manual, tests };
  });
}

function textReport(rows) {
  const width = Math.max(...rows.map((row) => row.feature.length)) + 2;
  const lines = rows.map((row) => `${row.feature.padEnd(width)}${row.status.padEnd(9)}automated ${row.passed}/${row.automated}  manual ${row.manual}`);
  const counts = STATUSES.map((status) => `${status} ${rows.filter((row) => row.status === status).length}`);
  lines.push(`features ${rows.length}: ${counts.join(', ')}`);
  return `${lines.join('\n')}\n`;
}

function main(argv) {
  const flags = { json: false };
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (arg === '--json') flags.json = true;
    else if (arg === '--catalog' || arg === '--vitest' || arg === '--cargo') {
      flags[arg.slice(2)] = argv[index + 1];
      index += 1;
    } else {
      process.stderr.write(`capability-report: unknown argument ${arg}\n`);
      return 2;
    }
  }
  const catalog = flags.catalog ?? DEFAULT_CATALOG;
  if (!fs.existsSync(catalog) || !fs.statSync(catalog).isDirectory()) {
    process.stderr.write(`capability-report: catalog-missing: ${catalog}\n`);
    return 2;
  }
  let vitest;
  let cargo;
  try {
    if (flags.vitest !== undefined) vitest = readVitest(flags.vitest);
    if (flags.cargo !== undefined) cargo = readCargo(flags.cargo);
  } catch (error) {
    process.stderr.write(`capability-report: results-unreadable: ${error instanceof Error ? error.message : String(error)}\n`);
    return 2;
  }
  const rows = buildReport({ catalog, vitest, cargo });
  process.stdout.write(flags.json ? `${JSON.stringify({ version: 1, features: rows.map(({ passed, automated, ...row }) => row) }, null, 2)}\n` : textReport(rows));
  return rows.some((row) => row.status === 'fail') ? 1 : 0;
}

module.exports = { buildReport, listedTests, readCargo, readVitest };

if (require.main === module) process.exitCode = main(process.argv.slice(2));
