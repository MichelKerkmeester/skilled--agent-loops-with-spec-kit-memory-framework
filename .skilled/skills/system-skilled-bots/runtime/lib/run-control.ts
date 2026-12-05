// ───────────────────────────────────────────────────────────────────
// MODULE: Run Control
// ───────────────────────────────────────────────────────────────────
//
// What one may ask of a run in flight and read about it. A run's lease side
// file names its bot, its run id and its run folder, so a stop request is a
// small file beside the lease that names the run it is for, and the run's own
// control timer reads it and ends its child's process group. The progress of
// a live run is read from the size, the time and the last JSON event type of
// its stdout log, never from the output's text, because that text may hold a
// value the post-run scan has not redacted yet.

import { closeSync, existsSync, openSync, readdirSync, readFileSync, readSync, statSync } from 'node:fs';
import { join } from 'node:path';

import { writeStateAtomic } from '../../../system-deep-loop/runtime/lib/deep-loop/atomic-state.js';
import { ownerAlive } from '../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js';
import { readRunRecord, STALLED, STOPPED_BY_OPERATOR } from './run-record.js';
import { identityStatePaths } from './state-root.js';

import type { RunProgress } from './activity.js';
import type { Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

export { STALLED, STOPPED_BY_OPERATOR };

/** One run in flight, read from its lease side file, whose owner is alive. */
export interface LiveRunFile {
  botId: string;
  runId: string;
  leasePath: string;
  sidePath: string;
  ownerPid: number;
  /** The run folder the seed names, where the child's stdout log is written; null when the seed names none. */
  runFolder: string | null;
}

/** What a stop request file holds. */
export interface StopRequest {
  runId: string;
  by: string;
  at: string;
}

/** How many bytes of a stdout log's tail are read for its last event. */
const TAIL_BYTES = 8192;

/** A JSON event's type word as a reader may see it: short, and only the characters event names use. */
const EVENT_WORD = /^[A-Za-z][A-Za-z0-9_.:-]{0,39}$/;

// ───────────────────────────────────────────────────────────────────
// 2. LIVE RUNS
// ───────────────────────────────────────────────────────────────────

/**
 * The start token a lease recorded for its owner, when the lease names the same
 * pid as its side file. A lease that does not parse or carries no token gives
 * none, so the pid rule alone decides.
 */
export function leaseStartToken(leasePath: string, ownerPid: number): string | null {
  try {
    const lease = JSON.parse(readFileSync(leasePath, 'utf8')) as { owner_pid?: unknown; owner_start_token?: unknown };
    if (lease.owner_pid !== ownerPid || typeof lease.owner_start_token !== 'string') return null;
    return lease.owner_start_token;
  } catch {
    return null;
  }
}

/**
 * The runs of one identity in flight: a lease side file that parses, whose
 * lease is beside it and whose owner is alive by the lease's start token.
 */
export function liveRunFiles(stateRoot: string, identity: string, botId?: string): LiveRunFile[] {
  const folder = identityStatePaths(stateRoot, identity).leases;
  let names: string[];
  try {
    names = readdirSync(folder).filter((name) => name.endsWith('.lock.run.json')).sort();
  } catch {
    return [];
  }
  const live: LiveRunFile[] = [];
  for (const name of names) {
    const sidePath = join(folder, name);
    let side: { ownerPid?: unknown; seed?: { botId?: unknown; runId?: unknown; evidence?: { runFolder?: unknown } } };
    try {
      side = JSON.parse(readFileSync(sidePath, 'utf8')) as typeof side;
    } catch {
      continue;
    }
    const ownerPid = side.ownerPid;
    if (typeof ownerPid !== 'number' || !Number.isSafeInteger(ownerPid)) continue;
    const seed = side.seed;
    if (seed === undefined || typeof seed.botId !== 'string' || typeof seed.runId !== 'string') continue;
    if (botId !== undefined && seed.botId !== botId) continue;
    const leasePath = sidePath.slice(0, -'.run.json'.length);
    if (!existsSync(leasePath)) continue;
    if (!ownerAlive(ownerPid, leaseStartToken(leasePath, ownerPid))) continue;
    const runFolder = typeof seed.evidence?.runFolder === 'string' ? seed.evidence.runFolder : null;
    live.push({ botId: seed.botId, runId: seed.runId, leasePath, sidePath, ownerPid, runFolder });
  }
  return live;
}

// ───────────────────────────────────────────────────────────────────
// 3. STOP
// ───────────────────────────────────────────────────────────────────

/** The stop request file beside a lease. */
export function stopFile(leasePath: string): string {
  return `${leasePath}.stop.json`;
}

/**
 * Ask every live run of one bot to end. Each run reads the request on its
 * next control tick, ends its child's process group and records the stop.
 *
 * @returns The run ids asked to stop, or `no-live-run` when the bot has none.
 */
export function requestStop(input: { stateRoot: string; identity: string; botId: string; by: string; now?: Date }): Result<{ runIds: string[] }> {
  const live = liveRunFiles(input.stateRoot, input.identity, input.botId);
  if (live.length === 0) return { ok: false, reason: 'no-live-run', detail: input.botId };
  const at = (input.now ?? new Date()).toISOString();
  for (const run of live) {
    writeStateAtomic(stopFile(run.leasePath), { runId: run.runId, by: input.by, at } satisfies StopRequest);
  }
  return { ok: true, value: { runIds: live.map((run) => run.runId) } };
}

/** The stop request for one run, or null when none names it. A request for an earlier run of the bot is not this run's. */
export function readStopRequest(leasePath: string, runId: string): StopRequest | null {
  try {
    const request = JSON.parse(readFileSync(stopFile(leasePath), 'utf8')) as Partial<StopRequest>;
    if (request.runId !== runId || typeof request.by !== 'string' || typeof request.at !== 'string') return null;
    return { runId, by: request.by, at: request.at };
  } catch {
    return null;
  }
}

// ───────────────────────────────────────────────────────────────────
// 4. PROGRESS
// ───────────────────────────────────────────────────────────────────

/**
 * How far a live run has got, from its stdout log: the bytes written, when the
 * log last grew and the type word of the last JSON event. A plain-text stream
 * gives no event. A missing log gives null.
 */
export function readRunProgress(runFolder: string | null): RunProgress | null {
  if (runFolder === null) return null;
  const path = join(runFolder, 'stdout.log');
  let size: number;
  let changed: Date;
  try {
    const stat = statSync(path);
    size = stat.size;
    changed = stat.mtime;
  } catch {
    return null;
  }
  if (size === 0) return { outputBytes: 0, lastOutputAt: null, lastEvent: null };
  return { outputBytes: size, lastOutputAt: changed.toISOString(), lastEvent: lastEventWord(path, size) };
}

/** The type word of the last whole JSON line in a log's tail, or null. */
function lastEventWord(path: string, size: number): string | null {
  const length = Math.min(size, TAIL_BYTES);
  const buffer = Buffer.alloc(length);
  let fd: number;
  try {
    fd = openSync(path, 'r');
  } catch {
    return null;
  }
  try {
    readSync(fd, buffer, 0, length, size - length);
  } catch {
    return null;
  } finally {
    closeSync(fd);
  }
  const lines = buffer.toString('utf8').split(/\r?\n/).filter((line) => line.trim() !== '');
  for (let index = lines.length - 1; index >= 0; index -= 1) {
    let parsed: unknown;
    try {
      parsed = JSON.parse(lines[index] as string);
    } catch {
      continue;
    }
    if (parsed === null || typeof parsed !== 'object') continue;
    const record = parsed as { type?: unknown; event?: unknown };
    const word = typeof record.type === 'string' ? record.type : typeof record.event === 'string' ? record.event : null;
    return word !== null && EVENT_WORD.test(word) ? word : null;
  }
  return null;
}

/**
 * The line `bots stop` prints for a run that has left the live list. A stop is
 * read only while the child works, so a run that was already past its dispatch,
 * or that finished before the request landed, ended on its own reason.
 */
export function stopOutcomeLine(stateRoot: string, identity: string, botId: string, runId: string): string {
  const read = readRunRecord(stateRoot, identity, runId);
  if (!read.ok) return `bots: ${botId} run ${runId} ended; its record does not read yet`;
  const reason = read.value.record.exit.reason;
  return reason === STOPPED_BY_OPERATOR ? `bots: ${botId} run ${runId} stopped` : `bots: ${botId} run ${runId} ended ${reason} before the stop`;
}
