// ───────────────────────────────────────────────────────────────────
// MODULE: Postcheck Tests
// ───────────────────────────────────────────────────────────────────
//
// A run that says it succeeded is checked by the bot's own postcheck
// command, which runs in the run's working folder once the child is done. A
// non-zero exit turns the run into a failure with its own reason, which the
// failure streak counts, and the drain never dispatches the request again,
// because the run's work is already on disk.

import { afterEach, describe, expect, it } from 'vitest';

import { parseDefinition } from '../lib/definition.js';
import { enqueueFromCheckout, readQuarantineReasons } from '../lib/request-queue.js';
import { failureStreak } from '../lib/routine-state.js';
import { POSTCHECK_FAILED, runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { drain, queueOf } from './queue-support.js';
import { botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { CommandBuilder } from '../lib/dispatch.js';
import type { RunOutcome } from '../lib/runner.js';

afterEach(cleanupTemp);

const answers: CommandBuilder = () => ({ command: process.execPath, args: ['-e', "process.stdout.write('All done.')"] });

function postcheckBot(id: string, postcheck: string): string {
  return ['---', `id: ${id}`, 'trigger: {kind: manual}', 'runtime: {kind: cli-codex}', 'isolation: shared', `postcheck: ${JSON.stringify(postcheck)}`, '---', 'Tidy the notes folder.', ''].join('\n');
}

describe('a postcheck beside the precheck', () => {
  it('parses the postcheck key and refuses an empty one', () => {
    const parsed = parseDefinition(postcheckBot('pc', 'test -f done.txt'));
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(parsed.value.postcheck).toBe('test -f done.txt');
    expect(parseDefinition(postcheckBot('pc', ' ')).ok).toBe(false);
  });

  it('fails a run that claimed success when its postcheck exits non-zero, and counts it in the streak', async () => {
    const world = botWorld();
    writeBot(world, 'pc-bad', postcheckBot('pc-bad', 'echo nope >&2; exit 3'));
    const outcome = await runBot(world.input('pc-bad', { buildCommand: answers }));
    expect(outcome).toMatchObject({ kind: 'failed', reason: POSTCHECK_FAILED, class: 'author' });
    if (outcome.runId === null) throw new Error('no run id');
    const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.exit).toMatchObject({ reason: POSTCHECK_FAILED, class: 'author' });
    expect(read.value.record.exit.detail).toMatch(/3/);
    expect(failureStreak(world.stateRoot, IDENTITY, 'pc-bad')).toBe(1);
  });

  it('keeps a run completed when its postcheck exits 0, run in the working folder', async () => {
    const world = botWorld();
    writeBot(world, 'pc-good', postcheckBot('pc-good', 'test -d bots'));
    const outcome = await runBot(world.input('pc-good', { buildCommand: answers }));
    expect(outcome).toMatchObject({ kind: 'completed', answer: 'All done.' });
  });

  it('runs no postcheck after a failed run', async () => {
    const world = botWorld();
    writeBot(world, 'pc-skip', postcheckBot('pc-skip', 'exit 9'));
    const crashing: CommandBuilder = () => ({ command: process.execPath, args: ['-e', 'process.exit(1)'] });
    const outcome = await runBot(world.input('pc-skip', { buildCommand: crashing }));
    expect(outcome).toMatchObject({ kind: 'failed', reason: 'crash' });
  });

  it('quarantines the request of a run that failed its postcheck at once', async () => {
    const world = botWorld();
    const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'webhook', eventId: 'evt-pc' }, world.env);
    if (!sent.ok) throw new Error(sent.reason);
    const failed = async (): Promise<RunOutcome> => ({ kind: 'failed', reason: POSTCHECK_FAILED, class: 'author', runId: 'run-pc', recordPath: null, recursionGuard: false });
    const report = await drain(world, { runBot: failed });
    if (!report.ok) throw new Error(report.reason);
    expect(readQuarantineReasons(queueOf(world))).toMatchObject([{ requestId: sent.value.requestId, reason: POSTCHECK_FAILED }]);
  });
});
