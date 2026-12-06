// ───────────────────────────────────────────────────────────────────
// MODULE: Needs-You Items
// ───────────────────────────────────────────────────────────────────
//
// An unattended run that needs a human decision ends instead of waiting,
// and leaves one item the operator answers later. The item lives under the
// user-level state root so a run can neither forge nor clear one. Its state
// (open, answered, expired) is derived from its fields every time it is
// read and never stored, so it can never disagree with them.

import { randomBytes } from 'node:crypto';
import { chmodSync, closeSync, existsSync, linkSync, openSync, readdirSync, readFileSync, renameSync, statSync, unlinkSync, writeSync } from 'node:fs';
import { join } from 'node:path';

import { writeStateAtomic } from '../../../system-deep-loop/runtime/lib/deep-loop/atomic-state.js';
import { ACTION_MAX, ALL_ACTION_KINDS } from './action-kind.js';
import { ACTOR_PATTERN } from './actor.js';
import { decideApproval, GRANT_RUNGS } from './approval-ladder.js';
import { CHANNEL_NAMES } from './channel.js';
import { IDENTITY_PATTERN } from './repo-config.js';
import { ANSWER_SOURCE, buildRequest } from './request-record.js';
import { ensureIdentityState, identityStatePaths, isSafeSegment, needsYouFile, readLiveGrant, writeGenerationStamp } from './state-root.js';

import type { ActionKind } from './action-kind.js';
import type { ApprovalDecision, GrantRung } from './approval-ladder.js';
import type { ChannelName } from './channel.js';
import type { Result } from './repo-config.js';
import type { QueuedRequest } from './request-record.js';
import type { EnqueueResult } from './request-queue.js';
import type { StandingGrant } from './state-root.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES
// ───────────────────────────────────────────────────────────────────

/** The scopes an answer may carry. A missing scope reads as once, never as an allow beyond this run. */
export const ANSWER_SCOPES = ['once', 'deny'] as const;
/** One of the scopes an answer may carry. */
export type AnswerScope = (typeof ANSWER_SCOPES)[number];

/** Where a stored answer came from: the host's terminal, or a chat transport by name. */
export type AnswerOrigin = 'terminal' | `channel:${ChannelName}`;

/**
 * Whether a value names a surface an answer may record.
 *
 * @param value - The value to check.
 * @returns True for the terminal and for a chat transport by name, false for everything else, a bare channel included.
 */
export function isAnswerOrigin(value: unknown): value is AnswerOrigin {
  if (value === 'terminal') return true;
  if (typeof value !== 'string' || !value.startsWith('channel:')) return false;
  return (CHANNEL_NAMES as readonly string[]).includes(value.slice('channel:'.length));
}

/**
 * The review kinds an item may carry. An absent or null kind reads as decision.
 * A failure notice tells the operator a bot's run failed, holds no bot and is answered only by dismissing it.
 */
export const ITEM_KINDS = ['decision', 'memory-proposal', 'skill-proposal', 'failure-notice'] as const;
/** One of the review kinds an item may carry. */
export type ItemKind = (typeof ITEM_KINDS)[number];
/** The four types a memory proposal may name, the same four a memory entry carries. */
export const PROPOSAL_TYPES = ['user', 'general', 'feedback', 'reference'] as const;
/** The longest fact a memory proposal may carry, the memory entry's own text bound. */
export const PROPOSAL_FACT_MAX = 400;

/** An operator's answer to an item, with who gave it and the scope it carries. */
export interface NeedsYouAnswer {
  text: string;
  answeredAt: string;
  /** Who answered, by name. Null on an answer stored before answers named anyone. */
  by?: string | null;
  /** once or deny. An answer stored without one reads as once. */
  scope?: AnswerScope;
  /** Where the answer came from. Absent on an answer stored before answers named their surface, or given by a caller that named no channel. */
  surface?: AnswerOrigin;
  /** The standing grant that answered for the operator. Absent, never null, on an answer a person gave. */
  grantId?: string;
}

/**
 * What an item asks approval for and what its answer granted. The first three
 * keys are set when the item is written, the last three stay null until it is
 * answered.
 */
export interface NeedsYouGrant {
  /** The kind of action the question asks about, a different vocabulary from the item's own kind. */
  kind: ActionKind;
  /** The question clipped to 120 characters, never the answer. */
  action: string;
  /** The ladder rung that made the bot ask. */
  rung: GrantRung;
  /** Equal to answer.scope, written in the same write. */
  scope: AnswerScope | null;
  /** Equal to answer.by. */
  grantedBy: string | null;
  /** Equal to answer.answeredAt. */
  grantedAt: string | null;
}

/** A parked question an operator answers later, with the run it came from and the answer it holds. */
export interface NeedsYouItem {
  /** The parked run's id, so one run writes at most one item. */
  id: string;
  runId: string;
  botId: string;
  identity: string;
  question: string;
  options: string[] | null;
  createdAt: string;
  expiresAt: string;
  evidence: string[];
  /** The exact prompt the parked run was dispatched with, so a resumed run continues it. */
  prompt: string;
  /** The spec folder the parked run was bound to; the resumed run binds the same one. */
  specFolder: string | null;
  answer: NeedsYouAnswer | null;
  /** Set once an answer has enqueued its resume request. */
  resumeRequestId: string | null;
  /** The review kind. Absent or null reads as decision. */
  kind?: ItemKind | null;
  /** The entry type a memory proposal names. Null or absent on every other kind. */
  proposalType?: (typeof PROPOSAL_TYPES)[number] | null;
  /** The fact a memory proposal asks to store, at most 400 characters. Null or absent on every other kind. */
  proposalFact?: string | null;
  /** The bot whose memory file a confirmed proposal appends to. Null or absent on every other kind. */
  proposalBotId?: string | null;
  /** What the item asks approval for. Absent or null on an item written before items carried one. */
  grants?: NeedsYouGrant | null;
  /** The conversation the parked run came from, so its resumed answer is appended there. Absent or null on a run from no conversation. */
  conversationId?: string | null;
  /** The chat the parked run answers, `<channel>:<chat>[#<thread>]`, so the resumed run tells that chat alone. Absent or null on a run no chat started. */
  replyTarget?: string | null;
  /** The chat message the parked run answers, checked before the resumed reply is appended. Absent or null on a run from no chat message. */
  askedMessageId?: string | null;
}

/** The state an item derives from its fields: open, answered or expired. */
export type NeedsYouState = 'open' | 'answered' | 'expired';

const ITEM_KEYS = [
  'id',
  'runId',
  'botId',
  'identity',
  'question',
  'options',
  'createdAt',
  'expiresAt',
  'evidence',
  'prompt',
  'specFolder',
  'answer',
  'resumeRequestId',
  'kind',
  'proposalType',
  'proposalFact',
  'proposalBotId',
  'grants',
  'conversationId',
  'replyTarget',
  'askedMessageId',
] as const;

const GRANT_KEYS = ['kind', 'action', 'rung', 'scope', 'grantedBy', 'grantedAt'] as const;

const DAY_MS = 24 * 60 * 60 * 1000;

// ───────────────────────────────────────────────────────────────────
// 2. VALIDATION & STATE
// ───────────────────────────────────────────────────────────────────

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nonEmptyString(value: unknown): value is string {
  return typeof value === 'string' && value !== '';
}

function isInstant(value: unknown): value is string {
  return typeof value === 'string' && !Number.isNaN(Date.parse(value));
}

function isStringList(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((entry) => typeof entry === 'string');
}

/**
 * Check a grant. The first three keys are set when the item is written and the
 * last three stay null until it is answered, so a grant that names a scope
 * with no actor is a torn record and is refused. When the item is answered the
 * grant's scope must equal the answer's, because the two are written in one
 * write. A grant still born open on an answered item is refused too, since a
 * writer that bypassed that write would leave it unstamped.
 *
 * @param grants - The grant as stored, or null on an item written before items carried one.
 * @param answer - The item's answer, so a stored grant can be checked against it.
 * @returns True when the grant is absent or every check passes.
 */
function validGrant(grants: unknown, answer: unknown): boolean {
  if (grants === null) return true;
  if (!isPlainObject(grants)) return false;
  if (Object.keys(grants).some((key) => !(GRANT_KEYS as readonly string[]).includes(key))) return false;
  if (!(ALL_ACTION_KINDS as readonly unknown[]).includes(grants.kind)) return false;
  if (typeof grants.action !== 'string' || grants.action.length < 1 || grants.action.length > ACTION_MAX) return false;
  if (!(GRANT_RUNGS as readonly unknown[]).includes(grants.rung)) return false;
  if (grants.scope !== null && !(ANSWER_SCOPES as readonly unknown[]).includes(grants.scope)) return false;
  if (grants.grantedBy !== null && !nonEmptyString(grants.grantedBy)) return false;
  if (grants.grantedAt !== null && !isInstant(grants.grantedAt)) return false;
  const written = [grants.scope, grants.grantedBy, grants.grantedAt];
  if (written.some((value) => value === null) && written.some((value) => value !== null)) return false;
  if (isPlainObject(answer) && grants.scope !== (answer.scope ?? 'once')) return false;
  return true;
}

/**
 * Check an item's fields. An item that carries a stored state field is
 * rejected, because state is only ever derived.
 *
 * @returns The item, or a refusal naming the first bad field.
 */
export function validateNeedsYouItem(raw: unknown): Result<NeedsYouItem> {
  if (!isPlainObject(raw)) return { ok: false, reason: 'item-invalid', detail: 'expected an object' };
  const unknown = Object.keys(raw).find((key) => !(ITEM_KEYS as readonly string[]).includes(key));
  if (unknown !== undefined) return { ok: false, reason: 'unknown-key', detail: unknown };

  for (const key of ['id', 'runId', 'botId', 'identity', 'question', 'prompt'] as const) {
    if (!nonEmptyString(raw[key])) return { ok: false, reason: 'item-field-invalid', detail: key };
  }
  if (raw.id !== raw.runId) return { ok: false, reason: 'item-id-not-run-id' };
  if (!isSafeSegment(raw.id as string)) return { ok: false, reason: 'item-id-invalid' };
  if (!IDENTITY_PATTERN.test(raw.identity as string)) return { ok: false, reason: 'identity-invalid' };
  for (const key of ['createdAt', 'expiresAt'] as const) {
    if (!isInstant(raw[key])) return { ok: false, reason: 'item-field-invalid', detail: key };
  }
  if (raw.options !== null && !isStringList(raw.options)) {
    return { ok: false, reason: 'item-field-invalid', detail: 'options' };
  }
  if (!isStringList(raw.evidence)) return { ok: false, reason: 'item-field-invalid', detail: 'evidence' };
  if (raw.specFolder !== null && !nonEmptyString(raw.specFolder)) {
    return { ok: false, reason: 'item-field-invalid', detail: 'specFolder' };
  }
  if (raw.answer !== null) {
    const answer = raw.answer;
    if (!isPlainObject(answer) || typeof answer.text !== 'string' || !isInstant(answer.answeredAt)) {
      return { ok: false, reason: 'item-field-invalid', detail: 'answer' };
    }
    if (answer.by !== undefined && answer.by !== null && !(typeof answer.by === 'string' && ACTOR_PATTERN.test(answer.by))) {
      return { ok: false, reason: 'item-field-invalid', detail: 'answer.by' };
    }
    if (answer.scope !== undefined && !(ANSWER_SCOPES as readonly unknown[]).includes(answer.scope)) {
      return { ok: false, reason: 'item-field-invalid', detail: 'answer.scope' };
    }
    if (answer.surface !== undefined && !isAnswerOrigin(answer.surface)) {
      return { ok: false, reason: 'item-field-invalid', detail: 'answer.surface' };
    }
    if (answer.grantId !== undefined && !(typeof answer.grantId === 'string' && isSafeSegment(answer.grantId))) {
      return { ok: false, reason: 'item-field-invalid', detail: 'answer.grantId' };
    }
  }
  if (raw.resumeRequestId !== null && !nonEmptyString(raw.resumeRequestId)) {
    return { ok: false, reason: 'item-field-invalid', detail: 'resumeRequestId' };
  }
  if (raw.kind !== undefined && raw.kind !== null && !(ITEM_KINDS as readonly unknown[]).includes(raw.kind)) {
    return { ok: false, reason: 'item-field-invalid', detail: 'kind' };
  }
  if (raw.proposalType !== undefined && raw.proposalType !== null && !(PROPOSAL_TYPES as readonly unknown[]).includes(raw.proposalType)) {
    return { ok: false, reason: 'item-field-invalid', detail: 'proposalType' };
  }
  if (raw.proposalFact !== undefined && raw.proposalFact !== null) {
    const fact = raw.proposalFact;
    if (!nonEmptyString(fact) || fact.length > PROPOSAL_FACT_MAX) {
      return { ok: false, reason: 'item-field-invalid', detail: 'proposalFact' };
    }
  }
  if (raw.proposalBotId !== undefined && raw.proposalBotId !== null) {
    const botId = raw.proposalBotId;
    if (typeof botId !== 'string' || !isSafeSegment(botId)) {
      return { ok: false, reason: 'item-field-invalid', detail: 'proposalBotId' };
    }
  }
  if (raw.kind === 'memory-proposal') {
    for (const key of ['proposalType', 'proposalFact', 'proposalBotId'] as const) {
      if (raw[key] === undefined || raw[key] === null) {
        return { ok: false, reason: 'item-field-invalid', detail: key };
      }
    }
  }
  if (raw.conversationId !== undefined && raw.conversationId !== null && !(typeof raw.conversationId === 'string' && isSafeSegment(raw.conversationId))) {
    return { ok: false, reason: 'item-field-invalid', detail: 'conversationId' };
  }
  for (const key of ['replyTarget', 'askedMessageId'] as const) {
    if (raw[key] !== undefined && raw[key] !== null && !(typeof raw[key] === 'string' && raw[key] !== '')) {
      return { ok: false, reason: 'item-field-invalid', detail: key };
    }
  }
  if (raw.grants !== undefined && !validGrant(raw.grants, raw.answer)) {
    return { ok: false, reason: 'item-field-invalid', detail: 'grants' };
  }
  return { ok: true, value: raw as unknown as NeedsYouItem };
}

/**
 * An item's review kind. A stored item keeps whatever it holds, and absent or
 * null reads as kind: 'decision'.
 */
export function itemKind(item: Pick<NeedsYouItem, 'kind'>): ItemKind {
  return item.kind ?? 'decision';
}

/**
 * Derive an item's state. An answer wins; an unanswered item past its
 * expiry is expired and is never answered automatically.
 *
 * @param item - The item.
 * @param now - The instant to judge at; defaults to now.
 */
export function needsYouState(item: Pick<NeedsYouItem, 'answer' | 'expiresAt'>, now: Date = new Date()): NeedsYouState {
  if (item.answer !== null) return 'answered';
  return now.getTime() >= Date.parse(item.expiresAt) ? 'expired' : 'open';
}

/**
 * The expiry instant for an item created at `createdAt`.
 *
 * @param expiryDays - The repository's `needsYou.expiryDays`.
 */
export function needsYouExpiry(createdAt: Date, expiryDays: number): string {
  return new Date(createdAt.getTime() + expiryDays * DAY_MS).toISOString();
}

// ───────────────────────────────────────────────────────────────────
// 3. WRITE & READ
// ───────────────────────────────────────────────────────────────────

/**
 * Validate and write an item by temp file and rename to
 * `<state root>/<identity key>/needs-you/<item id>.json`.
 *
 * @returns The item file path, or the validation refusal; nothing is written on a refusal.
 */
export function writeNeedsYouItem(stateRoot: string, item: NeedsYouItem): Result<string> {
  const valid = validateNeedsYouItem(item);
  if (!valid.ok) return valid;
  ensureIdentityState(stateRoot, item.identity);
  const path = needsYouFile(stateRoot, item.identity, item.id);
  writeStateAtomic(path, item);
  return { ok: true, value: path };
}

/** A stored answer with its optional fields filled in. The surface stays absent when none was stored. */
export type NormalizedAnswer = Required<Omit<NeedsYouAnswer, 'surface' | 'grantId'>> & Pick<NeedsYouAnswer, 'surface' | 'grantId'>;

/**
 * Fill in an answer's optional fields. A read never rewrites the file on disk,
 * so an answer stored before answers named anyone, or before a scope existed,
 * keeps its stored shape and reads here as `by: null` and `scope: 'once'`. The
 * surface is added only when one was stored, so an answer that named none
 * reads with no surface key at all.
 */
export function normalizeAnswer(answer: NeedsYouAnswer): NormalizedAnswer {
  return {
    text: answer.text,
    answeredAt: answer.answeredAt,
    by: answer.by ?? null,
    scope: answer.scope ?? 'once',
    ...(typeof answer.surface === 'string' ? { surface: answer.surface } : {}),
    ...(typeof answer.grantId === 'string' ? { grantId: answer.grantId } : {}),
  };
}

/**
 * Read one item back. A missing grant reads as null, so an item written before
 * items carried one reads the same shape as a fresh one.
 *
 * @returns The item, or a refusal (`item-missing`, `item-unreadable`, a validation reason).
 */
export function readNeedsYouItem(stateRoot: string, identity: string, itemId: string): Result<NeedsYouItem> {
  const path = needsYouFile(stateRoot, identity, itemId);
  let text: string;
  try {
    text = readFileSync(path, 'utf8');
  } catch (error: unknown) {
    const code = (error as NodeJS.ErrnoException | null)?.code;
    if (code === 'ENOENT') return { ok: false, reason: 'item-missing' };
    return { ok: false, reason: 'item-unreadable', detail: code ?? 'unknown error' };
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return { ok: false, reason: 'item-invalid', detail: 'not valid JSON' };
  }
  const valid = validateNeedsYouItem(parsed);
  if (!valid.ok) return valid;
  return {
    ok: true,
    value: {
      ...valid.value,
      answer: valid.value.answer === null ? null : normalizeAnswer(valid.value.answer),
      grants: valid.value.grants ?? null,
    },
  };
}

// ───────────────────────────────────────────────────────────────────
// 4. LISTING, HOLD & RESUME
// ───────────────────────────────────────────────────────────────────

/** An item read back with its state derived at one instant. */
export interface NeedsYouListing {
  item: NeedsYouItem;
  state: NeedsYouState;
}

/**
 * List every readable item of one identity with its derived state, oldest
 * first. A damaged item file is skipped and named, never fatal, so one bad
 * file cannot hide the rest of the inbox. Only a missing folder means no
 * items; a folder that exists but cannot be listed is reported, because an
 * empty answer there would hide every open item.
 *
 * @returns The listings, the ids of files that did not read, and the error
 *   code when the folder could not be listed (null otherwise).
 */
export function listNeedsYouItems(
  stateRoot: string,
  identity: string,
  now: Date = new Date(),
): { items: NeedsYouListing[]; unreadable: string[]; listError: string | null } {
  const folder = identityStatePaths(stateRoot, identity).needsYou;
  let names: string[];
  try {
    names = readdirSync(folder);
  } catch (error: unknown) {
    const code = (error as NodeJS.ErrnoException | null)?.code;
    if (code === 'ENOENT') return { items: [], unreadable: [], listError: null };
    return { items: [], unreadable: [], listError: typeof code === 'string' ? code : 'unknown error' };
  }
  const items: NeedsYouListing[] = [];
  const unreadable: string[] = [];
  for (const name of names) {
    if (!name.endsWith('.json')) continue;
    const id = name.slice(0, -'.json'.length);
    if (!isSafeSegment(id)) continue;
    const read = readNeedsYouItem(stateRoot, identity, id);
    if (!read.ok) {
      unreadable.push(id);
      continue;
    }
    items.push({ item: read.value, state: needsYouState(read.value, now) });
  }
  items.sort((a, b) => Date.parse(a.item.createdAt) - Date.parse(b.item.createdAt));
  return { items, unreadable, listError: null };
}

/**
 * The item that holds a bot: unanswered and not past its expiry. An answered
 * or expired item holds nothing, so no item can hold a bot past its expiry.
 *
 * @returns The oldest open item of the bot, or null.
 */
export function openItemForBot(
  stateRoot: string,
  identity: string,
  botId: string,
  now: Date = new Date(),
): NeedsYouItem | null {
  const open = listNeedsYouItems(stateRoot, identity, now).items.find(
    (listing) => listing.item.botId === botId && listing.state === 'open',
  );
  return open?.item ?? null;
}

/** What holds a bot: an open item, item files that do not read and may be its own, or a folder that cannot be listed. */
export type BotHold =
  | { kind: 'open'; item: NeedsYouItem }
  | { kind: 'unreadable'; itemIds: string[] }
  | { kind: 'unlistable'; code: string };

/** The bot id a damaged item file still names, when its JSON parses that far. */
function peekBotId(stateRoot: string, identity: string, itemId: string): string | null {
  try {
    const parsed = JSON.parse(readFileSync(needsYouFile(stateRoot, identity, itemId), 'utf8')) as { botId?: unknown };
    return typeof parsed.botId === 'string' ? parsed.botId : null;
  } catch {
    return null;
  }
}

/**
 * Decide whether a bot is held. An open item of the bot holds it. An item
 * file that does not read holds it too, unless the file still names another
 * bot: an item's file name is its run id and never names the bot, so a damaged
 * item that might be this bot's must hold, the same way a damaged stop switch
 * still stops. A folder that cannot be listed holds every bot for the same
 * reason. A hold that fails open would let a bot run past a question.
 *
 * @returns The hold, or null when nothing holds the bot.
 */
export function holdForBot(stateRoot: string, identity: string, botId: string, now: Date = new Date()): BotHold | null {
  const { items, unreadable, listError } = listNeedsYouItems(stateRoot, identity, now);
  // Any item in a folder that cannot be listed may be this bot's open question.
  if (listError !== null) return { kind: 'unlistable', code: listError };
  const open = items.find((listing) => {
    // A review item asks about a fact or a draft and never about the bot's own work, so it holds no bot and needs no resume.
    const kind = itemKind(listing.item);
    return kind === 'decision' && listing.item.botId === botId && listing.state === 'open';
  });
  if (open !== undefined) return { kind: 'open', item: open.item };
  const mine = unreadable.filter((itemId) => {
    const named = peekBotId(stateRoot, identity, itemId);
    return named === null || named === botId;
  });
  return mine.length > 0 ? { kind: 'unreadable', itemIds: mine } : null;
}

/**
 * Whether a resume request has still to run: it sits in the watched folder or
 * is claimed. A request id that is not a safe name cannot be looked up, so it
 * counts as still to run, the side that keeps the answered work.
 */
export function resumeRequestPending(stateRoot: string, identity: string, requestId: string): boolean {
  if (!isSafeSegment(requestId)) return true;
  const folders = identityStatePaths(stateRoot, identity).requests;
  return existsSync(join(folders.inbox, `${requestId}.json`)) || existsSync(join(folders.claimed, `${requestId}.json`));
}

/**
 * An answered item of the bot whose resume has not run: no resume request
 * recorded yet, or its request still queued or claimed. While one exists the
 * bot's other unattended runs wait, because a run started in between could
 * take the lease the resume needs, or park a new question that then refuses
 * the resume, and either way the answered work would never continue.
 *
 * @returns The oldest such item, or null.
 */
export function itemAwaitingResume(stateRoot: string, identity: string, botId: string, now: Date = new Date()): NeedsYouItem | null {
  const waiting = listNeedsYouItems(stateRoot, identity, now).items.find(({ item, state }) => {
    // A review item asks about a fact or a draft and never about the bot's own work, so it holds no bot and needs no resume.
    const kind = itemKind(item);
    return (
      kind === 'decision' &&
      item.botId === botId &&
      state === 'answered' &&
      (item.resumeRequestId === null || resumeRequestPending(stateRoot, identity, item.resumeRequestId))
    );
  });
  return waiting?.item ?? null;
}

/** What a denied grant tells the resumed run, so a refusal is never read as a go-ahead. */
const DECLINED_INSTRUCTION = 'The operator declined this action. Do not do it and do not reach the same result another way. Say in your output that it was not done, and carry on only with work that does not need it.';

/**
 * The prompt of a run resumed after an answer: the parked run's own prompt,
 * then the question and the answer. The parked prompt already names the bound
 * spec folder, so the resumed run binds the same one. When the item carries a
 * grant the prompt also names the scope the operator granted. A denial tells
 * the run not to do the declined action and not to reach the same result
 * another way. An item with no grant gets exactly the prompt it got before.
 *
 * @returns The prompt, or `item-not-answered` for an item with no answer.
 */
export function buildResumedPrompt(item: NeedsYouItem): Result<string> {
  if (item.answer === null) return { ok: false, reason: 'item-not-answered' };
  const lines = [
    item.prompt,
    '',
    'An earlier run of this bot stopped to ask the operator a question. The operator has answered it.',
    `Question: ${item.question}`,
  ];
  if (item.options !== null && item.options.length > 0) lines.push(`Options offered: ${item.options.join(' | ')}`);
  lines.push(`Answer: ${item.answer.text}`);
  const grant = item.grants ?? null;
  if (grant !== null && grant.scope !== null) lines.push(`Granted scope: ${grant.scope}`);
  if (grant !== null && grant.scope === 'deny') {
    lines.push(`Declined action: ${grant.action} (kind ${grant.kind})`, DECLINED_INSTRUCTION);
  } else {
    lines.push('Continue the work from where that run stopped, following the answer.');
  }
  return { ok: true, value: lines.join('\n') };
}

/** What the ladder decided for one question, and the live grant that answered it, if one did. */
export interface GrantCheck {
  decision: ApprovalDecision;
  grant: StandingGrant | null;
}

/**
 * Ask the ladder about one question of one bot, reading the live standing
 * grant for the question's kind first, so a grant stops the item asking.
 *
 * @returns The decision and the grant behind it, null when the bot asks.
 */
export function checkStandingGrant(stateRoot: string, identity: string, botId: string, kind: ActionKind, now: Date = new Date()): GrantCheck {
  const grant = readLiveGrant(stateRoot, identity, botId, kind, now);
  return { decision: decideApproval({ kind, grant }), grant };
}

/**
 * Settle a question a live standing grant answers. The item is written
 * answered `approve` by the operator who gave the grant, with scope once and
 * the grant's id, and its resume is queued the way an operator's answer queues
 * it, so the bot never waits on a question the operator already approved and a
 * reader can tell the grant answered it.
 *
 * The answer holds the item's lock, the one an operator's answer takes, and
 * reads the item again under it, so an operator who answered first keeps their
 * answer. A request or queue refusal after the answer is written puts the open
 * item back, so the operator still sees the question and any answer settles it.
 *
 * @returns The answered item naming its resume request, or the lock, read,
 *   write, request or queue refusal.
 */
export function answerByGrant(input: {
  stateRoot: string;
  item: NeedsYouItem;
  grant: StandingGrant;
  checkoutRoot: string;
  enqueue: (stateRoot: string, request: QueuedRequest) => Result<EnqueueResult>;
  now?: Date;
}): Result<NeedsYouItem> {
  const lock = acquireItemLock(input.stateRoot, input.item.identity, input.item.id);
  if (!lock.ok) return lock;
  try {
    return answerByGrantLocked(input);
  } finally {
    releaseItemLock(lock.value);
  }
}

/** Everything after the lock, so the read, the answer and its resume all happen while the lock is held. */
function answerByGrantLocked(input: {
  stateRoot: string;
  item: NeedsYouItem;
  grant: StandingGrant;
  checkoutRoot: string;
  enqueue: (stateRoot: string, request: QueuedRequest) => Result<EnqueueResult>;
  now?: Date;
}): Result<NeedsYouItem> {
  const now = input.now ?? new Date();
  const answeredAt = now.toISOString();
  const { grant } = input;
  const read = readNeedsYouItem(input.stateRoot, input.item.identity, input.item.id);
  if (!read.ok) return read;
  const item = read.value;
  if (item.answer !== null) return { ok: false, reason: 'item-answered-differently', detail: `answered at ${normalizeAnswer(item.answer).answeredAt}` };
  const answered: NeedsYouItem = { ...item, answer: { text: 'approve', answeredAt, by: grant.grantedBy, scope: 'once', grantId: grant.grantId }, grants: item.grants === undefined || item.grants === null ? null : { ...item.grants, scope: 'once', grantedBy: grant.grantedBy, grantedAt: answeredAt } };
  const written = writeNeedsYouItem(input.stateRoot, answered);
  if (!written.ok) return written;
  const request = buildRequest({ kind: 'resume', workflowId: item.botId, source: ANSWER_SOURCE, eventId: item.id, origin: `standing grant ${grant.grantId} for needs-you item ${item.id}`, conversationId: item.conversationId ?? null, delivery: item.replyTarget ?? null, target: { identity: item.identity, path: input.checkoutRoot }, now });
  // An answered item with no resume would hold the bot with no question left to answer, so a refusal here puts the open item back.
  if (!request.ok) return reopened(input.stateRoot, item, request);
  const sent = input.enqueue(input.stateRoot, request.value);
  if (!sent.ok) return reopened(input.stateRoot, item, sent);
  const resumed: NeedsYouItem = { ...answered, resumeRequestId: sent.value.requestId };
  const again = writeNeedsYouItem(input.stateRoot, resumed);
  if (!again.ok) return again;
  writeGenerationStamp(input.stateRoot, item.identity, now);
  return { ok: true, value: resumed };
}

/** Write the open item back after a refused resume and return that refusal, whatever the write-back did. */
function reopened(stateRoot: string, open: NeedsYouItem, refusal: { ok: false; reason: string; detail?: string }): Result<NeedsYouItem> {
  writeNeedsYouItem(stateRoot, open);
  return refusal;
}

// ───────────────────────────────────────────────────────────────────
// 5. ITEM LOCK
// ───────────────────────────────────────────────────────────────────

/** An answer holds the lock for milliseconds, so a lock older than this has no live owner. */
const LOCK_STALE_MS = 60_000;

/** How long an answer waits for a lock another answer holds before it is refused. */
const LOCK_WAIT_MS = 2_000;

/** How long a waiting answer pauses between attempts. */
const LOCK_POLL_MS = 50;

/** The lock one answer holds on one item. */
export interface ItemLock {
  path: string;
  nonce: string;
}

/** What a lock file holds, so a reclaimer can tell a live owner from a killed one. */
interface LockFile {
  pid: number;
  nonce: string;
  createdAt: string;
}

/** The lock file beside one item. */
function lockPath(stateRoot: string, identity: string, itemId: string): string {
  return join(identityStatePaths(stateRoot, identity).needsYou, `${itemId}.lock`);
}

/**
 * Whether a process is still running. The probe sends no signal, so it never touches the process.
 *
 * @returns True when the pid exists, including one this user may not signal.
 */
function pidAlive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error: unknown) {
    // A process this user may not signal still exists, so only a missing one reads as gone.
    return (error as NodeJS.ErrnoException | null)?.code === 'EPERM';
  }
}

/**
 * Read a lock file.
 *
 * @returns Null when the file is missing, `torn` when it exists but does not hold a lock, else its
 *   contents.
 */
function readLock(path: string): LockFile | null | 'torn' {
  let text: string;
  try {
    text = readFileSync(path, 'utf8');
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException | null)?.code === 'ENOENT') return null;
    throw error;
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return 'torn';
  }
  if (typeof parsed !== 'object' || parsed === null) return 'torn';
  const file = parsed as Partial<LockFile>;
  if (typeof file.pid !== 'number' || typeof file.nonce !== 'string' || typeof file.createdAt !== 'string') return 'torn';
  return { pid: file.pid, nonce: file.nonce, createdAt: file.createdAt };
}

/**
 * Wait without a busy loop. The wait blocks the thread and keeps answerItem synchronous, because
 * every caller depends on that.
 */
function pause(ms: number): void {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
}

/**
 * Take the item's lock, waiting a bounded time for another answer to release it.
 *
 * The lock is created exclusively, so one answer creates it and every other answer sees it held.
 * A lock whose owner is gone or whose age is past the stale bound is reclaimed by renaming it
 * aside, so a lock a killed process left behind never blocks the next answer.
 *
 * @returns The held lock, `item-unknown` when the item's folder is gone, or `item-busy` when a live
 *   answer still holds it after the wait.
 */
export function acquireItemLock(stateRoot: string, identity: string, itemId: string): Result<ItemLock> {
  const path = lockPath(stateRoot, identity, itemId);
  const nonce = randomBytes(16).toString('hex');
  const deadline = Date.now() + LOCK_WAIT_MS;
  for (;;) {
    let fd: number | null = null;
    try {
      fd = openSync(path, 'wx', 0o600);
    } catch (error: unknown) {
      const code = (error as NodeJS.ErrnoException | null)?.code;
      // No needs-you folder means no item to answer.
      if (code === 'ENOENT') return { ok: false, reason: 'item-unknown', detail: itemId };
      if (code !== 'EEXIST') throw error;
    }
    if (fd !== null) {
      const body: LockFile = { pid: process.pid, nonce, createdAt: new Date().toISOString() };
      try {
        writeSync(fd, JSON.stringify(body));
      } finally {
        closeSync(fd);
      }
      chmodSync(path, 0o600);
      const mine = readLock(path);
      if (mine !== null && mine !== 'torn' && mine.nonce === nonce) return { ok: true, value: { path, nonce } };
      // Another process won the race, so the loop decides again from the top.
      continue;
    }

    const held = readLock(path);
    if (held === null) continue;
    let stale = false;
    let staleNonce: string | null = null;
    let busyPid = 'unknown';
    let busySince = 'unknown';
    if (held === 'torn') {
      let mtime: number;
      try {
        mtime = statSync(path).mtimeMs;
      } catch (error: unknown) {
        if ((error as NodeJS.ErrnoException | null)?.code === 'ENOENT') continue;
        throw error;
      }
      busySince = new Date(mtime).toISOString();
      stale = Date.now() - mtime > LOCK_STALE_MS;
    } else {
      busyPid = String(held.pid);
      busySince = held.createdAt;
      const born = Date.parse(held.createdAt);
      // An unparsable createdAt cannot prove a live owner, so it counts as stale.
      stale = !pidAlive(held.pid) || Number.isNaN(born) || Date.now() - born > LOCK_STALE_MS;
      staleNonce = held.nonce;
    }

    if (stale) {
      const aside = `${path}.${nonce}.stale`;
      try {
        renameSync(path, aside);
      } catch (error: unknown) {
        // Another reclaimer moved it first, so the loop reads the path again.
        if ((error as NodeJS.ErrnoException | null)?.code === 'ENOENT') continue;
        throw error;
      }
      // Only the process whose rename succeeded retries the create, and the re-read after the create decides who holds it.
      const moved = readLock(aside);
      if (moved !== null && moved !== 'torn' && moved.nonce !== staleNonce) {
        // A fresh lock was created between the read and the rename, so it goes back where its owner expects it.
        try {
          linkSync(aside, path);
        } catch (error: unknown) {
          if ((error as NodeJS.ErrnoException | null)?.code !== 'EEXIST') throw error;
        }
      }
      try {
        unlinkSync(aside);
      } catch (error: unknown) {
        if ((error as NodeJS.ErrnoException | null)?.code !== 'ENOENT') throw error;
      }
      continue;
    }

    if (Date.now() >= deadline) return { ok: false, reason: 'item-busy', detail: `held by pid ${busyPid} since ${busySince}` };
    pause(LOCK_POLL_MS);
  }
}

/**
 * Release the lock, but only while it is still this answer's.
 *
 * A process whose lock was reclaimed must never delete the lock the next answer now holds, so the
 * file is read first and removed only when it still carries this lock's nonce.
 */
export function releaseItemLock(lock: ItemLock): void {
  const held = readLock(lock.path);
  if (held === null || held === 'torn' || held.nonce !== lock.nonce) return;
  try {
    unlinkSync(lock.path);
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException | null)?.code !== 'ENOENT') throw error;
  }
}
