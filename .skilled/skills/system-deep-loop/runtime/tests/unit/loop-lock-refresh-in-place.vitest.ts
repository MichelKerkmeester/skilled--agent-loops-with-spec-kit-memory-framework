// ───────────────────────────────────────────────────────────────────
// MODULE: Loop Lock In-Place Refresh Tests
// ───────────────────────────────────────────────────────────────────
//
// The claim-path refresh moves the lock file aside while it rewrites the
// record, so for a moment the lock path is empty and a file-only acquirer can
// take it. The in-place refresh never empties the path: a second process that
// tries to acquire while the holder refreshes is refused every time.

import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { describe, expect, it } from 'vitest';

import { acquireLoopLock, refreshLoopLockInPlace, releaseLoopLock } from '../../lib/deep-loop/loop-lock.js';

import type { LoopLockData } from '../../lib/deep-loop/loop-lock.js';

const runtimeRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const loopLockModule = join(runtimeRoot, 'lib', 'deep-loop', 'loop-lock.ts');

/** How long the holder refreshes and the second process tries to acquire. */
const CONTEST_MS = 4_000;

const HOLDER_SCRIPT = `
import { pathToFileURL } from 'node:url';
const [modulePath, lockPath, contestMs] = process.argv.slice(2);
const lib = await import(pathToFileURL(modulePath).href);
const now = new Date().toISOString();
const acquired = lib.acquireLoopLock(lockPath, {
  ownerPid: process.pid, startedAtIso: now, ttlMs: 600000, lastHeartbeatIso: now,
  packetId: 'holder', runtimeKind: 'main', ownerKind: 'process',
});
if (!acquired.acquired) { console.log(JSON.stringify({ ready: false })); process.exit(1); }
console.log(JSON.stringify({ ready: true }));
const end = Date.now() + Number(contestMs) + 500;
let refreshes = 0;
let failures = 0;
while (Date.now() < end) {
  if (lib.refreshLoopLockInPlace(lockPath, process.pid, new Date(), { acquireNonce: acquired.lock.acquireNonce })) refreshes += 1;
  else failures += 1;
}
console.log(JSON.stringify({ refreshes, failures }));
`;

function contenderLock(): LoopLockData {
  const now = new Date().toISOString();
  return {
    ownerPid: process.pid,
    startedAtIso: now,
    ttlMs: 600_000,
    lastHeartbeatIso: now,
    packetId: 'contender',
    runtimeKind: 'main',
    ownerKind: 'process',
  } as LoopLockData;
}

describe('loop lock in-place refresh', () => {
  it('refuses a second acquirer for as long as a live holder refreshes', async () => {
    const dir = mkdtempSync(join(tmpdir(), 'loop-lock-refresh-'));
    const lockPath = join(dir, '.loop.lock');
    const scriptPath = join(dir, 'holder.mjs');
    writeFileSync(scriptPath, HOLDER_SCRIPT);
    try {
      const child = spawn(process.execPath, ['--import', 'tsx', scriptPath, loopLockModule, lockPath, String(CONTEST_MS)], {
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
        const result = acquireLoopLock(lockPath, contenderLock());
        if (result.acquired) {
          wins += 1;
          releaseLoopLock(lockPath, process.pid, result.lock.acquireNonce);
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
  }, 30_000);

  it('refuses a caller whose nonce does not match and leaves the record as it was', () => {
    const dir = mkdtempSync(join(tmpdir(), 'loop-lock-refresh-'));
    const lockPath = join(dir, '.loop.lock');
    try {
      const acquired = acquireLoopLock(lockPath, contenderLock());
      if (!acquired.acquired) throw new Error('Expected lock acquisition');
      const before = readFileSync(lockPath, 'utf8');
      expect(refreshLoopLockInPlace(lockPath, process.pid, new Date(), { acquireNonce: 'wrong-nonce' })).toBe(false);
      expect(readFileSync(lockPath, 'utf8')).toBe(before);
      const later = new Date(Date.now() + 1_000);
      expect(refreshLoopLockInPlace(lockPath, process.pid, later, { acquireNonce: acquired.lock.acquireNonce })).toBe(true);
      expect(JSON.parse(readFileSync(lockPath, 'utf8'))).toMatchObject({ last_heartbeat_iso: later.toISOString(), acquire_nonce: acquired.lock.acquireNonce });
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('still refreshes a record already past its TTL, through the claim path', () => {
    const dir = mkdtempSync(join(tmpdir(), 'loop-lock-refresh-'));
    const lockPath = join(dir, '.loop.lock');
    try {
      const old = new Date(Date.now() - 120_000).toISOString();
      const acquired = acquireLoopLock(lockPath, { ...contenderLock(), ttlMs: 60_000, lastHeartbeatIso: old, startedAtIso: old });
      if (!acquired.acquired) throw new Error('Expected lock acquisition');
      const now = new Date();
      expect(refreshLoopLockInPlace(lockPath, process.pid, now, { acquireNonce: acquired.lock.acquireNonce })).toBe(true);
      expect(JSON.parse(readFileSync(lockPath, 'utf8'))).toMatchObject({ last_heartbeat_iso: now.toISOString() });
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
