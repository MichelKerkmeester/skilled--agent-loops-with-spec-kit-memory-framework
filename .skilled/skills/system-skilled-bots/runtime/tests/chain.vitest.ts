// ───────────────────────────────────────────────────────────────────
// MODULE: Declared Chain Tests
// ───────────────────────────────────────────────────────────────────
//
// The drain follows an approved workflow chain step by step, under its hash, its step cap and no re-entry, and a bot run still cannot reach the queue.
//

import { spawn, spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, symlinkSync, utimesSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { digestOf } from '../lib/approval.js';
import { CHAIN_STEP_CAP, chainKey, chainRunFile, planChain, readChainProgress, readWorkflowWithDigest, withChainLock } from '../lib/chain.js';
import { approveWorkflow } from '../lib/installer.js';
import { followChain } from '../lib/request-drain.js';
import { enqueueFromCheckout } from '../lib/request-queue.js';
import { buildRequest } from '../lib/request-record.js';
import { newRunId } from '../lib/runner.js';
import { readWorkflowApproval, workflowApprovalFile } from '../lib/state-root.js';
import { drain, entries, queueOf, records } from './queue-support.js';
import { botWorld, commitAll, IDENTITY, runCli, waitFor } from './runner-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { ChainContext, DrainInput } from '../lib/request-drain.js';
import type { QueuedRequest } from '../lib/request-record.js';
import type { Workflow } from '../lib/workflow.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

// ───────────────────────────────────────────────────────────────────
// 1. HELPERS
// ───────────────────────────────────────────────────────────────────

/**
 * Write one workflow file beside a world's bot folders and commit it, the way
 * a declared chain reaches an operator's checkout.
 *
 * @returns The path of the file.
 */
function writeWorkflow(world: BotWorld, id: string, text: string): string {
  const path = join(world.checkoutRoot, 'bots', `${id}.workflow.yaml`);
  writeFileSync(path, text);
  commitAll(world.checkoutRoot);
  return path;
}

/**
 * Approve the bytes one workflow file holds now, and no other workflow, so a
 * later edit of that file reads as drift.
 *
 * @returns A reader of the approval the drain is handed.
 */
function approvedOnly(id: string, path: string): (workflowId: string) => string | null {
  const digest = digestOf(readFileSync(path));
  return (workflowId: string) => (workflowId === id ? digest : null);
}

/** A runner that reports every run as completed, so only the drain's own choices move the chain. */
const completed: DrainInput['runBot'] = async () => ({ kind: 'completed', runId: newRunId(), recordPath: null, answer: null });

/** A runner that reports every run as failed on the executor's own exit. */
const failed: DrainInput['runBot'] = async () => ({ kind: 'failed', reason: 'executor-exit', class: null, runId: newRunId(), recordPath: null, recursionGuard: false });

/** Queue one plain request for the bot a chain's first step names, which is what starts a chain run. */
function queueStepOne(world: BotWorld, eventId: string): void {
  const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'webhook', eventId }, world.env);
  if (!sent.ok) throw new Error(sent.reason);
}

/** Every request in a world's watched folder that a chain queued. */
function chainRequests(world: BotWorld): QueuedRequest[] {
  const inbox = queueOf(world).inbox;
  return entries(inbox)
    .filter((name) => name.endsWith('.json'))
    .map((name) => JSON.parse(readFileSync(join(inbox, name), 'utf8')) as QueuedRequest)
    .filter((request) => request.source === 'chain');
}

/** The runtime folder the chain follower driver loads from. */
const RUNTIME = resolve(import.meta.dirname, '..');

/** The one chain follower a round starts twice. */
const RACE_DRIVER = resolve(import.meta.dirname, 'fixtures', 'chain-race-driver.cjs');

/**
 * One `withChainLock` call in its own process, so a lock wait that never ends
 * is killed by a timeout instead of hanging the suite. It prints the outcome,
 * or the code of the error the call threw, as JSON.
 */
const LOCK_PROBE = [
  "import { withChainLock } from './lib/chain.ts';",
  'const [stateRoot, identity, waitMs] = process.argv.slice(1);',
  'try {',
  "  process.stdout.write(JSON.stringify({ outcome: withChainLock(stateRoot, identity, 'pair', 'run-1', 'fallback', () => 'ran', Number(waitMs)) }));",
  '} catch (error) {',
  '  process.stdout.write(JSON.stringify({ error: error.code }));',
  '}',
].join('\n');

/** How many rounds two followers race in, each on a fresh world. */
const RACE_ROUNDS = 8;

/** The pid of every chain follower a case started that has not closed yet. */
const followers = new Set<number>();

/**
 * Start one chain follower for one step of one chain run, without waiting for it.
 *
 * @returns The child's exit code, its stdout and its stderr once it closed.
 */
function startFollower(world: BotWorld, digest: string, runId: string, stepId: string, readyFile: string, startFile: string): Promise<{ code: number | null; stdout: string; stderr: string }> {
  const args = [RACE_DRIVER, RUNTIME, world.checkoutRoot, world.stateRoot, IDENTITY, 'race', runId, stepId, digest, readyFile, startFile, String(process.pid)];
  const child = spawn(process.execPath, args, {
    cwd: world.checkoutRoot,
    env: world.env,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  const pid = child.pid;
  if (pid !== undefined) followers.add(pid);
  let stdout = '';
  let stderr = '';
  child.stdout.on('data', (chunk: Buffer) => {
    stdout += chunk.toString();
  });
  child.stderr.on('data', (chunk: Buffer) => {
    stderr += chunk.toString();
  });
  return new Promise((done) =>
    child.on('close', (code) => {
      if (pid !== undefined) followers.delete(pid);
      done({ code, stdout, stderr });
    }),
  );
}

// A case that ends or times out while its followers spin on the start file
// would leave them running, so every follower still live when a case ends is
// killed by its pid.
afterEach(() => {
  for (const pid of followers) {
    try {
      process.kill(pid, 'SIGKILL');
    } catch {
      // It closed between the end of the case and this hook.
    }
  }
  followers.clear();
});

// ───────────────────────────────────────────────────────────────────
// 2. WORKFLOW FILES
// ───────────────────────────────────────────────────────────────────

/** Two steps, the second needing the first. */
const PAIR = [
  'what: tidy the notes twice',
  'steps:',
  '  - id: one',
  '    bot: manual-ok',
  '  - id: two',
  '    bot: manual-ok',
  '    needs: [one]',
].join('\n');

/** Two steps in reverse order, so the first step of the file needs the second. */
const LATE = [
  'what: tidy the notes out of order',
  'steps:',
  '  - id: two',
  '    bot: manual-ok',
  '    needs: [one]',
  '  - id: one',
  '    bot: manual-ok',
].join('\n');

/** Three steps, the third needing both of the others. */
const JOIN = [
  'what: tidy the notes three ways',
  'steps:',
  '  - id: one',
  '    bot: manual-ok',
  '  - id: two',
  '    bot: manual-ok',
  '    needs: [one]',
  '  - id: three',
  '    bot: manual-ok',
  '    needs: [one, two]',
].join('\n');

/** One first step and eight steps that each need it, one more than a chain run may start. */
const FAN = [
  'what: tidy the notes in parallel',
  'steps:',
  '  - id: one',
  '    bot: manual-ok',
  '  - id: s2',
  '    bot: manual-ok',
  '    needs: [one]',
  '  - id: s3',
  '    bot: manual-ok',
  '    needs: [one]',
  '  - id: s4',
  '    bot: manual-ok',
  '    needs: [one]',
  '  - id: s5',
  '    bot: manual-ok',
  '    needs: [one]',
  '  - id: s6',
  '    bot: manual-ok',
  '    needs: [one]',
  '  - id: s7',
  '    bot: manual-ok',
  '    needs: [one]',
  '  - id: s8',
  '    bot: manual-ok',
  '    needs: [one]',
  '  - id: s9',
  '    bot: manual-ok',
  '    needs: [one]',
].join('\n');

/** Three steps in a line, each needing the one before. */
const LINE = (what: string) => ['what: ' + what, 'steps:', '  - id: one', '    bot: manual-ok', '  - id: two', '    bot: manual-ok', '    needs: [one]', '  - id: three', '    bot: manual-ok', '    needs: [two]'].join('\n');

/** Two branches that each fan out twice and a last step that needs both, eight steps in all. */
const RACE = [
  'what: tidy the notes on two branches',
  'steps:',
  '  - id: one', '    bot: manual-ok',
  '  - id: a', '    bot: manual-ok', '    needs: [one]',
  '  - id: b', '    bot: manual-ok', '    needs: [one]',
  '  - id: a1', '    bot: manual-ok', '    needs: [a]',
  '  - id: a2', '    bot: manual-ok', '    needs: [a]',
  '  - id: b1', '    bot: manual-ok', '    needs: [b]',
  '  - id: b2', '    bot: manual-ok', '    needs: [b]',
  '  - id: z', '    bot: manual-ok', '    needs: [a, b]',
].join('\n');

// ───────────────────────────────────────────────────────────────────
// 3. FOLLOW
// ───────────────────────────────────────────────────────────────────

describe('WF-10 follows', () => {
  it('queues step two exactly once after step one completes', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    queueStepOne(world, 'evt-1');
    const drained = await drain(world, { runBot: completed, approvedWorkflowDigest: approvedOnly('pair', path) });
    if (!drained.ok) throw new Error(drained.reason);
    const runId = drained.value.lines[0]?.runId as string;
    expect(drained.value.lines[0]?.outcome).toBe('ran');

    const firstPass = chainRequests(world);
    expect(firstPass).toHaveLength(1);
    expect(firstPass[0]).toMatchObject({ workflowId: 'manual-ok', source: 'chain', idempotencyKey: chainKey('pair', runId, 'two') });

    const second = await drain(world, { runBot: completed, approvedWorkflowDigest: approvedOnly('pair', path) });
    if (!second.ok) throw new Error(second.reason);
    expect(chainRequests(world)).toEqual([]);

    const third = await drain(world, { runBot: completed, approvedWorkflowDigest: approvedOnly('pair', path) });
    if (!third.ok) throw new Error(third.reason);
    expect(third.value.lines).toEqual([]);
  });

  it('queues step two before the finished step leaves the claimed folder', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    queueStepOne(world, 'evt-1');
    const done = queueOf(world).done;
    // The finished step cannot be moved to done, which stands in for a drain killed at that point.
    const stuck: DrainInput['runBot'] = async () => {
      chmodSync(done, 0o500);
      return { kind: 'completed', runId: newRunId(), recordPath: null, answer: null };
    };
    try {
      const drained = await drain(world, { runBot: stuck, approvedWorkflowDigest: approvedOnly('pair', path) });
      expect(drained.ok).toBe(false);
    } finally {
      chmodSync(done, 0o700);
    }
    expect(chainRequests(world)).toHaveLength(1);
  });

  it('waits for every step a step needs', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'join', JOIN);
    queueStepOne(world, 'evt-1');
    const first = await drain(world, { runBot: completed, approvedWorkflowDigest: approvedOnly('join', path) });
    if (!first.ok) throw new Error(first.reason);
    const runId = first.value.lines[0]?.runId as string;

    expect(chainRequests(world).map((request) => request.idempotencyKey)).toEqual([chainKey('join', runId, 'two')]);

    const second = await drain(world, { runBot: completed, approvedWorkflowDigest: approvedOnly('join', path) });
    if (!second.ok) throw new Error(second.reason);

    expect(chainRequests(world).map((request) => request.idempotencyKey)).toEqual([chainKey('join', runId, 'three')]);
  });

  it('keeps apart two workflows one run starts', async () => {
    const world = botWorld();
    const pa = writeWorkflow(world, 'aa', LINE('first chain'));
    const pb = writeWorkflow(world, 'bb', LINE('second chain'));
    const da = digestOf(readFileSync(pa));
    const db = digestOf(readFileSync(pb));
    const approved = (id: string) => (id === 'aa' ? da : id === 'bb' ? db : null);
    queueStepOne(world, 'evt-1');

    const first = await drain(world, { runBot: completed, approvedWorkflowDigest: approved });
    if (!first.ok) throw new Error(first.reason);
    const runId = first.value.lines[0]?.runId as string;

    const queuedKeys = () => chainRequests(world).map((request) => request.idempotencyKey).sort();
    expect(queuedKeys()).toEqual([chainKey('aa', runId, 'two'), chainKey('bb', runId, 'two')]);

    const second = await drain(world, { runBot: completed, approvedWorkflowDigest: approved });
    if (!second.ok) throw new Error(second.reason);

    expect(queuedKeys()).toEqual([chainKey('aa', runId, 'three'), chainKey('bb', runId, 'three')]);
  });
});

// ───────────────────────────────────────────────────────────────────
// 4. DRIFT
// ───────────────────────────────────────────────────────────────────

describe('WF-10 drift', () => {
  it('queues nothing when the workflow file changed after approval', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    const approvedWorkflowDigest = approvedOnly('pair', path);
    writeWorkflow(world, 'pair', PAIR.replace('tidy the notes twice', 'tidy the notes three times'));
    queueStepOne(world, 'evt-1');

    const drained = await drain(world, { runBot: completed, approvedWorkflowDigest });
    if (!drained.ok) throw new Error(drained.reason);
    const runId = drained.value.lines[0]?.runId as string;

    expect(drained.value.lines[0]?.outcome).toBe('ran');
    expect(chainRequests(world)).toEqual([]);
    expect(readChainProgress(world.stateRoot, IDENTITY, 'pair', runId)).toBeNull();
  });

  it('queues nothing when no workflow is approved', async () => {
    const world = botWorld();
    writeWorkflow(world, 'pair', PAIR);
    queueStepOne(world, 'evt-1');

    const drained = await drain(world, { runBot: completed });
    if (!drained.ok) throw new Error(drained.reason);

    expect(chainRequests(world)).toEqual([]);
  });

  it('follows an approval the store holds and stops once the file drifts', async () => {
    const approved = botWorld();
    const path = writeWorkflow(approved, 'pair', PAIR);
    const approval = approveWorkflow({ stateRoot: approved.stateRoot, identity: IDENTITY, checkoutRoot: approved.checkoutRoot, workflowId: 'pair' });
    if (!approval.ok) throw new Error(approval.reason);
    expect(approval.value.digest).toBe(digestOf(readFileSync(path)));
    queueStepOne(approved, 'evt-1');

    const drained = await drain(approved, { runBot: completed });
    if (!drained.ok) throw new Error(drained.reason);
    const runId = drained.value.lines[0]?.runId as string;

    expect(chainRequests(approved).map((request) => request.idempotencyKey)).toEqual([chainKey('pair', runId, 'two')]);

    const drifted = botWorld();
    writeWorkflow(drifted, 'pair', PAIR);
    const first = approveWorkflow({ stateRoot: drifted.stateRoot, identity: IDENTITY, checkoutRoot: drifted.checkoutRoot, workflowId: 'pair' });
    if (!first.ok) throw new Error(first.reason);
    writeWorkflow(drifted, 'pair', PAIR.replace('tidy the notes twice', 'tidy the notes three times'));
    queueStepOne(drifted, 'evt-1');

    const second = await drain(drifted, { runBot: completed });
    if (!second.ok) throw new Error(second.reason);

    expect(chainRequests(drifted)).toEqual([]);
    expect(readWorkflowApproval(drifted.stateRoot, IDENTITY, 'pair')).toBe(first.value.digest);
  });

  it('keeps the approval owner-only in its own folder and reads a tampered one as unapproved', async () => {
    const world = botWorld();
    writeWorkflow(world, 'pair', PAIR);
    const approval = approveWorkflow({ stateRoot: world.stateRoot, identity: IDENTITY, checkoutRoot: world.checkoutRoot, workflowId: 'pair' });
    if (!approval.ok) throw new Error(approval.reason);

    const file = workflowApprovalFile(world.stateRoot, IDENTITY, 'pair');
    expect(file.endsWith(join('approvals', 'workflows', 'pair.json'))).toBe(true);
    expect(statSync(file).mode & 0o777).toBe(0o600);
    expect(statSync(dirname(file)).mode & 0o777).toBe(0o700);

    const good = JSON.parse(readFileSync(file, 'utf8')) as Record<string, unknown>;
    const tampered = [
      '{"schemaVersion":1',
      JSON.stringify({ ...good, workflowId: 'other' }),
      JSON.stringify({ ...good, schemaVersion: 2 }),
      JSON.stringify({ ...good, digest: 'sha256:abc' }),
    ];
    for (const [index, text] of tampered.entries()) {
      writeFileSync(file, text);
      expect(readWorkflowApproval(world.stateRoot, IDENTITY, 'pair')).toBeNull();
      queueStepOne(world, `evt-${index}`);
      const drained = await drain(world, { runBot: completed });
      if (!drained.ok) throw new Error(drained.reason);
      expect(chainRequests(world)).toEqual([]);
    }

    expect(approveWorkflow({ stateRoot: world.stateRoot, identity: IDENTITY, checkoutRoot: world.checkoutRoot, workflowId: '../x' })).toEqual({ ok: false, reason: 'workflow-id-invalid', detail: '../x' });
  });

  it('hashes the bytes it parsed and refuses a linked workflow file', () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    const read = readWorkflowWithDigest(path);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.digest).toBe(digestOf(readFileSync(path)));
    expect(read.value.workflow.steps.map((step) => step.id)).toEqual(['one', 'two']);

    const linked = join(world.checkoutRoot, 'bots', 'linked.workflow.yaml');
    symlinkSync(path, linked);
    expect(readWorkflowWithDigest(linked)).toEqual({ ok: false, reason: 'file-invalid', detail: 'symlink' });
  });
});

// ───────────────────────────────────────────────────────────────────
// 5. BOUNDS
// ───────────────────────────────────────────────────────────────────

describe('WF-10 bounds', () => {
  it('queues nothing after a failed step', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    queueStepOne(world, 'evt-1');

    const drained = await drain(world, { runBot: failed, approvedWorkflowDigest: approvedOnly('pair', path) });
    if (!drained.ok) throw new Error(drained.reason);

    expect(chainRequests(world)).toEqual([]);
  });

  it('refuses a ninth step', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'fan', FAN);
    queueStepOne(world, 'evt-1');

    const drained = await drain(world, { runBot: completed, approvedWorkflowDigest: approvedOnly('fan', path) });
    if (!drained.ok) throw new Error(drained.reason);

    const queued = chainRequests(world);
    expect(queued).toHaveLength(7);
    expect(queued.filter((request) => request.idempotencyKey.endsWith(':s9'))).toEqual([]);

    const steps = Array.from({ length: 9 }, (_, index) => ({
      id: `n${index + 1}`,
      bot: 'manual-ok',
      precheck: null,
      needs: index === 0 ? [] : [`n${index}`],
    }));
    const linear: Workflow = { id: 'nine', what: 'tidy the notes nine times', start: null, steps };
    const plan = planChain({
      workflow: linear,
      fileDigest: 'sha256:aa',
      approvedDigest: 'sha256:aa',
      progress: { started: steps.slice(0, 8).map((step) => step.id), completed: steps.slice(0, 8).map((step) => step.id) },
    });

    expect(plan).toMatchObject({ ok: true, ready: [] });
    if (!plan.ok) throw new Error(plan.reason);
    expect(plan.capped.map((step) => step.id)).toEqual(['n9']);
    expect(CHAIN_STEP_CAP).toBe(8);
  });

  it('never queues a step twice', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    queueStepOne(world, 'evt-1');

    const drained = await drain(world, { runBot: completed, approvedWorkflowDigest: approvedOnly('pair', path) });
    if (!drained.ok) throw new Error(drained.reason);
    const runId = drained.value.lines[0]?.runId as string;
    expect(chainRequests(world)).toHaveLength(1);

    const context: ChainContext = { checkoutRoot: world.checkoutRoot, stateRoot: world.stateRoot, identity: IDENTITY, approvedDigest: approvedOnly('pair', path) };
    const built = buildRequest({ workflowId: 'manual-ok', source: 'webhook', eventId: 'evt-1', target: { identity: IDENTITY, path: world.checkoutRoot } });
    if (!built.ok) throw new Error(built.reason);

    expect(followChain(context, built.value, runId)).toEqual([]);
    expect(followChain(context, built.value, runId)).toEqual([]);
    expect(chainRequests(world)).toHaveLength(1);
  });

  it('ignores a chain request from another bot or for a step not started', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'lin', LINE('linear'));
    const approved = approvedOnly('lin', path);
    queueStepOne(world, 'evt-1');
    const drained = await drain(world, { runBot: completed, approvedWorkflowDigest: approved });
    if (!drained.ok) throw new Error(drained.reason);
    const runId = drained.value.lines[0]?.runId as string;
    expect(chainRequests(world)).toHaveLength(1);

    const context: ChainContext = { checkoutRoot: world.checkoutRoot, stateRoot: world.stateRoot, identity: IDENTITY, approvedDigest: approved };
    const target = { identity: IDENTITY, path: world.checkoutRoot };
    const otherBot = buildRequest({ workflowId: 'claude-ok', source: 'chain', key: chainKey('lin', runId, 'two'), target });
    const notStarted = buildRequest({ workflowId: 'manual-ok', source: 'chain', key: chainKey('lin', runId, 'three'), target });
    if (!otherBot.ok || !notStarted.ok) throw new Error('request refused');

    expect(followChain(context, otherBot.value, 'x')).toEqual([]);
    expect(followChain(context, notStarted.value, 'x')).toEqual([]);
    expect(chainRequests(world)).toHaveLength(1);
    expect(readChainProgress(world.stateRoot, IDENTITY, 'lin', runId)?.completed).toEqual(['one']);
  });

  it('lets two drains complete two steps of one chain run without losing either', async () => {
    for (let round = 1; round <= RACE_ROUNDS; round += 1) {
      const world = botWorld();
      const path = writeWorkflow(world, 'race', RACE);
      const digest = digestOf(readFileSync(path));
      queueStepOne(world, `evt-${round}`);
      const drained = await drain(world, { runBot: completed, approvedWorkflowDigest: approvedOnly('race', path) });
      if (!drained.ok) throw new Error(drained.reason);
      const runId = drained.value.lines[0]?.runId as string;

      const folder = tempDir('chain-race-');
      const aReady = join(folder, 'a.ready');
      const bReady = join(folder, 'b.ready');
      const start = join(folder, 'start');
      const a = startFollower(world, digest, runId, 'a', aReady, start);
      const b = startFollower(world, digest, runId, 'b', bReady, start);
      await waitFor(() => existsSync(aReady) && existsSync(bReady));
      writeFileSync(start, '');
      const [left, right] = await Promise.all([a, b]);
      expect(left.code, left.stderr).toBe(0);
      expect(right.code, right.stderr).toBe(0);

      const steps = new Set(chainRequests(world).map((request) => request.idempotencyKey.split(':')[3]).concat('one'));
      expect(steps.has('z')).toBe(true);
      expect(steps.size).toBeLessThanOrEqual(8);
      const progress = readChainProgress(world.stateRoot, IDENTITY, 'race', runId);
      expect(progress?.completed).toContain('a');
      expect(progress?.completed).toContain('b');
      // Each round deletes its own temp folders, so the file's last hook never removes eight rounds at once.
      cleanupTemp();
    }
  }, 180_000);

  it('gives up on a live holder after the wait', () => {
    const world = botWorld();
    const lock = `${chainRunFile(world.stateRoot, IDENTITY, 'pair', 'run-1')}.lock`;
    mkdirSync(dirname(lock), { recursive: true });
    writeFileSync(lock, String(process.pid));
    const past = new Date(Date.now() - 60_000);
    utimesSync(lock, past, past);

    const started = Date.now();
    const outcome = withChainLock(world.stateRoot, IDENTITY, 'pair', 'run-1', 'fallback', () => 'ran', 200);

    expect(outcome).toBe('fallback');
    expect(existsSync(lock)).toBe(true);
    expect(Date.now() - started).toBeLessThan(2000);
  });

  it('leaves a fresh lock with no pid alone', () => {
    const world = botWorld();
    const lock = `${chainRunFile(world.stateRoot, IDENTITY, 'pair', 'run-1')}.lock`;
    mkdirSync(dirname(lock), { recursive: true });
    writeFileSync(lock, '');

    expect(withChainLock(world.stateRoot, IDENTITY, 'pair', 'run-1', 'fallback', () => 'ran', 200)).toBe('fallback');
    expect(existsSync(lock)).toBe(true);
  });

  it('takes over an old lock with no pid', () => {
    const world = botWorld();
    const lock = `${chainRunFile(world.stateRoot, IDENTITY, 'pair', 'run-1')}.lock`;
    mkdirSync(dirname(lock), { recursive: true });
    writeFileSync(lock, '');
    const past = new Date(Date.now() - 60_000);
    utimesSync(lock, past, past);

    expect(withChainLock(world.stateRoot, IDENTITY, 'pair', 'run-1', 'fallback', () => 'ran', 200)).toBe('ran');
    expect(existsSync(lock)).toBe(false);
    expect(readdirSync(dirname(lock)).filter((name) => name.startsWith(`${basename(lock)}.`))).toEqual([]);
  });

  it("throws rather than spins when a dead holder's lock cannot be renamed", () => {
    const world = botWorld();
    const lock = `${chainRunFile(world.stateRoot, IDENTITY, 'pair', 'run-1')}.lock`;
    mkdirSync(dirname(lock), { recursive: true });
    const gone = spawnSync(process.execPath, ['-e', '']);
    writeFileSync(lock, String(gone.pid));
    chmodSync(dirname(lock), 0o500);
    try {
      const child = spawnSync(process.execPath, ['--import', 'tsx', '--input-type=module', '-e', LOCK_PROBE, world.stateRoot, IDENTITY, '200'], {
        cwd: RUNTIME,
        env: world.env,
        encoding: 'utf8',
        timeout: 15_000,
      });
      expect(child.signal, child.stderr).toBeNull();
      expect(JSON.parse(child.stdout)).toEqual({ error: 'EACCES' });
    } finally {
      chmodSync(dirname(lock), 0o700);
    }
    expect(existsSync(lock)).toBe(true);
  });

  it('queues nothing after a step parks on a question', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    queueStepOne(world, 'evt-1');
    const parked: DrainInput['runBot'] = async () => ({ kind: 'awaiting-decision', runId: newRunId(), recordPath: null, itemId: 'item-1' });

    const drained = await drain(world, { runBot: parked, approvedWorkflowDigest: approvedOnly('pair', path) });
    if (!drained.ok) throw new Error(drained.reason);
    const runId = drained.value.lines[0]?.runId as string;

    expect(drained.value.lines[0]?.outcome).toBe('ran');
    expect(chainRequests(world)).toEqual([]);
    expect(readChainProgress(world.stateRoot, IDENTITY, 'pair', runId)).toBeNull();
  });

  it('starts no chain from a chat message', () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    const context: ChainContext = { checkoutRoot: world.checkoutRoot, stateRoot: world.stateRoot, identity: IDENTITY, approvedDigest: approvedOnly('pair', path) };
    const chat = buildRequest({ workflowId: 'manual-ok', source: 'chat', eventId: 'm1', conversationId: 'c1', target: { identity: IDENTITY, path: world.checkoutRoot } });
    if (!chat.ok) throw new Error(chat.reason);

    expect(followChain(context, chat.value, 'run-chat')).toEqual([]);
    expect(chainRequests(world)).toEqual([]);
    expect(readChainProgress(world.stateRoot, IDENTITY, 'pair', 'run-chat')).toBeNull();
  });

  it('starts no chain when the first step needs another step', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'late', LATE);
    queueStepOne(world, 'evt-1');

    const drained = await drain(world, { runBot: completed, approvedWorkflowDigest: approvedOnly('late', path) });
    if (!drained.ok) throw new Error(drained.reason);

    expect(drained.value.lines[0]?.outcome).toBe('ran');
    expect(chainRequests(world)).toEqual([]);
  });

  it('starts no chain from a resume request', () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    const context: ChainContext = { checkoutRoot: world.checkoutRoot, stateRoot: world.stateRoot, identity: IDENTITY, approvedDigest: approvedOnly('pair', path) };
    const resume = buildRequest({ kind: 'resume', workflowId: 'manual-ok', source: 'answer', eventId: 'item-1', target: { identity: IDENTITY, path: world.checkoutRoot } });
    if (!resume.ok) throw new Error(resume.reason);

    expect(followChain(context, resume.value, newRunId())).toEqual([]);
    expect(chainRequests(world)).toEqual([]);
  });

  it('stops a chain whose progress file is torn or names another chain run or workflow', async () => {
    const foreign = [
      '{"schemaVersion":1',
      (runId: string) => JSON.stringify({ schemaVersion: 1, workflowId: 'lin', chainRunId: 'other-run', started: ['one', 'two'], completed: ['one'] }),
      (runId: string) => JSON.stringify({ schemaVersion: 1, workflowId: 'other', chainRunId: runId, started: ['one', 'two'], completed: ['one'] }),
    ];
    for (const content of foreign) {
      const world = botWorld();
      const path = writeWorkflow(world, 'lin', LINE('linear'));
      const approved = approvedOnly('lin', path);
      queueStepOne(world, 'evt-1');
      const first = await drain(world, { runBot: completed, approvedWorkflowDigest: approved });
      if (!first.ok) throw new Error(first.reason);
      const runId = first.value.lines[0]?.runId as string;
      expect(chainRequests(world).map((request) => request.idempotencyKey)).toEqual([chainKey('lin', runId, 'two')]);

      writeFileSync(chainRunFile(world.stateRoot, IDENTITY, 'lin', runId), typeof content === 'string' ? content : content(runId));
      const second = await drain(world, { runBot: completed, approvedWorkflowDigest: approved });
      if (!second.ok) throw new Error(second.reason);
      expect(second.value.lines[0]?.outcome).toBe('ran');
      expect(chainRequests(world)).toEqual([]);
    }
  });
});

// ───────────────────────────────────────────────────────────────────
// 6. BAR
// ───────────────────────────────────────────────────────────────────

describe('WF-10 bar', () => {
  it('refuses bots enqueue inside a bot run with exit 2', () => {
    const world = botWorld({ SKILLED_BOT_RUN_ID: 'x' });
    const refused = runCli(world, ['enqueue', 'manual-ok', '--source', 't', '--key', 'k']);
    const firstLine = (refused.stderr + refused.stdout).trim().split(/\r?\n/)[0] ?? '';

    expect(refused.status).toBe(2);
    expect(firstLine.startsWith('bots: child-write-refused')).toBe(true);
    expect(entries(queueOf(world).inbox)).toEqual([]);
  });

  it('refuses bots drain inside a bot run with exit 2', () => {
    const world = botWorld({ SKILLED_BOT_RUN_ID: 'x' });
    const refused = runCli(world, ['drain']);
    const firstLine = (refused.stderr + refused.stdout).trim().split(/\r?\n/)[0] ?? '';

    expect(refused.status).toBe(2);
    expect(firstLine.startsWith('bots: child-write-refused')).toBe(true);
    expect(entries(queueOf(world).inbox)).toEqual([]);
  });
});

// ───────────────────────────────────────────────────────────────────
// 7. RECORD
// ───────────────────────────────────────────────────────────────────

describe('WF-10 record', () => {
  it('records the workflow and step on a run the chain queued', async () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    const approvedWorkflowDigest = approvedOnly('pair', path);
    queueStepOne(world, 'evt-1');

    const first = await drain(world, { approvedWorkflowDigest });
    if (!first.ok) throw new Error(first.reason);
    const firstLine = first.value.lines[0];
    expect(firstLine?.outcome).toBe('ran');
    const runId = firstLine?.runId as string;
    const queued = chainRequests(world);
    expect(queued).toHaveLength(1);
    const requestId = queued[0]?.id as string;

    const second = await drain(world, { approvedWorkflowDigest });
    if (!second.ok) throw new Error(second.reason);

    const all = records(world);
    const chained = all.find((record) => record.request.requestId === requestId);
    expect(chained?.workflow).toEqual({ workflowId: 'pair', step: 'two' });
    const started = all.find((record) => record.identity.runId === runId);
    expect(started?.workflow).toBeNull();
  }, 120_000);
});
