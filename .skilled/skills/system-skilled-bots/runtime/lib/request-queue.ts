// ───────────────────────────────────────────────────────────────────
// MODULE: Request Queue
// ───────────────────────────────────────────────────────────────────
//
// A file queue under the user-level state root, keyed by repository
// identity. Every state change of a request is one rename between sibling
// folders, so a request is in exactly one folder at a time and two consumers
// can never both claim it: only one rename out of the watched folder wins.
// An owner sidecar names the drain's pid and its start token, so a later
// process that reuses the pid never keeps an orphaned claim reading as live.
// The watched folder holds nothing but complete requests, because a launchd
// queue agent keeps running while anything sits in it: temp files are
// written in `tmp/`, and a refused or exhausted request leaves for
// `quarantine/` with a reason file, never back into the watched folder.
// All folders are siblings under one directory, so every rename stays on
// one filesystem. A seen-key marker, created exclusively, makes a re-sent
// event a duplicate instead of a second run; a crash after the marker and
// before the rename loses the event rather than running it twice. A prune
// removes the old markers only of sources that sign a timestamp, so a
// replayed event from a source that signs none still meets its marker.
//
// The `env` these functions take is read only to resolve identity and the
// state root. A library caller passes the job's environment from the
// installer's `jobEnv`, not its own shell's, so a request lands in the inbox
// the scheduled drain job watches.

import { randomBytes } from 'node:crypto';
import { readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { ownerAlive, processStartToken } from '../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js';

import { definitionPath, readDefinition } from './definition.js';
import { identityGuard } from './identity.js';
import { readRepoConfig } from './repo-config.js';
import { buildRequest, COMMIT_SOURCE, eventDigest, parseSeenMarker, seenMarkerText, validateRequest } from './request-record.js';
import { PROVIDER_UNAVAILABLE } from './run-record.js';
import { ensureIdentityState, identityStatePaths, isSafeSegment, userStateRoot } from './state-root.js';

import type { RepoConfig, Result } from './repo-config.js';
import type { QueuedRequest, RequestInput } from './request-record.js';
import type { IdentityStatePaths } from './state-root.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** A request is attempted at most this many times in total, then quarantined. */
export const RETRY_BOUND = 3;

/** The quarantine reason of a request that failed on every allowed attempt. */
export const RETRY_BOUND_REASON = 'retry-bound';

/** The wait before the first retry or deferral. */
export const RETRY_DELAY_BASE_MS = 30_000;

/** The longest wait between two tries. */
export const RETRY_DELAY_MAX_MS = 15 * 60_000;

/**
 * How long after it was enqueued a request may still wait on a busy bot,
 * longer than any run bound, so a bot held for ever cannot keep the drain
 * job starting for ever.
 */
export const WAIT_AGE_BOUND_MS = 6 * 60 * 60_000;

/** The quarantine reason of a request that waited past the age bound. */
export const WAIT_BOUND_REASON = 'wait-bound';

export { PROVIDER_UNAVAILABLE };

/**
 * The shortest wait a request gets after a provider outage. A provider that
 * refused for a rate limit or a quota rarely recovers within the busy-bot
 * delays, so a second try a minute later only burns another dispatch.
 */
export const PROVIDER_WAIT_MIN_MS = 10 * 60_000;

/** The quarantine reason of a file in the watched folder that is not a request. */
export const MALFORMED_REQUEST_REASON = 'malformed-request';

const FILE_MODE = 0o600;
const REASON_SUFFIX = '.reason.json';
const OWNER_SUFFIX = '.owner.json';

/**
 * How long a claimed request with no owner sidecar is given before it reads as
 * orphaned. A claim from before owners were recorded has no sidecar, so only
 * the age of its claimed file can say the drain that took it is gone.
 */
const CLAIM_GRACE_MS = 5 * 60_000;

type QueueFolders = IdentityStatePaths['requests'];

/** The outcome of an enqueue attempt, with the inbox path set only when the request was enqueued. */
export interface EnqueueResult {
  status: 'enqueued' | 'duplicate';
  requestId: string;
  /** The inbox path the request was renamed to; null for a duplicate. */
  path: string | null;
}

/** What a producer needs to find one repository's queue. */
export interface QueueContext {
  config: RepoConfig;
  identity: string;
  stateRoot: string;
}

/** The reason file written beside a quarantined request. */
export interface QuarantineReason {
  name: string;
  requestId: string | null;
  reason: string;
  detail: string | null;
  quarantinedAt: string;
}

/** The quarantined requests that share one reason. */
export interface QuarantineGroup {
  reason: string;
  count: number;
  /** Each request's id, or the entry's name without .json when its reason file names no id. Sorted. */
  requestIds: string[];
}

/** The group a reason file that does not read is counted under, so a torn file still shows as a lost event. */
export const UNREADABLE_REASON = 'reason-unreadable';

/**
 * The owner a claim records in its sidecar: the drain's pid and when it claimed
 * the request, plus the start token that tells it apart from a later process
 * that reuses the pid.
 */
interface ClaimOwner {
  pid: number;
  claimedAt: string;
  /** The drain's start time as `ps -o lstart=` prints it, which tells it apart from a later process that reuses its pid. Absent on a sidecar written before tokens were recorded. */
  startToken?: string;
}

// ───────────────────────────────────────────────────────────────────
// 2. HELPERS
// ───────────────────────────────────────────────────────────────────

let ownToken: string | null | undefined;

/** This process's start token, read once, because every claim it makes names the same one. */
function ownStartToken(): string | null {
  if (ownToken === undefined) ownToken = processStartToken(process.pid);
  return ownToken;
}

function errorCode(error: unknown): string {
  const code = (error as NodeJS.ErrnoException | null)?.code;
  return typeof code === 'string' ? code : 'unknown error';
}

/** Write a file into `tmp/` and rename it to its destination, so no reader ever sees a partial file. */
function writeThroughTmp(folders: QueueFolders, destination: string, data: unknown): void {
  const temp = join(folders.tmp, `${process.pid}-${randomBytes(6).toString('hex')}.json`);
  writeFileSync(temp, `${JSON.stringify(data, null, 2)}\n`, { flag: 'wx', mode: FILE_MODE });
  try {
    renameSync(temp, destination);
  } catch (error: unknown) {
    rmSync(temp, { force: true });
    throw error;
  }
}

/** Rename one queue entry, reporting a vanished source as a lost race rather than a crash. */
function move(from: string, to: string, lostReason: string): Result<string> {
  try {
    renameSync(from, to);
    return { ok: true, value: to };
  } catch (error: unknown) {
    const code = errorCode(error);
    if (code === 'ENOENT') return { ok: false, reason: lostReason };
    return { ok: false, reason: 'queue-move-failed', detail: code };
  }
}

/** The queue folders of one identity, created owner-only. */
export function queueFolders(stateRoot: string, identity: string): QueueFolders {
  return ensureIdentityState(stateRoot, identity).requests;
}

// ───────────────────────────────────────────────────────────────────
// 3. ENQUEUE
// ───────────────────────────────────────────────────────────────────

/**
 * Write one request into the watched folder: temp file first, then the
 * exclusive seen-key marker, then one rename. A marker that already exists
 * means the event was enqueued before, and nothing reaches the watched folder.
 *
 * @returns `enqueued` with the inbox path, or `duplicate` naming the request already sent.
 */
export function enqueueRequest(stateRoot: string, request: QueuedRequest): Result<EnqueueResult> {
  const valid = validateRequest(request);
  if (!valid.ok) return valid;
  const folders = queueFolders(stateRoot, request.target.identity);
  const temp = join(folders.tmp, `${request.id}.${process.pid}-${randomBytes(6).toString('hex')}.json`);
  try {
    writeFileSync(temp, `${JSON.stringify(request, null, 2)}\n`, { flag: 'wx', mode: FILE_MODE });
  } catch (error: unknown) {
    // A full disk or an unwritable tmp/ is a refusal like every later step, so no caller meets a raw throw.
    rmSync(temp, { force: true });
    return { ok: false, reason: 'enqueue-write-failed', detail: errorCode(error) };
  }
  try {
    writeFileSync(join(folders.seen, eventDigest(request.workflowId, request.idempotencyKey)), seenMarkerText(request), {
      flag: 'wx',
      mode: FILE_MODE,
    });
  } catch (error: unknown) {
    rmSync(temp, { force: true });
    if (errorCode(error) === 'EEXIST') return { ok: true, value: { status: 'duplicate', requestId: request.id, path: null } };
    return { ok: false, reason: 'seen-marker-failed', detail: errorCode(error) };
  }
  const destination = join(folders.inbox, `${request.id}.json`);
  try {
    renameSync(temp, destination);
  } catch (error: unknown) {
    // The marker stays, so this event is lost rather than ever run twice.
    rmSync(temp, { force: true });
    return { ok: false, reason: 'enqueue-rename-failed', detail: errorCode(error) };
  }
  return { ok: true, value: { status: 'enqueued', requestId: request.id, path: destination } };
}

/**
 * Resolve a checkout's queue: its config, its identity and its state root.
 * Identity is checked before anything else, so an unknown repository never
 * gets a state folder.
 *
 * @returns The context, or a config refusal or `identity-unknown`.
 */
export function queueContext(checkoutRoot: string, env: NodeJS.ProcessEnv = process.env): Result<QueueContext> {
  const config = readRepoConfig(checkoutRoot);
  if (!config.ok) return config;
  const identity = identityGuard(checkoutRoot, env);
  if (!identity.ok) return identity;
  return {
    ok: true,
    value: { config: config.value, identity: identity.value.identity, stateRoot: userStateRoot(config.value, env) },
  };
}

/**
 * Enqueue one request for a checkout: resolve identity first, then build and
 * enqueue. Refuses `identity-unknown` before any file is written.
 */
export function enqueueFromCheckout(
  checkoutRoot: string,
  input: Omit<RequestInput, 'target'>,
  env: NodeJS.ProcessEnv = process.env,
): Result<EnqueueResult> {
  const context = queueContext(checkoutRoot, env);
  if (!context.ok) return context;
  const request = buildRequest({ ...input, target: { identity: context.value.identity, path: checkoutRoot } });
  if (!request.ok) return request;
  return enqueueRequest(context.value.stateRoot, request.value);
}

/** The bots of a checkout whose definition declares a git-hook trigger. A definition that does not parse is skipped. */
export function commitTriggeredBots(checkoutRoot: string): string[] {
  let names: string[];
  try {
    names = readdirSync(join(checkoutRoot, 'bots'));
  } catch {
    return [];
  }
  return names
    .filter((name) => isSafeSegment(name))
    .filter((name) => {
      const definition = readDefinition(definitionPath(checkoutRoot, name));
      return definition.ok && definition.value.id === name && definition.value.trigger.kind === 'git-hook';
    })
    .sort();
}

/**
 * Enqueue one request per commit-triggered bot for one commit. A repository
 * that has not set `gitHookTrigger` gets nothing, and no identity is asked for.
 *
 * @returns One result per bot (empty when the repository has not opted in),
 *   or a refusal for a bad config or an unknown identity.
 */
export function enqueueCommit(
  checkoutRoot: string,
  commitSha: string,
  env: NodeJS.ProcessEnv = process.env,
): Result<Array<{ botId: string; result: Result<EnqueueResult> }>> {
  const config = readRepoConfig(checkoutRoot);
  if (!config.ok) return config;
  if (!config.value.gitHookTrigger) return { ok: true, value: [] };
  const bots = commitTriggeredBots(checkoutRoot);
  if (bots.length === 0) return { ok: true, value: [] };
  const context = queueContext(checkoutRoot, env);
  if (!context.ok) return context;
  const { identity, stateRoot } = context.value;
  return {
    ok: true,
    value: bots.map((botId) => {
      const request = buildRequest({
        kind: 'run',
        workflowId: botId,
        source: COMMIT_SOURCE,
        eventId: commitSha,
        origin: `commit ${commitSha}`,
        target: { identity, path: checkoutRoot },
      });
      return { botId, result: request.ok ? enqueueRequest(stateRoot, request.value) : request };
    }),
  };
}

// ───────────────────────────────────────────────────────────────────
// 4. SEEN MARKER PRUNE
// ───────────────────────────────────────────────────────────────────

/** What one prune of the seen markers removed and kept. */
export interface SeenPruneReport {
  /** The marker file names removed, sorted. */
  removed: string[];
  /** How many markers stayed. */
  kept: number;
}

/** One day, in milliseconds. */
const DAY_MS = 86_400_000;

/**
 * Remove the seen markers of sources that sign a timestamp once they are older
 * than the retention age. A source that signs no timestamp keeps every marker,
 * because its marker is its only replay defence. A marker that does not read,
 * or reads in the older one-line form, is kept.
 *
 * @param folders - One identity's queue folders.
 * @param options - The sources that sign a timestamp, the retention age in whole days and the clock.
 * @returns What was removed and kept, or `seen-prune-age-invalid` for an age that is not a positive whole number.
 */
export function pruneSeenMarkers(
  folders: QueueFolders,
  options: { sources: readonly string[]; maxAgeDays: number; now?: Date },
): Result<SeenPruneReport> {
  if (!Number.isInteger(options.maxAgeDays) || options.maxAgeDays <= 0) {
    return { ok: false, reason: 'seen-prune-age-invalid' };
  }
  const now = options.now ?? new Date();
  const cutoff = now.getTime() - options.maxAgeDays * DAY_MS;
  const removed: string[] = [];
  let kept = 0;
  for (const name of listFolder(folders.seen)) {
    let text: string;
    try {
      text = readFileSync(join(folders.seen, name), 'utf8');
    } catch {
      kept += 1;
      continue;
    }
    const marker = parseSeenMarker(text);
    const prunable =
      marker !== null &&
      marker.source !== null &&
      options.sources.includes(marker.source) &&
      marker.seenAt !== null &&
      Date.parse(marker.seenAt) < cutoff;
    if (!prunable) {
      kept += 1;
      continue;
    }
    rmSync(join(folders.seen, name), { force: true });
    removed.push(name);
  }
  return { ok: true, value: { removed, kept } };
}

/**
 * The finished requests a done folder holds past its newest `keep`, so a
 * retention pass can remove them. The order is each request's `enqueuedAt`,
 * oldest first, with the file name as the tie break, because a request id is
 * a hash and file names carry no order of their own. A file that cannot be
 * read or parsed is never listed, since deleting data that did not read is
 * unsafe, and a `keep` that is not a positive whole number lists nothing
 * instead of every file. Nothing is deleted here.
 *
 * @param folders - One identity's queue folders.
 * @param keep - How many of the newest done files to keep.
 * @returns The file names to remove, oldest first.
 */
export function doneRequestsPastBound(folders: QueueFolders, keep: number): string[] {
  if (!Number.isInteger(keep) || keep <= 0) return [];
  const names = listFolder(folders.done);
  // A folder at or under its bound lists nothing whatever its files hold, so it is not read.
  if (names.length <= keep) return [];
  const stamped: Array<{ name: string; at: string }> = [];
  for (const name of names) {
    let at: string;
    try {
      const parsed: unknown = JSON.parse(readFileSync(join(folders.done, name), 'utf8'));
      if (typeof parsed !== 'object' || parsed === null) continue;
      const raw = parsed as { enqueuedAt?: unknown };
      if (typeof raw.enqueuedAt !== 'string' || Number.isNaN(Date.parse(raw.enqueuedAt))) continue;
      at = new Date(raw.enqueuedAt).toISOString();
    } catch {
      continue;
    }
    stamped.push({ name, at });
  }
  stamped.sort((left, right) => (left.at === right.at ? (left.name < right.name ? -1 : left.name > right.name ? 1 : 0) : left.at < right.at ? -1 : 1));
  return stamped.slice(0, Math.max(0, stamped.length - keep)).map((entry) => entry.name);
}

// ───────────────────────────────────────────────────────────────────
// 5. CLAIM, FINISH, RETRY & QUARANTINE
// ───────────────────────────────────────────────────────────────────

function listFolder(folder: string): string[] {
  try {
    return readdirSync(folder).sort();
  } catch (error: unknown) {
    if (errorCode(error) === 'ENOENT') return [];
    throw error;
  }
}

/** Every entry in the watched folder, sorted. Any entry counts, because any entry keeps a queue agent alive. */
export function listInbox(folders: QueueFolders): string[] {
  return listFolder(folders.inbox);
}

/** The few fields of a queued request the drain orders and holds by, read without validating the whole request. */
interface RequestPeek {
  at: string;
  conversationId: string | null;
  idempotencyKey: string | null;
}

function peekRequest(path: string): RequestPeek {
  const peek: RequestPeek = { at: '', conversationId: null, idempotencyKey: null };
  try {
    const parsed: unknown = JSON.parse(readFileSync(path, 'utf8'));
    if (typeof parsed !== 'object' || parsed === null) return peek;
    const raw = parsed as { enqueuedAt?: unknown; conversationId?: unknown; idempotencyKey?: unknown };
    if (typeof raw.enqueuedAt === 'string' && !Number.isNaN(Date.parse(raw.enqueuedAt))) peek.at = new Date(raw.enqueuedAt).toISOString();
    if (typeof raw.conversationId === 'string' && raw.conversationId !== '') peek.conversationId = raw.conversationId;
    if (typeof raw.idempotencyKey === 'string') peek.idempotencyKey = raw.idempotencyKey;
  } catch {
    // A request that cannot be read sorts by its name alone and belongs to no conversation.
  }
  return peek;
}

/** The conversation a queued request in one queue folder belongs to, or null for none or for a file that cannot be read. */
export function requestConversation(folder: string, name: string): string | null {
  return peekRequest(join(folder, name)).conversationId;
}

/**
 * Every entry in the watched folder in the order its requests were queued:
 * by `enqueuedAt`, then by name. A request id is a hash, so name order alone
 * would run two quick lines of one chat in either order, and the earlier line
 * could then be answered after the later one. Requests of one conversation
 * that share a millisecond are put in the order `positionOf` gives, the place
 * of each one's message in the conversation file, so a burst queued in one
 * loop still runs in send order. An entry that does not parse keeps its place
 * by name, so the drain still meets it and quarantines it.
 */
export function listInboxInSendOrder(folders: QueueFolders, positionOf?: (conversationId: string, idempotencyKey: string) => number): string[] {
  const stamped = listInbox(folders).map((name) => ({ name, ...peekRequest(join(folders.inbox, name)) }));
  stamped.sort((left, right) => (left.at === right.at ? (left.name < right.name ? -1 : left.name > right.name ? 1 : 0) : left.at < right.at ? -1 : 1));
  if (positionOf !== undefined) {
    // Within one millisecond, each conversation's entries keep the slots they hold and are dealt into them in file order.
    let start = 0;
    while (start < stamped.length) {
      let end = start;
      while (end < stamped.length && stamped[end].at === stamped[start].at) end += 1;
      const byConversation = new Map<string, number[]>();
      for (let index = start; index < end; index += 1) {
        const entry = stamped[index];
        if (entry.conversationId === null || entry.idempotencyKey === null) continue;
        byConversation.set(entry.conversationId, [...(byConversation.get(entry.conversationId) ?? []), index]);
      }
      for (const [conversationId, slots] of byConversation) {
        if (slots.length < 2) continue;
        const ordered = slots
          .map((slot) => stamped[slot])
          .sort((left, right) => positionOf(conversationId, left.idempotencyKey as string) - positionOf(conversationId, right.idempotencyKey as string));
        slots.forEach((slot, index) => {
          stamped[slot] = ordered[index];
        });
      }
      start = end;
    }
  }
  return stamped.map((entry) => entry.name);
}

/** Every entry in the claimed folder: requests a drain took and has not finished. */
export function listClaimed(folders: QueueFolders): string[] {
  return listFolder(folders.claimed).filter((name) => !name.endsWith(OWNER_SUFFIX));
}

/** The owner sidecar of one claimed request. */
function ownerFile(folders: QueueFolders, name: string): string {
  return join(folders.claimed, `${name}${OWNER_SUFFIX}`);
}

/** The pid and start token a sidecar names, or null when the file is missing or names no pid. */
function readOwner(path: string): { pid: number; startToken: string | null } | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(path, 'utf8'));
  } catch {
    return null;
  }
  const owner = parsed as { pid?: unknown; startToken?: unknown } | null;
  const pid = owner?.pid;
  if (typeof pid !== 'number' || !Number.isInteger(pid) || pid <= 0) return null;
  const startToken = owner?.startToken;
  return { pid, startToken: typeof startToken === 'string' && startToken !== '' ? startToken : null };
}

/**
 * Write the owner sidecar of a claim. A sidecar already there belongs to a
 * claim in flight, unless its drain died before the rename, which leaves the
 * request in the watched folder and the sidecar stale.
 */
function writeOwner(folders: QueueFolders, name: string): Result<string> {
  const path = ownerFile(folders, name);
  const token = ownStartToken();
  const owner: ClaimOwner = { pid: process.pid, claimedAt: new Date().toISOString(), ...(token !== null ? { startToken: token } : {}) };
  const text = `${JSON.stringify(owner, null, 2)}\n`;
  for (let attempt = 0; attempt < 2; attempt += 1) {
    try {
      writeFileSync(path, text, { flag: 'wx', mode: FILE_MODE });
      return { ok: true, value: path };
    } catch (error: unknown) {
      if (errorCode(error) !== 'EEXIST') return { ok: false, reason: 'claim-owner-failed', detail: errorCode(error) };
      const holder = readOwner(path);
      if (holder !== null && ownerAlive(holder.pid, holder.startToken)) return { ok: false, reason: 'claim-lost' };
      rmSync(path, { force: true });
    }
  }
  return { ok: false, reason: 'claim-lost' };
}

/** Remove the owner sidecar of a claim that has left the claimed folder. */
function removeOwner(folders: QueueFolders, name: string): void {
  rmSync(ownerFile(folders, name), { force: true });
}

/**
 * Claim one entry by renaming it out of the watched folder before anything reads it.
 * The claim writes an owner sidecar first, so a later pass can tell a live claim from one a dead drain left behind.
 * The sidecar leaves with the request, so a claimed entry with no owner is a claim from before owners were recorded.
 *
 * @returns The claimed path, or `claim-lost` when another consumer renamed it first.
 */
export function claimRequest(folders: QueueFolders, name: string): Result<string> {
  const owner = writeOwner(folders, name);
  if (!owner.ok) return owner;
  const claimed = move(join(folders.inbox, name), join(folders.claimed, name), 'claim-lost');
  if (!claimed.ok) rmSync(owner.value, { force: true });
  return claimed;
}

/** When the owner sidecar of a claim says it was claimed, or null when there is none to read. */
export function claimOwnerTime(folders: QueueFolders, name: string): string | null {
  try {
    const owner = JSON.parse(readFileSync(ownerFile(folders, name), 'utf8')) as { claimedAt?: unknown };
    return typeof owner.claimedAt === 'string' ? owner.claimedAt : null;
  } catch {
    return null;
  }
}

/**
 * Why a claimed request has no live owner, or null when its drain is still
 * running. A claim whose owner pid is gone, or now belongs to a process that
 * started at another time than the sidecar records, has no live owner. A claim
 * from before owners were recorded has no sidecar, so only the age of its
 * claimed file can say the drain that took it is gone.
 */
export function orphanedClaimDetail(folders: QueueFolders, name: string, now: Date = new Date()): string | null {
  const owner = readOwner(ownerFile(folders, name));
  if (owner !== null) return ownerAlive(owner.pid, owner.startToken) ? null : `pid ${owner.pid}`;
  let claimedAt: number;
  try {
    claimedAt = statSync(join(folders.claimed, name)).mtimeMs;
  } catch {
    return null;
  }
  return now.getTime() - claimedAt > CLAIM_GRACE_MS ? 'no owner' : null;
}

/** Read and validate a claimed entry. Nothing here dispatches it. */
export function readClaimed(folders: QueueFolders, name: string): Result<QueuedRequest> {
  let text: string;
  try {
    text = readFileSync(join(folders.claimed, name), 'utf8');
  } catch (error: unknown) {
    return { ok: false, reason: 'request-unreadable', detail: errorCode(error) };
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return { ok: false, reason: 'request-invalid', detail: 'not valid JSON' };
  }
  const valid = validateRequest(parsed);
  if (!valid.ok) return valid;
  if (name !== `${valid.value.id}.json`) return { ok: false, reason: 'request-name-mismatch' };
  return valid;
}

/**
 * Move a claimed request that ran to `done/`, and drop any quarantine copy it
 * was queued again from. A requeued request is written to the watched folder
 * while its quarantined file stays, so a copy left there after the run
 * finishes reads as a request still waiting to be sent once retention prunes
 * the done file.
 */
export function finishRequest(folders: QueueFolders, name: string): Result<string> {
  const moved = move(join(folders.claimed, name), join(folders.done, name), 'request-vanished');
  if (moved.ok) {
    removeOwner(folders, name);
    rmSync(join(folders.quarantine, name), { force: true });
    rmSync(reasonFile(folders, name), { force: true });
  }
  return moved;
}

/** Put a claimed request back unchanged, for a pass that stops before running it. */
export function releaseClaim(folders: QueueFolders, name: string): Result<string> {
  const moved = move(join(folders.claimed, name), join(folders.inbox, name), 'request-vanished');
  if (moved.ok) removeOwner(folders, name);
  return moved;
}

/**
 * The wait before one retry or deferral, doubling with each one already
 * counted and never longer than the cap.
 */
export function retryDelayMs(count: number): number {
  return Math.min(RETRY_DELAY_BASE_MS * 2 ** count, RETRY_DELAY_MAX_MS);
}

/**
 * Whether one inbox entry names a not-before time that has not come, read
 * before any claim so a request that waits stays where it is. Any read or
 * parse failure, or any other shape, reads as false, so the claim path
 * handles the entry as it does today.
 */
export function notDueYet(folders: QueueFolders, name: string, now: Date): boolean {
  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(join(folders.inbox, name), 'utf8'));
  } catch {
    return false;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return false;
  const notBefore = (parsed as { notBefore?: unknown }).notBefore;
  return typeof notBefore === 'string' && Date.parse(notBefore) > now.getTime();
}

/** Whether a request has waited past the age bound, so only quarantine can end its wait. */
export function waitedPastBound(request: Pick<QueuedRequest, 'enqueuedAt'>, now: Date): boolean {
  return now.getTime() - Date.parse(request.enqueuedAt) > WAIT_AGE_BOUND_MS;
}

/**
 * Return a failed request to the watched folder with one more attempt
 * counted, unless the caller counts it elsewhere, and a not-before time a
 * growing delay away. The new version
 * replaces the claimed file through `tmp/`, then one rename puts it back,
 * so it is never in two folders at once.
 */
export function retryRequest(folders: QueueFolders, name: string, request: QueuedRequest, now: Date = new Date(), countAttempt = true): Result<string> {
  const claimed = join(folders.claimed, name);
  const attempts = countAttempt ? request.attempts + 1 : request.attempts;
  try {
    writeThroughTmp(folders, claimed, { ...request, attempts, notBefore: new Date(now.getTime() + retryDelayMs(request.attempts)).toISOString() } satisfies QueuedRequest);
  } catch (error: unknown) {
    return { ok: false, reason: 'queue-move-failed', detail: errorCode(error) };
  }
  const moved = move(claimed, join(folders.inbox, name), 'request-vanished');
  if (moved.ok) removeOwner(folders, name);
  return moved;
}

/**
 * Return a request whose bot was busy, or whose provider was down, to the
 * watched folder with a not-before time and no attempt counted. The request
 * writes one deferral, so each later wait is longer, and the cause it waits on,
 * so a reader can say why. A provider wait is never shorter than its floor.
 */
export function deferRequest(folders: QueueFolders, name: string, request: QueuedRequest, now: Date = new Date(), wait: { cause?: string; minDelayMs?: number } = {}): Result<string> {
  const claimed = join(folders.claimed, name);
  const delay = Math.max(retryDelayMs(request.deferrals ?? 0), wait.minDelayMs ?? 0);
  try {
    writeThroughTmp(folders, claimed, {
      ...request,
      deferrals: (request.deferrals ?? 0) + 1,
      notBefore: new Date(now.getTime() + delay).toISOString(),
      ...(wait.cause !== undefined ? { waitCause: wait.cause } : {}),
    } satisfies QueuedRequest);
  } catch (error: unknown) {
    return { ok: false, reason: 'queue-move-failed', detail: errorCode(error) };
  }
  const moved = move(claimed, join(folders.inbox, name), 'request-vanished');
  if (moved.ok) removeOwner(folders, name);
  return moved;
}

/** The reason file of a quarantined entry. */
export function reasonFile(folders: QueueFolders, name: string): string {
  return join(folders.quarantine, `${name}${REASON_SUFFIX}`);
}

/**
 * Move a claimed entry to `quarantine/`, its reason file first. The reason
 * names a cause and a refusal detail, never a secret value.
 */
export function quarantineRequest(
  folders: QueueFolders,
  name: string,
  requestId: string | null,
  reason: string,
  detail: string | null,
  now: Date = new Date(),
): Result<string> {
  const record: QuarantineReason = { name, requestId, reason, detail, quarantinedAt: now.toISOString() };
  try {
    writeThroughTmp(folders, reasonFile(folders, name), record);
  } catch (error: unknown) {
    return { ok: false, reason: 'queue-move-failed', detail: errorCode(error) };
  }
  const moved = move(join(folders.claimed, name), join(folders.quarantine, name), 'request-vanished');
  if (moved.ok) removeOwner(folders, name);
  return moved;
}

/** Whether one more failure of a request has reached the retry bound. */
export function atRetryBound(request: Pick<QueuedRequest, 'attempts'>): boolean {
  return request.attempts + 1 >= RETRY_BOUND;
}

/**
 * Whether a request sits in `quarantine/`, so a producer can tell a request
 * that never ran from one still waiting its turn. Only the request file
 * counts, never a reason file beside it.
 */
export function requestQuarantined(folders: QueueFolders, requestId: string): boolean {
  return listFolder(folders.quarantine).includes(`${requestId}.json`);
}

/**
 * Whether a quarantined request is one a producer should queue again: it sits
 * in `quarantine/` and no copy of it waits, is claimed or has finished. A
 * quarantined file survives until the copy queued from it finishes, so the
 * folder alone cannot say whether a replacement was already sent. A request
 * whose id is in one of the live folders has been sent again or has run, so a
 * second send would run it twice.
 */
export function requestAwaitingRequeue(folders: QueueFolders, requestId: string): boolean {
  if (!requestQuarantined(folders, requestId)) return false;
  const name = `${requestId}.json`;
  const live = listFolder(folders.inbox).includes(name) || listFolder(folders.claimed).includes(name) || listFolder(folders.done).includes(name);
  return !live;
}

/**
 * Remove the seen marker one request's workflow and idempotency key wrote, so
 * a request queued a second time under the same key is not refused as a
 * duplicate. A marker that is already gone is not an error.
 */
export function forgetSeenMarker(folders: QueueFolders, workflowId: string, idempotencyKey: string): void {
  rmSync(join(folders.seen, eventDigest(workflowId, idempotencyKey)), { force: true });
}

/** Read every reason file in quarantine, for a status reader or a test. */
export function readQuarantineReasons(folders: QueueFolders): QuarantineReason[] {
  return listFolder(folders.quarantine)
    .filter((name) => name.endsWith(REASON_SUFFIX))
    .map((name) => JSON.parse(readFileSync(join(folders.quarantine, name), 'utf8')) as QuarantineReason);
}

/** The quarantined requests grouped by reason, sorted by reason. A pure read that creates no folder. */
export function quarantineByReason(folders: QueueFolders): QuarantineGroup[] {
  const groups = new Map<string, string[]>();
  const quarantineFiles = listFolder(folders.quarantine);
  const quarantineFileNames = new Set(quarantineFiles);
  // A quarantined file outlives the copy queued again from it until that copy finishes, so a request whose
  // name is in a live folder is already being handled there and is not listed as quarantined as well.
  const live = new Set([...listFolder(folders.inbox), ...listFolder(folders.claimed), ...listFolder(folders.done)]);
  for (const name of quarantineFiles.filter((entry) => entry.endsWith(REASON_SUFFIX))) {
    const requestName = name.slice(0, -REASON_SUFFIX.length);
    if (!quarantineFileNames.has(requestName)) continue;
    if (live.has(requestName)) continue;
    const fallbackId = requestName.replace(/\.json$/, '');
    let parsed: unknown;
    try {
      parsed = JSON.parse(readFileSync(join(folders.quarantine, name), 'utf8'));
    } catch {
      parsed = null;
    }
    const record = parsed as { reason?: unknown; requestId?: unknown } | null;
    const reason = typeof record?.reason === 'string' && record.reason !== '' ? record.reason : UNREADABLE_REASON;
    const requestId = typeof record?.requestId === 'string' && record.requestId !== '' ? record.requestId : fallbackId;
    const ids = groups.get(reason);
    if (ids === undefined) groups.set(reason, [requestId]);
    else ids.push(requestId);
  }
  return [...groups.entries()]
    .sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0))
    .map(([reason, requestIds]) => ({ reason, count: requestIds.length, requestIds: requestIds.sort() }));
}

/** The queue folders of one identity, without creating them. */
export function queuePaths(stateRoot: string, identity: string): QueueFolders {
  return identityStatePaths(stateRoot, identity).requests;
}
