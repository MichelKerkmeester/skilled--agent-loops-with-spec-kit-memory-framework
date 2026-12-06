// ───────────────────────────────────────────────────────────────────
// MODULE: Loop Lock CLI Start Token Tests
// ───────────────────────────────────────────────────────────────────
//
// The CLI's status reads a lock from disk and judges it the way the library
// does. A lock records its owner's start token, so the CLI must carry that
// token into the check: a live pid that started at another time is not the
// owner. A lock with no token keeps the pid rule.

import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { afterEach, describe, expect, it } from 'vitest';

const LOOP_LOCK_CLI = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..', 'scripts', 'loop-lock.cjs');

/** A start token no live process can have: the epoch, in the form `ps -o lstart=` prints. */
const EARLIER_PROCESS = 'Thu Jan  1 00:00:00 1970';

const dirs: string[] = [];

afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

function lockWith(startToken: string | null): string {
  const dir = mkdtempSync(join(tmpdir(), 'loop-lock-cli-token-'));
  dirs.push(dir);
  const lockPath = join(dir, '.deep-loop.lock');
  const now = new Date().toISOString();
  writeFileSync(lockPath, `${JSON.stringify({
    owner_pid: process.pid,
    ...(startToken !== null ? { owner_start_token: startToken } : {}),
    started_at_iso: now,
    ttl_ms: 300_000,
    last_heartbeat_iso: now,
    packet_id: 'pkt-token',
    runtime_kind: 'main',
    owner_kind: 'process',
  }, null, 2)}\n`);
  return lockPath;
}

function status(lockPath: string): Record<string, unknown> {
  const result = spawnSync(process.execPath, [LOOP_LOCK_CLI, 'status', '--lock-path', lockPath], { encoding: 'utf8' });
  return JSON.parse((result.stdout ?? '').trim().split(/\r?\n/).at(-1) ?? '{}') as Record<string, unknown>;
}

describe('loop-lock CLI status and the owner start token', () => {
  it('reads a lock whose pid is alive but started at another time as stale and not alive', () => {
    expect(status(lockWith(EARLIER_PROCESS))).toMatchObject({ command: 'status', exists: true, held: false, stale: true, alive: false });
  });

  it('keeps the pid rule for a lock with no token', () => {
    expect(status(lockWith(null))).toMatchObject({ command: 'status', exists: true, held: true, stale: false, alive: true });
  });
});
