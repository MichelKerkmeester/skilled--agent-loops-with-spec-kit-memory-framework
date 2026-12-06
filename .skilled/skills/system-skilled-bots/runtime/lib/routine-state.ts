// ───────────────────────────────────────────────────────────────────
// MODULE: Routine State
// ───────────────────────────────────────────────────────────────────
//
// The per-bot routine state file records when a routine's outcome was
// reached, when the threshold of failed runs in a row switched the bot off
// and which notice says so, when the operator last enabled it and how the
// newest run ended. It lives under the user-level state root, outside every
// checkout, so a run cannot rewrite it. A missing or damaged file reads as
// every field null, never as met, so damage can never stop a bot.

import { chmodSync, mkdirSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

import { writeStateAtomic } from '../../../system-deep-loop/runtime/lib/deep-loop/atomic-state.js';
import { classifyAction, clipAction } from './action-kind.js';
import { decideApproval } from './approval-ladder.js';
import { LOCAL_ONLY } from './definition.js';
import { listNeedsYouItems, needsYouExpiry, readNeedsYouItem, writeNeedsYouItem } from './needs-you.js';
import { AWAITING_DECISION, readRunRecord, streakExempt } from './run-record.js';
import { identityStatePaths, isSafeSegment, STATE_DIR_MODE } from './state-root.js';
import { readSwitch, setSwitch } from './switches.js';

import type { NeedsYouItem } from './needs-you.js';
import type { Result } from './repo-config.js';
import type { RunRecord } from './run-record.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The schema version this runtime writes and accepts in a routine state file. */
export const ROUTINE_STATE_SCHEMA_VERSION = 1;

/** Owner-only: writeStateAtomic sets no mode, so the writer sets it after every write. */
export const ROUTINE_STATE_FILE_MODE = 0o600;

/** How many failed runs in a row switch a bot off. */
export const FATIGUE_THRESHOLD = 10;

/** The one sentence the fatigue notice asks at the default threshold, so the inbox line is stable. */
export const FATIGUE_QUESTION = fatigueQuestion(FATIGUE_THRESHOLD, null);

/** How a run ended, as the routine state records its last run. */
export const LAST_RUN_OUTCOMES = ['completed', 'failed', 'refused', 'awaiting-decision'] as const;

/** One of LAST_RUN_OUTCOMES. */
export type LastRunOutcome = (typeof LAST_RUN_OUTCOMES)[number];

/** The routine state of one bot as its state file holds it. */
export interface RoutineState {
  schemaVersion: 1;
  /** When the until check last exited 0. */
  untilMetAt: string | null;
  /** When the threshold of failed runs in a row switched the bot off. */
  fatiguedAt: string | null;
  /** The needs-you item that tells the operator so. */
  fatigueItemId: string | null;
  /** When the operator last enabled the bot. Only runs dispatched later count toward the streak. */
  enabledAt: string | null;
  /** The id of the newest run whose terminal record was written. */
  lastRunId: string | null;
  /** When that run was dispatched. */
  lastRunAt: string | null;
  /** How that run ended. */
  lastRunOutcome: LastRunOutcome | null;
}

/** The state a bot has before any outcome, enable or fatigue is recorded. */
export const EMPTY_ROUTINE_STATE: Readonly<RoutineState> = Object.freeze({
  schemaVersion: 1,
  untilMetAt: null,
  fatiguedAt: null,
  fatigueItemId: null,
  enabledAt: null,
  lastRunId: null,
  lastRunAt: null,
  lastRunOutcome: null,
});

const STATE_KEYS = ['schemaVersion', 'untilMetAt', 'fatiguedAt', 'fatigueItemId', 'enabledAt', 'lastRunId', 'lastRunAt', 'lastRunOutcome'] as const;

/** A read: the state, and whether a file was there but did not read. */
export interface RoutineStateRead {
  state: RoutineState;
  damaged: boolean;
}

/** What a routine bot's switches and state add up to, the first that applies in this order. */
export type RoutineSwitch = 'fatigued' | 'disabled' | 'completed' | 'paused' | 'enabled';

// ───────────────────────────────────────────────────────────────────
// 2. PATHS
// ───────────────────────────────────────────────────────────────────

/**
 * The routine state file of one bot. The bot id must already pass
 * isSafeSegment, which readRoutineState and writeRoutineState check before
 * they call this, so the path never leaves the routines folder.
 */
export function routineStateFile(stateRoot: string, identity: string, botId: string): string {
  return join(identityStatePaths(stateRoot, identity).routines, `${botId}.json`);
}

// ───────────────────────────────────────────────────────────────────
// 3. READ & WRITE
// ───────────────────────────────────────────────────────────────────

/**
 * Read the routine state of one bot. An unsafe id, a missing file and a file
 * that does not read all give every field null, so damage can never read as
 * met and never stops a bot. Never throws.
 *
 * @returns The state, and whether a file was there but did not read.
 */
export function readRoutineState(stateRoot: string, identity: string, botId: string): RoutineStateRead {
  const empty: RoutineStateRead = { state: { ...EMPTY_ROUTINE_STATE }, damaged: false };
  const damaged: RoutineStateRead = { state: { ...EMPTY_ROUTINE_STATE }, damaged: true };
  if (!isSafeSegment(botId)) return empty;

  let raw: string;
  try {
    raw = readFileSync(routineStateFile(stateRoot, identity, botId), 'utf8');
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === 'ENOENT' ? empty : damaged;
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return damaged;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return damaged;

  const record = parsed as Record<string, unknown>;
  for (const key of Object.keys(record)) {
    if (!(STATE_KEYS as readonly string[]).includes(key)) return damaged;
  }
  if (record.schemaVersion !== ROUTINE_STATE_SCHEMA_VERSION) return damaged;

  // The four instants must be a date a reader can compare. The two ids are
  // ids, not dates, so they are only held to being a string.
  for (const key of ['untilMetAt', 'fatiguedAt', 'enabledAt', 'lastRunAt'] as const) {
    const value = record[key];
    if (value === undefined || value === null) continue;
    if (typeof value !== 'string' || Number.isNaN(Date.parse(value))) return damaged;
  }
  for (const key of ['fatigueItemId', 'lastRunId'] as const) {
    const value = record[key];
    if (value !== undefined && value !== null && typeof value !== 'string') return damaged;
  }
  const outcome = record.lastRunOutcome;
  if (outcome !== undefined && outcome !== null && !(LAST_RUN_OUTCOMES as readonly unknown[]).includes(outcome)) return damaged;

  return {
    state: {
      schemaVersion: 1,
      untilMetAt: (record.untilMetAt as string | null | undefined) ?? null,
      fatiguedAt: (record.fatiguedAt as string | null | undefined) ?? null,
      fatigueItemId: (record.fatigueItemId as string | null | undefined) ?? null,
      enabledAt: (record.enabledAt as string | null | undefined) ?? null,
      lastRunId: (record.lastRunId as string | null | undefined) ?? null,
      lastRunAt: (record.lastRunAt as string | null | undefined) ?? null,
      lastRunOutcome: (record.lastRunOutcome as LastRunOutcome | null | undefined) ?? null,
    },
    damaged: false,
  };
}

/**
 * Write the routine state of one bot by temp file and rename, then set the
 * file owner-only. The chmod runs on every write, not only the first, so a
 * file an older runtime created with a looser mode is repaired by the next
 * write. The folder is made here on first write, because nothing else makes it.
 *
 * @returns The state file path, or `bot-id-invalid`.
 */
export function writeRoutineState(stateRoot: string, identity: string, botId: string, state: RoutineState): Result<string> {
  if (!isSafeSegment(botId)) return { ok: false, reason: 'bot-id-invalid' };
  const path = routineStateFile(stateRoot, identity, botId);
  mkdirSync(dirname(path), { recursive: true, mode: STATE_DIR_MODE });
  writeStateAtomic(path, {
    schemaVersion: ROUTINE_STATE_SCHEMA_VERSION,
    untilMetAt: state.untilMetAt,
    fatiguedAt: state.fatiguedAt,
    fatigueItemId: state.fatigueItemId,
    enabledAt: state.enabledAt,
    lastRunId: state.lastRunId,
    lastRunAt: state.lastRunAt,
    lastRunOutcome: state.lastRunOutcome,
  });
  chmodSync(path, ROUTINE_STATE_FILE_MODE);
  return { ok: true, value: path };
}

// ───────────────────────────────────────────────────────────────────
// 4. OUTCOME & ENABLE
// ───────────────────────────────────────────────────────────────────

/**
 * Record that the until check reached its outcome, or that it did not.
 *
 * Exit 0 is the outcome being reached and only that is durable. A check that
 * exited non-zero, timed out or could not spawn never switches a bot off and
 * never clears an outcome already recorded, so `met` false writes nothing at
 * all. The caller sets the `completed` switch itself, because this file is the
 * record of the outcome and the switch is the effect of it.
 *
 * @returns The state file path, or null when nothing was written.
 */
export function recordUntilOutcome(stateRoot: string, identity: string, botId: string, met: boolean, now: Date = new Date()): Result<string | null> {
  if (!met) return { ok: true, value: null };
  const read = readRoutineState(stateRoot, identity, botId);
  return writeRoutineState(stateRoot, identity, botId, { ...read.state, untilMetAt: now.toISOString() });
}

/**
 * Record that the operator enabled the bot, once the fatigue notice is
 * answered and before the switches clear.
 *
 * `untilMetAt` is kept, because it is the record of an outcome reached and not
 * a stop. Writing `enabledAt` before the switches clear means a failed run that
 * started before the enable is never counted after it. Calling this twice
 * converges on the same fields, so a retried enable is harmless.
 *
 * @returns The state file path, or `bot-id-invalid`.
 */
export function recordEnable(stateRoot: string, identity: string, botId: string, now: Date = new Date()): Result<string> {
  const read = readRoutineState(stateRoot, identity, botId);
  return writeRoutineState(stateRoot, identity, botId, { ...read.state, enabledAt: now.toISOString(), fatiguedAt: null, fatigueItemId: null });
}

// ───────────────────────────────────────────────────────────────────
// 5. LAST RUN
// ───────────────────────────────────────────────────────────────────

/** How a run record ended, in the routine state's last-run vocabulary. */
export function runOutcomeOf(record: RunRecord): LastRunOutcome {
  const refusal = record.exit.refusal;
  if (refusal !== undefined && refusal !== null) return 'refused';
  if (record.exit.reason === AWAITING_DECISION) return 'awaiting-decision';
  if (record.exit.class !== null) return 'failed';
  return 'completed';
}

/**
 * Record the run a bot just finished as its last run.
 *
 * An older run that closed late never replaces a newer last run, so a
 * retried or out-of-order write leaves the newer record in place. The
 * comparison is on the dispatched instant, which every record carries. A
 * refusal with no failure class is skipped, because it never ran.
 *
 * @returns The state file path, or null when the record is older than the last run or a refusal with no failure class was skipped.
 */
export function recordLastRun(stateRoot: string, identity: string, botId: string, record: RunRecord): Result<string | null> {
  // A fire refused before dispatch ran nothing, so it never replaces the run the bot last made.
  const refusal = record.exit.refusal;
  if (refusal !== undefined && refusal !== null && record.exit.class === null) return { ok: true, value: null };
  const { state } = readRoutineState(stateRoot, identity, botId);
  if (state.lastRunAt !== null && Date.parse(record.dispatch.dispatchedAt) < Date.parse(state.lastRunAt)) {
    return { ok: true, value: null };
  }
  return writeRoutineState(stateRoot, identity, botId, {
    ...state,
    lastRunId: record.identity.runId,
    lastRunAt: record.dispatch.dispatchedAt,
    lastRunOutcome: runOutcomeOf(record),
  });
}

// ───────────────────────────────────────────────────────────────────
// 6. STREAK & FATIGUE
// ───────────────────────────────────────────────────────────────────

/**
 * Whether a record is a failed run the streak counts.
 *
 * A parked run carries class operator and reason awaiting-decision, and a run
 * refused before dispatch carries a refusal, so neither is ever counted.
 */
export function isFailedRun(record: RunRecord): boolean {
  const refusal = record.exit.refusal;
  return record.exit.class !== null && (refusal === undefined || refusal === null) && record.exit.reason !== AWAITING_DECISION;
}

/**
 * The failed runs each bot has in a row, from one listing of the records
 * folder.
 *
 * The count is derived every time and never stored, because a stored count
 * would be a second truth beside the records. A refusal whose class is null
 * (precheck-silent, lease-held, paused, disabled) is skipped and the count
 * continues, so a stop between two failures leaves both counted. Any other
 * record stops the count, and so does a run dispatched at or before the
 * instant the operator last enabled the bot.
 *
 * @returns Every bot in botIds, each with at most `threshold` counted records, newest first.
 */
function streakRunsByBot(stateRoot: string, identity: string, botIds: readonly string[], threshold: number): Map<string, RunRecord[]> {
  const wanted = new Set(botIds);
  const grouped = new Map<string, RunRecord[]>();
  for (const botId of botIds) grouped.set(botId, []);

  let names: string[] = [];
  try {
    names = readdirSync(identityStatePaths(stateRoot, identity).records);
  } catch {
    names = [];
  }

  for (const name of names) {
    if (!name.endsWith('.json')) continue;
    const runId = name.slice(0, -'.json'.length);
    if (!isSafeSegment(runId)) continue;
    const read = readRunRecord(stateRoot, identity, runId);
    if (!read.ok) continue;
    const botId = read.value.record.identity.botId;
    if (!wanted.has(botId)) continue;
    grouped.get(botId)?.push(read.value.record);
  }

  const counted = new Map<string, RunRecord[]>();
  for (const botId of botIds) {
    const records = grouped.get(botId) ?? [];
    records.sort((a, b) => {
      const byTime = Date.parse(b.dispatch.dispatchedAt) - Date.parse(a.dispatch.dispatchedAt);
      if (byTime !== 0) return byTime;
      if (a.identity.runId === b.identity.runId) return 0;
      return a.identity.runId < b.identity.runId ? 1 : -1;
    });

    const enabledAt = readRoutineState(stateRoot, identity, botId).state.enabledAt;
    const cutoff = enabledAt === null ? null : Date.parse(enabledAt);

    const list: RunRecord[] = [];
    for (const record of records) {
      if (cutoff !== null && Date.parse(record.dispatch.dispatchedAt) <= cutoff) break;
      // An operator's stop, a stall and a queued run's provider outage say nothing about the bot, so the count passes over them.
      if (streakExempt(record.exit.reason, record.request.requestId !== null)) continue;
      if (isFailedRun(record)) {
        list.push(record);
        if (list.length >= threshold) break;
        continue;
      }
      const refusal = record.exit.refusal;
      if (refusal !== undefined && refusal !== null && record.exit.class === null) continue;
      break;
    }
    counted.set(botId, list);
  }
  return counted;
}

/**
 * How many failed runs in a row each bot has, from one records read per call,
 * whatever the bot count.
 *
 * @returns Every bot in botIds, each with its count, at most the threshold.
 */
export function failureStreaks(stateRoot: string, identity: string, botIds: readonly string[], threshold: number = FATIGUE_THRESHOLD): Map<string, number> {
  const counted = streakRunsByBot(stateRoot, identity, botIds, threshold);
  const streaks = new Map<string, number>();
  for (const [botId, records] of counted) streaks.set(botId, records.length);
  return streaks;
}

/**
 * Whether an earlier failed run of the bot's current streak told someone: one of its delivery
 * entries is on a channel other than local-only and was handed to a channel, so it reads anything
 * but `failed` or `not-attempted`. A queued, claimed or uncertain notice counts as told, because
 * it may still arrive and an uncertain send is never retried. A refused queue write or a definite
 * failure leaves this false, so the next failure tries again. A queued entry with no notice key
 * was never handed to a channel and leaves this false too.
 */
export function streakWasTold(stateRoot: string, identity: string, botId: string, threshold: number = FATIGUE_THRESHOLD): boolean {
  const records = streakRunsByBot(stateRoot, identity, [botId], threshold).get(botId) ?? [];
  return records.some((record) => record.delivery.some(
    (entry) => entry.channel !== LOCAL_ONLY && entry.state !== 'failed' && entry.state !== 'not-attempted' && !(entry.state === 'queued' && entry.evidence === null),
  ));
}

/**
 * How many failed runs in a row one bot has, read from its run records newest
 * first.
 *
 * The count is derived every time and never stored, because a stored count
 * would be a second truth beside the records. A refusal whose class is null
 * (precheck-silent, lease-held, paused, disabled) is skipped and the count
 * continues, so a stop between two failures leaves both counted. So is a
 * provider outage or an operator's stop. Any other record stops the count,
 * and so does a run dispatched at or before the instant the operator last
 * enabled the bot.
 *
 * @returns The count, at most the threshold.
 */
export function failureStreak(stateRoot: string, identity: string, botId: string, threshold: number = FATIGUE_THRESHOLD): number {
  return failureStreaks(stateRoot, identity, [botId], threshold).get(botId) ?? 0;
}

/**
 * The exit reason that occurs most often in a list of failed runs.
 *
 * A tie goes to the reason seen first, and the lists are newest first, so the
 * newest reason wins and the question names what just went wrong.
 *
 * @returns The reason, or null for an empty list.
 */
export function dominantFailureReason(records: readonly RunRecord[]): string | null {
  const counts = new Map<string, number>();
  for (const record of records) counts.set(record.exit.reason, (counts.get(record.exit.reason) ?? 0) + 1);
  // A Map keeps insertion order, so a tie goes to the reason seen first in the newest-first list.
  let dominant: string | null = null;
  let best = 0;
  for (const [reason, count] of counts) {
    if (count > best) {
      dominant = reason;
      best = count;
    }
  }
  return dominant;
}

/**
 * The sentence the fatigue notice asks at a threshold, naming the reason the
 * bot failed most often when one is known.
 */
export function fatigueQuestion(threshold: number, reason: string | null): string {
  if (reason === null) return `This bot failed ${threshold} runs in a row. Enable it again?`;
  return `This bot failed ${threshold} runs in a row, most often ${reason}. Enable it again?`;
}

/** True for a question fatigueQuestion writes, at any threshold and with or without a reason. */
export function isFatigueQuestion(question: string): boolean {
  return /^This bot failed \d+ runs in a row(, most often .+)?\. Enable it again\?$/.test(question);
}

/**
 * The cause the disabled check names: fatigue when the routine state records
 * it, the operator's own stop otherwise. That check refuses before anything
 * else could name fatigue, so it reads the record to tell the two apart.
 */
export function disabledCause(state: Pick<RoutineState, 'fatiguedAt'>): 'routine-fatigued' | 'disabled' {
  return state.fatiguedAt !== null ? 'routine-fatigued' : 'disabled';
}

/**
 * What a routine bot's switches and state add up to, the first that applies.
 *
 * A recorded fatiguedAt with no disabled switch is not fatigued, because the
 * operator cleared the switch and the bot runs.
 */
export function routineSwitch(stateRoot: string, identity: string, botId: string, state: Pick<RoutineState, 'fatiguedAt'>): RoutineSwitch {
  if (readSwitch(stateRoot, identity, botId, 'disabled') !== null) {
    return state.fatiguedAt !== null ? 'fatigued' : 'disabled';
  }
  if (readSwitch(stateRoot, identity, botId, 'completed') !== null) return 'completed';
  if (readSwitch(stateRoot, identity, botId, 'paused') !== null) return 'paused';
  return 'enabled';
}

/** The inputs evaluateFatigue reads to count a streak and write the notice. */
export interface FatigueInput {
  stateRoot: string;
  identity: string;
  botId: string;
  /** The failed run just recorded. */
  runId: string;
  /** The prompt that run was dispatched with. */
  prompt: string;
  /** The repository's needs-you expiry, in days. */
  expiryDays: number;
  /** How many failed runs in a row switch the bot off. Defaults to FATIGUE_THRESHOLD. */
  threshold?: number;
  now?: Date;
}

/**
 * Switch a bot off once it has failed the threshold of runs in a row, and
 * tell the operator once.
 *
 * Called after a failed run's record is written, so that run is counted. The
 * order item, then state file, then switch is fixed: the disabled check reads
 * fatiguedAt to name the refusal, so the record lands before the switch, and
 * the notice lands first so a stop leaves something the operator can see.
 * Every step is safe to repeat, so a second evaluation converges on the same
 * three files.
 *
 * @returns The fatigue item's id, or null when the streak is short of the threshold.
 */
export function evaluateFatigue(input: FatigueInput): Result<string | null> {
  const { stateRoot, identity, botId } = input;
  const threshold = input.threshold ?? FATIGUE_THRESHOLD;
  const counted = streakRunsByBot(stateRoot, identity, [botId], threshold).get(botId) ?? [];
  if (counted.length < threshold) return { ok: true, value: null };

  const { state } = readRoutineState(stateRoot, identity, botId);
  const now = input.now ?? new Date();
  const question = fatigueQuestion(threshold, dominantFailureReason(counted));

  // Reusing the open notice keeps one notice when a stop between two writes is
  // repaired by a later failed run.
  const open = listNeedsYouItems(stateRoot, identity, now).items.find(
    (listing) => listing.state === 'open' && listing.item.botId === botId && isFatigueQuestion(listing.item.question),
  );
  const itemId = state.fatigueItemId ?? open?.item.id ?? input.runId;

  if (!readNeedsYouItem(stateRoot, identity, itemId).ok) {
    // A refusal here means the question cannot be classified, so it fails loudly.
    const classified = classifyAction(question);
    if (!classified.ok) return classified;
    const item = {
      id: itemId,
      runId: itemId,
      botId,
      identity,
      question,
      options: null,
      createdAt: now.toISOString(),
      expiresAt: needsYouExpiry(now, input.expiryDays),
      evidence: [],
      prompt: input.prompt,
      specFolder: null,
      answer: null,
      resumeRequestId: null,
      grants: {
        kind: classified.value,
        action: clipAction(question),
        rung: decideApproval({ kind: classified.value }).rung,
        scope: null,
        grantedBy: null,
        grantedAt: null,
      },
    } satisfies NeedsYouItem;
    const written = writeNeedsYouItem(stateRoot, item);
    if (!written.ok) return written;
  }

  if (state.fatiguedAt === null || state.fatigueItemId !== itemId) {
    const written = writeRoutineState(stateRoot, identity, botId, { ...state, fatiguedAt: now.toISOString(), fatigueItemId: itemId });
    if (!written.ok) return written;
  }

  const switched = setSwitch(stateRoot, identity, botId, 'disabled', now);
  if (!switched.ok) return switched;

  return { ok: true, value: itemId };
}

// ───────────────────────────────────────────────────────────────────
// 7. FAILURE NOTICE
// ───────────────────────────────────────────────────────────────────

/** The sentence a local-only bot's failure notice shows, naming the bot, the reason and the run. */
export function failureNoticeQuestion(botId: string, reason: string, runId: string): string {
  return `Bot ${botId} failed with ${reason} in run ${runId}. Reply dismiss once you have looked.`;
}

/** The inputs raiseFailureNotice reads to write the notice. */
export interface FailureNoticeInput {
  /** The user-level state root every identity folder lives under. */
  stateRoot: string;
  /** The identity whose inbox the notice lands in. */
  identity: string;
  /** The bot whose run failed. */
  botId: string;
  /** The failed run, whose id the notice carries so one run writes at most one notice. */
  runId: string;
  /** Why the run failed, as the exit reason names it. */
  reason: string;
  /** The prompt that run was dispatched with. */
  prompt: string;
  /** The repository's needs-you expiry, in days. */
  expiryDays: number;
  now?: Date;
}

/**
 * Tell the operator once, in the inbox, that a local-only bot started failing. A local-only bot
 * has no channel, so the first failure in a row is told here. The item's kind is failure-notice,
 * which holds no bot and needs no resume, so the bot keeps running until the fatigue stop.
 * A notice already written for the run is left alone, so a retried call never doubles it.
 *
 * @returns The notice's id, or null when the run already has one.
 */
export function raiseFailureNotice(input: FailureNoticeInput): Result<string | null> {
  const { stateRoot, identity, botId } = input;

  // The run id is the notice's id, so a file already there means this run is told.
  if (readNeedsYouItem(stateRoot, identity, input.runId).ok) return { ok: true, value: null };

  const now = input.now ?? new Date();
  const question = failureNoticeQuestion(botId, input.reason, input.runId);
  // A refusal here means the question cannot be classified, so it fails loudly.
  const classified = classifyAction(question);
  if (!classified.ok) return classified;
  const item = {
    id: input.runId,
    runId: input.runId,
    botId,
    identity,
    question,
    options: null,
    createdAt: now.toISOString(),
    expiresAt: needsYouExpiry(now, input.expiryDays),
    evidence: [],
    prompt: input.prompt,
    specFolder: null,
    answer: null,
    resumeRequestId: null,
    kind: 'failure-notice',
    grants: {
      kind: classified.value,
      action: clipAction(question),
      rung: decideApproval({ kind: classified.value }).rung,
      scope: null,
      grantedBy: null,
      grantedAt: null,
    },
  } satisfies NeedsYouItem;
  const written = writeNeedsYouItem(stateRoot, item);
  if (!written.ok) return written;
  return { ok: true, value: input.runId };
}
