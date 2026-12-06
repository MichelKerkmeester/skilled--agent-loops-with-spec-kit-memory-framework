// ───────────────────────────────────────────────────────────────────
// MODULE: Harness Session Resume Tests
// ───────────────────────────────────────────────────────────────────
//
// A resumed run used to start a cold child that knew only the parked prompt,
// the question and the answer. An executor kind that can name its session
// from the command line now runs under a session id the runner chooses, the
// record keeps it, and the run that resumes after an answer reopens that
// session in the same working folder. Any other kind, and a session the
// harness no longer holds, gets today's cold prompt.

import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { harnessSessionArgs, sessionIdFor } from '../lib/dispatch.js';
import { readNeedsYouItem, writeNeedsYouItem } from '../lib/needs-you.js';
import { runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { CommandBuilder } from '../lib/dispatch.js';
import type { NeedsYouItem } from '../lib/needs-you.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

/** A builder whose child writes the arguments it got to a file and prints the given text. */
function recording(argsFile: string, text: string): CommandBuilder {
  const script = `require('node:fs').appendFileSync(${JSON.stringify(argsFile)}, JSON.stringify(process.argv.slice(1)) + '\\n'); process.stdout.write(${JSON.stringify(text)})`;
  return () => ({ command: process.execPath, args: ['-e', script, '--', 'PROMPT'] });
}

/** Every argument list the recording children wrote, oldest first. */
function argLists(argsFile: string): string[][] {
  if (!existsSync(argsFile)) return [];
  return readFileSync(argsFile, 'utf8').trim().split('\n').map((line) => JSON.parse(line) as string[]);
}

function bot(id: string, kind: string): string {
  return ['---', `id: ${id}`, 'trigger: {kind: manual}', `runtime: {kind: ${kind}}`, 'isolation: shared', 'sandbox: read-only', '---', 'Tidy the notes and ask before deleting any.', ''].join('\n');
}

/** The item as a real answer leaves it: the answer and its grant written together. */
function answered(item: NeedsYouItem, text: string): NeedsYouItem {
  const answeredAt = new Date().toISOString();
  const grants = item.grants ?? null;
  return {
    ...item,
    answer: { text, answeredAt, by: 'ada', scope: 'once' },
    grants: grants === null ? null : { ...grants, scope: 'once', grantedBy: 'ada', grantedAt: answeredAt },
  };
}

async function parkAndAnswer(world: BotWorld, botId: string, argsFile: string) {
  const parked = await runBot(world.input(botId, { buildCommand: recording(argsFile, '[NEEDS-DECISION] Delete the stale notes?\n') }));
  if (parked.kind !== 'awaiting-decision') throw new Error(`expected a parked run, got ${parked.kind}`);
  const item = readNeedsYouItem(world.stateRoot, IDENTITY, parked.itemId);
  if (!item.ok) throw new Error(item.reason);
  writeNeedsYouItem(world.stateRoot, answered(item.value, 'keep them'));
  return parked;
}

function sessionOf(world: BotWorld, runId: string | null) {
  if (runId === null) throw new Error('no run id');
  const read = readRunRecord(world.stateRoot, IDENTITY, runId);
  if (!read.ok) throw new Error(read.reason);
  return read.value.record.harnessSession ?? null;
}

describe('resume the harness session for a resumed run', () => {
  it('maps each kind that can name its session to its arguments, and every other kind to none', () => {
    const id = sessionIdFor('20261205T120000Z-abcd1234');
    expect(id).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
    expect(sessionIdFor('20261205T120000Z-abcd1234')).toBe(id);
    expect(harnessSessionArgs('cli-pi', id, 'start')).toEqual(['--session-id', id]);
    expect(harnessSessionArgs('cli-pi', id, 'resume')).toEqual(['--session-id', id]);
    expect(harnessSessionArgs('cli-claude-code', id, 'start')).toEqual(['--session-id', id]);
    expect(harnessSessionArgs('cli-claude-code', id, 'resume')).toEqual(['--resume', id]);
    expect(harnessSessionArgs('cli-codex', id, 'start')).toBeNull();
  });

  it('runs a pi bot under a session id the record keeps, and reopens that session after the answer', async () => {
    const world = botWorld();
    const argsFile = join(tempDir('bots-args-'), 'args.jsonl');
    writeBot(world, 'pi-park', bot('pi-park', 'cli-pi'));
    const parked = await parkAndAnswer(world, 'pi-park', argsFile);
    const id = sessionIdFor(parked.runId);
    expect(sessionOf(world, parked.runId)).toEqual({ kind: 'cli-pi', id, resumed: false });

    const resumed = await runBot(world.input('pi-park', { buildCommand: recording(argsFile, 'Kept the notes.'), request: { kind: 'resume', requestId: 'rq-resume-pi', itemId: parked.itemId } }));
    expect(resumed.kind).toBe('completed');
    expect(sessionOf(world, resumed.runId)).toEqual({ kind: 'cli-pi', id, resumed: true });
    const [first, second] = argLists(argsFile);
    // The session flag goes before the prompt, which stays the last argument.
    expect(first).toEqual(['--session-id', id, 'PROMPT']);
    expect(second).toEqual(['--session-id', id, 'PROMPT']);
  });

  it('resumes a claude session only while the harness still holds its transcript', async () => {
    const coldWorld = botWorld();
    const coldArgs = join(tempDir('bots-args-'), 'args.jsonl');
    writeBot(coldWorld, 'claude-park', bot('claude-park', 'cli-claude-code'));
    const coldParked = await parkAndAnswer(coldWorld, 'claude-park', coldArgs);
    const cold = await runBot(coldWorld.input('claude-park', { buildCommand: recording(coldArgs, 'Kept them.'), request: { kind: 'resume', requestId: 'rq-resume-cold', itemId: coldParked.itemId } }));
    expect(cold.kind).toBe('completed');
    expect(argLists(coldArgs)[1]).not.toContain('--resume');
    expect(sessionOf(coldWorld, cold.runId)).toMatchObject({ kind: 'cli-claude-code', resumed: false });

    const warmWorld = botWorld();
    const warmArgs = join(tempDir('bots-args-'), 'args.jsonl');
    writeBot(warmWorld, 'claude-park', bot('claude-park', 'cli-claude-code'));
    const warmParked = await parkAndAnswer(warmWorld, 'claude-park', warmArgs);
    const id = sessionIdFor(warmParked.runId);
    const project = join(warmWorld.home, '.claude', 'projects', 'some-folder');
    mkdirSync(project, { recursive: true });
    writeFileSync(join(project, `${id}.jsonl`), '{}\n');
    const warm = await runBot(warmWorld.input('claude-park', { buildCommand: recording(warmArgs, 'Kept them.'), request: { kind: 'resume', requestId: 'rq-resume-warm', itemId: warmParked.itemId } }));
    expect(warm.kind).toBe('completed');
    expect(argLists(warmArgs)[1]).toEqual(['PROMPT', '--resume', id]);
    expect(sessionOf(warmWorld, warm.runId)).toEqual({ kind: 'cli-claude-code', id, resumed: true });
  });

  it('gives a kind with no session flag no session and a cold resume', async () => {
    const world = botWorld();
    const argsFile = join(tempDir('bots-args-'), 'args.jsonl');
    writeBot(world, 'codex-park', bot('codex-park', 'cli-codex'));
    const parked = await parkAndAnswer(world, 'codex-park', argsFile);
    expect(sessionOf(world, parked.runId)).toBeNull();
    expect(argLists(argsFile)[0]).toEqual(['PROMPT']);
  });
});
