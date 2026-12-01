// ───────────────────────────────────────────────────────────────────
// MODULE: Event Intake Adapters
// ───────────────────────────────────────────────────────────────────
//
// One row per provider names where its event name and its event id live,
// which header carries its signature, whether it signs a timestamp and how
// far that timestamp may drift. The row also names the largest body the
// provider may send. The signature is checked over the raw body bytes
// before the body is parsed, so a reformatted body never verifies. A
// provider that signs no timestamp relies on the seen marker as its replay
// defence. An event name is read from the signed body wherever the provider
// puts one there.

import { createHmac, timingSafeEqual } from 'node:crypto';

import type { Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** Every provider the intake takes a webhook from, in the order the runtime reports them. */
export const INTAKE_PROVIDERS = ['clickup', 'github', 'linear'] as const;

/** One of the provider names in `INTAKE_PROVIDERS`. */
export type IntakeProvider = (typeof INTAKE_PROVIDERS)[number];

/** Request headers by lower-case name, as Node's http module gives them. */
export type IntakeHeaders = Readonly<Record<string, string | string[] | undefined>>;

/** One event as the intake reads it: the provider's own name and id for it. */
export interface IntakeEvent {
  eventType: string;
  eventId: string;
}

/** The largest body any provider may send, in bytes. */
export const INTAKE_BODY_LIMIT_BYTES = 1_048_576;

/** An event name the intake takes: letters, digits, underscore, dot, colon or hyphen, up to 128 of them. */
export const EVENT_NAME_PATTERN = /^[A-Za-z0-9_.:-]{1,128}$/;

/** An event id the intake takes: letters, digits, underscore, dot, colon or hyphen, up to 256 of them. */
export const EVENT_ID_PATTERN = /^[A-Za-z0-9_.:-]{1,256}$/;

/** What one provider declares to the intake, and how its event is read from a request. */
export interface EventAdapter {
  /** The provider this row reads. */
  provider: IntakeProvider;
  /** The request header carrying the signature, lower-cased. */
  signatureHeader: string;
  /** The text before the hex digest in that header, empty when the header is the digest alone. */
  signaturePrefix: string;
  /** The body field holding the signed timestamp in UNIX milliseconds, null when the provider signs none. */
  timestampField: string | null;
  /** How far a signed timestamp may sit from now, in seconds, or null when the provider signs none. */
  toleranceSeconds: number | null;
  /** The largest body this provider may send, in bytes. */
  bodyLimitBytes: number;
  /** The fields a request prompt may render: `event` plus top-level body fields. */
  promptFields: readonly string[];
  /** Read the provider's event name and event id from one request, before either is checked. */
  readEvent(headers: IntakeHeaders, payload: Record<string, unknown>): { eventType: unknown; eventId: unknown };
}

// ───────────────────────────────────────────────────────────────────
// 2. HELPERS
// ───────────────────────────────────────────────────────────────────

/** The trimmed value of one header, or null when it is missing, an array or blank. */
function headerValue(headers: IntakeHeaders, name: string): string | null {
  const value = headers[name];
  if (typeof value !== 'string') return null;
  const trimmed = value.trim();
  return trimmed === '' ? null : trimmed;
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

// ───────────────────────────────────────────────────────────────────
// 3. THE ADAPTER TABLE
// ───────────────────────────────────────────────────────────────────

/** What each provider declares. A row is the only place a provider's facts live. */
export const EVENT_ADAPTERS: Readonly<Record<IntakeProvider, EventAdapter>> = Object.freeze({
  clickup: {
    provider: 'clickup',
    signatureHeader: 'x-signature',
    signaturePrefix: '',
    timestampField: null,
    toleranceSeconds: null,
    bodyLimitBytes: INTAKE_BODY_LIMIT_BYTES,
    promptFields: ['event', 'task_id'],
    readEvent(_headers, payload) {
      const webhookId = typeof payload.webhook_id === 'string' && payload.webhook_id.trim() !== ''
        ? payload.webhook_id.trim()
        : null;
      const items = payload.history_items;
      const first: unknown = Array.isArray(items) ? items[0] : undefined;
      const rawId = isPlainObject(first) ? first.id : undefined;
      const historyId = typeof rawId === 'string' && rawId.trim() !== ''
        ? rawId.trim()
        : typeof rawId === 'number' && Number.isFinite(rawId) ? String(rawId) : null;
      return {
        eventType: payload.event,
        eventId: webhookId !== null && historyId !== null ? `${webhookId}:${historyId}` : null,
      };
    },
  },
  github: {
    provider: 'github',
    signatureHeader: 'x-hub-signature-256',
    signaturePrefix: 'sha256=',
    timestampField: null,
    toleranceSeconds: null,
    bodyLimitBytes: INTAKE_BODY_LIMIT_BYTES,
    promptFields: ['event', 'action'],
    readEvent(headers) {
      return {
        eventType: headerValue(headers, 'x-github-event'),
        eventId: headerValue(headers, 'x-github-delivery'),
      };
    },
  },
  linear: {
    provider: 'linear',
    signatureHeader: 'linear-signature',
    signaturePrefix: '',
    timestampField: 'webhookTimestamp',
    toleranceSeconds: 60,
    bodyLimitBytes: INTAKE_BODY_LIMIT_BYTES,
    promptFields: ['event', 'action', 'url'],
    // The signature covers only the body, so the event name is read from the
    // signed body and the header is ignored.
    readEvent(headers, payload) {
      return {
        eventType: typeof payload.type === 'string' ? payload.type : null,
        eventId: headerValue(headers, 'linear-delivery'),
      };
    },
  },
});

// ───────────────────────────────────────────────────────────────────
// 4. CHECKS
// ───────────────────────────────────────────────────────────────────

/** Whether a value is one of the provider names the intake takes. */
export function isIntakeProvider(value: unknown): value is IntakeProvider {
  return typeof value === 'string' && (INTAKE_PROVIDERS as readonly string[]).includes(value);
}

/** The row of one provider. */
export function adapterFor(provider: IntakeProvider): EventAdapter {
  return EVENT_ADAPTERS[provider];
}

/**
 * The providers whose events carry a signed timestamp, in `INTAKE_PROVIDERS`
 * order. These are the sources whose seen markers a prune may remove, because
 * a replay of an old event fails the timestamp check anyway.
 */
export function timestampSignedSources(): IntakeProvider[] {
  return INTAKE_PROVIDERS.filter((provider) => EVENT_ADAPTERS[provider].timestampField !== null);
}

/**
 * Check one request's signature over the raw body bytes. It never parses the
 * body and never logs anything, so the digest a provider sent is compared
 * against the bytes that arrived rather than a re-serialised copy.
 *
 * @param adapter - The row of the provider the request came from.
 * @param rawBody - The request body exactly as it arrived.
 * @param headers - The request headers by lower-case name.
 * @param secret - The shared secret the provider signs with.
 * @returns True when the header carries a hex digest that matches.
 */
export function verifySignature(adapter: EventAdapter, rawBody: Buffer, headers: IntakeHeaders, secret: string): boolean {
  const header = headerValue(headers, adapter.signatureHeader);
  if (header === null) return false;
  if (!header.startsWith(adapter.signaturePrefix)) return false;
  const digest = header.slice(adapter.signaturePrefix.length).toLowerCase();
  if (!/^[0-9a-f]{64}$/.test(digest)) return false;
  const expected = createHmac('sha256', secret).update(rawBody).digest('hex');
  // Both sides are 64 bytes here, so the lengths always match.
  return timingSafeEqual(Buffer.from(digest, 'utf8'), Buffer.from(expected, 'utf8'));
}

/**
 * Check the signed timestamp of one payload against the clock. A provider that
 * signs no timestamp takes this check as passed and is replayed against its
 * seen marker instead.
 *
 * @param adapter - The row of the provider the payload came from.
 * @param payload - The parsed request body.
 * @param now - The clock the timestamp is compared against.
 * @returns Null when the check passes, or a refusal naming a missing or stale timestamp.
 */
export function checkTimestamp(adapter: EventAdapter, payload: Record<string, unknown>, now: Date): Result<null> {
  const field = adapter.timestampField;
  if (field === null) return { ok: true, value: null };
  const value = Object.prototype.hasOwnProperty.call(payload, field) ? payload[field] : undefined;
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    return { ok: false, reason: 'intake-timestamp-stale', detail: 'missing' };
  }
  if (Math.abs(now.getTime() - value) > (adapter.toleranceSeconds ?? 0) * 1000) {
    return { ok: false, reason: 'intake-timestamp-stale' };
  }
  return { ok: true, value: null };
}

/**
 * Read one request's event name and check it against the shape the queue
 * can carry. The name is read on its own so a request can be filtered
 * against the bots before its id is required.
 *
 * @param adapter - The row of the provider the request came from.
 * @param headers - The request headers by lower-case name.
 * @param payload - The parsed request body.
 * @returns The event name, or a refusal when it is not a string of that shape.
 */
export function readEventName(adapter: EventAdapter, headers: IntakeHeaders, payload: Record<string, unknown>): Result<string> {
  const { eventType } = adapter.readEvent(headers, payload);
  if (typeof eventType !== 'string' || !EVENT_NAME_PATTERN.test(eventType)) {
    return { ok: false, reason: 'intake-event-invalid', detail: 'event name' };
  }
  return { ok: true, value: eventType };
}

/**
 * Read one request's event id and check it against the shape the queue can
 * carry. The id is read on its own, so an event no bot takes is answered
 * without ever needing one.
 *
 * @param adapter - The row of the provider the request came from.
 * @param headers - The request headers by lower-case name.
 * @param payload - The parsed request body.
 * @returns The event id, or a refusal when it is not a string of that shape.
 */
export function readEventId(adapter: EventAdapter, headers: IntakeHeaders, payload: Record<string, unknown>): Result<string> {
  const { eventId } = adapter.readEvent(headers, payload);
  if (typeof eventId !== 'string' || !EVENT_ID_PATTERN.test(eventId)) {
    return { ok: false, reason: 'intake-event-invalid', detail: 'event id' };
  }
  return { ok: true, value: eventId };
}

/**
 * Read one request's event name and event id, and check both against the
 * shape the queue can carry. The name is checked first, so a request that
 * names no readable event is refused before its id is looked at.
 *
 * @param adapter - The row of the provider the request came from.
 * @param headers - The request headers by lower-case name.
 * @param payload - The parsed request body.
 * @returns The event, or a refusal naming which of the two did not pass.
 */
export function readIntakeEvent(adapter: EventAdapter, headers: IntakeHeaders, payload: Record<string, unknown>): Result<IntakeEvent> {
  const name = readEventName(adapter, headers, payload);
  if (!name.ok) return name;
  const id = readEventId(adapter, headers, payload);
  if (!id.ok) return id;
  return { ok: true, value: { eventType: name.value, eventId: id.value } };
}
