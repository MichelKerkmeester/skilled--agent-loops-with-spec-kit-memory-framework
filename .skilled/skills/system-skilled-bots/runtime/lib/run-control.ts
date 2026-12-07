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
import { ownerAlive, processStartToken } from '../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js';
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

/**
 * The executor child a run started, as its lease side file records it. The child leads its own
 * process group, and the deadline is when the run that started it would have ended it.
 */
export interface RunChild {
  pid: number;
  pgid: number;
  startToken: string | null;
  deadline: string;
}

/** What became of the child a lease side file records. */
export type ChildState = 'none' | 'owned' | 'working' | 'ended' | 'gone';

/** How long a past-deadline child gets after SIGTERM before SIGKILL, the dispatch's own grace. */
export const ORPHAN_CHILD_GRACE_MS = 5_000;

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
 * Ask the live runs of one bot to end: every one, or only the run a caller
 * names, so a chat send can end the run it started and leave the bot's other
 * runs alone. Each run reads the request on its next control tick, ends its
 * child's process group and records the stop.
 *
 * @returns The run ids asked to stop, or `no-live-run` when none matches.
 */
export function requestStop(input: { stateRoot: string; identity: string; botId: string; by: string; runId?: string; now?: Date }): Result<{ runIds: string[] }> {
  const live = liveRunFiles(input.stateRoot, input.identity, input.botId).filter((run) => input.runId === undefined || run.runId === input.runId);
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

// ───────────────────────────────────────────────────────────────────
// 5. CHILDREN OF A DEAD RUN
// ───────────────────────────────────────────────────────────────────

function readRunChild(raw: unknown): RunChild | null {
  if (typeof raw !== 'object' || raw === null) return null;
  const child = raw as Record<string, unknown>;
  const { pid, pgid, startToken, deadline } = child;
  if (!Number.isInteger(pid) || (pid as number) <= 0 || !Number.isInteger(pgid) || (pgid as number) <= 0) return null;
  if (typeof deadline !== 'string' || Number.isNaN(Date.parse(deadline))) return null;
  return { pid: pid as number, pgid: pgid as number, startToken: typeof startToken === 'string' ? startToken : null, deadline };
}

/**
 * Whether a recorded child's process group still has a member. A group id is not handed out again
 * while the group has members, so a signal that reaches the group reaches this run's processes,
 * unless the leader's pid now leads an unrelated group, which its start token tells apart.
 */
export function childGroupAlive(child: RunChild): boolean {
  try {
    process.kill(-child.pgid, 0);
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException).code !== 'EPERM') return false;
  }
  if (child.startToken === null) return true;
  const current = processStartToken(child.pid);
  return current === null || current === child.startToken;
}

function signalGroup(pgid: number, signal: NodeJS.Signals): void {
  try {
    process.kill(-pgid, signal);
  } catch {
    // The group is already gone.
  }
}

async function waitForGroupExit(child: RunChild, ms: number): Promise<boolean> {
  const until = Date.now() + ms;
  while (Date.now() < until) {
    if (!childGroupAlive(child)) return true;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  return !childGroupAlive(child);
}

/**
 * Settles the child a lease side file records. A child whose run is alive belongs to that run
 * (`owned`). A child whose run is dead keeps working until the deadline that run would have
 * enforced (`working`); past it the group is ended the way a timeout ends it, SIGTERM then
 * SIGKILL after the grace (`ended`), or stays `working` when it outlives SIGKILL. With no recorded
 * child, or one whose group is gone, the answer is `none` or `gone`.
 */
export async function settleRunChild(sidePath: string, now: Date = new Date(), graceMs = ORPHAN_CHILD_GRACE_MS): Promise<{ state: ChildState; child: RunChild | null }> {
  let side: { ownerPid?: unknown; child?: unknown };
  try {
    side = JSON.parse(readFileSync(sidePath, 'utf8')) as typeof side;
  } catch {
    return { state: 'none', child: null };
  }
  const child = readRunChild(side.child);
  if (child === null) return { state: 'none', child: null };
  if (!childGroupAlive(child)) return { state: 'gone', child };
  const leasePath = sidePath.replace(/\.run\.json$/, '');
  const ownerPid = side.ownerPid;
  if (typeof ownerPid === 'number' && ownerAlive(ownerPid, leaseStartToken(leasePath, ownerPid))) return { state: 'owned', child };
  if (now.getTime() < Date.parse(child.deadline)) return { state: 'working', child };
  return endChildGroup(child, graceMs);
}

/**
 * Ends a recorded child's group the way a timeout does, SIGTERM then SIGKILL after the grace, and
 * says `ended` only once the group has no member left. A group that outlives SIGKILL, one that took
 * no signal from this user or a process in uninterruptible sleep, still works, so it is `working`
 * and whatever it holds stays held.
 */
async function endChildGroup(child: RunChild, graceMs: number): Promise<{ state: ChildState; child: RunChild }> {
  signalGroup(child.pgid, 'SIGTERM');
  if (await waitForGroupExit(child, graceMs)) return { state: 'ended', child };
  signalGroup(child.pgid, 'SIGKILL');
  return { state: (await waitForGroupExit(child, 2_000)) ? 'ended' : 'working', child };
}

/** A dead run's executor child that still works, read from the run's lease side file. */
export interface LeftoverChild {
  botId: string;
  runId: string;
  sidePath: string;
  child: RunChild;
}

/**
 * The child a parsed lease side file records when the run that wrote it is dead and the child's
 * group still works, or null. Such a child holds its bot until it ends or its deadline passes, so
 * the reads that list runs in flight show it and `bots stop` can end it.
 */
export function leftoverChildOf(side: { ownerPid?: unknown; child?: unknown }, leasePath: string): RunChild | null {
  const child = readRunChild(side.child);
  if (child === null) return null;
  const ownerPid = side.ownerPid;
  if (typeof ownerPid === 'number' && ownerAlive(ownerPid, leaseStartToken(leasePath, ownerPid))) return null;
  return childGroupAlive(child) ? child : null;
}

/** The leftover children of one identity, of one bot when it is named. */
export function leftoverChildren(stateRoot: string, identity: string, botId?: string): LeftoverChild[] {
  const folder = identityStatePaths(stateRoot, identity).leases;
  let names: string[];
  try {
    names = readdirSync(folder).filter((name) => name.endsWith('.lock.run.json')).sort();
  } catch {
    return [];
  }
  const found: LeftoverChild[] = [];
  for (const name of names) {
    const sidePath = join(folder, name);
    let side: { ownerPid?: unknown; child?: unknown; seed?: { botId?: unknown; runId?: unknown } };
    try {
      side = JSON.parse(readFileSync(sidePath, 'utf8')) as typeof side;
    } catch {
      continue;
    }
    const seed = side.seed;
    if (seed === undefined || typeof seed.botId !== 'string' || typeof seed.runId !== 'string') continue;
    if (botId !== undefined && seed.botId !== botId) continue;
    const child = leftoverChildOf(side, sidePath.slice(0, -'.run.json'.length));
    if (child !== null) found.push({ botId: seed.botId, runId: seed.runId, sidePath, child });
  }
  return found;
}

/**
 * Ends every leftover child of one bot now, its deadline treated as passed, the way a timeout
 * ends a child. Each answer is `ended`, or `working` for a group that outlived SIGKILL.
 */
export async function stopLeftoverChildren(input: { stateRoot: string; identity: string; botId: string; graceMs?: number }): Promise<Array<LeftoverChild & { state: ChildState }>> {
  const ended: Array<LeftoverChild & { state: ChildState }> = [];
  for (const leftover of leftoverChildren(input.stateRoot, input.identity, input.botId)) {
    const settled = await endChildGroup(leftover.child, input.graceMs ?? ORPHAN_CHILD_GRACE_MS);
    ended.push({ ...leftover, state: settled.state });
  }
  return ended;
}

/** The lease side files of an identity whose seed names the request. */
export function sideFilesNaming(stateRoot: string, identity: string, requestId: string): string[] {
  const folder = identityStatePaths(stateRoot, identity).leases;
  let names: string[];
  try {
    names = readdirSync(folder).filter((name) => name.endsWith('.lock.run.json')).sort();
  } catch {
    return [];
  }
  const found: string[] = [];
  for (const name of names) {
    try {
      const side = JSON.parse(readFileSync(join(folder, name), 'utf8')) as { seed?: { requestId?: unknown } };
      if (side.seed?.requestId === requestId) found.push(join(folder, name));
    } catch {
      // An unreadable side file names no request this reader can see.
    }
  }
  return found;
}
