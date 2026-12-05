// ───────────────────────────────────────────────────────────────────
// MODULE: Provider Wait Tests
// ───────────────────────────────────────────────────────────────────
//
// A provider outage, a rate limit or an empty quota is not the bot's fault.
// The audited runner already marks such a failure row with the marker it
// matched, so the run keeps it as its own exit reason, waits in the inbox
// for a long not-before time with no attempt counted and stays out of the
// failure streak that switches a routine off.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { CHAT_SOURCE } from '../lib/conversation.js';
import { PROVIDER_UNAVAILABLE, PROVIDER_WAIT_MIN_MS, enqueueFromCheckout, readQuarantineReasons } from '../lib/request-queue.js';
import { failureStreak } from '../lib/routine-state.js';
import { runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { activityReport } from '../lib/status.js';
import { drain, entries, queueOf } from './queue-support.js';
import { approveBots, botWorld, IDENTITY } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { CommandBuilder } from '../lib/dispatch.js';
import type { RunOutcome } from '../lib/runner.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

/** A child that prints a provider rate limit on stderr and exits 1. */
const rateLimited: CommandBuilder = () => ({
  command: process.execPath,
  args: ['-e', "process.stderr.write('Error: 429 Too Many Requests: rate limit reached for this model\\n'); process.exit(1)"],
});

/** A child that crashes with no provider marker. */
const crashed: CommandBuilder = () => ({ command: process.execPath, args: ['-e', "process.stderr.write('Error: something broke\\n'); process.exit(1)"] });

function send(world: BotWorld, eventId: string, source = 'webhook') {
  const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source, eventId }, world.env);
  if (!sent.ok) throw new Error(sent.reason);
  return sent.value.requestId;
}

function inboxRecord(world: BotWorld, requestId: string): { attempts: number; notBefore?: string; deferrals?: number; waitCause?: string } {
  return JSON.parse(readFileSync(join(queueOf(world).inbox, `${requestId}.json`), 'utf8'));
}

const providerDown = async (): Promise<RunOutcome> => ({ kind: 'failed', reason: PROVIDER_UNAVAILABLE, class: 'environment', runId: 'run-provider', recordPath: null, recursionGuard: false });

describe('a provider outage waits instead of failing', () => {
  it('records a rate-limited run under its own reason and names the marker it matched', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok', { buildCommand: rateLimited }));
    expect(outcome).toMatchObject({ kind: 'failed', reason: PROVIDER_UNAVAILABLE, class: 'environment' });
    if (outcome.runId === null) throw new Error('no run id');
    const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.exit).toMatchObject({ reason: PROVIDER_UNAVAILABLE, class: 'environment' });
    expect(read.value.record.exit.detail).toMatch(/rate|429|too many/i);
  });

  it('keeps a plain crash a crash', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok', { buildCommand: crashed }));
    expect(outcome).toMatchObject({ kind: 'failed', reason: 'crash' });
  });

  it('leaves a queued run\'s provider waits out of the failure streak', async () => {
    const world = botWorld();
    approveBots(world);
    for (let run = 0; run < 3; run += 1) {
      const request = { kind: 'queued' as const, requestId: `rq-wait-${run}`, source: 'webhook', firedSlot: null, prompt: '', delivery: null, conversationId: null, eventKey: `webhook:wait-${run}` };
      await runBot(world.input('manual-ok', { buildCommand: rateLimited, request }));
    }
    expect(failureStreak(world.stateRoot, IDENTITY, 'manual-ok')).toBe(0);
    await runBot(world.input('manual-ok', { buildCommand: crashed }));
    expect(failureStreak(world.stateRoot, IDENTITY, 'manual-ok')).toBe(1);
  });

  it('sends the request back with a long not-before time, no attempt counted and the cause on the request', async () => {
    const world = botWorld();
    const requestId = send(world, 'evt-provider');
    const start = Date.now();
    const report = await drain(world, { runBot: providerDown, clock: () => new Date(start) });
    if (!report.ok) throw new Error(report.reason);
    expect(report.value.lines).toMatchObject([{ requestId, outcome: 'deferred', reason: PROVIDER_UNAVAILABLE }]);
    const record = inboxRecord(world, requestId);
    expect(record.attempts).toBe(0);
    expect(record.waitCause).toBe(PROVIDER_UNAVAILABLE);
    expect(Date.parse(record.notBefore ?? '') - start).toBeGreaterThanOrEqual(PROVIDER_WAIT_MIN_MS);
  });

  it('never quarantines a request within the retry bound while the provider stays down', async () => {
    const world = botWorld();
    const requestId = send(world, 'evt-provider-long');
    let clock = Date.now();
    for (let pass = 0; pass < 6; pass += 1) {
      await drain(world, { runBot: providerDown, clock: () => new Date(clock) });
      clock = Date.parse(inboxRecord(world, requestId).notBefore ?? '');
    }
    expect(readQuarantineReasons(queueOf(world))).toEqual([]);
    expect(inboxRecord(world, requestId).attempts).toBe(0);
  });

  it('names the provider wait on the queued request\'s activity row', async () => {
    const world = botWorld();
    send(world, 'evt-provider-row');
    const start = new Date();
    await drain(world, { runBot: providerDown, clock: () => start });
    const payload = activityReport({ stateRoot: world.stateRoot, now: start });
    if (!payload.ok) throw new Error(payload.reason);
    const scheduled = payload.value.groups.find((group) => group.id === 'scheduled');
    expect(scheduled?.rows[0]).toMatchObject({ botId: 'manual-ok', reason: PROVIDER_UNAVAILABLE });
    expect(scheduled?.rows[0]?.detail).toMatch(/^waits until /);
  });

  it('keeps a chat request waiting rather than quarantining it', async () => {
    const world = botWorld();
    const requestId = send(world, 'evt-provider-chat', CHAT_SOURCE);
    const report = await drain(world, { runBot: providerDown, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(report.value.lines).toMatchObject([{ requestId, outcome: 'deferred', reason: PROVIDER_UNAVAILABLE }]);
    expect(entries(queueOf(world).inbox)).toEqual([`${requestId}.json`]);
  });
});
