// ───────────────────────────────────────────────────────────────────
// MODULE: Queued Run Tests
// ───────────────────────────────────────────────────────────────────
//
// Queued run: a drained request's own prompt reaches the run, and its run
// record is written once, by the runner. A CLI pass also says out loud what it
// left untouched, so an entry it skipped or deferred is never silent.

import { mkdirSync, readFileSync, renameSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { answerItem } from '../lib/answer.js';
import { appendMessage, botMessage, CHAT_SOURCE, conversationFile, CONVERSATION_LABEL, humanMessage, readConversation, removeConversation } from '../lib/conversation.js';
import { validateNeedsYouItem, writeNeedsYouItem } from '../lib/needs-you.js';
import { enqueueFromCheckout } from '../lib/request-queue.js';
import { buildRequest, requestIdFor, validateRequest } from '../lib/request-record.js';
import { EXIT_CODES, generationStampFile, runBot } from '../lib/runner.js';
import { recordFile } from '../lib/state-root.js';
import { approveBots, botWorld, IDENTITY, runCli, stubReceipt, stubRunCount } from './runner-support.js';
import { drain, entries, queueOf, records, writeItem } from './queue-support.js';
import { cleanupTemp } from './support.js';

import type { RunBotInput, RunOutcome } from '../lib/runner.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

function enqueue(world: BotWorld, prompt: string, firedSlot: string | null = null): string {
  const sent = enqueueFromCheckout(
    world.checkoutRoot,
    { workflowId: 'manual-ok', source: 'webhook', eventId: `evt-${prompt.length}`, prompt, firedSlot },
    world.env,
  );
  if (!sent.ok) throw new Error(sent.reason);
  return sent.value.requestId;
}

/** Store the human message a chat request answers, as every chat producer does before it enqueues. */
function storeAsked(world: BotWorld, conversationId: string, messageId: string, botId: string): void {
  const file = conversationFile(world.stateRoot, IDENTITY, conversationId);
  if (!file.ok) throw new Error(file.reason);
  const appended = appendMessage(file.value, humanMessage({ id: messageId, conversationId, botId, text: 'hello', by: 'ada' }));
  if (!appended.ok) throw new Error(appended.reason);
}

describe('queued run', () => {
  it('dispatches the request prompt after the bot body', async () => {
    const world = botWorld();
    const requestId = enqueue(world, 'Also sweep the drafts. QUEUED-PROMPT-TEXT-91c2', '2026-11-23T09:00:00Z');
    const drained = await drain(world);
    if (!drained.ok) throw new Error(drained.reason);
    const runId = drained.value.lines[0]?.runId as string;
    const seen = stubReceipt(world, runId);
    expect(seen?.prompt).toContain('QUEUED-PROMPT-TEXT-91c2');
    expect(seen?.prompt.indexOf('FIXTURE-PROMPT-TEXT-7f3a')).toBeLessThan(seen?.prompt.indexOf('QUEUED-PROMPT-TEXT-91c2') ?? -1);
    const [record] = records(world);
    expect(record?.request).toMatchObject({ requestId, firedSlot: '2026-11-23T09:00:00Z' });
    expect(record?.dispatch.source).toBe('webhook');
  }, 120_000);

  it('refuses a request prompt that holds a secret value, without dispatching', async () => {
    const world = botWorld({ PLANTED_TOKEN: 'queued-secret-58kd' });
    enqueue(world, 'Log in with queued-secret-58kd.');
    const drained = await drain(world);
    if (!drained.ok) throw new Error(drained.reason);
    expect(drained.value.lines[0]).toMatchObject({ outcome: 'quarantined', reason: 'body-secret' });
    expect(records(world)[0]?.exit.refusal?.detail).toContain('PLANTED_TOKEN');
    expect(JSON.stringify(records(world))).not.toContain('queued-secret-58kd');
    expect(stubRunCount(world)).toBe(0);
  }, 120_000);

  it('leaves the run record and the generation stamp as the runner wrote them', async () => {
    const world = botWorld();
    enqueue(world, 'One record only.', '2026-11-23T10:00:00Z');
    let seen: { record: string; mtimeMs: number; stamp: string } | null = null;
    const observingRun = async (input: RunBotInput): Promise<RunOutcome> => {
      const outcome = await runBot(input);
      const path = recordFile(world.stateRoot, IDENTITY, outcome.runId as string);
      seen = {
        record: readFileSync(path, 'utf8'),
        mtimeMs: statSync(path).mtimeMs,
        stamp: readFileSync(generationStampFile(world.stateRoot, IDENTITY), 'utf8'),
      };
      return outcome;
    };
    const drained = await drain(world, { runBot: observingRun });
    if (!drained.ok) throw new Error(drained.reason);
    expect(drained.value.lines[0]?.outcome).toBe('ran');
    const runId = drained.value.lines[0]?.runId as string;
    const path = recordFile(world.stateRoot, IDENTITY, runId);
    expect(seen).not.toBeNull();
    expect(readFileSync(path, 'utf8')).toBe(seen!.record);
    expect(statSync(path).mtimeMs).toBe(seen!.mtimeMs);
    expect(readFileSync(generationStampFile(world.stateRoot, IDENTITY), 'utf8')).toBe(seen!.stamp);
    expect(entries(queueOf(world).inbox)).toEqual([]);
  }, 120_000);

  it('requestIds filter runs one request', async () => {
    const world = botWorld();
    const first = enqueueFromCheckout(
      world.checkoutRoot,
      { workflowId: 'manual-ok', source: 'webhook', eventId: 'evt-first', prompt: 'First request.' },
      world.env,
    );
    if (!first.ok) throw new Error(first.reason);
    const second = enqueueFromCheckout(
      world.checkoutRoot,
      { workflowId: 'manual-ok', source: 'webhook', eventId: 'evt-second', prompt: 'Second request.' },
      world.env,
    );
    if (!second.ok) throw new Error(second.reason);
    const drained = await drain(world, { requestIds: [first.value.requestId] });
    if (!drained.ok) throw new Error(drained.reason);
    expect(drained.value.lines).toHaveLength(1);
    expect(drained.value.lines[0]).toMatchObject({ requestId: first.value.requestId, outcome: 'ran' });
    expect(entries(queueOf(world).inbox)).toEqual([`${second.value.requestId}.json`]);
    expect(stubRunCount(world)).toBe(1);
  }, 120_000);

  it('resumed answer reaches its conversation', async () => {
    const world = botWorld();
    const item = writeItem(world, 'manual-ok', { prompt: 'Continue the parked work.' });
    const rewritten = writeNeedsYouItem(world.stateRoot, { ...item, conversationId: 'talk' });
    if (!rewritten.ok) throw new Error(rewritten.reason);
    const answered = answerItem({ checkoutRoot: world.checkoutRoot, itemId: item.id, text: 'merge', env: world.env, surface: 'terminal' });
    if (!answered.ok) throw new Error(answered.reason);
    const [queued] = entries(queueOf(world).inbox);
    const request = JSON.parse(readFileSync(join(queueOf(world).inbox, queued as string), 'utf8')) as { conversationId?: string };
    expect(request.conversationId).toBe('talk');

    const report = await drain(world);
    if (!report.ok) throw new Error(report.reason);
    expect(report.value.lines[0]).toMatchObject({ outcome: 'ran' });
    const runId = report.value.lines[0]?.runId as string;

    const file = conversationFile(world.stateRoot, IDENTITY, 'talk');
    if (!file.ok) throw new Error(file.reason);
    const read = readConversation(file.value);
    expect(read.messages).toHaveLength(1);
    expect(read.messages[0]).toMatchObject({
      role: 'bot',
      botId: 'manual-ok',
      by: 'bot',
      runId,
      text: 'stub done',
      id: `msg-${runId}`,
    });
    const record = records(world).find((entry) => entry.identity.runId === runId);
    expect(record?.request.resumedItemId).toBe(item.id);
    expect(report.value.lines[0]?.reply).toEqual(read.messages[0]);
  }, 120_000);

  it('a chat request that fails is quarantined, not retried, and leaves one bot message', async () => {
    const world = botWorld();
    storeAsked(world, 'talk', 'msg-test-1', 'crash');
    const sent = enqueueFromCheckout(
      world.checkoutRoot,
      { workflowId: 'crash', source: CHAT_SOURCE, eventId: 'msg-test-1', prompt: 'hello', conversationId: 'talk' },
      world.env,
    );
    if (!sent.ok) throw new Error(sent.reason);
    const drained = await drain(world);
    if (!drained.ok) throw new Error(drained.reason);
    expect(drained.value.lines[0]?.outcome).toBe('quarantined');
    expect(entries(queueOf(world).inbox)).toEqual([]);
    expect(entries(queueOf(world).quarantine)).toContain(`${sent.value.requestId}.json`);
    expect(stubRunCount(world)).toBe(1);

    const file = conversationFile(world.stateRoot, IDENTITY, 'talk');
    if (!file.ok) throw new Error(file.reason);
    const read = readConversation(file.value);
    expect(read.messages).toHaveLength(2);
    expect(read.messages[1]?.role).toBe('bot');
    expect(read.messages[1]?.text.startsWith('failed: ')).toBe(true);
  }, 120_000);

  it('a chat request that stops the pass is quarantined with a failed reply, not put back', async () => {
    const world = botWorld();
    storeAsked(world, 'talk', 'msg-test-2', 'manual-ok');
    const sent = enqueueFromCheckout(
      world.checkoutRoot,
      { workflowId: 'manual-ok', source: CHAT_SOURCE, eventId: 'msg-test-2', prompt: 'hello', conversationId: 'talk' },
      world.env,
    );
    if (!sent.ok) throw new Error(sent.reason);
    const unavailable = async (): Promise<RunOutcome> => ({
      kind: 'failed',
      reason: 'executor-unavailable',
      class: 'environment',
      runId: 'run-path',
      recordPath: null,
      recursionGuard: false,
    });

    const drained = await drain(world, { runBot: unavailable });
    expect(drained).toMatchObject({ ok: false, reason: 'drain-stopped', detail: 'executor-unavailable' });
    expect(entries(queueOf(world).inbox)).toEqual([]);
    expect(entries(queueOf(world).quarantine)).toContain(`${sent.value.requestId}.json`);

    const file = conversationFile(world.stateRoot, IDENTITY, 'talk');
    if (!file.ok) throw new Error(file.reason);
    const read = readConversation(file.value);
    expect(read.messages).toHaveLength(2);
    expect(read.messages[1]?.role).toBe('bot');
    expect(read.messages[1]?.text).toBe('failed: executor-unavailable');
  }, 120_000);

  it('an item and a request carrying conversationId validate', () => {
    const world = botWorld();
    const item = writeItem(world, 'manual-ok');
    expect(validateNeedsYouItem({ ...item, conversationId: 'talk' }).ok).toBe(true);
    expect(validateNeedsYouItem({ ...item, conversationId: '../x' })).toEqual({
      ok: false,
      reason: 'item-field-invalid',
      detail: 'conversationId',
    });

    const built = buildRequest({
      workflowId: 'manual-ok',
      source: 'chat',
      eventId: 'msg-1',
      target: { identity: IDENTITY, path: world.checkoutRoot },
      conversationId: 'talk',
    });
    if (!built.ok) throw new Error(built.reason);
    expect(built.value.conversationId).toBe('talk');
    expect(validateRequest(built.value).ok).toBe(true);

    const plain = buildRequest({
      workflowId: 'manual-ok',
      source: 'chat',
      eventId: 'msg-1',
      target: { identity: IDENTITY, path: world.checkoutRoot },
    });
    if (!plain.ok) throw new Error(plain.reason);
    expect('conversationId' in plain.value).toBe(false);
    expect(validateRequest({ ...built.value, conversationId: '../x' })).toEqual({
      ok: false,
      reason: 'request-field-invalid',
      detail: 'conversationId',
    });
  }, 120_000);

  it('names a malformed request by its id without the file suffix', async () => {
    const world = botWorld();
    mkdirSync(queueOf(world).inbox, { recursive: true });
    writeFileSync(join(queueOf(world).inbox, 'rq-0123456789abcdef0123456789abcdef.json'), 'not json');
    const drained = await drain(world);
    if (!drained.ok) throw new Error(drained.reason);
    expect(drained.value.lines[0]).toMatchObject({
      requestId: 'rq-0123456789abcdef0123456789abcdef',
      outcome: 'quarantined',
      reason: 'malformed-request',
    });
  }, 120_000);

  it('warns about a claimed entry and a request left for the next pass', () => {
    const world = botWorld();
    approveBots(world);

    // A claim whose owner is still running stays in the claimed folder, so the pass begins with it.
    const held = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'test', eventId: 'evt-held' }, world.env);
    if (!held.ok) throw new Error(held.reason);
    const claimedName = `${held.value.requestId}.json`;
    renameSync(join(queueOf(world).inbox, claimedName), join(queueOf(world).claimed, claimedName));
    writeFileSync(join(queueOf(world).claimed, `${claimedName}.owner.json`), `${JSON.stringify({ pid: process.pid, claimedAt: new Date().toISOString() })}\n`);

    // A failing run goes back to the watched folder, so the pass ends with this request still there.
    const failing = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'crash', source: 'test', eventId: 'evt-failing' }, world.env);
    if (!failing.ok) throw new Error(failing.reason);

    const run = runCli(world, ['drain']);

    expect(run.stdout).toContain(`${failing.value.requestId} retry`);
    expect(run.stderr).toContain(`bots: ${claimedName} was already claimed when this pass began; it is not redispatched`);
    expect(run.stderr).toContain('bots: 1 request(s) remain in the watched folder for the next pass');
    expect(run.status).toBe(EXIT_CODES.runFailure);
    expect(entries(queueOf(world).inbox)).toEqual([`${failing.value.requestId}.json`]);
    expect(entries(queueOf(world).claimed)).toContain(claimedName);
  }, 120_000);
});

describe('a queued chat run is rendered at dispatch', () => {
  /** A file `h1, h2, b1, h3` in one conversation, as a person who sent two quick messages and a third later leaves it. */
  function seed(world: BotWorld, conversationId: string): void {
    const file = conversationFile(world.stateRoot, IDENTITY, conversationId);
    if (!file.ok) throw new Error(file.reason);
    const lines = [
      humanMessage({ id: 'msg-h1', conversationId, botId: 'manual-ok', text: 'H1-TEXT first question', by: 'ada', at: new Date('2026-12-05T10:00:00Z') }),
      humanMessage({ id: 'msg-h2', conversationId, botId: 'manual-ok', text: 'H2-TEXT second question', by: 'ada', at: new Date('2026-12-05T10:00:05Z') }),
      botMessage({ conversationId, botId: 'manual-ok', runId: 'run-b1', requestId: 'rq-b1', text: 'B1-TEXT answer to the first', at: new Date('2026-12-05T10:00:30Z') }),
      humanMessage({ id: 'msg-h3', conversationId, botId: 'manual-ok', text: 'H3-TEXT a later question', by: 'ada', at: new Date('2026-12-05T10:01:00Z') }),
    ];
    for (const message of lines) {
      const appended = appendMessage(file.value, message);
      if (!appended.ok) throw new Error(appended.reason);
    }
  }

  /** Queue the chat request of one stored message, with a send-time block that is stale by the time it runs. */
  function queueChat(world: BotWorld, conversationId: string, messageId: string): string {
    const sent = enqueueFromCheckout(
      world.checkoutRoot,
      { workflowId: 'manual-ok', source: CHAT_SOURCE, eventId: messageId, prompt: 'STALE-SEND-TIME-BLOCK', conversationId },
      world.env,
    );
    if (!sent.ok) throw new Error(sent.reason);
    return sent.value.requestId;
  }

  /** A runner that records the prompt it was handed and answers once. */
  function recording(): { prompts: string[]; runBot: (input: RunBotInput) => Promise<RunOutcome> } {
    const prompts: string[] = [];
    return {
      prompts,
      runBot: async (input) => {
        prompts.push(input.request?.kind === 'queued' ? input.request.prompt : '');
        return { kind: 'completed', runId: `run-dispatch-${prompts.length}`, recordPath: null, answer: 'DISPATCH-REPLY' };
      },
    };
  }

  it('sees the reply that landed while it waited, its own message last, and no later human message', async () => {
    const world = botWorld();
    seed(world, 'standup');
    queueChat(world, 'standup', 'msg-h2');
    const runner = recording();
    const drained = await drain(world, { runBot: runner.runBot });
    if (!drained.ok) throw new Error(drained.reason);

    expect(runner.prompts[0]).toBe(['<conversation id="standup">', CONVERSATION_LABEL, '<human> H1-TEXT first question', '<bot> B1-TEXT answer to the first', '<human> H2-TEXT second question', '</conversation>'].join('\n'));
  }, 120_000);

  it('runs on its stored block and appends no reply when its message was cleared', async () => {
    const world = botWorld();
    queueChat(world, 'cleared', 'msg-gone');
    const runner = recording();
    const drained = await drain(world, { runBot: runner.runBot });
    if (!drained.ok) throw new Error(drained.reason);

    expect(runner.prompts[0]).toBe('STALE-SEND-TIME-BLOCK');
    expect(drained.value.lines[0]?.reply).toBeNull();
    const file = conversationFile(world.stateRoot, IDENTITY, 'cleared');
    if (!file.ok) throw new Error(file.reason);
    expect(readConversation(file.value).messages).toEqual([]);
  }, 120_000);
});

describe('chat lines drain in the order they were sent', () => {
  /** Two message ids whose request ids sort opposite to the order the messages were sent in. */
  function reversedPair(): [string, string] {
    for (let index = 0; index < 1000; index += 1) {
      const first = `msg-order-a${index}`;
      const second = `msg-order-b${index}`;
      if (requestIdFor('manual-ok', `${CHAT_SOURCE}:${second}`) < requestIdFor('manual-ok', `${CHAT_SOURCE}:${first}`)) return [first, second];
    }
    throw new Error('no reversed pair found');
  }

  it('runs the earlier line first, so it never sees the answer to a later one', async () => {
    const world = botWorld();
    const [first, second] = reversedPair();
    const file = conversationFile(world.stateRoot, IDENTITY, 'ordered');
    if (!file.ok) throw new Error(file.reason);
    const sent = [
      { id: first, text: 'FIRST-LINE pick a fruit', at: new Date(Date.now() - 2_000) },
      { id: second, text: 'SECOND-LINE which fruit was it?', at: new Date(Date.now() - 1_000) },
    ];
    for (const line of sent) {
      const appended = appendMessage(file.value, humanMessage({ id: line.id, conversationId: 'ordered', botId: 'manual-ok', text: line.text, by: 'ada', at: line.at }));
      if (!appended.ok) throw new Error(appended.reason);
      const queued = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: CHAT_SOURCE, eventId: line.id, prompt: 'SEND-TIME', conversationId: 'ordered', now: line.at }, world.env);
      if (!queued.ok) throw new Error(queued.reason);
    }
    const prompts: string[] = [];
    const runBot = async (input: RunBotInput): Promise<RunOutcome> => {
      prompts.push(input.request?.kind === 'queued' ? input.request.prompt : '');
      return { kind: 'completed', runId: `run-order-${prompts.length}`, recordPath: null, answer: `REPLY-${prompts.length}` };
    };
    const drained = await drain(world, { runBot });
    if (!drained.ok) throw new Error(drained.reason);

    expect(prompts).toHaveLength(2);
    expect(prompts[0]).toContain('FIRST-LINE');
    expect(prompts[0]).not.toContain('SECOND-LINE');
    expect(prompts[1]?.indexOf('<bot> REPLY-1')).toBeGreaterThan(prompts[1]?.indexOf('FIRST-LINE') ?? -1);
    expect(prompts[1]?.indexOf('SECOND-LINE')).toBeGreaterThan(prompts[1]?.indexOf('<bot> REPLY-1') ?? -1);
  }, 120_000);
});

describe('a conversation cleared while its run works', () => {
  /** Store one asked message and queue its chat request. */
  function asked(world: BotWorld, conversationId: string, messageId: string): void {
    storeAsked(world, conversationId, messageId, 'manual-ok');
    const queued = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: CHAT_SOURCE, eventId: messageId, prompt: 'SEND-TIME', conversationId }, world.env);
    if (!queued.ok) throw new Error(queued.reason);
  }

  it('gets no reply line back when the file is removed mid-run', async () => {
    const world = botWorld();
    asked(world, 'midrun', 'msg-midrun-1');
    const runBot = async (): Promise<RunOutcome> => {
      const removed = removeConversation(world.stateRoot, IDENTITY, 'midrun');
      if (!removed.ok) throw new Error(removed.reason);
      return { kind: 'completed', runId: 'run-midrun-1', recordPath: null, answer: 'LATE-REPLY' };
    };
    const drained = await drain(world, { runBot });
    if (!drained.ok) throw new Error(drained.reason);

    const file = conversationFile(world.stateRoot, IDENTITY, 'midrun');
    if (!file.ok) throw new Error(file.reason);
    expect(() => statSync(file.value)).toThrow();
    expect(drained.value.lines[0]?.reply).toBeNull();
  }, 120_000);

  it('gets no reply line back when a reset and a new message land mid-run', async () => {
    const world = botWorld();
    asked(world, 'midrun-new', 'msg-midrun-old');
    const runBot = async (): Promise<RunOutcome> => {
      const removed = removeConversation(world.stateRoot, IDENTITY, 'midrun-new');
      if (!removed.ok) throw new Error(removed.reason);
      storeAsked(world, 'midrun-new', 'msg-midrun-fresh', 'manual-ok');
      return { kind: 'completed', runId: 'run-midrun-2', recordPath: null, answer: 'LATE-REPLY' };
    };
    const drained = await drain(world, { runBot });
    if (!drained.ok) throw new Error(drained.reason);

    const file = conversationFile(world.stateRoot, IDENTITY, 'midrun-new');
    if (!file.ok) throw new Error(file.reason);
    expect(readConversation(file.value).messages.map((message) => message.id)).toEqual(['msg-midrun-fresh']);
  }, 120_000);
});

describe('a chat line never overtakes an earlier line of its conversation', () => {
  /** Store two lines of one conversation and queue both, the first queued `at`, the second `later`, with ids that sort against send order. */
  function twoLines(world: BotWorld, conversationId: string, at: Date, later: Date): { first: string; second: string; firstRequest: string } {
    let pair: [string, string] | null = null;
    for (let index = 0; index < 1000 && pair === null; index += 1) {
      const a = `msg-${conversationId}-a${index}`;
      const b = `msg-${conversationId}-b${index}`;
      if (requestIdFor('manual-ok', `${CHAT_SOURCE}:${b}`) < requestIdFor('manual-ok', `${CHAT_SOURCE}:${a}`)) pair = [a, b];
    }
    if (pair === null) throw new Error('no reversed pair found');
    const [first, second] = pair;
    const file = conversationFile(world.stateRoot, IDENTITY, conversationId);
    if (!file.ok) throw new Error(file.reason);
    let firstRequest = '';
    for (const [id, text, when] of [[first, 'FIRST-LINE', at], [second, 'SECOND-LINE', later]] as const) {
      const appended = appendMessage(file.value, humanMessage({ id, conversationId, botId: 'manual-ok', text, by: 'ada', at: when }));
      if (!appended.ok) throw new Error(appended.reason);
      const queued = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: CHAT_SOURCE, eventId: id, prompt: 'SEND-TIME', conversationId, now: when }, world.env);
      if (!queued.ok) throw new Error(queued.reason);
      if (id === first) firstRequest = queued.value.requestId;
    }
    return { first, second, firstRequest };
  }

  /** A runner that records each prompt, answering with the outcome the script names for that call. */
  function scripted(outcomes: Array<'busy' | 'done'>): { prompts: string[]; runBot: (input: RunBotInput) => Promise<RunOutcome> } {
    const prompts: string[] = [];
    return {
      prompts,
      runBot: async (input) => {
        prompts.push(input.request?.kind === 'queued' ? input.request.prompt : '');
        const next = outcomes[prompts.length - 1] ?? 'done';
        return next === 'busy'
          ? { kind: 'refused', cause: 'lease-held', detail: 'held by pid 1', runId: null, recordPath: null, itemId: null }
          : { kind: 'completed', runId: `run-hold-${prompts.length}`, recordPath: null, answer: `REPLY-${prompts.length}` };
      },
    };
  }

  it('leaves a later line in the inbox while an earlier line of the same conversation waits for its not-before time', async () => {
    const world = botWorld();
    const lines = twoLines(world, 'held', new Date(Date.now() - 2_000), new Date(Date.now() - 1_000));
    const inboxFile = join(queueOf(world).inbox, `${lines.firstRequest}.json`);
    const waiting = JSON.parse(readFileSync(inboxFile, 'utf8')) as Record<string, unknown>;
    writeFileSync(inboxFile, JSON.stringify({ ...waiting, notBefore: new Date(Date.now() + 60_000).toISOString() }));
    const runner = scripted(['done']);
    const drained = await drain(world, { runBot: runner.runBot });
    if (!drained.ok) throw new Error(drained.reason);

    expect(runner.prompts).toEqual([]);
    expect(entries(queueOf(world).inbox)).toHaveLength(2);
  }, 120_000);

  it('leaves a later line in the inbox once an earlier line of the same conversation is deferred in the same pass', async () => {
    const world = botWorld();
    twoLines(world, 'busy', new Date(Date.now() - 2_000), new Date(Date.now() - 1_000));
    const runner = scripted(['busy', 'done']);
    const drained = await drain(world, { runBot: runner.runBot });
    if (!drained.ok) throw new Error(drained.reason);

    expect(runner.prompts).toHaveLength(1);
    expect(runner.prompts[0]).toContain('FIRST-LINE');
    expect(entries(queueOf(world).inbox)).toHaveLength(2);
  }, 120_000);

  it('runs two lines queued in the same millisecond in the order the conversation file holds them', async () => {
    const world = botWorld();
    const same = new Date(Date.now() - 1_000);
    twoLines(world, 'tied', same, same);
    const runner = scripted(['done', 'done']);
    const drained = await drain(world, { runBot: runner.runBot });
    if (!drained.ok) throw new Error(drained.reason);

    expect(runner.prompts[0]).toContain('FIRST-LINE');
    expect(runner.prompts[0]).not.toContain('SECOND-LINE');
  }, 120_000);
});

describe('a request that leaves the pass early still holds its conversation', () => {
  /** Store one chat line of a conversation and queue it at the given instant. */
  function chatLine(world: BotWorld, conversationId: string, id: string, text: string, at: Date): string {
    const file = conversationFile(world.stateRoot, IDENTITY, conversationId);
    if (!file.ok) throw new Error(file.reason);
    const appended = appendMessage(file.value, humanMessage({ id, conversationId, botId: 'manual-ok', text, by: 'ada', at }));
    if (!appended.ok) throw new Error(appended.reason);
    const queued = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: CHAT_SOURCE, eventId: id, prompt: 'SEND-TIME', conversationId, now: at }, world.env);
    if (!queued.ok) throw new Error(queued.reason);
    return queued.value.requestId;
  }

  it('holds a later chat line behind a resume of the same conversation that is retried in the pass', async () => {
    const world = botWorld();
    const item = writeItem(world, 'manual-ok');
    const written = writeNeedsYouItem(world.stateRoot, { ...item, conversationId: 'retried' });
    if (!written.ok) throw new Error(written.reason);
    const answered = answerItem({ checkoutRoot: world.checkoutRoot, itemId: item.id, text: 'merge', env: world.env, surface: 'terminal' });
    if (!answered.ok) throw new Error(answered.reason);
    const later = chatLine(world, 'retried', 'msg-retried-1', 'LATER-LINE', new Date(Date.now() + 1_000));
    const kinds: string[] = [];
    const runBot = async (input: RunBotInput): Promise<RunOutcome> => {
      kinds.push(input.request?.kind ?? 'none');
      return input.request?.kind === 'resume'
        ? { kind: 'failed', reason: 'executor-exit', class: null, runId: 'run-resume-fail', recordPath: null, recursionGuard: false }
        : { kind: 'completed', runId: 'run-later', recordPath: null, answer: 'LATER-REPLY' };
    };
    const drained = await drain(world, { runBot });
    if (!drained.ok) throw new Error(drained.reason);

    expect(kinds).toEqual(['resume']);
    expect(entries(queueOf(world).inbox)).toContain(`${later}.json`);
  }, 120_000);

  it('holds a later chat line behind an earlier line of the same conversation another drain claimed first', async () => {
    const world = botWorld();
    const base = Date.now() - 10_000;
    chatLine(world, 'other', 'msg-other-1', 'OTHER-LINE', new Date(base));
    const earlier = chatLine(world, 'raced', 'msg-raced-1', 'EARLIER-LINE', new Date(base + 1_000));
    const later = chatLine(world, 'raced', 'msg-raced-2', 'LATER-LINE', new Date(base + 2_000));
    const prompts: string[] = [];
    const runBot = async (input: RunBotInput): Promise<RunOutcome> => {
      const prompt = input.request?.kind === 'queued' ? input.request.prompt : '';
      prompts.push(prompt);
      // While the first run works, a second drain takes the earlier line of the raced conversation.
      if (prompt.includes('OTHER-LINE')) renameSync(join(queueOf(world).inbox, `${earlier}.json`), join(queueOf(world).claimed, `${earlier}.json`));
      return { kind: 'completed', runId: `run-race-${prompts.length}`, recordPath: null, answer: `REPLY-${prompts.length}` };
    };
    const drained = await drain(world, { runBot });
    if (!drained.ok) throw new Error(drained.reason);

    expect(prompts.some((prompt) => prompt.includes('LATER-LINE'))).toBe(false);
    expect(entries(queueOf(world).inbox)).toContain(`${later}.json`);
  }, 120_000);
});
