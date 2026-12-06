// ───────────────────────────────────────────────────────────────────
// MODULE: Orphaned Claim Race Tests
// ───────────────────────────────────────────────────────────────────
//
// Two drain passes that start together both see the same orphaned claim. The
// one that loses the quarantine move must carry on with the watched folder
// rather than end its whole pass on a request another pass already handled.
//

import { spawnSync } from 'node:child_process';
import { renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { enqueueFromCheckout } from '../lib/request-queue.js';
import { newRunId } from '../lib/runner.js';
import { drain, entries, plantDispatchEvidence, queueOf } from './queue-support.js';
import { botWorld } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { DrainInput } from '../lib/request-drain.js';

// The real renameSync is wrapped, so one case can let a second pass win the
// quarantine move at the exact moment this pass makes it.
vi.mock('node:fs', async (importOriginal) => {
  const actual = await importOriginal<typeof import('node:fs')>();
  return { ...actual, renameSync: vi.fn(actual.renameSync) };
});

afterEach(() => {
  vi.mocked(renameSync).mockReset();
  cleanupTemp();
});

/** The pid of a child that has already exited, so no live process holds it. */
function deadPid(): number {
  const child = spawnSync(process.execPath, ['-e', '']);
  if (child.pid === undefined) throw new Error('the exited child reported no pid');
  return child.pid;
}

/** A runner that reports every run as completed without spawning anything. */
const completed: DrainInput['runBot'] = async () => ({ kind: 'completed', runId: newRunId(), recordPath: null, answer: null });

describe('orphaned claim race', () => {
  it('carries on with the watched folder when another pass quarantined the orphan first', async () => {
    const world = botWorld();
    const folders = queueOf(world);
    const real = await vi.importActual<typeof import('node:fs')>('node:fs');

    const orphan = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'webhook', eventId: 'evt-orphan' }, world.env);
    if (!orphan.ok) throw new Error(orphan.reason);
    const orphanName = `${orphan.value.requestId}.json`;
    real.renameSync(join(folders.inbox, orphanName), join(folders.claimed, orphanName));
    const owner = deadPid();
    writeFileSync(join(folders.claimed, `${orphanName}.owner.json`), `${JSON.stringify({ pid: owner, claimedAt: new Date().toISOString() })}\n`);
    // The dead drain's run had written its side file, so the orphan may have been dispatched.
    plantDispatchEvidence(world, orphan.value.requestId, owner);

    const waiting = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'webhook', eventId: 'evt-waiting' }, world.env);
    if (!waiting.ok) throw new Error(waiting.reason);

    // The other pass moves the orphan to quarantine just before this pass does.
    const claimedPath = join(folders.claimed, orphanName);
    const quarantinePath = join(folders.quarantine, orphanName);
    vi.mocked(renameSync).mockImplementation((from, to) => {
      if (from === claimedPath && to === quarantinePath) real.renameSync(from, to);
      return real.renameSync(from, to);
    });

    const report = await drain(world, { runBot: completed });
    if (!report.ok) throw new Error(`the pass ended on ${report.reason}`);
    expect(report.value.lines).toMatchObject([{ requestId: waiting.value.requestId, outcome: 'ran' }]);
    expect(entries(folders.inbox)).toEqual([]);
    expect(entries(folders.quarantine)).toContain(orphanName);
  }, 120_000);
});
