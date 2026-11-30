// ───────────────────────────────────────────────────────────────────
// MODULE: Skilled Loop Wrapper Tests: One Repository Root Per Loop
// ───────────────────────────────────────────────────────────────────
'use strict';

// A looped session can run the hand-over CLI of a different checkout than the one whose
// wrapper started it. Every copy reads its notes from the root the wrapper exports, so the
// wrapper pins that root, and a note that still lands elsewhere is named with a command that
// can claim it.

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const {
  OPEN_NOTE, expectedClaudeManualCommand, createSandbox, installRuntimeStub, runWrapper,
  readRecords,
} = require('./skilled-loop-wrapper-harness.cjs');

const WRAPPER_ROOT = fs.realpathSync(path.resolve(__dirname, '..', '..', '..', '..'));

test('the wrapper exports its own real checkout root when the caller set none', (t) => {
  const sandbox = createSandbox(t);
  delete sandbox.env.SESSION_HANDOVER_REPO_ROOT;
  const { recordPath } = installRuntimeStub(sandbox);

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const [record] = readRecords(recordPath);
  assert.equal(record.env.SESSION_HANDOVER_REPO_ROOT, WRAPPER_ROOT);
});

test('the wrapper keeps a repository root the caller exported', (t) => {
  const sandbox = createSandbox(t);
  const { recordPath } = installRuntimeStub(sandbox);

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const [record] = readRecords(recordPath);
  assert.equal(record.env.SESSION_HANDOVER_REPO_ROOT, sandbox.repoRoot);
});

// A wrapper started from a looped session's shell inherits that loop's root, which belongs
// to the outer wrapper's checkout and not to this one.
test('a wrapper started inside another loop pins its own root, not the inherited one', (t) => {
  const sandbox = createSandbox(t);
  sandbox.env.SKILLED_LOOP_ID = '424242';
  const { recordPath } = installRuntimeStub(sandbox);

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const [record] = readRecords(recordPath);
  assert.equal(record.env.SESSION_HANDOVER_REPO_ROOT, WRAPPER_ROOT);
});

test('a note outside the pinned root is named, with a claim command for its own root', (t) => {
  const sandbox = createSandbox(t);
  const otherRoot = path.join(sandbox.root, 'other-checkout');
  const outsideNote = path.join(
    otherRoot, '.skilled', 'skills', '.state', 'session-handover', 'handoffs', 'handoff.md',
  );
  fs.mkdirSync(path.dirname(outsideNote), { recursive: true });
  fs.writeFileSync(outsideNote, OPEN_NOTE);
  const { recordPath } = installRuntimeStub(sandbox, { markers: '1', HANDOFF_PATH: outsideNote });

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 1, result.stderr);
  assert.equal(readRecords(recordPath).length, 1);
  assert.doesNotMatch(result.stderr, /note is missing/);
  const warning = result.stderr.split('\n').find((line) => line.includes('outside'));
  assert.ok(warning, result.stderr);
  assert.ok(warning.includes(otherRoot), warning);
  assert.ok(warning.includes(sandbox.repoRoot), warning);
  assert.equal(
    result.stdout.split('\n').find((line) => line.includes('skilled-loop ')),
    `SESSION_HANDOVER_REPO_ROOT=${otherRoot} ${expectedClaudeManualCommand(outsideNote, '')}`,
  );
});

// A session shell can wander into a subfolder, and the receiver should still start at the root.
test('a relaunch from a recorded subfolder starts the receiver at the git top level', (t) => {
  const sandbox = createSandbox(t);
  for (const key of Object.keys(sandbox.env)) {
    if (key.startsWith('GIT_')) delete sandbox.env[key];
  }
  const checkout = path.join(sandbox.root, 'checkout');
  const subfolder = path.join(checkout, 'nested', 'deeper');
  fs.mkdirSync(subfolder, { recursive: true });
  execFileSync('git', ['init', '-q', checkout], { env: sandbox.env, stdio: 'pipe' });
  const { recordPath } = installRuntimeStub(sandbox, { markers: '1', RECORDED_CWD: subfolder });

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const records = readRecords(recordPath);
  assert.equal(records.length, 2);
  assert.equal(records[1].cwd, fs.realpathSync(checkout));
});

// A shell can wander into another repository vendored inside the project, and the hand-over
// still belongs to the project.
test('a relaunch from a checkout nested in the start checkout starts at the start checkout\'s top level', (t) => {
  const sandbox = createSandbox(t);
  for (const key of Object.keys(sandbox.env)) {
    if (key.startsWith('GIT_')) delete sandbox.env[key];
  }
  execFileSync('git', ['init', '-q', sandbox.repoRoot], { env: sandbox.env, stdio: 'pipe' });
  const vendored = path.join(sandbox.repoRoot, 'vendored');
  const subfolder = path.join(vendored, 'nested');
  fs.mkdirSync(subfolder, { recursive: true });
  execFileSync('git', ['init', '-q', vendored], { env: sandbox.env, stdio: 'pipe' });
  const { recordPath } = installRuntimeStub(sandbox, { markers: '1', RECORDED_CWD: subfolder });

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const records = readRecords(recordPath);
  assert.equal(records.length, 2);
  assert.equal(records[1].cwd, fs.realpathSync(sandbox.repoRoot));
});

// A project can vendor its Skilled tree in a subfolder, so the handoff root is not the
// checkout root.
test('a relaunch starts at the start checkout\'s top level even when the handoff root is a subfolder of it', (t) => {
  const sandbox = createSandbox(t);
  for (const key of Object.keys(sandbox.env)) {
    if (key.startsWith('GIT_')) delete sandbox.env[key];
  }
  execFileSync('git', ['init', '-q', sandbox.repoRoot], { env: sandbox.env, stdio: 'pipe' });
  const innerRoot = path.join(sandbox.repoRoot, 'inner-root');
  const work = path.join(innerRoot, 'work');
  fs.mkdirSync(work, { recursive: true });
  const innerNote = path.join(
    innerRoot, '.skilled', 'skills', '.state', 'session-handover', 'handoffs', 'handoff.md',
  );
  fs.mkdirSync(path.dirname(innerNote), { recursive: true });
  fs.writeFileSync(innerNote, OPEN_NOTE);
  sandbox.env.SESSION_HANDOVER_REPO_ROOT = innerRoot;
  const { recordPath } = installRuntimeStub(sandbox, {
    markers: '1', RECORDED_CWD: work, HANDOFF_PATH: innerNote,
  });

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const records = readRecords(recordPath);
  assert.equal(records.length, 2);
  assert.equal(records[1].cwd, fs.realpathSync(sandbox.repoRoot));
});

// a project can vendor a Skilled tree in a subfolder, and a session working there hands over to that tree.
test('a relaunch from a folder that holds its own Skilled tree stays in that folder', (t) => {
  const sandbox = createSandbox(t);
  for (const key of Object.keys(sandbox.env)) {
    if (key.startsWith('GIT_')) delete sandbox.env[key];
  }
  execFileSync('git', ['init', '-q', sandbox.repoRoot], { env: sandbox.env, stdio: 'pipe' });
  const vendoredTree = path.join(sandbox.repoRoot, 'vendor', 'skilled');
  fs.mkdirSync(path.join(vendoredTree, '.skilled', 'hooks'), { recursive: true });
  const { recordPath } = installRuntimeStub(sandbox, { markers: '1', RECORDED_CWD: vendoredTree });

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const records = readRecords(recordPath);
  assert.equal(records.length, 2);
  assert.equal(records[1].cwd, fs.realpathSync(vendoredTree));
});

// A session started at a Skilled root that wanders into a vendored project hands over at the root.
test('a relaunch from a vendored tree below a start folder that holds a tree starts at the start checkout\'s top level', (t) => {
  const sandbox = createSandbox(t);
  for (const key of Object.keys(sandbox.env)) {
    if (key.startsWith('GIT_')) delete sandbox.env[key];
  }
  execFileSync('git', ['init', '-q', sandbox.repoRoot], { env: sandbox.env, stdio: 'pipe' });
  fs.mkdirSync(path.join(sandbox.repoRoot, '.skilled', 'hooks'), { recursive: true });
  const vendored = path.join(sandbox.repoRoot, 'vendor', 'project');
  fs.mkdirSync(path.join(vendored, '.skilled', 'hooks'), { recursive: true });
  execFileSync('git', ['init', '-q', vendored], { env: sandbox.env, stdio: 'pipe' });
  const { recordPath } = installRuntimeStub(sandbox, { markers: '1', RECORDED_CWD: vendored });

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const records = readRecords(recordPath);
  assert.equal(records.length, 2);
  assert.equal(records[1].cwd, fs.realpathSync(sandbox.repoRoot));
});

// A session started in a vendored Skilled tree keeps handing over to that tree, not to the outer checkout.
test('a relaunch from a start folder that holds its own tree inside an outer checkout stays in that folder', (t) => {
  const sandbox = createSandbox(t);
  for (const key of Object.keys(sandbox.env)) {
    if (key.startsWith('GIT_')) delete sandbox.env[key];
  }
  execFileSync('git', ['init', '-q', sandbox.root], { env: sandbox.env, stdio: 'pipe' });
  fs.mkdirSync(path.join(sandbox.root, '.skilled', 'hooks'), { recursive: true });
  fs.mkdirSync(path.join(sandbox.repoRoot, '.skilled', 'hooks'), { recursive: true });
  const { recordPath } = installRuntimeStub(sandbox, { markers: '1', RECORDED_CWD: sandbox.repoRoot });

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const records = readRecords(recordPath);
  assert.equal(records.length, 2);
  assert.equal(records[1].cwd, fs.realpathSync(sandbox.repoRoot));
});

// A session started in a vendored Skilled tree that wanders into one of its subfolders hands over to that tree, not to the outer checkout.
test('a relaunch from a subfolder of a start folder that holds its own tree starts at that start folder', (t) => {
  const sandbox = createSandbox(t);
  for (const key of Object.keys(sandbox.env)) {
    if (key.startsWith('GIT_')) delete sandbox.env[key];
  }
  execFileSync('git', ['init', '-q', sandbox.root], { env: sandbox.env, stdio: 'pipe' });
  fs.mkdirSync(path.join(sandbox.root, '.skilled', 'hooks'), { recursive: true });
  fs.mkdirSync(path.join(sandbox.repoRoot, '.skilled', 'hooks'), { recursive: true });
  const subfolder = path.join(sandbox.repoRoot, 'repo-rules', 'nested');
  fs.mkdirSync(subfolder, { recursive: true });
  const { recordPath } = installRuntimeStub(sandbox, { markers: '1', RECORDED_CWD: subfolder });

  const result = runWrapper(sandbox, ['claude']);

  assert.equal(result.status, 0, result.stderr);
  const records = readRecords(recordPath);
  assert.equal(records.length, 2);
  assert.equal(records[1].cwd, fs.realpathSync(sandbox.repoRoot));
});
