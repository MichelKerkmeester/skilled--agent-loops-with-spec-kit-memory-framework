// ───────────────────────────────────────────────────────────────────
// MODULE: Orphan With A Live Child Tests
// ───────────────────────────────────────────────────────────────────
//
// An executor child is started in a process group of its own, and the drain
// that started it owns its timeout. When that drain dies the child can keep
// working with nobody to end it. A run writes the child's pid, start token,
// group and deadline into its lease side file, and nothing runs the request
// again, or takes the bot's lease, while that group lives. Once the deadline
// the dead drain would have enforced has passed, the group is ended the way a
// timeout ends it, and the orphan is judged as before.

import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { processStartToken } from '../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js';
import { CHILD_RUNNING_REASON, RECOVERED_CLAIM_REASON } from '../lib/request-drain.js';
import { enqueueFromCheckout, readQuarantineReasons } from '../lib/request-queue.js';
import { leaseFile, leaseKey, newRunId, runBot } from '../lib/runner.js';
import { identityStatePaths } from '../lib/state-root.js';
import { drain, entries, queueOf } from './queue-support.js';
import { approveBots, botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { CommandBuilder } from '../lib/dispatch.js';
import type { RunOutcome } from '../lib/runner.js';
import type { BotWorld } from './runner-support.js';

const groups: number[] = [];
afterEach(() => {
  for (const pid of groups.splice(0)) {
    try {
      process.kill(-pid, 'SIGKILL');
    } catch {
      // Already gone.
    }
  }
  cleanupTemp();
});

function deadPid(): number {
  const child = spawnSync(process.execPath, ['-e', '']);
  if (child.pid === undefined) throw new Error('the exited child reported no pid');
  return child.pid;
}

/** A child that leads a process group of its own and works for a minute, as an executor child does. */
function liveGroup(): number {
  const child = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 60_000)'], { detached: true, stdio: 'ignore' });
  child.unref();
  if (child.pid === undefined) throw new Error('no pid');
  groups.push(child.pid);
  return child.pid;
}

function groupAlive(pgid: number): boolean {
  try {
    process.kill(-pgid, 0);
    return true;
  } catch {
    return false;
  }
}

function bot(id: string, extra: string[]): string {
  return ['---', `id: ${id}`, 'trigger: {kind: manual}', 'runtime: {kind: cli-codex}', 'isolation: shared', 'sandbox: read-only', ...extra, '---', 'Send the weekly report.', ''].join('\n');
}

/** Queue a request, leave it claimed by a dead drain, and plant the side file of its run with the given child. */
function orphanWithChild(world: BotWorld, botId: string, eventId: string, child: { pid: number; deadline: string } | null): string {
  const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: botId, source: 'webhook', eventId }, world.env);
  if (!sent.ok) throw new Error(sent.reason);
  const folders = queueOf(world);
  const name = `${sent.value.requestId}.json`;
  renameSync(join(folders.inbox, name), join(folders.claimed, name));
  const dead = deadPid();
  writeFileSync(join(folders.claimed, `${name}.owner.json`), `${JSON.stringify({ pid: dead, claimedAt: new Date(Date.now() - 60_000).toISOString() })}\n`);
  mkdirSync(identityStatePaths(world.stateRoot, IDENTITY).leases, { recursive: true });
  const side = {
    ownerPid: dead,
    acquireNonce: null,
    seed: { requestId: sent.value.requestId, runId: newRunId(), botId },
    ...(child === null ? {} : { child: { pid: child.pid, pgid: child.pid, startToken: processStartToken(child.pid), deadline: child.deadline } }),
  };
  writeFileSync(`${leaseFile(world.stateRoot, IDENTITY, leaseKey(IDENTITY, botId, null))}.run.json`, JSON.stringify(side));
  return sent.value.requestId;
}

const nothing = async (): Promise<RunOutcome> => {
  throw new Error('no run expected in this pass');
};
const later = () => new Date(Date.now() + 3_600_000).toISOString();

describe('an orphan whose child still works', () => {
  it('is not recovered while the child\'s group lives', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', ['recovery: true']));
    approveBots(world);
    const pid = liveGroup();
    const requestId = orphanWithChild(world, 'reporter', 'evt-live', { pid, deadline: later() });
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(report.value.lines).toMatchObject([{ requestId, outcome: 'deferred', reason: CHILD_RUNNING_REASON }]);
    expect(entries(queueOf(world).claimed)).toContain(`${requestId}.json`);
    expect(groupAlive(pid)).toBe(true);
  });

  it('is neither retried nor quarantined for a bot without recovery while the child lives', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', []));
    approveBots(world);
    const pid = liveGroup();
    const requestId = orphanWithChild(world, 'reporter', 'evt-plain', { pid, deadline: later() });
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(report.value.lines).toMatchObject([{ requestId, outcome: 'deferred', reason: CHILD_RUNNING_REASON }]);
    expect(readQuarantineReasons(queueOf(world))).toEqual([]);
  });

  it('ends a child past its deadline the way a timeout does, then recovers the request', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', ['recovery: true']));
    approveBots(world);
    const pid = liveGroup();
    const requestId = orphanWithChild(world, 'reporter', 'evt-late', { pid, deadline: new Date(Date.now() - 1_000).toISOString() });
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(groupAlive(pid)).toBe(false);
    expect(report.value.lines).toMatchObject([{ requestId, outcome: 'retry', reason: RECOVERED_CLAIM_REASON }]);
  }, 30_000);

  it('keeps a new run off the bot\'s lease while a dead run\'s child lives', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', []));
    approveBots(world);
    const pid = liveGroup();
    orphanWithChild(world, 'reporter', 'evt-lease', { pid, deadline: later() });
    const ran: CommandBuilder = () => ({ command: process.execPath, args: ['-e', "process.stdout.write('ran')"] });
    const outcome = await runBot(world.input('reporter', { buildCommand: ran }));
    expect(outcome).toMatchObject({ kind: 'refused', cause: 'lease-held' });
    expect(groupAlive(pid)).toBe(true);
  });

  it('records the child it spawns in the lease side file', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', bot('reporter', []));
    approveBots(world);
    const sidePath = `${leaseFile(world.stateRoot, IDENTITY, leaseKey(IDENTITY, 'reporter', null))}.run.json`;
    const seen: Array<{ pid: number; pgid: number; startToken: string | null; deadline: string }> = [];
    const watch: CommandBuilder = () => ({
      command: process.execPath,
      args: ['-e', 'setTimeout(() => process.stdout.write("done"), 1500)'],
    });
    const running = runBot(world.input('reporter', { buildCommand: watch }));
    for (let poll = 0; poll < 40 && seen.length === 0; poll += 1) {
      await new Promise((resolve) => setTimeout(resolve, 50));
      if (!existsSync(sidePath)) continue;
      const side = JSON.parse(readFileSync(sidePath, 'utf8')) as { child?: (typeof seen)[number] };
      if (side.child !== undefined) seen.push(side.child);
    }
    await running;
    expect(seen).toHaveLength(1);
    expect(seen[0]?.pgid).toBe(seen[0]?.pid);
    expect(typeof seen[0]?.startToken).toBe('string');
    expect(Date.parse(seen[0]?.deadline ?? '')).toBeGreaterThan(Date.now());
  });
});
