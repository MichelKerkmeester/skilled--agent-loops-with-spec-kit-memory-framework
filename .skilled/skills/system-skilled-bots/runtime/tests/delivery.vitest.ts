// ───────────────────────────────────────────────────────────────────
// MODULE: Delivery Tests
// ───────────────────────────────────────────────────────────────────
//
// Every send goes to a stub sender that counts its calls. No test reaches
// the real desktop channel, so no notice is ever shown.

import { chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, symlinkSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { answerItem } from '../lib/answer.js';
import { noticeKey, readQueueEntry } from '../lib/channel-queue.js';
import { appendMessage, CHAT_SOURCE, conversationFile, humanMessage, removeConversation } from '../lib/conversation.js';
import { createDesktopSender, deliverRecord, NO_SEND_ENTRY, QUIET_FAILURE_EVIDENCE, resolveDeliveryEntries } from '../lib/delivery.js';
import { holdForBot, listNeedsYouItems } from '../lib/needs-you.js';
import { readRunRecord, writeRunRecord } from '../lib/run-record.js';
import { failureNoticeQuestion, readRoutineState } from '../lib/routine-state.js';
import { enqueueFromCheckout, queuePaths } from '../lib/request-queue.js';
import { runBot } from '../lib/runner.js';
import { deliveryClaimFolder, generationStampFile, identityStatePaths, recordFile } from '../lib/state-root.js';
import { readSwitch, setSwitch } from '../lib/switches.js';
import { cleanupTemp, tempDir, writeConfig } from './support.js';
import { approveBots, botWorld, IDENTITY, writeBot } from './runner-support.js';
import { drain } from './queue-support.js';

import type { DeliveryMessage, DeliverySenders, SendResult } from '../lib/delivery.js';
import type { RunExit, RunRecord } from '../lib/run-record.js';
import type { BotWorld } from './runner-support.js';

// A pass-through wrapper: the real readdirSync still runs, and the spy only
// counts how often a folder was listed.
vi.mock('node:fs', async (importOriginal) => {
  const actual = await importOriginal<typeof import('node:fs')>();
  return { ...actual, readdirSync: vi.fn(actual.readdirSync) };
});

/** How many times the records folder of the world's identity was listed since the last clear. */
function recordListings(world: BotWorld): number {
  const folder = identityStatePaths(world.stateRoot, IDENTITY).records;
  return vi.mocked(readdirSync).mock.calls.filter((call) => call[0] === folder).length;
}

afterEach(cleanupTemp);

const HALF_PROVISIONED_STUB = resolve(import.meta.dirname, 'fixtures', 'naming-stub', 'half-provisioned.sh');

const completed: RunExit = { reason: 'converged', class: null, needsYouItemId: null, refusal: null };
const failed: RunExit = { reason: 'error', class: 'author', needsYouItemId: null, refusal: null };

/** A stub desktop sender that records every message and answers as told. */
function stubSender(answer: () => SendResult) {
  const messages: DeliveryMessage[] = [];
  const senders: DeliverySenders = {
    desktop: (message) => {
      messages.push(message);
      return answer();
    },
  };
  return { messages, senders };
}

function recordOf(world: BotWorld, runId: string | null): RunRecord {
  const read = readRunRecord(world.stateRoot, IDENTITY, runId as string);
  if (!read.ok) throw new Error(read.reason);
  return read.value.record;
}

function bot(id: string, delivery: string, stub = ''): string {
  return `---\nid: ${id}\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: ${delivery}\n---\nReport on the notes folder.\n${stub}`;
}

describe('target resolution', () => {
  it('writes not-attempted for local-only, an empty list and a refusal that is not a failure', () => {
    expect(resolveDeliveryEntries({ mode: 'local-only' }, completed)).toEqual([NO_SEND_ENTRY]);
    expect(resolveDeliveryEntries({ mode: 'targets', targets: [], onFailure: null }, completed)).toEqual([NO_SEND_ENTRY]);
    const paused: RunExit = { reason: 'userPaused', class: null, needsYouItemId: null, refusal: { cause: 'paused', itemId: null, detail: null } };
    expect(resolveDeliveryEntries({ mode: 'targets', targets: ['desktop'], onFailure: null }, paused)).toEqual([NO_SEND_ENTRY]);
    expect(resolveDeliveryEntries(null, failed)).toEqual([NO_SEND_ENTRY]);
  });

  it('picks the failure override on a failed run and the target list otherwise', () => {
    const delivery = { mode: 'targets' as const, targets: ['desktop:team'], onFailure: ['desktop:oncall', 'desktop:oncall'] };
    expect(resolveDeliveryEntries(delivery, failed)).toEqual([{ channel: 'desktop', target: 'desktop:oncall', state: 'queued', evidence: null }]);
    expect(resolveDeliveryEntries(delivery, completed)).toEqual([{ channel: 'desktop', target: 'desktop:team', state: 'queued', evidence: null }]);
    expect(resolveDeliveryEntries({ mode: 'targets', targets: ['email:ops'], onFailure: null }, completed)).toEqual([
      { channel: 'email', target: 'email:ops', state: 'not-attempted', evidence: 'channel-unsupported' },
    ]);
  });
});

describe('IO-03 one failure notice per streak', () => {
  it('queues one failure entry over three failed runs with an onFailure target', () => {
    const delivery = { mode: 'targets' as const, targets: ['desktop:team'], onFailure: ['desktop:oncall'] };
    const runs = [1, 2, 3].map((streak) => resolveDeliveryEntries(delivery, failed, null, streak));
    const queued = runs.flat().filter((entry) => entry.state === 'queued');
    expect(queued).toHaveLength(1);
    expect(queued[0]?.target).toBe('desktop:oncall');
    expect(runs[1]).toEqual([{ ...NO_SEND_ENTRY, evidence: QUIET_FAILURE_EVIDENCE }]);
    expect(runs[2]).toEqual([{ ...NO_SEND_ENTRY, evidence: QUIET_FAILURE_EVIDENCE }]);
  });

  it('never quiets a refusal that carries a class', () => {
    const refusedExit: RunExit = { reason: 'posture-refused', class: 'author', needsYouItemId: null, refusal: { cause: 'posture-refused', itemId: null, detail: null } };
    expect(resolveDeliveryEntries({ mode: 'targets', targets: ['desktop:team'], onFailure: ['desktop:oncall'] }, refusedExit, null, 3)).toEqual([
      { channel: 'desktop', target: 'desktop:oncall', state: 'queued', evidence: null },
    ]);
  });

  it('keeps the asking chat, every success send and a null streak', () => {
    const delivery = { mode: 'targets' as const, targets: ['desktop:team'], onFailure: ['desktop:oncall'] };
    const asked = resolveDeliveryEntries(delivery, failed, 'telegram:42', 3);
    expect(asked).toHaveLength(1);
    expect(asked[0]).toMatchObject({ channel: 'telegram', state: 'queued' });
    expect(resolveDeliveryEntries(delivery, completed, null, 3)).toEqual([{ channel: 'desktop', target: 'desktop:team', state: 'queued', evidence: null }]);
    expect(resolveDeliveryEntries(delivery, failed, null, null)).toEqual([{ channel: 'desktop', target: 'desktop:oncall', state: 'queued', evidence: null }]);
  });

  it('sends a chat run its reply alone, and a failed chat run also to the failure targets, which carry no chat text', () => {
    const delivery = { mode: 'targets' as const, targets: ['desktop:team'], onFailure: ['desktop:oncall'] };
    expect(resolveDeliveryEntries(delivery, completed, 'telegram:42', null).map((entry) => entry.target)).toEqual(['telegram:42']);
    expect(resolveDeliveryEntries(delivery, failed, 'telegram:42', null).map((entry) => entry.target)).toEqual(['telegram:42', 'desktop:oncall']);
    const noOverride = { mode: 'targets' as const, targets: ['desktop:team'], onFailure: null };
    expect(resolveDeliveryEntries(noOverride, failed, 'telegram:42', null).map((entry) => entry.target)).toEqual(['telegram:42']);
  });

  it('sends one failure notice over three failed runs of one bot and records each as the last run', async () => {
    const world = botWorld();
    writeBot(world, 'notify-crash', bot('notify-crash', '{targets: [desktop:team], onFailure: [desktop:oncall]}', 'STUB:exit=4\n'));
    const { messages, senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    const first = await runBot(world.input('notify-crash', { senders }));
    const second = await runBot(world.input('notify-crash', { senders }));
    const third = await runBot(world.input('notify-crash', { senders }));
    for (const outcome of [first, second, third]) expect(outcome.kind).toBe('failed');
    expect(messages).toHaveLength(1);
    expect(messages[0]?.target).toBe('desktop:oncall');
    expect(recordOf(world, second.runId).delivery).toEqual([{ ...NO_SEND_ENTRY, evidence: QUIET_FAILURE_EVIDENCE }]);
    expect(recordOf(world, third.runId).delivery).toEqual([{ ...NO_SEND_ENTRY, evidence: QUIET_FAILURE_EVIDENCE }]);
    const state = readRoutineState(world.stateRoot, IDENTITY, 'notify-crash').state;
    expect(state.lastRunId).toBe(third.runId);
    expect(state.lastRunOutcome).toBe('failed');
  }, 60_000);

  it('lists the records folder zero times for a completed run and a paused refusal', async () => {
    const world = botWorld();
    writeBot(world, 'notify-ok', bot('notify-ok', '{targets: [desktop]}'));
    const { senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    vi.mocked(readdirSync).mockClear();
    const done = await runBot(world.input('notify-ok', { senders }));
    expect(done.kind).toBe('completed');
    expect(recordListings(world)).toBe(0);

    // A paused run is refused before dispatch, so no streak is read for it either.
    setSwitch(world.stateRoot, IDENTITY, 'notify-ok', 'paused');
    vi.mocked(readdirSync).mockClear();
    const paused = await runBot(world.input('notify-ok', { senders }));
    expect(paused.kind).toBe('refused');
    expect(recordListings(world)).toBe(0);
  }, 60_000);

  it('tells the second failure when the first notice failed to send', async () => {
    const world = botWorld();
    writeBot(world, 'notify-crash', bot('notify-crash', '{targets: [desktop:team], onFailure: [desktop:oncall]}', 'STUB:exit=4\n'));
    let calls = 0;
    const { messages, senders } = stubSender(() => {
      calls += 1;
      return calls === 1 ? { outcome: 'failed', evidence: 'stub down' } : { outcome: 'attempted', evidence: null };
    });
    const first = await runBot(world.input('notify-crash', { senders }));
    const second = await runBot(world.input('notify-crash', { senders }));
    const third = await runBot(world.input('notify-crash', { senders }));
    for (const outcome of [first, second, third]) expect(outcome.kind).toBe('failed');

    // The first notice never reached anyone, so the streak counts as untold and the second failure tells again.
    expect(messages).toHaveLength(2);
    expect(recordOf(world, second.runId).delivery).toEqual([{ channel: 'desktop', target: 'desktop:oncall', state: 'attempted', evidence: null }]);
    expect(recordOf(world, third.runId).delivery).toEqual([{ ...NO_SEND_ENTRY, evidence: QUIET_FAILURE_EVIDENCE }]);
  }, 60_000);

  it('queues one chat notice over three failed runs before any drain', async () => {
    const world = botWorld();
    writeBot(world, 'chat-crash', bot('chat-crash', '{targets: [telegram:42]}', 'STUB:exit=4\n'));
    const first = await runBot(world.input('chat-crash'));
    const second = await runBot(world.input('chat-crash'));
    const third = await runBot(world.input('chat-crash'));
    for (const outcome of [first, second, third]) expect(outcome.kind).toBe('failed');
    // No drain runs, so the first notice still reads queued, and it already counts as told.
    expect(recordOf(world, first.runId).delivery).toHaveLength(1);
    expect(recordOf(world, first.runId).delivery[0]).toMatchObject({ channel: 'telegram', state: 'queued' });
    expect(recordOf(world, second.runId).delivery).toEqual([{ ...NO_SEND_ENTRY, evidence: QUIET_FAILURE_EVIDENCE }]);
    expect(recordOf(world, third.runId).delivery).toEqual([{ ...NO_SEND_ENTRY, evidence: QUIET_FAILURE_EVIDENCE }]);
  }, 60_000);

  it('never sends again after an uncertain first notice', async () => {
    const world = botWorld();
    writeBot(world, 'notify-crash', bot('notify-crash', '{targets: [desktop:team], onFailure: [desktop:oncall]}', 'STUB:exit=4\n'));
    let calls = 0;
    const { messages, senders } = stubSender(() => {
      calls += 1;
      return calls === 1 ? { outcome: 'uncertain', evidence: 'osascript ended by SIGTERM' } : { outcome: 'attempted', evidence: null };
    });
    const first = await runBot(world.input('notify-crash', { senders }));
    const second = await runBot(world.input('notify-crash', { senders }));
    const third = await runBot(world.input('notify-crash', { senders }));
    for (const outcome of [first, second, third]) expect(outcome.kind).toBe('failed');
    // An uncertain send may have reached the operator, so the streak counts as told.
    expect(messages).toHaveLength(1);
  }, 60_000);

  it('raises one inbox notice for a local-only bot and keeps it running', async () => {
    const world = botWorld();
    writeBot(world, 'local-crash', bot('local-crash', 'local-only', 'STUB:exit=4\n'));
    const first = await runBot(world.input('local-crash'));
    const second = await runBot(world.input('local-crash'));
    expect(first.kind).toBe('failed');
    expect(second.kind).toBe('failed');

    const firstRunId = first.runId as string;
    const items = listNeedsYouItems(world.stateRoot, IDENTITY).items;
    expect(items).toHaveLength(1);
    const notice = items[0]?.item;
    expect(notice?.kind).toBe('failure-notice');
    expect(notice?.id).toBe(firstRunId);
    expect(notice?.question).toBe(failureNoticeQuestion('local-crash', recordOf(world, firstRunId).exit.reason, firstRunId));
    // A failure notice asks for a look and never for an answer, so it holds no bot.
    expect(holdForBot(world.stateRoot, IDENTITY, 'local-crash')).toBeNull();
  }, 60_000);
});

describe('IO-21 fatigue threshold through the runner', () => {
  it('switches a bot off at the repository threshold', async () => {
    const world = botWorld();
    writeConfig(world.checkoutRoot, { identity: IDENTITY, fatigueThreshold: 2 });
    writeBot(world, 'notify-crash', bot('notify-crash', '{targets: [desktop:team], onFailure: [desktop:oncall]}', 'STUB:exit=4\n'));
    const { messages, senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    const first = await runBot(world.input('notify-crash', { senders }));
    const second = await runBot(world.input('notify-crash', { senders }));
    for (const outcome of [first, second]) expect(outcome.kind).toBe('failed');

    // The failure that stops the bot tells its declared failure targets, so the channel hears the stop.
    expect(messages).toHaveLength(2);
    expect(messages[1]?.target).toBe('desktop:oncall');
    expect(readSwitch(world.stateRoot, IDENTITY, 'notify-crash', 'disabled')).not.toBeNull();
    const open = listNeedsYouItems(world.stateRoot, IDENTITY).items.filter((listing) => listing.state === 'open');
    expect(open).toHaveLength(1);
    expect(open[0]?.item.question.startsWith('This bot failed 2 runs')).toBe(true);
  }, 60_000);
});

describe('desktop channel', () => {
  // An absolute stub path, so no test can resolve the real osascript.
  const STUB = resolve(import.meta.dirname, 'fixtures', 'osascript-stub.sh');

  it('hands title and body over as separate arguments and claims only attempted', () => {
    const log = `${tempDir('bots-osa-')}/argv.log`;
    process.env.OSASCRIPT_STUB_LOG = log;
    process.env.OSASCRIPT_STUB_EXIT = '0';
    try {
      const sent = createDesktopSender(STUB)({ channel: 'desktop', target: 'desktop', title: 'Skilled bot x', body: 'Run r1: "quoted" & done' });
      expect(sent).toEqual({ outcome: 'attempted', evidence: 'osascript exit 0' });
      const argv = readFileSync(log, 'utf8').split('\n--\n').filter((entry) => entry !== '');
      expect(argv.slice(-2)).toEqual(['Skilled bot x', 'Run r1: "quoted" & done']);
      expect(argv.join(' ')).not.toContain('"quoted" & done"');

      process.env.OSASCRIPT_STUB_EXIT = '1';
      expect(createDesktopSender(STUB)({ channel: 'desktop', target: 'desktop', title: 't', body: 'b' })).toEqual({
        outcome: 'failed',
        evidence: 'osascript exit 1',
      });
    } finally {
      delete process.env.OSASCRIPT_STUB_LOG;
      delete process.env.OSASCRIPT_STUB_EXIT;
    }
  });
});

describe('delivery through the runner', () => {
  it('writes the terminal record before the first send and records a desktop notice as attempted, never delivered', async () => {
    const world = botWorld();
    writeBot(world, 'notify-ok', bot('notify-ok', '{targets: [desktop]}'));
    const seen: Array<{ reason: string; state: string }> = [];
    const { messages, senders } = stubSender(() => ({ outcome: 'acknowledged', evidence: 'stub' }));
    const wrapped: DeliverySenders = {
      desktop: (message) => {
        // The record on disk at send time is already terminal, with this send claimed.
        const runId = /^Run (\S+):/.exec(message.body)?.[1] ?? '';
        const onDisk = JSON.parse(readFileSync(recordFile(world.stateRoot, IDENTITY, runId), 'utf8')) as RunRecord;
        seen.push({ reason: onDisk.exit.reason, state: onDisk.delivery[0]?.state ?? '' });
        return (senders.desktop as (m: DeliveryMessage) => SendResult)(message);
      },
    };
    const outcome = await runBot(world.input('notify-ok', { senders: wrapped }));
    expect(outcome.kind).toBe('completed');
    expect(seen).toEqual([{ reason: 'converged', state: 'claimed' }]);
    const rec = recordOf(world, outcome.runId);
    expect(rec.exit.reason).toBe('converged');
    expect(rec.delivery).toEqual([{ channel: 'desktop', target: 'desktop', state: 'attempted', evidence: 'stub' }]);
    expect(messages).toHaveLength(1);
    expect(messages[0]?.title).toBe('Skilled bot notify-ok');
    expect(messages[0]?.body).toContain(`Run ${outcome.runId}: completed`);
  });

  it('stores an uncertain send as unknown, sends once and never retries it, and leaves the run outcome alone', async () => {
    const world = botWorld();
    writeBot(world, 'notify-unsure', bot('notify-unsure', '{targets: [desktop]}'));
    let calls = 0;
    const senders: DeliverySenders = {
      desktop: () => {
        calls += 1;
        throw new Error('connection dropped after write');
      },
    };
    const outcome = await runBot(world.input('notify-unsure', { senders }));
    expect(outcome.kind).toBe('completed');
    const rec = recordOf(world, outcome.runId);
    expect(rec.exit).toMatchObject({ reason: 'converged', class: null });
    expect(rec.delivery).toHaveLength(1);
    expect(rec.delivery[0]).toMatchObject({ state: 'unknown' });
    expect(calls).toBe(1);

    const again = deliverRecord({ stateRoot: world.stateRoot, identity: IDENTITY, runId: outcome.runId as string, senders });
    expect(again).toMatchObject({ ok: true, value: { sends: 0 } });
    expect(calls).toBe(1);
    expect(recordOf(world, outcome.runId).delivery[0]?.state).toBe('unknown');
  });

  it('notes a refused record rewrite in the claim file and advances the generation stamp once per pass', async () => {
    const world = botWorld();
    writeBot(world, 'notify-stamp', bot('notify-stamp', '{targets: [desktop]}'));
    const { messages, senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    const outcome = await runBot(world.input('notify-stamp', { senders }));
    const runId = outcome.runId as string;
    // Queue one more target by hand, then make the records folder refuse every write.
    const queued = { ...recordOf(world, runId), delivery: [{ channel: 'desktop', target: 'desktop:later', state: 'queued' as const, evidence: null }] };
    expect(writeRunRecord(world.stateRoot, queued).ok).toBe(true);
    const stamp = () => JSON.parse(readFileSync(generationStampFile(world.stateRoot, IDENTITY), 'utf8')).generation as number;
    const before = stamp();
    const records = dirname(recordFile(world.stateRoot, IDENTITY, runId));
    chmodSync(records, 0o500);
    let pass;
    try {
      pass = deliverRecord({ stateRoot: world.stateRoot, identity: IDENTITY, runId, senders });
    } finally {
      chmodSync(records, 0o700);
    }
    expect(pass).toMatchObject({ ok: true, value: { sends: 1 } });
    expect(messages.map((message) => message.target)).toEqual(['desktop', 'desktop:later']);
    expect(stamp()).toBe(before + 1);
    const claims = readdirSync(deliveryClaimFolder(world.stateRoot, IDENTITY)).map(
      (name) => JSON.parse(readFileSync(join(deliveryClaimFolder(world.stateRoot, IDENTITY), name), 'utf8')) as { target: string; state: string; evidence: string | null },
    );
    const later = claims.find((claim) => claim.target === 'desktop:later');
    expect(later).toMatchObject({ state: 'attempted', evidence: expect.stringMatching(/^record write failed: as claimed: .*EACCES.*; as attempted: .*EACCES/) });
    // The record on disk still says queued, and the claim file is what stops a second send.
    expect(recordOf(world, runId).delivery[0]?.state).toBe('queued');
    expect(deliverRecord({ stateRoot: world.stateRoot, identity: IDENTITY, runId, senders })).toMatchObject({ ok: true, value: { sends: 0 } });
    expect(messages).toHaveLength(2);
    expect(stamp()).toBe(before + 2);
  });

  it('sends a failed run to its failure override', async () => {
    const world = botWorld();
    writeBot(world, 'notify-crash', bot('notify-crash', '{targets: [desktop:team], onFailure: [desktop:oncall]}', 'STUB:exit=4\n'));
    const { messages, senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    const outcome = await runBot(world.input('notify-crash', { senders }));
    expect(outcome.kind).toBe('failed');
    expect(recordOf(world, outcome.runId).delivery).toEqual([{ channel: 'desktop', target: 'desktop:oncall', state: 'attempted', evidence: null }]);
    expect(messages.map((message) => message.target)).toEqual(['desktop:oncall']);
    expect(messages[0]?.body).toMatch(/: failed \(/);
  });

  it('sends one needs-you notice per target, keyed by the item id, and nothing on a second pass', async () => {
    const world = botWorld();
    writeBot(
      world,
      'notify-ask',
      bot('notify-ask', '{targets: [desktop, desktop:phone]}', 'STUB:decide=Merge the fix branch or open a PR?\nSTUB:option=merge\n'),
    );
    const { messages, senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    const outcome = await runBot(world.input('notify-ask', { senders }));
    expect(outcome.kind).toBe('awaiting-decision');
    const itemId = outcome.kind === 'awaiting-decision' ? outcome.itemId : '';
    const rec = recordOf(world, outcome.runId);
    expect(rec.delivery).toEqual([
      { channel: 'desktop', target: 'desktop', state: 'attempted', evidence: null, itemId },
      { channel: 'desktop', target: 'desktop:phone', state: 'attempted', evidence: null, itemId },
    ]);
    expect(messages.map((message) => message.target)).toEqual(['desktop', 'desktop:phone']);
    for (const message of messages) {
      expect(message.title).toContain('notify-ask');
      expect(message.body).toContain(`Run ${outcome.runId}: needs your decision`);
      expect(message.body).toContain(`Needs-you item ${itemId}: Merge the fix branch or open a PR?`);
    }

    const second = deliverRecord({ stateRoot: world.stateRoot, identity: IDENTITY, runId: outcome.runId as string, senders });
    expect(second).toMatchObject({ ok: true, value: { sends: 0 } });
    expect(messages).toHaveLength(2);
  });

  it('tells only the chat that asked, never the declared targets of the bot', async () => {
    const world = botWorld();
    writeBot(world, 'notify-chat', bot('notify-chat', '{targets: [telegram:declared, desktop:team]}'));
    // A queued run uses only approved bytes, so the definition is approved before it runs.
    approveBots(world);
    const outcome = await runBot(
      world.input('notify-chat', {
        request: { kind: 'queued', requestId: 'rq-asked', source: 'telegram', firedSlot: null, prompt: '', delivery: 'telegram:asked' },
      }),
    );
    expect(outcome.kind).toBe('completed');
    const key = noticeKey(outcome.runId as string, 'telegram');
    expect(recordOf(world, outcome.runId).delivery).toEqual([
      { channel: 'telegram', target: 'telegram:asked', state: 'queued', evidence: key },
    ]);
    expect(readQueueEntry(world.stateRoot, IDENTITY, key)).toMatchObject({ ok: true, value: { conversationId: 'asked', state: 'queued' } });
  });

  it('puts no environment value, secret or command line in any delivery body', async () => {
    const world = botWorld({
      PLANTED_API_KEY: 'sk-planted-value-9xq7w2',
      OPENAI_API_KEY: 'sk-proj-planted-openai-4k2m',
      LANG: 'en_US.UTF-8',
    });
    writeBot(world, 'notify-env', bot('notify-env', '{targets: [desktop]}', 'FIXTURE-PROMPT-TEXT-7f3a\n'));
    writeBot(world, 'notify-env-ask', bot('notify-env-ask', '{targets: [desktop]}', 'STUB:decide=Keep the old notes?\n'));
    writeBot(world, 'notify-env-crash', bot('notify-env-crash', '{targets: [desktop]}', 'STUB:exit=4\n'));
    const { messages, senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    for (const id of ['notify-env', 'notify-env-ask', 'notify-env-crash']) await runBot(world.input(id, { senders }));
    expect(messages).toHaveLength(3);

    const values = Object.values(world.env).filter((value): value is string => typeof value === 'string' && value.length >= 8);
    expect(values.length).toBeGreaterThan(3);
    for (const message of messages) {
      const text = `${message.title}\n${message.body}`;
      for (const value of values) expect(text).not.toContain(value);
      expect(text).not.toContain('FIXTURE-PROMPT-TEXT');
      expect(text).not.toMatch(/codex|exec |--sandbox/);
    }
  });

  it('names a kept worktree, its branch and its reason in the notice', async () => {
    const world = botWorld({ SPECKIT_WORKTREE_BASE: tempDir('bots-wt-base-') });
    writeBot(world, 'notify-tree', bot('notify-tree', '{targets: [desktop]}').replace('isolation: shared', 'isolation: worktree'));
    const { messages, senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    const outcome = await runBot(world.input('notify-tree', { senders, namingScript: HALF_PROVISIONED_STUB }));
    expect(outcome).toMatchObject({ kind: 'refused', cause: 'worktree-setup-failed' });
    expect(messages).toHaveLength(1);
    expect(messages[0]?.body).toMatch(/^Worktree kept \(half-provisioned\): \/.+\/001-bot-notify-tree on worktrees\/001-bot-notify-tree$/m);
  });

  it('keeps a tree whose real linking step fails, and names it half-provisioned in the notice', async () => {
    const world = botWorld({ SPECKIT_WORKTREE_BASE: tempDir('bots-wt-base-') });
    writeConfig(world.checkoutRoot, { identity: IDENTITY, worktreeSharedPaths: ['node_modules'] });
    writeBot(world, 'notify-link', bot('notify-link', '{targets: [desktop]}').replace('isolation: shared', 'isolation: worktree'));
    // A scope folder nobody may list makes the real linking step throw part way.
    const scope = join(world.checkoutRoot, 'node_modules', '@ws');
    mkdirSync(join(world.checkoutRoot, 'pkgs', 'own'), { recursive: true });
    mkdirSync(scope, { recursive: true });
    symlinkSync('../../pkgs/own', join(scope, 'own'));
    chmodSync(scope, 0o000);
    const { messages, senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    let outcome;
    try {
      outcome = await runBot(world.input('notify-link', { senders }));
    } finally {
      chmodSync(scope, 0o700);
    }
    expect(outcome).toMatchObject({ kind: 'refused', cause: 'worktree-setup-failed', detail: expect.stringContaining('linking failed') });
    const record = recordOf(world, outcome.runId);
    expect(record.evidence.worktree).toMatchObject({ disposition: 'kept', keptReason: 'half-provisioned' });
    expect(record.exit.refusal?.detail).toMatch(/^worktree-half-provisioned: linking failed: .*EACCES/);
    expect(existsSync(record.evidence.worktreePath as string)).toBe(true);
    expect(messages).toHaveLength(1);
    expect(messages[0]?.body).toMatch(/^Worktree kept \(half-provisioned\): \/.+\/001-bot-notify-link on worktrees\/001-bot-notify-link$/m);
  });

  it('withholds a message that would carry a known secret literal', async () => {
    const world = botWorld({ PLANTED_TOKEN: 'notify-withheld-x' });
    writeBot(world, 'notify-withheld-x', bot('notify-withheld-x', '{targets: [desktop]}'));
    const { messages, senders } = stubSender(() => ({ outcome: 'attempted', evidence: null }));
    const outcome = await runBot(world.input('notify-withheld-x', { senders }));
    expect(outcome.kind).toBe('completed');
    expect(messages).toHaveLength(0);
    expect(recordOf(world, outcome.runId).delivery[0]).toMatchObject({
      state: 'not-attempted',
      evidence: expect.stringContaining('PLANTED_TOKEN'),
    });
  });
});

describe('a resumed chat run', () => {
  it('answers the chat that asked, and appends nothing to a conversation reset while it was parked', async () => {
    const world = botWorld();
    writeBot(world, 'chat-ask', bot('chat-ask', '{targets: [desktop:team]}', 'STUB:decide=Merge the fix branch or open a PR?\nSTUB:option=merge\n'));
    const file = conversationFile(world.stateRoot, IDENTITY, 'chat-parked');
    if (!file.ok) throw new Error(file.reason);
    const asked = appendMessage(file.value, humanMessage({ id: 'telegram:update:500', conversationId: 'chat-parked', botId: 'chat-ask', text: '@chat-ask ship it?', by: 'ada' }));
    if (!asked.ok) throw new Error(asked.reason);
    const queued = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'chat-ask', source: CHAT_SOURCE, eventId: 'telegram:update:500', prompt: 'SEND-TIME', delivery: 'telegram:42', conversationId: 'chat-parked' }, world.env);
    if (!queued.ok) throw new Error(queued.reason);
    const parked = await drain(world);
    if (!parked.ok) throw new Error(parked.reason);
    const item = listNeedsYouItems(world.stateRoot, IDENTITY).items[0]?.item;
    if (item === undefined) throw new Error('the chat run did not park');

    const answered = answerItem({ checkoutRoot: world.checkoutRoot, itemId: item.id, text: 'merge', env: world.env, surface: 'terminal' });
    if (!answered.ok) throw new Error(answered.reason);
    const resume = JSON.parse(readFileSync(join(queuePaths(world.stateRoot, IDENTITY).inbox, `${answered.value.requestId}.json`), 'utf8')) as Record<string, unknown>;
    expect(resume.delivery).toBe('telegram:42');

    const removed = removeConversation(world.stateRoot, IDENTITY, 'chat-parked');
    if (!removed.ok) throw new Error(removed.reason);
    const resumed = await drain(world);
    if (!resumed.ok) throw new Error(resumed.reason);
    expect(existsSync(file.value)).toBe(false);
    const runId = resumed.value.lines[0]?.runId ?? null;
    expect(recordOf(world, runId).delivery.map((entry) => entry.target)).toEqual(['telegram:42']);
  }, 120_000);
});
