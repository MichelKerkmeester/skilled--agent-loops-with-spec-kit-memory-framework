// ───────────────────────────────────────────────────────────────────
// MODULE: Side File Before Start Token Tests
// ───────────────────────────────────────────────────────────────────
//
// Reading a child's start token runs `ps`, which can take seconds under load.
// A run that dies inside that read must already have named its child in the
// lease side file, or the next drain cannot see the child and may run the
// request beside it. So the child is written first, then its token.

import { existsSync, readFileSync } from 'node:fs';

import { afterEach, describe, expect, it, vi } from 'vitest';

const seenAtTokenRead: Array<{ pid: number; recorded: boolean }> = [];
let watchedSide: string | null = null;

vi.mock('../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js', async (importOriginal) => {
  const real = await importOriginal<typeof import('../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js')>();
  return {
    ...real,
    processStartToken: (pid: number) => {
      if (pid !== process.pid && watchedSide !== null && existsSync(watchedSide)) {
        const side = JSON.parse(readFileSync(watchedSide, 'utf8')) as { child?: { pid?: number } };
        seenAtTokenRead.push({ pid, recorded: side.child?.pid === pid });
      }
      return real.processStartToken(pid);
    },
  };
});

const { leaseFile, leaseKey, runBot } = await import('../lib/runner.js');
const { approveBots, botWorld, IDENTITY, writeBot } = await import('./runner-support.js');
const { cleanupTemp } = await import('./support.js');

afterEach(() => {
  watchedSide = null;
  seenAtTokenRead.splice(0);
  cleanupTemp();
});

describe('the child a run spawns', () => {
  it('is named in the lease side file before its start token is read', async () => {
    const world = botWorld();
    writeBot(world, 'reporter', ['---', 'id: reporter', 'trigger: {kind: manual}', 'runtime: {kind: cli-codex}', 'isolation: shared', 'sandbox: read-only', '---', 'Send the weekly report.', ''].join('\n'));
    approveBots(world);
    watchedSide = `${leaseFile(world.stateRoot, IDENTITY, leaseKey(IDENTITY, 'reporter', null))}.run.json`;
    const outcome = await runBot(
      world.input('reporter', { buildCommand: () => ({ command: process.execPath, args: ['-e', 'setTimeout(() => process.stdout.write("done"), 300)'] }) }),
    );
    expect(outcome.kind).not.toBe('refused');
    const childReads = seenAtTokenRead.filter((read) => read.pid !== process.pid);
    expect(childReads.length).toBeGreaterThanOrEqual(1);
    expect(childReads[0]?.recorded).toBe(true);
  }, 30_000);
});
