// ───────────────────────────────────────────────────────────────────
// MODULE: Request Drain
// ───────────────────────────────────────────────────────────────────
//
// One pass over the watched folder: claim each request by rename, hand it
// to the bot runner and route the outcome, so every request leaves the
// watched folder. A run (completed or parked on a question) is done. A
// refusal is quarantined with its cause and never retried, because running
// it again would be refused the same way; a request for a paused bot or a
// bot held by an open question is quarantined too and is not replayed when
// the pause lifts or the question is answered. A failure goes back with a
// growing delay until the retry bound, then to quarantine, except a run that
// already ran (its result event went unrecorded) or an author error, which are
// quarantined at once: a run is never dispatched twice. A busy bot (a held
// lease or an answered question waiting for its resume) sends the request back
// with a not-before time and no attempt counted until an age bound, and so does
// a run the model provider refused, which waits at least ten minutes; a pass
// skips a request that is not yet due. A claim whose drain died goes back to
// the inbox only when nothing shows it was dispatched, and to quarantine when a
// lease side file or a run record names it. With lanes configured, bots that
// cannot collide run side by side, one request at a time per bot. A pass handles only
// what was in the folder when it started, so a request retried in this pass
// waits for the next one. Only a setup fault (no identity, no usable run
// folder, no executor on PATH) stops the pass, with the claimed request put
// back, so a broken setup never burns the queue. A request that carries a
// conversation id gets its one bot message appended here when its run is done
// or quarantined. A queued chat request's block is rendered from its
// conversation file just before the run, so it sees every reply that landed
// while it waited. A chat request is never retried, because a second dispatch
// would answer twice. A run the drain dispatched that completes may continue a
// declared workflow chain. The drain queues each step whose needs are all
// complete, with source `chain`, only while the workflow file's sha256 equals
// the one an operator approved, at most CHAIN_STEP_CAP steps per chain run and
// each step at most once. A fault while following a chain never changes the
// request's route or stops the pass.
//
// The queue's identity and state root are resolved under `resolveEnv` when it
// is given, and passed on to every run, while the runs execute under `env`. A
// library caller that is not the launchd-started drain job passes the job's
// environment from the installer's `jobEnv` as `resolveEnv`, so it drains the
// inbox the job watches.

import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { CHAIN_SOURCE, chainKey, chainStartStep, parseChainKey, planChain, readChainProgress, readWorkflowWithDigest, withChainLock, workflowFilePath, workflowsStartedBy, writeChainProgress } from './chain.js';
import {
  atRetryBound,
  claimOwnerTime,
  claimRequest,
  deferRequest,
  enqueueRequest,
  finishRequest,
  listClaimed,
  listInbox,
  listInboxInSendOrder,
  MALFORMED_REQUEST_REASON,
  notDueYet,
  requestConversation,
  orphanedClaimDetail,
  PROVIDER_UNAVAILABLE,
  PROVIDER_WAIT_MIN_MS,
  queueFolders,
  quarantineRequest,
  readClaimed,
  releaseClaim,
  retryRequest,
  RETRY_BOUND_REASON,
  WAIT_BOUND_REASON,
  waitedPastBound,
} from './request-queue.js';
import { appendMessage, botMessage, CHAT_SOURCE, conversationFile, failedText, needsYouText, readConversationAtDispatch, renderDispatchBlock, replyText } from './conversation.js';
import { identityKey } from './identity.js';
import { readNeedsYouItem } from './needs-you.js';
import { buildRequest } from './request-record.js';
import { POSTCHECK_FAILED, RESULT_EVENT_UNRECORDED, setRunWorkflow, STOPPED_BY_OPERATOR } from './run-record.js';
import { settleRunChild, sideFilesNaming } from './run-control.js';
import { resolveBotContext, runBot as defaultRunBot } from './runner.js';
import { definitionPath, readDefinition, resolveIsolation } from './definition.js';
import { identityStatePaths, isSafeSegment, readWorkflowApproval } from './state-root.js';

import type { ChainLink, ChainProgress, WorkflowRead } from './chain.js';
import type { ConversationMessage } from './conversation.js';
import type { RepoConfig, Result } from './repo-config.js';
import type { QueuedRequest } from './request-record.js';
import type { RunBotInput, RunOutcome } from './runner.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** Holds where one request ends after its run. */
export type DrainOutcome = 'ran' | 'retry' | 'deferred' | 'quarantined' | 'lost-claim';

/** Holds one request's line in a drain report. */
export interface DrainLine {
  /** The request id, or the entry's file name when it is not a request. */
  requestId: string;
  outcome: DrainOutcome;
  /** The quarantine reason, or for a deferred request the cause that deferred it, null otherwise. */
  reason: string | null;
  runId: string | null;
  /** The run's own outcome, null when no run was attempted or the runner threw. */
  run: RunOutcome | null;
  /** The bot message this pass appended to the request's conversation, null when it appended none. */
  reply: ConversationMessage | null;
}

/** Holds what one drain pass reports. */
export interface DrainReport {
  lines: DrainLine[];
  /**
   * Entries already in the claimed folder when the pass began: in flight elsewhere, or left by a crash. A claim the
   * pass puts back for another attempt is left out, because it is in the inbox again and waits there for its retry time.
   */
  claimedAtStart: string[];
  /** Entries in the watched folder when the pass ended. */
  remaining: number;
}

/** Holds what one drain pass needs to run. */
export interface DrainInput {
  checkoutRoot: string;
  skilledTree: string;
  env?: NodeJS.ProcessEnv;
  /** The environment identity and the state root are resolved under; defaults to `env`. */
  resolveEnv?: NodeJS.ProcessEnv;
  /** Options passed through to every run; tests pin the recursion guard's host reads here. */
  runOptions?: Pick<RunBotInput, 'guard' | 'buildCommand' | 'minuteMs'>;
  /** Replaces the bot runner; only tests use it. */
  runBot?: (input: RunBotInput) => Promise<RunOutcome>;
  /** When given, the pass handles only these request ids and leaves every other entry in the watched folder untouched. A chat message drains exactly the one request it queued. */
  requestIds?: readonly string[];
  /**
   * The digest an operator approved for one workflow file, `sha256:<hex>`, or null when none was approved. The drain
   * follows a chain only while the file's digest equals it. Absent means the digest the operator approved through
   * `bots workflow approve`, read from the state root the pass drains, so a test may pass its own.
   */
  approvedWorkflowDigest?: (workflowId: string) => string | null;
  /** The clock the pass reads for due times, deferrals and the age bound. Defaults to the wall clock. Tests pin it. */
  clock?: () => Date;
  /** How many bots the pass runs side by side. Absent means the checkout's `drainLanes`, else one. */
  lanes?: number;
}

/** The quarantine reason of a request the runner refused because an open question holds its bot. */
export const HELD_REASON = 'held-needs-you';

/** The quarantine reason of a request whose target is another repository. */
export const TARGET_MISMATCH_REASON = 'target-mismatch';

/**
 * The reason a claimed request whose drain is gone carries. One with any
 * evidence of a run is quarantined and never re-run, because the dead drain
 * may already have dispatched it. One with none goes back to the inbox.
 */
export const ORPHANED_CLAIM_REASON = 'claim-orphaned';

/** The line reason of an orphan held in its claim because the child its dead run started still works. */
export const CHILD_RUNNING_REASON = 'claim-child-running';

/** The line reason of an orphan that had started and goes back to the queue as a recovery. */
export const RECOVERED_CLAIM_REASON = 'claim-recovered';

/** How many recoveries one request may have within RECOVERY_WINDOW_MS. */
const RECOVERY_LIMIT = 2;
const RECOVERY_WINDOW_MS = 24 * 60 * 60 * 1000;

/** Whether a bot's definition opts in to recovery; a definition that does not read does not. */
function botRecovers(checkoutRoot: string, botId: string): boolean {
  if (!isSafeSegment(botId)) return false;
  const definition = readDefinition(definitionPath(checkoutRoot, botId));
  return definition.ok && definition.value.recovery === true;
}

/** Refusals that would hit every request alike, so the pass stops instead of quarantining. */
const ENVIRONMENT_CAUSES = new Set(['identity-unknown', 'identity-mismatch', 'run-folder-refused']);

/**
 * Refusals that say "not now" rather than "never". The request goes back with a not-before time
 * and no attempt counted, and only its age ends the wait, so a bot inside a long run never sends a
 * request to quarantine. A bot whose answered question still waits for its resume lifts that hold
 * itself once the queued resume runs.
 */
const TRANSIENT_CAUSES = new Set(['lease-held', 'awaiting-resume-hold']);

/**
 * Failures a second dispatch cannot mend. A run whose result event went unrecorded already
 * ran, and its work is on disk, so dispatching it again would do that work twice. So did a run
 * whose postcheck failed: it finished and its work stays for the operator to look at. A run an
 * operator stopped was ended on purpose, so it is not started again behind their back. An empty
 * decision marker is the definition's own error and repeats on every attempt. Both are
 * quarantined at once under their own reason, so they stay visible.
 */
const NO_RETRY_FAILURES = new Set([RESULT_EVENT_UNRECORDED, 'decision-marker-empty', POSTCHECK_FAILED, STOPPED_BY_OPERATOR]);

/**
 * A setup fault, not the request's: the executor is not on the PATH the runs get, which is
 * launchd's bare one for the drain job. Retrying would spend the request's attempts on a
 * fault no attempt can mend, a resume included, so the pass stops with the request put back
 * and no attempt counted. Where bots use different executor kinds, one missing CLI stops each
 * pass at its request, and the requests after it wait until the PATH is fixed.
 */
const ENVIRONMENT_FAILURES = new Set(['executor-unavailable']);

type Route =
  | { kind: 'done' }
  | { kind: 'retry' }
  | { kind: 'defer'; cause: string; minDelayMs?: number }
  | { kind: 'quarantine'; reason: string; detail: string | null }
  | { kind: 'stop'; detail: string };

// ───────────────────────────────────────────────────────────────────
// 2. ROUTING
// ───────────────────────────────────────────────────────────────────

/**
 * Decide where a request goes after its run. A cause the drain does not
 * know is treated as a failure, so the retry bound still stops it.
 */
export function routeOutcome(outcome: RunOutcome): Route {
  switch (outcome.kind) {
    case 'completed':
    case 'awaiting-decision':
      return { kind: 'done' };
    case 'failed':
      // A provider outage is not the request's failure: it waits long, with no attempt counted.
      if (outcome.reason === PROVIDER_UNAVAILABLE) return { kind: 'defer', cause: PROVIDER_UNAVAILABLE, minDelayMs: PROVIDER_WAIT_MIN_MS };
      if (ENVIRONMENT_FAILURES.has(outcome.reason)) return { kind: 'stop', detail: outcome.reason };
      if (NO_RETRY_FAILURES.has(outcome.reason)) return { kind: 'quarantine', reason: outcome.reason, detail: null };
      return { kind: 'retry' };
    case 'refused': {
      const cause: string = outcome.cause;
      if (cause === 'awaiting-decision-hold') return { kind: 'quarantine', reason: HELD_REASON, detail: outcome.detail };
      if (ENVIRONMENT_CAUSES.has(cause) && outcome.runId === null) {
        return { kind: 'stop', detail: `${cause}${outcome.detail !== null ? `: ${outcome.detail}` : ''}` };
      }
      if (TRANSIENT_CAUSES.has(cause)) return { kind: 'defer', cause };
      return { kind: 'quarantine', reason: cause, detail: outcome.detail };
    }
    default:
      return { kind: 'retry' };
  }
}

/** What stopped one attempt, in the words the run's outcome uses. */
function lastCause(outcome: RunOutcome | null): string {
  if (outcome === null) return 'runner-threw';
  switch (outcome.kind) {
    case 'refused':
      return outcome.cause;
    case 'failed':
      return outcome.reason;
    default:
      return outcome.kind;
  }
}

/** One printed line per request: its id and its outcome. */
export function formatDrainLine(line: DrainLine): string {
  return line.outcome === 'quarantined' ? `${line.requestId} quarantined: ${line.reason ?? 'unknown'}` : `${line.requestId} ${line.outcome}`;
}

/**
 * Append the one bot message a run from a conversation leaves, from the run's own outcome, so every dispatched human
 * message is followed by exactly one reply: the answer, the parked question or the failure. A question a standing grant
 * already answered appends nothing, because its resume replies. A request from no conversation appends nothing, and an
 * append that fails leaves the run's routing as it was. A chat run checks its own message again just before the append,
 * because a reset or a delete can land while the run works, and a cleared conversation must not regain the reply.
 */
function appendReply(stateRoot: string, identity: string, request: QueuedRequest, outcome: RunOutcome | null, route: Route, dispatch: DispatchPrompt): ConversationMessage | null {
  const conversationId = request.conversationId ?? null;
  if (conversationId === null || !dispatch.replyAllowed) return null;
  let text: string;
  if (route.kind === 'quarantine') text = failedText(route.reason);
  else if (outcome === null) text = failedText('runner-threw');
  else if (outcome.kind === 'completed') text = replyText(outcome.answer);
  else if (outcome.kind === 'awaiting-decision') {
    const item = readNeedsYouItem(stateRoot, identity, outcome.itemId);
    // A question a standing grant already answered resumes on its own, and that run's reply is the one the person gets.
    if (item.ok && item.value.answer !== null) return null;
    text = needsYouText(item.ok ? item.value.question : 'see bots inbox', outcome.itemId);
  } else if (outcome.kind === 'failed') text = failedText(outcome.reason);
  else text = failedText(outcome.cause);
  const path = conversationFile(stateRoot, identity, conversationId);
  if (!path.ok) return null;
  if (dispatch.messageId !== null) {
    const now = readConversationAtDispatch(path.value);
    if (now === null || !now.some((message) => message.id === dispatch.messageId)) return null;
  }
  const appended = appendMessage(path.value, botMessage({ conversationId, botId: request.workflowId, runId: outcome?.runId ?? null, requestId: request.id, text }), { create: dispatch.messageId === null });
  return appended.ok ? appended.value : null;
}

/** The prefix a chat request's idempotency key carries before the id of the message it answers. */
const CHAT_KEY_PREFIX = `${CHAT_SOURCE}:`;

/**
 * The place of a chat request's message in its conversation file, read once
 * per conversation in a pass, so two lines queued in one millisecond run in
 * the order they were stored. A request that names no stored message sorts
 * after those that do.
 */
function messagePosition(stateRoot: string, identity: string): (conversationId: string, idempotencyKey: string) => number {
  const cache = new Map<string, Map<string, number>>();
  return (conversationId, idempotencyKey) => {
    let positions = cache.get(conversationId);
    if (positions === undefined) {
      positions = new Map();
      const path = conversationFile(stateRoot, identity, conversationId);
      const messages = path.ok ? readConversationAtDispatch(path.value) ?? [] : [];
      messages.forEach((message, index) => positions?.set(message.id, index));
      cache.set(conversationId, positions);
    }
    const id = idempotencyKey.startsWith(CHAT_KEY_PREFIX) ? idempotencyKey.slice(CHAT_KEY_PREFIX.length) : null;
    return (id === null ? undefined : positions.get(id)) ?? Number.MAX_SAFE_INTEGER;
  };
}

/** The prompt one request is dispatched with, and whether its run may append a reply to its conversation. */
interface DispatchPrompt {
  prompt: string;
  replyAllowed: boolean;
  /** The chat message the run answers, checked again before its reply is appended; null for any other request. */
  messageId: string | null;
}

/**
 * The prompt a queued chat request runs on, rendered from its conversation
 * file at this moment rather than when the message arrived, so a message
 * that waited behind another run sees that run's reply. The request names its
 * message through its idempotency key, `chat:<message id>`, so no request
 * field is added. When the file no longer holds the message, because a reset
 * or a delete removed it, the run keeps the block stored at send time and
 * appends no reply, so a cleared conversation never regains a line. A
 * resumed run keeps its parked prompt, and appends its reply only while the
 * chat message its parked run answered is still in the conversation, read
 * from the item. A request from no conversation runs on its own prompt.
 */
function promptAtDispatch(stateRoot: string, identity: string, request: QueuedRequest): DispatchPrompt {
  const conversationId = request.conversationId ?? null;
  if (conversationId !== null && request.kind === 'resume') {
    const item = readNeedsYouItem(stateRoot, identity, request.idempotencyKey);
    const asked = item.ok ? item.value.askedMessageId ?? null : null;
    if (asked === null) return { prompt: request.prompt, replyAllowed: true, messageId: null };
    const path = conversationFile(stateRoot, identity, conversationId);
    const messages = path.ok ? readConversationAtDispatch(path.value) : null;
    const standing = messages !== null && messages.some((message) => message.id === asked);
    return { prompt: request.prompt, replyAllowed: standing, messageId: asked };
  }
  const chat = conversationId !== null && request.kind === 'run' && request.source === CHAT_SOURCE && request.idempotencyKey.startsWith(CHAT_KEY_PREFIX);
  if (!chat) return { prompt: request.prompt, replyAllowed: true, messageId: null };
  const path = conversationFile(stateRoot, identity, conversationId);
  const messages = path.ok ? readConversationAtDispatch(path.value) : null;
  const messageId = request.idempotencyKey.slice(CHAT_KEY_PREFIX.length);
  const block = messages === null ? null : renderDispatchBlock(conversationId, messages, messageId);
  return block === null ? { prompt: request.prompt, replyAllowed: false, messageId } : { prompt: block, replyAllowed: true, messageId };
}

/**
 * What says a run of a request may have started, or null when nothing does. A run writes its
 * lease side file, which names its request, before it starts any child, and every run of a
 * request leaves a record that names it, a run closed by a later lease reclaim included. So a
 * request with neither was never dispatched. Run ids sort by their start time, so only records
 * of runs that started after the claim, less a minute of clock slack, are read.
 */
export function dispatchEvidence(stateRoot: string, identity: string, requestId: string, claimedAt: string | null): { text: string; runId: string | null } | null {
  const paths = identityStatePaths(stateRoot, identity);
  let leases: string[] = [];
  try {
    leases = readdirSync(paths.leases).filter((name) => name.endsWith('.run.json'));
  } catch {
    leases = [];
  }
  for (const name of leases) {
    try {
      const side = JSON.parse(readFileSync(join(paths.leases, name), 'utf8')) as { seed?: { requestId?: unknown; runId?: unknown } };
      if (side.seed?.requestId === requestId) {
        const runId = typeof side.seed.runId === 'string' && isSafeSegment(side.seed.runId) ? side.seed.runId : null;
        return { text: `lease side file ${name}`, runId };
      }
    } catch {
      // A side file that does not read may still be a run of this request, so it counts.
      return { text: `unreadable lease side file ${name}`, runId: null };
    }
  }
  const since = claimedAt === null || Number.isNaN(Date.parse(claimedAt)) ? '' : runIdStamp(new Date(Date.parse(claimedAt) - 60_000));
  let records: string[] = [];
  try {
    records = readdirSync(paths.records).filter((name) => name.endsWith('.json') && name >= since);
  } catch {
    records = [];
  }
  for (const name of records) {
    try {
      const record = JSON.parse(readFileSync(join(paths.records, name), 'utf8')) as { request?: { requestId?: unknown } };
      if (record.request?.requestId === requestId) return { text: `run record ${name.replace(/\.json$/, '')}`, runId: name.replace(/\.json$/, '') };
    } catch {
      // A torn record is no evidence of this request.
    }
  }
  return null;
}

/** The time stamp a run id starts with, so run ids compare with an instant as text. */
function runIdStamp(at: Date): string {
  return at.toISOString().replace(/[-:]/g, '').replace(/\.\d+Z$/, 'Z');
}

/** The lane every bot that writes the shared checkout runs in, one request at a time. */
const SHARED_LANE = 'shared';

/**
 * The lane one inbox entry runs in. A bot that works in a worktree of its own or under a
 * read-only sandbox does not edit the shared checkout's tracked files, so it gets a lane of its
 * own and may run beside other bots. A bot worktree still links the shared paths, such as
 * node_modules and dist, so two lanes may write those at once. Every other bot, and an entry
 * whose bot or definition does not read, runs in the shared lane, one request at a time, as a
 * serial pass would run it.
 */
function laneOf(checkoutRoot: string, config: RepoConfig, inbox: string, name: string): string {
  let botId: unknown;
  try {
    botId = (JSON.parse(readFileSync(join(inbox, name), 'utf8')) as { workflowId?: unknown }).workflowId;
  } catch {
    return SHARED_LANE;
  }
  if (typeof botId !== 'string' || !isSafeSegment(botId)) return SHARED_LANE;
  const definition = readDefinition(definitionPath(checkoutRoot, botId));
  if (!definition.ok) return SHARED_LANE;
  const isolation = resolveIsolation(definition.value, config);
  const own = (isolation.ok && isolation.value === 'worktree') || definition.value.posture.sandbox === 'read-only';
  return own ? `bot:${botId}` : SHARED_LANE;
}

/**
 * Run the listing through the handler. With one lane every entry runs in listing order, as a
 * serial pass. With more, the entries are grouped into lanes in listing order, each lane runs its
 * entries one after another, and at most `lanes` lanes run at once. The first handler that ends
 * the pass stops every lane from starting another entry; the runs already going finish first.
 *
 * @returns The result that ended the pass, or null when every entry was handled.
 */
async function runInLanes<T>(
  listed: readonly string[],
  lanes: number,
  laneFor: (name: string) => string,
  handle: (name: string) => Promise<T | null>,
): Promise<T | null> {
  if (lanes <= 1) {
    for (const name of listed) {
      const stop = await handle(name);
      if (stop !== null) return stop;
    }
    return null;
  }
  const grouped = new Map<string, string[]>();
  for (const name of listed) {
    const lane = laneFor(name);
    grouped.set(lane, [...(grouped.get(lane) ?? []), name]);
  }
  const waiting = [...grouped.values()];
  let stopped: T | null = null;
  const worker = async (): Promise<void> => {
    for (let lane = waiting.shift(); lane !== undefined && stopped === null; lane = waiting.shift()) {
      for (const name of lane) {
        if (stopped !== null) return;
        const stop = await handle(name);
        if (stop !== null) {
          stopped = stop;
          return;
        }
      }
    }
  };
  await Promise.all(Array.from({ length: Math.min(lanes, waiting.length) }, () => worker()));
  return stopped;
}

// ───────────────────────────────────────────────────────────────────
// 3. CHAIN
// ───────────────────────────────────────────────────────────────────

/** What following a chain needs from the pass. */
export interface ChainContext {
  checkoutRoot: string;
  stateRoot: string;
  identity: string;
  approvedDigest: (workflowId: string) => string | null;
}

/**
 * The chain link of a request, only when its key parses and the step it names runs the request's own bot. A request
 * whose bot is not its step's bot is no part of that chain, so it neither moves the chain on nor names the step in its
 * record.
 *
 * @returns The link and the workflow read once with its digest, or null.
 */
function chainLinkOf(checkoutRoot: string, request: QueuedRequest): { link: ChainLink; read: WorkflowRead } | null {
  if (request.source !== CHAIN_SOURCE) return null;
  const link = parseChainKey(request.idempotencyKey);
  if (link === null) return null;
  const read = readWorkflowWithDigest(workflowFilePath(checkoutRoot, link.workflowId));
  if (!read.ok) return null;
  const step = read.value.workflow.steps.find((entry) => entry.id === link.stepId);
  if (step === undefined || step.bot !== request.workflowId) return null;
  return { link, read: read.value };
}

/**
 * Queue the steps of one chain run that are ready, and record each as started. Nothing is queued and no progress
 * is written when the workflow was never approved or its file changed since. The digest a plan compares against the
 * approval is the one of the same read the workflow was parsed from, so no file is read twice.
 *
 * @returns The ids of the requests this call queued.
 */
function queueReadySteps(context: ChainContext, read: WorkflowRead, progress: ChainProgress): string[] {
  const plan = planChain({ workflow: read.workflow, fileDigest: read.digest, approvedDigest: context.approvedDigest(read.workflow.id), progress });
  if (!plan.ok) return [];
  const queued: string[] = [];
  for (const step of plan.ready) {
    const built = buildRequest({
      workflowId: step.bot,
      source: CHAIN_SOURCE,
      key: chainKey(read.workflow.id, progress.chainRunId, step.id),
      origin: `workflow:${read.workflow.id}`,
      target: { identity: context.identity, path: context.checkoutRoot },
    });
    if (!built.ok) continue;
    const sent = enqueueRequest(context.stateRoot, built.value);
    if (!sent.ok) continue;
    // A duplicate is a step this chain run queued before, so it counts as started and is never queued twice.
    progress.started.push(step.id);
    if (sent.value.status === 'enqueued') queued.push(sent.value.requestId);
  }
  writeChainProgress(context.stateRoot, context.identity, progress);
  return queued;
}

/**
 * Follow the chain a completed run belongs to. A chain request marks its step complete in its chain run and queues
 * the steps now ready. A plain queued run of a workflow's first step starts a chain run named by its own run id. A
 * chat message and a resume start no chain, and a chain request never starts another one. Each chain run's progress
 * is read and rewritten under its lock, so two drains following one chain run take turns.
 *
 * @returns The ids of the requests queued. A fault returns an empty list and never throws.
 */
export function followChain(context: ChainContext, request: QueuedRequest, runId: string): string[] {
  try {
    if (request.source === CHAIN_SOURCE) {
      const chained = chainLinkOf(context.checkoutRoot, request);
      if (chained === null) return [];
      const { link, read } = chained;
      return withChainLock(context.stateRoot, context.identity, link.workflowId, link.chainRunId, [] as string[], () => {
        const progress = readChainProgress(context.stateRoot, context.identity, link.workflowId, link.chainRunId);
        if (progress === null || progress.workflowId !== link.workflowId) return [];
        // Only a step this chain run started can complete in it.
        if (!progress.started.includes(link.stepId)) return [];
        if (!progress.completed.includes(link.stepId)) progress.completed.push(link.stepId);
        return queueReadySteps(context, read, progress);
      });
    }
    if (request.kind !== 'run' || request.source === CHAT_SOURCE) return [];
    const queued: string[] = [];
    for (const read of workflowsStartedBy(context.checkoutRoot, request.workflowId)) {
      const start = chainStartStep(read.workflow);
      if (start === null) continue;
      const progress: ChainProgress = { schemaVersion: 1, workflowId: read.workflow.id, chainRunId: runId, started: [start.id], completed: [start.id] };
      queued.push(...withChainLock(context.stateRoot, context.identity, read.workflow.id, runId, [] as string[], () => queueReadySteps(context, read, progress)));
    }
    return queued;
  } catch {
    return [];
  }
}

// ───────────────────────────────────────────────────────────────────
// 4. DRAIN
// ───────────────────────────────────────────────────────────────────

/**
 * Drain the watched folder of one checkout once.
 *
 * @returns The per-request lines, or a refusal when the checkout has no
 *   queue context or the pass stopped on an environment refusal.
 */
export async function drainQueue(input: DrainInput): Promise<Result<DrainReport>> {
  const env = input.env ?? process.env;
  const run = input.runBot ?? defaultRunBot;
  const now = input.clock ?? (() => new Date());
  const context = resolveBotContext({ checkoutRoot: input.checkoutRoot, skilledTree: input.skilledTree, env: input.resolveEnv ?? env });
  if (!context.ok) return context;
  const { stateRoot, identity } = context.value;
  const folders = queueFolders(stateRoot, identity);
  const chainContext: ChainContext = {
    checkoutRoot: input.checkoutRoot,
    stateRoot,
    identity,
    approvedDigest: input.approvedWorkflowDigest ?? ((workflowId) => readWorkflowApproval(stateRoot, identity, workflowId)),
  };

  const claimedAtStart = listClaimed(folders);
  const lines: DrainLine[] = [];
  // A claim put back for another attempt is in the inbox again, where this pass or a later one runs it once its retry
  // time has come, so it is no longer one that stays in flight.
  const putBack = new Set<string>();
  // A claim whose drain died is quarantined rather than re-run when any run of it may have started, because that drain
  // may already have dispatched it. With no such evidence it was never dispatched, so it goes back with one more attempt.
  for (const name of claimedAtStart) {
    const detail = orphanedClaimDetail(folders, name);
    if (detail === null) continue;
    const requestId = name.replace(/\.json$/, '');
    // A dead run's executor child may still work in a group of its own. While it does, running the
    // request again would run it twice, so the claim stays put; past its deadline it is ended first.
    let childWorking = false;
    for (const sidePath of sideFilesNaming(stateRoot, identity, requestId)) {
      const settled = await settleRunChild(sidePath, now());
      if (settled.state === 'working' || settled.state === 'owned') childWorking = true;
    }
    if (childWorking) {
      lines.push({ requestId, outcome: 'deferred', reason: CHILD_RUNNING_REASON, runId: null, run: null, reply: null });
      continue;
    }
    const evidence = dispatchEvidence(stateRoot, identity, requestId, claimOwnerTime(folders, name));
    if (evidence === null) {
      const parsed = readClaimed(folders, name);
      if (parsed.ok && !atRetryBound(parsed.value)) {
        const back = retryRequest(folders, name, parsed.value, now());
        if (!back.ok && back.reason === 'request-vanished') continue;
        if (!back.ok) return back;
        putBack.add(name);
        lines.push({ requestId, outcome: 'retry', reason: ORPHANED_CLAIM_REASON, runId: null, run: null, reply: null });
        continue;
      }
    }
    // A bot that opted in to recovery gets an orphan that had started run again, at most twice a day,
    // and its run is told it recovers the interrupted one so it checks what already happened.
    let recoveredTwice = false;
    if (evidence !== null) {
      const parsed = readClaimed(folders, name);
      // Recoveries are counted by their own stamps, not by attempts, so the day's cap is what bounds them.
      if (parsed.ok && botRecovers(input.checkoutRoot, parsed.value.workflowId)) {
        const at = now();
        const recent = (parsed.value.recovery?.at ?? []).filter((stamp) => at.getTime() - Date.parse(stamp) < RECOVERY_WINDOW_MS);
        if (recent.length < RECOVERY_LIMIT) {
          // Evidence that names no run, such as a side file that does not read, leaves the run unknown.
          const runId = evidence.runId ?? parsed.value.recovery?.runId ?? null;
          const back = retryRequest(folders, name, { ...parsed.value, recovery: { runId, at: [...recent, at.toISOString()] } }, at, false);
          if (!back.ok && back.reason === 'request-vanished') continue;
          if (!back.ok) return back;
          putBack.add(name);
          lines.push({ requestId, outcome: 'retry', reason: RECOVERED_CLAIM_REASON, runId: null, run: null, reply: null });
          continue;
        }
        recoveredTwice = true;
      }
    }
    const why = evidence === null
      ? `${detail}; never dispatched, no attempt left`
      : `${detail}; ${evidence.text}${recoveredTwice ? `; recovered twice in the last day` : ''}`;
    const moved = quarantineRequest(folders, name, requestId, ORPHANED_CLAIM_REASON, why, now());
    // A pass that started beside this one quarantined the orphan first and reports it itself.
    if (!moved.ok && moved.reason === 'request-vanished') continue;
    if (!moved.ok) return moved;
    lines.push({ requestId, outcome: 'quarantined', reason: ORPHANED_CLAIM_REASON, runId: null, run: null, reply: null });
  }
  const wanted = input.requestIds === undefined ? null : new Set(input.requestIds);
  // A conversation with an earlier request that is still running, waiting for its not-before time or deferred in this
  // pass holds every later request of that conversation in the inbox, so a later line never overtakes an earlier one.
  const held = new Set<string>();
  for (const name of listClaimed(folders)) {
    const conversationId = requestConversation(folders.claimed, name);
    if (conversationId !== null) held.add(conversationId);
  }
  // Requests run in the order they were queued, so a chat's lines are answered in the order they were sent. Each entry's
  // conversation is read with the listing, so an entry another drain claims mid-pass still names the conversation it holds.
  const listed = listInboxInSendOrder(folders, messagePosition(stateRoot, identity));
  const conversations = new Map(listed.map((name) => [name, requestConversation(folders.inbox, name)]));
  /** Handle one entry of the listing. Null lets the pass go on; a result ends the pass with it. */
  const handle = async (name: string): Promise<Result<DrainReport> | null> => {
    if (wanted !== null && !wanted.has(name.replace(/\.json$/, ''))) return null;
    const conversationId = conversations.get(name) ?? null;
    if (conversationId !== null && held.has(conversationId)) return null;
    // A request that waits for its not-before time stays where it is, and reports no line.
    if (notDueYet(folders, name, now())) {
      if (conversationId !== null) held.add(conversationId);
      return null;
    }
    const claimed = claimRequest(folders, name);
    if (!claimed.ok) {
      if (claimed.reason === 'claim-lost') {
        // Another drain runs this line now, so the later lines of its conversation wait for the next pass.
        if (conversationId !== null) held.add(conversationId);
        lines.push({ requestId: name.replace(/\.json$/, ''), outcome: 'lost-claim', reason: null, runId: null, run: null, reply: null });
        return null;
      }
      return claimed;
    }

    const parsed = readClaimed(folders, name);
    if (!parsed.ok) {
      const moved = quarantineRequest(folders, name, null, MALFORMED_REQUEST_REASON, parsed.reason, now());
      if (!moved.ok) return moved;
      lines.push({ requestId: name.replace(/\.json$/, ''), outcome: 'quarantined', reason: MALFORMED_REQUEST_REASON, runId: null, run: null, reply: null });
      return null;
    }
    const request = parsed.value;
    if (identityKey(request.target.identity) !== identityKey(identity)) {
      const moved = quarantineRequest(folders, name, request.id, TARGET_MISMATCH_REASON, request.target.identity, now());
      if (!moved.ok) return moved;
      lines.push({ requestId: request.id, outcome: 'quarantined', reason: TARGET_MISMATCH_REASON, runId: null, run: null, reply: null });
      return null;
    }

    const dispatch = promptAtDispatch(stateRoot, identity, request);
    let outcome: RunOutcome | null;
    try {
      outcome = await run({
        checkoutRoot: input.checkoutRoot,
        skilledTree: input.skilledTree,
        botId: request.workflowId,
        env,
        ...(input.resolveEnv !== undefined ? { resolveEnv: input.resolveEnv } : {}),
        // The runner writes the request join in the run's one record. The drain only sets the workflow group of a run it queued for a chain.
        request: request.kind === 'resume'
          ? { kind: 'resume', requestId: request.id, itemId: request.idempotencyKey, conversationId: request.conversationId ?? null, delivery: request.delivery ?? null, askedMessageId: dispatch.messageId }
          : { kind: 'queued', requestId: request.id, source: request.source, firedSlot: request.firedSlot, prompt: dispatch.prompt, delivery: request.delivery, conversationId: request.conversationId ?? null, eventKey: request.idempotencyKey, ...(request.recovery !== undefined && request.recovery !== null ? { recoveryOf: request.recovery.runId } : {}), ...(request.injectionWarnings !== undefined ? { injectionWarnings: request.injectionWarnings } : {}) },
        ...input.runOptions,
      });
    } catch {
      // The runner closes its own throws with a record; one that escapes it is still a failure, not a crash of the pass.
      outcome = null;
    }
    const runId = outcome?.runId ?? null;
    // A run the drain queued for a chain names its workflow and step in its record, whatever its outcome.
    const chained = chainLinkOf(input.checkoutRoot, request);
    if (chained !== null && runId !== null) {
      try {
        setRunWorkflow(stateRoot, identity, runId, { workflowId: chained.link.workflowId, step: chained.link.stepId });
      } catch {
        // A record that cannot be rewritten keeps the group the runner wrote, and the request's route stands.
      }
    }

    let route: Route = outcome === null ? { kind: 'retry' } : routeOutcome(outcome);
    // A chat message is answered once. A second dispatch would answer a conversation the person has already moved on in, so a chat request that would retry is quarantined under its own cause.
    if (route.kind === 'retry' && request.source === CHAT_SOURCE) route = { kind: 'quarantine', reason: lastCause(outcome), detail: null };
    if (route.kind === 'retry' && atRetryBound(request)) {
      // The detail names the last attempt's own cause: a bot that was only busy must not read as a failure.
      route = { kind: 'quarantine', reason: RETRY_BOUND_REASON, detail: `${lastCause(outcome)} on attempt ${request.attempts + 1}` };
    }
    if (route.kind === 'defer' && waitedPastBound(request, now())) {
      // A wait ends only by age, so a bot held for ever cannot keep a request in the watched folder for ever.
      route = { kind: 'quarantine', reason: WAIT_BOUND_REASON, detail: `${route.cause} after ${request.deferrals ?? 0} deferrals` };
    }
    switch (route.kind) {
      case 'stop': {
        // A chat request is never put back, because a second dispatch would answer the conversation twice.
        if (request.source === CHAT_SOURCE) {
          const quarantine: Route = { kind: 'quarantine', reason: lastCause(outcome), detail: null };
          const moved = quarantineRequest(folders, name, request.id, quarantine.reason, quarantine.detail, now());
          if (!moved.ok) return moved;
          lines.push({ requestId: request.id, outcome: 'quarantined', reason: quarantine.reason, runId, run: outcome, reply: appendReply(stateRoot, identity, request, outcome, quarantine, dispatch) });
        } else {
          const released = releaseClaim(folders, name);
          if (!released.ok) return released;
        }
        return { ok: false, reason: 'drain-stopped', detail: route.detail };
      }
      case 'done': {
        // Only a completed run moves a chain on. A parked run waits for its answer and starts nothing.
        // The chain moves on while the request is still claimed: no pass reads done/ again, so a drain
        // killed between the two must leave an orphaned claim the next pass reports, never a chain
        // that silently stops.
        if (outcome?.kind === 'completed') followChain(chainContext, request, outcome.runId);
        const moved = finishRequest(folders, name);
        if (!moved.ok) return moved;
        lines.push({ requestId: request.id, outcome: 'ran', reason: null, runId, run: outcome, reply: appendReply(stateRoot, identity, request, outcome, route, dispatch) });
        break;
      }
      case 'retry': {
        const moved = retryRequest(folders, name, request, now());
        if (!moved.ok) return moved;
        if (request.conversationId !== undefined && request.conversationId !== null) held.add(request.conversationId);
        lines.push({ requestId: request.id, outcome: 'retry', reason: null, runId, run: outcome, reply: null });
        break;
      }
      case 'defer': {
        const moved = deferRequest(folders, name, request, now(), { cause: route.cause, ...(route.minDelayMs !== undefined ? { minDelayMs: route.minDelayMs } : {}) });
        if (!moved.ok) return moved;
        if (request.conversationId !== undefined && request.conversationId !== null) held.add(request.conversationId);
        lines.push({ requestId: request.id, outcome: 'deferred', reason: route.cause, runId, run: outcome, reply: null });
        break;
      }
      case 'quarantine': {
        const moved = quarantineRequest(folders, name, request.id, route.reason, route.detail, now());
        if (!moved.ok) return moved;
        lines.push({ requestId: request.id, outcome: 'quarantined', reason: route.reason, runId, run: outcome, reply: appendReply(stateRoot, identity, request, outcome, route, dispatch) });
        break;
      }
    }
    return null;
  };

  const stopped = await runInLanes(listed, input.lanes ?? context.value.config.drainLanes ?? 1, (name) => laneOf(input.checkoutRoot, context.value.config, folders.inbox, name), handle);
  if (stopped !== null) return stopped;
  return { ok: true, value: { lines, claimedAtStart: claimedAtStart.filter((name) => !putBack.has(name)), remaining: listInbox(folders).length } };
}
