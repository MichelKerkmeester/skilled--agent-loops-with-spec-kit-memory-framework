// ───────────────────────────────────────────────────────────────────
// MODULE: ClickUp Poll Fetcher
// ───────────────────────────────────────────────────────────────────
//
// It runs inside the operator-side intake, never in a bot or a precheck.
// It reads the ClickUp tasks updated since the last pass and the time each
// entered its current status. Every request goes through a fetch its caller
// passes in, the token travels only in the Authorization header, and a
// failed pass queues nothing and leaves the cursor where it was.

import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

import { writeStateAtomic } from '../../../system-deep-loop/runtime/lib/deep-loop/atomic-state.js';
import { translateCronStarts } from './cron-translator.js';
import { pollIntake, pollLeftOut, pollStartExpressions, STATUS_TASK_ID_PATTERN } from './event-intake.js';
import { queueContext } from './request-queue.js';
import { nextSlots } from './slot-lister.js';
import { identityStatePaths, STATE_DIR_MODE } from './state-root.js';

import type { ReconcileResult, StatusEntry } from './event-intake.js';
import type { Result } from './repo-config.js';
import type { SecretStoreOptions } from './secrets.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The ClickUp REST base every request is built on. */
export const CLICKUP_API_BASE = 'https://api.clickup.com/api/v2';

/** The pages of the task list one pass reads at most. */
export const POLL_PAGE_LIMIT = 5;

/** The tasks ClickUp returns on a full page. */
export const POLL_PAGE_SIZE = 100;

/** The task ids one time-in-status request carries at most. */
export const POLL_BULK_LIMIT = 100;

/** How long one request may take before its signal aborts it, in milliseconds. */
export const POLL_REQUEST_TIMEOUT_MS = 10_000;

/** The retries of one request after a 429. */
export const POLL_RETRY_LIMIT = 3;

/** The largest Retry-After a pass honours, in seconds. */
export const POLL_RETRY_AFTER_MAX_SECONDS = 60;

/** A ClickUp team id: 1 to 20 digits. */
export const CLICKUP_TEAM_ID_PATTERN = /^[0-9]{1,20}$/;

/** The part of a response the fetcher reads. */
export interface PollResponse {
  /** The HTTP status the provider answered with. */
  status: number;
  /** The response headers, read by name. */
  headers: { get(name: string): string | null };
  /** The body as text, which is parsed only once the status is a success. */
  text(): Promise<string>;
}

/** The fetch a caller passes in. It is required, so no request ever reaches the network by default. */
export type PollFetch = (
  url: string,
  init: { method: 'GET'; headers: Record<string, string>; signal: AbortSignal },
) => Promise<PollResponse>;

/** What a caller gives to run one poll pass. */
export interface ClickUpPollOptions {
  /** The checkout whose bots the entries are filtered against. */
  checkoutRoot: string;
  /** The ClickUp team the tasks are read from. */
  teamId: string;
  /** The vault name of the API token, defaulting to the intake's own. */
  tokenName?: string;
  /** The environment identity and the state root are read from, defaulting to the process's own. */
  env?: NodeJS.ProcessEnv;
  /** Where the token store reads from, defaulting to that environment. */
  secretStore?: SecretStoreOptions;
  /** The clock, defaulting to the system one. */
  now?: () => Date;
  /** The fetch every request goes through. It is required, so the module never reaches the network on its own. */
  fetch: PollFetch;
  /** The wait between a 429 and its retry, defaulting to a timer, so a test passes one that records the wait. */
  sleep?: (ms: number) => Promise<void>;
}

/** What one pass did: the results per bot and the cursor it advanced to. */
export interface ClickUpPollPass {
  /** One result per bot the entries reached. */
  results: ReconcileResult[];
  /** The cursor the pass reached, which the next pass reads from. */
  cursor: number;
}

/**
 * A failed request or a shape the pass does not take.
 *
 * The message is one fixed word, so it never carries a token, a URL or any
 * text the provider sent.
 */
class PollFailure extends Error {
  constructor(word: string) {
    super(word);
    this.name = 'PollFailure';
  }
}

// ───────────────────────────────────────────────────────────────────
// 2. HELPERS
// ───────────────────────────────────────────────────────────────────

/** Whether a value is a plain object, which is the only shape a provider body may take. */
function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * The file one team's poll cursor is kept in, under the identity's state root.
 *
 * @param stateRoot - The user-level state root.
 * @param identity - The repository identity the cursor belongs to.
 * @param teamId - The ClickUp team the cursor follows.
 * @returns The cursor file path.
 */
export function pollCursorFile(stateRoot: string, identity: string, teamId: string): string {
  return join(identityStatePaths(stateRoot, identity).base, 'intake-poll', `clickup-${teamId}.json`);
}

/**
 * The cursor a previous pass wrote.
 *
 * A missing file is no cursor, which is a first pass. Every other file that
 * does not read as a version 1 cursor fails the pass instead, so a newer or
 * damaged file is never overwritten and no cursor is lost silently.
 *
 * @param path - The cursor file path.
 * @returns The cursor, null for a missing file, or the unreadable refusal for any other file that is not a version 1 cursor.
 */
function readPollCursor(path: string): Result<number | null> {
  let text: string;
  try {
    text = readFileSync(path, 'utf8');
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') return { ok: true, value: null };
    return { ok: false, reason: 'intake-poll-cursor-unreadable' };
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return { ok: false, reason: 'intake-poll-cursor-unreadable' };
  }
  if (!isPlainObject(parsed)) return { ok: false, reason: 'intake-poll-cursor-unreadable' };
  if (parsed.schemaVersion !== 1) return { ok: false, reason: 'intake-poll-cursor-unreadable' };
  const cursor = parsed.cursor;
  if (typeof cursor !== 'number' || !Number.isSafeInteger(cursor) || cursor < 0) {
    return { ok: false, reason: 'intake-poll-cursor-unreadable' };
  }
  return { ok: true, value: cursor };
}

/**
 * Write the cursor a pass reached, creating the folder it lives in.
 *
 * @param path - The cursor file path.
 * @param cursor - The cursor to store.
 */
function writePollCursor(path: string, cursor: number): void {
  mkdirSync(dirname(path), { recursive: true, mode: STATE_DIR_MODE });
  writeStateAtomic(path, { schemaVersion: 1, cursor });
}

/**
 * A provider time as UNIX milliseconds.
 *
 * @param value - The provider's digit string or whole number.
 * @returns The time in milliseconds, or null when the value is neither.
 */
function msField(value: unknown): number | null {
  if (typeof value === 'string') return /^\d{1,16}$/.test(value) ? Number(value) : null;
  if (typeof value === 'number' && Number.isSafeInteger(value) && value >= 0) return value;
  return null;
}

/** The wait a 429 asks for when ClickUp's reset header lies ahead, capped at the largest honoured wait. */
function rateLimitResetWait(header: string | null, now: Date): number | null {
  if (header === null || !/^\d{1,16}$/.test(header)) return null;
  const value = Number(header);
  // ClickUp documents the header as a Unix timestamp without its unit, so a value of 13 or more
  // digits is read as milliseconds and a shorter one as seconds.
  const resetMs = value >= 1_000_000_000_000 ? value : value * 1000;
  const wait = resetMs - now.getTime();
  if (wait <= 0) return null;
  return Math.min(Math.ceil(wait), POLL_RETRY_AFTER_MAX_SECONDS * 1000);
}

/**
 * Read one JSON body, retrying a 429 within the retry limit.
 *
 * A throw from the fetch itself, such as the timeout abort, is left to
 * propagate, so the caller sees the same failure the request did.
 *
 * @param url - The request URL.
 * @param token - The API token, which travels only in the Authorization header.
 * @param fetch - The caller's fetch.
 * @param sleep - The wait between a 429 and its retry.
 * @param now - The clock a rate-limit reset is measured from.
 * @param extraHeaders - The headers this request adds beyond the two every request sends, defaulting to none.
 * @returns The parsed body.
 * @throws PollFailure for a status outside 200 to 299, a body that does not parse or a 429 past the retry limit.
 */
async function getJson(
  url: string,
  token: string,
  fetch: PollFetch,
  sleep: (ms: number) => Promise<void>,
  now: () => Date,
  extraHeaders: Record<string, string> = {},
): Promise<unknown> {
  for (let attempt = 0; ; attempt += 1) {
    const response = await fetch(url, {
      method: 'GET',
      headers: { Authorization: token, Accept: 'application/json', ...extraHeaders },
      signal: AbortSignal.timeout(POLL_REQUEST_TIMEOUT_MS),
    });

    if (response.status === 429) {
      if (attempt >= POLL_RETRY_LIMIT) throw new PollFailure('rate-limit');
      const header = response.headers.get('Retry-After');
      const seconds = header !== null && /^\d+$/.test(header) ? Number(header) : null;
      const wait =
        rateLimitResetWait(response.headers.get('X-RateLimit-Reset'), now()) ??
        (seconds !== null && seconds <= POLL_RETRY_AFTER_MAX_SECONDS ? seconds * 1000 : 1000 * 2 ** attempt);
      await sleep(wait);
      continue;
    }
    if (response.status < 200 || response.status > 299) throw new PollFailure('status');

    const text = await response.text();
    try {
      return JSON.parse(text) as unknown;
    } catch {
      throw new PollFailure('body');
    }
  }
}

// ───────────────────────────────────────────────────────────────────
// 3. FETCH
// ───────────────────────────────────────────────────────────────────

/**
 * Read the status entries ClickUp holds for one team since a cursor.
 *
 * The provider facts this rests on are inferred, not confirmed, so every
 * shape it does not expect fails the pass rather than being skipped.
 *
 * ClickUp documents `last_page` only on the List endpoint, so on the team
 * endpoint a page of fewer than 100 tasks is what ends the list.
 *
 * @param input - The token, the team, the cursor, the caller's fetch, its sleep and its clock.
 * @returns The entries entered after the cursor, in the order the task list gave them, and the cursor the pass reached.
 * @throws PollFailure for a status, a body, a page limit or a time-in-status shape it does not take.
 */
export async function fetchStatusEntries(input: {
  token: string;
  teamId: string;
  since: number;
  fetch: PollFetch;
  sleep: (ms: number) => Promise<void>;
  now: () => Date;
}): Promise<{ entries: StatusEntry[]; cursor: number }> {
  const collected: { id: string; updated: number }[] = [];
  let done = false;

  for (let page = 0; page < POLL_PAGE_LIMIT; page += 1) {
    const url =
      `${CLICKUP_API_BASE}/team/${encodeURIComponent(input.teamId)}/task` +
      `?page=${page}&order_by=updated&reverse=true&subtasks=true&include_closed=true&date_updated_gt=${input.since}`;
    const body = await getJson(url, input.token, input.fetch, input.sleep, input.now);
    if (!isPlainObject(body) || !Array.isArray(body.tasks)) throw new PollFailure('body');

    for (const task of body.tasks) {
      if (!isPlainObject(task)) throw new PollFailure('body');
      const id = task.id;
      const updated = msField(task.date_updated);
      if (typeof id !== 'string' || !STATUS_TASK_ID_PATTERN.test(id) || updated === null) throw new PollFailure('body');
      collected.push({ id, updated });
    }

    if (body.last_page === true) {
      done = true;
      break;
    }
    if (typeof body.last_page !== 'boolean' && body.tasks.length < POLL_PAGE_SIZE) {
      done = true;
      break;
    }
  }
  if (!done) throw new PollFailure('page-limit');

  let cursor = input.since;
  for (const task of collected) if (task.updated > cursor) cursor = task.updated;
  if (collected.length === 0) return { entries: [], cursor };

  const ids: string[] = [];
  for (const task of collected) if (!ids.includes(task.id)) ids.push(task.id);

  const entries: StatusEntry[] = [];
  for (let start = 0; start < ids.length; start += POLL_BULK_LIMIT) {
    const chunk = ids.slice(start, start + POLL_BULK_LIMIT);
    const url =
      `${CLICKUP_API_BASE}/task/bulk_time_in_status/task_ids?` +
      chunk.map((id) => `task_ids=${encodeURIComponent(id)}`).join('&');
    // The time-in-status endpoints list this header as required, and the task list does not.
    const body = await getJson(url, input.token, input.fetch, input.sleep, input.now, {
      'Content-Type': 'application/json',
    });
    if (!isPlainObject(body)) throw new PollFailure('time-in-status');

    for (const id of chunk) {
      if (!Object.prototype.hasOwnProperty.call(body, id)) throw new PollFailure('time-in-status');
      const record = body[id];
      if (!isPlainObject(record)) throw new PollFailure('time-in-status');
      const current = record.current_status;
      if (!isPlainObject(current)) throw new PollFailure('time-in-status');
      const status = current.status;
      if (typeof status !== 'string' || status === '') throw new PollFailure('time-in-status');
      const total = current.total_time;
      const enteredAt = isPlainObject(total) ? msField(total.since) : null;
      if (enteredAt === null) throw new PollFailure('time-in-status');
      // A task can change for another reason long after it entered its status, and only an entry after the cursor is a move this pass missed.
      if (enteredAt > input.since) entries.push({ taskId: id, status, enteredAt });
    }
  }

  return { entries, cursor };
}

// ───────────────────────────────────────────────────────────────────
// 4. THE PASS
// ───────────────────────────────────────────────────────────────────

/**
 * Run one poll pass, which the intake runs on its cron start.
 *
 * The token is read from the vault by name inside `pollIntake` and travels
 * only in the Authorization header. The cursor is written only after the
 * pass succeeded, and a first pass with no cursor only records now, so a
 * first poll never replays the workspace's history.
 *
 * @param options - The checkout, the team, the token name, the caller's fetch and the overrides.
 * @returns The results per bot and the cursor the pass reached, or a refusal for a bad team id, a bad config, an unknown identity, an unreadable cursor file, an unreadable or empty token or a failed poll.
 */
export async function pollClickUp(options: ClickUpPollOptions): Promise<Result<ClickUpPollPass>> {
  if (!CLICKUP_TEAM_ID_PATTERN.test(options.teamId)) return { ok: false, reason: 'intake-poll-team-invalid' };

  const env = options.env ?? process.env;
  const now = options.now ?? (() => new Date());
  const sleep =
    options.sleep ??
    ((ms: number) =>
      new Promise<void>((resolve) => {
        setTimeout(resolve, ms);
      }));

  const queue = queueContext(options.checkoutRoot, env);
  if (!queue.ok) return queue;
  const { identity, stateRoot } = queue.value;

  const path = pollCursorFile(stateRoot, identity, options.teamId);
  const stored = readPollCursor(path);
  if (!stored.ok) return stored;
  const previous = stored.value;
  let next = previous ?? now().getTime();

  const fetchEntries = async (token: string): Promise<StatusEntry[]> => {
    if (previous === null) return [];
    const got = await fetchStatusEntries({
      token,
      teamId: options.teamId,
      since: previous,
      fetch: options.fetch,
      sleep,
      now,
    });
    next = got.cursor;
    return got.entries;
  };

  const result = await pollIntake({
    provider: 'clickup',
    checkoutRoot: options.checkoutRoot,
    tokenName: options.tokenName,
    env,
    secretStore: options.secretStore,
    now,
    fetchEntries,
  });
  if (!result.ok) return result;

  if (previous === null || next !== previous) writePollCursor(path, next);
  return { ok: true, value: { results: result.value, cursor: next } };
}

// ───────────────────────────────────────────────────────────────────
// 5. THE POLL SCHEDULE
// ───────────────────────────────────────────────────────────────────

/** The longest wait one timer holds. A longer wait would overflow the timer and fire at once, so it is taken in steps. */
export const POLL_TIMER_MAX_MS = 86_400_000;

/** How long the schedule waits before it reads the bots again when none of them holds a poll start. */
export const POLL_IDLE_RECHECK_MS = 900_000;

/** What a caller gives to start the schedule. */
export interface PollScheduleOptions {
  /** The checkout whose bots the poll starts are read from. */
  checkoutRoot: string;
  /** The ClickUp team every pass reads. */
  teamId: string;
  /** The vault name of the API token, defaulting to the intake's own. */
  tokenName?: string;
  /** The environment identity and the state root are read from, defaulting to the process's own. */
  env?: NodeJS.ProcessEnv;
  /** Where the token store reads from, defaulting to that environment. */
  secretStore?: SecretStoreOptions;
  /** The clock, defaulting to the system one. */
  now?: () => Date;
  /** The fetch every request of a pass goes through. */
  fetch: PollFetch;
  /** The wait between a 429 and its retry, defaulting to a timer. */
  sleep?: (ms: number) => Promise<void>;
  /** Starts a timer, defaulting to setTimeout, so a test fires the slots by hand. */
  setTimer?: (run: () => void, ms: number) => unknown;
  /** Clears a timer setTimer returned, defaulting to clearTimeout. */
  clearTimer?: (handle: unknown) => void;
  /** Where each pass writes its one line, which names counts and a refusal reason and never the token. */
  log: (line: string) => void;
}

/** A running schedule, which one call stops. */
export interface PollSchedule {
  /** Stops the schedule: no timer stays armed and no new pass starts. */
  stop(): void;
}

/**
 * Start the schedule that runs one poll pass on each slot of the poll starts.
 *
 * The slots are the merged cron starts of every bot that holds a cron start
 * beside a ClickUp event start, so a bot with several starts polls once per
 * merged slot. A bot the poll leaves out is named in one line when the
 * schedule arms, so its missing reconcile leg is visible. A pass that fails
 * logs its reason and the schedule arms the following slot, so one bad pass
 * never ends the schedule.
 *
 * @param options - The checkout, the team, the caller's fetch, its timers and its log.
 * @returns The running schedule, which one call stops.
 */
export function startPollSchedule(options: PollScheduleOptions): PollSchedule {
  const now = options.now ?? (() => new Date());
  const setTimer = options.setTimer ?? ((run: () => void, ms: number) => setTimeout(run, ms));
  const clearTimer = options.clearTimer ?? ((handle: unknown) => clearTimeout(handle as NodeJS.Timeout));
  let stopped = false;
  let handle: unknown = null;
  let lastSlot: Date | null = null;
  const reported = new Set<string>();

  function arm(): void {
    if (stopped) return;
    const at = now();
    // A bot left out of the poll is named once, so the operator sees that its reconcile leg is off.
    for (const leftOut of pollLeftOut(options.checkoutRoot, 'clickup', at)) {
      const key = `${leftOut.botId} ${leftOut.reason}`;
      if (reported.has(key)) continue;
      reported.add(key);
      options.log(`bots: intake clickup poll leaves out ${leftOut.botId}: ${leftOut.reason}`);
    }
    const expressions = pollStartExpressions(options.checkoutRoot, 'clickup');
    if (expressions.length === 0) {
      handle = setTimer(arm, POLL_IDLE_RECHECK_MS);
      return;
    }
    const translation = translateCronStarts(expressions);
    if (!translation.ok) {
      options.log(`bots: intake clickup poll refused ${translation.reason}`);
      handle = setTimer(arm, POLL_IDLE_RECHECK_MS);
      return;
    }
    // A timer can wake a moment early, so the next slot is read after the last slot polled as well as after now.
    const after = lastSlot !== null && lastSlot.getTime() > at.getTime() ? lastSlot : at;
    const next = nextSlots(translation.value, after, 1);
    const slot = next.ok ? next.value[0] : undefined;
    if (slot === undefined) {
      handle = setTimer(arm, POLL_IDLE_RECHECK_MS);
      return;
    }
    const wait = Math.max(0, slot.getTime() - at.getTime());
    if (wait > POLL_TIMER_MAX_MS) {
      handle = setTimer(arm, POLL_TIMER_MAX_MS);
      return;
    }
    handle = setTimer(() => {
      lastSlot = slot;
      void pass();
    }, wait);
  }

  async function pass(): Promise<void> {
    if (stopped) return;
    try {
      const result = await pollClickUp({
        checkoutRoot: options.checkoutRoot,
        teamId: options.teamId,
        tokenName: options.tokenName,
        env: options.env,
        secretStore: options.secretStore,
        now,
        fetch: options.fetch,
        sleep: options.sleep,
      });
      if (result.ok) {
        const queued = result.value.results.filter((row) => row.outcome === 'enqueued').length;
        options.log(`bots: intake clickup poll found ${result.value.results.length} and queued ${queued}`);
      } else {
        // The reason alone is logged, since a detail could quote what the provider sent.
        options.log(`bots: intake clickup poll refused ${result.reason}`);
      }
    } catch {
      options.log('bots: intake clickup poll refused intake-poll-failed');
    }
    arm();
  }

  arm();
  return {
    stop: () => {
      stopped = true;
      if (handle !== null) clearTimer(handle);
      handle = null;
    },
  };
}
