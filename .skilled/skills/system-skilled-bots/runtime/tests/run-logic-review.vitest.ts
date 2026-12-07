// ───────────────────────────────────────────────────────────────────
// MODULE: Run Logic Edge Tests
// ───────────────────────────────────────────────────────────────────
//
// The edges of the run logic: a stall is not the bot's failure, a child that
// works quietly but writes to stderr is not a stalled one, a kind that writes
// nothing until it ends cannot be watched for a stall, a provider wait on a
// run with no queue behind it still counts and still tells, `bots stop`
// names how the run really ended, a continuation is not refused by a run
// that is only older, a resumed continuation keeps its series, and `bots
// runs show` stays within the checkout's own repository and outside a bot run.

import { mkdirSync, readdirSync, readFileSync, renameSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { parseDefinition } from '../lib/definition.js';
import { resolveDeliveryEntries } from '../lib/delivery.js';
import { readNeedsYouItem, writeNeedsYouItem } from '../lib/needs-you.js';
import { failureStreak } from '../lib/routine-state.js';
import { stopOutcomeLine } from '../lib/run-control.js';
import { CONTINUE_SOURCE, runBot } from '../lib/runner.js';
import { PROVIDER_UNAVAILABLE, STALLED } from '../lib/run-record.js';
import { identityStatePaths } from '../lib/state-root.js';
import { queueOf } from './queue-support.js';
import { approveBots, botWorld, IDENTITY, runCli, writeBot } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { CommandBuilder } from '../lib/dispatch.js';
import type { QueuedRequest } from '../lib/request-record.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

const silent: CommandBuilder = () => ({ command: process.execPath, args: ['-e', "process.on('SIGTERM', () => process.exit(1)); setTimeout(() => {}, 60_000)"] });
/** A child that writes nothing to stdout but reports progress on stderr every 100 ms for 2.5 s, then answers. */
const quietWorker: CommandBuilder = () => ({
  command: process.execPath,
  args: ['-e', "let n = 0; const t = setInterval(() => { process.stderr.write('working ' + (n++) + '\\n'); if (n > 25) { clearInterval(t); process.stdout.write('done'); } }, 100)"],
});
const rateLimited: CommandBuilder = () => ({ command: process.execPath, args: ['-e', "process.stderr.write('Error: 429 Too Many Requests: rate limit reached\\n'); process.exit(1)"] });
const answers: CommandBuilder = () => ({ command: process.execPath, args: ['-e', "process.stdout.write('Tidied.')"] });

function stallBot(world: BotWorld, id = 'stall-bot', kind = 'cli-codex'): void {
  writeBot(world, id, ['---', `id: ${id}`, 'trigger: {kind: manual}', `runtime: {kind: ${kind}}`, 'isolation: shared', 'stall_minutes: 2', '---', 'Work quietly.', ''].join('\n'));
}

function inbox(world: BotWorld): QueuedRequest[] {
  const folder = queueOf(world).inbox;
  let names: string[] = [];
  try {
    names = readdirSync(folder).filter((name) => name.endsWith('.json'));
  } catch {
    names = [];
  }
  return names.map((name) => JSON.parse(readFileSync(join(folder, name), 'utf8')) as QueuedRequest);
}

describe('the stall watchdog', () => {
  it('keeps a stalled run out of the failure streak', async () => {
    const world = botWorld();
    stallBot(world);
    // One budget minute lasts 200 ms here, so the bound is 400 ms of silence.
    const outcome = await runBot(world.input('stall-bot', { buildCommand: silent, controlPollMs: 50, minuteMs: 200 }));
    expect(outcome).toMatchObject({ kind: 'failed', reason: STALLED });
    expect(failureStreak(world.stateRoot, IDENTITY, 'stall-bot')).toBe(0);
  }, 60_000);

  it('does not end a run whose child works quietly and reports on stderr', async () => {
    const world = botWorld();
    stallBot(world);
    const outcome = await runBot(world.input('stall-bot', { buildCommand: quietWorker, controlPollMs: 50, minuteMs: 200 }));
    // The outcome is the message, so a failure names its reason and detail instead of the kind alone.
    expect(outcome, JSON.stringify(outcome)).toMatchObject({ kind: 'completed' });
  }, 60_000);

  it('refuses a stall bound for a kind that writes nothing until it ends', () => {
    const body = (kind: string) => ['---', 'id: x', 'trigger: {kind: manual}', `runtime: {kind: ${kind}}`, 'sandbox: read-only', 'stall_minutes: 5', '---', 'Work.', ''].join('\n');
    expect(parseDefinition(body('cli-pi'))).toMatchObject({ ok: false, reason: 'stall_minutes-unsupported' });
    expect(parseDefinition(body('cli-claude-code')).ok).toBe(true);
  });
});

describe('a provider wait with no queue behind it', () => {
  it('counts toward the streak and tells the failure targets on a manual run', async () => {
    const world = botWorld();
    for (let run = 0; run < 2; run += 1) await runBot(world.input('manual-ok', { buildCommand: rateLimited }));
    expect(failureStreak(world.stateRoot, IDENTITY, 'manual-ok')).toBe(2);
    const exit = { reason: PROVIDER_UNAVAILABLE, class: 'environment' as const, needsYouItemId: null };
    const delivery = { mode: 'targets' as const, targets: ['desktop:team'], onFailure: ['desktop:oncall'] };
    expect(resolveDeliveryEntries(delivery, exit, null, 1, false, false)).toEqual([{ channel: 'desktop', target: 'desktop:oncall', state: 'queued', evidence: null }]);
    expect(resolveDeliveryEntries(delivery, exit, null, null, false, true)).toMatchObject([{ state: 'not-attempted', evidence: PROVIDER_UNAVAILABLE }]);
  });

  it('stays out of the streak on a queued run, which the queue retries', async () => {
    const world = botWorld();
    approveBots(world);
    const queued = { kind: 'queued' as const, requestId: 'rq-provider', source: 'webhook', firedSlot: null, prompt: '', delivery: null, conversationId: null, eventKey: 'webhook:evt-1' };
    const outcome = await runBot(world.input('manual-ok', { buildCommand: rateLimited, request: queued }));
    expect(outcome).toMatchObject({ kind: 'failed', reason: PROVIDER_UNAVAILABLE });
    expect(failureStreak(world.stateRoot, IDENTITY, 'manual-ok')).toBe(0);
  });
});

describe('bots stop names how the run ended', () => {
  it('says stopped only for a run the stop ended', async () => {
    const world = botWorld();
    const done = await runBot(world.input('manual-ok', { buildCommand: answers }));
    if (done.runId === null) throw new Error('no run id');
    expect(stopOutcomeLine(world.stateRoot, IDENTITY, 'manual-ok', done.runId)).toBe(`bots: manual-ok run ${done.runId} ended converged before the stop`);
  });
});

describe('until continuation series', () => {
  function continuingBot(): string {
    return ['---', 'id: tidy', 'routine:', '  what: the tidy notes', '  starts:', '    - {kind: manual}', '  does: act', '  until: the notes are tidy', '  until_check: exit 1', '  continue: 3', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Tidy the notes folder.', ''].join('\n');
  }

  it('runs a continuation whose bot last recorded an older run than the one it continues', async () => {
    const world = botWorld();
    writeBot(world, 'tidy', continuingBot());
    approveBots(world);
    const first = await runBot(world.input('tidy', { buildCommand: answers }));
    if (first.runId === null) throw new Error('no run id');
    // A continuation keyed after a run newer than the one the routine state holds: the race
    // where a drain claims it before the run that queued it has recorded itself.
    const newer = `${first.runId.slice(0, 1)}9${first.runId.slice(2)}`;
    const request = { kind: 'queued' as const, requestId: 'rq-race', source: CONTINUE_SOURCE, firedSlot: null, prompt: '', delivery: null, conversationId: null, eventKey: `${CONTINUE_SOURCE}:${first.runId}:1:${newer}` };
    const outcome = await runBot(world.input('tidy', { buildCommand: answers, request }));
    expect(outcome.kind).toBe('completed');
  });

  it('carries the series through a parked continuation and its resume', async () => {
    const world = botWorld();
    writeBot(world, 'tidy', continuingBot());
    approveBots(world);
    const root = await runBot(world.input('tidy', { buildCommand: answers }));
    const [one] = inbox(world);
    if (one === undefined || root.runId === null) throw new Error('no continuation queued');
    const ask: CommandBuilder = () => ({ command: process.execPath, args: ['-e', "process.stdout.write('[NEEDS-DECISION] Delete the stale notes?\\n')"] });
    const parked = await runBot(world.input('tidy', {
      buildCommand: ask,
      request: { kind: 'queued', requestId: one.id, source: one.source, firedSlot: null, prompt: one.prompt, delivery: null, conversationId: null, eventKey: one.idempotencyKey },
    }));
    if (parked.kind !== 'awaiting-decision') throw new Error(`expected a parked run, got ${parked.kind}`);
    const item = readNeedsYouItem(world.stateRoot, IDENTITY, parked.itemId);
    if (!item.ok) throw new Error(item.reason);
    const answeredAt = new Date().toISOString();
    writeNeedsYouItem(world.stateRoot, { ...item.value, answer: { text: 'keep them', answeredAt, by: 'ada', scope: 'once' }, grants: item.value.grants === null || item.value.grants === undefined ? null : { ...item.value.grants, scope: 'once', grantedBy: 'ada', grantedAt: answeredAt } });
    const resumed = await runBot(world.input('tidy', { buildCommand: answers, request: { kind: 'resume', requestId: 'rq-resume', itemId: parked.itemId } }));
    expect(resumed.kind).toBe('completed');
    const keys = inbox(world).filter((request) => request.id !== one.id).map((request) => request.idempotencyKey);
    expect(keys).toEqual([`${CONTINUE_SOURCE}:${root.runId}:2:${resumed.runId}`]);
  });
});

describe('bots runs show', () => {
  it('refuses a run of another repository unless --all is passed', async () => {
    const world = botWorld();
    const done = await runBot(world.input('manual-ok', { buildCommand: answers }));
    if (done.runId === null) throw new Error('no run id');
    const own = runCli(world, ['runs', 'show', done.runId]);
    expect(own.status, own.stderr).toBe(0);
    // Move the record under another identity of the same state root.
    const other = identityStatePaths(world.stateRoot, 'other/repo').records;
    mkdirSync(other, { recursive: true });
    renameSync(join(identityStatePaths(world.stateRoot, IDENTITY).records, `${done.runId}.json`), join(other, `${done.runId}.json`));
    const scoped = runCli(world, ['runs', 'show', done.runId]);
    expect(scoped.status).toBe(4);
    expect(scoped.stderr).toContain('run-unknown');
  });

  it('is refused inside a bot run', () => {
    const world = botWorld();
    const run = runCli({ ...world, env: { ...world.env, SKILLED_BOT_RUN_ID: 'r-child' } }, ['runs', 'show', '20261205T000000Z-00000000']);
    expect(run.status).toBe(2);
    expect(run.stderr).toContain('child-read-refused');
  });
});
