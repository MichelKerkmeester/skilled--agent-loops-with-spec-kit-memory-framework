// ───────────────────────────────────────────────────────────────────
// MODULE: Run Control Tests
// ───────────────────────────────────────────────────────────────────
//
// A run in flight can now be ended and watched. `bots stop` asks the run to
// end through a file beside its lease, the run's own control timer reads it
// and ends the child's process group, and the record takes a reason of its
// own with the operator class. A bot that declares `stall_minutes` has its
// run ended and classed stalled once its child writes nothing for that long.
// The activity read gives a live run a progress field from its output log,
// with no text of the output itself.

import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { enqueueFromCheckout, readQuarantineReasons } from '../lib/request-queue.js';
import { failureStreak } from '../lib/routine-state.js';
import { readStopRequest, requestStop, STALLED, stopFile, STOPPED_BY_OPERATOR } from '../lib/run-control.js';
import { identityStatePaths } from '../lib/state-root.js';
import { runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { activityReport } from '../lib/status.js';
import { drain, queueOf } from './queue-support.js';
import { botWorld, IDENTITY, waitFor, writeBot } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { CommandBuilder } from '../lib/dispatch.js';
import type { RunOutcome } from '../lib/runner.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

/** A child that prints one JSON event, then works silently for a minute while ignoring SIGTERM. */
const longRun: CommandBuilder = () => ({
  command: process.execPath,
  args: ['-e', "process.on('SIGTERM', () => {}); process.stdout.write(JSON.stringify({ type: 'assistant', text: 'secret-ish words' }) + '\\n'); setTimeout(() => {}, 60_000)"],
});

function workingRows(world: BotWorld) {
  const payload = activityReport({ stateRoot: world.stateRoot, now: new Date() });
  if (!payload.ok) throw new Error(payload.reason);
  return payload.value.groups.find((group) => group.id === 'working')?.rows ?? [];
}

describe('bots stop and the stall watchdog', () => {
  it('says there is no live run to stop for an idle bot', () => {
    const world = botWorld();
    expect(requestStop({ stateRoot: world.stateRoot, identity: IDENTITY, botId: 'manual-ok', by: 'ada' })).toMatchObject({ ok: false, reason: 'no-live-run' });
  });

  it('ends a live run on request, names the operator and keeps it out of the streak', async () => {
    const world = botWorld();
    const started = Date.now();
    const running = runBot(world.input('manual-ok', { buildCommand: longRun, controlPollMs: 50 }));
    await waitFor(() => workingRows(world).length === 1, 20_000);
    const asked = requestStop({ stateRoot: world.stateRoot, identity: IDENTITY, botId: 'manual-ok', by: 'ada' });
    if (!asked.ok) throw new Error(asked.reason);
    expect(asked.value.runIds).toHaveLength(1);
    const outcome = await running;
    expect(Date.now() - started).toBeLessThan(30_000);
    expect(outcome).toMatchObject({ kind: 'failed', reason: STOPPED_BY_OPERATOR, class: 'operator' });
    if (outcome.runId === null) throw new Error('no run id');
    const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.exit).toMatchObject({ reason: STOPPED_BY_OPERATOR, class: 'operator', detail: 'by ada' });
    expect(failureStreak(world.stateRoot, IDENTITY, 'manual-ok')).toBe(0);
  }, 60_000);

  it('stops only the named run when a bot has two live runs', () => {
    const world = botWorld();
    const leases = identityStatePaths(world.stateRoot, IDENTITY).leases;
    mkdirSync(leases, { recursive: true });
    // Two leases of one bot, each owned by this live process, stand in for two runs in flight.
    for (const runId of ['run-a', 'run-b']) {
      const lease = join(leases, `manual-ok-${runId}.lock`);
      writeFileSync(lease, '{}');
      writeFileSync(`${lease}.run.json`, JSON.stringify({ ownerPid: process.pid, seed: { botId: 'manual-ok', runId } }));
    }
    const asked = requestStop({ stateRoot: world.stateRoot, identity: IDENTITY, botId: 'manual-ok', by: 'ada', runId: 'run-b' });
    expect(asked).toEqual({ ok: true, value: { runIds: ['run-b'] } });
    expect(readStopRequest(join(leases, 'manual-ok-run-b.lock'), 'run-b')).toMatchObject({ runId: 'run-b', by: 'ada' });
    expect(existsSync(stopFile(join(leases, 'manual-ok-run-a.lock')))).toBe(false);
    expect(requestStop({ stateRoot: world.stateRoot, identity: IDENTITY, botId: 'manual-ok', by: 'ada', runId: 'run-c' })).toMatchObject({ ok: false, reason: 'no-live-run' });
  });

  it('reads a stop request only for the run it names', () => {
    const world = botWorld();
    expect(readStopRequest(`${world.stateRoot}/nowhere.lock`, 'run-a')).toBeNull();
  });

  it('gives a live run a progress field from its output log, without its text', async () => {
    const world = botWorld();
    const running = runBot(world.input('manual-ok', { buildCommand: longRun, controlPollMs: 50 }));
    await waitFor(() => (workingRows(world)[0]?.progress?.outputBytes ?? 0) > 0, 20_000);
    const row = workingRows(world)[0];
    expect(row?.progress).toMatchObject({ lastEvent: 'assistant' });
    expect(row?.detail).toMatch(/^last event assistant \d+s ago, \d+ bytes$/);
    expect(JSON.stringify(row)).not.toContain('secret-ish');
    requestStop({ stateRoot: world.stateRoot, identity: IDENTITY, botId: 'manual-ok', by: 'ada' });
    await running;
  }, 60_000);

  it('ends a run whose child writes nothing for its stall bound and classes it stalled', async () => {
    const world = botWorld();
    writeBot(world, 'stall-bot', ['---', 'id: stall-bot', 'trigger: {kind: manual}', 'runtime: {kind: cli-codex}', 'isolation: shared', 'stall_minutes: 2', '---', 'Work quietly.', ''].join('\n'));
    // One budget minute lasts 200 ms here, so the bound is 400 ms of silence.
    const outcome = await runBot(world.input('stall-bot', { buildCommand: longRun, controlPollMs: 50, minuteMs: 200 }));
    expect(outcome).toMatchObject({ kind: 'failed', reason: STALLED, class: 'environment' });
    // A stall says the child went quiet, not that the bot is broken, so it stays out of the streak.
    expect(failureStreak(world.stateRoot, IDENTITY, 'stall-bot')).toBe(0);
  }, 60_000);

  it('quarantines the request of a run an operator stopped, rather than running it again', async () => {
    const world = botWorld();
    const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'webhook', eventId: 'evt-stop' }, world.env);
    if (!sent.ok) throw new Error(sent.reason);
    const stopped = async (): Promise<RunOutcome> => ({ kind: 'failed', reason: STOPPED_BY_OPERATOR, class: 'operator', runId: 'run-stop', recordPath: null, recursionGuard: false });
    const report = await drain(world, { runBot: stopped });
    if (!report.ok) throw new Error(report.reason);
    expect(readQuarantineReasons(queueOf(world))).toMatchObject([{ requestId: sent.value.requestId, reason: STOPPED_BY_OPERATOR }]);
  });
});
