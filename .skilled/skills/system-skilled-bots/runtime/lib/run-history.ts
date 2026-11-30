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

import { identityKeys, readRecords } from './status-index.js';

import type { RunRecord } from './run-record.js';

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
