// ───────────────────────────────────────────────────────────────────
// MODULE: Answer a Needs-You Item
// ───────────────────────────────────────────────────────────────────
//
// `bots answer` is how a parked run continues: it records the operator's
// answer on the item, then enqueues one `resume` request keyed by the item
// id, then advances the generation stamp. The answer is written before the
// enqueue, so by the time any drain claims the request the item no longer
// holds the bot and the resumed run is not refused. A crash between the two
// leaves an answered item with no request, and running the same answer again
// sends the request; because the key is the item id, sending it twice stores
// it once. The answer is checked for secret literals before it is stored,
// because it reaches the resumed run's prompt. An answer given with the
// no-resume option records the answer, writes the request id the resume would
// have had and queues nothing. A review item asks about a fact or a proposed
// skill rather than the bot's work, so its answer settles it in place and
// queues no run. A confirmed skill proposal also installs its reviewed draft
// into its skill folder, and a draft over the budget refuses before the answer
// is written, so an over-budget draft leaves the item open and writes nothing.
//
// The answer carries the name of whoever gave it and a scope of once or deny,
// and the parked run's record is stamped with that same name so a reader of
// the run learns who answered it. The name is resolved here from the argument
// the caller passes, never from a terminal, so a channel daemon or a test
// answers with no tty in sight. The answer writes its scope, its actor and its
// instant on the item's grant in the same write, and the no-resume option
// drops a resume still queued for the item. The scope always approves the item
// once and also writes a standing grant for the item's bot and action kind,
// which ends after the hours the caller names. It is refused on any item the
// question gate did not raise, so a review item, a fatigue question or a
// choice question never gains a grant, and the grant is written before the
// answer, so a refused grant leaves the item open.
//
// The item and the queue are found under `resolveEnv` when it is given; the
// secret check reads `env`. A library caller passes the job's environment
// from the installer's `jobEnv` as `resolveEnv`, so the answer and its
// request land where the scheduled jobs read them.

import { unlinkSync } from 'node:fs';
import { join } from 'node:path';

import { classifyAction, clipAction } from './action-kind.js';
import { resolveActor } from './actor.js';
import { decideApproval, grantScopeFor } from './approval-ladder.js';
import { isApprover } from './channel-link.js';
import { collectAllKnownSecrets, findSecretLiteral } from './dispatch.js';
import { appendMemoryEntry, botMemoryFile, checkMemoryAppend, readMemoryFile } from './memory.js';
import { acquireItemLock, ANSWER_SCOPES, isAnswerOrigin, itemKind, needsYouState, normalizeAnswer, readNeedsYouItem, releaseItemLock, writeNeedsYouItem } from './needs-you.js';
import { ANSWER_SOURCE, buildRequest, requestIdFor } from './request-record.js';
import { enqueueRequest, forgetSeenMarker, listInbox, queueContext, queueFolders, requestAwaitingRequeue } from './request-queue.js';
import { isFatigueQuestion } from './routine-state.js';
import { readRunRecord, writeRunRecord } from './run-record.js';
import { checkProposalDraft, claimProposalAnswer, DEFAULT_SKILLED_TREE, installProposalDraft, settleProposalAnswer } from './skill-proposal.js';
import { GRANT_MAX_HOURS, identityStatePaths, isSafeSegment, writeGenerationStamp, writeStandingGrant } from './state-root.js';

import type { KnownSecrets } from './dispatch.js';
import type { MemoryEntryInput } from './memory.js';
import type { AnswerOrigin, AnswerScope, NeedsYouGrant, NeedsYouItem } from './needs-you.js';
import type { Result } from './repo-config.js';
import type { EnqueueResult } from './request-queue.js';
import type { InstalledSkill } from './skill-proposal.js';
import type { StandingGrant } from './state-root.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES
// ───────────────────────────────────────────────────────────────────

/** Where an answer came from. A chat answer is checked against the roster, and the host's terminal is its own authority. */
export type AnswerSurface = 'terminal' | 'channel';

/** Every surface an answer may name. */
export const ANSWER_SURFACES: readonly AnswerSurface[] = ['terminal', 'channel'];

/** The scope that approves the item once and gives its bot a standing grant for the item's action kind. */
export const STANDING_SCOPE = 'always';

/** The arguments one answer takes. */
export interface AnswerInput {
  checkoutRoot: string;
  /** The Skilled tree whose `.skilled/skills` holds a skill proposal's target, the root the loader reads. Absent means the tree this runtime ships in. */
  skilledTree?: string;
  itemId: string;
  text: string;
  env?: NodeJS.ProcessEnv;
  /** The environment identity and the state root are resolved under; defaults to `env`. */
  resolveEnv?: NodeJS.ProcessEnv;
  now?: Date;
  /** The name to record as the answer's by, as --as or a channel gives it. Absent means the OS user. */
  actor?: string | null;
  /** True when the call runs under a scheduled fire, so the pinned operator may be the actor. */
  scheduled?: boolean;
  /**
   * The surface the answer came from, required with no default. terminal and channel:<name> are also stored on the
   * answer. Bare channel is checked as a chat answer and stores no surface. On channel an absent, unreadable or empty
   * roster refuses the answer, and on terminal it refuses nothing. A present roster must name the actor on both.
   */
  surface: AnswerSurface | AnswerOrigin;
  /** Once, deny or always. Absent records once, never an allow beyond this run. Always records once and writes a standing grant. */
  scope?: AnswerScope | typeof STANDING_SCOPE;
  /** How many hours a standing grant lasts, a whole number from 1 to `GRANT_MAX_HOURS`. Read only with the scope always. */
  expires?: number | null;
  /** False records the answer and queues nothing. Absent or true queues the resume. */
  resume?: boolean;
  /** Replaces the queue write; only tests use it. */
  enqueue?: typeof enqueueRequest;
}

/** What an answer returns. */
export interface AnswerResult {
  /** `reviewed` means the answer was recorded and no resume was queued. */
  status: EnqueueResult['status'] | 'reviewed';
  requestId: string;
  itemId: string;
  /** The review kind that settled the item, such as memory-proposal. Null when no review kind did. */
  kind: string | null;
  /** The skill a confirmed proposal installed, absent for every other answer. */
  installedSkill?: InstalledSkill;
  /** The standing grant an answer with the scope always wrote, absent for every other answer. */
  grant?: StandingGrant;
}

// ───────────────────────────────────────────────────────────────────
// 2. REVIEW KINDS
// ───────────────────────────────────────────────────────────────────

/** The answers a NO reads as. On a review item each one records the scope deny. */
const REVIEW_NO = new Set(['reject', 'deny', 'no', 'n']);

/** What one answer settles a review item to. */
type ReviewVerdict = 'confirm' | 'reject';

interface ReviewContext {
  stateRoot: string;
  identity: string;
  known: KnownSecrets;
  skilledTree: string;
}

/**
 * One kind of review item. The claim reads the answer before anything is written, so a text the
 * kind does not take leaves the item open. The precheck and the settle run around the answer's
 * write: the precheck refuses before the write so a refusal leaves the item open, and the settle
 * applies the effect after it, checking first whether the effect already landed.
 */
interface ReviewKind {
  kind: string;
  claim(item: NeedsYouItem, text: string): Result<{ verdict: ReviewVerdict; scope: AnswerScope }>;
  precheck(context: ReviewContext, item: NeedsYouItem, verdict: ReviewVerdict, by: string | null, now: Date): Result<null>;
  settle(context: ReviewContext, item: NeedsYouItem, verdict: ReviewVerdict, by: string | null, now: Date): Result<InstalledSkill | null>;
}

/**
 * The entry a confirmed proposal appends. The validator guarantees the three
 * proposal fields on this kind, so they are asserted rather than defaulted.
 * The entry also names the proposing run by id, so a reader of the memory file
 * learns which run raised the fact.
 */
function proposalEntry(item: NeedsYouItem, by: string | null, now: Date): MemoryEntryInput {
  return {
    type: item.proposalType as MemoryEntryInput['type'],
    date: now.toISOString().slice(0, 10),
    actor: by ?? 'unknown',
    source: `bot:${item.proposalBotId} (run ${item.runId})`,
    text: item.proposalFact as string,
    runId: item.runId,
  };
}

/**
 * Whether a confirm already landed. The source names the proposing run, so one
 * entry per run tells whether the append happened.
 */
function landed(path: string, source: string): boolean {
  return readMemoryFile(path).entries.some((entry) => entry.source === source);
}

/** A memory proposal: confirm appends the fact to the proposing bot's file, reject appends nothing. */
const MEMORY_PROPOSAL_REVIEW: ReviewKind = {
  kind: 'memory-proposal',
  claim(item, text) {
    const t = text.trim().toLowerCase();
    if (t === 'confirm') return { ok: true, value: { verdict: 'confirm', scope: 'once' } };
    if (REVIEW_NO.has(t)) return { ok: true, value: { verdict: 'reject', scope: 'deny' } };
    return { ok: false, reason: 'review-answer-invalid', detail: text };
  },
  precheck(context, item, verdict, by, now) {
    if (verdict === 'reject') return { ok: true, value: null };
    const path = botMemoryFile(context.stateRoot, context.identity, item.proposalBotId as string);
    if (!path.ok) return path;
    const entry = proposalEntry(item, by, now);
    if (landed(path.value, entry.source)) return { ok: true, value: null };
    const secret = findSecretLiteral(item.proposalFact as string, context.known);
    if (secret !== null) return { ok: false, reason: 'memory-secret', detail: secret.name };
    const checked = checkMemoryAppend(path.value, entry, { botId: item.proposalBotId });
    if (!checked.ok) return checked;
    return { ok: true, value: null };
  },
  settle(context, item, verdict, by, now) {
    if (verdict === 'reject') return { ok: true, value: null };
    const path = botMemoryFile(context.stateRoot, context.identity, item.proposalBotId as string);
    if (!path.ok) return path;
    const entry = proposalEntry(item, by, now);
    // The settle repeats the precheck because the file can fill between the two.
    if (landed(path.value, entry.source)) return { ok: true, value: null };
    const secret = findSecretLiteral(item.proposalFact as string, context.known);
    if (secret !== null) return { ok: false, reason: 'memory-secret', detail: secret.name };
    const appended = appendMemoryEntry(path.value, entry, { botId: item.proposalBotId });
    if (!appended.ok) return appended;
    return { ok: true, value: null };
  },
};

/**
 * A skill proposal: the answer records the decision beside the proposal and queues no run. The pin
 * is checked before the answer is written, so a target that changed since the proposal read it
 * refuses with the item still open. A proposal that does not read is no proposal, so the answer
 * still lands and settles nothing rather than refusing every answer on the item. A confirmed
 * proposal installs its reviewed draft into its skill folder, and a draft over the budget refuses
 * before the answer is written, so the item stays open and nothing is written.
 */
const SKILL_PROPOSAL_REVIEW: ReviewKind = {
  kind: 'skill-proposal',
  claim(item, text) {
    const t = text.trim().toLowerCase();
    if (t === 'confirm') return { ok: true, value: { verdict: 'confirm', scope: 'once' } };
    if (REVIEW_NO.has(t)) return { ok: true, value: { verdict: 'reject', scope: 'deny' } };
    return { ok: false, reason: 'review-answer-invalid', detail: text };
  },
  precheck(context, item, verdict) {
    const claimed = claimProposalAnswer({ stateRoot: context.stateRoot, identity: context.identity, skilledTree: context.skilledTree, item });
    if (!claimed.ok) return claimed;
    // A confirmed draft is size checked before the answer is written, so a refusal leaves the item open.
    if (verdict === 'confirm') {
      const checked = checkProposalDraft({ stateRoot: context.stateRoot, identity: context.identity, known: context.known, skilledTree: context.skilledTree, item });
      if (!checked.ok) return checked;
    }
    return { ok: true, value: null };
  },
  settle(context, item, verdict) {
    const settled = settleProposalAnswer({ stateRoot: context.stateRoot, identity: context.identity, item, decision: verdict });
    if (!settled.ok) return settled;
    if (verdict === 'reject') return { ok: true, value: null };
    const installed = installProposalDraft({ stateRoot: context.stateRoot, identity: context.identity, known: context.known, skilledTree: context.skilledTree, item });
    if (!installed.ok) return installed;
    return { ok: true, value: installed.value };
  },
};

/**
 * A failure notice: dismiss records that the operator has seen it, and settles nothing. It names a
 * failed run that is already closed, so no answer resumes anything.
 */
const FAILURE_NOTICE_REVIEW: ReviewKind = {
  kind: 'failure-notice',
  claim(_item, text) {
    if (text.trim().toLowerCase() === 'dismiss') return { ok: true, value: { verdict: 'confirm', scope: 'once' } };
    return { ok: false, reason: 'review-answer-invalid', detail: text };
  },
  precheck() { return { ok: true, value: null }; },
  settle() { return { ok: true, value: null }; },
};

const REVIEW_KINDS: readonly ReviewKind[] = [MEMORY_PROPOSAL_REVIEW, SKILL_PROPOSAL_REVIEW, FAILURE_NOTICE_REVIEW];

/** The review kind that claims an item by its kind, asked in order, or null for a plain decision. */
function reviewFor(item: NeedsYouItem): ReviewKind | null {
  const kind = itemKind(item);
  return REVIEW_KINDS.find((r) => r.kind === kind) ?? null;
}

// ───────────────────────────────────────────────────────────────────
// 3. ANSWER
// ───────────────────────────────────────────────────────────────────

/**
 * The roster class one surface argument names and the origin it stores, or null for a surface no caller may name.
 *
 * @param value - The surface argument as the caller gave it.
 * @returns The roster class and the origin to store, or null when the value names no surface.
 */
function resolveSurface(value: unknown): { kind: AnswerSurface; origin: AnswerOrigin | null } | null {
  if (value === 'terminal') return { kind: 'terminal', origin: 'terminal' };
  if (value === 'channel') return { kind: 'channel', origin: null };
  if (isAnswerOrigin(value) && value.startsWith('channel:')) return { kind: 'channel', origin: value };
  return null;
}

/**
 * The item's grant with the answer's scope, actor and instant written on it, so the grant and the
 * answer land in one write and cannot disagree. An item written before items carried a grant gets one
 * built from its question, and a question the classifier refuses keeps no grant.
 */
function answeredGrant(item: NeedsYouItem, scope: AnswerScope, by: string, at: string): NeedsYouGrant | null {
  let born = item.grants ?? null;
  if (born === null) {
    const classified = classifyAction(item.question);
    if (!classified.ok) return null;
    born = { kind: classified.value, action: clipAction(item.question), rung: decideApproval({ kind: classified.value }).rung, scope: null, grantedBy: null, grantedAt: null };
  }
  return { ...born, scope, grantedBy: by, grantedAt: at };
}

/**
 * Answer one needs-you item and enqueue the run that continues it.
 *
 * The answer records the resolved actor as its by and the scope it was given,
 * and the parked run's record is stamped with that same name. A repeat answer
 * is judged on its text and its scope, so the same words under a different
 * scope are a different answer.
 *
 * A review item, such as a memory proposal, takes confirm or reject instead of
 * free text. Its answer settles the item through the item's review kind and
 * returns `reviewed` with that kind, and it queues no run.
 *
 * The roster check comes before the lock: a present roster must name the actor on either surface, and on the channel surface a missing roster refuses too.
 *
 * @returns `enqueued`, or `duplicate` when the same answer was sent before,
 *   with the request id the item names. The no-resume option returns
 *   `reviewed` instead, with the request id the resume would have carried. A
 *   refusal is `answer-empty`, `scope-invalid`, `actor-invalid`,
 *   `surface-invalid`, `answer-not-approver`, `channel-roster-missing`,
 *   `item-unknown`, `item-busy`, `item-expired`,
 *   `item-answered-differently`, `answer-secret` (named by key, never by
 *   value), `review-answer-invalid`, `memory-full`, `memory-secret`,
 *   `proposal-stale`, `proposal-draft-missing`, `proposal-hidden-character`,
 *   `proposal-secret`, `skill-target-unsafe`, `skill-exists`,
 *   `skill-too-large`, `skill-unwritten` or a queue refusal. The scope
 *   always adds `grant-expiry-required`, `grant-expiry-over-cap`,
 *   `grant-answer-is-no`, `grant-item-unsupported`, `grant-kind-too-wide` and
 *   `grant-unwritten`.
 */
export function answerItem(input: AnswerInput): Result<AnswerResult> {
  const env = input.env ?? process.env;
  const now = input.now ?? new Date();
  const enqueue = input.enqueue ?? enqueueRequest;
  const noResume = input.resume === false;
  if (input.text.trim() === '') return { ok: false, reason: 'answer-empty' };

  const standingAsked = input.scope === STANDING_SCOPE;
  if (input.scope !== undefined && !standingAsked && !ANSWER_SCOPES.includes(input.scope as AnswerScope)) return { ok: false, reason: 'scope-invalid', detail: String(input.scope) };
  // A standing grant always ends, so its hours are checked before anything is read or written.
  let standing: StandingAsk | null = null;
  if (standingAsked) {
    const hours = input.expires;
    if (hours === null || hours === undefined || !Number.isInteger(hours) || hours < 1) return { ok: false, reason: 'grant-expiry-required', detail: `--scope always needs --expires <hours>, a whole number from 1 to ${GRANT_MAX_HOURS}` };
    if (hours > GRANT_MAX_HOURS) return { ok: false, reason: 'grant-expiry-over-cap', detail: `${hours} hours passes the ${GRANT_MAX_HOURS}-hour cap, pass --expires 1 to ${GRANT_MAX_HOURS}` };
    // A grant approves, so a NO given with the scope always is refused rather than stored as a standing denial.
    if (grantScopeFor(input.text, 'once') === 'deny') return { ok: false, reason: 'grant-answer-is-no', detail: input.text.trim() };
    standing = { hours };
  }
  // A caller that names no surface is refused rather than read as terminal, so a chat transport cannot skip the roster by omission.
  const resolved = resolveSurface(input.surface);
  if (resolved === null) return { ok: false, reason: 'surface-invalid', detail: String(input.surface) };
  const { kind: surface, origin } = resolved;
  // A NO records deny even when once was given, so a refusal is never recorded as an approval. Always records once.
  const scope = grantScopeFor(input.text, standingAsked ? 'once' : ((input.scope as AnswerScope | undefined) ?? null));
  const actor = resolveActor({ as: input.actor ?? null, env, scheduled: input.scheduled === true });
  if (!actor.ok) return actor;

  const context = queueContext(input.checkoutRoot, input.resolveEnv ?? env);
  if (!context.ok) return context;
  const { identity, stateRoot } = context.value;

  // The roster is read before the lock and before any write, so a refused answerer never holds the lock a second answerer waits on.
  const approver = isApprover(stateRoot, identity, actor.value);
  if (approver === 'roster-missing' && surface === 'channel') return { ok: false, reason: 'channel-roster-missing', detail: 'a chat answer needs a roster that names an owner' };
  if (approver === 'not-approver') return { ok: false, reason: 'answer-not-approver', detail: actor.value ?? 'unknown' };

  if (!isSafeSegment(input.itemId)) return { ok: false, reason: 'item-unknown', detail: input.itemId };

  const lock = acquireItemLock(stateRoot, identity, input.itemId);
  if (!lock.ok) return lock;
  try {
    return answerLocked(input, { env, now, enqueue, noResume, scope, actor: actor.value, identity, stateRoot, origin, standing });
  } finally {
    releaseItemLock(lock.value);
  }
}

/** A standing grant the answer asked for, with the hours it lasts. */
interface StandingAsk {
  hours: number;
}

/**
 * Why an item cannot take a standing grant, or null when it can. Only a plain
 * question the question gate raised, with no options, takes one: a review item
 * carries a kind, the fatigue question is the runtime's own and a grant's
 * approve is no option of a choice question.
 */
function standingRefusal(item: NeedsYouItem): string | null {
  if (itemKind(item) !== 'decision') return `kind ${itemKind(item)}`;
  if (isFatigueQuestion(item.question)) return 'fatigue';
  if (item.options !== null && item.options.length > 0) return 'options';
  return null;
}

/** What answerItem resolved before it took the lock, so the locked half reads it from one place. */
interface LockedContext {
  env: NodeJS.ProcessEnv;
  now: Date;
  enqueue: typeof enqueueRequest;
  noResume: boolean;
  scope: AnswerScope;
  actor: string | null;
  identity: string;
  stateRoot: string;
  /** The surface the answer came from, or null when the caller named a bare channel that stores none. */
  origin: AnswerOrigin | null;
  /** The standing grant the answer asked for, or null for every answer but the scope always. */
  standing: StandingAsk | null;
}

/**
 * Everything after the lock, so the read, the judgement and the write all happen while the lock is
 * held and two answers that both found the item open cannot both land.
 */
function answerLocked(input: AnswerInput, ctx: LockedContext): Result<AnswerResult> {
  const { env, now, enqueue, noResume, scope, identity, stateRoot, origin, standing } = ctx;
  const read = readNeedsYouItem(stateRoot, identity, input.itemId);
  if (!read.ok) {
    return read.reason === 'item-missing' ? { ok: false, reason: 'item-unknown', detail: input.itemId } : read;
  }
  let item: NeedsYouItem = read.value;
  if (standing !== null) {
    const unsupported = standingRefusal(item);
    if (unsupported !== null) return { ok: false, reason: 'grant-item-unsupported', detail: unsupported };
  }
  const review = reviewFor(item);
  const claimed = review !== null ? review.claim(item, input.text) : null;
  // A review item's answer decides its own scope, so the duplicate check below compares the scope it will record.
  const answerScope: AnswerScope = claimed !== null && claimed.ok ? claimed.value.scope : scope;

  const state = needsYouState(item, now);
  if (state === 'expired') return { ok: false, reason: 'item-expired', detail: `expired at ${item.expiresAt}` };
  // A grant is written only beside the answer that settles an open item, so asking for one on an answered item would
  // report success and write nothing.
  if (standing !== null && state !== 'open') return { ok: false, reason: 'grant-item-unsupported', detail: 'answered' };
  if (
    state === 'answered' &&
    item.answer !== null &&
    !noResume &&
    !(item.resumeRequestId === null && item.answer.grantId !== undefined)
  ) {
    const stored = normalizeAnswer(item.answer);
    // The answer's identity is its text and its scope together, so the same words under another scope are another answer.
    if (stored.text !== input.text || stored.scope !== answerScope) {
      return { ok: false, reason: 'item-answered-differently', detail: `answered at ${stored.answeredAt}` };
    }
  }

  // The answer and the memory settle it feeds check every stored value, and a vault that cannot be read refuses the answer rather than checking the environment alone.
  const allKnown = collectAllKnownSecrets(env, input.checkoutRoot, stateRoot, identity);
  if (!allKnown.ok) return { ok: false, reason: 'secret-store-unreadable', detail: allKnown.detail ?? 'the vault could not be read' };
  const known = allKnown.value;
  const secret = findSecretLiteral(input.text, known);
  if (secret !== null) return { ok: false, reason: 'answer-secret', detail: `the answer holds a literal of ${secret.kind} ${secret.name}` };

  if (claimed !== null && !claimed.ok) return claimed;
  const reviewContext: ReviewContext = { stateRoot, identity, known, skilledTree: input.skilledTree ?? DEFAULT_SKILLED_TREE };
  if (review !== null && claimed !== null && claimed.ok && state === 'open') {
    const checked = review.precheck(reviewContext, item, claimed.value.verdict, ctx.actor, now);
    if (!checked.ok) return checked;
  }

  let changed = false;
  let granted: StandingGrant | null = null;
  // A standing grant answered this item and its resume was never queued, so the run has not read the grant's
  // words yet. New words from a person replace them, so the resume queued below carries what the person sent.
  if (
    state === 'answered' &&
    item.answer !== null &&
    !noResume &&
    item.resumeRequestId === null &&
    item.answer.grantId !== undefined
  ) {
    const stored = normalizeAnswer(item.answer);
    if (stored.text !== input.text || stored.scope !== answerScope) {
      const answeredAt = now.toISOString();
      item = {
        ...item,
        answer: { text: input.text, answeredAt, by: ctx.actor, scope: answerScope, ...(origin !== null ? { surface: origin } : {}) },
        grants: answeredGrant(item, answerScope, ctx.actor ?? 'unknown', answeredAt),
      };
      const written = writeNeedsYouItem(stateRoot, item);
      if (!written.ok) return written;
      changed = true;
    }
  }
  if (state === 'open') {
    if (standing !== null) {
      // The grant is written before the answer, so a refused grant leaves the item open and the answer can be sent again.
      const born = answeredGrant(item, 'once', ctx.actor ?? 'unknown', now.toISOString());
      if (born === null) return { ok: false, reason: 'grant-item-unsupported', detail: 'kind' };
      const written = writeStandingGrant(stateRoot, identity, { botId: item.botId, kind: born.kind, grantedBy: ctx.actor ?? 'unknown', hours: standing.hours, now });
      if (!written.ok) return written;
      granted = written.value;
    }
    const answeredAt = now.toISOString();
    item = {
      ...item,
      answer: { text: input.text, answeredAt, by: ctx.actor, scope: answerScope, ...(origin !== null ? { surface: origin } : {}) },
      grants: answeredGrant(item, answerScope, ctx.actor ?? 'unknown', answeredAt),
    };
    const written = writeNeedsYouItem(stateRoot, item);
    if (!written.ok) return written;
    changed = true;
  }

  const answeredBy = item.answer === null ? null : normalizeAnswer(item.answer).by;
  if (stampAnsweredBy(stateRoot, identity, item.runId, answeredBy)) changed = true;

  if (review !== null && claimed !== null && claimed.ok) {
    const by = item.answer === null ? ctx.actor : normalizeAnswer(item.answer).by;
    const settled = review.settle(reviewContext, item, claimed.value.verdict, by, now);
    if (!settled.ok) return settled;
    // A review item queues no run, so the id names the request it would have carried and nothing waits on it.
    const requestId = item.resumeRequestId ?? requestIdFor(item.botId, item.id);
    if (item.resumeRequestId === null) {
      const written = writeNeedsYouItem(stateRoot, { ...item, resumeRequestId: requestId });
      if (!written.ok) return written;
      changed = true;
    }
    if (changed) writeGenerationStamp(stateRoot, identity, now);
    return {
      ok: true,
      value: { status: 'reviewed', requestId, itemId: item.id, kind: review.kind, ...(settled.value !== null ? { installedSkill: settled.value } : {}) },
    };
  }

  // The queue folder is read once here, so the drop below, the duplicate guard and the enqueue all read the same one.
  const folders = queueFolders(stateRoot, identity);

  if (noResume) {
    // The id the resume would have carried, so nothing waits on a request that was never queued.
    const requestId = item.resumeRequestId ?? requestIdFor(item.botId, item.id);
    // A resume an earlier answer queued would dispatch the run this option exists to stop, so it is dropped before the request id is recorded.
    const queued = `${requestId}.json`;
    if (listInbox(folders).includes(queued)) {
      try {
        unlinkSync(join(folders.inbox, queued));
        changed = true;
      } catch (error: unknown) {
        if ((error as NodeJS.ErrnoException | null)?.code !== 'ENOENT') throw error;
      }
    }
    if (item.resumeRequestId === null) {
      const written = writeNeedsYouItem(stateRoot, { ...item, resumeRequestId: requestId });
      if (!written.ok) return written;
      changed = true;
    }
    if (changed) writeGenerationStamp(stateRoot, identity, now);
    return { ok: true, value: { status: 'reviewed', requestId, itemId: item.id, kind: null, ...(granted !== null ? { grant: granted } : {}) } };
  }

  // An item that already names a resume request has had it queued, so a re-sent answer names that request instead of
  // queueing a second one. A resume that never ran is queued again rather than lost, and it is queued again only while
  // nothing of that id waits or has finished, so a later answer cannot run the same resume twice.
  if (item.resumeRequestId !== null && !requestAwaitingRequeue(folders, item.resumeRequestId)) {
    if (changed) writeGenerationStamp(stateRoot, identity, now);
    return { ok: true, value: { status: 'duplicate', requestId: item.resumeRequestId, itemId: item.id, kind: null, ...(granted !== null ? { grant: granted } : {}) } };
  }

  const request = buildRequest({
    kind: 'resume',
    workflowId: item.botId,
    source: ANSWER_SOURCE,
    eventId: item.id,
    origin: `needs-you item ${item.id}`,
    // The parked run's conversation and chat travel on the resume, so the drain appends the resumed answer where the person
    // asked and the resumed run tells that chat alone.
    conversationId: item.conversationId ?? null,
    delivery: item.replyTarget ?? null,
    target: { identity, path: input.checkoutRoot },
    now,
  });
  if (!request.ok) return request;
  // The first enqueue wrote a seen marker under the item id, so a request queued again under the same key is cleared to land.
  if (item.resumeRequestId !== null) forgetSeenMarker(folders, item.botId, item.id);
  const sent = enqueue(stateRoot, request.value);
  if (!sent.ok) return sent;

  // The request id is derived from the item id, so a re-sent answer names the request already queued.
  if (item.resumeRequestId !== sent.value.requestId) {
    const written = writeNeedsYouItem(stateRoot, { ...item, resumeRequestId: sent.value.requestId });
    if (!written.ok) return written;
    changed = true;
  }
  if (changed) writeGenerationStamp(stateRoot, identity, now);
  return { ok: true, value: { status: sent.value.status, requestId: sent.value.requestId, itemId: item.id, kind: null, ...(granted !== null ? { grant: granted } : {}) } };
}

// ───────────────────────────────────────────────────────────────────
// 4. RECORD STAMP
// ───────────────────────────────────────────────────────────────────

/**
 * Stamp the parked run's record with the name on its item's answer.
 *
 * The name is read from the item's stored answer, so a repeat answer stamps
 * the first answerer rather than the repeater. A record that is missing or
 * unreadable is skipped in silence, because the answer can land before the
 * parked run writes its record and the answer must still succeed. A refused
 * write is ignored for the same reason.
 *
 * @returns True when a record was written, so the caller moves the generation stamp.
 */
function stampAnsweredBy(stateRoot: string, identity: string, runId: string, by: string | null): boolean {
  if (by === null) return false;
  const read = readRunRecord(stateRoot, identity, runId);
  if (!read.ok) return false;
  if (read.value.record.answeredBy === by) return false;
  const written = writeRunRecord(stateRoot, { ...read.value.record, answeredBy: by });
  return written.ok;
}
