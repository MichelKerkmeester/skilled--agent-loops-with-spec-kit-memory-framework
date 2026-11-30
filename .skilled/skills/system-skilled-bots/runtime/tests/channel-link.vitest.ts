// ───────────────────────────────────────────────────────────────────
// MODULE: Channel Link and Roster Tests
// ───────────────────────────────────────────────────────────────────
//
// bots channel link: a chat locks after five wrong codes, and a chat answers
// only as the actor its link names.

import { spawn, spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

import { afterEach, describe, expect, it } from 'vitest';

import { answerItem } from '../lib/answer.js';
import { actionIdFor, answerFromChat } from '../lib/channel-approval.js';
import { GROUP_LINK_WARNING, pairChat, readLinks, readRoster, resolveLink, rosterAdd, rosterRemove, startLink, unlinkChannel } from '../lib/channel-link.js';
import { drainQueue } from '../lib/channel-queue.js';
import { channelLockFile, REPLIES, withStateLock } from '../lib/channel.js';
import { needsYouExpiry, writeNeedsYouItem } from '../lib/needs-you.js';
import { queuePaths } from '../lib/request-queue.js';
import { newRunId } from '../lib/runner.js';
import { needsYouFile, operatorsFile } from '../lib/state-root.js';
import { fakePlatform, keyedAdapter, storeConformanceSecrets, telegramConformanceTransport, temporaryStateRoot } from './channel-support.js';
import { botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { LinksFile } from '../lib/channel-link.js';
import type { NeedsYouItem } from '../lib/needs-you.js';
import type { TemporaryStateRoot } from './channel-support.js';

afterEach(cleanupTemp);

// The child that pairs from a second process, so a lockout is proved to live in the file rather than in memory.
const PAIR_CHILD = `
const [url, stateRoot, identity] = process.argv.slice(2);
const { pairChat } = await import(url);
process.stdout.write(JSON.stringify(pairChat({ stateRoot, identity, channel: 'telegram', chatId: '99887766', senderId: '99887766', text: '123456' })));
`;

// The child that adds members from a second process, so two roster writers race on one file.
const ROSTER_CHILD = `
const [url, stateRoot, identity, prefix] = process.argv.slice(2);
const { rosterAdd } = await import(url);
for (let index = 0; index < 15; index += 1) {
  const result = rosterAdd(stateRoot, identity, prefix + '-' + index, 'member');
  if (!result.ok) throw new Error(result.reason);
}
`;

/** The links file of a world, or a throw when the runtime refuses to read it. */
function linksOf(world: TemporaryStateRoot): LinksFile {
  const read = readLinks(world.stateRoot, world.identity);
  if (!read.ok) throw new Error(read.reason);
  return read.value;
}

/** An open decision item, written the way a parked run writes one. */
function openItem(world: TemporaryStateRoot): NeedsYouItem {
  const now = new Date();
  const id = newRunId(now);
  const item: NeedsYouItem = {
    id,
    runId: id,
    botId: 'digest',
    identity: world.identity,
    question: 'Ship the release?',
    options: [],
    createdAt: now.toISOString(),
    expiresAt: needsYouExpiry(now, 7),
    evidence: [],
    prompt: 'The parked prompt.',
    specFolder: null,
    answer: null,
    resumeRequestId: null,
  };
  const written = writeNeedsYouItem(world.stateRoot, item);
  if (!written.ok) throw new Error(written.reason);
  return item;
}

/** The item file exactly as it sits on disk, so a refusal can be proved to have written nothing. */
function itemBytes(world: TemporaryStateRoot, id: string): string {
  return readFileSync(needsYouFile(world.stateRoot, world.identity, id), 'utf8');
}

/** The resume requests waiting in the inbox, or none when the folder was never made. */
function inboxEntries(world: TemporaryStateRoot): string[] {
  const inbox = queuePaths(world.stateRoot, world.identity).inbox;
  return existsSync(inbox) ? readdirSync(inbox) : [];
}

/** A six-digit code that is not the pending one, so an attempt is wrong without being malformed. */
function wrongCode(code: string): string {
  return code === '000000' ? '111111' : '000000';
}

describe('bots channel link', () => {
  it('locks a chat after five wrong codes', async () => {
    const world = temporaryStateRoot();
    const runtime = resolve(import.meta.dirname, '..');
    expect(rosterAdd(world.stateRoot, world.identity, 'ada', 'owner').ok).toBe(true);

    const startedAt = Date.now();
    const started = startLink({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', actor: 'ada' });
    expect(started.ok).toBe(true);
    if (!started.ok) throw new Error(started.reason);
    expect(started.value.code).toMatch(/^[0-9]{6}$/);

    const pending = linksOf(world).codes.telegram;
    if (pending === undefined) throw new Error('expected a pending telegram code');
    expect(pending.actor).toBe('ada');
    expect(pending.failures).toBe(0);
    const ttl = Date.parse(pending.expiresAt) - startedAt;
    expect(ttl).toBeGreaterThanOrEqual(4 * 60 * 1000);
    expect(ttl).toBeLessThanOrEqual(6 * 60 * 1000);

    const pairFrom = (chatId: string, text: string, now?: Date) =>
      pairChat({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', chatId, senderId: chatId, text, now });

    // Text that is not six digits counts nothing, so a chat cannot spend its guesses on a greeting.
    expect(pairFrom('99887766', 'hello')).toEqual({ ok: true, value: { kind: 'not-a-code' } });
    expect(linksOf(world).lockouts['telegram:99887766']).toBeUndefined();

    const wrong = wrongCode(started.value.code);
    for (const codesLeft of [4, 3, 2, 1]) {
      expect(pairFrom('99887766', wrong)).toEqual({ ok: true, value: { kind: 'wrong-code', codesLeft } });
    }
    expect(pairFrom('99887766', wrong)).toEqual({ ok: true, value: { kind: 'locked', secondsLeft: 300 } });

    const lockout = linksOf(world).lockouts['telegram:99887766'];
    if (lockout === undefined) throw new Error('expected a lockout for the chat');
    expect(lockout.failures).toBe(5);
    expect(typeof lockout.lockedUntil).toBe('string');
    if (lockout.lockedUntil === null) throw new Error('expected a locked chat');
    expect(linksOf(world).codes.telegram).toBeUndefined();

    // The right code is no help once the chat is locked, and the lock is checked before the code is.
    const sixth = pairFrom('99887766', started.value.code);
    expect(sixth).toMatchObject({ ok: true, value: { kind: 'locked' } });
    if (!sixth.ok || sixth.value.kind !== 'locked') throw new Error('expected a locked chat');
    expect(sixth.value.secondsLeft).toBeGreaterThan(0);
    expect(sixth.value.secondsLeft).toBeLessThanOrEqual(300);
    expect(linksOf(world).links['telegram:99887766']).toBeUndefined();

    // The lockout is a file, so a second process reads the same lock the first one wrote.
    const folder = tempDir('bots-pair-');
    const childPath = join(folder, 'child.mts');
    writeFileSync(childPath, PAIR_CHILD);
    const child = spawnSync(
      process.execPath,
      ['--import', 'tsx', childPath, pathToFileURL(resolve(runtime, 'lib', 'channel-link.ts')).href, world.stateRoot, world.identity],
      { cwd: runtime, env: world.env, encoding: 'utf8' },
    );
    expect(child.status, child.stderr).toBe(0);
    const fromChild = JSON.parse(child.stdout) as { ok: boolean; value: { kind: string; secondsLeft: number } };
    expect(fromChild.ok).toBe(true);
    expect(fromChild.value.kind).toBe('locked');
    expect(fromChild.value.secondsLeft).toBeGreaterThan(0);
    expect(fromChild.value.secondsLeft).toBeLessThanOrEqual(300);

    // Once the lock has run out the chat is unlinked again and the lockout entry is gone.
    const expired = pairFrom('99887766', 'hello', new Date(Date.parse(lockout.lockedUntil) + 1000));
    expect(expired).toEqual({ ok: true, value: { kind: 'not-a-code' } });
    expect(linksOf(world).lockouts['telegram:99887766']).toBeUndefined();

    // Five wrong codes across two chats void the code, so a second account cannot start a fresh five guesses.
    const second = startLink({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', actor: 'ada' });
    expect(second.ok).toBe(true);
    if (!second.ok) throw new Error(second.reason);
    const fresh = second.value.code;
    const freshWrong = wrongCode(fresh);
    for (let attempt = 0; attempt < 3; attempt += 1) {
      expect(pairFrom('111', freshWrong)).toMatchObject({ ok: true, value: { kind: 'wrong-code' } });
    }
    for (let attempt = 0; attempt < 2; attempt += 1) {
      expect(pairFrom('222', freshWrong)).toMatchObject({ ok: true, value: { kind: 'wrong-code' } });
    }
    expect(linksOf(world).codes.telegram).toBeUndefined();
    expect(pairFrom('111', fresh)).toEqual({ ok: true, value: { kind: 'wrong-code', codesLeft: 1 } });
    expect(linksOf(world).links['telegram:111']).toBeUndefined();

    // A linked actor's refusals are counted per actor, so they never lock the chat the others share.
    expect(rosterAdd(world.stateRoot, world.identity, 'grace', 'member').ok).toBe(true);
    const grace = startLink({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', actor: 'grace' });
    expect(grace.ok).toBe(true);
    if (!grace.ok) throw new Error(grace.reason);
    expect(pairFrom('333', grace.value.code)).toMatchObject({
      ok: true,
      value: { kind: 'linked', link: { actor: 'grace', senderId: '333' } },
    });
    expect(rosterRemove(world.stateRoot, world.identity, 'grace').ok).toBe(true);

    const item = openItem(world);
    for (let attempt = 0; attempt < 5; attempt += 1) {
      const refused = answerItem({
        checkoutRoot: world.checkoutRoot,
        itemId: item.id,
        text: 'yes',
        env: world.env,
        actor: 'grace',
        surface: 'channel',
      });
      expect(refused).toMatchObject({ ok: false, reason: 'answer-not-approver' });
    }
    expect(linksOf(world).lockouts['telegram:333']).toBeUndefined();
    expect(resolveLink(world.stateRoot, world.identity, 'telegram', '333', '333')).toMatchObject({
      ok: true,
      value: { actor: 'grace' },
    });
    expect(pairFrom('333', 'hello')).toMatchObject({ ok: true, value: { kind: 'already-linked' } });
  }, 120_000);

  it('refuses a chat whose actor is off the roster', () => {
    const world = temporaryStateRoot();
    expect(rosterAdd(world.stateRoot, world.identity, 'ada', 'owner').ok).toBe(true);
    expect(rosterAdd(world.stateRoot, world.identity, 'bob', 'member').ok).toBe(true);

    const started = startLink({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', actor: 'bob' });
    expect(started.ok).toBe(true);
    if (!started.ok) throw new Error(started.reason);
    const paired = pairChat({
      stateRoot: world.stateRoot,
      identity: world.identity,
      channel: 'telegram',
      chatId: '5550001',
      senderId: '5550001',
      text: started.value.code,
    });
    expect(paired).toMatchObject({ ok: true, value: { kind: 'linked', link: { actor: 'bob', senderId: '5550001' } } });

    // A name the roster does not carry mints no code, so the refusal leaves the links file as it was.
    expect(startLink({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', actor: 'mallory' })).toEqual({
      ok: false,
      reason: 'answer-not-approver',
      detail: 'mallory',
    });
    expect(linksOf(world).codes.telegram).toBeUndefined();

    expect(rosterRemove(world.stateRoot, world.identity, 'bob').ok).toBe(true);
    const item = openItem(world);
    const before = itemBytes(world, item.id);

    const link = resolveLink(world.stateRoot, world.identity, 'telegram', '5550001', '5550001');
    expect(link.ok).toBe(true);
    if (!link.ok) throw new Error(link.reason);
    const answer = answerItem({
      checkoutRoot: world.checkoutRoot,
      itemId: item.id,
      text: 'yes',
      env: world.env,
      actor: link.value.actor,
      surface: 'channel',
    });
    expect(answer).toEqual({ ok: false, reason: 'answer-not-approver', detail: 'bob' });
    expect(itemBytes(world, item.id)).toBe(before);
    expect(inboxEntries(world)).toEqual([]);

    // The actor comes from the link record and never from the message, so a press from another sender reaches no answer.
    expect(resolveLink(world.stateRoot, world.identity, 'telegram', '5550001', '9990009')).toEqual({
      ok: false,
      reason: 'channel-unlinked',
      detail: 'sender mismatch',
    });
    expect(resolveLink(world.stateRoot, world.identity, 'telegram', '4242', '4242')).toEqual({
      ok: false,
      reason: 'channel-unlinked',
      detail: 'no link',
    });

    // An absent roster refuses every channel answer, and the item is left exactly as it was.
    rmSync(operatorsFile(world.stateRoot, world.identity));
    const missing = answerItem({
      checkoutRoot: world.checkoutRoot,
      itemId: item.id,
      text: 'yes',
      env: world.env,
      actor: 'ada',
      surface: 'channel',
    });
    expect(missing).toMatchObject({ ok: false, reason: 'channel-roster-missing' });
    expect(itemBytes(world, item.id)).toBe(before);
  }, 120_000);
});

describe('IO-02 roster gate refuses a chat run from an actor off the roster', () => {
  it('queues no request and replies M24, and a roster actor still starts a run', async () => {
    const world = botWorld();
    writeBot(world, 'digest', '---\nid: digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nReport on the notes folder.\n');
    const conformance = { stateRoot: world.stateRoot, identity: IDENTITY, checkoutRoot: world.checkoutRoot, env: world.env };
    storeConformanceSecrets(conformance);

    expect(rosterAdd(world.stateRoot, IDENTITY, 'ada', 'owner').ok).toBe(true);
    expect(rosterAdd(world.stateRoot, IDENTITY, 'bob', 'member').ok).toBe(true);

    const started = startLink({ stateRoot: world.stateRoot, identity: IDENTITY, channel: 'telegram', actor: 'bob' });
    expect(started.ok).toBe(true);
    if (!started.ok) throw new Error(started.reason);
    const paired = pairChat({ stateRoot: world.stateRoot, identity: IDENTITY, channel: 'telegram', chatId: '81234567', senderId: '81234567', text: started.value.code });
    expect(paired).toMatchObject({ ok: true, value: { kind: 'linked' } });

    expect(rosterRemove(world.stateRoot, IDENTITY, 'bob').ok).toBe(true);

    const platform = fakePlatform('telegram');
    const transport = telegramConformanceTransport(conformance, platform);
    const typed = (updateId: number, text: string): unknown => ({ update_id: updateId, message: { message_id: 500 + updateId, date: 1764104700, chat: { id: 81234567, type: 'private' }, from: { id: 81234567, is_bot: false, first_name: 'Bob' }, text } });
    const inboxRequests = (): string[] => {
      const inbox = queuePaths(world.stateRoot, IDENTITY).inbox;
      return existsSync(inbox) ? readdirSync(inbox).filter((name) => name.endsWith('.json')) : [];
    };

    // The link still names bob, so the roster alone is what refuses the run.
    platform.telegramUpdates.push([typed(60, '@digest summarise the notes')]);
    expect(await transport.pollOnce()).toMatchObject({ ok: true, updates: 1 });
    expect(inboxRequests()).toEqual([]);

    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: keyedAdapter(transport, platform) } });
    const texts = platform.requests.filter((call) => call.url.endsWith('/sendMessage')).map((call) => String((JSON.parse(call.body) as { text: unknown }).text));
    expect(texts).toEqual([REPLIES.M24({ actor: 'bob' })]);

    // The same chat starts a run once the roster names its actor again.
    expect(rosterAdd(world.stateRoot, IDENTITY, 'bob', 'member').ok).toBe(true);
    platform.telegramUpdates.push([typed(61, '@digest summarise the notes')]);
    expect(await transport.pollOnce()).toMatchObject({ ok: true, updates: 1 });
    const queued = inboxRequests();
    expect(queued).toHaveLength(1);
    const request = JSON.parse(readFileSync(join(queuePaths(world.stateRoot, IDENTITY).inbox, queued[0]), 'utf8')) as { workflowId: string; source: string };
    expect(request).toMatchObject({ workflowId: 'digest', source: 'chat' });
  }, 120_000);

  it('gives an actor off the roster the same reply for a bot id this host runs and one it does not', async () => {
    const world = botWorld();
    writeBot(world, 'digest', '---\nid: digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nReport on the notes folder.\n');
    const conformance = { stateRoot: world.stateRoot, identity: IDENTITY, checkoutRoot: world.checkoutRoot, env: world.env };
    storeConformanceSecrets(conformance);

    expect(rosterAdd(world.stateRoot, IDENTITY, 'ada', 'owner').ok).toBe(true);
    expect(rosterAdd(world.stateRoot, IDENTITY, 'bob', 'member').ok).toBe(true);

    const started = startLink({ stateRoot: world.stateRoot, identity: IDENTITY, channel: 'telegram', actor: 'bob' });
    expect(started.ok).toBe(true);
    if (!started.ok) throw new Error(started.reason);
    const paired = pairChat({ stateRoot: world.stateRoot, identity: IDENTITY, channel: 'telegram', chatId: '81234567', senderId: '81234567', text: started.value.code });
    expect(paired).toMatchObject({ ok: true, value: { kind: 'linked' } });

    expect(rosterRemove(world.stateRoot, IDENTITY, 'bob').ok).toBe(true);

    const platform = fakePlatform('telegram');
    const transport = telegramConformanceTransport(conformance, platform);
    const typed = (updateId: number, text: string): unknown => ({ update_id: updateId, message: { message_id: 500 + updateId, date: 1764104700, chat: { id: 81234567, type: 'private' }, from: { id: 81234567, is_bot: false, first_name: 'Bob' }, text } });
    const inboxRequests = (): string[] => {
      const inbox = queuePaths(world.stateRoot, IDENTITY).inbox;
      return existsSync(inbox) ? readdirSync(inbox).filter((name) => name.endsWith('.json')) : [];
    };

    // The gate runs before the address check, so a bot id this host runs and one it does not are refused alike.
    platform.telegramUpdates.push([typed(70, '@digest summarise the notes')]);
    expect(await transport.pollOnce()).toMatchObject({ ok: true, updates: 1 });
    platform.telegramUpdates.push([typed(71, '@nosuchbot summarise the notes')]);
    expect(await transport.pollOnce()).toMatchObject({ ok: true, updates: 1 });
    expect(inboxRequests()).toEqual([]);

    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: keyedAdapter(transport, platform) } });
    const texts = platform.requests.filter((call) => call.url.endsWith('/sendMessage')).map((call) => String((JSON.parse(call.body) as { text: unknown }).text));
    expect(texts).toEqual([REPLIES.M24({ actor: 'bob' }), REPLIES.M24({ actor: 'bob' })]);
  }, 120_000);

  it('gives a host with no roster the no-roster reply on a run start', async () => {
    const world = botWorld();
    writeBot(world, 'digest', '---\nid: digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nReport on the notes folder.\n');
    const conformance = { stateRoot: world.stateRoot, identity: IDENTITY, checkoutRoot: world.checkoutRoot, env: world.env };
    storeConformanceSecrets(conformance);

    expect(rosterAdd(world.stateRoot, IDENTITY, 'ada', 'owner').ok).toBe(true);
    expect(rosterAdd(world.stateRoot, IDENTITY, 'bob', 'member').ok).toBe(true);

    const started = startLink({ stateRoot: world.stateRoot, identity: IDENTITY, channel: 'telegram', actor: 'bob' });
    expect(started.ok).toBe(true);
    if (!started.ok) throw new Error(started.reason);
    const paired = pairChat({ stateRoot: world.stateRoot, identity: IDENTITY, channel: 'telegram', chatId: '81234567', senderId: '81234567', text: started.value.code });
    expect(paired).toMatchObject({ ok: true, value: { kind: 'linked' } });

    // The link still names bob, so the absent roster alone is what refuses the run.
    rmSync(operatorsFile(world.stateRoot, IDENTITY));

    const platform = fakePlatform('telegram');
    const transport = telegramConformanceTransport(conformance, platform);
    const typed = (updateId: number, text: string): unknown => ({ update_id: updateId, message: { message_id: 500 + updateId, date: 1764104700, chat: { id: 81234567, type: 'private' }, from: { id: 81234567, is_bot: false, first_name: 'Bob' }, text } });
    const inboxRequests = (): string[] => {
      const inbox = queuePaths(world.stateRoot, IDENTITY).inbox;
      return existsSync(inbox) ? readdirSync(inbox).filter((name) => name.endsWith('.json')) : [];
    };

    platform.telegramUpdates.push([typed(80, '@digest summarise the notes')]);
    expect(await transport.pollOnce()).toMatchObject({ ok: true, updates: 1 });
    expect(inboxRequests()).toEqual([]);

    await drainQueue({ stateRoot: world.stateRoot, identity: IDENTITY, transports: { telegram: keyedAdapter(transport, platform) } });
    const texts = platform.requests.filter((call) => call.url.endsWith('/sendMessage')).map((call) => String((JSON.parse(call.body) as { text: unknown }).text));
    expect(texts).toEqual([REPLIES.M17()]);
  }, 120_000);

  it('still answers an answer from an actor off the roster with M14', () => {
    const world = temporaryStateRoot();
    expect(rosterAdd(world.stateRoot, world.identity, 'ada', 'owner').ok).toBe(true);
    expect(rosterAdd(world.stateRoot, world.identity, 'bob', 'member').ok).toBe(true);

    const started = startLink({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', actor: 'bob' });
    expect(started.ok).toBe(true);
    if (!started.ok) throw new Error(started.reason);
    const paired = pairChat({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', chatId: '5550001', senderId: '5550001', text: started.value.code });
    expect(paired).toMatchObject({ ok: true, value: { kind: 'linked' } });

    expect(rosterRemove(world.stateRoot, world.identity, 'bob').ok).toBe(true);
    const item = openItem(world);

    const link = resolveLink(world.stateRoot, world.identity, 'telegram', '5550001', '5550001');
    expect(link.ok).toBe(true);
    if (!link.ok) throw new Error(link.reason);

    // A press takes the answer path the four chat transports reach, and the link record alone names the actor.
    const outcome = answerFromChat({
      stateRoot: world.stateRoot,
      identity: world.identity,
      channel: 'telegram',
      conversation: { id: '5550001', isGroup: false },
      actor: link.value.actor,
      actionId: actionIdFor(item.id, 1),
      text: '',
      delivered: () => true,
      answer: ({ itemId, text }) =>
        answerItem({ checkoutRoot: world.checkoutRoot, itemId, text, env: world.env, actor: link.value.actor, surface: 'channel' }),
    });
    expect(outcome).toMatchObject({ ok: true, value: { kind: 'reply', reason: 'answer-not-approver' } });
    if (!outcome.ok || outcome.value.kind !== 'reply') throw new Error('the press reached no reply');
    expect(outcome.value.text).toBe(REPLIES.M14({ actor: 'bob' }));
    expect(outcome.value.text).not.toBe(REPLIES.M24({ actor: 'bob' }));
  }, 120_000);
});

describe('IO-02 unlink drops the pending code and keeps a lockout', () => {
  it('drops the pending code, keeps the lockout and the old code links nothing', () => {
    const world = temporaryStateRoot();
    expect(rosterAdd(world.stateRoot, world.identity, 'ada', 'owner').ok).toBe(true);

    // A chat that guesses before any code exists locks itself out, so the lockout is the file's rather than the code's.
    const guess = (text: string) =>
      pairChat({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', chatId: '4242', senderId: '4242', text });
    for (let attempt = 0; attempt < 4; attempt += 1) {
      expect(guess('000000')).toMatchObject({ ok: true, value: { kind: 'wrong-code' } });
    }
    expect(guess('000000')).toMatchObject({ ok: true, value: { kind: 'locked' } });
    const lockout = linksOf(world).lockouts['telegram:4242'];
    expect(lockout).toBeDefined();

    const started = startLink({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', actor: 'ada' });
    expect(started.ok).toBe(true);
    if (!started.ok) throw new Error(started.reason);
    expect(linksOf(world).codes.telegram).toBeDefined();

    expect(unlinkChannel(world.stateRoot, world.identity, 'telegram')).toEqual({ ok: true, value: { removedLinks: 0 } });
    expect(linksOf(world).codes.telegram).toBeUndefined();
    expect(linksOf(world).lockouts['telegram:4242']).toEqual(lockout);

    // The code minted before the unlink is gone, so the chat that sends it back is counted as a wrong guess.
    expect(pairChat({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', chatId: '5550001', senderId: '5550001', text: started.value.code })).toEqual({
      ok: true,
      value: { kind: 'wrong-code', codesLeft: 4 },
    });
    expect(linksOf(world).links['telegram:5550001']).toBeUndefined();
  });
});

describe('IO-02 roster lock lets two roster writes at once both land', () => {
  it('waits for the links lock before it writes the roster', () => {
    const world = temporaryStateRoot();
    expect(rosterAdd(world.stateRoot, world.identity, 'ada', 'owner').ok).toBe(true);
    const before = readFileSync(operatorsFile(world.stateRoot, world.identity), 'utf8');

    // A roster write takes the lock the links file takes, so a held lock refuses it rather than writing over the holder.
    withStateLock(channelLockFile(world.stateRoot, world.identity, 'links'), () => {
      expect(() => rosterAdd(world.stateRoot, world.identity, 'carol', 'member')).toThrow(/channel-busy/);
      expect(() => rosterRemove(world.stateRoot, world.identity, 'ada')).toThrow(/channel-busy/);
    });

    expect(readFileSync(operatorsFile(world.stateRoot, world.identity), 'utf8')).toBe(before);
    expect(rosterAdd(world.stateRoot, world.identity, 'carol', 'member')).toEqual({ ok: true, value: { written: true } });
  }, 120_000);

  it('lands every member two processes add at once', async () => {
    const world = temporaryStateRoot();
    expect(rosterAdd(world.stateRoot, world.identity, 'ada', 'owner').ok).toBe(true);
    const runtime = resolve(import.meta.dirname, '..');
    const folder = tempDir('bots-roster-');
    const childPath = join(folder, 'child.mts');
    writeFileSync(childPath, ROSTER_CHILD);
    const url = pathToFileURL(resolve(runtime, 'lib', 'channel-link.ts')).href;

    const start = (prefix: string) => {
      const child = spawn(process.execPath, ['--import', 'tsx', childPath, url, world.stateRoot, world.identity, prefix], {
        cwd: runtime,
        env: world.env,
        stdio: ['ignore', 'ignore', 'pipe'],
      });
      let stderr = '';
      child.stderr.on('data', (chunk: Buffer) => {
        stderr += chunk.toString();
      });
      return new Promise<{ code: number | null; stderr: string }>((done) => child.on('close', (code) => done({ code, stderr })));
    };

    const [left, right] = await Promise.all([start('left'), start('right')]);
    expect(left.code, left.stderr).toBe(0);
    expect(right.code, right.stderr).toBe(0);

    const roster = readRoster(world.stateRoot, world.identity);
    const expected = [
      ...Array.from({ length: 15 }, (_, index) => `left-${index}`),
      ...Array.from({ length: 15 }, (_, index) => `right-${index}`),
    ].sort();
    expect(roster?.members.slice().sort()).toEqual(expected);
  }, 120_000);
});

describe('IO-20 a link completed from a group carries one warning line', () => {
  it('returns the warning for a group link and none for a direct link, and pairs both the same way', () => {
    const world = temporaryStateRoot();
    expect(rosterAdd(world.stateRoot, world.identity, 'ada', 'owner').ok).toBe(true);

    const group = startLink({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', actor: 'ada' });
    if (!group.ok) throw new Error(group.reason);
    const fromGroup = pairChat({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', chatId: '-1007770001', senderId: '4242', text: group.value.code, isGroup: true });
    expect(fromGroup).toMatchObject({ ok: true, value: { kind: 'linked', link: { actor: 'ada', chatId: '-1007770001' }, warning: GROUP_LINK_WARNING } });

    const direct = startLink({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', actor: 'ada' });
    if (!direct.ok) throw new Error(direct.reason);
    const fromDirect = pairChat({ stateRoot: world.stateRoot, identity: world.identity, channel: 'telegram', chatId: '5550001', senderId: '5550001', text: direct.value.code });
    expect(fromDirect).toMatchObject({ ok: true, value: { kind: 'linked', link: { actor: 'ada', chatId: '5550001' }, warning: null } });

    // The warning is the only difference: both chats are linked to the same actor.
    expect(linksOf(world).links['telegram:-1007770001']?.actor).toBe('ada');
    expect(linksOf(world).links['telegram:5550001']?.actor).toBe('ada');
  });

  it('is one line', () => {
    expect(GROUP_LINK_WARNING).not.toContain('\n');
    expect(GROUP_LINK_WARNING.trim()).toBe(GROUP_LINK_WARNING);
  });
});
