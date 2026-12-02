// ───────────────────────────────────────────────────────────────────
// MODULE: Runner Case Support
// ───────────────────────────────────────────────────────────────────
//
// The builders the runner suites share: a run's record, its leases, a
// needs-you item and the answer that settles it, and a child that prints a
// fixed answer. Every path stays inside the world's temp folders.

import { existsSync, readdirSync } from 'node:fs';

import { needsYouExpiry } from '../lib/needs-you.js';
import { readRunRecord } from '../lib/run-record.js';
import { identityStatePaths } from '../lib/state-root.js';
import { IDENTITY } from './runner-support.js';

import type { CommandBuilder } from '../lib/dispatch.js';
import type { NeedsYouItem } from '../lib/needs-you.js';
import type { RunOutcome } from '../lib/runner.js';
import type { BotWorld } from './runner-support.js';

export function record(world: BotWorld, outcome: RunOutcome) {
  if (outcome.runId === null) throw new Error('no run id');
  const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
  if (!read.ok) throw new Error(read.reason);
  return read.value.record;
}

export function leases(world: BotWorld): string[] {
  const dir = identityStatePaths(world.stateRoot, IDENTITY).leases;
  return existsSync(dir) ? readdirSync(dir) : [];
}

export function item(world: BotWorld, overrides: Partial<NeedsYouItem> = {}): NeedsYouItem {
  const created = new Date();
  return {
    id: 'parked-1',
    runId: 'parked-1',
    botId: 'manual-ok',
    identity: IDENTITY,
    question: 'Keep the old notes?',
    options: ['keep', 'drop'],
    createdAt: created.toISOString(),
    expiresAt: needsYouExpiry(created, 7),
    evidence: [world.skilledTree],
    prompt: 'Bound spec folder: specs/demo/001-tidy.\n\nTidy the notes folder.',
    specFolder: 'specs/demo/001-tidy',
    answer: null,
    resumeRequestId: null,
    ...overrides,
  };
}

/** The item as a real answer leaves it: the answer and its grant written together, with one scope, actor and instant. */
export function answeredAs(item: NeedsYouItem, text: string, extra: Partial<NeedsYouItem> = {}): NeedsYouItem {
  const answeredAt = new Date().toISOString();
  const grants = item.grants ?? null;
  return {
    ...item,
    ...extra,
    answer: { text, answeredAt, by: 'ada', scope: 'once' },
    grants: grants === null ? null : { ...grants, scope: 'once', grantedBy: 'ada', grantedAt: answeredAt },
  };
}

/**
 * A child that ignores the stub and prints a fixed answer, so a test can pin
 * what the runner reads back. `seen` captures the prompt the child was given.
 */
export function speak(text: string, seen: string[] = [], exit = 0): CommandBuilder {
  return ({ prompt }) => {
    seen.push(prompt);
    return { command: process.execPath, args: ['-e', `process.stdout.write(${JSON.stringify(text)}); process.exit(${exit})`] };
  };
}
