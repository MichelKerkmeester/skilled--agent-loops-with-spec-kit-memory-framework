// ───────────────────────────────────────────────────────────────────
// MODULE: Runner Kill Tests
// ───────────────────────────────────────────────────────────────────
//
// A run killed mid-dispatch holds its lease while it is alive, and so does the
// executor child it left working. Once both are gone the next run reclaims the
// lease and closes the killed run as unknown.

import { readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { identityStatePaths } from '../lib/state-root.js';
import { cleanupTemp } from './support.js';
import { botWorld, IDENTITY, startCli, stubReceipt, waitFor } from './runner-support.js';

const orphans: number[] = [];

afterEach(() => {
  for (const pid of orphans.splice(0)) {
    try {
      process.kill(pid, 'SIGKILL');
    } catch {
      // Already gone.
    }
  }
  cleanupTemp();
});

describe('a run killed mid-dispatch', () => {
  it('holds its lease while it or its child is alive, then is reclaimed and closed as unknown once both are gone', async () => {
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
    if (stubPid !== undefined) orphans.push(stubPid);

    // While the owner lives, a second run is refused at the lease and the first stays open.
    const concurrent = await runBot(world.input('slow'));
    expect(concurrent).toMatchObject({ kind: 'refused', cause: 'lease-held' });
    const concurrentRecord = readRunRecord(world.stateRoot, IDENTITY, concurrent.runId as string);
    expect(concurrentRecord.ok && concurrentRecord.value.record.exit.refusal?.cause).toBe('lease-held');
    expect(readRunRecord(world.stateRoot, IDENTITY, firstRunId)).toEqual({ ok: false, reason: 'record-missing' });

    const exited = new Promise<void>((done) => first.once('exit', () => done()));
    first.kill('SIGKILL');
    await exited;
    expect(readdirSync(leases).filter((name) => name.endsWith('.lock'))).toHaveLength(1);
    expect(readRunRecord(world.stateRoot, IDENTITY, firstRunId)).toEqual({ ok: false, reason: 'record-missing' });

    // The owner is gone but its executor child still works in a group of its own, so the bot
    // stays busy rather than run beside it.
    const whileChildWorks = await runBot(world.input('slow'));
    expect(whileChildWorks).toMatchObject({ kind: 'refused', cause: 'lease-held' });
    if (stubPid === undefined) throw new Error('the stub wrote no pid');
    try {
      process.kill(-stubPid, 'SIGKILL');
    } catch {
      // Already gone.
    }
    await waitFor(() => {
      try {
        process.kill(-stubPid, 0);
        return false;
      } catch {
        return true;
      }
    });

    // With the child gone too, the next run reclaims the lease and closes the killed run.
    writeFileSync(join(world.home, 'fast-flag'), '');
    const next = await runBot(world.input('slow'));
    expect(next.kind).toBe('completed');
    const killed = readRunRecord(world.stateRoot, IDENTITY, firstRunId);
    if (!killed.ok) throw new Error(killed.reason);
    expect(killed.value.record.exit).toMatchObject({ reason: 'unknown', class: 'environment' });
    expect(readdirSync(leases)).toEqual([]);
  }, 60_000);
});
