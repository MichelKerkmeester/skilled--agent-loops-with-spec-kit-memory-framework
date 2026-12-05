// ───────────────────────────────────────────────────────────────────
// MODULE: Lease Refresh Window Tests
// ───────────────────────────────────────────────────────────────────
//
// A run refreshes its lease every few seconds while its executor works. A
// drain or a scheduled fire for the same bot may try to take the lease at
// any moment, so the refresh must never leave the lease looking free: a
// second run that wins it there runs one bot twice. The holder refreshes in
// a tight loop in its own process and this process tries to acquire the
// lease the way a run does, many times over.

import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

import { describe, expect, it } from 'vitest';

import { acquireLoopLock, releaseLoopLock } from '../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js';

import type { LoopLockData } from '../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js';

const runtimeRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const runnerUrl = pathToFileURL(join(runtimeRoot, 'lib', 'runner.ts')).href;
const loopLockUrl = pathToFileURL(resolve(runtimeRoot, '..', '..', 'system-deep-loop', 'runtime', 'lib', 'deep-loop', 'loop-lock.ts')).href;

/** How long the holder refreshes and this process tries to take the lease. */
const CONTEST_MS = 4_000;

const HOLDER_SCRIPT = `
const [runnerUrl, loopLockUrl, lease, contestMs, ageMs] = process.argv.slice(2);
const runner = await import(runnerUrl);
const lock = await import(loopLockUrl);
const now = new Date().toISOString();
const acquired = lock.acquireLoopLock(lease, {
  ownerPid: process.pid, ownerStartToken: lock.processStartToken(process.pid) ?? undefined,
  startedAtIso: now, ttlMs: 600000, lastHeartbeatIso: now,
  packetId: 'holder', runtimeKind: 'main', ownerKind: 'process', phase: 'running',
});
if (!acquired.acquired) { console.log(JSON.stringify({ ready: false })); process.exit(1); }
console.log(JSON.stringify({ ready: true }));
const end = Date.now() + Number(contestMs) + 500;
let refreshes = 0;
let failures = 0;
while (Date.now() < end) {
  // A positive age keeps every refreshed record that old, the way a run that slept through its
  // heartbeats meets its lease on wake.
  if (runner.refreshRunLease(lease, acquired.lock.acquireNonce ?? null, new Date(Date.now() - Number(ageMs)))) refreshes += 1;
  else failures += 1;
}
console.log(JSON.stringify({ refreshes, failures }));
`;

function contender(): LoopLockData {
  const now = new Date().toISOString();
  return {
    ownerPid: process.pid,
    startedAtIso: now,
    ttlMs: 600_000,
    lastHeartbeatIso: now,
    packetId: 'contender',
    runtimeKind: 'main',
    ownerKind: 'process',
    phase: 'running',
  } as LoopLockData;
}

async function contest(ageMs: number): Promise<void> {
  const dir = mkdtempSync(join(tmpdir(), 'bots-lease-refresh-'));
  const lease = join(dir, 'lease.lock');
  const scriptPath = join(dir, 'holder.mjs');
  writeFileSync(scriptPath, HOLDER_SCRIPT);
  try {
    const child = spawn(process.execPath, ['--import', 'tsx', scriptPath, runnerUrl, loopLockUrl, lease, String(CONTEST_MS), String(ageMs)], {
      cwd: runtimeRoot,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    let stdout = '';
    let stderr = '';
    child.stdout.setEncoding('utf8');
    child.stderr.setEncoding('utf8');
    child.stderr.on('data', (chunk: string) => { stderr += chunk; });
    const ready = new Promise<void>((resolveReady, reject) => {
      child.stdout.on('data', (chunk: string) => {
        stdout += chunk;
        if (stdout.includes('"ready":true')) resolveReady();
        if (stdout.includes('"ready":false')) reject(new Error('holder could not acquire'));
      });
      child.on('exit', () => reject(new Error(`holder exited early: ${stderr}`)));
    });
    const exited = new Promise<void>((resolveExit) => child.on('exit', () => resolveExit()));
    await ready;

    let wins = 0;
    let attempts = 0;
    const end = Date.now() + CONTEST_MS;
    while (Date.now() < end) {
      attempts += 1;
      const result = acquireLoopLock(lease, contender());
      if (result.acquired) {
        wins += 1;
        releaseLoopLock(lease, process.pid, result.lock.acquireNonce);
      }
    }
    await exited;

    const summary = JSON.parse(stdout.trim().split('\n').pop() ?? '{}') as { refreshes?: number; failures?: number };
    expect({ wins, refreshFailures: summary.failures }).toEqual({ wins: 0, refreshFailures: 0 });
    expect(attempts).toBeGreaterThan(100);
    expect(summary.refreshes ?? 0).toBeGreaterThan(10);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

describe('run lease refresh', () => {
  it('never lets a second run take the lease while the holder refreshes it', async () => {
    await contest(0);
  }, 30_000);

  it('never lets a second run take a lease that went a TTL without a heartbeat, as after a sleep', async () => {
    // Twelve minutes is past the ten minute TTL and short of the twenty that make the lease stale.
    await contest(12 * 60_000);
  }, 30_000);
});
