// ───────────────────────────────────────────────────────────────────
// MODULE: Channel Conformance Tests
// ───────────────────────────────────────────────────────────────────
//
// The five conformance rules over every cell of the capability matrix, each
// real transport over a fake platform, so no test reaches a network.
//
// Every cell of the capability matrix runs here: the real transport for one
// channel over a fake platform that stands where the provider's API stands and
// records each wire call. A declared operation must return a receipt under one
// key. An undeclared one must return the explicit unsupported result and reach
// no platform at all. No provider is called. The WhatsApp receipt case binds
// one loopback port, because a signed webhook is that transport's only
// inbound path.

import { createHmac } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import {
  capabilityMatrix,
  conformanceCases,
  conformanceIntent,
  conformanceTransport,
  fakePlatform,
  keyedAdapter,
  storeConformanceSecrets,
  telegramConformanceTransport,
  temporaryStateRoot,
  CONFORMANCE_SECRETS,
  CONFORMANCE_OPERATIONS,
} from './channel-support.js';
import { botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp } from './support.js';
import { readApprovalIndex, writePromptEntry } from '../lib/channel-approval.js';
import { CHANNEL_NAMES, REPLIES, RUN_RECEIPT_REPLY } from '../lib/channel.js';
import { pairChat, resolveLink, rosterAdd, startLink } from '../lib/channel-link.js';
import { drainQueue, enqueueChannel, listQueueEntries, readQueueEntry, replyKey } from '../lib/channel-queue.js';
import { deliverRecord } from '../lib/delivery.js';
import { readNeedsYouItem, writeNeedsYouItem } from '../lib/needs-you.js';
import { queuePaths } from '../lib/request-queue.js';
import { readRunRecord, writeRunRecord } from '../lib/run-record.js';
import { runBot } from '../lib/runner.js';
import { setSecret } from '../lib/secrets.js';

import type { DrainHooks } from '../lib/channel-queue.js';
import type { SignalTransport } from '../lib/channel-signal.js';
import type { SlackTransport } from '../lib/channel-slack.js';
import type { WhatsAppTransport } from '../lib/channel-whatsapp.js';
import type { ConformanceWorld, FakePlatform } from './channel-support.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

/**
 * Run one conformance case: build a temp world, point the real transport at a
 * fake platform and check the rules the case names.
 *
 * A declared case must produce a receipt under one key. An undeclared one must
 * return the explicit unsupported result and reach no platform at all.
 */
async function runCase(name: string): Promise<void> {
  const found = conformanceCases().find((entry) => entry.name === name);
  if (found === undefined) throw new Error(`the driver yields no case named ${name}`);
  const world = temporaryStateRoot();
  storeConformanceSecrets(world);
  const platform = fakePlatform(found.channel);
  const transport = keyedAdapter(conformanceTransport(world, found.channel, platform), platform);
  const intent = conformanceIntent(found);
  const result = await transport.send(intent);

  if (!found.declared) {
    // R1: the explicit unsupported result, with no receipt and no throw.
    expect(result.ok).toBe(false);
    if (result.ok) throw new Error(`${name}: an undeclared operation returned a receipt`);
    expect(result.error.unsupported).toBe(true);
    expect(result.error.retryable).toBe(false);
    expect(result.error.sentBeforeError).toBe(false);
    expect('receipt' in result).toBe(false);
    // R2: the fake platform saw no call of any kind.
    expect(platform.observations).toEqual([]);
    expect(platform.requests).toEqual([]);
    return;
  }

  // R3: a receipt and no send error.
  if (!result.ok) throw new Error(`${name}: the send failed: ${result.error.kind}: ${result.error.message}`);
  // R4: at least one call matches the operation, the channel and the conversation, and every call carries the one key.
  const matching = platform.observations.filter((call) => call.operation === found.operation && call.channel === found.channel && call.conversation === intent.conversationId);
  expect(matching.length).toBeGreaterThanOrEqual(1);
  expect([...new Set(platform.observations.map((call) => call.idempotencyKey))]).toEqual([intent.idempotencyKey]);
  // R5: the receipt names its platform message ids.
  expect(result.receipt.platformMessageIds.length).toBeGreaterThan(0);
  expect(result.receipt.primaryPlatformMessageId).toBe(result.receipt.platformMessageIds[0]);
  // An edit rewrites the message it names, so its receipt names that message and no new one.
  if (found.operation === 'edit') expect(result.receipt.platformMessageIds).toEqual([intent.editMessageId]);
}

describe('the capability-matrix driver', () => {
  it('yields one case per transport and operation and matches each transport', async () => {
    const cases = conformanceCases();
    expect(cases).toHaveLength(25);
    expect(cases.filter((entry) => !entry.declared)).toHaveLength(16);
    expect(cases.filter((entry) => entry.declared)).toHaveLength(9);
    for (const channel of CHANNEL_NAMES) {
      const world = temporaryStateRoot();
      storeConformanceSecrets(world);
      const platform = fakePlatform(channel);
      const transport = conformanceTransport(world, channel, platform);
      for (const operation of CONFORMANCE_OPERATIONS) {
        expect(transport.declaredCapabilities()[operation]).toBe(capabilityMatrix()[channel][operation]);
      }
    }
  }, 120_000);
});

describe('R2 undeclared operations return the unsupported result and reach no platform', () => {
  it('terminal buttons R1 R2', () => runCase('terminal buttons R1 R2'), 120_000);
  it('terminal edit R1 R2', () => runCase('terminal edit R1 R2'), 120_000);
  it('terminal react R1 R2', () => runCase('terminal react R1 R2'), 120_000);
  it('terminal file R1 R2', () => runCase('terminal file R1 R2'), 120_000);
  it('telegram react R1 R2', () => runCase('telegram react R1 R2'), 120_000);
  it('telegram file R1 R2', () => runCase('telegram file R1 R2'), 120_000);
  it('slack react R1 R2', () => runCase('slack react R1 R2'), 120_000);
  it('slack file R1 R2', () => runCase('slack file R1 R2'), 120_000);
  it('signal buttons R1 R2', () => runCase('signal buttons R1 R2'), 120_000);
  it('signal edit R1 R2', () => runCase('signal edit R1 R2'), 120_000);
  it('signal react R1 R2', () => runCase('signal react R1 R2'), 120_000);
  it('signal file R1 R2', () => runCase('signal file R1 R2'), 120_000);
  it('whatsapp buttons R1 R2', () => runCase('whatsapp buttons R1 R2'), 120_000);
  it('whatsapp edit R1 R2', () => runCase('whatsapp edit R1 R2'), 120_000);
  it('whatsapp react R1 R2', () => runCase('whatsapp react R1 R2'), 120_000);
  it('whatsapp file R1 R2', () => runCase('whatsapp file R1 R2'), 120_000);
});

describe('declared operations return a receipt under one key', () => {
  it('terminal sendText R3 R4 R5', () => runCase('terminal sendText R3 R4 R5'), 120_000);
  it('telegram sendText R3 R4 R5', () => runCase('telegram sendText R3 R4 R5'), 120_000);
  it('telegram buttons R3 R4 R5', () => runCase('telegram buttons R3 R4 R5'), 120_000);
  it('telegram edit R3 R4 R5', () => runCase('telegram edit R3 R4 R5'), 120_000);
  it('slack sendText R3 R4 R5', () => runCase('slack sendText R3 R4 R5'), 120_000);
  it('slack buttons R3 R4 R5', () => runCase('slack buttons R3 R4 R5'), 120_000);
  it('slack edit R3 R4 R5', () => runCase('slack edit R3 R4 R5'), 120_000);
  it('signal sendText R3 R4 R5', () => runCase('signal sendText R3 R4 R5'), 120_000);
  it('whatsapp sendText R3 R4 R5', () => runCase('whatsapp sendText R3 R4 R5'), 120_000);
});

/** The question a parked run asks, with two options, so a prompt carries a choice block. */
const PARK = 'STUB:decide=Which channel?\nSTUB:option=email\nSTUB:option=chat\n';

/** A bot definition whose delivery line is left out when the bot declares none. */
function bot(id: string, delivery: string | null): string {
  const line = delivery === null ? '' : `delivery: ${delivery}\n`;
  return `---\nid: ${id}\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n${line}---\nReport on the notes folder.\n${PARK}`;
}

/** Write a bot, run it and hand back the run and item a parked run left. */
async function parked(world: BotWorld, id: string, delivery: string | null): Promise<{ runId: string; itemId: string }> {
  writeBot(world, id, bot(id, delivery));
  const outcome = await runBot(world.input(id));
  if (outcome.kind !== 'awaiting-decision') throw new Error(`expected a parked run, got ${outcome.kind}`);
  return { runId: outcome.runId, itemId: outcome.itemId };
}

/** The four things a transport reads, taken from a runner world so a case drives the real transport. */
function botConformanceWorld(world: BotWorld): ConformanceWorld {
  return { stateRoot: world.stateRoot, identity: IDENTITY, checkoutRoot: world.checkoutRoot, env: world.env };
}

/** Write the approval index entry as a prompt goes out, so a press resolves against a prompt that arrived. */
function promptHooks(world: BotWorld): DrainHooks {
  return {
    beforeSend: (entry) => {
      const written = writePromptEntry({ stateRoot: world.stateRoot, identity: IDENTITY, itemId: entry.itemId as string, channel: entry.channel, conversation: entry.conversationId });
      return written.ok ? { ok: true, value: { choices: written.value.choices } } : written;
    },
  };
}

/** One press from one sender, carrying the action id of one choice on the parked item. */
function press(updateId: number, senderId: number, actionId: string): unknown {
  return { update_id: updateId, callback_query: { id: `cq-${updateId}`, from: { id: senderId, is_bot: false, first_name: 'Ada' }, message: { message_id: 900, date: 1764104700, chat: { id: 81234567, type: 'private' } }, data: actionId } };
}

describe('hardening', () => {
  it('a press from a sender the link does not name answers nothing and sends nothing', async () => {
    const world = botWorld();
    const conformance = botConformanceWorld(world);
    storeConformanceSecrets(conformance);
    const added = rosterAdd(world.stateRoot, IDENTITY, 'ada', 'owner');
    if (!added.ok) throw new Error(added.reason);
    const started = startLink({ stateRoot: world.stateRoot, identity: IDENTITY, channel: 'telegram', actor: 'ada' });
    if (!started.ok) throw new Error(started.reason);
    const paired = pairChat({ stateRoot: world.stateRoot, identity: IDENTITY, channel: 'telegram', chatId: '81234567', senderId: '81234567', text: started.value.code });
    if (!paired.ok) throw new Error(paired.reason);
    if (paired.value.kind !== 'linked') throw new Error(`expected a linked chat, got ${paired.value.kind}`);

    const { itemId } = await parked(world, 'ask-tg', '{targets: [telegram:81234567]}');
    const platform = fakePlatform('telegram');
    const transport = telegramConformanceTransport(conformance, platform);
    const drain = () => drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: keyedAdapter(transport, platform) }, hooks: promptHooks(world) });

    // The prompt itself goes out, so the chat holds a live question before the press arrives.
    await drain();
    expect(platform.observations).toHaveLength(1);

    platform.telegramUpdates.push([press(40, 55555555, `approval-v1:${itemId}:1`)]);
    expect(await transport.pollOnce()).toEqual({ ok: true, updates: 1, emitted: 0 });
    expect(resolveLink(world.stateRoot, IDENTITY, 'telegram', '81234567', '55555555')).toEqual({ ok: false, reason: 'channel-unlinked', detail: 'sender mismatch' });

    // Any reply the press had queued would go out here.
    await drain();
    // The answerCallbackQuery call stops the client's spinner on receipt and carries no message, so it is a request and not an observation.
    expect(platform.observations).toHaveLength(1);
    expect(listQueueEntries(world.stateRoot, IDENTITY).some((entry) => entry.idempotencyKey === replyKey('telegram', '81234567', 'update:40'))).toBe(false);
    const item = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!item.ok) throw new Error(item.reason);
    expect(item.value.answer).toBeNull();
    const index = readApprovalIndex(world.stateRoot, IDENTITY);
    if (!index.ok) throw new Error(index.reason);
    expect(index.value.index.notApprover).toEqual({});

    // The same press from the linked sender answers, so the refusal came from the sender alone.
    platform.telegramUpdates.push([press(41, 81234567, `approval-v1:${itemId}:1`)]);
    expect(await transport.pollOnce()).toEqual({ ok: true, updates: 1, emitted: 1 });
    const answered = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!answered.ok) throw new Error(answered.reason);
    expect(answered.value.answer).toMatchObject({ text: 'email', by: 'ada' });
  }, 120_000);

  it('a prompt holding a stored secret is withheld and sends nothing', async () => {
    const world = botWorld();
    const conformance = botConformanceWorld(world);
    storeConformanceSecrets(conformance);
    const SECRET = 'planted-vault-value-5521';
    // No delivery line, so nothing is queued when the run parks.
    const { runId, itemId } = await parked(world, 'ask-local', null);
    const stored = setSecret({ stateRoot: world.stateRoot, identity: IDENTITY, name: 'demo', value: SECRET, store: 'file', setBy: null });
    if (!stored.ok) throw new Error(stored.reason);
    const item = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!item.ok) throw new Error(item.reason);
    // The question now holds a stored value, so the send is withheld rather than leaked.
    const rewritten = writeNeedsYouItem(world.stateRoot, { ...item.value, question: `Which channel? ${SECRET}` });
    if (!rewritten.ok) throw new Error(rewritten.reason);
    const read = readRunRecord(world.stateRoot, IDENTITY, runId);
    if (!read.ok) throw new Error(read.reason);
    const record = read.value.record;
    const queued = writeRunRecord(world.stateRoot, { ...record, delivery: [{ channel: 'telegram', target: 'telegram:81234567', state: 'queued' as const, evidence: null, itemId }] });
    if (!queued.ok) throw new Error(queued.reason);
    expect(deliverRecord({ stateRoot: world.stateRoot, identity: IDENTITY, runId, env: world.env, checkoutRoot: world.checkoutRoot }).ok).toBe(true);
    const after = readRunRecord(world.stateRoot, IDENTITY, runId);
    if (!after.ok) throw new Error(after.reason);
    expect(after.value.record.delivery[0]?.state).toBe('not-attempted');
    expect(after.value.record.delivery[0]?.evidence).toBe('withheld: the message holds a literal of key vault:demo');

    const platform = fakePlatform('telegram');
    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: keyedAdapter(telegramConformanceTransport(conformance, platform), platform) } });
    // Nothing was queued, so the drain reaches no platform at all.
    expect(listQueueEntries(world.stateRoot, IDENTITY)).toEqual([]);
    expect(platform.observations).toEqual([]);
    expect(platform.requests).toEqual([]);
  }, 120_000);

  it('a 5,000 character Telegram send makes two calls under one key', async () => {
    const world = temporaryStateRoot();
    storeConformanceSecrets(world);
    const key = `send-${'e'.repeat(32)}`;
    expect(enqueueChannel({ stateRoot: world.stateRoot, identity: world.identity, key, channel: 'telegram', conversationId: '81234567', text: 'a'.repeat(5000) }).ok).toBe(true);
    const platform = fakePlatform('telegram');
    const report = await drainQueue({ stateRoot: world.stateRoot, identity: world.identity, transports: { telegram: keyedAdapter(telegramConformanceTransport(world, platform), platform) } });
    expect(report.failed).toBe(0);
    const entry = readQueueEntry(world.stateRoot, world.identity, key);
    if (!entry.ok) throw new Error(entry.reason);
    expect(entry.value.state).toBe('delivered');
    // A 5,000 character send splits at the provider's 4,096 byte limit under the one key.
    expect(platform.observations).toEqual([
      { operation: 'sendText', channel: 'telegram', conversation: '81234567', idempotencyKey: key },
      { operation: 'sendText', channel: 'telegram', conversation: '81234567', idempotencyKey: key },
    ]);
    const texts = platform.requests.filter((call) => call.url.endsWith('/sendMessage')).map((call) => String((JSON.parse(call.body) as { text: unknown }).text));
    expect(texts.map((text) => Buffer.byteLength(text, 'utf8'))).toEqual([4096, 904]);
  }, 120_000);
});

describe('IO-02 every chat transport asks the roster gate before it queues a run', () => {
  it('calls mayStartFromChat before its one enqueueFromCheckout call, and the terminal does not', () => {
    // The terminal's actor is the OS user, who is the operator, so only the four chat transports take the gate.
    for (const name of ['telegram', 'slack', 'whatsapp', 'signal']) {
      const source = readFileSync(resolve(import.meta.dirname, '..', 'lib', `channel-${name}.ts`), 'utf8');
      const gate = source.indexOf('mayStartFromChat(options.stateRoot, options.identity, actor)');
      const enqueue = source.indexOf('enqueueFromCheckout(\n');
      const address = source.indexOf('addressedBot(');
      expect(gate, name).toBeGreaterThan(-1);
      expect(address, name).toBeGreaterThan(gate);
      expect(enqueue, name).toBeGreaterThan(gate);
      expect(source.split('enqueueFromCheckout(\n').length - 1, name).toBe(1);
      expect(source.slice(gate, enqueue), name).toContain("replyText = start === 'roster-missing' ? REPLIES.M17() : REPLIES.M24({ actor });");
    }

    const terminal = readFileSync(resolve(import.meta.dirname, '..', 'lib', 'channel-terminal.ts'), 'utf8');
    expect(terminal).not.toContain('mayStartFromChat');
    expect(terminal.split('enqueueFromCheckout(\n').length - 1).toBe(1);
  });
});

/** One typed chat line per transport, with the chat, the sender and the inbound message id it arrives under. */
const TYPED_RUN = {
  telegram: { chatId: '81234567', senderId: '81234567', messageId: 'update:70' },
  slack: { chatId: 'D07ADA0001', senderId: 'U07ADA0001', messageId: 'envelope:env-io19-1' },
  signal: { chatId: '+15550111', senderId: '+15550111', messageId: '+15550111:1764104700000' },
  whatsapp: { chatId: '15550122', senderId: '15550122', messageId: 'wamid.io19.1' },
} as const;

/** The chat transports this check drives, each by the inbound path its own loop uses. */
type TypedChannel = keyof typeof TYPED_RUN;

/** Deliver one typed line to the real transport over the fake platform, the way its own inbound loop would. */
async function deliverTyped(channel: TypedChannel, world: ConformanceWorld, platform: FakePlatform, text: string): Promise<void> {
  if (channel === 'telegram') {
    const transport = telegramConformanceTransport(world, platform);
    platform.telegramUpdates.push([{ update_id: 70, message: { message_id: 570, date: 1764104700, chat: { id: 81234567, type: 'private' }, from: { id: 81234567, is_bot: false, first_name: 'Ada' }, text } }]);
    await transport.pollOnce();
    return;
  }
  if (channel === 'slack') {
    const transport = conformanceTransport(world, 'slack', platform) as SlackTransport;
    transport.receive(JSON.stringify({ envelope_id: 'env-io19-1', type: 'events_api', accepts_response_payload: false, payload: { type: 'event_callback', event: { type: 'message', channel: 'D07ADA0001', channel_type: 'im', user: 'U07ADA0001', text, ts: '1764104755.000200' } } }));
    return;
  }
  if (channel === 'whatsapp') {
    const secretOf = (name: string): string => CONFORMANCE_SECRETS.find(([key]) => key === name)?.[1] ?? '';
    const transport = conformanceTransport(world, 'whatsapp', platform) as WhatsAppTransport;
    const done = transport.start({ push: () => {} });
    for (let tries = 0; transport.address() === null && tries < 500; tries += 1) await new Promise((wake) => setTimeout(wake, 10));
    const bound = transport.address();
    if (bound === null) throw new Error('the whatsapp transport bound no port');
    const body = JSON.stringify({
      object: 'whatsapp_business_account',
      entry: [{ id: '200000000000001', changes: [{ field: 'messages', value: {
        messaging_product: 'whatsapp',
        metadata: { display_phone_number: '15550100', phone_number_id: secretOf('whatsapp-phone-number-id') },
        contacts: [{ profile: { name: 'Ada' }, wa_id: '15550122' }],
        messages: [{ id: 'wamid.io19.1', timestamp: '1764104700', type: 'text', from: '15550122', text: { body: text } }],
      } }] }],
    });
    const signature = `sha256=${createHmac('sha256', secretOf('whatsapp-app-secret')).update(body).digest('hex')}`;
    const response = await fetch(`http://127.0.0.1:${bound.port}/webhook`, { method: 'POST', headers: { 'content-type': 'application/json', 'x-hub-signature-256': signature }, body });
    await transport.stop();
    await done;
    if (response.status !== 200) throw new Error(`the whatsapp webhook answered ${response.status}`);
    return;
  }
  const transport = conformanceTransport(world, 'signal', platform) as SignalTransport;
  transport.receive(JSON.stringify({ envelope: { source: '7a1c3e00-0000-4000-8000-000000000111', sourceNumber: '+15550111', sourceName: 'Ada', timestamp: 1764104700000, dataMessage: { timestamp: 1764104700000, message: text } } }));
}

/** A bot world with the bot digest defined and one chat of the channel linked to the roster owner ada. */
function linkedRunWorld(channel: TypedChannel): { world: BotWorld; conformance: ConformanceWorld } {
  const world = botWorld();
  writeBot(world, 'digest', '---\nid: digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nReport on the notes folder.\n');
  const conformance = botConformanceWorld(world);
  storeConformanceSecrets(conformance);
  const added = rosterAdd(world.stateRoot, IDENTITY, 'ada', 'owner');
  if (!added.ok) throw new Error(added.reason);
  const typed = TYPED_RUN[channel];
  const started = startLink({ stateRoot: world.stateRoot, identity: IDENTITY, channel, actor: 'ada' });
  if (!started.ok) throw new Error(started.reason);
  const paired = pairChat({ stateRoot: world.stateRoot, identity: IDENTITY, channel, chatId: typed.chatId, senderId: typed.senderId, text: started.value.code });
  if (!paired.ok || paired.value.kind !== 'linked') throw new Error(`expected a linked ${channel} chat`);
  return { world, conformance };
}

/** Every line queued to one chat of one channel, in the order the queue lists them. */
function chatLines(world: BotWorld, channel: TypedChannel): Array<{ text: string; idempotencyKey: string }> {
  return listQueueEntries(world.stateRoot, IDENTITY)
    .filter((entry) => entry.channel === channel && entry.conversationId === TYPED_RUN[channel].chatId)
    .map((entry) => ({ text: entry.text, idempotencyKey: entry.idempotencyKey }));
}

describe('IO-19 every chat transport queues the receipt line before the run reply', () => {
  for (const channel of ['telegram', 'slack', 'signal', 'whatsapp'] as const) {
    it(`${channel} queues one receipt line for a message that started a run`, async () => {
      const { world, conformance } = linkedRunWorld(channel);
      await deliverTyped(channel, conformance, fakePlatform(channel), '@digest summarise the notes');

      // The run is queued and has not run, so no run reply exists yet and the receipt is the only line for this chat.
      const inbox = queuePaths(world.stateRoot, IDENTITY).inbox;
      expect(readdirSync(inbox).filter((name) => name.endsWith('.json'))).toHaveLength(1);
      expect(chatLines(world, channel)).toEqual([{ text: RUN_RECEIPT_REPLY, idempotencyKey: replyKey(channel, TYPED_RUN[channel].chatId, TYPED_RUN[channel].messageId) }]);
    }, 120_000);

    it(`${channel} queues no receipt line for a message that names no bot`, async () => {
      const { world, conformance } = linkedRunWorld(channel);
      await deliverTyped(channel, conformance, fakePlatform(channel), 'summarise the notes');
      expect(chatLines(world, channel).map((line) => line.text)).not.toContain(RUN_RECEIPT_REPLY);
    }, 120_000);
  }

  it('telegram also sends its typing action for a message that started a run, and none for one that did not', async () => {
    const started = linkedRunWorld('telegram');
    const startedPlatform = fakePlatform('telegram');
    await deliverTyped('telegram', started.conformance, startedPlatform, '@digest summarise the notes');
    const typing = startedPlatform.requests.filter((call) => call.url.endsWith('/sendChatAction'));
    expect(typing).toHaveLength(1);
    expect(JSON.parse(typing[0]?.body ?? '{}')).toEqual({ chat_id: TYPED_RUN.telegram.chatId, action: 'typing' });

    const unaddressed = linkedRunWorld('telegram');
    const unaddressedPlatform = fakePlatform('telegram');
    await deliverTyped('telegram', unaddressed.conformance, unaddressedPlatform, 'summarise the notes');
    expect(unaddressedPlatform.requests.some((call) => call.url.endsWith('/sendChatAction'))).toBe(false);
  }, 120_000);

  it('signal also sends its typing notice for a message that started a run, and none for one that did not', async () => {
    const rpcMethod = (body: string): unknown => (JSON.parse(body === '' ? '{}' : body) as { method?: unknown }).method;
    const started = linkedRunWorld('signal');
    const startedPlatform = fakePlatform('signal');
    await deliverTyped('signal', started.conformance, startedPlatform, '@digest summarise the notes');
    await new Promise((wake) => setImmediate(wake));
    const typing = startedPlatform.requests.filter((call) => call.url.endsWith('/api/v1/rpc') && rpcMethod(call.body) === 'sendTyping');
    expect(typing).toHaveLength(1);
    expect((JSON.parse(typing[0]?.body ?? '{}') as { params?: unknown }).params).toEqual({ account: '+15550100', recipient: [TYPED_RUN.signal.chatId] });

    const unaddressed = linkedRunWorld('signal');
    const unaddressedPlatform = fakePlatform('signal');
    await deliverTyped('signal', unaddressed.conformance, unaddressedPlatform, 'summarise the notes');
    await new Promise((wake) => setImmediate(wake));
    expect(unaddressedPlatform.requests.some((call) => call.url.endsWith('/api/v1/rpc') && rpcMethod(call.body) === 'sendTyping')).toBe(false);
  }, 120_000);
});

describe('IO-20 a direct link from each chat transport queues the link confirmation alone', () => {
  for (const channel of ['telegram', 'slack', 'signal', 'whatsapp'] as const) {
    it(`${channel} answers a code from a direct chat with M10 and no warning line`, async () => {
      const world = botWorld();
      const conformance = botConformanceWorld(world);
      storeConformanceSecrets(conformance);
      const added = rosterAdd(world.stateRoot, IDENTITY, 'ada', 'owner');
      if (!added.ok) throw new Error(added.reason);
      const started = startLink({ stateRoot: world.stateRoot, identity: IDENTITY, channel, actor: 'ada' });
      if (!started.ok) throw new Error(started.reason);

      await deliverTyped(channel, conformance, fakePlatform(channel), started.value.code);

      expect(resolveLink(world.stateRoot, IDENTITY, channel, TYPED_RUN[channel].chatId, TYPED_RUN[channel].senderId)).toMatchObject({ ok: true, value: { actor: 'ada' } });
      expect(chatLines(world, channel).map((line) => line.text)).toEqual([REPLIES.M10({ actor: 'ada' })]);
    }, 120_000);
  }

  it('every chat transport passes the group flag to pairChat and sends a returned warning after M10', () => {
    for (const name of ['telegram', 'slack', 'signal', 'whatsapp']) {
      const source = readFileSync(resolve(import.meta.dirname, '..', 'lib', `channel-${name}.ts`), 'utf8');
      const start = source.indexOf('pairChat({');
      expect(start, name).toBeGreaterThan(-1);
      expect(source.slice(start, source.indexOf('});', start)), name).toContain('isGroup: event.isGroup');
      expect(source, name).toContain('`${REPLIES.M10({ actor: pair.value.link.actor })}\\n${pair.value.warning}`');
    }
  });
});

describe('IO-14 every chat transport answers on its own named surface', () => {
  it('passes channel:<name> to answerItem and never a bare channel', () => {
    // A chat channel is the only surface that answers an item on a chat, so each transport names its own.
    for (const name of ['telegram', 'slack', 'signal', 'whatsapp']) {
      const source = readFileSync(resolve(import.meta.dirname, '..', 'lib', `channel-${name}.ts`), 'utf8');
      expect(source.split('surface: `channel:${CHANNEL}`,'), name).toHaveLength(2);
      expect(source, name).not.toContain("surface: 'channel',");
    }

    const terminal = readFileSync(resolve(import.meta.dirname, '..', 'lib', 'channel-terminal.ts'), 'utf8');
    expect(terminal).toContain("surface: 'channel:terminal',");
    expect(terminal).not.toContain("surface: 'channel',");
  });
});

describe('IO-38 a run thread reaches the wire on Slack alone', () => {
  for (const channel of ['telegram', 'slack', 'signal', 'whatsapp'] as const) {
    it(`${channel} sends a threaded text message`, async () => {
      const world = temporaryStateRoot();
      storeConformanceSecrets(world);
      const found = conformanceCases().find((entry) => entry.channel === channel && entry.operation === 'sendText');
      if (found === undefined) throw new Error(`the driver yields no sendText case for ${channel}`);
      const platform = fakePlatform(channel);
      const transport = keyedAdapter(conformanceTransport(world, channel, platform), platform);
      const threadId = '1764104700.000001';
      const result = await transport.send({ ...conformanceIntent(found), threadId });
      expect(result.ok).toBe(true);

      const messages = platform.requests.filter((request) => request.body !== '');
      if (channel === 'slack') {
        // Slack threads a run under its first message, and every other transport sends the message with no id on the wire.
        const posted = messages.filter((request) => request.url.endsWith('/chat.postMessage'));
        const first = posted[0];
        if (first === undefined) throw new Error('the slack send reached no chat.postMessage');
        expect((JSON.parse(first.body) as { thread_ts?: unknown }).thread_ts).toBe(threadId);
      } else {
        for (const request of messages) expect(request.body).not.toContain(threadId);
      }
    }, 120_000);
  }
});
