// ───────────────────────────────────────────────────────────────────
// MODULE: Drain Lane Tests
// ───────────────────────────────────────────────────────────────────
//
// One drain pass used to await each run in turn, so one long run held every
// other bot's request, a chat reply included. With `drainLanes` set in
// bots/config.json, the pass groups the inbox by bot and runs up to that many
// bots side by side, still one request at a time inside one bot. Only a bot
// that works in its own worktree or under a read-only sandbox gets a lane of
// its own; every other bot shares one serial lane, because they all write the
// same checkout. Without the key the pass stays serial.

import { afterEach, describe, expect, it } from 'vitest';

import { parseRepoConfig } from '../lib/repo-config.js';
import { enqueueFromCheckout } from '../lib/request-queue.js';
import { newRunId } from '../lib/runner.js';
import { drain } from './queue-support.js';
import { approveBots, botWorld, writeBot } from './runner-support.js';
import { cleanupTemp, writeConfig } from './support.js';

import type { RunBotInput, RunOutcome } from '../lib/runner.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

function bot(id: string, extra: string): string {
  return ['---', `id: ${id}`, 'trigger: {kind: manual}', 'runtime: {kind: cli-codex}', extra, '---', 'Do the work.', ''].join('\n');
}

function send(world: BotWorld, botId: string, eventId: string): string {
  const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: botId, source: 'webhook', eventId }, world.env);
  if (!sent.ok) throw new Error(sent.reason);
  return sent.value.requestId;
}

/** A fake runner that takes the given time per bot and records when each run started and ended. */
function timed(spans: Array<{ botId: string; start: number; end: number }>, msFor: (botId: string) => number) {
  return async (input: RunBotInput): Promise<RunOutcome> => {
    const start = Date.now();
    await new Promise((resolve) => setTimeout(resolve, msFor(input.botId)));
    spans.push({ botId: input.botId, start, end: Date.now() });
    return { kind: 'completed', runId: newRunId(), recordPath: null, answer: null };
  };
}

function overlaps(a: { start: number; end: number }, b: { start: number; end: number }): boolean {
  return a.start < b.end && b.start < a.end;
}

function worldWithBots(lanes: number | null): BotWorld {
  const world = botWorld();
  writeConfig(world.checkoutRoot, lanes === null ? { identity: 'acme/tool' } : { identity: 'acme/tool', drainLanes: lanes });
  writeBot(world, 'slow-tree', bot('slow-tree', 'isolation: worktree'));
  writeBot(world, 'quick-ro', bot('quick-ro', 'isolation: shared\nsandbox: read-only'));
  writeBot(world, 'writer-a', bot('writer-a', 'isolation: shared'));
  writeBot(world, 'writer-b', bot('writer-b', 'isolation: shared'));
  approveBots(world);
  return world;
}

describe('drain lanes with a cap', () => {
  it('reads drainLanes from the config and refuses a value outside 1 to 8', () => {
    const parsed = parseRepoConfig({ identity: 'acme/tool', drainLanes: 3 });
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(parsed.value.drainLanes).toBe(3);
    expect(parseRepoConfig({ identity: 'acme/tool', drainLanes: 0 }).ok).toBe(false);
    expect(parseRepoConfig({ identity: 'acme/tool', drainLanes: 9 }).ok).toBe(false);
  });

  it('runs a quick bot beside a slow one when lanes are configured', async () => {
    const world = worldWithBots(2);
    send(world, 'slow-tree', 'evt-slow');
    send(world, 'quick-ro', 'evt-quick');
    const spans: Array<{ botId: string; start: number; end: number }> = [];
    const report = await drain(world, { runBot: timed(spans, (id) => (id === 'slow-tree' ? 600 : 50)) });
    if (!report.ok) throw new Error(report.reason);
    const slow = spans.find((span) => span.botId === 'slow-tree');
    const quick = spans.find((span) => span.botId === 'quick-ro');
    if (slow === undefined || quick === undefined) throw new Error('both bots should have run');
    expect(overlaps(slow, quick)).toBe(true);
    expect(quick.end).toBeLessThan(slow.end);
    expect(report.value.lines.map((line) => line.outcome)).toEqual(['ran', 'ran']);
  });

  it('keeps two bots that write the shared checkout in one serial lane', async () => {
    const world = worldWithBots(4);
    send(world, 'writer-a', 'evt-a');
    send(world, 'writer-b', 'evt-b');
    const spans: Array<{ botId: string; start: number; end: number }> = [];
    const report = await drain(world, { runBot: timed(spans, () => 150) });
    if (!report.ok) throw new Error(report.reason);
    expect(spans).toHaveLength(2);
    expect(overlaps(spans[0] as { start: number; end: number }, spans[1] as { start: number; end: number })).toBe(false);
  });

  it('runs one bot\'s requests one after another inside its lane', async () => {
    const world = worldWithBots(4);
    send(world, 'quick-ro', 'evt-1');
    send(world, 'quick-ro', 'evt-2');
    const spans: Array<{ botId: string; start: number; end: number }> = [];
    const report = await drain(world, { runBot: timed(spans, () => 150) });
    if (!report.ok) throw new Error(report.reason);
    expect(spans).toHaveLength(2);
    expect(overlaps(spans[0] as { start: number; end: number }, spans[1] as { start: number; end: number })).toBe(false);
  });

  it('never runs more bots at once than the cap', async () => {
    const world = worldWithBots(1);
    send(world, 'slow-tree', 'evt-slow');
    send(world, 'quick-ro', 'evt-quick');
    const spans: Array<{ botId: string; start: number; end: number }> = [];
    const report = await drain(world, { runBot: timed(spans, () => 150) });
    if (!report.ok) throw new Error(report.reason);
    expect(overlaps(spans[0] as { start: number; end: number }, spans[1] as { start: number; end: number })).toBe(false);
  });

  it('stays serial with no drainLanes key', async () => {
    const world = worldWithBots(null);
    send(world, 'slow-tree', 'evt-slow');
    send(world, 'quick-ro', 'evt-quick');
    const spans: Array<{ botId: string; start: number; end: number }> = [];
    const report = await drain(world, { runBot: timed(spans, () => 150) });
    if (!report.ok) throw new Error(report.reason);
    expect(overlaps(spans[0] as { start: number; end: number }, spans[1] as { start: number; end: number })).toBe(false);
  });
});
