#!/usr/bin/env node

// ───────────────────────────────────────────────────────────────────
// MODULE: Deep-Review Bounded Re-review
// ───────────────────────────────────────────────────────────────────

// Input:  a subcommand (snapshot, plan or decide) and its flags.
// Output: one JSON object on stdout; plan and decide also write a JSON file.
// Exit:   0=ok, 1=script error, 3=refused or invalid input.
//
// "Review again after each fix until clean" has no natural end: each round can
// find new P1s, many of them in the round's own records. This script turns the
// loop into numbered generations with a cap. Every review run records a tree
// snapshot at its start and a decision at its end. A re-review reads the prior
// generation's snapshot and decision, refuses past the cap or after a stall, and
// scopes itself to the files that changed since the prior snapshot plus the
// files of the prior generation's active P0 and P1 findings. The decision after
// synthesis says whether the generation is clean, should be fixed and rerun,
// stalled, hit the cap or ran no iteration. Only a decision this script wrote opens the next
// generation, so a round run outside the workflow cannot extend the chain.

'use strict';

// ─────────────────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ─────────────────────────────────────────────────────────────────────────────

const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const { countDistinctFindings, normalizeFindingPath } = require('../lib/deep-loop/finding-identity.cjs');
const { GENERATION_STOP_REASONS } = require('../lib/deep-loop/lifecycle-taxonomy.cjs');

// ─────────────────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ─────────────────────────────────────────────────────────────────────────────

const SNAPSHOT_FILE = 'rereview-snapshot.json';
const PLAN_FILE = 'rereview-plan.json';
const STATE_FILE = 'rereview-state.json';
const REGISTRY_FILE = 'deep-review-findings-registry.json';

// Three generations, the first review included. A judgment, not a measured
// value: the audited run's distinct P1 count stopped falling well before its
// third generation. Raising it takes an explicit --cap.
const DEFAULT_CAP = 3;

const OUTCOMES = Object.freeze({
  clean: 'clean',
  fixAndRerun: 'fixAndRerun',
  stalled: 'stalled',
  capReached: 'capReached',
  notRun: 'notRun',
});

const EXIT_REFUSED = 3;
const GIT_BATCH = 400;

// ─────────────────────────────────────────────────────────────────────────────
// 3. HELPERS
// ─────────────────────────────────────────────────────────────────────────────

class RefusalError extends Error {
  constructor(reason, message) {
    super(message);
    this.reason = reason;
  }
}

function refuse(reason, message) {
  return new RefusalError(reason, message);
}

function git(root, args, input) {
  const result = spawnSync('git', ['-C', root, ...args], {
    encoding: 'utf8',
    input,
    maxBuffer: 256 * 1024 * 1024,
  });
  if (result.error) throw result.error;
  return result;
}

function readJson(file) {
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch (error) {
    if (error && error.code === 'ENOENT') return null;
    throw new Error(`cannot read ${file}: ${error instanceof Error ? error.message : String(error)}`);
  }
}

function writeJson(file, value) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  const temp = `${file}.${process.pid}.tmp`;
  fs.writeFileSync(temp, JSON.stringify(value, null, 2) + '\n');
  fs.renameSync(temp, file);
}

function normalizeExcludes(root, excludes) {
  return excludes
    .map((entry) => path.relative(root, path.resolve(root, entry)).split(path.sep).join('/'))
    .filter((entry) => entry && !entry.startsWith('..'));
}

function isExcluded(relPath, excludes) {
  return excludes.some((prefix) => relPath === prefix || relPath.startsWith(prefix + '/'));
}

function isRegularFile(file) {
  try {
    return fs.lstatSync(file).isFile();
  } catch {
    return false;
  }
}

function hashFiles(root, relPaths) {
  const hashes = new Map();
  for (let start = 0; start < relPaths.length; start += GIT_BATCH) {
    const batch = relPaths.slice(start, start + GIT_BATCH);
    const result = git(root, ['hash-object', '--stdin-paths'], batch.join('\n') + '\n');
    if (result.status !== 0) throw new Error(`git hash-object failed: ${result.stderr.trim()}`);
    const lines = result.stdout.trim().split('\n');
    batch.forEach((relPath, index) => hashes.set(relPath, lines[index]));
  }
  return hashes;
}

function blobsAtHead(root, head, relPaths) {
  const blobs = new Map();
  if (!head || relPaths.length === 0) return blobs;
  for (let start = 0; start < relPaths.length; start += GIT_BATCH) {
    const batch = relPaths.slice(start, start + GIT_BATCH);
    const result = git(root, ['ls-tree', '-r', '-z', head, '--', ...batch]);
    if (result.status !== 0) throw new Error(`git ls-tree failed: ${result.stderr.trim()}`);
    for (const entry of result.stdout.split('\0')) {
      const match = entry.match(/^\d+ blob ([0-9a-f]+)\t(.+)$/s);
      if (match) blobs.set(match[2], match[1]);
    }
  }
  return blobs;
}

function parseStatusPaths(output) {
  const entries = output.split('\0');
  const paths = [];
  for (let index = 0; index < entries.length; index += 1) {
    const entry = entries[index];
    if (entry.length < 4) continue;
    const code = entry.slice(0, 2);
    paths.push(entry.slice(3));
    // A rename or copy carries its source path as the next entry.
    if (code[0] === 'R' || code[0] === 'C') {
      index += 1;
      if (entries[index]) paths.push(entries[index]);
    }
  }
  return paths;
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ─────────────────────────────────────────────────────────────────────────────

/**
 * Record the reviewed tree as its HEAD commit plus the content hash of every
 * dirty or untracked file. Files that match HEAD need no hash: HEAD names their
 * content. A deleted file is recorded with a null hash. Excluded prefixes, such
 * as the review packet and its archive, are never walked.
 *
 * @param {string} root - Repository root.
 * @param {string[]} [excludes] - Paths, absolute or root-relative, left out.
 * @returns {{ version: number, head: string | null, dirty: Record<string, string | null>, excludes: string[] }} The snapshot.
 */
function takeSnapshot(root, excludes = []) {
  const excluded = normalizeExcludes(root, excludes);
  const headResult = git(root, ['rev-parse', '--verify', '--quiet', 'HEAD']);
  const head = headResult.status === 0 ? headResult.stdout.trim() : null;

  const pathspec = ['.', ...excluded.map((prefix) => `:(exclude)${prefix}`)];
  const status = git(root, ['status', '--porcelain=v1', '-z', '--untracked-files=all', '--', ...pathspec]);
  if (status.status !== 0) throw new Error(`git status failed: ${status.stderr.trim()}`);

  const relPaths = [...new Set(parseStatusPaths(status.stdout))]
    .filter((relPath) => !isExcluded(relPath, excluded))
    .sort();
  const present = relPaths.filter((relPath) => isRegularFile(path.join(root, relPath)));
  const hashes = hashFiles(root, present);

  const dirty = {};
  for (const relPath of relPaths) dirty[relPath] = hashes.get(relPath) ?? null;
  return { version: 1, head, dirty, excludes: excluded };
}

/**
 * List the files whose content differs between two snapshots and that exist
 * now. A file's content in a snapshot is its dirty hash when it was dirty, else
 * its blob at that snapshot's HEAD. Only files that could differ are compared:
 * the commits between the two heads and either snapshot's dirty files.
 *
 * @param {string} root - Repository root.
 * @param {ReturnType<typeof takeSnapshot>} prior - The prior generation's snapshot.
 * @param {ReturnType<typeof takeSnapshot>} current - This generation's snapshot.
 * @returns {string[]} Root-relative changed paths, sorted.
 */
function changedSince(root, prior, current) {
  const excluded = [...new Set([...(prior.excludes || []), ...(current.excludes || [])])];
  const candidates = new Set([...Object.keys(prior.dirty || {}), ...Object.keys(current.dirty || {})]);
  if (prior.head && current.head && prior.head !== current.head) {
    const diff = git(root, ['diff', '--name-only', '-z', '--no-renames', prior.head, current.head]);
    if (diff.status !== 0) throw new Error(`git diff failed: ${diff.stderr.trim()}`);
    for (const relPath of diff.stdout.split('\0')) if (relPath) candidates.add(relPath);
  }

  const list = [...candidates].filter((relPath) => !isExcluded(relPath, excluded)).sort();
  const priorBlobs = blobsAtHead(root, prior.head, list.filter((relPath) => !(relPath in (prior.dirty || {}))));
  const currentBlobs = blobsAtHead(root, current.head, list.filter((relPath) => !(relPath in (current.dirty || {}))));
  const contentIn = (snapshot, blobs, relPath) => (
    relPath in (snapshot.dirty || {}) ? snapshot.dirty[relPath] : blobs.get(relPath) ?? null
  );

  return list.filter((relPath) => (
    contentIn(prior, priorBlobs, relPath) !== contentIn(current, currentBlobs, relPath)
    && isRegularFile(path.join(root, relPath))
  ));
}

function activeFindings(registry) {
  const findings = registry && Array.isArray(registry.openFindings) ? registry.openFindings : [];
  return findings.filter((finding) => finding && (finding.disposition ?? finding.status) === 'active');
}

function countRaw(findings, severity) {
  return findings.filter((finding) => finding.severity === severity).length;
}

/**
 * Plan the next generation from the prior one. Refuses when the prior did not
 * finish through this workflow, was clean, stopped on a stall without an
 * explicit override, or when the next generation would pass the cap.
 *
 * @param {{ priorDir: string, root: string, cap?: number | null, afterStall?: boolean, excludes?: string[] }} options - Plan inputs.
 * @returns {{ plan: object, snapshot: ReturnType<typeof takeSnapshot> }} The plan and this generation's snapshot.
 */
function planRereview({ priorDir, root, cap = null, afterStall = false, excludes = [] }) {
  const priorState = readJson(path.join(priorDir, STATE_FILE));
  if (!priorState) {
    throw refuse('prior_not_through_workflow', `The prior generation at ${priorDir} has no ${STATE_FILE}. Only a review that finished synthesis through /deep:review records one, so a round run by calling the fan-out runner directly cannot open a re-review.`);
  }
  const priorSnapshot = readJson(path.join(priorDir, SNAPSHOT_FILE));
  if (!priorSnapshot) {
    throw refuse('prior_snapshot_missing', `The prior generation at ${priorDir} has no ${SNAPSHOT_FILE}, so the files changed since it cannot be found.`);
  }
  if (priorState.outcome === OUTCOMES.clean) {
    throw refuse('prior_clean', 'The prior generation was clean: 0 active P0, 0 active P1 and every required gate passed. There is nothing to re-review.');
  }
  if (priorState.outcome === OUTCOMES.notRun) {
    throw refuse('prior_not_run', 'The prior generation ran no iteration, so it reviewed nothing to re-review. Rerun it with --restart instead.');
  }
  if (priorState.outcome === OUTCOMES.stalled && !afterStall) {
    throw refuse('prior_stalled', 'The prior generation stalled: its distinct active P0 and P1 count did not fall. Ask the operator before another generation, and pass --rereview-after-stall to /deep:review (--after-stall to this script) when they agree.');
  }

  const priorGeneration = Number.isInteger(priorState.rereviewGeneration) ? priorState.rereviewGeneration : 1;
  const priorCap = Number.isInteger(priorState.cap) ? priorState.cap : DEFAULT_CAP;
  const effectiveCap = Number.isInteger(cap) ? cap : priorCap;
  const generation = priorGeneration + 1;
  if (generation > effectiveCap) {
    throw refuse(GENERATION_STOP_REASONS.rereviewCapReached, `Generation ${generation} would pass the cap of ${effectiveCap}. Record the remaining findings as follow-ups, or raise the cap with an explicit --rereview-cap on /deep:review (--cap to this script).`);
  }

  const snapshot = takeSnapshot(root, excludes);
  const changedFiles = changedSince(root, priorSnapshot, snapshot);
  const priorActive = activeFindings(readJson(path.join(priorDir, REGISTRY_FILE)));
  const blocking = priorActive.filter((finding) => finding.severity === 'P0' || finding.severity === 'P1');
  const priorFindingFiles = [...new Set(blocking
    .map((finding) => normalizeFindingPath(finding.file ?? finding.filePath ?? finding.location ?? ''))
    .filter((relPath) => relPath && isRegularFile(path.join(root, relPath))))].sort();
  const excluded = normalizeExcludes(root, excludes);
  const scope = [...new Set([...changedFiles, ...priorFindingFiles])]
    .filter((relPath) => !isExcluded(relPath, excluded))
    .sort();
  if (scope.length === 0) {
    throw refuse('empty_scope', 'Nothing to re-review: no file changed since the prior generation\'s snapshot, and no file of its active P0 or P1 findings still exists. Fix the findings first, then run the re-review.');
  }

  const plan = {
    version: 1,
    generation,
    cap: effectiveCap,
    capRaised: effectiveCap !== priorCap,
    afterStall: priorState.outcome === OUTCOMES.stalled,
    priorDir,
    priorGeneration,
    priorOutcome: priorState.outcome,
    priorActiveP0: priorState.activeP0 ?? countRaw(blocking, 'P0'),
    priorActiveP1: priorState.activeP1 ?? countRaw(blocking, 'P1'),
    priorDistinctActiveP0: priorState.distinctActiveP0 ?? null,
    priorDistinctActiveP1: priorState.distinctActiveP1 ?? null,
    priorFindingIds: blocking.map((finding) => String(finding.findingId ?? finding.id ?? '')).filter(Boolean).sort(),
    changedFiles,
    priorFindingFiles,
    scope,
  };
  return { plan, snapshot };
}

/**
 * Decide a finished generation. A generation that ran no iteration reviewed
 * nothing, so it is notRun whatever its counts say. Clean needs 0 active P0,
 * 0 active P1, no failed required gate and a PASS verdict, because a zero count
 * reached with failed coverage is not clean. Past that, the last allowed
 * generation stops at the cap with its findings kept as follow-ups, and a
 * generation whose distinct P0 plus P1 count did not fall from the prior one
 * stalls.
 *
 * @param {{ registry: object | null, verdict: string, failedGateIds: string[], plan?: object | null, cap?: number | null, iterations?: number | null }} options - Decision inputs.
 * @returns {object} The decision record written as the generation's state.
 */
function decideGeneration({ registry, verdict, failedGateIds = [], plan = null, cap = null, iterations = null }) {
  const active = activeFindings(registry);
  const distinct = countDistinctFindings(active);
  const activeP0 = countRaw(active, 'P0');
  const activeP1 = countRaw(active, 'P1');
  const generation = plan && Number.isInteger(plan.generation) ? plan.generation : 1;
  const effectiveCap = plan && Number.isInteger(plan.cap) ? plan.cap : (Number.isInteger(cap) ? cap : DEFAULT_CAP);

  const clean = activeP0 === 0 && activeP1 === 0 && failedGateIds.length === 0 && verdict === 'PASS';
  const priorDistinct = plan && Number.isInteger(plan.priorDistinctActiveP0) && Number.isInteger(plan.priorDistinctActiveP1)
    ? plan.priorDistinctActiveP0 + plan.priorDistinctActiveP1
    : null;
  const nowDistinct = distinct.P0 + distinct.P1;

  let outcome = OUTCOMES.fixAndRerun;
  let stopReason = null;
  if (iterations === 0) {
    outcome = OUTCOMES.notRun;
  } else if (clean) {
    outcome = OUTCOMES.clean;
  } else if (generation >= effectiveCap) {
    outcome = OUTCOMES.capReached;
    stopReason = GENERATION_STOP_REASONS.rereviewCapReached;
  } else if (priorDistinct !== null && nowDistinct >= priorDistinct) {
    outcome = OUTCOMES.stalled;
    stopReason = GENERATION_STOP_REASONS.rereviewStalled;
  }

  const followUps = outcome === OUTCOMES.capReached || outcome === OUTCOMES.stalled
    ? distinct.identities
      .filter((identity) => identity.severity === 'P0' || identity.severity === 'P1')
      .map(({ identityKey, severity, file, findingIds }) => ({ identityKey, severity, file, findingIds }))
    : [];

  return {
    version: 1,
    rereviewGeneration: generation,
    cap: effectiveCap,
    outcome,
    stopReason,
    verdict,
    failedRequiredGateIds: [...failedGateIds],
    activeP0,
    activeP1,
    distinctActiveP0: distinct.P0,
    distinctActiveP1: distinct.P1,
    priorDistinctActiveP0P1: priorDistinct,
    followUps,
  };
}

/**
 * Render the decision as a report section a reader can act on.
 *
 * @param {object} decision - The record decideGeneration returned.
 * @returns {string} Markdown for the end of review-report.md.
 */
function renderDecisionSection(decision) {
  const next = {
    clean: 'The review is clean. No further generation is needed.',
    fixAndRerun: `Fix the active P0 and P1 findings, then run \`/deep:review --rereview\` to open generation ${decision.rereviewGeneration + 1} of ${decision.cap}.`,
    stalled: 'The distinct active P0 and P1 count did not fall. Stop and ask the operator before another generation. A further generation needs `--rereview-after-stall`.',
    capReached: 'This was the last generation the cap allows. The findings below are follow-ups. This review does not pass.',
    notRun: 'No iteration ran, so this generation reviewed nothing. Rerun it with `--restart`.',
  }[decision.outcome];
  const lines = [
    '',
    '## Re-review Decision',
    '',
    `- Generation: ${decision.rereviewGeneration} of ${decision.cap}`,
    `- Outcome: ${decision.outcome}${decision.stopReason ? ` (stop reason \`${decision.stopReason}\`)` : ''}`,
    `- Active P0/P1: ${decision.activeP0}/${decision.activeP1}, distinct ${decision.distinctActiveP0}/${decision.distinctActiveP1}`,
    `- Next: ${next}`,
  ];
  if (decision.followUps.length > 0) {
    lines.push('', '### Follow-ups', '');
    for (const item of decision.followUps) {
      lines.push(`- ${item.severity} \`${item.file || '(no file)'}\`: ${item.findingIds.join(', ') || item.identityKey}`);
    }
  }
  return lines.join('\n') + '\n';
}

function parseArgs(argv) {
  const [command, ...rest] = argv;
  const options = { command, excludes: [] };
  const valued = new Set(['--root', '--out', '--prior', '--snapshot-out', '--cap', '--packet', '--verdict', '--failed-gates', '--plan', '--report', '--exclude', '--iterations']);
  for (let index = 0; index < rest.length; index += 1) {
    const flag = rest[index];
    if (flag === '--after-stall') {
      options.afterStall = true;
      continue;
    }
    if (!valued.has(flag)) throw refuse('invalid_input', `Unknown option: ${flag}`);
    const value = rest[index + 1];
    if (value === undefined) throw refuse('invalid_input', `${flag} needs a value`);
    index += 1;
    if (flag === '--exclude') options.excludes.push(value);
    else options[flag.slice(2).replace(/-([a-z])/g, (_, letter) => letter.toUpperCase())] = value;
  }
  if (options.cap !== undefined) {
    const cap = Number(options.cap);
    if (!Number.isInteger(cap) || cap < 1) throw refuse('invalid_input', `--cap must be a positive integer, got ${options.cap}`);
    options.cap = cap;
  }
  if (options.iterations !== undefined) {
    const iterations = Number(options.iterations);
    if (!Number.isInteger(iterations) || iterations < 0) throw refuse('invalid_input', `--iterations must be a non-negative integer, got ${options.iterations}`);
    options.iterations = iterations;
  }
  return options;
}

function requireOption(options, name) {
  if (!options[name]) throw refuse('invalid_input', `--${name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`)} is required for ${options.command}`);
  return options[name];
}

/**
 * Run one subcommand and print its JSON result.
 *
 * @param {string[]} argv - Arguments after the script name.
 * @returns {number} The exit code.
 */
function main(argv) {
  try {
    const options = parseArgs(argv);
    if (options.command === 'snapshot') {
      const root = path.resolve(requireOption(options, 'root'));
      const out = requireOption(options, 'out');
      const snapshot = takeSnapshot(root, options.excludes);
      writeJson(out, snapshot);
      process.stdout.write(JSON.stringify({ status: 'ok', snapshot: out, head: snapshot.head, dirtyFiles: Object.keys(snapshot.dirty).length }) + '\n');
      return 0;
    }
    if (options.command === 'plan') {
      const root = path.resolve(requireOption(options, 'root'));
      const { plan, snapshot } = planRereview({
        priorDir: path.resolve(requireOption(options, 'prior')),
        root,
        cap: options.cap ?? null,
        afterStall: options.afterStall === true,
        excludes: options.excludes,
      });
      writeJson(requireOption(options, 'snapshotOut'), snapshot);
      writeJson(requireOption(options, 'out'), plan);
      process.stdout.write(JSON.stringify({ status: 'ok', generation: plan.generation, cap: plan.cap, scope_count: plan.scope.length, changed_count: plan.changedFiles.length, prior_finding_file_count: plan.priorFindingFiles.length }) + '\n');
      return 0;
    }
    if (options.command === 'decide') {
      const packet = path.resolve(requireOption(options, 'packet'));
      let failedGateIds = [];
      if (options.failedGates) {
        try {
          failedGateIds = JSON.parse(options.failedGates);
        } catch {
          throw refuse('invalid_input', '--failed-gates must be a JSON array');
        }
        if (!Array.isArray(failedGateIds)) throw refuse('invalid_input', '--failed-gates must be a JSON array');
      }
      const decision = decideGeneration({
        registry: readJson(path.join(packet, REGISTRY_FILE)),
        verdict: requireOption(options, 'verdict'),
        failedGateIds,
        plan: options.plan ? readJson(path.resolve(options.plan)) : readJson(path.join(packet, PLAN_FILE)),
        cap: options.cap ?? null,
        iterations: options.iterations ?? null,
      });
      writeJson(options.out ? path.resolve(options.out) : path.join(packet, STATE_FILE), decision);
      if (options.report) fs.appendFileSync(path.resolve(options.report), renderDecisionSection(decision));
      process.stdout.write(JSON.stringify({ status: 'ok', outcome: decision.outcome, stop_reason: decision.stopReason, generation: decision.rereviewGeneration, cap: decision.cap, distinct_active_p0: decision.distinctActiveP0, distinct_active_p1: decision.distinctActiveP1, follow_up_count: decision.followUps.length }) + '\n');
      return 0;
    }
    throw refuse('invalid_input', `Unknown command: ${options.command ?? '(none)'}. Use snapshot, plan or decide.`);
  } catch (error) {
    if (error instanceof RefusalError) {
      process.stdout.write(JSON.stringify({ status: 'refused', reason: error.reason, message: error.message }) + '\n');
      return EXIT_REFUSED;
    }
    process.stderr.write(`[rereview] ERROR ${error instanceof Error ? error.message : String(error)}\n`);
    return 1;
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. EXPORTS
// ─────────────────────────────────────────────────────────────────────────────

module.exports = {
  DEFAULT_CAP,
  OUTCOMES,
  SNAPSHOT_FILE,
  PLAN_FILE,
  STATE_FILE,
  takeSnapshot,
  changedSince,
  planRereview,
  decideGeneration,
  renderDecisionSection,
  main,
};

if (require.main === module) {
  process.exitCode = main(process.argv.slice(2));
}
