// ───────────────────────────────────────────────────────────────────
// MODULE: Routine State Tests
// ───────────────────────────────────────────────────────────────────
//
// The state file, the until outcome and the fatigue count are proven here.

import { chmodSync, existsSync, readdirSync, statSync, writeFileSync } from 'node:fs';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { holdForBot, listNeedsYouItems, needsYouExpiry, writeNeedsYouItem } from '../lib/needs-you.js';
import {
  disabledCause,
  EMPTY_ROUTINE_STATE,
  evaluateFatigue,
  failureNoticeQuestion,
  failureStreak,
  failureStreaks,
  FATIGUE_QUESTION,
  fatigueQuestion,
  isFatigueQuestion,
  raiseFailureNotice,
  readRoutineState,
  recordEnable,
  recordLastRun,
  recordUntilOutcome,
  routineStateFile,
  routineSwitch,
  runOutcomeOf,
  streakWasTold,
  writeRoutineState,
} from '../lib/routine-state.js';
import { readLastFire, recordScheduledFire } from '../lib/slot-accounting.js';
import { identityStatePaths } from '../lib/state-root.js';
import { clearSwitch, readSwitch } from '../lib/switches.js';
import { writeRecord } from './status-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { NeedsYouItem } from '../lib/needs-you.js';
import type { RoutineState } from '../lib/routine-state.js';
import type { FailureClass, RunRecord } from '../lib/run-record.js';

// The streak suites count how often the records folder is listed, so the real
// readdirSync is wrapped rather than replaced and every other test still reads
// the disk.
vi.mock('node:fs', async (importOriginal) => {
  const actual = await importOriginal<typeof import('node:fs')>();
  return { ...actual, readdirSync: vi.fn(actual.readdirSync) };
});

afterEach(cleanupTemp);

const IDENTITY = 'local/tool';
const BOT = 'nightly-report';

/** The dispatched instant of the nth failure, one minute apart from the first. */
function failureAt(index: number): string {
  return new Date(Date.parse('2026-11-25T01:00:00.000Z') + (index - 1) * 60_000).toISOString();
}

/** A run that failed on its own with the reason given, so the streak counts it. */
function failedWith(stateRoot: string, runId: string, dispatchedAt: string, reason: string): void {
  writeRecord(stateRoot, {
    identity: IDENTITY,
    botId: BOT,
    runId,
    dispatchedAt,
    repositoryPath: tempDir('bots-repo-'),
    exit: { reason, class: 'environment', needsYouItemId: null, refusal: null },
  });
}

/** A run that failed on its own, so the streak counts it. */
function failed(stateRoot: string, runId: string, dispatchedAt: string): void {
  failedWith(stateRoot, runId, dispatchedAt, 'error');
}

/** A run refused before dispatch, with the cause and class given. */
function refused(stateRoot: string, runId: string, dispatchedAt: string, cause: string, failureClass: FailureClass | null): RunRecord {
  return writeRecord(stateRoot, {
    identity: IDENTITY,
    botId: BOT,
    runId,
    dispatchedAt,
    repositoryPath: tempDir('bots-repo-'),
    exit: { reason: cause, class: failureClass, needsYouItemId: null, refusal: { cause, itemId: null, detail: null } },
  });
}

/** A run that reached its outcome, so the streak stops there. */
function completed(stateRoot: string, runId: string, dispatchedAt: string): RunRecord {
  return writeRecord(stateRoot, {
    identity: IDENTITY,
    botId: BOT,
    runId,
    dispatchedAt,
    repositoryPath: tempDir('bots-repo-'),
    exit: { reason: 'converged', class: null, needsYouItemId: null, refusal: null },
  });
}

/** A run that parked on a question, which is never a failure. */
function parked(stateRoot: string, runId: string, dispatchedAt: string): void {
  writeRecord(stateRoot, {
    identity: IDENTITY,
    botId: BOT,
    runId,
    dispatchedAt,
    repositoryPath: tempDir('bots-repo-'),
    exit: { reason: 'awaiting-decision', class: 'operator', needsYouItemId: runId, refusal: null },
  });
}

/** Failed runs r01 to r<count>, one minute apart, so the last one is the newest. */
function failures(stateRoot: string, count: number): void {
  for (let index = 1; index <= count; index += 1) {
    failed(stateRoot, `r${String(index).padStart(2, '0')}`, failureAt(index));
  }
}

/** Ten failed runs in a row, the fatigue threshold. */
function tenFailures(stateRoot: string): void {
  failures(stateRoot, 10);
}

/** The fatigue notice a stopped run leaves, as its writer would have written it. */
function fatigueItem(now: Date): NeedsYouItem {
  return {
    id: 'r10',
    runId: 'r10',
    botId: BOT,
    identity: IDENTITY,
    question: FATIGUE_QUESTION,
    options: null,
    createdAt: now.toISOString(),
    expiresAt: needsYouExpiry(now, 7),
    evidence: [],
    prompt: 'Write the report.',
    specFolder: null,
    answer: null,
    resumeRequestId: null,
  };
}

/** The fatigue evaluation a failed run triggers, at the default threshold unless one is given. */
function fatigue(stateRoot: string, runId: string, now: Date, threshold?: number) {
  return evaluateFatigue({ stateRoot, identity: IDENTITY, botId: BOT, runId, prompt: 'Write the report.', expiryDays: 7, now, threshold });
}

describe('routine state', () => {
  it('reads and writes the state file at 0600', () => {
    const stateRoot = tempDir('bots-state-');
    expect(readRoutineState(stateRoot, IDENTITY, BOT)).toEqual({ state: { ...EMPTY_ROUTINE_STATE }, damaged: false });

    const state: RoutineState = {
      schemaVersion: 1,
      untilMetAt: '2026-11-25T10:00:00.000Z',
      fatiguedAt: '2026-11-25T11:00:00.000Z',
      fatigueItemId: 'r10',
      enabledAt: '2026-11-25T12:00:00.000Z',
      lastRunId: 'r09',
      lastRunAt: '2026-11-25T09:00:00.000Z',
      lastRunOutcome: 'failed',
    };
    const written = writeRoutineState(stateRoot, IDENTITY, BOT, state);
    if (!written.ok) throw new Error(written.reason);
    expect(readRoutineState(stateRoot, IDENTITY, BOT)).toEqual({ state, damaged: false });
    expect(statSync(written.value).mode & 0o777).toBe(0o600);

    // A file an older runtime left looser is repaired by the next write.
    chmodSync(written.value, 0o644);
    expect(writeRoutineState(stateRoot, IDENTITY, BOT, state).ok).toBe(true);
    expect(statSync(written.value).mode & 0o777).toBe(0o600);

    writeFileSync(written.value, '{bad');
    expect(readRoutineState(stateRoot, IDENTITY, BOT)).toEqual({ state: { ...EMPTY_ROUTINE_STATE }, damaged: true });
    writeFileSync(written.value, '{"schemaVersion":1,"extra":true}');
    expect(readRoutineState(stateRoot, IDENTITY, BOT)).toEqual({ state: { ...EMPTY_ROUTINE_STATE }, damaged: true });
  });

  it('records the until outcome', () => {
    const stateRoot = tempDir('bots-state-');
    expect(recordUntilOutcome(stateRoot, IDENTITY, BOT, true, new Date('2026-11-25T10:00:00Z')).ok).toBe(true);
    expect(readRoutineState(stateRoot, IDENTITY, BOT).state.untilMetAt).toBe('2026-11-25T10:00:00.000Z');

    // A check that did not reach its outcome writes nothing and clears nothing.
    for (const outcome of [
      'exit 1',
      'timed out',
      'cannot spawn',
    ]) {
      expect(recordUntilOutcome(stateRoot, IDENTITY, BOT, false), outcome).toEqual({ ok: true, value: null });
      expect(readRoutineState(stateRoot, IDENTITY, BOT).state.untilMetAt, outcome).toBe('2026-11-25T10:00:00.000Z');
    }
  });

  it('counts the fatigue streak and raises one item', () => {
    const stateRoot = tempDir('bots-state-');
    const now = new Date('2026-11-25T02:00:00Z');

    failures(stateRoot, 9);
    expect(failureStreak(stateRoot, IDENTITY, BOT)).toBe(9);
    expect(fatigue(stateRoot, 'r09', now)).toEqual({ ok: true, value: null });
    expect(listNeedsYouItems(stateRoot, IDENTITY, now).items).toEqual([]);

    failed(stateRoot, 'r10', failureAt(10));
    expect(failureStreak(stateRoot, IDENTITY, BOT)).toBe(10);
    expect(fatigue(stateRoot, 'r10', now)).toEqual({ ok: true, value: 'r10' });

    const items = listNeedsYouItems(stateRoot, IDENTITY, now).items;
    expect(items).toHaveLength(1);
    expect(items[0]?.item).toMatchObject({ id: 'r10', runId: 'r10', botId: BOT, question: fatigueQuestion(10, 'error'), options: null });
    const state = readRoutineState(stateRoot, IDENTITY, BOT).state;
    expect(state.fatiguedAt).toBe(now.toISOString());
    expect(state.fatigueItemId).toBe('r10');
    expect(readSwitch(stateRoot, IDENTITY, BOT, 'disabled')).not.toBeNull();
    expect(disabledCause(state)).toBe('routine-fatigued');
    expect(routineSwitch(stateRoot, IDENTITY, BOT, state)).toBe('fatigued');

    // A parked run and a completed run each stop the count, and so does a refusal that carries a class.
    const parkedRoot = tempDir('bots-state-');
    failed(parkedRoot, 'r01', failureAt(1));
    parked(parkedRoot, 'r02', failureAt(2));
    failed(parkedRoot, 'r03', failureAt(3));
    expect(failureStreak(parkedRoot, IDENTITY, BOT)).toBe(1);

    const refusedRoot = tempDir('bots-state-');
    failed(refusedRoot, 'r01', failureAt(1));
    refused(refusedRoot, 'r02', failureAt(2), 'definition-malformed', 'author');
    failed(refusedRoot, 'r03', failureAt(3));
    expect(failureStreak(refusedRoot, IDENTITY, BOT)).toBe(1);

    const completedRoot = tempDir('bots-state-');
    failed(completedRoot, 'r01', failureAt(1));
    completed(completedRoot, 'r02', failureAt(2));
    failed(completedRoot, 'r03', failureAt(3));
    expect(failureStreak(completedRoot, IDENTITY, BOT)).toBe(1);
  });

  it('skips a refusal with no failure class', () => {
    const stateRoot = tempDir('bots-state-');
    failed(stateRoot, 'r01', failureAt(1));
    refused(stateRoot, 'r02', failureAt(2), 'precheck-silent', null);
    failed(stateRoot, 'r03', failureAt(3));
    expect(failureStreak(stateRoot, IDENTITY, BOT)).toBe(2);
  });

  it('counts only runs after enabledAt', () => {
    const stateRoot = tempDir('bots-state-');
    tenFailures(stateRoot);
    expect(recordEnable(stateRoot, IDENTITY, BOT, new Date('2026-11-25T02:00:00Z')).ok).toBe(true);
    failed(stateRoot, 'r11', '2026-11-25T03:00:00.000Z');
    expect(failureStreak(stateRoot, IDENTITY, BOT)).toBe(1);

    const freshRoot = tempDir('bots-state-');
    tenFailures(freshRoot);
    expect(readRoutineState(freshRoot, IDENTITY, BOT).state.enabledAt).toBeNull();
    expect(failureStreak(freshRoot, IDENTITY, BOT)).toBe(10);
  });

  it('repairs an interrupted write', () => {
    const now = new Date('2026-11-25T02:00:00Z');

    // Stopped after the item write: the notice is there and the state file and switch are not.
    const itemRoot = tempDir('bots-state-');
    tenFailures(itemRoot);
    expect(writeNeedsYouItem(itemRoot, fatigueItem(now)).ok).toBe(true);
    expect(existsSync(routineStateFile(itemRoot, IDENTITY, BOT))).toBe(false);
    expect(readSwitch(itemRoot, IDENTITY, BOT, 'disabled')).toBeNull();
    expect(fatigue(itemRoot, 'r10', now)).toEqual({ ok: true, value: 'r10' });
    expect(listNeedsYouItems(itemRoot, IDENTITY, now).items).toHaveLength(1);
    expect(readRoutineState(itemRoot, IDENTITY, BOT).state.fatigueItemId).toBe('r10');
    expect(readSwitch(itemRoot, IDENTITY, BOT, 'disabled')).not.toBeNull();

    // Stopped after the state file write: the switch is missing and the notice is not doubled.
    const stateRoot = tempDir('bots-state-');
    tenFailures(stateRoot);
    expect(writeNeedsYouItem(stateRoot, fatigueItem(now)).ok).toBe(true);
    expect(writeRoutineState(stateRoot, IDENTITY, BOT, { ...EMPTY_ROUTINE_STATE, fatiguedAt: now.toISOString(), fatigueItemId: 'r10' }).ok).toBe(true);
    expect(readSwitch(stateRoot, IDENTITY, BOT, 'disabled')).toBeNull();
    expect(fatigue(stateRoot, 'r10', now)).toEqual({ ok: true, value: 'r10' });
    expect(readSwitch(stateRoot, IDENTITY, BOT, 'disabled')).not.toBeNull();
    expect(listNeedsYouItems(stateRoot, IDENTITY, now).items).toHaveLength(1);

    // A second evaluation converges on the same files.
    for (const root of [itemRoot, stateRoot]) {
      const before = readRoutineState(root, IDENTITY, BOT).state;
      expect(fatigue(root, 'r10', now)).toEqual({ ok: true, value: 'r10' });
      expect(listNeedsYouItems(root, IDENTITY, now).items).toHaveLength(1);
      expect(readRoutineState(root, IDENTITY, BOT).state).toEqual(before);
    }

    // A retried enable and a retried clear are harmless.
    expect(recordEnable(stateRoot, IDENTITY, BOT, now).ok).toBe(true);
    const enabled = readRoutineState(stateRoot, IDENTITY, BOT).state;
    expect(recordEnable(stateRoot, IDENTITY, BOT, now).ok).toBe(true);
    expect(readRoutineState(stateRoot, IDENTITY, BOT).state).toEqual(enabled);
    expect(clearSwitch(stateRoot, IDENTITY, BOT, 'disabled')).toEqual({ ok: true, value: true });
    expect(clearSwitch(stateRoot, IDENTITY, BOT, 'disabled')).toEqual({ ok: true, value: false });
    expect(readSwitch(stateRoot, IDENTITY, BOT, 'disabled')).toBeNull();
  });
});

describe('IO-03 failure streak told', () => {
  it('reads a failed notice that never sent as untold', () => {
    const stateRoot = tempDir('bots-state-');
    writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r01',
      dispatchedAt: failureAt(1),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'error', class: 'environment', needsYouItemId: null, refusal: null },
      delivery: [{ channel: 'desktop', target: 'desktop', state: 'failed', evidence: null }],
    });

    expect(streakWasTold(stateRoot, IDENTITY, BOT)).toBe(false);
  });

  it('reads an attempted notice on the first failed run as told', () => {
    const stateRoot = tempDir('bots-state-');
    writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r01',
      dispatchedAt: failureAt(1),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'error', class: 'environment', needsYouItemId: null, refusal: null },
      delivery: [{ channel: 'desktop', target: 'desktop', state: 'attempted', evidence: null }],
    });
    writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r02',
      dispatchedAt: failureAt(2),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'error', class: 'environment', needsYouItemId: null, refusal: null },
      delivery: [{ channel: 'desktop', target: 'desktop', state: 'failed', evidence: null }],
    });

    expect(streakWasTold(stateRoot, IDENTITY, BOT)).toBe(true);
  });

  it('reads a queued entry the channel queue never took as untold', () => {
    const stateRoot = tempDir('bots-state-');
    writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r01',
      dispatchedAt: failureAt(1),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'error', class: 'environment', needsYouItemId: null, refusal: null },
      delivery: [{ channel: 'telegram', target: 'telegram:42', state: 'queued', evidence: null }],
    });

    expect(streakWasTold(stateRoot, IDENTITY, BOT)).toBe(false);
  });

  it('reads a local-only notice as untold', () => {
    const stateRoot = tempDir('bots-state-');
    writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r01',
      dispatchedAt: failureAt(1),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'error', class: 'environment', needsYouItemId: null, refusal: null },
      delivery: [{ channel: 'local-only', target: 'local', state: 'not-attempted', evidence: null }],
    });

    expect(streakWasTold(stateRoot, IDENTITY, BOT)).toBe(false);
  });

  it('raises one failure notice that holds no bot', () => {
    const stateRoot = tempDir('bots-state-');
    const now = new Date('2026-11-25T02:00:00Z');
    const input = { stateRoot, identity: IDENTITY, botId: BOT, runId: 'r01', reason: 'error', prompt: 'Write the report.', expiryDays: 7, now };

    expect(raiseFailureNotice(input)).toEqual({ ok: true, value: 'r01' });
    const items = listNeedsYouItems(stateRoot, IDENTITY, now).items;
    expect(items).toHaveLength(1);
    expect(items[0]?.item).toMatchObject({ kind: 'failure-notice', question: failureNoticeQuestion(BOT, 'error', 'r01') });
    expect(items[0]?.state).toBe('open');
    expect(holdForBot(stateRoot, IDENTITY, BOT, now)).toBeNull();

    // A retried raise leaves the one notice the first call wrote.
    expect(raiseFailureNotice(input)).toEqual({ ok: true, value: null });
    expect(listNeedsYouItems(stateRoot, IDENTITY, now).items).toHaveLength(1);
  });
});

describe('IO-11 routine clock state', () => {
  it('records the last run after a failed record', () => {
    const stateRoot = tempDir('bots-state-');
    const record = writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r01',
      dispatchedAt: failureAt(1),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'error', class: 'environment', needsYouItemId: null, refusal: null },
    });

    expect(recordLastRun(stateRoot, IDENTITY, BOT, record)).toEqual({ ok: true, value: routineStateFile(stateRoot, IDENTITY, BOT) });
    const state = readRoutineState(stateRoot, IDENTITY, BOT).state;
    expect(state.lastRunId).toBe('r01');
    expect(state.lastRunAt).toBe(failureAt(1));
    expect(state.lastRunOutcome).toBe('failed');
  });

  it('keeps the newer last run when an older record closes late', () => {
    const stateRoot = tempDir('bots-state-');
    const older = writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r01',
      dispatchedAt: failureAt(1),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'error', class: 'environment', needsYouItemId: null, refusal: null },
    });
    const newer = writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r02',
      dispatchedAt: failureAt(2),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'converged', class: null, needsYouItemId: null, refusal: null },
    });

    expect(recordLastRun(stateRoot, IDENTITY, BOT, older).ok).toBe(true);
    expect(recordLastRun(stateRoot, IDENTITY, BOT, newer)).toEqual({ ok: true, value: routineStateFile(stateRoot, IDENTITY, BOT) });
    const replaced = readRoutineState(stateRoot, IDENTITY, BOT).state;
    expect(replaced.lastRunId).toBe('r02');
    expect(replaced.lastRunOutcome).toBe('completed');

    expect(recordLastRun(stateRoot, IDENTITY, BOT, older)).toEqual({ ok: true, value: null });
    expect(readRoutineState(stateRoot, IDENTITY, BOT).state).toEqual(replaced);
  });

  it('keeps the completed run when a refusal with no class was dispatched later', () => {
    const stateRoot = tempDir('bots-state-');
    const refusal = refused(stateRoot, 'r02', failureAt(2), 'lease-held', null);
    const done = completed(stateRoot, 'r01', failureAt(1));

    expect(recordLastRun(stateRoot, IDENTITY, BOT, refusal)).toEqual({ ok: true, value: null });
    expect(recordLastRun(stateRoot, IDENTITY, BOT, done)).toEqual({ ok: true, value: routineStateFile(stateRoot, IDENTITY, BOT) });

    const state = readRoutineState(stateRoot, IDENTITY, BOT).state;
    expect(state.lastRunId).toBe('r01');
    expect(state.lastRunOutcome).toBe('completed');
  });

  it('maps a refusal and a parked run to their outcomes', () => {
    const stateRoot = tempDir('bots-state-');
    const refusal = writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r01',
      dispatchedAt: failureAt(1),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'precheck-silent', class: null, needsYouItemId: null, refusal: { cause: 'precheck-silent', itemId: null, detail: null } },
    });
    const parkedRecord = writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r02',
      dispatchedAt: failureAt(2),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'awaiting-decision', class: 'operator', needsYouItemId: 'r02', refusal: null },
    });

    expect(runOutcomeOf(refusal)).toBe('refused');
    expect(runOutcomeOf(parkedRecord)).toBe('awaiting-decision');
  });

  it('reads an unknown last run outcome as damaged', () => {
    const stateRoot = tempDir('bots-state-');
    const written = writeRoutineState(stateRoot, IDENTITY, BOT, { ...EMPTY_ROUTINE_STATE });
    if (!written.ok) throw new Error(written.reason);

    writeFileSync(written.value, JSON.stringify({ ...EMPTY_ROUTINE_STATE, lastRunOutcome: 'exploded' }));
    expect(readRoutineState(stateRoot, IDENTITY, BOT)).toEqual({ state: { ...EMPTY_ROUTINE_STATE }, damaged: true });
  });

  it('reads a skipped slot as missed without a run for it', () => {
    const stateRoot = tempDir('bots-state-');
    const trigger = { kind: 'cron' as const, expression: '0 * * * *' };
    const first = recordScheduledFire({ stateRoot, identity: IDENTITY, botId: BOT, scheduleIndex: 0, trigger, firedAt: new Date(2026, 10, 30, 10, 0, 5), runId: 'r1', summaryCap: 100 });
    expect(first.ok).toBe(true);

    const second = recordScheduledFire({ stateRoot, identity: IDENTITY, botId: BOT, scheduleIndex: 0, trigger, firedAt: new Date(2026, 10, 30, 13, 0, 5), runId: 'r2', summaryCap: 100 });
    if (!second.ok) throw new Error(second.reason);
    expect(second.value.skippedSlots.count).toBe(2);

    writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r2',
      dispatchedAt: new Date(2026, 10, 30, 13, 0, 5).toISOString(),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'converged', class: null, needsYouItemId: null, refusal: null },
      skippedSlots: second.value.skippedSlots,
    });

    const last = readLastFire(stateRoot, IDENTITY, BOT);
    expect(last?.lastFire.scheduledAt).toBe(new Date(2026, 10, 30, 13, 0).toISOString());
    expect(last?.missed?.count).toBe(2);
    expect(last?.missed?.first).toBe(new Date(2026, 10, 30, 11, 0).toISOString());
    expect(last?.missed?.last).toBe(new Date(2026, 10, 30, 12, 0).toISOString());

    // A missed slot is never run, so the records folder holds the one fire that stood in for it.
    const recordsFolder = identityStatePaths(stateRoot, IDENTITY).records;
    expect(readdirSync(recordsFolder).filter((name) => name.endsWith('.json'))).toEqual(['r2.json']);

    expect(readLastFire(stateRoot, IDENTITY, 'never-fired')).toBeNull();
  });

  it('reads the missed slots as unknown when the fire record holds no summary', () => {
    const stateRoot = tempDir('bots-state-');
    const trigger = { kind: 'cron' as const, expression: '0 * * * *' };
    const firedAt = new Date(2026, 10, 30, 10, 0, 5);
    const first = recordScheduledFire({ stateRoot, identity: IDENTITY, botId: BOT, scheduleIndex: 0, trigger, firedAt, runId: 'r1', summaryCap: 100 });
    if (!first.ok) throw new Error(first.reason);

    writeRecord(stateRoot, {
      identity: IDENTITY,
      botId: BOT,
      runId: 'r1',
      dispatchedAt: firedAt.toISOString(),
      repositoryPath: tempDir('bots-repo-'),
      exit: { reason: 'converged', class: null, needsYouItemId: null, refusal: null },
    });

    const last = readLastFire(stateRoot, IDENTITY, BOT);
    expect(last?.missed).toBeNull();
    expect(last?.lastFire.firedAt).toBe(firedAt.toISOString());
  });
});

describe('IO-21 fatigue threshold', () => {
  it('switches the bot off at a configured threshold and names the dominant reason', () => {
    const stateRoot = tempDir('bots-state-');
    const now = new Date('2026-11-25T02:00:00Z');

    failedWith(stateRoot, 'r01', failureAt(1), 'timeout');
    failedWith(stateRoot, 'r02', failureAt(2), 'timeout');
    expect(fatigue(stateRoot, 'r02', now, 3)).toEqual({ ok: true, value: null });
    expect(listNeedsYouItems(stateRoot, IDENTITY, now).items).toEqual([]);

    failedWith(stateRoot, 'r03', failureAt(3), 'error');
    expect(fatigue(stateRoot, 'r03', now, 3)).toEqual({ ok: true, value: 'r03' });

    const items = listNeedsYouItems(stateRoot, IDENTITY, now).items;
    expect(items).toHaveLength(1);
    expect(items[0]?.item.question).toBe('This bot failed 3 runs in a row, most often timeout. Enable it again?');
    expect(readSwitch(stateRoot, IDENTITY, BOT, 'disabled')).not.toBeNull();
  });

  it('names the newest reason when two reasons tie', () => {
    const stateRoot = tempDir('bots-state-');
    const now = new Date('2026-11-25T02:00:00Z');
    failedWith(stateRoot, 'r01', failureAt(1), 'error');
    failedWith(stateRoot, 'r02', failureAt(2), 'timeout');
    failedWith(stateRoot, 'r03', failureAt(3), 'timeout');
    failedWith(stateRoot, 'r04', failureAt(4), 'error');
    expect(fatigue(stateRoot, 'r04', now, 4)).toEqual({ ok: true, value: 'r04' });

    const items = listNeedsYouItems(stateRoot, IDENTITY, now).items;
    expect(items).toHaveLength(1);
    expect(items[0]?.item.question).toBe('This bot failed 4 runs in a row, most often error. Enable it again?');
  });

  it('finds an open notice whose question names a reason and raises no second one', () => {
    const stateRoot = tempDir('bots-state-');
    const now = new Date('2026-11-25T02:00:00Z');
    failedWith(stateRoot, 'r01', failureAt(1), 'timeout');
    failedWith(stateRoot, 'r02', failureAt(2), 'timeout');
    failedWith(stateRoot, 'r03', failureAt(3), 'error');

    expect(writeNeedsYouItem(stateRoot, {
      id: 'r02',
      runId: 'r02',
      botId: BOT,
      identity: IDENTITY,
      question: fatigueQuestion(3, 'timeout'),
      options: null,
      createdAt: now.toISOString(),
      expiresAt: needsYouExpiry(now, 7),
      evidence: [],
      prompt: 'Write the report.',
      specFolder: null,
      answer: null,
      resumeRequestId: null,
    }).ok).toBe(true);
    expect(readRoutineState(stateRoot, IDENTITY, BOT).state.fatigueItemId).toBeNull();

    expect(fatigue(stateRoot, 'r03', now, 3)).toEqual({ ok: true, value: 'r02' });
    expect(listNeedsYouItems(stateRoot, IDENTITY, now).items).toHaveLength(1);
  });

  it('stops the streak at the threshold and recognises both question forms', () => {
    const stateRoot = tempDir('bots-state-');
    failures(stateRoot, 5);

    expect(failureStreak(stateRoot, IDENTITY, BOT, 3)).toBe(3);
    expect(isFatigueQuestion(FATIGUE_QUESTION)).toBe(true);
    expect(isFatigueQuestion(fatigueQuestion(3, 'timeout'))).toBe(true);
    expect(isFatigueQuestion('Enable it again?')).toBe(false);
  });
});

describe('IO-24 streak once per call', () => {
  it('reads the records folder once for twenty bots', () => {
    const stateRoot = tempDir('bots-state-');
    const ids: string[] = [];
    for (let index = 1; index <= 20; index += 1) {
      const botId = `bot-${String(index).padStart(2, '0')}`;
      ids.push(botId);
      for (let run = 1; run <= index % 3; run += 1) {
        writeRecord(stateRoot, {
          identity: IDENTITY,
          botId,
          runId: `${botId}-r${run}`,
          dispatchedAt: failureAt(run),
          repositoryPath: tempDir('bots-repo-'),
          exit: { reason: 'error', class: 'environment', needsYouItemId: null, refusal: null },
        });
      }
    }

    vi.mocked(readdirSync).mockClear();
    const streaks = failureStreaks(stateRoot, IDENTITY, ids);
    for (const [index, botId] of ids.entries()) {
      expect(streaks.get(botId), botId).toBe((index + 1) % 3);
    }

    const recordsFolder = identityStatePaths(stateRoot, IDENTITY).records;
    const listings = vi.mocked(readdirSync).mock.calls.filter((call) => call[0] === recordsFolder);
    expect(listings).toHaveLength(1);
  });
});
