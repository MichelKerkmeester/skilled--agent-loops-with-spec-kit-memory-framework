// ───────────────────────────────────────────────────────────────────
// MODULE: Leftover Child Tests
// ───────────────────────────────────────────────────────────────────
//
// A run that dies can leave its executor child working in a process group of
// its own, and that child holds the bot until it ends or its deadline passes.
// The operator must be able to see it in the activity read and end it with
// `bots stop`, and a group that outlives SIGKILL is never reported as ended.

import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { processStartToken } from '../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js';
import { settleRunChild } from '../lib/run-control.js';
import { leaseFile, leaseKey, newRunId } from '../lib/runner.js';
import { identityStatePaths } from '../lib/state-root.js';
import { activityReport } from '../lib/status.js';
import { BOTS_CLI, botWorld, IDENTITY } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { BotWorld } from './runner-support.js';

const groups: number[] = [];
afterEach(() => {
  vi.restoreAllMocks();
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

/** Plant the lease and side file a run leaves when it dies with its child still working. */
function deadRunWithChild(world: BotWorld, botId: string, pid: number, deadline: string): { sidePath: string; runId: string } {
  mkdirSync(identityStatePaths(world.stateRoot, IDENTITY).leases, { recursive: true });
  const lease = leaseFile(world.stateRoot, IDENTITY, leaseKey(IDENTITY, botId, null));
  const dead = deadPid();
  const runId = newRunId();
  writeFileSync(lease, JSON.stringify({ owner_pid: dead, started_at: new Date().toISOString() }));
  const side = {
    ownerPid: dead,
    acquireNonce: null,
    seed: { identity: IDENTITY, botId, runId, requestId: null, dispatchedAt: new Date(Date.now() - 60_000).toISOString(), actor: 'ada', evidence: {} },
    child: { pid, pgid: pid, startToken: processStartToken(pid), deadline },
  };
  writeFileSync(`${lease}.run.json`, JSON.stringify(side));
  return { sidePath: `${lease}.run.json`, runId };
}

const later = () => new Date(Date.now() + 3_600_000).toISOString();

/**
 * Run the CLI without blocking this process. The planted child is this process's own, so this
 * process must keep reaping: a blocked event loop leaves the ended child a zombie that still
 * counts as a member of its group.
 */
function cliAsync(world: BotWorld, args: string[]): Promise<{ status: number | null; stdout: string; stderr: string }> {
  return new Promise((resolve) => {
    const child = spawn(process.execPath, [BOTS_CLI, ...args, '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], { cwd: world.checkoutRoot, env: world.env });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (chunk) => {
      stdout += String(chunk);
    });
    child.stderr.on('data', (chunk) => {
      stderr += String(chunk);
    });
    child.on('close', (status) => resolve({ status, stdout, stderr }));
  });
}

describe('a dead run\'s child that still works', () => {
  it('shows in the activity read as a leftover child that holds the bot', () => {
    const world = botWorld();
    const pid = liveGroup();
    const { runId } = deadRunWithChild(world, 'manual-ok', pid, later());
    const payload = activityReport({ stateRoot: world.stateRoot, now: new Date() });
    if (!payload.ok) throw new Error(payload.reason);
    const rows = payload.value.groups.find((group) => group.id === 'working')?.rows ?? [];
    expect(rows).toMatchObject([{ botId: 'manual-ok', runId, reason: 'leftover-child' }]);
    expect(rows[0]?.detail).toContain(`pid ${pid}`);
    expect(rows[0]?.detail).toContain('bots stop manual-ok');
  });

  it('is ended by bots stop, which says so', async () => {
    const world = botWorld();
    const pid = liveGroup();
    const { runId } = deadRunWithChild(world, 'manual-ok', pid, later());
    const stop = await cliAsync(world, ['stop', 'manual-ok']);
    expect(stop.status, stop.stderr).toBe(0);
    expect(stop.stdout).toContain(`bots: manual-ok leftover child pid ${pid} of run ${runId} ended`);
    expect(groupAlive(pid)).toBe(false);
  }, 30_000);

  it('is never reported ended while its group outlives SIGKILL', async () => {
    const world = botWorld();
    const pid = liveGroup();
    const { sidePath } = deadRunWithChild(world, 'manual-ok', pid, new Date(Date.now() - 1_000).toISOString());
    // A group that changed uid, or a process in uninterruptible sleep, takes no signal from here.
    const realKill = process.kill.bind(process);
    vi.spyOn(process, 'kill').mockImplementation(((target: number, signal?: string | number) => {
      if (target === -pid && (signal === 'SIGTERM' || signal === 'SIGKILL')) {
        throw Object.assign(new Error('kill EPERM'), { code: 'EPERM' });
      }
      return realKill(target, signal);
    }) as typeof process.kill);
    const settled = await settleRunChild(sidePath, new Date(), 100);
    expect(groupAlive(pid)).toBe(true);
    expect(settled.state).toBe('working');
  }, 30_000);
});
