// ───────────────────────────────────────────────────────────────────
// MODULE: Event Intake Listener
// ───────────────────────────────────────────────────────────────────
//
// An operator-side listener that takes one provider's webhooks on
// 127.0.0.1 only. It checks the body size, then the signature over the
// raw bytes, then the signed timestamp where the provider sends one, then
// reads the event, filters it against each bot's event start and enqueues
// one request per matching bot. A duplicate, a filtered event and a paused
// or disabled bot are all answered 200, so a provider never retries them.
// The intake is never a bot: the CLI refuses it inside a bot run. The
// signing secret is read from the vault when the listener starts and never
// appears in a log line or an answer.

import { createServer } from 'node:http';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';

import { readDefinition } from './definition.js';
import { adapterFor, checkTimestamp, readEventId, readEventName, timestampSignedSources, verifySignature } from './event-adapters.js';
import { enqueueRequest, pruneSeenMarkers, queueContext, queueFolders } from './request-queue.js';
import { buildRequest, eventMatchesStart, renderEventFields } from './request-record.js';
import { definitionPath } from './runner.js';
import { resolveSecret } from './secrets.js';
import { isSafeSegment } from './state-root.js';
import { readSwitch } from './switches.js';

import type { IncomingMessage, ServerResponse } from 'node:http';
import type { AddressInfo } from 'node:net';
import type { Trigger } from './definition.js';
import type { EventAdapter, IntakeHeaders, IntakeProvider } from './event-adapters.js';
import type { Result } from './repo-config.js';
import type { SecretStoreOptions } from './secrets.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The one address the intake binds, so a webhook is never taken from a public interface. */
export const INTAKE_HOST = '127.0.0.1';

/** The port the intake binds when the operator names none. */
export const DEFAULT_INTAKE_PORT = 47800;

/** The path that answers whether the listener is up. It reads no body. */
export const HEALTH_PATH = '/healthz';

/** The path a provider posts its events to. */
export const EVENT_PATH = '/';

/** The vault name one provider's signing secret is stored under unless the operator names another. */
export function defaultSecretName(provider: IntakeProvider): string {
  return `${provider}-webhook`;
}

/** What one bot did with an event: the four outcomes that all reach a provider as 200. */
export type IntakeOutcome = 'enqueued' | 'duplicate' | 'paused' | 'disabled';

/** What one bot made of one event. */
export interface IntakeBotResult {
  /** The bot the event matched. */
  botId: string;
  /** What the intake did with the event for this bot. */
  outcome: IntakeOutcome;
  /** The request the event became, or null when the bot took nothing. */
  requestId: string | null;
}

/** One answer as this module builds it, before it is written to a response. */
export interface IntakeAnswer {
  /** The HTTP status the answer carries. */
  status: number;
  /** The JSON body the answer carries. */
  body: Record<string, unknown>;
}

/** Everything one event is handled with: the provider's facts, the queue it lands in and the secret it is checked against. */
export interface IntakeContext {
  /** The row of the provider the listener serves. */
  adapter: EventAdapter;
  /** The checkout whose bots the event is filtered against. */
  checkoutRoot: string;
  /** The repository identity of that checkout. */
  identity: string;
  /** The user-level state root the requests are enqueued under. */
  stateRoot: string;
  /** The signing secret's value, held in memory only and never logged or answered. */
  secret: string;
  /** The clock a signed timestamp is checked against. */
  now: () => Date;
}

/** What a caller gives to start the listener. */
export interface IntakeOptions {
  /** The provider whose webhooks this listener takes. */
  provider: IntakeProvider;
  /** The checkout whose bots the events are filtered against. */
  checkoutRoot: string;
  /** The port to bind, which defaults to `DEFAULT_INTAKE_PORT`, and 0 lets the system pick a free one. */
  port?: number;
  /** The vault name of the signing secret, defaulting to `defaultSecretName`. */
  secretName?: string;
  /** The environment identity and the state root are read from, defaulting to the process's own. */
  env?: NodeJS.ProcessEnv;
  /** Where the secret store reads from, defaulting to that environment. */
  secretStore?: SecretStoreOptions;
  /** The clock, defaulting to the system one. */
  now?: () => Date;
  /** Where one line per answer goes, defaulting to standard error. */
  log?: (line: string) => void;
}

/** A listener that is up, with the address it bound and a way to stop it. */
export interface IntakeServer {
  /** The address the socket bound, read back from the server, so a caller can check the bind. */
  host: string;
  /** The port it bound, which is the one the system picked when 0 was asked for. */
  port: number;
  /** Milliseconds a client has to send its headers, read back from the server. */
  headersTimeout: number;
  /** Milliseconds a client has to send its whole request, read back from the server. */
  requestTimeout: number;
  /** Stop the listener and resolve once it has closed. */
  close(): Promise<void>;
}

// ───────────────────────────────────────────────────────────────────
// 2. HELPERS
// ───────────────────────────────────────────────────────────────────

/** One refusal in the shape every answer takes. A reason is a fixed word, never a value taken from the request. */
function refusal(status: number, reason: string): IntakeAnswer {
  return { status, body: { ok: false, reason } };
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * The bots of one checkout that take this provider's events, sorted by id.
 * The bots are read on every event, so a bot added or stopped needs no
 * restart. A definition that does not read, or whose id is not its folder
 * name, is skipped rather than failing the whole event.
 */
function eventBots(
  checkoutRoot: string,
  provider: IntakeProvider,
): Array<{ botId: string; trigger: Extract<Trigger, { kind: 'event' }> }> {
  let names: string[];
  try {
    names = readdirSync(join(checkoutRoot, 'bots'));
  } catch {
    return [];
  }
  const bots: Array<{ botId: string; trigger: Extract<Trigger, { kind: 'event' }> }> = [];
  for (const name of names) {
    if (!isSafeSegment(name)) continue;
    const definition = readDefinition(definitionPath(checkoutRoot, name));
    if (!definition.ok) continue;
    if (definition.value.id !== name) continue;
    const trigger = definition.value.trigger;
    if (trigger.kind !== 'event') continue;
    if (trigger.source !== provider) continue;
    bots.push({ botId: name, trigger });
  }
  return bots.sort((left, right) => (left.botId < right.botId ? -1 : left.botId > right.botId ? 1 : 0));
}

/** Write one answer as JSON, with the newline a line-based client expects. */
function send(response: ServerResponse, answer: IntakeAnswer): void {
  response.writeHead(answer.status, { 'content-type': 'application/json' });
  response.end(`${JSON.stringify(answer.body)}\n`);
}

/**
 * One line's worth of what an answer holds, for the log. A refusal is its
 * reason, a health answer says so and an event answer counts what each bot
 * did with it, so an operator reads the outcome without the body.
 */
function summary(answer: IntakeAnswer): string {
  const body = answer.body;
  if (body.ok === false) return typeof body.reason === 'string' ? body.reason : 'refused';
  const bots = Array.isArray(body.bots) ? body.bots : null;
  if (bots === null) return 'healthz';
  const counts: Record<IntakeOutcome, number> = { enqueued: 0, duplicate: 0, paused: 0, disabled: 0 };
  for (const entry of bots) {
    if (!isPlainObject(entry)) continue;
    const outcome = entry.outcome;
    if (outcome === 'enqueued' || outcome === 'duplicate' || outcome === 'paused' || outcome === 'disabled') {
      counts[outcome] += 1;
    }
  }
  const event = typeof body.event === 'string' ? body.event : '';
  return `${event} enqueued=${counts.enqueued} duplicate=${counts.duplicate} paused=${counts.paused} disabled=${counts.disabled}`;
}

// ───────────────────────────────────────────────────────────────────
// 3. HANDLE ONE EVENT
// ───────────────────────────────────────────────────────────────────

/**
 * Take one provider event and enqueue one request per bot it matches.
 *
 * The order is the whole point. The size bound runs before any byte is
 * parsed, the signature runs over the raw bytes before the body is read as
 * text, and the signed timestamp runs before the event is read. The event
 * name is read before the bots are filtered, and the event id is required
 * only once a bot takes the event, so an event no bot takes is answered 200
 * even with no id. A duplicate, a filtered event and a bot that is paused
 * or disabled all answer 200, so a provider never retries them, while a bad
 * signature and a stale timestamp answer 401 so it may.
 *
 * @param context - The provider's facts, the queue and the signing secret.
 * @param rawBody - The request body exactly as it arrived, so the signature covers those bytes.
 * @param headers - The request headers by lower-case name.
 * @returns The answer to send, with one result per bot the event matched.
 */
export function handleIntakeEvent(context: IntakeContext, rawBody: Buffer, headers: IntakeHeaders): IntakeAnswer {
  const adapter = context.adapter;

  if (rawBody.length > adapter.bodyLimitBytes) return refusal(413, 'intake-body-too-large');
  if (!verifySignature(adapter, rawBody, headers, context.secret)) return refusal(401, 'intake-signature-invalid');

  let payload: unknown;
  try {
    payload = JSON.parse(rawBody.toString('utf8'));
  } catch {
    return refusal(400, 'intake-body-invalid');
  }
  if (!isPlainObject(payload)) return refusal(400, 'intake-body-invalid');

  const clock = checkTimestamp(adapter, payload, context.now());
  if (!clock.ok) return refusal(401, clock.reason);

  const name = readEventName(adapter, headers, payload);
  if (!name.ok) return refusal(400, 'intake-event-invalid');
  const eventType = name.value;

  const matched = eventBots(context.checkoutRoot, adapter.provider)
    .filter((bot) => eventMatchesStart(bot.trigger, eventType, payload));

  // An event no bot takes is answered before its id is required, so a provider that sends none for an event nothing wants never gets a refusal it would retry.
  if (matched.length === 0) {
    return { status: 200, body: { ok: true, provider: adapter.provider, event: eventType, bots: [] } };
  }

  const id = readEventId(adapter, headers, payload);
  if (!id.ok) return refusal(400, 'intake-event-invalid');
  const eventId = id.value;

  const prompt = renderEventFields({ ...payload, event: eventType }, adapter.promptFields);
  const results: IntakeBotResult[] = [];

  for (const bot of matched) {
    if (readSwitch(context.stateRoot, context.identity, bot.botId, 'disabled') !== null) {
      results.push({ botId: bot.botId, outcome: 'disabled', requestId: null });
      continue;
    }
    if (readSwitch(context.stateRoot, context.identity, bot.botId, 'paused') !== null) {
      results.push({ botId: bot.botId, outcome: 'paused', requestId: null });
      continue;
    }

    const request = buildRequest({
      kind: 'run',
      workflowId: bot.botId,
      prompt,
      source: adapter.provider,
      eventId,
      origin: `intake ${adapter.provider} ${eventType}`,
      target: { identity: context.identity, path: context.checkoutRoot },
      now: context.now(),
    });
    if (!request.ok) return refusal(500, 'intake-enqueue-failed');

    const sent = enqueueRequest(context.stateRoot, request.value);
    if (!sent.ok) return refusal(500, 'intake-enqueue-failed');

    results.push({ botId: bot.botId, outcome: sent.value.status, requestId: sent.value.requestId });
  }

  return { status: 200, body: { ok: true, provider: adapter.provider, event: eventType, bots: results } };
}

// ───────────────────────────────────────────────────────────────────
// 4. THE LISTENER
// ───────────────────────────────────────────────────────────────────

/**
 * Bind the intake on the loopback address and answer one provider's
 * webhooks until the operator stops it.
 *
 * The secret is resolved once, before the port is bound, so a listener
 * that cannot read its secret never takes a request. A refused secret
 * comes back as it is and its reason and detail never hold a value.
 *
 * @param options - The provider, the checkout, the port and the overrides.
 * @returns The running listener with the address it bound, or a refusal for a bad config, an unknown identity, an unreadable secret or a port that could not be bound.
 */
export async function startIntake(options: IntakeOptions): Promise<Result<IntakeServer>> {
  const adapter = adapterFor(options.provider);
  const env = options.env ?? process.env;
  const now = options.now ?? (() => new Date());
  const log = options.log ?? ((line: string) => { process.stderr.write(`${line}\n`); });

  const queue = queueContext(options.checkoutRoot, env);
  if (!queue.ok) return queue;
  const { identity, stateRoot } = queue.value;

  const secretName = options.secretName ?? defaultSecretName(options.provider);
  const secret = resolveSecret(stateRoot, identity, secretName, options.secretStore ?? { env });
  if (!secret.ok) return secret;
  // A value file emptied outside the vault's own set reads back empty, and an empty HMAC key would let anyone sign an event.
  if (secret.value.trim() === '') return { ok: false, reason: 'secret-empty', detail: `${secretName} holds no value` };

  // A marker of a source that signs a timestamp is replayable only while its time is fresh, so the old ones may go as it starts.
  const days = queue.value.config.retention.seenMarkerDays;
  if (typeof days === 'number') {
    const pruned = pruneSeenMarkers(queueFolders(stateRoot, identity), {
      sources: timestampSignedSources(),
      maxAgeDays: days,
      now: now(),
    });
    if (pruned.ok && pruned.value.removed.length > 0) log(`intake: pruned ${pruned.value.removed.length} seen markers`);
  }

  const context: IntakeContext = {
    adapter,
    checkoutRoot: options.checkoutRoot,
    identity,
    stateRoot,
    secret: secret.value,
    now,
  };

  const server = createServer((request: IncomingMessage, response: ServerResponse) => {
    const path = (request.url ?? '/').split('?')[0];
    const method = request.method ?? '';
    // The log names only a route this listener serves, so no text the client chose reaches a log line.
    const route = path === HEALTH_PATH || path === EVENT_PATH ? path : '-';

    // Every answer leaves by this one door, so a line is logged for each and no line can hold a header, a body or the secret.
    const reply = (answer: IntakeAnswer): void => {
      send(response, answer);
      log(`intake: ${options.provider} ${method} ${route} ${answer.status} ${summary(answer)}`);
    };

    if (path === HEALTH_PATH) {
      reply(method === 'GET' ? { status: 200, body: { ok: true } } : refusal(405, 'intake-method-not-allowed'));
      return;
    }

    if (path === EVENT_PATH) {
      if (method !== 'POST') {
        reply(refusal(405, 'intake-method-not-allowed'));
        return;
      }

      // A body past the limit is still read to its end, so the client reads the answer instead of a reset, but its bytes are dropped rather than kept.
      const chunks: Buffer[] = [];
      let total = 0;
      request.on('data', (chunk: Buffer): void => {
        total += chunk.length;
        if (total > adapter.bodyLimitBytes) return;
        chunks.push(chunk);
      });
      request.on('end', (): void => {
        try {
          if (total > adapter.bodyLimitBytes) {
            reply(refusal(413, 'intake-body-too-large'));
            return;
          }
          reply(handleIntakeEvent(context, Buffer.concat(chunks), request.headers));
        } catch {
          reply(refusal(500, 'intake-enqueue-failed'));
        }
      });
      return;
    }

    reply(refusal(404, 'intake-not-found'));
  });

  return new Promise<Result<IntakeServer>>((resolve) => {
    const close = (): Promise<void> => new Promise<void>((resolveClose) => {
      server.close(() => resolveClose());
    });

    // A port another process holds is reported as one refusal, and the error code is the whole detail.
    server.once('error', (error: Error) => {
      const code = (error as NodeJS.ErrnoException | null)?.code;
      resolve({ ok: false, reason: 'intake-listen-failed', detail: typeof code === 'string' ? code : 'unknown error' });
    });

    server.once('listening', () => {
      const { address, port } = server.address() as AddressInfo;
      log(`intake: listening on ${address}:${port} for ${options.provider}`);
      resolve({
        ok: true,
        value: {
          host: address,
          port,
          headersTimeout: server.headersTimeout,
          requestTimeout: server.requestTimeout,
          close,
        },
      });
    });

    // A client gets ten seconds for its headers and thirty for the whole request, so an oversized body that is drained cannot hold the listener for Node's five minute default.
    server.headersTimeout = 10_000;
    server.requestTimeout = 30_000;
    server.listen(options.port ?? DEFAULT_INTAKE_PORT, INTAKE_HOST);
  });
}
