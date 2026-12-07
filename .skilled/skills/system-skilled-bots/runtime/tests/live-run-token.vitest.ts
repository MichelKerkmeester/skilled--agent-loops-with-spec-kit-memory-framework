// ───────────────────────────────────────────────────────────────────
// MODULE: Live Run Start Token Tests
// ───────────────────────────────────────────────────────────────────
//
// The activity read lists a run as working while the owner its lease names
// is alive. After a reboot a later process can hold that pid, so the read
// compares the start token the lease recorded. A lease with no token keeps
// the pid rule.

import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { processStartToken } from '../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js';
import { leaseFile, leaseKey } from '../lib/runner.js';
import { activityReport } from '../lib/status.js';
import { rebuildIndex } from '../lib/status-index.js';
import { cleanupTemp, tempDir } from './support.js';

afterEach(cleanupTemp);

const NOW = new Date('2026-11-25T21:14:04.000Z');
const IDENTITY = 'acme/tool';

/** A start token no live process can have: the epoch, in the form `ps -o lstart=` prints. */
const EARLIER_PROCESS = 'Thu Jan  1 00:00:00 1970';

function writeLease(stateRoot: string, botId: string, startToken: string | null): void {
  const lease = leaseFile(stateRoot, IDENTITY, leaseKey(IDENTITY, botId, null));
  mkdirSync(dirname(lease), { recursive: true });
  writeFileSync(lease, `${JSON.stringify({
    owner_pid: process.pid,
    ...(startToken !== null ? { owner_start_token: startToken } : {}),
    started_at_iso: NOW.toISOString(),
    ttl_ms: 600_000,
    last_heartbeat_iso: NOW.toISOString(),
    packet_id: botId,
    runtime_kind: 'main',
    owner_kind: 'process',
  })}\n`);
  writeFileSync(`${lease}.run.json`, JSON.stringify({
    ownerPid: process.pid,
    acquireNonce: '5b7d9f1a',
    seed: { identity: IDENTITY, botId, runId: `run-${botId}`, dispatchedAt: '2026-11-25T21:13:40.000Z', actor: 'ada' },
  }));
}

function workingRuns(stateRoot: string): string[] {
  const built = rebuildIndex(stateRoot, { now: NOW });
  if (!built.ok) throw new Error(`index: ${built.reason} ${built.detail ?? ''}`);
  const report = activityReport({ stateRoot, now: NOW, describe: () => 'stub' });
  if (!report.ok) throw new Error(`${report.reason} ${report.detail ?? ''}`);
  return (report.value.groups.find((group) => group.id === 'working')?.rows ?? []).map((row) => row.runId ?? '');
}

describe('live runs and the lease start token', () => {
  it('lists no working run when the lease pid is alive but started at another time', () => {
    const stateRoot = tempDir('bots-state-');
    writeLease(stateRoot, 'reused-bot', EARLIER_PROCESS);
    expect(workingRuns(stateRoot)).toEqual([]);
  });

  it('lists a working run whose lease token matches its live owner, and one whose lease has no token', () => {
    const stateRoot = tempDir('bots-state-');
    writeLease(stateRoot, 'own-bot', processStartToken(process.pid));
    writeLease(stateRoot, 'legacy-bot', null);
    expect(workingRuns(stateRoot).sort()).toEqual(['run-legacy-bot', 'run-own-bot']);
  });
});
