// ───────────────────────────────────────────────────────────────────
// MODULE: Orphan Recovery Tests
// ───────────────────────────────────────────────────────────────────
//
// An orphaned claim that had started dispatching goes to quarantine, because
// running it again could repeat work. A bot that opts in with `recovery: true`
// gets such an orphan run again instead, at most twice in a day: the request
// goes back to the queue naming the interrupted run, the run's prompt says it
// is a recovery and asks it to check what already happened before it acts,
// and a kind that can name its harness session reopens the interrupted run's
// session when the harness still holds it.

import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { parseDefinition } from '../lib/definition.js';
import { sessionIdFor } from '../lib/dispatch.js';
import { ORPHANED_CLAIM_REASON, RECOVERED_CLAIM_REASON } from '../lib/request-drain.js';
import { enqueueFromCheckout, readQuarantineReasons } from '../lib/request-queue.js';
import { newRunId, runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { identityStatePaths } from '../lib/state-root.js';
import { drain, queueOf } from './queue-support.js';
import { approveBots, botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { CommandBuilder } from '../lib/dispatch.js';
import type { QueuedRequest } from '../lib/request-record.js';
import type { RunOutcome } from '../lib/runner.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

function deadPid(): number {
  const child = spawnSync(process.execPath, ['-e', '']);
  if (child.pid === undefined) throw new Error('the exited child reported no pid');
  return child.pid;
}

function bot(id: string, extra: string[], kind = 'cli-codex'): string {
  return ['---', `id: ${id}`, 'trigger: {kind: manual}', `runtime: {kind: ${kind}}`, 'isolation: shared', 'sandbox: read-only', ...extra, '---', 'Send the weekly report.', ''].join('\n');
}

/** Queue one request for a bot, leave it claimed by a dead drain, and plant the side file of a run that had started. */
function startedOrphan(world: BotWorld, botId: string, eventId: string, recovery?: { runId: string; at: string[] }): { requestId: string; runId: string } {
  const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: botId, source: 'webhook', eventId }, world.env);
  if (!sent.ok) throw new Error(sent.reason);
  const folders = queueOf(world);
  const name = `${sent.value.requestId}.json`;
  if (recovery !== undefined) {
    const path = join(folders.inbox, name);
    writeFileSync(path, JSON.stringify({ ...JSON.parse(readFileSync(path, 'utf8')), recovery }));
  }
  renameSync(join(folders.inbox, name), join(folders.claimed, name));
  writeFileSync(join(folders.claimed, `${name}.owner.json`), `${JSON.stringify({ pid: deadPid(), claimedAt: new Date(Date.now() - 60_000).toISOString() })}\n`);
  const runId = newRunId();
  const leases = identityStatePaths(world.stateRoot, IDENTITY).leases;
  mkdirSync(leases, { recursive: true });
  writeFileSync(join(leases, `${botId}.lock.run.json`), JSON.stringify({ ownerPid: deadPid(), acquireNonce: null, seed: { requestId: sent.value.requestId, runId, botId } }));
  return { requestId: sent.value.requestId, runId };
}

const nothing = async (): Promise<RunOutcome> => {
  throw new Error('no run expected in this pass');
};

function inboxRequest(world: BotWorld, requestId: string): QueuedRequest & { recovery?: { runId: string; at: string[] } } {
  return JSON.parse(readFileSync(join(queueOf(world).inbox, `${requestId}.json`), 'utf8'));
}

describe('opt-in recovery of an orphan that had started', () => {
  it('reads recovery as an opt-in boolean, off by default', () => {
    const on = parseDefinition(bot('r', ['recovery: true']));
    if (!on.ok) throw new Error(on.reason);
    expect(on.value.recovery).toBe(true);
    const off = parseDefinition(bot('r', []));
    if (!off.ok) throw new Error(off.reason);
    expect(off.value.recovery).toBe(false);
    expect(parseDefinition(bot('r', ['recovery: yes'])).ok).toBe(false);
  });

  it('sends the orphan of an opted-in bot back to the queue naming the interrupted run', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', ['recovery: true']));
    approveBots(world);
    const { requestId, runId } = startedOrphan(world, 'reporter', 'evt-1');
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(report.value.lines).toMatchObject([{ requestId, outcome: 'retry', reason: RECOVERED_CLAIM_REASON }]);
    expect(inboxRequest(world, requestId).recovery).toMatchObject({ runId, at: [expect.any(String)] });
  });

  it('recovers an orphan twice through real passes without spending attempts, and quarantines the third', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', ['recovery: true']));
    approveBots(world);
    const { requestId } = startedOrphan(world, 'reporter', 'evt-cap');
    const folders = queueOf(world);
    const name = `${requestId}.json`;
    const reclaim = () => {
      renameSync(join(folders.inbox, name), join(folders.claimed, name));
      writeFileSync(join(folders.claimed, `${name}.owner.json`), `${JSON.stringify({ pid: deadPid(), claimedAt: new Date(Date.now() - 60_000).toISOString() })}\n`);
    };
    for (let pass = 0; pass < 2; pass += 1) {
      const report = await drain(world, { runBot: nothing, clock: () => new Date() });
      if (!report.ok) throw new Error(report.reason);
      expect(report.value.lines).toMatchObject([{ requestId, outcome: 'retry', reason: RECOVERED_CLAIM_REASON }]);
      expect(inboxRequest(world, requestId).attempts).toBe(0);
      reclaim();
    }
    const third = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!third.ok) throw new Error(third.reason);
    expect(readQuarantineReasons(folders)).toMatchObject([{ requestId, reason: ORPHANED_CLAIM_REASON, detail: expect.stringContaining('recovered twice in the last day') }]);
  });

  it('names no run and reopens no session when the evidence named no run', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', ['recovery: true']));
    approveBots(world);
    const { requestId } = startedOrphan(world, 'reporter', 'evt-unread');
    writeFileSync(join(identityStatePaths(world.stateRoot, IDENTITY).leases, 'reporter.lock.run.json'), '{ not json');
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(report.value.lines).toMatchObject([{ requestId, outcome: 'retry', reason: RECOVERED_CLAIM_REASON }]);
    expect(inboxRequest(world, requestId).recovery).toMatchObject({ runId: null });
  });

  it('tells a recovery of an unknown run so, and claims no reopened session', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', ['recovery: true'], 'cli-pi'));
    approveBots(world);
    const dir = tempDir('bots-recover-');
    const promptFile = join(dir, 'prompt.txt');
    const recording: CommandBuilder = (spec) => ({
      command: process.execPath,
      args: ['-e', `require('node:fs').writeFileSync(${JSON.stringify(promptFile)}, ${JSON.stringify(spec.prompt)}); process.stdout.write('Sent.')`, '--', 'PROMPT'],
    });
    const outcome = await runBot(world.input('reporter', {
      buildCommand: recording,
      request: { kind: 'queued', requestId: 'rq-unknown', source: 'webhook', firedSlot: null, prompt: '', delivery: null, conversationId: null, eventKey: 'webhook:evt-5', recoveryOf: null },
    }));
    expect(outcome.kind).toBe('completed');
    const prompt = readFileSync(promptFile, 'utf8');
    expect(prompt).toContain('whose run id is unknown');
    expect(prompt).not.toContain('rq-unknown');
    if (outcome.runId === null) throw new Error('no run id');
    const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.request.recoveryOf).toBeNull();
    expect(read.value.record.harnessSession).toMatchObject({ resumed: false });
  });

  it('quarantines the orphan once it was recovered twice within a day', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', ['recovery: true']));
    approveBots(world);
    const recent = [new Date(Date.now() - 3_600_000).toISOString(), new Date(Date.now() - 60_000).toISOString()];
    const { requestId } = startedOrphan(world, 'reporter', 'evt-2', { runId: 'r-old', at: recent });
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(readQuarantineReasons(queueOf(world))).toMatchObject([{ requestId, reason: ORPHANED_CLAIM_REASON, detail: expect.stringContaining('recovered twice') }]);
  });

  it('still quarantines the orphan of a bot that did not opt in', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', []));
    approveBots(world);
    const { requestId } = startedOrphan(world, 'reporter', 'evt-3');
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(readQuarantineReasons(queueOf(world))).toMatchObject([{ requestId, reason: ORPHANED_CLAIM_REASON }]);
  });

  it('tells the recovery run what it is and reopens the interrupted run\'s pi session', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', ['recovery: true'], 'cli-pi'));
    approveBots(world);
    const dir = tempDir('bots-recover-');
    const argsFile = join(dir, 'args.jsonl');
    const promptFile = join(dir, 'prompt.txt');
    const recording: CommandBuilder = (spec) => ({
      command: process.execPath,
      args: ['-e', `const fs = require('node:fs'); fs.appendFileSync(${JSON.stringify(argsFile)}, JSON.stringify(process.argv.slice(1)) + '\\n'); fs.writeFileSync(${JSON.stringify(promptFile)}, ${JSON.stringify(spec.prompt)}); process.stdout.write('Sent.')`, '--', 'PROMPT'],
    });
    const interrupted = newRunId();
    const outcome = await runBot(world.input('reporter', {
      buildCommand: recording,
      request: { kind: 'queued', requestId: 'rq-recover', source: 'webhook', firedSlot: null, prompt: '', delivery: null, conversationId: null, eventKey: 'webhook:evt-4', recoveryOf: interrupted },
    }));
    expect(outcome.kind).toBe('completed');
    expect(existsSync(promptFile)).toBe(true);
    expect(readFileSync(promptFile, 'utf8')).toContain(`This run recovers run ${interrupted}`);
    const argv = readFileSync(argsFile, 'utf8').trim().split('\n').map((line) => JSON.parse(line) as string[])[0] ?? [];
    expect(argv).toContain(sessionIdFor(interrupted));
    if (outcome.runId === null) throw new Error('no run id');
    const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.request.recoveryOf).toBe(interrupted);
    expect(read.value.record.harnessSession).toMatchObject({ id: sessionIdFor(interrupted), resumed: true });
  });
});
