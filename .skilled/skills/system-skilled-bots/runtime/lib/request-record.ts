// ───────────────────────────────────────────────────────────────────
// MODULE: Run Request Record
// ───────────────────────────────────────────────────────────────────
//
// Every producer (a typed enqueue, an answered needs-you item, a commit)
// writes the same record, so the drain reads one shape and dedupe works the
// same way for all of them. The idempotency key comes from the event source
// and that source's own event id, or from a key the caller supplies. It is
// never a hash of the body: a producer that re-sends one event with a
// changed payload must still land on the same key, or the event runs twice.
// The request id is derived from the bot and the key, so a re-sent event
// names the request that is already queued. An event's fields reach a prompt
// only through renderEventFields, which renders the fields an allow-list
// names and drops every other one. An event start's filter is read here too,
// by eventMatchesStart, so every producer that takes an event uses one rule
// for which event a start takes. The seen marker names the request, its source
// and when it was enqueued, so a prune can tell a source that signs a timestamp
// from one that does not. A request that must wait carries a not-before time,
// the earliest instant a pass may run it. The request text is scanned here
// for an attempt to redirect the bot, and the rules it trips ride on the
// record as warnings that refuse nothing.

import { createHash } from 'node:crypto';
import { isAbsolute } from 'node:path';

import { isInjectionWarningList, scanInboundText } from './injection-scan.js';
import { IDENTITY_PATTERN } from './repo-config.js';
import { isSafeSegment } from './state-root.js';

import type { InjectionWarning } from './injection-scan.js';
import type { Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** A plain run, or the run that continues a parked one after its answer. */
export const REQUEST_KINDS = ['run', 'resume'] as const;

/** The kind of a request, one of `REQUEST_KINDS`. */
export type RequestKind = (typeof REQUEST_KINDS)[number];

/** The source of every request `bots answer` writes. */
export const ANSWER_SOURCE = 'answer';

/** The source of every request the post-commit leg writes; its event id is the commit SHA. */
export const COMMIT_SOURCE = 'git-commit';

/** Where a request is meant to run: the repository identity beside the checkout path it was enqueued from. */
export interface RequestTarget {
  identity: string;
  path: string;
}

/** One request record as a queue folder holds it. */
export interface QueuedRequest {
  schemaVersion: 1;
  id: string;
  kind: RequestKind;
  /** The bot the request runs. */
  workflowId: string;
  /** Written as given; the runner builds the dispatched prompt from the definition. */
  prompt: string;
  source: string;
  /** Who or what produced the request, as given; null when the producer says nothing. */
  origin: string | null;
  enqueuedAt: string;
  target: RequestTarget;
  firedSlot: string | null;
  idempotencyKey: string;
  /** A delivery hint carried to the run, as given; null for none. */
  delivery: string | null;
  /** Runs already attempted for this request. */
  attempts: number;
  /** The earliest time a drain may run the request, ISO 8601. Absent or null means now. */
  notBefore?: string | null;
  /** How many times a busy bot sent the request back without counting an attempt. Absent means none. */
  deferrals?: number;
  /** Why the request waits, set when it was sent back without an attempt: a busy bot or a provider outage. Absent when it never waited. */
  waitCause?: string | null;
  /** The conversation a chat message or its resumed answer belongs to. Absent or null on a request from no conversation. */
  conversationId?: string | null;
  /**
   * Set when the request goes back to the queue as a recovery: the run its dead drain had started, and
   * when each recovery of this request was queued, so a day holds at most two. Absent on any other request.
   */
  recovery?: { runId: string | null; at: string[] } | null;
  /** The injection rules the request text tripped at enqueue, audit only. Absent when it tripped none. */
  injectionWarnings?: InjectionWarning[];
}

/** The fields a caller gives to build one request. */
export interface RequestInput {
  kind?: RequestKind;
  workflowId: string;
  prompt?: string;
  source: string;
  /** The source's own id for the event. For a resume request it is the needs-you item id. */
  eventId?: string | null;
  /** A caller-supplied key; it wins over the derived one. */
  key?: string | null;
  origin?: string | null;
  target: RequestTarget;
  firedSlot?: string | null;
  delivery?: string | null;
  /** The conversation the request belongs to, a safe path segment. Absent or null for none. */
  conversationId?: string | null;
  now?: Date;
}

const RECORD_KEYS = [
  'schemaVersion',
  'id',
  'kind',
  'workflowId',
  'prompt',
  'source',
  'origin',
  'enqueuedAt',
  'target',
  'firedSlot',
  'idempotencyKey',
  'delivery',
  'attempts',
  'notBefore',
  'deferrals',
  'waitCause',
  'conversationId',
  'recovery',
  'injectionWarnings',
] as const;

/** A lower-case word, so `<source>:<event id>` always splits at its first colon. */
const SOURCE_PATTERN = /^[a-z][a-z0-9-]*$/;

// ───────────────────────────────────────────────────────────────────
// 2. KEY & ID
// ───────────────────────────────────────────────────────────────────

/**
 * The idempotency key of one event: a caller key when given, otherwise the
 * source and the source's own event id. The body never takes part.
 *
 * @returns The key, or `event-id-missing` when there is neither.
 */
export function deriveIdempotencyKey(input: { source: string; eventId?: string | null; key?: string | null }): Result<string> {
  if (typeof input.key === 'string' && input.key.trim() !== '') return { ok: true, value: input.key.trim() };
  if (typeof input.eventId === 'string' && input.eventId.trim() !== '') {
    return { ok: true, value: `${input.source}:${input.eventId.trim()}` };
  }
  return { ok: false, reason: 'event-id-missing', detail: 'give an event id or a key' };
}

/**
 * The digest that names one event for one bot. It names the seen-key marker
 * and the request id, so one event can reach several bots once each.
 */
export function eventDigest(workflowId: string, idempotencyKey: string): string {
  return createHash('sha256').update(`${workflowId}\0${idempotencyKey}`).digest('hex');
}

/** The request id of one event for one bot; the same event always names the same request. */
export function requestIdFor(workflowId: string, idempotencyKey: string): string {
  return `rq-${eventDigest(workflowId, idempotencyKey).slice(0, 32)}`;
}

// ───────────────────────────────────────────────────────────────────
// 3. SEEN MARKER
// ───────────────────────────────────────────────────────────────────

/** The shape of a request id, the one `requestIdFor` writes. */
const REQUEST_ID_PATTERN = /^rq-[0-9a-f]{32}$/;

/** A seen marker: the request an event became, that request's source and when it was enqueued. */
export interface SeenMarker {
  requestId: string;
  /** The request's source, or null for a marker in the older one-line form. */
  source: string | null;
  /** The request's enqueuedAt, or null for a marker in the older one-line form. */
  seenAt: string | null;
}

/**
 * The text of the seen marker one request writes: one JSON object with
 * `requestId`, `source` and `seenAt`, then a newline.
 *
 * @param request - The request the event became.
 * @returns The marker text, newline included.
 */
export function seenMarkerText(request: Pick<QueuedRequest, 'id' | 'source' | 'enqueuedAt'>): string {
  return `${JSON.stringify({ requestId: request.id, source: request.source, seenAt: request.enqueuedAt })}\n`;
}

/**
 * Read a seen marker's text. A marker in the older form, one request id line,
 * reads with `source` and `seenAt` null, so a prune never removes it. Returns
 * null when the text is neither form.
 *
 * @param text - The marker text as the file holds it.
 * @returns The marker, or null when the text is neither form.
 */
export function parseSeenMarker(text: string): SeenMarker | null {
  const trimmed = text.trim();
  if (REQUEST_ID_PATTERN.test(trimmed)) return { requestId: trimmed, source: null, seenAt: null };
  let parsed: unknown;
  try {
    parsed = JSON.parse(trimmed);
  } catch {
    return null;
  }
  if (!isPlainObject(parsed)) return null;
  if (Object.keys(parsed).length !== 3) return null;
  for (const key of ['requestId', 'source', 'seenAt']) {
    if (!Object.prototype.hasOwnProperty.call(parsed, key)) return null;
  }
  const { requestId, source, seenAt } = parsed;
  if (typeof requestId !== 'string' || !REQUEST_ID_PATTERN.test(requestId)) return null;
  if (typeof source !== 'string' || !SOURCE_PATTERN.test(source)) return null;
  if (typeof seenAt !== 'string' || Number.isNaN(Date.parse(seenAt))) return null;
  return { requestId, source, seenAt };
}

// ───────────────────────────────────────────────────────────────────
// 4. BUILD & VALIDATE
// ───────────────────────────────────────────────────────────────────

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isNullableString(value: unknown): value is string | null {
  return value === null || typeof value === 'string';
}

/**
 * Build one request. A `resume` request takes source `answer` and keys on
 * the needs-you item id, so a second answer to one item derives the same key.
 *
 * @returns The record with `attempts` at 0, or a refusal naming the first bad field.
 */
export function buildRequest(input: RequestInput): Result<QueuedRequest> {
  const kind = input.kind ?? 'run';
  if (!(REQUEST_KINDS as readonly string[]).includes(kind)) return { ok: false, reason: 'request-kind-invalid' };
  if (kind === 'resume') {
    if (input.source !== ANSWER_SOURCE) return { ok: false, reason: 'resume-source-invalid', detail: `expected ${ANSWER_SOURCE}` };
    if (typeof input.eventId !== 'string' || !isSafeSegment(input.eventId)) {
      return { ok: false, reason: 'resume-item-id-invalid' };
    }
    if (input.key !== undefined && input.key !== null && input.key !== input.eventId) {
      return { ok: false, reason: 'resume-key-invalid', detail: 'a resume request keys on its item id' };
    }
  }
  const key = kind === 'resume'
    ? { ok: true as const, value: input.eventId as string }
    : deriveIdempotencyKey({ source: input.source, eventId: input.eventId ?? null, key: input.key ?? null });
  if (!key.ok) return key;

  const warnings = scanInboundText(input.prompt ?? '');
  const record: QueuedRequest = {
    schemaVersion: 1,
    id: requestIdFor(input.workflowId, key.value),
    kind,
    workflowId: input.workflowId,
    prompt: input.prompt ?? '',
    source: input.source,
    origin: input.origin ?? null,
    enqueuedAt: (input.now ?? new Date()).toISOString(),
    target: { identity: input.target.identity, path: input.target.path },
    firedSlot: input.firedSlot ?? null,
    idempotencyKey: key.value,
    delivery: input.delivery ?? null,
    attempts: 0,
    ...(input.conversationId !== undefined && input.conversationId !== null ? { conversationId: input.conversationId } : {}),
    ...(warnings.length > 0 ? { injectionWarnings: warnings } : {}),
  };
  return validateRequest(record);
}

/**
 * Check a request record read back from a queue folder.
 *
 * @returns The record, or a refusal naming the first broken rule.
 */
export function validateRequest(raw: unknown): Result<QueuedRequest> {
  if (!isPlainObject(raw)) return { ok: false, reason: 'request-invalid', detail: 'expected an object' };
  const unknown = Object.keys(raw).find((key) => !(RECORD_KEYS as readonly string[]).includes(key));
  if (unknown !== undefined) return { ok: false, reason: 'unknown-key', detail: unknown };
  if (raw.schemaVersion !== 1) return { ok: false, reason: 'request-schema-unsupported' };
  if (!(REQUEST_KINDS as readonly string[]).includes(raw.kind as string)) return { ok: false, reason: 'request-kind-invalid' };
  if (typeof raw.workflowId !== 'string' || !isSafeSegment(raw.workflowId)) return { ok: false, reason: 'workflow-id-invalid' };
  if (typeof raw.source !== 'string' || !SOURCE_PATTERN.test(raw.source)) return { ok: false, reason: 'source-invalid' };
  if (typeof raw.prompt !== 'string') return { ok: false, reason: 'request-field-invalid', detail: 'prompt' };
  for (const key of ['origin', 'firedSlot', 'delivery'] as const) {
    if (!isNullableString(raw[key])) return { ok: false, reason: 'request-field-invalid', detail: key };
  }
  if (typeof raw.enqueuedAt !== 'string' || Number.isNaN(Date.parse(raw.enqueuedAt))) {
    return { ok: false, reason: 'request-field-invalid', detail: 'enqueuedAt' };
  }
  const target = raw.target;
  if (!isPlainObject(target) || typeof target.identity !== 'string' || !IDENTITY_PATTERN.test(target.identity)) {
    return { ok: false, reason: 'request-field-invalid', detail: 'target.identity' };
  }
  if (typeof target.path !== 'string' || !isAbsolute(target.path)) {
    return { ok: false, reason: 'request-field-invalid', detail: 'target.path' };
  }
  if (typeof raw.idempotencyKey !== 'string' || raw.idempotencyKey === '') {
    return { ok: false, reason: 'request-field-invalid', detail: 'idempotencyKey' };
  }
  if (raw.kind === 'resume' && (raw.source !== ANSWER_SOURCE || !isSafeSegment(raw.idempotencyKey))) {
    return { ok: false, reason: 'resume-key-invalid' };
  }
  if (typeof raw.attempts !== 'number' || !Number.isInteger(raw.attempts) || raw.attempts < 0) {
    return { ok: false, reason: 'request-field-invalid', detail: 'attempts' };
  }
  if (raw.conversationId !== undefined && raw.conversationId !== null && !(typeof raw.conversationId === 'string' && isSafeSegment(raw.conversationId))) {
    return { ok: false, reason: 'request-field-invalid', detail: 'conversationId' };
  }
  if (raw.notBefore !== undefined && raw.notBefore !== null) {
    if (typeof raw.notBefore !== 'string' || Number.isNaN(Date.parse(raw.notBefore))) {
      return { ok: false, reason: 'request-field-invalid', detail: 'notBefore' };
    }
  }
  if (raw.deferrals !== undefined && (typeof raw.deferrals !== 'number' || !Number.isInteger(raw.deferrals) || raw.deferrals < 0)) {
    return { ok: false, reason: 'request-field-invalid', detail: 'deferrals' };
  }
  if (raw.recovery !== undefined && raw.recovery !== null) {
    const recovery = raw.recovery as { runId?: unknown; at?: unknown };
    const at = recovery.at;
    if (typeof recovery !== 'object' || (recovery.runId !== null && (typeof recovery.runId !== 'string' || !isSafeSegment(recovery.runId))) || !Array.isArray(at) || at.length > 8 || !at.every((item) => typeof item === 'string' && !Number.isNaN(Date.parse(item)))) {
      return { ok: false, reason: 'request-field-invalid', detail: 'recovery' };
    }
  }
  if (raw.waitCause !== undefined && raw.waitCause !== null && (typeof raw.waitCause !== 'string' || !SOURCE_PATTERN.test(raw.waitCause))) {
    return { ok: false, reason: 'request-field-invalid', detail: 'waitCause' };
  }
  if (!isInjectionWarningList(raw.injectionWarnings)) return { ok: false, reason: 'request-field-invalid', detail: 'injectionWarnings' };
  if (raw.id !== requestIdFor(raw.workflowId, raw.idempotencyKey)) return { ok: false, reason: 'request-id-mismatch' };
  return { ok: true, value: raw as unknown as QueuedRequest };
}

// ───────────────────────────────────────────────────────────────────
// 5. EVENT FIELDS
// ───────────────────────────────────────────────────────────────────

/** An event's fields as a provider sent them, by name. */
export type EventFields = Readonly<Record<string, unknown>>;

/**
 * Render the event fields an allow-list names into request prompt text, the
 * only way an event field reaches a prompt. A field the list does not name is
 * dropped whatever its value, and so is a field whose value is not a string
 * or a finite number or that is blank once cleaned. Every control character
 * in a kept value is written as one space, so a value can never start a
 * prompt line of its own.
 *
 * @param fields - The event's fields, as the provider sent them.
 * @param allowList - The field names a producer may render, in the order they are written.
 * @returns One `<name>: <value>` line per kept field, joined with a newline, or an empty string when none is kept.
 */
export function renderEventFields(fields: EventFields, allowList: readonly string[]): string {
  const lines: string[] = [];
  const seen = new Set<string>();
  for (const name of allowList) {
    if (seen.has(name)) continue;
    seen.add(name);
    // Only the event's own field counts, so a name that matches an inherited property renders nothing.
    if (!Object.prototype.hasOwnProperty.call(fields, name)) continue;
    const value = fields[name];
    if (typeof value !== 'string' && !(typeof value === 'number' && Number.isFinite(value))) continue;
    const text = String(value).replace(/[\u0000-\u001f\u007f]+/g, ' ').trim();
    if (text === '') continue;
    lines.push(`${name}: ${text}`);
  }
  return lines.join('\n');
}

// ───────────────────────────────────────────────────────────────────
// 6. EVENT START
// ───────────────────────────────────────────────────────────────────

/** A dotted path into an event: one to eight segments of letters, digits, underscores or hyphens. */
export const EVENT_FIELD_PATH_PATTERN = /^[A-Za-z0-9_-]+(\.[A-Za-z0-9_-]+){0,7}$/;

/** The one field of an event that must equal a value for an event start to take it. */
export interface EventField {
  path: string;
  equals: string;
}

/** The filter an event start declares: the event types it takes and at most one field that must equal a value. */
export interface EventFilter {
  events: readonly string[];
  field: EventField | null;
}

/**
 * Read one dotted path from an event payload. A numeric segment indexes an
 * array, and every other segment reads an own property of an object, so an
 * inherited property never matches.
 *
 * @param payload - The event as the provider sent it.
 * @param path - A path that matches `EVENT_FIELD_PATH_PATTERN`.
 * @returns The value at the path, or undefined when the path does not match the pattern or does not resolve.
 */
export function readEventPath(payload: unknown, path: string): unknown {
  if (!EVENT_FIELD_PATH_PATTERN.test(path)) return undefined;
  let current: unknown = payload;
  for (const segment of path.split('.')) {
    if (Array.isArray(current)) {
      if (!/^\d+$/.test(segment)) return undefined;
      current = current[Number(segment)];
    } else if (isPlainObject(current) && Object.prototype.hasOwnProperty.call(current, segment)) {
      current = current[segment];
    } else {
      return undefined;
    }
  }
  return current;
}

/**
 * Whether one event matches an event start's filter: its type is one the
 * start lists, and the start's field, when it declares one, holds exactly the
 * string it names. A matched event reaches a run only as a queued request
 * whose source is the start's source.
 *
 * @param filter - The event start's types and field.
 * @param eventType - The event type the provider named.
 * @param payload - The event as the provider sent it.
 * @returns True when the event matches.
 */
export function eventMatchesStart(filter: EventFilter, eventType: string, payload: unknown): boolean {
  if (!filter.events.includes(eventType)) return false;
  if (filter.field === null) return true;
  return readEventPath(payload, filter.field.path) === filter.field.equals;
}
