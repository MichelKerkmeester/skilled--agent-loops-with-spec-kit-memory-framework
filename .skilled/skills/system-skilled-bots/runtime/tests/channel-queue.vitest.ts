// ───────────────────────────────────────────────────────────────────
// MODULE: Channel Queue Tests
// ───────────────────────────────────────────────────────────────────
//
// Every entry is written under a temp state root and every send goes to a
// scripted fake transport. No test reaches a provider, so no message leaves
// the machine and no socket is opened. A parked run is the fixture that
// queues a prompt, because the runner is what turns a chat target into a
// queue entry.

import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { BUTTON_LABEL_MAX, drawnButtonLabels } from '../lib/channel.js';
import { readApprovalIndex, writePromptEntry } from '../lib/channel-approval.js';
import {
  BACKOFF_MS,
  chatTarget,
  drainQueue,
  enqueueChannel,
  failDeliveredEntry,
  listQueueEntries,
  MAX_ATTEMPTS,
  m21Line,
  noticeKey,
  queueEntryFile,
  queueFolder,
  readQueueEntry,
  splitChatThread,
  writeSentRecord,
} from '../lib/channel-queue.js';
import { deliverRecord } from '../lib/delivery.js';
import { readNeedsYouItem, writeNeedsYouItem } from '../lib/needs-you.js';
import { readRunRecord, writeRunRecord } from '../lib/run-record.js';
import { runBot } from '../lib/runner.js';
import { setSecret } from '../lib/secrets.js';
import { writeStateFile } from '../lib/state-root.js';
import { fakeTransport } from './channel-support.js';
import { approveBots, botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { ChannelSendError, ChannelSendResult } from '../lib/channel.js';
import type { DrainHooks, QueueEntry } from '../lib/channel-queue.js';
import type { RunRecord } from '../lib/run-record.js';
import type { RunBotInput } from '../lib/runner.js';
import type { FakeCall, FakeTransport } from './channel-support.js';
import type { BotWorld } from './runner-support.js';

// A claim file can be replaced between the read and the link, so a test reaches
// the interleaving two drains only meet when they race.
const fsControl = vi.hoisted(() => ({ beforeLink: undefined as ((from: string, to: string) => void) | undefined }));

vi.mock('node:fs', async (importOriginal) => {
  const actual = await importOriginal<typeof import('node:fs')>();
  return {
    ...actual,
    linkSync: (from: string, to: string) => {
      fsControl.beforeLink?.(from, to);
      return actual.linkSync(from, to);
    },
  };
});

afterEach(() => {
  fsControl.beforeLink = undefined;
  cleanupTemp();
});

/** The question a parked run asks, with two options, so a prompt has a choice block. */
const PARK = 'STUB:decide=Which channel?\nSTUB:option=email\nSTUB:option=chat\n';

/** A bot definition whose delivery line is left out when the bot declares none. */
function bot(id: string, delivery: string | null, stub = ''): string {
  const line = delivery === null ? '' : `delivery: ${delivery}\n`;
  return `---\nid: ${id}\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n${line}---\nReport on the notes folder.\n${stub}`;
}

/** Write a bot, run it and hand back the run and item a parked run left. */
async function parked(
  world: BotWorld,
  id: string,
  delivery: string | null,
  stub = PARK,
  extra: Partial<RunBotInput> = {},
): Promise<{ runId: string; itemId: string }> {
  writeBot(world, id, bot(id, delivery, stub));
  const outcome = await runBot(world.input(id, extra));
  if (outcome.kind !== 'awaiting-decision') throw new Error(`expected a parked run, got ${outcome.kind}`);
  return { runId: outcome.runId, itemId: outcome.itemId };
}

/** The record of one run, or a throw naming the read refusal. */
function recordOf(world: BotWorld, runId: string): RunRecord {
  const read = readRunRecord(world.stateRoot, IDENTITY, runId);
  if (!read.ok) throw new Error(read.reason);
  return read.value.record;
}

/** One queue entry, or a throw naming the read refusal. */
function entryOf(world: BotWorld, key: string): QueueEntry {
  const read = readQueueEntry(world.stateRoot, IDENTITY, key);
  if (!read.ok) throw new Error(read.reason);
  return read.value;
}

/** The drain hooks a real caller binds: the approval index entry is written before the entry goes sending. */
function hooks(world: BotWorld): DrainHooks {
  return {
    beforeSend: (entry) => {
      const written = writePromptEntry({
        stateRoot: world.stateRoot,
        identity: IDENTITY,
        itemId: entry.itemId as string,
        channel: entry.channel,
        conversation: entry.conversationId,
      });
      return written.ok ? { ok: true, value: { choices: written.value.choices } } : written;
    },
  };
}

/** Every send the fake transport received, in order. */
function sends(fake: FakeTransport): FakeCall[] {
  return fake.calls.filter((call) => call.op === 'send');
}

/** A send error whose message carries a provider token, so a stored entry can be checked for it. */
function err(fields: Partial<ChannelSendError>): ChannelSendResult {
  return {
    ok: false,
    error: {
      kind: 'timeout',
      message: 'POST https://api.telegram.org/bot<redacted>/sendMessage timed out',
      unsupported: false,
      retryable: false,
      sentBeforeError: false,
      ...fields,
    },
  };
}

describe('bots channel queue', () => {
  it('records an uncertain send as unknown', async () => {
    const world = botWorld();
    const { runId } = await parked(world, 'ask-tg', '{targets: [telegram:81234567]}');
    const key = noticeKey(runId, 'telegram');
    expect(existsSync(queueEntryFile(world.stateRoot, IDENTITY, key))).toBe(true);

    const fake = fakeTransport({ sends: [err({ sentBeforeError: true })] });
    const report = await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, hooks: hooks(world) });
    const entry = entryOf(world, key);
    expect(entry.state).toBe('unknown');
    expect(report.unknown.map((held) => held.idempotencyKey)).toEqual([key]);
    expect(m21Line(entry)).toBe(`bots: channel telegram: ${key} is unknown: the send may have landed, so it is not retried`);
    expect(recordOf(world, runId).delivery[0]?.state).toBe('unknown');

    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, hooks: hooks(world) });
    expect(sends(fake)).toHaveLength(1);

    const raw = readFileSync(queueEntryFile(world.stateRoot, IDENTITY, key), 'utf8');
    expect(raw).toContain('<redacted>');
    expect(raw).not.toMatch(/bot[0-9]+:[A-Za-z0-9_-]{20,}/);

    const sendingKey = `send-${'a'.repeat(32)}`;
    const queued = enqueueChannel({ stateRoot: world.stateRoot, identity: IDENTITY, key: sendingKey, channel: 'telegram', conversationId: '81234567', text: 'hello' });
    expect(queued.ok).toBe(true);
    writeStateFile(queueEntryFile(world.stateRoot, IDENTITY, sendingKey), { ...entryOf(world, sendingKey), state: 'sending' });
    const second = await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, hooks: hooks(world) });
    expect(entryOf(world, sendingKey).state).toBe('unknown');
    expect(second.unknown.map((held) => held.idempotencyKey)).toEqual([sendingKey]);
    expect(sends(fake)).toHaveLength(1);
  });

  it('moves an error that may have landed to unknown', async () => {
    const world = botWorld();
    const { runId } = await parked(world, 'ask-tg', '{targets: [telegram:81234567]}');
    const key = noticeKey(runId, 'telegram');
    const fake = fakeTransport({ sends: [err({ retryable: true, sentBeforeError: true })] });

    const report = await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, hooks: hooks(world) });
    expect(entryOf(world, key).state).toBe('unknown');
    expect(report.unknown.map((held) => held.idempotencyKey)).toEqual([key]);
    expect(report.failed).toBe(0);
    expect(recordOf(world, runId).delivery[0]?.state).toBe('unknown');

    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, hooks: hooks(world) });
    expect(sends(fake)).toHaveLength(1);
  });

  it('keeps a platform failure that lands while the send is still running', async () => {
    const world = botWorld();
    const key = `send-${'d'.repeat(32)}`;
    const queued = enqueueChannel({ stateRoot: world.stateRoot, identity: IDENTITY, key, channel: 'telegram', conversationId: '81234567', text: 'hello' });
    expect(queued.ok).toBe(true);

    let moved: boolean | null = null;
    const fake = fakeTransport();
    const racing: FakeTransport = {
      ...fake,
      send: async (intent) => {
        writeSentRecord({ stateRoot: world.stateRoot, identity: IDENTITY, channel: 'telegram', platformMessageId: 'wamid-race-1', key: intent.idempotencyKey });
        const failed = failDeliveredEntry({
          stateRoot: world.stateRoot,
          identity: IDENTITY,
          channel: 'telegram',
          platformMessageId: 'wamid-race-1',
          detail: 'the platform reported the chunk failed',
        });
        moved = failed.ok ? failed.value.moved : null;
        return { ok: true, receipt: { platformMessageIds: ['wamid-race-1'], primaryPlatformMessageId: 'wamid-race-1' } };
      },
    };

    const report = await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: racing } });
    const entry = entryOf(world, key);
    expect(moved).toBe(true);
    expect(entry.state).toBe('failed');
    expect(entry.error?.kind).toBe('platform-failed');
    expect(entry.error?.message).toBe('the platform reported the chunk failed');
    expect(report.lines.map((line) => line.state)).toEqual(['failed']);
    expect(report.failed).toBe(1);
  });

  it('sends one entry once when two drains run at the same time', async () => {
    const world = botWorld();
    const key = `send-${'e'.repeat(32)}`;
    const queued = enqueueChannel({ stateRoot: world.stateRoot, identity: IDENTITY, key, channel: 'telegram', conversationId: '81234567', text: 'hello' });
    expect(queued.ok).toBe(true);

    const fake = fakeTransport();
    let open: () => void = () => {};
    const held = new Promise<void>((resolve) => { open = () => resolve(); });
    let calls = 0;
    const slow: FakeTransport = {
      ...fake,
      send: async (intent) => {
        calls += 1;
        await held;
        return fake.send(intent);
      },
    };

    // The first drain reaches its send before it yields, so the second one starts with the entry already sending.
    const first = drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: slow } });
    const second = await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: slow } });
    expect(second.unknown).toEqual([]);
    expect(second.lines).toEqual([]);
    expect(calls).toBe(1);

    open();
    await first;
    expect(calls).toBe(1);
    expect(sends(fake)).toHaveLength(1);
    expect(entryOf(world, key).state).toBe('delivered');
  });

  it('takes over a claim a stopped drain left behind', async () => {
    const world = botWorld();
    const folder = queueFolder(world.stateRoot, IDENTITY);
    const exited = spawnSync(process.execPath, ['-e', '']);
    const deadPid = exited.pid;
    if (!Number.isSafeInteger(deadPid) || deadPid <= 0) throw new Error('the spawned process left no pid');

    const staleKey = `send-${'f'.repeat(32)}`;
    const liveKey = `send-${'g'.repeat(32)}`;
    for (const key of [staleKey, liveKey]) {
      const queued = enqueueChannel({ stateRoot: world.stateRoot, identity: IDENTITY, key, channel: 'telegram', conversationId: '81234567', text: 'hello' });
      expect(queued.ok).toBe(true);
    }
    const at = new Date().toISOString();
    writeFileSync(join(folder, `${staleKey}.claim`), `${JSON.stringify({ pid: deadPid, at }, null, 2)}\n`);
    writeFileSync(join(folder, `${liveKey}.claim`), `${JSON.stringify({ pid: process.pid, at }, null, 2)}\n`);

    const fake = fakeTransport();
    const report = await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake } });

    expect(entryOf(world, staleKey).state).toBe('delivered');
    expect(entryOf(world, liveKey).state).toBe('queued');
    expect(sends(fake).map((call) => call.intent?.idempotencyKey)).toEqual([staleKey]);
    expect(report.lines).toContainEqual({ key: liveKey, channel: 'telegram', state: 'queued', note: 'held by another drain' });
    expect(report.lines).toContainEqual({ key: staleKey, channel: 'telegram', state: 'delivered', note: null });
    expect(readdirSync(folder).filter((name) => name.startsWith(`${staleKey}.claim`))).toEqual([]);
  });

  it('leaves a sending entry that finished before the sweep read it again', async () => {
    const world = botWorld();
    const folder = queueFolder(world.stateRoot, IDENTITY);
    const exited = spawnSync(process.execPath, ['-e', '']);
    const deadPid = exited.pid;
    if (!Number.isSafeInteger(deadPid) || deadPid <= 0) throw new Error('the spawned process left no pid');

    const key = `send-${'i'.repeat(32)}`;
    const queued = enqueueChannel({ stateRoot: world.stateRoot, identity: IDENTITY, key, channel: 'telegram', conversationId: '81234567', text: 'hello' });
    expect(queued.ok).toBe(true);
    const sending = { ...entryOf(world, key), state: 'sending' as const };
    writeStateFile(queueEntryFile(world.stateRoot, IDENTITY, key), sending);
    writeFileSync(join(folder, `${key}.claim`), `${JSON.stringify({ pid: deadPid, at: new Date().toISOString() }, null, 2)}\n`);

    // The owner finishes between the list and the sweep's claim, so the entry is delivered by the time the sweep reads it again.
    fsControl.beforeLink = (from, to) => {
      if (!to.includes('.claim.stale-')) return;
      fsControl.beforeLink = undefined;
      writeStateFile(queueEntryFile(world.stateRoot, IDENTITY, key), { ...sending, state: 'delivered', nextAttemptAt: null });
    };

    const fake = fakeTransport();
    const report = await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake } });

    expect(entryOf(world, key).state).toBe('delivered');
    expect(report.unknown).toEqual([]);
    expect(report.lines).toEqual([]);
    expect(sends(fake)).toEqual([]);
    expect(readdirSync(folder).filter((name) => name.startsWith(`${key}.claim`))).toEqual([]);
  });

  it('leaves a fresh claim in place when the link catches one', async () => {
    const world = botWorld();
    const folder = queueFolder(world.stateRoot, IDENTITY);
    const exited = spawnSync(process.execPath, ['-e', '']);
    const deadPid = exited.pid;
    if (!Number.isSafeInteger(deadPid) || deadPid <= 0) throw new Error('the spawned process left no pid');

    const key = `send-${'h'.repeat(32)}`;
    const queued = enqueueChannel({ stateRoot: world.stateRoot, identity: IDENTITY, key, channel: 'telegram', conversationId: '81234567', text: 'hello' });
    expect(queued.ok).toBe(true);

    const claimFile = join(folder, `${key}.claim`);
    writeFileSync(claimFile, `${JSON.stringify({ pid: deadPid, at: new Date().toISOString() }, null, 2)}\n`);

    // The other drain takes the stale claim over and writes its own claim between this drain's read and its link.
    const freshAt = new Date().toISOString();
    fsControl.beforeLink = (from, to) => {
      if (!to.includes('.claim.stale-')) return;
      fsControl.beforeLink = undefined;
      writeFileSync(from, `${JSON.stringify({ pid: process.pid, at: freshAt }, null, 2)}\n`);
    };

    const fake = fakeTransport();
    const report = await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake } });

    expect(JSON.parse(readFileSync(claimFile, 'utf8'))).toEqual({ pid: process.pid, at: freshAt });
    expect(entryOf(world, key).state).toBe('queued');
    expect(sends(fake)).toEqual([]);
    expect(report.lines).toContainEqual({ key, channel: 'telegram', state: 'queued', note: 'held by another drain' });
  });

  it('queues the text form for a Slack label over 75 characters', async () => {
    const world = botWorld();
    const long = 'a'.repeat(80);
    const { runId } = await parked(world, 'ask-slack', '{targets: [slack:C0123ABCD]}', `STUB:decide=Which channel?\nSTUB:option=email\nSTUB:option=${long}\n`);
    const key = noticeKey(runId, 'slack');
    const entry = entryOf(world, key);
    expect(entry.text.endsWith(`\n\nReply with a number:\n1  email\n2  ${long}`)).toBe(true);
    expect(entry.text).not.toContain('Press a button');
    expect(recordOf(world, runId).delivery[0]?.state).toBe('queued');

    const fake = fakeTransport({ name: 'slack' });
    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { slack: fake } });
    const sent = sends(fake);
    expect(sent).toHaveLength(1);
    expect(sent[0]?.intent).toMatchObject({ kind: 'text', choices: null });
  });

  it('measures the Slack cap against the drawn label', async () => {
    // 74 code points plus the number and its two spaces is 77, over the 75 cap.
    const over = 'a'.repeat(74);
    const overWorld = botWorld();
    const overRun = await parked(overWorld, 'ask-slack-over', '{targets: [slack:C0123ABCD]}', `STUB:decide=Which channel?\nSTUB:option=email\nSTUB:option=${over}\n`);
    const overEntry = entryOf(overWorld, noticeKey(overRun.runId, 'slack'));
    expect(overEntry.text.endsWith(`\n\nReply with a number:\n1  email\n2  ${over}`)).toBe(true);
    expect(overEntry.text).not.toContain('Press a button');

    const overFake = fakeTransport({ name: 'slack' });
    await drainQueue({ stateRoot: overWorld.stateRoot, identity: IDENTITY, transports: { slack: overFake }, hooks: hooks(overWorld) });
    const overSent = sends(overFake);
    expect(overSent).toHaveLength(1);
    expect(overSent[0]?.intent).toMatchObject({ kind: 'text', choices: null });

    // 70 code points plus the number and its two spaces is 73, inside the cap.
    const under = 'b'.repeat(70);
    const underWorld = botWorld();
    const underRun = await parked(underWorld, 'ask-slack-under', '{targets: [slack:C0123ABCD]}', `STUB:decide=Which channel?\nSTUB:option=email\nSTUB:option=${under}\n`);
    const underEntry = entryOf(underWorld, noticeKey(underRun.runId, 'slack'));
    expect(underEntry.text.endsWith('\n\nPress a button to answer.')).toBe(true);
    expect(underEntry.text).not.toContain('Reply with a number');

    const underFake = fakeTransport({ name: 'slack' });
    await drainQueue({ stateRoot: underWorld.stateRoot, identity: IDENTITY, transports: { slack: underFake }, hooks: hooks(underWorld) });
    const underSent = sends(underFake);
    expect(underSent).toHaveLength(1);
    expect(underSent[0]?.intent).toMatchObject({ kind: 'buttons', choices: ['email', under] });
  });

  it('draws a button label from the channel contract', () => {
    expect(BUTTON_LABEL_MAX).toEqual({ slack: 75 });
    expect(drawnButtonLabels(['YES', 'NO'])).toEqual(['YES', 'NO']);
    expect(drawnButtonLabels(['email', 'chat'])).toEqual(['1  email', '2  chat']);
  });

  it('waits the backoff ladder', async () => {
    expect(BACKOFF_MS).toEqual([0, 5000, 25000, 120000, 600000]);
    expect(MAX_ATTEMPTS).toBe(5);

    const world = botWorld();
    const t0 = new Date('2026-11-25T21:05:04.000Z');
    const key = `send-${'b'.repeat(32)}`;
    const queued = enqueueChannel({ stateRoot: world.stateRoot, identity: IDENTITY, key, channel: 'telegram', conversationId: '81234567', text: 'hello', now: t0 });
    expect(queued.ok).toBe(true);
    expect(entryOf(world, key).nextAttemptAt).toBe(t0.toISOString());

    const fake = fakeTransport({ sends: [err({ retryable: true }), err({ retryable: true }), err({ retryable: true }), err({ retryable: true }), err({ retryable: true })] });
    let due = t0;
    for (let n = 1; n <= 4; n += 1) {
      await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, now: due });
      const entry = entryOf(world, key);
      expect(entry.attempts).toBe(n);
      expect(entry.state).toBe('queued');
      expect(entry.nextAttemptAt).toBe(new Date(due.getTime() + BACKOFF_MS[n]).toISOString());
      const before = sends(fake).length;
      await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, now: new Date(due.getTime() + BACKOFF_MS[n] - 1) });
      expect(sends(fake).length).toBe(before);
      due = new Date(due.getTime() + BACKOFF_MS[n]);
    }

    const last = await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, now: due });
    const failed = entryOf(world, key);
    expect(failed.state).toBe('failed');
    expect(failed.attempts).toBe(5);
    expect(last.failed).toBe(1);

    const limitedKey = `send-${'c'.repeat(32)}`;
    const limitedQueued = enqueueChannel({ stateRoot: world.stateRoot, identity: IDENTITY, key: limitedKey, channel: 'telegram', conversationId: '81234567', text: 'hello', now: t0 });
    expect(limitedQueued.ok).toBe(true);
    const waitError = { kind: 'rate-limited', message: 'HTTP 429', unsupported: false, retryable: true, sentBeforeError: false, retryAfterMs: 9000 };
    const limited = fakeTransport({ sends: [{ ok: false, error: waitError }] });
    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: limited }, now: t0 });
    const waited = entryOf(world, limitedKey);
    expect(waited.nextAttemptAt).toBe(new Date(t0.getTime() + 9000).toISOString());
    expect(Object.keys(waited.error ?? {}).sort()).toEqual(['kind', 'message', 'retryable', 'sentBeforeError', 'unsupported']);
  });

  it('withholds a prompt whose option holds a secret', async () => {
    const world = botWorld();
    const SECRET = 'planted-vault-value-7731';
    const { runId, itemId } = await parked(world, 'ask-local', null);

    const stored = setSecret({ stateRoot: world.stateRoot, identity: IDENTITY, name: 'demo', value: SECRET, store: 'file', setBy: null });
    expect(stored.ok).toBe(true);

    const item = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!item.ok) throw new Error(item.reason);
    expect(writeNeedsYouItem(world.stateRoot, { ...item.value, options: ['email', `send ${SECRET}`] }).ok).toBe(true);

    const record = recordOf(world, runId);
    const queuedRow = { channel: 'telegram', target: 'telegram:81234567', state: 'queued' as const, evidence: null, itemId };
    expect(writeRunRecord(world.stateRoot, { ...record, delivery: [queuedRow] }).ok).toBe(true);

    const delivered = deliverRecord({ stateRoot: world.stateRoot, identity: IDENTITY, runId, env: world.env, checkoutRoot: world.checkoutRoot });
    expect(delivered.ok).toBe(true);
    const row = recordOf(world, runId).delivery[0];
    expect(row?.state).toBe('not-attempted');
    expect(row?.evidence).toBe('withheld: the message holds a literal of key vault:demo');
    expect(listQueueEntries(world.stateRoot, IDENTITY)).toEqual([]);
  });

  it('queues the button form on a buttons channel', async () => {
    const world = botWorld();
    const { runId, itemId } = await parked(world, 'ask-tg', '{targets: [telegram:81234567]}');
    const entry = entryOf(world, noticeKey(runId, 'telegram'));
    expect(entry.text.endsWith('\n\nPress a button to answer.')).toBe(true);
    expect(entry.text).toContain(`Needs-you item ${itemId}: Which channel?`);
    expect(entry.text).not.toContain('Reply with a number');

    const fake = fakeTransport();
    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, hooks: hooks(world) });
    const sent = sends(fake);
    expect(sent).toHaveLength(1);
    expect(sent[0]?.intent).toMatchObject({ kind: 'buttons', itemId, choices: ['email', 'chat'] });
  });

  it('queues the text form otherwise', async () => {
    const world = botWorld();
    const { runId } = await parked(world, 'ask-signal', '{targets: [signal:+15550001]}');
    const entry = entryOf(world, noticeKey(runId, 'signal'));
    expect(entry.text.endsWith('\n\nReply with a number:\n1  email\n2  chat')).toBe(true);

    const fake = fakeTransport({ name: 'signal' });
    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { signal: fake }, hooks: hooks(world) });
    const sent = sends(fake);
    expect(sent).toHaveLength(1);
    expect(sent[0]?.intent).toMatchObject({ kind: 'text', choices: null });
  });

  it('queues a prompt for the channel that asked', async () => {
    const world = botWorld();
    const { runId, itemId } = await parked(world, 'ask-tg', '{targets: [telegram:81234567]}');
    const key = noticeKey(runId, 'telegram');
    expect(recordOf(world, runId).delivery).toEqual([{ channel: 'telegram', target: 'telegram:81234567', state: 'queued', evidence: key, itemId }]);
    expect(entryOf(world, key)).toMatchObject({ state: 'queued', conversationId: '81234567', itemId, runId });

    const before = readApprovalIndex(world.stateRoot, IDENTITY);
    if (!before.ok) throw new Error(before.reason);
    expect(before.value.index.prompts[itemId]).toBeUndefined();

    const fake = fakeTransport();
    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, hooks: hooks(world) });
    const after = readApprovalIndex(world.stateRoot, IDENTITY);
    if (!after.ok) throw new Error(after.reason);
    expect(after.value.index.prompts[itemId]).toMatchObject({ channel: 'telegram', conversation: '81234567', choices: ['email', 'chat'] });
    expect(entryOf(world, key).state).toBe('delivered');
    expect(recordOf(world, runId).delivery[0]?.state).toBe('delivered');
  });

  it("queues a prompt for the request's reply target", async () => {
    const world = botWorld();
    // A queued run uses only approved bytes, so the definition is approved before it runs.
    writeBot(world, 'ask-chat', bot('ask-chat', null, PARK));
    approveBots(world);
    const { runId, itemId } = await parked(world, 'ask-chat', null, PARK, {
      request: { kind: 'queued', requestId: 'rq-reply-target', source: 'telegram', firedSlot: null, prompt: '', delivery: 'telegram:81234567' },
    });
    const key = noticeKey(runId, 'telegram');
    expect(recordOf(world, runId).delivery).toEqual([{ channel: 'telegram', target: 'telegram:81234567', state: 'queued', evidence: key, itemId }]);
    expect(entryOf(world, key).conversationId).toBe('81234567');
    expect(entryOf(world, key).state).toBe('queued');

    const fake = fakeTransport();
    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: fake }, hooks: hooks(world) });
    expect(recordOf(world, runId).delivery[0]?.state).toBe('delivered');
  });
});

describe('IO-27 a rewrite hook that throws stops no send', () => {
  it('delivers a queued entry when beforePass throws', async () => {
    const world = botWorld();
    const queued = enqueueChannel({
      stateRoot: world.stateRoot,
      identity: IDENTITY,
      key: 'send-io27-throw',
      channel: 'telegram',
      conversationId: '81234567',
      text: 'hello',
    });
    if (!queued.ok) throw new Error(queued.reason);
    const fake = fakeTransport();

    // A rewrite reads the approval index, which can throw while another process holds its lock, and that must never block a send.
    await drainQueue({
      stateRoot: world.stateRoot,
      identity: IDENTITY,
      transports: { telegram: fake },
      hooks: { beforePass: () => { throw new Error('channel-busy'); } },
    });

    const read = readQueueEntry(world.stateRoot, IDENTITY, 'send-io27-throw');
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.state).toBe('delivered');
    expect(fake.calls.filter((call) => call.op === 'send')).toHaveLength(1);
  });
});

describe('a reply target that names a thread', () => {
  it('queues the chat and its thread apart, sends into the thread and records the outcome on the run', async () => {
    const world = botWorld();
    const { runId, itemId } = await parked(world, 'ask-thread', null);
    const target = 'slack:C07ADA0002#1764104800.000100';
    const record = recordOf(world, runId);
    const queuedRow = { channel: 'slack', target, state: 'queued' as const, evidence: null, itemId };
    expect(writeRunRecord(world.stateRoot, { ...record, delivery: [queuedRow] }).ok).toBe(true);

    expect(deliverRecord({ stateRoot: world.stateRoot, identity: IDENTITY, runId, env: world.env, checkoutRoot: world.checkoutRoot }).ok).toBe(true);
    const entry = entryOf(world, noticeKey(runId, 'slack'));
    expect(entry.conversationId).toBe('C07ADA0002');
    expect(entry.chatThreadId).toBe('1764104800.000100');

    const fake = fakeTransport();
    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { slack: fake }, hooks: hooks(world) });
    const sent = sends(fake);
    expect(sent).toHaveLength(1);
    expect(sent[0]?.intent).toMatchObject({ conversationId: 'C07ADA0002', chatThreadId: '1764104800.000100' });
    expect(recordOf(world, runId).delivery[0]).toMatchObject({ target, state: 'delivered' });
  });

  it('leaves an entry outside a thread in the shape it always had, and reads a Signal group id whole', () => {
    const world = botWorld();
    const plain = enqueueChannel({ stateRoot: world.stateRoot, identity: IDENTITY, key: `send-${'d'.repeat(32)}`, channel: 'telegram', conversationId: '81234567', text: 'hi' });
    if (!plain.ok) throw new Error(plain.reason);
    expect('chatThreadId' in plain.value.entry).toBe(false);
    expect(splitChatThread('signal', 'group:ab#cd')).toEqual({ chatId: 'group:ab#cd', threadId: null });
    expect(splitChatThread('telegram', '-100123#7')).toEqual({ chatId: '-100123', threadId: '7' });
    expect(chatTarget('whatsapp', '15550122', '7')).toBe('whatsapp:15550122');
  });
});
