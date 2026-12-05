// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Stand-in Driver
// ───────────────────────────────────────────────────────────────────
//
// Feeds one typed message to one network chat transport through that
// transport's own inbound path, with the platform replaced by a stand-in, so
// a playbook scenario can hold a test conversation from a shell and run the
// real `bots drain` with any executor. No call leaves loopback: Telegram and
// Slack get a fetch that answers in process, Signal a local JSON-RPC answer
// and WhatsApp its own webhook on an ephemeral loopback port.
//
// Usage, run from the runtime folder so `--import tsx` resolves:
//   node --import tsx tests/fixtures/chat-standin.ts setup <channel> [actor]
//   node --import tsx tests/fixtures/chat-standin.ts send <channel> <text> [thread]
// STANDIN_CHECKOUT names the checkout and STANDIN_SKILLED_TREE the Skilled
// tree. Each command prints `key=value` lines a scenario greps.

import { createHmac } from 'node:crypto';
import { readdirSync } from 'node:fs';
import { createServer } from 'node:http';

import { pairChat, rosterAdd, startLink } from '../../lib/channel-link.js';
import { listQueueEntries } from '../../lib/channel-queue.js';
import { createSignalTransport } from '../../lib/channel-signal.js';
import { createSlackTransport } from '../../lib/channel-slack.js';
import { createTelegramTransport } from '../../lib/channel-telegram.js';
import { createWhatsAppTransport } from '../../lib/channel-whatsapp.js';
import { channelConversationId } from '../../lib/conversation.js';
import { queuePaths } from '../../lib/request-queue.js';
import { resolveBotContext } from '../../lib/runner.js';
import { setSecret } from '../../lib/secrets.js';

import type { FetchLike } from '../../lib/channel-telegram.js';

type Channel = 'telegram' | 'slack' | 'signal' | 'whatsapp';

/** The one chat each stand-in plays, and the sender who types in it. */
const CHATS: Readonly<Record<Channel, { chatId: string; senderId: string }>> = {
  telegram: { chatId: '81234567', senderId: '81234567' },
  slack: { chatId: 'D0STANDIN1', senderId: 'U0STANDIN1' },
  signal: { chatId: '+15550111', senderId: '+15550111' },
  whatsapp: { chatId: '15550122', senderId: '15550122' },
};

/** The stand-in vault values each transport reads. None is a real credential. */
const SECRETS: Readonly<Record<Channel, ReadonlyArray<[string, string]>>> = {
  telegram: [['telegram', 'standin-telegram-token']],
  slack: [['slack', 'standin-slack-app-token'], ['slack-bot', 'standin-slack-bot-token']],
  signal: [['signal', '+15550100']],
  whatsapp: [
    ['whatsapp', 'standin-whatsapp-token'],
    ['whatsapp-app-secret', 'standin-whatsapp-app-secret'],
    ['whatsapp-verify-token', 'standin-whatsapp-verify-token'],
    ['whatsapp-phone-number-id', '100000000000001'],
  ],
};

function fail(line: string): never {
  process.stderr.write(`chat-standin: ${line}\n`);
  process.exit(2);
}

const [command, channelArg, ...rest] = process.argv.slice(2);
if (channelArg === undefined || !(channelArg in CHATS)) fail('name a channel: telegram, slack, signal or whatsapp');
const channel = channelArg as Channel;
const checkoutRoot = process.env.STANDIN_CHECKOUT ?? fail('set STANDIN_CHECKOUT');
const skilledTree = process.env.STANDIN_SKILLED_TREE ?? fail('set STANDIN_SKILLED_TREE');
const context = resolveBotContext({ checkoutRoot, skilledTree, env: process.env });
if (!context.ok) fail(`no context: ${context.reason}`);
const { stateRoot, identity } = context.value;
const { chatId, senderId } = CHATS[channel];

/** The requests waiting in the watched folder, counted. */
function chatRequestCount(): number {
  try {
    return readdirSync(queuePaths(stateRoot, identity).inbox).filter((name) => name.endsWith('.json')).length;
  } catch {
    return 0;
  }
}

/** A fetch that answers every provider call in process, handing Telegram's poll the updates queued for it. */
function standinFetch(updates: unknown[]): FetchLike {
  return async (url) => {
    const method = url.slice(url.lastIndexOf('/') + 1);
    const result = method === 'getUpdates' ? updates.splice(0, updates.length) : { message_id: 1, ts: '1.000100' };
    const body = JSON.stringify({ ok: true, result, ts: '1.000100' });
    return { status: 200, headers: { get: () => null }, text: async () => body };
  };
}

async function setup(actor: string): Promise<void> {
  for (const [name, value] of SECRETS[channel]) {
    const stored = setSecret({ stateRoot, identity, name, value, store: 'file', setBy: null });
    if (!stored.ok) fail(`secret ${name}: ${stored.reason}`);
  }
  const added = rosterAdd(stateRoot, identity, actor, 'owner');
  if (!added.ok) fail(`roster: ${added.reason}`);
  const started = startLink({ stateRoot, identity, channel, actor });
  if (!started.ok) fail(`link: ${started.reason}`);
  const paired = pairChat({ stateRoot, identity, channel, chatId, senderId, text: started.value.code });
  if (!paired.ok || paired.value.kind !== 'linked') fail('the chat did not link');
  const id = channelConversationId(channel, chatId);
  if (!id.ok) fail(id.reason);
  process.stdout.write(`linked=${channel}:${chatId}\nconversation=${id.value}\n`);
}

async function send(text: string, thread: string | null): Promise<void> {
  const stamp = Date.now();
  const before = new Set(listQueueEntries(stateRoot, identity).map((entry) => entry.idempotencyKey));
  const common = { stateRoot, identity, checkoutRoot, skilledTree, env: process.env, resolveEnv: process.env, log: () => {} };

  if (channel === 'telegram') {
    const updates: unknown[] = [];
    const transport = createTelegramTransport({ ...common, secretName: 'telegram', fetch: standinFetch(updates), sleep: async () => {} });
    const message: Record<string, unknown> = { message_id: stamp % 1_000_000, date: Math.floor(stamp / 1000), chat: { id: Number(chatId), type: 'private' }, from: { id: Number(senderId), is_bot: false, first_name: 'Ada' }, text };
    if (thread !== null) Object.assign(message, { message_thread_id: Number(thread), is_topic_message: true });
    updates.push({ update_id: stamp % 1_000_000_000, message });
    const polled = await transport.pollOnce();
    if (!polled.ok) fail(polled.detail);
  } else if (channel === 'slack') {
    const transport = createSlackTransport({ ...common, secretName: 'slack', fetch: standinFetch([]), socket: () => fail('the stand-in opens no socket'), sleep: async () => {} });
    const event: Record<string, unknown> = { type: 'message', channel: chatId, channel_type: 'im', user: senderId, text, ts: `${Math.floor(stamp / 1000)}.${String(stamp % 1000).padStart(6, '0')}` };
    if (thread !== null) event.thread_ts = thread;
    transport.receive(JSON.stringify({ envelope_id: `standin-${stamp}`, type: 'events_api', accepts_response_payload: false, payload: { type: 'event_callback', event } }));
  } else if (channel === 'signal') {
    const daemon = createServer((request, response) => {
      request.resume();
      response.writeHead(200, { 'content-type': 'application/json' });
      response.end(JSON.stringify({ jsonrpc: '2.0', id: 1, result: { timestamp: stamp } }));
    });
    await new Promise<void>((done) => daemon.listen(0, '127.0.0.1', () => done()));
    const address = daemon.address();
    if (address === null || typeof address === 'string') fail('the stand-in daemon bound no port');
    const transport = createSignalTransport({ ...common, secretName: 'signal', daemonUrl: `http://127.0.0.1:${address.port}`, sleep: async () => {} });
    transport.receive(JSON.stringify({ envelope: { source: 'standin-sender', sourceNumber: senderId, sourceName: 'Ada', timestamp: stamp, dataMessage: { timestamp: stamp, message: text } } }));
    await new Promise((done) => setTimeout(done, 200));
    daemon.closeAllConnections();
    await new Promise<void>((done) => daemon.close(() => done()));
  } else {
    const transport = createWhatsAppTransport({ ...common, secretName: 'whatsapp', fetch: standinFetch([]), listenPort: 0 });
    const running = transport.start({ push: () => {} });
    for (let tries = 0; tries < 100 && transport.address() === null; tries += 1) await new Promise((done) => setTimeout(done, 20));
    const bound = transport.address();
    if (bound === null) fail('the webhook bound no port');
    const body = JSON.stringify({
      object: 'whatsapp_business_account',
      entry: [{ id: '200000000000001', changes: [{ field: 'messages', value: { messaging_product: 'whatsapp', metadata: { display_phone_number: '15550100', phone_number_id: '100000000000001' }, contacts: [{ profile: { name: 'Ada' }, wa_id: senderId }], messages: [{ id: `wamid.STANDIN.${stamp}`, timestamp: String(Math.floor(stamp / 1000)), type: 'text', from: senderId, text: { body: text } }] } }] }],
    });
    const signature = `sha256=${createHmac('sha256', 'standin-whatsapp-app-secret').update(body).digest('hex')}`;
    const posted = await fetch(`http://127.0.0.1:${bound.port}/webhook`, { method: 'POST', headers: { 'content-type': 'application/json', 'x-hub-signature-256': signature }, body });
    if (posted.status !== 200) fail(`the webhook answered ${posted.status}`);
    await transport.stop();
    await running;
  }

  const id = channelConversationId(channel, chatId, thread);
  if (!id.ok) fail(id.reason);
  const replies = listQueueEntries(stateRoot, identity).filter((entry) => !before.has(entry.idempotencyKey) && entry.conversationId === chatId);
  process.stdout.write(`conversation=${id.value}\nrequests=${chatRequestCount()}\n`);
  for (const reply of replies) process.stdout.write(`chat-hears=${reply.text.replace(/\n/g, ' ')}\n`);
}

if (command === 'setup') await setup(rest[0] ?? 'ada');
else if (command === 'send') await send(rest[0] ?? fail('send needs the text'), rest[1] ?? null);
else fail('the command is setup or send');
