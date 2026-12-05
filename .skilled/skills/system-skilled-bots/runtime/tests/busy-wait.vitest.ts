// ───────────────────────────────────────────────────────────────────
// MODULE: Busy Bot Wait Tests
// ───────────────────────────────────────────────────────────────────
//
// A bot inside a long run holds its lease, and launchd starts the drain
// again every 60 seconds while the inbox holds a file. A busy bot is not a
// failure: the request goes back with a not-before time and no attempt
// counted, the drain leaves it alone until that time, and only its age can
// end its wait. A failed run goes back with a growing delay as well.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { CHAT_SOURCE } from '../lib/conversation.js';
import { enqueueFromCheckout, readQuarantineReasons } from '../lib/request-queue.js';
import { drain, entries, queueOf } from './queue-support.js';
import { botWorld } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { RunOutcome } from '../lib/runner.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

const MINUTE = 60_000;

const busy = async (): Promise<RunOutcome> => ({ kind: 'refused', cause: 'lease-held', detail: 'held by pid 1', runId: 'run-busy', recordPath: null, itemId: null });

function send(world: BotWorld, eventId: string, source = 'webhook') {
  const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source, eventId }, world.env);
  if (!sent.ok) throw new Error(sent.reason);
  return sent.value.requestId;
}

function inboxRecord(world: BotWorld, requestId: string): { attempts: number; notBefore?: string; deferrals?: number } {
  return JSON.parse(readFileSync(join(queueOf(world).inbox, `${requestId}.json`), 'utf8'));
}

describe('a busy bot is not a failure', () => {
  it('keeps a webhook request for a bot inside a long run waiting, never quarantined within minutes', async () => {
    const world = botWorld();
    const requestId = send(world, 'evt-busy');
    let clock = Date.now();
    // Ten launchd restarts of the drain, one minute apart, while the bot's run goes on.
    for (let pass = 0; pass < 10; pass += 1) {
      const report = await drain(world, { runBot: busy, clock: () => new Date(clock) });
      if (!report.ok) throw new Error(report.reason);
      clock += MINUTE;
    }
    expect(readQuarantineReasons(queueOf(world))).toEqual([]);
    expect(entries(queueOf(world).inbox)).toEqual([`${requestId}.json`]);
    expect(inboxRecord(world, requestId).attempts).toBe(0);
  });

  it('keeps a chat request waiting on its first lease-held instead of quarantining it', async () => {
    const world = botWorld();
    const requestId = send(world, 'evt-chat', CHAT_SOURCE);
    const report = await drain(world, { runBot: busy, clock: () => new Date() });
    if (!report.ok) throw new Error(report.reason);
    expect(report.value.lines).toMatchObject([{ requestId, outcome: 'deferred', reason: 'lease-held' }]);
    expect(readQuarantineReasons(queueOf(world))).toEqual([]);
    expect(entries(queueOf(world).inbox)).toEqual([`${requestId}.json`]);
  });

  it('skips a deferred request until its not-before time, then runs it', async () => {
    const world = botWorld();
    const requestId = send(world, 'evt-later');
    const start = Date.now();
    await drain(world, { runBot: busy, clock: () => new Date(start) });
    const notBefore = Date.parse(inboxRecord(world, requestId).notBefore ?? '');
    expect(notBefore).toBeGreaterThan(start);
    let calls = 0;
    const completed = async (): Promise<RunOutcome> => {
      calls += 1;
      return { kind: 'completed', runId: 'run-done', recordPath: null, answer: null };
    };
    const early = await drain(world, { runBot: completed, clock: () => new Date(notBefore - 1) });
    if (!early.ok) throw new Error(early.reason);
    expect(calls).toBe(0);
    expect(early.value.lines).toEqual([]);
    const due = await drain(world, { runBot: completed, clock: () => new Date(notBefore) });
    if (!due.ok) throw new Error(due.reason);
    expect(calls).toBe(1);
    expect(entries(queueOf(world).done)).toEqual([`${requestId}.json`]);
  });

  it('grows the wait with each deferral and counts no attempt', async () => {
    const world = botWorld();
    const requestId = send(world, 'evt-grow');
    let clock = Date.now();
    const waits: number[] = [];
    for (let pass = 0; pass < 4; pass += 1) {
      await drain(world, { runBot: busy, clock: () => new Date(clock) });
      const record = inboxRecord(world, requestId);
      const notBefore = Date.parse(record.notBefore ?? '');
      waits.push(notBefore - clock);
      expect(record.attempts).toBe(0);
      expect(record.deferrals).toBe(pass + 1);
      clock = notBefore;
    }
    for (let index = 1; index < waits.length; index += 1) expect(waits[index]).toBeGreaterThan(waits[index - 1] as number);
  });

  it('ends a wait that has lasted past the age bound in quarantine under its own reason', async () => {
    const world = botWorld();
    const requestId = send(world, 'evt-old');
    const later = Date.now() + 7 * 60 * MINUTE;
    const report = await drain(world, { runBot: busy, clock: () => new Date(later) });
    if (!report.ok) throw new Error(report.reason);
    expect(readQuarantineReasons(queueOf(world))).toMatchObject([{ requestId, reason: 'wait-bound', detail: 'lease-held after 0 deferrals' }]);
  });

  it('gives a failed run a not-before time too, and still counts its attempt', async () => {
    const world = botWorld();
    const requestId = send(world, 'evt-fail');
    const start = Date.now();
    const failing = async (): Promise<RunOutcome> => ({ kind: 'failed', reason: 'error', class: 'environment', runId: 'run-fail', recordPath: null, recursionGuard: false });
    await drain(world, { runBot: failing, clock: () => new Date(start) });
    const record = inboxRecord(world, requestId);
    expect(record.attempts).toBe(1);
    expect(Date.parse(record.notBefore ?? '')).toBeGreaterThan(start);
  });
});
