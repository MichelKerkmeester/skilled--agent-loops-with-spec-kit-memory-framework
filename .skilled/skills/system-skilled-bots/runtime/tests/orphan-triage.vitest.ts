// ───────────────────────────────────────────────────────────────────
// MODULE: Orphaned Claim Triage Tests
// ───────────────────────────────────────────────────────────────────
//
// A claim whose drain died used to be quarantined every time, because that
// drain may already have dispatched it. The runtime can tell: a run writes
// its lease side file, which names the request, before it starts any child,
// and every run of the request leaves a record that names it. An orphan with
// neither was never dispatched, so it goes back to the inbox with one more
// attempt. Any evidence still quarantines it.

import { spawnSync } from 'node:child_process';
import { mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { ORPHANED_CLAIM_REASON } from '../lib/request-drain.js';
import { enqueueFromCheckout, readQuarantineReasons, RETRY_BOUND } from '../lib/request-queue.js';
import { newRunId } from '../lib/runner.js';
import { writeRunRecord } from '../lib/run-record.js';
import { identityStatePaths } from '../lib/state-root.js';
import { drain, entries, queueOf } from './queue-support.js';
import { botWorld, IDENTITY } from './runner-support.js';
import { writeRecord } from './status-support.js';
import { cleanupTemp } from './support.js';

import type { RunOutcome } from '../lib/runner.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

function deadPid(): number {
  const child = spawnSync(process.execPath, ['-e', '']);
  if (child.pid === undefined) throw new Error('the exited child reported no pid');
  return child.pid;
}

/** Queue one request and leave it claimed by a drain that has died. */
function orphan(world: BotWorld, eventId: string, attempts = 0): string {
  const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'webhook', eventId }, world.env);
  if (!sent.ok) throw new Error(sent.reason);
  const folders = queueOf(world);
  const name = `${sent.value.requestId}.json`;
  if (attempts > 0) {
    const path = join(folders.inbox, name);
    writeFileSync(path, JSON.stringify({ ...JSON.parse(readFileSync(path, 'utf8')), attempts }));
  }
  renameSync(join(folders.inbox, name), join(folders.claimed, name));
  writeFileSync(join(folders.claimed, `${name}.owner.json`), `${JSON.stringify({ pid: deadPid(), claimedAt: new Date(Date.now() - 60_000).toISOString() })}\n`);
  return sent.value.requestId;
}

const nothing = async (): Promise<RunOutcome> => {
  throw new Error('no run expected in this pass');
};

describe('orphaned claim triage by dispatch evidence', () => {
  it('returns an orphan no run ever started to the inbox with one more attempt', async () => {
    const world = botWorld();
    const requestId = orphan(world, 'evt-never');
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(report.value.lines).toMatchObject([{ requestId, outcome: 'retry', reason: ORPHANED_CLAIM_REASON }]);
    expect(readQuarantineReasons(queueOf(world))).toEqual([]);
    const back = JSON.parse(readFileSync(join(queueOf(world).inbox, `${requestId}.json`), 'utf8')) as { attempts: number };
    expect(back.attempts).toBe(1);
    expect(entries(queueOf(world).claimed)).toEqual([]);
  });

  it('quarantines an orphan whose run left a lease side file naming it', async () => {
    const world = botWorld();
    const requestId = orphan(world, 'evt-side');
    const leases = identityStatePaths(world.stateRoot, IDENTITY).leases;
    mkdirSync(leases, { recursive: true });
    writeFileSync(join(leases, 'manual-ok.lock.run.json'), JSON.stringify({ ownerPid: deadPid(), acquireNonce: null, seed: { requestId, runId: newRunId(), botId: 'manual-ok' } }));
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(readQuarantineReasons(queueOf(world))).toMatchObject([{ requestId, reason: ORPHANED_CLAIM_REASON, detail: expect.stringContaining('lease side file') }]);
  });

  it('quarantines an orphan a recorded run names', async () => {
    const world = botWorld();
    const requestId = orphan(world, 'evt-record');
    const record = writeRecord(world.stateRoot, { identity: IDENTITY, repositoryPath: world.checkoutRoot, botId: 'manual-ok', runId: newRunId(), dispatchedAt: new Date().toISOString() });
    const joined = writeRunRecord(world.stateRoot, { ...record, request: { ...record.request, requestId } });
    if (!joined.ok) throw new Error(joined.reason);
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(readQuarantineReasons(queueOf(world))).toMatchObject([{ requestId, reason: ORPHANED_CLAIM_REASON, detail: expect.stringContaining('run record') }]);
  });

  it('quarantines an undispatched orphan that has no attempt left', async () => {
    const world = botWorld();
    const requestId = orphan(world, 'evt-bound', RETRY_BOUND - 1);
    const report = await drain(world, { runBot: nothing, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(readQuarantineReasons(queueOf(world))).toMatchObject([{ requestId, reason: ORPHANED_CLAIM_REASON, detail: expect.stringContaining('never dispatched') }]);
  });

  it('runs a returned orphan once it is due', async () => {
    const world = botWorld();
    const requestId = orphan(world, 'evt-later');
    await drain(world, { runBot: nothing, clock: () => new Date() });
    let runs = 0;
    const later = new Date(Date.now() + 60 * 60_000);
    const report = await drain(world, {
      runBot: async () => {
        runs += 1;
        return { kind: 'completed', runId: newRunId(), recordPath: null, answer: null };
      },
      clock: () => later,
    });
    if (!report.ok) throw new Error(report.reason);
    expect(runs).toBe(1);
    expect(entries(queueOf(world).done)).toEqual([`${requestId}.json`]);
  });
});
