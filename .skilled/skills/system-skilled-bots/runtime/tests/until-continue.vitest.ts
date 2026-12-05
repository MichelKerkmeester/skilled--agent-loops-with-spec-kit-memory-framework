// ───────────────────────────────────────────────────────────────────
// MODULE: Until Continuation Tests
// ───────────────────────────────────────────────────────────────────
//
// A routine whose until check is not met after a completed run used to wait
// for its next slot. With `continue: <n>` in its routine block, the run
// queues one continuation keyed by the first run of the series and its
// count, the way a chain keys a step, and the series stops at the count. A
// continuation that finds a newer run of the bot than the one it continues
// is refused, so it never repeats work a later run already did.

import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { parseDefinition } from '../lib/definition.js';
import { CONTINUE_SOURCE, runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { queueOf } from './queue-support.js';
import { approveBots, botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { CommandBuilder } from '../lib/dispatch.js';
import type { QueuedRequest } from '../lib/request-record.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

const answers: CommandBuilder = () => ({ command: process.execPath, args: ['-e', "process.stdout.write('Tidied some notes.')"] });

function continuingBot(id: string, untilCheck: string, extra: string[] = ['  continue: 2']): string {
  return ['---', `id: ${id}`, 'routine:', '  what: the tidy notes', '  starts:', '    - {kind: manual}', '  does: act', '  until: the notes are tidy', `  until_check: ${untilCheck}`, ...extra, 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Tidy the notes folder.', ''].join('\n');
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

/** Run the continuation the inbox holds, as the drain would, and take it out of the inbox list. */
async function runContinuation(world: BotWorld, botId: string, request: QueuedRequest) {
  return runBot(world.input(botId, {
    buildCommand: answers,
    request: { kind: 'queued', requestId: request.id, source: request.source, firedSlot: null, prompt: request.prompt, delivery: null, conversationId: null, eventKey: request.idempotencyKey },
  }));
}

describe('continue an unmet until without waiting for the next slot', () => {
  it('parses the continue count and refuses one outside 1 to 10 or without an until check', () => {
    const parsed = parseDefinition(continuingBot('tidy', 'exit 1'));
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(parsed.value.routine?.continues).toBe(2);
    expect(parseDefinition(continuingBot('tidy', 'exit 1', ['  continue: 0'])).ok).toBe(false);
    expect(parseDefinition(continuingBot('tidy', 'exit 1', ['  continue: 11'])).ok).toBe(false);
  });

  it('queues one continuation keyed by the series after an unmet check, and stops at the count', async () => {
    const world = botWorld();
    writeBot(world, 'tidy', continuingBot('tidy', 'exit 1'));
    approveBots(world);
    const first = await runBot(world.input('tidy', { buildCommand: answers }));
    expect(first.kind).toBe('completed');
    if (first.runId === null) throw new Error('no run id');

    const [one] = inbox(world);
    expect(inbox(world)).toHaveLength(1);
    expect(one?.source).toBe(CONTINUE_SOURCE);
    expect(one?.idempotencyKey).toBe(`${CONTINUE_SOURCE}:${first.runId}:1:${first.runId}`);

    const second = await runContinuation(world, 'tidy', one as QueuedRequest);
    expect(second.kind).toBe('completed');
    const queued = inbox(world).filter((request) => request.id !== one?.id);
    expect(queued).toHaveLength(1);
    expect(queued[0]?.idempotencyKey).toBe(`${CONTINUE_SOURCE}:${first.runId}:2:${second.runId}`);

    const third = await runContinuation(world, 'tidy', queued[0] as QueuedRequest);
    expect(third.kind).toBe('completed');
    // The count is spent, so the third run of the series queues nothing more.
    expect(inbox(world).filter((request) => request.id !== one?.id && request.id !== queued[0]?.id)).toEqual([]);
  });

  it('queues nothing when the check is met', async () => {
    const world = botWorld();
    writeBot(world, 'tidy', continuingBot('tidy', 'exit 0'));
    const first = await runBot(world.input('tidy', { buildCommand: answers }));
    expect(first.kind).toBe('completed');
    expect(inbox(world)).toEqual([]);
  });

  it('queues nothing for a routine with no continue count', async () => {
    const world = botWorld();
    writeBot(world, 'tidy', continuingBot('tidy', 'exit 1', []));
    await runBot(world.input('tidy', { buildCommand: answers }));
    expect(inbox(world)).toEqual([]);
  });

  it('refuses a continuation once a newer run of the bot has started', async () => {
    const world = botWorld();
    writeBot(world, 'tidy', continuingBot('tidy', 'exit 1'));
    approveBots(world);
    await runBot(world.input('tidy', { buildCommand: answers }));
    const [one] = inbox(world);
    // A run by hand lands between the run and its continuation.
    await runBot(world.input('tidy', { buildCommand: answers }));
    const late = await runContinuation(world, 'tidy', one as QueuedRequest);
    expect(late).toMatchObject({ kind: 'refused', cause: 'continuation-superseded' });
    if (late.runId === null) throw new Error('no run id');
    const read = readRunRecord(world.stateRoot, IDENTITY, late.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.exit.class).toBeNull();
  });
});
