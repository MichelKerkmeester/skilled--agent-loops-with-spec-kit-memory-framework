// ───────────────────────────────────────────────────────────────────
// MODULE: State Layout (user-level state root and in-tree run root)
// ───────────────────────────────────────────────────────────────────
//
// Bots keep state in exactly two places. Everything a run must not be able
// to write (requests, leases, switches, needs-you items, run records,
// install records, the index and the registered roots) lives under a
// user-level state root outside every checkout: a switch the run can write
// is no switch. Dispatch receipts live there too, one folder per run,
// because a receipt records the command line, and for a kind that takes its
// prompt on argv that is the whole prompt. Only run evidence a child may
// read without harm (ledgers, logs, transcripts) lives in the Skilled tree,
// under its gitignored .state folder, so it sits next to the code that
// produced it without ever reaching git status.
// Every caller takes its paths from here, so no caller joins a state path
// by hand.

import { randomBytes } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, renameSync, rmSync, unlinkSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, isAbsolute, join, resolve } from 'node:path';

import { writeStateAtomic } from '../../../system-deep-loop/runtime/lib/deep-loop/atomic-state.js';
import { ALL_ACTION_KINDS } from './action-kind.js';
import { identityKey } from './identity.js';

import type { ActionKind } from './action-kind.js';
import type { RepoConfig, Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The folder name used under both roots. */
export const TOOL_FOLDER = 'system-skilled-bots';

/** Where run folders live, relative to the Skilled tree. */
export const RUN_ROOT_RELATIVE = join('.skilled', 'skills', '.state', TOOL_FOLDER);

/**
 * The state root an installed job carries in its own environment. It outranks
 * the checkout's `bots/config.json`, which a run with checkout write access
 * could edit to point every switch, hold and lease lookup somewhere empty.
 */
export const PINNED_STATE_ROOT_ENV = 'SKILLED_BOTS_STATE_ROOT';

/** Owner-only, the same rule the env-secret guard applies to its state. */
export const STATE_DIR_MODE = 0o700;

/** Owner-only, the mode every channel and roster file is written with. */
export const STATE_FILE_MODE = 0o600;

const GIT_TIMEOUT_MS = 10_000;

/** Request queue folders; only inbox/ is watched. */
export const REQUEST_FOLDERS = ['inbox', 'tmp', 'claimed', 'done', 'quarantine', 'seen'] as const;

/** One request queue folder name. */
export type RequestFolder = (typeof REQUEST_FOLDERS)[number];

/** The user-level folders of one repository identity. */
export interface IdentityStatePaths {
  base: string;
  requests: { root: string } & Record<RequestFolder, string>;
  leases: string;
  switches: string;
  needsYou: string;
  records: string;
  installs: string;
  /** Dispatch receipts, one folder per run. */
  receipts: string;
  /** Per-bot routine state files, made by their writer on first write. */
  routines: string;
  /** Per-bot memory files, made owner-only by the first append and never by a read. */
  memory: string;
  /** The vault's index, lock and value files, owner-only so no other OS user reads a stored value. */
  secrets: string;
  /** Skill drafts awaiting review, one folder per run id, made owner-only by their writer and never by a read. */
  proposals: string;
  /** One append-only conversation file per conversation, owner-only because each holds a person's words. */
  conversations: string;
}

/** Entries shared across identities, beside the identity folders. */
export interface SharedStatePaths {
  index: string;
  registeredRoots: string;
  /** The durable authority record the append gateway admits bot result events by. */
  authority: string;
}

/** The registered-roots file: every checkout path seen for each identity, and the identities retired from status. */
interface RegisteredRootsFile {
  roots: Record<string, string[]>;
  retired?: Record<string, RetiredIdentity>;
}

/** An identity `bots status --unregister` retired. Its rows are hidden; nothing of it is deleted. */
export interface RetiredIdentity {
  identity: string;
  retiredAt: string;
}

const SAFE_SEGMENT = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;

// ───────────────────────────────────────────────────────────────────
// 2. USER-LEVEL STATE ROOT
// ───────────────────────────────────────────────────────────────────

/**
 * Resolve the user-level state root.
 *
 * @param config - The repository config; its `stateRoot` replaces the default.
 * @param env - The environment read for the pinned root, XDG_STATE_HOME and HOME.
 * @returns The root an installed job pinned, else the config's override, else
 *   `${XDG_STATE_HOME:-$HOME/.local/state}/system-skilled-bots`.
 */
export function userStateRoot(config: Pick<RepoConfig, 'stateRoot'>, env: NodeJS.ProcessEnv = process.env): string {
  const pinned = env[PINNED_STATE_ROOT_ENV]?.trim();
  if (pinned && isAbsolute(pinned)) return resolve(pinned);
  if (config.stateRoot !== null) return resolve(config.stateRoot);
  const xdg = env.XDG_STATE_HOME?.trim();
  const base = xdg ? xdg : join(env.HOME?.trim() || homedir(), '.local', 'state');
  return resolve(base, TOOL_FOLDER);
}

/**
 * Name every user-level folder of one identity. Creates nothing.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 */
export function identityStatePaths(stateRoot: string, identity: string): IdentityStatePaths {
  const base = join(stateRoot, identityKey(identity));
  const requestsRoot = join(base, 'requests');
  const requests = { root: requestsRoot } as IdentityStatePaths['requests'];
  for (const folder of REQUEST_FOLDERS) requests[folder] = join(requestsRoot, folder);
  return {
    base,
    requests,
    leases: join(base, 'leases'),
    switches: join(base, 'switches'),
    needsYou: join(base, 'needs-you'),
    records: join(base, 'records'),
    installs: join(base, 'installs'),
    receipts: join(base, 'receipts'),
    routines: join(base, 'routines'),
    memory: join(base, 'memory'),
    secrets: join(base, 'secrets'),
    proposals: join(base, 'proposals'),
    conversations: join(base, 'conversations'),
  };
}

/** Name the entries shared by every identity. Creates nothing. */
export function sharedStatePaths(stateRoot: string): SharedStatePaths {
  return {
    index: join(stateRoot, 'index'),
    registeredRoots: join(stateRoot, 'registered-roots'),
    authority: join(stateRoot, 'authority'),
  };
}

/** The memory file every bot of every identity reads, beside the identity folders. Creates nothing. */
export function sharedMemoryFile(stateRoot: string): string {
  return join(stateRoot, 'memory', 'shared.md');
}

/**
 * Create every user-level folder of one identity, owner-only.
 *
 * @returns The same paths identityStatePaths names.
 */
export function ensureIdentityState(stateRoot: string, identity: string): IdentityStatePaths {
  const paths = identityStatePaths(stateRoot, identity);
  mkdirSync(stateRoot, { recursive: true, mode: STATE_DIR_MODE });
  mkdirSync(sharedStatePaths(stateRoot).index, { recursive: true, mode: STATE_DIR_MODE });
  const folders = [
    ...REQUEST_FOLDERS.map((folder) => paths.requests[folder]),
    paths.leases,
    paths.switches,
    paths.needsYou,
    paths.records,
    paths.installs,
    paths.receipts,
    paths.secrets,
    paths.conversations,
  ];
  for (const folder of folders) mkdirSync(folder, { recursive: true, mode: STATE_DIR_MODE });
  return paths;
}

/**
 * Create a memory folder owner-only, with the state root above it. A memory file is made by
 * its first append, never by a read, so only the writer calls this.
 */
export function ensureMemoryFolder(folder: string): void {
  mkdirSync(folder, { recursive: true, mode: STATE_DIR_MODE });
}

/**
 * The folder that holds one identity's channel config, links, approval index,
 * send queue and seen records. Creates nothing.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 */
export function channelFolder(stateRoot: string, identity: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'channels');
}

/**
 * The roster of who may answer from a chat. It sits beside the identity
 * folders and outside the channel folder, because the roster gates every
 * answer surface. Creates nothing.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 */
export function operatorsFile(stateRoot: string, identity: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'operators.json');
}

/**
 * The setup record of one identity: what setup did per scope, holding secret
 * names and never a value. Creates nothing.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 */
export function setupFile(stateRoot: string, identity: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'setup.json');
}

/**
 * The lock a setup record write holds, beside the record. Creates nothing.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 */
export function setupLockFile(stateRoot: string, identity: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'setup.lock');
}

/**
 * Create the channel folder with its queue and seen folders owner-only.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @returns The channel folder path.
 */
export function ensureChannelState(stateRoot: string, identity: string): string {
  const channels = channelFolder(stateRoot, identity);
  mkdirSync(stateRoot, { recursive: true, mode: STATE_DIR_MODE });
  mkdirSync(channels, { recursive: true, mode: STATE_DIR_MODE });
  mkdirSync(join(channels, 'queue'), { recursive: true, mode: STATE_DIR_MODE });
  mkdirSync(join(channels, 'seen'), { recursive: true, mode: STATE_DIR_MODE });
  return channels;
}

/**
 * Write one JSON state file by temp file and rename, owner-only. The mode is
 * set on the temp file before the rename, so the file is never visible with a
 * wider mode, and it is set on every write because a file that already exists
 * keeps its old mode across a plain write.
 *
 * @param path - The state file to write.
 * @param data - The value serialized as JSON.
 */
export function writeStateFile(path: string, data: unknown): void {
  mkdirSync(dirname(path), { recursive: true, mode: STATE_DIR_MODE });
  const temp = `${path}.${process.pid}.${randomBytes(6).toString('hex')}.tmp`;
  try {
    writeFileSync(temp, `${JSON.stringify(data, null, 2)}\n`, { mode: STATE_FILE_MODE });
    chmodSync(temp, STATE_FILE_MODE);
    renameSync(temp, path);
  } catch (error) {
    rmSync(temp, { force: true });
    throw error;
  }
}

/** Reject an id that could escape its folder or hide as a dot file. */
export function isSafeSegment(value: string): boolean {
  return SAFE_SEGMENT.test(value) && !value.includes('..');
}

function segmentOrThrow(kind: string, value: string): string {
  if (!isSafeSegment(value)) throw new Error(`${kind}-invalid`);
  return value;
}

/** The record file of one run. Throws `run-id-invalid` on an unsafe id. */
export function recordFile(stateRoot: string, identity: string, runId: string): string {
  return join(identityStatePaths(stateRoot, identity).records, `${segmentOrThrow('run-id', runId)}.json`);
}

/** The needs-you item file. Throws `item-id-invalid` on an unsafe id. */
export function needsYouFile(stateRoot: string, identity: string, itemId: string): string {
  return join(identityStatePaths(stateRoot, identity).needsYou, `${segmentOrThrow('item-id', itemId)}.json`);
}

/**
 * The dispatch receipt folder of one run, under the user-level state root and
 * never in the run folder. Creates nothing. Throws `run-id-invalid` on an unsafe id.
 */
export function receiptFolder(stateRoot: string, identity: string, runId: string): string {
  return join(identityStatePaths(stateRoot, identity).receipts, segmentOrThrow('run-id', runId));
}

/**
 * The folder of delivery claim files of one identity. A send is claimed by
 * creating its file exclusively, so two passes over one run can never both
 * send. Kept apart from the identity folders ensureIdentityState makes, so
 * only an identity that has delivered anything grows one. Creates nothing.
 */
export function deliveryClaimFolder(stateRoot: string, identity: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'deliveries');
}

/**
 * The hashes of the definition and the repository config an operator last
 * approved for one bot's unattended runs. Throws `bot-id-invalid` on an unsafe id.
 */
export function approvalFile(stateRoot: string, identity: string, botId: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'approvals', `${segmentOrThrow('bot-id', botId)}.json`);
}

/**
 * The sha256 digest an operator approved for one workflow file, beside the
 * definition approvals. The drain follows a workflow's chain only while the
 * file still hashes to it. Throws `workflow-id-invalid` on an unsafe id.
 */
export function workflowApprovalFile(stateRoot: string, identity: string, workflowId: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'approvals', 'workflows', `${segmentOrThrow('workflow-id', workflowId)}.json`);
}

/**
 * Read the sha256 digest an operator approved for one workflow file.
 *
 * @returns The digest, `sha256:` and 64 hex characters, or null when none was
 *   approved or the file is unsafe, unreadable, damaged or about another workflow,
 *   so a doubtful approval approves nothing.
 */
export function readWorkflowApproval(stateRoot: string, identity: string, workflowId: string): string | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(workflowApprovalFile(stateRoot, identity, workflowId), 'utf8'));
  } catch {
    return null;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return null;
  const record = parsed as Record<string, unknown>;
  if (record.schemaVersion !== 1 || record.workflowId !== workflowId) return null;
  const digest = record.digest;
  return typeof digest === 'string' && /^sha256:[0-9a-f]{64}$/.test(digest) ? digest : null;
}

/** The longest standing grant, in hours. Every grant ends within this many hours of when it was given. */
export const GRANT_MAX_HOURS = 24;

/** One standing grant: one bot and one action kind, approved until it ends. */
export interface StandingGrant {
  schemaVersion: 1;
  grantId: string;
  botId: string;
  kind: ActionKind;
  grantedBy: string;
  grantedAt: string;
  expiresAt: string;
}

/** The folder that holds one identity's standing grants. */
export function grantsFolder(stateRoot: string, identity: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'grants');
}

/**
 * The id of the one grant a bot holds for one action kind, so a new grant for
 * the same pair replaces the old one. Throws `bot-id-invalid` on an unsafe id.
 */
export function grantIdFor(botId: string, kind: ActionKind): string {
  return `${segmentOrThrow('bot-id', botId)}.${kind}`;
}

/** The file of one standing grant. Throws `grant-id-invalid` on an unsafe id. */
export function grantFile(stateRoot: string, identity: string, grantId: string): string {
  return join(grantsFolder(stateRoot, identity), `${segmentOrThrow('grant-id', grantId)}.json`);
}

/**
 * Write a standing grant for one bot and one action kind. Every grant ends, so
 * the hours must be a whole number from 1 to `GRANT_MAX_HOURS`.
 *
 * @returns The grant written. `grant-expiry-required` when the hours are
 *   missing, below 1 or not a whole number, `grant-expiry-over-cap` when they
 *   pass `GRANT_MAX_HOURS`, `grant-kind-too-wide` for the kind `other`,
 *   `bot-id-invalid` on an unsafe bot id and `grant-unwritten` when the file
 *   could not be written. A refusal writes nothing.
 */
export function writeStandingGrant(
  stateRoot: string,
  identity: string,
  input: { botId: string; kind: ActionKind; grantedBy: string; hours: number | null | undefined; now?: Date },
): Result<StandingGrant> {
  const hours = input.hours;
  if (hours === null || hours === undefined || !Number.isInteger(hours) || hours < 1) {
    return { ok: false, reason: 'grant-expiry-required' };
  }
  if (hours > GRANT_MAX_HOURS) return { ok: false, reason: 'grant-expiry-over-cap', detail: String(hours) };
  // The fallback kind covers every question the word lists cannot place, so a grant on it would approve them all.
  if (input.kind === 'other') return { ok: false, reason: 'grant-kind-too-wide', detail: 'other' };
  if (!isSafeSegment(input.botId)) return { ok: false, reason: 'bot-id-invalid', detail: input.botId };
  const now = input.now ?? new Date();
  const grant: StandingGrant = {
    schemaVersion: 1,
    grantId: grantIdFor(input.botId, input.kind),
    botId: input.botId,
    kind: input.kind,
    grantedBy: input.grantedBy,
    grantedAt: now.toISOString(),
    expiresAt: new Date(now.getTime() + hours * 3_600_000).toISOString(),
  };
  try {
    writeStateFile(grantFile(stateRoot, identity, grant.grantId), grant);
  } catch (error) {
    return { ok: false, reason: 'grant-unwritten', detail: error instanceof Error ? error.message : String(error) };
  }
  return { ok: true, value: grant };
}

/**
 * Read the live grant one bot holds for one action kind.
 *
 * @returns The grant, or null when there is none or it has ended, for the kind
 *   other, and when the file is unreadable, damaged, about another bot or kind,
 *   or was given after now, or does not end within `GRANT_MAX_HOURS` of when it
 *   was given, so a doubtful grant grants nothing and the bot asks.
 */
export function readLiveGrant(stateRoot: string, identity: string, botId: string, kind: ActionKind, now: Date = new Date()): StandingGrant | null {
  if (kind === 'other' || !isSafeSegment(botId)) return null;
  const grantId = grantIdFor(botId, kind);
  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(grantFile(stateRoot, identity, grantId), 'utf8'));
  } catch {
    return null;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return null;
  const record = parsed as Record<string, unknown>;
  if (record.schemaVersion !== 1 || record.grantId !== grantId || record.botId !== botId || record.kind !== kind) return null;
  const grantedBy = record.grantedBy;
  const grantedAt = record.grantedAt;
  const expiresAt = record.expiresAt;
  if (typeof grantedBy !== 'string' || grantedBy.length === 0) return null;
  if (typeof grantedAt !== 'string' || typeof expiresAt !== 'string') return null;
  const granted = Date.parse(grantedAt);
  const expires = Date.parse(expiresAt);
  if (!Number.isFinite(granted) || !Number.isFinite(expires)) return null;
  // A grant given after now was dated by a clock that ran ahead, so it could outlive its 24 hours.
  if (expires <= granted || granted > now.getTime()) return null;
  if (expires - granted > GRANT_MAX_HOURS * 3_600_000) return null;
  if (now.getTime() >= expires) return null;
  return record as unknown as StandingGrant;
}

/**
 * The bot and the action kind a grant id names, or null when the id is not one
 * `grantIdFor` would write.
 */
function grantIdParts(grantId: string): { botId: string; kind: ActionKind } | null {
  if (!isSafeSegment(grantId)) return null;
  const dot = grantId.lastIndexOf('.');
  if (dot < 1) return null;
  const botId = grantId.slice(0, dot);
  const kind = grantId.slice(dot + 1);
  if (!isSafeSegment(botId) || !(ALL_ACTION_KINDS as readonly string[]).includes(kind)) return null;
  return { botId, kind: kind as ActionKind };
}

/**
 * List every live standing grant one identity holds, oldest grant id first.
 * Each file is read the way the ladder reads it, so a grant that has ended, or
 * one the ladder would not honour, is not listed.
 *
 * @returns The live grants, none when the folder is missing, or
 *   `grants-unreadable` when the folder exists but cannot be listed.
 */
export function listLiveGrants(stateRoot: string, identity: string, now: Date = new Date()): Result<StandingGrant[]> {
  let names: string[];
  try {
    names = readdirSync(grantsFolder(stateRoot, identity));
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException | null)?.code === 'ENOENT') return { ok: true, value: [] };
    return { ok: false, reason: 'grants-unreadable', detail: error instanceof Error ? error.message : String(error) };
  }
  const grants: StandingGrant[] = [];
  for (const name of [...names].sort()) {
    if (!name.endsWith('.json')) continue;
    const parts = grantIdParts(name.slice(0, -'.json'.length));
    if (parts === null) continue;
    const grant = readLiveGrant(stateRoot, identity, parts.botId, parts.kind, now);
    if (grant !== null) grants.push(grant);
  }
  return { ok: true, value: grants };
}

/**
 * Revoke one standing grant by its id, so the bot asks again from its next
 * question. A grant that has already ended is removed the same way.
 *
 * @returns The revoked grant id. `grant-id-invalid` when the id is not one a
 *   grant is written under, `grant-unknown` when no grant has that id and
 *   `grant-unrevoked` when the file could not be removed.
 */
export function revokeStandingGrant(stateRoot: string, identity: string, grantId: string): Result<string> {
  if (grantIdParts(grantId) === null) return { ok: false, reason: 'grant-id-invalid', detail: grantId };
  try {
    unlinkSync(grantFile(stateRoot, identity, grantId));
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException | null)?.code === 'ENOENT') return { ok: false, reason: 'grant-unknown', detail: grantId };
    return { ok: false, reason: 'grant-unrevoked', detail: error instanceof Error ? error.message : String(error) };
  }
  return { ok: true, value: grantId };
}

/** The install record of one bot. Throws `bot-id-invalid` on an unsafe id. */
export function installFile(stateRoot: string, identity: string, botId: string): string {
  return join(identityStatePaths(stateRoot, identity).installs, `${segmentOrThrow('bot-id', botId)}.json`);
}

/**
 * The last-fire snapshot of one schedule of one bot. A fire writes it before
 * dispatch and the next fire reads it, so slot accounting never scans the
 * record folder. Creates nothing. Throws `bot-id-invalid` on an unsafe id.
 */
export function slotSnapshotFile(stateRoot: string, identity: string, botId: string, scheduleIndex: number): string {
  if (!Number.isSafeInteger(scheduleIndex) || scheduleIndex < 0) throw new Error('schedule-index-invalid');
  return join(identityStatePaths(stateRoot, identity).base, 'slots', `${segmentOrThrow('bot-id', botId)}.${scheduleIndex}.json`);
}

/** The line a run prints to hand its next fire a cursor: this tag, then the value. */
export const CURSOR_TAG = '[CURSOR]';

/** The longest cursor value kept. A longer value is not a cursor, so it stores nothing. */
export const CURSOR_VALUE_MAX = 1024;

/** A control character, which no cursor value may hold. */
const CURSOR_CONTROL = /[\u0000-\u001f\u007f]/;

/**
 * The cursor file of one bot. Creates nothing.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @param botId - The bot whose cursor it holds.
 * @returns The cursor file path. Throws `bot-id-invalid` on an unsafe id.
 */
export function cursorFile(stateRoot: string, identity: string, botId: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'cursors', `${segmentOrThrow('bot-id', botId)}.json`);
}

/** True only for a string of 1 to `CURSOR_VALUE_MAX` characters with no control character. */
function isCursorValue(value: unknown): value is string {
  return typeof value === 'string' && value.length >= 1 && value.length <= CURSOR_VALUE_MAX && !CURSOR_CONTROL.test(value);
}

/**
 * The value of the last `[CURSOR] <value>` line in a run's answer. Only the last
 * tagged line counts, so an empty, over-long or control-holding value there
 * stores nothing rather than an earlier one.
 *
 * @param text - The answer text a run printed.
 * @returns The cursor value, or null when no tagged line carries a usable one.
 */
export function lastCursorLine(text: string): string | null {
  const lines = text.split(/\r?\n/);
  for (let index = lines.length - 1; index >= 0; index -= 1) {
    const match = /^\[CURSOR\](?:[ \t]+(.*))?$/.exec(lines[index].trim());
    if (match === null) continue;
    const value = (match[1] ?? '').trim();
    return isCursorValue(value) ? value : null;
  }
  return null;
}

/**
 * The cursor a bot's last completed run stored. A missing file is no cursor,
 * and any other file that does not read as a version 1 cursor is refused
 * rather than read as none, so a newer or damaged file is never overwritten
 * by an older runtime.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @param botId - The bot whose cursor is read.
 * @returns The stored cursor, null when no file exists, or `cursor-unreadable` with a fixed phrase.
 */
export function readBotCursor(stateRoot: string, identity: string, botId: string): Result<string | null> {
  let text: string;
  try {
    text = readFileSync(cursorFile(stateRoot, identity, botId), 'utf8');
  } catch (error: unknown) {
    const code = (error as NodeJS.ErrnoException | null)?.code;
    if (code === 'ENOENT') return { ok: true, value: null };
    return { ok: false, reason: 'cursor-unreadable', detail: code ?? 'unknown error' };
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return { ok: false, reason: 'cursor-unreadable', detail: 'not json' };
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
    return { ok: false, reason: 'cursor-unreadable', detail: 'not an object' };
  }
  const record = parsed as Record<string, unknown>;
  if (record.schemaVersion !== 1) {
    return { ok: false, reason: 'cursor-unreadable', detail: `schemaVersion ${String(record.schemaVersion)}` };
  }
  const cursor = record.cursor;
  if (!isCursorValue(cursor)) return { ok: false, reason: 'cursor-unreadable', detail: 'no cursor value' };
  return { ok: true, value: cursor };
}

/**
 * Store the cursor a completed run printed, by temp file and rename, owner only.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @param botId - The bot whose cursor is stored.
 * @param value - The cursor value the run printed.
 * @param runId - The run that printed it.
 * @param now - The store time. Throws `cursor-invalid` when the value is not a cursor.
 */
export function writeBotCursor(
  stateRoot: string,
  identity: string,
  botId: string,
  value: string,
  runId: string,
  now: Date = new Date(),
): void {
  if (!isCursorValue(value)) throw new Error('cursor-invalid');
  writeStateFile(cursorFile(stateRoot, identity, botId), { schemaVersion: 1, cursor: value, runId, storedAt: now.toISOString() });
}

/**
 * The back-off file of the scheduled queue drain. It sits beside the request
 * folders, never inside the watched one, so writing it never wakes the drain.
 * Creates nothing.
 */
export function drainBackoffFile(stateRoot: string, identity: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'drain-backoff.json');
}

/**
 * Where the scheduler writes a job's own stdout and stderr, so a job that dies
 * before the runner writes a record still leaves a trace. Creates nothing.
 * Throws `label-invalid` on an unsafe label.
 */
export function agentLogFile(stateRoot: string, identity: string, label: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'agent-logs', `${segmentOrThrow('label', label)}.log`);
}

/**
 * The status index file, inside the shared index folder. The folder is made
 * with every identity's state; the file is derived and may be deleted and
 * rebuilt at any time. Creates nothing.
 */
export function statusIndexFile(stateRoot: string): string {
  return join(sharedStatePaths(stateRoot).index, 'status.sqlite');
}

/** The generation stamp a status reader compares to know its index is stale. */
export function generationStampFile(stateRoot: string, identity: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'generation.json');
}

/**
 * Advance the generation stamp by temp file and rename. Every writer that
 * changes a record or an item calls this, so a status index keyed on the
 * stamp never misses a change. It lives here, beside the paths, so the
 * runner and the modules the runner imports share one function.
 *
 * @returns The new generation number.
 */
export function writeGenerationStamp(stateRoot: string, identity: string, now: Date = new Date()): number {
  ensureIdentityState(stateRoot, identity);
  const path = generationStampFile(stateRoot, identity);
  let previous = 0;
  try {
    const parsed = JSON.parse(readFileSync(path, 'utf8')) as { generation?: unknown };
    if (typeof parsed.generation === 'number' && Number.isSafeInteger(parsed.generation)) previous = parsed.generation;
  } catch {
    previous = 0;
  }
  const generation = previous + 1;
  writeStateAtomic(path, { generation, writtenAt: now.toISOString() });
  return generation;
}

// ───────────────────────────────────────────────────────────────────
// 3. REGISTERED ROOTS
// ───────────────────────────────────────────────────────────────────

/**
 * Read the registered-roots file, keyed by identity key. A missing file is an empty map; any other
 * read or parse failure throws, so a damaged file is never read as empty.
 */
export function readRegisteredRoots(stateRoot: string): Record<string, string[]> {
  return readRootsFile(stateRoot).roots;
}

function readRootsFile(stateRoot: string): Required<RegisteredRootsFile> {
  const path = sharedStatePaths(stateRoot).registeredRoots;
  if (!existsSync(path)) return { roots: {}, retired: {} };
  const parsed = JSON.parse(readFileSync(path, 'utf8')) as RegisteredRootsFile;
  return { roots: parsed.roots ?? {}, retired: parsed.retired ?? {} };
}

/**
 * The retired identities, keyed by identity key. They live in the
 * registered-roots file, beside the roots they retire, so a deleted and
 * rebuilt status index still hides them. Throws on a damaged file, like
 * readRegisteredRoots.
 */
export function readRetiredIdentities(stateRoot: string): Record<string, RetiredIdentity> {
  return readRootsFile(stateRoot).retired;
}

/**
 * Retire an identity from status by temp file and rename of the
 * registered-roots file. Nothing else is written or deleted. Retiring an
 * identity already retired keeps its first time, so the file is unchanged.
 *
 * @returns Whether the registered-roots file existed before this call.
 */
export function retireIdentityRoots(stateRoot: string, identity: string, now: Date = new Date()): { fileExisted: boolean } {
  const path = sharedStatePaths(stateRoot).registeredRoots;
  const fileExisted = existsSync(path);
  const file = readRootsFile(stateRoot);
  const key = identityKey(identity);
  if (file.retired[key] === undefined) {
    mkdirSync(stateRoot, { recursive: true, mode: STATE_DIR_MODE });
    file.retired[key] = { identity, retiredAt: now.toISOString() };
    writeStateAtomic(path, file satisfies RegisteredRootsFile);
  }
  return { fileExisted };
}

/**
 * Record a checkout path under its identity. Two clones of one repository
 * share one identity folder on purpose, and this list is where both show.
 *
 * @returns Every checkout path registered for the identity.
 */
export function registerRoot(stateRoot: string, identity: string, checkoutRoot: string): string[] {
  mkdirSync(stateRoot, { recursive: true, mode: STATE_DIR_MODE });
  const file = readRootsFile(stateRoot);
  const roots = file.roots;
  const real = realpathSync(checkoutRoot);
  const key = identityKey(identity);
  const list = roots[key] ?? [];
  if (!list.includes(real)) {
    roots[key] = [...list, real];
    // The retired list shares the file, so it is written back unchanged.
    const next: RegisteredRootsFile = Object.keys(file.retired).length > 0 ? { roots, retired: file.retired } : { roots };
    writeStateAtomic(sharedStatePaths(stateRoot).registeredRoots, next);
  }
  return roots[key] ?? list;
}

// ───────────────────────────────────────────────────────────────────
// 4. IN-TREE RUN ROOT
// ───────────────────────────────────────────────────────────────────

/**
 * The run root inside a Skilled tree. The state-root override never moves it.
 *
 * @param skilledTree - The folder that holds `.skilled`, as the registered checkout resolves it.
 */
export function runRoot(skilledTree: string): string {
  return join(resolve(skilledTree), RUN_ROOT_RELATIVE);
}

/** The run folder path of one run. Creates nothing and checks nothing. */
export function runFolderPath(skilledTree: string, identity: string, runId: string): string {
  return join(runRoot(skilledTree), identityKey(identity), 'runs', segmentOrThrow('run-id', runId));
}

function git(cwd: string, args: string[]): { status: number | null; stdout: string } {
  const run = spawnSync('git', ['-C', cwd, '-c', 'core.fsmonitor=false', ...args], {
    encoding: 'utf8',
    timeout: GIT_TIMEOUT_MS,
  });
  return { status: run.status, stdout: typeof run.stdout === 'string' ? run.stdout : '' };
}

function isLinkedWorktree(tree: string): boolean {
  const run = git(tree, ['rev-parse', '--absolute-git-dir', '--git-common-dir']);
  if (run.status !== 0) return false;
  const [gitDir, commonDir] = run.stdout.trim().split('\n');
  if (!gitDir || !commonDir) return false;
  return realpathSync(gitDir) !== realpathSync(resolve(tree, commonDir));
}

/**
 * Follow a symlinked `.skilled` to the checkout that really holds it. Git
 * will not answer for a path below a symlink, and the run folders of every
 * consumer that links one Skilled checkout belong in that checkout.
 */
function realSkilledTree(skilledTree: string): string {
  const marker = join(skilledTree, '.skilled');
  return existsSync(marker) ? dirname(realpathSync(marker)) : realpathSync(skilledTree);
}

/** The inputs one run folder resolution needs. */
export interface RunFolderInput {
  /** The Skilled tree of the registered checkout, never the run's worktree. */
  skilledTree: string;
  identity: string;
  runId: string;
}

/**
 * Resolve and create the run folder of one run, owner-only.
 *
 * It refuses with `skilled-tree-is-worktree` when handed a linked worktree,
 * because worktree cleanup would delete the evidence. It asks git whether
 * the path is ignored and refuses with `run-folder-not-ignored` when it is
 * not, so a vendored tree that lacks the ignore line never puts run files
 * in its git status.
 *
 * @returns The absolute run folder path, or a refusal with a named reason.
 */
export function resolveRunFolder(input: RunFolderInput): Result<string> {
  const checked = checkRunFolder(input);
  if (!checked.ok) return checked;
  mkdirSync(checked.value, { recursive: true, mode: STATE_DIR_MODE });
  return checked;
}

/**
 * Apply every rule resolveRunFolder applies and write nothing. An installer
 * asks this before it schedules a bot, because a scheduled run whose run
 * folder would be refused fails unattended, and the installer may not write
 * inside a Skilled tree.
 *
 * @returns The run folder path a run would get, or the same refusal resolveRunFolder gives.
 */
export function checkRunFolder(input: RunFolderInput): Result<string> {
  if (!isSafeSegment(input.runId)) return { ok: false, reason: 'run-id-invalid' };
  if (!existsSync(input.skilledTree)) return { ok: false, reason: 'skilled-tree-missing' };
  const tree = realSkilledTree(input.skilledTree);
  if (isLinkedWorktree(tree)) return { ok: false, reason: 'skilled-tree-is-worktree' };

  const folder = runFolderPath(tree, input.identity, input.runId);
  const relative = folder.slice(tree.length + 1);
  const ignored = git(tree, ['check-ignore', '-q', '--', relative]);
  if (ignored.status !== 0) {
    return {
      ok: false,
      reason: 'run-folder-not-ignored',
      detail: ignored.status === 1 ? 'git does not ignore the path' : 'git could not answer for the path',
    };
  }
  return { ok: true, value: folder };
}
