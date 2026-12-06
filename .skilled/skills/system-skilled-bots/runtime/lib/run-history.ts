// ───────────────────────────────────────────────────────────────────
// MODULE: Run History
// ───────────────────────────────────────────────────────────────────
//
// What a reader asks for when they want every run rather than one bot's
// latest answer: one entry per run record under the state root, newest
// first, and one line per entry for a terminal.
//
// Every record comes from the source the status index is built from,
// through that source's own reader, so a record the index would refuse is
// refused here too and named as skipped instead of dropped. It is a pure
// read: nothing is created, written or renamed, so calling it on a state
// root that does not exist answers empty and leaves the path absent. An
// unknown cost stays null the whole way through, because a cost that was
// never measured must not read as a free run.

import { readRunRecord } from './run-record.js';
import { isSafeSegment } from './state-root.js';
import { identityKeys, readRecords } from './status-index.js';

import type { InjectionWarning } from './injection-scan.js';
import type { DeliveryEntry, RunRecord } from './run-record.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES
// ───────────────────────────────────────────────────────────────────

/** One run as the history lists it. */
export interface RunHistoryEntry {
  /** The repository the run belonged to, as `owner/name`. */
  identity: string;
  botId: string;
  runId: string;
  /** When the run was dispatched, an ISO instant. */
  dispatchedAt: string;
  /** The raw stop or failure reason, kept as the record holds it. */
  exitReason: string;
  /** Who can fix a failed run, null for a run that did not fail. */
  exitClass: string | null;
  /** Measured elapsed minutes, null when the run measured none. */
  durationMinutes: number | null;
  /** Measured cost in US dollars, null when the cost is unknown. */
  costUsd: number | null;
}

/** What one history read returns: the entries newest first and the record files that did not read. */
export interface RunHistory {
  entries: RunHistoryEntry[];
  skipped: string[];
}

// ───────────────────────────────────────────────────────────────────
// 2. READ
// ───────────────────────────────────────────────────────────────────

/** One record as an entry, carrying a null measure through as null so an unknown cost never reads as zero. */
function entryOf(record: RunRecord): RunHistoryEntry {
  return {
    identity: record.identity.repository,
    botId: record.identity.botId,
    runId: record.identity.runId,
    dispatchedAt: record.dispatch.dispatchedAt,
    exitReason: record.exit.reason,
    exitClass: record.exit.class,
    durationMinutes: record.budget.measured.elapsedMinutes,
    costUsd: record.budget.measured.costUsd,
  };
}

/**
 * Newest first by dispatch instant, then by run id, so two runs of one fire
 * keep a fixed order between reads instead of swapping places.
 */
function newestFirst(a: RunHistoryEntry, b: RunHistoryEntry): number {
  if (a.dispatchedAt !== b.dispatchedAt) return a.dispatchedAt < b.dispatchedAt ? 1 : -1;
  if (a.runId !== b.runId) return a.runId < b.runId ? 1 : -1;
  return 0;
}

/**
 * List every run record under the state root, newest first, with the paths
 * of the records that did not read. Only the records folders are read, so a
 * state root that does not exist answers empty rather than throwing.
 */
export function listRunHistory(stateRoot: string): RunHistory {
  const entries: RunHistoryEntry[] = [];
  const skipped: string[] = [];
  for (const key of identityKeys(stateRoot)) {
    const read = readRecords(stateRoot, key);
    skipped.push(...read.skipped);
    for (const record of read.records) entries.push(entryOf(record));
  }
  entries.sort(newestFirst);
  return { entries, skipped };
}

// ───────────────────────────────────────────────────────────────────
// 3. LINE
// ───────────────────────────────────────────────────────────────────

/**
 * One tab-separated line for an entry: the dispatch instant, identity, bot,
 * run, exit, duration and cost, in that order.
 */
export function formatRunLine(entry: RunHistoryEntry): string {
  // An unknown cost prints a dash and never `$0`, so a run whose cost was
  // not measured cannot read as a run that cost nothing.
  const duration = entry.durationMinutes === null ? 'duration -' : `duration ${Number(entry.durationMinutes.toFixed(1))}m`;
  const cost = entry.costUsd === null ? 'cost -' : `cost $${Number(entry.costUsd.toFixed(4))}`;
  return [entry.dispatchedAt, entry.identity, entry.botId, entry.runId, entry.exitReason, duration, cost].join('\t');
}

// ───────────────────────────────────────────────────────────────────
// 4. ONE RUN
// ───────────────────────────────────────────────────────────────────

/** What one run did, as `bots runs show` prints it. */
export interface RunDetail {
  identity: string;
  botId: string;
  runId: string;
  source: string;
  dispatchedAt: string;
  exit: { reason: string; class: string | null; detail: string | null; refusal: string | null };
  durationMinutes: number | null;
  costUsd: number | null;
  noUpdate: boolean;
  delivery: DeliveryEntry[];
  runFolder: string;
  /** A tree the run kept, with its branch and what changed in it; null when the run kept none. */
  worktree: { path: string; branch: string | null; keptReason: string | null; diffStat: string | null } | null;
  /** The run's final answer, from the copy the post-run scan redacted and checked again; null when there is none. */
  answer: string | null;
  /** The injection rules the queued request's text tripped, audit only. Absent when it tripped none. */
  injectionWarnings?: InjectionWarning[];
}

/** The record of one run, looked up by its id in one identity, or across every identity when none is named; null when none holds it. */
export function findRunRecord(stateRoot: string, runId: string, identity: string | null = null): RunRecord | null {
  if (!isSafeSegment(runId)) return null;
  if (identity !== null) {
    const read = readRunRecord(stateRoot, identity, runId);
    return read.ok ? read.value.record : null;
  }
  for (const key of identityKeys(stateRoot)) {
    const read = readRunRecord(stateRoot, decodeURIComponent(key), runId);
    if (read.ok) return read.value.record;
  }
  return null;
}

/** The detail of one run from its record, the answer and the diff stat a caller read. */
export function runDetail(record: RunRecord, answer: string | null, diffStat: string | null): RunDetail {
  const tree = record.evidence.worktree;
  const kept = tree !== undefined && tree !== null && tree.disposition === 'kept' && record.evidence.worktreePath !== null;
  return {
    identity: record.identity.repository,
    botId: record.identity.botId,
    runId: record.identity.runId,
    source: record.dispatch.source,
    dispatchedAt: record.dispatch.dispatchedAt,
    exit: { reason: record.exit.reason, class: record.exit.class, detail: record.exit.detail ?? null, refusal: record.exit.refusal?.cause ?? null },
    durationMinutes: record.budget.measured.elapsedMinutes,
    costUsd: record.budget.measured.costUsd,
    noUpdate: record.noUpdate === true,
    delivery: record.delivery,
    runFolder: record.evidence.runFolder,
    worktree: kept ? { path: record.evidence.worktreePath as string, branch: record.evidence.branch, keptReason: tree?.keptReason ?? null, diffStat } : null,
    answer,
    ...(record.request.injectionWarnings !== undefined && record.request.injectionWarnings.length > 0 ? { injectionWarnings: record.request.injectionWarnings } : {}),
  };
}

/** The detail as terminal lines: one fact per line, then the answer under its own heading. */
export function formatRunDetail(detail: RunDetail): string[] {
  const duration = detail.durationMinutes === null ? '-' : `${Number(detail.durationMinutes.toFixed(1))}m`;
  const cost = detail.costUsd === null ? '-' : `$${Number(detail.costUsd.toFixed(4))}`;
  const lines = [
    `run ${detail.runId}`,
    `bot ${detail.botId} (${detail.identity})`,
    `dispatched ${detail.dispatchedAt} from ${detail.source}`,
    `exit ${detail.exit.reason}${detail.exit.class !== null ? ` class ${detail.exit.class}` : ''}${detail.exit.refusal !== null ? ` refused ${detail.exit.refusal}` : ''}${detail.exit.detail !== null ? `: ${detail.exit.detail}` : ''}`,
    `duration ${duration} cost ${cost}${detail.noUpdate ? ' no update' : ''}`,
  ];
  if (detail.injectionWarnings !== undefined) {
    lines.push(`warning request text tripped ${detail.injectionWarnings.map((warning) => `${warning.rule} (${warning.severity})`).join(', ')}; nothing was refused`);
  }
  for (const entry of detail.delivery) lines.push(`delivery ${entry.channel} ${entry.target} ${entry.state}${entry.evidence !== null ? ` ${entry.evidence}` : ''}`);
  if (detail.worktree !== null) {
    lines.push(`worktree ${detail.worktree.path} branch ${detail.worktree.branch ?? '-'} kept ${detail.worktree.keptReason ?? '-'}${detail.worktree.diffStat !== null ? `: ${detail.worktree.diffStat}` : ''}`);
  }
  lines.push(`run folder ${detail.runFolder}`);
  lines.push(detail.answer === null ? 'answer: none' : 'answer:');
  if (detail.answer !== null) lines.push(...detail.answer.split(/\r?\n/));
  return lines;
}
