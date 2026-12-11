// ───────────────────────────────────────────────────────────────────
// MODULE: CLI Chat Verb Tests
// ───────────────────────────────────────────────────────────────────
//
// bots chat: the one-message path, routing, the refusals, the loop, the
// transcript, the parked and resumed forms, the duplicate send, the secret and
// the paste.

import { spawn, spawnSync } from 'node:child_process';
import { appendFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { appendMessage, channelConversationId, CHAT_SOURCE, CONVERSATION_LABEL, conversationFile, humanMessage, lastChatFile, readConversation, readLastChat } from '../lib/conversation.js';
import { botMemoryFile } from '../lib/memory.js';
import { readNeedsYouItem } from '../lib/needs-you.js';
import { enqueueFromCheckout } from '../lib/request-queue.js';
import { liveRunFiles } from '../lib/run-control.js';
import { readRunRecord, STOPPED_BY_OPERATOR } from '../lib/run-record.js';
import { setSecret } from '../lib/secrets.js';
import { ensureIdentityState, identityStatePaths, writeStandingGrant } from '../lib/state-root.js';
import { drain, entries, queueOf, records } from './queue-support.js';
import { approveBots, botWorld, BOTS_CLI, commitAll, IDENTITY, stubReceipt, stubRunCount, waitFor, writeBot } from './runner-support.js';
import { cleanupTemp, REAL_CHECKOUT } from './support.js';

import type { ConversationMessage } from '../lib/conversation.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

const GOLDEN = join(REAL_CHECKOUT, 'specs/system-skilled-bots/003-openbot-parity-build/contracts/fixtures/chat-transcript.json');

/** Run the CLI as its own process, with stdin when a test types into the loop. */
function chat(world: BotWorld, args: string[], input?: string) {
  const run = spawnSync(process.execPath, [BOTS_CLI, ...args, '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
    cwd: world.checkoutRoot, env: world.env, encoding: 'utf8', timeout: 90_000, ...(input !== undefined ? { input } : {}),
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

/** The conversation file of a world, or a throw when the id is not a safe segment. */
function fileOf(world: BotWorld, conversationId: string): string {
  const file = conversationFile(world.stateRoot, IDENTITY, conversationId);
  if (!file.ok) throw new Error(file.reason);
  return file.value;
}

/** The messages a conversation holds, read back the way the transcript reads them. */
function messagesOf(world: BotWorld, conversationId: string): ConversationMessage[] {
  return readConversation(fileOf(world, conversationId)).messages;
}

describe('bots chat', () => {
  it('one message appends a human and a bot message and sends the block in the request prompt', () => {
    const world = botWorld();
    approveBots(world);

    const sent = chat(world, ['chat', 'manual-ok', '--message', 'hello']);
    expect(sent.status).toBe(0);
    expect(sent.stdout).toBe('manual-ok › stub done\n');
    expect(sent.stderr).toContain('· manual-ok · working…');

    const messages = messagesOf(world, 'manual-ok');
    expect(messages).toHaveLength(2);
    expect(messages[0]).toMatchObject({ role: 'human', botId: 'manual-ok', text: 'hello', runId: null });
    expect(messages[1]).toMatchObject({ role: 'bot', botId: 'manual-ok', by: 'bot', text: 'stub done' });

    const runId = messages[1].runId;
    if (runId === null) throw new Error('the bot message carries no run id');
    const receipt = stubReceipt(world, runId);
    if (receipt === null) throw new Error('the stub left no receipt');
    const prompt = receipt.prompt;
    const body = prompt.indexOf('FIXTURE-PROMPT-TEXT-7f3a');
    const open = prompt.indexOf('<conversation id="manual-ok">');
    const label = prompt.indexOf(CONVERSATION_LABEL);
    const human = prompt.indexOf('<human> hello');
    const close = prompt.indexOf('</conversation>');
    expect(body).toBeGreaterThanOrEqual(0);
    expect(open).toBeGreaterThan(body);
    expect(label).toBeGreaterThan(open);
    expect(human).toBeGreaterThan(label);
    expect(close).toBeGreaterThan(human);
    // The label sits on the line after the opening tag, and the human line on the line after the label.
    expect(prompt.slice(open, label)).toBe('<conversation id="manual-ok">\n');
    expect(prompt.slice(label, human)).toBe(`${CONVERSATION_LABEL}\n`);

    const all = records(world);
    expect(all).toHaveLength(1);
    expect(all[0].dispatch.source).toBe('chat');

    // The send records the bot chatted with, owner-only, so the screen opens on it next time.
    expect(readLastChat(world.stateRoot, IDENTITY)).toBe('manual-ok');
    expect(statSync(lastChatFile(world.stateRoot, IDENTITY)).mode & 0o777).toBe(0o600);
  }, 120_000);

  it('routing sends an addressed message to the other bot', () => {
    const world = botWorld();
    writeBot(world, 'other-bot', '---\nid: other-bot\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nAnswer in one line.\n');
    commitAll(world.checkoutRoot);
    approveBots(world);

    const sent = chat(world, ['chat', 'manual-ok', '--message', '@other-bot hello']);
    expect(sent.status).toBe(0);
    expect(sent.stdout).toBe('other-bot › stub done\n');

    const messages = messagesOf(world, 'manual-ok');
    expect(messages).toHaveLength(2);
    expect(messages[0]).toMatchObject({ role: 'human', botId: 'other-bot', text: '@other-bot hello' });
    expect(messages[1]).toMatchObject({ role: 'bot', botId: 'other-bot' });

    const all = records(world);
    expect(all).toHaveLength(1);
    expect(all[0].identity.botId).toBe('other-bot');
  }, 120_000);

  it('bot-unknown refuses a malformed or undefined bot with exit 4 and appends nothing', () => {
    const world = botWorld();
    approveBots(world);

    const cases: Array<[string[], string]> = [
      [['chat', 'ghost', '--message', 'hi'], 'bots: bot-unknown: ghost'],
      [['chat', 'manual-ok', '--message', '@Ghost hi'], 'bots: bot-unknown: Ghost'],
      [['chat', 'manual-ok', '--message', '@manual-ok, hi'], 'bots: bot-unknown: manual-ok,'],
    ];
    for (const [args, line] of cases) {
      const refused = chat(world, args);
      expect(refused.status).toBe(4);
      expect(refused.stderr).toContain(line);
      expect(refused.stdout).toBe('');
    }

    expect(existsSync(fileOf(world, 'manual-ok'))).toBe(false);
    expect(stubRunCount(world)).toBe(0);
    // A refused send records no bot.
    expect(readLastChat(world.stateRoot, IDENTITY)).toBeNull();
  }, 120_000);

  it('an empty message or an address with nothing after it exits 2', () => {
    const world = botWorld();
    approveBots(world);

    const empty = chat(world, ['chat', 'manual-ok', '--message', '']);
    expect(empty.status).toBe(2);
    expect(empty.stderr).toContain('bots: chat needs a message');

    const bare = chat(world, ['chat', 'manual-ok', '--message', '@manual-ok']);
    expect(bare.status).toBe(2);
    expect(bare.stderr).toContain('bots: chat needs a message after @manual-ok');

    const unsafe = chat(world, ['chat', 'manual-ok', '--conversation', '../x', '--message', 'hi']);
    expect(unsafe.status).toBe(2);
    expect(unsafe.stderr).toContain('bots: --conversation takes a safe name');

    expect(existsSync(fileOf(world, 'manual-ok'))).toBe(false);
    expect(stubRunCount(world)).toBe(0);
  }, 120_000);

  it('/exit leaves with exit 0 and appends nothing, and a typed line is sent', () => {
    const world = botWorld();
    approveBots(world);

    const left = chat(world, ['chat', 'manual-ok'], '/exit\n');
    expect(left.status).toBe(0);
    expect(left.stdout).toBe('');
    expect(existsSync(fileOf(world, 'manual-ok'))).toBe(false);

    const typed = chat(world, ['chat', 'manual-ok'], 'hello\n/status\n\n/exit\n');
    expect(typed.status).toBe(0);
    expect(typed.stdout).toBe('manual-ok › stub done\n');
    expect(typed.stderr).toContain('bots: unknown command: /status');
    expect(messagesOf(world, 'manual-ok')).toHaveLength(2);

    const closed = chat(world, ['chat', 'manual-ok'], '');
    expect(closed.status).toBe(0);
  }, 120_000);

  it('transcript prints the text form and the json envelope of the contract golden', () => {
    const world = botWorld();
    approveBots(world);
    const golden = JSON.parse(readFileSync(GOLDEN, 'utf8')) as { version: number; conversationId: string; messages: Array<Record<string, unknown>> };

    const empty = chat(world, ['chat', 'manual-ok', '--transcript', '--json']);
    expect(empty.status).toBe(0);
    expect(JSON.parse(empty.stdout)).toEqual({ version: 1, conversationId: 'manual-ok', messages: [] });
    expect(existsSync(fileOf(world, 'manual-ok'))).toBe(false);

    expect(chat(world, ['chat', 'manual-ok', '--message', 'hello']).status).toBe(0);

    const json = chat(world, ['chat', 'manual-ok', '--transcript', '--json']);
    expect(json.status).toBe(0);
    const parsed = JSON.parse(json.stdout) as { version: number; conversationId: string; messages: Array<Record<string, unknown>> };
    expect(Object.keys(parsed).sort()).toEqual(Object.keys(golden).sort());
    expect(parsed.messages).toHaveLength(2);
    for (const message of parsed.messages) expect(Object.keys(message)).toEqual(Object.keys(golden.messages[0]));

    const text = chat(world, ['chat', 'manual-ok', '--transcript']);
    expect(text.status).toBe(0);
    const lines = text.stdout.trimEnd().split('\n');
    expect(lines).toHaveLength(2);
    expect(lines[0]).toMatch(/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z \S+ → manual-ok: hello$/);
    expect(lines[1]).toMatch(/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z manual-ok › stub done$/);

    const appended = appendMessage(
      fileOf(world, 'manual-ok'),
      humanMessage({ id: 'msg-late', conversationId: 'manual-ok', botId: 'manual-ok', text: 'are you there?', by: 'ada' }),
    );
    expect(appended.ok).toBe(true);
    const late = chat(world, ['chat', 'manual-ok', '--transcript']);
    const lateLines = late.stdout.trimEnd().split('\n');
    expect(lateLines[lateLines.length - 1]).toMatch(/are you there\? \(no reply yet\)$/);

    appendFileSync(fileOf(world, 'manual-ok'), '{"schemaVersion":1');
    const torn = chat(world, ['chat', 'manual-ok', '--transcript', '--json']);
    expect(torn.status).toBe(0);
    expect((JSON.parse(torn.stdout) as { messages: unknown[] }).messages).toHaveLength(3);
    expect(torn.stderr).toContain('did not parse and were skipped, the last one torn');
  }, 120_000);

  it('parked run appends the needs-you form and a failed run appends the failed form', () => {
    const world = botWorld();
    approveBots(world);

    const parked = chat(world, ['chat', 'needs-decision', '--message', 'ship it?']);
    expect(parked.status).toBe(5);
    const parkedMessages = messagesOf(world, 'needs-decision');
    expect(parkedMessages).toHaveLength(2);
    const itemId = parkedMessages[1].runId;
    if (itemId === null) throw new Error('the parked message carries no run id');
    expect(parked.stdout).toBe(`needs-decision › needs you: Merge the fix branch or open a PR? (item ${itemId})\n`);
    expect(parked.stderr).toContain(`bots: answer it with: bots answer ${itemId} <text>`);
    expect(parkedMessages[1].text).toBe(`needs you: Merge the fix branch or open a PR? (item ${itemId})`);

    const failed = chat(world, ['chat', 'crash', '--message', 'go']);
    expect(failed.status).toBe(1);
    expect(failed.stdout.startsWith('crash › failed: ')).toBe(true);
    const failedMessages = messagesOf(world, 'crash');
    expect(failedMessages).toHaveLength(2);
    expect(failedMessages[1].text.startsWith('failed: ')).toBe(true);
  }, 120_000);

  it('duplicate enqueue of the same message id writes no second run record', async () => {
    const world = botWorld();
    approveBots(world);

    const input = { workflowId: 'manual-ok', source: CHAT_SOURCE, eventId: 'msg-20261125T211200Z-1a2b3c4d', prompt: 'hello', conversationId: 'manual-ok' };
    const first = enqueueFromCheckout(world.checkoutRoot, input, world.env);
    if (!first.ok) throw new Error(first.reason);
    expect(first.value.status).toBe('enqueued');
    const second = enqueueFromCheckout(world.checkoutRoot, input, world.env);
    if (!second.ok) throw new Error(second.reason);
    expect(second.value.status).toBe('duplicate');
    expect(second.value.requestId).toBe(first.value.requestId);

    await drain(world);
    expect(records(world)).toHaveLength(1);
    expect(stubRunCount(world)).toBe(1);
  }, 120_000);

  it('resumed run appends its reply to the conversation the item names', () => {
    const world = botWorld();
    writeBot(world, 'park-bot', '---\nid: park-bot\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nEdit and ask.\nSTUB:park-edit=parked.txt\n');
    commitAll(world.checkoutRoot);
    approveBots(world);

    const parked = chat(world, ['chat', 'park-bot', '--message', 'start']);
    expect(parked.status).toBe(5);
    const parkedMessages = messagesOf(world, 'park-bot');
    expect(parkedMessages).toHaveLength(2);
    const itemId = parkedMessages[1].runId;
    if (itemId === null) throw new Error('the parked message carries no run id');
    expect(parkedMessages[1].text).toBe(`needs you: Keep the parked edit? (item ${itemId})`);

    const item = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!item.ok) throw new Error(item.reason);
    expect(item.value.conversationId).toBe('park-bot');

    expect(chat(world, ['answer', itemId, 'yes']).status).toBe(0);
    expect(chat(world, ['drain']).status).toBe(0);

    const transcript = chat(world, ['chat', 'park-bot', '--transcript', '--json']);
    expect(transcript.status).toBe(0);
    const parsed = JSON.parse(transcript.stdout) as { messages: ConversationMessage[] };
    expect(parsed.messages).toHaveLength(3);
    const reply = parsed.messages[2];
    expect(reply.role).toBe('bot');
    expect(reply.botId).toBe('park-bot');
    expect(reply.runId).not.toBe(itemId);
    expect(reply.text).toContain('continued parked.txt');

    const record = records(world).find((entry) => entry.identity.runId === reply.runId);
    if (record === undefined) throw new Error('the resumed run left no record');
    expect(record.request.resumedItemId).toBe(itemId);
  }, 120_000);

  it('secret: a stored value in a message is refused body-secret, and an echoed value is appended redacted', async () => {
    const world = botWorld();
    ensureIdentityState(world.stateRoot, IDENTITY);
    const stored = setSecret({ stateRoot: world.stateRoot, identity: IDENTITY, name: 'demo', value: 'skilled-test-value-7f3a', store: 'file', setBy: 'ada' });
    expect(stored.ok).toBe(true);
    approveBots(world);

    const refused = chat(world, ['chat', 'manual-ok', '--message', 'my token skilled-test-value-7f3a']);
    expect(refused.status).toBe(4);
    expect(refused.stderr).toContain('bots: body-secret');
    expect(refused.stderr).not.toContain('skilled-test-value-7f3a');
    expect(existsSync(fileOf(world, 'manual-ok'))).toBe(false);
    expect(stubRunCount(world)).toBe(0);

    // The asked message is stored first, as every chat producer stores it before it enqueues.
    const asked = appendMessage(fileOf(world, 'manual-ok'), humanMessage({ id: 'msg-echo-1', conversationId: 'manual-ok', botId: 'manual-ok', text: 'echo it', by: 'ada' }));
    if (!asked.ok) throw new Error(asked.reason);
    const queued = enqueueFromCheckout(
      world.checkoutRoot,
      { workflowId: 'manual-ok', source: CHAT_SOURCE, eventId: 'msg-echo-1', prompt: 'echo it', conversationId: 'manual-ok' },
      world.env,
    );
    if (!queued.ok) throw new Error(queued.reason);
    await drain(world, {
      runOptions: {
        guard: { ancestryCmdlines: [], statePaths: [] },
        buildCommand: () => ({ command: process.execPath, args: ['-e', "process.stdout.write('here skilled-test-value-7f3a end\\n')"] }),
      },
    });

    const messages = messagesOf(world, 'manual-ok');
    expect(messages).toHaveLength(2);
    expect(messages[1].role).toBe('bot');
    expect(messages[1].text).toContain('[redacted: demo]');
    expect(messages[1].text).not.toContain('skilled-test-value-7f3a');

    const record = records(world).find((entry) => entry.identity.runId === messages[1].runId);
    if (record === undefined) throw new Error('the run left no record');
    expect(record.postRunCauses?.[0]?.cause).toBe('secret-in-output');
  }, 120_000);

  it('three-line paste dispatches exactly one run and stores the three lines in one human entry', () => {
    const world = botWorld();
    approveBots(world);

    const pasted = chat(world, ['chat', 'manual-ok'], '\u001b[200~one\ntwo\nthree\u001b[201~\n/exit\n');
    expect(pasted.status).toBe(0);
    expect(stubRunCount(world)).toBe(1);

    const messages = messagesOf(world, 'manual-ok');
    expect(messages).toHaveLength(2);
    expect(messages[0].role).toBe('human');
    expect(messages[0].text).toBe('one\ntwo\nthree');
  }, 120_000);

  it('leaves a line held behind a live claim of its conversation in the inbox and exits 6', () => {
    const world = botWorld();
    approveBots(world);

    // A later line of a conversation waits for an earlier claim of that conversation, so the earlier
    // line is planted as claimed with an owner that is alive. A claim read as orphaned would be
    // quarantined instead, and the new line would run.
    const earlier = enqueueFromCheckout(world.checkoutRoot, {
      workflowId: 'manual-ok',
      source: CHAT_SOURCE,
      eventId: 'msg-20261210T090000Z-0a1b2c3d',
      prompt: 'earlier',
      conversationId: 'manual-ok',
    }, world.env);
    if (!earlier.ok) throw new Error(earlier.reason);
    const folders = queueOf(world);
    const earlierName = `${earlier.value.requestId}.json`;
    renameSync(join(folders.inbox, earlierName), join(folders.claimed, earlierName));
    writeFileSync(join(folders.claimed, `${earlierName}.owner.json`), `${JSON.stringify({ pid: process.pid, claimedAt: new Date().toISOString() })}\n`);

    const held = chat(world, ['chat', 'manual-ok', '--message', 'hello']);
    expect(held.status).toBe(6);
    expect(held.stdout).toBe('');
    expect(held.stderr).toContain('was not drained');
    expect(records(world)).toHaveLength(0);
    expect(entries(folders.inbox)).toHaveLength(1);
  }, 120_000);

  it('exits 1 and names its quarantine cause when the sent line is quarantined', () => {
    const world = botWorld();
    approveBots(world);

    const failed = chat(world, ['chat', 'crash', '--message', 'go']);
    expect(failed.status).toBe(1);
    const causes = failed.stderr.split('\n').filter((line) => /^bots: \S+ quarantined: .+$/.test(line));
    expect(causes).toHaveLength(1);
  }, 120_000);
});

describe('IO-33 chat --list', () => {
  it('lists two conversations newest first with their last message time', () => {
    const world = botWorld();
    approveBots(world);

    const first = appendMessage(
      fileOf(world, 'manual-ok'),
      humanMessage({ id: 'msg-list-1', conversationId: 'manual-ok', botId: 'manual-ok', text: 'hello', by: 'ada', at: new Date('2026-11-25T21:04:00.000Z') }),
    );
    expect(first.ok).toBe(true);
    const second = appendMessage(
      fileOf(world, 'standup'),
      humanMessage({ id: 'msg-list-2', conversationId: 'standup', botId: 'manual-ok', text: 'standup notes', by: 'ada', at: new Date('2026-11-25T21:10:00.000Z') }),
    );
    expect(second.ok).toBe(true);

    // The screen passes its own options before the `--`, so the bot id is the only word after it.
    const run = spawnSync(
      process.execPath,
      [BOTS_CLI, 'chat', '--list', '--json', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree, '--', 'manual-ok'],
      { cwd: world.checkoutRoot, env: world.env, encoding: 'utf8', timeout: 90_000 },
    );
    expect(run.status).toBe(0);
    expect(run.stderr).toBe('');
    expect(JSON.parse(run.stdout)).toEqual({
      version: 1,
      botId: 'manual-ok',
      alias: null,
      conversations: [
        { conversationId: 'standup', lastMessageAt: '2026-11-25T21:10:00.000Z', title: 'standup notes', titleSource: 'auto' },
        { conversationId: 'manual-ok', lastMessageAt: '2026-11-25T21:04:00.000Z', title: 'hello', titleSource: 'auto' },
      ],
    });

    const text = chat(world, ['chat', 'manual-ok', '--list']);
    expect(text.status).toBe(0);
    expect(text.stdout).toBe('standup  cli  2026-11-25T21:10:00Z  standup notes\nmanual-ok  cli  2026-11-25T21:04:00Z  hello\n');
  }, 120_000);

  it('a bot with no conversation prints an empty array and creates nothing', () => {
    const world = botWorld();
    approveBots(world);

    // The whole state tree is the snapshot, so a list that creates the conversations folder fails here.
    const before = readdirSync(world.stateRoot, { recursive: true }).map(String).sort();

    const listed = chat(world, ['chat', 'manual-ok', '--list', '--json']);
    expect(listed.status).toBe(0);
    expect(JSON.parse(listed.stdout)).toEqual({ version: 1, botId: 'manual-ok', alias: null, conversations: [] });
    expect(readdirSync(world.stateRoot, { recursive: true }).map(String).sort()).toEqual(before);
  }, 120_000);

  it('an unknown bot is refused with exit 4 and reads nothing', () => {
    const world = botWorld();
    approveBots(world);

    const refused = chat(world, ['chat', 'ghost', '--list', '--json']);
    expect(refused.status).toBe(4);
    expect(refused.stdout).toBe('');
    expect(refused.stderr).toContain('bot-unknown');
  }, 120_000);

  it('the list is a read inside a bot run, and its misuse exits 2', () => {
    const world = botWorld({ SKILLED_BOT_RUN_ID: 'x' });
    approveBots(world);

    const listed = chat(world, ['chat', 'manual-ok', '--list']);
    expect(listed.status).toBe(0);
    expect(listed.stderr).not.toContain('child-write-refused');

    delete world.env.SKILLED_BOT_RUN_ID;

    const both = chat(world, ['chat', 'manual-ok', '--list', '--transcript']);
    expect(both.status).toBe(2);
    expect(both.stderr).toContain('chat --list takes no --message or --transcript');

    const named = chat(world, ['chat', 'manual-ok', '--list', '--conversation', 'standup']);
    expect(named.status).toBe(2);
    expect(named.stderr).toContain('chat --list takes no --conversation');
  }, 120_000);
});

describe('IO-31 a grant-answered question leaves no needs-you line', () => {
  it('appends no needs-you message when the parked item already holds an answer', async () => {
    const world = botWorld();
    writeBot(world, 'grant-send', '---\nid: grant-send\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nEmail the weekly notes when they are ready.\nSTUB:decide=Email the weekly notes to the team?\n');
    const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'grant-send', kind: 'send', grantedBy: 'ada', hours: 1 });
    if (!granted.ok) throw new Error(granted.reason);

    const queued = enqueueFromCheckout(
      world.checkoutRoot,
      { workflowId: 'grant-send', source: CHAT_SOURCE, eventId: 'msg-grant-1', prompt: 'send them', conversationId: 'grant-send' },
      world.env,
    );
    if (!queued.ok) throw new Error(queued.reason);
    // Only the chat request drains, so the resume the grant queued is still waiting when the assertions run.
    await drain(world, { requestIds: [queued.value.requestId] });

    const messages = messagesOf(world, 'grant-send');
    expect(messages.filter((message) => message.text.startsWith('needs you: '))).toEqual([]);

    const items = readdirSync(identityStatePaths(world.stateRoot, IDENTITY).needsYou);
    expect(items).toHaveLength(1);
    const item = readNeedsYouItem(world.stateRoot, IDENTITY, (items[0] as string).replace(/\.json$/, ''));
    if (!item.ok) throw new Error(item.reason);
    expect(item.value.answer).toMatchObject({ text: 'approve', by: 'ada' });
  }, 120_000);
});

describe('chat history verbs', () => {
  /** Store one message in one conversation of a world, at the instant a test names. */
  function store(world: BotWorld, conversationId: string, id: string, text: string, at: string): void {
    const appended = appendMessage(fileOf(world, conversationId), humanMessage({ id, conversationId, botId: 'manual-ok', text, by: 'ada', at: new Date(at) }));
    if (!appended.ok) throw new Error(appended.reason);
  }

  it('lists a channel conversation with its channel, and searches every conversation of the bot', () => {
    const world = botWorld();
    approveBots(world);
    const telegram = channelConversationId('telegram', '81234567');
    if (!telegram.ok) throw new Error(telegram.reason);
    store(world, telegram.value, 'telegram:update:1', '@manual-ok Deploy the docs at noon', '2026-12-05T10:00:00.000Z');
    store(world, 'standup', 'msg-s1', 'the deploy went fine', '2026-12-05T11:00:00.000Z');
    store(world, 'standup', 'msg-s2', 'regex .* stays literal', '2026-12-05T11:01:00.000Z');

    const listed = chat(world, ['chat', 'manual-ok', '--list']);
    expect(listed.status).toBe(0);
    expect(listed.stdout).toBe(`standup  cli  2026-12-05T11:01:00Z  the deploy went fine\n${telegram.value}  telegram  2026-12-05T10:00:00Z  Deploy the docs at noon\n`);

    const found = chat(world, ['chat', 'manual-ok', '--search', 'DEPLOY']);
    expect(found.status).toBe(0);
    expect(found.stdout).toBe(`standup [the deploy went fine]  2026-12-05T11:00:00Z  human  the deploy went fine\n${telegram.value} [Deploy the docs at noon]  2026-12-05T10:00:00Z  human  @manual-ok Deploy the docs at noon\n`);
    const literal = chat(world, ['chat', 'manual-ok', '--search', '.*', '--json']);
    expect(literal.status).toBe(0);
    const document = JSON.parse(literal.stdout) as { version: number; query: string; hits: Array<{ conversationId: string; message: { id: string } }> };
    expect(document.version).toBe(1);
    expect(document.query).toBe('.*');
    expect(document.hits.map((hit) => hit.message.id)).toEqual(['msg-s2']);
  }, 120_000);

  it('resets one conversation, leaves its sibling and the memory file, and refuses the remove inside a bot run', () => {
    const world = botWorld();
    approveBots(world);
    store(world, 'manual-ok', 'msg-a', 'keep me out', '2026-12-05T10:00:00.000Z');
    store(world, 'standup', 'msg-b', 'keep me', '2026-12-05T10:00:00.000Z');
    const memory = botMemoryFile(world.stateRoot, IDENTITY, 'manual-ok');
    if (!memory.ok) throw new Error(memory.reason);
    mkdirSync(dirname(memory.value), { recursive: true });
    appendFileSync(memory.value, '- 2026-12-05 user: Ada likes tea\n');
    const before = readFileSync(memory.value);

    const inRun = spawnSync(process.execPath, [BOTS_CLI, 'chat', 'manual-ok', '--reset', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      cwd: world.checkoutRoot, env: { ...world.env, SKILLED_BOT_RUN_ID: 'x' }, encoding: 'utf8', timeout: 90_000,
    });
    expect(inRun.status).toBe(2);
    expect(inRun.stderr).toContain('child-write-refused');
    expect(messagesOf(world, 'manual-ok')).toHaveLength(1);

    const reset = chat(world, ['chat', 'manual-ok', '--reset']);
    expect(reset.status).toBe(0);
    expect(reset.stdout).toBe('removed manual-ok\n');
    expect(existsSync(fileOf(world, 'manual-ok'))).toBe(false);
    expect(messagesOf(world, 'standup')).toHaveLength(1);
    expect(readFileSync(memory.value).equals(before)).toBe(true);

    const again = chat(world, ['chat', 'manual-ok', '--delete', '--conversation', 'manual-ok']);
    expect(again.status).toBe(0);
    expect(again.stderr).toContain('no conversation manual-ok, nothing removed');
    const deleted = chat(world, ['chat', 'manual-ok', '--delete', '--conversation', 'standup']);
    expect(deleted.stdout).toBe('removed standup\n');

    // The search is a read, so it stays open inside a bot run.
    const searched = spawnSync(process.execPath, [BOTS_CLI, 'chat', 'manual-ok', '--search', 'x', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      cwd: world.checkoutRoot, env: { ...world.env, SKILLED_BOT_RUN_ID: 'x' }, encoding: 'utf8', timeout: 90_000,
    });
    expect(searched.status).toBe(0);
  }, 120_000);

  it('renames to a title that starts with a dash, and keeps every rename refusal', () => {
    const world = botWorld();
    ensureIdentityState(world.stateRoot, IDENTITY);
    const stored = setSecret({ stateRoot: world.stateRoot, identity: IDENTITY, name: 'demo', value: 'skilled-test-value-7f3a', store: 'file', setBy: 'ada' });
    expect(stored.ok).toBe(true);
    approveBots(world);
    store(world, 'manual-ok', 'msg-r1', 'first topic', '2026-12-05T10:00:00.000Z');

    const dashed = chat(world, ['chat', 'manual-ok', '--rename', '-draft notes']);
    expect(dashed.stderr).toBe('');
    expect(dashed.status).toBe(0);
    expect(dashed.stdout).toBe('renamed manual-ok: -draft notes\n');
    expect(chat(world, ['chat', 'manual-ok', '--list']).stdout).toMatch(/ {2}-draft notes\n$/);

    // A rename with its value left out, or followed by another flag, is still a usage error.
    for (const args of [['--rename'], ['--rename', '--list'], ['--rename', '--'], ['--rename', '  ']]) {
      const refused = chat(world, ['chat', 'manual-ok', ...args]);
      expect(refused.status).toBe(2);
    }
    expect(chat(world, ['chat', 'manual-ok', '--rename']).stderr).toContain('option --rename needs a value');

    const long = chat(world, ['chat', 'manual-ok', '--rename', `-${'x'.repeat(80)}`]);
    expect(long.status).toBe(4);
    expect(long.stderr).toContain('title-too-long');
    const secret = chat(world, ['chat', 'manual-ok', '--rename', '-skilled-test-value-7f3a']);
    expect(secret.status).toBe(4);
    expect(secret.stderr).toContain('title-secret');
    expect(secret.stderr).not.toContain('skilled-test-value-7f3a');
    const missing = chat(world, ['chat', 'manual-ok', '--rename', '-x', '--conversation', 'never-was']);
    expect(missing.status).toBe(4);
    expect(missing.stderr).toContain('conversation-missing');
    expect(chat(world, ['chat', 'manual-ok', '--list']).stdout).toMatch(/ {2}-draft notes\n$/);
  }, 120_000);

  it('prunes only old conversations, and refuses a missing or bad day count with exit 2 before any remove', () => {
    const world = botWorld();
    approveBots(world);
    store(world, 'old-talk', 'msg-o', 'from long ago', '2020-01-01T00:00:00.000Z');
    store(world, 'new-talk', 'msg-n', 'from today', new Date().toISOString());

    for (const args of [['--prune'], ['--prune', '--older-than', '0'], ['--prune', '--older-than', '-3'], ['--prune', '--older-than', '1.5'], ['--prune', '--older-than', 'ten'], ['--older-than', '30']]) {
      const refused = chat(world, ['chat', 'manual-ok', ...args]);
      expect(refused.status).toBe(2);
      expect(existsSync(fileOf(world, 'old-talk'))).toBe(true);
    }
    expect(chat(world, ['chat', 'manual-ok', '--prune']).stderr).toContain('chat --prune needs --older-than <days>');
    expect(chat(world, ['chat', 'manual-ok', '--prune', '--older-than', '30', '--reset']).status).toBe(2);

    const pruned = chat(world, ['chat', 'manual-ok', '--prune', '--older-than', '30']);
    expect(pruned.status).toBe(0);
    expect(pruned.stdout).toBe('removed old-talk\n');
    expect(existsSync(fileOf(world, 'new-talk'))).toBe(true);
  }, 120_000);
});

describe('bots chat stop and progress', () => {
  it('a SIGTERM ends the run the send started, waits for it, says so and exits non-zero', async () => {
    const world = botWorld();
    approveBots(world);
    const send = spawn(process.execPath, [BOTS_CLI, 'chat', 'slow', '--message', 'hello', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      cwd: world.checkoutRoot, env: world.env, stdio: ['ignore', 'pipe', 'pipe'],
    });
    let stderr = '';
    send.stderr.on('data', (chunk: Buffer) => { stderr += chunk.toString('utf8'); });
    const exited = new Promise<number | null>((done) => { send.on('exit', (code) => done(code)); });
    await waitFor(() => liveRunFiles(world.stateRoot, IDENTITY, 'slow').length === 1, 60_000);
    const run = liveRunFiles(world.stateRoot, IDENTITY, 'slow')[0];
    if (run === undefined) throw new Error('no live run');
    await waitFor(() => stubReceipt(world, run.runId) !== null, 60_000);
    const receipt = stubReceipt(world, run.runId);
    if (receipt === null) throw new Error('the stub left no receipt');
    send.kill('SIGTERM');
    const code = await exited;
    expect(code).not.toBe(0);
    expect(code).not.toBeNull();
    expect(stderr).toContain(`bots: slow run ${run.runId} stopped`);
    expect(() => process.kill(receipt.pid, 0)).toThrow();
    const read = readRunRecord(world.stateRoot, IDENTITY, run.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.exit.reason).toBe(STOPPED_BY_OPERATOR);
    expect(liveRunFiles(world.stateRoot, IDENTITY, 'slow')).toHaveLength(0);
  }, 120_000);

  it('writes one step line per new event type of its run, built from the type and never the text', () => {
    // The step words come from Claude Code's event types, so this bot runs the claude stub. A run
    // started through the CLI reads the real process tree, and a suite started from a Claude Code
    // session has `claude` in it, which the recursion guard refuses. The flag lets a host session
    // dispatch its own kind, the CLI-side match for the pinned ancestry the in-process tests pass.
    const world = botWorld({ SPECKIT_ALLOW_HOST_SESSION_EXECUTOR: '1' });
    writeBot(world, 'paced', '---\nid: paced\ntrigger: {kind: manual}\nruntime: {kind: cli-claude-code}\nisolation: shared\nsandbox: read-only\n---\nAnswer the chat.\nSTUB:event-gap=1.5\n');
    commitAll(world.checkoutRoot);
    approveBots(world);
    const sent = chat(world, ['chat', 'paced', '--message', 'hello']);
    expect(sent.status).toBe(0);
    const steps = sent.stderr.split('\n').filter((line) => line.startsWith('· paced · '));
    expect(steps).toEqual(['· paced · working…', '· paced · starting…', '· paced · writing…', '· paced · finishing…']);
    expect(sent.stderr).not.toContain('Looked at the task');
  }, 120_000);
});


describe('bots chat stopped before the line is saved', () => {
  it('ends the send with nothing sent and exit 4 when the stop comes while the CLI loads', () => {
    const world = botWorld();
    approveBots(world);
    // The preload's timer sends the stop on the event loop's first turn. The runtime loads with
    // the loop held, so the stop is pending through the load, where the default SIGTERM would
    // have killed the CLI with the line neither saved nor refused.
    const preload = join(world.checkoutRoot, '..', 'stop-at-start.cjs');
    writeFileSync(preload, "setTimeout(() => process.kill(process.pid, 'SIGTERM'), 0);\n");
    const run = spawnSync(process.execPath, ['--require', preload, BOTS_CLI, 'chat', 'manual-ok', '--message', 'hello', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      cwd: world.checkoutRoot, env: world.env, encoding: 'utf8', timeout: 90_000,
    });
    expect(run.signal).toBeNull();
    expect(run.status).toBe(4);
    expect(run.stderr).toContain('bots: chat-stopped-before-sent: the stop came before the line was saved; nothing was sent');
    const file = fileOf(world, 'manual-ok');
    expect(existsSync(file) ? readConversation(file).messages : []).toEqual([]);
    expect(stubRunCount(world)).toBe(0);
  });
});
