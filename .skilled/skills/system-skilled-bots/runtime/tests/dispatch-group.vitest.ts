// ───────────────────────────────────────────────────────────────────
// MODULE: Dispatch Process Group Tests
// ───────────────────────────────────────────────────────────────────
//
// An executor CLI starts children of its own. A run that hits its bound must
// end all of them, not only the CLI, and the runner must stay responsive
// while a child works, so a heartbeat can land during the run and the lease
// can stay short. The first two tests use the `stuck` fixture bot, whose
// bound is one second, with a shell child that outlives the bound.

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { runBot } from '../lib/runner.js';
import { identityStatePaths } from '../lib/state-root.js';
import { approveBots, botWorld, IDENTITY } from './runner-support.js';
import { cleanupTemp } from './support.js';

const strays: number[] = [];

afterEach(() => {
  for (const pid of strays.splice(0)) {
    try {
      process.kill(pid, 'SIGKILL');
    } catch {
      // Already gone, which is what the test wants.
    }
  }
  cleanupTemp();
});

function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

async function goneWithin(pid: number, ms: number): Promise<boolean> {
  const deadline = Date.now() + ms;
  while (Date.now() < deadline) {
    if (!alive(pid)) return true;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  return !alive(pid);
}

describe('bots dispatch process group', () => {
  it('ends the grandchild a timed-out run started, not only the executor itself', async () => {
    const world = botWorld();
    approveBots(world);
    const pidFile = join(world.home, 'grandchild.pid');
    // The grandchild outlives the whole test unless the group kill ends it, and the foreground
    // sleep holds stderr open, so a kill of the executor alone also keeps the run from returning.
    const script = `sleep 120 >/dev/null 2>&1 & echo $! > '${pidFile}'; sleep 30`;
    const started = Date.now();
    const outcome = await runBot(world.input('stuck', { buildCommand: () => ({ command: '/bin/sh', args: ['-c', script] }) }));
    const elapsedMs = Date.now() - started;
    expect(outcome).toMatchObject({ kind: 'failed', reason: 'timeout' });
    const grandchild = Number(readFileSync(pidFile, 'utf8').trim());
    strays.push(grandchild);
    expect(elapsedMs).toBeLessThan(10_000);
    expect(await goneWithin(grandchild, 8_000)).toBe(true);
  }, 60_000);

  it('keeps the event loop turning while the executor runs', async () => {
    const world = botWorld();
    approveBots(world);
    let ticks = 0;
    const timer = setInterval(() => {
      ticks += 1;
    }, 50);
    try {
      await runBot(world.input('stuck', { buildCommand: () => ({ command: '/bin/sh', args: ['-c', 'sleep 30'] }) }));
    } finally {
      clearInterval(timer);
    }
    // A one second bound gives about twenty ticks when the loop is free and at most a couple when a blocking spawn holds it.
    expect(ticks).toBeGreaterThan(8);
  }, 60_000);

  it('holds a short heartbeat lease that names its owner start token, not one sized to the whole run bound', async () => {
    const world = botWorld();
    approveBots(world);
    const leases = identityStatePaths(world.stateRoot, IDENTITY).leases;
    // The slow bot keeps the default 900 second bound, so a lease sized to the bound would hold for over fifteen minutes.
    const running = runBot(world.input('slow', { buildCommand: () => ({ command: '/bin/sh', args: ['-c', 'sleep 3'] }) }));
    let lease: { ttl_ms?: number; owner_start_token?: unknown } | null = null;
    const deadline = Date.now() + 20_000;
    while (lease === null && Date.now() < deadline) {
      const name = existsSync(leases) ? readdirSync(leases).find((entry) => entry.endsWith('.lock')) : undefined;
      if (name !== undefined) {
        try {
          lease = JSON.parse(readFileSync(join(leases, name), 'utf8'));
        } catch {
          lease = null;
        }
      }
      if (lease === null) await new Promise((resolve) => setTimeout(resolve, 50));
    }
    await running;
    expect(lease).not.toBeNull();
    expect(lease?.ttl_ms).toBeLessThanOrEqual(10 * 60_000);
    expect(typeof lease?.owner_start_token).toBe('string');
  }, 60_000);
});
