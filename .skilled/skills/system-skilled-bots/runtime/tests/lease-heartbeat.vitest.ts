// ───────────────────────────────────────────────────────────────────
// MODULE: Lease Heartbeat And Reused Owner Tests
// ───────────────────────────────────────────────────────────────────
//
// A run's lease is short, so the run must refresh it while its executor
// works, or a long run would lose its lease to the next run of the same bot.
// And a reclaimed lease closes the killed run's record only once its owner is
// proved gone, which after a reboot means a live pid that started at another
// time than the one the lease recorded.

import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { identityStatePaths } from '../lib/state-root.js';
import { approveBots, botWorld, IDENTITY, startCli, stubReceipt, waitFor } from './runner-support.js';
import { cleanupTemp } from './support.js';

const strays: number[] = [];

afterEach(() => {
  for (const pid of strays.splice(0)) {
    try {
      process.kill(pid, 'SIGKILL');
    } catch {
      // Already gone.
    }
  }
  cleanupTemp();
});

function leaseLock(leases: string): string | null {
  if (!existsSync(leases)) return null;
  const name = readdirSync(leases).find((entry) => entry.endsWith('.lock'));
  return name === undefined ? null : join(leases, name);
}

describe('run lease heartbeat', () => {
  it('moves the lease heartbeat forward while the executor works', async () => {
    const world = botWorld();
    approveBots(world);
    const leases = identityStatePaths(world.stateRoot, IDENTITY).leases;
    const running = runBot({
      ...world.input('slow', { buildCommand: () => ({ command: '/bin/sh', args: ['-c', 'sleep 3'] }) }),
      leaseHeartbeatMs: 200,
    });
    const seen = new Set<string>();
    let settled = false;
    void running.finally(() => {
      settled = true;
    });
    while (!settled) {
      const lock = leaseLock(leases);
      if (lock !== null) {
        try {
          const beat = (JSON.parse(readFileSync(lock, 'utf8')) as { last_heartbeat_iso?: string }).last_heartbeat_iso;
          if (typeof beat === 'string') seen.add(beat);
        } catch {
          // Read between a move and a write; the next poll reads it.
        }
      }
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    await running;
    expect(seen.size).toBeGreaterThanOrEqual(3);
  }, 60_000);
});

describe('a run whose lease refresh fails', () => {
  it('says on stderr that the run lost its lease, once', async () => {
    const world = botWorld();
    approveBots(world);
    const leases = identityStatePaths(world.stateRoot, IDENTITY).leases;
    const written: string[] = [];
    const spy = vi.spyOn(process.stderr, 'write').mockImplementation((chunk: string | Uint8Array) => {
      written.push(String(chunk));
      return true;
    });
    try {
      const running = runBot({
        ...world.input('slow', { buildCommand: () => ({ command: '/bin/sh', args: ['-c', 'sleep 3'] }) }),
        leaseHeartbeatMs: 200,
      });
      await waitFor(() => leaseLock(leases) !== null);
      const lock = leaseLock(leases) as string;
      // Another owner's record now sits at the lease, so this run's refresh no longer matches.
      const held = JSON.parse(readFileSync(lock, 'utf8')) as Record<string, unknown>;
      writeFileSync(lock, `${JSON.stringify({ ...held, acquire_nonce: 'another-owner' }, null, 2)}\n`);
      await running;
    } finally {
      spy.mockRestore();
    }
    const lost = written.filter((line) => line.includes('lost its lease'));
    expect(lost).toHaveLength(1);
    expect(lost[0]).toMatch(/^bots: slow run \S+ lost its lease/);
  }, 60_000);
});

describe('a reclaimed lease whose pid now belongs to a later process', () => {
  it('closes the killed run when its recorded pid is alive under another start time', async () => {
    const world = botWorld();
    const leases = identityStatePaths(world.stateRoot, IDENTITY).leases;
    const receipts = join(world.home, 'stub-receipts');

    const first = startCli(world, ['run', 'slow']);
    await waitFor(() => {
      try {
        return readdirSync(receipts).filter((name) => name.endsWith('.json')).length === 1;
      } catch {
        return false;
      }
    });
    const firstRunId = (readdirSync(receipts).filter((name) => name.endsWith('.json'))[0] as string).replace(/\.json$/, '');
    const stubPid = stubReceipt(world, firstRunId)?.pid;
    if (stubPid !== undefined) strays.push(stubPid);
    const exited = new Promise<void>((done) => first.once('exit', () => done()));
    first.kill('SIGKILL');
    await exited;

    // The killed run's pid now names this live process, but the lease keeps the killed run's start token.
    const lock = leaseLock(leases);
    if (lock === null) throw new Error('no lease left by the killed run');
    const held = JSON.parse(readFileSync(lock, 'utf8')) as { owner_pid: number; owner_start_token?: string };
    expect(typeof held.owner_start_token).toBe('string');
    writeFileSync(lock, `${JSON.stringify({ ...held, owner_pid: process.pid }, null, 2)}\n`);
    const sidePath = `${lock}.run.json`;
    const side = JSON.parse(readFileSync(sidePath, 'utf8')) as { ownerPid: number };
    writeFileSync(sidePath, JSON.stringify({ ...side, ownerPid: process.pid }));
    // The killed run's executor child still works in its own group and would keep the bot busy, so it is ended first.
    if (stubPid !== undefined) {
      try {
        process.kill(-stubPid, 'SIGKILL');
      } catch {
        // Already gone.
      }
      await waitFor(() => {
        try {
          process.kill(-(stubPid as number), 0);
          return false;
        } catch {
          return true;
        }
      });
    }

    writeFileSync(join(world.home, 'fast-flag'), '');
    const next = await runBot(world.input('slow'));
    expect(next.kind).toBe('completed');
    const killed = readRunRecord(world.stateRoot, IDENTITY, firstRunId);
    expect(killed.ok && killed.value.record.exit).toMatchObject({ reason: 'unknown', class: 'environment' });
  }, 60_000);
});
