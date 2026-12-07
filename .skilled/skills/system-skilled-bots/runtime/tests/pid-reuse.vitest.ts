// ───────────────────────────────────────────────────────────────────
// MODULE: Pid Reuse Tests
// ───────────────────────────────────────────────────────────────────
//
// A claim's owner sidecar names the drain that took the request. After a
// reboot a later process can hold that pid, so a pid alone would keep an
// orphaned claim reading as live. The sidecar carries the owner's start
// token, and a live pid whose process started at another time reads as gone.
// A sidecar with no token keeps the pid rule.

import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { claimRequest, enqueueFromCheckout, orphanedClaimDetail } from '../lib/request-queue.js';
import { entries, queueOf } from './queue-support.js';
import { botWorld } from './runner-support.js';
import { cleanupTemp } from './support.js';

afterEach(cleanupTemp);

/** A start token no live process can have: the epoch, in the form `ps -o lstart=` prints. */
const EARLIER_PROCESS = 'Thu Jan  1 00:00:00 1970';

function claimedOne() {
  const world = botWorld();
  const folders = queueOf(world);
  const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'webhook', eventId: 'evt-reuse' }, world.env);
  if (!sent.ok) throw new Error(sent.reason);
  const name = `${sent.value.requestId}.json`;
  const claimed = claimRequest(folders, name);
  if (!claimed.ok) throw new Error(claimed.reason);
  return { folders, name, owner: join(folders.claimed, `${name}.owner.json`) };
}

describe('claim owner pid reuse', () => {
  it('reads a claim as orphaned when its owner pid is alive but belongs to a later process', () => {
    const { folders, name, owner } = claimedOne();
    writeFileSync(owner, `${JSON.stringify({ pid: process.pid, claimedAt: new Date().toISOString(), startToken: EARLIER_PROCESS })}\n`);
    expect(orphanedClaimDetail(folders, name)).toBe(`pid ${process.pid}`);
  });

  it('keeps the pid rule for an owner sidecar that names no start token', () => {
    const { folders, name, owner } = claimedOne();
    writeFileSync(owner, `${JSON.stringify({ pid: process.pid, claimedAt: new Date().toISOString() })}\n`);
    expect(orphanedClaimDetail(folders, name)).toBeNull();
  });

  it('records the claiming process start token, so its own claim reads as live', () => {
    const { folders, name, owner } = claimedOne();
    const sidecar = JSON.parse(readFileSync(owner, 'utf8')) as { pid: number; startToken?: unknown };
    expect(sidecar.pid).toBe(process.pid);
    expect(typeof sidecar.startToken).toBe('string');
    expect(orphanedClaimDetail(folders, name)).toBeNull();
    expect(entries(folders.claimed)).toContain(name);
  });
});
