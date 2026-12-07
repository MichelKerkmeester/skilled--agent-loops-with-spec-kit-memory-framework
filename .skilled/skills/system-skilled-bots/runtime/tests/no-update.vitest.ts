// ───────────────────────────────────────────────────────────────────
// MODULE: No-Update Outcome Tests
// ───────────────────────────────────────────────────────────────────
//
// A run that looked and found nothing worth telling prints a [NO-UPDATE]
// line. It still completes, but it sends nothing to its declared targets:
// its record says so, its delivery entry carries its own evidence word and
// the activity row names the quiet outcome. A chat that asked still gets its
// reply.

import { afterEach, describe, expect, it } from 'vitest';

import { buildActivity } from '../lib/activity.js';
import { NO_UPDATE_EVIDENCE, parseNoUpdateMarker } from '../lib/dispatch.js';
import { runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { resolveDeliveryEntries } from '../lib/delivery.js';
import { botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { DeliveryMessage, DeliverySenders } from '../lib/delivery.js';
import type { CommandBuilder } from '../lib/dispatch.js';
import type { IndexSnapshot } from '../lib/status-index.js';

afterEach(cleanupTemp);

function says(text: string): CommandBuilder {
  return () => ({ command: process.execPath, args: ['-e', `process.stdout.write(${JSON.stringify(text)})`] });
}

const NOTIFY_BOT = '---\nid: feed-watch\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: {targets: [desktop:team]}\n---\nCheck the feed. Print [NO-UPDATE] when nothing changed.\n';

function recordingSenders(messages: DeliveryMessage[]): DeliverySenders {
  return {
    desktop: (message) => {
      messages.push(message);
      return { outcome: 'attempted', evidence: null };
    },
  };
}

describe('a no-update outcome after dispatch', () => {
  it('reads the marker only at the start of a line', () => {
    expect(parseNoUpdateMarker('Checked the feed.\n[NO-UPDATE] nothing new since yesterday')).toBe(true);
    expect(parseNoUpdateMarker('[NO-UPDATE]')).toBe(true);
    expect(parseNoUpdateMarker('I would print [NO-UPDATE] if nothing changed')).toBe(false);
    expect(parseNoUpdateMarker('Two new posts.')).toBe(false);
  });

  it('completes the run, marks its record and tells no declared target', async () => {
    const world = botWorld();
    writeBot(world, 'feed-watch', NOTIFY_BOT);
    const messages: DeliveryMessage[] = [];
    const outcome = await runBot(world.input('feed-watch', { buildCommand: says('Checked the feed.\n[NO-UPDATE] nothing new since yesterday\n'), senders: recordingSenders(messages) }));
    expect(outcome.kind).toBe('completed');
    if (outcome.runId === null) throw new Error('no run id');
    const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.noUpdate).toBe(true);
    expect(read.value.record.delivery).toEqual([{ channel: 'local-only', target: 'local', state: 'not-attempted', evidence: NO_UPDATE_EVIDENCE }]);
    expect(messages).toEqual([]);
  });

  it('still tells its targets after a run with news', async () => {
    const world = botWorld();
    writeBot(world, 'feed-watch', NOTIFY_BOT);
    const messages: DeliveryMessage[] = [];
    const outcome = await runBot(world.input('feed-watch', { buildCommand: says('Two new posts.\n'), senders: recordingSenders(messages) }));
    expect(outcome.kind).toBe('completed');
    if (outcome.runId === null) throw new Error('no run id');
    const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.noUpdate ?? false).toBe(false);
    expect(messages).toHaveLength(1);
  });

  it('keeps the reply to a chat that asked', () => {
    const exit = { reason: 'converged', class: null, needsYouItemId: null, refusal: null };
    const entries = resolveDeliveryEntries({ mode: 'targets', targets: ['desktop:team'], onFailure: null }, exit, 'telegram:42', null, true);
    expect(entries.map((entry) => entry.target)).toEqual(['telegram:42']);
  });

  it('names the quiet outcome on its activity row', () => {
    const summary = { runId: 'r1', botId: 'feed-watch', identity: 'local/bots-test', repositoryPath: '/x', definitionDigest: 'd', source: 'manual', scheduledAt: null, dispatchedAt: '2026-12-05T10:00:00.000Z', latenessClass: null, skippedSlots: null, heldSlot: null, exitReason: 'converged', exitClass: null, needsYouItemId: null, refusalCause: null, runFolder: '/x', requestId: null, actor: null, noUpdate: true };
    const snapshot = { runs: [{ identityKey: 'local/bots-test', identity: 'local/bots-test', botId: 'feed-watch', runId: 'r1', summary: JSON.stringify(summary) }], items: [], retired: [] } as unknown as IndexSnapshot;
    const payload = buildActivity({ snapshot, live: [], queued: [], fires: [], now: new Date('2026-12-05T11:00:00.000Z') });
    expect(payload.groups[0]?.rows[0]).toMatchObject({ state: 'done', reason: 'no-update' });
  });
});
