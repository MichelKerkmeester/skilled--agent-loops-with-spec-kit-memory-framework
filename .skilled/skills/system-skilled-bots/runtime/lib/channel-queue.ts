// ───────────────────────────────────────────────────────────────────
// MODULE: Channel Send Queue
// ───────────────────────────────────────────────────────────────────
//
// Every outbound message is a file in channels/queue/ before it is sent, so
// a restart loses no send and a crash cannot repeat one. An entry is created
// exclusively under its idempotency key, so a second enqueue of one key
// enqueues nothing and the first entry stands. A state only moves forward:
// queued, then sending, then delivered or failed, and a send whose result is
// uncertain is unknown and never retried. A platform's later failure report is
// the one move out of delivered or sending, and the sent records map a platform
// message id back to its key. This module is the only writer of the queue folder.

import { createHash, randomBytes } from 'node:crypto';
import { linkSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { BUTTON_LABEL_MAX, CAPABILITY_MATRIX, CHANNEL_NAMES, drawnButtonLabels } from './channel.js';
import { readRunRecord, writeRunRecord } from './run-record.js';
import { channelFolder, ensureChannelState, isSafeSegment, STATE_DIR_MODE, STATE_FILE_MODE, writeGenerationStamp, writeStateFile } from './state-root.js';

import type { ChannelAdapter, ChannelIntentKind, ChannelName, ChannelOutboundIntent, ChannelResult, ChannelSendError, ChannelSendResult } from './channel.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES AND CONSTANTS
// ───────────────────────────────────────────────────────────────────

/**
 * The wait before each attempt, in milliseconds. The first row is zero, so a
 * new entry is due at once and a retry is the only thing that ever waits.
 */
export const BACKOFF_MS: readonly number[] = Object.freeze([0, 5000, 25000, 120000, 600000]);

/** How many attempts one entry gets before it is failed. The back-off table has one row per attempt. */
export const MAX_ATTEMPTS = 5;

/**
 * The button label cap lives with the channel contract, so the approval index
 * reads it without importing the queue. It is re-exported here for the callers
 * that already read it from the queue.
 */
export { BUTTON_LABEL_MAX };

/** Where one entry stands. A state only moves forward, so a later state is never overwritten by an earlier one. */
export type QueueState = 'queued' | 'sending' | 'delivered' | 'failed' | 'unknown';

/** Every state an entry can hold, in the order it moves through them. */
export const QUEUE_STATES: readonly QueueState[] = ['queued', 'sending', 'delivered', 'failed', 'unknown'];

/**
 * One outbound message, durable before it is sent. The idempotency key is the
 * file name, so the key and the entry can never disagree.
 */
export interface QueueEntry {
  schemaVersion: 1;
  idempotencyKey: string;
  channel: ChannelName;
  conversationId: string;
  text: string;
  /** Set on a prompt that answers one item, null otherwise. */
  itemId: string | null;
  /** Set on a message a run produced, null otherwise. */
  runId: string | null;
  /** Set on a reply that answers a run's prompt, so the reply joins that run's thread. Null otherwise. */
  threadRunId: string | null;
  /** The platform thread inside the chat this message goes to. Absent or null posts in the chat itself. */
  chatThreadId?: string | null;
  /** Set on an edit entry: the platform message id the edit rewrites. Null on every other entry. */
  editMessageId: string | null;
  /** Set on an edit entry: the line the rewrite ends with. Null on every other entry. */
  editSuffix: string | null;
  /** Set on an edit entry: the form the prompt went out in, buttons or text. Null on every other entry. */
  editForm: PromptForm | null;
  /** The platform ids the send produced, written when the entry goes delivered and empty until then. */
  platformMessageIds: string[];
  state: QueueState;
  attempts: number;
  /** When the next attempt is due, null once the entry reached a final state. */
  nextAttemptAt: string | null;
  enqueuedAt: string;
  updatedAt: string;
  /** Why the last attempt failed, null while no attempt has failed. */
  error: ChannelSendError | null;
}

/** The form a prompt goes out in, chosen per prompt. */
export type PromptForm = 'buttons' | 'text';

// ───────────────────────────────────────────────────────────────────
// 2. FORM AND KEYS
// ───────────────────────────────────────────────────────────────────

/**
 * Choose the form one prompt goes out in.
 *
 * The form is chosen per prompt so one entry holds exactly what its transport
 * sends, and a Slack prompt whose drawn label is longer goes out in the text
 * form with no refusal. The cap is measured against the drawn label, because
 * the number and its two spaces are part of what the transport sends.
 */
export function promptForm(channel: ChannelName, choices: readonly string[]): PromptForm {
  if (CAPABILITY_MATRIX[channel].buttons !== true) return 'text';
  const cap = BUTTON_LABEL_MAX[channel] ?? Infinity;
  return drawnButtonLabels(choices).every((label) => [...label].length <= cap) ? 'buttons' : 'text';
}

/** The queue folder of one identity. Creates nothing. */
export function queueFolder(stateRoot: string, identity: string): string {
  return join(channelFolder(stateRoot, identity), 'queue');
}

/** The file of one queue entry. Creates nothing. */
export function queueEntryFile(stateRoot: string, identity: string, key: string): string {
  return join(queueFolder(stateRoot, identity), `${key}.json`);
}

/** The suffix of the claim file a drain holds on one entry. A claim file is never an entry file. */
const CLAIM_SUFFIX = '.claim';

/** The suffix of the tombstone a drain links a stale claim to, so only one drain takes that claim over. */
const STALE_SUFFIX = '.claim.stale-';

/** The claim file of one queue entry, beside the entry file. Creates nothing. */
function queueClaimFile(stateRoot: string, identity: string, key: string): string {
  return join(queueFolder(stateRoot, identity), `${key}${CLAIM_SUFFIX}`);
}

/**
 * The tombstone file one stale claim is linked to. The stale pid is part of the
 * name, so two drains over one claim collide on one link. A claim that names no
 * process is named 0, so those two drains collide too.
 */
function queueTombstoneFile(stateRoot: string, identity: string, key: string, pid: number): string {
  return join(queueFolder(stateRoot, identity), `${key}${STALE_SUFFIX}${pid}`);
}

/** The key of the notice one run sends one channel, so a run notifies a channel once. */
export function noticeKey(runId: string, channel: ChannelName): string {
  return `notice-${runId}-${channel}`;
}

/**
 * The key of a plain send. The UTC minute is part of the hash, so a repeat
 * inside one minute is the same key and a later minute is a new send.
 */
export function sendKey(channel: ChannelName, conversationId: string, text: string, now: Date): string {
  const minute = now.toISOString().slice(0, 16);
  const digest = createHash('sha256').update(`${channel}\n${conversationId}\n${text}\n${minute}`).digest('hex');
  return `send-${digest.slice(0, 32)}`;
}

/** The key of a reply to one inbound message, so a redelivered message is answered once. */
export function replyKey(channel: ChannelName, conversationId: string, inboundMessageId: string): string {
  const digest = createHash('sha256').update(`${channel}\n${conversationId}\n${inboundMessageId}`).digest('hex');
  return `reply-${digest.slice(0, 32)}`;
}

/** The key of the rewrite of one answered prompt in one chat, so a prompt is rewritten once. */
export function promptEditKey(channel: ChannelName, conversationId: string, itemId: string): string {
  const digest = createHash('sha256').update(`${channel}\n${conversationId}\n${itemId}`).digest('hex');
  return `edit-${digest.slice(0, 32)}`;
}

/** The channels whose chats hold threads a reply can be posted into. */
const THREADED_CHANNELS: readonly string[] = ['slack', 'telegram'];

/** The character a delivery target puts between a chat id and the thread inside that chat. */
export const THREAD_SEPARATOR = '#';

/**
 * The delivery target of one chat, or of one thread inside it:
 * `<channel>:<chat>` or `<channel>:<chat>#<thread>`. A chat-started run's
 * reply goes to the request's target, so a message sent in a thread is
 * answered in that thread.
 */
export function chatTarget(channel: string, chatId: string, threadId: string | null): string {
  return threadId !== null && threadId !== '' && THREADED_CHANNELS.includes(channel) ? `${channel}:${chatId}${THREAD_SEPARATOR}${threadId}` : `${channel}:${chatId}`;
}

/**
 * Split the address part of a delivery target into the chat and its thread.
 * Only a channel that has threads is split, so a chat id on another channel
 * is read whole whatever characters it holds.
 */
export function splitChatThread(channel: string, address: string): { chatId: string; threadId: string | null } {
  if (!THREADED_CHANNELS.includes(channel)) return { chatId: address, threadId: null };
  const at = address.lastIndexOf(THREAD_SEPARATOR);
  if (at <= 0 || at === address.length - 1) return { chatId: address, threadId: null };
  return { chatId: address.slice(0, at), threadId: address.slice(at + 1) };
}

// ───────────────────────────────────────────────────────────────────
// 3. READ
// ───────────────────────────────────────────────────────────────────

/** The refusal every malformed entry answers with, so a caller never reads a half entry. */
function invalidEntry(key: string): ChannelResult<QueueEntry> {
  return { ok: false, reason: 'queue-entry-invalid', detail: key };
}

/** Whether a field is a string or an explicit null. An absent field reads as null. */
function isNullableString(value: unknown): value is string | null {
  return value === null || typeof value === 'string';
}

/** Whether a field holds a list of platform ids, so a partly written list is refused rather than read short. */
function isStringArray(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((element: unknown) => typeof element === 'string');
}

/** Whether a field holds a send error, every flag included, so a partial error is refused. */
function isSendError(value: unknown): value is ChannelSendError {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return false;
  const fields = value as Record<string, unknown>;
  return typeof fields.kind === 'string'
    && typeof fields.message === 'string'
    && typeof fields.unsupported === 'boolean'
    && typeof fields.retryable === 'boolean'
    && typeof fields.sentBeforeError === 'boolean';
}

/**
 * Read one queue entry.
 *
 * A missing file is a named unknown, because a caller that cannot tell a
 * missing entry from a damaged one would resend. Every other failure is
 * invalid, so a damaged entry is never read as a fresh one.
 */
export function readQueueEntry(stateRoot: string, identity: string, key: string): ChannelResult<QueueEntry> {
  let text: string;
  try {
    text = readFileSync(queueEntryFile(stateRoot, identity, key), 'utf8');
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException | null)?.code === 'ENOENT') {
      return { ok: false, reason: 'queue-entry-unknown', detail: key };
    }
    return invalidEntry(key);
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return invalidEntry(key);
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return invalidEntry(key);

  const file = parsed as Record<string, unknown>;
  if (file.schemaVersion !== undefined && file.schemaVersion !== 1) return invalidEntry(key);

  const { idempotencyKey, conversationId, text: body, enqueuedAt, updatedAt } = file;
  if (typeof idempotencyKey !== 'string'
    || typeof conversationId !== 'string'
    || typeof body !== 'string'
    || typeof enqueuedAt !== 'string'
    || typeof updatedAt !== 'string') return invalidEntry(key);

  const channel = file.channel;
  if (typeof channel !== 'string' || !(CHANNEL_NAMES as readonly string[]).includes(channel)) return invalidEntry(key);

  const state = file.state;
  if (typeof state !== 'string' || !(QUEUE_STATES as readonly string[]).includes(state)) return invalidEntry(key);

  const attempts = file.attempts === undefined ? 0 : file.attempts;
  if (typeof attempts !== 'number' || !Number.isSafeInteger(attempts) || attempts < 0) return invalidEntry(key);

  const itemId = file.itemId === undefined ? null : file.itemId;
  const runId = file.runId === undefined ? null : file.runId;
  const threadRunId = file.threadRunId === undefined ? null : file.threadRunId;
  const chatThreadId = file.chatThreadId === undefined ? null : file.chatThreadId;
  const editMessageId = file.editMessageId === undefined ? null : file.editMessageId;
  const editSuffix = file.editSuffix === undefined ? null : file.editSuffix;
  const editForm = file.editForm === undefined ? null : file.editForm;
  const platformMessageIds = file.platformMessageIds === undefined ? [] : file.platformMessageIds;
  const nextAttemptAt = file.nextAttemptAt === undefined ? null : file.nextAttemptAt;
  if (!isNullableString(itemId)
    || !isNullableString(runId)
    || !isNullableString(threadRunId)
    || !isNullableString(chatThreadId)
    || !isNullableString(editMessageId)
    || !isNullableString(editSuffix)
    || !(editForm === null || editForm === 'buttons' || editForm === 'text')
    || !isStringArray(platformMessageIds)
    || !isNullableString(nextAttemptAt)) return invalidEntry(key);

  const error = file.error === undefined ? null : file.error;
  if (error !== null && !isSendError(error)) return invalidEntry(key);

  return {
    ok: true,
    value: {
      schemaVersion: 1,
      idempotencyKey,
      channel: channel as ChannelName,
      conversationId,
      text: body,
      itemId,
      runId,
      threadRunId,
      ...(chatThreadId !== null ? { chatThreadId } : {}),
      editMessageId,
      editSuffix,
      editForm: editForm as PromptForm | null,
      platformMessageIds,
      state: state as QueueState,
      attempts,
      nextAttemptAt,
      enqueuedAt,
      updatedAt,
      error,
    },
  };
}

/**
 * Read every entry in the queue folder.
 *
 * A missing folder is an empty queue, because a host that never sent anything
 * has no queue yet. A name that is not an entry file is skipped, and so is an
 * entry that does not read, so one damaged file never hides the rest. A claim
 * file a drain holds beside an entry is not an entry file, so it is skipped
 * too, and so is the tombstone a drain links a stale claim to.
 */
export function listQueueEntries(stateRoot: string, identity: string): QueueEntry[] {
  let names: string[];
  try {
    names = readdirSync(queueFolder(stateRoot, identity));
  } catch {
    return [];
  }

  const entries: QueueEntry[] = [];
  for (const name of names) {
    if (!name.endsWith('.json') || name.includes('.tmp') || name.includes(STALE_SUFFIX)) continue;
    const read = readQueueEntry(stateRoot, identity, name.slice(0, -'.json'.length));
    if (!read.ok) continue;
    entries.push(read.value);
  }

  // An enqueuedAt is an ISO-8601 UTC string, so its text order is its time order.
  entries.sort((a, b) => {
    if (a.enqueuedAt !== b.enqueuedAt) return a.enqueuedAt < b.enqueuedAt ? -1 : 1;
    if (a.idempotencyKey === b.idempotencyKey) return 0;
    return a.idempotencyKey < b.idempotencyKey ? -1 : 1;
  });
  return entries;
}

// ───────────────────────────────────────────────────────────────────
// 4. ENQUEUE
// ───────────────────────────────────────────────────────────────────

/** What one enqueue asks for. The key is the idempotency key and the file name. */
export interface EnqueueInput {
  stateRoot: string;
  identity: string;
  key: string;
  channel: ChannelName;
  conversationId: string;
  text: string;
  itemId?: string | null;
  runId?: string | null;
  threadRunId?: string | null;
  /** The platform thread inside the chat, for a message that answers a message sent in a thread. */
  chatThreadId?: string | null;
  editMessageId?: string | null;
  editSuffix?: string | null;
  editForm?: PromptForm | null;
  now?: Date;
}

/** A key names its own file, so it carries a kind prefix and no path separator. */
const QUEUE_KEY = /^[a-z]+-[A-Za-z0-9._-]+$/;

/**
 * Put one message in the queue.
 *
 * The file exists before any I/O, a second enqueue of one key enqueues
 * nothing, and the link makes the create atomic so no reader sees a torn
 * entry.
 */
export function enqueueChannel(input: EnqueueInput): ChannelResult<{ created: boolean; entry: QueueEntry }> {
  if (!QUEUE_KEY.test(input.key) || !isSafeSegment(input.key)) {
    return { ok: false, reason: 'queue-key-invalid', detail: input.key };
  }

  const stamp = (input.now ?? new Date()).toISOString();
  ensureChannelState(input.stateRoot, input.identity);
  mkdirSync(queueFolder(input.stateRoot, input.identity), { recursive: true, mode: STATE_DIR_MODE });

  const entry: QueueEntry = {
    schemaVersion: 1,
    idempotencyKey: input.key,
    channel: input.channel,
    conversationId: input.conversationId,
    text: input.text,
    itemId: input.itemId ?? null,
    runId: input.runId ?? null,
    threadRunId: input.threadRunId ?? null,
    // The thread is written only when there is one, so an entry outside a thread keeps the shape it always had.
    ...(input.chatThreadId !== undefined && input.chatThreadId !== null && input.chatThreadId !== '' ? { chatThreadId: input.chatThreadId } : {}),
    editMessageId: input.editMessageId ?? null,
    editSuffix: input.editSuffix ?? null,
    editForm: input.editForm ?? null,
    platformMessageIds: [],
    state: 'queued',
    attempts: 0,
    nextAttemptAt: stamp,
    enqueuedAt: stamp,
    updatedAt: stamp,
    error: null,
  };

  const file = queueEntryFile(input.stateRoot, input.identity, input.key);
  const temp = `${file}.${process.pid}.${randomBytes(6).toString('hex')}.tmp`;
  try {
    writeFileSync(temp, `${JSON.stringify(entry, null, 2)}\n`, { flag: 'wx', mode: STATE_FILE_MODE });
    linkSync(temp, file);
    return { ok: true, value: { created: true, entry } };
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException | null)?.code !== 'EEXIST') throw error;
    const existing = readQueueEntry(input.stateRoot, input.identity, input.key);
    if (!existing.ok) return existing;
    return { ok: true, value: { created: false, entry: existing.value } };
  } finally {
    rmSync(temp, { force: true });
  }
}

// ───────────────────────────────────────────────────────────────────
// 5. DRAIN
// ───────────────────────────────────────────────────────────────────

/** A send error that may carry the provider's own wait, read when present and never stored. */
export interface SendErrorWithWait extends ChannelSendError {
  retryAfterMs?: number;
}

/** The transports one drain may send through, one per channel it can reach. */
export type ChannelTransports = Partial<Record<ChannelName, Pick<ChannelAdapter, 'send'>>>;

/** What a drain calls around an entry that answers one item. */
export interface DrainHooks {
  /** Runs before an entry that carries an item id goes sending. The caller writes the approval index entry here, and its choices pick the intent kind. */
  beforeSend?: (entry: QueueEntry) => ChannelResult<{ choices: string[] }>;
  /** Runs after an entry that carries an item id ends failed. The caller removes the approval index entry here, so a reply never resolves against a prompt that never arrived. */
  afterFailed?: (entry: QueueEntry) => void;
  /** Runs once at the start of each pass, before the queue is read. The caller queues the rewrite of every prompt answered on another surface here, so the same pass sends it. A throw is ignored, because a rewrite must never stop a send. It is handed the pass's own instant, so an entry it queues with that instant is due in the same pass. */
  beforePass?: (now: Date) => void;
}

/** What one drain asks for. */
export interface DrainInput {
  stateRoot: string;
  identity: string;
  transports: ChannelTransports;
  hooks?: DrainHooks;
  /** Drain this one key only. */
  only?: string;
  now?: Date;
}

/** One entry's outcome in a drain report. */
export interface DrainLine {
  key: string;
  channel: ChannelName;
  state: QueueState;
  note: string | null;
}

/** What one drain did, so a caller can print it and a test can read it. */
export interface DrainReport {
  lines: DrainLine[];
  unknown: QueueEntry[];
  failed: number;
  refusal: { reason: string; detail: string } | null;
}

/** Send error kinds that mean the transport itself cannot be reached. The queue keeps the entry and the pass stops. */
export const DRAIN_REFUSALS: readonly string[] = ['channel-daemon-unreachable'];

/** The states one state may move to. A terminal state has no row, so it never moves again. */
const FORWARD_STATES: Readonly<Record<QueueState, readonly QueueState[]>> = {
  queued: ['sending'],
  sending: ['delivered', 'failed', 'unknown', 'queued'],
  delivered: [],
  failed: [],
  unknown: [],
};

/**
 * Move one entry to a later state, in place.
 *
 * A state only moves forward, so a late writer can never reopen a delivered
 * entry or resend a failed one. A backward move throws, because it means two
 * writers disagree about one entry and the file must not be written.
 */
function advance(entry: QueueEntry, to: QueueState): void {
  const from = entry.state;
  if (!FORWARD_STATES[from].includes(to)) throw new Error(`queue-state-backward: ${from} to ${to}`);
  entry.state = to;
}

/** The line a drain prints for an entry whose send may have landed, so an operator knows it is not retried. */
export function m21Line(entry: QueueEntry): string {
  return `bots: channel ${entry.channel}: ${entry.idempotencyKey} is unknown: the send may have landed, so it is not retried`;
}

/**
 * Write one entry's outcome to the run record it belongs to.
 *
 * The queue file stays the authority, so a record that cannot be read or
 * written leaves the entry as it is and the next reader still sees the truth.
 *
 * @returns True when the record was written.
 */
function recordOutcome(stateRoot: string, identity: string, entry: QueueEntry): boolean {
  try {
    // Only a terminal state has an outcome to record, and only these three are delivery states.
    const state = entry.state;
    if (state !== 'delivered' && state !== 'failed' && state !== 'unknown') return false;
    if (entry.runId === null) return false;
    const read = readRunRecord(stateRoot, identity, entry.runId);
    if (!read.ok) return false;
    const record = read.value.record;
    const target = chatTarget(entry.channel, entry.conversationId, entry.chatThreadId ?? null);
    let touched = false;
    for (const row of record.delivery) {
      if (row.channel !== entry.channel || row.target !== target) continue;
      row.state = state;
      row.evidence = state === 'delivered'
        ? entry.idempotencyKey
        : `${entry.idempotencyKey}: ${entry.error?.message ?? 'the send may have landed'}`;
      touched = true;
    }
    if (!touched) return false;
    return writeRunRecord(stateRoot, record).ok;
  } catch {
    return false;
  }
}

/** Whether one entry is due at the drain's own time. */
function isDue(entry: QueueEntry, now: Date): boolean {
  return entry.nextAttemptAt === null || Date.parse(entry.nextAttemptAt) <= now.getTime();
}

/** What one drain writes in a claim file: the process that holds the entry and when it took it. */
interface QueueClaim {
  pid: number;
  at: string;
}

/**
 * Whether a process still exists. A process this user may not signal still
 * exists, so only a missing one reads as gone.
 */
function pidAlive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error: unknown) {
    return (error as NodeJS.ErrnoException | null)?.code === 'EPERM';
  }
}

/**
 * Read the claim held on one entry.
 *
 * @returns Null when no claim file exists, `torn` when it exists but names no
 *   process, else the claim.
 */
function readClaim(path: string): QueueClaim | null | 'torn' {
  let text: string;
  try {
    text = readFileSync(path, 'utf8');
  } catch {
    return null;
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return 'torn';
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return 'torn';

  const fields = parsed as Record<string, unknown>;
  if (typeof fields.pid !== 'number' || !Number.isSafeInteger(fields.pid) || fields.pid <= 0) return 'torn';
  if (typeof fields.at !== 'string') return 'torn';
  return { pid: fields.pid, at: fields.at };
}

/**
 * Whether another drain still holds one entry.
 *
 * A claim that names no live process is a send that stopped, so the entry is
 * swept rather than left sending.
 */
function claimHeld(stateRoot: string, identity: string, key: string): boolean {
  const held = readClaim(queueClaimFile(stateRoot, identity, key));
  if (held === null || held === 'torn') return false;
  return pidAlive(held.pid);
}

/**
 * Take the exclusive claim on one entry.
 *
 * The create is exclusive, so two drains over one queue cannot both hold the
 * entry and only the one that created the file sends it. A claim whose owner is
 * gone is taken over once, so a drain that stopped never blocks the entry.
 *
 * @returns True when this drain holds the claim.
 */
function takeClaim(stateRoot: string, identity: string, key: string, now: Date): boolean {
  const claim: QueueClaim = { pid: process.pid, at: now.toISOString() };
  const body = `${JSON.stringify(claim, null, 2)}\n`;
  const file = queueClaimFile(stateRoot, identity, key);
  try {
    writeFileSync(file, body, { flag: 'wx', mode: STATE_FILE_MODE });
    return true;
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException | null)?.code !== 'EEXIST') throw error;
  }

  // A claim whose owner is gone is a drain that stopped, so this drain takes it over rather than skipping the entry for good.
  const stale = readClaim(file);
  if (stale !== null && stale !== 'torn' && pidAlive(stale.pid)) return false;

  // The link is the exclusive step, so two drains over one stale claim cannot both take it over.
  const tombstone = queueTombstoneFile(stateRoot, identity, key, stale === null || stale === 'torn' ? 0 : stale.pid);
  try {
    linkSync(file, tombstone);
  } catch (error: unknown) {
    const code = (error as NodeJS.ErrnoException | null)?.code;
    // Another drain is taking over the same claim, or the claim is already gone.
    if (code === 'EEXIST' || code === 'ENOENT') return false;
    throw error;
  }

  // The link may have caught another drain's fresh claim, so what was linked is checked before anything is removed.
  const linked = readClaim(tombstone);
  const sameClaim = stale === null || stale === 'torn'
    ? linked === stale
    : linked !== null && linked !== 'torn' && linked.pid === stale.pid;
  if (!sameClaim || (linked !== null && linked !== 'torn' && pidAlive(linked.pid))) {
    rmSync(tombstone, { force: true });
    return false;
  }

  // Only the drain whose link succeeded removes the stale claim, so no drain removes a claim another one just took.
  rmSync(file, { force: true });
  rmSync(tombstone, { force: true });
  try {
    writeFileSync(file, body, { flag: 'wx', mode: STATE_FILE_MODE });
    return true;
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException | null)?.code === 'EEXIST') return false;
    throw error;
  }
}

/** Remove the claim on one entry, so a later drain can take it. */
function releaseClaim(stateRoot: string, identity: string, key: string): void {
  rmSync(queueClaimFile(stateRoot, identity, key), { force: true });
}

/**
 * Whether one platform message id is a message this host posted in a chat
 * itself, outside any thread: a receipt, a reply or a run's first message. A
 * reply a person writes under such a message continues the chat, so its
 * conversation is the chat's own. A queue entry pruned since the send is no
 * longer known, and the reply then keeps the thread's own conversation.
 */
export function postedOutsideThread(stateRoot: string, identity: string, channel: ChannelName, conversationId: string, platformMessageId: string): boolean {
  return listQueueEntries(stateRoot, identity).some((entry) =>
    entry.channel === channel
    && entry.conversationId === conversationId
    && (entry.chatThreadId ?? null) === null
    && entry.platformMessageIds.includes(platformMessageId));
}

/**
 * The platform id of the first message one run posted in one chat, or null when it posted none.
 *
 * The queue lists entries in enqueue order, so the first delivered entry of the run in the same
 * chat is the message every later one threads under. An edit is never a thread start.
 */
function threadOf(entry: QueueEntry, listed: readonly QueueEntry[]): string | null {
  const run = entry.runId ?? entry.threadRunId;
  if (run === null) return null;
  for (const other of listed) {
    if (other.idempotencyKey === entry.idempotencyKey) continue;
    if (other.channel !== entry.channel || other.conversationId !== entry.conversationId) continue;
    if ((other.runId ?? other.threadRunId) !== run) continue;
    if (other.editMessageId !== null) continue;
    if (other.state !== 'delivered' || other.platformMessageIds.length === 0) continue;
    return other.platformMessageIds[0];
  }
  return null;
}

/**
 * Send every due entry once, in queue order.
 *
 * An entry is written as sending before the transport is called and its
 * outcome after, so a process that stops mid-send leaves a sending entry the
 * next drain turns into unknown rather than resending. A transport that cannot
 * be reached stops the pass, because no later entry could go out either.
 *
 * A drain claims an entry with an exclusive file before it writes it sending,
 * so two drains over one queue send it once. The claim is removed after the
 * outcome is written, and a sending entry whose claim owner is still alive is
 * left for that owner. A claim left by a drain that stopped is taken over once,
 * so a queued entry is never skipped for good.
 */
export async function drainQueue(input: DrainInput): Promise<DrainReport> {
  const now = input.now ?? new Date();
  const hooks = input.hooks ?? {};
  const only = input.only;
  const report: DrainReport = { lines: [], unknown: [], failed: 0, refusal: null };
  let recorded = false;

  // A rewrite must never stop a send, so a hook that throws is ignored.
  try {
    hooks.beforePass?.(now);
  } catch {
    // The pass goes on without the rewrite.
  }

  const write = (entry: QueueEntry): void => {
    entry.updatedAt = now.toISOString();
    writeStateFile(queueEntryFile(input.stateRoot, input.identity, entry.idempotencyKey), entry);
  };

  // The whole queue is listed, so a drain of one key still finds the first message of its run.
  const listed = listQueueEntries(input.stateRoot, input.identity);
  const entries = listed.filter((entry) => only === undefined || entry.idempotencyKey === only);

  // A sending entry at the start belongs to a process that stopped mid-send, so it is never resent.
  for (const entry of entries) {
    if (entry.state !== 'sending') continue;
    // A live claim owner is still sending, so its entry is left for that drain.
    if (claimHeld(input.stateRoot, input.identity, entry.idempotencyKey)) continue;
    // The claim is taken before the entry is read again, so an owner that finished between the list and here is never overwritten.
    if (!takeClaim(input.stateRoot, input.identity, entry.idempotencyKey, now)) continue;
    try {
      const swept = readQueueEntry(input.stateRoot, input.identity, entry.idempotencyKey);
      if (!swept.ok || swept.value.state !== 'sending') continue;
      const stopped = swept.value;
      advance(stopped, 'unknown');
      stopped.nextAttemptAt = null;
      write(stopped);
      if (recordOutcome(input.stateRoot, input.identity, stopped)) recorded = true;
      report.unknown.push(stopped);
      report.lines.push({
        key: stopped.idempotencyKey,
        channel: stopped.channel,
        state: stopped.state,
        note: 'found sending at the start of a drain',
      });
    } finally {
      releaseClaim(input.stateRoot, input.identity, entry.idempotencyKey);
    }
  }

  const due = entries.filter((entry) => entry.state === 'queued' && isDue(entry, now));

  for (const entry of due) {
    const transport = input.transports[entry.channel];
    if (transport === undefined) {
      report.lines.push({ key: entry.idempotencyKey, channel: entry.channel, state: 'queued', note: 'no transport' });
      continue;
    }

    if (!takeClaim(input.stateRoot, input.identity, entry.idempotencyKey, now)) {
      report.lines.push({ key: entry.idempotencyKey, channel: entry.channel, state: 'queued', note: 'held by another drain' });
      continue;
    }

    try {
      // Another drain may have moved the entry between the list and the claim, so the file is read again before it goes sending.
      const claimed = readQueueEntry(input.stateRoot, input.identity, entry.idempotencyKey);
      if (!claimed.ok || claimed.value.state !== 'queued' || !isDue(claimed.value, now)) {
        report.lines.push({
          key: entry.idempotencyKey,
          channel: entry.channel,
          state: claimed.ok ? claimed.value.state : 'queued',
          note: 'moved before the claim was taken',
        });
        continue;
      }

      let choices: string[] | null = null;
      if (entry.itemId !== null && hooks.beforeSend !== undefined) {
        let held: ChannelResult<{ choices: string[] }>;
        try {
          held = hooks.beforeSend(entry);
        } catch (error: unknown) {
          held = { ok: false, reason: error instanceof Error ? error.message : String(error) };
        }
        if (!held.ok) {
          report.lines.push({ key: entry.idempotencyKey, channel: entry.channel, state: 'queued', note: `held: ${held.reason}` });
          continue;
        }
        choices = held.value.choices;
      }

      const before = entry.attempts;
      advance(entry, 'sending');
      entry.attempts = before + 1;
      write(entry);

      const edit = entry.editMessageId !== null;
      const kind: ChannelIntentKind = edit ? 'edit' : choices !== null && promptForm(entry.channel, choices) === 'buttons' ? 'buttons' : 'text';
      const intent: ChannelOutboundIntent = {
        kind,
        idempotencyKey: entry.idempotencyKey,
        conversationId: entry.conversationId,
        text: entry.text,
        itemId: kind === 'buttons' ? entry.itemId : null,
        choices: kind === 'buttons' ? choices : null,
        editMessageId: edit ? entry.editMessageId : null,
        editSuffix: edit ? entry.editSuffix : null,
        editForm: edit ? entry.editForm : null,
        threadId: edit ? null : threadOf(entry, listed),
        chatThreadId: edit ? null : entry.chatThreadId ?? null,
      };

      let result: ChannelSendResult;
      try {
        result = await transport.send(intent);
      } catch (error: unknown) {
        // A send that threw may already have reached the platform.
        result = {
          ok: false,
          error: {
            kind: 'send-threw',
            message: error instanceof Error ? error.message : String(error),
            unsupported: false,
            retryable: false,
            sentBeforeError: true,
          },
        };
      }

      // A platform can report one chunk failed while a later chunk is still posting, so the entry on disk is read again before the send's own result is written.
      const settled = readQueueEntry(input.stateRoot, input.identity, entry.idempotencyKey);
      const onDisk = settled.ok ? settled.value : null;
      if (onDisk !== null && onDisk.state === 'failed' && onDisk.error?.kind === 'platform-failed') {
        // The platform's own report is the outcome, so the send's result never overwrites it.
        report.lines.push({ key: onDisk.idempotencyKey, channel: onDisk.channel, state: 'failed', note: onDisk.error?.message ?? null });
        report.failed += 1;
        continue;
      }

      if (result.ok) {
        advance(entry, 'delivered');
        entry.error = null;
        entry.nextAttemptAt = null;
        // The ids are kept so a later message of the run threads under them and an answer can rewrite the prompt in place.
        entry.platformMessageIds = [...result.receipt.platformMessageIds];
      } else {
        const error = result.error;
        // The stored error is the five fields alone, so a provider wait is read and never written.
        entry.error = {
          kind: error.kind,
          message: error.message,
          unsupported: error.unsupported,
          retryable: error.retryable,
          sentBeforeError: error.sentBeforeError,
        };
        if (error.sentBeforeError) {
          // One entry covers every chunk, so a retry would send a landed chunk twice.
          advance(entry, 'unknown');
          entry.nextAttemptAt = null;
          report.unknown.push(entry);
        } else if (DRAIN_REFUSALS.includes(error.kind)) {
          // The transport itself is unreachable, so no later entry could go out either.
          advance(entry, 'queued');
          entry.attempts = before;
          entry.nextAttemptAt = now.toISOString();
          report.refusal = { reason: error.kind, detail: error.message };
          write(entry);
          report.lines.push({ key: entry.idempotencyKey, channel: entry.channel, state: entry.state, note: error.message });
          break;
        } else if (error.retryable && entry.attempts < MAX_ATTEMPTS) {
          const wait = (error as SendErrorWithWait).retryAfterMs;
          const retryAfterMs = typeof wait === 'number' && Number.isFinite(wait) && wait >= 0 ? wait : 0;
          advance(entry, 'queued');
          entry.nextAttemptAt = new Date(now.getTime() + Math.max(BACKOFF_MS[entry.attempts], retryAfterMs)).toISOString();
        } else {
          advance(entry, 'failed');
          entry.nextAttemptAt = null;
          report.failed += 1;
          if (entry.itemId !== null) {
            try {
              hooks.afterFailed?.(entry);
            } catch {
              // The entry is already failed, so a hook that throws must not stop the pass.
            }
          }
        }
      }

      write(entry);
      if (entry.state === 'delivered' || entry.state === 'failed' || entry.state === 'unknown') {
        if (recordOutcome(input.stateRoot, input.identity, entry)) recorded = true;
      }
      report.lines.push({
        key: entry.idempotencyKey,
        channel: entry.channel,
        state: entry.state,
        note: entry.error?.message ?? null,
      });
    } finally {
      releaseClaim(input.stateRoot, input.identity, entry.idempotencyKey);
    }
  }

  // One stamp per pass, so a status index sees the queue transitions.
  if (recorded) writeGenerationStamp(input.stateRoot, input.identity);
  return report;
}

// ───────────────────────────────────────────────────────────────────
// 6. SENT RECORDS AND A LATE PLATFORM FAILURE
// ───────────────────────────────────────────────────────────────────

/** One delivered send, kept so a platform message id names its queue key later. */
export interface SentRecord {
  schemaVersion: 1;
  channel: ChannelName;
  platformMessageId: string;
  idempotencyKey: string;
  sentAt: string;
}

/**
 * The sent record file of one platform message. The provider id is hashed, so
 * no provider id reaches a path.
 */
export function sentRecordFile(stateRoot: string, identity: string, channel: ChannelName, platformMessageId: string): string {
  return join(channelFolder(stateRoot, identity), 'sent', channel, `${createHash('sha256').update(platformMessageId).digest('hex')}.json`);
}

/**
 * Record that one platform message id belongs to one queue key.
 *
 * The same message id always names the same key, so an existing file is
 * overwritten rather than refused.
 */
export function writeSentRecord(input: {
  stateRoot: string;
  identity: string;
  channel: ChannelName;
  platformMessageId: string;
  key: string;
  now?: Date;
}): void {
  ensureChannelState(input.stateRoot, input.identity);
  const record: SentRecord = {
    schemaVersion: 1,
    channel: input.channel,
    platformMessageId: input.platformMessageId,
    idempotencyKey: input.key,
    sentAt: (input.now ?? new Date()).toISOString(),
  };
  writeStateFile(sentRecordFile(input.stateRoot, input.identity, input.channel, input.platformMessageId), record);
}

/**
 * Move a delivered or sending entry to failed on the platform's own later report.
 *
 * A platform may accept a send and report it failed afterwards, so this is the
 * one move out of delivered. A sending entry moves too, because a platform can
 * report one chunk failed while a later chunk is still posting. A second report
 * for the same id moves nothing, because the entry is no longer delivered or
 * sending.
 *
 * @returns The key the message id named, whether the entry moved, the item the
 *   entry answered and the conversation the entry was sent to.
 */
export function failDeliveredEntry(input: {
  stateRoot: string;
  identity: string;
  channel: ChannelName;
  platformMessageId: string;
  detail: string;
  now?: Date;
}): ChannelResult<{ key: string | null; moved: boolean; itemId: string | null; conversationId: string | null }> {
  const now = input.now ?? new Date();
  const nothing: ChannelResult<{ key: string | null; moved: boolean; itemId: string | null; conversationId: string | null }> = {
    ok: true,
    value: { key: null, moved: false, itemId: null, conversationId: null },
  };

  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(sentRecordFile(input.stateRoot, input.identity, input.channel, input.platformMessageId), 'utf8'));
  } catch {
    return nothing;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return nothing;
  const fields = parsed as Record<string, unknown>;
  if (typeof fields.idempotencyKey !== 'string' || fields.channel !== input.channel) return nothing;

  const key = fields.idempotencyKey;
  const read = readQueueEntry(input.stateRoot, input.identity, key);
  if (!read.ok) return read;
  const entry = read.value;
  if (entry.channel !== input.channel || (entry.state !== 'delivered' && entry.state !== 'sending')) {
    return { ok: true, value: { key, moved: false, itemId: entry.itemId, conversationId: entry.conversationId } };
  }

  // This is the one move out of delivered or sending, because only the platform's own later report can say a message never arrived.
  entry.state = 'failed';
  entry.nextAttemptAt = null;
  entry.error = {
    kind: 'platform-failed',
    message: input.detail,
    unsupported: false,
    retryable: false,
    sentBeforeError: false,
  };
  entry.updatedAt = now.toISOString();
  writeStateFile(queueEntryFile(input.stateRoot, input.identity, key), entry);

  if (recordOutcome(input.stateRoot, input.identity, entry)) writeGenerationStamp(input.stateRoot, input.identity, now);

  return { ok: true, value: { key, moved: true, itemId: entry.itemId, conversationId: entry.conversationId } };
}
