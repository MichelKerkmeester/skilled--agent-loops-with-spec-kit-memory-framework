// ───────────────────────────────────────────────────────────────────
// MODULE: Loop Lock Start Token Tests
// ───────────────────────────────────────────────────────────────────
//
// A pid alone cannot tell a lock's owner from a later process that reuses
// its pid, which after a reboot is the usual case. A lock that records its
// owner's start token is stale when the live process under that pid started
// at another time. A lock with no token keeps the pid rule.

import { describe, expect, it } from 'vitest';

import * as loopLock from '../../lib/deep-loop/loop-lock.js';

import type { LoopLockData } from '../../lib/deep-loop/loop-lock.js';

/** A start token no live process can have: the epoch, in the form `ps -o lstart=` prints. */
const EARLIER_PROCESS = 'Thu Jan  1 00:00:00 1970';

function liveLock(extra: Record<string, unknown> = {}): LoopLockData {
  const now = new Date().toISOString();
  return {
    ownerPid: process.pid,
    startedAtIso: now,
    ttlMs: 60 * 60_000,
    lastHeartbeatIso: now,
    packetId: 'start-token',
    runtimeKind: 'main',
    ownerKind: 'process',
    ...extra,
  } as LoopLockData;
}

describe('loop lock start token', () => {
  it('reads a lock as stale when its pid is alive but belongs to a later process', () => {
    expect(loopLock.isStaleLoopLock(liveLock({ ownerStartToken: EARLIER_PROCESS }))).toBe(true);
  });

  it('keeps the pid rule for a lock that records no start token', () => {
    expect(loopLock.isStaleLoopLock(liveLock())).toBe(false);
  });

  it('reads a lock whose token matches the live process as held', () => {
    const token = loopLock.processStartToken(process.pid);
    expect(token).not.toBeNull();
    expect(loopLock.isStaleLoopLock(liveLock({ ownerStartToken: token }))).toBe(false);
  });

  it('gives no token for a pid no process holds', () => {
    expect(loopLock.processStartToken(2 ** 22 + 12345)).toBeNull();
  });

  it('reads the same token whatever locale and time zone the caller runs in', () => {
    const saved = { TZ: process.env.TZ, LC_ALL: process.env.LC_ALL };
    const first = loopLock.processStartToken(process.pid);
    process.env.TZ = 'Pacific/Kiritimati';
    process.env.LC_ALL = 'de_DE.UTF-8';
    try {
      expect(loopLock.processStartToken(process.pid)).toBe(first);
    } finally {
      for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
      }
    }
  });
});
